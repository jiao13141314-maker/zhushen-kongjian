//! 在桌面和本人的小纸条上做推断。本地选手与外部模型都不能索引别人的 Pocket 或封存的 jobs。
use super::*;
use crate::ai_source::special::{RoleQuestion,dispatch};

pub(super) struct Menu<T> {
    pub seat: Seat,
    pub actions: Vec<(T,String)>,
    pub fallback: T,
}

impl Print {
    pub(super) fn possible(&self, i: Seat) -> bool {
        self.present.contains(&i)
            && self.odd == Some(self.badges[i]%2 == 0)
            && self.upper.is_none_or(|u| u == (self.badges[i]>=4))
            && !self.checks.contains(&(i,false))
            && !self.slips.as_ref().is_some_and(|x| x.iter().any(|&(actor,_)| actor==i))
            && self.recovered != Some(i)
    }
}

impl Pocket {
    pub(super) fn roll(&self,b:&Board,action:&str,i:Seat) -> i32 {
        (draw(self.salt,b.day,action,i)%100) as i32
    }

    // 袖子脏只排除清白说辞，不能分出正反闸。动过哪块牌按当时的工号复算。
    pub(super) fn suspicion(&self,b:&Board,me:Seat,j:Seat) -> i32 {
        let mut value=0;
        let mut trust=0;
        for r in &b.records {
            let saw= self.notes.iter().find_map(|&(day,job,oil)| {
                if day==r.day && job==Job::Watch(j) { oil } else { None }
            });
            if r.possible(j) && saw != Some(false) {
                let possible=r.present.iter().filter(|&&i|r.possible(i)).count();
                value+=match possible { 1=>110, 2=>23, _=>12 };
                if saw==Some(true) || r.checks.contains(&(j,true)) { value+=9; }
            } else if r.odd.is_some() && r.present.contains(&j) {
                value-=5;
            }
            for &(who,story) in &r.reports {
                let (about,oil)=story.claim(who);
                let verified=r.checks.iter().find(|x| x.0==about).map(|x|x.1);
                if who == j {
                    let known=verified.or_else(||self.notes.iter().find_map(|&(day,job,oil)| {
                        if day!=r.day {return None}
                        if me==about {Some(job.oily())}
                        else if job==Job::Watch(about) {oil} else {None}
                    }));
                    if known.is_some_and(|v| v!=oil) { value+=31; }
                    if let Some(slips)=&r.slips {
                        let actual=slips.iter().find(|(actor,_)|*actor==who).map(|x|x.1);
                        let stated=if let Story::Caller(k)=story { Some(k) } else { None };
                        if stated!=actual { value+=28; }
                        if actual==Some(me) {value+=9}
                    }
                }
                if who!=j && about==j && verified.is_none() && r.possible(j) {
                    let sway=if b.ticket==Some(who) && me==b.pin.lender+2 {16}
                        else if b.polls.iter().any(|x|x.day<r.day && x.votes[who]==Some(me)) {2}
                        else {6};
                    value+=if oil {sway} else {-sway};
                }
            }
            if r.recovered==Some(j) { trust+=9; }
        }
        for p in &b.polls {
            if p.votes[j]==Some(me) {value+=5;}
            if p.votes[j].is_some() && p.votes[j]==p.votes[me] {trust+=3;}
        }
        if b.pin.borrower==Some(j) {
            if b.pin.repaid {trust+=12;}
            if b.day>=2 && b.pin.holder==Some(j) {value+=if me==b.pin.lender {24} else {12};}
        }
        if me==b.pin.borrower.unwrap_or(usize::MAX) && j==b.pin.lender {trust+=7;}
        let cook=b.pin.lender+2;
        if let Some(buyer)=b.ticket.filter(|&i|i!=cook) {
            // 垫钱的买到一份人情，毁掉收据的要面对刚刚信过他的人。
            if (me==cook && buyer==j) || (me==buyer && j==cook) { trust+=17; }
            if j==buyer && b.disclosed==Some(false) {value+=if me==cook {28} else {9};}
            if me==b.pin.lender+3 && j==b.pin.lender+1 {value+=14;}
        }
        value-trust
    }

    pub(super) fn target(&self,b:&Board,me:Seat,options:&[Seat],task:&str) -> Seat {
        options.iter().copied().max_by_key(|&i| {
            let risk=self.suspicion(b,me,i);
            let jitter=if self.partner.is_some() {self.roll(b,task,i)/9}
                else {self.roll(b,task,i) * (125-i32::from(self.duty))/145};
            let vendetta=if self.partner.is_some() && b.pin.holder==Some(i) && b.pin.bent {15} else {0};
            let partner=if self.partner==Some(i) { -250 } else { 0 };
            // 同伙各自从已经公开的质询中借势。夜里则想先拖走不会被众人怀疑的活人，
            // 留下有嫌疑的人扛白天的票。保险销跟人走，不能白送一次挡灾。
            if self.partner.is_some() && task=="watch" {
                let pinned=b.pin.holder==Some(i) && !b.pin.bent;
                let clock=(b.seats[i].badge+b.seats.len()-b.debt)%b.seats.len();
                let threat=b.polls.last().is_some_and(|poll|poll.votes[i]==Some(me) || poll.votes[i]==self.partner);
                return -risk.clamp(-25,25)+jitter+partner+if pinned {-80} else {14*i32::from(threat)-clock as i32};
            }
            let trial=if self.partner.is_some() && b.trial.as_ref().is_some_and(|t|t.speaker==i) {14} else {0};
            risk+jitter+vendetta+partner+trial
        }).expect("nonempty legal menu")
    }

