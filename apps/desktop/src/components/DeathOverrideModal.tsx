import type { InterventionChoice, UiView } from "../types";
import { Dialog, Icon, Portrait } from "./Interface";

export function DeathOverrideModal({view,onSubmit,disabled,training=false,onExit}:{
  view:UiView;onSubmit:(choice:InterventionChoice)=>void;disabled:boolean;training?:boolean;onExit?:()=>void;
}){
  const prompt=view.prompt;
  if(!prompt)return null;
  const seconds=Math.max(0,Math.ceil(prompt.remaining_seconds));
  const price=view.death_override_price??100;
  const canSave=Math.min(view.treasury.run_available,view.treasury.vault_balance)>=price&&view.interventions_remaining>0&&view.death_override_remaining>0;
  return <Dialog title={training?"免死演练":"有人濒死"} onClose={()=>{}} fixed className="death-dialog">
    <div className="emergency">
      <Portrait person={{id:prompt.character_id,name:prompt.character_name}}/>
      <div><h3>{prompt.character_name}即将阵亡</h3>
        <p>{training?"练习不计时，两种选择都可继续。":"剩余 "+seconds+" 秒，超时将不干预。"}
          {prompt.queue_size>1?"  当前第 "+prompt.queue_position+" / "+prompt.queue_size+" 人":""}</p>
      </div>
    </div>
    <p>{training?"这是一次模拟险情。":""}花费 {price} 神力可以让{prompt.character_name}以 1 点生命存活。放弃救援会保留神力，这名队员将阵亡。</p>
    <div className="price-preview"><div>可用神力<b>{view.treasury.run_available}</b></div><div>干预剩余<b>{view.interventions_remaining} 次</b></div><div>免死剩余<b>{view.death_override_remaining} 次</b></div></div>
    <p className="muted">{canSave?"救援会同时用掉 1 次干预和 1 次免死。":"神力或剩余次数不足，无法救援。"}</p>
    <div className="modal-actions">
      {onExit&&<button className="link" onClick={onExit}>退出练习</button>}
      <button className="secondary" disabled={disabled} onClick={()=>onSubmit("decline")}>不干预</button>
      <button className="primary" disabled={disabled||!canSave} onClick={()=>onSubmit("intervene")}><Icon name="heart"/>救下{prompt.character_name} · {price} 神力</button>
    </div>
  </Dialog>;
}
