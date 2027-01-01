//! 每种个人天赋和每个神赐阶位都通过实际引擎入口，避免只有说明、没有效果。
use super::*;
use maingodspace_core::check::resolve_check;
use maingodspace_core::innate::{CheckRule, Scope};
use maingodspace_core::model::{CheckAttr, Difficulty};
use maingodspace_core::schema::load_data_dir;
use crate::combat::{character_combat_stats, EnemyDef};
use std::path::PathBuf;

fn base() -> EngineState {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = load_data_dir(&dir).unwrap();
    let world = data.worlds.into_iter().find(|w| w.world_id == "无光的灯塔").unwrap();
    let mut state = EngineState::new(data.constants, data.rules, world, data.characters);
    for c in &mut state.characters {
        c.innate_talent = None;
        c.inborn_talent = None;
    }
    state
}

/// 构造满足该条规则的真实判断条件。检定本身仍使用引擎的加成封顶、骰值与触发记录。
fn exercise(mut state: EngineState, r: &CheckRule, personal: bool) {
    let actor = if r.scope == Scope::Ally { "R02" } else { "R01" };
    let mut action = state.scene(actor).legal_actions[0].clone();
    action.check_attr = Some(r.attrs.first().copied().unwrap_or(CheckAttr::Social));
    action.difficulty = Difficulty::Normal;
    action.success_effects.clear();
    action.failure_effects.clear();
    let scene = state.scene_by_character[actor].clone();
    match r.when {
        Condition::Clue => state.clues.get_mut("R01").unwrap().push("证据".into()),
        Condition::Alone | Condition::Few => state.lineup = vec!["R01".into()],
        Condition::Pair => state.lineup = vec!["R01".into(), "R02".into()],
        Condition::Hurt => state.character_mut(actor).unwrap().status.hp -= 1,
        Condition::Simple => action.difficulty = Difficulty::Simple,
        Condition::Hard => action.difficulty = Difficulty::Hard,
        Condition::Find => action.success_effects.push("gain_clue:证据".into()),
        Condition::Mechanism => action.success_effects.push("fact:开关=true".into()),
        Condition::Danger => action.failure_effects.push("damage:1".into()),
        Condition::Strike => action.success_effects.push("strike:test".into()),
        Condition::Threat => state.combat_catalog.enemies.push(EnemyDef {
            world_id: state.world.world_id.clone(), scene_id: scene.clone(), enemy_id: "test".into(),
            name: "石像".into(), description: String::new(), max_hp: 99, attack: 8, defense: 2,
            ..Default::default()
        }),
        Condition::Rallied => {
            state.character_mut("R01").unwrap().innate_talent.as_mut().unwrap().rallied.insert(scene);
        }
        _ => {}
    }
    let expected = if personal { 4 } else {
        state.character("R01").unwrap().innate_talent.as_ref().unwrap().stage().unwrap().checks
    };
    let mut events = EventBuilder::default();
    let ctx = CheckContext {
        seed: 5, round: 1, action_order: 1, character_id: actor, check_id: "test",
        attr_value: 3, skill_level: 0, equipment: &[], action_id: &action.action_id,
        other_modifiers: &[], difficulty: action.difficulty, re_roll_index: 0,
    };
    let normal = resolve_check(&ctx, &state.constants.checks);
    for _ in 0..expected {
        let boost = check_boost(&state, &action, &ctx).unwrap_or_else(|| panic!("未命中 {r:?}"));
        assert!(boost.amount >= r.bonus);
        let mods = [boost.amount];
        let boosted = CheckContext { other_modifiers: &mods, ..ctx };
        let outcome = resolve_check(&boosted, &state.constants.checks);
        assert_eq!(outcome.rolls, normal.rolls);
        assert_eq!(outcome.outcome.total - normal.outcome.total, boost.amount);
        finish_check(&mut state, &mut events, &boosted, &outcome, Some(boost), "test");
    }
    assert_eq!(events.entries.len(), expected as usize);
    assert_eq!(events.entries[0].payload["kind"], if personal { "inborn" } else { "innate" });
    assert_eq!(check_boost(&state, &action, &ctx).is_some(), personal);
    if personal {
        let who = state.character("R01").unwrap();
        let view = inborn_project(who, &events).unwrap();
        assert_eq!(view["history"].as_array().unwrap().len(), 4);
        events.push("CycleStarted", None, None, json!({}), "public", "program", 1, "next", 1);
        assert!(inborn_project(who, &events).unwrap()["history"].as_array().unwrap().is_empty());
    }
}

