import type { CaptionMotion } from "./captions";
import type { Stage07 } from "./scene07";
import type { SpeakerPoint } from "./speakers";
import type { Room, Shot } from "./sequence";
import { blocking } from "./choreography";
import { fixtures, handset } from "./mallStage";
import { puppet } from "./puppet";
import { box, detail, glow, heldProp, showSet } from "./props08";
import { drawPerson } from "./sprites";

type Brush=CanvasRenderingContext2D;

export function perform(g:Brush,room:Room,s:Shot,p:number,t:number,age:number,state:Stage07,motion?:CaptionMotion){
  const r=blocking(room,state,s,p,t,motion);
  let mouth:SpeakerPoint|undefined=state.voice;
  if(room.world==="偷天换日")mouth=fixtures(g,room,state,s,t,age,!!r.phone);
  showSet(g,room,state,r,t);
  if(state.voice) {
    const {x,y}=state.voice;
    glow(g,x,y,22,"#f7c19155");
    for(let n=0;n<3;n++){
      const d=2+Math.sin(t/165-n)*2;
      box(g,x+n*3-3,y-d,1,2*d+1,"#fce6ac");
    }
  }
  for(const c of r.cast){
    const speaking=c.name===state.talking && !mouth;
    const rig=r.people[c.name];
    const crouched=c.name==="陈松";
    if(c.costume==="guard"&&state.night?.guard){
      const falls=state.night.guard==="down" && state.night.falling;
      const step=falls?Math.min(1,age/930):1;
      g.save();g.translate(c.x,c.y);
      drawPerson(g,{id:c.name,name:c.name,alive:true,order:c.style},"down",1,step*920,step,c.style);
      if(step>.5){
        box(g,-25,-3,12,5,"#101927");box(g,-24,-2,10,3,"#3d5474");
        if(state.night.guard==="dead" && state.revealed?.includes("B12b")){
          box(g,-20,-10,40,10,"#a7b6b8");box(g,-18,-12,31,6,"#ccd4ce");
          box(g,-14,-6,13,1,"#8194a1");
        }
      }
      g.restore();
      if(speaking)mouth={x:c.x-17,y:c.y-20,source:"npc"};
      continue;
    }
    if(crouched){rig.lower=6;rig.lean=3;rig.nod=.26;box(g,c.x-16,c.y-3,34,3,"#9d774f");}
    const posed=puppet(g,{id:c.name,name:c.name,alive:true,order:c.style},c.x,c.y,t,rig,c.style,c.costume);
    if(crouched) {
      box(g,c.x-2,c.y-7,8,4,"#e2ddbf");box(g,c.x,c.y-6,4,2,"#a2685c");
    }
    if(speaking)mouth={...posed.head,source:"npc"};
  }
  if(r.phone){
    g.save();g.translate(r.phone.x,r.phone.y);
    const scale=.72+.28*Math.min(1,r.play*1.15);
    g.scale(scale,scale);handset(g,0,0,t,false);g.restore();
  }
  const figures=r.figures.sort((u,v)=>Number(u.active)-Number(v.active)||u.y-v.y);
  for(const f of figures){
    if(!f.c.alive || f.pose==="down" || f.pose==="hurt" || f.pose==="heal"){
      g.save();g.translate(f.x,f.y);drawPerson(g,f.c,f.pose,f.dir,t,p);g.restore();
      continue;
    }
    if(f.active && !s.from && s.pose!=="arrive") {
      glow(g,f.x,f.y,17,"#e99d3a36");
      box(g,f.x-12,f.y+2,25,1,"#fbc980");
    }
    const posed=puppet(g,f.c,f.x,f.y,t,f.rig);
    if(f.active && r.subject)heldProp(g,r,posed,f.dir,t,s.label);
  }
  detail(g,r,t);
  return {figures,actor:figures.find(f=>f.active),mouth,localCast:r.cast,guestPoint:undefined};
}

