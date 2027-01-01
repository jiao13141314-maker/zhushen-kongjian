// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 8.3 / 9 / 10.1 / 15 V0.3 主神干预指令、额度账本与只读 UI 投影。
//! 所有价格、上限与倒计时均来自 constants.json；UI 不得直接修改任何游戏状态。

use serde::{Deserialize, Serialize};
use serde_json::Value;

use maingodspace_core::check::{resolve_check, CheckContext, ResolvedCheck};
use maingodspace_core::model::{CheckRules, EventEntry, Phase};
use maingodspace_core::schema::MUTABLE_FACT_TYPES;

use crate::events::EventBuilder;
use crate::growth_view::{project_growth, GrowthView};
use crate::state::EngineState;

/// 奖励类型与价格键一一对应（10.4.1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RewardKind {
    AttributePlus1,
    SkillPlus1,
    Bloodline,
}

impl RewardKind {
    pub fn price(self, state: &EngineState) -> i32 {
        match self {
            RewardKind::AttributePlus1 => state.constants.interventions.reward_attribute_plus1,
            RewardKind::SkillPlus1 => state.constants.interventions.reward_skill_plus1,
            RewardKind::Bloodline => state.constants.interventions.reward_bloodline,
        }
    }
}

/// 主神干预指令；桌面 UI 与断网验收测试共用同一套指令结构。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PlayerCommand {
    AirDrop {
        item_id: String,
        #[serde(default)]
        target_character_id: Option<String>,
    },
    RewriteFact {
        scene_id: String,
        fact_id: String,
        new_value: Value,
    },
    Reroll {
        character_id: String,
        action_id: String,
        check_id: String,
    },
    Reward {
        character_id: String,
        reward: RewardKind,
        #[serde(default)]
        confirmed: bool,
    },
    AbortWorld {
        reason: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommandStatus {
    Applied,
    ConfirmationRequired,
    Rejected,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandOutcome {
    pub status: CommandStatus,
    pub price: Option<i32>,
    pub message: String,
    pub event_id: Option<String>,
}

/// 自由输入映射失败或违反规则时的明确拒绝（8.3），不悄悄执行非法效果。
fn reject(state: &EngineState, events: &mut EventBuilder, reason: &str, corr: &str) -> CommandOutcome {
    let entry = events.push(
        "ActionRejected",
        Some("main_god"),
        None,
        serde_json::json!({"stage": "intervention", "reason": reason}),
        "main_god_only",
        "program",
        state.round,
        corr,
        state.save_seq,
    );
    CommandOutcome {
        status: CommandStatus::Rejected,
        price: None,
        message: reason.to_string(),
        event_id: Some(entry.event_id),
    }
}

/// 统一扣费与记账：金库、本局可用、本局已花三栏同时变化，并写 InterventionUsed。
fn charge(
    state: &mut EngineState,
    events: &mut EventBuilder,
    price: i32,
    kind: &str,
    details: Value,
    corr: &str,
) -> String {
    let (round, save_seq) = (state.round, state.save_seq);
    state.treasury.vault_balance -= price;
    state.treasury.run_available -= price;
    state.treasury.run_spent += price;
    state.interventions_used += 1;
    let entry = events.push(
        "InterventionUsed",
        Some("main_god"),
        None,
        serde_json::json!({
            "kind": kind,
            "cost": price,
            "vault_balance": state.treasury.vault_balance,
            "run_available": state.treasury.run_available,
            "run_spent": state.treasury.run_spent,
            "interventions_used": state.interventions_used,
            "details": details
        }),
        "public",
        "player_intervention",
        round,
        corr,
        save_seq,
    );
    entry.event_id
}

/// 预算与额度检查：第 3 次用完后一切干预入口置灰，不提供超限按钮（9.1 / 验收 49）。
pub fn intervention_available(state: &EngineState) -> bool {
    let p = &state.constants.interventions;
    if state.world_ended.is_some() || state.phase == Phase::AwaitingIntervention || crate::arena::closed(state) {
        return false;
    }
    if p.allow_over_limit {
        return true;
    }
    state.interventions_used < p.per_world_limit
}

pub fn price_of(state: &EngineState, command: &PlayerCommand) -> i32 {
    match command {
        PlayerCommand::AirDrop { .. } => state.constants.interventions.air_drop,
        PlayerCommand::RewriteFact { .. } => state.constants.interventions.rewrite_fact,
        PlayerCommand::Reroll { .. } => state.constants.interventions.reroll,
        PlayerCommand::Reward { reward, .. } => reward.price(state),
        // 中止世界不单列神力价格，只占用 1 次干预额度（见 DECISIONS.md D-005）。
        PlayerCommand::AbortWorld { .. } => 0,
    }
}

/// 执行一条主神干预指令；任何校验失败都明确拒绝，不修改状态、不扣神力。
pub fn apply_player_command(
    state: &mut EngineState,
    events: &mut EventBuilder,
    command: &PlayerCommand,
    correlation_id: &str,
) -> CommandOutcome {
    let corr = if correlation_id.is_empty() { "intervention" } else { correlation_id };
    let price = price_of(state, command);
    if crate::state::requires_completion(&state.world) && matches!(command, PlayerCommand::AbortWorld { .. }) {
        return reject(state, events, "副本中不能撤退。只有通关的生还者能返回主神空间。", corr);
    }
    if state.world_ended.is_some() {
        return reject(state, events, "世界已结束，不接受干预", corr);
    }
    if crate::arena::closed(state) {
        return reject(state, events, "竞技已经决出胜负，未扣神力", corr);
    }
    if state.phase == Phase::AwaitingIntervention {
        return reject(state, events, "免死弹窗待答期间仅接受弹窗选择", corr);
    }
    let p = &state.constants.interventions;
    if !p.allow_over_limit && state.interventions_used >= p.per_world_limit {
        return reject(state, events, "本世界干预次数已用尽，干预入口已置灰", corr);
    }
    if state.treasury.vault_balance < price || state.treasury.run_available < price {
        return reject(state, events, "神力不足，干预被拒绝", corr);
    }

    match command {
        PlayerCommand::Reward { confirmed: false, .. } => {
            let reward = match command {
                PlayerCommand::Reward { reward, .. } => *reward,
                _ => unreachable!(),
            };
            let content = reward_description(reward);
            CommandOutcome {
                status: CommandStatus::ConfirmationRequired,
                price: Some(price),
                message: format!("需二次确认：{}，代价 {} 神力与 1 次干预额度", content, price),
                event_id: None,
            }
        }
        PlayerCommand::AirDrop { item_id, target_character_id } => {
            let allowed = state.world.rewards.get("items").and_then(Value::as_array)
                .is_some_and(|arr| arr.iter().any(|v| v.as_str() == Some(item_id.as_str())));
            if !allowed {
                return reject(state, events, "空投物品不在数据表 rewards.items 中", corr);
            }
            let scene_id = target_character_id
                .as_deref()
                .and_then(|id| state.scene_by_character.get(id))
                .cloned()
                .unwrap_or_else(|| state.world.starting_scene_id.clone());
            let event_id = charge(
                state,
                events,
                price,
                "air_drop",
                serde_json::json!({"item_id": item_id, "scene_id": scene_id, "target_character_id": target_character_id}),
                corr,
            );
            // 9.3 空投留下可发现的客观痕迹；不直接写入角色背包或认知。
            events.push(
                "WorldAdvanced",
                Some("main_god"),
                None,
                serde_json::json!({
                    "air_drop_trace": {
                        "item_id": item_id,
                        "scene_id": scene_id,
                        "trace": "一处未被声明的坠落痕迹，某件物品落在了附近"
                    }
                }),
                "public",
                "program",
                state.round,
                corr,
                state.save_seq,
            );
            CommandOutcome {
                status: CommandStatus::Applied,
                price: Some(price),
                message: format!("空投已投放客观痕迹：{}（场景 {}）", item_id, scene_id),
                event_id: Some(event_id),
            }
        }
        PlayerCommand::RewriteFact { scene_id, fact_id, new_value } => {
            let (allowed_values, visible_to, discovered_by, initial_value) = {
                let scene = match state.world.scenes.iter().find(|s| &s.scene_id == scene_id) {
                    Some(s) => s,
                    None => return reject(state, events, "改写事实被拒：场景不存在", corr),
                };
                let fact = match scene.facts.iter().find(|f| &f.fact_id == fact_id) {
                    Some(f) => f,
                    None => return reject(state, events, "改写事实被拒：事实不存在", corr),
                };
                if !fact.mutable || !MUTABLE_FACT_TYPES.contains(&fact.fact_type.as_str()) {
                    return reject(state, events, "改写事实被拒：不在 mutable 白名单内", corr);
                }
                (
                    fact.allowed_values.clone(),
                    fact.visible_to.clone(),
                    fact.discovered_by.clone(),
                    fact.initial_value.clone(),
                )
            };
            if !allowed_values.contains(new_value) {
                return reject(state, events, "改写事实被拒：新值不在允许值域内", corr);
            }
            // 看不见的不能改：必须至少对一名角色可见或已被发现。
            let visible = visible_to.iter().any(|v| v == "all")
                || state.characters.iter().any(|c| {
                    visible_to.contains(&c.id)
                        || discovered_by.contains(&c.id)
                        || state.clues.get(&c.id).is_some_and(|clues| clues.iter().any(|cl| cl == fact_id))
                });
            if !visible {
                return reject(state, events, "改写事实被拒：尚无任何角色发现该事实", corr);
            }
            let key = format!("{}:{}", scene_id, fact_id);
            let before = state.facts.get(&key).cloned().unwrap_or(initial_value);
            if !crate::hunt::rewrite_open(state, scene_id, fact_id) || !crate::ensemble::rewrite_open(state, scene_id, fact_id) {
                return reject(state, events, "已错过这处机关的改写时机，未扣神力", corr);
            }
            if !crate::arena::rewrite_open(state) {
                return reject(state, events, "只有场外前兆出现时可以改写一次，未扣神力", corr);
            }
            if (crate::hunt::active(state) || crate::ensemble::script(state).is_some() || matches!(state.world.world_id.as_str(),
                crate::arena::TEAMS | crate::arena::FREE | "雾钟公馆")) && before == *new_value {
                return reject(state, events, "机关已在这个位置，未扣神力", corr);
            }
            let event_id = charge(
                state,
                events,
                price,
                "rewrite_fact",
                serde_json::json!({"field_path": key, "before": before, "after": new_value}),
                corr,
            );
            state.facts.insert(key.clone(), new_value.clone());
            // 走普通事件可见性路径进入可见信息，不直接写入角色 cognition 摘要。
            events.push(
                "WorldFactChanged",
                Some("main_god"),
                None,
                serde_json::json!({
                    "scene_id": scene_id,
                    "fact_id": fact_id,
                    "field_path": key,
                    "before": before,
                    "after": new_value,
                    "visibility": visible_to
                }),
                "public",
                "player_intervention",
                state.round,
                corr,
                state.save_seq,
            );
            if *new_value == Value::String("unlocked".into()) || *new_value == Value::Bool(true) {
                let mut opened = Vec::new();
                if let Some(scene_mut) = state.world.scenes.iter_mut().find(|s| &s.scene_id == scene_id) {
                    for exit in &mut scene_mut.exits {
                        if exit.locked {
                            exit.locked = false;
                            opened.push(exit.to_scene_id.clone());
                        }
                    }
                }
                for to in opened {
                    events.push(
                        "WorldAdvanced",
                        Some("main_god"),
                        None,
                        serde_json::json!({"exit_unlocked": to, "scene_id": scene_id}),
                        "public",
                        "program",
                        state.round,
                        corr,
                        state.save_seq,
                    );
                }
            }
            state.refresh_objectives();
            CommandOutcome {
                status: CommandStatus::Applied,
                price: Some(price),
                message: format!("事实 {} 已改写", key),
                event_id: Some(event_id),
            }
        }
        PlayerCommand::Reward { character_id, reward, confirmed: true } => {
            if state.character(character_id).is_none() {
                return reject(state, events, "奖励被拒：角色不存在", corr);
            }
            let attr_max = state.constants.checks.attr_max;
            let skill_max = state.constants.checks.skill_level_max;
            let c = state.character_mut(character_id).expect("checked");
            let detail = match reward {
                RewardKind::AttributePlus1 => {
                    let max = attr_max;
                    if c.attributes.body >= max && c.attributes.observation >= max
                        && c.attributes.social >= max && c.attributes.will >= max
                    {
                        return reject(state, events, "奖励被拒：全部属性已达上限", corr);
                    }
                    // 优先提升当前最高可用属性以外的短板，不改变角色既有底线。
                    let before = c.attributes.clone();
                    if c.attributes.body < max {
                        c.attributes.body += 1;
                    } else if c.attributes.observation < max {
                        c.attributes.observation += 1;
                    } else if c.attributes.social < max {
                        c.attributes.social += 1;
                    } else if c.attributes.will < max {
                        c.attributes.will += 1;
                    }
                    serde_json::json!({"reward": "attribute_plus1", "before": before, "after": c.attributes})
                }
                RewardKind::SkillPlus1 => {
                    let max = skill_max;
                    let target = c.skills.iter().min_by_key(|(_, v)| **v)
                        .map(|(k, _)| k.clone())
                        .unwrap_or_default();
                    if target.is_empty() || c.skills.get(&target).copied().unwrap_or(0) >= max {
                        return reject(state, events, "奖励被拒：技能已达上限", corr);
                    }
                    let before = *c.skills.get(&target).unwrap_or(&0);
                    c.skills.insert(target.clone(), before + 1);
                    serde_json::json!({"reward": "skill_plus1", "skill": target, "before": before, "after": before + 1})
                }
                RewardKind::Bloodline => {
                    let before = c.bloodline.clone();
                    c.bloodline = Some("主神赐福".into());
                    serde_json::json!({"reward": "bloodline", "before": before, "after": "主神赐福"})
                }
            };
            let event_id = charge(state, events, price, "reward", detail.clone(), corr);
            // 9.4 留下可见痕迹，但角色不能无缘无故知道奖励来自主神。
            events.push(
                "WorldAdvanced",
                Some(character_id),
                None,
                serde_json::json!({"anomaly": "他的气息似乎发生了某种变化", "character_id": character_id, "reward": reward}),
                "public",
                "program",
                state.round,
                corr,
                state.save_seq,
            );
            CommandOutcome {
                status: CommandStatus::Applied,
                price: Some(price),
                message: format!("已给予 {}：{}（代价 {} 神力）", character_id, reward_description(*reward), price),
                event_id: Some(event_id),
            }
        }
        PlayerCommand::AbortWorld { reason } => {
            let event_id = charge(
                state,
                events,
                price,
                "abort_world",
                serde_json::json!({"reason": reason}),
                corr,
            );
            state.player_aborted = true;
            state.lock_world_end();
            events.push(
                "WorldAdvanced",
                Some("main_god"),
                None,
                serde_json::json!({"world_aborted": true, "reason": reason}),
                "public",
                "player_intervention",
                state.round,
                corr,
                state.save_seq,
            );
            CommandOutcome {
                status: CommandStatus::Applied,
                price: Some(price),
                message: "已中止世界，将在回合结束时进入结算".into(),
                event_id: Some(event_id),
            }
        }
        PlayerCommand::Reroll { .. } => {
            // 重掷必须在 CheckResolved 之后、下游结算落盘前由 turn.rs 的重掷钩子执行。
            reject(state, events, "重掷仅限本回合检定结算窗口内触发", corr)
        }
    }
}

fn reward_description(reward: RewardKind) -> &'static str {
    match reward {
        RewardKind::AttributePlus1 => "属性 +1",
        RewardKind::SkillPlus1 => "技能 +1",
        RewardKind::Bloodline => "血统赐福",
    }
}

/// 世界结算收入（验收 34）：只加金库与本局可用，不重复返还。
pub fn apply_settlement_income(state: &mut EngineState, amount: i32) -> bool {
    if state.settlement_paid {
        return false;
    }
    state.settlement_paid = true;
    state.treasury.vault_balance += amount;
    state.treasury.run_available += amount;
    true
}

/// 8.3 干预台条目：价格、次数限制与后果全部来自 Engine 状态。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InterventionEntryView {
    pub kind: String,
    pub label: String,
    pub price: i32,
    pub remaining_quota: u32,
    pub enabled: bool,
    pub consequence: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InterventionPromptView {
    pub decision_id: String,
    pub character_id: String,
    pub character_name: String,
    pub remaining_seconds: f64,
    pub queue_position: usize,
    pub queue_size: usize,
}

/// 三栏与复盘入口的只读投影；UI 不做状态合并、不缓存推断值。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiView {
    #[serde(default)]
    pub match_view: Value,
    pub world_id: String,
    pub world_name: String,
    pub round: u32,
    pub max_rounds: u32,
    pub phase: String,
    pub scene_id: String,
    pub scene_name: String,
    pub visible_information: Vec<String>,
    #[serde(default)]
    pub public_objectives: Vec<Value>,
    /// Only expose public, editable facts in the current scene. No undiscovered clues.
    #[serde(default)]
    pub editable_facts: Vec<Value>,
    #[serde(default)]
    pub air_drop_items: Vec<String>,
    #[serde(default)]
    pub death_override_price: i32,
    #[serde(default)]
    pub scenarios_played: Vec<String>,
    #[serde(default)]
    pub team_wipe_pending: bool,
    pub characters: Vec<Value>,
    pub enemies: Vec<Value>,
    pub treasury: Value,
    pub interventions_used: u32,
    pub interventions_remaining: u32,
    pub death_override_used: u32,
    pub death_override_remaining: u32,
    pub intervention_entries: Vec<InterventionEntryView>,
    pub prompt: Option<InterventionPromptView>,
    pub world_ended: Option<Value>,
    pub growth: GrowthView,
    pub events: Vec<EventEntry>,
    pub save_seq: u64,
}

