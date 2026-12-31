//! 双城夺灯与碎星角斗场。角色只依据上一拍的公开状态同时选择。
//! 场上的护甲与角色真实生命隔离。对手不进名册，比赛结果与角色账本一同存档。
mod incidents;
mod actors;
mod season;

use crate::{combat::character_combat_stats, events::EventBuilder, state::EngineState};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const TEAMS: &str = "双城夺灯";
pub const FREE: &str = "碎星角斗场";
const BLUE: &str = "青队";
const RED: &str = "赤队";

#[derive(Clone, Serialize, Deserialize)]
struct Fighter {
    id: String,
    name: String,
    team: String,
    hp: i32,
    max_hp: i32,
    shield: i32,
    score: i32,
    action: String,
    target: String,
    speech: String,
    // 本回合计划和内部决策权重不进入观战视图。
    power: i32,
    armor: i32,
    aggression: i32,
    reading: i32,
    order: u64,
    strikes: u32,
}

#[derive(Serialize, Deserialize)]
struct Match {
    mode: String,
    last_round: u32,
    goal: i32,
    headline: String,
    phase: String,
    players: Vec<Fighter>,
    winner: Option<String>,
    winner_id: Option<String>,
    #[serde(default)]
    outside: incidents::Incidents,
    // 只在 2.0.0 开新场时创建。没有此字段的旧赛局原样续打。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    season: Option<season::Story>,
}

// 与骰子流独立。按赛前种子、席位和回合稳定打破同分，重载不重抽。
fn draw(seed:u64, seat:usize, round:u32, salt:u64) -> u64 {
    let mut x = seed.wrapping_add(1).wrapping_mul(6364136223846793005)
        .wrapping_add((seat as u64).wrapping_mul(1442695040888963407))
        .wrapping_add(u64::from(round)*1777).wrapping_add(salt);
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    x.wrapping_mul(2685821657736338717)
}

impl Match {
    fn open(s:&EngineState) -> Result<Self,String> {
        let teams=s.world.world_id==TEAMS;
        let ids=s.alive_character_ids();
        let bounds=crate::party::party_size(&s.world.world_id);
        if !(bounds.min..=bounds.max).contains(&ids.len()) {
            return Err(format!("《{}》出战人数与规则不符",s.world.name));
        }
        let mut players=Vec::new();
        for (seat,id) in ids.iter().enumerate() {
            let c=s.character(id).ok_or("缺少参赛者")?;
            let stats=character_combat_stats(s,c);
            let hp=c.status.max_hp.clamp(8,22)+4;
            players.push(Fighter {
                id:id.clone(), name:c.name.clone(), team:if teams {BLUE.into()} else {String::new()},
                hp,max_hp:hp, shield:0, score:0, action:String::new(),target:String::new(),
                speech:String::new(),power:stats.attack.clamp(2,15),armor:stats.defense.clamp(1,12),
                reading:c.attributes.observation+c.attributes.social/2+stats.check_bonus,
                aggression:match c.risk_preference.as_str() {"高"=>4,"低"=>-3,_=>0},
                order:draw(s.seed,seat,0,9107),strikes:0,
            });
        }
        if teams {
            // 对面同样使用下面的决策函数。三名常驻对手的取舍、耐久和攻防不同。
            for (i,(name,hp,power,armor,aggression)) in
                [("闻霜",15,6,3,-2),("陈烈",17,8,3,4),("杜青羽",15,6,4,1)]
                .iter().copied().take(ids.len()).enumerate() {
                players.push(Fighter{
                    id:format!("arena_red_{i}"),name:name.into(),team:RED.into(),hp,max_hp:hp,
                    shield:0,score:0,action:String::new(),target:String::new(),speech:String::new(),
                    power,armor,aggression,reading:4,order:draw(s.seed,i+ids.len(),0,9107),strikes:0,
                });
            }
        }
        let revised = s.world.world_data_version == "2.0.0";
        if revised {
            for p in &mut players {
                if let Some(c) = s.character(&p.id) {
                    p.max_hp = c.status.max_hp.saturating_add(4);
                    p.hp = p.max_hp;
                }
            }
        }
        Ok(Match{
            mode:if teams{"teams".into()}else{"free".into()}, last_round:0,
            goal:if revised { if teams {7*ids.len() as i32} else {10} }
                 else if teams{4*ids.len() as i32}else{7}, phase:"入场".into(),headline:s.world.description.clone(),
            season:revised.then(||season::Story::new(players.len(),s.seed)),
            players,winner:None,winner_id:None,outside:Default::default(),
        })
    }

