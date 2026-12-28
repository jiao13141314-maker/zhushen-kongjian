//! 局间个人商店：个人点数是轮回者的私账，与主神的神力金库完全分开。
//! 商店目录来自 data/shop.json；购买由程序裁定并写 ShopPurchase 事件。

use std::collections::BTreeMap;
use std::path::Path;

use maingodspace_core::model::{CharacterCard, Equipment};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::events::EventBuilder;
use crate::state::EngineState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShopCatalog {
    pub schema_version: u32,
    pub shop_version: String,
    pub currency: String,
    pub attribute_cap: i32,
    pub personal_talent_slots: u32,
    pub personal_points_by_grade: BTreeMap<String, i32>,
    pub items: Vec<ShopItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShopItem {
    pub item_id: String,
    pub name: String,
    pub kind: String,
    pub price: i32,
    pub description: String,
    #[serde(default)]
    pub grade: String,
    #[serde(default)]
    pub modifier: i32,
    #[serde(default)]
    pub applicable_actions: Vec<String>,
    #[serde(default)]
    pub max_hp_bonus: i32,
    #[serde(default)]
    pub damage_bonus: i32,
    #[serde(default)]
    pub armor_bonus: i32,
    #[serde(default)]
    pub check_bonus: i32,
    #[serde(default)]
    pub attribute: String,
    #[serde(default)]
    pub keywords: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseRecord {
    pub character_id: String,
    pub item_id: String,
    pub name: String,
    pub kind: String,
    pub price: i32,
    pub points_before: i32,
    pub points_after: i32,
}

pub fn default_shop_catalog() -> ShopCatalog {
    serde_json::from_str(include_str!("../../../data/shop.json"))
        .expect("内置 shop.json 解析失败")
}

pub fn load_shop_catalog(data_dir: &Path) -> Result<ShopCatalog, Vec<String>> {
    let raw = std::fs::read_to_string(data_dir.join("shop.json"))
        .map_err(|e| vec![format!("读取 shop.json 失败：{e}")])?;
    let catalog: ShopCatalog = serde_json::from_str(&raw)
        .map_err(|e| vec![format!("解析 shop.json 失败：{e}")])?;
    let mut errs = Vec::new();
    if catalog.schema_version != 1 {
        errs.push("shop: schema_version 必须为 1".into());
    }
    if catalog.currency != "personal_points" {
        errs.push("shop: currency 必须为 personal_points".into());
    }
    if catalog.attribute_cap <= 0 || catalog.attribute_cap > 5 {
        errs.push("shop: attribute_cap 须在 1..=5".into());
    }
    let mut ids = std::collections::BTreeSet::new();
    for item in &catalog.items {
        if item.item_id.trim().is_empty() || !ids.insert(item.item_id.clone()) {
            errs.push(format!("shop: item_id 重复或为空：{}", item.item_id));
        }
        if item.price < 0 {
            errs.push(format!("shop: {} 的价格不能为负", item.item_id));
        }
        if !matches!(item.kind.as_str(), "equipment" | "consumable" | "bloodline" | "talent" | "training") {
            errs.push(format!("shop: {} 的 kind 非法：{}", item.item_id, item.kind));
        }
        if item.kind == "equipment"
            && item.modifier <= 0 && item.damage_bonus <= 0 && item.armor_bonus <= 0
        {
            errs.push(format!("shop: 装备 {} 缺少有效效果", item.item_id));
        }
        if item.kind == "consumable" && item.max_hp_bonus <= 0 {
            errs.push(format!("shop: 消耗品 {} 缺少可生效效果", item.item_id));
        }
        if matches!(item.kind.as_str(), "bloodline" | "talent")
            && item.max_hp_bonus <= 0 && item.damage_bonus <= 0 && item.armor_bonus <= 0 && item.check_bonus <= 0
        {
            errs.push(format!("shop: {} {} 没有可生效的效果", item.kind, item.item_id));
        }
        if item.kind == "training" && !matches!(item.attribute.as_str(), "体魄" | "观察" | "交际" | "意志") {
            errs.push(format!("shop: 训练 {} 的 attribute 非法：{}", item.item_id, item.attribute));
        }
    }
    if errs.is_empty() { Ok(catalog) } else { Err(errs) }
}

fn attr_value(card: &CharacterCard, name: &str) -> i32 {
    match name {
        "体魄" => card.attributes.body,
        "观察" => card.attributes.observation,
        "交际" => card.attributes.social,
        "意志" => card.attributes.will,
        _ => 0,
    }
}

fn attr_mut<'a>(card: &'a mut CharacterCard, name: &str) -> Option<&'a mut i32> {
    match name {
        "体魄" => Some(&mut card.attributes.body),
        "观察" => Some(&mut card.attributes.observation),
        "交际" => Some(&mut card.attributes.social),
        "意志" => Some(&mut card.attributes.will),
        _ => None,
    }
}

