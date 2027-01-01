// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 数据加载与 schema 校验（规格 2.2 E、6.6 启动校验、9.2 白名单、12.1 加载顺序、13）。
//! 纯校验逻辑，校验失败返回人话错误清单，不猜字段自动迁移。

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::model::{
    CharacterCard, Constants, EventEntry, Phase, Priority, Rules, SaveSnapshot, WorldData,
};

/// 9.2 改写事实白名单：仅这些类型的场景事实可标 mutable: true。
pub const MUTABLE_FACT_TYPES: [&str; 8] = [
    "door_lock",
    "vault_door",
    "switch",
    "mechanism",
    "light",
    "weather_time",
    "visible_object_position",
    "trace_position",
];

pub const ALLOWED_EVENT_TYPES: [&str; 42] = [
    "CharacterRecruited", "CommunicationSent", "CommunicationRejected",
    "ActionSubmitted", "ActionRejected", "ActionOrdered", "CheckResolved",
    "DamageApplied", "CharacterDied", "ItemGranted", "InterventionPrompted",
    "InterventionDecided", "InterventionTimedOut", "InterventionUsed",
    "WorldAdvanced", "WorldEnded", "MemoryCreated", "InheritanceApplied",
    "BoundaryViolation", "WorldFactChanged", "AIRequestDispatched",
    "AIRequestTimedOut", "AIRequestCancelled", "AIRequestLate",
    "DuplicateDecisionIgnored", "LogTailTruncated", "FixtureMiss",
    "SpaceLevelUp", "TalentActivated", "TalentTriggered", "InnateDecision",
    "AchievementUnlocked", "ProgressCounterUpdated",
    "ProgressionCommandRejected", "CycleStarted",
    "PersonalPointsAwarded", "ShopPurchase", "AutoShopCompleted",
    "EnemyDamaged", "EnemyDefeated",
    "KeeperBeatPlayed", "KeeperBeatRejected",
];

pub fn validate_constants(c: &Constants) -> Vec<String> {
    let mut errs = Vec::new();
    let b = &c.ai_budget;
    let stages = b.stage_limits_seconds.communication
        + b.stage_limits_seconds.private_reply
        + b.stage_limits_seconds.action;
    if stages > b.round_deadline_seconds {
        errs.push(format!(
            "ai_budget: 三阶段上限之和 {} > 整回合上限 {} 秒",
            stages, b.round_deadline_seconds
        ));
    }
    for (name, limit) in [
        ("communication", b.stage_limits_seconds.communication),
        ("private_reply", b.stage_limits_seconds.private_reply),
        ("action", b.stage_limits_seconds.action),
    ] {
        if b.request_timeout_seconds >= limit {
            errs.push(format!(
                "ai_budget: 单次超时 {} 秒必须 < 阶段 {} 上限 {} 秒",
                b.request_timeout_seconds, name, limit
            ));
        }
    }
    if b.calls_per_role_per_round < 5 {
        errs.push("ai_budget: calls_per_role_per_round 必须 ≥ 5（3 次合法 + 2 次纠错余量）".into());
    }
    if let Some(input_cap) = b.input_tokens_per_run {
        if input_cap < u64::from(c.context.input_token_limit) {
            errs.push(format!(
                "ai_budget: input_tokens_per_run {} 必须 ≥ 单次输入上限 {}",
                input_cap, c.context.input_token_limit
            ));
        }
    }
    if let Some(output_cap) = b.output_tokens_per_run {
        if output_cap < u64::from(b.max_tokens) {
            errs.push(format!(
                "ai_budget: output_tokens_per_run {} 必须 ≥ 单次输出上限 {}",
                output_cap, b.max_tokens
            ));
        }
    }
    if c.interventions.death_override_per_world_max > c.interventions.per_world_limit {
        errs.push("interventions: 免死上限不得超过每世界总干预上限".into());
    }
    if !(0.0..=1.0).contains(&c.treasury.run_budget_ratio) {
        errs.push("treasury: run_budget_ratio 必须在 (0, 1] 之间".into());
    }
    if c.treasury.rounding != "floor" {
        errs.push("treasury: rounding 仅支持 floor".into());
    }
    let k = &c.checks;
    if k.dice_count != 3 || k.dice_sides != 6 {
        errs.push("checks: 基础检定固定为 3D6".into());
    }
    if k.attr_min != 1 || k.attr_max != 5 {
        errs.push("checks: 属性范围固定为 1～5".into());
    }
    if k.total_modifier_cap_plus != 6 || k.total_modifier_cap_minus != -3 {
        errs.push("checks: 总修正封顶固定为 +6 / -3".into());
    }
    if c.fixture.hard_key.len() != 7 || c.fixture.soft_key.len() != 6 {
        errs.push("fixture: hard key 应为 7 个、soft key 应为 6 个".into());
    }
    errs
}