#[test]
fn all_thirty_personal_talents_have_distinct_usable_rules_and_no_rank() {
    let original = base();
    let catalog = original.progression.inborn.as_ref().unwrap();
    let mut seen = std::collections::BTreeSet::new();
    for t in &catalog.talents {
        let mut state = original.clone();
        state.character_mut("R01").unwrap().inborn_talent = Some(t.clone());
        assert!(seen.insert(json!(t.rule).to_string()), "重复的条件 {}", t.name);
        assert!(json!(t).get("rank").is_none());
        exercise(state, &t.rule, true);
    }
    assert_eq!(seen.len(), 30);
}

#[test]
fn all_150_divine_grades_apply_every_defined_check_protection_and_combat_modifier() {
    let original = base();
    let catalog = original.progression.innate.as_ref().unwrap();
    let stats = |s: &EngineState, id: &str| character_combat_stats(s, s.character(id).unwrap());
    let mut tested = 0;
    for def in &catalog.talents {
        for stage in &def.path {
            let mut state = original.clone();
            let mut talent = catalog.grant(def.talent_id).unwrap();
            talent.rank = stage.rank;
            state.character_mut("R01").unwrap().innate_talent = Some(talent);
            for rule in &stage.rules {
                exercise(state.clone(), rule, false);
            }
            for (id, damage, armor) in [("R01", stage.attack, stage.armor),
                ("R02", stage.ally_attack, stage.ally_armor)]
            {
                let a = stats(&state, id);
                let b = stats(&original, id);
                assert_eq!((a.attack - b.attack, a.defense - b.defense), (damage, armor), "{}", stage.name);
            }
            let mut events = EventBuilder::default();
            let recipient = |scope| if scope == Scope::Ally { "R02" } else { "R01" };
            let guard = recipient(stage.guard_scope);
            for _ in 0..stage.guards {
                assert_eq!(guard_damage(&mut state, &mut events, guard, 6, "trap"), 6 - stage.guard);
            }
            assert_eq!(guard_damage(&mut state, &mut events, guard, 6, "empty"), 6);
            let patient = recipient(stage.heal_scope);
            for i in 0..=stage.heals {
                state.character_mut(patient).unwrap().status.hp = 2;
                after_damage(&mut state, &mut events, patient, "test", "heal");
                let gain = if i == stage.heals { 0 } else { stage.heal };
                assert_eq!(state.character(patient).unwrap().status.hp, 2 + gain);
            }
            tested += 1;
        }
    }
    assert_eq!(tested, 150);
}

#[test]
fn combat_credits_real_damage_only_and_free_for_all_ignores_both_kinds_of_ally_bonuses() {
    use maingodspace_core::innate::InnateRank;
    let mut state = base();
    let stats = |s: &EngineState| character_combat_stats(s, s.character("R01").unwrap());
    let base_stats = stats(&state);
    for (id, def) in [("R01", InnateId::ItEdge), ("R02", InnateId::ItStandard), ("R03", InnateId::ItBreach)] {
        let mut t = state.progression.innate.as_ref().unwrap().grant(def).unwrap();
        t.rank = InnateRank::S;
        state.character_mut(id).unwrap().innate_talent = Some(t);
    }
    let ally = state.character_mut("R02").unwrap();
    for id in ["PT_RAGE", "PT_IRON_BONES"] {
        ally.personal_talents.push(id.into());
        ally.personal_talent_ranks.insert(id.into(), InnateRank::S);
    }
    let team = stats(&state);
    assert_eq!(team.attack - base_stats.attack, 5 + 3 + 2);
    assert_eq!(team.defense - base_stats.defense, 2 + 2);
    let mut arena = state.clone();
    arena.world.world_id = crate::arena::FREE.into();
    let free = stats(&arena);
    assert_eq!((free.attack - base_stats.attack, free.defense - base_stats.defense), (5, 0));

    let actor = state.character("R01").unwrap().clone();
    let mut log = EventBuilder::default();
    record_combat(&mut state, &mut log, &actor, Benefit::Attack, 15, 3, "overkill");
    record_combat(&mut state, &mut log, &actor, Benefit::Armor, -5, 10, "floor");
    assert!(log.entries.is_empty());
    for _ in 0..2 {
        record_combat(&mut state, &mut log, &actor, Benefit::Attack, 12, 10, "hit");
        record_combat(&mut state, &mut log, &actor, Benefit::Armor, 2, 10, "block");
    }
    assert_eq!(log.entries.len(), 3);
    for (id, kind, amount) in [("R01", Benefit::Attack, 5), ("R02", Benefit::Attack, 1), ("R03", Benefit::Armor, 2)] {
        let t = state.character(id).unwrap().innate_talent.as_ref().unwrap();
        let records = &t.used["滩头"];
        assert_eq!(records.len(), 1);
        assert_eq!((records[0].kind, records[0].amount), (kind, amount));
    }
}

