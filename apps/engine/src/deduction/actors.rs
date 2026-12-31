//! 主持先封住未公开的信息，再给每人一份只含本席手记的选择单。
//! 不把 Case、Night、身份表、主神的操作、随机种子或其他席位的请求传给决策源。
use super::{voices, Claim, ClaimKind as K, EngineState, Live, Mind, Role, Seat, Table};
use crate::{ai_source::special::{RoleQuestion, dispatch}, command::DecisionSource};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Orders {
    pub(super) targets: BTreeMap<Seat,Seat>,
    pub(super) statements: BTreeMap<Seat,Claim>,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Task { Night, Statement, Hearing, Vote, Runoff }

impl Task {
    fn prompt(self) -> (&'static str,&'static str) {
        match self {
            Self::Night => ("fog_night","灯熄了，按自己的职责选择今夜的行动。所有人在天亮前各自封存决定。"),
            Self::Statement => ("fog_statement","你要把哪一件事说给全厅听？别人也可能冒认验音师。"),
            Self::Hearing => ("fog_hearing","提名最值得当庭质询的一席。若被点到，你会先答对方，再说你最怀疑谁。"),
            Self::Vote => ("fog_vote","独立封票，选择要放逐的一席。所有选票将在大家写完后一起公开。"),
            Self::Runoff => ("fog_runoff","根据公开的同票申辩重投，只能在同票席中选一人。再平按天明宣布的顺序决定。"),
        }
    }
}

#[derive(Clone, Copy)]
enum Choice { Point(Seat), Say(Claim) }
type Menu = Vec<(Choice,String)>;

fn finding(k:K) -> &'static str {
    match k {
        K::Dark=>"验为剪声方", K::Clear=>"验为守钟方", K::Steps=>"听见脚步", K::Quiet=>"没听见脚步",
        K::Doubt=>"怀疑", K::Support=>"担保", K::Question=>"质询", K::Rebuttal=>"答辩时指向",
    }
}

impl Table {
    fn bulletin(&self,task:Task)->String {
        let mut lines=vec![
            "两名剪声人达到在席人数的一半就赢，守钟方要逐出两人。验音、掌灯、动剪都可能留下脚步。夜袭只针对守钟方。".to_string(),
            format!("现在是第{}{}。",self.day+u32::from(task==Task::Night),
                if task==Task::Night{"夜"}else{"日"}),
        ];
        for (seat,p) in self.seats.iter().enumerate() {
            let status=if p.alive {"在席"} else {"已离席"};
            let revealed=p.shown.map_or(String::new(),|role|format!("，已公开为{}",role.name()));
            lines.push(format!("{}席 {} {status}{revealed}",seat+1,p.name));
        }
        if self.day>0 && task!=Task::Night {
            lines.push(format!("今天如需再平裁决，从{}席顺时针开始。",self.name(self.dial)));
        }
        if !self.resonance.is_empty() {
            lines.push(format!("首夜动剪的人在{}当中。",self.names(&self.resonance)));
        }
        for &i in &self.attacked { lines.push(format!("{}曾被夜袭。",self.name(i))) }
        for x in &self.traces {
            let check=match x.authentic {Some(true)=>"真迹",Some(false)=>"拓印栽赃",None=>"未经复核"};
            lines.push(format!("第{}夜，{}的铃纹，{check}。",x.day,self.name(x.seat)));
        }
        for c in &self.claims {
            if c.day+1<self.day && !c.kind.scan() { continue }
            let status=match c.verified {Some(true)=>"，复核吻合",Some(false)=>"，复核不符",None=>""};
            lines.push(format!("第{}日，{}对{}{}{}。",c.day,self.name(c.actor),self.name(c.about),finding(c.kind),status));
        }
        for poll in self.polls.iter().rev().take(3).rev() {
            let votes=poll.votes.iter().enumerate().filter_map(|(i,x)|
                x.map(|j|format!("{}投{}",self.name(i),self.name(j)))).collect::<Vec<_>>();
            lines.push(format!("第{}日{}，{}。",poll.day,if poll.runoff{"复投"}else{"唱票"},votes.join("、")));
        }
        for &seat in &self.speech_order {
            if let Some(words)=&self.seats[seat].speech {
                lines.push(format!("{}说「{}」",self.name(seat),words));
            }
        }
        lines.join("\n")
    }
}