pub fn validate_rules(r: &Rules) -> Vec<String> {
    let mut errs = Vec::new();
    let expected_phases: Vec<&str> = Phase::ALL.iter().map(|p| p.as_str()).collect();
    if r.phase_enum != expected_phases {
        errs.push("rules: phase_enum 必须是 3.4 的 8 个枚举值且顺序一致".into());
    }
    for phase in Phase::ALL {
        let key = phase.as_str();
        match r.phase_transitions.get(key) {
            None => errs.push(format!("rules: phase_transitions 缺少 {}", key)),
            Some(targets) => {
                for t in targets {
                    if !r.phase_enum.contains(t) {
                        errs.push(format!("rules: 转移目标 {} 不在 phase_enum 内", t));
                    }
                }
            }
        }
    }
    if r.phase_transitions.get(Phase::WorldEnd.as_str()).is_none_or(|v| !v.is_empty()) {
        errs.push("rules: world_end 之后不得再回到任何回合阶段".into());
    }
    let expected_priority = ["lethal", "restrain", "acquire", "move", "recon", "wait"];
    if r.priority_order != expected_priority {
        errs.push("rules: priority_order 与 5.6 的固定顺序不一致".into());
    }
    let expected_end = ["player_aborted", "all_dead", "world_failed", "world_cleared", "round_limit_reached"];
    if r.world_end_priority != expected_end {
        errs.push("rules: world_end_priority 与 3.5 的固定优先级不一致".into());
    }
    for (attr, expected) in [("1", -1), ("2", 0), ("3", 1), ("4", 2), ("5", 3)] {
        if r.attr_modifier_map.get(attr) != Some(&expected) {
            errs.push(format!("rules: attr_modifier_map[{}] 应为 {}", attr, expected));
        }
    }
    if r.re_roll_max_index != 1 {
        errs.push("rules: re_roll_max_index 必须为 1（同一检定最多重掷 1 次）".into());
    }
    if r.fallback_actions != ["wait", "observe"] {
        errs.push("rules: fallback_actions 必须为 wait / observe".into());
    }
    errs
}

pub fn validate_character(c: &CharacterCard) -> Vec<String> {
    let mut errs = Vec::new();
    for (field, val) in [
        ("id", &c.id), ("name", &c.name), ("card_version", &c.card_version),
        ("motivation", &c.motivation), ("personality", &c.personality),
        ("speech_style", &c.speech_style),
    ] {
        if val.trim().is_empty() {
            errs.push(format!("character {}: {} 不能为空", c.id, field));
        }
    }
    for (name, v) in [
        ("体魄", c.attributes.body), ("观察", c.attributes.observation),
        ("交际", c.attributes.social), ("意志", c.attributes.will),
    ] {
        if !(1..=5).contains(&v) {
            errs.push(format!("character {}: 属性 {} = {} 超出 1～5", c.id, name, v));
        }
    }
    for (skill, level) in &c.skills {
        if !(0..=3).contains(level) {
            errs.push(format!("character {}: 技能 {} 等级 {} 超出 0～3", c.id, skill, level));
        }
    }
    for eq in &c.equipment {
        if !(0..=2).contains(&eq.modifier) {
            errs.push(format!("character {}: 装备 {} 修正 {} 超出 0～2", c.id, eq.id, eq.modifier));
        }
    }
    if c.status.max_hp < 1 || c.status.hp < 0 || c.status.hp > c.status.max_hp {
        errs.push(format!("character {}: HP 状态不合法", c.id));
    }
    if !c.boundaries.iter().any(|b| b.severity == crate::model::Severity::Absolute) {
        errs.push(format!("character {}: 至少需一条 absolute 底线（4.1.1）", c.id));
    }
    for b in &c.boundaries {
        if b.trigger.trim().is_empty()
            || b.forbidden_action.trim().is_empty()
            || b.refusal_behavior.trim().is_empty()
            || b.boundary_id.trim().is_empty()
        {
            errs.push(format!("character {}: 底线 {} 结构化字段不完整", c.id, b.boundary_id));
        }
    }
    errs
}