    pub(super) fn perspective(&self,b:&Board,i:Seat) -> String {
        let mut view=vec![format!("你是{}席{}，工牌{}号。",i+1,b.name(i),b.num(i))];
        if let Some(k)=b.seats[i].trade {
            view.push(lines::STAFF[k].1.into());
        }
        if let Some(j)=self.partner {
            view.push(format!("你是代班鬼，同伙是{}。要抢回升笼还阳。可以混在帮忙的人里，或用监工拖走活人。",b.name(j)));
        } else {
            view.push("你是救井人。要把井下十二人救上来。你不知道另两人的身份。".into());
        }
        for &(day,job,dirty) in &self.notes {
            let saw=match job {
                Job::Lift=>"扶正".into(),
                Job::Reverse=>"试图倒车".into(),
                Job::Call(j)=>format!("往夹里塞了{}当时的号",b.name(j)),
                Job::Watch(j)=>format!("看到{}袖子{}",b.name(j),if dirty==Some(true) {"有油"} else {"没油"}),
                Job::Fetch=>"去栅门后取销".into(),
            };
            view.push(format!("你在第{day}班{saw}。"));
        }
        view.join("\n")
    }
}

impl Board {
    pub(super) fn visible(&self) -> String {
        let mut lines=vec![
            "两名代班鬼相认。鬼占半数或断三齿，鬼赢。两鬼都出局或装销且扶正够格，救井人赢。先判鬼出局、再判半数、断齿、提笼。".to_string(),
            "每人每班只能干一件活。扶正与倒车沾油，其他活干净。谁都能塞点工条，监工只认票最多的号，没票就照欠班号抓，平票从欠班号顺数。".into(),
            format!("第{}班，欠班{}号。同票复投后还平，从{}席顺数。{}",self.day,self.debt+1,self.dial+1,self.status()),
        ];
        for (i,p) in self.seats.iter().enumerate() {
            lines.push(format!("{}席{}，{}号牌{}",i+1,p.name,p.badge+1,if p.alive{""}else{"，已出局"}));
        }
        if let Some(j)=self.pin.borrower {
            lines.push(format!("{}开头跟任红缨换过牌。{}",self.name(j),if self.pin.repaid {"双方已换回。"} else {"没换回。"}));
        }
        if let Some(j)=self.ticket {
            let action=match self.disclosed { Some(true)=>"翻开了底纸",Some(false)=>"擦掉了底稿",None=>"拿着票根" };
            let trade=if j==self.pin.lender+2 {"饭钱还没结"} else {"垫了高师傅的饭钱"};
            lines.push(format!("{}{}，{}。",self.name(j),trade,action));
        }
        for r in &self.records {
            let candidates=r.present.iter().copied().filter(|&i|r.possible(i)).map(|j|self.name(j)).collect::<Vec<_>>();
            let trace=if r.odd.is_some() {
                format!("依当时号牌和已经验过的证物，倒车人可能是{}",candidates.join("、"))
            } else {"没有倒车印".into()};
            let mark=match r.odd {Some(true)=>"单号",Some(false)=>"双号",None=>"无印"};
            lines.push(format!("第{}班，{}被点工，倒车闸{mark}，{trace}。",r.day,self.name(r.called)));
            if let Some(slips)=&r.slips {
                for &(who,target) in slips {
                    lines.push(format!("已晒出{}填了{}的号。",self.name(who),self.name(target)));
                }
            }
            for &(j,oil) in &r.checks {
                lines.push(format!("验过{}袖口，{}。",self.name(j),lines::oil(oil)));
            }
            if r.day==self.day || r.day+1==self.day {
                for &(who,story) in &r.reports {
                    lines.push(format!("{}自称{}。",self.name(who),lines::short(self,story)));
                }
            }
        }
        for p in self.polls.iter().rev().take(2).rev() {
            let votes=p.votes.iter().enumerate().filter_map(|(i,j)|
                j.map(|k|format!("{}投{}",self.name(i),self.name(k)))).collect::<Vec<_>>();
            lines.push(format!("第{}班{}，{}。",p.day,if p.runoff{"复投"}else{"投票"},votes.join("、")));
        }
        lines.push(self.headline.clone());
        for &i in &self.order {
            if let Some(line)=&self.seats[i].speech { lines.push(format!("{}说「{line}」",self.name(i))); }
        }
        lines.join("\n")
    }
}

impl Lift {
    /// 当轮所有选项先生成，再同时密封。不能把已收到的回复拼入后一个人的输入。
    pub(super) fn choose<T:Copy>(
        &self,s:&mut EngineState,live:&mut Live<'_>,source:Option<&mut dyn DecisionSource>,
        stage:&str,task:&str,menus:Vec<Menu<T>>,
    ) -> Vec<(Seat,T)> {
        let b=&self.public;
        let mut picks=std::collections::BTreeMap::new();
        if let Some(src)=source.filter(|src|src.has_role_choices()) {
            let public=b.visible();
            let questions=menus.iter().filter(|m|m.actions.len()>1).map(|m| {
                let own=self.pockets[m.seat].perspective(b,m.seat);
                let options=m.actions.iter().map(|(_,option)|option.clone()).collect::<Vec<_>>();
                RoleQuestion::new(s,&b.seats[m.seat].id,stage,&format!("{public}\n{own}\n{task}"),&options)
            }).collect();
            picks=dispatch(s,live.events,src,questions);
        }
        menus.into_iter().map(|m| {
            let action=picks.get(&b.seats[m.seat].id).and_then(|&k|m.actions.get(k)).map(|a|a.0)
                .unwrap_or(m.fallback);
            (m.seat,action)
        }).collect()
    }
}
