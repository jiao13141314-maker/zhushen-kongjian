//! 沿用角色卡、3D6、场景次数和装备适用范围。只有竞技护甲承受伤害。
use super::*;
use crate::{combat::character_combat_stats, innate, arena::incidents::Effect};
use maingodspace_core::{
    check::{CheckContext, resolve_check},
    innate::Benefit,
    model::{CheckAttr, CheckType, Difficulty},
};

// 天赋依据 scene_by_character 判断同伴。只在同步计算期间缩小可帮助者集合。
// 不更改真实的参战名单、生命、角色位置存档或对外投影。
fn on_side<R>(state:&mut EngineState, g:&Match, i:usize, f:impl FnOnce(&mut EngineState)->R)->R {
    let all=state.scene_by_character.clone();
    state.scene_by_character.retain(|id,_| g.players.iter().enumerate()
        .any(|(k,p)| g.same_side(i,k) && p.hp>0 && p.id==*id));
    let value=f(state);
    state.scene_by_character=all;
    value
}

impl Story {
    pub(super) fn stats(&self,g:&mut Match,state:&mut EngineState) {
        for i in 0..g.players.len() {
            if g.players[i].hp<=0 {continue;}
            let Some((stats,reading))=on_side(state,g,i,|s|{
                let c=s.character(&g.players[i].id)?;
                let stats=character_combat_stats(s,c);
                let reading=c.attributes.observation+c.attributes.social/2+stats.check_bonus;
                Some((stats,reading))
            }) else {continue};
            let p=&mut g.players[i];
            p.power=stats.attack;
            p.armor=stats.defense;
            p.reading=reading;
        }
    }

    fn roll(&self, g:&Match, i:usize, m:Move, state:&mut EngineState, e:&mut EventBuilder, result:&mut Outcome) {
        use CheckAttr::*;
        use Difficulty::*;
        let p=&g.players[i];
        let teams=g.mode=="teams";
        let (label,attr,skill,tool,dc)=match m {
            Move::Hit(j)=>{
                let hard=self.traced(g,i,j) || g.players[j].strikes>=2;
                (if teams{"截击"}else{"突袭"},Body,"强袭","strike",if hard {Simple}else{Normal})
            }
            Move::Trail(_)=>(if teams{"辨认灯油"}else{"追频"},Observation,"情报搜集",
                if teams{"survey_room"}else{"scan_signal"},Normal),
            Move::Take if self.seats[i].pledge || self.seats[i].cargo>0=>return,
            Move::Take if !teams && self.seats[i].bands & self.channel!=0 =>return,
            Move::Take=>(if teams{"辨灯芯"}else{"分离声轨"},Observation,"情报搜集",
                if teams{"survey_room"}else{"scan_signal"},Normal),
            Move::Guard if teams=>("稳住灯架",Will,"安抚","brace",Normal),
            Move::Pledge|Move::Offer(_)=>("商定接应",Social,"谈判","negotiate",Simple),
            _=>return,
        };
        let card=state.character(&p.id).cloned();
        let check=card.as_ref().map_or(0,|c|character_combat_stats(state,c).check_bonus);
        let modifiers=[check];
        let mut ctx=CheckContext {
            seed:state.seed, round:state.round, action_order:i as u32, character_id:&p.id,
            check_id:label, attr_value:card.as_ref().map_or_else(||
                if attr==Body {p.power/2} else if attr==Observation {p.reading} else {3},
                |c|c.attributes.get(attr)),
            skill_level:card.as_ref().map_or(1,|c|c.skills.get(skill).copied().unwrap_or(0)),
            equipment:card.as_ref().map_or(&[][..],|c|c.equipment.as_slice()),
            action_id:tool, other_modifiers:&modifiers,difficulty:dc,re_roll_index:0,
        };
        // 构造临时检定语义供通用天赋选择器识别。它不进入行动队列，不发线索或伤害。
        let mut action=state.world.scenes[0].legal_actions[0].clone();
        action.action_id=label.into();
        action.check_attr=Some(attr);
        action.check_type=CheckType::Check;
        action.difficulty=dc;
        action.success_effects=match m {
            Move::Hit(_)=>vec!["strike:竞技护甲".into()],
            Move::Trail(_)|Move::Take=>vec!["gain_clue:现场痕迹".into()],
            _=>vec![],
        };
        action.failure_effects.clear();
        let bonus=innate::check_boost(state,&action,&ctx);
        let full=[check,bonus.as_ref().map_or(0,|b|b.amount)];
        ctx.other_modifiers=&full;
        let resolved=resolve_check(&ctx,&state.constants.checks);
        result.checked=resolved.outcome.success;
        result.roll=format!("{} {}/{}",label,resolved.outcome.total,resolved.outcome.target);
        if card.is_some() {
            ctx.action_id=label;
            innate::finish_check(state,e,&ctx,&resolved,bonus,&format!("arena-{}",state.round));
        }
    }

