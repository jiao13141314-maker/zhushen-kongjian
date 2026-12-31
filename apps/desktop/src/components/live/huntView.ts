import { drawPerson } from "./sprites";
import { HUNT_H,HUNT_W,placeBadge,projectedSpeaker,splitMagnification,type HuntCameraInput,type HuntProjection } from "./huntCamera";
import { paintHunt3D as renderer } from "./hunt3d";
import { isCliffWorld, isOath } from "./sequence";
import { paintOath } from "./oathPixel";
import type { HuntPainter } from "./huntCamera";
const paintCliff=import.meta.glob<HuntPainter>("./cliffPixel/index.ts",{eager:true,import:"paintCliff"})["./cliffPixel/index.ts"];

// An unavailable WebGL context or one damaged scene must not stop the
// timeline. Keep other locations and other cameras independent.
const unavailable=new Set<string>();
let deviceUnavailable=false;

export function drawHunt(g:CanvasRenderingContext2D,input:HuntCameraInput):HuntProjection{
  const key=input.world+"/"+input.room;
  // Both the main camera and the other rooms enter here. A missing scene
  // or an unavailable device must never route this story through WebGL.
  const cliff=isCliffWorld(input.world);
  if(cliff || isOath(input.world)){
    g.save();
    try{
      g.imageSmoothingEnabled=false;
      const projection=cliff?paintCliff?.(g,input):paintOath(g,input);
      if(projection)return projection;
    }catch(error){
      if(!unavailable.has(key))console.warn("像素场景暂不可用，已切换到现场位置图。",error);
      unavailable.add(key);
    }finally{g.restore()}
    return floorPlan(g,input);
  }
  if(!deviceUnavailable && input.room && !unavailable.has(key)){
    g.save();
    try{
      const projection=renderer(g,input);
      if(projection)return projection;
    }catch(error){
      if(error instanceof Error && /creating WebGL context|WebGL.*not supported/i.test(error.message))
        deviceUnavailable=true;
      else unavailable.add(key);
      console.warn("追猎现场无法启动 3D，已切换到平面位置图。",error);
    }finally{g.restore()}
  }
  return floorPlan(g,input);
}

// A context-less machine still needs to show who is with whom. Keep this
// neutral and label it, with no hint of a prop, attacker or unseen doorway.
function floorPlan(g:CanvasRenderingContext2D,input:HuntCameraInput):HuntProjection{
  const grad=g.createLinearGradient(0,0,0,HUNT_H);
  grad.addColorStop(0,"#07121b");grad.addColorStop(.7,"#1b3340");grad.addColorStop(1,"#0b1420");
  g.fillStyle=grad;g.fillRect(0,0,HUNT_W,HUNT_H);
  g.strokeStyle="#688ea72c";
  g.beginPath();
  for(let x=-960;x<1920;x+=128)for(const dir of [-1,1]){
    g.moveTo(x,0);g.lineTo(x+dir*960,540);
  }
  g.stroke();
  g.fillStyle="#abcad4";g.font="20px Microsoft YaHei";g.fillText("现场位置图",24,506);
  const points:HuntProjection["points"]=[];
  const people=[...input.people,...input.npcs.map(c=>({id:c.name,name:c.name,order:c.style,alive:true,style:c.style}))];
  const spacing=Math.min(182,830/people.length);
  const action=input.hunt?.motion==="call"?input.hunt.lastAction:input.hunt;
  for(const [index,c] of people.entries()){
    const talking=c.name===input.speaker,walk=input.walking?.names.includes(c.name)?input.walking:undefined;
    const focused=c.name===action?.focus,motion=focused?action.motion:"";
    const t=action?.progress??1;
    const hurt=/^(swallow|slip|pin|glass_hit|shove|sink|rescue|black_hand)$/.test(motion);
    const down=!c.alive || ("downed" in c && c.downed) || motion==="still" || motion==="teeth";
    const x=HUNT_W/2+(index-(people.length-1)/2)*spacing;
    const y=320+(index%2)*76+(walk?(walk.entering?1-walk.progress:-walk.progress)*68:0);
    g.save();g.translate(x,y);
    if(talking||focused&&!input.speaker){
      g.strokeStyle=talking?"#ffe698":"#73d7da";g.lineWidth=3;
      g.beginPath();g.ellipse(0,2,42,11,0,0,Math.PI*2);g.stroke();
    }
    g.scale(3,3);
    drawPerson(g,c,down?"down":walk?"walk":talking?"talk":hurt?"hurt":"watch",x<480?1:-1,
      input.time,down?1:t,"style" in c && typeof c.style==="number"?c.style:undefined);
    g.restore();
    points.push({name:c.name,x,y,headY:y-(down?70:115)});
  }
  return {points,floorPlan:true};
}

