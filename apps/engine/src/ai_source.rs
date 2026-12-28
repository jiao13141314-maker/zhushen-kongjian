// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! P4：将 packages/ai 的 AiGateway 接入 Engine 决策源（规格 6.1 / 6.3 / 6.5 / 6.7）。
//! 提示词五段固定组装，上下文按 6.1 裁剪，输出按 6.3 校验，纠错循环复用 Engine 预算预占。

use std::collections::BTreeMap;
use std::path::PathBuf;

use maingodspace_ai::context::{trim_context, ContextEvent, ContextInput, PrivateMessage, PublicMessage};
use maingodspace_ai::gateway::{AiGateway, AiRequest, GatewayConfig, IdentitySeed};
use maingodspace_ai::output::{validate_output, FailureCategory, OutputSpec, StructuredOutput};
use maingodspace_ai::prompt::{build_prompt, canonical_prompt, protected_tokens, ActionSpec, PromptSpec};
use maingodspace_ai::{CallType as AiCallType, CommunicationChannel};
use maingodspace_core::model::EventEntry;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::command::{
    ActionIntent, CallType, CommunicationIntent, CommunicationKind, DecisionSource, ReplyIntent,
    RoleContext, ScriptPayload,
};
use crate::keeper::{KeeperChoice, KeeperContext};
use crate::state::EngineState;

pub struct AiDecisionSource {
    pub gateway: AiGateway,
    pub data_dir: PathBuf,
}

impl AiDecisionSource {
    pub fn new(data_dir: PathBuf, config: GatewayConfig) -> Result<Self, String> {
        let gateway = AiGateway::with_default_transport(config)?;
        Ok(Self { gateway, data_dir })
    }

    fn map_call_type(stage: CallType) -> AiCallType {
        match stage {
            CallType::Communication => AiCallType::Communication,
            CallType::PrivateReply => AiCallType::PrivateReply,
            CallType::Action => AiCallType::Action,
        }
    }

    fn visible_info(state: &EngineState, role_id: &str) -> String {
        let scene = state.scene(role_id);
        let mut lines = vec![
            format!("世界：{}。{}", state.world.name, state.world.description),
            format!("当前场景：{}（{}）：{}", scene.name, scene.scene_id, scene.description),
            format!("可见信息：{}", scene.visible_information.join("；")),
        ];
        let public_goals: Vec<String> = state.world.objectives.iter()
            .filter(|o| !o.hidden)
            .map(|o| {
                let done = state.objectives_completed.iter().any(|id| id == &o.objective_id);
                format!("{}{}", o.description, if done { "（已完成）" } else { "" })
            })
            .collect();
        if !public_goals.is_empty() {
            lines.push(format!("公开目标：{}", public_goals.join("；")));
        }
        for other in state.active_characters() {
            if other.id == role_id || !other.alive { continue; }
            if state.scene_by_character.get(&other.id) == Some(&scene.scene_id) {
                lines.push(format!("可见人物：{}（{}，公开状态：{}）",
                    other.name, other.id, other.status.conditions.join("、")));
            }
        }
        let mut facts: Vec<String> = state.facts.iter()
            .filter(|(k, v)| {
                let known = k.starts_with("public:") || k.contains(role_id);
                known && !matches!(v, Value::Null)
            })
            .map(|(k, v)| format!("已知事实 {} = {}", k, v))
            .collect();
        facts.sort();
        lines.extend(facts);
        let clues = state.clues.get(role_id).cloned().unwrap_or_default();
        if !clues.is_empty() {
            lines.push(format!("已发现线索：{}", clues.join("、")));
        }
        lines.join("\n")
    }

    fn available_resources(state: &EngineState, role_id: &str) -> String {
        let c = state.character(role_id).expect("角色存在（调用方已校验）");
        let items = state.inventory.get(role_id).cloned().unwrap_or_default();
        let skills: Vec<String> = c.skills.iter().map(|(k, v)| format!("{}:{}", k, v)).collect();
        let equip: Vec<String> = c.equipment.iter().map(|e| e.name.clone()).collect();
        format!("物品：{}；技能：{}；装备：{}",
            if items.is_empty() { "无".into() } else { items.join("、") },
            if skills.is_empty() { "无".into() } else { skills.join("、") },
            if equip.is_empty() { "无".into() } else { equip.join("、") })
    }

