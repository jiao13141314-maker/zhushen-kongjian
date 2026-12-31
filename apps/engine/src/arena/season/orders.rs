//! 现场、菜单和脚本共用一组公开规则。脚本只评估菜单里的合法动作。
use super::*;
use crate::ai_source::special::{dispatch,RoleQuestion};

type Menu=Vec<(Move,String)>;

impl Story {
    fn board(&self,g:&Match,field:&str,round:u32)->String {
        let teams=g.mode=="teams";
        let mut rows=vec![if teams {
            format!("西岸药库和东岸水井争一条引火槽。{}。青{}赤{}，先送回{}灯胜。船娘邵荻接回{}/3人。第四、九拍她自行接人。三人齐后守约者送灯再+1。",g.phase,g.points(0),g.points(g.players.len()/2),g.goal,self.saved)
        }else{
            let net=self.net.map(|i|format!("本拍回收网追{}席，固守接网+1，否则护甲受2拉扯。",i+1)).unwrap_or_default();
            format!("檐铃号母带只归一人。独自集{}枚胜，胜者额外30点。唐禾循上拍噪声收网，已录{}。本拍{}响起。{net}",
                g.goal,radio::tracks(self.archive),radio::track(self.channel))
        }];
        rows.push(if teams {
            if self.turning {"旧涵洞通了，此后城门收灯额外+1。"}
            else {"每岸一拍只接一人，灯多者先，押灯可绕行。救第三人需要两岸履约。救齐后两岸同时护送且有人沿脚印命中，可开涵洞送回未押灯。"}
        }else if self.turning {"港口收到了录音，回收网已撤。"}
        else {"网从拾星或固守者处抄一轨。唐禾收齐后，若应约人上拍追频核实发约人，合录三轨可撤网，各多一枚。"}
        .into());
        rows.push(format!("天气{field}。{}第12拍结束，留场者先比分再比余甲。出局不伤生命。追踪只管下一拍。连续攻击两次容易被击中。",
            if round<=2 {"前两拍隔障交锋可干扰，不伤甲。"}else{""}));
        if let Some(n)=&g.outside.notice {rows.push(format!("{}，{}",n.title,n.detail));}
        for (i,p) in g.players.iter().enumerate() {
            if p.hp==0 {rows.push(format!("{}席{}{}已离场，{}分",i+1,p.team,p.name,p.score));continue;}
            let s=&self.seats[i];
            let mut signs=if teams {format!("手中{}灯，守约{}次",s.cargo,s.kept)}else{radio::tracks(s.bands)};
            if s.pledge {signs.push_str("，已押灯");}
            if teams && self.gate(g,i,round) {signs.push_str("，本拍轮到交灯");}
            if s.broken {signs.push_str("，曾背约");}
            if s.exposed {signs.push_str("，已暴露");}
            if let Some(j)=s.trail {signs.push_str(&format!("，已追{}席",j+1));}
            if let Some(j)=s.offers {signs.push_str(&format!("，约{}席合录",j+1));}
            rows.push(format!("{}席{}{} 甲{} 分{} {}。{} {}",i+1,p.team,p.name,p.hp,p.score,signs,
                p.action.split(" · ").next().unwrap_or(""),p.speech));
        }
        rows.join("\n")
    }