pub fn validate_world(w: &WorldData, rules: &Rules) -> Vec<String> {
    let mut errs = Vec::new();
    if w.schema_version != 1 {
        errs.push("world: schema_version 必须为 1".into());
    }
    if w.world_data_version.trim().is_empty() {
        errs.push("world: world_data_version 不能为空".into());
    }
    // V2 的回合数字只描述预计演出长度。剧情结束始终由实际发生的选择决定。
    if w.world_data_version.starts_with("2.") {
        if w.max_rounds == 0 {
            errs.push("world: 预计回合数必须为正".into());
        }
    } else if w.max_rounds == 0 || w.max_rounds > 12 {
        errs.push("world: max_rounds 必须在 1～12（默认 12）".into());
    }
    if w.scenes.is_empty() {
        errs.push("world: scenes 不能为空".into());
    }
    let scene_ids: BTreeSet<&str> = w.scenes.iter().map(|s| s.scene_id.as_str()).collect();
    if !scene_ids.contains(w.starting_scene_id.as_str()) {
        errs.push(format!("world: starting_scene_id {} 不存在", w.starting_scene_id));
    }
    for (objective_id, conditions) in &w.objective_rules {
        if !w.objectives.iter().any(|o| &o.objective_id == objective_id) {
            errs.push(format!("objective_rules: 目标 {} 未在 objectives 中声明", objective_id));
        }
        if conditions.is_empty() {
            errs.push(format!("objective_rules: 目标 {} 条件不得为空", objective_id));
        }
        for cond in conditions {
            if let Some(clue_id) = cond.strip_prefix("clue:") {
                if clue_id.is_empty() {
                    errs.push(format!("objective_rules: 目标 {} 线索 ID 为空", objective_id));
                }
            } else if let Some(item_id) = cond.strip_prefix("item:") {
                let allowed = w.rewards.get("items").and_then(Value::as_array)
                    .is_some_and(|arr| arr.iter().any(|v| v.as_str() == Some(item_id)));
                if !allowed {
                    errs.push(format!("objective_rules: 目标 {} 引用物品 {} 未在 rewards.items 中定义", objective_id, item_id));
                }
            } else if let Some(spec) = cond.strip_prefix("fact:") {
                let (target, expected) = spec.split_once('=').unwrap_or((spec, ""));
                let (scene_id, fact_id) = target.split_once(':').unwrap_or((target, ""));
                let parsed: Value = match expected {
                    "true" => Value::Bool(true),
                    "false" => Value::Bool(false),
                    _ => expected.parse::<i64>().map(Value::from)
                        .unwrap_or_else(|_| Value::String(expected.to_string())),
                };
                let found = w.scenes.iter().find(|s| s.scene_id == scene_id)
                    .and_then(|s| s.facts.iter().find(|f| f.fact_id == fact_id || f.fact_type == fact_id));
                match found {
                    Some(f) if f.allowed_values.contains(&parsed) => {}
                    _ => errs.push(format!("objective_rules: 目标 {} 的事实条件 {} 无对应场景事实或取值非法", objective_id, cond)),
                }
            } else if let Some(enemy_id) = cond.strip_prefix("enemy_defeated:") {
                if enemy_id.is_empty() {
                    errs.push(format!("objective_rules: 目标 {} 的敌人 ID 为空", objective_id));
                }
            } else if let Some(beat_id) = cond.strip_prefix("keeper_beat:") {
                if beat_id.is_empty() {
                    errs.push(format!("objective_rules: 目标 {} 的 keeper beat ID 为空", objective_id));
                }
            } else if cond != "all_alive" {
                errs.push(format!("objective_rules: 目标 {} 含未知条件 {}", objective_id, cond));
            }
        }
    }
    for scene in &w.scenes {
        let prefix = format!("scene {}", scene.scene_id);
        let fallback: BTreeSet<&str> = scene
            .legal_actions
            .iter()
            .map(|a| a.action_id.as_str())
            .collect();
        for required in &rules.fallback_actions {
            if !fallback.contains(required.as_str()) {
                errs.push(format!("{}: legal_actions 缺少兜底动作 {}", prefix, required));
            }
        }
        let mut action_ids = BTreeSet::new();
        for action in &scene.legal_actions {
            if !action_ids.insert(action.action_id.as_str()) {
                errs.push(format!("{}: action_id {} 重复", prefix, action.action_id));
            }
            if !matches!(
                action.priority,
                Priority::Lethal | Priority::Restrain | Priority::Acquire
                    | Priority::Move | Priority::Recon | Priority::Wait
            ) {
                errs.push(format!("{}: action {} priority 非法", prefix, action.action_id));
            }
            if let Some(attr) = action.check_attr {
                if !["体魄", "观察", "交际", "意志"].contains(&attr_name(attr)) {
                    errs.push(format!("{}: action {} check_attr 非法", prefix, action.action_id));
                }
            }
        }
        let mut fact_ids = BTreeSet::new();
        for fact in &scene.facts {
            if !fact_ids.insert(fact.fact_id.as_str()) {
                errs.push(format!("{}: fact_id {} 重复", prefix, fact.fact_id));
            }
            if !fact.allowed_values.contains(&fact.initial_value) {
                errs.push(format!("{}: fact {} 初值不在 allowed_values 内", prefix, fact.fact_id));
            }
            if fact.mutable {
                if !MUTABLE_FACT_TYPES.contains(&fact.fact_type.as_str()) {
                    errs.push(format!(
                        "{}: fact {} 的 type {} 不在 mutable 白名单内，禁止带坏白名单开工",
                        prefix, fact.fact_id, fact.fact_type
                    ));
                }
                if fact.allowed_values.len() < 2 {
                    errs.push(format!("{}: mutable fact {} 的 allowed_values 必须至少 2 个值", prefix, fact.fact_id));
                }
                if fact.visible_to.is_empty() {
                    errs.push(format!("{}: mutable fact {} 必须对至少一名角色可见", prefix, fact.fact_id));
                }
            }
        }
        for exit in &scene.exits {
            if !scene_ids.contains(exit.to_scene_id.as_str()) {
                errs.push(format!("{}: exit 指向不存在的场景 {}", prefix, exit.to_scene_id));
            }
        }
    }
    errs
}

