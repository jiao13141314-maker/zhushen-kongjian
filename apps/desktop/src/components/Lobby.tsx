import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import type { RosterPreview, ScenarioOption } from "../types";
import { partyFor, partyLabel } from "../party";
import { mallWorlds, edition07, collectionEdition, edition09, edition10, edition11, huntEdition, case08, identity08, ready08, availableMember as canJoin, orderedWorlds, scenarioCategories, scenarioInfo } from "../scenarioInfo";
import { artKey, Brand, Dialog, Health, Icon, Portrait } from "./Interface";
import "./lobby.css";

type Props = {
  worlds:ScenarioOption[]; roster:RosterPreview[]; world?:ScenarioOption; selected:string[];
  setWorld:(id:string)=>void; setSelected:(ids:string[])=>void;
  onHelp:()=>void; onSettings:()=>void; onArchive:()=>void; onMenu?:()=>void; onTalents?:()=>void;
  onLearn:()=>void; onStart:()=>void; onResume?:()=>void; busy:boolean;
  native:boolean; learned:boolean; loading:string; error?:string; hasAI:boolean; solWeb?:boolean;
  notice:React.ReactNode;
};

type BrowserProps = {
  worlds: ScenarioOption[];
  active?: ScenarioOption;
  onPick: (world:ScenarioOption)=>void;
  modal?: boolean;
  busy: boolean;
};

function WorldBrowser({worlds,active,onPick,modal=false,busy}:BrowserProps) {
  const [filter,setFilter]=useState("全部");
  const list=useRef<HTMLDivElement>(null);
  const note=filter==="长线"
    ? ["不用一次走完","进度会自动保存。离开前点「暂停」，再回主菜单。想保留某个回合，可以在「存档管理」里另存一份。"]
    : filter==="穿越"
    ? ["从人物的处境看起","序章可以来回翻阅。开局后切到「对话」，看看每个人在意什么。"]
    : null;
  const categories=scenarioCategories.filter(c=>worlds.some(w=>scenarioInfo(w).category===c));
  const matches=filter==="全部" || !categories.some(c=>c===filter)
    ? worlds : worlds.filter(w=>scenarioInfo(w).category===filter);

  useEffect(()=>{
    const grid=list.current;
    if (!grid) return;
    const tile=grid.querySelector<HTMLButtonElement>('[aria-pressed="true"]');
    if (!tile) { grid.scrollTop=0; return }
    const rect=grid.getBoundingClientRect(), box=tile.getBoundingClientRect();
    if (box.top<rect.top) grid.scrollTop+=box.top-rect.top-4;
    if (box.bottom>rect.bottom) grid.scrollTop+=box.bottom-rect.bottom+4;
  },[active?.world_id,filter]);

  const move=(e:KeyboardEvent<HTMLDivElement>)=>{
    if(e.altKey || e.metaKey || e.ctrlKey || !(e.target instanceof HTMLButtonElement))return;
    const grid=e.currentTarget;
    const buttons=Array.from(grid.querySelectorAll<HTMLButtonElement>("button"));
    const cols=getComputedStyle(grid).gridTemplateColumns.split(" ").length;
    const i=buttons.indexOf(e.target);
    const spansRow=i===0 && buttons[1]?.offsetTop>buttons[0]?.offsetTop;
    const next=({ArrowLeft:i-1,ArrowRight:i+1,ArrowDown:i+(spansRow?1:cols),ArrowUp:i-cols,
      Home:0,End:buttons.length-1} as Record<string,number>)[e.key];
    if (typeof next!=="number")return;
    e.preventDefault();
    buttons[Math.max(0,Math.min(buttons.length-1,next))]?.focus();
  };

  return <div className="world-browser">
    {!modal && <div className="world-browser-head">
      <h2><Icon name="map" size={21}/>选择剧本</h2>
      <span>{filter==="全部"?"共 "+worlds.length+" 部":matches.length+" / "+worlds.length+" 部"}</span>
    </div>}
    {categories.length>1 && <div className="world-filters" role="group" aria-label="剧本分类">
      {["全部",...categories].map(c=><button key={c} type="button" aria-pressed={filter===c} disabled={busy}
        onClick={()=>{
          setFilter(c);
          if(list.current)list.current.scrollTop=0;
          if(!modal&&c!=="全部"&&scenarioInfo(active).category!==c){
            const first=worlds.find(w=>scenarioInfo(w).category===c);
            if(first)onPick(first);
          }
        }}>{c}</button>)}
    </div>}
    <div className={"world-tiles"+(!modal&&matches.length>8?" full-catalogue":!modal&&matches.length<=4?" by-category":"")} ref={list} role="group" aria-label="切换剧本" onKeyDown={move}>
      {matches.map(w=>{
        const info=scenarioInfo(w);
        const selected=w.world_id===active?.world_id;
        const first=w.world_id==="无光的灯塔";
        return <button key={w.world_id} type="button" className={"world-tile "+artKey(w.world_id)}
          aria-pressed={selected} aria-label={w.name} disabled={busy} onClick={()=>onPick(w)}
          title={[w.name,info.genre,info.difficulty,partyLabel(w),info.duration].join(" · ")+"\n"+info.tip+
            (info.omen?"\n含罕见预警，可在封面查看。":"")}>
          <span className="tile-type">{first?"新手推荐":!modal&&matches.length>8?info.genre.split("·")[0].trim():info.genre}</span>
          <span className="tile-name">{w.name}{info.omen&&<Icon name="alert" size={14}/>}</span>
          <span className="tile-facts"><span>{info.difficulty}</span><i/>{partyLabel(w)}
            {matches.length<=(modal?1:4)&&<><i/>{info.duration}</>}
          </span>
          {modal&&matches.length===1&&<span className="tile-overview">{info.synopsis}</span>}
          {selected&&<span className="tile-check"><Icon name="check" size={15}/></span>}
        </button>
      })}
    </div>
    {note&&matches.length<=(modal?1:2)&&<div className="library-note">
      <h3><Icon name={filter==="长线"?"save":"log"}/>{note[0]}</h3>
      <p>{note[1]}</p>
    </div>}
  </div>;
}