fn keyword_hits(card: &CharacterCard, item: &ShopItem) -> i32 {
    let text = format!(
        "{} {} {} {} {}",
        card.name,
        card.motivation,
        card.personality,
        card.current_goal,
        card.risk_preference
    );
    item.keywords.iter().filter(|k| !k.is_empty() && text.contains(k.as_str())).count() as i32
}

fn item_score(card: &CharacterCard, item: &ShopItem, strategy: &str) -> i32 {
    let hits = keyword_hits(card, item);
    let attr = attr_value(card, &item.attribute);
    let effect = item.max_hp_bonus + item.damage_bonus * 2 + item.armor_bonus * 2 + item.check_bonus * 3;
    match strategy {
        // 按性格 / 动机 / 当前目标：关键词命中最重，属性次之。
        "profile" => hits * 4 + attr + 1,
        "survival" => item.max_hp_bonus * 8 + item.armor_bonus * 2 + hits * 2,
        "equipment" => match item.kind.as_str() {
            "equipment" | "bloodline" | "talent" => 10 + effect + hits,
            _ => hits,
        },
        "balanced" => 50 - item.price + hits,
        _ => -1,
    }
}

fn already_owned_equipment(card: &CharacterCard, item: &ShopItem) -> bool {
    item.kind == "equipment" && card.equipment.iter().any(|e| e.id == item.item_id)
}

fn item_available(card: &CharacterCard, item: &ShopItem, catalog: &ShopCatalog) -> bool {
    match item.kind.as_str() {
        "equipment" => !already_owned_equipment(card, item),
        "consumable" | "training" => true,
        "bloodline" => card.bloodline.as_deref().map(|s| s.is_empty()).unwrap_or(true),
        "talent" => !card.personal_talents.contains(&item.item_id)
            && card.personal_talents.len() < catalog.personal_talent_slots as usize,
        _ => false,
    }
}

fn pick_item(
    card: &CharacterCard,
    catalog: &ShopCatalog,
    strategy: &str,
    remaining: i32,
) -> Option<ShopItem> {
    let mut candidates: Vec<&ShopItem> = catalog
        .items
        .iter()
        .filter(|item| item.price > 0 && item.price <= remaining && item_available(card, item, catalog))
        .filter(|item| item.kind != "training" || attr_value(card, &item.attribute) < catalog.attribute_cap)
        .collect();
    candidates.sort_by(|a, b| {
        item_score(card, b, strategy)
            .cmp(&item_score(card, a, strategy))
            .then_with(|| a.item_id.cmp(&b.item_id))
    });
    candidates.first().map(|i| (*i).clone())
}

fn apply_hp_bonus(card: &mut CharacterCard, bonus: i32) {
    if bonus == 0 { return; }
    card.status.max_hp = (card.status.max_hp + bonus).max(1);
    card.status.hp = (card.status.hp + bonus).clamp(0, card.status.max_hp);
}

