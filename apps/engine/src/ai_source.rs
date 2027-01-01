// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! P4：将 packages/ai 的 AiGateway 接入 Engine 决策源（规格 6.1 / 6.3 / 6.5 / 6.7）。
//! 提示词五段固定组装，上下文按 6.1 裁剪，输出按 6.3 校验，纠错循环复用 Engine 预算预占。

use std::path::PathBuf;

use maingodspace_ai::context::{ContextInput, MemoryItem, PublicMessage};
use maingodspace_ai::gateway::{AiGateway, AiRequest, GatewayConfig, IdentitySeed};
use maingodspace_ai::output::{validate_output, FailureCategory, OutputSpec, StructuredOutput};
use maingodspace_ai::prompt::{build_budgeted_prompt, canonical_prompt, ActionSpec, PromptSpec};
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
use crate::schedule::{DispatchResult, RequestClock};

mod tactics;
mod dialogue;
pub(crate) use dialogue::public_local_line;
mod speaking;
#[cfg(test)]
mod listener_tests;
pub(crate) use speaking::{communication_waves, npc_floor, redundant_public};
mod evidence;
mod routed;
mod actors;
pub(crate) mod special;
pub(crate) use special::danger_choices;
pub use special::{RoleAnswer, RoleQuestion, vote_worlds};
pub(crate) use actors::{Cast, remember_round};
pub use actors::actor_slot;
#[cfg(test)]
mod prompt_tests;
#[cfg(test)]
mod serial_tests;
pub use routed::RoutedAiSource;

pub struct AiDecisionSource {
    pub gateway: AiGateway,
    pub data_dir: PathBuf,
}

impl AiDecisionSource {
    pub fn new(data_dir: PathBuf, config: GatewayConfig) -> Result<Self, String> {
        let gateway = AiGateway::with_default_transport(config)?;
        Ok(Self { gateway, data_dir })
    }

