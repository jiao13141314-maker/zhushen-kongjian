use super::{choices::Menu, *};

impl Lift {
    pub(super) fn arrival(&mut self,live:&mut Live<'_>) {
        let b=&mut self.public;
        b.caption(live,"十二份夜饭",format!(
            "井下又敲了三下。两条湿淋淋的人影死死压着井梯，升笼一寸也没动。{}个人挤在发薪厅里，其中两个是去年死在井下的代班鬼。钟里的监工先圈了{}号。",
            b.seats.len(),b.debt+1));
        let k=b.pin.lender;
        b.say(live,k,"opening",None,"我叫任红缨，修绞车的。谁拿他的牌换我这块？我把保险销给他，监工拽他的时候，拿销子卡门。".into());
        b.say(live,k+1,"opening",Some(k),"红缨，你先说清楚。弯了的销，装回车上还得多扳一格。井下那帮人等得起吗？".into());
        b.say(live,k+2,"opening",Some(k+1),"罗知行，你那本账上还说井下没人呢。十二盒饭，难不成都喂了老鼠？".into());
        if k+3<b.seats.len() {
            b.say(live,k+3,"opening",Some(k+2),"高师傅，饭钱我先垫。你把票根留给我。去年他们也说井下没人，我男人的抚恤钱到今天都没批。".into());
        }
        live.announce("卷扬机旁的粉笔字",&format!(
            "把鬼全赶出去，或装销后扶正{}格，就能救人。鬼占半数、或闸轮再断三齿，井下的人就出不来了。监工抓到谁、众人投走谁，谁就退到铁栅外，工牌翻面，底细不公开。",b.need()));
        self.next=Stage::Deal;
    }

    pub(super) fn deal(&mut self,s:&mut EngineState,live:&mut Live<'_>,src:Option<&mut dyn DecisionSource>) {
        let b=&self.public;
        let lender=b.pin.lender;
        let others=b.living().filter(|&j|j!=lender).collect::<Vec<_>>();
        let me=&self.pockets[lender];
        let offer=others.iter().copied().max_by_key(|&i| {
            let familiar=match b.seats[i].trade { Some(2)=>26,Some(1)=>-12,_=>0 };
            me.roll(b,"offer",i)+familiar+if me.partner==Some(i){18}else{0}
        });
        let mut proposals=vec![(None,"我自己留销，不换牌".into())];
        proposals.extend(others.iter().map(|&j|(Some(j),format!("先问{}，对方不接就依起票顺序找肯接的人",b.name(j)))));
        let mut menus=vec![Menu {seat:lender,actions:proposals,fallback:if me.roll(b,"keep",lender)<14{None}else{offer}}];
        for i in others {
            let p=&self.pockets[i];
            let willingness=if p.partner.is_some() {62} else { (p.nerve as i32+p.duty as i32)/2 };
            let yes=p.roll(b,"pledge",i)<willingness;
            menus.push(Menu {seat:i, actions:vec![
                (None,"拒绝，留自己的工牌".into()),
                (Some(i),"接下欠班牌和保险销，答应第一轮投票后装销换回牌".into()),
            ], fallback:yes.then_some(i) });
        }
        let choices=self.choose(s,live,src,"fog_deal","谁接欠班号，谁就拿走一根能挡一次点工的保险销。任红缨先挑人，其他人各自决定是否愿意接。",menus);
        let b=&mut self.public;
        let first=choices[0].1;
        let buyer=first.and_then(|target| choices.iter().skip(1).filter_map(|x|x.1)
            .min_by_key(|&i|(i!=target,b.rank(i))));
        if let Some(j)=buyer {
            b.seats[lender].badge=j;
            b.seats[j].badge=lender;
            b.pin.borrower=Some(j);
            b.pin.holder=Some(j);
            b.caption(live,"换牌",format!(
                "任红缨把{}号牌和保险销递给{}，自己挂上{}号。监工的铅笔还圈着{}号，欠班的人换了。",lender+1,b.name(j),j+1,b.debt+1));
            b.say(live,j,"deal",Some(lender),"红缨，牌给我。头一轮票数完，你来找我拿销子。".into());
            b.say(live,lender,"deal",Some(j),format!("{}，我可记住了。销子要是弯了也别扔，我能校直。",b.name(j)));
        } else {
            let why=if first.is_none() {"任红缨临时把手收了回去。"} else {"伸出来的手空了好一会儿，没人肯接。"};
            b.caption(live,"没谈拢",format!("{why}{}号仍挂在任红缨身上，销子也归她保管。",lender+1));
            b.say(live,lender,"deal",None,"行，还是我自己来。你们要是听见门响，记得帮我顶一下。".into());
        }
        live.announce("点工夹","每人只够干一件活。扶闸、盯梢，或往夹里塞张工号条。监工照条子最多的号抓人，同数从欠班号顺数，没人写就抓欠班的。显影盘能晒底稿，安全索能拦一次点工或除名。");
        self.next=Stage::Bill;
    }