pub fn project_ui(state: &EngineState, events: &EventBuilder) -> UiView {
    let p = &state.constants.interventions;
    let scene_id = state.active_characters().find(|c| c.alive || !(crate::drama::case_play(state) || crate::hunt::active(state)))
        .or_else(||state.active_characters().next())
        .and_then(|c| state.scene_by_character.get(&c.id).cloned())
        .unwrap_or_else(|| state.world.starting_scene_id.clone());
    let scene = state.world.scenes.iter().find(|s| s.scene_id == scene_id)
        .or_else(|| state.world.scenes.first());
    let characters = state.characters.iter().map(|c| {
        let combat = crate::combat::character_combat_stats(state, c);
        let bloodline_name = c.bloodline.as_deref().and_then(|id| {
            state.shop_catalog.items.iter()
                .find(|i| i.kind == "bloodline" && i.item_id == id)
                .map(|i| i.name.clone())
        });
        let talent_names: Vec<String> = c.personal_talents.iter().filter_map(|id| {
            if let Some(s) = crate::common_talents::stage(state, c, id) { return Some(s.name.clone()); }
            state.shop_catalog.items.iter()
                .find(|i| i.kind == "talent" && &i.item_id == id)
                .map(|i| i.name.clone())
        }).collect();
        serde_json::json!({
            "id": c.id,
            "name": c.name,
            "alive": c.alive,
            "hp": c.status.hp,
            "max_hp": c.status.max_hp,
            "scene_id": if state.in_lineup(&c.id) { state.scene_by_character.get(&c.id).cloned().unwrap_or_default() } else { String::new() },
            "in_lineup": state.in_lineup(&c.id),
            "personal_points": c.personal_points,
            "bloodline": c.bloodline,
            "bloodline_name": bloodline_name,
            "personal_talents": c.personal_talents,
            "personal_talent_names": talent_names,
            "personal_talent_views": crate::common_talents::project(state, c),
            "inborn_talent": crate::innate::inborn_project(c, events),
            "innate_talent": crate::innate::project(state, c),
            "combat": combat,
            "attributes": c.attributes,
            "skills": c.skills,
            "equipment": c.equipment,
            "motivation": c.motivation,
            "personality": c.personality,
            "boundaries": c.boundaries,
            "memories": c.memories,
            "relationships": c.relationships,
            "cognition": c.cognition,
            "current_goal": c.current_goal
        })
    }).collect();
    let enemies: Vec<Value> = state.combat_catalog.enemies.iter()
        .filter(|e| e.world_id == state.world.world_id && crate::combat::enemy_engaged(state, &e.enemy_id))
        .map(|e| serde_json::json!({
            "enemy_id": e.enemy_id,
            "name": crate::combat::enemy_display_name(state, e),
            "description": e.description,
            "scene_id": e.scene_id,
            "hp": crate::combat::enemy_current_hp(state, &e.enemy_id),
            "max_hp": e.max_hp,
            "attack": e.attack,
            "defense": e.defense
        }))
        .collect();
    let available = intervention_available(state);
    let remaining = p.per_world_limit.saturating_sub(state.interventions_used);
    let mut entries = vec![
        InterventionEntryView {
            kind: "air_drop".into(), label: "空投".into(), price: p.air_drop,
            remaining_quota: remaining, enabled: available && state.treasury.run_available >= p.air_drop,
            consequence: "在场景中留下可被发现的客观痕迹；不直接放入角色背包".into(),
        },
        InterventionEntryView {
            kind: "rewrite_fact".into(), label: "改写事实".into(), price: p.rewrite_fact,
            remaining_quota: remaining, enabled: available && crate::arena::rewrite_open(state)
                && state.treasury.run_available >= p.rewrite_fact,
            consequence: "仅可改 mutable:true 白名单事实，写入 WorldFactChanged 与可见后果".into(),
        },
        InterventionEntryView {
            kind: "reroll".into(), label: "重掷".into(), price: p.reroll,
            remaining_quota: remaining, enabled: available && state.treasury.run_available >= p.reroll,
            consequence: "仅在本回合检定结算窗口内可用，每检定最多 1 次".into(),
        },
        InterventionEntryView {
            kind: "reward_attribute_plus1".into(), label: "奖励·属性 +1".into(),
            price: p.reward_attribute_plus1, remaining_quota: remaining,
            enabled: available && state.treasury.run_available >= p.reward_attribute_plus1,
            consequence: "需二次确认；留下可见异常痕迹，不暴露主神来源".into(),
        },
        InterventionEntryView {
            kind: "reward_skill_plus1".into(), label: "奖励·技能 +1".into(),
            price: p.reward_skill_plus1, remaining_quota: remaining,
            enabled: available && state.treasury.run_available >= p.reward_skill_plus1,
            consequence: "需二次确认；留下可见异常痕迹，不暴露主神来源".into(),
        },
        InterventionEntryView {
            kind: "reward_bloodline".into(), label: "奖励·血统赐福".into(),
            price: p.reward_bloodline, remaining_quota: remaining,
            enabled: available && state.treasury.run_available >= p.reward_bloodline,
            consequence: "需二次确认；留下可见异常痕迹，不暴露主神来源".into(),
        },
        InterventionEntryView {
            kind: "abort_world".into(), label: "中止世界".into(), price: 0,
            remaining_quota: remaining, enabled: available,
            consequence: "占用 1 次干预额度，不扣神力；回合结束时进入结算".into(),
        },
    ];
    if crate::state::requires_completion(&state.world) {
        entries.retain(|e| e.kind != "abort_world");
    }
    let prompt = state.pending_prompts.first().map(|character_id| {
        let decision_id = crate::intervention::decision_id_for(state.round, character_id);
        let c = state.character(character_id);
        InterventionPromptView {
            decision_id,
            character_id: character_id.clone(),
            character_name: c.map(|x| x.name.clone()).unwrap_or_else(|| character_id.clone()),
            remaining_seconds: state.intervention_clock_remaining,
            queue_position: state.pending_prompts.iter().position(|p| p == character_id).unwrap_or(0) + 1,
            queue_size: state.pending_prompts.len(),
        }
    });
    UiView {
        world_id: state.world.world_id.clone(),
        match_view: match state.world.world_id.as_str() {
            "双城夺灯" | "碎星角斗场" => crate::arena::project(state),
            "雾钟公馆" => crate::deduction::project(state),
            _ => Value::Null,
        },
        world_name: state.world.name.clone(),
        round: state.round,
        max_rounds: state.world.max_rounds,
        phase: state.phase.as_str().into(),
        scene_id: scene_id.clone(),
        scene_name: scene.map(|s| s.name.clone()).unwrap_or_default(),
        public_objectives: state.world.objectives.iter()
            .filter(|goal| !goal.hidden)
            .map(|goal| serde_json::json!({
                "description": goal.description,
                "completed": state.objectives_completed.contains(&goal.objective_id),
            }))
            .collect(),
        editable_facts: scene.into_iter().flat_map(|s| s.facts.iter())
            .filter(|f| f.mutable && MUTABLE_FACT_TYPES.contains(&f.fact_type.as_str())
                && f.visible_to.iter().any(|id| id == "all")
                && crate::arena::rewrite_open(state)
                && crate::hunt::rewrite_open(state, &scene_id, &f.fact_id)
                && crate::ensemble::rewrite_open(state, &scene_id, &f.fact_id))
            .map(|f| {
                let key = format!("{}:{}", scene_id, f.fact_id);
                serde_json::json!({
                    "fact_id": f.fact_id,
                    "value": state.facts.get(&key).unwrap_or(&f.initial_value),
                    "allowed_values": f.allowed_values,
                })
            }).collect(),
        air_drop_items: state.world.rewards.get("items").and_then(Value::as_array)
            .into_iter().flatten().filter_map(|item| item.as_str().map(String::from)).collect(),
        death_override_price: p.death_override,
        scenarios_played: state.scenarios_played.clone(),
        team_wipe_pending: state.team_wipe_pending,
        visible_information: scene.map(|s| s.visible_information.clone()).unwrap_or_default(),
        characters,
        enemies,
        treasury: serde_json::json!({
            "vault_balance": state.treasury.vault_balance,
            "run_available": state.treasury.run_available,
            "run_spent": state.treasury.run_spent
        }),
        interventions_used: state.interventions_used,
        interventions_remaining: remaining,
        death_override_used: state.death_override_used,
        death_override_remaining: p.death_override_per_world_max.saturating_sub(state.death_override_used),
        intervention_entries: entries,
        prompt,
        world_ended: state.world_ended.as_ref().map(|r| serde_json::to_value(r).expect("infallible")),
        growth: project_growth(state),
        events: events.entries.clone(),
        save_seq: state.save_seq,
    }
}

