import type {HuntCameraInput} from "../huntCamera";
import {Set3D,type Point} from "./kit";
import {middle,late} from "./chase";
type Pt=[number,number,number];
export type Body={name:string;key:string;index:number;kind:"npc"|"ghost"|"player";
  action:string;u:number;x:number;y:number;z:number;yaw:number;tilt:number;pitch:number;
  visible:boolean;scale:number;reflection:boolean;label:boolean};
export type Rope={a:Pt|string;b:Pt|string;color:number;radius:number};
export type Play={bodies:Map<string,Body>;ropes:Rope[];light:number;aim:Point;span:number;lift:number;
 twist:number;flash:number;red:number};
const PI=Math.PI;
export const ease=(t:number,a=0,b=1)=>{const p=Math.min(1,Math.max(0,(t-a)/(b-a)));return p*p*(3-2*p)};
export const mix=(a:number,b:number,k:number)=>a+(b-a)*k;
export const hit=(u:number,start=.62,time=.28)=>Math.sin(PI*Math.max(0,Math.min(1,(u-start)/time)));
export const kName="小康",liu="老刘",han="韩队长",bro="小军";
const heads=[kName,liu,han];
export class Blocking {
  h;action;u;clock;play:Play;focus;other;props;players:string[];present:string[];
  constructor(public s:Set3D,public input:HuntCameraInput){
    const h=input.hunt;
    this.h=h?.motion==="call"&&h.lastAction?h.lastAction:h;
    this.action=this.h?.motion||"establish";
    this.u=this.h!==h?1:input.progress;
    this.clock=input.time;
    this.focus=this.h?.focus||"";this.other=this.h?.other||"";
    this.props=this.h??{};
    this.play={bodies:new Map(),ropes:[],light:1,aim:[...s.center],span:s.zoom,lift:0,twist:0,flash:0,red:0};
    this.players=(h?.cast??input.people.filter(p=>p.alive).map(p=>p.name));
    this.present=Array.isArray(h?.present)?h.present.map(String):input.npcs.map(n=>n.name);
    if(!h&&input.room==="中庭扶梯")this.present=heads;
    for(const part of s.things){
      part.group.visible=true;part.group.position.copy(part.base);
      part.group.scale.set(1,1,1);part.group.rotation.set(0,0,0);
    }
    const defaults:Point[]=[[-3.9,1.54],[3.6,1.14],[-2.4,2.81],[2.3,2.7],[-5.4,2.5],[5,2.7]];
    for(const [i,name] of this.players.entries()){
      const [x,z]=defaults[i%defaults.length];this.body(name,x,z,"idle",Math.atan2(-x,-z))
    }
    for(const [i,name] of this.present.entries()){
      const [x,z]=([[-1.86,-1.85],[1.44,-1.5],[4.87,-1.84]] as Point[])[i%3];this.body(name,x,z,"idle",Math.atan2(-x*.35,2))
    }
  }
  one=(...names:string[])=>names.includes(this.action);
  part=(kind:string)=>this.s.things.find(t=>t.kind===kind)?.group;
  body=(name:string,x:number,z:number,action="idle",yaw=0,u=this.u,key=name):Body=>{
    const player=this.input.people.find(p=>p.name===name);
    const index=player?.order??Math.max(0,this.players.indexOf(name));
    const kind=key.startsWith("*")?"ghost":player||this.players.includes(name)?"player":"npc";
    const body:Body={name,key,x,z,y:0,action,u,yaw,tilt:0,pitch:0,index,kind,visible:true,label:name===key&&name!=="",scale:1,reflection:false};
    if(name)this.play.bodies.set(key,body);
    return body;
  };
  get=(name:string)=>this.play.bodies.get(name);
  set=(name:string,x:number,z:number,action="idle",yaw=0,u=this.u)=>{
    if(!this.get(name))return;
    return this.body(name,x,z,action,yaw,u)
  };
  turn=(name:string,to:string)=>{
    const a=this.get(name),b=this.get(to);
    if(a&&b)a.yaw=Math.atan2(b.x-a.x,b.z-a.z)
  };
  face=(name:string,to:string,x:number,z:number,action="reach",u=this.u)=>{
    this.body(name,x,z,action,0,u);this.turn(name,to)
  };
  ghost=(name:string,x:number,z:number,action="creep",yaw=0,u=this.u)=>{
    const b=this.body(name,x,z,action,yaw,u,"*"+name);b.reflection=true;b.scale=1.04;return b
  };
  copy=(name:string,x:number,z:number,action:string,yaw=0,u=this.u)=>{
    const b=this.body(name,x,z,action,yaw,u,"#"+name);b.reflection=true;return b
  };
  rope=(a:Pt|string,b:Pt|string,color=0xdca74e,radius=.046)=>this.play.ropes.push({a,b,color,radius});
  cam=(x:number,z:number,span:number,twist=0,lift=0)=>{
    this.play.aim=[x,z];this.play.span=span;this.play.twist=twist;this.play.lift=lift
  };
  impact=(k:number,amount=.14)=>{
    this.play.aim[0]+=k*Math.sin(this.u*77)*amount;
    this.play.aim[1]+=k*Math.sin(this.u*96+.58)*amount*.72;
    this.play.red=k*.68;this.play.flash=k*.13
  };
  finish(){
    const {u,play,focus,other,input}=this;
    if(this.one("call")&&focus&&this.get(focus))this.get(focus)!.action="point";
    if(this.one("breath","still")){
      const gone=this.h?.offstage===true;
      const room=this.s.room;
      const x=room==="玻璃连廊"?-.82:room==="洗车房"?-1.88:room==="仓库"?2.16:.06;
      const z=room==="货梯"?-2.16:room==="卸货坡道"?-2.22:.8;
      const t=ease(u,.13,.67);
      if(gone&&this.one("still")){
        this.play.bodies.delete(focus);
        for(const p of this.play.bodies.values())if(!p.reflection){p.yaw=Math.atan2(x-p.x,z-p.z);p.action="fear"}
      }else{
        const p=this.body(focus,x,z,this.action,.54);
        if(gone&&this.one("breath")){p.y=-1.3*(1-t);p.z+=t*.61;p.action=t<.6?"reach":"rise";p.u=ease(t,.5,1)}
      }
      this.cam(.32*x,.4*z,14.1);
    }
    if(this.one("erase")){
      const a=this.get(focus);if(a){a.action="fall";a.u=ease(u,.09,.86);this.cam(a.x*.54,a.z*.54,13,-.06,-.64);this.impact(hit(u,.61,.27))}
    }
    if(this.one("judgment")){
      for(const p of play.bodies.values())if(p.kind==="player")p.action="fear";
      play.light=1-ease(u)*.53;play.red=.18*ease(u)
    }
    if(this.one("shutter")){
      this.play.bodies.clear();this.play.light=1-u*.73;
    }
    if(input.walking){
      const v=input.walking;
      for(const name of v.names){
        const a=this.get(name);if(!a)continue;
        a.z+=v.entering?3.6*(1-v.progress):-3.6*v.progress;
        a.yaw=Math.PI;a.action="run";a.u=v.progress;
      }
    }
    const lead=this.get(focus);const who=this.get(other);
    if(lead&&who&&focus!==other&&lead.action==="idle"&&who.action==="idle")this.turn(other,focus);
    return play
  }
}

