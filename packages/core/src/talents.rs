//! 先天固定的个人天赋和从商店习得的通用天赋。神赐保留旧存档的 innate 字段。
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::innate::{CheckRule, Condition, InnateRank, Scope};
use crate::model::CharacterCard;
use crate::progression::derive_unit;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InbornTalent {
    pub talent_id: String,
    pub name: String,
    pub description: String,
    pub motto: String,
    pub rule: CheckRule,
    /// 名册与阵亡者已分完基础天赋后才会用到。任一条件成立只加一次。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alternatives: Vec<CheckRule>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InbornCatalog {
    pub schema_version: u32,
    pub starters: BTreeMap<String, String>,
    pub recruits: BTreeMap<String, Vec<String>>,
    pub talents: Vec<InbornTalent>,
}

impl InbornCatalog {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let catalog: Self = serde_json::from_str(raw).map_err(|e| e.to_string())?;
        if catalog.schema_version != 1 { return Err("不支持的个人天赋版本".into()); }
        let mut ids = BTreeSet::new();
        let mut names = BTreeSet::new();
        let mut rules = BTreeSet::new();
        for t in &catalog.talents {
            let attrs: BTreeSet<_> = t.rule.attrs.iter().map(|a| *a as u8).collect();
            if !t.talent_id.starts_with("IN_") || t.talent_id.contains('+') || !ids.insert(&t.talent_id)
                || !names.insert(&t.name) || t.name.trim().is_empty() || t.name.contains('·') || t.description.trim().is_empty()
                || t.motto.trim().is_empty() || t.rule.scope != Scope::Own || t.rule.bonus != 1
                || attrs.is_empty() || attrs.len() != t.rule.attrs.len()
                || !rules.insert((t.rule.when as u8, attrs))
                || t.rule.when == Condition::Rallied || !t.alternatives.is_empty()
            {
                return Err(format!("个人天赋 {} 的名称或触发规则无效", t.talent_id));
            }
        }
        // Any number of generated party members may share a talent.
        if catalog.starters.is_empty() {
            return Err("缺少起始角色的个人天赋".into());
        }
        let mut pools = BTreeSet::new();
        for kind in ["cautious", "aggressive", "empathetic"] {
            let pool = catalog.recruits.get(kind).ok_or_else(|| format!("缺少 {kind} 个人天赋池"))?;
            if pool.is_empty() || pool.iter().any(|id| !pools.insert(id)) {
                return Err(format!("{kind} 个人天赋池为空或包含重复条目"));
            }
        }
        if pools != ids { return Err("个人天赋池没有准确覆盖定义表".into()); }
        Ok(catalog)
    }

    pub fn starter(&self, id: &str) -> Option<InbornTalent> {
        let key = self.starters.get(id)?;
        self.talents.iter().find(|t| &t.talent_id == key).cloned()
    }

    /// 固定保留三位初始角色的专属项。优先倾向池，用完再从其他池选，从不循环分配。
    pub fn draw(
        &self, kind: &str, seed: u64, round: u32, salt: u64, used: &mut BTreeSet<String>,
    ) -> Option<InbornTalent> {
        let preferred = self.recruits.get(kind)?;
        let selected = self.talents.iter().filter(|t| {
            !used.contains(&t.talent_id) && !self.starters.values().any(|id| id == &t.talent_id)
        }).min_by_key(|t| {
            let key = format!("inborn:{kind}:{}", t.talent_id);
            (!preferred.contains(&t.talent_id), derive_unit(seed, round, salt, 0, &key).to_bits())
        }).cloned().or_else(|| self.unique_combination(kind, used))?;
        used.insert(selected.talent_id.clone());
        Some(selected)
    }

    /// 长档允许多次全灭重组。基础池分完后，按条件组合生成新的专属天赋。
    /// ID 来自实际采用的规则，始终按同一顺序组合，不靠改名或给角色编号来绕开查重。
    fn unique_combination(&self, kind: &str, used: &BTreeSet<String>) -> Option<InbornTalent> {
        let preferred = self.recruits.get(kind)?;
        let mut all: Vec<_> = self.talents.iter().collect();
        all.sort_by_key(|t| (!preferred.contains(&t.talent_id), &t.talent_id));
        for size in 2..=all.len() {
            let mut indices: Vec<_> = (0..size).collect();
            loop {
                let mut parts: Vec<_> = indices.iter().map(|i| all[*i]).collect();
                parts.sort_by_key(|t| &t.talent_id);
                let key = parts.iter().map(|t| t.talent_id.as_str()).collect::<Vec<_>>().join("+");
                // 优先让各分支覆盖不同属性，防止「至少两人」把同属性的「至少三人」完全吞掉。
                let distinct = parts.iter().enumerate().all(|(i, t)| parts[..i].iter().all(|prev|
                    prev.rule.when != t.rule.when && !prev.rule.attrs.iter().any(|a| t.rule.attrs.contains(a))));
                if (distinct || size > 4) && !used.contains(&key) {
                    let name = parts.iter().map(|t| t.name.as_str()).collect::<Vec<_>>().join("·");
                    let mut description = parts.iter().map(|t| t.description.as_str()).collect::<String>();
                    if !distinct { description.push_str("每次检定至多 +1。"); }
                    return Some(InbornTalent {
                        talent_id: key, name, description,
                        motto: format!("{}{}", parts[0].motto, parts[1].motto),
                        rule: parts[0].rule.clone(),
                        alternatives: parts.iter().skip(1).map(|t| t.rule.clone()).collect(),
                    });
                }
                let Some(i) = (0..size).rev().find(|i| indices[*i] < all.len() - size + *i) else { break };
                indices[i] += 1;
                for j in (i + 1)..size { indices[j] = indices[j - 1] + 1; }
            }
        }
        None
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommonStage {
    pub rank: InnateRank,
    pub name: String,
    pub description: String,
    pub cost: u32,
    pub required_clears: u32,
    #[serde(default)]
    pub damage_bonus: i32,
    #[serde(default)]
    pub armor_bonus: i32,
    #[serde(default)]
    pub check_bonus: i32,
    #[serde(default)]
    pub max_hp_bonus: i32,
    #[serde(default)]
    pub ally_attack: i32,
    #[serde(default)]
    pub ally_armor: i32,
}

impl CommonStage {
    fn effects(&self) -> [i32; 6] {
        [self.damage_bonus, self.armor_bonus, self.check_bonus, self.max_hp_bonus, self.ally_attack, self.ally_armor]
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommonTalent {
    pub talent_id: String,
    pub name: String,
    pub description: String,
    pub motto: String,
    pub path: Vec<CommonStage>,
}

impl CommonTalent {
    pub fn stage(&self, rank: InnateRank) -> Option<&CommonStage> {
        self.path.get(rank as usize).filter(|s| s.rank == rank)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommonCatalog {
    pub schema_version: u32,
    pub talents: Vec<CommonTalent>,
}

impl CommonCatalog {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let catalog: Self = serde_json::from_str(raw).map_err(|e| e.to_string())?;
        if catalog.schema_version != 1 || catalog.talents.is_empty() {
            return Err("不支持的通用天赋版本或空表".into());
        }
        let mut ids = BTreeSet::new();
        let mut names = BTreeSet::new();
        for def in &catalog.talents {
            if !def.talent_id.starts_with("PT_") || !ids.insert(&def.talent_id)
                || def.motto.trim().is_empty() || def.path.len() != InnateRank::ALL.len()
                || def.path[0].name != def.name || def.path[0].description != def.description
            {
                return Err(format!("通用天赋 {} 重复、缺阶或初始信息不一致", def.talent_id));
            }
            for (i, s) in def.path.iter().enumerate() {
                let effects = s.effects();
                let valid = if i == 0 {
                    s.cost == 0 && s.required_clears == 0 && effects.iter().any(|n| *n > 0)
                } else {
                    let prev = &def.path[i - 1];
                    s.cost > prev.cost && s.required_clears > prev.required_clears
                        && effects != prev.effects()
                        && effects.iter().zip(prev.effects()).all(|(n, before)| *n >= before)
                };
                if !valid || s.rank != InnateRank::ALL[i] || !names.insert(&s.name)
                    || s.name.trim().is_empty() || s.description.trim().is_empty()
                    || effects.iter().zip([6, 4, 2, 12, 3, 3]).any(|(n, max)| !(0..=max).contains(n))
                {
                    return Err(format!("通用天赋 {} 第 {} 阶的效果或条件无效", def.talent_id, i + 1));
                }
            }
        }
        Ok(catalog)
    }

    pub fn get(&self, id: &str) -> Option<&CommonTalent> {
        self.talents.iter().find(|t| t.talent_id == id)
    }

    pub fn learned(&self, card: &CharacterCard, id: &str) -> Option<&CommonStage> {
        if !card.personal_talents.iter().any(|known| known == id) { return None; }
        self.get(id)?.stage(card.personal_talent_ranks.get(id).copied().unwrap_or_default())
    }
}
