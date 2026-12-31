import { useState, useRef } from "react";
import catalog from "../../../../data/talents/innate.json";
import inborn from "../../../../data/talents/inborn.json";
import general from "../../../../data/talents/personal.json";
import shop from "../../../../data/shop.json";
import { Dialog, Icon } from "./Interface";
import "./talentCodex.css";

const pools = [
  { id:"cautious", name:"谨慎", icon:"eye" },
  { id:"aggressive", name:"进取", icon:"target" },
  { id:"empathetic", name:"共情", icon:"heart" },
] as const;
const kinds=["神赐","个人天赋","通用天赋"] as const;
type Kind=typeof kinds[number];
type Stage={rank:string;name:string;description:string;cost:number;required_clears:number};
type Entry={talent_id:string;name:string;motto:string;description:string;path?:Stage[]};
const books = kinds.map(kind=>{
  const origin=kind==="神赐"?catalog:kind==="个人天赋"?inborn:undefined;
  const talents:Entry[]=origin?.talents??general.talents;
  const names={R01:"沈九",R02:"大孟",R03:"阿岚"};
  return {kind,paths:talents.map((talent,index)=>{
    const owner=origin&&Object.entries(origin.starters).find(([,id])=>id===talent.talent_id)?.[0];
    const starter=owner?names[owner as keyof typeof names]:undefined;
    const pool=origin&&pools.find(p=>origin.recruits[p.id].includes(talent.talent_id));
    const price=kind==="通用天赋"?shop.items.find(item=>item.item_id===talent.talent_id)?.price:null;
    const path=talent.path??[];
    const text=[starter,pool?.name,talent.name,talent.description,talent.motto,
      ...path.flatMap(stage=>[stage.name,stage.description])].join(" ");
    return {...talent,path,starter,pool,price,text,index};
  })};
});

function Astrolabe(){
  return <svg viewBox="-105 -105 210 210" className="destiny" stroke="currentColor" fill="none" aria-hidden="true">
    <circle r="100"/><circle r="96" strokeDasharray="1 5"/><circle r="81"/><circle r="61"/>
    {[0,45,90,135].map(angle=><g transform={"rotate("+angle+")"} key={angle}>
      <path d="M0 -99Q12 -12 62 0Q12 12 0 99Q-12 12 -62 0Q-12 -12 0 -99Z"/>
      <path d="M0 -88V88"/><circle cy="-82" r="2.5" fill="currentColor"/><circle cy="82" r="2.5" fill="currentColor"/>
    </g>)}
    <path d="M0 -53Q5 -4 52 0Q5 4 0 53Q-5 4 -52 0Q-5 -4 0 -53Z" fill="currentColor"/>
  </svg>;
}

// This is a reference book. Its only state is what the player is reading.
export function TalentCodex({onClose}:{onClose:()=>void}){
  const [kind,choose]=useState<Kind>("神赐");
  const paths=books.find(b=>b.kind===kind)!.paths;
  const [query,setQuery]=useState("");
  const [pool,setPool]=useState("all");
  const [active,select]=useState(paths[0].talent_id);
  const list=useRef<HTMLDivElement>(null);
  const shown=paths.filter(t=>(pool==="all"||pool===t.pool?.id)&&t.text.includes(query.trim()));
  const current=shown.find(t=>t.talent_id===active)??shown[0];
  const reset=()=>{setQuery("");setPool("all");list.current?.scrollTo(0,0)};
  return <Dialog title="天赋图鉴" className="talent-codex" onClose={onClose}>
    <nav className="codex-books" aria-label="天赋类别">
      {books.map(b=><button key={b.kind} aria-pressed={kind===b.kind} onClick={()=>{choose(b.kind);reset();select(b.paths[0].talent_id)}}>
        {b.kind}<span>{b.paths.length}</span></button>)}
      <small>{kind==="个人天赋"?"一人一赋 · 终身固定":kind==="神赐"?"主神赐予 · 五阶晋升":"商店学习 · 两个槽位"}</small>
    </nav>
    <div className="codex-panels">
      <section aria-label="天赋目录" className="codex-index">
        <div className="codex-search">
          <input type="search" aria-label="搜索天赋" placeholder="搜天赋、效果或队员" value={query}
            onChange={e=>{setQuery(e.target.value);list.current?.scrollTo(0,0)}}/>
          <span aria-live="polite">{shown.length} / {paths.length}</span>
        </div>
        {kind!=="通用天赋"&&<div className="codex-types" aria-label="按招募性格筛选">
          {[{id:"all",name:"全部"},...pools].map(p=><button key={p.id} aria-pressed={pool===p.id}
            onClick={()=>{setPool(p.id);list.current?.scrollTo(0,0)}}>{p.name}</button>)}
        </div>}
        <div className="codex-scroll" ref={list}>
          {shown.map(t=><button className="codex-line" key={t.talent_id}
            aria-pressed={current===t} onClick={()=>select(t.talent_id)}>
            <Icon name={t.pool?.icon??"power"} size={17}/>
            <span>{t.name}<small>{t.path[t.path.length-1]?.name??"专属 · 固定"}</small></span>
            {t.starter&&<em>{t.starter}</em>}<Icon name="right" size={14}/>
          </button>)}
          {!shown.length&&<button className="link" onClick={reset}>清除搜索和筛选</button>}
        </div>
      </section>
      {current?<section className="codex-page" aria-label={kind==="个人天赋"?"个人天赋详情":"天赋晋升路线"} key={current.talent_id}>
        <header><Astrolabe/>
          <small>第 {String(current.index+1).padStart(2,"0")} 条　·　{current.pool?current.pool.name+"型":current.price+" 个人点数"}{current.starter?"　·　"+current.starter+" 的"+kind:"　·　"+kind}</small>
          <h3>{current.name}{current.path.length>0&&<><Icon name="arrow" size={22}/><span>{current.path[current.path.length-1].name}</span></>}</h3>
          <p>「{current.motto}」</p>
        </header>
        {kind==="个人天赋"?<section className="codex-gift">
          <div className="gift-seal"><Astrolabe/><Icon name={current.pool?.icon??"power"} size={47}/></div>
          <h4>天生具备的能力</h4><p>{current.description}</p>
          <div className="codex-rules"><strong>独一无二　·　不可升级</strong>
            <p>个人天赋在角色出现时确定。每名轮回者都有自己的一项，同一存档里其他人无法获得。阵亡后也会保留这份记录。它不占神赐或商店的槽位。</p>
          </div>
        </section>:<>
        <ol className="codex-path">
          {current.path.map(stage=><li key={stage.rank} data-rank={stage.rank}>
            <b className="grade-seal">{stage.rank}</b>
            <div><div className="grade-label"><h4>{stage.name}</h4>
              <span>{stage.cost?<><i>{stage.cost}</i> 枚印记　·　存活通关 {stage.required_clears} 次</>:kind==="神赐"?"初始神赐":"商店学习"}</span>
            </div><p>{stage.description}</p></div>
          </li>)}
        </ol>
        <div className="codex-rules">
          <strong><Icon name="power" size={16}/>回到主神空间，轮回者自己做决定</strong>
          <p>出战并存活通关得 3 枚印记，神赐生效再得 1 枚。剧本内不能升级。归队后 AI 可以晋升一阶神赐或通用天赋，也可以花 2 枚训练、强化体质，或留到下次。</p>
        </div></>}
      </section>:<div className="codex-empty"><Icon name="compass" size={40}/>没有找到相符的天赋<button className="secondary" onClick={reset}>查看全部 {paths.length} 条</button></div>}
    </div>
  </Dialog>;
}
