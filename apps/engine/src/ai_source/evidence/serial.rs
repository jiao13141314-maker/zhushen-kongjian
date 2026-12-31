//! 只处理经过房间和可见性过滤的本人经历。名称与因果来自已经播出的文字，
//! 不能用全队线索、未来台本、意图或私信替谁解释一件事。
use super::{Journal, RoleContext};
use maingodspace_ai::estimate_tokens;
use std::collections::{BTreeMap, BTreeSet};

// 新本最多给十二件持续变化的事单独留位。普通摘要仍然最多八条。
const ANCHORS: usize = 12;
const LIMIT: usize = 8;
const CHARS: usize = 500;
const TOPICS: [(&str, usize, usize); 7] = [
    ("亲验", 6, 3), ("取舍", 5, 2), ("答话", 2, 1),
    ("目击", 4, 1), ("听说", 3, 1), ("现场", 2, 0), ("旧表", 2, 1),
];

// 沿用旧的 Journal 存档结构。事件号和内部主题只用于去重、排序，从不拼进提示。
fn parts(key: &str) -> (&str, &str, Option<&str>) {
    let mut fields = key.splitn(3, '/');
    (fields.next().unwrap_or(""), fields.next().unwrap_or(""), fields.next())
}

fn sequence(event: &str) -> u64 {
    event.strip_prefix("evt-").and_then(|n| n.parse().ok()).unwrap_or(0)
}

fn actor_name(ctx: &RoleContext<'_>, actor: &str) -> Option<String> {
    let s = ctx.state;
    if actor == ctx.character_id { return Some("你".to_owned()) }
    let name = &s.character(actor)?.name;
    if s.active_characters().any(|c| c.id != actor && c.name == *name) {
        let seat = s.lineup.iter().position(|id| id == actor)?;
        return Some(format!("{}号位的{name}", seat + 1))
    }
    Some(name.clone())
}

impl Journal {
    pub(super) fn observe_serial(&mut self, ctx: &RoleContext<'_>) {
        let Some(script) = crate::ensemble::script(ctx.state) else { return };
        // 重掷会换关联号。同一人在一轮只能做一次行动，以最后一次公开结算为准。
        let checks: BTreeMap<_, _> = ctx.public_events.iter()
            .filter(|e| e.visibility == "public" && e.round_id <= ctx.state.round && e.event_type == "CheckResolved")
            .filter_map(|e| Some(((e.round_id, e.actor_id.as_deref()?, e.payload["action_id"].as_str()?),
                e.payload["success"].as_bool()?))).collect();
        for &e in &ctx.public_events {
            if e.visibility != "public" || e.round_id > ctx.state.round { continue }
            let p = &e.payload;
            let note = p["field_note"].as_str().map(str::trim)
                .filter(|v| !v.is_empty() && !v.contains("〔经手·"));
            // 只有已听到、且带有现场摘记的旁白才会更新同一事项。
            let topic = if e.event_type == "KeeperBeatPlayed" && note.is_some() {
                p["memory_key"].as_str().map(str::trim).filter(|v| !v.is_empty())
            } else { None };
            let mut write = |kind: &str, text: &str| {
                let mut key = format!("{kind}/{}", e.event_id);
                if let Some(id) = topic { key.push('/'); key.push_str(id); }
                self.save(&key, e.round_id, text);
            };
            match e.event_type.as_str() {
                "WorldFactChanged" if e.actor_id.as_deref() == Some(ctx.character_id)
                    && p["story_clue"] == true && p["clue_id"].is_string() => {
                    if let Some(line) = note { write("亲验", line) }
                }
                "WorldFactChanged" if p["fact_type"] == "meter" && note.is_some() => {
                    let (Some(actor), Some(id), Some(old), Some(new)) = (
                        e.actor_id.as_deref().and_then(|id| actor_name(ctx, id)), p["fact_id"].as_str(),
                        p["old"].as_i64(), p["new"].as_i64()
                    ) else { continue };
                    // 只有本人见到的一次读数变化，不推断借给谁、是否归还或别室经手人。
                    if old != new { write("旧表", &format!("{actor}操作时，{id}从{old}格变为{new}格。")); }
                }
                "KeeperBeatPlayed" => {
                    let Some(line) = p["narration"].as_str().filter(|n| !n.trim().is_empty()) else { continue };
                    let mut scene = line;
                    if let (Some(name), Some(words)) = (p["npc_name"].as_str(), p["npc_line"].as_str()) {
                        if !name.trim().is_empty() && !words.trim().is_empty() && line.contains(words) {
                            let original = format!("{name}：“{words}”");
                            scene = line.strip_suffix(&original).unwrap_or(line).trim_end();
                            let quote = match super::super::speaking::npc_target(e) {
                                Some(to) => format!("{name}对{to}说：“{words}”"),
                                None => original,
                            };
                            write(if p["story_turn"] == "answer" { "答话" } else { "听说" }, &quote);
                        }
                    }
                    if let Some(line) = note {
                        write(if topic.is_some() { "记事" } else { "目击" }, line);
                    } else if !scene.is_empty() {
                        write("现场", scene);
                    }
                }
                "WorldAdvanced" if p["story_action"] == true && p["walking"] != true => {
                    let (Some(id), Some(actor), Some(name)) =
                        (p["action_id"].as_str(), e.actor_id.as_deref(), p["action_name"].as_str())
                        else { continue };
                    let result = checks.get(&(e.round_id, actor, id));
                    if result.is_none() && !script.choices.iter().any(|opts| opts.iter().any(|a| a == id)) {
                        continue
                    }
                    let Some(who) = actor_name(ctx, actor) else { continue };
                    let end = match result {
                        Some(true) => "，这次检定通过。",
                        Some(false) => "，这次检定没过。",
                        None => "。",
                    };
                    write("取舍", &format!("{who}动手尝试「{name}」{end}"));
                }
                _ => {}
            }
        }
        self.retain_recent();
    }

