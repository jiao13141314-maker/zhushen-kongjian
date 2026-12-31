import type { Person, HuntFrame, Room, Shot } from "./sequence";
import type { Resident, Stage07 } from "./scene07";
import type { Caption } from "./captions";

export const HUNT_W=960, HUNT_H=540;
export type HuntCameraInput={
  world:string;
  room:string;
  people:Person[];
  npcs:Resident[];
  hunt?:HuntFrame;
  progress:number;
  time:number;
  speaker?:string;
  text:string;
  active:boolean;
  walking?:{names:string[];entering:boolean;progress:number};
};
export type HuntPoint={
  name:string;
  /** Feet and head in 960 x 540 canvas pixels, measured from top left. */
  x:number;y:number;headX?:number;headY?:number;visible?:boolean;
};
export type HuntProjection={
  points:HuntPoint[];
  mouth?:{x:number;y:number};
  floorPlan?:boolean;
};
export type HuntPainter=(ctx:CanvasRenderingContext2D,input:HuntCameraInput)=>HuntProjection|undefined|null;

// A split pane can be almost square. Crop a little of the empty sides
// only if all projected people, their hands and their tags still fit.
export function splitMagnification(width:number,height:number,out:HuntProjection){
  if(!width || !height || out.floorPlan)return 1;
  let span=out.mouth?Math.abs(out.mouth.x-HUNT_W/2):-1;
  for(const p of out.points)if(p.visible!==false){
    span=Math.max(span, Math.abs(p.x-HUNT_W/2),Math.abs((p.headX??p.x)-HUNT_W/2));
  }
  if(span<0)return 1;
  return Math.max(1,Math.min(1.36,height*HUNT_W/(width*HUNT_H),HUNT_W/(2*(span+94))));
}

export function cameraInput(room:Room,roster:Stage07|undefined,time:number,active:boolean,
  cue?:Caption,shot?:Shot,progress=0):HuntCameraInput{
  const walking=shot?.from && shot.actors.some(id=>room.people.some(c=>c.id===id))?{
    names:room.people.filter(c=>shot.actors.includes(c.id)).map(c=>c.name),
    entering:progress>=.5,progress:progress>=.5?progress*2-1:progress*2
  }:undefined;
  return {world:room.world??"",room:room.id,people:room.people,npcs:roster?.cast??[],
    hunt:room.hunt,progress:room.hunt?.progress??1,time,active,walking,
    speaker:cue?.kind==="台词"?cue.speaker:undefined,
    text:cue && cue.kind!=="私聊"?cue.text:""};
}

export function projectedSpeaker(data:HuntProjection,name:string){
  const point=data.points.find(p=>p.name===name && p.visible!==false);
  const x=data.mouth?.x??point?.headX??point?.x;
  const y=data.mouth?.y??point?.headY??(point?point.y-90:undefined);
  if(x==null || y==null || !(x>=0&&x<=HUNT_W&&y>=0&&y<=HUNT_H))return;
  return {x:x/HUNT_W,y:y/HUNT_H};
}

export type Neighbour={x:number;y:number;feet:number};
type Box={x:number;y:number;w:number;h:number};

// Keep badges close to feet. Look to either side before stacking when
// the feet of a rear actor project onto the face of the person in front.
export function placeBadge(b:Box,width:number,height:number,used:Box[],faces:Box[],packed=false){
  const {w,h}=b;
  const clipX=(x:number)=>Math.max(2,Math.min(width-w-2,x));
  const clipY=(y:number)=>Math.max(2,Math.min(height-h-2,y));
  const x=clipX(b.x-w/2),y=clipY(b.y);
  const intersects=(left:number,top:number,a:Box)=>
    left<a.x+a.w+2 && left+w+2>a.x && top<a.y+a.h+1 && top+h+1>a.y;
  let best={x,y},score=Infinity;
  const consider=(left:number,top:number,limit=Math.max(32,w*1.25))=>{
    const u=clipX(left),v=clipY(top);
    if(used.some(a=>intersects(u,v,a)))return;
    const shift=Math.abs(x-u),distance=Math.abs(y-v);
    if(shift>limit)return;
    const cost=shift+distance*(v<y?1.65:1.12)+(faces.some(a=>intersects(u,v,a))?h*3.6:0);
    if(cost<score){best={x:u,y:v};score=cost}
  };
  consider(x,y);
  if(score>0){
    for(const a of [...faces,...used]){
      if(!intersects(x,y,a))continue;
      consider(a.x-w-3,y);consider(a.x+a.w+3,y);
      consider(x,a.y+a.h+2);
    }
    for(let i=1;i<10;i++){
      consider(x,y+(i%2?1:-1)*Math.ceil(i/2)*(h+2));
    }
  }
  // A crowded phone camera can run out of vertical space. Search the
  // nearest free gap beside the stack before covering another name.
  if(packed && !Number.isFinite(score)){
    const rows=[y,...used.flatMap(a=>[a.y-h-2,a.y+a.h+2])];
    for(const top of rows){
      consider(x,top,width);
      for(const a of used){
        consider(a.x-w-3,top,width);
        consider(a.x+a.w+3,top,width);
      }
    }
  }
  return {...best,w,h};
}
// Slide along the top of another actor's head while keeping the pointer
// over the speaker. If neither side fits, minimise the area obscured.
export function clearHeads(heads:Neighbour[],width:number,height:number,tip:number,
  x:number,y:number,boxW:number,boxH:number){
  const gap=Math.min(26,Math.max(9,height*.063));
  const left=Math.max(6,tip-boxW+14),right=Math.min(width-boxW-6,tip-14);
  const nearby=heads.filter(p=>p.y*height<y+boxH+3 && p.feet*height>y);
  if(!nearby.length)return {x,y};
  const cost=(at:number)=>nearby.reduce((sum,p)=>{
    const a=p.x*width-gap,b=p.x*width+gap;
    return sum+Math.max(0,Math.min(at+boxW,b)-Math.max(at,a));
  },0);
  let best=x,score=cost(x);
  if(!score)return {x,y};
  for(const p of nearby)for(const edge of [p.x*width-boxW-gap,p.x*width+gap]){
    if(left>right)break;
    const candidate=Math.min(right,Math.max(left,Math.round(edge)));
    const loss=cost(candidate)+Math.abs(candidate-x)*.05;
    if(loss<score){best=candidate;score=loss}
  }
  // A line can fill the entire narrow pane. Leave a short leader between
  // the tail and the original anchor rather than covering the next face.
  let top=y;
  for(const p of nearby)if(p.x*width+gap>best+1 && p.x*width-gap<best+boxW-1)
    top=Math.min(top,Math.floor(p.y*height)-boxH-5);
  return {x:best,y:Math.max(4,top,y-Math.min(60,Math.round(.16*height)))};
}
