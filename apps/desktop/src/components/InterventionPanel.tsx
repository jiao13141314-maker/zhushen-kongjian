import {useState} from "react";
import type {CommandOutcome, PlayerCommand, UiView, RewardKind} from "../types";
import {Dialog, Icon} from "./Interface";
import { huntEdition, edition11 } from "../scenarioInfo";

interface Props {
  view:UiView;
  outcomes:CommandOutcome[];
  onSubmit:(cmd:PlayerCommand)=>void;
  onFreeText?: (text:string)=>void;
  onClose:()=>void;
  practice?:boolean;
  guide?:"open"|"rewrite"|"send";
  onExpand?:()=>void;
  busy?:boolean;
  autoPaused?:boolean;
  hint?:string;
}
const label=(v:unknown)=>v===true?"开启":v===false?"关闭":typeof v==="string"?v:JSON.stringify(v);
const rewardLabel:Record<RewardKind,string>={attribute_plus1:"属性 +1",skill_plus1:"技能 +1",bloodline:"血统赐福"};
const reasons:Record<string,string>={
  air_drop:"物品会落在目标附近，队员需要自行发现。",rewrite_fact:"改变此处已公开的环境条件。",
  reroll:"仅限检定结算前。已结算的结果无法重掷。",reward_attribute_plus1:"提升一项未满的属性。",
  reward_skill_plus1:"提升等级最低的一项技能。",reward_bloodline:"为一名队员赐予血统，替换现有血统。",
  abort_world:"结束当前剧本，进入结算。"
};
export function CommandResult({outcome,view}:{outcome:CommandOutcome;view:UiView}){
  const detail=outcome.message.replace(/\bR\d+\b/g,id=>view.characters.find(c=>c.id===id)?.name??id);
  const status=outcome.status.toLowerCase();
  const rejected=status==="rejected";
  const applied=status==="applied";
  return <div className={"outcome "+(rejected?"reject":"")}>
    <b>{rejected?"未生效":applied?"已生效":"待确认"}</b> · {detail}
  </div>;
}