    pub(super) fn night(&mut self,s:&mut EngineState,live:&mut Live<'_>,src:Option<&mut dyn DecisionSource>) {
        let b=&mut self.public;
        b.day+=1;
        for p in &mut b.seats { p.vote=None; }
        let menus=b.living().map(|i| self.pockets[i].job_menu(b,i)).collect();
        let picks=self.choose(s,live,src,"fog_night","灯熄了。本班的决定同时交，别人可能撒谎。袖口白纸和显影盘都能留下反证。",menus);
        self.jobs.fill(None);
        for (i,job) in picks { self.jobs[i]=Some(job); }
        let b=&mut self.public;
        b.caption(live,"落闸",format!(
            "点工夹合上了。欠班的是{}号，复投再平从{}席顺数。两边闸柄都刷过蓝油，摸过就擦不干净。{}",
            b.debt+1,b.dial+1,b.status()));
        self.next=Stage::Dawn;
    }

    pub(super) fn dawn(&mut self,s:&mut EngineState,live:&mut Live<'_>) -> Result<(),String> {
        let b=&mut self.public;
        let present=b.living().collect::<Vec<_>>();
        let mut slips=vec![0usize;b.seats.len()];
        let mut reversed=None;
        let mut recovered=None;
        let mut pulls=0;
        for &i in &present {
            let job=self.jobs[i].ok_or("缺本班封条")?;
            let mut observed=None;
            match job {
                Job::Reverse=>{
                    if reversed.is_none_or(|j| b.rank(i)<b.rank(j)) {reversed=Some(i)}
                }
                Job::Lift=>pulls+=1,
                Job::Watch(j)=>observed=Some(self.jobs[j].ok_or("盯梢对象不在场")?.oily()),
                Job::Call(j)=>slips[j]+=1,
                Job::Fetch=>{
                    if recovered.is_none_or(|j|b.rank(i)<b.rank(j)){recovered=Some(i)}
                }
            }
            self.pockets[i].notes.push((b.day,job,observed));
        }
        let n=b.seats.len();
        let called=present.iter().copied().min_by_key(|&i|
            (std::cmp::Reverse(slips[i]), (b.seats[i].badge+n-b.debt)%n)).ok_or("点工夹没有在场工号")?;
        let odd=reversed.map(|j|b.num(j)%2==1);
        b.records.push(Print { day:b.day, badges:b.seats.iter().map(|p|p.badge).collect(),
            present, odd, upper:None, slips:None,called,recovered,checks:vec![],reports:vec![] });
        b.cracks+=u32::from(reversed.is_some());
        b.notches+=pulls;
        if recovered.is_some() { b.pin.installed=true; }
        let trace=match odd {
            Some(true)=>"倒车闸上崩了一颗齿，卡槽里压着单号牌的尖印。",
            Some(false)=>"倒车闸上崩了一颗齿，卡槽里压着双号牌的方印。",
            None=>"倒车闸没动。那两道蓝油还亮着。"
        };
        let progress=if pulls==0 {"正闸一格也没动。".into()} else {format!("正闸往上走了{pulls}格。")};
        b.caption(live,"开灯",format!("{progress}{trace}点工夹里有{}张条，钟里喊的是{}号，{}。",slips.iter().sum::<usize>(),b.num(called),b.name(called)));
        if let Some(i)=recovered {
            live.announce("门缝里的销子",&format!("{}趴在铁栅下，拿皮带钩出销子，当场装进绞车。",b.name(i)));
        }
        let name=b.name(called).to_owned();
        if b.pin.holder==Some(called) && !b.pin.bent {
            b.pin.bent=true;
            live.announce("门卡住了",&format!("{name}把销子横插进门缝。监工没拉动，退了回去。销子弯了，不能再挡，下回装车还要多扳一格。"));
        } else if use_device(s,live,"安全索","拦下次点工","收回") {
            live.announce("安全索",&format!("{name}已经一脚踩进钟里，横梁上的绳索突然一紧，把人拖了回来。"));
        } else {
            b.remove(called,live);
            live.announce("顶班",&format!("{name}的衣领被揪住。铁栅落了锁，门外只剩一块翻面的牌。"));
        }
        self.expose(s,live);
        live.announce("绞车表",&self.public.status());
        self.next=Stage::Claims;
        Ok(())
    }

