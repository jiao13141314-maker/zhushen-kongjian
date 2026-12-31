//! 神赐与通用天赋的局间决策。结算仅授予印记，主神空间的无参数命令才会让角色作决定。
//! 角色只选择意图。取价、相邻阶位、属性上限与扣款均由下方的执行器检查。

use maingodspace_core::innate::{InnateChoice, InnateDecision, InnateId, InnateRank, InnateTalent};
use maingodspace_core::model::{CharacterCard, CheckAttr, Phase};
use serde_json::{json, Map, Value};

use crate::events::EventBuilder;
use crate::progression::ProgressionOutcome;
use crate::state::EngineState;

const TRAIN_COST: u32 = 2;
const REINFORCE_COST: u32 = 2;
const ATTRIBUTE_CAP: i32 = 5;

fn returned(state: &EngineState) -> bool {
    state.phase == Phase::WorldEnd && state.settlement_paid
        && state.world_ended.as_ref().is_some_and(|e| e.reason == "world_cleared")
}

fn eligible(state: &EngineState, c: &CharacterCard) -> bool {
    state.in_lineup(&c.id) && c.alive && c.status.hp > 0 && c.innate_talent.is_some()
}

// 片语也计作神赐生效。结算只取是否生效，与公开效果共享一枚奖励。
fn activated(state: &EngineState, c: &CharacterCard) -> bool {
    c.innate_talent.as_ref().is_some_and(|t| t.used.values().any(|v| !v.is_empty()))
        || crate::insight::count(state, c).is_some_and(|(used, _)| used > 0)
}

pub(crate) fn award(state: &mut EngineState) -> Map<String, Value> {
    let mut awarded = Map::new();
    if !returned(state) { return awarded; }
    let ids: Vec<_> = state.characters.iter().filter(|c| eligible(state, c))
        .map(|c| (c.id.clone(), activated(state, c))).collect();
    for (id, used) in ids {
        let Some(t) = state.character_mut(&id).and_then(|c| c.innate_talent.as_mut()) else { continue };
        if t.earned != 0 || t.decision.is_some() { continue; }
        t.earned = 3 + u32::from(used);
        t.marks = t.marks.saturating_add(t.earned);
        t.clears = t.clears.saturating_add(1);
        awarded.insert(id, json!({
            "amount": t.earned, "balance": t.marks, "clears": t.clears, "triggered": used
        }));
    }
    awarded
}

#[derive(Clone, Copy, Debug)]
enum Intent {
    Divine,
    Common(usize),
    Train(CheckAttr),
    Reinforce,
    Reserve,
}

struct Plan {
    intent: Intent,
    reason: String,
    score: i32,
}

fn attribute_name(attr: CheckAttr) -> &'static str {
    match attr {
        CheckAttr::Body => "体魄",
        CheckAttr::Observation => "观察",
        CheckAttr::Social => "交际",
        CheckAttr::Will => "意志",
    }
}

/// 同等短板中优先补与个人目标相关的能力，使用稳定顺序，断点重算不会换主意。
fn weakest(card: &CharacterCard) -> CheckAttr {
    use CheckAttr::*;
    let goal = format!("{} {}", card.current_goal, card.motivation);
    let order = if ["情报", "线索", "调查"].iter().any(|k| goal.contains(k)) {
        [Observation, Will, Body, Social]
    } else if ["同伴", "所有人", "队友", "伙伴"].iter().any(|k| goal.contains(k)) {
        [Social, Will, Observation, Body]
    } else if card.risk_preference == "高" || goal.contains("打通") {
        [Body, Will, Observation, Social]
    } else {
        [Will, Body, Observation, Social]
    };
    *order.iter().min_by_key(|a| card.attributes.get(**a)).unwrap()
}