/// 重掷窗口上下文（9.2 v1.4）：CheckResolved 已写出、下游结算尚未落盘。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RerollContext {
    pub round: u32,
    pub character_id: String,
    pub action_id: String,
    pub check_id: String,
    pub rolls: Vec<u8>,
    pub success: bool,
    pub re_roll_index: u8,
}

/// 重掷决策钩子；桌面 UI 与测试脚本实现同一 trait。
pub trait PlayerInterventionHook {
    fn reroll_decision(&mut self, context: &RerollContext) -> Option<PlayerCommand>;
}

/// 桌面端干预指令队列：Engine 在阶段边界消费，UI 只提交意图、不裁定结果。
pub trait PlayerCommandSink: Send {
    /// 桌面读档或回到大厅时在安全边界交还控制权。不会记作玩家弃局或消耗次数。
    fn should_suspend(&mut self) -> bool { false }
    /// Optional desktop reading time after the round checkpoint. CLI and tests never wait.
    fn before_round_end(&mut self) {}
    fn next_command(&mut self) -> Option<PlayerCommand>;
    fn report(&mut self, _outcome: &CommandOutcome) {}
}

/// 9.2 v1.4 重掷：仅在本回合 CheckResolved 已写出、下游结算尚未落盘时可用；
/// 用 re_roll_index=1 重新派生骰值，保留旧事件再写一条新 CheckResolved，不回滚存档。
pub fn execute_reroll(
    state: &mut EngineState,
    events: &mut EventBuilder,
    command: &PlayerCommand,
    ctx: &CheckContext<'_>,
    check_rules: &CheckRules,
    corr: &str,
) -> Result<ResolvedCheck, String> {
    let (character_id, action_id, check_id) = match command {
        PlayerCommand::Reroll { character_id, action_id, check_id } => (character_id, action_id, check_id),
        _ => return Err("重掷窗口只接受 reroll 指令".into()),
    };
    if character_id != ctx.character_id || action_id != ctx.action_id || check_id != ctx.check_id {
        return Err("重掷目标与当前检定不匹配".into());
    }
    if ctx.re_roll_index != 0 {
        return Err("一个检定本回合最多重掷 1 次".into());
    }
    if state.resolve_cursor.contains(&format!("{}:{}", character_id, action_id)) {
        return Err("该行动已结算落盘，不得回滚或补发".into());
    }
    let price = state.constants.interventions.reroll;
    if !intervention_available(state) || state.treasury.run_available < price {
        return Err("重掷被拒：干预额度用尽或神力不足".into());
    }
    let max_re_roll = state.rules.re_roll_max_index;
    let reroll_ctx = CheckContext {
        re_roll_index: max_re_roll,
        ..*ctx
    };
    let resolved = resolve_check(&reroll_ctx, check_rules);
    charge(
        state,
        events,
        price,
        "reroll",
        serde_json::json!({
            "character_id": character_id,
            "action_id": action_id,
            "check_id": check_id,
            "re_roll_index": max_re_roll,
            "rolls": resolved.rolls,
            "success": resolved.outcome.success
        }),
        corr,
    );
    events.push(
        "CheckResolved",
        Some(character_id),
        None,
        serde_json::json!({
            "action_id": action_id,
            "check_id": check_id,
            "re_roll_index": max_re_roll,
            "rolls": resolved.rolls,
            "modifier": resolved.modifier,
            "total": resolved.outcome.total,
            "target": resolved.outcome.target,
            "success": resolved.outcome.success
        }),
        "public",
        "player_intervention",
        state.round,
        corr,
        state.save_seq,
    );
    Ok(resolved)
}
