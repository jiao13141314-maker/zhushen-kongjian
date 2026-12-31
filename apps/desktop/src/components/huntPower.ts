import type { UiView } from "../types";

type PowerState=Pick<UiView,"scene_id"|"editable_facts"|"intervention_entries"|"interventions_remaining"|"treasury"|"prompt"|"growth">;

// Plain-language descriptions of visible controls, never a predicted outcome.
// Only use the description if both sides of the offered change still match.
const help:Record<string,string>={
  "扶梯急停/按钮内陷/按钮弹起":"按钮陷进去了。让它弹起来，队员才按得下去。",
  "防晒帘/卷起/垂下":"可以放下帘子，挡住橱窗。",
  "消防门/自行回弹/保持开启":"可以把门撑住，让后面的人跟上来。",
  "应急电池/没接上/接通":"接上电池，喇叭就有电了。",
  "泄水口/铁锈堵塞/通畅":"可以清掉铁锈，让积水排出去。",
  "清洁吊篮/停在下层/升到窗边":"可以把吊篮升到窗边接人。",
  "样板床/固定/脚轮松开":"松开床脚的轮子，队员就能把床推开。",
  "货架插销/卡住/拔出":"拔掉插销，货架就能转开，让出一条路。",
  "底层缓冲器/失压/复位":"让坑底的缓冲器复位，万一货梯往下掉，还能缓一下。",
  "排污泵/停转/运转":"可以启动排污泵，把车底的积水抽走。",
  "烘干机/停机/强风":"可以让烘干机把地上的水吹开。",
  "防坠棘爪/磨平/咬合":"让棘爪卡进齿槽，就能挡住往下落的门。"
};

// A separate camera can be several actions behind the most recent poll.
// An editable control only belongs to the room currently on screen.
export function huntPower(view:PowerState,place:string){
  const points=Math.min(view.treasury.run_available,view.treasury.vault_balance);
  const canUse=!view.prompt&&!view.growth.world_ended&&view.interventions_remaining>0;
  const rewrite=view.intervention_entries.find(e=>e.kind==="rewrite_fact"&&e.remaining_quota>0&&(e.enabled||e.price>points));
  const facts=view.scene_id===place?(view.editable_facts??[]):[];
  const fact=facts.find(f=>f.allowed_values.length>1&&f.value===f.allowed_values[0]);
  const value=fact?.allowed_values[1];
  const opportunity=canUse&&rewrite&&fact&&typeof value==="string"&&typeof fact.value==="string"
    ? {item:fact.fact_id,now:fact.value,value,price:rewrite.price,affordable:points>=rewrite.price,
      help:help[[fact.fact_id,fact.value,value].join("/")]} : null;
  return {points,canUse,facts,opportunity};
}