fn attr_name(attr: crate::model::CheckAttr) -> &'static str {
    use crate::model::CheckAttr;
    match attr {
        CheckAttr::Body => "体魄",
        CheckAttr::Observation => "观察",
        CheckAttr::Social => "交际",
        CheckAttr::Will => "意志",
    }
}

/// 9.2 数据加载校验：除 scenes[].facts[] 之外的任何字段都不允许标 mutable: true。
fn check_mutable_field_whitelist(v: &Value, path: &str, errs: &mut Vec<String>) {
    match v {
        Value::Object(map) => {
            let is_scene_fact = path.contains(".scenes[") && path.contains(".facts[");
            if !is_scene_fact && map.get("mutable").and_then(Value::as_bool) == Some(true) {
                errs.push(format!("{}: 非场景事实字段被标 mutable:true，禁止带坏白名单开工", path));
            }
            for (k, val) in map {
                check_mutable_field_whitelist(val, &format!("{}.{}", path, k), errs);
            }
        }
        Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                check_mutable_field_whitelist(item, &format!("{}[{}]", path, i), errs);
            }
        }
        _ => {}
    }
}

/// 12.1 加载校验顺序：schema_version → manifest → 快照校验和 → save_seq → phase 枚举。
/// 本函数校验快照自身；manifest 与校验和由持久化适配器（P6）负责。
pub fn validate_snapshot(s: &SaveSnapshot, rules: &Rules) -> Vec<String> {
    let mut errs = Vec::new();
    if s.schema_version != 1 {
        errs.push("snapshot: schema_version 不符，拒绝加载且不猜字段迁移".into());
    }
    if s.save_seq == 0 {
        errs.push("snapshot: save_seq 必须为正整数".into());
    }
    if !rules.phase_enum.contains(&s.phase.as_str().to_string()) {
        errs.push(format!("snapshot: phase {} 不在 8 个枚举值内", s.phase.as_str()));
    }
    if s.treasury.vault_balance < 0 || s.treasury.run_available < 0 || s.treasury.run_spent < 0 {
        errs.push("snapshot: 神力三栏不得为负".into());
    }
    if s.treasury.run_available > s.treasury.vault_balance {
        errs.push("snapshot: 本局可用不得大于金库余额".into());
    }
    if s.clocks.intervention_clock_remaining.is_none() && s.clocks.ai_clock_remaining.is_none() {
        errs.push("snapshot: 两个时钟字段必须分别保存".into());
    }
    if s.resolve_cursor.iter().collect::<BTreeSet<_>>().len() != s.resolve_cursor.len() {
        errs.push("snapshot: resolve_cursor 不得含重复 action_id".into());
    }
    errs
}

