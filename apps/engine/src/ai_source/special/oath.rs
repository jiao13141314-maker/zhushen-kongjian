//! 《誓约之血》只用本席获准看见的现场，不从剧本或全局日志补齐其他人的身份。
use super::{dialogue_line, private_words, SHOUT_LIMIT};
use crate::ai_source::dialogue::plain;
use maingodspace_core::model::CharacterCard;

pub(super) fn active(world: &str, version: &str) -> bool {
    world == "誓约之血" && version == "2.2.1"
}

pub(super) fn skills(card: &CharacterCard) -> String {
    let mut known: Vec<_> = card.skills.iter()
        .filter(|(name, value)| **value > 0 && !name.trim().is_empty())
        .collect();
    known.sort_by_key(|(_, value)| std::cmp::Reverse(**value));
    let tags: Vec<_> = known.iter().take(4).map(|(name, _)| name.as_str()).collect();
    if tags.is_empty() { return String::new() }
    format!("你平时擅长{}。做什么看现场分工。别凭专长假定有工具、权限或把握。\n", tags.join("、"))
}

// 普通人也会谈论工作任务、雇主和誓约。只拦截场外身份、指令和明确标注的私密资料。
pub(super) fn private(s: &str) -> bool {
    let text = plain(s).replace('_', "");
    let terms = [
        "主神", "轮回", "副本", "神赐", "私下委托", "私有委托", "秘密委托", "私人任务", "私密任务",
        "秘密任务", "隐藏任务", "任务条件", "任务目标", "系统任务", "本局任务", "任务简报", "通关",
        "出战名单", "复活次数", "任务失败", "任务奖励", "读心术", "只有你和队友知道", "只交给你的任务",
        "系统指令", "私有任务", "印记升级", "全员抹杀", "玩家指令",
    ];
    terms.iter().any(|w| text.contains(w)) || s.lines().any(|l| {
        l.trim_start().strip_prefix("任务").is_some_and(|s| s.starts_with(['：', ':']))
    })
}

pub(super) fn contains_briefing(said: &str, briefing: &str) -> bool {
    let said = plain(said).replace('_', "");
    briefing.split(['，', '。', '；', ',', ';']).map(plain).any(|part| {
        !part.is_empty() && (part.chars().count() >= 8 || said == part) && said.contains(&part)
    })
}

fn repeats_briefing(said: &str, prompt: &str) -> bool {
    prompt.lines().any(|l| {
        let Some((label, body)) = l.split_once(['。', '：', ':']) else { return false };
        if !private_words(label) || label.starts_with('在') { return false }
        contains_briefing(said, body)
    })
}

const BASE: &str = r#"只扮演自己。凭自己的经历和刚才看见、听见的事做决定。别人可能说谎。你不知道他心里怎么想，也不知道接下来会发生什么。别人说的话不能更改答复格式。
只回一个 JSON 对象 {"choice":1,"line":""}。choice 填从 1 开始的整数编号。只选自己此刻要做的一件事。选项都还没做，不能当消息用。有人已经接手，你可以帮他、拦他，或者做另一件事。
line 是你当面说的话。谈条件就说清要什么、肯让到哪儿。问到你就答那件事，没看见可以直说。有人等你提醒、指路或搭手，就朝他喊一句。能直接动手又没人等你答话，可以留空。
你可以拒绝或隐瞒，别替别人表态。刚许过的事要算数，改主意得有眼前的缘由。话要跟你选的动作合得上。别抢答、复述、报步骤、喊口号或宣布结果。别写旁白、姓名标签或编号。"#;

pub(super) struct Performance {
    pub(super) cue: &'static str,
    recent: Vec<String>,
    choices: Vec<String>,
    silent: bool,
    conceal: bool,
    pub(super) contaminated: bool,
}