    /// 每个网关同一时刻只服务一个角色，用前后差值保留无效响应和迟到响应的实际消耗。
    fn dispatch(&mut self, ctx: &RoleContext<'_>, clock: &dyn RequestClock) -> DispatchResult {
        let input = self.gateway.total_input_tokens;
        let output = self.gateway.total_output_tokens;
        let dispatched_at_ms = clock.now_ms();
        let outcome = self.decide(ctx);
        let arrived_at_ms = clock.now_ms();
        DispatchResult {
            role_id: ctx.character_id.into(),
            call_seq: ctx.call_seq,
            request_id: format!("req-r{}-{}-{}-s{}", ctx.state.round, ctx.call_type.as_str(),
                ctx.character_id, ctx.call_seq),
            timed_out: outcome.as_ref().is_err_and(|e| e.starts_with("request_timeout")),
            outcome,
            dispatched_at_ms,
            arrived_at_ms,
            input_tokens: self.gateway.total_input_tokens.saturating_sub(input),
            output_tokens: self.gateway.total_output_tokens.saturating_sub(output),
        }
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
            format!("第 {} 回合。世界：{}。", state.round, state.world.name),
        ];
        // 信息总线：剧本世界里队员对世界的认知只来自 KP 旁白与公开事件。
        // 场景只给名字；描述、可见信息、敌人名单不再直喂。
        if crate::drama::serial(state) {
            lines.push(format!("当前场景：{}。具体所见以 KP 的描述为准。", scene.name));
            if state.scene_observed(role_id, &scene.scene_id) && !scene.visible_information.is_empty() {
                lines.push(format!("你已观察过这里：{}", scene.visible_information.join("；")));
            }
        } else {
            lines.push(format!("当前场景：{}（{}）：{}", scene.name, scene.scene_id, scene.description));
            lines.push(format!("可见信息：{}", scene.visible_information.join("；")));
        }
        // 序章只给出入场时知道的任务。后续目标可能含有尚未出场的人物、机关或答案。
        let assignment = crate::ensemble::script(state).filter(|_| crate::drama::serial(state))
            .map(|script| script.assignment.trim()).filter(|task| !task.is_empty());
        let public_goals: Vec<String> = if crate::drama::case_play(state) {
            // 新剧本的简报面向观众，可能提到尚未见过的人。入场缘由由实际场景交代。
            Vec::new()
        } else if let Some(task) = assignment {
            vec![task.to_owned()]
        } else {
            state.world.objectives.iter().filter(|o| !o.hidden).map(|o| {
                // 全队进度可能由另一房间的私有发现触发。
                let done = !state.world.world_data_version.starts_with("2.")
                    && state.objectives_completed.iter().any(|id| id == &o.objective_id);
                format!("{}{}", o.description, if done { "（已完成）" } else { "" })
            }).collect()
        };
        if !public_goals.is_empty() {
            lines.push(format!("公开目标：{}", public_goals.join("；")));
        }
        for other in state.active_characters() {
            if other.id == role_id || !crate::party::available(other) { continue; }
            if state.scene_by_character.get(&other.id) == Some(&scene.scene_id) {
                lines.push(format!("同场队友：{}（{}）", other.name, other.id));
            }
        }
        for fact in scene.facts.iter().filter(|f| tactics::visible_fact(f, role_id)) {
            if let Some(value) = state.fact_value(&scene.scene_id, &fact.fact_id).filter(|v| !v.is_null()) {
                if fact.fact_type == "meter" && crate::drama::serial(state) {
                    lines.push(format!("当前仪表（以此为准） {} = {}", fact.fact_id, value));
                } else if !crate::drama::serial(state) {
                    lines.push(format!("已知事实 {} = {}", fact.fact_id, value));
                }
            }
        }
        // 已登场敌人：血条始终给；攻/防数值只有被动察觉成功（全队共享）后才给。
        // 信息总线开启时同样如此：队员知道谁在袭击，但看不清路数就只能看到体力。
        for enemy in &state.combat_catalog.enemies {
            if enemy.world_id == state.world.world_id && enemy.scene_id == scene.scene_id
                && crate::combat::enemy_engaged(state, &enemy.enemy_id)
            {
                let hp = crate::combat::enemy_current_hp(state, &enemy.enemy_id);
                let name = crate::combat::enemy_display_name(state, enemy);
                let intel = crate::drama::serial(state)
                    && crate::combat::enemy_intel_known(state, &enemy.enemy_id);
                if intel {
                    lines.push(format!(
                        "场内敌人：{}（体力 {}/{}；你们已看破它的路数：攻击 {}、防御 {}）",
                        name, hp, enemy.max_hp, enemy.attack, enemy.defense));
                } else {
                    lines.push(format!("场内敌人：{}（体力 {}/{}）", name, hp, enemy.max_hp));
                }
            }
        }
        // 2.x 的 clue 是程序条件，只有当场发给发现者的 field_note 可以作为证据。
        if !state.world.world_data_version.starts_with("2.") {
            if let Some(clues) = state.clues.get(role_id).filter(|items| !items.is_empty()) {
                lines.push(format!("已发现线索：{}", clues.join("、")));
            }
        }
        lines.join("\n")
    }

    fn available_resources(state: &EngineState, role_id: &str) -> String {
        let c = state.character(role_id).expect("角色存在（调用方已校验）");
        let items = state.inventory.get(role_id).cloned().unwrap_or_default();
        let skills: Vec<String> = c.skills.iter().map(|(k, v)| format!("{}:{}", k, v)).collect();
        let equip: Vec<String> = c.equipment.iter().map(|e| e.name.clone()).collect();
        let mut resources = format!("物品：{}；技能：{}；装备：{}",
            if items.is_empty() { "无".into() } else { items.join("、") },
            if skills.is_empty() { "无".into() } else { skills.join("、") },
            if equip.is_empty() { "无".into() } else { equip.join("、") });
        if let Some(hint) = crate::innate::prompt_hint(state, c) {
            resources.push('\n');
            resources.push_str(&hint);
        }
        resources
    }

    /// 行动意图映射：模型给出自由意图（action_id 非法）时，把意图映射到场景合法动作。
    /// 没有合适动作返回 None，走原有拒绝流程。
    fn map_action_intent(&mut self, state: &EngineState, character_id: &str, intent_text: &str)
        -> Option<String> {
        let text = intent_text.trim();
        if text.is_empty() { return None; }
        let scene = state.scene(character_id);
        let options: Vec<String> = scene.legal_actions.iter()
            .map(|a| format!("- {}：{}（{}）", a.action_id, a.name, a.description))
            .collect();
        if options.is_empty() { return None; }
        let system_prompt = "你是行动映射器。把角色的自由行动意图匹配到唯一合法动作 id；\
            意图与任何动作都不匹配时返回 null。只输出一个 JSON 对象：\
            {\"action_id\":\"动作id\"} 或 {\"action_id\":null}，不要其他文字。".to_string();
        let user_prompt = format!("意图：{text}\n可选动作：\n{}", options.join("\n"));
        let mut hasher = Sha256::new();
        hasher.update(system_prompt.as_bytes());
        hasher.update(b"\n--\n");
        hasher.update(user_prompt.as_bytes());
        let prompt_hash = format!("{:x}", hasher.finalize());
        let seed = IdentitySeed {
            role_id: character_id.to_string(),
            world_id: state.world.world_id.clone(),
            round: state.round,
            call_type: AiCallType::Action,
            call_seq: 0,
            character_card_version: "mapper_v1".into(),
            prompt_hash,
            world_data_version: state.world.world_data_version.clone(),
            rules_version: state.rules.rules_version.clone(),
        };
        let req = AiRequest {
            seed,
            system_prompt,
            user_prompt,
            visibility: "private".into(),
            timeout_seconds: self.gateway.config.timeout_seconds.min(30).max(10),
            request_id: format!("r{}-{}-mapper", state.round, character_id),
        };
        let outcome = self.gateway.call(&req);
        if outcome.failure.is_some() { return None; }
        let trimmed = outcome.response_text.trim();
        let json_text = match (trimmed.find('{'), trimmed.rfind('}')) {
            (Some(a), Some(b)) if a <= b => &trimmed[a..=b],
            _ => trimmed,
        };
        #[derive(serde::Deserialize)]
        struct Mapped { #[serde(default)] action_id: Option<String> }
        let mapped: Mapped = serde_json::from_str(json_text).ok()?;
        let id = mapped.action_id?;
        // 映射结果必须真的合法。
        scene.legal_actions.iter().any(|a| a.action_id == id).then_some(id)
    }

    fn build_request(
        &self,
        ctx: &RoleContext<'_>,
    ) -> Result<(AiRequest, OutputSpec, String), String> {
        let state = ctx.state;
        let role_id = ctx.character_id;
        let character = state.character(role_id)
            .ok_or_else(|| format!("角色 {} 不存在", role_id))?;
        if !crate::party::available(character) || !state.in_lineup(role_id) {
            return Err("character_incapable".into());
        }
        let serial = crate::drama::serial(state);
        // 一次性交给所有人同一张动作表，会让尚未发生的操作变成大家同时追问的话题。
        // 轮到本人行动时才给出分工、选项和互斥关系，保留本轮已经说出口的主张。
        let show_tasks = !serial || ctx.call_type == CallType::Action;
        let mut actions: Vec<_> = state.scene(role_id).legal_actions.iter()
            .filter(|a| show_tasks && tactics::available(state, role_id, a)).collect();
        let suggestions = if show_tasks { tactics::suggestions(ctx, &mut actions) } else { Vec::new() };
        let legal_actions: Vec<ActionSpec> = actions.iter().copied().map(ActionSpec::from).collect();
        let mut known_roles = tactics::contacts(ctx);
        let private_messages = dialogue::threads(ctx, &mut known_roles);
        let mut resources = Self::available_resources(state, role_id);
        let mut visible = vec![Self::visible_info(state, role_id)];
        // 序章是给观众的。人物只带着各自收到的委托入场，跨房也不会遗忘。
        let private_task = crate::ensemble::script(state).filter(|_| crate::drama::local_cast(state))
            .map(|script| script.sealed_assignment.trim()).filter(|task| !task.is_empty());
        if let Some(task) = private_task {
            visible.push(format!("仅轮回者收到的委托，不能对当地人提起。{task}"));
        }
        let journal = state.actors.evidence(ctx);
        if !serial { visible.extend(journal.prompt(ctx, usize::MAX)) }
        if let Some(opening) = dialogue::introduction(ctx) { visible.push(opening) }
        if ctx.call_type != CallType::Action {
            let label = if ctx.call_type == CallType::PrivateReply { "可回复的发信人" } else { "可私聊的队友" };
            let names = if known_roles.is_empty() { "无".to_string() } else {
                known_roles.iter().map(|id| format!("{id}（{}）", dialogue::name(state, id)))
                    .collect::<Vec<_>>().join("、")
            };
            visible.push(format!("{label}：{names}"));
        }
        let impressions = crate::insight::heard(state, role_id);
        if !impressions.is_empty() {
            visible.push(format!("仅你曾感到的片语，不能复述或视为事实：{}", impressions.join("、")));
        }
        // 值班证和回头等经历属于本人的当班记录。只查请求对应的角色，
        // 不写入公开对话、队友的见闻或能随角色带去下一局的记忆。
        let personal = crate::night_shift::personal(state, role_id).filter(|s| !s.trim().is_empty());
        if let Some(note) = &personal {
            visible.push(format!("只有你知道的当班经历，供自己判断，别照念。{note}"));
        }
        visible.extend(suggestions);
        // 言行合一：行动阶段回看本人本回合的公开发言，行动不得与发言矛盾。
        if ctx.call_type == CallType::Action {
            let own: Vec<String> = ctx.public_events.iter().rev()
                .take_while(|e| e.round_id == state.round)
                .filter(|e| e.event_type == "CommunicationSent" && e.visibility == "public"
                    && e.payload["kind"] == "public"
                    && e.actor_id.as_deref() == Some(role_id))
                .filter_map(|e| e.payload["body"].as_str().map(str::to_string))
                .collect();
            if !own.is_empty() {
                visible.push(format!(
                    "你本回合已公开说过：{}。你的行动必须与这些发言一致；\
                     若要做未宣告过的重大动作，在 intent 里写明这是临时起意及原因。",
                    own.join(" / ")));
            }
        }
        if let Some(hint) = tactics::correction(ctx) {
            visible.push(hint);
        }
        let system_version = self.gateway.config.system_prompt_version.clone();
        let budget = &state.constants.context;

        // 公开日志中抽取公开通讯与程序生成的「XX 与 YY 私聊（内容不可见）」。
        let mut public_messages: Vec<PublicMessage> = Vec::new();
        let mut notices: Vec<String> = Vec::new();
        for e in ctx.public_events.iter().rev()
            .take_while(|e| e.round_id.saturating_add(budget.recent_public_rounds) > state.round)
            .filter(|e| e.visibility == "public" && e.round_id <= state.round)
        {
            // D-028：KP 的公开旁白也是角色 AI 看得见的公开台词，进入与通讯相同的
            // 公开上下文裁剪/预算；KeeperBeatRejected 是 main_god_only，不会在这里出现。
            if let Some(mut message) = Self::keeper_public_message(e) {
                // 现场动作在前，对话在后。长旁白不能把句末的问题或答复截掉。
                // 此处按倒序收集，下面会按时间翻回去。
                if serial && message.body.chars().count() > budget.public_message_max_chars as usize {
                    if let Some((name, words)) = speaking::addressable(e) {
                        let quote = format!("{name}：“{words}”");
                        if let Some(scene) = e.payload["narration"].as_str().and_then(|n| n.strip_suffix(&quote)) {
                            let scene = scene.trim_end().to_owned();
                            let body = match speaking::npc_target(e) {
                                Some(to) => format!("{name}对{to}说：“{words}”"),
                                None => quote,
                            };
                            public_messages.push(PublicMessage { body, ..message.clone() });
                            if scene.is_empty() { continue }
                            message.body = scene;
                        }
                    }
                }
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
            } else if kind == "private" && e.round_id == state.round {
                if let (Some(actor), Some(target)) = (e.actor_id.as_deref(), e.target_id.as_deref()) {
                    if actor != role_id && target != role_id {
                        notices.push(format!("{} 与 {} 私聊（内容不可见）", actor, target));
                    }
                }
            }
        }
        public_messages.reverse();
        dialogue::follow_through(ctx, &public_messages, &mut resources);
        dialogue::orient(ctx, &mut public_messages, &mut visible);
        notices.sort();
        notices.dedup();

        // 天赋由 available_resources 提供当场摘要，避免将完整历史写入角色卡提示词。
        let mut prompt_card = character.clone();
        prompt_card.innate_talent = None;
        prompt_card.inborn_talent = None;
        prompt_card.personal_talent_ranks.clear();
        let mut memories: Vec<MemoryItem> = prompt_card.memories.drain(..).map(|entry| MemoryItem {
            round: 0,
            text: entry.as_str().or_else(|| entry["text"].as_str())
                .map(str::to_string).unwrap_or_else(|| entry.to_string()),
        }).collect();
        memories.extend(state.actors.recall(state, role_id));
        memories.extend(tactics::seen_actions(ctx));
        memories.extend(tactics::recent_actions(ctx));
        let mut fixed_spec = PromptSpec {
            data_dir: self.data_dir.clone(),
            system_prompt_version: system_version,
            call_type: Self::map_call_type(ctx.call_type),
            role_id: role_id.to_string(),
            character_card: prompt_card,
            visible_info: visible.join("\n"),
            memory_lines: Vec::new(),
            public_lines: Vec::new(),
            private_lines: Vec::new(),
            notice_lines: Vec::new(),
            legal_actions: legal_actions.clone(),
            available_resources: resources,
        };
        let mut trim_input = ContextInput {
            current_round: state.round,
            public_messages,
            private_messages,
            memories,
            events: Vec::new(),
            public_notices: notices,
        };
        let has_private = !trim_input.private_messages.is_empty() || !impressions.is_empty()
            || personal.is_some() || private_task.is_some();
        if serial {
            journal.fit(ctx, &mut fixed_spec, &mut trim_input);
        }
        let bundle = build_budgeted_prompt(fixed_spec, &trim_input, budget)?;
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
            timeout_seconds: self.gateway.config.timeout_seconds
                .min(state.constants.ai_budget.request_timeout_seconds)
                .min((state.ai_clock_remaining as u32).max(1)),
            request_id: format!("r{}-{}-{}-{}", state.round, role_id, ctx.call_type.as_str(), ctx.call_seq),
        };

        let output_spec = OutputSpec {
            call_type: Self::map_call_type(ctx.call_type),
            role_id: role_id.to_string(),
            alive: character.alive,
            can_act: character.alive,
            legal_action_ids: legal_actions.iter().map(|a| a.action_id.clone()).collect(),
            // 剧本用 action_id 固定效果和目标，引擎不执行模型自报的目标或参数。
            legal_targets: legal_actions.iter().map(|a| (a.action_id.clone(), Vec::new())).collect(),
            known_roles,
        };
        Ok((req, output_spec, bundle.system_prompt_version))
    }

    /// 单条公开 KeeperBeatPlayed → 角色 AI 的公开消息；main_god_only 的拒绝事件绝不入内。
    fn keeper_public_message(e: &EventEntry) -> Option<PublicMessage> {
        if e.event_type != "KeeperBeatPlayed" || e.visibility != "public" { return None; }
        let narration = e.payload["narration"].as_str()?;
        Some(PublicMessage {
            round: e.round_id,
            speaker: "KP".into(),
            body: match speaking::npc_target(e) {
                Some(to) => format!("（{}对{to}说）{narration}", e.payload["npc_name"].as_str()?),
                None => narration.to_string(),
            },
        })
    }
}

