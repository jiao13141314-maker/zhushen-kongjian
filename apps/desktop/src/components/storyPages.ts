import type { UiView } from "../types";
import type { Sight } from "./live/sight";
import { conversation } from "./live/conversation.ts";
import { cycleStart, liveView } from "./live/sequence.ts";

// A reading copy starts at the live caption cursor, never at the end of the save.
// Speaker attribution and replies are deliberately shared with the stage.
export type Leaf = {
  key: string; round: number; kind: "旁白"|"台词"|"行动"|"线索"|"现场记录"|"结果";
  text: string; speaker: string; person?: string; relation?: string; question?:string;
  room:string; title?:string; chapter:number; pin:boolean; sight?:Sight;
};
export type Chapter = {title:string; first:number; last:number; rooms:string[]; leaves:Leaf[]};
export interface Ledger { chapters:Chapter[]; leaves:Leaf[]; highlights:Leaf[] }
const str=(v:unknown)=>typeof v==="string"?v.trim():"";
export function buildLedger(input:UiView):Ledger {
  const view=liveView(input);
  const words=conversation(view);
  const byKey = new Map(words.map(line=>[line.key,line]));
  const name=(id:string|null)=>[...view.characters,...(view.match_view?.players??[])].find(c=>c.id===id)?.name;
  const leaves:Leaf[]=[], chapters:Chapter[]=[];
  const rooms=new Map<string,string>();
  let branch:Chapter|undefined, latestRoom="";
  const finalChecks=new Map<string,boolean>();
  // An arena can open a round with a player speaking. Only use headings
  // the live cursor has actually reached, never the match's final headline.
  const roundTitles=new Map<number,string>();
  const events=view.events.slice(cycleStart(view.events));
  for(const e of events){
    const p=e.payload;
    if(e.visibility!=="public"||p.content_hidden===true)continue;
    if(view.match_view&&e.event_type==="KeeperBeatPlayed"&&!roundTitles.has(e.round_id)){
      const title=str(p.chapter)||str(p.title);
      if(title&&title!==view.world_id&&title!==view.world_name)roundTitles.set(e.round_id,title);
    }
    if(e.event_type!=="CheckResolved")continue;
    if(e.correlation_id&&typeof p.success==="boolean")finalChecks.set(e.correlation_id,p.success);
  }
  for(const e of events){
    const p=e.payload,t=e.event_type;
    if(e.visibility!=="public"||p.content_hidden===true)continue;
    if(t==="CommunicationSent"&&p.kind!=="public")continue;
    const round=e.round_id;
    if(t==="WorldAdvanced" && e.actor_id && (str(p.scene_to)||str(p.scene_id))){
      rooms.set(e.actor_id,str(p.scene_to)||str(p.scene_id));
    }
    const location=str(p.scene_id)||rooms.get(e.actor_id??"")||(view.match_view?view.scene_id:"");
    const here=location&&location===view.scene_id&&view.scene_name?view.scene_name:location||"";
    const owner=name(e.actor_id);
    const isStory=t==="KeeperBeatPlayed";
    if(isStory&&here)latestRoom=here;
    let heading=isStory?str(p.chapter):"";
    if(view.match_view)heading=roundTitles.get(round)||"现场发言";
    // The two halves of a split scene may be crosscut. Do not collapse voices
    // from two places into a single conversation, or invent a location.
    const add=(line:Pick<Leaf,"text"|"speaker"|"kind">&Partial<Leaf>)=>{
      if(!line.text.trim())return;
      if(!branch||(view.match_view?round!==branch.last:heading&&heading!==branch.title)){
        branch={title:heading||"开场",first:round,last:round,rooms:[],leaves:[]};
        chapters.push(branch);
      }
      heading="";
      const leaf:Leaf={key:e.event_id,round,chapter:chapters.length-1,room:here||(isStory?latestRoom:""),pin:false,...line};
      if(leaf.room&&!branch.rooms.includes(leaf.room))branch.rooms.push(leaf.room);
      branch.last=round;
      branch.leaves.push(leaf);
      leaves.push(leaf);
    };
    for(const key of [e.event_id,e.event_id+"-npc"]){
      const line=byKey.get(key);
      if(!line||!line.kind||line.kind==="私聊")continue;
      const origin=line.kind==="线索"?owner:undefined;
      add({key,kind:line.kind as Leaf["kind"],speaker:origin||line.speaker||line.kind,text:line.text,
        question:line.question,relation:line.relation,sight:line.sight,person:line.person??(origin?e.actor_id??undefined:undefined),
        title:line.kind==="旁白"?str(p.title):undefined,pin:line.kind==="线索"||!!p.epilogue});
    }
    if(isStory){
      if((p.arena||p.incident)&&!byKey.has(e.event_id)){
        add({text:str(p.narration),speaker:"赛况",kind:"旁白",pin:true,title:str(p.title)});
      }
      if(str(p.field_note)){
        add({key:e.event_id+"-note",text:str(p.field_note),speaker:"现场记录",kind:"现场记录",pin:true,
          title:str(p.title)});
      }
    }
    if(t==="WorldAdvanced"&&p.story_action===true && e.correlation_id && finalChecks.has(e.correlation_id)){
      const success=finalChecks.get(e.correlation_id);
      add({key:e.event_id+"-result",kind:"结果",speaker:owner||"现场",text:(str(p.action_name)||"行动")+
        (success?"，检定通过。":"，检定未通过。"),pin:!success});
    }
    if(t==="DamageApplied" && typeof p.amount==="number" && p.amount>0 && owner){
      add({text:"受伤，失去 "+p.amount+" 点生命。",speaker:owner,kind:"结果",pin:true});
    }
    if((t==="CharacterDied"||t==="CharacterRevived")&&owner){
      add({text:t==="CharacterDied"?"阵亡。":"获得免死，重新站起来。",speaker:owner,kind:"结果",pin:true});
    }
  }
  // Context is kept alongside the first and last changes; claims retain a speaker.
  const highlights=chapters.flatMap(c=>{
    const picked=c.leaves.filter(l=>l.pin);
    if(picked.length)return picked;
    const last=[...c.leaves].reverse().find(l=>l.kind==="旁白"||l.kind==="台词"||l.kind==="行动");
    return last?[last]:[];
  });
  return {chapters,leaves,highlights};
}

