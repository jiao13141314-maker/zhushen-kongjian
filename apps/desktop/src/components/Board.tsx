import { useEffect, useRef, useState } from "react";
import type {CommandOutcome, PlayerCommand, UiView} from "../types";
import { LiveStream } from "./LiveStream";
import { RosterPanel } from "./RosterPanel";
import { InterventionPanel, CommandResult } from "./InterventionPanel";
import { ObjectiveProgress } from "./TextLive";
import { SceneObjectives } from "./SceneObjectives";
import { awaitingSettlement } from "../settlement";
import { Icon } from "./Interface";
import { mallId } from "../scenarioInfo";

const devices:Record<string,string>={
  "电话录音":"岗亭只留最近一通电话。现在可以保住今晚早些时候的录音。",
  "童装广告屏":"二楼的广告屏正对栏杆。你可以熄屏，让队员换个角度看。",
  "监控备用电源":"备用电只够开一台设备。可以让两台同时工作。",
  "通道里的应急灯":"门和推床不在一处。可以把应急灯转向洗手池。",
  "卸货台探照灯":"可以把车道上的探照灯转向门边，或照亮靠墙的一侧。"
};

export type GuideStep="team"|"watch"|"open"|"rewrite"|"send"|"effect"|"arrive"|"end"|"shop"|"finish";
export interface GuideState{step:GuideStep;go:(step:GuideStep)=>void}
type Props={
  view:UiView; outcomes:CommandOutcome[]; onCommand:(cmd:PlayerCommand)=>void;
  onReview:()=>void;onRecap?:()=>void;onGrowth:()=>void;onFreeText?:(text:string)=>void;
  guide?:GuideState;practice?:boolean;paused?:boolean;busy?:boolean;
  powerMode?:"automatic"|"manual"|null;onOpenPower?:()=>void;onClosePower?:()=>void;
};
const endLabels:Record<string,string>={world_cleared:"剧本通关",world_failed:"任务失败",all_dead:"小队全灭",player_aborted:"已中止",round_limit_reached:"回合结束"};

