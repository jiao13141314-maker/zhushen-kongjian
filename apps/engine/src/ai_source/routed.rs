//! 桌面多模型调度。一个角色独占一个网关，只有失败的角色临时交给本地剧本。
//! 所有来源只提交意图，程序照常重验、排序、掷骰和结算。

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use maingodspace_ai::{AiGateway, GatewayConfig, ProviderKind, sol::{SolTransport, MODEL}};

use super::{tactics, AiDecisionSource};
use crate::command::{
    default_script_for_world, CallType, DecisionSource, FixtureDecisionSource, LocalDecision,
    RoleContext, ScriptPayload,
};
use crate::keeper::{KeeperChoice, KeeperContext};
use crate::schedule::{DispatchResult, RequestClock};

#[derive(Default)]
struct Backoff {
    failures: u32,
    retry_at: u32,
}

impl Backoff {
    fn extend(&mut self, round: u32) {
        self.failures = (self.failures + 1).min(4);
        self.retry_at = round.saturating_add(1 << self.failures);
    }

    /// 结构化输出格式错误只短暂暂停本阶段：最多隔 1 回合重试，不按指数关到 16 回合。
    fn extend_format(&mut self, round: u32) {
        self.failures = (self.failures + 1).min(1);
        self.retry_at = round.saturating_add(1 << self.failures);
    }

    fn failed(&mut self, round: u32, reason: &str) {
        if reason == "auth_failure" {
            // 该局使用固定凭据，重复发送同一个无效密钥没有意义。
            self.retry_at = u32::MAX;
        } else if matches!(reason, "network_error" | "rate_limited" | "request_timeout"
            | "source_error" | "late_response" | "model_refusal" | "structured_output_error")
        {
            self.extend(round);
        }
    }
}

/// 连续两次等待且没见到同场其他行动才切换。若恢复后仍然只等，依次间隔 2、4、8、16 回合探测。
/// 本地接管期间的进度不代表模型已恢复，不能据此把探测间隔归零。
#[derive(Default)]
struct Recovery {
    checked_round: u32,
    idle: u32,
    delay: Backoff,
    // 连载本有纯叙事回合。只有确实给过角色选择的回合才能计入连续空等。
    offered_round: Option<u32>,
}

impl Recovery {
    fn active(&mut self, ctx: &RoleContext<'_>) -> bool {
        let round = ctx.state.round;
        if self.checked_round != round && round > self.delay.retry_at {
            self.checked_round = round;
            let mut waited = false;
            let mut other_action = false;
            for e in ctx.public_events.iter().rev()
                .take_while(|e| e.round_id.saturating_add(1) >= round)
                .filter(|e| e.round_id < round)
            {
                if e.event_type == "CheckResolved" || (e.event_type == "WorldAdvanced"
                    && (e.payload["scene_to"].is_string() || e.payload["story_action"] == true))
                {
                    other_action = true;
                }
                if e.event_type != "ActionSubmitted" { continue }
                match e.payload["action_id"].as_str() {
                    Some("wait" | "observe") => waited = true,
                    Some(_) => other_action = true,
                    None => {}
                }
            }
            if crate::drama::serial(ctx.state) && self.offered_round != round.checked_sub(1) {
                waited = false;
            }
            if other_action {
                self.idle = 0;
                self.delay = Backoff::default();
            } else if waited {
                self.idle += 1;
            }
            // 证人在场的案件里，先让本人处理已经说出口的迟疑。提示只看本人的
            // 公开历史，读档后也能看到。给到追问与最后取舍各一次机会，避免直接代答。
            let grace = if crate::drama::local_cast(ctx.state) { 2 } else { 0 };
            if (waited && self.idle >= 2+grace) || stalled(ctx, 3+grace) {
                self.delay.extend(round);
            }
        }
        round < self.delay.retry_at
    }
}

pub struct RoutedAiSource {
    players: BTreeMap<String, AiDecisionSource>,
    // 创建新的角色网关，不得复制前任的会话、计数器、录制或退避状态。
    factory: Option<Box<dyn Fn(&str) -> Result<AiDecisionSource, String> + Send>>,
    keeper: Option<AiDecisionSource>,
    fallback: FixtureDecisionSource,
    backoff: BTreeMap<String, Backoff>,
    format_backoff: BTreeMap<(String, CallType), Backoff>,
    // 每人看到的地点和进展不同。不能让先被调度的人替隔壁房间决定是否接管。
    recovery: BTreeMap<String, Recovery>,
    keeper_backoff: Backoff,
}

