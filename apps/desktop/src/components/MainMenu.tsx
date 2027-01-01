import { useEffect, useRef, type CSSProperties, type ReactNode } from "react";
import type { ManualSaveInfo, ScenarioOption, RosterPreview } from "../types";
import { Brand, Icon, artKey } from "./Interface";
import { edition07, collectionEdition, edition09, edition10, edition11, oathId, mallId, scenarioInfo, collection08, ready08, identity08, recommendedCrew } from "../scenarioInfo";
import { partyLabel } from "../party";
import { huntRule, type HuntAccess } from "../huntAccess";
import "./mainMenu.css";
import "./collection08.css";
import "./hunt09.css";
import "./oath.css";

import { CliffMenu } from "./CliffMenu";

export type MenuProps = {
  native: boolean;
  scenarioCount?: number;
  worlds?: ScenarioOption[];
  status?: string;
  onPick?: (id:string)=>void;
  roster?: RosterPreview[];
  access?:HuntAccess;
  onRetry?:()=>void;
  onEnter?: (id:string,ids:string[])=>void;
  localWeb?: boolean;
  solWeb?: boolean;
  busy: boolean;
  learned: boolean;
  hasAI: boolean;
  autosave: ManualSaveInfo | null;
  onLearn: () => void;
  onPrepare: () => void;
  onContinue?: () => void;
  onTalents?: () => void;
  onHelp: () => void;
  onArchive: () => void;
  onSettings: () => void;
  onCheckUpdate?: () => void;
  notice: ReactNode;
};

type Props=MenuProps;

function Seal() {
  return <svg className="realm-seal" viewBox="0 0 270 48" fill="none" stroke="currentColor" aria-hidden="true">
    <path d="M0 24h104m62 0h104M18 21l5 3-5 3-5-3ZM252 21l5 3-5 3-5-3Z" />
    <path d="M135 1 151 24 135 47 119 24Z M108 24Q135 0 162 24Q135 48 108 24Z" strokeWidth="1.35"/>
    <circle cx="135" cy="24" r="17"/><circle cx="135" cy="24" r="10"/>
    <path fill="currentColor" d="M135 15Q136 23 144 24Q136 25 135 33Q134 25 126 24Q134 23 135 15Z"/>
  </svg>;
}

