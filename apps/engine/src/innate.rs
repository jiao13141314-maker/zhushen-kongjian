//! 个人天赋与神赐只在合法行动结算时生效。重掷继承加成，最终结果才写入角色卡。

use maingodspace_core::check::{total_modifier, CheckContext, ResolvedCheck};
use maingodspace_core::damage::apply_heal;
use maingodspace_core::innate::{Benefit, Condition, InnateCheck, InnateId, InnateStage, InnateUse};
use maingodspace_core::model::{ActionDef, CharacterCard};
use serde_json::{json, Value};

use crate::events::EventBuilder;
use crate::state::EngineState;

#[cfg(test)]
#[path = "innate_tests.rs"]
mod tests;

fn present(state: &EngineState, card: &CharacterCard, scene: &str) -> bool {
    card.alive && card.status.hp > 0 && state.in_lineup(&card.id)
        && state.scene_by_character.get(&card.id).is_some_and(|id| id == scene)
}

pub(crate) struct CheckBoost {
    holder: String,
    inborn: i32,
    pub amount: i32,
}

/// 常驻的个人天赋先计入。神赐只取封顶后最有效的一项，平手优先本人，再按持有人 ID。
pub(crate) fn check_boost(
    state: &EngineState,
    action: &ActionDef,
    ctx: &CheckContext<'_>,
) -> Option<CheckBoost> {
    let actor = state.character(ctx.character_id)?;
    let scene = state.scene_by_character.get(&actor.id)?;
    if !present(state, actor, scene) {
        return None;
    }
    let modifier = |other: &[i32]| total_modifier(
        ctx.attr_value, ctx.skill_level, ctx.equipment, ctx.action_id, other, &state.constants.checks,
    );
    let base = modifier(ctx.other_modifiers);
    let count = state.characters.iter().filter(|c| present(state, c, scene)).count();
    let effect = |prefix: &str| action.success_effects.iter().chain(&action.failure_effects)
        .any(|e| e.starts_with(prefix));
    let strike = effect("strike:");
    let threat = state.combat_catalog.enemies.iter().any(|e|
        e.world_id == state.world.world_id && &e.scene_id == scene
            && crate::combat::enemy_current_hp(state, &e.enemy_id) > 0);
    let context = |holder: &CharacterCard| InnateCheck {
        attr: action.effective_check_attr(),
        difficulty: action.difficulty,
        own: actor.id == holder.id,
        present: count,
        find: effect("gain_clue:") || effect("item_granted:"),
        mechanism: effect("fact:") || effect("unlock_exit:"),
        danger: strike || effect("damage:"),
        strike,
        threat,
        has_clue: state.clues.get(&holder.id).is_some_and(|clues| !clues.is_empty()),
        injured: actor.status.hp < actor.status.max_hp,
    };
    let mut modifiers = ctx.other_modifiers.to_vec();
    if let Some(personal) = &actor.inborn_talent {
        let check = context(actor);
        if std::iter::once(&personal.rule).chain(&personal.alternatives).any(|rule| check.matches(rule, false)) {
            modifiers.push(personal.rule.bonus);
        }
    }
    let with_personal = modifier(&modifiers);
    let inborn = with_personal - base;
    let mut boosts = Vec::new();
    for holder in state.characters.iter().filter(|c| present(state, c, scene)) {
        let Some(talent) = &holder.innate_talent else { continue };
        let bonus = talent.check_bonus(scene, &context(holder));
        if bonus <= 0 { continue; }
        modifiers.push(bonus);
        let amount = modifier(&modifiers) - base;
        modifiers.pop();
        if amount > inborn {
            boosts.push(CheckBoost { holder: holder.id.clone(), amount, inborn });
        }
    }
    boosts.into_iter().min_by(|a, b| {
        (-a.amount, a.holder != actor.id, &a.holder).cmp(&(-b.amount, b.holder != actor.id, &b.holder))
    }).or_else(|| (inborn > 0).then(|| CheckBoost { holder: actor.id.clone(), amount: inborn, inborn }))
}