    fn build_request(
        &self,
        ctx: &RoleContext<'_>,
    ) -> Result<(AiRequest, OutputSpec, String), String> {
        let state = ctx.state;
        let role_id = ctx.character_id;
        let character = state.character(role_id)
            .ok_or_else(|| format!("角色 {} 不存在", role_id))?;
        let scene = state.scene(role_id);
        let legal_actions: Vec<ActionSpec> = scene.legal_actions.iter().map(ActionSpec::from).collect();
        let resources = Self::available_resources(state, role_id);
        let visible = Self::visible_info(state, role_id);
        let system_version = self.gateway.config.system_prompt_version.clone();
        let budget = &state.constants.context;

        // 公开日志中抽取公开通讯与程序生成的「XX 与 YY 私聊（内容不可见）」。
        let mut public_messages: Vec<PublicMessage> = Vec::new();
        let mut notices: Vec<String> = Vec::new();
        for e in &ctx.public_events {
            // D-028：KP 的公开旁白也是角色 AI 看得见的公开台词，进入与通讯相同的
            // 公开上下文裁剪/预算；KeeperBeatRejected 是 main_god_only，不会在这里出现。
            if let Some(message) = Self::keeper_public_message(e) {
                public_messages.push(message);
                continue;
            }
            if e.event_type != "CommunicationSent" { continue; }
            let kind = e.payload.get("kind").and_then(Value::as_str).unwrap_or_default();
            if kind == "public" {
                if let (Some(actor), Some(body)) = (
                    e.actor_id.as_deref(),
                    e.payload.get("body").and_then(Value::as_str),
                ) {
                    public_messages.push(PublicMessage {
                        round: e.round_id,
                        speaker: actor.to_string(),
                        body: body.to_string(),
                    });
                }
            } else if kind == "private" {
                if let (Some(actor), Some(target)) = (e.actor_id.as_deref(), e.target_id.as_deref()) {
                    notices.push(format!("{} 与 {} 私聊（内容不可见）", actor, target));
                }
            }
        }
        notices.sort();
        notices.dedup();

        let private_messages: Vec<PrivateMessage> = ctx.received_private.iter()
            .map(|body| PrivateMessage {
                round: state.round,
                from: "私聊发起方".into(),
                to: role_id.to_string(),
                body: (*body).to_string(),
            })
            .collect();

        let fixed_spec = PromptSpec {
            data_dir: self.data_dir.clone(),
            system_prompt_version: system_version,
            call_type: Self::map_call_type(ctx.call_type),
            role_id: role_id.to_string(),
            character_card: character.clone(),
            visible_info: visible.clone(),
            memory_lines: Vec::new(),
            public_lines: Vec::new(),
            private_lines: Vec::new(),
            notice_lines: notices.clone(),
            legal_actions: legal_actions.clone(),
            available_resources: resources.clone(),
        };
        let trim_input = ContextInput {
            current_round: state.round,
            public_messages,
            private_messages,
            memories: Vec::new(),
            events: Vec::<ContextEvent>::new(),
            public_notices: notices.clone(),
        };
        let trimmed = trim_context(&trim_input, budget, protected_tokens(&fixed_spec));

        let has_private = !trimmed.private_lines.is_empty();
        let spec = PromptSpec {
            memory_lines: trimmed.memory_lines,
            public_lines: trimmed.public_lines,
            private_lines: trimmed.private_lines,
            notice_lines: trimmed.notice_lines,
            ..fixed_spec
        };
        let bundle = build_prompt(&spec)?;
        let system_prompt = bundle.sections[0].body.clone();
        let user_prompt = canonical_prompt(&bundle.sections[1..]);

        let seed = IdentitySeed {
            role_id: role_id.to_string(),
            world_id: state.world.world_id.clone(),
            round: state.round,
            call_type: Self::map_call_type(ctx.call_type),
            call_seq: ctx.call_seq,
            character_card_version: character.card_version.clone(),
            prompt_hash: bundle.prompt_hash,
            world_data_version: state.world.world_data_version.clone(),
            rules_version: state.rules.rules_version.clone(),
        };
        let visibility = if ctx.call_type == CallType::PrivateReply || has_private {
            "private"
        } else {
            "public"
        };
        let req = AiRequest {
            seed,
            system_prompt,
            user_prompt,
            visibility: visibility.into(),
            timeout_seconds: self.gateway.config.timeout_seconds,
            request_id: format!("r{}-{}-{}-{}", state.round, role_id, ctx.call_type.as_str(), ctx.call_seq),
        };

        let known_roles: Vec<String> = state.characters.iter().map(|c| c.id.clone()).collect();
        let output_spec = OutputSpec {
            call_type: Self::map_call_type(ctx.call_type),
            role_id: role_id.to_string(),
            alive: character.alive,
            can_act: character.alive,
            legal_action_ids: legal_actions.iter().map(|a| a.action_id.clone()).collect(),
            legal_targets: BTreeMap::new(),
            known_roles,
        };
        Ok((req, output_spec, bundle.system_prompt_version))
    }

    /// 单条公开 KeeperBeatPlayed → 角色 AI 的公开消息；main_god_only 的拒绝事件绝不入内。
    fn keeper_public_message(e: &EventEntry) -> Option<PublicMessage> {
        if e.event_type != "KeeperBeatPlayed" || e.visibility != "public" { return None; }
        e.payload.get("narration").and_then(Value::as_str).map(|narration| PublicMessage {
            round: e.round_id,
            speaker: "KP".into(),
            body: narration.to_string(),
        })
    }
}