#[test]
fn each_personal_talent_matches_an_existing_scenario_check_with_an_allowed_party_size() {
    use maingodspace_core::model::CheckType;

    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = load_data_dir(&dir).unwrap();
    let original = base();
    let catalog = original.progression.inborn.as_ref().unwrap();
    let mut remaining = catalog.talents.clone();
    for w in data.worlds {
        let party = crate::party::party_size(&w.world_id);
        let mut s = original.clone();
        s.world = w.clone();
        for scene in &w.scenes {
            for current in s.scene_by_character.values_mut() {
                current.clone_from(&scene.scene_id);
            }
            for a in scene.legal_actions.iter().filter(|a| a.check_type == CheckType::Check) {
                let ctx = CheckContext {
                    seed: 5, round: 1, action_order: 1, character_id: "R01", check_id: "coverage",
                    attr_value: 3, skill_level: 0, equipment: &[], action_id: &a.action_id,
                    other_modifiers: &[], difficulty: a.difficulty, re_roll_index: 0,
                };
                remaining.retain(|t| {
                    let count = match t.rule.when {
                        Condition::Alone => 1, Condition::Pair => 2,
                        Condition::Three => 3, Condition::Company => party.min.max(2),
                        _ => party.min,
                    };
                    if count < party.min || count > party.max || count > s.characters.len() {
                        return true;
                    }
                    s.lineup = s.characters.iter().take(count).map(|c| c.id.clone()).collect();
                    let clues = s.clues.get_mut("R01").unwrap();
                    clues.clear();
                    if t.rule.when == Condition::Clue { clues.push("已掌握线索".into()); }
                    let c = s.character_mut("R01").unwrap();
                    c.status.hp = c.status.max_hp - i32::from(t.rule.when == Condition::Hurt);
                    c.inborn_talent = Some(t.clone());
                    !check_boost(&s, a, &ctx).is_some_and(|b| b.inborn == 1)
                });
            }
        }
    }
    assert!(remaining.is_empty(), "正式剧本没有对应的检定类型：{remaining:?}");
}

