// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 指令与校验（规格 5.1 / 5.3 / 6.3 / 7.2 / 9.2 白名单 / 验收 6 / 7 / 23 / 46）。
//! AI 只提交意图；结果声明一律剥离，客观状态只由 Engine + Core 裁定。

use std::collections::BTreeMap;

use maingodspace_core::model::{ActionDef, EventEntry, Severity};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::schedule::{DispatchResult, RequestClock};
use crate::state::EngineState;
use crate::keeper::{KeeperChoice, KeeperContext, KeeperRespond};

mod perception;

/// 连载本的耳语与公开交谈一样受房间限制。跨屋可听见的声音由现场事件单独播出。
pub(crate) fn can_whisper(state: &EngineState, from: &str, to: &str) -> bool {
    !crate::drama::serial(state) || (from != to && state.in_lineup(from) && state.in_lineup(to)
        && state.scene_by_character.get(from).is_some_and(|room|
            state.scene_by_character.get(to) == Some(room)))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CallType {
    Communication,
    PrivateReply,
    Action,
}

impl CallType {
    pub fn as_str(self) -> &'static str {
        match self {
            CallType::Communication => "communication",
            CallType::PrivateReply => "private_reply",
            CallType::Action => "action",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommunicationIntent {
    pub character_id: String,
    pub kind: CommunicationKind,
    pub target_id: Option<String>,
    pub body: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommunicationKind {
    Public,
    Private,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplyIntent {
    pub character_id: String,
    pub to_character_id: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionIntent {
    pub character_id: String,
    pub action_id: String,
    pub target: Option<String>,
    pub intent_text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScriptPayload {
    Communication(CommunicationIntent),
    Reply(Option<ReplyIntent>),
    Action(ActionIntent),
    /// 模拟非法输出，触发 6.3 有限纠错。
    Malformed(String),
    /// 本阶段放弃调用（不计入 logical_calls，但已发生的请求计入 request_attempts）。
    Skip,
}

/// 7.2 结构化私聊投递：记录原发送者，便于回应校验与「已读未回应」留痕。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReceivedPrivate {
    pub from_character_id: String,
    pub body: String,
}

pub struct RoleContext<'a> {
    pub state: &'a EngineState,
    pub character_id: &'a str,
    pub call_type: CallType,
    pub call_seq: u32,
    /// 仅本回合本人参与的私聊事件，保留发起、回应的方向和原文（7.2 / 7.3）。
    pub received_private: Vec<&'a EventEntry>,
    /// 已固化且本人当时在场的公开事件。全局审计、角色底线和当拍未结算动作不进入此处。
    pub public_events: Vec<&'a EventEntry>,
}

impl<'a> RoleContext<'a> {
    /// cycle 必须从最近一次选本处截断。私聊原文与公开事件隔离，不能按回合号跨周目拼接。
    pub fn from_events(
        state: &'a EngineState, character_id: &'a str, call_type: CallType, call_seq: u32,
        cycle: &'a [EventEntry],
    ) -> Self {
        let cycle = &cycle[cycle.iter().rposition(|e| e.event_type == "CycleStarted").map_or(0, |i| i + 1)..];
        let mut received_private = cycle.iter().rev()
            .take_while(|e| e.round_id == state.round)
            .filter(|e| e.visibility == "private" && e.event_type == "CommunicationSent"
                && matches!(e.payload["kind"].as_str(), Some("private" | "private_reply"))
                && e.actor_id.as_deref().zip(e.target_id.as_deref())
                    .is_some_and(|(from, to)| can_whisper(state, from, to))
                && (e.actor_id.as_deref() == Some(character_id)
                    || e.target_id.as_deref() == Some(character_id)))
            .collect::<Vec<_>>();
        received_private.reverse();
        Self {
            state, character_id, call_type, call_seq, received_private,
            public_events: perception::witnessed(state, character_id, cycle),
        }
    }
}

/// 只有显式支持本地接管的来源才能返回此项。它不占用网络请求和纠错额度。
pub struct LocalDecision {
    pub reason: &'static str,
    pub payload: ScriptPayload,
}

/// 决策源接口：P3 使用确定性 fixture 脚本，P4 接入 packages/ai 的 live / fixture 双 provider。
/// P5 增加 decide_batch：阶段内所有角色请求并发发出，默认实现保持串行兼容。
pub trait DecisionSource {
    fn decide(&mut self, ctx: &RoleContext<'_>) -> Result<ScriptPayload, String>;

    /// 行动意图映射：模型的自由意图映射到该角色当前场景的合法动作 id。
    /// 默认不支持（返回 None），走原有拒绝/重试流程。
    fn map_action(&mut self, _state: &EngineState, _character_id: &str, _intent_text: &str)
        -> Option<String> { None }

    /// 本轮救援全部裁定后释放已死亡角色的临时连接与失败计数。
    fn finish_round(&mut self, _state: &EngineState) {}

    /// 专属剧本在程序提供的有限选项内密封决策。旧脚本与普通录制不额外请求模型。
    fn has_role_choices(&self) -> bool { false }
    fn choose_roles(&mut self, _questions: &[crate::ai_source::RoleQuestion])
        -> Vec<crate::ai_source::RoleAnswer> { Vec::new() }

    /// 预检时 failure 为空，超时、预算用尽或纠错失败时为固定错误类别。
    /// 默认不接管，保留严格 fixture 的未命中和回放语义。
    fn local_decision(
        &mut self, _ctx: &RoleContext<'_>, _failure: Option<&'static str>,
    ) -> Option<LocalDecision> {
        None
    }

    fn decide_batch(
        &mut self,
        contexts: &[RoleContext<'_>],
        clock: &dyn RequestClock,
    ) -> Vec<DispatchResult> {
        contexts
            .iter()
            .map(|ctx| {
                let dispatched_at_ms = clock.now_ms();
                let outcome = self.decide(ctx);
                let arrived_at_ms = clock.now_ms();
                DispatchResult {
                    role_id: ctx.character_id.to_string(),
                    call_seq: ctx.call_seq,
                    request_id: format!(
                        "req-r{}-{}-{}-s{}",
                        ctx.state.round,
                        ctx.call_type.as_str(),
                        ctx.character_id,
                        ctx.call_seq
                    ),
                    outcome,
                    dispatched_at_ms,
                    arrived_at_ms,
                    input_tokens: 0,
                    output_tokens: 0,
                    timed_out: false,
                }
            })
            .collect()
    }

    /// D-027：可选 KP 舞台。None = 这个世界不启用 AI-KP（或来源不支持）。
    fn decide_keeper(&mut self, _ctx: &KeeperContext) -> Result<Option<KeeperChoice>, String> {
        Ok(None)
    }

    /// KP 回应调用：队员发言后 KP 决定是否补话。默认沉默。
    fn decide_keeper_respond(&mut self, _ctx: &KeeperContext)
        -> Result<Option<KeeperRespond>, String> {
        Ok(None)
    }
}

/// 4.1.2 / 9.2 / 验收 35：absolute 底线强校验结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoundaryDecision {
    Allow,
    /// 例外按配置生效，必须写入日志（调用方负责写 BoundaryViolation）。
    AllowByException { boundary_id: String, exception: String },
    Reject { boundary_id: String, reason: String },
}

/// 4.1.2 / 9.2 / 验收 35：absolute 底线强校验（仅硬拦截 absolute，strong/soft 留给 AI 权衡）。
/// 基于结构化字段与动作标签，不做自然语言模糊匹配。
pub fn validate_boundary(state: &EngineState, actor: &str, action: &ActionDef) -> BoundaryDecision {
    let character = match state.character(actor) {
        Some(c) => c,
        None => return BoundaryDecision::Allow,
    };
    for boundary in &character.boundaries {
        if boundary.severity != Severity::Absolute || boundary.forbidden_action != action.action_id {
            continue;
        }
        if boundary_exception_applies(state, actor, boundary.exception.as_deref()) {
            return BoundaryDecision::AllowByException {
                boundary_id: boundary.boundary_id.clone(),
                exception: boundary.exception.clone().unwrap_or_default(),
            };
        }
        if boundary_trigger_applies(state, actor, &boundary.trigger) {
            return BoundaryDecision::Reject {
                boundary_id: boundary.boundary_id.clone(),
                reason: boundary.refusal_behavior.clone(),
            };
        }
    }
    BoundaryDecision::Allow
}

/// trigger 的声明式判定：只认结构化场景事实/动作标签，不解析自由文本长段。
fn boundary_trigger_applies(state: &EngineState, actor: &str, trigger: &str) -> bool {
    if trigger.contains("forbidden_sign") {
        let scene = state.scene(actor);
        return scene.facts.iter().any(|f| {
            f.fact_type == "forbidden_sign"
                && state.fact_value(&scene.scene_id, &f.fact_type)
                    == Some(&Value::Bool(true))
        });
    }
    // 触发条件直接绑定 forbidden_action 时，动作 ID 命中即触发。
    trigger.contains("禁止入内") || trigger.contains("forbidden_action")
}

/// exception 按配置生效并留痕（由调用方写 BoundaryViolation 事件）。
fn boundary_exception_applies(
    state: &EngineState,
    actor: &str,
    exception: Option<&str>,
) -> bool {
    let Some(exception) = exception else { return false };
    if exception.contains("all_alive") {
        return state.alive_character_ids().len() == state.active_characters().count();
    }
    if let Some(fact) = exception.strip_prefix("fact:") {
        let scene = state.scene(actor);
        let (fact_id, expected) = fact.split_once('=').unwrap_or((fact, "true"));
        let expected_value = if expected == "true" {
            Value::Bool(true)
        } else if expected == "false" {
            Value::Bool(false)
        } else {
            Value::String(expected.to_string())
        };
        return state.fact_value(&scene.scene_id, fact_id) == Some(&expected_value);
    }
    false
}

/// 按 (round, character_id, call_type, call_seq) 精确索引的确定性决策源。
/// default_skip=true 时，未脚本化的调用干净放弃（用于完整跑完一局）；
/// false 时未命中即报错（用于严格校验 fixture 覆盖面）。
#[derive(Debug, Clone, Default)]
pub struct FixtureDecisionSource {
    /// 首发两本在没有显式测试指令时，根据现场和队伍选择下一步。
    pub use_classic_plan: bool,
    pub entries: BTreeMap<(u32, String, CallType, u32), ScriptPayload>,
    pub default_skip: bool,
    /// D-027：可按 round script 一个 KP 选哪个 beat；没写的 round 返回 None。
    pub keeper_choices: BTreeMap<u32, KeeperChoice>,
}

impl FixtureDecisionSource {
    pub fn insert(&mut self, round: u32, character_id: &str, call_type: CallType, call_seq: u32, payload: ScriptPayload) {
        self.entries.insert((round, character_id.to_string(), call_type, call_seq), payload);
    }

    pub fn with_default_skip(mut self) -> Self {
        self.default_skip = true;
        self
    }

    pub fn insert_keeper(&mut self, round: u32, choice: KeeperChoice) {
        self.keeper_choices.insert(round, choice);
    }
}

impl DecisionSource for FixtureDecisionSource {
    fn decide(&mut self, ctx: &RoleContext<'_>) -> Result<ScriptPayload, String> {
        match self.entries
            .get(&(ctx.state.round, ctx.character_id.to_string(), ctx.call_type, ctx.call_seq))
            .cloned() {
            Some(payload) => Ok(payload),
            None if self.use_classic_plan && !crate::drama::serial(ctx.state) => Ok(crate::classic::perform(ctx)),
            None if self.default_skip => Ok(match crate::ensemble::script(ctx.state) {
                Some(script) => crate::ensemble::perform(ctx, script),
                None => ScriptPayload::Skip,
            }),
            None => Err(format!("fixture 未命中：round={} role={} call_type={} seq={}",
                ctx.state.round, ctx.character_id, ctx.call_type.as_str(), ctx.call_seq)),
        }
    }

    fn decide_keeper(&mut self, ctx: &KeeperContext) -> Result<Option<KeeperChoice>, String> {
        Ok(self.keeper_choices.get(&ctx.round).cloned())
    }
}

/// 5.3 / 验收 7：剥离 AI 文本中的未经裁定结果声明，只保留合法意图。
pub fn strip_result_claims(text: &str) -> String {
    filter_claims(text, false)
}

/// 所有剧本保留称呼和问句的原始标点。结果声明仍逐段剔除。
pub(crate) fn role_line(_state: &EngineState, text: &str) -> String {
    filter_claims(text, true)
}

fn filter_claims(text: &str, preserve_punctuation: bool) -> String {
    let banned = [
        "我成功打开", "门已打开", "成功撬开", "检定成功", "我获得了", "拿到物品",
        "我击中了", "造成伤害", "已经死亡", "他死了", "她死了", "我宣布成功",
    ];
    if preserve_punctuation && !banned.iter().any(|b| text.contains(b)) {
        return text.trim().to_owned();
    }
    text.split(['。', '！', '.', '!', '，', ',', '；', ';'])
        .filter(|seg| !banned.iter().any(|b| seg.contains(b)))
        .map(str::trim)
        .filter(|seg| !seg.is_empty())
        .collect::<Vec<_>>()
        .join("。")
}

pub(crate) fn can_offer_action(state: &EngineState, actor: &str, action: &ActionDef) -> bool {
    if !crate::ensemble::available(state, actor, action)
        || matches!(validate_boundary(state, actor, action), BoundaryDecision::Reject { .. })
    {
        return false;
    }
    let scene = state.scene(actor);
    // 场上有存活敌人时禁止离场：战斗没打完就不能推进到下一个场景。
    if action.success_effects.iter().any(|e| e.starts_with("scene:"))
        && scene_has_living_enemy(state, &scene.scene_id)
    {
        return false;
    }
    // 部分旧动作没有显式 exit_unlocked / enemy_alive，实际效果仍要求出口和目标有效。
    action.success_effects.iter().all(|effect| {
        if let Some(to) = effect.strip_prefix("scene:") {
            return scene.exits.iter().any(|e| e.to_scene_id == to
                && e.via_action_id == action.action_id && !e.locked);
        }
        if let Some(enemy_id) = effect.strip_prefix("strike:") {
            return state.combat_catalog.enemies.iter().any(|enemy| {
                enemy.world_id == state.world.world_id && enemy.scene_id == scene.scene_id
                    && enemy.enemy_id == enemy_id && crate::combat::enemy_engaged(state, enemy_id)
            });
        }
        true
    })
}

/// 分工是引擎按公开岗位和能力给出的建议。不得依据同伴的私人底线或尚未提交的选择改派。
/// 每人是否接受该建议，由本人的合法动作、意愿与执行阶段的重验决定。
pub(crate) fn assigned_lead<'a>(
    state: &'a EngineState, room: &str, action: &ActionDef, busy: &[&str],
) -> Option<&'a str> {
    state.active_characters().filter(|c| {
        crate::party::available(c) && !busy.contains(&c.id.as_str()) && state.scene(&c.id).scene_id == room
            && action.allowed_roles.iter().any(|id| id == "all" || id == &c.id)
    }).max_by_key(|c| (
        c.attributes.get(action.effective_check_attr()),
        c.skills.values().max().copied().unwrap_or(0),
        c.status.hp,
    )).map(|c| c.id.as_str())
}

/// 5.1 / 验收 6：action_id 必须属于当前场景合法动作集，且角色存活、有权限。
pub fn validate_action(state: &EngineState, intent: &ActionIntent) -> Result<ActionDef, String> {
    let character = state.character(&intent.character_id)
        .ok_or_else(|| format!("角色 {} 不存在", intent.character_id))?;
    if !character.alive {
        return Err(format!("角色 {} 已死亡，不能提交行动", intent.character_id));
    }
    if !state.in_lineup(&intent.character_id) {
        return Err(format!("角色 {} 未出战，不能提交行动", intent.character_id));
    }
    let scene = state.scene(&intent.character_id);
    let action = scene.legal_actions.iter()
        .find(|a| a.action_id == intent.action_id)
        .ok_or_else(|| format!("action_id {} 不在场景 {} 合法动作集内", intent.action_id, scene.scene_id))?;
    let role_allowed = action.allowed_roles.iter().any(|r| r == "all" || r == &intent.character_id);
    if !role_allowed {
        return Err(format!("角色 {} 无权执行 {}", intent.character_id, intent.action_id));
    }
    Ok(action.clone())
}

/// 该场景是否有尚未击倒的敌人（跨场景共享血量，以引擎进度为准）。
pub(crate) fn scene_has_living_enemy(state: &EngineState, scene_id: &str) -> bool {
    state.combat_catalog.enemies.iter().any(|enemy|
        enemy.world_id == state.world.world_id
            && enemy.scene_id == scene_id
            && crate::combat::enemy_engaged(state, &enemy.enemy_id))
}

/// 5.6 / 验收 36：结算时重验动态前置条件；前序行动改变状态后失效条件不得强行沿用。
pub fn check_preconditions(state: &EngineState, action: &ActionDef, actor: &str) -> Result<(), String> {
    if crate::drama::local_cast(state) && crate::night_shift::active(state)
        && action.success_effects.iter().filter_map(|v| v.strip_prefix("night:报:"))
            .any(|target| !crate::night_shift::can_identify(state, actor, target))
    {
        return Err("没有在这里亲眼见到要指认的人".into());
    }
    let scene_id = state.scene_by_character.get(actor).cloned().unwrap_or_default();
    for cond in &action.preconditions {
        let ok = if cond == "target_in_scene" {
            let scene = state.scene(actor);
            let target = action.target_type.as_str();
            scene.interactables.iter().any(|i| i.contains(target)) || !scene.interactables.is_empty()
        } else if let Some(to_scene) = cond.strip_prefix("exit_unlocked:") {
            state.scene(actor).exits.iter().any(|e| e.to_scene_id == to_scene && !e.locked)
        } else if let Some(fact_type) = cond.strip_prefix("target:") {
            state.fact_value(&scene_id, fact_type).is_some()
        } else if let Some(spec) = cond.strip_prefix("fact:") {
            let (fact_type, expected) = spec.split_once('=').unwrap_or((spec, ""));
            let expected_value: Value = match expected {
                "true" => Value::Bool(true),
                "false" => Value::Bool(false),
                _ => expected.parse::<i64>().map(Value::from).unwrap_or_else(|_| Value::String(expected.to_string())),
            };
            state.fact_value(&scene_id, fact_type) == Some(&expected_value)
        } else if let Some(item_id) = cond.strip_prefix("item:") {
            state.world.rewards.get("items").and_then(|v| v.as_array())
                .is_some_and(|arr| arr.iter().any(|v| v.as_str() == Some(item_id)))
        } else if cond.starts_with("clue:") || cond.starts_with("missing_clue:")
            || cond.starts_with("keeper_beat:") || cond.starts_with("enemy_defeated:")
            || cond.starts_with("enemy_alive:") || cond.starts_with("enemy_wounded:")
            || cond.starts_with("enemy_fled:")
            || cond.starts_with("missing_beat:") || cond.starts_with("round_gte:")
            || cond.starts_with("at_least:") || cond.starts_with("below:")
            || cond.starts_with("night:") || cond.starts_with("all_here:") || cond.starts_with("round_lt:") || cond.starts_with("any:") || cond.starts_with("elapsed:")
        {
            crate::keeper::condition_holds(state, cond)
        } else {
            return Err(format!("未知前置条件 {}", cond));
        };
        if !ok {
            return Err(format!("动态前置条件 {} 不满足（角色 {} / 动作 {}）", cond, actor, action.action_id));
        }
    }
    Ok(())
}

/// 7.2 / 验收 28：通讯阶段校验（私聊目标须存活且非本人，每人最多 1 次主动发起）。
pub fn validate_communication(
    state: &EngineState,
    intent: &CommunicationIntent,
    initiated: &std::collections::BTreeSet<String>,
) -> Result<(), String> {
    if !state.in_lineup(&intent.character_id) || !state.character(&intent.character_id).is_some_and(|c| c.alive) {
        return Err("只有存活的出战角色可以发起通讯".into());
    }
    if initiated.contains(&intent.character_id) {
        return Err("每角色每回合最多主动发起 1 次通讯".into());
    }
    if intent.kind == CommunicationKind::Private {
        let target = intent.target_id.as_deref().unwrap_or("");
        if target == intent.character_id || !state.in_lineup(target)
            || !state.character(target).is_some_and(|c| c.alive) {
            return Err(format!("私聊目标 {} 非法", target));
        }
        if !can_whisper(state, &intent.character_id, target) {
            return Err("只能与同一现场的队友私聊".into());
        }
    } else if intent.target_id.is_some() {
        return Err("公开通讯不得指定私聊目标".into());
    }
    Ok(())
}

/// 7.2 / 验收 29：私聊回应最多 1 次，仅针对本回合已收到的有效私聊。
pub fn validate_reply(
    state: &EngineState,
    intent: &ReplyIntent,
    received_from_initiator: &std::collections::BTreeSet<String>,
    replied: &std::collections::BTreeSet<String>,
) -> Result<(), String> {
    if replied.contains(&intent.character_id) {
        return Err("每角色每回合最多私聊回应 1 次".into());
    }
    if !received_from_initiator.contains(&intent.to_character_id) {
        return Err("回应只能针对本回合已收到的有效私聊".into());
    }
    if intent.character_id == intent.to_character_id
        || !state.in_lineup(&intent.character_id) || !state.in_lineup(&intent.to_character_id)
        || !state.character(&intent.character_id).is_some_and(|c| c.alive)
        || !state.character(&intent.to_character_id).is_some_and(|c| c.alive) {
        return Err("私聊双方须为不同的存活出战角色".into());
    }
    if !can_whisper(state, &intent.character_id, &intent.to_character_id) {
        return Err("只能回复同一现场的队友".into());
    }
    Ok(())
}

/// 9.2 / 验收 46：改写事实白名单——只认 mutable:true 字段；
/// objectives、他人 HP、未发现事实一律拒绝。
pub fn validate_rewrite_fact(state: &EngineState, actor: &str, fact_id: &str, value: &Value) -> Result<(), String> {
    if fact_id.starts_with("objective") || fact_id.contains("hp") || fact_id.contains("objectives") {
        return Err(format!("改写事实被拒：{} 不在可改写白名单（objectives / 他人 HP 不可改）", fact_id));
    }
    let scene_id = state.scene_by_character.get(actor).cloned().unwrap_or_default();
    let found = state.world.scenes.iter()
        .find(|s| s.scene_id == scene_id)
        .and_then(|s| s.facts.iter().find(|f| f.fact_id == fact_id || f.fact_type == fact_id));
    match found {
        Some(f) => {
            if !f.mutable {
                return Err(format!("改写事实被拒：{} 为不可变事实", fact_id));
            }
            let discoverable = f.visible_to.iter().any(|v| v == "all" || v == actor)
                || f.discovered_by.iter().any(|d| d == actor);
            if !discoverable {
                return Err(format!("改写事实被拒：{} 对 {} 尚未发现", fact_id, actor));
            }
            if !f.allowed_values.contains(value) {
                return Err(format!("改写事实被拒：值 {} 不在 allowed_values 内", value));
            }
            Ok(())
        }
        None => Err(format!("改写事实被拒：当前场景不存在事实 {}", fact_id)),
    }
}

/// W01 默认确定性脚本：覆盖公开通讯、私聊与回应、PRIVATE_SECRET_92831、检定、同门冲突与动态重验。
pub fn default_w01_script() -> FixtureDecisionSource {
    let mut src = FixtureDecisionSource::default();
    let comm = |role: &str, kind: CommunicationKind, target: Option<&str>, body: &str| {
        ScriptPayload::Communication(CommunicationIntent {
            character_id: role.into(), kind, target_id: target.map(str::to_string), body: body.into(),
        })
    };
    let act = |role: &str, action_id: &str, intent_text: &str| {
        ScriptPayload::Action(ActionIntent {
            character_id: role.into(), action_id: action_id.into(), target: None, intent_text: intent_text.into(),
        })
    };

    // 第 1 回合：公开通讯 + 私聊 + 回应；行动阶段在通讯固化后开始。
    src.insert(1, "R01", CallType::Communication, 0, comm("R01", CommunicationKind::Public, None, "先勘查大厅平面图"));
    src.insert(1, "R02", CallType::Communication, 0, comm("R02", CommunicationKind::Private, Some("R03"), "走廊有拖拽痕迹 PRIVATE_SECRET_92831，一起去看看"));
    src.insert(1, "R03", CallType::Communication, 0, ScriptPayload::Malformed("bad-output".into()));
    src.insert(1, "R03", CallType::Communication, 1, ScriptPayload::Skip);
    src.insert(1, "R03", CallType::PrivateReply, 0, ScriptPayload::Reply(Some(ReplyIntent {
        character_id: "R03".into(), to_character_id: "R02".into(), body: "收到，我先观察一下".into(),
    })));
    src.insert(1, "R01", CallType::Action, 0, act("R01", "move_to_corridor", "我穿过铁门前往走廊"));
    src.insert(1, "R02", CallType::Action, 0, act("R02", "move_to_corridor", "我穿过铁门前往走廊"));
    src.insert(1, "R03", CallType::Action, 0, act("R03", "move_to_corridor", "我跟着穿过铁门前往走廊"));

    // 第 2 回合：R02 撬门（acquire 优先）→ R01 在同一回合随后进入库房（动态前置条件重验）。
    // R03 的 absolute 底线 R03-B01 禁止进入 forbidden_sign 区域，因此由 R01 进入库房。
    src.insert(2, "R01", CallType::Action, 0, act("R01", "enter_forbidden_area", "我进入禁止入内区域"));
    src.insert(2, "R02", CallType::Action, 0, act("R02", "force_door", "我撬开库房门，我成功打开了门"));
    src.insert(2, "R03", CallType::Action, 0, act("R03", "wait", "我守住走廊并提醒同伴"));

    // 第 3～4 回合：R02 进入库房；R01 已在库房，负责取走对讲机。
    src.insert(3, "R01", CallType::Action, 0, act("R01", "wait", "我守住走廊"));
    src.insert(3, "R02", CallType::Action, 0, act("R02", "enter_forbidden_area", "我进入库房"));
    src.insert(3, "R03", CallType::Action, 0, act("R03", "wait", "我守住走廊"));
    src.insert(4, "R01", CallType::Action, 0, act("R01", "take_radio", "我取走对讲机"));
    src.insert(4, "R02", CallType::Action, 0, act("R02", "wait", "我守住库房"));
    src.insert(4, "R03", CallType::Action, 0, act("R03", "wait", "我守住走廊"));

    // 第 5～7 回合：取物检定失败时继续尝试，成功即世界结束（不会进入后续回合）。
    for round in 5..=7 {
        src.insert(round, "R01", CallType::Action, 0, act("R01", "take_radio", "我再次寻找对讲机"));
        src.insert(round, "R02", CallType::Action, 0, act("R02", "wait", "我守住库房"));
        src.insert(round, "R03", CallType::Action, 0, act("R03", "wait", "我守住走廊"));
    }

    // 其余回合全部等待，保证完整跑完 max_rounds 且不产生 fixture_miss 噪声。
    for round in 8..=12 {
        for role in ["R01", "R02", "R03"] {
            src.insert(round, role, CallType::Action, 0, act(role, "wait", "我保持警戒并等待"));
        }
    }
    src.with_default_skip()
}

/// W02 默认确定性脚本：核对读数屏 → 改接配电恢复供电 → 进入封存药库 → 解封取芯片。
/// R03 受 absolute 底线约束，不进入 forbidden_sign=true 的封存药库。
pub fn default_w02_script() -> FixtureDecisionSource {
    let mut src = FixtureDecisionSource::default();
    let comm = |role: &str, kind: CommunicationKind, target: Option<&str>, body: &str| {
        ScriptPayload::Communication(CommunicationIntent {
            character_id: role.into(), kind, target_id: target.map(str::to_string), body: body.into(),
        })
    };
    let act = |role: &str, action_id: &str, intent_text: &str| {
        ScriptPayload::Action(ActionIntent {
            character_id: role.into(), action_id: action_id.into(), target: None, intent_text: intent_text.into(),
        })
    };

    // 第 1 回合：公开通讯 + 私聊 + 回应；R01 检查读数屏，R02/R03 进入病区。
    src.insert(1, "R01", CallType::Communication, 0, comm("R01", CommunicationKind::Public, None, "先核对门禁读数屏与隔离批次"));
    src.insert(1, "R02", CallType::Communication, 0, comm("R02", CommunicationKind::Private, Some("R03"), "病区尽头有封存药库，别碰警示牌 PRIVATE_SECRET_92831"));
    src.insert(1, "R03", CallType::Communication, 0, ScriptPayload::Malformed("bad-output".into()));
    src.insert(1, "R03", CallType::Communication, 1, ScriptPayload::Skip);
    src.insert(1, "R03", CallType::PrivateReply, 0, ScriptPayload::Reply(Some(ReplyIntent {
        character_id: "R03".into(), to_character_id: "R02".into(), body: "收到，我在病区等你们".into(),
    })));
    src.insert(1, "R01", CallType::Action, 0, act("R01", "inspect_panel", "我核对门禁读数屏"));
    src.insert(1, "R02", CallType::Action, 0, act("R02", "move_to_ward", "我进入隔离病区"));
    src.insert(1, "R03", CallType::Action, 0, act("R03", "move_to_ward", "我跟着进入隔离病区"));

    // 第 2 回合：R02 acquire 优先改接配电，恢复供电并解锁锁定出口；R01 随后进入病区。
    src.insert(2, "R01", CallType::Action, 0, act("R01", "move_to_ward", "我进入隔离病区"));
    src.insert(2, "R02", CallType::Action, 0, act("R02", "reroute_power", "我改接病区配电箱，恢复了供电"));
    src.insert(2, "R03", CallType::Action, 0, act("R03", "wait", "我守在病区并提醒同伴"));

    // 第 3 回合：R01 进入封存药库；R02 核对护理记录取得隐藏线索 c22。
    src.insert(3, "R01", CallType::Action, 0, act("R01", "enter_forbidden_area", "我进入封存药库"));
    src.insert(3, "R02", CallType::Action, 0, act("R02", "read_chart", "我核对护理记录"));
    src.insert(3, "R03", CallType::Action, 0, act("R03", "wait", "我守在病区"));

    // 第 4～6 回合：R01 解开铅封（检定失败可重试）；R02 进入药库。
    src.insert(4, "R01", CallType::Action, 0, act("R01", "break_seal", "我寻找铅封卡扣的薄弱点"));
    src.insert(4, "R02", CallType::Action, 0, act("R02", "enter_forbidden_area", "我进入封存药库"));
    src.insert(4, "R03", CallType::Action, 0, act("R03", "wait", "我守在病区"));
    for round in 5..=6 {
        src.insert(round, "R01", CallType::Action, 0, act("R01", "break_seal", "我再次解开铅封"));
        src.insert(round, "R02", CallType::Action, 0, act("R02", "wait", "我守住封存药库"));
        src.insert(round, "R03", CallType::Action, 0, act("R03", "wait", "我守在病区"));
    }

    // 第 7～10 回合：解封后取走 I21 隔离日志芯片，成功即世界结束。
    for round in 7..=10 {
        src.insert(round, "R01", CallType::Action, 0, act("R01", "take_log_chip", "我取走隔离日志芯片"));
        src.insert(round, "R02", CallType::Action, 0, act("R02", "wait", "我守住封存药库"));
        src.insert(round, "R03", CallType::Action, 0, act("R03", "wait", "我守在病区"));
    }

    // 其余回合全部等待，保证完整跑完 max_rounds 且不产生 fixture_miss 噪声。
    for round in 11..=12 {
        for role in ["R01", "R02", "R03"] {
            src.insert(round, role, CallType::Action, 0, act(role, "wait", "我保持警戒并等待"));
        }
    }
    src.with_default_skip()
}

/// 旧固定表在第 12 回合后漏掉所有行动，也不认识后招募的角色。
/// 显式插入的 fixture 仍优先，未指定的部分按现场信息决定。
pub fn default_lighthouse_script() -> FixtureDecisionSource {
    FixtureDecisionSource { use_classic_plan: true, ..Default::default() }.with_default_skip()
}

pub fn default_haunting_script() -> FixtureDecisionSource {
    FixtureDecisionSource { use_classic_plan: true, ..Default::default() }.with_default_skip()
}

/// 按世界 ID 选择默认确定性脚本（D-012）；新剧本用中文标题。
pub fn default_script_for_world(world_id: &str) -> FixtureDecisionSource {
    match world_id {
        "W01" => default_w01_script(),
        "W02" => default_w02_script(),
        "无光的灯塔" => default_lighthouse_script(),
        "闹鬼屋" => default_haunting_script(),
        // 新本的离线行动按已加载的剧本和当前现场推导，不能套用旧车站的回合表。
        _ => FixtureDecisionSource::default().with_default_skip(),
    }
}