    fn same_side(&self,i:usize,j:usize)->bool {
        i==j || self.mode=="teams" && self.players[i].team==self.players[j].team
    }

    fn points(&self,i:usize)->i32 {
        self.players.iter().enumerate().filter(|(k,_)| self.same_side(i,*k)).map(|(_,p)| p.score).sum()
    }

    fn plan(&self,i:usize,round:u32) -> Play {
        let me=&self.players[i];
        if me.hp<=0 {return Play::Out;}
        let teams=self.mode=="teams";
        let mut threats=self.players.iter().enumerate()
            .filter(|(j,p)|p.hp>0 && !self.same_side(i,*j))
            .map(|(j,p)| {
                // 追赶快要获胜的人，低血量时会尝试尽快击破对方护甲。
                let threat=self.points(j)*3+p.score*2+if p.hp<5 {7}else{0}
                    +if p.action.contains("取灯")||p.action.contains("拾星"){4}else{0}
                    +(draw(me.order,j,round,3)%8) as i32;
                (threat,j)
            }).collect::<Vec<_>>();
        threats.sort_unstable_by(|a,b|b.cmp(a));
        let Some(&(_,j))=threats.first() else{return Play::Guard;};
        let rival=&self.players[j];
        let noise=|salt| (draw(me.order,i,round,salt)%11) as i32;
        let ahead=self.points(i)>=self.points(j);
        let finish=self.points(i)+2>=self.goal;
        let mut score_take=14+noise(13)+if finish {10}else{0};
        let mut score_guard=9+noise(73)-me.aggression;
        let mut score_hit=9+noise(27)+me.aggression;
        if me.hp<=6 {score_guard+=7;}
        if !teams && me.score+1>=self.goal {score_guard+=20;}
        if !ahead && self.points(j)+2>=self.goal {score_hit+=7;}
        if rival.hp<=4 {score_hit+=7;}
        if rival.shield>0 {score_hit-=5;}
        if !teams && rival.strikes>0 {score_guard+=5;}
        if me.strikes>=2 {score_hit-=10;}
        if me.action.starts_with("护送")||me.action.starts_with("固守"){score_guard-=7;}
        if teams {
            // 分工按场上席位轮转，人数减少后自动补上腾出的职责。
            let side=self.players.iter().enumerate().filter(|(k,p)| p.hp>0&&self.same_side(i,*k))
                .map(|(k,_)|k).collect::<Vec<_>>();
            if side.len()>1 {
                if side[(round as usize-1)%side.len()]==i {score_take+=7;}
                else if side[round as usize%side.len()]==i {score_hit+=6;}
                else {score_guard+=4;}
            }
        }
        if score_hit>=score_guard.max(score_take) {Play::Strike(j)}
        else if score_guard>=score_take {Play::Guard}
        else {Play::Take}
    }

