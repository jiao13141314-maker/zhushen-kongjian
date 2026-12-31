use super::*;

pub(super) fn track(n:u8)->&'static str {
    match n { 1=>"舱门",2=>"驾驶台",4=>"餐室",_=>"静音" }
}
pub(super) fn tracks(bits:u8)->String {
    if bits==0 {return "无声轨".into();}
    [1,2,4].into_iter().filter(|n|bits&n!=0).map(track).collect::<Vec<_>>().join("/")
}
fn next(n:u8)->u8 {if n==4 {1} else {n<<1}}
fn one(bits:u8)->u8 { bits & bits.wrapping_neg() }

impl Story {
    pub(super) fn radio(&mut self,g:&mut Match,t:&mut Turn) {
        let round=t.round;
        let n=g.players.len();
        let band=track(self.channel);
        g.phase=format!("第{round}拍 · {band}");
        match round {
            1=>t.note("檐铃号的签收单",format!("广播里有人催着签字。唐禾关掉广播，将标着“{band}”的旋钮拧到头。隔音罩还在，动手只能抢走信号。")),
            2=>t.note("盲插口","两根录音线摸起来完全一样。唐禾让人摸插头上的凹槽。“接在一块儿，谁都能先给对面送一股电。”"),
            3=>t.note("隔音罩脱落","隔音罩一碎，耳机线绷成了弓弦。再有电流过来，要由身上那层护甲硬吃。"),
            7 if self.archive!=7=>t.note("催收","艇上的扩音器在催唐禾封舱。她把对讲机塞进工具箱，压上那张签收单。少一条声轨，她也不肯交差。"),
            10=>t.note("最后三次发射","港口开始逐席收走推杆。第十二拍封舱，那时仍留在台上的人才有资格争母带。"),
            _=>{}
        }
        let old=self.seats.iter().map(|s|s.bands).collect::<Vec<_>>();
        let requests=self.seats.iter_mut().map(|s|s.offers.take()).collect::<Vec<_>>();
        let mut available=g.players.iter().map(|p|p.score).collect::<Vec<_>>();
        let mut attacks=Vec::new();
        let mut deals=Vec::new();
        let mut offers=Vec::new();
        let mut breaches=Vec::new();
        let mut noise=vec![0;n];
        for (i,&m) in t.moves.iter().enumerate() {
            let p=&g.players[i];
            let r=&mut t.results[i];
            let s=&mut self.seats[i];
            match m {
                Move::Out=>continue,
                Move::Take=>{
                    noise[i]=2;
                    if r.stopped {
                        r.action="拾星被打断".into();
                        r.say="这阵电流，把人声全盖住了！".into();
                    } else {
                        let fresh=old[i]&self.channel==0;
                        r.points+=1+i32::from(fresh && r.checked);
                        s.bands|=self.channel;
                        r.action=format!("拾星录下{band}");
                        r.say=match (fresh,self.channel,p.aggression) {
                            (false,_,2..)=>"这段我有了。多拿一枚也好。".into(),
                            (false,_,_)=>format!("又是{band}。上次听这段，后面好像没那一下。"),
                            (_,1,_)=>"先别签。舱门合上以后，还有人在拉门。".into(),
                            (_,2,_)=>"驾驶台说的是撤离，还是撤梯？".into(),
                            _=>"餐室那三下，是勺子撞椅腿吧？".into(),
                        };
                    }
                }
                Move::Guard=>{
                    r.action="固守".into();
                    if let Some(j)=requests[i] {
                        r.target=Some(j);
                        r.say=format!("{}，我把线接上了。你来开机。",g.players[j].name);
                    }else if self.net==Some(i) {
                        r.say="网要来了，我就站在灯下等。".into();
                    }else {r.say="把耳机扣紧。这股电我来接。".into();}
                }
                Move::Trail(j)=>{
                    noise[i]=1;
                    let copy=one(old[j]&!old[i]);
                    let who=&g.players[j].name;
                    if r.stopped || !r.checked {
                        r.action="追频未果".into();
                        r.say=format!("{who}那边的杂音太大，我没听清。");
                    } else {
                        r.action="追频锁定".into();
                        if copy>0 {
                            r.points+=1;
                            s.bands|=copy;
                            r.say=format!("跟着{who}的尾音，听到了{}那一轨。",track(copy));
                        } else {
                            r.say=format!("我认得{who}的底噪。下次躲到静音区也没用。");
                        }
                    }
                }
                Move::Hit(j)=>{
                    noise[i]=4;
                    let breaking=requests[i]==Some(j);
                    if breaking {breaches.push(i);}
                    if r.hit {attacks.push((p.order,i,j,breaking && t.moves[j]==Move::Accept(i)));}
                    r.say=if breaking && p.id=="R01" {"一人留一份？传到港口，它可就卖不出价了。".into()}
                        else if breaking && p.id=="R02" {"我来拿母带。有话，回去当面说。".into()}
                        else if breaking {"我认这份录音。可母带只有一卷。".into()}
                        else if r.hit {format!("{}，这一段先借我！",g.players[j].name)}
                        else if round<=2 {"隔着罩子，那根线够不着。".into()}
                        else {"电打空了，赶紧收线。".into()};
                }
                Move::Offer(j)=>{
                    noise[i]=3;
                    offers.push((draw(p.order,j,round,73),i,j));
                    r.action="邀约合录".into();
                    r.say=match (p.id.as_str(),one(old[i]&!old[j])) {
                        ("R01",0)=>format!("{}，你我都听过这段。敢不敢一起签名？",g.players[j].name),
                        ("R02",_)=>format!("{}，线给你。我保你开完机。",g.players[j].name),
                        ("R03",_)=>format!("{}，接上我这头，咱们也给岸上留一份。",g.players[j].name),
                        (_,0)=>format!("{}，同一段话，拿两副耳机听听有没差别。",g.players[j].name),
                        (_,bit)=>format!("{}，下拍接我的线。你缺的{}那段，我给你听。",g.players[j].name,track(bit)),
                    };
                }
                Move::Accept(j)=>{
                    noise[i]=3;
                    r.action="应约开机".into();
                    r.say=if let Some(last)=g.players.iter().find(|other|other.target==p.id && other.action.contains("背约暴露")) {
                        format!("{}刚骗了我一次。{}，这回我信你。",last.name,g.players[j].name)
                    } else {format!("{}，我这头通了。别拔线！",g.players[j].name)};
                    if t.moves[j]==Move::Guard {deals.push((j,i));}
                }
                _=>unreachable!("非角斗场菜单"),
            }
        }
        // 只夺取拍前已经入账的碎片。同一枚不能被多人抢走，也不能把刚夺来的再转手。
        attacks.sort_unstable();
        for (_,i,j,bait) in attacks {
            let take=available[j].min(if bait {2}else{1});
            t.results[i].points+=take;
            t.results[j].points-=take;
            available[j]-=take;
            if take>0 {t.results[i].action.push_str(&format!(" · 夺{take}枚"));}
        }
        for i in breaches {
            self.breach(i);
            let j=requests[i].unwrap();
            let reaction=if t.moves[j]==Move::Accept(i) {"接通的耳机里灌进一声尖响。"}else{"对面没接线，那阵电流白白烧焦了插头。"};
            t.note("掷掉录音线",format!("{}趁合录向{}送了电。{reaction}唐禾掰掉发约键，下一拍，这席的频率对所有人敞开。",g.players[i].name,g.players[j].name));
        }
        for (i,&ask) in requests.iter().enumerate() {
            if let Some(j)=ask {
                if t.moves[i]==Move::Guard && t.moves[j]!=Move::Accept(i) {
                    t.results[i].action="固守空等".into();
                    t.results[i].say=format!("{}没接线。这一拍算我白等。",g.players[j].name);
                }
            }
        }
        // 每条线只有两个插口。交叉发约按本拍预先确定的顺序匹配，不能把一人锁进两份承诺。
        offers.sort_unstable();
        let mut busy=vec![false;n];
        for (_,i,j) in offers {
            if busy[i] || busy[j] || t.results[i].stopped || g.players[i].hp<=t.results[i].loss ||
                g.players[j].hp<=t.results[j].loss {
                t.results[i].action="合录线未接通".into();
                t.results[i].say="插口没亮。这回不算，别等我。".into();
            } else {
                busy[i]=true;
                busy[j]=true;
                self.seats[i].offers=Some(j);
            }
        }
        // 网先取上拍已经播出的记录。唐禾先收哪一条，只由已公开的频段和已存档副本决定。
        if let Some(i)=self.net.take() {
            let guard=t.moves[i]==Move::Guard;
            let caught=if guard || t.moves[i]==Move::Take {one(old[i]&!self.archive)} else {0};
            if guard {t.results[i].points+=1;}
            let name=&g.players[i].name;
            let capture=if guard {format!("{name}用盾接网，扣住一枚碎片。")}
                else {format!("网绳拽住{name}的悬台，拉扯力 2。")};
            let evidence=match caught {
                1=>"舱门的录音里，有人说：“梯子还在门外。”",
                2=>"驾驶台把命令重念了一遍：“先撤梯，再报弃船。”",
                4=>"餐室里先有三下敲击，接着是孩子的声音：“还在椅子上。别推门。”",
                _=>"唐禾听了两遍。没找到新的一轨。",
            };
            self.archive|=caught;
            if caught!=0 || round==2 {t.note("回收艇",format!("{capture}{evidence}"));}
            if caught!=0 && self.archive==7 {
                t.note("没有人弃船","唐禾把敲击声和舱门开关的响声对齐。撤梯以后，乘客还在餐室里。录音机亮起了转发灯。");
            }
        }
        for (a,b) in deals {
            let union=old[a]|old[b];
            for (i,j) in [(a,b),(b,a)] {
                self.seats[i].bands=union;
                self.seats[i].partners|=1<<j;
                self.seats[i].kept+=1;
                t.results[i].points+=2;
                t.results[i].action=if i==a {"固守履约"}else{"应约合录"}.into();
            }
            t.note("双头线",format!("{}和{}没有拔线。两人各留下两枚碎片，现在都能听到{}。",g.players[a].name,g.players[b].name,tracks(union)));
            if !self.turning && union==7 && self.archive==7 && self.seats[b].trail==Some(a) {
                self.turning=true;
                t.results[a].points+=1;
                t.results[b].points+=1;
                t.note("第四路广播","应约的人上一拍亲手追过发约人的频率。签名对上了，三轨副本越过封锁传进港口。两人各收一枚校验片，唐禾当场剪断回收网。");
            }
        }
        if !self.turning && round<12 {
            self.net=(0..n).filter(|&i|g.players[i].hp>t.results[i].loss && noise[i]>0)
                .max_by_key(|&i|(noise[i],draw(g.players[i].order,i,round,95)));
        }
        self.channel=next(self.channel);
        for _ in 0..2 {
            if self.archive==7 || self.archive&self.channel==0 {break;}
            self.channel=next(self.channel);
        }
    }

