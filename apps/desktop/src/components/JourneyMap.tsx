import { useEffect, useMemo, useRef, useState } from "react";
import { journey, placeName, type Visit } from "../journey";
import type { UiView } from "../types";
import { Icon, Portrait } from "./Interface";
import "./journey.css";

export function JourneyMap({view}:{view:UiView}){
  const route=useMemo(()=>journey(view),[view]);
  const {rooms,people,visits,present,occupied,together}=route;
  const [focus,setFocus]=useState<string>();
  const grid=useRef<HTMLDivElement>(null);
  const [wide,setWide]=useState(false);
  useEffect(()=>{
    const el=grid.current!;
    const observer=new ResizeObserver(([entry])=>setWide(entry.contentRect.width>=486));
    observer.observe(el);
    return ()=>observer.disconnect();
  },[]);
  const cols=Math.min(rooms.length||1,wide?3:2);
  const coords=rooms.map((_,i)=>{
    const y=Math.floor(i/cols), x=y%2?cols-1-i%cols:i%cols;
    return {x,y};
  });
  const paths=new Map<string,{from:number;to:number}>();
  const latest=visits[visits.length-1];
  for(const v of visits){
    if(!v.from||v.room===v.from)continue;
    const from=rooms.findIndex(r=>r.id===v.from),to=rooms.findIndex(r=>r.id===v.room);
    if(from>=0&&to>=0)paths.set([from,to].sort().join("-"),{from,to});
  }
  const match=focus&&rooms.some(r=>r.id===focus)?focus:undefined;
  const active=match||latest?.room||view.scene_id;
  const logs=visits.filter(v=>!match||v.room===match||v.from===match).slice(match?0:-4).reverse();
  const meetings=new Map(visits.filter(v=>v.met.length>0).map(v=>[v.room,v.round]));
  const label=(id:string)=>placeName(view,id);
  const names=(ids:string[])=>ids.map(id=>people.find(c=>c.id===id)?.name).filter(Boolean).join("、");
  const summary=(v:Visit)=>{
    const where=v.from?label(v.from)+" → "+label(v.room):label(v.room);
    const text=v.from?(v.label||"抵达"):v.label;
    return <li key={v.key}><time>第 {v.round} 回合</time><span><b>{names(v.actors)}</b>　{text}
      {v.met.length>0&&<strong> · 与{names(v.met)}会合</strong>}
      <small>{where}</small></span></li>;
  };
  return <section className="journey" aria-label="小队行动地图">
    <header><h3><Icon name="map"/>小队行踪</h3>
      <span role="status">{occupied.size>1?"分头行动 · "+occupied.size+" 处":
        !occupied.size?"无人存活":together?"已会合":people.filter(c=>c.alive).length===1?"单人行动":"同处一地"}</span>
    </header>
    <div className="journey-party">
      {people.map(c=><button key={c.id} type="button" aria-pressed={match===present.get(c.id)}
        onClick={()=>setFocus(match===present.get(c.id)?undefined:present.get(c.id))}>
        <Portrait person={c}/><span><b>{c.name}{!c.alive?" · 阵亡":""}</b>{label(present.get(c.id)!)}</span>
      </button>)}
    </div>
    <div className="journey-grid" ref={grid} style={{gridTemplateColumns:"repeat("+cols+",minmax(0,1fr))"}}>
      <svg aria-hidden="true" viewBox={"0 0 "+100*cols+" "+100*Math.ceil(rooms.length/cols)} preserveAspectRatio="none">
        {[...paths].map(([key,{from,to}])=>{
          const a=coords[from], b=coords[to], dx=Math.abs(a.x-b.x),dy=Math.abs(a.y-b.y);
          // Loop around the outside of intervening cards on a return trip.
          const x1=50+100*a.x,y1=50+100*a.y,x2=50+100*b.x,y2=50+100*b.y;
          const bend=dx>1||dy>1||dx*dy>0;
          const d=bend?"M"+x1+" "+y1+" V"+(y1-50)+" H"+(x2-50)+" V"+y2+" H"+x2:
            "M"+x1+" "+y1+" L"+x2+" "+y2;
          return <path key={key} d={d} vectorEffect="non-scaling-stroke"
            className={rooms[from].id===active||rooms[to].id===active?"linked":undefined}/>;
        })}
      </svg>
      {rooms.map((r,i)=>{
        const occupants=people.filter(c=>present.get(c.id)===r.id);
        const residents=occupants.map(c=>c.name+(c.alive?"":" · 阵亡")).join("、");
        const meeting=meetings.get(r.id);
        return <button type="button" key={r.id} style={{gridArea:(coords[i].y+1)+" / "+(coords[i].x+1)}}
          className={occupied.has(r.id)?"occupied":undefined} aria-pressed={r.id===match}
          title={r.name+(residents?" · "+residents:"")} onClick={()=>setFocus(match===r.id?undefined:r.id)}>
          <b>{r.name}</b><small>{residents||(meeting?"第 "+meeting+" 回合会合":"已到过")}</small>
        </button>;
      })}
    </div>
    <div className="journey-log">
      <h4>{match?label(match)+" · 足迹":"最近行动"}
        {match?<button className="link" onClick={()=>setFocus(undefined)}>显示全部</button>:<small>点地点查看足迹</small>}
      </h4>
      {logs.length?<ol>{logs.map(summary)}</ol>:<p>{view.match_view?.headline||"小队已抵达，行动后会在这里留下足迹。"}</p>}
    </div>
  </section>;
}
