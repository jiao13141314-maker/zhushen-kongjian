import { useEffect, useState } from "react";
import type { UiView } from "../types";
import { handovers } from "./live/conversation";

const stages: Record<string,string> = {
  communication:"组织发言", private_reply:"回应私聊", action:"选择行动",
  broadcast:"等待现场", resolve:"结算行动", awaiting_intervention:"等待主神",
};

// 只显示执行进度与已经发生的本地接管。超时后不会继续把预写演出标成模型输出。
export function SolStatus({view}:{view:UiView|null}) {
  const stage=view?.phase ?? "connecting";
  const active=!!stages[stage] && stage!=="awaiting_intervention";
  const [elapsed,setElapsed]=useState(0);
  useEffect(()=>{
    setElapsed(0);
    if(!active)return;
    const since=Date.now();
    const timer=window.setInterval(()=>setElapsed(Math.floor((Date.now()-since)/1000)),1000);
    return ()=>window.clearInterval(timer);
  },[active,stage,view?.round,view?.world_id]);
  const fallback=view?handovers(view,view.round):[];
  const label=stages[stage]??(view?"现场":"连接中");
  return <strong className="sol-status" style={{fontWeight:550,color:fallback.length?"var(--accent)":"inherit"}}
    title={fallback.length?fallback.join("、")+"本回合有本地接管，详见「判定」":"已配置的模型 角色模式"}>
    {fallback.length?"部分本地接管":"Sol · "+label}{active&&elapsed>2?" "+elapsed+"s":""}
  </strong>;
}