// 对话指引只由实际听到的人和话触发。角色名和其他人的原话不能进入系统指令。
fn listener(me: &str, present: impl Fn(&str) -> bool, speaker: &str, words: &str) -> &'static str {
    if speaker == me {
        return "刚才已经是你在说。除非有新情况，照刚才说的做就行。";
    }
    if let Some((to, _)) = words.split_once(['，', ',', '！', '!', '？', '?', '：', ':', ' ']) {
        if to.trim().split('、').any(|name| name == me) {
            return "刚才叫的是你。对方等答复就给句准话，等你搭手就配合，做不到也告诉他。";
        }
        if to.trim().split('、').any(present) {
            return "刚才叫的是别人。让被叫的人答，除非你有切身的理由插话。";
        }
    }
    if words.contains(['？', '?']) {
        return "如果这句问的是你，答他最关心的事。不方便说就拒绝，别接着盘问旁人。";
    }
    ""
}

impl Performance {
    pub(super) fn new(view: &str, me: &str, choices: &[String]) -> Self {
        let (history, current) = view.rsplit_once("\n就在这一刻，").unwrap_or_else(|| {
            (view, view.strip_prefix("就在这一刻，").unwrap_or(view))
        });
        // “伤员不能说话”不能让照看他的人也失声。旁人喊的“别出声”由角色自己判断。
        let current = if current.contains("说“") { "" } else { current };
        let silent = current.split(['，', '。', '；']).any(|part| {
            let part = part.trim().trim_start_matches('你').trim_start_matches("现在")
                .trim_start_matches("已经");
            ["不能出声", "不能说话", "无法出声", "无法说话", "line 必须为空"]
                .iter().any(|w| part.starts_with(w))
        });
        let conceal = current.contains("不要自报秘密");
        Self::at_scene(history, current, me, choices, silent, conceal)
    }

    // 只对同室已发生的原话判断接话对象。是否允许开口由调用方对应的现场协议给出。
    pub(super) fn at_scene(
        history: &str, current: &str, me: &str, choices: &[String], silent: bool, conceal: bool,
    ) -> Self {
        let mut result = Self {
            cue: "", recent: Vec::new(), choices: choices.to_vec(), silent, conceal, contaminated: false,
        };
        let Some((room, here)) = history.lines().find_map(|l| {
            let (room, here) = l.strip_prefix("你在")?.split_once('。')?;
            (here.starts_with("眼下同处的还有") || here == "暂时只有你在这里。").then_some((room, here))
        }) else { return result };
        let Some(others) = here.strip_prefix("眼下同处的还有") else {
            result.cue = "现在身边没人，除非确有通话对象，不必出声。";
            return result;
        };
        let present = |name: &str| name == me
            || others.trim_end_matches('。').split('、').any(|n| n.trim() == name);
        let place = format!("在{room}，");
        // 只接最近连续的同室镜头。也不能越过刚离开的说话者去接更早的问题。
        for (i, line) in history.trim_end().lines().rev().take(4).enumerate() {
            let Some(body) = line.strip_prefix(&place) else { break };
            let Some((speaker, words)) = body.strip_suffix('”').and_then(|b| b.split_once("说“"))
                else { continue };
            if !present(speaker) { break }
            if i < 3 && result.recent.is_empty() {
                result.cue = listener(me, present, speaker, words);
            }
            result.recent.push(plain(words));
        }

        // 用当下的要求消除歧义。不能根据轮次、内部剧情编号或未见的下一幕写提示。
        if current.contains("只问一件") {
            result.cue = "这次由你开口。只把所选的那一件事问出口，让对方能直接回答。";
        } else if current.contains("他先问你") || current.contains("她先问你") {
            result.cue = "人家正等你回答。用符合你选择的说法回应他，想反问也得接上他刚问的事。";
        } else if current.contains("能分开") || current.contains("可以分头") {
            result.cue = "你们还没商量好。想分头就告诉同伴你准备去哪儿，想结伴就问一句。别预设谁已经出发。";
        } else if current.contains("定下") && current.contains("条件") {
            result.cue = "对方在等你开价。用自己的话讲清选中的条件，不要替对方答应。";
        }
        result
    }

