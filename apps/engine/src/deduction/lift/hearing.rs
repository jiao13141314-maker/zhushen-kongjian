use super::{choices::Menu, lines::Defense, *};

impl Pocket {
    fn report_menu(&self,b:&Board,i:Seat) -> Menu<Story> {
        let (_,job,seen)=*self.notes.last().expect("already on shift");
        let honest=match job {
            Job::Lift | Job::Reverse=>Story::Lever,
            Job::Watch(j) if b.seats[j].alive=>Story::Saw(j,seen==Some(true)),
            Job::Watch(_)=>Story::Clean,
            Job::Call(j)=>Story::Caller(j),
            Job::Fetch=>Story::Salvage,
        };
        let mut actions=vec![(honest,format!("说自己{}",lines::short(b,honest)))];
        let mut add=|st:Story| {
            if st!=honest { actions.push((st,format!("改口说自己{}",lines::short(b,st)))); }
        };
        add(Story::Clean);
        add(Story::Lever);
        let mut fallback=honest;
        let r=b.records.last().unwrap();
        if let Some(mate)=self.partner {
            let others=b.living().filter(|&j|j!=i).collect::<Vec<_>>();
            let victim=self.target(b,i,&others,"frame");
            for &j in &others {
                add(Story::Saw(j,true));
                add(Story::Saw(j,false));
            }
            if self.roll(b,"lie",i)<(if job==Job::Reverse {17} else {66}) && r.slips.is_none() {
                fallback=if b.seats[mate].alive && r.possible(mate) && self.roll(b,"cover",i)<44 {
                    Story::Saw(mate,false)
                } else {Story::Saw(victim,true)};
            }
        } else if matches!(job,Job::Call(_)) && r.slips.is_none() && self.roll(b,"cover",i)>i32::from(self.duty) {
            // 活人也会瞒下自己填了谁的号。验出干净袖口，仍不能洗清写条的事。
            fallback=Story::Clean;
        } else if let Story::Saw(j,yes)=honest {
            add(Story::Saw(j,!yes));
            if yes && b.pin.borrower==Some(i) && j==b.pin.lender && !b.pin.repaid
                && self.roll(b,"protect",i)>i32::from(self.duty) {fallback=Story::Saw(j,false)}
        }
        Menu {seat:i,actions,fallback}
    }
}

impl Lift {
    pub(super) fn claims(&mut self,s:&mut EngineState,live:&mut Live<'_>,src:Option<&mut dyn DecisionSource>) {
        self.expose(s,live);
        let b=&self.public;
        let menus=b.living().map(|i|self.pockets[i].report_menu(b,i)).collect();
        let mut stories=self.choose(s,live,src,"fog_statement","报一件事。票前能用白纸验真伪。想保住谁，也得考虑代价。",menus);
        let b=&mut self.public;
        stories.sort_by_key(|&(i,_)| b.rank(i));
        b.caption(live,"对口供",format!("从{}席开口。每人只够干一件活，谁去写条，就不可能同时在绞车旁。{}",b.dial+1,b.status()));
        for &(i,st) in &stories {
            let text=lines::testimony(b,i,st);
            let target=match st {Story::Saw(j,_)=>Some(j),_=>None};
            let (text,target)=if let Some(j)=b.seats.iter().position(|p|p.speech.as_ref()==Some(&text)) {
                (format!("{}，咱俩说到一块儿了。我也{}。",b.name(j),lines::short(b,st)),Some(j))
            } else { (text,target) };
            b.say(live,i,"statement",target,text);
        }
        b.records.last_mut().unwrap().reports=stories;
        self.next=Stage::Question;
    }