    fn resolve(&mut self,round:u32,field:&str,seed:u64,choices:&actors::Orders) {
        let teams=self.mode=="teams";
        let n=self.players.len();
        // 先冻结意图，再统一结算。早出手的人不能读取同拍其他人的选择。
        let plays=(0..n).map(|i|choices.get(&i).copied().unwrap_or_else(|| self.plan(i,round))).collect::<Vec<_>>();
        let effects=self.outside.resolve(seed,round,field,&self.players,&plays);
        let mut hit=vec![false;n];
        let mut incoming=vec![0;n];
        let mut defenses=vec![0;n];
        let mut predicted=vec![false;n];
        let mut targets=vec![String::new();n];
        let mut voices=vec![String::new();n];
        for (i,play) in plays.iter().enumerate() {
            let me=&self.players[i];
            match *play {
                Play::Out=>(),
                Play::Guard=>{
                    defenses[i]+=if teams {4+me.armor/4} else {6+me.armor/3};
                    if teams {
                        let weakest=(0..n).filter(|&k|k!=i && self.same_side(i,k)&&self.players[k].hp>0)
                            .min_by_key(|&k|self.players[k].hp);
                        if let Some(k)=weakest {
                            defenses[k]+=2;
                            targets[i]=self.players[k].id.clone();
                            voices[i]=format!("{}，我替你挡这一下。",self.players[k].name);
                        }
                    } else {voices[i]="先护住手里的碎片。".into();}
                }
                Play::Strike(j)=>{
                    let target=&self.players[j];
                    let swing=(draw(me.order,j,round,31)%3) as i32;
                    // 散斗中，观察与交际高的人更能读出进攻信号。先前连续突袭越多，
                    // 下一次越容易被看穿。识破时本次突袭没能打断收集。
                    let insight=(8*(target.reading-2)+10*me.strikes.min(2) as i32).clamp(4,52);
                    if !teams && plays[j]==Play::Take && draw(me.order,j,round,611)%100 < insight as u64 {
                        predicted[j]=true;
                    } else if !effects[j].escorted {
                        hit[i]=true;
                        incoming[j]+=(3+(me.power-target.armor)/3+swing).clamp(2,7);
                    }
                    targets[i]=target.id.clone();
                    voices[i]=if target.hp<=5 {
                        format!("{}的护甲快碎了。",target.name)
                    } else if teams {
                        format!("封住{}的回城路！",target.name)
                    } else {format!("不能再让{}拿星了。",target.name)};
                }
                Play::Take=>{
                    voices[i]=if teams {
                        if me.team==BLUE {"我走桥下，替我看着上面。"} else {"灯在我这里，绕到桥头接应！"}
                    } else if me.hp<=6 {"再拿一片，赌这一把。"} else {"趁他们交手，我去拿星。"}
                    .into();
                }
            }
        }
        // 缩圈是竞技实现的终局规则，不使用全局回合上限强制结算。
        let storm=if round>=6 {1_i32<<((round-6).min(5))}else{0};
        let mut damage=vec![0;n];
        for i in 0..n {
            damage[i]=(incoming[i]-defenses[i]).max(0);
        }
        for i in 0..n {
            let p=&mut self.players[i];
            if plays[i]==Play::Out {
                p.action="离场".into();p.speech.clear();p.target.clear();p.shield=0;
                continue;
            }
            p.target=targets[i].clone();
            p.speech=voices[i].clone();
            p.shield=defenses[i];
            let loss=damage[i]+storm+effects[i].impact;
            p.hp=(p.hp-loss).max(0);
            let (label,points)=match plays[i] {
                Play::Take if damage[i]+effects[i].impact>0 => (if teams{"取灯被截"}else{"拾星被打断"},0),
                Play::Take => (if teams{"取灯"}else{"拾星"},2),
                Play::Guard => (if teams{"护送"}else{"固守"},1),
                Play::Strike(j) => (if teams{"截击"}else{"突袭"},i32::from(hit[i] && damage[j]>0)),
                Play::Out=>unreachable!(),
            };
            p.strikes=if matches!(plays[i],Play::Strike(_)){p.strikes+1}else{0};
            let points=points+effects[i].bonus;
            p.score+=points;
            p.action=label.into();
            if predicted[i] {p.action.push_str(" · 识破突袭");}
            if points>0 {p.action.push_str(&format!(" +{points}"));}
            if let Play::Strike(j)=plays[i] {
                if !hit[i] || damage[j]==0 {p.action.push_str(" · 被挡住");}
            }
            if effects[i].bonus>0 {p.action.push_str(" · 场外援助");}
            if loss>0 {p.action.push_str(&format!(" · 护甲 −{loss}"));}
            if p.hp==0 {p.action.push_str(" · 离场");}
        }
        self.last_round=round;
        self.phase=if storm>0 {format!("收缩 −{storm}")}else{format!("第 {round} 拍")};
        self.finish();
        if self.winner.is_none() {
            self.outside.warn(seed,round,teams,&plays);
        }
    }

