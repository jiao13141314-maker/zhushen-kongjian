//! 亲历随证人同行。只在现场留存当时获准知道的原文，读档时不拿后来的剧情补写。
use crate::{drama, ensemble::script, keeper::condition_holds, state::EngineState};
use serde_json::json;
use std::collections::BTreeSet;

const HISTORY: &str = "witness_history";

/// 广播后和轮末都可能经过这里。at_scene 要求该室还有活着的出战者。
/// 不要求实际有人发问，也不让一次性演示、问句或旁白成为永久知识。
pub(crate) fn commit(s: &mut EngineState) {
    if !drama::local_cast(s) || !s.scenario_state["story"].is_object() {
        return;
    }
    let Some(book) = script(s) else { return };
    let mut history = s.scenario_state["story"][HISTORY].clone();
    let mut changed = false;
    for i in &book.incidents {
        if !i.retain
            || i.asked.is_empty()
            || i.room().is_none()
            || i.knows.trim().is_empty()
            || !i.trigger.iter().all(|t| condition_holds(s, t))
            || i.after.as_ref().is_some_and(|id| !drama::elapsed(s, id).is_some_and(|n| n >= i.delay))
        {
            continue;
        }
        let Some(who) = i.npc.as_ref().and_then(|npc| book.witnesses.get(&npc.name)) else {
            continue;
        };
        if history.is_null() {
            history = json!({});
        }
        let Some(by_seat) = history.as_object_mut() else { return };
        let list = by_seat.entry(&who.seat).or_insert_with(|| json!([]));
        let Some(facts) = list.as_array_mut() else {
            continue;
        };
        if !facts.iter().any(|f| f["id"] == i.beat_id || f["text"] == i.knows) {
            facts.push(json!({"id": i.beat_id, "text": i.knows}));
            changed = true;
        }
    }
    if changed {
        s.scenario_state["story"][HISTORY] = history;
    }
}

/// 中文人名、地点和物件常连写。只比较相邻的字，不把问话的字句写入记忆。
fn pairs(s: &str) -> BTreeSet<(char, char)> {
    s.chars().zip(s.chars().skip(1))
        .filter(|(a, b)| a.is_alphanumeric() && b.is_alphanumeric())
        .collect()
}