function MallMenu(p:Props){
  const progress=p.autosave;
  const resume=!!p.onContinue&&(!progress||progress.world_id===mallId);
  const story=scenarioInfo(mallId);
  const mall=p.worlds?.find(w=>w.world_id===mallId);
  const ids=recommendedCrew(mall,p.roster??[]);
  const ready=ready08(mall);
  const enter=()=>p.onEnter?.(mallId,ids);
  const revision=p.solWeb && typeof document!=="undefined" &&
    document.querySelector('meta[name="mgs-revision"]')?.getAttribute("content")==="sol-r1";
  return <main className={"realm-menu mall-menu "+artKey(mallId)} aria-label="主菜单">
    <header className="mall-header">
      <Brand/>
      <nav aria-label="游戏选项">
        {p.onTalents&&<button disabled={p.busy} onClick={p.onTalents}><Icon name="power"/>天赋图鉴</button>}
        <button disabled={p.busy} onClick={p.onHelp}><Icon name="book"/>玩法手册</button>
        {p.native&&<>{!edition09&&<button disabled={p.busy} onClick={p.onArchive}><Icon name="archive"/>存档管理</button>}
          <button disabled={p.busy} onClick={p.onSettings}><Icon name="settings"/>游戏设置</button></>}
      </nav>
    </header>
    <section className="mall-story" aria-labelledby="mall-heading">
      <div className="mall-edition"><span aria-hidden="true"/>{edition09?<>追猎篇 09<i/>{identity08(mallId)}</>:<>特别篇 07<i/>{revision ? "Sol 修订版" : p.solWeb||p.hasAI?story.subtitle:"离线版"}</>}</div>
      <h1 id="mall-heading">{mallId}</h1>
      {edition09&&!story.acts.length?null:<div className="mall-spec"><strong>{story.difficulty}</strong>
        <span><Icon name="team" size={16}/>{partyLabel(mall??{world_id:mallId})}</span>
        <span><Icon name="log" size={16}/>{story.duration}</span>
      </div>}
      {edition09?<HuntEntry {...p} ready={ready} count={ids.length} enter={enter}/>:<>
      <p className="mall-lead">今晚，你的小队在百货大楼当临时保安。</p>
      <p className="mall-incident">{story.synopsis}</p>
      <div className="mall-actions">
        {resume&&<button type="button" className="primary large" disabled={p.busy} onClick={p.onContinue}>
          <Icon name="play" size={17}/>{p.solWeb?"用 Sol 继续":"继续游戏"}
          <small>{progress?"第 "+progress.round+" 回合":"已暂停"}</small></button>}
        <button className={(resume?"secondary":"primary")+" large"} type="button" onClick={p.onPrepare} disabled={p.busy}>
          {resume?"重新组队开局":"选择队员"}<Icon name="arrow" size={18}/></button>
      </div>
      <p className="mall-tip">{resume?"开新局前会询问是否替换自动存档。":p.solWeb?"队员由 AI 控制。你可以旁观，也可以用神力帮忙。":"选好队员可以读序章，点「开始行动」才会开局。"}</p></>}
      {p.notice}
    </section>
    <footer className="mall-foot"><i/>{edition09?(p.solWeb?(p.access==="resume"?"继续本局会调用已配置的 API。":"选人、读序章不消耗额度。开始行动后会调用已配置的 API。"):"进度自动保存，关闭页面后可继续本局。"):p.solWeb?"选人、读序章不消耗额度。开始行动或读档后会调用已配置的 API。":p.hasAI?"开始行动或读档后，使用 AI 可能产生费用。":"本机演出，不调用模型。队员按性格和亲眼见到的线索做选择。"}</footer>
  </main>;
}

function HuntEntry(p:Props&{ready:boolean;count:number;enter:()=>void}){
  const info=scenarioInfo(mallId);
  const pending=!!p.status?.startsWith("正在");
  const retry=!!p.status&&!pending;
  const direct=p.count>0&&p.ready&&!!p.onEnter&&!p.status;
  const checking=!p.access||p.access==="checking";
  const blocked=p.access==="unavailable";
  const resume=p.access==="resume";
  const settled=p.access==="settled";
  if(checking||blocked||resume)return <>
    <p className="mall-lead" role="status">{checking?"正在确认本局进度…":blocked?"暂时无法确认本局进度":"小队还在商场里"}</p>
    <p className="mall-incident">{blocked?"请检查连接后重试。确认进度前无法开新局。":!checking&&huntRule}</p>
    <div className="mall-actions">
      {blocked&&<button type="button" className="secondary large" disabled={p.busy} onClick={p.onRetry}><Icon name="reset"/>重新连接</button>}
      {resume&&<button type="button" className="primary large" disabled={p.busy||!p.onContinue} onClick={p.onContinue}>
        <Icon name="play" size={17}/>继续本局{p.autosave&&<small>第 {p.autosave.round} 回合</small>}
      </button>}
    </div>
  </>;
  return <>
    {info.acts.length>0&&<>
      {info.subtitle&&<p className="mall-lead">{info.subtitle}</p>}
      <p className="mall-incident">{info.synopsis}</p>
    </>}
    <div className="mall-actions">
      {direct&&<button type="button" className="primary large" disabled={p.busy} onClick={p.enter}>
        <Icon name="play" size={17}/>{settled?"新一局 · 序章":"进入序章"}<small>推荐 {p.count} 人</small>
      </button>}
      {retry?<button type="button" className="secondary large" disabled={p.busy} onClick={p.onRetry}>
        <Icon name="reset"/>重新连接
      </button>:<button type="button" className="secondary large" disabled={p.busy||!p.ready||pending} onClick={p.onPrepare}>
        <Icon name="team" size={17}/>自己组队
      </button>}
    </div>
    {settled&&p.onContinue&&<button className="link hunt-last" disabled={p.busy} onClick={p.onContinue}><Icon name="award"/>查看上次结算</button>}
    <p className="mall-tip" role="status">{p.status||(!p.ready?"暂时无法进入，请稍后刷新。":
      "你是主神。队员会自己行动，遇险时你可以暂停，用神力救人。")}</p>
  </>;
}

