import { useEffect, useRef, type ReactNode } from "react";
import { edition10, edition11, cliffId } from "../scenarioInfo";

const paths = {
  play: "M7 4l13 8-13 8z", pause: "M8 5v14M16 5v14",
  next: "M5 5l11 7-11 7zM19 5v14", arrow: "M4 12h16m-6-6 6 6-6 6",
  right: "m9 5 7 7-7 7", left:"m15 5-7 7 7 7", down: "m5 9 7 7 7-7",
  close: "M5 5l14 14M19 5 5 19", check: "m4 12 5 5L20 6",
  book: "M12 6C9 4 5 4 2 5v14c3-1 7-1 10 1 3-2 7-2 10-1V5c-3-1-7-1-10 1v14",
  team: "M14 8a4 4 0 1 1-8 0 4 4 0 1 1 8 0ZM2 20c0-4 3-6 8-6s8 2 8 6M17 5a3 3 0 0 1 0 6m2 4c2 1 3 2 3 5",
  bag: "M5 7h14l2 14H3L5 7Zm4 3V6a3 3 0 0 1 6 0v4",
  archive: "M3 4h18v5H3zM5 9v11h14V9m-9 4h4",
  settings: "M3 7h4m4 0h10M3 17h10m4 0h4M11 7a2 2 0 1 1-4 0 2 2 0 1 1 4 0Zm6 10a2 2 0 1 1-4 0 2 2 0 1 1 4 0Z",
  menu: "M4 6h16M4 12h16M4 18h16", home: "M3 11 12 3l9 8M5 10v11h5v-7h4v7h5V10",
  target: "M21 12a9 9 0 1 1-9-9m5 9a5 5 0 1 1-5-5m0 5 6-6m-1-1 3-3v2h2l-3 3-2-2Z",
  power: "M12 2Q13 11 22 12 13 13 12 22 11 13 2 12 11 11 12 2Zm7 0v5m-2.5-2.5h5",
  heart: "M12 21 4 13C-3 6 7-1 12 7c5-8 15-1 8 6Z",
  map: "M3 6l6-3 6 3 6-3v15l-6 3-6-3-6 3zm6-3v15m6-12v15",
  note: "M5 3h14v18H5zm4 5h6m-6 4h6m-6 4h4",
  log: "M3 12a9 9 0 1 0 2.6-6.4L3 8m0-5v5h5m4-1v5l4 2",
  pin: "M20 10c0 6-8 12-8 12S4 16 4 10a8 8 0 1 1 16 0Zm-5 0a3 3 0 1 1-6 0 3 3 0 1 1 6 0Z",
  eye: "M2 12Q12-3 22 12 12 27 2 12Zm13 0a3 3 0 1 1-6 0 3 3 0 0 1 6 0Z",
  info: "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0ZM12 16v-5m0-3V7.8",
  compass: "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0Zm-5-4-2.6 5.4L8 16l2.6-5.4Z",
  award:"M16 12l3 9-7-4-7 4 3-9m10-4A6 6 0 1 1 6 8a6 6 0 0 1 12 0Z",
  alert:"M12 3 2 21h20L12 3Zm0 6v5m0 3v.1", minus:"M4 12h16",
  reset:"M4 7v5h5M4 12a8 8 0 1 1 2 5",
  save:"M4 3h13l4 4v14H3V3h1Zm3 0v6h9V3M7 21v-8h10v8",
};
export function Icon({ name, size=18 }: { name:keyof typeof paths; size?:number }) {
  return <svg className="ui-icon" width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true"><path d={paths[name]}/></svg>;
}

export function Brand() {
  return <div className="identity">
    <svg width="46" height="46" viewBox="0 0 48 48" fill="none" stroke="currentColor" strokeWidth="1.4" aria-hidden="true">
      <path d="M24 2 39 24 24 46 9 24Z"/><path d="M2 24Q24 4 46 24 24 44 2 24Z"/>
      <circle cx="24" cy="24" r="10"/><path d="M24 14Q25 23 32 24 25 25 24 34 23 25 16 24 23 23 24 14Z" fill="currentColor"/>
      <path d="M15 9A18 18 0 0 0 7 19M33 9a18 18 0 0 1 8 10M7 29a18 18 0 0 0 8 10m26-10a18 18 0 0 1-8 10"/>
    </svg><strong>主神空间</strong>
  </div>;
}

