// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 核心领域数据结构（规格 4.1 / 4.1.2 / 12.1 / 12.2 / 13）。
//! 纯数据，无 IO；所有价格与规则常量由外部 JSON 注入。

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Broadcast,
    Communication,
    PrivateReply,
    Action,
    Resolve,
    AwaitingIntervention,
    RoundEnd,
    WorldEnd,
}

impl Phase {
    pub const ALL: [Phase; 8] = [
        Phase::Broadcast,
        Phase::Communication,
        Phase::PrivateReply,
        Phase::Action,
        Phase::Resolve,
        Phase::AwaitingIntervention,
        Phase::RoundEnd,
        Phase::WorldEnd,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Phase::Broadcast => "broadcast",
            Phase::Communication => "communication",
            Phase::PrivateReply => "private_reply",
            Phase::Action => "action",
            Phase::Resolve => "resolve",
            Phase::AwaitingIntervention => "awaiting_intervention",
            Phase::RoundEnd => "round_end",
            Phase::WorldEnd => "world_end",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Priority {
    Wait = 0,
    Recon = 1,
    Move = 2,
    Acquire = 3,
    Restrain = 4,
    Lethal = 5,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CheckAttr {
    #[serde(rename = "体魄")]
    Body,
    #[serde(rename = "观察")]
    #[default]
    Observation,
    #[serde(rename = "交际")]
    Social,
    #[serde(rename = "意志")]
    Will,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Difficulty {
    Simple,
    Normal,
    Hard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckType {
    None,
    Check,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Absolute,
    Strong,
    Soft,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Attributes {
    #[serde(rename = "体魄")]
    pub body: i32,
    #[serde(rename = "观察")]
    pub observation: i32,
    #[serde(rename = "交际")]
    pub social: i32,
    #[serde(rename = "意志")]
    pub will: i32,
}

impl Attributes {
    pub fn get(&self, attr: CheckAttr) -> i32 {
        match attr {
            CheckAttr::Body => self.body,
            CheckAttr::Observation => self.observation,
            CheckAttr::Social => self.social,
            CheckAttr::Will => self.will,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Equipment {
    pub id: String,
    pub name: String,
    pub modifier: i32,
    pub applicable_actions: Vec<String>,
    /// 确定性战斗伤害加成（来自武器/护腕等）；不影响 3D6 检定。
    #[serde(default)]
    pub damage_bonus: i32,
    /// 固定减伤（每次受击）；不改写检定。
    #[serde(default)]
    pub armor_bonus: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Boundary {
    pub boundary_id: String,
    pub trigger: String,
    pub forbidden_action: String,
    pub severity: Severity,
    pub refusal_behavior: String,
    pub exception: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CharacterStatus {
    pub hp: i32,
    pub max_hp: i32,
    pub conditions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CharacterCard {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub card_version: String,
    #[serde(default)]
    pub background: String,
    pub motivation: String,
    pub personality: String,
    pub values: Vec<String>,
    pub boundaries: Vec<Boundary>,
    pub speech_style: String,
    pub risk_preference: String,
    pub trust_tendency: String,
    pub attributes: Attributes,
    #[serde(default)]
    pub bloodline: Option<String>,
    pub skills: std::collections::BTreeMap<String, i32>,
    pub equipment: Vec<Equipment>,
    pub status: CharacterStatus,
    #[serde(default)]
    pub memories: Vec<Value>,
    #[serde(default)]
    pub relationships: std::collections::BTreeMap<String, Value>,
    #[serde(default)]
    pub cognition: Vec<Value>,
    /// 轮回者个人点数：只由个人消费，和主神神力（Treasury）分开记账。跨周目保留。
    #[serde(default)]
    pub personal_points: i32,
    /// 通用天赋（商店习得），沿用旧存档字段。没有阶位记录的已学能力默认为 D。
    #[serde(default)]
    pub personal_talents: Vec<String>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub personal_talent_ranks: std::collections::BTreeMap<String, crate::innate::InnateRank>,
    /// 天生固定的个人天赋，从数据结构上就没有等级。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inborn_talent: Option<crate::talents::InbornTalent>,
    /// 神赐。旧存档当前周目不追补，避免读档后改变已提交的行动。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub innate_talent: Option<crate::innate::InnateTalent>,
    #[serde(default)]
    pub current_goal: String,
    pub alive: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fact {
    pub fact_id: String,
    #[serde(rename = "type")]
    pub fact_type: String,
    pub initial_value: Value,
    pub allowed_values: Vec<Value>,
    pub mutable: bool,
    pub visible_to: Vec<String>,
    pub discovered_by: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionDef {
    pub action_id: String,
    pub name: String,
    pub description: String,
    pub target_type: String,
    pub preconditions: Vec<String>,
    pub check_type: CheckType,
    pub difficulty: Difficulty,
    pub costs: std::collections::BTreeMap<String, i32>,
    pub priority: Priority,
    pub success_effects: Vec<String>,
    pub failure_effects: Vec<String>,
    pub visibility: String,
    pub allowed_roles: Vec<String>,
    #[serde(default)]
    pub check_attr: Option<CheckAttr>,
}

impl ActionDef {
    pub fn effective_check_attr(&self) -> CheckAttr {
        self.check_attr.unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Exit {
    pub to_scene_id: String,
    pub via_action_id: String,
    pub locked: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub scene_id: String,
    pub name: String,
    pub description: String,
    pub visible_information: Vec<String>,
    pub exits: Vec<Exit>,
    pub interactables: Vec<String>,
    pub hazards: Vec<String>,
    pub local_rules: Vec<String>,
    pub difficulty_overrides: std::collections::BTreeMap<String, Difficulty>,
    pub facts: Vec<Fact>,
    pub legal_actions: Vec<ActionDef>,
    /// 章节名（可选）：一个场景即一章，转场时随事件交给前端做章节切换提示。
    #[serde(default)]
    pub chapter: String,
    /// 可选：把这一场景关联到一张剧情插图（前端用 key 查图）。
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub image_key: String,
    /// 可选：画面提示（给作者/生图用，不参与玩法）。
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub image_hint: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Objective {
    pub objective_id: String,
    pub description: String,
    #[serde(default)]
    pub hidden: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorldData {
    pub schema_version: u32,
    pub world_data_version: String,
    pub world_id: String,
    pub name: String,
    pub description: String,
    pub world_tier: i32,
    pub max_rounds: u32,
    pub starting_scene_id: String,
    pub scenes: Vec<Scene>,
    pub world_rules: Vec<String>,
    pub objectives: Vec<Objective>,
    /// 数据驱动的目标完成条件（D-012）：objective_id → 全部须满足的客观状态谓词。
    /// 为空时沿用 W01 兼容推导，避免改动既有世界数据哈希与确定性断言。
    #[serde(default)]
    pub objective_rules: std::collections::BTreeMap<String, Vec<String>>,
    pub ending_conditions: std::collections::BTreeMap<String, Vec<String>>,
    pub rewards: std::collections::BTreeMap<String, Value>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Constants {
    pub schema_version: u32,
    pub constants_version: String,
    pub price_tag: String,
    pub interventions: InterventionPrices,
    pub treasury: TreasuryRules,
    pub settlement: SettlementRules,
    pub checks: CheckRules,
    pub ai_budget: AiBudget,
    pub context: ContextBudget,
    pub intervention_clock: InterventionClock,
    pub fixture: FixtureKeys,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InterventionPrices {
    pub air_drop: i32,
    pub rewrite_fact: i32,
    pub reroll: i32,
    pub death_override: i32,
    pub reward_attribute_plus1: i32,
    pub reward_skill_plus1: i32,
    pub reward_bloodline: i32,
    pub per_world_limit: u32,
    pub death_override_per_world_max: u32,
    pub allow_over_limit: bool,
    pub over_limit_settlement_half: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TreasuryRules {
    pub initial_balance: i32,
    pub run_budget_ratio: f64,
    pub rounding: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SettlementRules {
    pub grade_rewards: std::collections::BTreeMap<String, i32>,
    pub all_alive_bonus: i32,
    pub zero_death_bonus: i32,
    pub reward_tier_up_threshold: i32,
    pub failed_or_all_dead_grade: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckRules {
    pub dice_count: u8,
    pub dice_sides: u8,
    pub difficulty: DifficultyTable,
    pub attr_modifier_base: i32,
    pub attr_min: i32,
    pub attr_max: i32,
    pub skill_level_min: i32,
    pub skill_level_max: i32,
    pub skill_modifier_per_level: i32,
    pub equipment_modifier_cap: i32,
    pub other_modifier_cap: i32,
    pub total_modifier_cap_plus: i32,
    pub total_modifier_cap_minus: i32,
    pub check_attr_default: String,
    pub attributes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DifficultyTable {
    pub simple: i32,
    pub normal: i32,
    pub hard: i32,
}

impl DifficultyTable {
    pub fn get(&self, d: Difficulty) -> i32 {
        match d {
            Difficulty::Simple => self.simple,
            Difficulty::Normal => self.normal,
            Difficulty::Hard => self.hard,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AiBudget {
    pub stage_limits_seconds: StageLimits,
    pub round_deadline_seconds: u32,
    pub request_timeout_seconds: u32,
    pub network_retries: u32,
    pub structure_retries_max: u32,
    pub max_tokens: u32,
    pub calls_per_role_per_round: u32,
    pub logical_calls_per_role_per_round: u32,
    pub input_tokens_per_run: Option<u64>,
    pub output_tokens_per_run: Option<u64>,
    pub warning_threshold_ratio: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StageLimits {
    pub communication: u32,
    pub private_reply: u32,
    pub action: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContextBudget {
    pub recent_public_rounds: u32,
    pub public_message_max_chars: u32,
    pub memory_max_chars: u32,
    pub memory_max_items: u32,
    pub input_token_limit: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InterventionClock {
    pub prompt_timeout_seconds: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FixtureKeys {
    pub epoch: u32,
    pub hard_key: Vec<String>,
    pub soft_key: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rules {
    pub schema_version: u32,
    pub rules_version: String,
    pub phase_enum: Vec<String>,
    pub phase_transitions: std::collections::BTreeMap<String, Vec<String>>,
    pub check_formula: String,
    pub attr_modifier_map: std::collections::BTreeMap<String, i32>,
    pub initiative_formula: String,
    pub priority_order: Vec<String>,
    pub priority_labels: std::collections::BTreeMap<String, String>,
    pub world_end_priority: Vec<String>,
    pub modifiers: Vec<Value>,
    pub fallback_actions: Vec<String>,
    pub conflict_reaction_in_rounds: String,
    pub dice_derivation: String,
    pub re_roll_max_index: u8,
}

/// 存档快照：所有可变资产状态必须在同一份快照内（12.1 v1.4）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveSnapshot {
    pub schema_version: u32,
    pub save_seq: u64,
    pub phase: Phase,
    pub round: u32,
    pub world_id: String,
    #[serde(default)]
    pub seed: Option<u64>,
    pub resolve_cursor: Vec<String>,
    pub pending_prompts: Vec<String>,
    pub handled_decision_ids: Vec<String>,
    pub characters: Vec<CharacterCard>,
    pub treasury: Treasury,
    pub interventions: Value,
    pub permanent_growth: Value,
    pub memory_bodies: Vec<Value>,
    pub inheritance_records: Vec<Value>,
    pub progress: Value,
    pub data_version_lock: Value,
    pub clocks: Clocks,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Treasury {
    pub vault_balance: i32,
    pub run_available: i32,
    pub run_spent: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Clocks {
    pub intervention_clock_remaining: Option<f64>,
    pub ai_clock_remaining: Option<f64>,
}

/// 事件日志行（12.2）：save_seq 仅用于审计与日志截断，不参与状态重建。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventEntry {
    pub event_id: String,
    pub timestamp: String,
    pub event_type: String,
    #[serde(default)]
    pub actor_id: Option<String>,
    #[serde(default)]
    pub target_id: Option<String>,
    pub payload: Value,
    pub visibility: String,
    pub source: String,
    pub round_id: u32,
    pub correlation_id: String,
    #[serde(default)]
    pub parent_event_id: Option<String>,
    pub save_seq: u64,
}
