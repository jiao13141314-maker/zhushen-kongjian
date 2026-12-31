//! 一笔收据的两面。竞价只公布实际成交的一笔；验条前，连买家也不知道纸背抄下谁的字。
use super::{choices::Menu,*};

impl Lift {
    pub(super) fn bill(&mut self,s:&mut EngineState,live:&mut Live<'_>,src:Option<&mut dyn DecisionSource>) {
        let b=&self.public;
        let clerk=b.pin.lender+1;
        let cook=clerk+1;
        let widow=cook+1;
        let mut sale=vec![(cook,"不卖，自己留着票根，喜钱另想办法".into()),(clerk,"只收罗知行的现钱，票归账房".into())];
        if widow<b.seats.len() {sale.push((widow,"请蒲巧珍垫钱，给她留票作凭据".into()));}
        let p=&self.pockets[cook];
        let preferred=if p.roll(b,"dinner",cook)<19 {cook}
            else if widow<b.seats.len() && p.roll(b,"dinner",widow)<48 {widow} else {clerk};
        let mut menus=vec![Menu{seat:cook,actions:sale,fallback:preferred}];
        for j in [clerk,widow].into_iter().filter(|&i|i<b.seats.len()) {
            let p=&self.pockets[j];
            menus.push(Menu{seat:j,actions:vec![(j,"现在付清，换走饭票和夹里的底纸".into()),(cook,"不肯先垫钱".into())],
                fallback:if p.roll(b,"cash",j)<80 {j} else {cook}});
        }
        let picks=self.choose(s,live,src,"fog_bill","高秉顺的饭票垫在点工夹里。买票要现在出钱，头班投完才准翻底稿。双方都肯，交易才成。",menus);
        let b=&mut self.public;
        let want=picks[0].1;
        let holder=if picks.iter().skip(1).any(|&(i,j)|i==want && i==j) {want} else {cook};
        b.ticket=Some(holder);
        b.caption(live,"喜钱","高秉顺抽出十二张饭票，把背面的复写纸垫到点工夹里。头一班投完，谁拿着票，谁就能撕开底纸看笔迹。".into());
        if holder==clerk {
            b.say(live,clerk,"deal",Some(cook),"高师傅，礼金我也添一份。钱你点点，票我收走。明天就别去矿上问了。".into());
            b.say(live,cook,"deal",Some(clerk),"罗先生，钱我收了。我闺女喝了这杯喜酒，你可得把十二个人的名字补上去。".into());
        } else if holder==widow {
            b.say(live,widow,"deal",Some(cook),"高师傅，钱拿去。票根我收着，往后他们再说没人下井，我就拿这个去敲门。".into());
            b.say(live,cook,"deal",Some(widow),"巧珍，这些钱你攒了好几年。等矿上结了账，我先补你。".into());
        } else {
            b.say(live,cook,"deal",None,"没谈拢就算了。明天喜宴少摆两桌，票根我自己拿着。".into());
        }
        self.next=Stage::Night;
    }

    pub(super) fn between(&mut self)->Stage {
        let b=&mut self.public;
        if b.day==1 && b.ticket.is_some() && b.records[0].slips.is_none()
            && self.jobs.iter().any(|x|matches!(x,Some(Job::Call(_)))) {
            return Stage::Receipt;
        }
        b.rotate();
        Stage::Night
    }

    pub(super) fn receipt(&mut self,s:&mut EngineState,live:&mut Live<'_>,src:Option<&mut dyn DecisionSource>)->Result<(),String>{
        let b=&self.public;
        let i=b.ticket.ok_or("遗失饭票")?;
        if !b.seats[i].alive {
            let b=&mut self.public;
            b.caption(live,"无人领票",format!("{}在栅门外，票根也跟着出去了。夹子上的底纸打不开，第二班的字要压上来了。",b.name(i)));
        } else {
            let p=&self.pockets[i];
            let risk=matches!(self.jobs[i],Some(Job::Call(_))) || p.partner.is_some();
            let fallback=p.roll(b,"carbon",i)<if risk{16}else{i32::from(p.duty)+8};
            let actions=vec![(true,"把复写纸摊出来，公开第一班谁填了谁的号".into()),(false,"擦掉复写纸的字迹，留下正面收据".into())];
            let show=self.choose(s,live,src,"fog_receipt","夹里有头一班的复写纸。你是唯一持票人。此刻还没打开，你只能根据自己见过的事决定。",vec![Menu{seat:i,actions,fallback}])[0].1;
            let b=&mut self.public;
            b.disclosed=Some(show);
            if show {
                let slips=self.jobs.iter().enumerate().filter_map(|(k,j)|match j {
                    Some(Job::Call(x))=>Some((k,*x)),_=>None,
                }).collect::<Vec<_>>();
                let r=&b.records[0];
                let text=slips.iter().map(|&(k,j)|format!("{}填{}号，当时挂在{}身上",b.name(k),r.badges[j]+1,b.name(j))).collect::<Vec<_>>().join("。");
                b.records[0].slips=Some(slips);
                b.caption(live,"饭票背面",format!("{}揭开复写纸。{text}。",b.name(i)));
                let line=if risk && matches!(self.jobs[i],Some(Job::Call(_))) {"我的名字也在。要算账，连我那张一块儿算。"}
                    else {"认准哪张是谁写的。那些说自己忙着扶闸的人，也来看看。"};
                b.say(live,i,"receipt",None,line.into());
            } else {
                b.caption(live,"纸背",format!("{}拿湿布在底纸上来回蹭了两下。饭票正面的钱数还在，背后只剩一团蓝。",b.name(i)));
                b.say(live,i,"receipt",None,match b.seats[i].trade {
                    Some(1)=>"拿钱那会儿谁也没说过，还得把这笔账给大伙儿看。",Some(2)=>"昨天都还在我家吃饭。你叫我指着他们一个个认？",
                    _=>"我留的是下过井的凭据。要算谁害了谁，你们自己去问。",
                }.into());
            }
        }
        self.public.rotate();
        self.next=Stage::Night;
        Ok(())
    }
}