function viewport(node:HTMLElement,out:HuntProjection){
  const width=node.clientWidth,height=node.clientHeight;
  const zoom=node.closest("[data-split]")?splitMagnification(width,height,out):1;
  const scale=Math.min(width/HUNT_W,height/HUNT_H)*zoom;
  const left=(width-scale*HUNT_W)/2,top=(height-scale*HUNT_H)/2;
  return {width,height,scale,left,top,zoom};
}
export function speechPoint(screen:HTMLElement,out:HuntProjection,speaker:string){
  const point=projectedSpeaker(out,speaker);
  const {width,height,scale,left,top}=viewport(screen,out);
  if(!point || !width || !height)return;
  const heads=out.points.filter(p=>p.name!==speaker && p.visible!==false).map(p=>({
    x:(left+(p.headX??p.x)*scale)/width,y:(top+(p.headY??p.y-90)*scale)/height,feet:(top+p.y*scale)/height
  }));
  const person=out.points.find(p=>p.name===speaker && p.visible!==false);
  return {x:(left+point.x*HUNT_W*scale)/width,y:(top+point.y*HUNT_H*scale)/height,heads,
    feet:person?(top+person.y*scale)/height:undefined};
}

export function positionHuntNames(screen:HTMLElement,input:HuntCameraInput,out:HuntProjection){
  const {width,height,scale,left,top,zoom}=viewport(screen,out);
  if(!width || !height)return;
  const canvas=screen.querySelector("canvas");
  if(canvas)canvas.style.transform=zoom===1?"":"scale("+zoom+")";
  const tags=screen.querySelectorAll<HTMLElement>(".pl-labels [data-person],.pl-labels .pl-civilian");
  const visible=[];
  const heightOnStage=Math.max(0,...out.points.map(p=>p.visible!==false && p.headY!=null?p.y-p.headY:0));
  const faces=out.points.filter(p=>p.visible!==false && p.headY!=null).map(p=>{
    const h=Math.max(8,(p.y-p.headY!)*scale*.55);
    return {name:p.name,x:left+scale*(p.headX??p.x)-h*.5,y:top+scale*p.headY!-1,w:h,h};
  });
  let npc=0;
  for(const el of tags){
    const player=el.dataset.person;
    const name=player?input.people.find(c=>c.id===player)?.name:input.npcs[npc++]?.name;
    const p=name && out.points.find(q=>q.name===name && q.visible!==false);
    el.hidden=!p || !(p.x>=0 && p.x<=HUNT_W && p.y>=0 && p.y<=HUNT_H);
    if(!name||!p || el.hidden)continue;
    if(!player && el.textContent!==name)el.textContent=name;
    el.style.visibility="visible";
    el.classList.toggle("is-speaking",name===input.speaker);
    el.toggleAttribute("data-speaking",name===input.speaker);
    // A prone character's projected origin can be in the middle of
    // their body. Leave the hands and clothing visible during a rescue.
    const pose=input.hunt;
    const recovering=pose?.focus===name && pose.motion==="breath";
    const prone=p.headY!=null && p.y-p.headY<heightOnStage*.57;
    const lift=recovering?Math.max(0,1-input.progress*1.55):0;
    visible.push({el,name,x:left+scale*p.x,y:top+scale*(p.y+Math.max(prone?35:4,lift*40))+2});
  }
  // Fit the badge below the projected feet. If two actors cross, stack the
  // labels temporarily while preserving each badge's horizontal anchor.
  const used:{x:number;y:number;w:number;h:number}[]=[];
  const oath=isOath(input.world) || isCliffWorld(input.world);
  const bubble=oath && input.speaker && screen.querySelector(".lv-speech:not([hidden])");
  if(bubble){
    const r=bubble.getBoundingClientRect(),s=screen.getBoundingClientRect();
    used.push({x:r.left-s.left,y:r.top-s.top,w:r.width,h:r.height});
  }
  const labels=visible.map(v=>({...v,w:v.el.offsetWidth,h:v.el.offsetHeight}));
  for(const item of labels.sort((a,b)=>b.y-a.y)){
    const {el,w}=item;
    // On small screens the name of a rear actor can touch a face in
    // the front row. Slide sideways before covering its own speaker.
    const obstacles=oath
      ?faces.map(f=>f.name===item.name?{...f,h:f.h/.55}:f)
      :faces.filter(f=>f.name!==item.name);
    const box=placeBadge(item,width,height,used,obstacles,oath);
    const {x,y}=box;
    used.push(box);
    el.style.left=x+w/2+"px";
    el.style.top=y+"px";
  }
}