function CollectionMenu(p:Props) {
  const save=p.autosave;
  return <main className="realm-menu collection-menu" aria-label="主菜单">
    <header className="mall-header">
      <Brand/>
      <nav aria-label="游戏选项">
        {p.onTalents&&<button disabled={p.busy} onClick={p.onTalents}><Icon name="power"/>天赋图鉴</button>}
        <button disabled={p.busy} onClick={p.onHelp}><Icon name="book"/>玩法手册</button>
        <button disabled={p.busy} onClick={p.onArchive}><Icon name="archive"/>存档管理</button>
        <button disabled={p.busy} onClick={p.onSettings}><Icon name="settings"/>游戏设置</button>
      </nav>
    </header>
    <div className="case-heading">
      <div>
        <h1>选择剧本 <small>超困难</small></h1>
        <p>你是主神。队员自己调查，你可以用神力帮忙。</p>
      </div>
      {p.onContinue&&<button type="button" className="primary resume-case" onClick={p.onContinue} disabled={p.busy}>
        <Icon name="play" size={16}/>继续游戏
        <span>{save?save.world_id+" · 第 "+save.round+" 回合":"已暂停"}</span></button>}
    </div>
    {p.notice}
    <div className="case-covers" role="group" aria-label="选择剧本并组队">
      {collection08.map(({id},i)=>{
        const w=p.worlds?.find(s=>s.world_id===id);
        const info=scenarioInfo(id);
        const ready=ready08(w);
        return <button type="button" className={"case-cover "+artKey(id)} key={id} disabled={p.busy||!ready}
          onClick={()=>p.onPick?.(id)} aria-label={id+"，"+(ready?"选择队员":"暂未开放")} aria-describedby={"case-text-"+i}>
          <span className="case-image" aria-hidden="true"/>
          <span className="case-index" aria-hidden="true">0{i+1}</span>
          <span className="case-description" id={"case-text-"+i}>
            <span className="case-place"><i/>{identity08(id)}</span>
            <strong>{id}</strong>
            <span className="case-brief">{info.acts.length?info.synopsis:"序章暂未开放。"}</span>
          </span>
          <span className="case-action">
            {w?.party&&<span><Icon name="team" size={16}/>{partyLabel(w)}</span>}
            {!!info.acts.length&&<span className="case-rounds" title={info.duration}><Icon name="log" size={15}/>{info.duration.split("，")[0]}</span>}
            <b>{ready?"选择队员":p.status?.includes("正在")?"读取中":"暂未开放"}<Icon name="arrow" size={16}/></b>
          </span>
        </button>;
      })}
    </div>
    <footer className="case-foot"><span role="status">{p.status||(p.solWeb?"选人、读序章不消耗额度。开始行动或读档后会调用已配置的 API。":"选好队员，读完序章，点「开始行动」才会开局。")}</span>
      <small>主神空间　/　08 {p.solWeb&&" · Sol"}</small>
    </footer>
  </main>;
}