    fn retain_recent(&mut self) {
        // 读档后可能只有日志尾部。先在保存的见闻与补记之间逐项取最后一次，
        // 再丢弃过期记录及其附带的旧话，不能把一件事的两个版本都讲成现状。
        let mut latest = BTreeMap::new();
        for (key, (round, _)) in &self.0 {
            let ("记事", event, Some(id)) = parts(key) else { continue };
            let rank = (*round, sequence(event), event);
            let entry = latest.entry(id).or_insert(rank);
            *entry = (*entry).max(rank);
        }
        let mut pins = latest.values().copied().collect::<Vec<_>>();
        pins.sort_unstable_by(|a,b| b.cmp(a));
        let mut keep = BTreeSet::new();
        let mut by_kind: BTreeMap<&str, Vec<_>> = BTreeMap::new();
        for (key, (round, _)) in &self.0 {
            let (kind, event, id) = parts(key);
            let rank = (*round, sequence(event), event);
            if let Some(topic) = id {
                if latest.get(topic) != Some(&rank) { continue }
            }
            if kind == "记事" {
                if pins.iter().take(ANCHORS).any(|r| *r == rank) { keep.insert(key.clone()); }
            } else {
                by_kind.entry(kind).or_default().push((rank, key));
            }
        }
        for (topic, capacity, _) in TOPICS {
            let Some(rows) = by_kind.get_mut(topic) else { continue };
            rows.sort_unstable_by(|a,b| b.0.cmp(&a.0));
            keep.extend(rows.iter().take(capacity).map(|(_, key)| (*key).clone()));
        }
        self.0.retain(|k, _| keep.contains(k));
    }

    pub(super) fn serial_prompt(&self, ctx: &RoleContext<'_>, space: usize) -> Option<String> {
        let header = "本局你亲历的记录。引述是说法，尝试不等于办成。旧表只记当时变化。";
        let recent = ctx.state.constants.context.recent_public_rounds;
        let fresh: BTreeMap<_, _> = ctx.public_events.iter().rev()
            .take_while(|e| e.round_id.saturating_add(recent) > ctx.state.round)
            .filter(|e| e.event_type == "KeeperBeatPlayed"
                && e.payload["narration"].as_str().is_some_and(|n|
                    n.chars().count() <= ctx.state.constants.context.public_message_max_chars as usize
                    || super::super::speaking::addressable(e).is_some_and(|(who, words)|
                        n.ends_with(&format!("{who}：“{words}”")))))
            .filter_map(|e| Some((e.event_id.as_str(), e.payload["narration"].as_str()?))).collect();
        let mut candidates = Vec::new();
        let mut anchors = 0;
        for (key, (round, text)) in &self.0 {
            if *round > ctx.state.round { continue }
            let (kind, event, _) = parts(key);
            if kind == "记事" {
                anchors += 1;
                candidates.push((0, *round, sequence(event), kind, text));
            }
        }
        for (topic, _, reserve) in TOPICS {
            let mut rows = self.0.iter().filter_map(|(key, (round, text))| {
                let (kind, event, _) = parts(key);
                if kind != topic || *round > ctx.state.round { return None }
                if let Some(&heard) = fresh.get(event) {
                    // 夜巡的临场结果有时整句也记入目击记录。现场原话还在时只读一次，
                    // 此后仍可从本人存档回忆。单独写的补充笔记照常保留。
                    if matches!(kind, "答话" | "听说" | "现场")
                        || (kind == "目击" && heard.trim() == text) { return None }
                }
                Some((*round, sequence(event), text))
            }).collect::<Vec<_>>();
            rows.sort_by_key(|(r, seq, _)| std::cmp::Reverse((*r, *seq)));
            for (i, (round, seq, text)) in rows.into_iter().enumerate() {
                // 旧口供在长期记事和直接亲验之后取用。当轮答话仍由现场原文优先保留。
                let firsthand = topic == "亲验" || (topic == "答话" && round == ctx.state.round);
                let priority = if i >= reserve { 6 } else if i == 0 && firsthand {
                    0
                } else { 1 + i };
                candidates.push((priority, round, seq, topic, text));
            }
        }
        candidates.sort_by_key(|(priority, r, seq, _, _)| (*priority, std::cmp::Reverse((*r, *seq))));
        // 字数上限约束摘记的篇幅。请求余量按与网关相同的单位计，避免轮次、
        // 空格和编号逐字扣费，把较早的关键见闻误挤出去。
        let mut chars_left = CHARS + 32 * anchors;
        let mut tokens_left = space.saturating_sub(estimate_tokens(header) as usize + 1);
        let mut selected = Vec::new();
        let mut ordinary = 0;
        for (_, round, seq, topic, text) in candidates {
            let pinned = topic == "记事";
            if !pinned && ordinary == LIMIT { continue }
            let mut line = format!("第{round}轮·{topic}  {text}");
            if !pinned && line.chars().count() > 100 {
                line = line.chars().take(99).chain(['…']).collect();
            }
            let chars = line.chars().count() + 1;
            let tokens = estimate_tokens(&line) as usize + 1;
            if chars > chars_left || tokens > tokens_left { continue }
            chars_left -= chars;
            tokens_left -= tokens;
            if !pinned { ordinary += 1 }
            selected.push((round, seq, line));
        }
        if selected.is_empty() { return None }
        selected.sort_by_key(|(r, seq, _)| (*r, *seq));
        let mut lines = vec![header.to_owned()];
        lines.extend(selected.into_iter().map(|(_, _, line)| line));
        Some(lines.join("\n"))
    }
}