impl DecisionSource for AiDecisionSource {
    fn decide(&mut self, ctx: &RoleContext<'_>) -> Result<ScriptPayload, String> {
        if speaking::listening_only(ctx) { return Ok(ScriptPayload::Skip) }
        let (req, output_spec, _sys_ver) = self.build_request(ctx)?;
        if (ctx.call_type == CallType::PrivateReply && output_spec.known_roles.is_empty())
            || (ctx.call_type == CallType::Action && output_spec.legal_action_ids.is_empty())
        {
            return Ok(ScriptPayload::Skip);
        }
        let outcome = self.gateway.call(&req);
        if let Some(f) = outcome.failure {
            return Err(format!("{}: {}", f.category.as_str(), f.message));
        }
        if !outcome.truncated && speaking::silent(ctx, &outcome.response_text) {
            return Ok(ScriptPayload::Skip);
        }
        match validate_output(&outcome.response_text, &output_spec, outcome.truncated) {
            Ok(mut parsed) => {
                if let Some(c) = &parsed.communication {
                    if c.channel == CommunicationChannel::Public
                        && (speaking::waiting(ctx) || redundant_public(ctx, &c.body)) {
                        return Ok(ScriptPayload::Skip);
                    }
                    if let Some(reason) = dialogue::violation(ctx, c) {
                        return Ok(ScriptPayload::Malformed(reason.to_owned()));
                    }
                }
                // 行动意图会进入公开日志。回显敏感内容时只保留已经校验过的动作。
                if let Some(action) = &mut parsed.action {
                    if req.visibility == "private" && dialogue::echoes_private(ctx, &action.intent)
                    {
                        action.intent = format!("准备{}", action.action_id);
                    }
                }
                Ok(to_script_payload(ctx.call_type, ctx.character_id, parsed))
            }
            Err(e) if e.category == FailureCategory::ModelRefusal => Err(e.category.as_str().into()),
            Err(e) => Ok(ScriptPayload::Malformed(e.code)),
        }
    }