pub(crate) fn finish_check(
    state: &mut EngineState,
    events: &mut EventBuilder,
    ctx: &CheckContext<'_>,
    resolved: &ResolvedCheck,
    boost: Option<CheckBoost>,
    corr: &str,
) {
    let Some(scene) = state.scene_by_character.get(ctx.character_id).cloned() else { return };
    if let Some(boost) = boost {
        let total = resolved.outcome.total;
        let target = resolved.outcome.target;
        if boost.inborn > 0 {
            if let Some(actor) = state.character(ctx.character_id) {
                if let Some(t) = &actor.inborn_talent {
                    let before = total - boost.amount;
                    let after = before + boost.inborn;
                    let action = state.scene(&actor.id).legal_actions.iter()
                        .find(|a| a.action_id == ctx.action_id).map_or(ctx.action_id, |a| a.name.as_str());
                    events.push("TalentTriggered", Some(&actor.id), Some(&actor.id), json!({
                        "kind": "inborn", "effect": "check", "talent_id": t.talent_id, "name": t.name,
                        "action_id": ctx.action_id, "action": action, "scene_id": scene, "amount": boost.inborn,
                        "total_before": before, "total_after": after, "difficulty_target": target,
                        "turned_failure": before < target && after >= target,
                        "text": format!("{}的个人天赋「{}」生效，「{}」检定 +{}（{} → {}）。",
                            actor.name, t.name, action, boost.inborn, before, after)
                    }), "public", "program", state.round, corr, state.save_seq);
                }
            }
        }
        let amount = boost.amount - boost.inborn;
        if amount > 0 {
            record(state, events, &boost.holder, &scene, InnateUse {
                round: state.round, action_id: ctx.action_id.into(), target_id: ctx.character_id.into(),
                amount, before: total - amount, difficulty_target: Some(target), ..Default::default()
            }, corr);
        }
    }
    if !resolved.outcome.success {
        // 只记下亲历的失败，不看日志、其他场景或随后被重掷推翻的第一次结果。
        let witnesses: Vec<_> = state.characters.iter()
            .filter(|c| present(state, c, &scene) && c.innate_talent.as_ref().is_some_and(|t|
                t.stage().is_some_and(|s| t.count(&scene, Benefit::Check) < s.checks
                    && s.rules.iter().any(|r| r.when == Condition::Rallied))))
            .map(|c| c.id.clone()).collect();
        for id in witnesses {
            if let Some(talent) = state.character_mut(&id).and_then(|c| c.innate_talent.as_mut()) {
                talent.rallied.insert(scene.clone());
            }
        }
    }
}

/// 一次受击只选一个有效的护盾和一个有效的急救，按扣除溢出后的实际收益排序。
fn protection(
    state: &EngineState, actor: &str, scene: &str, kind: Benefit, limit: i32,
) -> Option<(String, i32)> {
    state.characters.iter().filter(|c| present(state, c, scene)).filter_map(|c| {
        let t = c.innate_talent.as_ref()?;
        let s = t.stage()?;
        let (scope, charges, value) = match kind {
            Benefit::Heal => (s.heal_scope, s.heals, s.heal),
            Benefit::Guard => (s.guard_scope, s.guards, s.guard),
            _ => return None,
        };
        if !scope.applies(c.id == actor) || t.count(scene, kind) >= charges { return None; }
        let amount = value.min(limit);
        (amount > 0).then_some((c.id.clone(), amount))
    }).min_by(|a, b| (-a.1, a.0 != actor, &a.0).cmp(&(-b.1, b.0 != actor, &b.0)))
}

pub(crate) fn guard_damage(
    state: &mut EngineState, events: &mut EventBuilder, actor: &str, damage: i32, corr: &str,
) -> i32 {
    let Some(scene) = state.scene_by_character.get(actor).cloned() else { return damage };
    if damage <= 0 || !state.character(actor).is_some_and(|c| present(state, c, &scene)) {
        return damage;
    }
    let Some((holder, amount)) = protection(state, actor, &scene, Benefit::Guard, damage)
        else { return damage };
    record(state, events, &holder, &scene, InnateUse {
        kind: Benefit::Guard, round: state.round, action_id: "damage".into(),
        target_id: actor.into(), amount, before: damage, ..Default::default()
    }, corr);
    damage - amount
}

