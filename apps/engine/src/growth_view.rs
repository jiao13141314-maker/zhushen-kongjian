// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! P8 桌面端永久成长只读投影：全部数值来自 EngineState 与配置，
//! UI 不自行判断「够不够升」、不缓存推断值、不直接改写状态（11.6）。

use std::collections::BTreeMap;

use maingodspace_core::progression::{can_upgrade_space, talent_slots};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::state::EngineState;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UpgradeView {
    pub ready: bool,
    pub blockers: Vec<String>,
    pub cost: i32,
    pub next_level: u32,
    pub title: String,
    pub unlock: String,
    pub character_slots: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TalentView {
    pub talent_id: String,
    pub name: String,
    pub trigger: String,
    pub effect: BTreeMap<String, Value>,
    pub limit: String,
    pub min_space_level: u32,
    pub holder: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MemoryBodyView {
    pub memory_id: String,
    pub character_id: String,
    pub character_name: String,
    pub world_id: String,
    pub round: u32,
    pub attributes: Value,
    pub skills: BTreeMap<String, i32>,
    pub experiences: Vec<Value>,
    pub key_memories: Vec<String>,
    pub relationships: BTreeMap<String, Value>,
    pub consumed: bool,
    pub inheritance_target: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AchievementView {
    pub key: String,
    pub label: String,
    pub threshold: u32,
    pub current: u32,
    pub unlocked: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecruitmentView {
    #[serde(default)]
    pub free_slots: usize,
    pub cost: i32,
    pub candidates_per_recruit: u32,
    pub refreshes_used: u32,
    pub refreshes_max: u32,
    pub tendencies: Vec<String>,
    pub required_boundary_severity: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InheritanceRulesView {
    pub cost: i32,
    pub copies_per_inheritance: u32,
    pub attribute_cap: i32,
    pub skill_cap: i32,
    pub max_per_character: u32,
    pub require_memory_body: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorldOptionView {
    pub world_id: String,
    #[serde(default)]
    pub name: String,
    pub unlocked: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GrowthView {
    pub space_level: u32,
    pub space_title: String,
    pub character_slots: u32,
    pub world_tier: i32,
    pub talent_slots: u32,
    pub talents: Vec<TalentView>,
    pub upgrade: Option<UpgradeView>,
    pub memory_bodies: Vec<MemoryBodyView>,
    pub inheritance_records: Vec<Value>,
    pub counters: BTreeMap<String, u32>,
    pub achievements: Vec<AchievementView>,
    pub recruit_candidates: Vec<Value>,
    pub recruitment: RecruitmentView,
    pub inheritance_rules: InheritanceRulesView,
    pub worlds: Vec<WorldOptionView>,
    pub world_ended: bool,
    /// 个人点数商店目录与各评级发放规则（D-025）。
    pub shop_items: Vec<Value>,
    #[serde(default)]
    pub shop_decisions: Option<Vec<crate::shop::ShopDecision>>,
    pub personal_points_by_grade: BTreeMap<String, i32>,
}

/// 世界名展示目录（D-012）：仅用于成长抽屉列出待选世界的中文名，不参与规则与快照。
fn world_name_catalog() -> BTreeMap<String, String> {
    let mut names = BTreeMap::new();
    for raw in [
        include_str!("../../../testdata/legacy_data/worlds/W01.json"),
        include_str!("../../../testdata/legacy_data/worlds/W02.json"),
        include_str!("../../../data/worlds/无光的灯塔.json"),
        include_str!("../../../data/worlds/闹鬼屋.json"),
    ] {
        let value: Value = serde_json::from_str(raw).expect("内置世界数据为合法 JSON");
        if let (Some(id), Some(name)) = (
            value.get("world_id").and_then(Value::as_str),
            value.get("name").and_then(Value::as_str),
        ) {
            names.insert(id.to_string(), name.to_string());
        }
    }
    names
}

/// 从 EngineState 只读构造成长投影；升级条件、计数器与阈值全部由 Engine 判定后给出。
pub fn project_growth(state: &EngineState) -> GrowthView {
    let cfg = &state.progression;
    let level_def = cfg.space_levels.iter()
        .find(|l| l.level == state.growth.space_level)
        .expect("space_level 已由配置校验");
    let next_def = cfg.space_levels.iter().find(|l| l.level == state.growth.space_level + 1);
    let check = can_upgrade_space(
        &state.growth,
        &state.counters,
        state.treasury.vault_balance,
        state.treasury.run_available,
        cfg,
    );
    let upgrade = next_def.map(|next| UpgradeView {
        ready: check.is_ok(),
        blockers: match check {
            Err(reason) => vec![reason],
            Ok(_) => Vec::new(),
        },
        cost: next.upgrade_cost,
        next_level: next.level,
        title: next.title.clone(),
        unlock: next.unlock.clone(),
        character_slots: next.character_slots,
    });
    let talents = cfg.talents.iter().map(|t| TalentView {
        talent_id: t.talent_id.clone(),
        name: t.name.clone(),
        trigger: t.trigger.clone(),
        effect: t.effect.clone(),
        limit: t.limit.clone(),
        min_space_level: t.min_space_level,
        holder: state.growth.active_talents.get(&t.talent_id).cloned(),
    }).collect();
    let memory_bodies = state.memory_bodies.iter().map(|m| MemoryBodyView {
        memory_id: m.memory_id.clone(),
        character_id: m.character_id.clone(),
        character_name: m.character_name.clone(),
        world_id: m.world_id.clone(),
        round: m.round,
        attributes: serde_json::to_value(&m.frozen.attributes).expect("Attributes 序列化 infallible"),
        skills: m.frozen.skills.clone(),
        experiences: m.frozen.experiences.clone(),
        key_memories: m.frozen.key_memories.clone(),
        relationships: m.frozen.relationships.clone(),
        consumed: m.consumed,
        inheritance_target: m.inheritance_target.clone(),
    }).collect();
    let achievements = cfg.achievements.iter().map(|(key, def)| AchievementView {
        key: key.clone(),
        label: def.label.clone(),
        threshold: def.threshold,
        current: state.counters.get(key).copied().unwrap_or(0),
        unlocked: state.growth.unlocked_achievements.contains(key),
    }).collect();
    let world_names = world_name_catalog();
    let worlds = level_def.worlds.iter().map(|w| WorldOptionView {
        world_id: w.clone(),
        name: world_names.get(w).cloned().unwrap_or_else(|| {
            if w == &state.world.world_id { state.world.name.clone() } else { String::new() }
        }),
        unlocked: true,
    }).collect();
    let recruit_candidates = state.recruit_candidates.iter().map(|c| {
        serde_json::json!({
            "id": c.id,
            "name": c.name,
            "alive": c.alive,
            "hp": c.status.hp,
            "max_hp": c.status.max_hp,
            "scene_id": state.world.starting_scene_id,
            "innate_talent": crate::innate::preview(c),
            "inborn_talent": crate::innate::inborn_preview(c),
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

    GrowthView {
        space_level: state.growth.space_level,
        space_title: level_def.title.clone(),
        character_slots: level_def.character_slots,
        world_tier: state.growth.world_tier,
        talent_slots: talent_slots(cfg, state.growth.space_level),
        talents,
        upgrade,
        memory_bodies,
        inheritance_records: state.inheritance_records.iter()
            .map(|r| serde_json::to_value(r).expect("InheritanceRecord 序列化 infallible"))
            .collect(),
        counters: state.counters.clone(),
        achievements,
        recruit_candidates,
        recruitment: RecruitmentView {
            free_slots: state.replacement_slots(),
            cost: cfg.recruitment.cost,
            candidates_per_recruit: cfg.recruitment.candidates_per_recruit,
            refreshes_used: state.growth.recruitment_refreshes,
            refreshes_max: cfg.recruitment.max_refreshes_per_run,
            tendencies: cfg.recruitment.tendencies.clone(),
            required_boundary_severity: cfg.recruitment.required_boundary_severity.clone(),
        },
        inheritance_rules: InheritanceRulesView {
            cost: cfg.inheritance.cost,
            copies_per_inheritance: cfg.inheritance.copies_per_inheritance,
            attribute_cap: cfg.inheritance.attribute_cap,
            skill_cap: cfg.inheritance.skill_cap,
            max_per_character: cfg.inheritance.max_per_character,
            require_memory_body: cfg.inheritance.require_memory_body,
        },
        worlds,
        world_ended: state.world_ended.is_some(),
        shop_decisions: state.shop_decisions.clone(),
        shop_items: state.shop_catalog.items.iter()
            .map(|i| serde_json::to_value(i).expect("ShopItem 序列化 infallible"))
            .collect(),
        personal_points_by_grade: state.shop_catalog.personal_points_by_grade.clone(),
    }
}