    pub(super) fn radio_end(&self,g:&Match,i:usize)->String {
        let owner=&g.players[i].name;
        let evidence=if self.turning {
            "寄存处的喇叭正在重放三声轻响。唐禾隔着玻璃，也敲了三下。“女儿，妈听见了。”港口的家属抢在封舱前听完了副本，那张事故报告被撕成两半。".into()
        }else if self.archive==7 {
            format!("三声敲击响在撤梯之后。“是我女儿。她够不着呼叫铃，一直拿勺子敲。”唐禾把三轨排好，推到{owner}面前。没等到双签，母带还只在这副耳机里。")
        }else if self.archive&4!=0 {
            format!("唐禾把椅子转过来，椅背写着她女儿的名字。“我认得那三下。{owner}，缺的那段，借我听一次好吗？”")
        }else{
            "唐禾取下系在餐椅上的勺子。“我女儿害怕的时候，会拿它敲三下。”这回耳机里没人回答。".into()
        };
        let after=if let Some(j)=self.first_breach {
            format!("{}那头的插针弯了，交还时得另装一只袋子。",g.players[j].name)
        }else if self.seats[i].kept>0 {"得主把那根用过的双头线，也一并收进匣子。".into()}
        else {String::new()};
        format!("{owner}带走星核。{evidence}{after}")
    }
}