/// 剧情伤害和固定反击共用同一份治疗次数。只救活着的队友。
pub(crate) fn after_damage(
    state: &mut EngineState, events: &mut EventBuilder, actor: &str, source: &str, corr: &str,
) {
    let Some(scene) = state.scene_by_character.get(actor).cloned() else { return };
    let Some(target) = state.character(actor).filter(|c| present(state, c, &scene)) else { return };
    let (hp, max_hp) = (target.status.hp, target.status.max_hp);
    let Some((holder, amount)) = protection(state, actor, &scene, Benefit::Heal, max_hp - hp)
        else { return };
    if let Some(c) = state.character_mut(actor) {
        c.status.hp = apply_heal(hp, max_hp, amount);
    }
    record(state, events, &holder, &scene, InnateUse {
        kind: Benefit::Heal, round: state.round, action_id: source.into(),
        target_id: actor.into(), amount, before: hp, ..Default::default()
    }, corr);
}

/// 攻防分别采用个人常驻效果和同场最强的一项队友支援，同类光环不叠加。
fn combat_sources<'a>(
    state: &'a EngineState, card: &'a CharacterCard, kind: Benefit,
) -> Vec<(&'a str, i32)> {
    let Some(scene) = state.scene_by_character.get(&card.id) else { return vec![] };
    if !present(state, card, scene) { return vec![]; }
    let mut sources = Vec::with_capacity(2);
    if let Some(s) = card.innate_talent.as_ref().and_then(|t| t.stage()) {
        let bonus = if kind == Benefit::Attack { s.attack } else { s.armor };
        if bonus > 0 { sources.push((card.id.as_str(), bonus)); }
    }
    if state.world.world_id == crate::arena::FREE { return sources; }
    if let Some(ally) = state.characters.iter().filter(|c| c.id != card.id && present(state, c, scene))
        .filter_map(|c| {
            let s = c.innate_talent.as_ref()?.stage()?;
            let bonus = if kind == Benefit::Attack { s.ally_attack } else { s.ally_armor };
            (bonus > 0).then_some((c.id.as_str(), bonus))
        }).min_by_key(|(id, bonus)| (-bonus, *id))
    {
        sources.push(ally);
    }
    sources
}

pub(crate) fn combat_modifiers(state: &EngineState, card: &CharacterCard) -> (i32, i32) {
    let sum = |kind| combat_sources(state, card, kind).iter().map(|(_, n)| n).sum::<i32>();
    (sum(Benefit::Attack), sum(Benefit::Armor))
}

/// 战斗加成每次生效，各场景只记第一次真正改变伤害的贡献。溢出伤害、保底伤害均不记功。
pub(crate) fn record_combat(
    state: &mut EngineState, events: &mut EventBuilder, card: &CharacterCard, kind: Benefit,
    raw_damage: i32, hp: i32, corr: &str,
) {
    let Some(scene) = state.scene_by_character.get(&card.id).cloned() else { return };
    let sources = combat_sources(state, card, kind);
    if sources.is_empty() { return; }
    let sign = if kind == Benefit::Attack { 1 } else { -1 };
    let min = state.combat_catalog.min_damage;
    let damage = |raw: i32| raw.max(min).min(hp);
    let mut raw = raw_damage - sign * sources.iter().map(|s| s.1).sum::<i32>();
    let mut records = Vec::new();
    for (holder, bonus) in sources {
        let before = damage(raw);
        raw += sign * bonus;
        let amount = (damage(raw) - before).abs();
        if amount == 0 || state.character(holder).and_then(|c| c.innate_talent.as_ref())
            .is_some_and(|t| t.count(&scene, kind) > 0) { continue; }
        let action = if kind == Benefit::Attack { "strike" } else { "enemy_retaliation" };
        records.push((holder.to_string(), InnateUse {
            kind, round: state.round, action_id: action.into(), target_id: card.id.clone(),
            amount, before, ..Default::default()
        }));
    }
    for (holder, usage) in records {
        record(state, events, &holder, &scene, usage, corr);
    }
}