#[test]
fn each_divine_promotion_strictly_improves_real_benefits_without_losing_a_previous_trigger() {
    let original = base();
    let catalog = original.progression.innate.as_ref().unwrap();
    for def in &catalog.talents {
        for pair in def.path.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            let mut improved = false;
            for own in [true, false] {
                let passive = |s: &InnateStage| [
                    s.attack, s.armor, s.ally_attack, s.ally_armor,
                    s.checks as i32, s.heals as i32, s.guards as i32, s.whispers as i32,
                    if s.heal_scope.applies(own) { s.heal } else { 0 },
                    if s.guard_scope.applies(own) { s.guard } else { 0 },
                ];
                for (before, after) in passive(a).into_iter().zip(passive(b)) {
                    assert!(after >= before, "{} → {} 的常驻、救助范围或次数降低", a.name, b.name);
                    improved |= after > before;
                }
                for present in (if own { 1 } else { 2 })..=3 {
                    for attr in [CheckAttr::Observation, CheckAttr::Body, CheckAttr::Social, CheckAttr::Will] {
                        for difficulty in [Difficulty::Simple, Difficulty::Normal, Difficulty::Hard] {
                            for flags in 0u16..256 {
                                let c = InnateCheck {
                                    own, present, attr, difficulty,
                                    has_clue: flags & 1 != 0, injured: flags & 2 != 0,
                                    find: flags & 4 != 0, mechanism: flags & 8 != 0,
                                    danger: flags & (16 | 32) != 0, strike: flags & 32 != 0,
                                    threat: flags & (32 | 64) != 0,
                                };
                                let bonus = |s: &InnateStage| s.rules.iter()
                                    .filter(|r| c.matches(r, flags & 128 != 0))
                                    .map(|r| r.bonus).max().unwrap_or(0);
                                let (prev, next) = (bonus(a), bonus(b));
                                assert!(next >= prev, "{} → {} 丢失了 {attr:?} 加成，条件 {flags}", a.name, b.name);
                                improved |= next > prev;
                            }
                        }
                    }
                }
            }
            assert!(improved, "{} → {} 没有效果变化", a.name, b.name);
        }
    }
}

#[test]
fn hearing_a_fragment_counts_once_for_marks_without_copying_its_content_to_the_gift_log() {
    use maingodspace_core::innate::InnateRank;
    use maingodspace_core::model::Phase;
    use crate::state::WorldEndRecord;

    let original = base();
    for id in [InnateId::ItLookout, InnateId::ItComposure] {
        for rank in InnateRank::ALL {
            let mut s = original.clone();
            let mut t = s.progression.innate.as_ref().unwrap().grant(id).unwrap();
            t.rank = rank;
            let limit = t.whisper_limit() as usize;
            s.character_mut("R01").unwrap().innate_talent = Some(t);
            let mut events = EventBuilder::default();
            let speak = |s: &mut EngineState, log: &mut EventBuilder, speaker: &str, kind: &str| {
                log.push("CommunicationSent", Some(speaker), None, json!({"kind":kind, "body":"我去看一眼"}),
                    "public", "program", s.round, "speak", s.save_seq);
                crate::insight::witness(s, log, speaker);
            };
            speak(&mut s, &mut events, "R01", "public");
            speak(&mut s, &mut events, "R02", "private");
            s.scene_by_character.insert("R02".into(), "灯室".into());
            speak(&mut s, &mut events, "R02", "public");
            assert!(crate::insight::heard(&s, "R01").is_empty());
            s.scene_by_character.insert("R02".into(), "滩头".into());
            speak(&mut s, &mut events, "R02", "public");
            assert_eq!(crate::insight::heard(&s, "R01").len(), 1);
            let snap = s.to_snapshot();
            let mut s = EngineState::from_snapshot(&snap, s.constants, s.rules, s.world).unwrap();
            s.round += 1;
            speak(&mut s, &mut events, "R03", "public");
            s.round += 1;
            s.character_mut("R02").unwrap().status.hp = 1;
            speak(&mut s, &mut events, "R02", "public");
            let holder = s.character("R01").unwrap();
            assert_eq!(crate::insight::count(&s, holder), Some((limit, limit)));
            assert_eq!(crate::insight::heard(&s, "R01").len(), limit);
            assert!(crate::insight::heard(&s, "R02").is_empty());
            assert!(crate::insight::heard(&s, "R03").is_empty());
            assert!(!events.public_entries().iter().any(|e| e.event_type == "TalentTriggered"));
            assert!(project(&s, holder).unwrap()["history"].as_array().unwrap().is_empty());
            s.phase = Phase::WorldEnd;
            s.world_ended = Some(WorldEndRecord { reason:"world_cleared".into(), round:s.round, dropped_reasons:vec![] });
            s.settlement_paid = true;
            let result = crate::innate_space::award(&mut s);
            assert_eq!(result["R01"]["amount"], 4);
            assert!(crate::innate_space::award(&mut s).is_empty());
            s.reset_for_next_cycle(&original.characters);
            assert!(crate::insight::heard(&s, "R01").is_empty());
            assert_eq!(s.character("R01").unwrap().innate_talent.as_ref().unwrap().marks, 4);
        }
    }
}