    pub(super) fn escort(&self,g:&Match,i:usize)->Option<usize> {
        (0..g.players.len()).filter(|&j|i!=j && g.same_side(i,j) && g.players[j].hp>0)
            .min_by_key(|&j|(-self.seats[j].cargo,g.players[j].hp,j))
    }

    pub(super) fn contest(&self,g:&Match,state:&mut EngineState,e:&mut EventBuilder,t:&mut Turn,weather:&[Effect]) {
        let teams=g.mode=="teams";
        let corr=format!("arena-{}",t.round);
        for (i,&m) in t.moves.iter().enumerate() {
            if m==Move::Out {continue;}
            on_side(state,g,i,|s|self.roll(g,i,m,s,e,&mut t.results[i]));
            let o=&mut t.results[i];
            match m {
                Move::Guard=>{
                    o.shield+=if teams {4+g.players[i].armor/2+2*i32::from(o.checked)} else {5+g.players[i].armor/2};
                    if let Some(j)=self.escort(g,i) {
                        o.target=Some(j);
                        t.results[j].shield+=3;
                    }
                }
                Move::Hit(j)|Move::Trail(j)|Move::Accept(j)=>o.target=Some(j),
                Move::Offer(j)=>{o.target=Some(j);o.shield+=1+2*i32::from(o.checked);}
                Move::Pledge=>o.shield+=1+2*i32::from(o.checked),
                _=>{}
            }
        }
        let mut blocked=t.results.iter().map(|o|o.shield).collect::<Vec<_>>();
        // 一面盾只抵扣一次。命中、贡献及可抢走的碎片均按赛前固定顺位分配。
        let mut attacks=t.moves.iter().enumerate().filter_map(|(i,m)|match m {
            Move::Hit(j)=>Some((g.players[i].order,i,*j)), _=>None,
        }).collect::<Vec<_>>();
        attacks.sort_unstable();
        for (_,i,j) in attacks {
            let a=&g.players[i];
            let b=&g.players[j];
            let tracked=self.traced(g,i,j);
            let r=&mut t.results[i];
            let label=if teams {"截击"}else{"突袭"};
            r.action=label.into();
            if tracked {r.action.push_str(" · 循迹");}
            let ferried=weather[j].escorted || self.seats[j].pledge && t.moves[j]==Move::Guard;
            if !r.checked || ferried {
                r.action.push_str(if ferried {" · 渡船接走"} else {" · 落空"});
                continue;
            }
            // 前两拍的浮栅或隔音罩只允许打乱作业，不消耗护甲。
            if t.round<=2 {
                if blocked[j]>0 {r.action.push_str(" · 被挡住");continue;}
                r.hit=true;
                r.action.push_str(" · 隔障干扰");
                t.results[j].stopped=true;
                continue;
            }
            let raw=a.power-b.armor+2*i32::from(tracked);
            let guard=if tracked {blocked[j].min(2)}else{blocked[j]};
            let force=raw.max(1);
            blocked[j]-=force.min(guard);
            let loss=(force-guard).max(0);
            if loss==0 {r.action.push_str(" · 被挡住");continue;}
            let hp=b.hp-t.results[j].loss;
            if hp<=0 {t.results[i].action.push_str(" · 同拍已破甲");continue;}
            t.results[i].hit=true;
            t.results[i].action.push_str(&format!(" · 命中 {}",loss.min(hp)));
            t.results[j].loss+=loss.min(hp);
            t.results[j].stopped=true;
            // 使用含盾的原始伤害，即使防御完全挡下也不得虚报额外输出。
            if let Some(card)=state.character(&a.id).cloned() {
                on_side(state,g,i,|s|innate::record_combat(s,e,&card,Benefit::Attack,raw-guard,hp,&corr));
            }
            if let Some(card)=state.character(&b.id).cloned() {
                on_side(state,g,j,|s|innate::record_combat(s,e,&card,Benefit::Armor,raw-guard,hp,&corr));
            }
        }
        for (i,r) in t.results.iter_mut().enumerate() {
            let net=if !teams && self.net==Some(i) && t.moves[i]!=Move::Guard {2} else {0};
            let danger=(net+weather[i].impact).min(g.players[i].hp-r.loss);
            if danger>0 {
                let harm=on_side(state,g,i,|s|innate::guard_damage(s,e,&g.players[i].id,danger,&corr));
                r.loss+=harm;
                if weather[i].impact>0 && harm>net {r.stopped=true;}
            }
        }
    }
}
