import { useLayoutEffect, useRef, type ReactNode } from "react";
import type { UiView } from "../../types";
import { backdrop, backdropY } from "./backdrops";
import type { Director } from "./director";
import type { Camera, RoomFeed } from "./roomFeed";
import type { Resident } from "./scene07";
import { isCliff,isOath,roomTitle, type Shot } from "./sequence";
import { CliffWounds } from "./CliffContext";
import { localCharges } from "./oathLines";
import { nameColor } from "./sprites";
import { H, paint, W } from "./stage";
import { cameraInput, HUNT_H, HUNT_W } from "./huntCamera";
import { drawHunt, positionHuntNames } from "./huntView";
import "./roomGrid.css";

export function positionCast(root:HTMLDivElement,defaults:Resident[],frame:ReturnType<typeof paint>,speaker?:string){
  const cast="localCast" in frame?frame.localCast??defaults:defaults;
  for(const [i,el] of Array.from(root.children).entries()){
    const badge=el as HTMLElement,c=cast[i];
    badge.hidden=!c?.label || frame.figures.some(f=>Math.abs(f.x-c.x)<28);
    if(!c || badge.hidden)continue;
    if(badge.textContent!==c.label)badge.textContent=c.label;
    badge.style.left=c.x*100/W+"%";
    badge.style.top=c.y===107?"":Math.min(90,(c.y+6)*100/H)+"%";
    badge.toggleAttribute("data-speaking",c.name===speaker);
  }
}

function IdleRoom({camera,director,hunting}:{camera:Camera;director:Director;hunting:boolean}){
  const {room,guest,roster}=camera;
  const canvas=useRef<HTMLCanvasElement>(null);
  const tags=useRef<HTMLDivElement>(null);
  const locals=useRef<HTMLDivElement>(null);
  const [art,row]=backdrop(room.world!,room.id);
  useLayoutEffect(()=>{
    const g=canvas.current?.getContext("2d");
    if(!g)return;
    const idle:Shot={room,key:"",pose:"watch",actors:[],round:0,label:"",duration:Infinity};
    let request=0,previous=-Infinity;
    let layout:(()=>void)|undefined;
    const size=hunting?new ResizeObserver(()=>layout?.()):undefined;
    if(g.canvas.parentElement)size?.observe(g.canvas.parentElement);
    const render=()=>{
      request=requestAnimationFrame(render);
      // Only the main player owns the clock. Other panes have no queue,
      // no advance signal and no audio, even during a manual replay.
      if(director.time-previous<90)return;
      if(hunting){
        const walking=director.shot.travel && director.progress>0 ? director.shot:undefined;
        const input=cameraInput(room,roster,director.time,false,undefined,walking,director.progress);
        const out=drawHunt(g,input);
        layout=()=>{if(g.canvas.parentElement)positionHuntNames(g.canvas.parentElement,input,out)};
        layout();
        previous=director.time;
        return;
      }
      const frame=paint(g,idle,0,director.time,false,undefined,guest,undefined,undefined,0,roster);
      const {figures,guestPoint}=frame;
      if(locals.current && roster)positionCast(locals.current,roster.cast,frame);
      if(tags.current){
        for(const el of tags.current.children){
          const label=el as HTMLElement;
          const point=label.dataset.person?figures.find(f=>f.c.id===label.dataset.person):guestPoint;
          label.hidden=!point;
          if(point)label.style.left=point.x*100/W+"%";
        }
      }
      previous=director.time;
    };
    render();
    return ()=>{cancelAnimationFrame(request);size?.disconnect()};
  },[director,room,guest,roster,hunting]);
  return <div className="pl-screen">
    {!hunting && <div className={"pl-scenery pl-"+art} style={{backgroundPositionY:backdropY(art,row)}}/>}
    <canvas ref={canvas} width={hunting?HUNT_W:W} height={hunting?HUNT_H:H} aria-hidden="true"/>
    <div ref={tags} className="pl-labels">
      {room.people.map(c=><span key={c.id} data-person={c.id} style={{color:nameColor(c)}}>{c.name}{c.downed?"（倒下）":!c.alive&&"（亡）"}</span>)}
      {guest && <span className="pl-guest">{guest.attendant?.name??guest.name}</span>}
    </div>
    {roster && <div ref={locals} className="pl-labels">{roster.cast.map(c=>
      <span key={c.name} className="pl-civilian">{c.label}</span>)}</div>}
  </div>;
}

type Props={view:UiView; feed?:RoomFeed; place:string; director:Director; children:ReactNode; hunting:boolean};
export function RoomGrid({view,feed,place,director,children,hunting}:Props){
  const grid=useRef<HTMLDivElement>(null);
  const count=feed?.visible.length??1;
  const split=count>1;
  const cliff=split && isCliff(view);
  const id=feed?.active.room.id;
  const stock=(camera?:Camera)=>{
    const n=isOath(view.world_id)?localCharges(camera?.room.hunt):undefined;
    return n!=null && <span className="ol-stock">余 {n} 次</span>;
  };
  useLayoutEffect(()=>{
    const board=grid.current;
    const pane=board?.querySelector<HTMLElement>(".pl-on-air");
    if(!board || !pane || !split)return;
    const follow=()=>{
      if(board.scrollHeight<=board.clientHeight)return;
      const top=pane.offsetTop,bottom=top+pane.offsetHeight;
      if(top<board.scrollTop || pane.offsetHeight>=board.clientHeight)board.scrollTop=top;
      else if(bottom>board.scrollTop+board.clientHeight)board.scrollTop=bottom-board.clientHeight;
    };
    follow();
    // The transcript and control bar can change height while a room is
    // still on air. Scroll this grid only, never the page or the log.
    const observer=new ResizeObserver(follow);
    observer.observe(board);
    observer.observe(pane);
    return ()=>observer.disconnect();
  },[id,count,split]);
  return <>
    <div ref={grid} className="pl-grid" data-count={count}>
      <div className="pl-camera pl-on-air" data-camera={id} data-slot={feed?.visible.indexOf(feed.active)} style={{order:feed?.visible.indexOf(feed.active)}}>
        {split&&<div className="pl-room-name"><strong>{place}</strong>{stock(feed?.active)}<small>当前现场</small></div>}
        {cliff && <CliffWounds frame={feed?.active.room.hunt}/>}
        {children}
      </div>
      {split && feed?.visible.map((c,i)=>c===feed.active?null:
        <div className="pl-camera" key={c.room.id} data-camera={c.room.id} data-slot={i} style={{order:i}}>
          <div className="pl-room-name"><strong>{roomTitle(view,c.room.id)}</strong>{stock(c)}</div>
          {cliff && <CliffWounds frame={c.room.hunt}/>}
          <IdleRoom director={director} camera={c} hunting={hunting}/>
        </div>)}
    </div>
    {!!feed?.others.length&&<div className="pl-other-places">
      {feed.others.map(r=><span key={r.id}>{roomTitle(view,r.id)} · {r.people.map(c=>c.name).join("、")}</span>)}
    </div>}
  </>;
}