    // 主神只改变验物条件。穷举给全桌的内容只来自已经发生并显影的那张底稿。
    pub(super) fn expose(&mut self,s:&mut EngineState,live:&mut Live<'_>) {
        let b=&mut self.public;
        let Some(r)=b.records.last_mut() else {return};
        if r.day!=b.day {return}
        if r.odd.is_some() && r.upper.is_none() && use_device(s,live,"显影盘","晒倒车牌","盖住") {
            let mark=r.present.iter().copied().filter(|&i|self.jobs[i]==Some(Job::Reverse))
                .min_by_key(|&i|(i+b.seats.len()-b.dial)%b.seats.len());
            if let Some(i)=mark {
                let upper=r.badges[i]>=4;
                r.upper=Some(upper);
                let range=if upper {"五号及以上"}else{"一到四号"};
                live.announce("闸口底片",&format!("同一道倒车印上又显出一截刻线，属于{range}。认这一班的牌，别拿换回去的牌来对。"));
            }
        } else if r.slips.is_none() && self.jobs.iter().any(|j|matches!(j,Some(Job::Call(_))))
            && use_device(s,live,"显影盘","晒点工条","盖住") {
            let slips=self.jobs.iter().enumerate().filter_map(|(i,j)| match j {
                Some(Job::Call(k))=>Some((i,*k)),_=>None,
            }).collect::<Vec<_>>();
            let text=slips.iter().map(|&(i,j)|format!("{}写了{}号，指向{}",
                b.seats[i].name,r.badges[j]+1,b.seats[j].name)).collect::<Vec<_>>().join("。");
            r.slips=Some(slips);
            live.announce("点工条的复写纸",&format!("{text}。"));
        }
    }

