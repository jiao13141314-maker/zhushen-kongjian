import type { UiView } from "../../types";
import { actionNames } from "../../narrative";
import { bindHunt, publicHunt,rescueLeadIn } from "./huntPlayback.ts";
import { cycleStart, isCliff, pixelStory, parallelWorld, publicSpeech, roomsAtLine, storySteps } from "./sequence.ts";
import { addressOathLines } from "./oathLines.ts";

export type Caption = {
  key: string;
  end: number;
  round: number;
  speaker: string;
  room?: string;
  split?:boolean;
  addressedTo?: string;
  reply?: {speaker:string; text:string; separated:boolean};
  text: string;
  kind: "台词"|"旁白"|"私聊"|"线索"|"行动";
  action?:string;
  cut?:{eventId:string;duration:number};
  hush?:boolean;
  holdMs?:number;
  silentShot?:boolean;
  beforeReply?: boolean;
  transcript?: Caption;
  reading?: string;
  voice?: "旁白"|"线索";
  image?: string;
};

export type VoicePort = {
  speakLine: (line: {key:string; text:string; speaker:"旁白"|"线索"; rate:number}) => Promise<void>;
  cancelVoice: (key?:string) => void;
  pauseVoice: (paused:boolean) => void;
  setPlaybackBusy: (busy:boolean) => void;
  setHush?: (silent:boolean) => void;
};

export type CaptionMotion = {
  text:string;
  key:string;
  elapsed:number;
  duration:number;
  speaker?:string;
};