function OathMenu(p:Props){
  const book=scenarioInfo(oathId);
  const world=p.worlds?.find(w=>w.world_id===oathId);
  const crew=recommendedCrew(world,p.roster??[]);
  const resume=p.access==="resume";
  const settled=p.access==="settled";
  const checking=!p.access||p.access==="checking";
  const loading=checking||(!resume&&!!p.status?.startsWith("正在"));
  const retry=p.access==="unavailable"||(!loading&&!resume&&(!ready08(world)||!!p.status));
  const canStart=!loading&&!resume&&!retry;
  return <main className="oath-cover oath-city" aria-label="主菜单">
    <header className="mall-header">
      <Brand/>
      <nav aria-label="游戏选项">
        {p.onTalents&&<button disabled={p.busy} onClick={p.onTalents}><Icon name="power"/>天赋图鉴</button>}
        <button disabled={p.busy} onClick={p.onHelp}><Icon name="book"/>玩法手册</button>
        <button disabled={p.busy} onClick={p.onSettings}><Icon name="settings"/>游戏设置</button>
      </nav>
    </header>
    <section className="oath-title" aria-labelledby="oath-name">
      <div className="oath-locale">布里斯班 <i/> 残梦事务所</div>
      <h1 id="oath-name">{oathId}</h1>
      <div className="oath-meta"><b>超困难</b><span>{partyLabel(world??{world_id:oathId,party:{min:2,max:5,recommended:2}})}</span>
        {book.acts.length>0&&<span>{book.duration}</span>}</div>
      <p className="oath-lead">{resume?"你派出的小队还在执行委托。":book.acts.length?book.synopsis:"李鸿瑞带着一张十万澳元的支票来到残梦事务所。他要雇人杀掉自己的大学院长。"}</p>
      <p className="oath-you">{resume?huntRule:<><strong>你是主神。</strong>你派出的队员会自己查案。遇到危险，你可以暂停，用神力救人。</>}</p>
      <div className="oath-actions">
        {retry?<button className="secondary" disabled={p.busy} onClick={p.onRetry}><Icon name="reset"/>重新连接</button>:
         loading?<span role="status">正在确认本局进度…</span>:
         resume?<button className="primary" onClick={p.onContinue} disabled={p.busy||!p.onContinue}><Icon name="play"/>继续本局{p.autosave&&<small>第 {p.autosave.round} 回合</small>}</button>:<>
          {!!crew.length&&p.onEnter&&<button className="primary" disabled={p.busy} onClick={()=>p.onEnter?.(oathId,crew)}>
            <Icon name="play"/>{settled?"新一局 · 序章":"进入序章"}<small>推荐 {crew.length} 人</small></button>}
          <button className="secondary" disabled={p.busy} onClick={p.onPrepare}><Icon name="team"/>自己组队</button>
        </>}
      </div>
      {retry&&<p role="status" className="oath-problem">{p.access==="unavailable"?"无法确认本局进度，请检查连接后重试。":p.status||"暂时无法打开委托，请重试。"}</p>}
      {settled&&canStart&&p.onContinue&&<button className="link oath-history" disabled={p.busy} onClick={p.onContinue}><Icon name="award"/>查看上次结算</button>}
      {!retry&&!loading&&<p className="oath-price">{p.solWeb?
        (resume?"继续本局会调用已配置的 API。":"选人和读序章免费。点「开始行动」后会调用已配置的 API。"):
        p.hasAI?"已配置 AI，行动时可能产生模型调用费用。":"本地试玩 · 无需登录，进度自动保存在这台电脑上。"}</p>}
      {p.notice}
    </section>
    <footer>{book.credit||"原作《誓约之血》© SimonNisk · CC BY-NC-SA 4.0 · 主神空间非商业改编"}</footer>
  </main>;
}

export function MainMenu(p: Props) {
  if(edition11)return <CliffMenu {...p}/>;
  if(edition10)return <OathMenu {...p}/>;
  if(edition09)return <MallMenu {...p}/>;
  if(collectionEdition)return <CollectionMenu {...p}/>;
  return edition07?<MallMenu {...p}/>:<ClassicMenu {...p}/>;
}