    fn finish(&mut self) {
        let teams=self.mode=="teams";
        let sides=if teams {vec![0,self.players.len()/2]}else{(0..self.players.len()).collect()};
        let mut table=sides.into_iter().map(|i| {
            let hp=self.players.iter().enumerate().filter(|(j,_)|self.same_side(i,*j)).map(|(_,p)|p.hp).sum::<i32>();
            let alive=self.players.iter().enumerate().filter(|(j,p)|p.hp>0&&self.same_side(i,*j)).count();
            (self.points(i),hp,alive,self.players[i].order,i)
        }).collect::<Vec<_>>();
        let left=table.iter().filter(|v|v.1>0).count();
        let reached=table.iter().any(|v|v.0>=self.goal && v.1>0);
        self.headline=if teams {format!("青队 {}　∶　{} 赤队　·　目标 {} 灯",table[0].0,table[1].0,self.goal)}
            else {format!("剩余 {} 人　·　集齐 {} 枚碎片获胜",left,self.goal)};
        if left>1&&!reached {return;}
        if left>0 {table.retain(|v|v.1>0);}
        table.sort_unstable_by(|a,b|b.cmp(a));
        let i=table[0].4;
        let p=&self.players[i];
        let name=if teams {p.team.clone()}else{p.name.clone()};
        self.winner=Some(name.clone());
        self.winner_id=Some(if teams {p.team.clone()}else{p.id.clone()});
        self.phase="终场".into();
        let cause=if left==1 {"守到最后"}
            else if table[0].0==table[1].0 {
                if table[0].1!=table[1].1 {"同分，剩余护甲更厚"}
                else if table[0].2!=table[1].2 {"同分，留场人数更多"}
                else {"同分，凭赛前先手顺位胜出"}
            } else if left==0 {"同拍出局，按得分决胜"}
            else if table[1].0>=self.goal {"同拍达标，得分更高"}
            else {"率先达标"};
        self.headline=if teams {
            format!("{name}{cause}，青队 {} ∶ {} 赤队。",self.points(0),self.points(self.players.len()/2))
        } else {format!("{name}{cause}，以 {} 枚碎片赢得星核。",p.score)};
    }
}

#[derive(Clone,Copy,PartialEq)]
enum Play { Out, Take, Guard, Strike(usize) }

pub fn step(state:&mut EngineState,events:&mut EventBuilder)->Result<(),String> {
    step_with_roles(state,events,None)
}