export function Lobby(p:Props){
  const {roster,selected,native,learned}=p;
  const worlds=edition07?mallWorlds(p.worlds):orderedWorlds(p.worlds);
  const focused=edition07||collectionEdition;
  const world=collectionEdition?(case08(p.world?.world_id)?p.world:undefined)
    :edition07?worlds.find(w=>w.world_id===p.world?.world_id):p.world;
  const episode=collectionEdition?case08(world?.world_id):undefined;
  const [showPicker,setPicker]=useState(false);
  const [showOmen,setOmen]=useState(false);
  // A direct link can mount the lobby before either preview has arrived.
  // When returning from a tutorial, keep the player's own full roster.
  const waitingForPreview=useRef(!worlds.length || !roster.length);
  const ready=useRef(false);
  const library=worlds.length>2&&!focused;
  const availableMember=(c:RosterPreview)=>collectionEdition?canJoin(c):c.hp>0;
  const alive=roster.filter(availableMember);
  const ids=alive.map(c=>c.id);
  const activeIds=ids.filter(id=>selected.includes(id));
  const info=scenarioInfo(world);
  const omen=info.omen;
  const party=partyFor(world);
  const recommended=(w?:ScenarioOption)=>{
    const {min,max,recommended:amount}=partyFor(w);
    return ids.slice(0,Math.max(min,Math.min(max,amount)));
  };
  const choose=(w:ScenarioOption)=>{
    setPicker(false);
    if(w.world_id===world?.world_id)return;
    p.setWorld(w.world_id);
    p.setSelected(recommended(w));
  };
  // Scenarios and the roster arrive independently. Never overwrite a manual pick
  // when a status message, a save or another dialog updates the parent.
  useEffect(()=>{
    if (ready.current || !worlds.length || !roster.length) return;
    ready.current=true;
    const first=worlds[0];
    if(collectionEdition){
      if(world)p.setSelected(recommended(world));
      return;
    }
    if(edition07){
      p.setWorld(first.world_id);
      p.setSelected(recommended(first));
      return;
    }
    const fullRoster=selected.length===roster.length;
    const initialSelection=world?.world_id===p.worlds[0].world_id && fullRoster;
    const newPreview=initialSelection || (waitingForPreview.current && fullRoster);
    if(!world || (initialSelection && world.world_id!==first.world_id)){
      choose(first);
    }else if (activeIds.length!==selected.length || selected.length<party.min ||
      selected.length>party.max || (newPreview && party.recommended<selected.length)){
      p.setSelected(recommended(world));
    }
  },[world,roster,p.worlds]);

  const hasRoom=activeIds.length<party.max;
  const toggle=(id:string)=>{
    if(activeIds.includes(id))p.setSelected(activeIds.filter(x=>x!==id));
    else if(hasRoom)p.setSelected([...activeIds,id]);
  };
  const count=activeIds.length;
  const short=alive.length<party.min;
  const problem=short?"需要至少 "+party.min+" 人，当前仅 "+alive.length+" 人存活。"+(huntEdition?"请检查队员的生命值。":collectionEdition?"请回主菜单换一个剧本。":edition07?"请返回主菜单查看存档。":"请换一个剧本。"):
    count<party.min?"还需选择 "+(party.min-count)+" 名队员才能出战。":
    count>party.max?"超出人数上限，请取消 "+(count-party.max)+" 名队员。":"";
  const hint=problem||(collectionEdition?
    (!hasRoom&&count<alive.length?"已满员。取消一名队员就能换人。":"点头像选人，再点一次取消。"):focused?
    (!hasRoom&&count<alive.length?"想换人，点已选的队员就能腾出位置。":"点头像可以选人，点已选的头像可以取消。"):party.recommended>alive.length?"建议 "+party.recommended+" 人，已选 "+count+" 人也可出战。":
    (!hasRoom&&count<alive.length?"已满员，先取消一名再换人。":"点选队员可调整名单"));
  const preferred=recommended(world);
  const restore=preferred.length!==count||preferred.some(id=>!activeIds.includes(id));
  const idx=worlds.findIndex(w=>w.world_id===world?.world_id);
  const featured=world?.world_id==="无光的灯塔";
  const missingStory=collectionEdition?!ready08(world):edition07&&!info.acts.length;
  return <div className={"lobby expedition"+(library?" has-library":"")+(focused?" issue-setup "+artKey(world?.world_id):"")+(collectionEdition?" collection-setup":"")}>
    <header className="masthead">
      {p.onMenu && <button className="menu-return" onClick={p.onMenu} disabled={p.busy}>
        <Icon name="left" size={16}/>主菜单</button>}
      <Brand/>
      <div className="head-tools">
        {p.onTalents&&<button onClick={p.onTalents}><Icon name="power"/>天赋图鉴</button>}
        <button onClick={p.onHelp}><Icon name="book"/>玩法手册</button>
        {native&&!huntEdition && <button onClick={p.onArchive}><Icon name="archive"/>存档管理</button>}
        {native && <button onClick={p.onSettings} title="游戏设置"><Icon name="settings"/>设置</button>}
        {!native&&<span className="local-note">离线体验版</span>}
      </div>
    </header>
    {p.notice}
    <main className="lobby-main">
      {library&&<aside className="world-library" aria-label="剧本库">
        <WorldBrowser worlds={worlds} active={world} onPick={choose} busy={p.busy}/>
      </aside>}
      {showPicker&&<Dialog title={"选择剧本 · "+worlds.length+" 部"} className="world-picker" onClose={()=>setPicker(false)}>
        <WorldBrowser worlds={worlds} active={world} onPick={choose} busy={p.busy} modal/>
      </Dialog>}

      {showOmen&&omen&&<Dialog title={"罕见预警 · "+omen.fact} className="omen-rules" onClose={()=>setOmen(false)}>
        <p>{omen.signs}</p>
        <div><h3>预警出现时</h3>
          <p>可以暂停观察。需要改变环境时，打开「主神干预」里的「改写事实」，确认前可查看代价。</p>
        </div>
        <div><h3>可能的影响</h3><p>{omen.amplify}</p><p>{omen.calm}</p></div>
        <button className="primary" onClick={()=>setOmen(false)}>我知道了</button>
      </Dialog>}
      <div className="world-setup">
        <section aria-label="剧本介绍" className={"chapter-art "+artKey(world?.world_id)}>
          {library&&<button type="button" className="open-library" disabled={p.busy}
            aria-haspopup="dialog" onClick={()=>setPicker(true)}>
            <Icon name="map" size={16}/>切换剧本 · {worlds.length} 部<Icon name="down" size={15}/>
          </button>}
          <div className="chapter-copy" aria-live="polite" aria-atomic="true">
            <div className="chapter-label"><span className="ornament"/>
              {edition11?"住院部 · 501 病房":edition10?"布里斯班 · 残梦事务所":episode?identity08(episode.id):collectionEdition?"出战地点":edition07?"百货大楼　·　临时保安":world?info.genre:"剧本库"}{featured&&<span className="suggestion">新手推荐</span>}

              {omen&&<button type="button" className="omen-trigger" aria-haspopup="dialog"
                aria-label={"罕见预警说明 · "+omen.fact} onClick={()=>setOmen(true)}>
                <Icon name="alert" size={14}/>罕见预警<Icon name="info" size={14}/>
              </button>}
            </div>
            <h1>{world?.name || (collectionEdition&&!p.loading?"暂时无法进入":p.error?"未能载入剧本":"正在读取剧本")}
              {!focused&&native&&info.subtitle&&<small className="story-subtitle">{info.subtitle}</small>}
            </h1>
            {world&&<div className="world-facts">
              <span className={"difficulty level-"+info.difficulty}>{info.difficulty}</span>
              <span><Icon name="team" size={15}/>{partyLabel(world)}</span>
              {!edition11&&(!focused||info.duration)&&<span title={native?"按推荐阵容估算，实际回合数会随队伍和行动变化。":undefined}>
                <Icon name="log" size={15}/>{native?info.duration:"逐回合演练"}
              </span>}
            </div>}
            {!edition11&&!edition10&&<p>{!world?p.error||p.loading:native||focused?info.synopsis:world.description||"挑选队员，练习观察小队和使用神力。"}</p>}
            {collectionEdition&&world&&<p className="case-role">{edition11?"你是主神。你派出的队员和另外"+(6-count)+"个人会在同一间病房醒来。":edition10?"你是主神。你选的队员将化身街头帮派「残梦」的成员，替李鸿瑞办事。":edition09?"队员会自己行动。你可以暂停直播，用神力帮他们脱险。":"你是主神，可以用神力帮队员。"}</p>}
            {world&&!focused&&<div className="mission"><Icon name="compass" size={17}/>{native?info.tip:"演练可逐回合推进，随时停下查看。"}</div>}
          </div>
          {!focused&&!library&&worlds.length>1&&<div className="chapter-picker" role="group" aria-label="切换剧本">
            {worlds.map((w,i)=><button className="chapter-tab" key={w.world_id} aria-pressed={idx===i}
              disabled={p.busy} aria-label={w.name} onClick={()=>choose(w)}>
              <span className={"mini-scene "+artKey(w.world_id)}/><span>{w.name}</span>
              {idx===i&&<Icon name="check" size={15}/>}
            </button>)}
          </div>}
        </section>
        <section className="assembly" aria-label="出战阵容">
          <div className="section-heading">
            <h2><Icon name="team" size={21}/>{collectionEdition?"选择队员":"出战小队"}</h2>
            <span className="count">{count} 人出战</span>
            {world&&<span className="recommended-size">推荐 {party.recommended} 人</span>}
            {restore&&!short&&<button className="link" disabled={p.busy}
              onClick={()=>p.setSelected(preferred)}><Icon name="reset" size={14}/>推荐阵容</button>}
          </div>
          <div className="squad-choice">
            {roster.map(c=>{
              const active=activeIds.includes(c.id);
              const unavailable=!availableMember(c);
              return <button key={c.id} className="squad-member" onClick={()=>toggle(c.id)}
                disabled={p.busy||unavailable||(!active&&!hasRoom)}
                aria-pressed={active} aria-label={c.name+(unavailable?"，阵亡":active?"，已出战":"，待命")}
                title={[c.personality, c.inborn_talent && "个人天赋「"+c.inborn_talent.name+"」"+c.inborn_talent.description,
                  c.innate_talent && "神赐「"+c.innate_talent.name+"」"+c.innate_talent.description].filter(Boolean).join("\n")}>
                <Portrait person={c}/>
                <span className="member-copy"><span className="member-title">{c.name}
                  {c.inborn_talent && <small className="innate-label">{c.inborn_talent.name}</small>}
                  {c.innate_talent && <small className="innate-label">神赐 {c.innate_talent.rank ?? "D"} · {c.innate_talent.name}</small>}
                </span>
                  <span className="specialty">{edition10&&(c.id==="R04"?"夜班救护车司机 · ":c.id==="R05"?"调解员 · ":"")}{Object.keys(c.skills??{}).join(" · ")||"轮回者"}</span>
                  <Health hp={c.hp} max={c.max_hp} alive={!unavailable}/>
                </span>
                <span className="lineup-mark">{active?<Icon name="check" size={14}/>:""}</span>
              </button>;
            })}
          </div>
          {roster.length>0&&world&&<div className={"party-hint"+(problem?" issue":"")} id="party-status" role="status">
            <Icon name={problem?"alert":"info"} size={15}/>{hint}
          </div>}
          {(!roster.length||p.error)&&<div className="empty" role="status">{p.error||p.loading||"名册为空，请检查游戏数据。"}</div>}
        </section>
        <section className="departure" aria-label="开始游戏">
          {focused?<p id="play-note" role="status">{missingStory?(p.loading||p.error||(edition11?"暂时无法进入病房，请重试。":edition10?"暂时无法进入事务所，请稍后重试。":edition09?"暂时无法进入商场，请稍后重试。":collectionEdition?"这部剧本尚未开放，请回主菜单重新选择。":"还没收到这部剧本的序章，请稍后重试。")):p.solWeb?
            (p.onResume?"读序章不消耗额度。继续游戏或开始行动会调用已配置的 API。":"读序章不消耗额度。点「开始行动」后会调用已配置的 API。"):p.hasAI?"读序章免费。点「开始行动」后使用 AI 可能产生费用。":"读完序章，点「开始行动」后小队才出发。"}</p>:
          <div className={p.solWeb?"role-note sol-game":"role-note"}><Icon name="eye" size={30}/><div>
            <b>{native?"选好队员，先读序章":"你是主神，队员会自己行动"}</b>
            <p id="play-note">{p.solWeb?<>读序章免费，行动后调用已配置的 API。</>:
              native?"可以返回调整，点「开始行动」后小队才出发。":"点「下一回合」观察行动，也可以开启自动推进。"}</p>
          </div></div>}
          <div className="departure-actions">
            {!focused&&<button className={learned||p.onResume||p.onMenu?"secondary large":"primary large"} disabled={p.busy} onClick={p.onLearn}>
              <Icon name="compass" size={20}/>{learned?"重温教程":"开始新手教程"}<small>约 2 分钟</small>
            </button>}
            {p.onResume&&<button className="primary large" disabled={p.busy} aria-describedby={p.solWeb?"play-note":undefined} onClick={p.onResume}>{p.solWeb?"用 Sol 继续":"继续当前游戏"}<Icon name="play"/></button>}
            <button className={(focused||learned||p.onMenu)&&!p.onResume?"primary large":"secondary large"} disabled={p.busy||missingStory||!world||!roster.length||!!problem||count!==selected.length}
              aria-describedby={p.solWeb||focused?"party-status play-note":"party-status"} onClick={p.onStart}>
              {native||focused?"进入序章":"自由演练"}<Icon name="arrow"/>
            </button>
          </div>
        </section>
        {!focused&&<div className="lobby-note">{p.solWeb?"确认行动后将调用 Sol。":native?(p.hasAI?"确认行动后可能产生 AI 调用费用。":"本地剧本，确认行动前不会开局。"):"自由演练使用示例剧情。"}新手教程不影响存档。</div>}
      </div>
    </main>
  </div>;
}