// A keeper event can contain quoted conversation or an arena scoreboard.
// Mixed lines stay intact on screen and are never sent to the speech service.
function pureNarration(s:string,title="") {
  if (/密约|干预|拆封|票单|唱票|落槌|陈词|质询|复投|表决|倒计时|判定|技能/.test(title)) return false;
  if (/投票|投给|票单|表决|唱票|弃票|封票|放逐|计票|得票|复投|重投|申辩|同票|改票|平票|票数|选票|[一二三四五六七八九十\d]\s*票/.test(s)) return false;
  if (/私聊|发言|喊道|问道|说道|低语道|回答|答道|回复|对话|倒计时|倒数|读秒|都在数|秒后|(?:还剩|剩余).{0,6}秒/.test(s)) return false;
  return !/["'“”‘’「」『』：:∶\n\r]|技能|天赋|检定|意图|护甲|回声灯|原声针|掌灯人|验音师|陈词|质询/.test(s);
}

const clean = (value:unknown) => typeof value==="string" ? value.trim() : "";
function authored(e:UiView["events"][number]){
  return e.payload.source==="script_fallback" || (e.source==="program" && e.event_type==="KeeperBeatPlayed" &&
    !e.payload.npc_line && !e.payload.source && !!publicHunt(e));
}

function recipient(value:unknown){
  const name=clean(value);
  return !name || /[\r\n]/.test(name) || ["大家","所有人","你们","众人"].includes(name) ? undefined : name;
}

// Several scripts use the clue channel for quest flags too. Require a public
// discovery first, then distinguish evidence from "door opened" style receipts.
// This list never supplies content in the absence of the corresponding event.
const evidence = new Set([
  "值班日志","小艇名册","潮下留言","潮纹铜片","邻居的传闻","墙里的抓痕","屋主日记","祭文",
  "红线向下走","识破三响","口红借条","第七位乘客","只听见三响","左手代签",
  "认出双孔钱","两份小满","有第三份定钱","第三位雇主","纳鞋的线","红手印",
  "拖带条款原文","七条灯船","旧工牌","铜牌拓本","白联代班是实情","黄联放行是实情","于灯代填","钥匙卡在门外",
  "留下复写纸","找出请假条作者","记得先写后答","听清补字次序","带头残缺","代答人换了",
  "找到灯架编号","只剩半截号","抄全十七号","旧档案已取","村民凭据","旧照还在","村籍空白",
  "抄到本名","只见替字","有删名镜头","找到删名的地方","面摊原片","缺了签字","只剩群演证",
  "站牌字迹泡烂","拓下旧站号","拿回原始夜班表","听见空车命令","查明钉子来历","蓝销松动","蓝销卡死",
]);

// Only a known written inscription from the released script may be read.
// Unknown quotes, keeper improvisations and dialogue always stay silent.
const inscriptions:Record<string,string[]>={
  旅_围巾:["白联出门，黄联续住","一响核房，二响排班，三响收正联","值夜员 于灯","白联出门"],
  旅_早一分钟:["六点叫早","黄联出门。"],旅_旧字:["黄联放行，白联代班。","孟冬"],旅_残字:["班","孟冬"],
  旅_回店:["白联代班，出店改交黄联。"],旅_上街:["放行。"],旅_钥匙:["总钥匙"],
  旅_签名:["预排当夜，映于柜镜。客签白联，方可换班。"],
  旅_铃舌:["黄联放行，白联代班一夜，烙印为凭"],旅_交回总钥匙:["内外两班，准予歇业"],
};
function checkoutReading(beat:string,body:string) {
  const allowed=inscriptions[beat];
  if(!Array.isArray(allowed))return body;
  return body.replace(/“([^”]+)”/gu,(whole:string,words:string)=>allowed.includes(words)?words:whole)
    .replace(/\s*\n\s*/gu,"").replace(/。{2,}/gu,"。");
}

function dialogue(body:string,name:string) {
  let text=body;
  if (text.startsWith(name+"：")) text=text.slice(name.length+1).trim();
  if (text.startsWith("“") && text.endsWith("”")) text=text.slice(1,-1).trim();
  if (text.startsWith(name+"说「") && text.endsWith("」")) text=text.slice(name.length+2,-1).trim();
  return text;
}

// keeper::npc appends the chosen public line to the narration. Remove only
// that exact line from the narrator's copy. Unchosen replies never reach here.
function separateSpeaker(narration:string,who:string,words:string) {
  if (!words) return narration;
  for (const q of ["“"+words+"”","「"+words+"」",'"'+words+'"',words]) {
    for (const label of [who+"：",who+":",who+"说：",who+"说",""]) {
      const phrase = label+q;
      if (narration.endsWith(phrase)) return narration.slice(0,-phrase.length).trim();
    }
  }
  return narration.replace("“"+words+"”","").replace(words,"").trim();
}

// The case scripts sometimes put a whole recorded utterance on its own
// line. Only separate complete, explicitly delimited paragraphs. If a
// quote runs over the break or the attribution is ambiguous, stay silent.
function hasRecordedLine(prose:string) {
  if(!prose.includes("\n"))return false;
  const paragraphs=prose.split(/\r?\n/u).map(s=>s.trim()).filter(Boolean);
  const quoted=/^“[^“”]+”$/u;
  return paragraphs.length>1 && paragraphs.some(s=>quoted.test(s)) &&
    paragraphs.every(s=>quoted.test(s) || (/[。！？]$/u.test(s) &&
      !/["'“”‘’「」『』：:]/u.test(s.replace(/“[^“”]*”/gu,""))));
}

// The public case manuscript may quote a voice or a short inscription
// inside an otherwise narratable sentence. The screen keeps the original.
// Reject ambiguous/unclosed quotes and never massage an improvised reply.
function caseVoice(text:string,title:string):Pick<Caption,"reading"|"voice"> {
  // A complete attributed shout closes its sentence inside the quotes.
  // Keep the action audible without leaving a colon that mutes the scene.
  const reading=text.replace(/(喊|叫|问|说|答)[：:]“[^“”\r\n]+”。?/gu,"$1。")
    .replace(/“[^“”\n]*”/gu,"")
    .replace(/\s*\r?\n\s*/gu,"").replace(/^[，。！？、\s]+/u,"")
    .replace(/[，、]+([，。！？])/gu,"$1");
  if(!/[\p{L}\p{N}]/u.test(reading) || !pureNarration(reading,title))return {voice:undefined,reading:undefined};
  return {reading:reading===text?undefined:reading,voice:"旁白"};
}

// Time stamps are common in the case file. A bare colon is otherwise
// disallowed, since it may introduce an unmarked speaker's words.
function oathVoice(text:string,title:string,kind:"旁白"|"线索"="旁白"):Pick<Caption,"reading"|"voice"> {
  const prose=text.replace(/\b([01]?\d|2[0-3])[:：]([0-5]\d)\b/gu,"$1点$2分")
    .replace(/[「『"][^「」『』"\r\n]*[」』"]/gu,"");
  const take=caseVoice(prose,title);
  if(!take.voice)return {voice:undefined,reading:undefined};
  const reading=take.reading??prose;
  return {voice:kind,reading:reading===text?undefined:reading};
}

// Some checkout scenes put the final spoken sentence in the prose itself.
// Use the public attribution as well as the beat, since a live keeper can
// rewrite the scene. A sign on the wall is not a line spoken by a character.
function checkoutReply(beat:string,body:string) {
  const who = beat==="旅_交班" && body.includes("你自己的声音") ? "听筒里的你" :
    beat==="旅_终长途电话" && body.includes("于灯接起来") ? "于灯" :
    beat==="旅_终一夜" && body.includes("从嘴里溜出来") ? "代班的你" : "";
  const words = who && body.match(/“([^“”]+)”[。！？]?$/u)?.[1];
  return words ? {who,words} : undefined;
}

function checkoutClue(clue:string,who:string) {
  switch (clue) {
    case "铜牌拓本": return who+"拓下了告示底下的旧铜牌。";
    case "旧工牌": return who+"从铁皮鸭嘴里取下了一块旧工牌。";
    case "白联代班是实情": return who+"确认了白联的用途。签白联的人要留下代班。";
    case "黄联放行是实情": return who+"确认了黄联的用途。交黄联就能离开旅店。";
    case "于灯代填": return who+"认出了值夜表上的笔迹。签名是于灯代填的。";
    case "钥匙卡在门外": return who+"发现铜钥匙卡在了玻璃门外。";
  }
}

// The stage has its own whitelist. Dice formulae, intentions, individual
// movement receipts, private bodies and the arena ledger stay out of the queue.
export function captionsFor(view:UiView): Caption[] {
  const people = [...view.characters, ...(view.match_view?.players ?? [])];
  const actor = (id:string|null) => people.find(p=>p.id===id || p.name===id)?.name;
  const result: Caption[] = [];
  const discovered = new Set<string>();
  // Follow only public location receipts up to this line. A later reunion
  // must never put an addressee on an earlier, separate conversation.
  const places=new Map<string,string>();
  const absent=new Set<string>();
  const parallel=parallelWorld(view);
  const pixel=pixelStory(view);
  const cliff=isCliff(view);
  if(parallel){
    for(const room of roomsAtLine(view,cycleStart(view.events)))
      for(const c of room.people){
        places.set(c.id,room.id);
        if(!c.alive)absent.add(c.id);
      }
  }
  const spoken=new Map<string,{line:Caption; index:number}>();
  function replyTo(e:UiView["events"][number],room:string|undefined,npc?:string):Caption["reply"] {
    // Only a visible, already spoken line can be quoted. Neither a public
    // addressee nor a matching name can make a private parent readable.
    const parent=spoken.get(e.parent_event_id??"");
    if(!parent)return;
    const q=parent.line, prev=view.events[q.end-1];
    const same=q.round===e.round_id;
    if(q.room && room && q.room!==room && (same || parallelWorld(view)))return;
    if(npc){
      if(!same || e.payload.story_turn!=="answer" && e.payload.source!=="npc_dialogue")return;
      const target=recipient(prev.payload.npc_to);
      if(target && target!==npc)return;
      const to=recipient(e.payload.npc_to);
      if(to && to!==q.speaker)return;
    }else if(!(q.round+1===e.round_id || (same && prev.payload.dialogue_opening===true)) ||
        !q.addressedTo || prev.actor_id!==e.payload.addressed_to || prev.payload.addressed_to!==e.actor_id ||
        !/[？?]/.test(q.text))return;
    return {speaker:q.speaker,text:q.text,separated:parent.index<result.length-1};
  }
  const steps=storySteps(view.events);
  const hotel = view.world_id==="零点退房";
  for (let i=cycleStart(view.events);i<view.events.length;i++) {
    const e=view.events[i];
    if (e.visibility!=="public") continue;
    const p=e.payload;
    if (p.content_hidden===true && !(e.event_type==="CommunicationSent" && p.kind==="private")) continue;
    if(parallel && p.hunt){
      const hunt=publicHunt(e);
      if(hunt)for(const c of view.characters)if(places.has(c.id) && hunt.cast.includes(c.name))
        places.set(c.id,clean(p.scene_id));
    }
    if(parallel && e.actor_id){
      if(e.event_type==="CharacterDied")absent.add(e.actor_id);
      if(e.event_type==="CharacterRevived" || (e.event_type==="InterventionUsed" && typeof p.hp_after==="number"))
        absent.delete(e.actor_id);
    }
    if(e.event_type==="WorldAdvanced" && e.actor_id && (!parallel || places.has(e.actor_id))){
      const place=clean(p.scene_to)||clean(p.scene_id);
      if(place)places.set(e.actor_id,place);
    }
    if(e.actor_id && publicSpeech(e) && clean(p.scene_id))places.set(e.actor_id,clean(p.scene_id));
    const room=clean(p.scene_id)||places.get(e.actor_id??"");
    const base:Pick<Caption,"key"|"end"|"round"|"room"|"split">={key:e.event_id,end:i+1,round:e.round_id,room};
    if(parallel && room && [...places].some(([id,at])=>at!==room && !absent.has(id)))base.split=true;
    const step=steps.get(e.event_id);
    const before=result.length;
    if(step){
      const names=step.actors.map(id=>actor(id)??"队员");
      const rawId=clean(p.action_id);
      const action=clean(p.action_name) || (rawId?actionNames(view).get(rawId):undefined) || rawId;
      const detail=clean(p.action_description);
      const speaker=names.join("、");
      const text=clean(p.performance) || (!detail || p.walking===true ? action : detail.includes(action) ? detail :
        action+(/[。！？…]$/.test(action)?"":"。")+detail);
      result.push({...base,end:step.end,kind:"行动",speaker,action,text});
    } else if (e.event_type==="CommunicationSent") {
      const speaker=actor(e.actor_id) ?? "队员";
      if (p.kind==="private") {
        if(!pixel)result.push({...base,kind:"私聊",speaker,text:"与"+(actor(e.target_id)??"另一名队员")+"私聊，内容不公开。"});
      } else if (publicSpeech(e)) {
        const text=dialogue(publicSpeech(e),speaker);
        const peer=clean(p.addressed_to),other=places.get(peer);
        const split=view.world_id==="闹鬼屋" && (room==="朝南客厅" || room==="北楼梯");
        const to=recipient(p.npc_to) || (room && (other || split) && other!==room ? undefined : actor(peer));
        if (text){
          const addressedTo=to!==speaker ? to : undefined;
          const line:Caption={...base,kind:"台词",speaker,text,addressedTo,
            reply:addressedTo && !p.npc_to ? replyTo(e,room) : undefined};
          spoken.set(e.event_id,{line,index:result.length});
          result.push(line);
        }
      }
    } else if (e.event_type==="KeeperBeatPlayed" && !p.arena && !p.incident) {
      const body=clean(p.narration);
      const reply=hotel && !clean(p.npc_line) ? checkoutReply(clean(p.beat_id),body) : undefined;
      const speaker=reply?.who || clean(p.npc_name) || "剧中人";
      const raw=reply?.words || clean(p.npc_line);
      const prose=separateSpeaker(body,speaker,raw);
      const text=parallel && authored(e) && hasRecordedLine(prose)
        ? prose : prose.replace(/([。！？])\s*\n+\s*/gu,"$1");
      const title=clean(p.title);
      const hearing=view.match_view?.mode==="deduction" || clean(p.beat_id).startsWith("雾钟_");
      const narrative=!hearing || /^(入席|空椅回声|蜡印|蜡印底稿)$|· (天明|终局)$/.test(title);
      const reading=hotel&&p.source==="script_fallback"?checkoutReading(clean(p.beat_id),text):text;
      const voiced=pixel && narrative && publicHunt(e)?oathVoice(text,title):
        parallel && narrative && authored(e) && clean(p.beat_id)
        ? caseVoice(text,title)
        : {reading:reading===text?undefined:reading,voice:narrative && pureNarration(reading,title) ? "旁白" as const : undefined};
      if (text) result.push({...base,kind:"旁白",speaker:"旁白",text,image:clean(p.image_key)||undefined,...voiced,beforeReply:!!raw});
      if (raw){
        const reply=replyTo(e,room,speaker);
        const to=recipient(p.npc_to);
        const listener=to && view.characters.find(c=>c.name===to);
        const at=listener && places.get(listener.id);
        // The public recipient can also be supplied directly on an NPC turn.
        // A broken parent link must never produce a guessed question.
        const addressedTo=reply?.speaker??(!e.parent_event_id && to && to!==speaker && (!at || !room || at===room) ? to : undefined);
        result.push({...base,key:e.event_id+"-npc",speaker,kind:"台词",text:dialogue(raw,speaker),addressedTo,reply});
      }
    } else if (e.event_type==="WorldFactChanged" && p.scope==="discovered") {
      const clue=clean(p.clue_id);
      const note=clean(p.field_note);
      if(note){
        const origin=JSON.stringify([e.round_id,parallel?room:"",clue || clean(p.scene_id),clue?"":note]);
        if(discovered.has(origin))continue;
        discovered.add(origin);
        const last=result[result.length-1];
        if(pixel && last?.room===room && last?.round===e.round_id && last.kind==="旁白" && last.text===note)continue;
        result.push({...base,kind:"线索",speaker:"线索",text:note,voice:"线索",...(pixel?oathVoice(note,"","线索"):{})});
        continue;
      }
      if(p.story_clue===true)continue;
      if (!evidence.has(clue) || discovered.has(clue)) continue;
      discovered.add(clue);
      const who=actor(e.actor_id)??"小队";
      const detail=hotel && checkoutClue(clue,who);
      // When the stamp is read immediately after the badge is picked up,
      // the two discoveries give the player a single piece of evidence.
      const previous=result[result.length-1];
      if (hotel && clue==="白联代班是实情" && previous?.kind==="线索" && previous.round===e.round_id) {
        const other=view.events[previous.end-1];
        if (other.actor_id===e.actor_id && other.payload.clue_id==="旧工牌") result.pop();
      }
      const text=detail || who+"发现了新线索，"+clue+"。";
      result.push({...base,kind:"线索",speaker:"线索",text,voice:pureNarration(text) ? "线索" : undefined});
    }
    // The silent window and death shots may intentionally have no prose.
    // They still own a real slot in the same queue as dialogue and motion.
    if(cliff && p.hunt){
      const h=publicHunt(e,"hunt");
      if(!h)continue;
      const hold=typeof h.hold==="number" && Number.isFinite(h.hold) && h.hold>0?h.hold*1000:0;
      if(before===result.length && e.event_type==="KeeperBeatPlayed" && (h.hush===true || hold)){
        result.push({...base,kind:"旁白",speaker:"",text:"",silentShot:true});
      }
      const first=result[before];
      if(first && hold)first.holdMs=hold;
      if(h.hush===true)for(let j=before;j<result.length;j++){
        result[j].hush=true;
        delete result[j].reading;
        delete result[j].voice;
      }
    }
  }
  if(pixel)addressOathLines(result,view);
  return result;
}

export function chapterAt(view:UiView,end:number|null):string {
  for(let i=Math.min(end??view.events.length,view.events.length)-1;i>=0;i--){
    const e=view.events[i];
    if(e.visibility!=="public" || e.payload.content_hidden===true)continue;
    if(e.event_type==="CycleStarted" || e.event_type==="WorldStarted")break;
    if(e.event_type==="KeeperBeatPlayed" && clean(e.payload.chapter))return clean(e.payload.chapter);
  }
  return "";
}

// Split a long paragraph only between full sentences. The stage has one
// spoken line at a time, while the transcript keeps a single, growing event.
// Do not split within a quoted inscription or infer permission for a fragment.
function sentences(body:string) {
  let quoted=0, start=0;
  const parts:string[]=[];
  for(let i=0;i<body.length;i++){
    const ch=body[i];
    if ("“‘「『".includes(ch)) quoted++;
    if ("”’」』".includes(ch)) quoted=Math.max(0,quoted-1);
    if (quoted || !/[。！？]/u.test(ch) && !("”’」』".includes(ch)&&/[。！？]/u.test(body[i-1]))) continue;
    const part=body.slice(start,i+1);
    if(parts.length && parts[parts.length-1].length+part.length<=42) parts[parts.length-1]+=part;
    else parts.push(part);
    start=i+1;
  }
  if(start<body.length)parts.push(body.slice(start));
  if(parts.length>1 && parts[parts.length-1].length<=9) {
    const tail=parts.pop()!;
    parts[parts.length-1]+=tail;
  }
  return parts;
}

export function screenCaptions(view:UiView):Caption[] {
  const all:Caption[]=[];
  for(const cue of captionsFor(view)) {
    if(cue.kind!=="旁白" || cue.hush || cue.holdMs) {all.push(cue);continue;}
    const event=view.events[cue.end-1], beat=clean(event.payload.beat_id);
    // The replacement clerk's greeting is embedded *between* two paragraphs
    // in the released hotel script. Never send the greeting to the narrator.
    const greeting = view.world_id==="零点退房" && beat==="旅_终一夜" &&
      event.payload.source==="script_fallback" && !event.payload.npc_line &&
      cue.text.match(/^(.*你的嘴比闹钟还准。)“(早。您睡得不太好吧？)”\s*(.+)$/u);
    if(greeting){
      const [,before,quote,after]=greeting;
      const part=(text:string,key:string,waiting:boolean):Caption=>({...cue,key,text,beforeReply:waiting,
        reading:undefined,voice:pureNarration(text,clean(event.payload.title))?"旁白":undefined});
      all.push(part(before,cue.key,true),
        {...cue,kind:"台词",speaker:"代班的你",key:cue.key+"-npc",text:quote,voice:undefined,reading:undefined,
          beforeReply:true,transcript:{...cue,text:before+"代班的你：“"+quote+"”",beforeReply:true}},
        part(after,cue.key+"-after",false));
      continue;
    }
    const scripted=parallelWorld(view) && authored(event) && !view.match_view;
    const title=clean(event.payload.title);
    const pixel=pixelStory(view) && !!publicHunt(event);
    if(scripted && !pixel && hasRecordedLine(cue.text)){
      const paragraphs=cue.text.split(/\r?\n/u).map(s=>s.trim()).filter(Boolean);
      const pieces=paragraphs.flatMap(body=>{
        return (body.length<=49?[body]:sentences(body)).map(text=>({text,...caseVoice(text,title)}));
      });
      let end=0;
      for(const [i,part] of pieces.entries()){
        end=cue.text.indexOf(part.text,end)+part.text.length;
        const beforeReply=i<pieces.length-1 || !!cue.beforeReply;
        all.push({...cue,...part,key:i?cue.key+"-part"+(i+1):cue.key,beforeReply,
          transcript:beforeReply?{...cue,text:cue.text.slice(0,end),beforeReply:true}:undefined});
      }
      continue;
    }
    if (cue.text.length<=49) {all.push(cue);continue;}
    const parts=sentences(cue.text);
    if(parts.length<2) {all.push(cue);continue;}
    let shown="";
    for(let i=0;i<parts.length;i++){
      const text=parts[i];
      shown+=text;
      const beforeReply=i<parts.length-1 || !!cue.beforeReply;
      const voice=pixel?oathVoice(text,title):scripted && beat && cue.voice ? caseVoice(text,title)
        : {reading:cue.reading ? checkoutReading(beat,text) : undefined};
      all.push({...cue,text,beforeReply,key:i?cue.key+"-part"+(i+1):cue.key,...voice,
        transcript:beforeReply?{...cue,text:shown,beforeReply:true}:undefined});
    }
  }
  if(parallelWorld(view) && !view.match_view)bindHunt(all,view.events);
  return all;
}

// This is a minimum dwell time, never an estimate of when speech has finished.
export function readingTime(text:string) {
  const count = Array.from(text.replace(/\s/g, "")).length;
  const stops = text.match(/[，、。？！…；]/g)?.length ?? 0;
  return Math.max(2300, 750 + count * 155 + stops * 90);
}

export function sameEvent(a:UiView["events"][number], b?:UiView["events"][number]) {
  if (!b || a.event_id !== b.event_id || a.visibility !== b.visibility) return false;
  return a.visibility !== "public" || (a.round_id === b.round_id && a.actor_id === b.actor_id &&
    a.event_type === b.event_type && JSON.stringify(a.payload) === JSON.stringify(b.payload));
}

let nextKey = 0;

// The camera grants access to events up to "limit". Within that range the
// subtitle cursor and voice share one clock. Replacing a poll never restarts it.
export class CaptionPlayer {
  private queue: Caption[] = [];
  private view?: UiView;
  private lines: Caption[] = [];
  private current?: { line:Caption; token:string; elapsed:number; real:number; done:boolean; tail:number };
  private previous?:number;
  private busy = false;
  private paused = false;
  private shown?: Caption;
  private end?: number | null;
  private replayEnd = 0;
  private spoken = true;
  private motion = false;

  private port:VoicePort;
  private show:(line:Caption|undefined, end:number|null)=>void;

  constructor(port:VoicePort, show:(line:Caption|undefined, end:number|null)=>void) {
    this.port = port;
    this.show = show;
  }

  get pending() { return !!this.current || this.queue.length>0; }
  get active() { return this.current?.line; }
  get playId() { return this.current?.token; }
  get elapsed() {
    const c=this.current;
    if(!c)return 0;
    const hold=c.line.holdMs;
    if(!hold || !c.line.cut)return c.elapsed;
    return Math.min(c.elapsed,c.line.cut.duration*c.real/hold);
  }
  get presented() { return this.current?.line ?? this.shown; }
  get queuedMs(){
    const c=this.current;
    return this.queue.reduce((sum,l)=>sum+Math.max(this.duration(l),l.holdMs??0),
      c?Math.max(0,this.duration(c.line)-c.elapsed,(c.line.holdMs??0)-c.real):0);
  }
  get cursor() { return this.presented?.end ?? this.end ?? this.view?.events.length ?? 0; }
  private duration(line:Caption) {
    if(line.silentShot)return line.holdMs??line.cut?.duration??1900;
    const reminder=line.reply?.separated ? Math.min(3500,600+Array.from(line.reply.text).length*76) : 0;
    const pause=this.view && pixelStory(this.view) && line.kind==="台词"?800:0;
    return Math.max(line.cut?.duration??0,readingTime(line.text)+reminder+pause);
  }
  get readingProgress() {
    const c=this.current;
    return c ? Math.min(1,c.elapsed/this.duration(c.line)) : this.shown ? 1 : 0;
  }
  // One public cue, in the same time units as the subtitle playhead. Do
  // not pass the cumulative transcript or the second half of a Keeper beat.
  get stageMotion():CaptionMotion|undefined {
    const line=this.presented;
    if(!line || (line.kind!=="旁白" && line.kind!=="线索" && line.kind!=="台词"))return;
    const duration=this.duration(line);
    const motion:CaptionMotion={text:line.text,key:line.key,duration,elapsed:this.current?.elapsed??duration};
    if(line.kind==="台词")motion.speaker=line.speaker;
    return motion;
  }
  seekDialogue(progress:number) {
    const c=this.current;
    if(c?.line.kind!=="台词" || !Number.isFinite(progress))return;
    c.elapsed=Math.max(0,Math.min(.999,progress))*this.duration(c.line);
    this.previous=undefined;
  }
  get replaying() {
    const next=this.active??this.queue[0];
    return !!next && next.end<=this.replayEnd;
  }
  get last() { return this.shown || this.lines[this.lines.length-1]; }
  get latestRound() { return this.lines[this.lines.length-1]?.round; }

  private report() {
    const busy = this.motion || this.pending;
    if (busy !== this.busy) this.port.setPlaybackBusy(this.busy = busy);
  }

  private publish(limit: number|null) {
    const lingering = this.motion && this.shown && this.shown.end === limit;
    const cue = this.current?.line ?? (lingering ? this.shown : undefined);
    // Before the next line is ready, block future spoilers even if a poll
    // delivered a full round (or several lines for a single animation).
    const next = cue?.end ?? (this.queue[0] && this.queue[0].end - 1);
    const end = cue ? cue.end - (cue.beforeReply ? 1 : 0) : next === undefined ? limit : Math.min(next,limit ?? Infinity);
    if (cue === this.shown && this.end === end) return;
    this.shown = cue;
    this.end = end;
    this.show(cue, end);
  }

  private stop() {
    const current = this.current;
    this.current = undefined;
    this.queue = [];
    this.replayEnd = 0;
    this.shown = undefined;
    this.previous = undefined;
    this.port.setHush?.(false);
    if (current) this.port.cancelVoice(current.token);
  }

  accept(view:UiView, lines:Caption[], motion:boolean) {
    const old = this.view;
    const n = old?.events.length ?? 0;
    const start = cycleStart(view.events);
    const reset = !old || old.world_id !== view.world_id || view.save_seq < old.save_seq ||
      view.round < old.round || view.events.length < n || start > n ||
      (n>0 && !sameEvent(old.events[n-1],view.events[n-1]));
    this.view = view;
    this.lines = lines;
    this.motion = motion && !view.prompt;
    if (reset || view.prompt) this.stop();
    if (!view.prompt) {
      const rescue=reset && parallelWorld(view)?rescueLeadIn(view):undefined;
      const initial = !!rescue || (!old && view.round <= 1 && !view.growth.world_ended);
      if (!reset || initial) {
        const practice = !!old && view.events[0]?.correlation_id === "practice" && view.round !== old.round;
        const jumped = !!old && !this.replaying && view.round > old.round+1 && !parallelWorld(view);
        if (practice || jumped) this.stop();
        const fresh = lines.filter(line => {
          if(line.end <= (reset ? rescue?.first??Math.max(0,start-1) : n))return false;
          if(reset || line.kind!=="行动" || !parallelWorld(view))return true;
          // Another member's movement receipt may extend a group subtitle
          // already queued or on screen. Keep its elapsed reading time.
          if(this.current?.line.key===line.key){
            this.current.line=line;
            return false;
          }
          const index=this.queue.findIndex(c=>c.key===line.key);
          if(index<0)return true;
          this.queue[index]=line;
          return false;
        });
        const latest = fresh[fresh.length-1]?.round;
        this.queue.push(...(jumped ? fresh.filter(l=>l.round===latest) : fresh));
      }
    }
    this.report();
    this.publish(reset || view.prompt || !this.pending && !motion ? null : this.end ?? null);
  }

  rewind(round?:number) {
    if (this.view?.prompt) return;
    this.stop();
    const keepNewer=this.view && parallelWorld(this.view);
    this.queue = this.lines.filter(line => round == null || line.round === round || (keepNewer && line.round>round));
    const next=round===undefined?undefined:this.queue.find(line=>line.round>round);
    this.replayEnd = next ? next.end-1 : this.view?.events.length??0;
    this.motion = true;
    this.publish(null);
    this.report();
  }

  skip() {
    this.stop();
    this.motion = false;
    this.publish(null);
    this.report();
  }

  setPaused(value:boolean) {
    if (this.paused === value) return;
    this.paused = value;
    this.previous = undefined;
    this.port.pauseVoice(value);
  }

  setAudible(value:boolean) {
    if (this.spoken === value) return;
    this.spoken = value;
    const current = this.current;
    if (current && !value && !current.done) {
      this.port.cancelVoice(current.token);
      current.done = true;
    }
    if (current?.line.voice && value) this.restart();
  }

  restart() {
    if (this.current) {
      const {line,token} = this.current;
      this.current = undefined;
      this.port.cancelVoice(token);
      this.queue.unshift(line);
    } else if (this.last && !this.queue.length && !this.view?.prompt) {
      this.queue.push(this.last);
      this.replayEnd = this.last.end;
    }
    this.previous = undefined;
    this.report();
  }

  private begin(line:Caption,rate:number) {
    const token = "caption-" + (++nextKey) + "-" + line.key;
    this.port.setHush?.(!!line.hush);
    const now = this.current = {line,token,elapsed:0,real:0,done:!!line.hush || !this.spoken || !line.voice,tail:0};
    if (line.hush || !this.spoken || !line.voice) return;
    // Completion belongs to this exact play, even if the player rereads the
    // same event, changes modes or loads a save while synthesis is in flight.
    const finish = () => { if (this.current === now) now.done = true; };
    try {
      this.port.speakLine({key:token, speaker:line.voice, text:line.reading??line.text, rate}).then(finish,finish);
    } catch { finish(); }
  }

  tick(now:number, rate:number, limit:number|null, motion:boolean) {
    this.motion = motion && !this.view?.prompt;
    const real=this.previous==null?0:Math.max(0,now-this.previous);
    const delta=Math.min(150,real);
    this.previous = this.paused?undefined:now;
    if (!this.paused) {
      const current = this.current;
      if (current) {
        current.real+=real;
        // A wordless hold runs on the audience's clock, even at double speed.
        current.elapsed += current.line.silentShot?real:delta*rate;
        if (current.done) current.tail += current.line.silentShot?real:delta;
        if (current.done && current.tail >= 240 && current.elapsed >= this.duration(current.line) &&
            current.real >= (current.line.holdMs??0)) {
          this.current = undefined;
        }
      }
      if (!this.current && this.queue.length && (limit == null || this.queue[0].end <= limit)) {
        // Give the stage a frame to reinstate a game pause at the live edge.
        if(this.replayEnd && this.queue[0].end>this.replayEnd)this.replayEnd=0;
        else this.begin(this.queue.shift()!,rate);
      }
      if (!this.current && current?.line.hush)this.port.setHush?.(false);
      if (!this.pending) this.replayEnd = 0;
    }
    this.publish(limit);
    this.report();
    return !!this.current || (!!this.queue.length && (limit == null || this.queue[0].end <= limit));
  }

  dispose() {
    this.stop();
    this.port.cancelVoice();
    this.motion = false;
    this.setPaused(false);
    this.report();
    this.view = undefined;
    this.lines = [];
    this.shown = undefined;
    this.end = undefined;
  }
}