pub(crate) fn step_with_roles(
    state:&mut EngineState, events:&mut EventBuilder, source:Option<&mut dyn crate::command::DecisionSource>,
)->Result<(),String> {
    let mut game=if state.scenario_state.is_null() {Match::open(state)?}
        else {serde_json::from_value(state.scenario_state.clone()).map_err(|e|format!("还原竞技场失败：{e}"))?};
    let round=state.round;
    if game.last_round==round {return Ok(());}
    if game.last_round.saturating_add(1)!=round || game.winner.is_some() {return Err("竞技回合与存档不符".into());}
    let teams=game.mode=="teams";
    let field=state.fact_value(&state.world.starting_scene_id,if teams{"江风"}else{"星雨"})
        .and_then(Value::as_str).unwrap_or("平缓").to_owned();
    if let Some(mut story) = game.season.take() {
        story.play(&mut game,state,events,source,&field)?;
        game.season = Some(story);
        return commit(state,game);
    }
    // 额外获得的装备、血统与主神支援在下一拍生效。竞技护甲不回填角色生命。
    for p in &mut game.players {
        if let Some(c)=state.character(&p.id) {
            let stats=character_combat_stats(state,c);
            p.power=stats.attack.clamp(2,15);
            p.armor=stats.defense.clamp(1,12);
            p.reading=c.attributes.observation+c.attributes.social/2+stats.check_bonus;
        }
    }
    let choices=if let Some(src)=source.filter(|src|src.has_role_choices()) {
        game.orders(state,events,src,&field)
    } else { actors::Orders::new() };
    game.resolve(round,&field,state.seed,&choices);
    let corr=format!("arena-{round}");
    let actor=game.players.iter().filter(|p|!p.speech.is_empty()).max_by_key(|p|draw(p.order,1,round,12));
    if let Some(p)=actor {
        events.push("CommunicationSent",Some(&p.id),None,
            json!({"kind":"public","body":p.speech,"name":p.name}),
            "public","program",round,&corr,state.save_seq);
    }
    let mut text=game.headline.clone();
    if round==1 {
        text.push_str("。竞技护甲归零只会离场。留意场外异象，前兆只持续一拍。");
    }
    if let Some(notice)=&game.outside.notice {
        let stage=match notice.status.as_str() {"omen"=>"前兆","struck"=>"场外","passed"=>"消散",_=>"赛况"};
        events.push("KeeperBeatPlayed",Some("system"),None,
            json!({"title":format!("{stage} · {}",notice.title),"narration":notice.detail,"incident":notice}),
            "public","program",round,&corr,state.save_seq);
    }
    let results=game.players.iter().filter(|p|p.action!="离场")
        .map(|p|format!("{}{}",p.name,p.action)).collect::<Vec<_>>().join("，");
    events.push("KeeperBeatPlayed",Some("system"),None,
        json!({"title":game.phase,"narration":format!("{text}　{results}"),"arena":true}),
        "public","program",round,&corr,state.save_seq);
    commit(state,game)
}

fn commit(state:&mut EngineState,game:Match)->Result<(),String> {
    let teams = game.mode=="teams";
    if let Some(won)=game.winner_id.as_deref() {
        if teams && won==RED {
            state.objectives_impossible=true;
        } else {
            let holder=if teams {&game.players[0].id} else {won};
            let clues=state.clues.entry(holder.to_string()).or_default();
            if !clues.iter().any(|c| c=="竞技胜印"){clues.push("竞技胜印".into());}
            state.refresh_objectives();
        }
    }
    state.scenario_state=serde_json::to_value(game).map_err(|e|e.to_string())?;
    Ok(())
}

pub fn victory_bonus(state:&EngineState,id:&str)->i32 {
    if state.world.world_id==FREE && state.scenario_state.get("winner_id").and_then(Value::as_str)==Some(id)
        && state.world_ended.as_ref().is_some_and(|e| e.reason=="world_cleared") {30} else {0}
}

pub fn project(state:&EngineState)->Value {
    let Ok(game)=serde_json::from_value::<Match>(state.scenario_state.clone()) else {return Value::Null;};
    let players=game.players.iter().map(|p|json!({
        "id":p.id, "name":p.name, "team":p.team, "hp":p.hp, "max_hp":p.max_hp, "alive":p.hp>0,
        "shield":p.shield, "score":p.score, "action":p.action, "target":p.target, "speech":p.speech,
    })).collect::<Vec<_>>();
    let mut result=json!({"mode":game.mode,"goal":game.goal,"phase":game.phase,"headline":game.headline,"players":players});
    if let Some(winner)=game.winner {result["winner"]=json!(winner);}
    if let Some(note)=game.outside.notice {result["incident"]=json!(note);}
    result
}

pub(crate) fn active(state: &EngineState) -> bool {
    matches!(state.world.world_id.as_str(), TEAMS | FREE)
}

pub(crate) fn closed(state: &EngineState) -> bool {
    active(state) && state.scenario_state["winner"].is_string()
}

/// 一次预警只允许一次改写。没有前兆时无需花费神力。
pub(crate) fn rewrite_open(state: &EngineState) -> bool {
    if !active(state) { return true; }
    let (fact, original) = if state.world.world_id == TEAMS { ("江风", "微风") } else { ("星雨", "稀疏") };
    !closed(state) && state.scenario_state.pointer("/outside/notice/status").and_then(Value::as_str)==Some("omen")
        && state.fact_value(&state.world.starting_scene_id, fact).and_then(Value::as_str)==Some(original)
}