impl RoutedAiSource {
    pub fn new(
        world_id: &str, players: BTreeMap<String, AiDecisionSource>, keeper: Option<AiDecisionSource>,
    ) -> Self {
        Self {
            players,
            factory: None,
            keeper,
            fallback: default_script_for_world(world_id),
            backoff: BTreeMap::new(),
            format_backoff: BTreeMap::new(),
            recovery: BTreeMap::new(),
            keeper_backoff: Backoff::default(),
        }
    }

    pub fn with_cast(
        world_id: &str, create: impl Fn(&str) -> Result<AiDecisionSource, String> + Send + 'static,
    ) -> Self {
        let mut route = Self::new(world_id, BTreeMap::new(), None);
        route.factory = Some(Box::new(create));
        route
    }

    /// 只在明确选用 Sol 的入口启用。主持仍由剧本担任，绝不借用轮回者的扮演席位。
    pub fn sol(data_dir: &Path, world_id: &str) -> Result<Self, String> {
        let transport = SolTransport::discover()?;
        let mut config = GatewayConfig::from_constants(&data_dir.join("constants.json"))?;
        config.provider = ProviderKind::Live;
        config.model_name = MODEL.into();
        config.api_key.clear();
        config.base_url.clear();
        config.recording_enabled = false;
        let data_dir = data_dir.to_owned();
        Ok(Self::with_cast(world_id, move |_| Ok(AiDecisionSource {
            data_dir: data_dir.clone(),
            gateway: AiGateway::new(config.clone(), Box::new(transport.clone()))?,
        })))
    }

    fn bind(&mut self, id: &str) {
        if self.players.contains_key(id) { return }
        if let Some(factory) = &self.factory {
            if let Ok(source) = factory(id) { self.players.insert(id.to_owned(), source); }
        }
    }

    fn local_payload(&mut self, ctx: &RoleContext<'_>) -> ScriptPayload {
        // 使用独立角色网关时，未收到该席位的原话就不代写公开台词或回信。
        // local_decision 仍记录故障来源，行动阶段独立按本人可执行选项接管。
        if ctx.call_type != CallType::Action && crate::drama::serial(ctx.state)
            && (self.factory.is_some() || self.players.contains_key(ctx.character_id))
        {
            return ScriptPayload::Skip;
        }
        if ctx.call_type == CallType::PrivateReply { return super::dialogue::local_reply(ctx) }
        if ctx.call_type == CallType::Action && crate::drama::serial(ctx.state) {
            return tactics::serial_fallback(ctx);
        }
        let payload = self.fallback.decide(ctx).unwrap_or(ScriptPayload::Skip);
        if let ScriptPayload::Action(intent) = &payload {
            let actor = ctx.character_id;
            if !ctx.state.scene(actor).legal_actions.iter().any(|a| {
                a.action_id == intent.action_id && tactics::available(ctx.state, actor, a)
            }) {
                return ScriptPayload::Skip;
            }
        }
        payload
    }
}

/// 只看本周目已经结算的公开事实。重复拿同一线索、在两个房间往返、重复观察都不是新进展。
/// 即使意图不同，连续三个完整回合没有新进展也触发一次恢复，不设置世界总回合上限。
fn stalled(ctx: &RoleContext<'_>, window:u32) -> bool {
    if ctx.state.round <= window { return false }
    let since = ctx.state.round - window;
    let mut rooms = BTreeSet::from([ctx.state.world.starting_scene_id.as_str()]);
    let mut clues = BTreeSet::new();
    let mut facts = BTreeSet::new();
    let mut tasks = BTreeSet::new();
    let mut rounds = 0;
    for event in &ctx.public_events {
        let p = &event.payload;
        let recent = event.round_id >= since;
        let advanced = match event.event_type.as_str() {
            "WorldAdvanced" => {
                if recent && event.round_id < ctx.state.round && p["broadcast"].is_array()
                    && event.actor_id.as_deref() == Some(ctx.character_id) {
                    rounds += 1;
                }
                p["scene_to"].as_str().is_some_and(|id| rooms.insert(id))
                    || p["story_action"] == true && p["action_id"].as_str()
                        .is_some_and(|id| tasks.insert((p["scene_id"].as_str(), id)))
            }
            "WorldFactChanged" => {
                if let Some(id) = p["clue_id"].as_str() {
                    clues.insert(id)
                } else if let (Some(scene), Some(id)) = (p["scene_id"].as_str(), p["fact_id"].as_str()) {
                    facts.insert((scene, id, p["new"].to_string()))
                } else {
                    false
                }
            }
            "KeeperBeatPlayed" | "EnemyDefeated" | "ItemGranted" => true,
            "EnemyDamaged" => p["damage"].as_i64().is_some_and(|n| n > 0),
            _ => false,
        };
        if recent && advanced { return false }
    }
    rounds >= window
}