pub fn validate_event(e: &EventEntry) -> Vec<String> {
    let mut errs = Vec::new();
    if e.event_id.trim().is_empty() {
        errs.push("event: event_id 不能为空".into());
    }
    if e.save_seq == 0 {
        errs.push("event: save_seq 必须为正整数".into());
    }
    if !ALLOWED_EVENT_TYPES.contains(&e.event_type.as_str()) {
        errs.push(format!("event: 未知 event_type {}", e.event_type));
    }
    if !["public", "private", "main_god_only"].contains(&e.visibility.as_str()) {
        errs.push(format!("event: 非法 visibility {}", e.visibility));
    }
    if !["ai_intent", "program", "player_intervention", "system"].contains(&e.source.as_str()) {
        errs.push(format!("event: 非法 source {}", e.source));
    }
    errs
}

#[derive(Debug)]
pub struct LoadedData {
    pub constants: Constants,
    pub rules: Rules,
    pub characters: Vec<CharacterCard>,
    pub worlds: Vec<WorldData>,
}

/// D-029：`data/worlds/` 是剧本文件夹——启动时读取其中全部 `*.json`，不再写死 W01/W02。
/// 按文件名（Unicode 码点）排序，保证同一个文件夹的内容每次加载顺序一致。
pub fn world_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let worlds_dir = dir.join("worlds");
    let read = fs::read_dir(&worlds_dir)
        .map_err(|e| format!("读取剧本文件夹 {} 失败：{}", worlds_dir.display(), e))?;
    let mut files = Vec::new();
    for entry in read {
        let entry = entry.map_err(|e| format!("读取剧本文件夹项失败：{}", e))?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let is_json = path.extension().and_then(|s| s.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("json"));
        if is_json {
            files.push(path);
        }
    }
    files.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    // 从 v0.15 以前的安装升级时，NSIS 不会删除旧版安装目录里遗留的
    // W01.json/W02.json。只要新命名剧本已经存在，就把这两份旧世界隐藏，
    // 避免更新后还看到已经废弃的 W01/W02。
    let has_named = files.iter().any(|p| matches!(
        p.file_name().and_then(|n| n.to_str()),
        Some("无光的灯塔.json") | Some("闹鬼屋.json")
    ));
    if has_named {
        files.retain(|p| !matches!(
            p.file_name().and_then(|n| n.to_str()), Some("W01.json") | Some("W02.json")
        ));
    }
    if files.is_empty() {
        return Err(format!("剧本文件夹 {} 里没有 .json 剧本", worlds_dir.display()));
    }
    Ok(files)
}