    fn decide_batch(&mut self, contexts: &[RoleContext<'_>], clock: &dyn RequestClock) -> Vec<DispatchResult> {
        contexts.iter().map(|ctx| self.dispatch(ctx, clock)).collect()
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
        if outcome.truncated { return Err("KP 回复已截断".into()) }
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

    /// KP 回应调用：队员发言后，KP 决定是否补话。解析失败按沉默处理，绝不阻塞回合。
    fn decide_keeper_respond(&mut self, ctx: &crate::keeper::KeeperContext)
        -> Result<Option<crate::keeper::KeeperRespond>, String> {
        let system_prompt = std::fs::read_to_string(self.data_dir.join("prompts").join("keeper_v1.md"))
            .map_err(|e| format!("读取 keeper_v1.md 失败：{e}"))?;
        let user_prompt = serde_json::to_string_pretty(ctx)
            .map_err(|e| format!("KP 回应上下文序列化失败：{e}"))?;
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
            request_id: format!("r{}-keeper-reply", ctx.round),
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
        let respond: crate::keeper::KeeperRespond = serde_json::from_str(json_text)
            .unwrap_or(crate::keeper::KeeperRespond::default());
        let mut respond = respond;
        respond.input_tokens = outcome.input_tokens;
        respond.output_tokens = outcome.output_tokens;
        Ok(Some(respond))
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
    fn role_gets_own_current_talent_without_raw_history_or_other_roles() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = maingodspace_core::schema::load_data_dir(&dir).unwrap();
        let mut state = EngineState::new(data.constants, data.rules, data.worlds[0].clone(), data.characters);
        let config = GatewayConfig::from_constants(&dir.join("constants.json")).unwrap();
        let source = AiDecisionSource::new(dir, config).unwrap();
        let scene = state.scene("R03").scene_id.clone();
        let talent = state.character_mut("R03").unwrap().innate_talent.as_mut().unwrap();
        talent.rallied.insert(scene);
        talent.rallied.insert("不应进入当前提示词的旧地点".into());
        let ctx = RoleContext {
            state: &state, character_id: "R03", call_type: CallType::Action,
            call_seq: 0, received_private: vec![], public_events: vec![],
        };
        let (req, _, _) = source.build_request(&ctx).unwrap();
        assert!(req.user_prompt.contains("神赐「定心」"));
        assert!(req.user_prompt.contains("个人天赋「相互照看」"));
        assert!(req.user_prompt.contains("准备支援"));
        for forbidden in ["不应进入当前提示词的旧地点", "见微知著", "一力破局", "innate_talent"] {
            assert!(!req.user_prompt.contains(forbidden));
        }
    }

    #[test]
    fn gift_fragment_is_private_to_its_holder_without_the_speakers_hidden_character_sheet() {
        use maingodspace_core::innate::InnateId;
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = maingodspace_core::schema::load_data_dir(&dir).unwrap();
        let world = data.worlds.into_iter().find(|w| w.world_id == "无光的灯塔").unwrap();
        let mut state = EngineState::new(data.constants, data.rules, world, data.characters);
        let config = GatewayConfig::from_constants(&dir.join("constants.json")).unwrap();
        let source = AiDecisionSource::new(dir, config).unwrap();
        state.character_mut("R01").unwrap().innate_talent =
            state.progression.innate.as_ref().unwrap().grant(InnateId::ItComposure);
        let other = state.character_mut("R02").unwrap();
        other.current_goal = "PRIVATE_GOAL_258".into();
        other.boundaries[0].refusal_behavior = "PRIVATE_BOUNDARY_258".into();
        other.motivation = "PRIVATE_IDENTITY_258".into();
        other.memories.push(json!("PRIVATE_MEMORY_258"));
        let mut log = EventBuilder::default();
        log.push("CommunicationSent", Some("R02"), None,
            json!({"kind":"public", "body":"一起去看看小艇。"}),
            "public", "program", state.round, "speech", state.save_seq);
        crate::insight::witness(&mut state, &mut log, "R02");
        let fragments = crate::insight::heard(&state, "R01");
        assert_eq!(fragments.len(), 1);
        let phrase = fragments[0].rsplit_once('「').unwrap().1.trim_end_matches('」');
        let before = state.to_snapshot();
        for role in ["R01", "R02", "R03"] {
            for kind in [CallType::Communication, CallType::Action] {
                let ctx = RoleContext::from_events(&state, role, kind, 0, &log.entries);
                let (req, _, _) = source.build_request(&ctx).unwrap();
                assert_eq!(req.user_prompt.contains(&fragments[0]), role == "R01");
                if role == "R01" {
                    assert_eq!(req.visibility, "private");
                    assert_eq!(req.user_prompt.matches(&fragments[0]).count(), 1);
                    let echo = format!("刚刚听到「{phrase}」");
                    assert!(dialogue::echoes_private(&ctx, &echo));
                    for channel in [CommunicationChannel::Public, CommunicationChannel::Private] {
                        let line = maingodspace_ai::output::CommunicationOutput {
                            target_id: (channel == CommunicationChannel::Private).then(|| "R03".into()),
                            channel, body: echo.clone(),
                        };
                        assert!(dialogue::violation(&ctx, &line).is_some());
                    }
                }
                if role != "R02" {
                    for secret in ["PRIVATE_GOAL_258", "PRIVATE_BOUNDARY_258", "PRIVATE_IDENTITY_258", "PRIVATE_MEMORY_258"] {
                        assert!(!req.user_prompt.contains(secret), "{role} 看到了 {secret}");
                    }
                }
            }
        }
        assert_eq!(state.to_snapshot(), before);
    }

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
