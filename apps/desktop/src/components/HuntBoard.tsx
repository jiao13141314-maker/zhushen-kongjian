import { useEffect, useState, type ComponentProps } from "react";
import type { UiView } from "../types";
import type { Board } from "./Board";
import { edition10, edition11, wardMates, scenarioInfo } from "../scenarioInfo";
import { awaitingSettlement } from "../settlement";
import { Dialog, Health, Icon, Portrait } from "./Interface";
import { InterventionPanel, CommandResult } from "./InterventionPanel";
import { RosterPanel } from "./RosterPanel";
import { SceneObjectives } from "./SceneObjectives";
import { LiveStream } from "./LiveStream";
import { huntPower } from "./huntPower";
import "./huntBoard.css";
import "./oathDock.css";

type Props=ComponentProps<typeof Board>&{camera:UiView|null;published:UiView|null;place:string;feedback:string};

export function HuntBoard({view,camera,published,place,feedback,paused,busy,powerMode,onOpenPower,onClosePower,
  outcomes,onCommand,onReview,onRecap,onGrowth,onFreeText}:Props){
  const [sheet,setSheet]=useState<"crew"|"mission"|null>(null);
  const [selected,select]=useState<string|null>(null);
  const openCrew=(id:string|null)=>{select(id);setSheet("crew")};
  const close=()=>setSheet(null);
  useEffect(()=>{if(view.prompt||powerMode)close()},[view.prompt,powerMode]);

  const brief=scenarioInfo(view.world_id);
  const finished=!!published?.growth.world_ended;
  const settling=finished&&awaitingSettlement(view);
  const goal=published?published.public_objectives?.find(g=>!g.completed)?.description:view.public_objectives?.[0]?.description;
  const members=(published??view).characters.filter(c=>c.in_lineup!==false);
  const {points,canUse,facts,opportunity}=huntPower(view,place);
  const remaining=view.interventions_remaining;
  const inactive=busy||!!view.prompt;
  const showPower=!!powerMode&&!view.prompt&&!view.growth.world_ended;
  const result=outcomes[outcomes.length-1];
  const restricted=published?members.some(m=>m.alive!==view.characters.find(c=>c.id===m.id)?.alive):members.some(m=>!m.alive);

  // Only the cast is known before playback. State changes, including deaths, wait for the camera.
  const names=members.map(m=>m.name).join("、");
  const fallen=published?members.filter(m=>!m.alive).map(m=>m.name):[];
  const cleared=published?.world_ended?.reason==="world_cleared";
  const outcome=cleared?(edition11?"小队已通关。":"誓约完成，布里斯班得救了。"):published?.world_ended?.reason==="all_dead"?"全队阵亡，行动失败。":"本局结束。";
  return <div className={"hunt-board"+(edition11?" oath-stage ward-stage":edition10?" oath-stage":"")}>
    <LiveStream view={camera??view} paused={paused&&!view.prompt} onReview={onReview}/>
    {edition11||edition10?<aside className="oath-dock" aria-label="主神操作">
      <div className={"oath-situation"+(finished?" complete":"")}>
        <p className="oath-objective"><Icon name="target" size={18}/><strong>{finished?outcome:brief.question}</strong></p>
        <p className="oath-identity"><b>你是主神。</b>{edition11?"你派出的队员是"+names+"。":"你派"+names+"加入了「残梦」。"}</p>
        {!edition11&&<p className="oath-relations">李鸿瑞是委托人，马尔斯是帮派老板。</p>}
        {!!fallen.length&&<p className="oath-loss" role="status">已阵亡　{fallen.join("、")}</p>}
      </div>
      <div className="oath-party">
        {members.map(m=><button type="button" key={m.id} disabled={!published} onClick={()=>openCrew(m.id)}>
          <Portrait person={m}/><span><b>{m.name}</b>
          {published&&<Health hp={m.hp} max={m.max_hp} alive={m.alive}/>}</span>
        </button>)}
      </div>
      {!finished&&<div className="oath-power">
        {opportunity?<span>可干预　<b>{opportunity.item}</b>　{opportunity.now} → {opportunity.value}　{opportunity.affordable?opportunity.price+" 神力":"还差 "+(opportunity.price-points)+" 神力"}</span>:
         result&&published===view?<CommandResult outcome={result} view={view}/>:null}
        <small>神力 {points}　免死 {view.death_override_remaining} 次</small>
      </div>}
      <div className="oath-actions-live">
        <button aria-label={edition11?"手机":"任务"} onClick={()=>setSheet("mission")}><Icon name="target"/>{edition11?"手机":"任务"}</button>
        <button aria-label="小队" onClick={()=>openCrew(null)} disabled={!published}><Icon name="team"/>小队</button>
        {onRecap&&<button disabled={inactive} onClick={onRecap}><Icon name="book"/>回顾</button>}
        {!finished&&<button disabled={inactive||view.growth.world_ended} onClick={onGrowth}><Icon name="award"/>成长</button>}
        {finished?<button className="primary" disabled={busy||settling} onClick={onGrowth}>{settling?"正在结算":"查看结算"}</button>:
          <button type="button" className="primary" disabled={inactive||!canUse} onClick={onOpenPower}>
            <Icon name="power"/>{remaining?"主神干预":"干预已用完"}{remaining>0&&<small>余 {remaining} 次</small>}
          </button>}
      </div>
    </aside>:<aside className="hunt-dock" aria-label="主神操作">
      <div className="hunt-summary">
        <button className="hunt-mission" aria-label="任务" onClick={()=>setSheet("mission")}>
          <span><Icon name="target"/>任务<Icon name="right" size={15}/></span>
          <strong>{finished?"本局结束":goal||brief.question}</strong>
        </button>
        <div className="hunt-crew">
          <button aria-label="小队" onClick={()=>openCrew(null)} disabled={!published}>
            <Icon name="team"/>小队{published?<Icon name="right" size={15}/>:<small>入场中</small>}
          </button>
          <div className="hunt-members">
            {members.map(m=><button type="button" key={m.id} disabled={!published} onClick={()=>openCrew(m.id)}>
              <Portrait person={m}/><span><b>{m.name}</b>
                {published&&<Health hp={m.hp} max={m.max_hp} alive={m.alive}/>}</span>
            </button>)}
          </div>
        </div>
      </div>
      <div className="hunt-links">
        {onRecap&&<button disabled={inactive} onClick={onRecap}><Icon name="book"/>回顾</button>}
        {!finished&&<button disabled={inactive||view.growth.world_ended} onClick={onGrowth}><Icon name="award"/>成长</button>}
      </div>
      {finished?<div className="hunt-controls">
        <button className="primary" disabled={busy||settling} onClick={onGrowth}><Icon name="award"/>{settling?"正在结算":"查看结算"}</button>
      </div>:<div className="hunt-controls">
        {opportunity?<div className="hunt-device">
          <b>{opportunity.item}<span>{opportunity.affordable?opportunity.price+" 神力":"还差 "+(opportunity.price-points)+" 神力"}</span></b>
          <span className="hunt-change">{opportunity.now} <Icon name="arrow" size={14}/> {opportunity.value}</span>
          {opportunity.help&&<p>{opportunity.help}</p>}
        </div>:result&&published===view?<div className="hunt-result"><CommandResult outcome={result} view={view}/></div>:null}
        <div className="hunt-funds"><span>神力 <b>{points}</b></span><span>免死 {view.death_override_remaining} 次</span></div>
        <button type="button" className="primary" disabled={inactive||!canUse} onClick={onOpenPower}>
          <Icon name="power"/>{remaining?"主神干预":"干预已用完"}{remaining>0&&<small>余 {remaining} 次</small>}
        </button>
      </div>}
    </aside>}
    {!view.prompt&&sheet==="crew"&&published&&<Dialog title="出战队员" className="hunt-details" onClose={close}>
      <RosterPanel view={published} selectedId={selected} onSelect={select}/>
    </Dialog>}
    {!view.prompt&&sheet==="mission"&&<Dialog title={edition11?"病号服里的手机":"主神下达 · 仅轮回者可见"} className="hunt-details" onClose={close}>
      <p className="dialog-lead">{brief.question}</p>
      {edition10&&<p className="oath-who">你是主神，派出了{names}。他们是街头帮派「残梦」的成员。李鸿瑞是委托人，马尔斯是帮派老板。当地人都不知道主神的存在。</p>}
      {edition11?<p className="ward-remember">你派出了{names}。刚醒来时，同病房的还有{wardMates(brief.cast,members.length).map(c=>c.name).join("、")}。</p>:published&&<SceneObjectives view={published}/>}
    </Dialog>}
    {showPower&&<Dialog title="主神干预" className="hunt-intervention"
      onClose={()=>{if(!busy)onClosePower?.()}}>
      <div className="hunt-funds"><span>可用神力 <b>{points}</b></span><span>还可干预 {remaining} 次</span></div>
      {restricted&&<p className="muted">这段行动还没播完。继续观看后就能选择队员。</p>}
      {feedback&&<p role="status" className="hunt-feedback">{feedback}</p>}
      <InterventionPanel key={JSON.stringify([view.scene_id,facts])} hint={opportunity?.help} view={{...view,editable_facts:facts,
        intervention_entries:restricted?view.intervention_entries.filter(e=>e.kind==="rewrite_fact"):view.intervention_entries}}
        outcomes={outcomes} busy={busy} autoPaused={powerMode==="automatic"} onClose={()=>onClosePower?.()}
        onSubmit={onCommand} onFreeText={restricted?undefined:onFreeText}/>
    </Dialog>}
  </div>;
}