fn record(
    state: &mut EngineState,
    events: &mut EventBuilder,
    holder: &str,
    scene: &str,
    mut usage: InnateUse,
    corr: &str,
) {
    let who = state.character(holder).map_or(holder, |c| c.name.as_str());
    let whom = state.character(&usage.target_id).map_or(usage.target_id.as_str(), |c| c.name.as_str());
    let recipient = if holder == usage.target_id { "自己" } else { whom };
    let name = state.character(holder).and_then(|c| c.innate_talent.as_ref())
        .and_then(|t| t.stage()).map_or("", |s| s.name.as_str());
    let (amount, before) = (usage.amount, usage.before);
    let after = usage.after();
    let mut payload = if let Some(target) = usage.difficulty_target {
        let action = state.scene(&usage.target_id).legal_actions.iter()
            .find(|a| a.action_id == usage.action_id).map_or(usage.action_id.as_str(), |a| a.name.as_str());
        let result = if usage.turned_failure() { "，转为成功" } else { "" };
        let lead = if holder == usage.target_id {
            format!("{who}发动「{name}」")
        } else {
            format!("{who}用「{name}」支援{whom}")
        };
        json!({
            "effect": "check", "total_before": before, "total_after": after,
            "difficulty_target": target,
            "text": format!("{lead}，「{action}」检定 +{amount}（{before} → {after}）{result}。")
        })
    } else if usage.kind == Benefit::Heal {
        json!({
            "hp_before": before, "hp_after": after,
            "text": format!("{who}发动「{name}」，为{recipient}恢复 {amount} 点生命。")
        })
    } else {
        let effect = match usage.kind {
            Benefit::Guard => format!("替{recipient}挡下 {amount} 点环境伤害"),
            Benefit::Attack => format!("让{recipient}多造成 {amount} 点伤害"),
            _ => format!("让{recipient}少受 {amount} 点反击伤害"),
        };
        json!({
            "damage_before": before, "damage_after": after,
            "text": format!("{who}发动「{name}」，{effect}（{before} → {after}）。")
        })
    };
    let Some(talent) = state.character_mut(holder).and_then(|c| c.innate_talent.as_mut()) else { return };
    payload["kind"] = json!("innate");
    payload["talent_id"] = json!(talent.def.talent_id);
    usage.rank = talent.rank;
    payload["effect"] = json!(usage.kind);
    payload["rank"] = json!(talent.rank);
    payload["name"] = json!(talent.stage().map(|s| &s.name));
    payload["scene_id"] = json!(scene);
    payload["action_id"] = json!(usage.action_id);
    payload["amount"] = json!(usage.amount);
    payload["turned_failure"] = json!(usage.turned_failure());
    let target = usage.target_id.clone();
    talent.used.entry(scene.into()).or_default().push(usage);
    if talent.stage().is_some_and(|s| talent.count(scene, Benefit::Check) >= s.checks) {
        talent.rallied.remove(scene);
    }
    events.push("TalentTriggered", Some(holder), Some(&target), payload,
        "public", "program", state.round, corr, state.save_seq);
}

fn stage_view(s: &InnateStage) -> Value {
    json!({
        "rank": s.rank, "name": s.name, "description": s.description,
        "checks": s.checks, "heals": s.heals, "guards": s.guards,
        "whispers": s.whispers,
        "cost": s.cost, "required_clears": s.required_clears,
    })
}

pub fn inborn_preview(card: &CharacterCard) -> Option<Value> {
    let t = card.inborn_talent.as_ref()?;
    Some(json!({
        "talent_id": t.talent_id, "name": t.name, "description": t.description, "motto": t.motto,
    }))
}

/// 个人天赋不限次数。直接读取本局已经公开的命中记录，不把完整事件复制到存档。
pub(crate) fn inborn_project(card: &CharacterCard, events: &EventBuilder) -> Option<Value> {
    let mut view = inborn_preview(card)?;
    let records = events.current_cycle().iter().rev().filter(|e| {
        e.event_type == "TalentTriggered" && e.visibility == "public"
            && e.actor_id.as_deref() == Some(card.id.as_str()) && e.payload["kind"] == "inborn"
    }).map(|e| json!({
        "round": e.round_id, "action": e.payload.get("action").unwrap_or(&e.payload["action_id"]),
        "before": e.payload["total_before"], "after": e.payload["total_after"],
        "difficulty_target": e.payload["difficulty_target"], "turned_failure": e.payload["turned_failure"],
    })).collect();
    view["history"] = Value::Array(records);
    Some(view)
}