export function Board({view,outcomes,onCommand,onReview,onRecap,onGrowth,onFreeText,guide,practice,paused,busy,powerMode,onOpenPower,onClosePower}:Props){
  const board=useRef<HTMLDivElement>(null);
  function jumpTo(selector:string) {
    const area=board.current, section=area?.querySelector<HTMLElement>(selector);
    if (!area || !section)return;
    area.scrollTo({top:area.scrollTop+section.getBoundingClientRect().top-area.getBoundingClientRect().top-8});
  }
  const mall=view.world_id===mallId;
  const current=mall?view.editable_facts?.[0]:undefined;
  const device=current&&current.allowed_values[0]===current.value?devices[current.fact_id]:undefined;
  const objectives=view.public_objectives??[];
  const [selected,setSelected]=useState<string|null>(null);
  const [expanded,setExpanded]=useState(false);
  const ended=view.growth.world_ended;
  const settling=awaitingSettlement(view,practice);
  const step=guide?.step;
  const showPower=!ended&&!view.prompt&&(guide?step==="rewrite"||step==="send":practice?expanded:!!powerMode);
  // After confirming the change on a phone, the controls are still in view
  // but the scene can be a full screen above them. Bring the action back.
  useEffect(()=>{
    if(step!=="effect" && step!=="arrive")return;
    const frame=requestAnimationFrame(()=>{
      if(board.current && board.current.scrollHeight>board.current.clientHeight)jumpTo(".stream-panel");
    });
    return ()=>cancelAnimationFrame(frame);
  },[step]);
  const lastResult=outcomes[outcomes.length-1];
  const critical=view.characters.filter(c=>c.alive&&c.in_lineup!==false&&c.hp<=.3*c.max_hp);
  const hint=view.match_view?.winner?"本场胜负已定，正在结算。":
    view.match_view?.incident?.status==="omen"?"出现了公开预警。可暂停查看现场变化。":
    paused?"继续游戏后，小队才会推进。":
    critical.length?critical.map(c=>c.name).join("、")+"生命偏低，建议留一次干预用于免死。":
    view.phase==="round_end"?"这回合已行动完毕。可以查看结果，下一回合会自动开始。":
    "队员会自己行动。先看目标，不必每回合都出手。";
  const canRewrite=!practice&&!ended&&!view.match_view?.winner&&!view.prompt&&!critical.length&&view.interventions_remaining>0&&
    view.intervention_entries.some(e=>e.kind==="rewrite_fact"&&e.enabled&&
      e.price<=Math.min(view.treasury.vault_balance,view.treasury.run_available))&&
    view.editable_facts?.some(f=>f.allowed_values.some(v=>v!==f.value));
  const quickChoice=canRewrite&&!showPower;
  const remaining=view.interventions_remaining;
  const eligible=!view.prompt&&remaining>0&&!ended&&!view.match_view?.winner;
  const canIntervene=eligible&&view.intervention_entries.some(e=>e.enabled)&&!busy;
  useEffect(()=>{
    if(ended||view.prompt||(practice&&!guide&&!canIntervene))setExpanded(false);
  },[ended,!!view.prompt,practice,!!guide,canIntervene]);
  useEffect(()=>{
    if(!showPower||guide)return;
    const frame=requestAnimationFrame(()=>{
      const panel=document.querySelector<HTMLElement>(".decision-pane .power-menu");
      panel?.scrollIntoView({block:"nearest",inline:"nearest"});
    });
    return ()=>cancelAnimationFrame(frame);
  },[showPower,!!guide]);
  return <>
    {!guide&&<nav className="board-jumps" aria-label="快速定位">
      <button onClick={()=>jumpTo(".team-pane")}><Icon name="team" size={15}/>小队</button>
      <button onClick={()=>jumpTo(".stream-panel")}><Icon name="eye" size={15}/>直播</button>
      {!practice&&onRecap&&<button className="jump-recap" type="button" onClick={onRecap} disabled={busy||!!view.prompt}><Icon name="book" size={15}/>回顾</button>}
      <button onClick={()=>jumpTo(".decision-pane")} className={quickChoice?"choice-jump":undefined}
        title={quickChoice?"查看公开目标与改写提示":undefined}>
        <Icon name={ended?"award":quickChoice?"power":"target"} size={15}/>
        {ended?(settling?"正在结算":"查看结算"):showPower?"干预面板":quickChoice?"可改写 · 干预":("目标 "+objectives.filter(g=>g.completed).length+"/"+objectives.length+" · 干预")}
      </button>
    </nav>}
    <div ref={board} className={"game-board "+(guide?"learning-board":"")}>
    <RosterPanel view={view} selectedId={selected} guide={step==="team"} onSelect={id=>{
      setSelected(id);if(step==="team"&&id==="R01")guide?.go("watch")
    }}/>
    <LiveStream view={view} onReview={onReview} paused={paused}/>
    <aside className="decision-pane board-panel">
      {practice?<ObjectiveProgress view={view}/>:<SceneObjectives view={view} onRecap={onRecap}/>}
      {settling?<section className="settling" role="status" aria-busy="true">
        <h2><Icon name="award"/>正在结算</h2>
        <p>正在核对本局点数与印记。结算完成后就能返回主神空间。</p>
      </section>:ended?<div className="settlement">
        <h2><Icon name="award" size={22}/>{endLabels[String(view.world_ended?.reason)]||"本局结束"}</h2>
        <p>{mall?"可以回顾这一夜的证词和行动，或回到空间看队员的结算。":"队员用个人点数购物，主神的神力另算。"}</p>
        <div className="account-list">{view.characters.filter(c=>c.in_lineup!==false).map(c=><div key={c.id}><span>{c.name}{!c.alive?" · 阵亡":""}</span><b>{c.personal_points==null?"待同步":c.personal_points+" 点"}</b></div>)}</div>
        <button className={"primary full "+(guide?"guide-target":"")} onClick={onGrowth}><Icon name="bag"/>{practice||mall?"返回主神空间":"返回主神空间 · 选本"}<Icon name="right" size={16}/></button>
        <button className="secondary full" onClick={onReview}><Icon name="log"/>查看复盘</button>
      </div>:<>
        <section className="resource-box">
          <div className="panel-head"><h2><Icon name="power"/>本局神力</h2><span>可干预 {remaining} 次</span></div>
          <div className="balance"><strong>{view.treasury.run_available}</strong><span>可用</span>
            <span className="charges" aria-label={"干预还剩"+remaining+"次"}>{Array.from({length:Math.min(12,view.interventions_used+remaining)},(_,i)=><i className={i<remaining?"full":""} key={i}/>)}</span>
          </div>
          <div className="budget-foot"><span>金库 {view.treasury.vault_balance}</span><span>已花 {view.treasury.run_spent}</span><span>免死 {view.death_override_remaining} 次</span></div>
        </section>
        {showPower?<InterventionPanel view={view} key={view.scene_id} practice={practice}
          outcomes={outcomes} busy={busy} autoPaused={powerMode==="automatic"} onSubmit={onCommand} onFreeText={onFreeText}
          guide={step==="rewrite"||step==="send"?step:undefined} onExpand={()=>guide?.go("send")}
          onClose={()=>{setExpanded(false);if(guide)guide.go("open");onClosePower?.()}}/>:
          <div className="decision-actions">
            {canRewrite?<div className="advice choice" role="status"><Icon name="power" size={17}/>
              <span>{paused?"已暂停。":""}{device||(current?current.fact_id+"已改动。留意现场的变化。":"现场有可改写的条件。可以查看代价，也可以继续观察。")}</span>
            </div>:<div className={"advice "+(critical.length?"warning":"")}><Icon name={critical.length?"alert":"info"} size={17}/>
              <span>{!eligible?(view.match_view?.winner?hint:"本局干预次数已用完，小队将继续自行行动。"):guide?"本次练习由你推进，不用赶时间。":hint}</span>
            </div>}
            {(!guide||step==="open")&&<button className={"primary full "+(step==="open"?"guide-target":"")} disabled={!canIntervene}
              onClick={()=>{if(practice)setExpanded(true);if(guide)guide.go("rewrite");onOpenPower?.()}}><Icon name="power"/>主神干预<Icon name="right" size={15}/></button>}
            {!practice&&<button className="secondary full" onClick={onGrowth}><Icon name="award"/>永久成长</button>}
            {lastResult&&<div className="recent-command"><CommandResult outcome={lastResult} view={view}/></div>}
          </div>}
      </>}
    </aside>
  </div>
  </>;
}
