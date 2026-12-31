use super::*;

impl Story {
    // 一岸一槽，按拍前灯数排队。同数时席位轮转。承诺已占船位的人不再排城门。
    pub(super) fn gate(&self,g:&Match,i:usize,round:u32)->bool {
        let n=g.players.len()/2;
        (0..g.players.len()).filter(|&j|g.same_side(i,j) && g.players[j].hp>0
            && self.seats[j].cargo>0 && !self.seats[j].pledge)
            .min_by_key(|&j|(-self.seats[j].cargo,(j+n-round as usize%n)%n))==Some(i)
    }

    pub(super) fn bridge(&mut self,g:&mut Match,t:&mut Turn) {
        let round=t.round;
        g.phase=match round {
            1=>"药库的欠条",2=>"两声回敲",3=>"浮栅下沉",4=>"邵荻放绳",
            5=>"桥下灯影",6=>"泵房报水位",7=>"断掉的梯子",8=>"过桥费",
            9=>"返航",10=>"闸门试落",11=>"最后一次取灯",_=>"落闸",
        }.into();
        match round {
            1=>t.note("两岸一张收据","“每岸一次只能过一个提灯人。灯多的先走！”守闸人把引火槽摆在桥心。浮栅还在，只能泼水灭灯。"),
            2=>t.note("回声","“那边的药，还能泡多久？”东岸有人在喊。邵荻趴在船头轻敲三下。水底依旧只回两下。"),
            3=>t.note("栅栏沉了","白漆浮栅没进江里，短棍终于够得着人了。一把灯火顺着袖子淌下去，脚印亮得能数。"),
            6 if self.saved<3=>t.note("还有人在下面","邵荻把耳朵贴上缆索。有人在水下扳动棘轮，棘齿一卡，东岸水井的泥水就往下退一寸。"),
            8 if self.saved<3=>t.note("谁在付船钱","“等我到你们这边再吵！”邵荻掀起坐板，底下码着守闸人给她的药钱。她把钱塞进船缝止漏。"),
            10=>t.note("最后一趟","闸刀先试落了半尺。第十二响一过，挂在手腕上的灯，再亮也算不到城里。"),
            _=>{}
        }
        let mut trips=Vec::new();
        let mut breaks=Vec::new();
        let mut tracked=false;
        let mut escorts=[false;2];
        let queue=(0..t.moves.len()).map(|j|self.gate(g,j,round)).collect::<Vec<_>>();
        for (i,&m) in t.moves.iter().enumerate() {
            let p=&g.players[i];
            let r=&mut t.results[i];
            let traced=matches!(m,Move::Hit(j) if self.traced(g,i,j));
            let first=queue[i];
            let s=&mut self.seats[i];
            let old=s.cargo;
            let promised=std::mem::take(&mut s.pledge);
            let active=p.hp>r.loss;
            let west=p.team==BLUE;
            match m {
                Move::Out=>continue,
                Move::Take if promised=>{
                    breaks.push(i);
                    r.say=if west {"药已经泡进水里了。船钱记我账上！"}else{"井里全是泥，我等不起这趟船！"}.into();
                    if r.stopped {
                        r.action="取灯抢闸失手".into();
                    } else {
                        r.points+=old+2;
                        s.cargo=0;
                        r.action="取灯抢闸背约".into();
                    }
                }
                Move::Take=>{
                    if r.stopped {
                        r.action="取灯被截".into();
                        r.say=if round<3 {"水筒从哪儿伸出来的？"} else {"别跟着鞋印走，前头有人！"}.into();
                    } else {
                        s.cargo=(old+2+i32::from(r.checked)).min(3);
                        r.action=format!("取灯在手{}盏",s.cargo);
                        r.say=match (p.aggression,r.checked,round) {
                            (2..,_,_)=>"都躲开，我这袖子沾了油！",
                            (_,true,_)=>"灯芯有两层，底下还压着一根。",
                            (_,_,1..=3) if west=>"把药箱垫高。我先走一趟。",
                            (_,_,1..=3)=>"往井口铺石灰，灯我来拿。",
                            (_,_,4..=7)=>"火照到桥底了。那人怎么还不松手？",
                            _=>"这几盏要是灭了，我们还来得及再跑一趟吗？",
                        }.into();
                    }
                }
                Move::Pledge=>{
                    if r.stopped || !active {
                        r.action="押灯被截".into();
                        r.say="绳子没接上！别等我。".into();
                    } else {
                        s.pledge=true;
                        r.action=format!("押灯{}盏",old);
                        r.say=match p.id.as_str() {
                            "R01"=>format!("邵荻，{old}盏换一趟船。你先留根绳给我。"),
                            "R03"=>format!("邵姨，留着我的位置。{old}盏都带来，你两只手都能腾出来拉人。"),
                            "arena_red_0"=>format!("收据只管两岸的泵，没算船钱。邵荻，{old}盏够吗？"),
                            "arena_red_2"=>"检修班是我带下去的。留个船位，下一趟我来照。".into(),
                            _=>format!("邵荻，给我留个船位。下声钟响，我带{old}盏灯过来。"),
                        };
                    }
                }
                Move::Guard=>{
                    escorts[usize::from(!west)]=true;
                    if promised {
                        r.action="护送履约".into();
                        r.points+=old+1;
                        s.cargo=0;
                        s.kept+=1;
                        trips.push(i);
                        r.say=match p.id.as_str() {
                            "R01"=>"数数看，少一盏你都可以不载我。",
                            "R02"=>"我答应了就不会跑。你把缆绳扔过来！",
                            "R03"=>"你只管拉绳。船头的灯，我替你举。",
                            "arena_red_0"=>"这钱我付了，不许再从工钱里扣。",
                            "arena_red_2"=>"先把他们接上来，我最后一个过。",
                            _=>"拿我的灯照梯子。回程捎我一段！",
                        }.into();
                    } else if old>0 && !first {
                        r.action="护送候闸".into();
                        r.say="他们只开了一道门。我先护你，灯留在我手里。".into();
                    } else if old>0 && r.stopped {
                        r.action="护送受阻".into();
                        r.say="灯还在，城门前过不去！".into();
                    } else if old>0 {
                        let extra=i32::from(self.saved==3 && s.kept>0)+i32::from(self.turning);
                        r.points+=old+extra;
                        s.cargo=0;
                        r.action=if extra>0 {"护送走水路"}else{"护送入城"}.into();
                        r.say=if extra>0 {"上回拉上来的人，果然在岸边等我。".into()}
                            else if west {format!("{old}盏都送到了。药箱先别往下搬！")}
                            else {format!("收好这{old}盏。先别让他们打井水！")};
                    } else if let Some(k)=r.target {
                        r.action="护送同伴".into();
                        r.say=format!("{}，往我这边靠，桥板滑。",g.players[k].name);
                    } else {
                        r.action="护送守闸".into();
                        r.say="把引火槽往后挪一点。".into();
                    }
                }
                Move::Hit(j)=>{
                    tracked|=traced && r.hit;
                    let who=&g.players[j].name;
                    r.say=if traced && !r.hit {format!("油印到这里就断了。{who}换了路！")}
                        else if traced {format!("油印拐了弯。{who}走的是桥底！")}
                        else if self.seats[j].pledge && t.moves[j]==Move::Guard {format!("船头闪了一下。{who}已经绕到我身后去了！")}
                        else if round<3 {format!("拿水筒！瞄准{who}手上的灯。")}
                        else if r.hit {format!("{who}停下来了，谁来接我的班？")}
                        else {format!("{who}没走我守的那条路。")};
                }
                Move::Trail(j)=>{
                    let who=&g.players[j].name;
                    r.action=if r.checked&&!r.stopped {"查明脚印"}else{"油印被冲散"}.into();
                    r.say=if r.checked&&!r.stopped {format!("这串油点是{who}留下的。下声钟一响，守住尽头！")}
                        else {format!("水把油冲到了一起，我认不出哪串是{who}的。")};
                }
                _=>unreachable!("非夺灯菜单"),
            }
        }
        for &i in &breaks {
            self.breach(i);
            let name=&g.players[i].name;
            t.note("空等一趟",format!("邵荻在空船位上打了个死结。“{name}，我记住你了。”抢闸的油迹露在两岸灯下，下一拍谁都看得清。"));
        }
        // 船行看钟声和先前承诺。与比分、血量、胜率均无关。
        let before=self.saved;
        let solo=matches!(round,4|9);
        let both=[BLUE,RED].iter().all(|side|self.seats.iter().enumerate().any(|(i,s)|s.kept>0 && g.players[i].team==*side));
        self.saved=(self.saved+trips.len() as u8+u8::from(solo)).min(if both {3}else{2});
        if before!=self.saved {
            let how=if trips.is_empty() {"没等任何一岸答应，邵荻用自己的桨撑开了检修梯。".into()}else{
                let who=trips.iter().map(|i|g.players[*i].name.as_str()).collect::<Vec<_>>().join("、");
                format!("{who}照约送来了灯。{}",if solo{"邵荻又独自折回一次。"}else{"邵荻沿着光放下短绳。"})
            };
            let evidence=match self.saved {
                1=>"第一名桥工一上来就去解第三双靴子的鞋带。“里面那把扳手，别让它掉了！”",
                2=>"第二名桥工解下扳手。“两边各来一盏，照出阀门的刻度！少一岸的灯，他不敢松手。”",
                _=>"第三个人双手攥着止回阀，根本腾不出手来敲船。他拿扳手别住阀门才上了船。从此，桥工给守过约的人另送一盏。",
            };
            t.note("检修梯",format!("{how}{evidence}"));
        }
        if !self.turning && self.saved==3 && tracked && escorts==[true,true] && both {
            self.turning=true;
            let mut extra=0;
            for (i,s) in self.seats.iter_mut().enumerate() {
                if !s.pledge && g.players[i].hp>t.results[i].loss {
                    extra+=s.cargo;
                    if s.cargo>0 {
                        if t.moves[i]==Move::Guard || t.moves[i]==Move::Take {
                            t.results[i].action=if t.results[i].stopped {"改走涵洞送灯"}else{"涵洞送灯"}.into();
                            t.results[i].target=None;
                        }
                        t.results[i].points+=s.cargo;
                    }
                    s.cargo=0;
                }
            }
            let flow=if extra>0 {format!("未押的{extra}盏灯顺水分回两岸。")}else{String::new()};
            t.note("旧涵洞",format!("两岸的盾一齐压住桥板。截击者照油印撬开活板，三名桥工认出两边的船结，拉开旧涵洞。{flow}此后交灯多算一盏，失去主泵的一岸也有了泄水口。"));
        }
    }

