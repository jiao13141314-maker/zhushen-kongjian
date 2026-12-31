// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 11.1～11.6 / 4.1.1 / 4.5 永久成长与多周目的纯函数层：
//! 空间等级、天赋池、记忆分层与记忆体、继承、招募、成就与进度计数器。
//! 无 IO、无 UI、无系统随机源；所有随机性由 Engine 注入 seed 后确定性派生。

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::model::{Attributes, CharacterCard, Severity};

pub const ATTRIBUTE_NAMES: [&str; 4] = ["体魄", "观察", "交际", "意志"];
pub const TALENT_TRIGGERS: [&str; 3] = ["check", "death", "air_drop"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpaceLevelDef {
    pub level: u32,
    pub title: String,
    pub character_slots: u32,
    pub worlds: Vec<String>,
    pub unlock: String,
    pub upgrade_cost: i32,
    #[serde(default)]
    pub required_counters: BTreeMap<String, u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TalentDef {
    pub talent_id: String,
    pub name: String,
    pub trigger: String,
    pub effect: BTreeMap<String, Value>,
    pub limit: String,
    pub min_space_level: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MemoryDef {
    pub max_bodies_per_run: u32,
    pub frozen_fields: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InheritanceDef {
    pub copies_per_inheritance: u32,
    pub attribute_cap: i32,
    pub skill_cap: i32,
    pub cost: i32,
    pub max_per_character: u32,
    pub require_memory_body: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecruitmentDef {
    pub cost: i32,
    pub candidates_per_recruit: u32,
    pub max_refreshes_per_run: u32,
    pub tendencies: Vec<String>,
    pub attribute_ranges: BTreeMap<String, BTreeMap<String, [i32; 2]>>,
    pub required_boundary_severity: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AchievementDef {
    pub threshold: u32,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorldTiersDef {
    pub reward_tier_up_threshold: i32,
    pub max_tier: i32,
}

/// 与 data/progression.json 一一对应；所有阈值、成本与限制均来自配置。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProgressionConfig {
    pub schema_version: u32,
    pub progression_version: String,
    pub space_levels: Vec<SpaceLevelDef>,
    pub talents: Vec<TalentDef>,
    pub talent_slots_by_level: BTreeMap<String, u32>,
    pub memory: MemoryDef,
    pub inheritance: InheritanceDef,
    pub recruitment: RecruitmentDef,
    /// 单独加载 talents/innate.json，旧数据包可以没有神赐。
    #[serde(skip)]
    pub innate: Option<crate::innate::InnateCatalog>,
    #[serde(skip)]
    pub inborn: Option<crate::talents::InbornCatalog>,
    #[serde(skip)]
    pub common: Option<crate::talents::CommonCatalog>,
    pub achievements: BTreeMap<String, AchievementDef>,
    pub world_tiers: WorldTiersDef,
}

/// 永久成长状态：随存档原子落盘，跨周目有效。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PermanentGrowth {
    pub space_level: u32,
    pub active_talents: BTreeMap<String, String>,
    pub unlocked_achievements: Vec<String>,
    pub recruitment_refreshes: u32,
    pub career_death_exemptions: BTreeSet<String>,
    pub world_tier: i32,
    pub memory_bodies_created: u32,
    pub inheritance_applied_count: u32,
    pub recruited_count: u32,
}

impl Default for PermanentGrowth {
    fn default() -> Self {
        Self {
            space_level: 1,
            active_talents: BTreeMap::new(),
            unlocked_achievements: Vec::new(),
            recruitment_refreshes: 0,
            career_death_exemptions: BTreeSet::new(),
            world_tier: 1,
            memory_bodies_created: 0,
            inheritance_applied_count: 0,
            recruited_count: 0,
        }
    }
}

/// 11.2.1 记忆分层中的「死亡后记忆体」冻结载荷；不是角色复活。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrozenMemory {
    pub experiences: Vec<Value>,
    pub skills: BTreeMap<String, i32>,
    pub attributes: Attributes,
    pub relationships: BTreeMap<String, Value>,
    pub key_memories: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MemoryBody {
    pub memory_id: String,
    pub character_id: String,
    pub character_name: String,
    pub world_id: String,
    pub round: u32,
    pub frozen: FrozenMemory,
    pub consumed: bool,
    pub inheritance_target: Option<String>,
}

/// 11.4 继承记录：来源记忆体、复制内容、改前值、改后值全部可追踪。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InheritanceRecord {
    pub record_id: String,
    pub source_memory_id: String,
    pub target_character_id: String,
    pub copied_kind: String,
    pub copied_name: String,
    pub before_value: i32,
    pub after_value: i32,
    pub cost: i32,
    pub round: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InheritanceDelta {
    pub kind: String,
    pub name: String,
    pub before_value: i32,
    pub after_value: i32,
}

pub fn validate_progression_config(c: &ProgressionConfig) -> Vec<String> {
    let mut errs = Vec::new();
    if c.schema_version != 1 {
        errs.push("progression: schema_version 必须为 1".into());
    }
    if c.space_levels.len() != 5
        || c.space_levels.iter().enumerate().any(|(i, l)| l.level != (i + 1) as u32)
    {
        errs.push("progression: space_levels 必须连续覆盖 1～5 级".into());
    }
    for (i, level) in c.space_levels.iter().enumerate() {
        if level.upgrade_cost < 0 {
            errs.push(format!("progression: 等级 {} 升级消耗不得为负", level.level));
        }
        if i > 0 && level.character_slots < c.space_levels[i - 1].character_slots {
            errs.push(format!("progression: 等级 {} 角色槽位不得倒退", level.level));
        }
    }
    if c.inheritance.copies_per_inheritance != 1 {
        errs.push("progression: 每次继承只复制 1 项（11.4 v1.3）".into());
    }
    if c.inheritance.attribute_cap != 5 {
        errs.push("progression: 继承后属性上限必须为 5（11.4 v1.3）".into());
    }
    if c.inheritance.skill_cap < 1 || c.inheritance.skill_cap > 3 {
        errs.push("progression: 技能上限须在 1～3".into());
    }
    if !c.inheritance.require_memory_body {
        errs.push("progression: 继承必须依赖记忆体（11.3 / 11.4）".into());
    }
    if c.recruitment.required_boundary_severity != "absolute" {
        errs.push("progression: 招募角色必须含 absolute 底线（4.1.2）".into());
    }
    if c.recruitment.candidates_per_recruit == 0
        || c.recruitment.cost < 0
        || c.recruitment.max_refreshes_per_run > 10
    {
        errs.push("progression: 招募成本/候选数/刷新限制不合法".into());
    }
    for t in &c.talents {
        if !TALENT_TRIGGERS.contains(&t.trigger.as_str()) {
            errs.push(format!("progression: 天赋 {} trigger 未定义", t.talent_id));
        }
        if !(1..=5).contains(&t.min_space_level) {
            errs.push(format!("progression: 天赋 {} min_space_level 越界", t.talent_id));
        }
        if t.limit.trim().is_empty() || t.effect.is_empty() {
            errs.push(format!("progression: 天赋 {} 必须写明触发效果与限制（11.2）", t.talent_id));
        }
    }
    for (key, ach) in &c.achievements {
        if ach.threshold == 0 || ach.label.trim().is_empty() {
            errs.push(format!("progression: 成就 {} 阈值或标签非法", key));
        }
    }
    errs
}

pub fn talent_slots(c: &ProgressionConfig, level: u32) -> u32 {
    c.talent_slots_by_level.get(&level.to_string()).copied().unwrap_or(0)
}

pub fn talent_def<'a>(c: &'a ProgressionConfig, talent_id: &str) -> Option<&'a TalentDef> {
    c.talents.iter().find(|t| t.talent_id == talent_id)
}

pub fn space_level_def(c: &ProgressionConfig, level: u32) -> Option<&SpaceLevelDef> {
    c.space_levels.iter().find(|l| l.level == level)
}

/// 11.6 成就判定为 Core 纯函数；阈值读配置，不允许 UI 自行判断升级是否足够。
pub fn evaluate_achievements(
    counters: &BTreeMap<String, u32>,
    c: &ProgressionConfig,
) -> Vec<String> {
    c.achievements.iter()
        .filter(|(key, def)| counters.get(*key).copied().unwrap_or(0) >= def.threshold)
        .map(|(key, _)| key.clone())
        .collect()
}

/// 空间升级条件判定：仅读计数器与金库余额，不读 UI 推断。
pub fn can_upgrade_space<'a>(
    growth: &PermanentGrowth,
    counters: &BTreeMap<String, u32>,
    vault_balance: i32,
    run_available: i32,
    c: &'a ProgressionConfig,
) -> Result<&'a SpaceLevelDef, String> {
    let next_level = growth.space_level + 1;
    let def = space_level_def(c, next_level)
        .ok_or_else(|| "已达到最高空间等级 5".to_string())?;
    for (key, need) in &def.required_counters {
        let have = counters.get(key).copied().unwrap_or(0);
        if have < *need {
            return Err(format!("升级条件不足：{} 需要 {}，当前 {}", key, need, have));
        }
    }
    if vault_balance < def.upgrade_cost {
        return Err(format!("金库余额不足：需要 {}，当前 {}", def.upgrade_cost, vault_balance));
    }
    if run_available < def.upgrade_cost {
        return Err(format!("本局可用神力不足：需要 {}，当前 {}", def.upgrade_cost, run_available));
    }
    Ok(def)
}

/// 4.1.1 行为可验证的性格与底线校验：拒绝纯形容词堆砌与无可触发底线。
pub fn validate_character_behavioral(card: &CharacterCard) -> Vec<String> {
    let mut errs = Vec::new();
    let p = card.personality.as_str();
    let triggers = ["先", "再", "当", "只要", "若", "遇到", "习惯", "被", "会", "听到", "如果是", "如果", "一旦", "见到", "才"];
    let actions = ["问", "说", "换", "退", "拒绝", "去找", "动手", "记", "帮", "警告", "走", "观察", "交", "回应", "提醒", "绕行", "核对", "表态", "试探", "反驳", "确认", "交换"];
    let has_trigger = triggers.iter().any(|w| p.contains(w));
    let has_action = actions.iter().any(|w| p.contains(w));
    if !has_trigger || !has_action {
        errs.push(format!(
            "character {}: personality 只有形容词堆砌，缺少可验证的行为触发与动作（4.1.1）",
            card.id
        ));
    }
    let has_absolute = card.boundaries.iter().any(|b| b.severity == Severity::Absolute
        && !b.trigger.trim().is_empty()
        && !b.forbidden_action.trim().is_empty()
        && !b.refusal_behavior.trim().is_empty());
    if !has_absolute {
        errs.push(format!(
            "character {}: 至少需要一条可在测试场景触发的 absolute 结构化底线（4.1.1 / 4.1.2）",
            card.id
        ));
    }
    errs
}

/// 确定性派生 [0, 1) 浮点，供招募属性区间采样；不消费系统随机源。
pub fn derive_unit(seed: u64, round: u32, salt: u64, index: u32, field: &str) -> f64 {
    let mut hasher = Sha256::new();
    hasher.update(format!("recruit|{}|{}|{}|{}|{}", seed, round, salt, index, field).as_bytes());
    let digest = hasher.finalize();
    let v = u64::from_le_bytes([
        digest[0], digest[1], digest[2], digest[3],
        digest[4], digest[5], digest[6], digest[7],
    ]);
    (v as f64) / (u64::MAX as f64)
}

fn sample_range(seed: u64, round: u32, salt: u64, index: u32, attr: &str, range: [i32; 2]) -> i32 {
    let (lo, hi) = if range[0] <= range[1] { (range[0], range[1]) } else { (range[1], range[0]) };
    let u = derive_unit(seed, round, salt, index, attr);
    lo + ((u * f64::from(hi - lo + 1)).floor() as i32).min(hi - lo)
}

fn tendency_profile(tendency: &str) -> (&'static str, &'static str, &'static str, &'static str, &'static str) {
    match tendency {
        "cautious" => (
            "先核对退路再交易，一旦被拒绝就退回观察并寻找下一个可靠伙伴",
            "带回可核验的情报并活着离开",
            "短句，先确认条件再表态",
            "低",
            "中（先信一半）",
        ),
        "aggressive" => (
            "遇到阻拦先动手试探，被护着时会当场反驳并坚持自己扛",
            "靠自己的判断打通前路，不欠任何人的账",
            "一次不超过两句，语气直硬",
            "高",
            "低",
        ),
        "empathetic" => (
            "如果有人先释放善意就主动回应，见到警示牌会先提醒同伴再绕行",
            "守住约定，带所有人一起找到值得留下的地方",
            "语气平，爱用「我们」",
            "中",
            "高",
        ),
        _ => (
            "先观察再决定，若条件不透明就明确拒绝并寻找替代方案",
            "在规则内活下来并保住自己的判断",
            "短句，少用感叹",
            "低",
            "中",
        ),
    }
}

/// 4.5 招募：由程序按倾向与确定性种子生成候选卡并写入完整角色数据；
/// 候选数、成本、刷新上限与属性区间全部来自配置，禁止无限刷新完美属性。
pub fn generate_recruit_candidates(
    c: &ProgressionConfig,
    tendency: &str,
    seed: u64,
    round: u32,
    salt: u64,
    existing_ids: &BTreeSet<String>,
) -> Result<Vec<CharacterCard>, String> {
    generate_recruit_candidates_excluding(c, tendency, seed, round, salt, existing_ids, BTreeSet::new())
}

/// 由引擎传入同一存档已经分配的个人天赋，包含待命者、阵亡者和刷新前的候选人。
pub fn generate_recruit_candidates_excluding(
    c: &ProgressionConfig, tendency: &str, seed: u64, round: u32, salt: u64,
    existing_ids: &BTreeSet<String>, mut assigned: BTreeSet<String>,
) -> Result<Vec<CharacterCard>, String> {
    let ranges = c.recruitment.attribute_ranges.get(tendency)
        .ok_or_else(|| format!("未知招募倾向 {}", tendency))?;
    for attr in ATTRIBUTE_NAMES {
        if !ranges.contains_key(attr) {
            return Err(format!("倾向 {} 缺少属性 {} 的区间配置", tendency, attr));
        }
    }
    let (personality, motivation, speech_style, risk_preference, trust_tendency) = tendency_profile(tendency);
    let mut out = Vec::new();
    for index in 0..c.recruitment.candidates_per_recruit {
        let mut id = format!("REC-{:08X}-{:02}", (seed ^ salt) as u32, index + 1);
        let mut n = 1;
        while existing_ids.contains(&id) || out.iter().any(|x: &CharacterCard| x.id == id) {
            n += 1;
            id = format!("REC-{:08X}-{:02}-{}", (seed ^ salt) as u32, index + 1, n);
        }
        let attributes = Attributes {
            body: sample_range(seed, round, salt, index, "体魄", ranges["体魄"]),
            observation: sample_range(seed, round, salt, index, "观察", ranges["观察"]),
            social: sample_range(seed, round, salt, index, "交际", ranges["交际"]),
            will: sample_range(seed, round, salt, index, "意志", ranges["意志"]),
        };
        let skill_name = match tendency {
            "cautious" => "情报搜集",
            "aggressive" => "强袭",
            "empathetic" => "急救",
            _ => "观察",
        };
        let boundary_id = format!("{}-B01", id);
        let max_hp = 8 + attributes.body;
        let card = CharacterCard {
            id: id.clone(),
            name: format!("候选{}", index + 1),
            card_version: c.progression_version.clone(),
            background: format!("通过主神空间招募进入的 {} 型轮回者", tendency),
            motivation: motivation.into(),
            personality: personality.into(),
            values: vec!["不无条件服从玩家".into(), "遵守可验证的约定".into()],
            boundaries: vec![
                crate::model::Boundary {
                    boundary_id,
                    trigger: "动作标签包含 trade_no_exit，或场景 fact 标记为 no_exit_route=true".into(),
                    forbidden_action: "trade_no_exit".into(),
                    severity: Severity::Absolute,
                    refusal_behavior: "先口头拒绝，再退回 observe 或改为等价交换的合法动作".into(),
                    exception: None,
                },
            ],
            speech_style: speech_style.into(),
            risk_preference: risk_preference.into(),
            trust_tendency: trust_tendency.into(),
            attributes,
            bloodline: None,
            skills: BTreeMap::from([(skill_name.into(), 1)]),
            equipment: Vec::new(),
            status: crate::model::CharacterStatus {
                hp: max_hp,
                max_hp,
                conditions: Vec::new(),
            },
            memories: Vec::new(),
            relationships: BTreeMap::new(),
            cognition: Vec::new(),
            personal_points: 0,
            personal_talents: Vec::new(),
            personal_talent_ranks: BTreeMap::new(),
            inborn_talent: match &c.inborn {
                Some(catalog) => Some(catalog.draw(tendency, seed, round, salt, &mut assigned)
                    .ok_or("没有足够的未分配个人天赋，未扣除招募费用")?),
                None => None,
            },
            innate_talent: c.innate.as_ref()
                .and_then(|catalog| catalog.recruit(tendency, seed, round, salt, index as usize)),
            current_goal: motivation.into(),
            alive: true,
        };
        let errs = validate_character_behavioral(&card);
        if !errs.is_empty() {
            return Err(errs.join("; "));
        }
        out.push(card);
    }
    Ok(out)
}

/// 11.3 记忆体冻结：保存生前经历、技能、属性片段、关系与关键记忆；不复活角色。
pub fn freeze_memory(
    card: &CharacterCard,
    world_id: &str,
    round: u32,
    memory_id: String,
    public_experiences: Vec<Value>,
    key_memories: Vec<String>,
) -> MemoryBody {
    MemoryBody {
        memory_id,
        character_id: card.id.clone(),
        character_name: card.name.clone(),
        world_id: world_id.into(),
        round,
        frozen: FrozenMemory {
            experiences: public_experiences,
            skills: card.skills.clone(),
            attributes: card.attributes.clone(),
            relationships: card.relationships.clone(),
            key_memories,
        },
        consumed: false,
        inheritance_target: None,
    }
}

/// 11.4 继承计算：每次仅复制 1 项（1 点属性或 1 级技能），属性不超上限 5，
/// 必须存在未消耗的来源记忆体，且同一角色继承次数受配置限制。
pub fn inheritance_plan(
    memory: &MemoryBody,
    target: &CharacterCard,
    kind: &str,
    name: &str,
    c: &ProgressionConfig,
    records: &[InheritanceRecord],
) -> Result<InheritanceDelta, String> {
    if c.inheritance.require_memory_body && memory.consumed {
        return Err("来源记忆体已被消耗，不得重复继承".into());
    }
    if c.inheritance.copies_per_inheritance != 1 {
        return Err("每次继承只能复制 1 项".into());
    }
    let used = records.iter().filter(|r| r.target_character_id == target.id).count() as u32;
    if used >= c.inheritance.max_per_character {
        return Err(format!("角色 {} 已达到继承次数上限 {}", target.id, c.inheritance.max_per_character));
    }
    match kind {
        "attribute" => {
            if !ATTRIBUTE_NAMES.contains(&name) {
                return Err(format!("未知属性 {}", name));
            }
            let before = target.attributes.get(attribute_from_name(name));
            let after = before + 1;
            if after > c.inheritance.attribute_cap {
                return Err(format!("继承后属性 {} = {} 超过上限 {}", name, after, c.inheritance.attribute_cap));
            }
            let source_value = memory.frozen.attributes.get(attribute_from_name(name));
            if source_value < 1 {
                return Err(format!("来源记忆体缺少属性片段 {}", name));
            }
            Ok(InheritanceDelta { kind: kind.into(), name: name.into(), before_value: before, after_value: after })
        }
        "skill" => {
            let before = target.skills.get(name).copied().unwrap_or(0);
            let after = before + 1;
            if after > c.inheritance.skill_cap {
                return Err(format!("继承后技能 {} = {} 超过上限 {}", name, after, c.inheritance.skill_cap));
            }
            let source_value = memory.frozen.skills.get(name).copied().unwrap_or(0);
            if source_value < 1 {
                return Err(format!("来源记忆体缺少技能片段 {}", name));
            }
            Ok(InheritanceDelta { kind: kind.into(), name: name.into(), before_value: before, after_value: after })
        }
        _ => Err(format!("非法继承类型 {}", kind)),
    }
}

fn attribute_from_name(name: &str) -> crate::model::CheckAttr {
    match name {
        "体魄" => crate::model::CheckAttr::Body,
        "观察" => crate::model::CheckAttr::Observation,
        "交际" => crate::model::CheckAttr::Social,
        "意志" => crate::model::CheckAttr::Will,
        _ => crate::model::CheckAttr::default(),
    }
}

/// 真实改写角色卡数据，而不是只在剧情文本中声称继承（验收 16）。
pub fn apply_inheritance_to_card(card: &mut CharacterCard, delta: &InheritanceDelta) -> Result<(), String> {
    match delta.kind.as_str() {
        "attribute" => {
            let attr = attribute_from_name(&delta.name);
            let current = card.attributes.get(attr);
            if current != delta.before_value {
                return Err("继承前属性值与角色卡不一致，拒绝改写".into());
            }
            match attr {
                crate::model::CheckAttr::Body => card.attributes.body = delta.after_value,
                crate::model::CheckAttr::Observation => card.attributes.observation = delta.after_value,
                crate::model::CheckAttr::Social => card.attributes.social = delta.after_value,
                crate::model::CheckAttr::Will => card.attributes.will = delta.after_value,
            }
        }
        "skill" => {
            let current = card.skills.get(&delta.name).copied().unwrap_or(0);
            if current != delta.before_value {
                return Err("继承前技能等级与角色卡不一致，拒绝改写".into());
            }
            card.skills.insert(delta.name.clone(), delta.after_value);
        }
        _ => return Err("非法继承类型".into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> ProgressionConfig {
        let raw = include_str!("../../../data/progression.json");
        serde_json::from_str(raw).expect("progression.json parse")
    }

    #[test]
    fn progression_config_is_valid() {
        let c = config();
        assert!(validate_progression_config(&c).is_empty());
        assert_eq!(talent_slots(&c, 1), 0);
        assert_eq!(talent_slots(&c, 5), 4);
    }

    #[test]
    fn achievements_are_pure_and_threshold_driven() {
        let mut c = config();
        c.achievements = BTreeMap::from([("worlds_cleared".into(), AchievementDef {
            threshold: 2, label: "两次通关".into(),
        })]);
        let mut counters = BTreeMap::new();
        counters.insert("worlds_cleared".into(), 1);
        assert!(evaluate_achievements(&counters, &c).is_empty());
        counters.insert("worlds_cleared".into(), 2);
        assert_eq!(evaluate_achievements(&counters, &c), vec!["worlds_cleared"]);
    }
}
