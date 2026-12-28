// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! Engine 运行时状态、效果执行与结束判定（规格 3.4 / 3.5 / 5.4 / 12.1 / 12.2）。
//! 所有客观状态变化只由本模块依据 Core 规则执行，AI 文本不能改写状态。

use std::collections::BTreeMap;

use maingodspace_core::damage::{apply_damage, apply_heal};
use maingodspace_core::model::{
    CharacterCard, Clocks, Constants, Phase, Rules, SaveSnapshot, Treasury, WorldData,
};
use maingodspace_core::progression::{
    InheritanceRecord, MemoryBody, PermanentGrowth, ProgressionConfig,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::command::{ActionIntent, ReceivedPrivate};
use crate::combat::{default_combat_catalog, CombatCatalog};
use crate::events::EventBuilder;
use crate::keeper::{default_keeper_catalog, KeeperCatalog};
use crate::progression::default_progression_config;
use crate::shop::{default_shop_catalog, ShopCatalog};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorldEndRecord {
    pub reason: String,
    pub dropped_reasons: Vec<String>,
    pub round: u32,
}

#[derive(Debug, Clone)]
pub struct EngineState {
    pub constants: Constants,
    pub rules: Rules,
    pub world: WorldData,
    pub characters: Vec<CharacterCard>,
    /// 本局出战名单（state.characters 仍是完整轮回者池）。空 = 兼容旧存档，默认全员出战。
    pub lineup: Vec<String>,
    pub shop_catalog: ShopCatalog,
    pub combat_catalog: CombatCatalog,
    /// 当前周目的敌人余血；缺省时用 combat_catalog 的 max_hp。新周目清空。
    pub enemy_hp: BTreeMap<String, i32>,
    /// AI-KP：剧本 beat 的定义和本局已播出的 beat（跨回合持久化、新周目清空）。
    pub keeper_catalog: KeeperCatalog,
    pub keeper_fired: Vec<String>,
    /// 当前小队在本次存档里已经进入过的剧本名；全灭后成立新队才清空。
    pub scenarios_played: Vec<String>,
    pub team_wipe_pending: bool,
    pub scene_by_character: BTreeMap<String, String>,
    pub facts: BTreeMap<String, Value>,
    pub inventory: BTreeMap<String, Vec<String>>,
    pub clues: BTreeMap<String, Vec<String>>,
    pub phase: Phase,
    pub round: u32,
    pub seed: u64,
    pub save_seq: u64,
    pub treasury: Treasury,
    pub interventions_used: u32,
    pub death_override_used: u32,
    pub resolve_cursor: Vec<String>,
    pub pending_prompts: Vec<String>,
    pub handled_decision_ids: Vec<String>,
    /// 本回合通讯阶段已投递的私聊（阶段中断恢复用，按角色隔离）。
    pub pending_private_inbox: BTreeMap<String, Vec<ReceivedPrivate>>,
    /// 本回合已固化的行动意图（resolve 中断恢复用，避免恢复后重发 AI 调用）。
    pub pending_action_intents: Vec<ActionIntent>,
    pub objectives_completed: Vec<String>,
    pub objectives_impossible: bool,
    pub player_aborted: bool,
    pub settlement_paid: bool,
    /// 本局实际死亡次数（每写一条 CharacterDied 加 1；新周目清零）。
    pub deaths_this_world: u32,
    pub world_ended: Option<WorldEndRecord>,
    pub logical_calls: u32,
    pub request_attempts: u32,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub ai_clock_remaining: f64,
    pub intervention_clock_remaining: f64,
    pub consecutive_invalid_actions: BTreeMap<String, u32>,
    /// P8 永久成长与多周目状态（11.1～11.6），随存档原子落盘。
    pub progression: ProgressionConfig,
    pub growth: PermanentGrowth,
    pub memory_bodies: Vec<MemoryBody>,
    pub inheritance_records: Vec<InheritanceRecord>,
    pub counters: BTreeMap<String, u32>,
    pub recruit_candidates: Vec<CharacterCard>,
    pub recruit_salt: u64,
}

impl EngineState {
    pub fn new(constants: Constants, rules: Rules, world: WorldData, characters: Vec<CharacterCard>) -> Self {
        let mut scene_by_character = BTreeMap::new();
        let mut inventory = BTreeMap::new();
        let mut clues = BTreeMap::new();
        for c in &characters {
            scene_by_character.insert(c.id.clone(), world.starting_scene_id.clone());
            inventory.insert(c.id.clone(), Vec::new());
            clues.insert(c.id.clone(), Vec::new());
        }
        let mut facts = BTreeMap::new();
        for scene in &world.scenes {
            for fact in &scene.facts {
                facts.insert(format!("{}:{}", scene.scene_id, fact.fact_id), fact.initial_value.clone());
            }
        }
        let initial_balance = constants.treasury.initial_balance;
        let budget = (f64::from(initial_balance) * constants.treasury.run_budget_ratio).floor() as i32;
        let intervention_clock = f64::from(constants.intervention_clock.prompt_timeout_seconds);
        let ai_clock = f64::from(constants.ai_budget.round_deadline_seconds);
        let lineup = characters.iter().map(|c| c.id.clone()).collect();
        Self {
            constants,
            rules,
            world,
            characters,
            lineup,
            shop_catalog: default_shop_catalog(),
            combat_catalog: default_combat_catalog(),
            enemy_hp: BTreeMap::new(),
            keeper_catalog: default_keeper_catalog(),
            keeper_fired: Vec::new(),
            scenarios_played: Vec::new(),
            team_wipe_pending: false,
            scene_by_character,
            facts,
            inventory,
            clues,
            phase: Phase::Broadcast,
            round: 1,
            seed: 0,
            save_seq: 1,
            treasury: Treasury { vault_balance: initial_balance, run_available: budget, run_spent: 0 },
            interventions_used: 0,
            death_override_used: 0,
            resolve_cursor: Vec::new(),
            pending_prompts: Vec::new(),
            handled_decision_ids: Vec::new(),
            pending_private_inbox: BTreeMap::new(),
            pending_action_intents: Vec::new(),
            objectives_completed: Vec::new(),
            objectives_impossible: false,
            player_aborted: false,
            settlement_paid: false,
            deaths_this_world: 0,
            world_ended: None,
            logical_calls: 0,
            request_attempts: 0,
            input_tokens: 0,
            output_tokens: 0,
            ai_clock_remaining: ai_clock,
            intervention_clock_remaining: intervention_clock,
            consecutive_invalid_actions: BTreeMap::new(),
            progression: default_progression_config(),
            growth: PermanentGrowth::default(),
            memory_bodies: Vec::new(),
            inheritance_records: Vec::new(),
            counters: BTreeMap::new(),
            recruit_candidates: Vec::new(),
            recruit_salt: 1,
        }
    }

    pub fn scene(&self, character_id: &str) -> &maingodspace_core::model::Scene {
        let scene_id = self.scene_by_character.get(character_id).map(String::as_str).unwrap_or("");
        self.world.scenes.iter().find(|s| s.scene_id == scene_id)
            .unwrap_or_else(|| &self.world.scenes[0])
    }

    pub fn character(&self, character_id: &str) -> Option<&CharacterCard> {
        self.characters.iter().find(|c| c.id == character_id)
    }

    pub fn character_mut(&mut self, character_id: &str) -> Option<&mut CharacterCard> {
        self.characters.iter_mut().find(|c| c.id == character_id)
    }

    pub fn alive_character_ids(&self) -> Vec<String> {
        self.characters.iter().filter(|c| c.alive && self.in_lineup(&c.id)).map(|c| c.id.clone()).collect()
    }

    pub fn in_lineup(&self, id: &str) -> bool {
        self.lineup.is_empty() || self.lineup.iter().any(|x| x == id)
    }

    pub fn active_characters(&self) -> impl Iterator<Item = &CharacterCard> + '_ {
        let lineup = &self.lineup;
        self.characters.iter().filter(move |c| lineup.is_empty() || lineup.iter().any(|x| x == &c.id))
    }

    pub fn checked_lineup(&self, ids: Vec<String>) -> Result<Vec<String>, String> {
        let mut unique: Vec<String> = Vec::new();
        for id in ids {
            if unique.contains(&id) { continue; }
            if !self.characters.iter().any(|c| c.id == id) {
                return Err(format!("出战名单包含不存在的轮回者：{id}"));
            }
            unique.push(id);
        }
        if unique.is_empty() {
            return Err("出战名单至少要有一名轮回者".into());
        }
        let slots = self.progression.space_levels.iter()
            .find(|l| l.level == self.growth.space_level)
            .map(|l| l.character_slots as usize)
            .unwrap_or(usize::MAX);
        if unique.len() > slots {
            return Err(format!("出战人数 {} 超过当前 {} 个名额", unique.len(), slots));
        }
        Ok(unique)
    }

    pub fn set_lineup(&mut self, ids: Vec<String>) -> Result<(), String> {
        self.lineup = self.checked_lineup(ids)?;
        Ok(())
    }

    pub fn fact_value(&self, scene_id: &str, fact_type: &str) -> Option<&Value> {
        let scene = self.world.scenes.iter().find(|s| s.scene_id == scene_id)?;
        let fact = scene.facts.iter().find(|f| f.fact_type == fact_type)?;
        self.facts.get(&format!("{}:{}", scene_id, fact.fact_id))
    }

    /// 3.4 phase 转移合法性（验收 45）：world_end 之后不得再进入任何阶段。
    pub fn set_phase(&mut self, next: Phase) -> Result<(), String> {
        if self.world_ended.is_some() {
            return Err("world_end 已锁存，不得再改变 phase".into());
        }
        let allowed = self.rules.phase_transitions.get(self.phase.as_str());
        if !allowed.is_some_and(|list| list.contains(&next.as_str().to_string())) {
            return Err(format!("非法 phase 转移：{} → {}", self.phase.as_str(), next.as_str()));
        }
        self.phase = next;
        Ok(())
    }

    /// 按 3.5 优先级判定世界结束；只取第一条命中，其余写入 dropped_reasons。
    pub fn decide_world_end(&self) -> Option<(String, Vec<String>)> {
        let mut candidates: Vec<String> = Vec::new();
        if self.player_aborted {
            candidates.push("player_aborted".into());
        }
        if self.active_characters().next().is_some() && self.active_characters().all(|c| !c.alive) {
            candidates.push("all_dead".into());
        }
        if self.objectives_impossible
            && self.world.ending_conditions.contains_key("world_failed") {
            candidates.push("world_failed".into());
        }
        if self.world.ending_conditions.get("world_cleared").is_some_and(|conds| {
            // endings 的数组是“全部满足”的 AND 条件：无光的灯塔要求 O01 与 O02
            // 都完成，不能只完成一个目标就通关。
            !conds.is_empty() && conds.iter().all(|c| {
                c.strip_prefix("objective:").is_some_and(|id| self.objectives_completed.iter().any(|o| o == id))
            })
        }) {
            candidates.push("world_cleared".into());
        }
        // D-027：不再按回合数强制截断。世界只会在目标达成、失败、全员倒下或
        // 主神中止时结算；旧存档里已经锁存的 round_limit_reached 仍可正常恢复。
        let priority = &self.rules.world_end_priority;
        candidates.sort_by_key(|c| priority.iter().position(|p| p == c).unwrap_or(usize::MAX));
        candidates.dedup();
        candidates.first().map(|reason| (reason.clone(), candidates[1..].to_vec()))
    }

    /// 3.5 判定时点：resolve 全部完成且 pending_prompts / resolve_cursor 清空后只判一次。
    pub fn lock_world_end(&mut self) {
        if self.world_ended.is_some() {
            return;
        }
        if !self.pending_prompts.is_empty() || !self.resolve_cursor.is_empty() {
            return;
        }
        if let Some((reason, dropped_reasons)) = self.decide_world_end() {
            self.world_ended = Some(WorldEndRecord { reason, dropped_reasons, round: self.round });
            self.phase = Phase::WorldEnd;
            self.resolve_cursor.clear();
        }
    }

    /// 根据程序可解释的状态推导目标完成（验收 5 / 54 / D-012）：
    /// 世界声明 objective_rules 时按数据驱动谓词逐条求值；未声明时沿用 W01 兼容推导。
    pub fn refresh_objectives(&mut self) {
        if !self.world.objective_rules.is_empty() {
            for (objective_id, conditions) in &self.world.objective_rules {
                if self.objectives_completed.iter().any(|o| o == objective_id) {
                    continue;
                }
                if conditions.iter().all(|c| self.objective_condition_holds(c)) {
                    self.objectives_completed.push(objective_id.clone());
                }
            }
            return;
        }
        // W01 兼容推导：
        // O01「找到离开旧站的可验证路径」须取得库房内 I05（含出口标识）；
        // O02「至少一名角色带回可交易情报」由大厅平面图线索 c03 或 I05 满足。
        if self.clues.values().any(|v| v.iter().any(|c| c == "c03"))
            && !self.objectives_completed.contains(&"O02".to_string()) {
            self.objectives_completed.push("O02".into());
        }
        if self.inventory.values().any(|v| v.iter().any(|i| i == "I05")) {
            for obj in ["O01", "O02"] {
                if !self.objectives_completed.contains(&obj.to_string()) {
                    self.objectives_completed.push(obj.into());
                }
            }
        }
    }

    /// objective_rules 的客观状态谓词求值；只认程序事实，不解析 AI 文本。
    pub(crate) fn objective_condition_holds(&self, cond: &str) -> bool {
        if cond == "all_alive" {
            return self.active_characters().next().is_some() && self.active_characters().all(|c| c.alive);
        }
        if let Some(clue_id) = cond.strip_prefix("clue:") {
            return self.clues.values().any(|v| v.iter().any(|c| c == clue_id));
        }
        if let Some(item_id) = cond.strip_prefix("item:") {
            return self.inventory.values().any(|v| v.iter().any(|i| i == item_id));
        }
        if let Some(enemy_id) = cond.strip_prefix("enemy_defeated:") {
            return crate::combat::enemy_current_hp(self, enemy_id) <= 0;
        }
        if let Some(beat_id) = cond.strip_prefix("keeper_beat:") {
            return self.keeper_fired.iter().any(|b| b == beat_id);
        }
        if let Some(spec) = cond.strip_prefix("fact:") {
            let (target, expected) = spec.split_once('=').unwrap_or((spec, ""));
            let (scene_id, fact_id) = target.split_once(':').unwrap_or((target, ""));
            let expected_value: Value = match expected {
                "true" => Value::Bool(true),
                "false" => Value::Bool(false),
                _ => expected.parse::<i64>().map(Value::from)
                    .unwrap_or_else(|_| Value::String(expected.to_string())),
            };
            return self.world.scenes.iter().find(|s| s.scene_id == scene_id)
                .and_then(|s| s.facts.iter().find(|f| f.fact_id == fact_id || f.fact_type == fact_id))
                .and_then(|f| self.facts.get(&format!("{}:{}", scene_id, f.fact_id)))
                == Some(&expected_value);
        }
        false
    }

    /// 执行数据定义的成功/失败效果；任何无合法来源的物品或不可变事实一律拒绝并留痕。
    pub fn apply_effect(
        &mut self,
        effect: &str,
        actor: &str,
        events: &mut EventBuilder,
        correlation_id: &str,
    ) -> Vec<String> {
        let mut errs = Vec::new();
        let scene_id = self.scene_by_character.get(actor).cloned().unwrap_or_default();
        let mut new_scene: Option<String> = None;
        if let Some(to) = effect.strip_prefix("scene:") {
            let scene = self.scene(actor);
            let legal = scene.exits.iter().any(|e| e.to_scene_id == to && !e.locked)
                && self.world.scenes.iter().any(|s| s.scene_id == to);
            if legal {
                new_scene = Some(to.to_string());
            } else {
                errs.push(format!("效果 {} 被拒：转场未在数据中定义或已锁定", effect));
            }
        } else if let Some(spec) = effect.strip_prefix("fact:") {
            let (fact_ref, value) = spec.split_once('=').unwrap_or((spec, ""));
            let parsed: Value = match value {
                "true" => Value::Bool(true),
                "false" => Value::Bool(false),
                _ => value.parse::<i64>().map(Value::from).unwrap_or_else(|_| Value::String(value.to_string())),
            };
            let found = self.world.scenes.iter().find(|s| s.scene_id == scene_id)
                .and_then(|s| {
                    // 数据中的效果可写完整 fact id（如 fact:灯室:塔灯=true），因为同一
                    // 场景可能有两个同 type 的事实（灯座/塔灯）。裸名字仍按旧 type 兼容。
                    if let Some((effect_scene, fact_id)) = fact_ref.split_once(':') {
                        if effect_scene != scene_id { return None; }
                        s.facts.iter().find(|f| f.fact_id == fact_id)
                    } else {
                        s.facts.iter().find(|f| f.fact_type == fact_ref)
                    }
                });
            match found {
                Some(f) if f.mutable
                    && (f.visible_to.iter().any(|v| v == "all" || v == actor)
                        || f.discovered_by.iter().any(|d| d == actor))
                    && f.allowed_values.contains(&parsed) => {
                    self.facts.insert(format!("{}:{}", scene_id, f.fact_id), parsed.clone());
                    events.push("WorldFactChanged", Some(actor), None,
                        serde_json::json!({"scene_id": scene_id, "fact_id": f.fact_id, "fact_type": f.fact_type, "new": parsed}),
                        "public", "program", self.round, correlation_id, self.save_seq);
                    // 事实解锁（"unlocked" / true）同步解锁当前场景的锁定出口，供同回合后续行动动态重验。
                    if parsed == Value::String("unlocked".into()) || parsed == Value::Bool(true) {
                        let mut opened = Vec::new();
                        if let Some(scene) = self.world.scenes.iter_mut().find(|s| s.scene_id == scene_id) {
                            for exit in &mut scene.exits {
                                if exit.locked {
                                    exit.locked = false;
                                    opened.push(exit.to_scene_id.clone());
                                }
                            }
                        }
                        for to in opened {
                            events.push("WorldAdvanced", Some(actor), None,
                                serde_json::json!({"exit_unlocked": to}),
                                "public", "program", self.round, correlation_id, self.save_seq);
                        }
                    }
                }
                _ => errs.push(format!("效果 {} 被拒：事实不存在、不可变或值不在允许集合", effect)),
            }
        } else if let Some(item_id) = effect.strip_prefix("item_granted:") {
            let allowed = self.world.rewards.get("items").and_then(|v| v.as_array())
                .is_some_and(|arr| arr.iter().any(|v| v.as_str() == Some(item_id)));
            if allowed {
                let inv = self.inventory.entry(actor.to_string()).or_default();
                if !inv.iter().any(|i| i == item_id) {
                    inv.push(item_id.to_string());
                    events.push("ItemGranted", Some(actor), None,
                        serde_json::json!({"item_id": item_id, "source": "scene_action"}),
                        "public", "program", self.round, correlation_id, self.save_seq);
                }
            } else {
                errs.push(format!("效果 {} 被拒：物品未在数据表定义，AI 不得凭空生成物品", effect));
            }
        } else if let Some(clue_id) = effect.strip_prefix("gain_clue:") {
            let clues = self.clues.entry(actor.to_string()).or_default();
            if !clues.iter().any(|c| c == clue_id) {
                clues.push(clue_id.to_string());
            }
            events.push("WorldFactChanged", Some(actor), None,
                serde_json::json!({"clue_id": clue_id, "scope": "discovered"}),
                "public", "program", self.round, correlation_id, self.save_seq);
        } else if let Some(enemy_id) = effect.strip_prefix("strike:") {
            if let Err(e) = crate::combat::resolve_strike(self, events, actor, enemy_id, correlation_id) {
                errs.push(e);
            }
        } else if let Some(amount) = effect.strip_prefix("damage:") {
            if let Ok(dmg) = amount.parse::<i32>() {
                let (round, save_seq) = (self.round, self.save_seq);
                let mut died_now = false;
                if let Some(c) = self.character_mut(actor) {
                    let (new_hp, died) = apply_damage(c.status.hp, dmg);
                    c.status.hp = new_hp;
                    events.push("DamageApplied", Some(actor), None,
                        serde_json::json!({"amount": dmg, "hp_after": new_hp}),
                        "public", "program", round, correlation_id, save_seq);
                    if died {
                        c.alive = false;
                        died_now = true;
                        events.push("CharacterDied", Some(actor), None,
                            serde_json::json!({"cause": "damage"}),
                            "public", "program", round, correlation_id, save_seq);
                    }
                }
                if died_now {
                    self.deaths_this_world = self.deaths_this_world.saturating_add(1);
                }
            } else {
                errs.push(format!("效果 {} 伤害数值非法", effect));
            }
        } else if let Some(amount) = effect.strip_prefix("heal:") {
            if let Ok(amt) = amount.parse::<i32>() {
                let (round, save_seq) = (self.round, self.save_seq);
                if let Some(c) = self.character_mut(actor) {
                    c.status.hp = apply_heal(c.status.hp, c.status.max_hp, amt);
                    let hp_after = c.status.hp;
                    events.push("WorldAdvanced", Some(actor), None,
                        serde_json::json!({"heal": amt, "hp_after": hp_after}),
                        "public", "program", round, correlation_id, save_seq);
                }
            }
        } else if matches!(effect, "reveal_visible_information" | "noise_alert" | "no_clue" | "no_item") {
            events.push("WorldAdvanced", Some(actor), None,
                serde_json::json!({"effect": effect}),
                "public", "program", self.round, correlation_id, self.save_seq);
        } else {
            errs.push(format!("效果 {} 未在数据规则中定义，拒绝执行", effect));
        }
        if let Some(to) = new_scene {
            self.scene_by_character.insert(actor.to_string(), to.clone());
            events.push("WorldAdvanced", Some(actor), None,
                serde_json::json!({"scene_from": scene_id, "scene_to": to}),
                "public", "program", self.round, correlation_id, self.save_seq);
        }
        self.refresh_objectives();
        errs
    }

    /// 新周目初始化（11.1～11.6 / 12.1）：重置单局世界状态与本局预算，
    /// 仅保留跨周目携带的永久成长、记忆体、继承记录、进度计数器与数据配置。
    /// 角色卡保留已继承的属性/技能与已招募成员，装备与底线回到数据模板起点（D-011）。
    pub fn reset_for_next_cycle(&mut self, templates: &[CharacterCard]) {
        let start_scene = self.world.starting_scene_id.clone();
        for card in &mut self.characters {
            let kept_shop_equipment: Vec<maingodspace_core::model::Equipment> = card.equipment.iter()
                .filter(|e| e.id.starts_with("SHOP_"))
                .cloned()
                .collect();
            if let Some(template) = templates.iter().find(|t| t.id == card.id) {
                let mut equipment = template.equipment.clone();
                for item in kept_shop_equipment {
                    if !equipment.iter().any(|e| e.id == item.id) {
                        equipment.push(item);
                    }
                }
                card.equipment = equipment;
                card.boundaries = template.boundaries.clone();
            } else {
                card.equipment = kept_shop_equipment;
            }
            card.status.hp = card.status.max_hp;
            card.alive = true;
            card.cognition.clear();
            card.relationships.clear();
        }
        let mut scene_by_character = BTreeMap::new();
        let mut inventory = BTreeMap::new();
        let mut clues = BTreeMap::new();
        for c in &self.characters {
            scene_by_character.insert(c.id.clone(), start_scene.clone());
            inventory.insert(c.id.clone(), Vec::new());
            clues.insert(c.id.clone(), Vec::new());
        }
        let mut facts = BTreeMap::new();
        for scene in &self.world.scenes {
            for fact in &scene.facts {
                facts.insert(format!("{}:{}", scene.scene_id, fact.fact_id), fact.initial_value.clone());
            }
        }
        self.scene_by_character = scene_by_character;
        self.inventory = inventory;
        self.clues = clues;
        self.facts = facts;
        self.round = 1;
        self.phase = Phase::Broadcast;
        self.world_ended = None;
        self.player_aborted = false;
        self.settlement_paid = false;
        self.deaths_this_world = 0;
        self.objectives_completed.clear();
        self.objectives_impossible = false;
        self.resolve_cursor.clear();
        self.pending_prompts.clear();
        self.handled_decision_ids.clear();
        self.pending_private_inbox.clear();
        self.pending_action_intents.clear();
        self.consecutive_invalid_actions.clear();
        self.interventions_used = 0;
        self.death_override_used = 0;
        self.logical_calls = 0;
        self.request_attempts = 0;
        self.input_tokens = 0;
        self.output_tokens = 0;
        self.ai_clock_remaining = f64::from(self.constants.ai_budget.round_deadline_seconds);
        self.intervention_clock_remaining = f64::from(self.constants.intervention_clock.prompt_timeout_seconds);
        self.recruit_candidates.clear();
        self.recruit_salt = self.recruit_salt.wrapping_add(1).max(1);
        // 新周目按当前金库余额与 constants.treasury.run_budget_ratio 刷新本局可用神力。
        let budget = (f64::from(self.treasury.vault_balance) * self.constants.treasury.run_budget_ratio)
            .floor().max(0.0) as i32;
        self.treasury.run_available = budget.min(self.treasury.vault_balance);
        self.treasury.run_spent = 0;
        self.enemy_hp.clear();
        self.keeper_fired.clear();
        self.lineup = self.characters.iter().map(|c| c.id.clone()).collect();
    }

    /// 12.1 单文件存档快照：所有可变资产状态与三个续跑字段在同一份快照内。
    pub fn to_snapshot(&self) -> SaveSnapshot {
        let unlocked_exits: Vec<[String; 2]> = self.world.scenes.iter().flat_map(|s| {
            s.exits.iter().filter(|e| !e.locked)
                .map(move |e| [s.scene_id.clone(), e.to_scene_id.clone()])
        }).collect();
        SaveSnapshot {
            schema_version: 1,
            save_seq: self.save_seq,
            phase: self.phase,
            round: self.round,
            world_id: self.world.world_id.clone(),
            seed: Some(self.seed),
            resolve_cursor: self.resolve_cursor.clone(),
            pending_prompts: self.pending_prompts.clone(),
            handled_decision_ids: self.handled_decision_ids.clone(),
            characters: self.characters.clone(),
            treasury: self.treasury.clone(),
            interventions: serde_json::json!({
                "used": self.interventions_used,
                "death_override_used": self.death_override_used
            }),
            permanent_growth: serde_json::to_value(&self.growth).expect("PermanentGrowth 序列化 infallible"),
            memory_bodies: self.memory_bodies.iter()
                .map(|m| serde_json::to_value(m).expect("MemoryBody 序列化 infallible"))
                .collect(),
            inheritance_records: self.inheritance_records.iter()
                .map(|r| serde_json::to_value(r).expect("InheritanceRecord 序列化 infallible"))
                .collect(),
            progress: serde_json::json!({
                "counters": self.counters,
                "achievements": self.growth.unlocked_achievements,
                "progression_version": self.progression.progression_version,
                "recruit_candidates": self.recruit_candidates,
                "recruit_salt": self.recruit_salt,
                "lineup": self.lineup,
                "enemy_hp": self.enemy_hp,
                "keeper_fired": self.keeper_fired,
                "scenarios_played": self.scenarios_played,
                "team_wipe_pending": self.team_wipe_pending,
                "logical_calls": self.logical_calls,
                "request_attempts": self.request_attempts,
                "input_tokens": self.input_tokens,
                "output_tokens": self.output_tokens,
                "objectives_completed": self.objectives_completed,
                "objectives_impossible": self.objectives_impossible,
                "player_aborted": self.player_aborted,
                "settlement_paid": self.settlement_paid,
                "deaths_this_world": self.deaths_this_world,
                "world_ended": self.world_ended,
                "consecutive_invalid_actions": self.consecutive_invalid_actions,
                "scene_by_character": self.scene_by_character,
                "facts": self.facts,
                "inventory": self.inventory,
                "clues": self.clues,
                "unlocked_exits": unlocked_exits,
                "pending_private_inbox": self.pending_private_inbox,
                "pending_action_intents": self.pending_action_intents
            }),
            data_version_lock: serde_json::json!({
                "world_data_version": self.world.world_data_version,
                "rules_version": self.rules.rules_version,
                "constants_version": self.constants.constants_version
            }),
            clocks: Clocks {
                intervention_clock_remaining: Some(self.intervention_clock_remaining),
                ai_clock_remaining: Some(self.ai_clock_remaining),
            },
        }
    }

    /// 12.1 状态重建只读快照；不读事件日志反推任何游戏状态。
    pub fn from_snapshot(
        snap: &SaveSnapshot,
        constants: Constants,
        rules: Rules,
        mut world: WorldData,
    ) -> Result<Self, String> {
        if world.world_id != snap.world_id {
            return Err(format!("快照世界 {} 与当前数据 {} 不一致", snap.world_id, world.world_id));
        }
        let lock = &snap.data_version_lock;
        for (key, expected) in [
            ("world_data_version", world.world_data_version.as_str()),
            ("rules_version", rules.rules_version.as_str()),
            ("constants_version", constants.constants_version.as_str()),
        ] {
            if let Some(saved) = lock.get(key).and_then(Value::as_str) {
                if saved != expected {
                    return Err(format!("快照锁定数据版本 {}：存档={}，当前={}（禁止自动套用新版）", key, saved, expected));
                }
            }
        }
        let get = |key: &str| snap.progress.get(key).cloned().unwrap_or(Value::Null);
        let parse = |key: &str, default: Value| -> Value {
            let v = get(key);
            if v.is_null() { default } else { v }
        };
        let scene_by_character: BTreeMap<String, String> = serde_json::from_value(
            parse("scene_by_character", serde_json::json!({}))
        ).map_err(|e| format!("恢复 scene_by_character 失败：{}", e))?;
        let facts: BTreeMap<String, Value> = serde_json::from_value(
            parse("facts", serde_json::json!({}))
        ).map_err(|e| format!("恢复 facts 失败：{}", e))?;
        let inventory: BTreeMap<String, Vec<String>> = serde_json::from_value(
            parse("inventory", serde_json::json!({}))
        ).map_err(|e| format!("恢复 inventory 失败：{}", e))?;
        let clues: BTreeMap<String, Vec<String>> = serde_json::from_value(
            parse("clues", serde_json::json!({}))
        ).map_err(|e| format!("恢复 clues 失败：{}", e))?;
        let objectives_completed: Vec<String> = serde_json::from_value(
            parse("objectives_completed", serde_json::json!([]))
        ).map_err(|e| format!("恢复 objectives_completed 失败：{}", e))?;
        let consecutive_invalid_actions: BTreeMap<String, u32> = serde_json::from_value(
            parse("consecutive_invalid_actions", serde_json::json!({}))
        ).map_err(|e| format!("恢复 consecutive_invalid_actions 失败：{}", e))?;
        let pending_private_inbox: BTreeMap<String, Vec<ReceivedPrivate>> = serde_json::from_value(
            parse("pending_private_inbox", serde_json::json!({}))
        ).map_err(|e| format!("恢复 pending_private_inbox 失败：{}", e))?;
        let pending_action_intents: Vec<ActionIntent> = serde_json::from_value(
            parse("pending_action_intents", serde_json::json!([]))
        ).map_err(|e| format!("恢复 pending_action_intents 失败：{}", e))?;
        let world_ended: Option<WorldEndRecord> = serde_json::from_value(
            parse("world_ended", Value::Null)
        ).map_err(|e| format!("恢复 world_ended 失败：{}", e))?;
        let unlocked_exits: Vec<[String; 2]> = serde_json::from_value(
            parse("unlocked_exits", serde_json::json!([]))
        ).unwrap_or_default();
        for pair in unlocked_exits {
            if let (Some(scene_id), Some(to_scene)) = (pair.first(), pair.get(1)) {
                if let Some(scene) = world.scenes.iter_mut().find(|s| &s.scene_id == scene_id) {
                    for exit in &mut scene.exits {
                        if &exit.to_scene_id == to_scene {
                            exit.locked = false;
                        }
                    }
                }
            }
        }
        let intervention_clock = f64::from(constants.intervention_clock.prompt_timeout_seconds);
        let ai_clock = f64::from(constants.ai_budget.round_deadline_seconds);
        let growth: PermanentGrowth = serde_json::from_value(snap.permanent_growth.clone())
            .unwrap_or_default();
        let memory_bodies: Vec<MemoryBody> = snap.memory_bodies.iter()
            .filter_map(|v| serde_json::from_value(v.clone()).ok())
            .collect();
        let inheritance_records: Vec<InheritanceRecord> = snap.inheritance_records.iter()
            .filter_map(|v| serde_json::from_value(v.clone()).ok())
            .collect();
        let counters: BTreeMap<String, u32> = serde_json::from_value(
            parse("counters", serde_json::json!({}))
        ).unwrap_or_default();
        let recruit_candidates: Vec<CharacterCard> = serde_json::from_value(
            parse("recruit_candidates", serde_json::json!([]))
        ).unwrap_or_default();
        let recruit_salt = get("recruit_salt").as_u64().unwrap_or(1);
        let saved_lineup: Vec<String> = serde_json::from_value(
            parse("lineup", serde_json::json!([]))
        ).unwrap_or_default();
        let lineup = if saved_lineup.is_empty() {
            snap.characters.iter().map(|c| c.id.clone()).collect()
        } else {
            saved_lineup
        };
        let enemy_hp: BTreeMap<String, i32> = serde_json::from_value(
            parse("enemy_hp", serde_json::json!({}))
        ).unwrap_or_default();
        let keeper_fired: Vec<String> = serde_json::from_value(
            parse("keeper_fired", serde_json::json!([]))
        ).unwrap_or_default();
        let scenarios_played: Vec<String> = serde_json::from_value(
            parse("scenarios_played", serde_json::json!([]))
        ).unwrap_or_default();
        let team_wipe_pending = get("team_wipe_pending").as_bool().unwrap_or(false);
        Ok(Self {
            constants,
            rules,
            world,
            characters: snap.characters.clone(),
            lineup,
            shop_catalog: default_shop_catalog(),
            combat_catalog: default_combat_catalog(),
            enemy_hp,
            keeper_catalog: default_keeper_catalog(),
            keeper_fired,
            scenarios_played,
            team_wipe_pending,
            scene_by_character,
            facts,
            inventory,
            clues,
            phase: snap.phase,
            round: snap.round,
            seed: snap.seed.unwrap_or(0),
            save_seq: snap.save_seq,
            treasury: snap.treasury.clone(),
            interventions_used: snap.interventions.get("used").and_then(Value::as_u64).unwrap_or(0) as u32,
            death_override_used: snap.interventions.get("death_override_used").and_then(Value::as_u64).unwrap_or(0) as u32,
            resolve_cursor: snap.resolve_cursor.clone(),
            pending_prompts: snap.pending_prompts.clone(),
            handled_decision_ids: snap.handled_decision_ids.clone(),
            pending_private_inbox,
            pending_action_intents,
            objectives_completed,
            objectives_impossible: get("objectives_impossible").as_bool().unwrap_or(false),
            player_aborted: get("player_aborted").as_bool().unwrap_or(false),
            settlement_paid: get("settlement_paid").as_bool().unwrap_or(false),
            deaths_this_world: get("deaths_this_world").as_u64().unwrap_or(0) as u32,
            world_ended,
            logical_calls: get("logical_calls").as_u64().unwrap_or(0) as u32,
            request_attempts: get("request_attempts").as_u64().unwrap_or(0) as u32,
            input_tokens: get("input_tokens").as_u64().unwrap_or(0),
            output_tokens: get("output_tokens").as_u64().unwrap_or(0),
            ai_clock_remaining: snap.clocks.ai_clock_remaining.unwrap_or(ai_clock),
            intervention_clock_remaining: snap.clocks.intervention_clock_remaining.unwrap_or(intervention_clock),
            consecutive_invalid_actions,
            progression: default_progression_config(),
            growth,
            memory_bodies,
            inheritance_records,
            counters,
            recruit_candidates,
            recruit_salt,
        })
    }
}
