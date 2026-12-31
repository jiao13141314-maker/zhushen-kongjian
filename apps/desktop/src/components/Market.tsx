import type { CharacterView, ShopItemView, ShopDecision } from "../types";
import { Icon, Portrait } from "./Interface";
import "./market.css";

const labels: Record<string,string>={equipment:"装备",consumable:"消耗品",bloodline:"血统",talent:"通用天赋",training:"训练"};
const action: Record<string,string>={equipment:"装备了",consumable:"使用了",bloodline:"融合了",talent:"学会了",training:"完成了"};
type Props={
  team:CharacterView[]; items:ShopItemView[]; decisions?:ShopDecision[]|null;
  training?:boolean; busy?:boolean; onRetry?:()=>void;
};

export function Market({team,items,decisions,training,busy,onRetry}:Props){
  const fallen=team.filter(c=>!c.alive&&c.in_lineup!==false);
  const waiting=team.filter(c=>c.alive&&c.in_lineup===false);
  const count=decisions?.reduce((n,d)=>n+d.purchases.length,0)??0;
  const total=decisions?.reduce((n,d)=>n+d.before-d.after,0)??0;
  return <section className="market receipts" aria-label="队员自主采购">
    <div className="receipt-head">
      <div><h3>队员自主采购</h3><p>每个人根据性格、伤势和已有装备花自己的点数，也可以攒起来。{training?"这里回放本次练习对应的角色决定。":"不消耗主神的神力。"}</p></div>
      {decisions!=null&&<strong>{count} 件　·　{total} 点</strong>}
    </div>
    {decisions==null?<div className="muted" role="status">
      {busy?"轮回者正在考虑各自的需要…":"正在等待队员的购物决定。"}
      {!busy&&onRetry&&<button className="link" onClick={onRetry}>重新读取决定</button>}
    </div>:<div className="receipt-list">
      {decisions.map(d=>{
        const who=team.find(c=>c.id===d.character_id);
        const marks=who?.innate_talent?.decision;
        return <article className="receipt" key={d.character_id}>
          <header><Portrait person={{id:d.character_id,name:d.name}}/>
            <div><h4>{d.name}</h4>
              <div className="receipt-balance"><span>{d.before} 点</span><Icon name="arrow" size={16}/><b>{d.after} 点</b></div>
            </div>
            <span className="receipt-price">{d.before===d.after?"保留点数":"−"+(d.before-d.after)+" 点"}</span>
          </header>
          {d.purchases.map(p=><div className="receipt-item" key={p.item_id}>
            <b>{action[p.kind]??"买下了"}「{p.name}」</b><p>{items.find(i=>i.item_id===p.item_id)?.description}</p>
          </div>)}
          {!d.purchases.length&&<div className="receipt-item"><b>暂时没有购买</b></div>}
          <p className="receipt-quote">“{d.reason}”</p>
          {training&&marks&&<div className="receipt-marks"><b><Icon name="power" size={14}/>印记 {marks.before} → {marks.after}　{marks.effect}</b><p>{marks.reason}</p></div>}
        </article>
      })}
    </div>}
    {fallen.length>0&&<p className="receipt-fallen"><Icon name="alert" size={16}/>{fallen.map(c=>c.name).join("、")}已阵亡，不再购物。回到主神空间，可从待命队员或新人中补位。</p>}
    {waiting.length>0&&<p className="muted">待命的{waiting.map(c=>c.name).join("、")}没有参加本局，点数保留。</p>}
    {!training&&<details className="receipt-shelf"><summary>查看商店目录 · {items.length} 件</summary>
      <div className="shop-grid">{items.map(item=><div key={item.item_id} className={"shop-item "+item.kind}>
        <div className="shop-item-head"><span>{labels[item.kind]??item.kind}</span><em>{item.price} 点</em></div>
        <b>{item.name}</b><p>{item.description}</p>
      </div>)}</div>
    </details>}
  </section>;
}
