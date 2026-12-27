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
    pub modifier: i32,
    #[serde(default)]
    pub applicable_actions: Vec<String>,
    #[serde(default)]
    pub max_hp_bonus: i32,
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
    let mut ids = std::collections::BTreeSet::new();
    for item in &catalog.items {
        if item.item_id.trim().is_empty() || !ids.insert(item.item_id.clone()) {
            errs.push(format!("shop: item_id 重复或为空：{}", item.item_id));
        }
        if item.price < 0 {
            errs.push(format!("shop: {} 的价格不能为负", item.item_id));
        }
        if item.kind != "equipment" && item.kind != "consumable" {
            errs.push(format!("shop: {} 的 kind 非法：{}", item.item_id, item.kind));
        }
        if item.kind == "consumable" && item.max_hp_bonus <= 0 {
            errs.push(format!("shop: 消耗品 {} 缺少可生效效果", item.item_id));
        }
        if item.kind == "equipment" && item.modifier <= 0 {
            errs.push(format!("shop: 装备 {} 缺少有效 modifier", item.item_id));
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
    match strategy {
        // 按性格 / 动机 / 当前目标：关键词命中最重，属性次之。
        "profile" => hits * 4 + attr + 1,
        "survival" => item.max_hp_bonus * 10 + hits * 2 + if item.kind == "consumable" { 3 } else { 0 },
        "equipment" => (if item.kind == "equipment" { 10 } else { 0 }) + hits + attr,
        "balanced" => 50 - item.price + hits,
        _ => -1,
    }
}

fn already_owned_equipment(card: &CharacterCard, item: &ShopItem) -> bool {
    item.kind == "equipment" && card.equipment.iter().any(|e| e.id == item.item_id)
}

fn pick_item(card: &CharacterCard, catalog: &ShopCatalog, strategy: &str, remaining: i32) -> Option<ShopItem> {
    let mut candidates: Vec<&ShopItem> = catalog
        .items
        .iter()
        .filter(|item| item.price > 0 && item.price <= remaining && !already_owned_equipment(card, item))
        .collect();
    candidates.sort_by(|a, b| {
        item_score(card, b, strategy)
            .cmp(&item_score(card, a, strategy))
            .then_with(|| a.item_id.cmp(&b.item_id))
    });
    candidates.first().map(|i| (*i).clone())
}

/// AI 自动消费。非 AI 文案裁定：只按主神定的预算比例与策略规则做确定性选择。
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
    let lineup: Vec<String> = state
        .characters
        .iter()
        .filter(|c| state.in_lineup(&c.id))
        .map(|c| c.id.clone())
        .collect();
    let catalog = state.shop_catalog.clone();
    let mut records = Vec::new();

    for character_id in lineup {
        let budget = state
            .character(&character_id)
            .map(|c| (c.personal_points.max(0) as i64 * percent as i64 / 100) as i32)
            .unwrap_or(0);
        let mut spent = 0;
        loop {
            let Some(card) = state.character(&character_id).cloned() else { break };
            let Some(item) = pick_item(&card, &catalog, strategy, budget - spent) else { break };
            let before = card.personal_points;
            let after = before - item.price;
            let Some(target) = state.character_mut(&character_id) else { break };
            if item.kind == "equipment" {
                target.equipment.push(Equipment {
                    id: item.item_id.clone(),
                    name: item.name.clone(),
                    modifier: item.modifier,
                    applicable_actions: item.applicable_actions.clone(),
                });
            } else {
                target.status.max_hp += item.max_hp_bonus;
                target.status.hp += item.max_hp_bonus;
            }
            target.personal_points = after;
            spent += item.price;
            events.push(
                "ShopPurchase",
                Some(&character_id),
                None,
                json!({
                    "item_id": item.item_id,
                    "name": item.name,
                    "kind": item.kind,
                    "price": item.price,
                    "strategy": strategy,
                    "budget_percent": percent,
                    "points_before": before,
                    "points_after": after,
                    "effect": if item.kind == "equipment" { json!({"modifier": item.modifier, "applicable_actions": item.applicable_actions}) } else { json!({"max_hp_bonus": item.max_hp_bonus}) }
                }),
                "public",
                "program",
                state.round,
                corr,
                state.save_seq,
            );
            records.push(PurchaseRecord {
                character_id: character_id.clone(),
                item_id: item.item_id,
                name: item.name,
                price: item.price,
                points_before: before,
                points_after: after,
            });
        }
    }
    Ok(records)
}

/// 装备词条生效的辅助展示：用于 UI 说明已购买装备的当前加成。
pub fn owned_equipment_summary(card: &CharacterCard) -> Vec<serde_json::Value> {
    card.equipment
        .iter()
        .map(|e| json!({"id": e.id, "name": e.name, "modifier": e.modifier, "applicable_actions": e.applicable_actions}))
        .collect()
}