    pub(super) fn question(&mut self,s:&mut EngineState,live:&mut Live<'_>,src:Option<&mut dyn DecisionSource>) -> Result<(),String> {
        self.expose(s,live);
        let b=&self.public;
        let reports=&b.records.last().ok_or("尚无口供")?.reports;
        let menus=b.living().map(|i| {
            let p=&self.pockets[i];
            let candidates=reports.iter().filter(|(who,_)|*who!=i).collect::<Vec<_>>();
            let actions=candidates.iter().map(|&&(j,st)|
                (j,format!("问{}。验{}的袖子",b.name(j),b.name(st.claim(j).0)))).collect();
            let fallback=candidates.iter().copied().max_by_key(|&&(j,st)| {
                let (subject,said)=st.claim(j);
                let (_,job,note)=*p.notes.last().unwrap();
                let saw=if i==subject {Some(job.oily())} else if job==Job::Watch(subject) {note} else {None};
                let disputed=reports.iter().any(|&(k,v)| k!=j && v.claim(k)==(subject,!said));
                let truth=if saw.is_some_and(|v|v!=said) {55} else if disputed {18} else {0};
                let partner=if p.partner==Some(j) {-70} else {0};
                p.suspicion(b,i,j)+truth+partner+p.roll(b,"ask",j)/4
            }).unwrap().0;
            Menu {seat:i,actions,fallback}
        }).collect();
        let asks=self.choose(s,live,src,"fog_hearing","提一个想当面核实的问题。选中最多的口供，直接验它涉及的那只袖子。",menus);
        let mut count=vec![0usize;b.seats.len()];
        for &(_,j) in &asks { count[j]+=1; }
        let (asker,speaker)=asks.into_iter().min_by_key(|&(i,j)|(std::cmp::Reverse(count[j]),b.rank(i))).ok_or("没有在席证人")?;
        let story=reports.iter().find(|(j,_)|*j==speaker).ok_or("口供缺失")?.1;
        let (target,claim)=story.claim(speaker);
        let line=lines::question(b,asker,speaker,story);
        let b=&mut self.public;
        b.caption(live,"压袖口",format!("{}人要求核对{}的说法。把白纸一折，两只袖子各按一边。",count[speaker],b.name(speaker)));
        let event=b.say(live,asker,"question",Some(speaker),line.clone());
        let actual=self.jobs[target].ok_or("没有可验的袖口")?.oily();
        b.records.last_mut().unwrap().checks.push((target,actual));
        let proof=format!("{}的袖口{}。{}",b.name(target),lines::oil(actual),
            if claim==actual {"这一句对得上。"} else {"这跟刚才那句话对不上。"});
        live.announce("验油纸",&proof);
        b.headline=proof;
        b.trial=Some(Trial {asker,speaker,target,claim,actual,question:line,event,counter:None});
        evidence(s,live,"验油纸");
        self.next=Stage::Answer;
        Ok(())
    }

    pub(super) fn answer(&mut self,s:&mut EngineState,live:&mut Live<'_>,src:Option<&mut dyn DecisionSource>) -> Result<(),String> {
        self.expose(s,live);
        let b=&self.public;
        let t=b.trial.as_ref().ok_or("缺少原问题")?;
        let i=t.speaker;
        let p=&self.pockets[i];
        let mut actions=vec![(Defense::Explain,"照着白纸回答，说明哪里看得清、哪里看不清".into())];
        if t.target!=i {actions.push((Defense::Show,"先回应，再把自己的袖子也压上去".into()));}
        // 反问要能带来第二份证物。刚按在白纸上的那双袖子不能再当成新证据。
        let others=b.living().filter(|&j|j!=i && j!=t.target).collect::<Vec<_>>();
        for &j in &others {actions.push((Defense::Counter(j),format!("回答后反问{}，让对方也当众验袖口",b.name(j))));}
        let fallback=if !others.is_empty() && (p.roll(b,"challenge",i)<i32::from(p.nerve) || t.claim!=t.actual) {
            Defense::Counter(p.target(b,i,&others,"retort"))
        } else if t.target!=i && p.notes.last().is_some_and(|n|!n.1.oily()) {Defense::Show}
        else {Defense::Explain};
        let task=format!("{}刚问你「{}」验过{}，袖口{}。先正面回答。",b.name(t.asker),t.question,b.name(t.target),lines::oil(t.actual));
        let choice=self.choose(s,live,src,"fog_answer",&task,vec![Menu {seat:i,actions,fallback}])[0].1;
        let b=&mut self.public;
        let t=b.trial.as_ref().unwrap();
        let story=b.records.last().unwrap().reports.iter().find(|(j,_)|*j==i).ok_or("原始口供丢失")?.1;
        let asker=t.asker;
        let line=lines::answer(b,t,story,choice);
        b.caption(live,"回话",format!("{}转向{}。白纸还摊在两人中间。",b.name(i),b.name(asker)));
        b.say(live,i,"answer",Some(asker),line);
        self.next=Stage::Ballot;
        if let Defense::Show=choice {
            self.show(i,live)?;
        } else if let Defense::Counter(j)=choice {
            let question=format!("{}，你说自己{}。换你来，把袖口也按上去，行吗？",b.name(j),
                lines::short(b,b.records.last().unwrap().reports.iter().find(|(who,_)|*who==j).ok_or("缺少反问口供")?.1));
            b.trial.as_mut().unwrap().counter=Some((j,question));
            self.next=Stage::Rejoin;
        }
        Ok(())
    }