const scenes: Record<string, string> = {
  誓约之血:"oath-city", 请再上来一位:"old-stage", 末班渡船:"last-ferry",
  偷天换日:"night-patrol", 妈妈来过了:"school-gate", 第三个劫匪:"jeweller",
  无光的灯塔:"beacon", 闹鬼屋:"haunting", 雪线来电:"snowline", 纸人开席:"bridal", 锈海擂台:"shipyard",
  沉城第九站:"rooftop-post", 零点退房:"midnight-checkout", 请勿替人答到:"night-rollcall",
  存档点失火了:"burning-checkpoint", 替身先杀青:"final-doubletake",
  双城夺灯:"twin-light", 碎星角斗场:"starfall-arena", 雾钟公馆:"fog-bell"
};
export const artKey = (id?:string) => edition11&&id===cliffId?"cliff-ward":id && Object.prototype.hasOwnProperty.call(scenes,id) ? scenes[id] : "unmapped";
export function Portrait({ person }: { person: {id:string; name:string} }) {
  // Recruits keep the same portrait when their order changes or a slot is reloaded.
  const recruit = /^REC-([A-F0-9]{8})-(\d+)(?:-(\d+))?$/i.exec(person.id);
  if (recruit) {
    const index = (parseInt(recruit[1],16) + (Number(recruit[2])-1)*4 + (Number(recruit[3]??1)-1)*2)%9;
    const backgroundPosition = (index%3)*50+"% "+Math.floor(index/3)*50+"%";
    return <span className="portrait recruit" aria-hidden="true" style={{backgroundPosition}}/>;
  }
  if(edition11){
    const slot=["R01","R02","R03","R04","R05","ward-王鹭","ward-李拓","ward-张宇","ward-程诗蕾"].indexOf(person.id);
    if(slot!==-1)return <span className="portrait ward-face" aria-hidden="true" style={{backgroundPosition:(slot*12.5)+"% 50%"}}/>;
  }
  if(edition10&&/^R0[1-5]$/.test(person.id)){
    return <span className="portrait oath-face" aria-hidden="true" style={{backgroundPosition:(Number(person.id.slice(-1))-1)*25+"% 50%"}}/>;
  }
  const known = ["R01","R02","R03"].includes(person.id);
  return <span className={"portrait "+(known?person.id:"unknown")} aria-hidden="true">{known?null:person.name.slice(0,1)}</span>;
}

export function Health({hp,max,alive=true}:{hp:number;max:number;alive?:boolean}) {
  const ratio=Math.max(0,Math.min(100,100*hp/Math.max(1,max)));
  return <span className={"health "+(ratio<=30?"critical":"")}>
    <span className="life-meter" aria-hidden="true"><i style={{width:ratio+"%"}}/></span>
    <span>{!alive?"阵亡":ratio<=30?"危急":"生命"} {hp}/{max}</span>
  </span>;
}

// Use a native dialog for focus containment and keyboard dismissal. A death decision
// always takes precedence over other panels and can only close through its choices.
export function Dialog({title,onClose,children,className="",fixed=false}:{
  title:string;onClose:()=>void;children:ReactNode;className?:string;fixed?:boolean;
}){
  const ref=useRef<HTMLDialogElement>(null);
  useEffect(()=>{const d=ref.current!; d.showModal();return ()=>d.close()},[]);
  return <dialog ref={ref} className={"game-dialog "+className} aria-label={title}
    onCancel={e=>{e.preventDefault();if(!fixed)onClose()}}
    onClick={e=>{if(e.target===e.currentTarget&&!fixed)onClose()}}>
    <div className="dialog-body">
      <header className="dialog-heading"><h2>{title}</h2>{!fixed&&<button type="button" className="round-button" aria-label="关闭" onClick={onClose}><Icon name="close"/></button>}</header>
      {children}
    </div>
  </dialog>;
}