impl DecisionSource for AiDecisionSource {
    fn decide(&mut self, ctx: &RoleContext<'_>) -> Result<ScriptPayload, String> {
        let (req, output_spec, _sys_ver) = self.build_request(ctx)?;
        let outcome = self.gateway.call(&req);
        if let Some(f) = outcome.failure {
            return Err(format!("{}: {}", f.category.as_str(), f.message));
        }
        match validate_output(&outcome.response_text, &output_spec, outcome.truncated) {
            Ok(parsed) => Ok(to_script_payload(ctx.call_type, ctx.character_id, parsed)),
            Err(e) if e.category == FailureCategory::ModelRefusal => Err(e.message),
            Err(e) => Ok(ScriptPayload::Malformed(format!(
                "{}: {} | raw={}", e.code, e.message, outcome.response_text
            ))),
        }
    }

    /// D-027：KP 调用只产出 beat 选择 + 旁白；不通过角色 OutputSpec，也不接受自由动作。
    fn decide_keeper(&mut self, ctx: &KeeperContext) -> Result<Option<KeeperChoice>, String> {
        let system_prompt = std::fs::read_to_string(self.data_dir.join("prompts").join("keeper_v1.md"))
            .map_err(|e| format!("读取 keeper_v1.md 失败：{e}"))?;
        let user_prompt = serde_json::to_string_pretty(ctx)
            .map_err(|e| format!("KP 上下文序列化失败：{e}"))?;
        let mut hasher = Sha256::new();
        hasher.update(system_prompt.as_bytes());
        hasher.update(b"\n--\n");
        hasher.update(user_prompt.as_bytes());
        let prompt_hash = format!("{:x}", hasher.finalize());
        let seed = IdentitySeed {
            role_id: "keeper".into(),
            world_id: ctx.world_id.clone(),
            round: ctx.round,
            call_type: AiCallType::Action,
            call_seq: 0,
            character_card_version: "keeper_v1".into(),
            prompt_hash,
            world_data_version: ctx.world_data_version.clone(),
            rules_version: ctx.rules_version.clone(),
        };
        let req = AiRequest {
            seed,
            system_prompt,
            user_prompt,
            visibility: "public".into(),
            timeout_seconds: self.gateway.config.timeout_seconds,
            request_id: format!("r{}-keeper-0", ctx.round),
        };
        let outcome = self.gateway.call(&req);
        if let Some(f) = outcome.failure {
            return Err(format!("{}: {}", f.category.as_str(), f.message));
        }
        let trimmed = outcome.response_text.trim();
        let json_text = match (trimmed.find('{'), trimmed.rfind('}')) {
            (Some(a), Some(b)) if a <= b => &trimmed[a..=b],
            _ => trimmed,
        };
        let mut choice: KeeperChoice = serde_json::from_str(json_text)
            .map_err(|e| format!("KP JSON 解析失败：{e}"))?;
        choice.input_tokens = outcome.input_tokens;
        choice.output_tokens = outcome.output_tokens;
        Ok(Some(choice))
    }
}

fn to_script_payload(stage: CallType, role_id: &str, out: StructuredOutput) -> ScriptPayload {
    match stage {
        CallType::Communication => match out.communication {
            Some(c) => ScriptPayload::Communication(CommunicationIntent {
                character_id: role_id.to_string(),
                kind: match c.channel {
                    CommunicationChannel::Public => CommunicationKind::Public,
                    CommunicationChannel::Private => CommunicationKind::Private,
                },
                target_id: c.target_id,
                body: c.body,
            }),
            None => ScriptPayload::Skip,
        },
        CallType::PrivateReply => match out.communication {
            Some(c) => ScriptPayload::Reply(Some(ReplyIntent {
                character_id: role_id.to_string(),
                to_character_id: c.target_id.unwrap_or_default(),
                body: c.body,
            })),
            None => ScriptPayload::Reply(None),
        },
        CallType::Action => match out.action {
            Some(a) => ScriptPayload::Action(ActionIntent {
                character_id: role_id.to_string(),
                action_id: a.action_id,
                target: a.target_id,
                intent_text: a.intent,
            }),
            None => ScriptPayload::Skip,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::EventBuilder;
    use serde_json::json;

    #[test]
    fn keeper_narration_reaches_role_ai_as_public_message_but_rejection_does_not() {
        let mut events = EventBuilder::default();
        events.push(
            "KeeperBeatPlayed", Some("keeper"), Some("B1"),
            json!({"beat_id": "B1", "narration": "风从断门的缝里灌进来。", "source": "ai"}),
            "public", "ai_intent", 1, "r1-keeper", 0,
        );
        events.push(
            "KeeperBeatRejected", Some("keeper"), Some("BAD"),
            json!({"reason": "beat_not_available"}),
            "main_god_only", "program", 1, "r1-keeper", 0,
        );
        let msg = AiDecisionSource::keeper_public_message(&events.entries[0]).unwrap();
        assert_eq!(msg.speaker, "KP");
        assert_eq!(msg.round, 1);
        assert_eq!(msg.body, "风从断门的缝里灌进来。");
        assert!(AiDecisionSource::keeper_public_message(&events.entries[1]).is_none());
    }
}