    fn menu(&self,g:&Match,i:usize,round:u32)->Menu {
        let s=&self.seats[i];
        let teams=g.mode=="teams";
        let guard=if teams {
            let other=self.escort(g,i).map(|j|format!("，并替{}席架盾",j+1)).unwrap_or_default();
            let queue=if self.gate(g,i,round){format!("可交回{}灯，破防交不成",s.cargo)}
                else if s.cargo>0 {"本拍轮不到交灯，灯仍归你".into()}else{"手里无灯".into()};
            format!("护送，{queue}。护自己{other}")
        }else{"固守，架盾接网。被网瞄准时可取1枚".into()};
        if s.pledge {
            return vec![(Move::Take,"取灯抢闸，背约额外+2，若被截则灯还在手。暴露一拍且永失船位".into()),
                (Move::Guard,"护送履约，邵荻送回手中灯并多给1灯，接回桥工，渡船避开截击".into())];
        }
        if let Some(j)=s.offers {
            return vec![(Move::Hit(j),format!("突袭{}席，背约。若对方应约命中额外夺1枚，暴露一拍且永失发约权",j+1)),
                (Move::Guard,format!("固守等{}席，应约则双方复制彼此声轨、各取2枚",j+1))];
        }
        let mut menu=vec![(Move::Take,if teams {
            "取灯，装2灯，辨芯成功再加1，上限3；破防中断".into()
        }else{"拾星+1，首次分离本轨成功再+1；破防中断".into()}),(Move::Guard,guard)];
        let rivals=(0..g.players.len()).filter(|&j|g.players[j].hp>0&&!g.same_side(i,j));
        for j in rivals.clone() {
            let mark=if self.traced(g,i,j) {"，循迹易中，破甲+2"}else{""};
            let kind=if teams {"截击"}else{"突袭"};
            menu.push((Move::Hit(j),format!("{kind}{}席{}，命中破防可打断{}{mark}",j+1,g.players[j].name,
                if teams {""} else {"并夺1枚"})));
        }
        if teams && round<12 && s.cargo>0 && !s.broken && self.saved<3 {
            menu.push((Move::Pledge,"押灯给邵荻，架小盾。下拍护送履约多1并救人，或抢闸多2并暴露".into()));
        }
        for j in rivals {
            if round<12 || !teams {
                menu.push((Move::Trail(j),format!("{}{}席，成功则下一拍{}截他更准更重{}",
                    if teams{"查灯油脚印"}else{"追频"},j+1,if teams{"全队"}else{"自己"},
                    if teams{""}else{"，可复制一条缺的声轨并得1枚"})));
            }
            if !teams && self.seats[j].offers==Some(i) {
                menu.push((Move::Accept(j),format!("应{}席之约，双方合录各得2枚，若被背刺可能丢2枚",j+1)));
            }
            if !teams && round<12 && s.bands!=0 && self.seats[j].bands!=0 &&
                !s.broken && self.seats[j].offers.is_none() && s.partners&(1<<j)==0 {
                menu.push((Move::Offer(j),format!("邀{}席合录，架小盾。下拍只能固守履约或突袭背约，每对限成一次",j+1)));
            }
        }
        menu
    }