    pub(super) fn give_back(&mut self,s:&mut EngineState,live:&mut Live<'_>,src:Option<&mut dyn DecisionSource>) -> Result<(),String> {
        let b=&self.public;
        let i=b.pin.holder.ok_or("销子不在手中")?;
        let p=&self.pockets[i];
        let priority=if b.pin.bent {98} else {u32::from(p.duty)+10};
        let install=if p.partner.is_some() {false} else {
            b.day>=2 || b.notches>=b.need() || p.roll(b,"honour",i)<priority as i32
        };
        let menu=Menu {seat:i,actions:vec![(true,"把销装上，双方都在就换回牌，以后不能挡点工".into()),
            (false,"扣下保险销，再等一班。弯销已经不能挡点工".into())],fallback:install};
        let yes=self.choose(s,live,src,"fog_return","票已数完。还记得换牌时的承诺吗？你可以兑现，也可以留着自保。",vec![menu])[0].1;
        let b=&mut self.public;
        let lender=b.pin.lender;
        let line=if yes {
            b.pin.installed=true;
            b.pin.holder=None;
            if b.pin.borrower==Some(i) && b.seats[lender].alive {
                b.seats[i].badge=i;
                b.seats[lender].badge=lender;
                b.pin.repaid=true;
                format!("{}把销子塞回闸座。任红缨摸到自己牌背的锉痕，把{}号还给了{}。",b.name(i),i+1,b.name(i))
            } else {format!("{}掀开机盖，把最后一根销子钉了进去。",b.name(i))}
        } else {format!("{}把销子攥在手里。升笼还不能走。",b.name(i))};
        b.caption(live,"交销",format!("{line}{}",b.status()));
        let body=match (yes,b.pin.bent,b.pin.repaid) {
            (true,_,true)=>"红缨，摸摸看。说好把牌还你，我没改口。",
            (true,true,_)=>"弯的那头我先砸进去了。再来个人帮着扳一下。",
            (true,false,_)=>"装好了。谁离井筒近，敲两下叫他们靠后站。",
            (false,true,_)=>"拿锤子砸折了就一根也不剩。先给我找把钳子。",
            (false,false,_)=>"你们先把点工夹看好。我不想把命交给几张纸。"
        };
        b.say(live,i,"return",b.pin.repaid.then_some(lender),body.into());
        self.next=self.between();
        Ok(())
    }
}

impl Board {
    pub(super) fn rotate(&mut self) {
        let n=self.seats.len();
        self.dial=(1..=n).map(|d|(self.dial+d)%n).find(|&i|self.seats[i].alive).unwrap_or(0);
        self.debt=(1..=n).map(|d|(self.debt+d)%n)
            .find(|&k|self.living().any(|j|self.seats[j].badge==k)).unwrap_or(0);
    }
}

impl Pocket {
    pub(super) fn job_menu(&self,b:&Board,i:Seat) -> Menu<Job> {
        let mut actions=vec![(Job::Lift,"扶正一格，袖上会沾蓝油".into())];
        let recover=b.pin.holder.is_none() && !b.pin.installed;
        if recover { actions.push((Job::Fetch,"钻进栅门取销装车，袖口干净".into())); }
        if self.partner.is_some() {
            actions.push((Job::Reverse,"拉倒车闸，沾油并留下第一张倒车工牌的齿印，同班至多断一齿".into()));
        }
        let others=b.living().filter(|&j|j!=i).collect::<Vec<_>>();
        for &j in &others {
            actions.push((Job::Watch(j),format!("盯{}，看袖口有无蓝油",b.name(j))));
            actions.push((Job::Call(j),format!("塞{}号条，让监工去抓{}",b.num(j),b.name(j))));
        }
        let target=self.target(b,i,&others,"watch");
        let roll=self.roll(b,"shift",i);
        let fallback=if let Some(mate)=self.partner {
            // 对方只知道同伙是谁，不知道他今夜准备做什么。上一班被晒过牌，会更愿意借刀。
            let seen=b.records.last().is_some_and(|r|r.possible(i) && r.upper.is_some());
            let urgent=b.cracks==2 || b.pin.installed && b.need()<=b.notches+2;
            let take_turn=if !b.seats[mate].alive {75} else if (i<mate)==(b.day%2==1){85}else{15};
            if roll < if urgent {88} else if seen {18} else {take_turn} {
                Job::Reverse
            } else if roll>=96 && !urgent { Job::Watch(target) }
            else { Job::Call(target) }
        } else if recover && roll<i32::from(self.duty) { Job::Fetch }
        else if self.suspicion(b,i,target)>=37 && roll<54 || b.seats[i].badge==b.debt
            && b.pin.holder!=Some(i) && roll<42 {
            Job::Call(target)
        } else if roll < 14 + i32::from(self.duty)/2 {Job::Lift}
        else if roll>=93 && self.nerve>55 { Job::Call(target) }
        else {Job::Watch(target)};
        Menu {seat:i,actions,fallback}
    }
}
