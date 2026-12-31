//! 证据按目击者和本次剧本隔离。只抄引擎已经在现场公开的文字，不把角色私有的线索名当成广播。
use super::RoleContext;
use serde::{Deserialize,Serialize};
use std::collections::BTreeMap;
mod serial;

#[derive(Default,Clone,Debug,Serialize,Deserialize)]
pub(super) struct Journal(BTreeMap<String,(u32,String)>);

const HOTEL: &str = "零点退房";

impl Journal {
    pub(super) fn is_empty(&self) -> bool { self.0.is_empty() }

    fn save(&mut self, topic: &str, round: u32, text: &str) {
        let excerpt = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if excerpt.is_empty() || self.0.get(topic).is_some_and(|(r,_)| *r >= round) { return }
        let mut short = excerpt.chars().take(140).collect::<String>();
        if short.len() < excerpt.len() && topic.contains('/') {
            short.pop();
            short.push('…');
        }
        self.0.insert(topic.to_string(),(round,short));
    }

    pub(super) fn observe(&mut self, ctx: &RoleContext<'_>) {
        if ctx.state.world.world_data_version.starts_with("2.") {
            if crate::drama::serial(ctx.state) { self.observe_serial(ctx) }
            return
        }
        if ctx.state.world.world_id != HOTEL { return }
        for e in &ctx.public_events {
            if e.visibility != "public" || e.round_id > ctx.state.round { continue }
            let p = &e.payload;
            if e.event_type == "WorldAdvanced" && e.actor_id.as_deref() == Some(ctx.character_id)
                && p["scene_id"] == "送洗口"
            {
                for line in p["broadcast"].as_array().into_iter().flatten().filter_map(|v| v.as_str()) {
                    if line.contains("铜章") || line.contains("验票章") { self.save("现场告示",e.round_id,line) }
                }
            }
            if e.event_type != "KeeperBeatPlayed" { continue }
            let Some(line) = p["narration"].as_str() else { continue };
            // 一条旁白可以有多行，歇业图在值夜表第二行。只从最终公开文字中拆分人物原话。
            let mut scene = line;
            if let (Some(name),Some(words)) = (p["npc_name"].as_str(),p["npc_line"].as_str()) {
                let quote = format!("{name}：“{words}”");
                if let Some(rest) = line.strip_suffix(&quote) {
                    scene = rest.trim_end();
                    if words.contains("铜章") || words.contains("印文") {
                        self.save("听到的说法",e.round_id,&quote);
                    }
                }
            }
            let topic = match p["beat_id"].as_str() {
                Some("旅_旧字" | "旅_残字") => "告示",
                Some("旅_回店" | "旅_上街") => "纸联试验",
                Some("旅_签名") => "值夜表",
                Some("旅_钥匙" | "旅_卡索") => "钥匙",
                _ => continue,
            };
            self.save(topic,e.round_id,scene);
        }
    }

    pub(super) fn prompt(&self,ctx:&RoleContext<'_>,space:usize) -> Option<String> {
        if ctx.state.world.world_data_version.starts_with("2.") {
            return if crate::drama::serial(ctx.state) { self.serial_prompt(ctx,space) } else { None }
        }
        if ctx.state.world.world_id != HOTEL || self.is_empty() { return None }
        let mut lines = self.0.iter().filter(|(k, (r,_))| !k.contains('/') && *r <= ctx.state.round).collect::<Vec<_>>();
        lines.sort_by_key(|(_, (r,_))| *r);
        let mut result=vec!["本次退房你的见闻。分清实物、试验与别人的说法，不要照念。".into()];
        for (topic,(r,line)) in lines { result.push(format!("第{r}轮·{topic}  {line}")); }
        (result.len()>1).then(||result.join("\n"))
    }
}

impl Journal {
    /// 先为当前问题、现场答复、私信、实际选择及读数留位置，再逐条取个人记录。
    /// 直接复用网关的估算和裁剪，不在超限时整本撤掉，也不为测长度发送试探请求。
    pub(super) fn fit(&self, ctx: &RoleContext<'_>, spec: &mut super::PromptSpec, input: &mut super::ContextInput) {
        use maingodspace_ai::{context::trim_context, prompt::protected_tokens, estimate_tokens};
        let budget = &ctx.state.constants.context;
        let mut fixed = protected_tokens(spec);
        let mut now = input.clone();
        now.public_messages.retain(|m| m.round == ctx.state.round);
        now.memories.clear();
        let older = input.public_messages.len() - now.public_messages.len();
        let mut current = trim_context(&now, budget, fixed);
        // 正常按时间展示。若本轮公开内容本身已经长到会挤掉本人原话，
        // 才单独保护这句。后续答复仍留在本人听到的公开记录中。
        if current.omitted_public > 0 && ctx.call_type == super::CallType::Action
            && crate::drama::case_play(ctx.state)
        {
            let label = super::dialogue::own_label(ctx);
            if let Some(i) = now.public_messages.iter().take(current.omitted_public)
                .position(|m| m.speaker == label)
            {
                let own = now.public_messages.remove(i);
                input.public_messages.remove(older + i);
                spec.visible_info.push_str(&format!("\n{}：{}", own.speaker, own.body));
                fixed = protected_tokens(spec);
                current = trim_context(&now, budget, fixed);
            }
        }
        // 与 trim_context 的省略说明和行间换行预留相同的余量。
        let reserve = 48 + now.public_messages.len() as u32;
        let space = if current.omitted_public > 0 { 0 } else {
            budget.input_token_limit.saturating_sub(current.estimated_tokens).saturating_sub(reserve)
        };
        if let Some(notes) = self.prompt(ctx, space as usize) {
            fixed += 2 + estimate_tokens(&notes);
            spec.visible_info.push('\n');
            spec.visible_info.push_str(&notes);
        }
        // 通用裁剪会优先删公开发言。当前轮仍容得下时，不让旧关系次数挤掉刚刚的问答。
        if !input.memories.is_empty() && trim_context(input, budget, fixed).omitted_public > older {
            input.memories.sort_by_key(|m| m.round);
            let mut skip = input.memories.len().saturating_sub(budget.memory_max_items as usize);
            loop {
                let mut probe = input.clone();
                probe.memories.drain(..skip);
                if probe.memories.is_empty() || trim_context(&probe, budget, fixed).omitted_public <= older {
                    input.memories = probe.memories;
                    break;
                }
                skip += 1;
            }
        }
    }
}