/// 找到 `world_id` 对应的剧本源文件；数据版本锁记录的就是这份文件的内容哈希。
pub fn world_source_path(dir: &Path, world_id: &str) -> Result<PathBuf, String> {
    for path in world_files(dir)? {
        let Ok(raw) = fs::read_to_string(&path) else { continue; };
        let Ok(value) = serde_json::from_str::<Value>(&raw) else { continue; };
        if value.get("world_id").and_then(Value::as_str) == Some(world_id) {
            return Ok(path);
        }
    }
    Err(format!("找不到世界 {} 的剧本文件（请在 {} 放一份 world_id 匹配的 .json）", world_id, dir.join("worlds").display()))
}

pub fn world_source_rel(dir: &Path, world_id: &str) -> Result<String, String> {
    let path = world_source_path(dir, world_id)?;
    let rel = path.strip_prefix(dir).map_err(|e| e.to_string())?;
    Ok(rel.to_string_lossy().replace('\\', "/"))
}

/// 旧数据包可以没有神赐表，读到格式错误的表时仍须报错。
pub fn load_innate_catalog(dir: &Path) -> Result<Option<crate::innate::InnateCatalog>, Vec<String>> {
    load_talents(dir, "innate", crate::innate::InnateCatalog::parse)
}

pub fn load_inborn_catalog(dir: &Path) -> Result<Option<crate::talents::InbornCatalog>, Vec<String>> {
    load_talents(dir, "inborn", crate::talents::InbornCatalog::parse)
}

pub fn load_common_catalog(dir: &Path) -> Result<Option<crate::talents::CommonCatalog>, Vec<String>> {
    load_talents(dir, "personal", crate::talents::CommonCatalog::parse)
}

fn load_talents<T>(dir: &Path, key: &str, parse: fn(&str) -> Result<T, String>) -> Result<Option<T>, Vec<String>> {
    let path = dir.join(format!("talents/{key}.json"));
    match fs::read_to_string(&path) {
        Ok(text) => parse(&text)
            .map(Some).map_err(|e| vec![format!("{}: {e}", path.display())]),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(vec![format!("读取 {} 失败: {e}", path.display())]),
    }
}

