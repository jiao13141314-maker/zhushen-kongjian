import {Blocking,bro,kName as son,liu,han,hit,ease} from "./blocking";
import type {Point} from "./kit";
const pi=Math.PI;
function crowd(b:Blocking,points:Point[]){
 for(const [j,name] of b.players.entries()){
   const [x,z]=points[j]??[0,.85];
   b.set(name,x,z,"idle",Math.atan2(-x,-z));
 }
}
function car(b:Blocking){
 const {part,one,body,u,focus:f,other:o,impact,set,ghost,cam}=b;
 crowd(b,[[2.92,2.12],[4.22,.34],[.87,3.2],[-1.61,3.6],[5.59,2.11],[6.48,.55]]);
 const k=ease(u,.11,.84);const van=part("van")!;
 van.rotation.y=-.32;
 set(han,2.46,-2.16,"look",-.62);set(son,.39,-.49,"reach",-1.08);set(liu,.13,-1.73,"stumble",-1.38);
 if(one("phone_floor")&&f){body(f,.53,.61,"crouch",-1.56);cam(.6,.44,11.52,-.11,-1.2);return}
 if(one("drain"))part("water")!.scale.x=1-k*.93;
 if(one("reflection","glass_hit")){
   const d=ghost(bro,.74+k*.16,.51+k*1.17,"creep",-.2);d.y=-.63;
   if(one("glass_hit")&&f){body(f,.69,.17,"fall",1.39);impact(hit(u,.39,.31),.35)}
 }
 if(one("door_mat","drive","dark_run")){
   body(f,-.73,.56,one("drive")?"reach":one("dark_run")?"run":"kneel",-1.57);
   if(o&&one("door_mat"))body(o,.39,.02,"stumble",-1.33);
   if(one("drive")){
      van.position.x-=k;van.position.z+=2.83*k;body(f,-1-k,.11+2.53*k,"run",-1.5)
   }else if(one("dark_run"))b.play.light=1-.55*k
 }
 cam(-.65,.2,17.14-.51*k,-.071,-1.22)
}
function wash(b:Blocking){
 const {one,u,focus:f,set,body,part,cam,rope,impact,clock}=b;
 const k=ease(u,.13,.82);
 for(const part of b.s.things)if(part.kind==="brush"){
   part.group.rotation.y=(part.data??1)*clock*.0048;
 }
 crowd(b,[[.93,2.62],[-2.27,2.84],[3.59,2.35],[.34,3.91],[-4.22,3.13],[2.56,3.94]]);
 set(son,-.99,2.42,"fear",2.68);set(liu,-4.54,1.71,"fear",1.64);set(han,4.97,1.68,"look",-1.29);
 const arm=part("arm")!;
 if(one("wind"))part("water")!.scale.x=1-.88*k;
 if(one("gate_up","finish_crank","wind_in"))arm.rotation.z=one("gate_up")?.68+k*.79:.67*k;
 if(one("crank","chain_drop","finish_crank","stop_brush","wet","wind_in","scrape")){
    const x=one("stop_brush")?-3.66:-1.21,z=one("stop_brush")?1:1.74;
    const actor=body(f,x,z,one("chain_drop")?"pull":one("wind_in","scrape")?"drag":"reach",pi-.35);
    if(one("wind_in","scrape")){actor.z-=1.42*k;actor.x-=1.16*k;impact(hit(u,.41,.44))}
    if(one("chain_drop","wind_in"))rope(f+"@r",[-2.01,2.1,-.82],0xdbaa66,.066);
    if(one("crank","finish_crank"))rope(f+"@l",[-1.24,1.17,1.35],0x63392e,.099)
 }
 if(one("rod")){body(han,.18,1.94,"brace",pi);rope([-2.16,1.37,.05],[2.13,1.25,.05],0xb7a067,.087)}
 if(one("waver")){body(han,4.82,.64+1.32*k,"stumble",-.84);cam(2.36,.2,12.55,-.21,-1.61);return}
 if(one("bolt"))body(han,1.33,2.6-4.37*k,"crawl",pi);
 cam(0,.19,17.12,0,.4)
}
function slope(b:Blocking){
 const {one,u,focus:f,other:o,part,body,players,rope,play,impact,set,copy,ghost,cam}=b;
 const k=ease(u,.09,.79);
 const door=part("exit")!,mat=part("rubber")!;
 door.position.y=one("roll","crush","rush","stay","shutter")?1.72-1.69*k:one("latch")?1.36+.73*k:1.39;
 const p=b.h?.slopeSide;
 const right=one("right_dry")||p===1;
 const a=right?1:-1;
 const father=b.present.includes(liu),both=father&&b.present.includes(son);
 const person=father?liu:son;
 mat.visible=b.h?.rubber===true||one("lay");
 if(one("lay"))mat.scale.z=Math.max(.01,k);
 crowd(b,[[-3.44,.46],[3.58,1.33],[-3.66,2.9],[.23,3.86],[3.61,3.48],[2.31,4.16]]);
 set(han,3.47,-1.78,"look",-1.08);
 set(son,1.47,-1.71,"kneel",-.18,1);
 set(liu,-1.81,-1.23,"fear",2.09);
 const bait=one("twice","left_dry","right_dry","bandage","lost_voice","dry_line","tow_left","tow_right","tow_back","tow_rope","join","long_arm","haul_up","open_drain","kneel","dried","sever","strap","prop","extra","short_belt","drain_loss","safe_pull","hook_wet","rope_hand");
 if(one("slip")){
   body(f,-.05,-.45+k*1.89,"fall",.91);impact(hit(u,.47,.34))
 }
 if(bait){
   if(both){
     const q=body(son,1.53*a,-.83,"kneel",-a*.67,1);q.y=.17;
     const shade=copy(son,-1.94*a,.012,"reach",.89*a,.94);
     const drift=one("dried","kneel","sever","rope_hand","safe_pull")?k:0;
     shade.y=.06-1.96*drift;
     if(!one("twice"))rope(shade.key+"@l",[-.61*a+.16*u,.58,.77],0xb3b9a0,.096);
   }else if(one("dry_line","lost_voice","join"))ghost(o||"水里的声音",-1.14,.13,"creep",1.12).y=-.51;
   const victim=set(person,.08,1.48,"drag",pi-.15,.91);
   if(victim){
      if(one("tow_left","tow_right","tow_back","kneel")){
         victim.x=(one("tow_left")?-1:one("tow_right")?1:a)*1.17*k;victim.z-=k;
      }
      if(one("drain_loss"))victim.y=-k*1.72;
      if(one("safe_pull","rope_hand")){victim.z-=2.12*k;victim.action="rise";victim.u=k;}
   }
   if(players.includes(f)){
     if(one("prop")){body(f,-3.85,-2.08,"lift",-2.83);rope(f+"@r",[-4.16,2.16,-3.1],0xffbe75,.078)}
     else{
       body(f,both?.82:-.92,2.72,one("sever")?"strike":"pull",pi+.16);
       if(one("tow_rope","strap","short_belt"))rope(f+"@r",person+"@r",0xeead71,.062);
     }
   }
   if(one("rope_hand","hook_wet")){
     const head=ghost("牵引钩",-2.5+k,1.52-.39*k,"creep",1.23);
     head.y=one("hook_wet")?-1.42:-1.22+.61*k;
     rope([-4.1,.49,2.61],head.key+"@r",0xc9984a,.075);
     rope(head.key+"@r",[.22,.29,.78],0xc9984a,.07)
   }
   if(one("long_arm","extra")){const d=ghost("长臂",-.87,3.56,"crawl",pi);rope(d.key+"@r",person+"@r",0xbcb9a4,.143)}
   cam(-.05,.26,14.8-k*.47,.04,1.51)
 }else if(one("through")){
    for(const [i,p] of [...play.bodies.values()].filter(x=>x.name!==f).entries()){
      const t=ease(u,.02+i*.051,.57+i*.045);
      p.x=(i%3-1)*1.19;p.z=-.63-t*3.86;p.action="crawl";p.yaw=pi;p.u=t;
      p.visible=t<.96
    }
    body(f,2.94,-2.16,"lift",-2.8);
    cam(.03,-1.39,13.92,-.07,-1.43)
 }else if(one("sleeves","sink_han")){
    body(han,.83,1.42,one("sleeves")?"kneel":"drag",-.76).y=one("sink_han")?-1.44*k:0;
    ghost(bro,-.77,1.56,"reach",1.28).y=-.44
 }else if(one("latch","roll","stay","rush","foam","crush")){
    for(const p of play.bodies.values())if(p.name!==f)p.visible=false;
    if(one("latch")){body(f,.89,-1.43,"lift",pi);cam(.18,-1.12,12.46,.08,-1.3);return}
    const closing=one("crush","stay");
    const q=body(f,.49,-1.22-(closing?1.67:2.85)*k,closing?"fall":one("rush")?"run":"crawl",pi);
    q.y=closing?.052:.132;
    if(one("stay","foam"))ghost(bro,-.94,.22-k*1.9,"pounce",pi);
    if(one("crush","roll"))impact(hit(u,.63,.27));
    cam(.11,-1.73,12.86,-.11,-1.7)
 }else cam(.14,-.08,16.72,-.11,-.12)
}
function breakfast(b:Blocking){
 const {players,u,one,body,set,focus:f}=b;
 crowd(b,[[-3.27,.58],[2.91,1.99],[-1.98,2.63],[-5.22,1.68],[4.9,1.45],[.21,3.51]]);
 set(han,-4.38,-2.17,"idle",1.12);
 set(son,.74,.31,"idle",-1.23);set(liu,-.56,.39,"reach",1.33);
 if(one("hands","breakfast")){set(son,.68,.31,"reach",-1.44);b.rope(son+"@r",liu+"@l",0x83775c,.075)}
 if(one("bench","return"))set(f,-1.18,1.88,"kneel",.53,1);
 if(one("hem"))set(f,-3.94,-3.36,"crawl",3.15);
 if(one("outside_ghost"))b.ghost(bro,3.88,2.72,"idle",-2.41);
 if(!players.length)body("摊主",3.32,-1.44,"idle",-1.3);
 b.cam(.01,.11,15.81-1.33*ease(u),.075,-1.14)
}
export function egress(b:Blocking){
 switch(b.s.room){
  case "地下车库":return car(b);
  case "洗车房":return wash(b);
  case "卸货坡道":return slope(b);
  case "东门外":return breakfast(b);
 }
}