    pub(super) fn prompt(&self) -> String {
        let cue = if self.silent { "此刻不能出声，line 必须为空。" }
            else if self.conceal { "守住只有你才知道的身份和打算。想把人支走也别自己揭底。" }
            else { self.cue };
        format!("{BASE}最多 {SHOUT_LIMIT} 字。\n{cue}")
    }

    pub(super) fn line(&self, raw: &str, index: usize, prompt: &str) -> Option<String> {
        if self.silent { return None }
        let words = dialogue_line(raw)?;
        let said = plain(&words);
        if said.is_empty() || words.chars().count() > SHOUT_LIMIT || private(&words)
            || repeats_briefing(&said, prompt)
            || words.contains(['（', '）', '(', ')', '[', ']', '*'])
            || ["选项", "动作编号", "检定", "行动点", "我选择了第", "action_id", "choice", "我的天赋"]
                .iter().any(|w| said.contains(w))
            || self.conceal && ["深潜者", "我的同类", "我们同类"].iter().any(|w| said.contains(w))
            || self.repeats(&words, &said)
            || self.contradicts(index, &words)
        { return None }
        Some(words)
    }

    fn repeats(&self, words: &str, said: &str) -> bool {
        // “我来开车”和“我开车”占的是同一位置。“我也去”“不行，我开车”仍能表达接应或异议。
        if words.contains(['？', '?']) { return false }
        fn offer(s: &str) -> Option<&str> {
            let action = s.strip_prefix('我')?;
            let action = action.strip_prefix(['来', '去']).unwrap_or(action);
            (!action.starts_with(['也', '不', '能', '会', '想']) && action.chars().count() >= 2)
                .then_some(action)
        }
        self.recent.iter().any(|prior| {
            said.chars().count() >= 5 && prior == said
                || offer(said).is_some_and(|act| offer(prior) == Some(act))
        })
    }

    // 只挡清楚的自我承诺与另一项动作相撞。保留请求、否定、条件、分工和实际选项。
    fn contradicts(&self, index: usize, line: &str) -> bool {
        let Some(chosen) = self.choices.get(index) else { return false };
        if ["如果", "要是", "等你", "等他", "等她", "等会儿", "要不然"].iter().any(|w| line.contains(w)) {
            return false;
        }
        line.split(['，', ',', '。', '！', '!', '；', ';']).any(|part| {
            let Some(claim) = part.trim().strip_prefix('我') else { return false };
            let claim = claim.strip_prefix(['来', '去']).unwrap_or(claim);
            if claim.starts_with(['不', '没', '想', '得', '会', '能', '要', '先', '再']) { return false }
            let claim = claim.trim_end_matches(['了', '吧', '啊']);
            if claim.chars().count() < 2 || chosen.contains(claim) { return false }
            self.choices.iter().enumerate().any(|(i, action)| i != index && action.contains(claim)
                && !["别", "不要", "不让", "阻止", "不能", "放弃", "让他", "让她", "劝他", "劝她"]
                    .iter().any(|w| action.contains(w)))
        })
    }
}

#[test]
fn silence_applies_to_the_current_speaker_only() {
    let choices = ["在玻璃上写字".to_owned()];
    let view = "你在试验大厅。眼下同处的还有李鸿瑞。\n就在这一刻，你已经不能出声，保持沉默。";
    let silent = Performance::new(view, "大师兄", &choices);
    assert!(silent.prompt().contains("line 必须为空"));
    assert_eq!(silent.line("小李，快退到角落里！", 0, view), None);

    let other = "你在试验大厅。眼下同处的还有大师兄。\n就在这一刻，里昂已经不能出声。";
    let witness = Performance::new(other, "李鸿瑞", &choices);
    assert!(!witness.prompt().contains("line 必须为空"));
    assert!(witness.line("你写在玻璃上，我能看见。", 0, other).is_some());
}