    fn plan(&self,g:&Match,i:usize,round:u32,menu:&Menu)->Move {
        let me=&g.players[i];
        let teams=g.mode=="teams";
        let s=&self.seats[i];
        let eager=me.aggression;
        let ready=teams && self.gate(g,i,round);
        let phase=(round as usize+i)%if teams {g.players.len()/2} else {g.players.len()};
        let threatened=self.seats.iter().enumerate().any(|(j,u)|g.players[j].hp>0 && u.trail==Some(i)) || s.exposed;
        let score=|m:Move|->i32 {
            match m {
                Move::Out=>0,
                Move::Guard if s.pledge=>25+if self.saved==2 {5}else{0},
                Move::Take if s.pledge=>14+2*eager+if g.points(i)+s.cargo+2>=g.goal {12}else{0},
                Move::Guard if s.offers.is_some()=>24+if self.net==Some(i){9}else{0},
                Move::Hit(j) if s.offers.is_some()=>20+2*eager+if g.players[j].score+2>=g.goal {10}else{0},
                Move::Take if teams=>if s.cargo==0 && round<12 {20+if phase==0{6}else{0}}else{2},
                Move::Take=>18+if s.bands&self.channel==0 {6}else{0}
                    +if me.score>=g.goal-2 {8}else{0},
                Move::Guard if teams=>if ready {26+if round>=11||g.points(i)+s.cargo>=g.goal {28}else{0}}
                    else {6+if self.escort(g,i).is_some_and(|j|self.seats[j].cargo>0){7}else{0}
                        +if me.hp<=4||threatened {7}else{0}},
                Move::Guard=>7-eager+if self.net==Some(i){19}else{0}+if threatened || me.hp<=4 {6}else{0},
                Move::Hit(j)=>{
                    let p=&g.players[j];
                    let carried=if teams {self.seats[j].cargo} else {p.score.min(2)};
                    7+eager+carried*2+(me.power/3).min(6)
                        +if self.traced(g,i,j){15}else{0}
                        +if p.hp<=me.power.max(2) {6}else{0}
                        +if g.points(j)+carried.max(1)>=g.goal {7}else{0}
                        +if teams && phase==1 {3}else{0}
                        -if me.strikes>=2 {11}else{0}
                        -if ready {6}else{0}
                        -if self.seats[j].pledge {6}else{0}
                }
                Move::Trail(j)=>7+me.reading.min(8)+if teams && self.seats[j].cargo>0 {6}else{0}
                    +if !teams && self.seats[j].bands & !s.bands!=0 {7}else{0}
                    +if round<=2 {4}else{0}-if s.trail.is_some() || ready {11}else{0},
                Move::Pledge=>16-eager+if s.kept==0 {4}else{0}+if threatened {3}else{0},
                Move::Offer(j)=>12-eager/2+if self.seats[j].bands & !s.bands!=0 {8}else{2}
                    -if g.players[j].score+2>=g.goal && me.score<g.players[j].score {15}else{0},
                Move::Accept(j)=>29-eager+if self.traced(g,i,j) {4}else{0}
                    -if g.players[j].score+2>=g.goal && me.score<g.players[j].score {15}else{0},
            }
        };
        menu.iter().enumerate().max_by_key(|(k,(m,_))|score(*m)+(draw(me.order,i,round,713+*k as u64)%14) as i32)
            .map(|(_,v)|v.0).unwrap_or(Move::Out)
    }

    pub(super) fn decide(&self,g:&Match,state:&mut EngineState,e:&mut EventBuilder,
        source:Option<&mut dyn DecisionSource>,field:&str)->Vec<Move> {
        let menus=g.players.iter().enumerate().map(|(i,p)|if p.hp>0 {
            self.menu(g,i,state.round)
        }else{vec![]}).collect::<Vec<_>>();
        let remote=source.filter(|s|s.has_role_choices()).map(|src|{
            let board=self.board(g,field,state.round);
            let questions=menus.iter().enumerate().filter(|(_,m)|!m.is_empty()).map(|(i,m)|{
                let p=&g.players[i];
                let habit=match p.aggression {
                    2.. =>"你愿抢险，盯着对手露出的破绽。", ..=-1 =>"你看重承诺，也会给自己留后路。",
                    _=>"你善于接应，会照看落单的人。",
                };
                let title=match p.id.as_str() {
                    "arena_red_0"=>"你替井工保管收据。你得保住井水，想先查清谁会抢闸。赤队合计灯数。",
                    "arena_red_1"=>"你搬完了井口最后一袋石灰。你想赶快夺泵，也不肯让同伴独自过桥。赤队合计灯数。",
                    "arena_red_2"=>"你带过桥下的检修班。想让三人回家，也得让赤队拿到水泵。全队合计灯数。",
                    _ if g.mode=="teams"=>"西岸药库靠你保住泵房，全队合计灯数。",
                    _=>"争星核，别人全是对手。",
                };
                let view=format!("{board}\n你是{}席{}{}，攻{}防{}。{habit}{title}所有人同时密封选招。",i+1,p.team,p.name,p.power,p.armor);
                let labels=m.iter().map(|(_,line)|line.clone()).collect::<Vec<_>>();
                RoleQuestion::new(state,&p.id,"arena",&view,&labels)
            }).collect();
            dispatch(state,e,src,questions)
        }).unwrap_or_default();
        menus.iter().enumerate().map(|(i,m)|remote.get(&g.players[i].id)
            .and_then(|k|m.get(*k)).map(|v|v.0).unwrap_or_else(||self.plan(g,i,state.round,m))).collect()
    }
}