impl Mind {
    fn own_view(&self,t:&Table,i:Seat)->String {
        let mut notes=vec![format!("你是{}席{}，你拿到的身份是{}。",i+1,t.name(i),self.role.name())];
        if t.seats[i].npc {
            notes.push(format!("你入席时说过「{}」",voices::arrival(self.profile.voice)));
        }
        if let Some(j)=self.partner {
            notes.push(format!("你的同伙是{}。只认识彼此。两人各自提议，全夜最多剪一席。",t.name(j)));
        }
        if let Some(j)=self.last_ward {
            notes.push(format!("你上夜守了{}，今晚要换人。",t.name(j)));
        }
        for n in &self.notes {
            notes.push(format!("仅你知道的第{}夜手记，{}，{}。",n.day,t.name(n.about),finding(n.finding)));
        }
        notes.join("\n")
    }

    fn choices(&self,t:&Table,i:Seat,task:Task,candidates:&[Seat])->Menu {
        let mut choices=Menu::new();
        let say=|about,kind| Choice::Say(Claim { day:t.day, actor:i, about, kind, verified:None });
        if task==Task::Statement {
            if let Some(n)=self.notes.iter().rev().find(|n| n.day==t.day && t.seats[n.about].alive) {
                choices.push((say(n.about,n.finding),format!("说出本人手记，{}，{}",t.name(n.about),finding(n.finding))));
            }
        }
        for j in t.living() {
            let name=t.name(j);
            let verb=match task {
                Task::Night => match self.role {
                    Role::Cutter if j!=i && Some(j)!=self.partner=>"提议袭击",
                    Role::Lamplighter if Some(j)!=self.last_ward && t.established(j)!=Some(true)=>"守护",
                    Role::Auditor if j!=i && t.established(j).is_none()
                        && !self.notes.iter().any(|n|n.about==j)=>"验明阵营",
                    Role::Witness if j!=i && t.established(j).is_none()=>"听脚步",
                    _=>continue,
                },
                _ if i==j=>continue,
                Task::Statement=>{
                    choices.push((say(j,K::Doubt),format!("公开怀疑{name}")));
                    choices.push((say(j,K::Support),format!("替{name}担保")));
                    if let Some(ally)=self.partner {
                        if t.established(j).is_none() && !t.claims.iter().any(|c|
                            c.actor==i && c.about==j && c.kind.scan())
                        {
                            let lie=if j==ally {K::Clear}else{K::Dark};
                            choices.push((say(j,lie),format!("冒认验音师，声称将{name}{}",finding(lie))));
                        }
                    }
                    continue
                }
                Task::Hearing=>"当庭质疑",
                Task::Vote | Task::Runoff if candidates.contains(&j)=>"投给",
                _=>continue,
            };
            choices.push((Choice::Point(j),format!("{verb}{}席{name}",j+1)));
        }
        choices
    }
}

pub(super) fn decide(
    state:&mut EngineState, live:&mut Live<'_>, source:Option<&mut dyn DecisionSource>,
    t:&Table, minds:&[Mind], task:Task, candidates:&[Seat],
) -> Orders {
    let mut orders=Orders::default();
    let Some(src)=source.filter(|s|s.has_role_choices()) else { return orders };
    let (stage,goal)=task.prompt();
    let mut questions=Vec::new();
    let mut menus=Vec::new();
    let board=t.bulletin(task);
    for i in t.living() {
        if task==Task::Runoff && candidates.len()<t.living().count() && candidates.contains(&i) {continue}
        let menu=minds[i].choices(t,i,task,candidates);
        if menu.is_empty() {continue}
        let view=format!("{board}\n{}\n{goal}",minds[i].own_view(t,i));
        let options=menu.iter().map(|(_,s)|s.clone()).collect::<Vec<_>>();
        questions.push(RoleQuestion::new(state,&t.seats[i].id,stage,&view,&options));
        menus.push((i,menu));
    }
    let picks=dispatch(state,live.events,src,questions);
    for (i,menu) in menus {
        let Some((pick,_))=picks.get(&t.seats[i].id).and_then(|&k|menu.get(k)) else {continue};
        match *pick {
            Choice::Point(j)=>{orders.targets.insert(i,j);}
            Choice::Say(c)=>{orders.statements.insert(i,c);}
        }
    }
    orders
}