/// 单件购买：主神指定采购与自动消费共用；所有效果只在 Engine 里生效。
pub fn buy_item(
    state: &mut EngineState,
    events: &mut EventBuilder,
    character_id: &str,
    item_id: &str,
    corr: &str,
) -> Result<PurchaseRecord, String> {
    let catalog = state.shop_catalog.clone();
    let item = catalog.items.iter().find(|i| i.item_id == item_id).cloned()
        .ok_or_else(|| format!("商店没有商品 {item_id}"))?;
    let Some(card) = state.character(character_id).cloned() else {
        return Err(format!("轮回者 {character_id} 不存在"));
    };
    if !card.alive { return Err(format!("{} 已死亡，无法消费", card.name)); }
    if card.personal_points < item.price {
        return Err(format!("个人点数不足：需要 {}，{} 只有 {}",
            item.price, card.name, card.personal_points));
    }
    let old_bloodline_bonus = card.bloodline.as_deref()
        .and_then(|id| catalog.items.iter().find(|i| i.kind == "bloodline" && i.item_id == id))
        .map(|i| i.max_hp_bonus)
        .unwrap_or(0);

    match item.kind.as_str() {
        "equipment" => {
            if already_owned_equipment(&card, &item) { return Err("已经拥有这件装备".into()); }
        }
        "consumable" => {}
        "bloodline" => {
            if card.bloodline.as_deref() == Some(item.item_id.as_str()) {
                return Err("已经拥有这条血统".into());
            }
        }
        "talent" => {
            if card.personal_talents.contains(&item.item_id) {
                return Err("已经拥有这个个人天赋".into());
            }
            if card.personal_talents.len() >= catalog.personal_talent_slots as usize {
                return Err(format!("个人天赋栏已满（{} 格）", catalog.personal_talent_slots));
            }
        }
        "training" => {
            let current = attr_value(&card, &item.attribute);
            if current >= catalog.attribute_cap {
                return Err(format!("{} 已达属性上限 {}", item.attribute, catalog.attribute_cap));
            }
        }
        _ => return Err(format!("未知商品类型 {}", item.kind)),
    }

    let before = card.personal_points;
    let after = before - item.price;
    let card_mut = state.character_mut(character_id).expect("character checked");
    card_mut.personal_points = after;
    match item.kind.as_str() {
        "equipment" => {
            card_mut.equipment.push(Equipment {
                id: item.item_id.clone(),
                name: item.name.clone(),
                modifier: item.modifier,
                applicable_actions: item.applicable_actions.clone(),
                damage_bonus: item.damage_bonus,
                armor_bonus: item.armor_bonus,
            });
        }
        "consumable" => apply_hp_bonus(card_mut, item.max_hp_bonus),
        "bloodline" => {
            let delta = item.max_hp_bonus - old_bloodline_bonus;
            apply_hp_bonus(card_mut, delta);
            card_mut.bloodline = Some(item.item_id.clone());
        }
        "talent" => {
            card_mut.personal_talents.push(item.item_id.clone());
            apply_hp_bonus(card_mut, item.max_hp_bonus);
        }
        "training" => {
            if let Some(a) = attr_mut(card_mut, &item.attribute) {
                *a += 1;
            }
        }
        _ => {}
    }
    events.push(
        "ShopPurchase",
        Some(character_id),
        None,
        json!({
            "item_id": item.item_id,
            "name": item.name,
            "kind": item.kind,
            "grade": item.grade,
            "price": item.price,
            "points_before": before,
            "points_after": after,
            "attribute": item.attribute,
            "max_hp_bonus": item.max_hp_bonus,
            "damage_bonus": item.damage_bonus,
            "armor_bonus": item.armor_bonus,
            "check_bonus": item.check_bonus,
            "modifier": item.modifier,
            "applicable_actions": item.applicable_actions
        }),
        "public",
        "program",
        state.round,
        corr,
        state.save_seq,
    );
    Ok(PurchaseRecord {
        character_id: character_id.to_string(),
        item_id: item.item_id,
        name: item.name,
        kind: item.kind,
        price: item.price,
        points_before: before,
        points_after: after,
    })
}

/// AI 自动消费：按主神定的预算比例与策略规则做确定性选品（不是额外 LLM 调用）。
pub fn auto_shop(
    state: &mut EngineState,
    events: &mut EventBuilder,
    strategy: &str,
    budget_percent: u32,
    corr: &str,
) -> Result<Vec<PurchaseRecord>, String> {
    if !matches!(strategy, "profile" | "survival" | "equipment" | "balanced") {
        return Err(format!("未知商店策略：{strategy}"));
    }
    let percent = budget_percent.min(100);
    let roster: Vec<String> = state.characters.iter().filter(|c| c.alive).map(|c| c.id.clone()).collect();
    let catalog = state.shop_catalog.clone();
    let mut records = Vec::new();
    for character_id in roster {
        let budget = state.character(&character_id)
            .map(|c| (c.personal_points.max(0) as i64 * percent as i64 / 100) as i32)
            .unwrap_or(0);
        let mut spent = 0;
        loop {
            let Some(card) = state.character(&character_id).cloned() else { break };
            let Some(item) = pick_item(&card, &catalog, strategy, budget - spent) else { break };
            match buy_item(state, events, &character_id, &item.item_id, corr) {
                Ok(record) => { spent += record.price; records.push(record); }
                Err(_) => break,
            }
        }
    }
    Ok(records)
}
