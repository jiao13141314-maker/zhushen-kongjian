import {useEffect, useMemo, useState} from "react";
import { advancePractice, exercises, practiceRoster, practiceRules, practiceShop, practiceView, type PracticeState } from "../practice";
import type { PlayerCommand } from "../types";
import { Board, type GuideStep } from "./Board";
import { Brand, Dialog, Icon } from "./Interface";
import { Market } from "./Market";
import { ReviewDrawer, type ReviewFilter } from "./ReviewDrawer";
import { TutorialFocus } from "./TutorialFocus";
import { Handbook } from "./Handbook";

const lessons:Record<GuideStep,[number,string,string]>={
  team:[1,"认识你的队员","你是主神，队员会自己调查。点击金框中的「沈九」，查看他的目标和能力。"],
  watch:[2,"看小队如何行动","沈九擅长搜集情报。点「观察下一回合」，看看他能否找到值班日志。正式游戏会自动推进。"],
  open:[3,"什么时候要出手？","日志已经找到，公开目标完成了 1 项。电闸还关着，试试「主神干预」。"],
  rewrite:[3,"选择干预方式","点「改写事实」，查看守望屋里能改变的条件。"],
  send:[3,"接通备用电源",`电闸已选好。点「确认改写」查看代价，再花 ${practiceRules.rewrite} 神力开启电闸。`],
  effect:[4,"看干预的效果","楼梯亮了，点「继续观察」，看看队员发现了什么。"],
  arrive:[5,"全员安全抵达","小队避开了松动的扶手，已经到了灯室。接下来让他们自己点灯，点「查看结算」看本局收获。"],
  end:[6,"让队员自己做决定",`目标完成，每人获得 ${practiceRules.points} 点。点「返回主神空间」看队员如何购物、使用印记。`],
  shop:[6,"回到主神空间","个人点数用于购物，印记可以保留、训练或强化。"],
  finish:[6,"教程完成","现在你可以独立观察一个世界了。"]
};
type Props={guided:boolean;worldId:string;ids:string[];onExit:()=>void;onFinish:()=>void;native:boolean};
export function Practice({guided,worldId,ids,onExit,onFinish,native}:Props){
  const initial:PracticeState={guided,world:guided?0:Math.max(0,exercises.findIndex(w=>w.world_id===worldId)),ids:guided?practiceRoster.map(c=>c.id):ids,stage:0,changed:false,returned:false};
  const [state,setState]=useState<PracticeState>(initial);
  const [step,setStep]=useState<GuideStep>("team");
  const [shopOpen,showShop]=useState(false),[help,showHelp]=useState(false);
  const [review,showReview]=useState(false);
  const [focus,setFocus]=useState(true);
  const [filter,setFilter]=useState<ReviewFilter>("all"),[pos,setPos]=useState(0);
  const [auto,setAuto]=useState(false);
  const [editing,setEditing]=useState(false);
  const [attempt,setAttempt]=useState(0);
  const view=useMemo(()=>practiceView(state),[state]);
  const [num,title,description]=lessons[step];
  const go=(next:GuideStep)=>{setStep(next);if(next==="end")setState(s=>({...s,stage:4}))};
  const advance=()=>{
    if(guided){
      if(step==="watch"){setState(s=>({...s,stage:1}));go("open")}
      if(step==="effect"){setState(advancePractice);go("arrive")}
      if(step==="arrive")go("end");
    }else{
      setState(advancePractice);
    }
  };
  useEffect(()=>{
    if(guided||!auto||editing||view.prompt||state.stage===4||review||help)return;
    const timer=window.setTimeout(()=>setState(advancePractice),6500);
    return ()=>clearTimeout(timer);
  },[guided,state,review,help,auto,view.prompt,editing]);
  const submit=(cmd:PlayerCommand)=>{
    if(cmd.type==="rewrite_fact"&&state.stage===1&&cmd.new_value===true){
      setEditing(false);setState(s=>({...s,changed:true}));if(guided)go("effect")
    }
  };
  const restart=()=>{setAttempt(n=>n+1);setEditing(false);setState(initial);setStep("team");setFocus(true);setAuto(false);showShop(false);setFilter("all");setPos(0)};
  const action=step==="watch"?"观察下一回合":step==="effect"?"继续观察":step==="arrive"?"查看结算":"";
  return <div className="app playing practice">
    <header className="masthead">
      <Brand/><span className="demo-badge">{guided?"新手教程":"自由演练"} · 不写存档</span>
      <div className="head-tools">
        {guided&&<button aria-pressed={focus} onClick={()=>setFocus(v=>!v)}><Icon name="target"/>{focus?"隐藏提示":"显示提示"}</button>}
        <button onClick={()=>showHelp(true)}><Icon name="book"/>玩法手册</button>
        <button onClick={restart}><Icon name="reset"/>重新练习</button>
        <button onClick={onExit}><Icon name="close"/>{guided?"退出教程":"返回大厅"}</button>
      </div>
    </header>
    {guided?<section className="coach" aria-label="新手引导">
      <div className="lesson-meter" aria-hidden="true">{[1,2,3,4,5,6].map(i=><i key={i} className={i<=num?"done":""}/>)}</div>
      <span className="step-number"><b>0{num}</b> / 06</span>
      <div className="coach-text" aria-live="polite"><h2>{title}</h2><p>
        {step==="effect"&&`电闸打开了！神力从 ${practiceRules.budget} 降到 ${view.treasury.run_available}，干预还剩 ${view.interventions_remaining} 次。`}
        {description}
      </p></div>
      {action&&<button className="primary" onClick={advance}>{action}<Icon name="arrow"/></button>}
    </section>:<section className="coach rehearsal">
      <div className="coach-text"><h2>{view.growth.world_ended?"演练结束":editing?"演练已暂停":auto?"正在自动推进":"逐回合练习"}</h2>
        <p>{view.growth.world_ended?"返回主神空间查看队员选择，或回大厅切换剧本。":editing?"可以慢慢看。提交或收起干预后，演练会恢复原来的节奏。":state.changed?"改写已生效。可以继续观察队员如何行动。":state.stage===1?"现在可以打开主神干预，试试改变现场条件，也可以继续等待。":"演练使用示例剧情。正式游戏中，队员会根据剧本或 AI 决策自主行动。"}</p></div>
      {!view.growth.world_ended&&!editing&&<><button className="secondary" onClick={()=>setAuto(!auto)}>{auto?"暂停演练":"自动推进"}</button><button className="primary" onClick={advance}>下一回合<Icon name="next"/></button></>}
    </section>}
    <Board key={state.world+"-"+attempt} onOpenPower={()=>{if(!guided)setEditing(true)}} onClosePower={()=>setEditing(false)}
      view={view} outcomes={[]} onCommand={submit} onReview={()=>showReview(true)}
      onGrowth={()=>{setState(s=>s.returned?s:{...s,returned:true});if(guided)go("shop");showShop(true)}} guide={guided?{step,go}:undefined} practice/>
    {guided&&focus&&!help&&!review&&!shopOpen&&!view.prompt&&step!=="finish"&&<TutorialFocus step={step}/>}

    {review&&<ReviewDrawer view={view} open filter={filter} onFilter={setFilter} onClose={()=>showReview(false)} scrollTop={pos} onScrollChange={setPos}/>}
    {help&&<Handbook native={native} onClose={()=>showHelp(false)}/>}
    {shopOpen&&step!=="finish"&&<Dialog className="growth-drawer wide-dialog training-return" title="主神空间 · 练习结算" onClose={()=>{showShop(false);if(guided)go("end")}}>
      <div className="drawer-body">
        <Market team={view.characters} items={practiceShop} decisions={view.growth.shop_decisions} training/>
      </div>
      <div className="shop-footer">
        {guided?<button className="primary guide-confirm" onClick={()=>go("finish")}>看完决定，完成教学<Icon name="arrow"/></button>
        :<button className="primary" onClick={onExit}>返回大厅<Icon name="arrow"/></button>}
      </div>
    </Dialog>}
    {guided&&step==="finish"&&<Dialog className="completion" title="教程完成" onClose={onFinish}>
      <div className="success-emblem"><Icon name="award" size={35}/></div>
      <h3>全员平安归队</h3>
      <p>你接通了电闸，队员自己避开危险、点亮了灯塔。</p>
      <div className="takeaways"><p><Icon name="target"/>先看公开目标，点队员头像了解他们的打算。</p>
      <p><Icon name="power"/>需要帮忙时再干预，确认前可以查看代价。</p>
      <p><Icon name="bag"/>队员用个人点数购物，和主神的神力分开算。</p></div>
      <p className="muted">这次练习不会改变存档。{native?"回大厅选剧本和队员，点「进入序章」。读完点「开始行动」才开新局。已有进度可回主菜单继续。":"回到大厅可以自己组队，点「自由演练」再试一次。"}</p>
      <div className="modal-actions"><button className="secondary" onClick={restart}>再练一次</button><button className="primary" onClick={onFinish}>完成并返回大厅<Icon name="arrow"/></button></div>
    </Dialog>}
  </div>;
}