/// 历史仅占提示一小部分。按完整事实取舍，避免截掉否定或时间限定。
/// 不从事件日志推测当时的在场关系，旧档没有快照即没有可回忆的内容。
pub(super) fn recalled(s: &EngineState, body: &str, seat: &str) -> Vec<String> {
    if !drama::local_cast(s) {
        return Vec::new();
    }
    let Some(facts) = s.scenario_state["story"][HISTORY][seat].as_array() else {
        return Vec::new();
    };
    let Some(book) = script(s) else { return Vec::new() };
    let words = pairs(body);
    let mut ranked = Vec::new();
    for (index, fact) in facts.iter().enumerate() {
        let Some(text) = fact["text"].as_str().filter(|f| !f.trim().is_empty()) else {
            continue;
        };
        // 只用已入档条目本人的问法提示词做匹配，不从剧本读取或更新事实原文。
        let topic: usize = book.incidents.iter()
            .find(|i| i.beat_id == fact["id"] && i.npc.as_ref()
                .and_then(|n| book.witnesses.get(&n.name)).is_some_and(|w| w.seat == seat))
            .into_iter().flat_map(|i| &i.asked)
            .filter(|t| body.contains(t.as_str())).map(|t| t.chars().count()).sum();
        let score = topic + pairs(text).intersection(&words).count();
        ranked.push((score, index, text));
    }
    // 先挑与这句问话相关的亲历，同分保留较近的。送给角色时恢复事情发生的顺序。
    ranked.sort_unstable_by_key(|&(score, index, _)| (score, index));
    let mut left = (s.constants.context.input_token_limit / 5).min(600);
    let mut out = Vec::new();
    for (_, index, fact) in ranked.into_iter().rev() {
        let cost = maingodspace_ai::estimate_tokens(&format!("\n· 先前的亲历：{fact}"));
        if cost <= left {
            left -= cost;
            out.push((index, fact));
        }
    }
    out.sort_unstable_by_key(|&(index, _)| index);
    out.into_iter().map(|(_, text)| text.to_owned()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keeper::KeeperWorld;
    use maingodspace_core::schema::load_data_dir;
    use std::path::Path;

    const GUARD: &str = "witness_guard";
    const LEAD: &str = "witness_lead";
    const STALL: &str = "傍晚在中庭修鞋摊帮方师傅扶过补鞋机，后来巡楼再没见到他。";
    const BUS: &str = "我送他到站牌，没看见他上车。";

    fn scene() -> EngineState {
        let data = load_data_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).unwrap();
        let mut w = data.worlds.into_iter().next().unwrap();
        w.world_id = "证人随行测试".into();
        w.world_data_version = "2.1.0".into();
        w.starting_scene_id = "保安岗".into();
        let template = w.scenes.remove(0);
        w.scenes = ["保安岗", "中庭"].map(|id| {
            let mut r = template.clone();
            r.scene_id = id.into();
            r
        }).into();
        let mut s = EngineState::new(data.constants, data.rules, w, data.characters);
        s.lineup = vec!["R01".into(), "R02".into()];
        let mut book = KeeperWorld { ensemble: true, assignment: "队内秘密".into(), ..Default::default() };
        book.witnesses = serde_json::from_value(json!({
            "小康":{"seat":GUARD,"background":"夜班保安"},
            "韩队长":{"seat":LEAD,"background":"保安队长"}
        })).unwrap();
        let fact = |id: &str, name: &str, room: &str, text: &str| json!({
            "beat_id":id, "title":"见闻", "trigger":[format!("at_scene:{room}"),"keeper_beat:A01"],
            "npc":{"name":name,"line":"备用台词"}, "fallback_narration":"旁白",
            "asked":["哪里"], "knows":text, "retain":true, "gesture":"当场演示"
        });
        let mut list = vec![
            fact("Ta02", "小康", "保安岗", STALL),
            fact("重复", "小康", "保安岗", STALL),
            fact("QA1", "韩队长", "保安岗", BUS),
            fact("临时", "小康", "保安岗", "手里拿着钥匙"),
            fact("未到", "小康", "中庭", "我看见了皮手套。"),
            fact("延迟", "小康", "保安岗", "我也听到了回声。"),
            fact("无问答", "小康", "保安岗", "这是旁白。"),
        ];
        list[0]["asked"] = json!(["上次", "最后", "亲眼"]);
        list[3].as_object_mut().unwrap().remove("retain");
        list[5]["after"] = json!("回放");
        list[5]["delay"] = json!(2);
        list[6]["asked"] = json!([]);
        book.incidents = serde_json::from_value(json!(list)).unwrap();
        s.keeper_catalog.worlds.insert(s.world.world_id.clone(), book);
        drama::opening(&mut s);
        s
    }

    #[test]
    fn only_this_witness_keeps_open_facts_across_rooms_restore_and_repeated_commits() {
        let mut s = scene();
        let q = "小康，你最后一次亲眼见着方师傅，是在哪儿？";
        commit(&mut s);
        assert!(s.scenario_state["story"].get(HISTORY).is_none());
        s.keeper_fired.push("A01".into());
        commit(&mut s);
        let saved = s.scenario_state.clone();
        commit(&mut s);
        assert_eq!(s.scenario_state, saved);
        assert_eq!(recalled(&s, q, GUARD), [STALL]);
        assert_eq!(recalled(&s, q, LEAD), [BUS]);
        assert!(recalled(&s, q, "witness_lift").is_empty());

        s.round = 9;
        for id in &s.lineup {
            s.scene_by_character.insert(id.clone(), "中庭".into());
        }
        let mut loaded = EngineState::from_snapshot(
            &s.to_snapshot(), s.constants.clone(), s.rules.clone(), s.world.clone(),
        ).unwrap();
        loaded.keeper_catalog = s.keeper_catalog.clone();
        assert_eq!(recalled(&loaded, q, GUARD), [STALL]);
        commit(&mut loaded);
        assert_eq!(recalled(&loaded, q, GUARD), [STALL, "我看见了皮手套。"]);
        assert_eq!(recalled(&loaded, q, LEAD), [BUS]);
        loaded.reset_for_next_cycle(&s.characters);
        drama::opening(&mut loaded);
        assert!(recalled(&loaded, q, GUARD).is_empty());
    }

    #[test]
    fn no_reconstruction_from_questions_or_unvisited_or_premature_knowledge() {
        let mut s = scene();
        s.keeper_fired.push("A01".into());
        let q = "小康，你在中庭看到皮手套，又听见回声了吧？";
        assert!(recalled(&s, q, GUARD).is_empty());
        drama::remember(&mut s, "回放");
        s.round += 1;
        s.scene_by_character.insert("R02".into(), "中庭".into());
        s.character_mut("R02").unwrap().alive = false;
        commit(&mut s);
        assert_eq!(recalled(&s, q, GUARD), [STALL]);
        s.round += 1;
        commit(&mut s);
        assert_eq!(recalled(&s, q, GUARD), [STALL, "我也听到了回声。"]);
        s.world.world_data_version = "2.0.0".into();
        let before = s.scenario_state.clone();
        commit(&mut s);
        assert_eq!(before, s.scenario_state);
        assert!(recalled(&s, q, GUARD).is_empty());
    }

    #[test]
    fn long_history_is_bounded_without_cutting_off_qualifications() {
        let mut s = scene();
        let mut facts = vec![json!({"id":"Ta02","text":STALL})];
        facts.extend((1..=100).map(|n| json!({"id":n,"text":format!("第{n}次巡逻时，灯已经关了。")})));
        facts.push(json!({"text":format!("{}，但最后没开门。", "他一直在等".repeat(150))}));
        s.scenario_state["story"][HISTORY][GUARD] = json!(facts);
        assert!(!recalled(&s, "灯什么时候关的？", GUARD).iter().any(|f| f == STALL));
        let q = "你最后一次亲眼见他呢？";
        let got = recalled(&s, q, GUARD);
        assert_eq!(got[0], STALL);
        assert_eq!(got.last().unwrap(), "第100次巡逻时，灯已经关了。");
        assert!(got.iter().all(|f| facts.iter().any(|v| v["text"] == *f)));
        let cost: u32 = got.iter().map(|f| {
            maingodspace_ai::estimate_tokens(&format!("\n· 先前的亲历：{f}"))
        }).sum();
        assert!(cost <= 600 && cost <= s.constants.context.input_token_limit / 5);
        assert_eq!(got, recalled(&s, q, GUARD));
        assert_eq!(s.scenario_state["story"][HISTORY][GUARD], json!(facts));
    }
}
