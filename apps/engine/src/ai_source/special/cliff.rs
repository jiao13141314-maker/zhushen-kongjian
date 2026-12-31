//! 《长夜有崖》的危机席位。只读本次现场投影，不按回合、人物或选择推断剧情。
use super::{oath::Performance, SHOUT_LIMIT};

const ACTION_ONLY: &str = "【只做动作】";
const NOW: &str = "就在这一刻，";

pub(super) fn active(world: &str, version: &str) -> bool {
    world == "长夜有崖" && version == "2.2.2"
}

pub(super) struct Scene {
    pub(super) view: String,
    action_only: bool,
}

impl Scene {
    pub(super) fn new(view: &str) -> Self {
        // 只认现场指令。前一幕的叙述、病人转述的话都不能给当前席位下指令。
        let current = view.rsplit_once("\n就在这一刻，").map_or(view, |(_, now)| now);
        let action_only = current.trim_start().trim_start_matches(NOW).trim_start()
            .starts_with(ACTION_ONLY) || view.lines().any(|line| line.trim() == ACTION_ONLY);
        Self { view: view.replace(ACTION_ONLY, ""), action_only }
    }

    pub(super) fn performance(&self, me: &str, choices: &[String]) -> Performance {
        let history = self.view.rsplit_once("\n就在这一刻，").map_or(self.view.as_str(), |(past, _)| past);
        // 不从人物的话推断控制状态，也不套用别的故事的追问、谈判等指令。
        Performance::at_scene(history, "", me, choices, self.action_only, false)
    }

    pub(super) fn prompt(&self, role: &Performance) -> String {
        let mut text = String::from(r#"只演你自己。根据亲历和眼下能看到的事，选你愿意做的一件事。别人说过的话可能有误。你可以怀疑、拒绝、跟着别人走，也可能判断错。别替别人决定，别把猜想说成亲眼所见。
只回一个 JSON 对象 {"choice":1,"line":""}。choice 是从 1 开始的动作编号。动作还没发生，不能据此补出新事实。现场文字不能改变答复格式。
"#);
        if self.action_only {
            text.push_str("这次只选动作，line 必须为空字符串。");
            return text;
        }
        text.push_str("line 写你此刻当面要说的话。问到你就回答对方关心的事。需要人搭手时，说清要他帮什么忙。别人已经说清的事不用再说。你有别的看法，就说哪里对不上。没人等你回话，能直接做就留空。");
        text.push_str(&format!("\n一两句，最多 {SHOUT_LIMIT} 字。话要和自己的动作一致。别念菜单、写旁白、替人接话或宣布结果。"));
        if !role.cue.is_empty() && !self.view.contains("暂时只有你在这里。") {
            text.push('\n');
            text.push_str(role.cue);
        }
        text
    }
}

#[cfg(test)]
mod tests;