/// 名册、招募预览和局间面板共用相同的阶位和门槛。
pub fn preview(card: &CharacterCard) -> Option<Value> {
    let t = card.innate_talent.as_ref()?;
    let stage = t.stage()?;
    let blocker = match t.next_stage() {
        None => "已达 S 级".into(),
        Some(s) => {
            let mut missing = vec![];
            if s.required_clears > t.clears { missing.push(format!("还需存活通关 {} 次", s.required_clears - t.clears)); }
            if s.cost > t.marks { missing.push(format!("还差 {} 枚印记", s.cost - t.marks)); }
            missing.join("，")
        }
    };
    Some(json!({
        "talent_id": t.def.talent_id, "name": stage.name, "rank": stage.rank,
        "description": stage.description, "motto": t.def.motto, "marks": t.marks, "clears": t.clears,
        "earned": t.earned, "pending": t.pending(), "decision": t.decision,
        "whispers": t.whisper_limit(),
        "next": t.next_stage().map(stage_view), "path": t.def.path.iter().map(stage_view).collect::<Vec<_>>(),
        "can_promote": t.can_promote(), "blocker": blocker,
    }))
}

fn status(state: &EngineState, card: &CharacterCard) -> String {
    let Some(t) = &card.innate_talent else { return String::new() };
    if !state.in_lineup(&card.id) { return "待命".into(); }
    if !card.alive || card.status.hp <= 0 { return "已倒下".into(); }
    let Some(scene) = state.scene_by_character.get(&card.id) else { return "待命".into() };
    let Some(s) = t.stage() else { return String::new() };
    let passive = s.attack + s.armor + s.ally_attack + s.ally_armor > 0;
    let mut left = Vec::new();
    for (label, kind, limit) in [("检定", Benefit::Check, s.checks), ("治疗", Benefit::Heal, s.heals),
        ("护盾", Benefit::Guard, s.guards)] {
        if limit > 0 {
            let n = limit.saturating_sub(t.count(scene, kind));
            if n > 0 { left.push(format!("{label}剩 {n}/{limit}")); }
        }
    }
    if state.world_ended.is_some() { return "本局结束".into(); }
    if let Some((used, limit)) = crate::insight::count(state, card) {
        if crate::arena::active(state) || state.world.world_id == "雾钟公馆" {
            left.push("此剧本禁用片语".into());
        } else {
            left.push(format!("本局片语剩 {}/{limit}", limit.saturating_sub(used)));
        }
    }
    if left.is_empty() && !passive { return "此处已用".into(); }
    if passive {
        let note = match (s.attack + s.ally_attack > 0, s.armor + s.ally_armor > 0) {
            (true, true) => "攻防常驻", (true, false) => "攻击常驻", _ => "防御常驻",
        };
        left.push(note.to_string());
    }
    let clue = state.clues.get(&card.id).is_some_and(|v| !v.is_empty());
    if t.def.talent_id == InnateId::ItRally && t.rallied.contains(scene) {
        left.insert(0, "准备支援".into());
    } else if s.rules.iter().any(|r| matches!(r.when, Condition::Clue | Condition::NoClue)) {
        left.insert(0, if clue { "已有线索" } else { "尚无线索" }.into());
    } else if s.rules.iter().all(|r| r.when == Condition::Rallied) && s.checks > 0 {
        left.insert(0, "等待失手".into());
    }
    left.join(" · ")
}

pub fn project(state: &EngineState, card: &CharacterCard) -> Option<Value> {
    let talent = card.innate_talent.as_ref()?;
    let mut view = preview(card)?;
    view["status"] = json!(status(state, card));
    let mut history = Vec::new();
    for (scene, uses) in &talent.used {
        let room = state.world.scenes.iter().find(|s| &s.scene_id == scene);
        for u in uses {
            let action = room.and_then(|s| s.legal_actions.iter().find(|a| a.action_id == u.action_id));
            let source = match u.action_id.as_str() {
                "damage" => "环境伤害",
                "enemy_retaliation" => "敌人反击",
                "strike" => "攻击命中",
                id => action.map_or(id, |a| a.name.as_str()),
            };
            history.push(json!({
                "scene": room.map_or(scene.as_str(), |s| s.name.as_str()), "round": u.round,
                "action": source, "effect": u.kind, "rank": u.rank,
                "name": talent.stage_at(u.rank).map(|s| &s.name),
                "target": state.character(&u.target_id).map_or(u.target_id.as_str(), |c| c.name.as_str()),
                "amount": u.amount, "before": u.before, "after": u.after(),
                "difficulty_target": u.difficulty_target, "heal": u.kind == Benefit::Heal,
                "turned_failure": u.turned_failure()
            }));
        }
    }
    history.sort_by_key(|u| std::cmp::Reverse(u["round"].as_u64()));
    view["history"] = Value::Array(history);
    Some(view)
}

