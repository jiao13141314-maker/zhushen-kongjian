//! 竞技只读取上拍公开的战况。一次冻结全部席位，按相同的合法菜单解释返回编号。
use super::{EngineState, EventBuilder, Match, Play};
use crate::ai_source::special::{dispatch, RoleQuestion};
use crate::command::DecisionSource;
use std::collections::BTreeMap;

pub(super) type Orders = BTreeMap<usize, Play>;

impl Match {
    fn public_board(&self, field: &str) -> String {
        let mut board = vec![format!("当前场地为{field}。先拿到{}分或坚持到最后即胜。第六轮起场地收缩。",
            self.goal)];
        if let Some(note) = &self.outside.notice {
            board.push(format!("场外公开消息「{}」{}", note.title, note.detail));
        }
        for (i,p) in self.players.iter().enumerate() {
            board.push(format!("{}席 {}{}，护甲余量{}，护盾{}，积分{}。上次{}。{}",
                i+1, p.team, p.name, p.hp, p.shield, p.score, if p.action.is_empty() { "尚未出手" } else { &p.action },
                if p.speech.is_empty() { String::new() } else { format!("说过「{}」",p.speech) }));
        }
        board.join("\n")
    }

    fn menu(&self, i: usize) -> Vec<(Play,String)> {
        let teams = self.mode == "teams";
        let mut choices = if teams {
            vec![(Play::Take,"取灯，未被打断得两分".into()),(Play::Guard,"护送，保护自己与护甲最薄的队友，得一分".into())]
        } else {
            vec![(Play::Take,"拾星，未被打断得两分".into()),(Play::Guard,"固守，防御并得一分".into())]
        };
        let strike = if teams { "截击" } else { "突袭" };
        for (j,p) in self.players.iter().enumerate().filter(|(j,p)| p.hp>0 && !self.same_side(i,*j)) {
            choices.push((Play::Strike(j),format!("{strike}{}席{}，破防可打断对方并得一分", j+1, p.name)));
        }
        choices
    }

    pub(super) fn orders(
        &self, state:&mut EngineState, events:&mut EventBuilder, source:&mut dyn DecisionSource, field:&str,
    ) -> Orders {
        let board = self.public_board(field);
        let mut menus = Vec::new();
        let mut questions = Vec::new();
        for (i,p) in self.players.iter().enumerate().filter(|(_,p)| p.hp>0) {
            let task = if self.mode=="teams" { "按全队积分争灯，队友可以互相掩护" }
                else { "独自争星，其他人都是对手" };
            let habit = match p.aggression {
                2.. => "你敢抢先出手", ..=-1 => "你爱留条退路", _ => "你愿先看清局面",
            };
            let view = format!("{board}\n你是{}席{}{}，{habit}。{task}。大家同时行动，谁也不知道别人的下一招。",
                i+1,p.team,p.name);
            let menu = self.menu(i);
            let labels = menu.iter().map(|(_,label)|label.clone()).collect::<Vec<_>>();
            questions.push(RoleQuestion::new(state,&p.id,"arena",&view,&labels));
            menus.push((i,menu));
        }
        let picks = dispatch(state,events,source,questions);
        menus.into_iter().filter_map(|(i,menu)| {
            let play = menu.get(*picks.get(&self.players[i].id)?)?.0;
            Some((i,play))
        }).collect()
    }
}
