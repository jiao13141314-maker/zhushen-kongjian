//! 剧中人只从当前已知事实选择一句公开台词。证词可以是假话，永远不作为动作效果。
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{keeper::condition_holds, state::EngineState};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Speaker {
    pub name: String,
    /// 当场明确叫出的称呼。没有点名就不猜收话人。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    pub line: String,
    #[serde(default)]
    pub replies: Vec<Reply>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reply {
    pub when: Vec<String>,
    pub line: String,
}

impl Speaker {
    pub fn valid(&self) -> bool {
        !self.name.trim().is_empty() && !self.line.trim().is_empty()
            && self.to.as_ref().is_none_or(|name| !name.trim().is_empty() && name != &self.name)
            && self.aliases.iter().all(|name| !name.trim().is_empty())
            && self.replies.iter().all(|r| !r.when.is_empty() && !r.line.trim().is_empty()
                && r.when.iter().all(|s| !s.trim().is_empty()))
    }

    /// 剧本将最具体的条件放在前面。只取第一条命中的回答，避免同一人当场改口两次。
    pub(crate) fn line_at(&self, state: &EngineState) -> &str {
        self.replies.iter()
            .find(|r| r.when.iter().all(|c| condition_holds(state, c)))
            .map_or(&self.line, |r| &r.line)
    }

    /// 普通文字直播读完整旁白，带头像的直播可另取人物名与台词。绝不公开未命中的回答。
    pub fn speak(&self, state: &EngineState, payload: &mut Value) {
        let line = self.line_at(state);
        let scene = payload["narration"].as_str().unwrap_or("");
        if !scene.contains(line) {
            payload["narration"] = Value::String(format!("{scene}\n{}：“{line}”", self.name));
        }
        payload["npc_name"] = Value::String(self.name.clone());
        if let Some(who) = super::script(state).and_then(|b| b.witnesses.get(&self.name)) {
            payload["npc_seat"] = Value::String(who.seat.clone());
        }
        payload["npc_line"] = Value::String(line.to_owned());
        if let Some(to) = &self.to { payload["npc_to"] = Value::String(to.clone()); }
    }
}
