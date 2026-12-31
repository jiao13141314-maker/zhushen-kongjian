//! 神赐随角色卡保存。效果类型是封闭枚举，外部数据只负责分配、数值与文案。

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::model::{CheckAttr, Difficulty};
use crate::progression::derive_unit;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum InnateId {
    ItTrace,
    ItBreach,
    ItRally,
    ItAlone,
    ItDeduction,
    ItFocus,
    ItDefiance,
    ItVanguard,
    ItPartner,
    ItFirstAid,
    ItComposure,
    ItPioneer,
    ItMechanism,
    ItSalvage,
    ItDanger,
    ItRoutine,
    ItLookout,
    ItEdge,
    ItBastion,
    ItDuel,
    ItRegen,
    ItBrace,
    ItPresence,
    ItSurge,
    ItShelter,
    ItChorus,
    ItRelay,
    ItRescue,
    ItGrit,
    ItStandard,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum InnateRank {
    #[default]
    D,
    C,
    B,
    A,
    S,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    #[default]
    #[serde(rename = "self")]
    Own,
    Ally,
    Team,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    Always, Clue, NoClue, Alone, Few, Pair, Company, Three, Hurt, Healthy,
    Simple, Normal, Hard, Challenge, Find, Mechanism, Danger, Strike, Threat, Rallied,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckRule {
    pub scope: Scope,
    pub attrs: Vec<CheckAttr>,
    pub when: Condition,
    pub bonus: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InnateStage {
    pub rank: InnateRank,
    pub name: String,
    pub cost: u32,
    pub required_clears: u32,
    pub description: String,
    pub checks: u32,
    pub heals: u32,
    /// 每个剧本的片语上限。权限由神赐 ID 和当前阶位决定，不能从存档任意授予。
    #[serde(default)]
    pub whispers: u32,
    #[serde(default)]
    pub rules: Vec<CheckRule>,
    #[serde(default)]
    pub heal: i32,
    #[serde(default)]
    pub heal_scope: Scope,
    #[serde(default)]
    pub guards: u32,
    #[serde(default)]
    pub guard: i32,
    #[serde(default)]
    pub guard_scope: Scope,
    #[serde(default)]
    pub attack: i32,
    #[serde(default)]
    pub armor: i32,
    #[serde(default)]
    pub ally_attack: i32,
    #[serde(default)]
    pub ally_armor: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InnateDef {
    pub talent_id: InnateId,
    pub name: String,
    pub bonus: i32,
    pub description: String,
    pub motto: String,
    #[serde(default)]
    pub path: Vec<InnateStage>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InnateCatalog {
    pub schema_version: u32,
    pub starters: BTreeMap<String, InnateId>,
    pub recruits: BTreeMap<String, Vec<InnateId>>,
    pub talents: Vec<InnateDef>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Benefit {
    #[default]
    Check,
    Heal,
    Guard,
    Attack,
    Armor,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InnateUse {
    pub round: u32,
    pub action_id: String,
    pub target_id: String,
    pub amount: i32,
    #[serde(default)]
    pub before: i32,
    pub difficulty_target: Option<i32>,
    #[serde(default)]
    pub kind: Benefit,
    #[serde(default)]
    pub rank: InnateRank,
}

impl InnateUse {
    pub fn turned_failure(&self) -> bool {
        self.difficulty_target.is_some_and(|target| self.before < target && self.after() >= target)
    }

    pub fn after(&self) -> i32 {
        match self.kind {
            Benefit::Guard | Benefit::Armor => self.before - self.amount,
            _ => self.before + self.amount,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InnateChoice {
    Promote,
    Train,
    Reinforce,
    Reserve,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InnateDecision {
    pub choice: InnateChoice,
    #[serde(default)]
    pub talent_id: Option<String>,
    pub reason: String,
    pub effect: String,
    pub spent: u32,
    pub before: u32,
    pub after: u32,
    pub rank_before: InnateRank,
    pub rank_after: InnateRank,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InnateTalent {
    pub def: InnateDef,
    #[serde(default)]
    pub rank: InnateRank,
    #[serde(default)]
    pub marks: u32,
    #[serde(default)]
    pub clears: u32,
    /// 本次通关已结算的印记。仅在切换到下一世界时清零。
    #[serde(default)]
    pub earned: u32,
    #[serde(default)]
    pub decision: Option<InnateDecision>,
    /// 按场景和收益种类计次。离开、返回和读档都不能刷新。
    #[serde(default, deserialize_with = "read_uses", skip_serializing_if = "BTreeMap::is_empty")]
    pub used: BTreeMap<String, Vec<InnateUse>>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub rallied: BTreeSet<String>,
}

// 兼容早期仅有 D 阶、每场景只留一条记录的角色卡。
fn read_uses<'de, D: serde::Deserializer<'de>>(d: D) -> Result<BTreeMap<String, Vec<InnateUse>>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Uses { Several(Vec<InnateUse>), One(InnateUse) }
    let map = BTreeMap::<String, Uses>::deserialize(d)?;
    Ok(map.into_iter().map(|(scene, list)| (scene, match list {
        Uses::Several(records) => records,
        Uses::One(mut record) => {
            if record.difficulty_target.is_none() { record.kind = Benefit::Heal; }
            vec![record]
        }
    })).collect())
}

impl InnateRank {
    pub const ALL: [Self; 5] = [Self::D, Self::C, Self::B, Self::A, Self::S];

    pub fn next(self) -> Option<Self> {
        Self::ALL.get(self as usize + 1).copied()
    }
}

impl Scope {
    pub fn applies(self, own: bool) -> bool {
        self == Self::Team || own == (self == Self::Own)
    }
}

impl InnateId {
    pub fn whisper_limit(self, rank: InnateRank) -> u32 {
        match self {
            Self::ItLookout | Self::ItComposure => match rank {
                InnateRank::D | InnateRank::C | InnateRank::B => 1,
                InnateRank::A | InnateRank::S => 2,
            },
            _ => 0,
        }
    }
}

impl InnateStage {
    fn valid_effects(&self) -> bool {
        let modifiers = [self.attack, self.armor, self.ally_attack, self.ally_armor];
        self.checks <= 3 && self.heals <= 3 && self.guards <= 3
            && (self.checks == 0) == self.rules.is_empty()
            && self.rules.iter().all(|r| (1..=2).contains(&r.bonus))
            && (self.heals == 0) == (self.heal == 0) && (0..=5).contains(&self.heal)
            && (self.guards == 0) == (self.guard == 0) && (0..=4).contains(&self.guard)
            && modifiers.iter().all(|v| (0..=5).contains(v))
            && (self.checks + self.heals + self.guards > 0 || modifiers.iter().any(|v| *v > 0))
    }
}

impl InnateCatalog {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let catalog: Self = serde_json::from_str(raw).map_err(|e| e.to_string())?;
        if catalog.schema_version != 1 {
            return Err("不支持的神赐版本".into());
        }
        let mut ids = BTreeSet::new();
        let mut names = BTreeSet::new();
        for def in &catalog.talents {
            if !ids.insert(def.talent_id) || !(1..=2).contains(&def.bonus)
                || def.motto.trim().is_empty() || def.path.len() != InnateRank::ALL.len()
                || def.name != def.path[0].name || def.description != def.path[0].description
            {
                return Err(format!("神赐 {:?} 重复、缺阶或初始信息不一致", def.talent_id));
            }
            for (i, stage) in def.path.iter().enumerate() {
                let cost_ok = if i == 0 {
                    stage.cost == 0 && stage.required_clears == 0
                } else {
                    let prev = &def.path[i - 1];
                    stage.cost > prev.cost && stage.required_clears > prev.required_clears
                };
                if !cost_ok || stage.rank != InnateRank::ALL[i] || !stage.valid_effects()
                    || stage.whispers != def.talent_id.whisper_limit(stage.rank)
                    || stage.name.trim().is_empty() || !names.insert(&stage.name)
                    || stage.description.trim().is_empty()
                {
                    return Err(format!("神赐 {:?} 第 {} 阶的名称、效果或升阶条件非法", def.talent_id, i + 1));
                }
            }
        }
        // Starter mappings are generated per party; any non-empty roster is valid.
        if catalog.starters.is_empty() {
            return Err("缺少起始角色的神赐".into());
        }
        let mut recruitable = BTreeSet::new();
        for kind in ["cautious", "aggressive", "empathetic"] {
            let pool = catalog.recruits.get(kind).ok_or_else(|| format!("缺少 {kind} 神赐池"))?;
            if pool.is_empty() || pool.iter().any(|id| !recruitable.insert(*id)) {
                return Err(format!("{kind} 神赐池为空或重复"));
            }
        }
        if recruitable != ids || catalog.starters.values().any(|id| !ids.contains(id)) {
            return Err("招募池须覆盖所有神赐，起始角色与招募池只能引用已定义的神赐".into());
        }
        Ok(catalog)
    }

    pub fn grant(&self, id: InnateId) -> Option<InnateTalent> {
        let def = self.talents.iter().find(|t| t.talent_id == id)?.clone();
        Some(InnateTalent {
            def, rank: InnateRank::D, marks: 0, clears: 0, earned: 0, decision: None,
            used: BTreeMap::new(), rallied: BTreeSet::new(),
        })
    }

    pub fn starter(&self, id: &str) -> Option<InnateTalent> {
        self.grant(*self.starters.get(id)?)
    }

    /// 独立派生，不改招募属性的结果。按稳定顺序无放回取样，池耗尽后再循环。
    pub fn recruit(&self, kind: &str, seed: u64, round: u32, salt: u64, index: usize) -> Option<InnateTalent> {
        let mut pool = self.recruits.get(kind)?.clone();
        if pool.is_empty() { return None; }
        pool.sort_by_cached_key(|id| {
            derive_unit(seed, round, salt, 0, &format!("innate:{kind}:{id:?}")).to_bits()
        });
        self.grant(pool[index % pool.len()])
    }
}

/// 只传检定当刻可核验的条件。线索属于持有人，伤势属于受益人。
pub struct InnateCheck {
    pub attr: CheckAttr,
    pub difficulty: Difficulty,
    pub own: bool,
    pub present: usize,
    pub has_clue: bool,
    pub injured: bool,
    pub find: bool,
    pub mechanism: bool,
    pub danger: bool,
    pub strike: bool,
    pub threat: bool,
}

impl InnateCheck {
    pub fn matches(&self, rule: &CheckRule, rallied: bool) -> bool {
        if !rule.scope.applies(self.own) || (!rule.attrs.is_empty() && !rule.attrs.contains(&self.attr)) {
            return false;
        }
        use Condition::*;
        match rule.when {
            Always => true,
            Clue => self.has_clue,
            NoClue => !self.has_clue,
            Alone => self.present == 1,
            Few => self.present <= 2,
            Pair => self.present == 2,
            Company => self.present >= 2,
            Three => self.present >= 3,
            Hurt => self.injured,
            Healthy => !self.injured,
            Simple => self.difficulty == Difficulty::Simple,
            Normal => self.difficulty == Difficulty::Normal,
            Hard => self.difficulty == Difficulty::Hard,
            Challenge => self.difficulty != Difficulty::Simple,
            Find => self.find,
            Mechanism => self.mechanism,
            Danger => self.danger,
            Strike => self.strike,
            Threat => self.threat,
            Rallied => rallied,
        }
    }
}

impl InnateTalent {
    /// 仅提供权限上限，片语本身不得进入公开的神赐触发历史。
    pub fn whisper_limit(&self) -> u32 {
        self.def.talent_id.whisper_limit(self.rank)
    }

    pub fn stage_at(&self, rank: InnateRank) -> Option<&InnateStage> {
        self.def.path.get(rank as usize).filter(|s| s.rank == rank)
    }

    pub fn stage(&self) -> Option<&InnateStage> {
        self.stage_at(self.rank)
    }

    pub fn next_stage(&self) -> Option<&InnateStage> {
        self.stage_at(self.rank.next()?)
    }

    pub fn can_promote(&self) -> bool {
        self.next_stage().is_some_and(|s| self.marks >= s.cost && self.clears >= s.required_clears)
    }

    pub fn pending(&self) -> bool {
        self.earned != 0 && self.decision.is_none()
    }

    pub fn count(&self, scene: &str, kind: Benefit) -> u32 {
        self.used.get(scene).into_iter().flatten().filter(|u| u.kind == kind).count() as u32
    }

    pub fn check_bonus(&self, scene: &str, check: &InnateCheck) -> i32 {
        let Some(stage) = self.stage() else { return 0 };
        if self.count(scene, Benefit::Check) >= stage.checks { return 0; }
        stage.rules.iter()
            .filter(|rule| check.matches(rule, self.rallied.contains(scene)))
            .map(|rule| rule.bonus)
            .max().unwrap_or(0)
    }
}