export function InterventionPanel({view,outcomes,onSubmit,onFreeText,onClose,practice,guide,onExpand,busy,autoPaused,hint}:Props){
  const [open,setOpen]=useState(()=>view.world_id==="偷天换日"&&view.editable_facts?.length?"rewrite_fact":"");
  const [confirm,setConfirm]=useState<{cmd:PlayerCommand;price:number;detail:string}|null>(null);
  const [choice,setChoice]=useState(""),[newIndex,setNewIndex]=useState(0);
  const [target,setTarget]=useState(""),[item,setItem]=useState("");
  const [custom,setCustom]=useState({scene:"",fact:"",value:""});
  const [action,setAction]=useState(""),[check,setCheck]=useState("");
  const [text,setText]=useState(""),[reason,setReason]=useState("玩家中止");
  const chars=view.characters.filter(c=>c.alive&&c.in_lineup!==false);
  const actor=chars.find(c=>c.id===target)??chars[0];
  const entries=huntEdition?view.intervention_entries.filter(e=>e.kind!=="abort_world"):view.intervention_entries;
  const facts=(view.editable_facts??[]).filter(f=>f.allowed_values.some(v=>JSON.stringify(v)!==JSON.stringify(f.value)));
  const fact=facts.find(f=>f.fact_id===choice)??facts[0];
  const alternatives=(fact?.allowed_values??[]).filter(v=>JSON.stringify(v)!==JSON.stringify(fact.value));
  const nextValue=alternatives[newIndex]??alternatives[0];
  const drop=view.air_drop_items;
  const itemId=drop?.find(i=>i===item)??drop?.[0]??item.trim();
  function submit(){
    if(!confirm)return;
    const cmd=confirm.cmd;
    setConfirm(null);setOpen("");
    onSubmit(cmd.type==="reward"?{...cmd,confirmed:true}:cmd);
  }
  const targetSelect=<label>队员<select value={actor?.id??""} onChange={e=>setTarget(e.target.value)}>{chars.map(c=><option key={c.id} value={c.id}>{c.name}</option>)}</select></label>;
  function row(kind:string){
    const entry=entries.find(e=>e.kind===kind);
    if(!entry)return null;
    const {price}=entry;
    const reward=kind.startsWith("reward_")?kind.substring(7) as RewardKind:null;
    const blocked=!!busy||!entry.enabled||!!view.prompt||view.growth.world_ended||view.interventions_remaining<1||price>view.treasury.run_available||price>view.treasury.vault_balance;
    const noDrops=kind==="air_drop"&&drop?.length===0;
    const noFacts=kind==="rewrite_fact"&&view.editable_facts!==undefined&&!facts.length;
    const enabled=!blocked&&!noDrops&&!noFacts;
    const why=noDrops?"这部剧本没有可空投物品。":noFacts?"当前地点没有可改写的公开条件。":price>Math.min(view.treasury.run_available,view.treasury.vault_balance)?"本局可用神力不足。":kind==="rewrite_fact"&&hint?hint:reasons[kind]||entry.consequence;
    const question=(cmd:PlayerCommand,detail:string)=>setConfirm({cmd,price,detail});
    const submitButton=(cmd:PlayerCommand,detail:string,disabled=false)=><button type="button" className={"primary full "+(guide&&kind==="rewrite_fact"?"guide-target":"")}
      disabled={disabled||!enabled} onClick={()=>question(cmd,detail)}>{kind==="abort_world"?"查看中止后果":kind==="rewrite_fact"?"确认改写":"查看代价"}<Icon name="right" size={15}/></button>;
    return <div className={"intervention "+(!enabled?"disabled ":"")+(open===kind?"chosen":"")} key={kind}>
      <button className={"intervention-head "+(guide&&kind==="rewrite_fact"&&open!==kind?"guide-target":"")} disabled={!enabled}
        aria-expanded={open===kind} onClick={()=>{setOpen(open===kind?"":kind);if(kind==="rewrite_fact"&&open!==kind)onExpand?.()}}>
        <span className="label">{huntEdition&&kind==="rewrite_fact"&&fact?fact.fact_id:reward?"奖励 · "+rewardLabel[reward]:entry.label}</span>
        <span className="price">{price?price+" 神力":"不扣神力"}</span><Icon name={open===kind?"down":"right"} size={15}/>
      </button>
      <div className="muted small consequence">{why}</div>
      {open===kind&&enabled&&<div className="form">
        {kind==="rewrite_fact"&&(fact&&huntEdition&&facts.length===1&&alternatives.length===1?
          <div className="fact-form">
            <p>{view.scene_name} · {label(fact.value)} → {label(nextValue)}</p>
            {submitButton({type:"rewrite_fact",scene_id:view.scene_id,fact_id:fact.fact_id,new_value:nextValue},
              view.scene_name+" · "+fact.fact_id+" 由"+label(fact.value)+"改为"+label(nextValue)+"。")}
          </div>:fact?<div className="fact-form">
          <label>地点与条件<select value={fact.fact_id} onChange={e=>{setChoice(e.target.value);setNewIndex(0)}}>{facts.map(f=><option value={f.fact_id} key={f.fact_id}>{view.scene_name} · {f.fact_id}</option>)}</select></label>
          <label>当前为{label(fact.value)}，改为<select value={String(newIndex)} onChange={e=>setNewIndex(Number(e.target.value))}>{alternatives.map((v,i)=><option key={i} value={i}>{label(v)}</option>)}</select></label>
          {submitButton({type:"rewrite_fact",scene_id:view.scene_id,fact_id:fact.fact_id,new_value:nextValue},view.scene_name+" · "+fact.fact_id+" 由"+label(fact.value)+"改为"+label(nextValue)+"。")}
        </div>:<>
          <label>地点编号<input value={custom.scene||view.scene_id} onChange={e=>setCustom({...custom,scene:e.target.value})}/></label>
          <label>条件名称<input value={custom.fact} onChange={e=>setCustom({...custom,fact:e.target.value})}/></label>
          <label>新值<input value={custom.value} onChange={e=>setCustom({...custom,value:e.target.value})}/></label>
          <button className="primary" disabled={!custom.fact.trim()||!custom.value.trim()} onClick={()=>{
            let value:unknown=custom.value;try{value=JSON.parse(custom.value)}catch{/* Allow text values. */}
            question({type:"rewrite_fact",scene_id:custom.scene||view.scene_id,fact_id:custom.fact.trim(),new_value:value},custom.fact+" → "+label(value))
          }}>确认改写</button>
        </>)}
        {kind==="air_drop"&&<>
          <label>物品{drop?<select value={itemId} onChange={e=>setItem(e.target.value)}>{drop.map(s=><option key={s} value={s}>{s==="I05"?"旧式对讲机":s}</option>)}</select>:<input value={item} onChange={e=>setItem(e.target.value)}/>}</label>
          {targetSelect}
          {actor&&submitButton({type:"air_drop",item_id:itemId,target_character_id:actor.id},"在"+actor.name+"附近投放 "+itemId+"。",!itemId)}
        </>}
        {kind==="reroll"&&<>
          {targetSelect}
          <label>行动编号<input value={action} onChange={e=>setAction(e.target.value)}/></label>
          <label>检定编号<input value={check} onChange={e=>setCheck(e.target.value)}/></label>
          {actor&&submitButton({type:"reroll",character_id:actor.id,action_id:action.trim(),check_id:check.trim()},"重掷"+actor.name+"的「"+action+"」检定。",!action.trim()||!check.trim())}
        </>}
        {reward&&actor&&<>{targetSelect}{submitButton({type:"reward",character_id:actor.id,reward,confirmed:false},actor.name+" · "+rewardLabel[reward]+"。"+why)}</>}
        {kind==="abort_world"&&<><label>中止原因<input value={reason} onChange={e=>setReason(e.target.value)}/></label>{submitButton({type:"abort_world",reason},"本局将提前结束，无法返回当前回合。")}</>}
      </div>}
    </div>;
  }
  return <section className="power-menu">
    <div className="panel-head"><h2><Icon name="power"/>主神干预</h2><button className="link" disabled={busy} onClick={onClose}>{autoPaused?"收起并继续":"收起"}<Icon name="down" size={15}/></button></div>
    {!practice&&<p className="power-pause"><Icon name="pause" size={14}/>{autoPaused?"已为你暂停。提交或收起后会继续。":"手动暂停中。提交后点「继续」生效。"}</p>}
    <div className="intervention-list">
      {row("rewrite_fact")}
      {!practice&&<>
        {row("reward_skill_plus1")}
        <details className="advanced" open={undefined}><summary>其他干预与高级指令</summary>
          {["reward_attribute_plus1","reward_bloodline","air_drop","reroll","abort_world"].map(row)}
          {onFreeText&&<div className="form"><label>输入指令<textarea rows={2} placeholder={huntEdition?"输入干预指令，确认前会显示代价":"例如，改写 守望屋:电闸 为 true"} value={text} onChange={e=>setText(e.target.value)}/></label>
            <button className="secondary" disabled={busy||!text.trim()||view.interventions_remaining<1} onClick={()=>{onFreeText(text);setText("")}}>检查指令</button></div>}
        </details>
      </>}
      <p className="small muted">{edition11?"":huntEdition?"任务还能继续时，队员濒死才有机会获救。主任务失败会抹杀全队。":"濒死时会自动询问是否救人。"}免死还剩 {view.death_override_remaining} 次，每次也占 1 次干预。</p>
      {outcomes.length>0&&<ul className="outcomes">{outcomes.slice(-4).reverse().map((o,i)=><li key={i}><CommandResult outcome={o} view={view}/></li>)}</ul>}
    </div>
    {confirm&&!view.prompt&&<Dialog title={confirm.cmd.type==="abort_world"?"确定中止世界？":"确认这次干预？"} onClose={()=>setConfirm(null)}>
      <p className="dialog-lead">{confirm.detail}</p><div className="price-preview">
       <div>本局神力 <b>{view.treasury.run_available} → {view.treasury.run_available-confirm.price}</b></div>
       <div>可用次数 <b>{view.interventions_remaining} → {view.interventions_remaining-1}</b></div></div>
      <p className="muted">{practice?"练习只使用模拟神力，不影响正式存档。":"生效后将从金库同步扣除对应神力。指令被拒绝不扣费。"}</p>
      {!practice&&<p className="muted">{autoPaused?"提交成功后，队伍会继续行动。":"当前为手动暂停，提交后点顶栏「继续」生效。"}</p>}
      <div className="modal-actions"><button className="secondary" onClick={()=>setConfirm(null)}>取消</button><button className={"primary "+(guide?"guide-confirm ":"")+(confirm.cmd.type==="abort_world"?"danger-btn":"")} disabled={busy} onClick={submit}>{confirm.price?"消耗 "+confirm.price+" 神力":confirm.cmd.type==="abort_world"?"确认中止":"确认干预"}</button></div>
    </Dialog>}
  </section>;
}