/// 读取并校验 data/ 目录下所有核心 JSON；任何校验错误整体拒绝。
pub fn load_data_dir(dir: &Path) -> Result<LoadedData, Vec<String>> {
    let mut errs = Vec::new();
    let read_json = |rel: &str| -> Result<Value, String> {
        let path = dir.join(rel);
        let text = fs::read_to_string(&path)
            .map_err(|e| format!("读取 {} 失败: {}", path.display(), e))?;
        serde_json::from_str(&text)
            .map_err(|e| format!("解析 {} 失败: {}", path.display(), e))
    };

    let constants = match read_json("constants.json").and_then(|v| {
        serde_json::from_value::<Constants>(v).map_err(|e| format!("constants.json: {}", e))
    }) {
        Ok(c) => {
            errs.extend(validate_constants(&c));
            Some(c)
        }
        Err(e) => {
            errs.push(e);
            None
        }
    };
    let rules = match read_json("rules.json").and_then(|v| {
        serde_json::from_value::<Rules>(v).map_err(|e| format!("rules.json: {}", e))
    }) {
        Ok(r) => {
            errs.extend(validate_rules(&r));
            Some(r)
        }
        Err(e) => {
            errs.push(e);
            None
        }
    };

    let innate = load_innate_catalog(dir)?;
    let inborn = load_inborn_catalog(dir)?;
    let mut characters = Vec::new();
    let mut worlds = Vec::new();
    let rules_ref = rules.as_ref();
    // The roster is data-driven: every JSON character card in data/characters
    // is a possible party member. This allows arbitrary party sizes and lets
    // the startup generator write a fresh set of N characters.
    let character_dir = dir.join("characters");
    let mut character_files: Vec<_> = match fs::read_dir(&character_dir) {
        Ok(entries) => entries
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("json"))
            .collect(),
        Err(e) => {
            errs.push(format!("读取角色目录 {} 失败: {}", character_dir.display(), e));
            Vec::new()
        }
    };
    character_files.sort();
    for character_path in character_files {
        let name = character_path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        let rel = format!("characters/{}", name);
        match read_json(&rel).and_then(|v| {
            serde_json::from_value::<CharacterCard>(v).map_err(|e| format!("{}: {}", rel, e))
        }) {
            Ok(mut c) => {
                c.innate_talent = innate.as_ref().and_then(|catalog| catalog.starter(&c.id));
                c.inborn_talent = inborn.as_ref().and_then(|catalog| catalog.starter(&c.id));
                errs.extend(validate_character(&c));
                characters.push(c);
            }
            Err(e) => errs.push(e),
        }
    }
    // D-029：扫描剧本文件夹里的所有 *.json。加入新剧本后重启程序即进入可选列表；
    // 按文件名稳定排序（当前 W01.json、W02.json 仍保持 worlds[0]/worlds[1]）。
    let world_paths = match world_files(dir) {
        Ok(paths) => paths,
        Err(e) => { errs.push(e); Vec::new() }
    };
    let mut seen_world_ids = BTreeSet::new();
    for path in world_paths {
        let rel = path.strip_prefix(dir).map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| path.to_string_lossy().to_string());
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => { errs.push(format!("读取 {} 失败: {}", rel, e)); continue; }
        };
        let raw: Value = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(e) => { errs.push(format!("解析 {} 失败: {}", rel, e)); continue; }
        };
        check_mutable_field_whitelist(&raw, &rel, &mut errs);
        match serde_json::from_value::<WorldData>(raw) {
            Ok(w) => {
                if !seen_world_ids.insert(w.world_id.clone()) {
                    errs.push(format!("{}: world_id {} 在剧本文件夹中重复", rel, w.world_id));
                    continue;
                }
                if let Some(r) = rules_ref {
                    errs.extend(validate_world(&w, r));
                }
                worlds.push(w);
            }
            Err(e) => errs.push(format!("{}: {}", rel, e)),
        }
    }
    if !errs.is_empty() {
        return Err(errs);
    }
    Ok(LoadedData {
        constants: constants.expect("checked"),
        rules: rules.expect("checked"),
        characters,
        worlds,
    })
}


/// 只读取出战小队（角色卡与天赋），不解析剧本。
/// 剧本只是本局的故事；即使剧本文件出问题，也不应该让主界面的出战小队跟着消失。
pub fn load_roster(dir: &Path) -> Result<Vec<crate::model::CharacterCard>, Vec<String>> {
    let mut errs = Vec::new();
    let innate = load_innate_catalog(dir)?;
    let inborn = load_inborn_catalog(dir)?;
    let character_dir = dir.join("characters");
    let mut character_files: Vec<_> = match fs::read_dir(&character_dir) {
        Ok(entries) => entries
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("json"))
            .collect(),
        Err(e) => {
            errs.push(format!("读取角色目录 {} 失败: {}", character_dir.display(), e));
            Vec::new()
        }
    };
    character_files.sort();
    let mut characters = Vec::new();
    for character_path in character_files {
        let name = character_path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        let rel = format!("characters/{}", name);
        let parsed = (|| -> Result<crate::model::CharacterCard, String> {
            let text = std::fs::read_to_string(&character_path)
                .map_err(|e| format!("读取 {} 失败: {}", character_path.display(), e))?;
            let value: Value = serde_json::from_str(&text)
                .map_err(|e| format!("解析 characters/{} 失败: {}", name, e))?;
            serde_json::from_value::<crate::model::CharacterCard>(value)
                .map_err(|e| format!("{}: {}", rel, e))
        })();
        match parsed {
            Ok(mut c) => {
                c.innate_talent = innate.as_ref().and_then(|catalog| catalog.starter(&c.id));
                c.inborn_talent = inborn.as_ref().and_then(|catalog| catalog.starter(&c.id));
                errs.extend(validate_character(&c));
                characters.push(c);
            }
            Err(e) => errs.push(e),
        }
    }
    if !errs.is_empty() { return Err(errs); }
    Ok(characters)
}