    fn show(&mut self,i:Seat,live:&mut Live<'_>)->Result<(),String> {
        let yes=self.jobs[i].ok_or("没有袖口")?.oily();
        let b=&mut self.public;
        let r=b.records.last_mut().ok_or("验油纸丢失")?;
        if !r.checks.contains(&(i,yes)) {r.checks.push((i,yes));}
        live.announce("第二道印",&format!("{}把外套平铺在桌面。袖口{}。",b.name(i),lines::oil(yes)));
        Ok(())
    }

    pub(super) fn rejoin(&mut self,s:&mut EngineState,live:&mut Live<'_>,src:Option<&mut dyn DecisionSource>)->Result<(),String>{
        self.expose(s,live);
        let b=&mut self.public;
        let t=b.trial.as_ref().ok_or("反问缺前文")?;
        let from=t.speaker;
        let (i,line)=t.counter.clone().ok_or("反问丢失")?;
        b.caption(live,"反问",format!("{}把白纸翻过来，推到{}面前。",b.name(from),b.name(i)));
        let parent=b.say(live,from,"question",Some(i),line);
        let p=&self.pockets[i];
        let oil=p.notes.last().ok_or("反问对象没当班")?.1.oily();
        let fallback=!oil || p.roll(b,"prove",i)<if p.partner.is_some(){23}else{68};
        let menu=Menu {seat:i,actions:vec![(true,"接受反问，按下袖口".into()),(false,"拒绝再验，要求直接投票".into())],fallback};
        let yes=self.choose(s,live,src,"fog_rejoin","刚才的问题在问你。你肯公开让人验自己的袖口吗？",vec![menu])[0].1;
        let b=&mut self.public;
        let reply=if yes {"行。两只手都给你看，别再说我把脏的那边藏了。"}
            else {"不行。你被人追问，就想拖我下水？要投谁现在就投。"};
        b.say(live,i,"answer",Some(from),format!("{}，{reply}",b.name(from)));
        live.events.entries.last_mut().unwrap().parent_event_id=Some(parent);
        if yes {self.show(i,live)?;}
        self.next=Stage::Ballot;
        Ok(())
    }