    pub(super) fn bridge_end(&self,g:&Match)->String {
        let banks=match (g.winner_id.as_deref()==Some(BLUE),self.turning) {
            (true,true)=>"药库的泵响了。井口的黄水也沿着旧涵洞退下去一截。",
            (false,true)=>"东岸的井先见了底。西岸的人从涵洞里把最后几箱药推上了岸。",
            (true,false)=>"西岸药箱上那道水印终于停住。东岸把最后一袋石灰填进了井。",
            (false,false)=>"水泵抽出了井底的黄泥。西岸的药瓶一个接一个，撞在仓库的天花板上。",
        };
        let crew=match self.saved {
            3=>"三双白胶靴都穿回了脚上。第三个人接过收据，画下自己刚才用两只手抵住的阀门。",
            2=>"两个人在收据背面签了字。第三双鞋还在晃，水下那人腾不出手来敲船，两只手都死死按着阀门。",
            1=>"收据上只添了一个名字。他说第三个人一直按着止回阀，没手来敲船。邵荻又把空船划了出去。",
            _=>"白胶靴一双也没取走。邵荻撕下收据塞住船缝，顺着阀门的响声继续找人。",
        };
        let debt=self.first_breach.map(|i|format!("邵荻割下第一个空船结，丢还给{}。",g.players[i].name)).unwrap_or_default();
        format!("{banks}{crew}{debt}")
    }
}
