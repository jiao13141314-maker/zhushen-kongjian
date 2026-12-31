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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

fn apply_hp_bonus(card: &mut CharacterCard, bonus: i32) {
    if bonus == 0 { return; }
    card.status.max_hp = (card.status.max_hp + bonus).max(1);
    card.status.hp = (card.status.hp + bonus).clamp(0, card.status.max_hp);
}

/// 执行已选商品。只有引擎与内部回归工具直接调用，桌面不接受指定商品的指令。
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
                return Err("已经拥有这个通用天赋".into());
            }
            if card.personal_talents.len() >= catalog.personal_talent_slots as usize {
                return Err(format!("通用天赋栏已满（{} 格）", catalog.personal_talent_slots));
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

/// 与角色卡一并存档，打开主神空间、投票失败或读档后只回看同一份账单。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShopDecision {
    pub character_id: String,
    pub name: String,
    pub before: i32,
    pub after: i32,
    pub reason: String,
    pub purchases: Vec<PurchaseRecord>,
}

struct Preference<'a> {
    item: &'a ShopItem,
    score: i32,
    reason: String,
}

// 单人可见信息。不能读取队友私聊、未揭示剧本、主神金库或其他人的余额。
fn preference<'a>(c: &CharacterCard, item: &'a ShopItem) -> Preference<'a> {
    let profile = format!("{} {} {} {}", c.personality, c.current_goal, c.motivation,
        c.skills.keys().cloned().collect::<Vec<_>>().join(" "));
    let has = |words: &[&str]| words.iter().any(|s| profile.contains(s));
    let careful = c.risk_preference == "低" || has(&["谨慎", "稳妥", "算账"]);
    let bold = c.risk_preference == "高" || has(&["强袭", "先动手", "激进"]);
    let medic = has(&["急救", "安抚", "同伴", "所有人", "队友", "温和", "照看"]);
    let investigator = has(&["线索", "情报", "调查", "观察"]);
    let injury = c.status.max_hp.saturating_sub(c.status.hp);
    let critical = c.status.hp <= c.status.max_hp / 2;
    let hits = keyword_hits(c,item).min(3);
    let mut score = 6 + hits * 6 + item.damage_bonus * 4 + item.armor_bonus * 5
        + item.max_hp_bonus * 2 + item.check_bonus * 6 + item.modifier * 3;
    let mut reason = "下次还要进陌生的地方，给自己多留一手。".to_string();
    if item.kind == "training" {
        let value = attr_value(c, &item.attribute);
        score += (4 - value).max(0) * 8;
        reason = format!("{}只有 {} 点。先把基础练好，下次少吃亏。", item.attribute, value);
    }
    if item.kind == "bloodline" && c.personal_points < item.price {
        score -= 12;
    }
    if matches!(item.item_id.as_str(), "SHOP_SCOPE" | "BL_NIGHT" | "BL_VOID") && investigator {
        score += if item.item_id == "SHOP_SCOPE" { 56 } else { 42 };
        reason = "线索越早看出来，后面要冒的险就越少。".into();
    } else if item.item_id == "PT_FIELD_MEDIC" && medic {
        score += 68;
        reason = "队友倒下时，手上稳一分，就能多救一个人。".into();
    } else if item.item_id == "SHOP_GAUNTLET" && bold {
        score += 60;
        reason = "我习惯先动手。每一拳重一点，就少挨一次反击。".into();
    } else if item.damage_bonus > 0 && bold {
        score += 30;
        reason = "冲在前面就得有把握尽快结束战斗。".into();
    } else if item.armor_bonus > 0 && (medic || careful) {
        score += 16;
        reason = "护好自己，遇到危险才有余力照应别人。".into();
    } else if item.item_id == "SHOP_CROWBAR" && has(&["打通","出口","门锁","库房"]) {
        score += 24;
        reason = "再碰上锁死的出口，我想自己把门撬开。".into();
    } else if item.item_id == "SHOP_GLOVES" && has(&["电闸","维修","供电"]) {
        score += 35;
        reason = "遇上断电，动手修之前得有一副绝缘手套。".into();
    } else if item.check_bonus > 0 && careful {
        score += 15;
        reason = "与其碰运气，我更愿意让每次判断都稳一点。".into();
    }
    if injury > 0 && (item.armor_bonus > 0 || item.max_hp_bonus > 0) {
        score += if critical { 48 + item.armor_bonus * 36 + item.max_hp_bonus * 4 }
                 else { injury.min(5) * (3 + item.armor_bonus) };
        if critical {
            reason = format!("这趟只剩 {} 点生命，下次得先保住命。", c.status.hp);
        } else if score >= 45 && item.armor_bonus > 0 {
            reason = format!("刚吃了 {injury} 点伤害，下次得挡住一些。");
        }
    }
    if item.kind == "consumable" && !critical && c.status.max_hp >= 12 { score -= 20; }
    if item.kind == "bloodline" && item.price >= 100 && c.personal_points >= item.price {
        score += 10;
    }
    Preference { item, score, reason }
}