/// 本地效用决策，不访问模型服务。玩家无法注入选择、价格、目标阶位或属性。
fn choose(state: &EngineState, card: &CharacterCard, t: &InnateTalent) -> Plan {
    let outgoing = card.risk_preference == "高";
    let cautious = card.risk_preference == "低" || card.personality.contains("谨慎");
    let supports = ["同伴", "所有人", "队友", "伙伴"].iter().any(|k|
        card.current_goal.contains(k) || card.motivation.contains(k));
    let hurt = card.status.max_hp - card.status.hp;
    let serious = card.status.hp <= card.status.max_hp / 2;
    let helped = t.used.values().flatten().any(|u| u.target_id != card.id);
    let active = activated(state, card);
    let weak = weakest(card);
    let value = card.attributes.get(weak);
    let skill = attribute_name(weak);
    let turned = t.used.values().flatten().any(|u| u.turned_failure());
    let mut plan = match t.clears {
        1 if cautious && hurt == 0 && !active => Plan {
            intent: Intent::Reserve,
            reason: "这趟平安回来，下一趟会遇到什么还不知道。我想留点余地。".into(),
            score: 88,
        },
        _ => Plan {
            intent: Intent::Reserve,
            reason: "眼下没有急着补的短板，留些印记应付下一趟。".into(),
            score: 10,
        },
    };
    let mut consider = |intent, score, reason| {
        if score > plan.score { plan = Plan { intent, score, reason }; }
    };
    if let Some(next) = t.next_stage() {
        if t.can_promote() {
            let score = 56 + 19 * i32::from(active) + 15 * i32::from(outgoing)
                + 11 * i32::from(turned || helped) + 7 * t.rank as i32
                + 12 * i32::from(t.clears > 1);
            let reason = if next.ally_armor > 0 && outgoing {
                "光是我自己能扛还不够。我要护住身后的人，才能放开手脚往前冲。"
            } else if next.heals > 0 && supports {
                "我得学会在现场处理伤口，不能让同伴带着伤硬撑。"
            } else if turned {
                "上次只差一点就失手，是神赐扳回了局面。我想再进一步。"
            } else if helped {
                "上次靠这份神赐帮到了同伴。下次我要护住更多人。"
            } else if next.checks > t.stage().map_or(0, |s| s.checks) {
                "一个地方常有不止一道难关。我想把这份本事再多用一次。"
            } else if outgoing {
                "路得自己打通。先把神赐练强，下一场由我开路。"
            } else if next.rank == InnateRank::C && t.def.talent_id == InnateId::ItTrace {
                "消息拿到手还得用得上。以后有了线索，交涉也能多一分把握。"
            } else if active {
                "这次亲手验证过了，神赐确实管用。我愿意为它花印记。"
            } else {
                "已经熟悉了这份神赐，我想试试更高一阶的本事。"
            };
            consider(Intent::Divine, score, reason.into());
        } else if t.marks < next.cost {
            consider(Intent::Reserve, 79, format!("「{}」还差 {} 枚印记，先攒下来。", next.name, next.cost - t.marks));
        }
    }
    if let Some(catalog) = &state.progression.common {
        for (slot, id) in card.personal_talents.iter().enumerate() {
            let Some(current) = catalog.learned(card, id) else { continue };
            let Some(next) = current.rank.next().and_then(|r| catalog.get(id)?.stage(r)) else { continue };
            if next.required_clears > t.clears { continue; }
            let protective = next.max_hp_bonus > current.max_hp_bonus || next.armor_bonus > current.armor_bonus;
            let attack = next.damage_bonus > current.damage_bonus;
            let fits = (outgoing && attack) || (cautious && (protective || next.check_bonus > 0))
                || (supports && (next.ally_armor > 0 || next.ally_attack > 0 || id == "PT_FIELD_MEDIC"));
            let score = 61 + 22 * i32::from(fits) + 18 * i32::from(protective && hurt > 0)
                + 8 * current.rank as i32 + 9 * i32::from(!active);
            if next.cost > t.marks {
                consider(Intent::Reserve, score - 6,
                    format!("我想练成「{}」，还差 {} 枚印记，这次先攒着。", next.name, next.cost - t.marks));
                continue;
            }
            let goal = if protective && hurt > 0 {
                "刚才吃了亏，下次得多留一分保命的本钱"
            } else if outgoing && attack {
                "我总冲在最前面，得把第一击打得更重"
            } else if supports && (next.ally_armor > current.ally_armor || next.ally_attack > current.ally_attack) {
                "我想让身边的同伴也能受益"
            } else if supports && protective {
                "急救时腾不出手防身，我得先护好自己"
            } else if cautious && protective {
                "进屋找线索容易，带着线索活着回来更要紧"
            } else if next.check_bonus > current.check_bonus {
                "临场判断不能总靠运气"
            } else if attack {
                "早点结束战斗，大家就能少挨几下"
            } else if next.max_hp_bonus > current.max_hp_bonus {
                "多留几分体力，才有余力应付意外"
            } else {
                "这项本事随时都能用得上"
            };
            consider(Intent::Common(slot), score, format!("{goal}。这次我选「{}」。", next.name));
        }
    }
    if t.marks >= TRAIN_COST && value < ATTRIBUTE_CAP {
        let score = 28 + 20 * i32::from(value <= 2) + 20 * i32::from(!active)
            + 12 * i32::from(supports && !helped) + 25 * i32::from(value <= 1);
        let reason = if supports {
            format!("我的{skill}只有 {value}，先把这块补上，别让同伴再为我分心。")
        } else {
            format!("{skill}只有 {value}，这是我最薄弱的一环。先把基本功练起来。")
        };
        consider(Intent::Train(weak), score, reason);
    }
    if t.marks >= REINFORCE_COST && card.status.max_hp < i32::MAX && (hurt > 0 || t.rank == InnateRank::S) {
        let score = if serious { 150 } else if hurt > 0 {
            35 + 15 * hurt.min(3) + 30 * i32::from(cautious) - 15 * i32::from(outgoing)
        } else { 25 };
        let reason = if hurt > 0 {
            format!("回来时只剩 {}/{} 点生命。我想多扛一下，活着才有下次。", card.status.hp, card.status.max_hp)
        } else {
            "神赐已到顶，再多一分体力，挡在前面时就有底气。".into()
        };
        consider(Intent::Reinforce, score, reason);
    }
    plan
}

