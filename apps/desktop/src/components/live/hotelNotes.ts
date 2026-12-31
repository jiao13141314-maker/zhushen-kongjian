import { cycleStart } from "./sequence.ts";
import { captionsFor } from "./captions.ts";
import type { UiView } from "../../types";
import type { FeedLine } from "./conversation";

type RecordLine = {kind:string; title:string; text:string; requires?:string[]};
// Each note is a compact restatement of evidence already shown, never a
// preview of a future beat. A failed check and a successful check stay separate.
const entries:Record<string,RecordLine>={
  旅_早一分钟:{kind:"现场",title:"第一声铃",text:"镜中的方糖先掉下去。秒针走完一圈，手边的糖才掉。镜中写着“黄联出门”。",requires:["糖","黄联"]},
  旅_旧字:{kind:"物证",title:"告示下面的铜牌",text:"原牌写着“黄联放行，白联代班”。",requires:["黄联放行","白联代班"]},
  旅_残字:{kind:"现场",title:"胶纸撕坏了",text:"只看清一个“班”字，原来的话还无法确认。",requires:["班"]},
  旅_分线:{kind:"现场",title:"两条传送带",text:"外送带通到街上的失物筐。回程带经过柜台旁的工牌。",requires:["工牌","失物筐"]},
  旅_回店:{kind:"实测",title:"白联试验",text:"小鸭回到柜台，白联盖着代班红章。带回一块旧工牌。",requires:["白联","工牌","代班"]},
  旅_上街:{kind:"实测",title:"黄联试验",text:"小鸭到了街上，黄联盖着放行章。一枚铜钥匙掉进回筒。",requires:["黄联","放行","钥匙"]},
  旅_母子:{kind:"现场",title:"柜顶的旧照片",text:"照片上的孩子和前台都缺了一小块左耳。值夜表上多了自己的名字。",requires:["左耳","值夜表"]},
  旅_签名:{kind:"物证",title:"值夜表与歇业条款",text:"于灯代填了名字。白联替他值一夜。条款写明，客人把总钥匙夹在一白一黄两张正联中间送回，内外两班可以一起下班。",requires:["于灯","正联","下班"]},
  旅_钥匙:{kind:"实测",title:"总钥匙",text:"钥匙柄的三角缺口和钩上的印子吻合，背面刻着“总钥匙”。",requires:["缺口","总钥匙"]},
  旅_卡索:{kind:"现场",title:"回收索断了",text:"真钥匙留在玻璃外。于灯用镀金店徽磨出了一把钥匙。",requires:["钥匙","店徽"]},
};
export function hotelNotes(view:UiView):FeedLine[] {
  const result:FeedLine[]=[];
  if(view.world_id!=="零点退房")return result;
  const clues=new Map(captionsFor(view).filter(c=>c.kind==="线索").map(c=>[c.key,c]));
  const seen=new Set<string>();
  for(const e of view.events.slice(cycleStart(view.events))){
    if(e.visibility!=="public" || e.payload.content_hidden===true)continue;
    const p=e.payload, beat=p.beat_id, s=p.narration;
    const base={key:e.event_id,round:e.round_id,tone:"HotelEvidence"};
    if(typeof p.field_note==="string" && p.field_note.trim() &&
        (e.event_type==="KeeperBeatPlayed" || clues.has(e.event_id))){
      const note=p.field_note.trim();
      if(!seen.has(note)){
        const speaker=typeof p.scene_id==="string" && p.scene_id.trim() || "现场";
        result.push({...base,speaker,relation:"现场记录",text:note,kind:"线索"});
        seen.add(note);
      }
    }
    if(e.event_type==="KeeperBeatPlayed" && typeof p.npc_name==="string" && p.npc_name.trim() &&
      typeof p.npc_line==="string" && p.npc_line.trim() &&
      (p.chapter || p.story_turn || typeof beat==="string" && !beat.startsWith("旅_"))){
      const speaker=p.npc_name.trim(),text=p.npc_line.trim();
      const id=JSON.stringify([speaker,text,e.round_id]);
      if(!seen.has(id))result.push({...base,key:e.event_id+"-witness",speaker,relation:"证词",text,kind:"台词"});
      seen.add(id);
    }
    if(e.event_type!=="KeeperBeatPlayed" || p.chapter || p.story_turn ||
       typeof beat!=="string" || !beat.startsWith("旅_") || typeof s!=="string" || seen.has(beat))continue;
    const clue=entries[beat];
    if(clue&&clue.requires?.every(k=>s.includes(k))){
      result.push({...base,speaker:clue.title,relation:clue.kind,text:clue.text,kind:"线索"});seen.add(beat);
    }
    if(["旅_围巾","旅_旧字","旅_残字","旅_值夜人","旅_母子","旅_钥匙","旅_卡索","旅_交班"].includes(beat)
      &&typeof p.npc_name==="string"&&typeof p.npc_line==="string"&&p.npc_line.trim()){
      result.push({...base,key:e.event_id+"-witness",speaker:p.npc_name,relation:beat==="旅_值夜人"?"第二声铃 · 证词":"证词",text:p.npc_line,kind:"台词"});
      seen.add(beat);
    }
  }
  return result;
}