impl DecisionSource for RoutedAiSource {
    fn finish_round(&mut self, state: &crate::state::EngineState) {
        let available = |id: &str| state.character(id).is_none_or(crate::party::available);
        self.players.retain(|id, _| available(id));
        self.backoff.retain(|id, _| available(id));
        self.format_backoff.retain(|(id, _), _| available(id));
        self.recovery.retain(|id, _| available(id));
    }

    fn has_role_choices(&self) -> bool { self.factory.is_some() }

    fn choose_roles(&mut self, questions: &[super::RoleQuestion]) -> Vec<super::RoleAnswer> {
        if !self.has_role_choices() { return Vec::new() }
        for q in questions { self.bind(q.actor()); }
        let mut slots: BTreeMap<_, _> = self.players.iter_mut()
            .map(|(id, source)| (id.as_str(), source)).collect();
        let answers: Vec<_> = std::thread::scope(|scope| {
            let calls = questions.iter().map(|q| {
                let id = q.actor();
                if self.backoff.get(id).is_some_and(|b| b.retry_at > q.round()) {
                    return Err("provider_backoff");
                }
                let source = slots.remove(id).ok_or("provider_unconfigured")?;
                std::thread::Builder::new().spawn_scoped(scope, move || q.ask(&mut source.gateway))
                    .map_err(|_| "source_error")
            }).collect::<Vec<_>>();
            calls.into_iter().map(|job| match job {
                Ok(j) => j.join().unwrap_or_else(|_| super::RoleAnswer::skipped("source_error")),
                Err(reason) => super::RoleAnswer::skipped(reason),
            }).collect()
        });
        for (q, a) in questions.iter().zip(&answers) {
            if !a.sent { continue }
            if let Some(why) = a.failure {
                self.backoff.entry(q.actor().into()).or_default().failed(q.round(), why);
            } else {
                self.backoff.remove(q.actor());
            }
        }
        answers
    }

    fn local_decision(&mut self, ctx: &RoleContext<'_>, failure: Option<&'static str>) -> Option<LocalDecision> {
        let id = ctx.character_id;
        if !ctx.state.in_lineup(id) || !ctx.state.character(id).is_some_and(crate::party::available) {
            return Some(LocalDecision { reason: "character_incapable", payload: ScriptPayload::Skip });
        }
        self.bind(id);
        let reason = if let Some(reason) = failure {
            if reason == "structured_output_error" {
                // 仅短暂暂停出错阶段（最多隔 1 回合）。通讯格式出错时，仍允许同一角色独立提交合法行动。
                self.format_backoff.entry((id.into(), ctx.call_type)).or_default().extend_format(ctx.state.round);
            } else {
                self.backoff.entry(id.into()).or_default().failed(ctx.state.round, reason);
            }
            reason
        } else if !self.players.contains_key(id) {
            "provider_unconfigured"
        } else if self.backoff.get(id).is_some_and(|b| b.retry_at > ctx.state.round)
            || self.format_backoff.get(&(id.to_string(), ctx.call_type))
                .is_some_and(|b| b.retry_at > ctx.state.round)
        {
            "provider_backoff"
        } else if self.recovery.entry(id.into()).or_default().active(ctx) {
            "no_progress"
        } else if ctx.call_type == CallType::Action && crate::ensemble::script(ctx.state).is_some()
            && !ctx.state.scene(id).legal_actions.iter().any(|a|
                !matches!(a.action_id.as_str(), "wait" | "observe") && tactics::available(ctx.state, id, a))
        {
            // 部分回合只演旁白。在没有可交互选项时，不为一次无意义的等待付费。
            "no_interaction"
        } else {
            if ctx.call_type == CallType::Action && crate::drama::serial(ctx.state) {
                self.recovery.entry(id.into()).or_default().offered_round = Some(ctx.state.round);
            }
            return None;
        };
        Some(LocalDecision { reason, payload: self.local_payload(ctx) })
    }