fn execute(state: &EngineState, card: &mut CharacterCard, plan: Plan) -> Result<InnateDecision, &'static str> {
    let t = card.innate_talent.as_mut().ok_or("角色没有神赐记录")?;
    if !card.alive || card.status.hp <= 0 || !t.pending() {
        return Err("本局没有待处理的个人印记");
    }
    let before = t.marks;
    let (mut rank_before, mut rank_after) = (t.rank, t.rank);
    let mut talent_id = None;
    let (choice, spent, effect) = match plan.intent {
        Intent::Divine => {
            let current = t.stage().ok_or("无效的神赐阶位")?;
            let next = t.next_stage().ok_or("神赐已达 S 级")?;
            if !t.can_promote() || next.cost == 0 { return Err("神赐晋升条件不足"); }
            let effect = format!("神赐 {:?}·{} → {:?}·{}", current.rank, current.name, next.rank, next.name);
            let cost = next.cost;
            rank_after = next.rank;
            t.rank = rank_after;
            talent_id = json!(t.def.talent_id).as_str().map(str::to_owned);
            (InnateChoice::Promote, cost, effect)
        }
        Intent::Common(slot) => {
            let id = card.personal_talents.get(slot).ok_or("未学习该通用天赋")?;
            let def = state.progression.common.as_ref().and_then(|catalog| catalog.get(id))
                .ok_or("通用天赋不在配置表中")?;
            rank_before = card.personal_talent_ranks.get(id).copied().unwrap_or_default();
            let current = def.stage(rank_before).ok_or("无效的通用天赋阶位")?;
            rank_after = rank_before.next().ok_or("通用天赋已达 S 级")?;
            let next = def.stage(rank_after).ok_or("缺少相邻上位天赋")?;
            if next.cost == 0 || before < next.cost || t.clears < next.required_clears {
                return Err("通用天赋晋升条件不足");
            }
            // D 阶已在购买时加过，角色卡只收相邻阶的生命差额。读档、换本不重新发放。
            let delta = next.max_hp_bonus - current.max_hp_bonus;
            let max_hp = card.status.max_hp.checked_add(delta).ok_or("生命上限已满")?;
            card.status.max_hp = max_hp;
            card.status.hp = card.status.hp.saturating_add(delta).min(max_hp);
            card.personal_talent_ranks.insert(id.clone(), rank_after);
            talent_id = Some(id.clone());
            let effect = format!("通用天赋 {:?}·{} → {:?}·{}", rank_before, current.name, rank_after, next.name);
            (InnateChoice::Promote, next.cost, effect)
        }
        Intent::Train(attr) => {
            let value = match attr {
                CheckAttr::Body => &mut card.attributes.body,
                CheckAttr::Observation => &mut card.attributes.observation,
                CheckAttr::Social => &mut card.attributes.social,
                CheckAttr::Will => &mut card.attributes.will,
            };
            if before < TRAIN_COST || *value >= ATTRIBUTE_CAP { return Err("训练条件不足"); }
            let effect = format!("{} {} → {}", attribute_name(attr), *value, *value + 1);
            *value += 1;
            (InnateChoice::Train, TRAIN_COST, effect)
        }
        Intent::Reinforce => {
            if before < REINFORCE_COST { return Err("强化所需印记不足"); }
            let hp = card.status.max_hp;
            card.status.max_hp = hp.checked_add(1).ok_or("生命上限已满")?;
            (InnateChoice::Reinforce, REINFORCE_COST, format!("生命上限 {hp} → {}", hp + 1))
        }
        Intent::Reserve => (InnateChoice::Reserve, 0, "保留全部个人印记".into()),
    };
    t.marks = before.checked_sub(spent).ok_or("印记不足")?;
    let decision = InnateDecision {
        choice, talent_id, reason: plan.reason, effect, spent, before, after: t.marks,
        rank_before, rank_after,
    };
    t.decision = Some(decision.clone());
    Ok(decision)
}

