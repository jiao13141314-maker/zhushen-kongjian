import type { UiView } from "../types";
import { Icon } from "./Interface";
import "./fieldGuide.css";

export function SceneObjectives({view,onRecap}:{view:UiView;onRecap?:()=>void}){
  const goals=view.public_objectives??[];
  const next=goals.findIndex(g=>!g.completed);
  // A later objective can identify a missing person or describe an unvisited site.
  // Leave it folded unless the spectator specifically wants the route ahead.
  const future=(i:number)=>!view.match_view&&!view.world_ended&&!view.growth.world_ended&&next>=0&&i>next&&!goals[i].completed;
  const pending=goals.filter((_,i)=>future(i)).length;
  const row=(g:typeof goals[number],i:number)=><div key={i} className={"objective"+(g.completed?" done":"")}
    aria-current={next===i?"step":undefined} title={g.description}>
    <span aria-label={g.completed?"已完成":next===i?"当前目标":"待完成"}>{g.completed?<Icon name="check" size={13}/>:i+1}</span>
    {g.description}
  </div>;
  return <section className="objectives scene-goals" aria-label="公开目标">
    <div className="panel-head">
      <h2><Icon name="target"/>公开目标</h2>
      <span>{goals.filter(g=>g.completed).length} / {goals.length}</span>
      {onRecap&&<button className="recap-button" type="button" onClick={onRecap}>
        <Icon name="book" size={14}/>回顾
      </button>}
    </div>
    {goals.map((g,i)=>future(i)?null:row(g,i))}
    {pending>0&&<details className="future-goals"><summary>后续 {pending} 项目标 · 含剧透</summary>
      {goals.map((g,i)=>future(i)?row(g,i):null)}
    </details>}
    {!goals.length&&<p className="muted">暂时没有公开目标，留意现场。</p>}
  </section>;
}