    fn decide(&mut self, ctx: &RoleContext<'_>) -> Result<ScriptPayload, String> {
        if let Some(local) = self.local_decision(ctx, None) {
            return Ok(local.payload);
        }
        self.players.get_mut(ctx.character_id).ok_or("provider_unconfigured")?.decide(ctx)
    }

    fn decide_batch(&mut self, contexts: &[RoleContext<'_>], clock: &dyn RequestClock) -> Vec<DispatchResult> {
        for ctx in contexts {
            if ctx.state.in_lineup(ctx.character_id) && ctx.state.character(ctx.character_id).is_some_and(crate::party::available) {
                self.bind(ctx.character_id);
            }
        }
        // 上层已经预检并预占全批额度。每个网关只移交给一个工作线程，收集时严格保持输入次序。
        let mut slots: BTreeMap<_, _> = self.players.iter_mut()
            .map(|(id, source)| (id.as_str(), source)).collect();
        let results: Vec<_> = std::thread::scope(|scope| {
            let jobs: Vec<_> = contexts.iter().map(|ctx| {
                let started = clock.now_ms();
                let handle = slots.remove(ctx.character_id).and_then(|source| {
                    std::thread::Builder::new().spawn_scoped(scope, move || source.dispatch(ctx, clock)).ok()
                });
                (ctx, started, handle)
            }).collect();
            jobs.into_iter().map(|(ctx, started, handle)| {
                handle.and_then(|job| job.join().ok()).unwrap_or_else(|| DispatchResult {
                    role_id: ctx.character_id.into(),
                    call_seq: ctx.call_seq,
                    request_id: format!("req-r{}-{}-{}-s{}", ctx.state.round, ctx.call_type.as_str(),
                        ctx.character_id, ctx.call_seq),
                    outcome: Err("source_error".into()),
                    dispatched_at_ms: started,
                    arrived_at_ms: clock.now_ms(),
                    input_tokens: 0,
                    output_tokens: 0,
                    timed_out: false,
                })
            }).collect()
        });
        for (result, ctx) in results.iter().zip(contexts) {
            if result.outcome.as_ref().is_ok_and(|p| !matches!(p, ScriptPayload::Malformed(_))) {
                self.backoff.remove(&result.role_id);
                self.format_backoff.remove(&(result.role_id.clone(), ctx.call_type));
            }
        }
        results
    }

    fn decide_keeper(&mut self, ctx: &KeeperContext) -> Result<Option<KeeperChoice>, String> {
        let Some(keeper) = &mut self.keeper else { return Ok(None) };
        if ctx.round < self.keeper_backoff.retry_at { return Ok(None) }
        let result = keeper.decide_keeper(ctx);
        match &result {
            Err(e) => self.keeper_backoff.failed(ctx.round, e.split(':').next().unwrap_or_default()),
            Ok(_) => self.keeper_backoff = Backoff::default(),
        }
        result
    }

    fn decide_keeper_respond(&mut self, ctx: &KeeperContext)
        -> Result<Option<crate::keeper::KeeperRespond>, String> {
        let Some(keeper) = &mut self.keeper else { return Ok(None) };
        let result = keeper.decide_keeper_respond(ctx);
        match &result {
            Err(_) => { /* 回应失败按沉默处理，不进 KP 主通道的退避 */ }
            Ok(_) => {}
        }
        result
    }

    fn map_action(&mut self, state: &crate::state::EngineState, character_id: &str, intent_text: &str)
        -> Option<String> {
        self.players.get_mut(character_id)?.map_action_intent(state, character_id, intent_text)
    }
}