/// 整批先校验再写入。同一次局间已做决定的人不能再次扣费。
pub(crate) fn resolve(
    state: &mut EngineState, events: &mut EventBuilder, corr: &str,
) -> Result<ProgressionOutcome, &'static str> {
    if !returned(state) { return Err("只有存活通关并返回主神空间后，轮回者才能安排印记"); }
    let mut resolved = vec![];
    for (i, card) in state.characters.iter().enumerate() {
        if !eligible(state, card) { continue; }
        let mut next = card.clone();
        let Some(t) = next.innate_talent.as_mut().filter(|t| t.pending()) else { continue };
        // 读档续跑沿用当时的规则。回到空间才校准正式路径，不能用旧快照改价或跳阶。
        let def = state.progression.innate.as_ref()
            .and_then(|catalog| catalog.talents.iter().find(|def| def.talent_id == t.def.talent_id))
            .ok_or("神赐不在配置表中")?;
        t.def = def.clone();
        let plan = choose(state, card, t);
        let decision = execute(state, &mut next, plan)?;
        resolved.push((i, next, decision));
    }
    if resolved.is_empty() { return Err("本次返回没有待处理的个人印记"); }
    let mut decisions = Map::new();
    let mut event_id = None;
    for (i, next, decision) in resolved {
        let action = match decision.choice {
            InnateChoice::Promote => "选择晋升",
            InnateChoice::Train => "完成训练",
            InnateChoice::Reinforce => "强化体质",
            InnateChoice::Reserve => "决定储蓄",
        };
        let text = format!("{}{}（{}）。「{}」花费 {} 枚印记，余 {} 枚。",
            next.name, action, decision.effect, decision.reason, decision.spent, decision.after);
        let event = events.push("InnateDecision", Some(&next.id), None,
            json!({"text": text, "decision": decision, "world_id": state.world.world_id}),
            "public", "program", state.round, corr, state.save_seq);
        event_id = Some(event.event_id);
        decisions.insert(next.id.clone(), json!(decision));
        state.characters[i] = next;
    }
    Ok(ProgressionOutcome {
        accepted: true, event_id,
        message: format!("{} 位轮回者已安排个人印记，可在「天赋成长」查看决定。", decisions.len()),
        details: json!({"decisions": decisions}),
    })
}

pub(crate) fn has_pending(state: &EngineState) -> bool {
    returned(state) && state.characters.iter().any(|c|
        eligible(state, c) && c.innate_talent.as_ref().is_some_and(InnateTalent::pending))
}