/// 只发送自己的当前状态，不发送后台计数、别人的意图或未发现的线索。
pub(crate) fn prompt_hint(state: &EngineState, card: &CharacterCard) -> Option<String> {
    let mut lines = Vec::new();
    if let Some(t) = &card.inborn_talent {
        lines.push(format!("个人天赋「{}」天生固定。{}", t.name, t.description));
    }
    if let Some(s) = card.innate_talent.as_ref().and_then(|t| t.stage()) {
        lines.push(format!("神赐「{}」{:?} 级。{} 本场{}。",
            s.name, s.rank, s.description, status(state, card)));
        if card.innate_talent.as_ref().is_some_and(|t| t.whisper_limit() > 0) {
            lines.push("只认实际收到的片语，不能编造或补全他人的想法。".into());
        }
    }
    for id in &card.personal_talents {
        if let Some(s) = crate::common_talents::stage(state, card, id) {
            lines.push(format!("通用天赋「{}」{:?} 级。{}", s.name, s.rank, s.description));
        }
    }
    if lines.is_empty() { return None; }
    lines.push("可据此分工，效果由程序自动结算。".into());
    Some(lines.join("\n"))
}

pub(crate) fn assigned_inborn(state: &EngineState) -> std::collections::BTreeSet<String> {
    state.characters.iter().chain(&state.recruit_candidates)
        .filter_map(|c| c.inborn_talent.as_ref().map(|t| t.talent_id.clone())).collect()
}

/// 旧候选只补档案，不涉及剧本中的检定。已入队的旧角色等到切本边界再补。
pub(crate) fn complete_recruits(
    cards: &mut [CharacterCard],
    others: &[CharacterCard],
    config: &maingodspace_core::progression::ProgressionConfig,
    seed: u64,
    salt: u64,
) {
    // 先保留所有已分配项，避免先处理的缺字段旧卡占用后面已有的天赋。
    let mut claimed = std::collections::BTreeSet::new();
    if let Some(catalog) = &config.inborn {
        claimed.extend(catalog.starters.values().cloned());
    }
    let mut assigned = claimed.clone();
    for c in others.iter().chain(cards.iter()) {
        if let Some(t) = &c.inborn_talent {
            assigned.insert(t.talent_id.clone());
        }
    }
    for c in others.iter().chain(cards.iter().filter(|c| !c.alive || !c.id.starts_with("REC-"))) {
        if let Some(t) = &c.inborn_talent {
            claimed.insert(t.talent_id.clone());
        }
    }
    for (index, c) in cards.iter_mut().enumerate() {
        if !c.alive || !c.id.starts_with("REC-") { continue; }
        let tendency = match c.risk_preference.as_str() {
            "高" => "aggressive", "低" => "cautious", _ => "empathetic",
        };
        if let Some(catalog) = &config.inborn {
            if c.inborn_talent.as_ref().is_none_or(|t| claimed.contains(&t.talent_id)) {
                c.inborn_talent = catalog.draw(tendency, seed, 0, salt, &mut assigned);
            }
            if let Some(t) = &c.inborn_talent { claimed.insert(t.talent_id.clone()); }
        }
        if c.innate_talent.is_none() {
            c.innate_talent = config.innate.as_ref()
                .and_then(|catalog| catalog.recruit(tendency, seed, 0, salt, index));
        }
    }
}

/// 保留本局之前的裁定。旧卡只在下个世界、整队重置时补齐，已经阵亡的角色不补发。
pub(crate) fn reset_for_cycle(state: &mut EngineState, templates: &[CharacterCard]) {
    // 未录用的候选随本轮结束失效，不能抢占已在名册中的天赋。
    complete_recruits(&mut state.characters, &[], &state.progression, state.seed, state.recruit_salt);
    for card in &mut state.characters {
        if !card.alive { continue; }
        let template = templates.iter().find(|c| c.id == card.id);
        if card.inborn_talent.is_none() {
            card.inborn_talent = template.and_then(|c| c.inborn_talent.clone());
        }
        if card.innate_talent.is_none() {
            card.innate_talent = template.and_then(|c| c.innate_talent.clone());
        }
        if let Some(talent) = &mut card.innate_talent {
            talent.earned = 0;
            talent.decision = None;
            talent.used.clear();
            talent.rallied.clear();
        }
    }
}
