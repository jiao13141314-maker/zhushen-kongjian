import type { MenuProps } from "./MainMenu";
import { Brand, Icon } from "./Interface";
import { cliffId, ready08, recommendedCrew } from "../scenarioInfo";
import "./cliff.css";

export function CliffMenu(p:MenuProps){
  const world=p.worlds?.find(w=>w.world_id===cliffId);
  const crew=recommendedCrew(world,p.roster??[]);
  const resume=p.access==="resume";
  const settled=p.access==="settled";
  const checking=!p.access||p.access==="checking";
  const loading=checking||(!resume&&!!p.status?.startsWith("正在"));
  const retry=p.access==="unavailable"||(!loading&&!resume&&(!ready08(world)||!!p.status));
  return <main className="cliff-menu cliff-ward" aria-label="主菜单">
    <header className="mall-header">
      <Brand/>
      <nav aria-label="游戏选项">
        {p.onTalents&&<button disabled={p.busy} onClick={p.onTalents}><Icon name="power"/>天赋图鉴</button>}
        <button disabled={p.busy} onClick={p.onHelp}><Icon name="book"/>玩法手册</button>
        <button disabled={p.busy} onClick={p.onSettings}><Icon name="settings"/>游戏设置</button>
      </nav>
    </header>
    <section className="cliff-title" aria-labelledby="cliff-name">
      <div className="cliff-locator"><i/>住院部　/　五楼　/　501</div>
      <h1 id="cliff-name">{cliffId}</h1>
      <p className="cliff-lead">{resume?"你的队员还在这场梦里。":"病房里的六个人几乎同时醒了。他们都穿着病号服，口袋里各有一部黑色手机。"}</p>
      <p className="cliff-player">{resume?"进度已保存。继续本局就能接上他们的行动。":<><b>你是主神。</b>你派谁进病房？队员会自己行动。需要帮忙时，你可以暂停，用神力干预。</>}</p>
      <div className="cliff-actions">
        {retry?<button className="secondary" disabled={p.busy} onClick={p.onRetry}><Icon name="reset"/>重新连接</button>:
         loading?<span role="status">正在确认本局进度…</span>:
         resume?<button className="primary" onClick={p.onContinue} disabled={p.busy||!p.onContinue}><Icon name="play"/>继续本局</button>:<>
          {!!crew.length&&p.onEnter&&<button className="primary" disabled={p.busy} onClick={()=>p.onEnter?.(cliffId,crew)}>
            <Icon name="play"/>{settled?"新一局 · 序章":"进入序章"}<small>推荐 {crew.length} 人</small></button>}
          <button className="secondary" disabled={p.busy} onClick={p.onPrepare}><Icon name="team"/>自己组队</button>
        </>}
      </div>
      {retry&&<p role="status">{p.access==="unavailable"?"暂时无法确认本局进度。请检查连接后重试。":p.status||"暂时无法进入病房，请重试。"}</p>}
      {settled&&p.onContinue&&<button className="link" disabled={p.busy} onClick={p.onContinue}>查看上次结算</button>}
      {p.notice}
    </section>
    <footer><span>主神空间　/　11</span>{p.solWeb?(resume?"继续本局会调用已配置的 API。":"选人和读序章免费。点「开始行动」后会调用已配置的 API。"):p.hasAI?"已配置 AI，行动时可能产生模型调用费用。":"本地试玩 · 无需登录，进度自动保存在本机。"}</footer>
  </main>;
}