export function direct(s:Set3D,input:HuntCameraInput):Play{
 const b=new Blocking(s,input);
 if(s.room==="中庭扶梯")first(b);
 else if(s.room==="鞋店橱窗")shop(b);
 else if(!middle(b))late(b);
 return b.finish()
}

function first(b:Blocking){
 const {body,set,one,part,cam,copy,impact,rope,players,focus,u}=b;
 const live=one("establish","teeth","catch","button","reset","brake","jam","cut_collar","tear");
 const tread=part("tread")!;
 if(live){
   const step=(b.clock*.0022)%1;tread.position.z+=step*.39;tread.position.y-=step*.162;
 }
 set(han,3.86,-.34,live?"fear":"idle",-1.04);
 for(let i=0;i<players.length;i++){
   const [x,z]=([[1.34,1.38],[-3.9,1.8],[3.36,1.92],[-2.29,3.47],[.16,3.58],[5.43,1.12]] as Point[])[i];
   set(players[i],x,z,live?"fear":"idle",Math.atan2(-1.58-x,.58-z));
 }
 if(live){
   const action=one("cut_collar","tear","brake");
   const k=action?ease(u,.56,.93):0;
   body(liu,-1.61,.85+.68*k,"teeth",-.05,u);
   const jumped=one("catch")?ease(u,0,.43):one("teeth","establish")?0:1;
   const n=body(kName,mix(.46,-2.51,jumped),mix(-.15,1.27,jumped)+.63*k,
      jumped===0?"run":one("tear")?"tear":"catch",-4.27,one("catch")?u:1);
   n.y=hit(jumped,0,1)*.93;
   rope([-1.6,.155,.17],liu+"@l",0xb2b99a,.085);
   if(one("button","reset","jam","brake","cut_collar","tear")){
     const btn=one("jam","brake");
     const actor=focus===kName?players[0]:focus;
     if(actor&&actor!==liu&&actor!==han){
       const f=body(actor,btn?.4:-.27,btn?1.11:1.51,one("button","reset")?"crouch":b.action,btn?-2.45:-1.85);
       for(const name of players)if(name!==actor&&b.get(name)!.x>0&&b.get(name)!.x<2){
         b.get(name)!.x=2.66;b.get(name)!.z=1.92
       }
       if(one("cut_collar"))rope(f.key+"@r",[-1.49,.53,.75],0xe2ebef,.048);
     }
     cam(-.87,.44,12.47-.7*ease(u),.02,-1.5);
   }else if(one("teeth"))cam(-.6,.45,16.7-3.05*ease(u),-.05,-1.55);
   else cam(-1.08,.68,13.65+.5*ease(u),.095,-.45);
   if(one("catch","jam","tear","brake"))impact(hit(u,one("catch")?.29:.56,.28));
 }else{
   body(kName,-2.36,1.26,"rub",1.3,one("delay")?.96:u);
   body(liu,-1.02,1.35,"kneel",-1.02,1);
   if(one("delay")){
     copy(kName,1.11,-2.23,"delay",.99,1).scale=.94;
     copy(liu,2.27,-2.33,"kneel",-.97,1).scale=.94;
     cam(.1,-.52,14.5-2.24*ease(u),-.117,-1.07);
   }else cam(-1,.64,13.33,.1,-1.18);
 }
}
function shop(b:Blocking){
 const {body,set,part,cam,one,focus,other,u,players,ghost,copy,rope,impact}=b;
 const slider=part("shade")!,rack=part("rail")!,bench=part("bench")!;
 slider.scale.y=one("shade")?ease(u,.02,.74):.009;
 for(const [i,id] of players.entries()){
   const [x,z]=([[-2.31,2.12],[1.55,2.67],[-4,2.01],[4.54,2.4],[-1,3.7],[3.5,3.6]] as Point[])[i];
   set(id,x,z,"idle",Math.atan2(-x,-2-z))
 }
 set(han,-4.43,-.51,"fear",1.59);
 if(one("kit_out","copy","touch","swallow","shade")){
   if(one("kit_out")){
     body(kName,mix(-1.32,6.32,ease(u)),mix(.79,-.68,ease(u)),"run",1.78);
     body(liu,-2.81,1.08,"crouch",.51).y=.36;
     cam(.5,-.1,16.51);
   }else{
     const step=one("copy")?ease(u,.52,1):1,sw=one("swallow")?ease(u,.15,.68):one("shade")?1:0;
     const x=mix(-2.28,-.34,step);
     body(liu,x,mix(.84,-.97,step)-.83*sw,sw>.2?"drag":step>.95?"reach":"run",2.91,sw>.2?sw:u);
     copy(kName,.1,-2.62,"kneel",-.18,1);
     rope("#"+kName+"@r",[.02,1.12,-1.95],0xe0ae89,.098);
     if(one("swallow"))impact(hit(u,.28,.34),.34);
     cam(-.6,-.6,13.61-1.2*step,-.09,-2)
   }
 }else if(one("kit_in","release")){
   body(liu,.16,one("release")?mix(-1.4,.52,ease(u,.04,.69)):.54,one("release")?"fall":"down",.1,one("release")?u:1);
   if(one("kit_in")){
     body(kName,6.9-5*ease(u,.01,.8),-1.01+1.46*ease(u),u<.68?"run":"fear",-1.19);
   }else if(other)body(other,-.68,1.24,"stumble",2.84);
   cam(.9,-.08,15.0);
 }else if(one("print","badge","offer","point_water","turn_water","pour","spill","axe","edge")){
   const k=one("print")?ease(u):1;
   set(liu,-4.35,.78,"kneel",1.37,1);set(kName,-3.56,1.47,"kneel",3.0,1);
   const at=one("turn_water","pour","spill","axe","edge");
   body(han,mix(-3.83,-.42,k)+Number(at)*1.6,mix(-.7,-1.15,k),one("print")?"kneel":one("axe")?"strike":at?"brace":"reach",at?-.83:2.86);
   const twin=copy(han,.06,-2.62,one("point_water")?"point":one("axe")?"kneel":"reach",-.12);twin.scale=.975;
   if(one("edge")){
     twin.visible=false;
     ghost(bro,.21,mix(-2.26,.84,ease(u)),"crawl",.43).y=-.43;
   }
   cam(-.27,-.57,14.3-.9*k,.04,-2.05)
 }else{
   const k=ease(u,.1,.77);
   body(liu,.06,-1.31,"drag",.01,.78);
   const aid=other&&players.includes(other)?other:players.find(n=>n!==focus);
   const along=one("back","block","withdraw","shade_watch");
   if(along&&aid)body(aid,.17,.28,"pull",Math.PI,.81);
   if(one("bare","belt","ram"))body(focus,.44,.98-k*.56,one("ram")?"shove":"pull",3.21,u);
   if(one("bare","belt"))rope(focus+"@r",liu+"@l",one("belt")?0xa76c3a:0xcf9e75,one("belt")?.071:.092);
   if(one("ram")){rack.position.x-=k*3.7;rack.position.z-=k*1.72;impact(hit(u,.54,.37))}
   if(one("back"))body(focus,-.1,1.42,"pull",2.78);
   if(one("block")){bench.position.x+=2.78*k;bench.position.z-=1.24*k;body(focus,-2.22,-.37,"shove",1.54)}
   if(one("withdraw","shade_watch")){
     rack.position.x+=k*.91;body(focus,1.71,-.59,"shove",2.4);
     ghost(kName,0,-2.49-.8*k,"creep",0,1-k);cam(.72,-.53,12.64,-.18,-1.4)
   }else cam(.1,-.4,13.6,-.04,-1.35)
 }
}