fn decide(c:&CharacterCard, catalog:&ShopCatalog) -> (Option<String>,String) {
    let mut ranked: Vec<_> = catalog.items.iter()
        .filter(|i| i.price>0 && item_available(c,i,catalog))
        .filter(|i| i.kind!="training" || attr_value(c,&i.attribute)<catalog.attribute_cap)
        .map(|i| preference(c,i)).collect();
    ranked.sort_by(|a,b| b.score.cmp(&a.score)
        .then(a.item.price.cmp(&b.item.price)).then(a.item.item_id.cmp(&b.item.item_id)));
    let Some(goal) = ranked.first() else {return (None,"现有装备够用，先把点数留着。".into())};
    let urgent = c.status.hp <= c.status.max_hp / 2;
    let careful = c.risk_preference=="低" || c.personality.contains("谨慎");
    let affordable = ranked.iter().find(|v| v.item.price<=c.personal_points);
    if let Some(choice) = affordable {
        let save_for_goal = !urgent && goal.item.price > c.personal_points
            && (careful || goal.score - choice.score >= 18)
            && (goal.item.price - c.personal_points <= 85 || choice.score < 28);
        if !save_for_goal && (choice.score >= 24 || urgent || choice.score >= 16 && !careful) {
            return (Some(choice.item.item_id.clone()), choice.reason.clone());
        }
    }
    if goal.item.price > c.personal_points {
        (None,format!("想换「{}」，还差 {} 点，这次先攒着。",goal.item.name,goal.item.price-c.personal_points))
    } else {
        (None,"现在的行头够用了。没有值得换的，就把点数带到下一次。".into())
    }
}

/// 返回主神空间后，每个出战幸存者独立选择最需要的一件，或把全部余额留到下一次。
/// 已完成时直接返回快照记录，既不重跑评分，也不重复发出购买事件。
pub fn resolve_shopping(state:&mut EngineState,events:&mut EventBuilder,corr:&str)
    -> Result<Vec<ShopDecision>,String> {
    if state.world_ended.is_none() || state.phase != maingodspace_core::model::Phase::WorldEnd {
        return Err("请先完成剧本，回到主神空间后才可逛店".into());
    }
    if let Some(previous)=&state.shop_decisions { return Ok(previous.clone()); }
    if crate::innate_space::has_pending(state) {
        crate::innate_space::resolve(state,events,corr)?;
    }
    let actors=state.alive_character_ids();
    let mut choices=Vec::new();
    let aborted=state.player_aborted || state.world_ended.as_ref().is_some_and(|end| end.reason=="player_aborted");
    for id in actors {
        let Some(c)=state.character(&id).filter(|c| crate::party::available(c)) else {continue};
        let (item_id,reason)=if aborted {(None,"这次行动中止，留着点数再做打算。".into())}
            else {decide(c,&state.shop_catalog)};
        let mut record=ShopDecision{character_id:id.clone(),name:c.name.clone(),before:c.personal_points,
            after:c.personal_points,reason,purchases:Vec::new()};
        if let Some(item_id)=item_id {
            let purchase=buy_item(state,events,&id,&item_id,corr)?;
            record.after=purchase.points_after;
            record.purchases.push(purchase);
        }
        choices.push(record);
    }
    let receipts:Vec<_>=choices.iter().flat_map(|d| &d.purchases).collect();
    let total:i64=receipts.iter().map(|p| i64::from(p.price)).sum();
    events.push("AutoShopCompleted",Some("system"),None,
        json!({"strategy":"autonomous","total_spent":total,"purchases":receipts,"decisions":choices}),
        "public","program",state.round,corr,state.save_seq);
    state.shop_decisions=Some(choices.clone());
    Ok(choices)
}