    pub(super) fn ballot(&mut self,s:&mut EngineState,live:&mut Live<'_>,src:Option<&mut dyn DecisionSource>,runoff:bool)->Result<(),String>{
        self.expose(s,live);
        let b=&mut self.public;
        let live_ids=b.living().collect::<Vec<_>>();
        let candidates=if runoff {
            let tied=b.polls.last().ok_or("没有首轮票单")?.leaders.clone();
            b.caption(live,"同票申辩","只在同票者里再选。还有旁人就由旁人投，全桌同票才一起重投。".into());
            for &j in &tied {
                let r=b.records.last().unwrap();
                let body=if r.checks.contains(&(j,false)) {
                    "纸上没油，我这一班就没法把笼往下放。要翻旧账，拿前一班的印子来。".to_string()
                } else if b.pin.holder==Some(j) {
                    "销子在我手上。投我出去，下班谁肯钻到栅门底下拿？".into()
                } else if !r.possible(j) && r.odd.is_some() {
                    format!("看我胸口，{}号。这跟倒车闸上那道印子不合。",b.num(j))
                } else {
                    let st=r.reports.iter().find(|(who,_)| *who==j).unwrap().1;
                    format!("我说的是我{}。你们再对一次，别把两班的事搅在一块儿。",lines::short(b,st))
                };
                b.say(live,j,"runoff",None,body);
            }
            tied
        } else {live_ids.clone()};
        let tag=if runoff {"fog_runoff"} else {"fog_vote"};
        let menus=live_ids.iter().copied().filter(|i| !runoff || candidates.len()==live_ids.len() || !candidates.contains(i)).map(|i| {
            let valid=candidates.iter().copied().filter(|&j|j!=i).collect::<Vec<_>>();
            let fallback=self.pockets[i].target(b,i,&valid,tag);
            let actions=valid.iter().map(|&j|(j,format!("投给{}席{}",j+1,b.name(j)))).collect();
            Menu {seat:i,actions,fallback}
        }).collect();
        let choices=self.choose(s,live,src,tag,"封票。要让谁退出？不能投自己。所有票一起公开，不能提前看别人的决定。",menus);
        let b=&mut self.public;
        let mut votes=vec![None;b.seats.len()];
        let mut counts=vec![0;b.seats.len()];
        for (i,j) in choices { votes[i]=Some(j); counts[j]+=1; }
        let highest=*counts.iter().max().unwrap();
        if highest==0 {return Err("没有一张有效票".into())}
        let mut leaders=candidates.into_iter().filter(|&i|counts[i]==highest).collect::<Vec<_>>();
        leaders.sort_by_key(|&i|b.rank(i));
        let mut roll=vec![];
        for (i,v) in votes.iter().enumerate() {
            b.seats[i].vote=*v;
            if let Some(j)=v {roll.push(format!("{}投{}",b.name(i),b.name(*j)));}
        }
        let top=leaders.iter().map(|&i|b.name(i)).collect::<Vec<_>>().join("、");
        let text=if !runoff && leaders.len()>1 {
            self.next=Stage::Runoff;
            format!("{top}各有{highest}票。先听申辩，再投一次。")
        } else {
            let first=leaders[0];
            b.nominee=Some(first);
            self.next=Stage::Verdict;
            if leaders.len()>1 {format!("{top}又是同票。从{}席往后数，最先数到{}。",b.dial+1,b.name(first))}
            else {format!("{top}得了{highest}票。铁栅还没落锁，安全索能拦一次除名。")}
        };
        b.polls.push(Poll {day:b.day,runoff,votes,leaders});
        if !runoff { b.clear_lines(); }
        b.phase=format!("第{}班 · {}",b.day,if runoff{"复投"}else{"唱票"});
        b.headline=text;
        live.announce("开票",&format!("{}。{}",roll.join("，"),b.headline));
        Ok(())
    }

    pub(super) fn verdict(&mut self,s:&mut EngineState,live:&mut Live<'_>)->Result<(),String>{
        let b=&mut self.public;
        let j=b.nominee.take().ok_or("没有待除名的人")?;
        let line=if use_device(s,live,"安全索","拦下次除名","收回") {
            format!("横梁上的绳套拽住了栅门。{}留在屋里。这一票作废，工牌还在。",b.name(j))
        } else {
            b.remove(j,live);
            format!("{}退到门外，工牌翻过去了。谁也看不见背后的指印。",b.name(j))
        };
        b.caption(live,"除名",line);
        b.trial=None;
        if b.pin.holder.is_some() {
            self.next=Stage::Return;
            let who=b.pin.holder.unwrap();
            let prompt=if b.pin.bent {"弯销不能再挡点工。现在交出来校直吗？"} else {"把销子装进车里，还是再留一班保命？"};
            let message=format!("轮到{}决定了。{prompt}{}",b.name(who),b.status());
            if self.result().is_none(){ live.announce("还销的时辰",&message); }
        } else {
            self.next=self.between();
        }
        Ok(())
    }
}
