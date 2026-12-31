//! 赛外变化只看环境与动作。没有按分差、胜率或角色身份挑选受益人的规则。
use super::{draw, Fighter, Play};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Serialize, Deserialize)]
enum Kind { Ferry, Cable, Meteor, Supply }

impl Kind {
    fn title(self) -> &'static str {
        match self {
            Self::Ferry => "夜渡人鸣笛",
            Self::Cable => "风桥断缆",
            Self::Meteor => "陨星过境",
            Self::Supply => "补给舱偏航",
        }
    }

    fn warning(self) -> &'static str {
        match self {
            Self::Ferry => "下一拍同队有人护送、有人取灯，船夫才肯接人走水路。",
            Self::Cable => "下一拍两队同时取灯，断缆会扫中一名无人护送的取灯者。",
            Self::Meteor => "下一拍突袭与拾星同时出现，陨星会砸中一座正在出击的悬台。",
            Self::Supply => "下一拍有人突袭，固守者才有机会接住看台抛下的补给。",
        }
    }

    fn works(self, i: usize, fighters: &[Fighter], plans: &[Play]) -> bool {
        let together = |j: usize| fighters[j].team == fighters[i].team;
        let escorted = || plans.iter().enumerate().any(|(j, p)| together(j) && *p == Play::Guard);
        match self {
            Self::Ferry => plans[i] == Play::Take && escorted(),
            Self::Cable => plans[i] == Play::Take && !escorted()
                && plans.iter().enumerate().any(|(j, p)| !together(j) && *p == Play::Take),
            Self::Meteor => matches!(plans[i], Play::Strike(_)) && plans.contains(&Play::Take),
            Self::Supply => plans[i] == Play::Guard && plans.iter().any(|p| matches!(p, Play::Strike(_))),
        }
    }
}

#[derive(Serialize, Deserialize)]
pub(super) struct Notice {
    pub(super) status: String,
    pub(super) title: String,
    pub(super) detail: String,
    round: u32,
}

#[derive(Default, Serialize, Deserialize)]
pub(super) struct Incidents {
    // 写入比赛存档，重进后仍是原来的时机、条件和席位抽选。
    seen: bool,
    pending: Option<Kind>,
    pub(super) notice: Option<Notice>,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Effect {
    pub(super) bonus: i32,
    pub(super) impact: i32,
    pub(super) escorted: bool,
}

impl Incidents {
    /// 比赛先完成一拍，仍未决胜才可能出现信号。每局最多一次。
    pub(super) fn warn(&mut self, seed: u64, round: u32, teams: bool, plans: &[Play]) {
        if self.seen || round >= 6 || draw(seed, 0, round, 4481) % 100 >= 10 { return; }
        let hits = plans.iter().any(|p| matches!(p, Play::Strike(_)));
        let collecting = plans.iter().filter(|&&p| p == Play::Take).count();
        let guarding = plans.contains(&Play::Guard);
        // 拦路争夺惊动船夫、多人上桥拉伤缆索。没有前一拍的伏笔就不会刷出预警。
        let kind = if teams {
            if hits && (collecting < 2 || draw(seed, 1, round, 17) % 2 == 0) { Kind::Ferry }
            else if collecting >= 2 { Kind::Cable }
            else { return; }
        } else if hits {
            Kind::Meteor
        } else if guarding || collecting >= 2 {
            Kind::Supply
        } else { return; };
        self.seen = true;
        self.pending = Some(kind);
        self.notice = Some(Notice {
            status: "omen".into(), title: kind.title().into(), detail: kind.warning().into(), round,
        });
    }

    /// 所有人决策冻结以后再检验条件。神力只能改变环境强度，不能指定命中谁。
    pub(super) fn resolve(
        &mut self, seed: u64, round: u32, weather: &str, fighters: &[Fighter], plans: &[Play],
    ) -> Vec<Effect> {
        let mut effects = vec![Effect::default(); fighters.len()];
        self.notice = None;
        let Some(kind) = self.pending.take() else { return effects; };
        let mut result = Notice {
            status: "passed".into(), title: kind.title().into(),
            detail: "众人的行动没凑齐条件，异象散去。".into(), round,
        };
        let target = (0..plans.len())
            .filter(|&i| kind.works(i, fighters, plans))
            .max_by_key(|&i| draw(seed, i, round, 9121));
        if matches!(weather, "风止" | "停歇") {
            result.detail = "场外风波被平息，无人受影响。".into();
        } else if let Some(i) = target {
            let name = &fighters[i].name;
            let extra = i32::from(matches!(weather, "强风" | "密集"));
            let e = &mut effects[i];
            result.status = "struck".into();
            result.detail = match kind {
                Kind::Ferry => {
                    e.escorted = true;
                    e.bonus = 2 + extra;
                    format!("同伴护送，船夫带{name}避开截击，额外送回 {} 灯。", e.bonus)
                }
                Kind::Cable => {
                    e.impact = 5 + 2 * extra;
                    format!("两队争桥，断缆击中落单的{name}，取灯中断，护甲 −{}。", e.impact)
                }
                Kind::Meteor => {
                    e.impact = 6 + 2 * extra;
                    format!("突袭撞上拾星潮，{name}的悬台被击中，护甲 −{}。", e.impact)
                }
                Kind::Supply => {
                    e.bonus = 3 + extra;
                    format!("场中有人突袭，{name}边固守边接住补给，额外得到 {} 枚碎片。", e.bonus)
                }
            };
        }
        self.notice = Some(result);
        effects
    }
}