function ClassicMenu(p:Props){
  const nav = useRef<HTMLElement>(null);
  const resume = p.onContinue;
  const ventureFirst = p.learned||!!resume;
  useEffect(() => {
    const move = (event: KeyboardEvent) => {
      if (event.defaultPrevented || document.querySelector("dialog[open]") ||
        !["ArrowUp","ArrowDown"].includes(event.key) || event.altKey || event.ctrlKey) return;
      const buttons = Array.from(nav.current?.querySelectorAll<HTMLButtonElement>("button:enabled") ?? []);
      if (!buttons.length) return;
      const index = buttons.indexOf(document.activeElement as HTMLButtonElement);
      const next = index < 0 ? 0 : (index + (event.key === "ArrowDown" ? 1 : -1) + buttons.length) % buttons.length;
      event.preventDefault();
      buttons[next].focus();
    };
    window.addEventListener("keydown", move);
    return () => window.removeEventListener("keydown", move);
  }, []);
  const teach = <button className={"realm-choice" + (!resume && !ventureFirst ? " featured" : "")}
    onClick={p.onLearn} disabled={p.busy}>
    <Icon name="compass" size={23}/><span>{p.learned ? "重温新手关" : "开始新手关"}</span>
    <small>{resume?"练习不影响存档":p.learned?"观察、干预与结算":"首次推荐 · 约 2 分钟"}</small><Icon name="right" size={17}/>
  </button>;
  const venture = <button className={"realm-choice" + (!resume && ventureFirst ? " featured" : "")}
    onClick={p.onPrepare} disabled={p.busy}>
    <Icon name="map" size={23}/><span>{p.native ? "开启新轮回" : "自由演练"}</span>
    <small>{resume?"开局前确认换档":p.native && p.scenarioCount ? p.scenarioCount+" 部剧本 · 组队":"选本 · 组队"}</small><Icon name="right" size={17}/>
  </button>;
  return <main className="realm-menu" aria-label="主菜单">
    <div className="realm-paint" aria-hidden="true"/>
    <div className="realm-dust" aria-hidden="true">{Array.from({length:26}, (_,i) =>
      <i key={i} style={{left:(46+i*19%52)+"%",top:(26+i*17%72)+"%",
        "--drift":(i%3-1)*23+"px",animationDelay:-(i*1.37)+"s",animationDuration:(9+i%8)+"s"} as CSSProperties}/>
    )}</div>
    <div className="realm-wrap">
      <div className="realm-title"><Seal/><h1>主神空间</h1>
        <p>小队自己行动，你决定何时出手。</p>
      </div>
      <nav ref={nav} aria-label="开始游戏" className="realm-actions">
        {resume && <button className="realm-choice featured" onClick={resume} disabled={p.busy}>
          <Icon name="play" size={22}/><span>{p.solWeb?"用 Sol 继续":"继续游戏"}</span>
          <small>{p.autosave ? p.autosave.world_name+" · 第 "+p.autosave.round+" 回合" : "已暂停"}</small>
          <Icon name="right" size={17}/>
        </button>}
        {ventureFirst ? <>{venture}{teach}</> : <>{teach}{venture}</>}
        {p.onTalents && <button className="realm-choice" onClick={p.onTalents} disabled={p.busy}>
          <Icon name="power" size={23}/><span>天赋图鉴</span><small>个人 · 神赐 · 通用</small><Icon name="right" size={17}/>
        </button>}
      </nav>
      <div className="realm-tools">
        {p.native && <button onClick={p.onArchive}><Icon name="archive"/>存档管理</button>}
        <button onClick={p.onHelp}><Icon name="book"/>玩法手册</button>
        {p.native && <button onClick={p.onSettings}><Icon name="settings"/>游戏设置</button>}
        {p.native && p.onCheckUpdate && <button onClick={p.onCheckUpdate}>检查更新</button>}
      </div>
      <div className="realm-message">{p.notice}</div>
    </div>
    <footer className="realm-foot"><i/>{p.solWeb?"Sol · 教程与序章免费 · 行动或读档调用已配置的 API":p.native ? (p.hasAI ? "已连接模型配置 · 正式游戏可能产生调用费用" : p.localWeb ? "本机网页版 · 独立存档" : "本地剧本") : "离线试玩 · 不写入正式存档"}</footer>
  </main>;
}
