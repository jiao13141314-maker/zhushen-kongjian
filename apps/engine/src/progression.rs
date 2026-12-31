// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 11.1～11.6 / 4.5 永久成长与多周目的 Engine 编排层：
//! 配置加载、成长指令裁定、事件留痕、结算计数器更新与跨周目状态携带。
//! 所有数值变化只由本模块依据 Core 纯函数执行，UI 不自行判断升级是否足够。

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use maingodspace_core::progression::{
    apply_inheritance_to_card, can_upgrade_space, evaluate_achievements, freeze_memory,
    generate_recruit_candidates_excluding, inheritance_plan, talent_def, talent_slots, validate_progression_config,
    InheritanceRecord, MemoryBody, PermanentGrowth, ProgressionConfig,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use maingodspace_core::schema::load_data_dir;

use crate::events::EventBuilder;
use crate::player_intervention::apply_settlement_income;
use crate::persistence::{
    data_version_lock, load_logs_truncated, load_snapshot, save_snapshot, write_logs,
};
use crate::state::EngineState;
use crate::shop::{buy_item, load_shop_catalog, resolve_shopping};
use crate::combat::load_combat_catalog;
use crate::keeper::load_keeper_catalog;

pub const PROGRESSION_FILE: &str = "progression.json";
pub const PROGRESSION_SCHEMA_FILE: &str = "schema/progression.schema.json";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ProgressionCommand {
    /// 只通知已返回主神空间。角色、开支与阶位均由引擎决定。
    ResolveInnateChoices,
    UpgradeSpaceLevel,
    ActivateTalent { talent_id: String, character_id: String },
    Recruit { tendency: String },
    RefreshCandidates { tendency: String },
    HireCandidate { candidate_id: String },
    ApplyInheritance {
        memory_id: String,
        target_character_id: String,
        kind: String,
        name: String,
    },
    /// 只报告已进入商店。角色、购物目标和开支都由引擎决定。
    ResolveShopping,
    /// 保留内部历史回归工具的构造方式，客户端不能指定策略、预算或购买人。
    #[serde(skip_deserializing)]
    AutoShop { strategy: String, budget_percent: u32 },
    #[serde(skip_deserializing)]
    BuyShopItem { character_id: String, item_id: String },
    SelectWorld {
        world_id: String,
        /// 空 = 全员出战；Some 时为本局出战名单，必须是轮回者池的子集。
        #[serde(default)]
        participant_ids: Option<Vec<String>>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProgressionOutcome {
    pub accepted: bool,
    pub message: String,
    pub event_id: Option<String>,
    pub details: Value,
}

pub trait ProgressionCommandSink {
    fn next_command(&self) -> Option<ProgressionCommand>;
    fn report(&self, outcome: &ProgressionOutcome);
}

/// 跨周目携带的永久成长数据；不包含本局世界状态、神力或临时场景事实。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProgressionCarry {
    pub growth: PermanentGrowth,
    pub memory_bodies: Vec<MemoryBody>,
    pub inheritance_records: Vec<InheritanceRecord>,
    pub counters: BTreeMap<String, u32>,
    pub recruit_salt: u64,
}

pub fn load_progression_config(data_dir: &Path) -> Result<ProgressionConfig, Vec<String>> {
    let schema_path = data_dir.join(PROGRESSION_SCHEMA_FILE);
    if !schema_path.is_file() {
        return Err(vec![format!("缺少成长配置 schema：{}", schema_path.display())]);
    }
    let text = fs::read_to_string(data_dir.join(PROGRESSION_FILE))
        .map_err(|e| vec![format!("读取 {} 失败：{}", PROGRESSION_FILE, e)])?;
    let mut cfg: ProgressionConfig = serde_json::from_str(&text)
        .map_err(|e| vec![format!("解析 {} 失败：{}", PROGRESSION_FILE, e)])?;
    cfg.innate = maingodspace_core::schema::load_innate_catalog(data_dir)?;
    cfg.inborn = maingodspace_core::schema::load_inborn_catalog(data_dir)?;
    cfg.common = maingodspace_core::schema::load_common_catalog(data_dir)?;
    let errs = validate_progression_config(&cfg);
    if errs.is_empty() { Ok(cfg) } else { Err(errs) }
}

pub fn default_progression_config() -> ProgressionConfig {
    let raw = include_str!("../../../data/progression.json");
    let mut cfg: ProgressionConfig = serde_json::from_str(raw).expect("内置 progression.json 解析失败");
    cfg.innate = Some(maingodspace_core::innate::InnateCatalog::parse(
        include_str!("../../../data/talents/innate.json")
    ).expect("内置 innate.json 解析失败"));
    cfg.inborn = Some(maingodspace_core::talents::InbornCatalog::parse(
        include_str!("../../../data/talents/inborn.json")
    ).expect("内置 inborn.json 解析失败"));
    cfg.common = Some(maingodspace_core::talents::CommonCatalog::parse(
        include_str!("../../../data/talents/personal.json")
    ).expect("内置 personal.json 解析失败"));
    cfg
}

fn reject(
    state: &EngineState,
    events: &mut EventBuilder,
    reason: &str,
    corr: &str,
    command: &ProgressionCommand,
) -> ProgressionOutcome {
    let event = events.push(
        "ProgressionCommandRejected",
        Some("system"),
        None,
        serde_json::json!({"command": command, "reason": reason}),
        "public",
        "program",
        state.round,
        corr,
        state.save_seq,
    );
    ProgressionOutcome {
        accepted: false,
        message: reason.into(),
        event_id: Some(event.event_id),
        details: serde_json::json!({"reason": reason}),
    }
}

fn sync_achievements(
    state: &mut EngineState,
    events: &mut EventBuilder,
    corr: &str,
) -> Vec<String> {
    let unlocked = evaluate_achievements(&state.counters, &state.progression);
    let mut newly = Vec::new();
    for key in unlocked {
        if !state.growth.unlocked_achievements.contains(&key) {
            state.growth.unlocked_achievements.push(key.clone());
            events.push(
                "AchievementUnlocked",
                Some("system"),
                None,
                serde_json::json!({
                    "achievement": key,
                    "label": state.progression.achievements.get(&key).map(|a| a.label.as_str()).unwrap_or(""),
                    "threshold": state.progression.achievements.get(&key).map(|a| a.threshold).unwrap_or(0)
                }),
                "public",
                "program",
                state.round,
                corr,
                state.save_seq,
            );
            newly.push(key);
        }
    }
    if !newly.is_empty() {
        // achievements_unlocked 本身可以是成就条件，再判定一次。
        state.counters.insert(
            "achievements_unlocked".into(),
            state.growth.unlocked_achievements.len() as u32,
        );
        for key in evaluate_achievements(&state.counters, &state.progression) {
            if !state.growth.unlocked_achievements.contains(&key) {
                state.growth.unlocked_achievements.push(key.clone());
                events.push(
                    "AchievementUnlocked",
                    Some("system"),
                    None,
                    serde_json::json!({"achievement": key, "threshold": state.progression.achievements.get(&key).map(|a| a.threshold).unwrap_or(0)}),
                    "public",
                    "program",
                    state.round,
                    corr,
                    state.save_seq,
                );
                newly.push(key);
            }
        }
    }
    state.counters.insert(
        "achievements_unlocked".into(),
        state.growth.unlocked_achievements.len() as u32,
    );
    newly
}

/// 在阶段边界统一裁定成长指令；成功后写事件，由调用方 checkpoint 落盘。
/// 显式下限钳制的有符号神力扣减。
/// 不依赖 i32::saturating_sub：当前工具链（rustc 1.99.1）下该调用对有符号整数返回普通差值，
/// 会写出负三栏快照；此处以分支判断保证 run_available 永不为负（见 docs/DECISIONS.md D-008）。
fn deduct_run_available(available: i32, cost: i32) -> i32 {
    if available > cost { available - cost } else { 0 }
}

// 让新人有自己的名字。种子、招募轮次与顺序决定候选，旧名册（含阵亡者）不重名。
fn name_candidates(state:&EngineState,mut cards:Vec<maingodspace_core::model::CharacterCard>)->Vec<maingodspace_core::model::CharacterCard> {
    let surnames = ["林","江","温","叶","梁","迟","许","周","陆","唐","顾","苏","阮","贺","罗","易"];
    let names = ["微澜","青禾","平川","小满","夜白","远舟","听雨","鹤鸣","照野","行简","遥","弦","照雪","念初","归尘","初霁","修远","秋水","辰","南星","向晚","拾光","山月","谨言"];
    let mut used:BTreeSet<_>=state.characters.iter().chain(state.recruit_candidates.iter()).map(|c| c.name.clone()).collect();
    let start=state.seed.wrapping_mul(137).wrapping_add(state.recruit_salt.wrapping_mul(31)) as usize;
    for (i,c) in cards.iter_mut().enumerate() {
        for offset in 0..surnames.len()*names.len() {
            let ix=start.wrapping_add(i*43+offset);
            let name=format!("{}{}",surnames[ix%surnames.len()],names[(ix/surnames.len()+ix%surnames.len())%names.len()]);
            if used.insert(name.clone()) { c.name=name; break; }
        }
    }
    cards
}

pub fn apply_progression_command(
    state: &mut EngineState,
    events: &mut EventBuilder,
    command: &ProgressionCommand,
    corr: &str,
) -> ProgressionOutcome {
    if state.world_ended.is_none() && crate::state::requires_completion(&state.world) {
        return reject(state, events, "本次副本仍在进行，结算前不能更换队员或使用主神空间。", corr, command);
    }
    match command {
        ProgressionCommand::ResolveInnateChoices => {
            crate::innate_space::resolve(state, events, corr)
                .unwrap_or_else(|reason| reject(state, events, reason, corr, command))
        }
        ProgressionCommand::UpgradeSpaceLevel => {
            let check = can_upgrade_space(
                &state.growth,
                &state.counters,
                state.treasury.vault_balance,
                state.treasury.run_available,
                &state.progression,
            );
            let def = match check {
                Ok(d) => d.clone(),
                Err(e) => return reject(state, events, &e, corr, command),
            };
            let cost = def.upgrade_cost;
            state.treasury.vault_balance -= cost;
            state.treasury.run_available = deduct_run_available(state.treasury.run_available, cost);
            state.growth.space_level = def.level;
            let event = events.push(
                "SpaceLevelUp",
                Some("system"),
                None,
                serde_json::json!({
                    "level": def.level,
                    "title": def.title,
                    "cost": cost,
                    "character_slots": def.character_slots,
                    "unlock": def.unlock,
                    "vault_balance": state.treasury.vault_balance,
                    "run_available": state.treasury.run_available
                }),
                "public",
                "program",
                state.round,
                corr,
                state.save_seq,
            );
            ProgressionOutcome {
                accepted: true,
                message: format!("空间升至 {} 级：{}", def.level, def.title),
                event_id: Some(event.event_id),
                details: serde_json::json!({"level": def.level, "cost": cost}),
            }
        }
        ProgressionCommand::ActivateTalent { talent_id, character_id } => {
            let Some(def) = talent_def(&state.progression, talent_id) else {
                return reject(state, events, &format!("未知天赋 {}", talent_id), corr, command);
            };
            if state.growth.space_level < def.min_space_level {
                return reject(state, events, &format!("天赋 {} 需要空间 {} 级", talent_id, def.min_space_level), corr, command);
            }
            let slots = talent_slots(&state.progression, state.growth.space_level);
            if state.growth.active_talents.len() as u32 >= slots {
                return reject(state, events, "永久天赋槽位已满", corr, command);
            }
            if state.growth.active_talents.contains_key(talent_id) {
                return reject(state, events, "天赋已激活", corr, command);
            }
            if !state.characters.iter().any(|c| c.id == *character_id) {
                return reject(state, events, "天赋绑定角色不存在", corr, command);
            }
            state.growth.active_talents.insert(talent_id.clone(), character_id.clone());
            let event = events.push(
                "TalentActivated",
                Some(character_id),
                None,
                serde_json::json!({
                    "talent_id": talent_id,
                    "name": def.name,
                    "trigger": def.trigger,
                    "effect": def.effect,
                    "limit": def.limit,
                    "holder": character_id
                }),
                "public",
                "program",
                state.round,
                corr,
                state.save_seq,
            );
            ProgressionOutcome {
                accepted: true,
                message: format!("天赋 {} 已绑定 {}", def.name, character_id),
                event_id: Some(event.event_id),
                details: serde_json::json!({"talent_id": talent_id, "holder": character_id}),
            }
        }
        ProgressionCommand::Recruit { tendency } => {
            let replacement = state.replacement_slots() > 0;
            if !replacement && state.growth.space_level < 2 {
                return reject(state, events, "空间 2 级才解锁招募", corr, command);
            }
            if !state.recruit_candidates.is_empty() {
                return reject(state, events, "已有未录用的候选，请先录用或刷新", corr, command);
            }
            let cost = if replacement { 0 } else { state.progression.recruitment.cost };
            if state.world_ended.is_some() && state.living_count() >= state.roster_capacity() {
                return reject(state, events, "存活队员已满，先升级空间再扩编", corr, command);
            }
            if state.treasury.vault_balance < cost || state.treasury.run_available < cost {
                return reject(state, events, "神力余额不足以支付招募成本", corr, command);
            }
            let existing: BTreeSet<String> = state.characters.iter()
                .chain(state.recruit_candidates.iter())
                .map(|c| c.id.clone()).collect();
            let candidates = match generate_recruit_candidates_excluding(
                &state.progression, tendency, state.seed, state.round, state.recruit_salt, &existing,
                crate::innate::assigned_inborn(state),
            ) {
                Ok(v) => v,
                Err(e) => return reject(state, events, &e, corr, command),
            };
            state.treasury.vault_balance -= cost;
            state.treasury.run_available = deduct_run_available(state.treasury.run_available, cost);
            state.recruit_candidates = name_candidates(state, candidates);
            ProgressionOutcome {
                accepted: true,
                message: format!("已生成 {} 名 {} 候选，请录用 1 名", state.recruit_candidates.len(), tendency),
                event_id: None,
                details: serde_json::json!({
                    "tendency": tendency,
                    "cost": cost,
                    "candidates": state.recruit_candidates.iter().map(|c| serde_json::json!({
                        "id": c.id,
                        "attributes": c.attributes,
                        "personality": c.personality,
                        "boundaries": c.boundaries
                    })).collect::<Vec<_>>()
                }),
            }
        }
        ProgressionCommand::RefreshCandidates { tendency } => {
            if state.recruit_candidates.is_empty() {
                return reject(state, events, "当前没有可刷新的候选", corr, command);
            }
            let max = state.progression.recruitment.max_refreshes_per_run;
            if state.growth.recruitment_refreshes >= max {
                return reject(state, events, "本局刷新次数已用尽，禁止无限刷新完美属性", corr, command);
            }
            let cost = state.progression.recruitment.cost;
            if state.treasury.vault_balance < cost || state.treasury.run_available < cost {
                return reject(state, events, "神力余额不足以支付刷新成本", corr, command);
            }
            let next_salt = state.recruit_salt.wrapping_add(1).max(1);
            let existing: BTreeSet<String> = state.characters.iter().map(|c| c.id.clone()).collect();
            let candidates = match generate_recruit_candidates_excluding(
                &state.progression, tendency, state.seed, state.round, next_salt, &existing,
                crate::innate::assigned_inborn(state),
            ) {
                Ok(v) => v,
                Err(e) => return reject(state, events, &e, corr, command),
            };
            state.treasury.vault_balance -= cost;
            state.treasury.run_available = deduct_run_available(state.treasury.run_available, cost);
            state.recruit_salt = next_salt;
            state.growth.recruitment_refreshes += 1;
            state.recruit_candidates = name_candidates(state, candidates);
            ProgressionOutcome {
                accepted: true,
                message: "候选已刷新（本局刷新额度已消耗）".into(),
                event_id: None,
                details: serde_json::json!({
                    "refreshes": state.growth.recruitment_refreshes,
                    "candidates": state.recruit_candidates.iter().map(|c| c.id.clone()).collect::<Vec<_>>()
                }),
            }
        }
        ProgressionCommand::HireCandidate { candidate_id } => {
            let Some(pos) = state.recruit_candidates.iter().position(|c| c.id == *candidate_id) else {
                return reject(state, events, "候选不存在或已录用", corr, command);
            };
            let level_def = state.progression.space_levels.iter()
                .find(|l| l.level == state.growth.space_level)
                .expect("space_level 已由配置校验");
            if state.living_count() as u32 >= level_def.character_slots {
                return reject(state, events, "角色槽位已满，需先升级空间等级", corr, command);
            }
            let card = state.recruit_candidates.remove(pos);
            let errs = maingodspace_core::progression::validate_character_behavioral(&card);
            if !errs.is_empty() {
                state.recruit_candidates.insert(pos, card);
                return reject(state, events, &errs.join("; "), corr, command);
            }
            state.characters.push(card.clone());
            state.actors.seat(&state.characters);
            state.scene_by_character.insert(card.id.clone(), state.world.starting_scene_id.clone());
            state.inventory.insert(card.id.clone(), Vec::new());
            state.clues.insert(card.id.clone(), Vec::new());
            state.recruit_candidates.clear();
            state.recruit_salt = state.recruit_salt.wrapping_add(1).max(1);
            state.growth.recruited_count += 1;
            *state.counters.entry("recruited_characters".into()).or_insert(0) += 1;
            sync_achievements(state, events, corr);
            let gift = card.innate_talent.as_ref().and_then(|t| t.stage());
            let assignment = gift.map(|s| format!("主神赐予 {:?} 级「{}」。", s.rank, s.name)).unwrap_or_default();
            let event = events.push(
                "CharacterRecruited",
                Some("system"),
                Some(&card.id),
                serde_json::json!({
                    "character_id": card.id,
                    "name": card.name,
                    "inborn_talent": card.inborn_talent.as_ref().map(|t| &t.name),
                    "divine_gift": gift.map(|s| &s.name),
                    "text": format!("{}加入队伍。{}", card.name, assignment),
                    "attributes": card.attributes,
                    "skills": card.skills,
                    "boundaries": card.boundaries,
                    "source": "program_recruitment"
                }),
                "public",
                "program",
                state.round,
                corr,
                state.save_seq,
            );
            ProgressionOutcome {
                accepted: true,
                message: format!("{} 已入队。{}可以在下一剧本出战。", card.name, assignment),
                event_id: Some(event.event_id),
                details: serde_json::json!({"character_id": card.id}),
            }
        }
        ProgressionCommand::ApplyInheritance { memory_id, target_character_id, kind, name } => {
            let Some(mem) = state.memory_bodies.iter().find(|m| m.memory_id == *memory_id).cloned() else {
                return reject(state, events, "来源记忆体不存在", corr, command);
            };
            let Some(target) = state.characters.iter().find(|c| c.id == *target_character_id).cloned() else {
                return reject(state, events, "继承目标角色不存在", corr, command);
            };
            let delta = match inheritance_plan(
                &mem, &target, kind, name, &state.progression, &state.inheritance_records,
            ) {
                Ok(d) => d,
                Err(e) => return reject(state, events, &e, corr, command),
            };
            let cost = state.progression.inheritance.cost;
            if state.treasury.vault_balance < cost || state.treasury.run_available < cost {
                return reject(state, events, "神力余额不足以支付继承成本", corr, command);
            }
            let Some(card) = state.characters.iter_mut().find(|c| c.id == *target_character_id) else {
                return reject(state, events, "继承目标角色不存在", corr, command);
            };
            if let Err(e) = apply_inheritance_to_card(card, &delta) {
                return reject(state, events, &e, corr, command);
            }
            state.treasury.vault_balance -= cost;
            state.treasury.run_available -= cost;
            if let Some(m) = state.memory_bodies.iter_mut().find(|m| m.memory_id == *memory_id) {
                m.consumed = true;
                m.inheritance_target = Some(target_character_id.clone());
            }
            let record_id = format!("INH-{:04}", state.inheritance_records.len() + 1);
            state.inheritance_records.push(InheritanceRecord {
                record_id: record_id.clone(),
                source_memory_id: memory_id.clone(),
                target_character_id: target_character_id.clone(),
                copied_kind: delta.kind.clone(),
                copied_name: delta.name.clone(),
                before_value: delta.before_value,
                after_value: delta.after_value,
                cost,
                round: state.round,
            });
            state.growth.inheritance_applied_count += 1;
            *state.counters.entry("inheritance_applied".into()).or_insert(0) += 1;
            sync_achievements(state, events, corr);
            let event = events.push(
                "InheritanceApplied",
                Some(target_character_id),
                Some(memory_id),
                serde_json::json!({
                    "record_id": record_id,
                    "source_memory_id": memory_id,
                    "target_character_id": target_character_id,
                    "copied_kind": delta.kind,
                    "copied_name": delta.name,
                    "before_value": delta.before_value,
                    "after_value": delta.after_value,
                    "cost": cost
                }),
                "public",
                "program",
                state.round,
                corr,
                state.save_seq,
            );
            ProgressionOutcome {
                accepted: true,
                message: format!("继承成功：{} {} {} → {}", delta.name, delta.kind, delta.before_value, delta.after_value),
                event_id: Some(event.event_id),
                details: serde_json::json!({"record_id": record_id, "before_value": delta.before_value, "after_value": delta.after_value}),
            }
        }
        ProgressionCommand::SelectWorld { world_id, participant_ids } => {
            if state.world_ended.is_none() {
                return reject(state, events, "仅可在周目结束后切换世界", corr, command);
            }
            let is_new_team_reset = state.team_wipe_pending;
            if !is_new_team_reset && state.scenarios_played.iter().any(|w| w == world_id) {
                return reject(state, events, "该剧本本小队已经跑过，不能再选；全灭并重新组队后才会重新开放", corr, command);
            }
            let ids = match state.party_for(world_id, participant_ids.as_deref()) {
                Ok(ids) => ids,
                Err(e) => return reject(state, events, &e, corr, command),
            };
            // 直接投票或选本也经过局间。仍用上一局出战名单，在换本和刷新生命前完成决定。
            if crate::innate_space::has_pending(state) {
                if let Err(reason) = crate::innate_space::resolve(state, events, corr) {
                    return reject(state, events, reason, corr, command);
                }
            }
            let event = events.push(
                "CycleStarted",
                Some("system"),
                None,
                serde_json::json!({"next_world_id": world_id, "space_level": state.growth.space_level, "participant_ids": ids}),
                "public",
                "program",
                state.round,
                corr,
                state.save_seq,
            );
            if is_new_team_reset {
                state.scenarios_played.clear();
                state.team_wipe_pending = false;
            }
            state.scenarios_played.push(world_id.clone());
            state.lineup = ids.clone();
            ProgressionOutcome {
                accepted: true,
                message: format!("下一周目世界 {}", world_id),
                event_id: Some(event.event_id),
                details: serde_json::json!({"world_id": world_id, "participant_ids": ids}),
            }
        }
        ProgressionCommand::ResolveShopping | ProgressionCommand::AutoShop { .. } => {
            let was_done = state.shop_decisions.is_some();
            match resolve_shopping(state, events, corr) {
                Ok(decisions) => {
                    let receipts: Vec<_> = decisions.iter().flat_map(|d| &d.purchases).collect();
                    let total: i64 = receipts.iter().map(|r| i64::from(r.price)).sum();
                    ProgressionOutcome {
                        accepted: true,
                        message: if was_done { "已读取本次购物记录，未重复消费。".into() }
                        else if receipts.is_empty() { "本次无人购买，个人点数已保留。".into() }
                        else { format!("轮回者自行购入 {} 件物品，共花费 {} 个人点数。", receipts.len(), total) },
                        event_id: events.current_cycle().iter().rev().find(|e| e.event_type == "AutoShopCompleted")
                            .map(|e| e.event_id.clone()),
                        details: serde_json::json!({"purchases":receipts,"total_spent":total,"decisions":decisions}),
                    }
                }
                Err(e) => reject(state, events, &e, corr, command),
            }
        }
        ProgressionCommand::BuyShopItem { character_id, item_id } => {
            if state.world_ended.is_none() {
                return reject(state, events, "仅可在世界结束后用个人点数购物", corr, command);
            }
            let buyer = state.character(character_id)
                .map(|c| c.name.clone())
                .unwrap_or_else(|| character_id.clone());
            match buy_item(state, events, character_id, item_id, corr) {
                Ok(record) => {
                    let event_id = events.entries.last().map(|e| e.event_id.clone());
                    ProgressionOutcome {
                        accepted: true,
                        message: format!("{} 花 {} 个人点数购买了「{}」", buyer, record.price, record.name),
                        event_id,
                        details: serde_json::json!(record),
                    }
                }
                Err(e) => reject(state, events, &e, corr, command),
            }
        }
    }
}

/// 世界结算收入明细（D-015）：评级与奖金全部由程序事实与 `constants.settlement` 求出，AI 文本不参与。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SettlementIncome {
    /// S / A / B / C；玩家中止世界时为 "none"（不发放）。
    pub grade: String,
    pub base: i32,
    pub all_alive_bonus: i32,
    pub zero_death_bonus: i32,
    pub amount: i32,
    pub all_objectives: bool,
    pub all_alive: bool,
    pub zero_death: bool,
    pub summary: String,
}

/// 结算口径（D-015）：
/// - 玩家中止（player_aborted）：不结算任何神力收入；
/// - 通关（world_cleared）：S = 全部目标 + 全员存活 + 零死亡；A = 全部目标 + 全员存活（本局有死亡记录）；
///   B = 通关且「全部目标」或「全员存活」至少满足其一；C = 其余通关情形；
/// - 未通关（world_failed / all_dead / round_limit_reached）：保底 `failed_or_all_dead_grade`（C），无奖金；
/// - 奖金仅在通关时发放：全员存活 +`all_alive_bonus`、零死亡 +`zero_death_bonus`。
/// 全员存活 = 结算时所有角色均存活；零死亡 = 全员存活且本局未出现任何 CharacterDied（`deaths_this_world == 0`）；
/// 全部目标 = 世界声明的全部目标均已完成。
pub fn compute_settlement(state: &EngineState) -> SettlementIncome {
    let rules = &state.constants.settlement;
    let reason = state.world_ended.as_ref().map(|r| r.reason.as_str()).unwrap_or("");
    let all_alive = state.active_characters().next().is_some() && state.active_characters().all(|c| c.alive);
    let zero_death = all_alive && state.deaths_this_world == 0;
    let all_objectives = !state.world.objectives.is_empty()
        && state.world.objectives.iter()
            .all(|o| state.objectives_completed.iter().any(|c| c == &o.objective_id));
    if reason == "player_aborted" {
        return SettlementIncome {
            grade: "none".into(), base: 0, all_alive_bonus: 0, zero_death_bonus: 0, amount: 0,
            all_objectives, all_alive, zero_death,
            summary: "玩家中止世界：本次不结算神力收入".into(),
        };
    }
    let cleared = reason == "world_cleared";
    if !cleared && crate::state::requires_completion(&state.world) {
        return SettlementIncome {
            grade: "none".into(), base: 0, all_alive_bonus: 0, zero_death_bonus: 0, amount: 0,
            all_objectives, all_alive, zero_death,
            summary: "无人通关，出战队员全部阵亡。本次没有神力奖励。".into(),
        };
    }
    let grade = if cleared {
        if all_objectives && all_alive && zero_death { "S" }
        else if all_objectives && all_alive { "A" }
        else if all_objectives || all_alive { "B" }
        else { "C" }
        .to_string()
    } else {
        rules.failed_or_all_dead_grade.clone()
    };
    let base = rules.grade_rewards.get(&grade).copied().unwrap_or(0);
    let all_alive_bonus = if cleared && all_alive { rules.all_alive_bonus } else { 0 };
    let zero_death_bonus = if cleared && zero_death { rules.zero_death_bonus } else { 0 };
    let amount = base + all_alive_bonus + zero_death_bonus;
    let mut summary = if cleared {
        format!("世界结算：{} 级 +{}", grade, base)
    } else {
        format!("世界结算：未通关，保底 {} 级 +{}", grade, base)
    };
    if all_alive_bonus > 0 {
        summary.push_str(&format!(" · 全员存活 +{}", all_alive_bonus));
    }
    if zero_death_bonus > 0 {
        summary.push_str(&format!(" · 零死亡 +{}", zero_death_bonus));
    }
    summary.push_str(&format!(" = {} 神力", amount));
    SettlementIncome {
        grade, base, all_alive_bonus, zero_death_bonus, amount,
        all_objectives, all_alive, zero_death, summary,
    }
}

/// 世界结算时更新进度计数器、生成死亡记忆体并判定成就；随存档原子落盘，不重复更新。
pub fn apply_world_end_progression(
    state: &mut EngineState,
    events: &mut EventBuilder,
    corr: &str,
) {
    let round = state.round;
    if events.entries.iter().any(|e| {
        e.event_type == "ProgressCounterUpdated"
            && e.payload.get("reason").and_then(Value::as_str) == Some("world_end")
            && e.round_id == round
            && e.save_seq == state.save_seq
    }) {
        return;
    }
    let reason = state.world_ended.as_ref().map(|r| r.reason.clone()).unwrap_or_default();
    // 全灭后不立刻重置已跑名单：等主神招募新队员并真正选中下一剧本时，
    // SelectWorld 会检测新队是否仍有活人，成立后清空旧小队的已跑记录。
    if reason == "all_dead" {
        state.team_wipe_pending = true;
    }
    if reason == "world_cleared" {
        *state.counters.entry("worlds_cleared".into()).or_insert(0) += 1;
    }
    let zero_death = state.active_characters().next().is_some() && state.active_characters().all(|c| c.alive);
    if zero_death {
        *state.counters.entry("zero_death_times".into()).or_insert(0) += 1;
    }

    // 死亡角色冻结记忆体，不复活（11.3）；仅冻结公开经历与角色自身认知，不泄漏私聊正文。
    let dead: Vec<(String, String)> = state.characters.iter()
        .filter(|c| state.in_lineup(&c.id))
        .filter(|c| !c.alive)
        .map(|c| (c.id.clone(), c.name.clone()))
        .collect();
    for (character_id, character_name) in dead {
        if state.memory_bodies.iter().any(|m| m.character_id == character_id && m.world_id == state.world.world_id) {
            continue;
        }
        let memory_id = format!("MEM-{}-{}", character_id, state.memory_bodies.len() + 1);
        let public_experiences = state.clues.get(&character_id).cloned().unwrap_or_default()
            .into_iter().map(Value::String).collect::<Vec<_>>();
        let memory = match state.characters.iter().find(|c| c.id == character_id) {
            Some(card) => freeze_memory(card, &state.world.world_id, round, memory_id.clone(), public_experiences, vec![format!("在 {} 的 {} 回合死亡", state.world.world_id, round)]),
            None => continue,
        };
        state.memory_bodies.push(memory);
        state.growth.memory_bodies_created += 1;
        events.push(
            "MemoryCreated",
            Some("system"),
            Some(&character_id),
            serde_json::json!({
                "memory_id": memory_id,
                "character_id": character_id,
                "character_name": character_name,
                "world_id": state.world.world_id,
                "round": round,
                "is_resurrection": false
            }),
            "public",
            "program",
            round,
            corr,
            state.save_seq,
        );
    }

    let max_bodies = state.progression.memory.max_bodies_per_run;
    if state.memory_bodies.len() as u32 > max_bodies {
        state.memory_bodies.truncate(max_bodies as usize);
    }

    if state.treasury.run_spent >= state.progression.world_tiers.reward_tier_up_threshold
        && state.growth.world_tier < state.progression.world_tiers.max_tier
    {
        state.growth.world_tier += 1;
    }

    // D-015 结算收入：每个世界只发放一次（settlement_paid 幂等）。
    let settlement = if state.world_ended.is_some() {
        Some(compute_settlement(state))
    } else {
        None
    };
    let paid = match &settlement {
        Some(s) => apply_settlement_income(state, s.amount),
        None => false,
    };
    // 此处只发印记。不选意图、不升阶、不扣费。
    let innate_marks = if paid { crate::innate_space::award(state) } else { Default::default() };

    // 结束任务后的个人点数：只发给本局出战名单，记在轮回者私账；与神力完全分开。
    // 每次世界结束只结算一次（由本函数开头的 ProgressCounterUpdated 幂等保护）。
    let mut personal_points_awarded = serde_json::Map::new();
    if let Some(s) = &settlement {
        let per_member = state.shop_catalog.personal_points_by_grade.get(&s.grade).copied().unwrap_or(0);
        if per_member > 0 {
            let ids: Vec<String> = state.characters.iter()
                .filter(|c| state.in_lineup(&c.id))
                .map(|c| c.id.clone())
                .collect();
            for id in ids {
                let Some(before) = state.character(&id).map(|c| c.personal_points) else { continue };
                let victory_bonus = crate::arena::victory_bonus(state, &id);
                let amount = per_member.saturating_add(victory_bonus);
                let balance = before.saturating_add(amount);
                if let Some(card) = state.character_mut(&id) {
                    card.personal_points = balance;
                }
                events.push(
                    "PersonalPointsAwarded",
                    Some(&id),
                    None,
                    serde_json::json!({
                        "grade": s.grade,
                        "amount": amount,
                        "victory_bonus": victory_bonus,
                        "balance": balance,
                        "before": before
                    }),
                    "public",
                    "program",
                    round,
                    corr,
                    state.save_seq,
                );
                personal_points_awarded.insert(id, serde_json::json!({"amount": amount, "victory_bonus": victory_bonus, "balance": balance}));
            }
        }
    }

    sync_achievements(state, events, corr);
    let mut payload = serde_json::json!({
        "reason": "world_end",
        "world_end_reason": reason,
        "zero_death": zero_death,
        "counters": state.counters,
        "achievements": state.growth.unlocked_achievements,
        "space_level": state.growth.space_level,
        "world_tier": state.growth.world_tier
    });
    if let Some(s) = &settlement {
        payload["summary"] = serde_json::json!(s.summary);
        payload["settlement_income"] = serde_json::json!(s.amount);
        payload["settlement"] = serde_json::json!({
            "grade": s.grade,
            "base": s.base,
            "all_alive_bonus": s.all_alive_bonus,
            "zero_death_bonus": s.zero_death_bonus,
            "amount": s.amount,
            "paid": paid,
            "all_objectives": s.all_objectives,
            "all_alive": s.all_alive,
            "zero_death": s.zero_death
        });
    }
    if !personal_points_awarded.is_empty() {
        payload["personal_points_awarded"] = serde_json::json!(personal_points_awarded);
    }
    if !innate_marks.is_empty() {
        payload["innate_marks_awarded"] = Value::Object(innate_marks);
    }
    events.push(
        "ProgressCounterUpdated",
        Some("system"),
        None,
        payload,
        "public",
        "program",
        round,
        corr,
        state.save_seq,
    );
}

/// 11.2 天赋 T_CHECK_PLUS1：仅作用于绑定角色本人，每次检定最多 +1。
pub fn talent_check_modifier(state: &EngineState, character_id: &str) -> i32 {
    let active = state.growth.active_talents.get("T_CHECK_PLUS1")
        .is_some_and(|holder| holder == character_id);
    i32::from(active)
}

/// 11.2 天赋 T_FIRST_DEATH_EXEMPTION：每名角色跨局生涯仅触发 1 次，扣 100 神力且 HP=1。
pub fn try_first_death_exemption(
    state: &mut EngineState,
    events: &mut EventBuilder,
    character_id: &str,
    corr: &str,
) -> bool {
    let holder_ok = state.growth.active_talents.get("T_FIRST_DEATH_EXEMPTION")
        .is_some_and(|h| h == character_id);
    if !holder_ok || state.growth.career_death_exemptions.contains(character_id) {
        return false;
    }
    let Some(def) = talent_def(&state.progression, "T_FIRST_DEATH_EXEMPTION") else {
        return false;
    };
    let cost = def.effect.get("cost").and_then(Value::as_i64).unwrap_or(100) as i32;
    if state.treasury.vault_balance < cost || state.treasury.run_available < cost {
        return false;
    }
    let Some(card) = state.characters.iter_mut().find(|c| c.id == character_id) else {
        return false;
    };
    state.treasury.vault_balance -= cost;
    state.treasury.run_available -= cost;
    state.growth.career_death_exemptions.insert(character_id.into());
    card.status.hp = 1;
    card.alive = true;
    events.push(
        "TalentTriggered",
        Some("system"),
        Some(character_id),
        serde_json::json!({"talent_id": "T_FIRST_DEATH_EXEMPTION", "cost": cost, "hp_after": 1}),
        "public",
        "program",
        state.round,
        corr,
        state.save_seq,
    );
    true
}

/// 11.2 天赋 T_AIRDROP_RECOVERABLE：可回收本局空投且尚未被任何角色发现的物品。
pub fn airdrop_recoverable(state: &EngineState, item_id: &str) -> bool {
    if !state.growth.active_talents.contains_key("T_AIRDROP_RECOVERABLE") {
        return false;
    }
    let discovered = state.clues.values().any(|v| v.iter().any(|c| c == item_id))
        || state.inventory.values().any(|v| v.iter().any(|i| i == item_id));
    !discovered
}

pub fn carry_progression(state: &EngineState) -> ProgressionCarry {
    ProgressionCarry {
        growth: state.growth.clone(),
        memory_bodies: state.memory_bodies.clone(),
        inheritance_records: state.inheritance_records.clone(),
        counters: state.counters.clone(),
        recruit_salt: state.recruit_salt,
    }
}

pub fn restore_progression(state: &mut EngineState, carry: ProgressionCarry) {
    state.growth = carry.growth;
    state.memory_bodies = carry.memory_bodies;
    state.inheritance_records = carry.inheritance_records;
    state.counters = carry.counters;
    state.recruit_salt = carry.recruit_salt;
}

/// 桌面端局间（世界结束后）成长裁定：与阶段边界共用同一个 apply_progression_command，
/// 通过 12.1 双槽原子写盘，确保 UI 不自行判断升级条件、不直接修改状态。
pub fn apply_progression_command_to_save(
    save_dir: &Path,
    data_dir: &Path,
    world_id: &str,
    command: &ProgressionCommand,
) -> Result<ProgressionOutcome, String> {
    let data = load_data_dir(data_dir).map_err(|e| e.join("；"))?;
    let world = data.worlds.iter().find(|w| w.world_id == world_id)
        .cloned().ok_or_else(|| format!("世界 {} 不存在", world_id))?;
    let lock = data_version_lock(data_dir, world_id)?;
    let loaded = load_snapshot(save_dir, &data.rules, &lock).map_err(|f| f.to_string())?;
    let (logs, truncated, max_seq) = load_logs_truncated(save_dir, loaded.snapshot.save_seq)?;
    let mut events = EventBuilder::from_entries(logs);
    let mut state = EngineState::from_snapshot(
        &loaded.snapshot, data.constants, data.rules, world
    )?;
    if truncated > 0 {
        events.record_log_tail_truncated(
            truncated, max_seq, state.round, "progression", state.save_seq,
        );
    }
    state.progression = load_progression_config(data_dir).map_err(|e| e.join("；"))?;
    state.shop_catalog = load_shop_catalog(data_dir).map_err(|e| e.join("；"))?;
    state.combat_catalog = load_combat_catalog(data_dir).map_err(|e| e.join("；"))?;
    state.keeper_catalog = load_keeper_catalog(data_dir).map_err(|e| e.join("；"))?;
    let corr = format!("r{}-progression", state.round);
    let outcome = apply_progression_command(&mut state, &mut events, command, &corr);
    // 面板重开或断线重试时，已处理的局间决定不能挤掉上一个可恢复的存档槽。
    if matches!(command, ProgressionCommand::ResolveInnateChoices) && !outcome.accepted {
        return Ok(outcome);
    }
    // 周目边界：切换到下一世界时加载新世界数据、按新世界重算数据版本锁并重置单局状态，
    // 永久成长与继承原样携带（D-011 / D-012）。
    let mut save_lock = lock.clone();
    if outcome.accepted {
        if let ProgressionCommand::SelectWorld { world_id: next_world, .. } = command {
            let next_world_def = data.worlds.iter().find(|w| w.world_id == *next_world)
                .cloned().ok_or_else(|| format!("世界 {} 不存在", next_world))?;
            save_lock = data_version_lock(data_dir, next_world)?;
            state.world = next_world_def;
            let ids = state.lineup.clone();
            state.reset_for_next_cycle(&data.characters);
            state.set_lineup(ids)?;
        }
    }
    state.save_seq += 1;
    crate::persistence::with_save_files(save_dir, || {
        save_snapshot(save_dir, &state.to_snapshot(), &state.rules, &save_lock)?;
        write_logs(save_dir, &events.to_jsonl(), &events.review_jsonl())
    })?;
    Ok(outcome)
}
