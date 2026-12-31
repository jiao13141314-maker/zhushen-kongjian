//! 单个剧本的出战限制与主神空间的常驻名额分开。旧存档续跑沿用原出战名单。
use crate::state::EngineState;
use maingodspace_core::model::CharacterCard;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::OnceLock};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct PartySize {
    pub min: usize,
    pub max: usize,
    pub recommended: usize,
}

pub fn party_size(world_id: &str) -> PartySize {
    static SIZES: OnceLock<BTreeMap<String, PartySize>> = OnceLock::new();
    let sizes = SIZES.get_or_init(|| {
        let mut values: BTreeMap<String, PartySize> =
            serde_json::from_str(include_str!("../../../data/party_sizes.json")).expect("出战人数配置");
        let cases: BTreeMap<String, PartySize> =
            serde_json::from_str(include_str!("../../../data/season07/party_sizes.json")).expect("新案出战人数");
        let oath: BTreeMap<String, PartySize> =
            serde_json::from_str(include_str!("../../../data/season10/party_sizes.json")).expect("誓约出战人数");
        let cliff: BTreeMap<String, PartySize> =
            serde_json::from_str(include_str!("../../../data/season11/party_sizes.json")).expect("长夜出战人数");
        for (id, size) in cases.into_iter().chain(oath).chain(cliff) {
            assert!(values.insert(id.clone(), size).is_none(), "剧本人数重复配置 {id}");
        }
        assert!(values.values().all(|s| s.min >= 1 && s.min <= s.recommended && s.recommended <= s.max));
        values
    });
    sizes.get(world_id).copied().unwrap_or(PartySize { min: 1, max: 99, recommended: 3 })
}

pub fn available(c: &CharacterCard) -> bool {
    c.alive && c.status.hp > 0
}

impl EngineState {
    pub fn roster_capacity(&self) -> usize {
        // The roster can be generated at any size from the startup screen.
        // Space-level upgrades must never hide or cap player-created members.
        let configured = self.progression.space_levels.iter()
            .find(|l| l.level == self.growth.space_level)
            .map(|l| l.character_slots as usize).unwrap_or(0);
        configured.max(self.characters.len())
    }

    pub fn living_count(&self) -> usize {
        self.characters.iter().filter(|c| available(c)).count()
    }

    /// 阵亡后可免费恢复至初始规模。未出战的活人也占名额，不能靠少派人刷候选。
    pub fn replacement_slots(&self) -> usize {
        if self.world_ended.is_none() || !self.characters.iter().any(|c| !c.alive) {
            return 0;
        }
        self.roster_capacity().saturating_sub(self.living_count())
    }

    pub fn party_for(&self, world_id: &str, requested: Option<&[String]>) -> Result<Vec<String>, String> {
        let bounds = party_size(world_id);
        // User-defined parties may be any size; the scenario's max is a
        // recommendation in this edition, not a hard cap.
        let cap = self.roster_capacity();
        let mut ids = Vec::new();
        if let Some(list) = requested {
            for id in list {
                let c = self.character(id).ok_or_else(|| format!("出战名单包含不存在的轮回者：{id}"))?;
                if !available(c) { return Err(format!("{} 已阵亡，请换上存活队员", c.name)); }
                if !ids.contains(id) { ids.push(id.clone()); }
            }
        } else {
            // 优先继承本局幸存者，再从待命队员中按名册次序补位。
            let target = cap;
            for c in self.characters.iter().filter(|c| available(c) && self.in_lineup(&c.id))
                .chain(self.characters.iter().filter(|c| available(c) && !self.in_lineup(&c.id)))
                .take(target) {
                ids.push(c.id.clone());
            }
        }
        if ids.len() < bounds.min {
            if self.living_count() < bounds.min {
                return Err(format!("《{world_id}》至少需要 {} 人，存活 {} 人，请先补充队员", bounds.min, self.living_count()));
            }
            return Err(format!("《{world_id}》至少要有 {} 名存活队员出战", bounds.min));
        }
        if ids.len() > cap {
            return Err(format!("《{world_id}》当前最多可派 {cap} 人，已选 {} 人", ids.len()));
        }
        Ok(ids)
    }
}
