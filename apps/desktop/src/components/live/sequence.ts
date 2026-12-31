import type { EventEntry, UiView } from "../../types";
import { publicHunt, type HuntFrame } from "./huntPlayback.ts";
export type { HuntFrame } from "./huntPlayback.ts";

// A shot is a read-only picture of one public event (or a party crossing one door).
// Movement inside a room is choreography. Only scene_to changes a character's room.
export type Pose = "arrive" | "walk" | "talk" | "search" | "read" | "use" | "wait"
  | "hit" | "hurt" | "heal" | "down" | "loot" | "stop" | "watch" | "look" | "turn";
export type Person = { id: string; name: string; alive: boolean; order: number; downed?:boolean };
export type Room = {
  id: string;
  world?:string;
  hunt?:HuntFrame;
  people: Person[];
  enemies: { id: string; name: string; hp: number }[];
};
export type Shot = {
  key: string;
  endKey?: string;
  moveStartKey?: string;
  travel?: "split"|"gather";
  actionEndKey?: string;
  speech?: boolean;
  listener?: string;
  round: number;
  room: Room;
  from?: Room;
  actors: string[];
  pose: Pose;
  label: string;
  result?: string;
  success?: boolean;
  enemy?: string;
  defeated?: boolean;
  duration: number;
};

const names: Record<string, string> = { 滩头: "黑潮滩", 街道: "贝德福德街" };

export const isOath=(world:string)=>world==="誓约之血";

export const isCliffWorld=(world:string)=>world==="长夜有崖";
// The older 2.0 hospital uses the same title and opening room. Never
// select the hospital camera solely from the name on an old save.
const edition11=import.meta.env?.VITE_MGS_EDITION==="11" ||
  typeof document!=="undefined" && document.querySelector('meta[name="mgs-edition"]')?.getAttribute("content")==="11";
export function isCliff(view:UiView) {
  return isCliffWorld(view.world_id) && (edition11 || view.events.some(e=>e.payload.hunt && publicHunt(e)));
}
export const pixelStory=(view:UiView)=>isOath(view.world_id) || isCliff(view);

export function parallelWorld(source:string|UiView) {
  const world=typeof source==="string"?source:source.world_id;
  if(isCliffWorld(world))return typeof source==="string" || isCliff(source);
  return isOath(world) || world==="偷天换日" || world==="请再上来一位" || world==="末班渡船";
}

export function roomTitle(view: UiView, id: string) {
  return (id === view.scene_id && view.scene_name) || names[id] || id;
}

function poseFor(action: string): Pose {
  if (action === "wait") return "wait";
  if (/停镜单|拓片|底稿|错题|写下住址|底片|交接字/.test(action))return "read";
  if (/镜轴|润轴|听筒扣|转向玻璃站|挑开被角|吊秤|邮车|油浇在|纸鸭|热胆|镜子一起兜/.test(action))return "use";
  if (/打穿|第一拳|打个空拳|打红靶/.test(action))return "hit";
  if (/扳手|气嘴|压下|开阀|匀过去|补进|绞|压杆|压一锣|拔掉/.test(action))return "use";
  if (/看电报|纸上写问题/.test(action))return "read";
  if (/话机|呼叫键|蛋糕带|声的带头|外机|门闩|过矮窗/.test(action))return "use";
  if (/短笛|电缆|红玻璃|三角|发信机|收下最后一根缆|话筒交还/.test(action))return "use";
  if (/票对|看清领物|清单|合照|底单|衣领里的票|纸角/.test(action)) return "read";
  if (/剪|垫起|扣子|扣好|拆开|撑住|线头|割开|透字布|拿袖筒|摇柄|倒摇|缠轴|手势|传$/.test(action)) return "use";
  if (/剪断|剪子|剪刀|缝|绕线|麻线|接听|接上公频|拼摇柄|稳梁|补录|绑在|话筒贴地|喂一粒|撤开|试一口/.test(action)) return "use";
  if (/原单|焦纸|两联摊平|凭条|车票|存根/.test(action))return "read";
  if (/^(签名代班|在工单签字)$/.test(action)) return "read";
  if (/^(兜住回筒|接过工牌)$/.test(action)) return "loot";
  if (/^(给鸭子试黄联|只交黄联|主动歇业|交镀金店徽|抽掉挡杆|挤住门缝|塞住验票口|挂断长途|贴出黄联)$/.test(action)) return "use";
  if (/strike|攻击|挥击|开枪|战斗|出拳|猛击|迎击|还击|击打|抢攻|肘击|反打|拆掉前足|反拧|折断|敲碎|砸开/.test(action)) return "hit";
  if (/读|查阅|翻阅|笔记|辨认|抄下|翻过请假条|翻开末页|念完名单|接班签字|核对|按册|记下|名单|人数交给|票据/.test(action)) return "read";
  if (/问|交谈|说服|询|谈判/.test(action)) return "talk";
  if (/取|拾|收集|拿|接一包|退还|解下旧工牌|捞出|捞回|接担架|保留请假条/.test(action)) return "loot";
  if (/^(走|去|赶往|登上|前往|进入|回到|返回|离开|折回|穿过|下到|move_)/.test(action)) return "wait";
  if (/开|合|关|推|拉|点亮|移动|修|擦|封|扳|转动|扑|提|踩|抢接|借|掀|锁|送|递|抓住|接住|糊手|留饭|伸出|吊|转播|录下|按下|顶锅|接好|拓回|放映|卸下|倒回|按住|手轮|抬|分车|剪票|托住|云台|拍男主|试白联|卡住|方糖|照章/.test(action)) return "use";
  return "search";
}

function patrolPose(title:string):Pose {
  // Play only the authorised, physical attempt. The consequences, including
  // any injury, arrive in their own public events.
  if(!/不|别|勿|禁止|提醒|劝|询问/.test(title)){
    if(/回头|转身/.test(title))return "turn";
    if(/仰头|抬头|抬眼|往上看|向上看|^认人$/.test(title))return "look";
  }
  if(/翻看|值班表|考勤|交接簿|交班簿|签收单|通话记录|巡更记录|在街对面交班/.test(title))return "read";
  if(/刷卡|工牌|岗亭|门禁|对讲机|手机|回拨|打给|钥匙|调监控|回放|电梯|闸机|值班证|门卡|保安证|工作证|按键|倒带|快进|倒放|暂停|打电话|接电话/.test(title))return "use";
  return poseFor(title);
}

const verbs: Record<string, string> = { wait: "原地待命", observe: "观察四周", strike: "近战攻击" };
const stringOf = (value: unknown) => typeof value === "string" ? value : "";
export const publicSpeech = (e:EventEntry) => e.event_type === "CommunicationSent" &&
  e.visibility === "public" && e.payload.kind === "public" && e.payload.content_hidden !== true
    ? stringOf(e.payload.body).trim() : "";

// Redact before giving a snapshot to any viewer, including raw details,
// tactical replay and the text-only account. Keep the event order intact.
export function liveView(view:UiView):UiView {
  const events=view.events.flatMap(e=>{
    if(e.visibility!=="public") return [];
    if(e.event_type==="ActionIntent")return [];
    const message=e.event_type==="CommunicationSent";
    if(e.payload.content_hidden===true || message && !publicSpeech(e)) {
      return [{...e,payload:message?{kind:e.payload.kind==="private"?"private":"hidden",content_hidden:true}:{content_hidden:true}}];
    }
    if(e.event_type==="ActionSubmitted")return [{...e,payload:{action_id:e.payload.action_id}}];
    return [e];
  });
  const masked=new Set(view.events.filter(e=>e.round_id===view.round &&
    e.event_type==="CommunicationSent" && !publicSpeech(e)).map(e=>e.actor_id));
  if(!masked.size || !view.match_view)return {...view,events};
  const players=view.match_view.players.map(p=>masked.has(p.id)||masked.has(p.name)?{...p,speech:undefined}:p);
  return {...view,events,match_view:{...view.match_view,players}};
}
const hasMoved = (e: EventEntry) => e.event_type === "WorldAdvanced" && !!stringOf(e.payload.scene_to);
// Acknowledgements between two movement receipts are not events on camera.
function bookkeeping(e:EventEntry){
  return /^AIRequest|^(ActionOrdered|ActionSubmitted|RoundStarted|ActionIntent)$/.test(e.event_type) ||
    (e.event_type==="WorldAdvanced" && e.payload.broadcast!==undefined && !hasMoved(e) && !storyAction(e));
}
export const storyAction=(e:EventEntry)=>e.visibility==="public" && e.event_type==="WorldAdvanced" &&
  e.payload.content_hidden!==true && e.payload.story_action===true && !!e.actor_id &&
  !!stringOf(e.payload.action_name).trim();

type Step={first:EventEntry; end:number; actors:string[]; moves:string[]};
// The engine interleaves each approved attempt with its own scene_to receipt.
// Merge a contiguous company using the same exit, never across a line or clue.
export function storySteps(events:EventEntry[]){
  const steps=new Map<string,Step>();
  let walk:Step|undefined;
  for(let i=cycleStart(events);i<events.length;i++){
    const e=events[i],p=e.payload;
    if(e.visibility!=="public" || p.content_hidden===true)continue;
    if(walk && bookkeeping(e))continue;
    if(walk && hasMoved(e) && e.round_id===walk.first.round_id && e.actor_id===walk.actors[walk.actors.length-1]){
      walk.moves.push(e.event_id);
      continue;
    }
    if(!storyAction(e)){walk=undefined;continue;}
    if(walk && p.walking===true && e.round_id===walk.first.round_id &&
       p.action_id===walk.first.payload.action_id && p.scene_id===walk.first.payload.scene_id &&
       p.action_name===walk.first.payload.action_name && p.move_group_id===walk.first.payload.move_group_id){
      if(!walk.actors.includes(e.actor_id!))walk.actors.push(e.actor_id!);
      walk.end=i+1;
      continue;
    }
    const step:Step={first:e,end:i+1,actors:[e.actor_id!],moves:[]};
    steps.set(e.event_id,step);
    walk=p.walking===true?step:undefined;
  }
  return steps;
}
const restored = (e: EventEntry) => e.event_type === "CharacterRevived"
  || (e.event_type === "InterventionUsed" && typeof e.payload.hp_after === "number");

export function cycleStart(events: EventEntry[]) {
  for (let i = events.length - 1; i >= 0; i--) {
    const e = events[i];
    if (e.visibility === "public" && (e.event_type === "CycleStarted" || e.event_type === "WorldStarted")) return i + 1;
  }
  return 0;
}

function cast(view: UiView) {
  return view.characters.flatMap((c, order) => c.in_lineup === false ? [] : [{
    id: c.id, name: c.name, alive: c.alive, order, scene: c.scene_id || view.scene_id,downed:false,
  }]);
}

function roomAt(id: string, people: ReturnType<typeof cast>, enemies: NonNullable<UiView["enemies"]>,world:string,hunt?:HuntFrame): Room {
  return {
    id,world,...(hunt?{hunt}:{}),
    people: people.filter(c => c.scene === id).map(({ id, name, alive, order,downed }) =>
      ({ id, name, alive, order,...(downed?{downed:true}:{}) })),
    enemies: enemies.filter(e => e.scene_id === id && e.hp > 0).map(e => ({ id: e.enemy_id, name: e.name, hp: e.hp })),
  };
}

export function currentRoom(view: UiView, id?: string) {
  const people = cast(view);
  const scene = [id, view.scene_id].find(s => s && people.some(c => c.scene === s));
  return roomAt(scene || people[0]?.scene || view.scene_id, people, view.enemies ?? [],view.world_id);
}

// Reconstruct the visible cast at the moment the line was delivered. A batch
// can contain the entire following scene, including actors entering or dying.
function snapshotAt(view:UiView,end:number) {
  const people=cast(view);
  const enemies=(view.enemies??[]).map(e=>({...e}));
  const cycle=cycleStart(view.events);
  const start=Math.max(cycle,end);
  const hunts=new Map<string,HuntFrame>();
  for(let i=view.events.length-1;i>=start;i--){
    const e=view.events[i];
    if(e.visibility!=="public" || e.payload.content_hidden===true)continue;
    if(e.event_type==="EnemyDamaged" && typeof e.payload.hp_before==="number"){
      const enemy=enemies.find(q=>q.enemy_id===(e.payload.enemy_id??e.target_id));
      if(enemy)enemy.hp=e.payload.hp_before;
    }
    const c=people.find(p=>p.id===e.actor_id);
    if(!c)continue;
    if(hasMoved(e))c.scene=stringOf(e.payload.scene_from)||c.scene;
    if(e.event_type==="CharacterDied")c.alive=true;
    if(e.event_type==="CharacterRevived")c.alive=false;
  }
  if(parallelWorld(view)){
    // A broadcast records who is at the location, not the next destination.
    // The opening broadcast is also useful on the first frame of a replay.
    const placed=new Set<string>();
    const pixel=pixelStory(view);
    for(let i=cycle;i<view.events.length;i++){
      const e=view.events[i],p=e.payload;
      const h=i<start && p.hunt ? publicHunt(e,pixel?"hunt":undefined) : undefined;
      if(h){
        const room=stringOf(p.scene_id).trim();
        const previous=hunts.get(room);
        if(pixel){
          // A call may omit a roster. An explicit empty array, on the
          // other hand, clears the room. One person can only be in one pane.
          h.present??=previous?.present;
          if(h.present?.length)for(const [id,other] of hunts){
            if(id!==room && other.present)other.present=other.present.filter(name=>!h.present!.includes(name));
          }
        }
        if(previous && /^(call|hold|idle|talk)$/.test(h.motion))
          h.lastAction=previous.lastAction??previous;
        hunts.set(room,h);
        if(h.motion==="still" || h.motion==="breath"){
          const subject=people.find(c=>c.name===h.focus);
          if(subject){subject.downed=false;subject.alive=h.motion==="breath"}
        }
        for(const person of people)if(h.cast.includes(person.name)){
          person.scene=room;
          placed.add(person.id);
        }
      }
      if(e.visibility!=="public" || p.content_hidden===true || !e.actor_id)continue;
      const c=people.find(q=>q.id===e.actor_id);
      if(!c || (i>=start && (placed.has(c.id) || pixel)))continue;
      if(i<start && hunts.size){
        // An HP receipt cannot settle a rescue. Keep the person at the
        // accident until their own outcome shot, including on replays.
        if(e.event_type==="CharacterDied"){c.downed=true;c.alive=false}
        if(e.event_type==="InterventionPrompted"){c.downed=true;c.alive=true}
        if(restored(e)){
          c.alive=true;
          if(e.event_type==="CharacterRevived")c.downed=false;
        }
      }
      const broadcast=e.event_type==="WorldAdvanced" && p.broadcast!==undefined;
      const here=broadcast || publicSpeech(e) ? stringOf(p.scene_id) : "";
      const id=hasMoved(e) ? stringOf(i<start?p.scene_to:p.scene_from) : here;
      if(id){
        c.scene=id;
        if(pixel && hasMoved(e) && !people.some(person=>person.scene===stringOf(p.scene_from)))
          hunts.delete(stringOf(p.scene_from));
        placed.add(c.id);
        if(i>=start && placed.size===people.length)break;
      }
    }
  }
  return {people,enemies,hunts};
}

export function roomAtLine(view:UiView, end:number, id:string):Room {
  const {people,enemies,hunts}=snapshotAt(view,end);
  return roomAt(id,people,enemies,view.world_id,hunts.get(id));
}

export function roomsAtLine(view:UiView,end:number):Room[] {
  const {people,enemies,hunts}=snapshotAt(view,end);
  const ids=new Set(people.map(c=>c.scene));
  return Array.from(ids,id=>roomAt(id,people,enemies,view.world_id,hunts.get(id)));
}

// The engine may deliver a whole round in a single poll. Undo the visible changes
// in that batch, then walk forward so an actor does not appear in two rooms or
// fall before receiving a blow. No private messages, intentions or facts are read.
export function makeShots(view: UiView, start: number, latestRound = false): Shot[] {
  const people = cast(view);
  const byId = new Map(people.map(c => [c.id, c]));
  const enemies = (view.enemies ?? []).map(e => ({ ...e }));
  const steps=storySteps(view.events);
  const walks=new Map<string,Step>();
  for(const step of steps.values())for(const key of step.moves)walks.set(key,step);
  const offset=cycleStart(view.events);
  const parallel=parallelWorld(view);
  const hunt=parallel && view.events.slice(offset).some(e=>publicHunt(e));
  const serial=parallel || steps.size>0 || view.events.slice(offset).some(e=>e.visibility==="public" &&
    e.payload.content_hidden!==true && (e.event_type==="KeeperBeatPlayed" && (e.payload.chapter || e.payload.story_turn) ||
    e.event_type==="WorldFactChanged" && e.payload.story_clue===true));
  // A public remark by a witness can sit between two unlabelled receipts.
  // Keep that boundary even though the witness has no player animation.
  const separate=new Set<string>();
  let adjacent=false;
  const events = view.events.slice(Math.max(start,offset)).filter(e=>{
    if(e.visibility!=="public" || e.payload.content_hidden===true || (parallel && bookkeeping(e)))return false;
    if(parallel){
      const moving=hasMoved(e);
      if(moving && !adjacent && !walks.has(e.event_id))separate.add(e.event_id);
      adjacent=moving;
    }
    return !!e.actor_id && byId.has(e.actor_id) && !(storyAction(e) && e.payload.walking===true);
  });
  const shots: Shot[] = [];
  const resolved = new Set<string>();
  const actorTurn = (e: EventEntry) => e.round_id + "/" + e.actor_id;
  const enemyFor = (e: EventEntry) => enemies.find(t => t.enemy_id === (e.payload.enemy_id ?? e.target_id));

  for (let i = events.length - 1; i >= 0; i--) {
    const e = events[i], c = byId.get(e.actor_id!)!, p = e.payload;
    if (hasMoved(e)) c.scene = stringOf(p.scene_from) || c.scene;
    if (e.event_type === "CharacterDied") c.alive = true;
    if (e.event_type === "CharacterRevived") c.alive = false;
    if (e.event_type === "EnemyDamaged" && typeof p.hp_before === "number") {
      const enemy = enemyFor(e);
      if (enemy) enemy.hp = p.hp_before;
    }
    if (hasMoved(e) || ["CheckResolved", "ActionRejected", "EnemyDamaged"].includes(e.event_type)) {
      resolved.add(actorTurn(e));
    }
  }

  if(parallel){
    for(const placement of snapshotAt(view,Math.max(start,offset)).people){
      const c=byId.get(placement.id);
      if(c)c.scene=placement.scene;
    }
  }

  for (let i = 0; i < events.length; i++) {
    const e = events[i], p = e.payload, c = byId.get(e.actor_id!)!;
    const id = c.id;
    const room = () => roomAt(c.scene, people, enemies,view.world_id);
    const emit = (pose: Pose, label: string, duration: number, details: Partial<Shot> = {}) => {
      shots.push({ key: e.event_id, round: e.round_id, actors: [id], pose, label,
        duration: Math.max(2000, Math.round(duration * 1.4)), room: room(), ...details });
    };
    const action = stringOf(p.action_id);
    const label = verbs[action] || action || "行动";
    const last = shots[shots.length - 1];
    const related = last && !last.speech && last.round === e.round_id && last.actors[0] === id && last.room.id === c.scene
      && ["search", "read", "use", "loot", "talk", "hit"].includes(last.pose);
    if (hasMoved(e)) {
      const from = room(), dest = stringOf(p.scene_to), actors = [id];
      const group=walks.get(e.event_id);
      const origins=new Set([from.id]),destinations=new Set([dest]);
      // 2.2 sends one receipt per walker, sometimes alternating the two
      // routes. One cut moves the entire company. A line, a repeated actor,
      // or a new round starts a new cut, even if the rooms match again.
      const simultaneous=hunt && !group && !p.move_group_id;
      c.scene = dest;
      while (i + 1 < events.length) {
        const next = events[i + 1];
        if (!hasMoved(next) || separate.has(next.event_id) || walks.get(next.event_id)!==group || next.payload.move_group_id!==p.move_group_id ||
            next.round_id !== e.round_id || actors.includes(next.actor_id!) ||
            (!simultaneous && (next.payload.scene_from !== from.id || next.payload.scene_to !== dest))) break;
        const other = byId.get(next.actor_id!)!;
        origins.add(other.scene);
        other.scene = stringOf(next.payload.scene_to);
        destinations.add(other.scene);
        actors.push(other.id);
        i++;
      }
      const travel=destinations.size>1?"split":origins.size>1?"gather":undefined;
      const label=group?stringOf(group.first.payload.action_name):
        travel==="split"?"分头赶往"+[...destinations].join("、"):
        travel==="gather"?"在"+roomTitle(view,dest)+"会合":"前往"+roomTitle(view,dest);
      emit("walk",label,simultaneous?1420:2300,
        { from, actors, travel, moveStartKey:e.event_id, endKey: events[i].event_id,...(group?{key:group.first.event_id,actionEndKey:view.events[group.end-1].event_id}:{}) });
    } else if(hunt && (e.event_type==="DamageApplied" || e.event_type==="CharacterDied" || restored(e) || publicHunt(e))){
      // Each hunt action is already timed by its public cut. In particular,
      // CharacterDied is only a knockdown until the rescue queue settles.
      // A generic 'down' or 'heal' here announces the outcome too early.
      if(restored(e))c.alive=true;
      else if(e.event_type==="CharacterDied")c.alive=false;
    } else if(storyAction(e)){
      const title=stringOf(p.action_name);
      emit(view.world_id==="偷天换日"?patrolPose(title):poseFor(action||title),title,1950,{actionEndKey:e.event_id});
    } else if (restored(e)) {
      c.alive = true;
      emit("heal", "重返队伍", 1400, { success: true });
    } else switch (e.event_type) {
      case "CommunicationSent": {
        const words=publicSpeech(e);
        if(words){
          const target=byId.get(stringOf(p.addressed_to));
          const listener=target?.alive && target!==c && target.scene===c.scene ? target.id : undefined;
          emit("talk",words,2100,{speech:true,listener});
        }
        break;
      }
      case "ActionSubmitted":
        if (!serial && !resolved.has(actorTurn(e))) emit(poseFor(action), label, action === "wait" ? 850 : 1450);
        break;
      case "CheckResolved":
        if(last?.actionEndKey && last.round===e.round_id && last.actors.includes(id) && !last.from){
          last.endKey=e.event_id;
          last.success=p.success===true;
          break;
        }
        emit(poseFor(action), label, 1930, {
          success: p.success === true,
        });
        break;
      case "WorldFactChanged":
      case "ItemGranted": {
        if(e.event_type==="WorldFactChanged" && (p.story_clue===true || stringOf(p.field_note).trim())){
          if(related)last.endKey=e.event_id;
          break;
        }
        const found = stringOf(p.clue_id) || stringOf(p.item_id);
        const fact = stringOf(p.fact_id);
        const suffix = p.new === true && !fact.includes("已") ? "已开启" : p.new === false ? "已关闭" : "";
        const prefix = p.clue_id ? view.world_id==="零点退房" ? "" : "发现 " : "获得 ";
        const result = found ? prefix + found : fact && fact + suffix;
        if (related) {
          last.endKey = e.event_id;
          if (result && last.pose !== "hit") last.result = result;
        } else if (result) emit("loot", result, 1300);
        break;
      }
      case "WorldAdvanced":
        if (typeof p.heal === "number") emit("heal", "生命 +" + p.heal, 1150);
        else if (p.exit_unlocked) emit("use", "开启通道", 1200, { result: roomTitle(view, stringOf(p.exit_unlocked)) });
        else if (p.effect === "reveal_visible_information" && !related) emit("search", "观察四周", 1350);
        break;
      case "ActionRejected":
        emit("stop", "行动被驳回", 1000, { success: false });
        break;
      case "EnemyDamaged": {
        const enemy = enemyFor(e);
        const name = stringOf(p.enemy_name) || enemy?.name || "敌人";
        const result = name + " −" + p.damage + (p.hp_after === 0 ? "  击破" : "");
        const impact = { result, endKey: e.event_id, enemy: enemy?.enemy_id, defeated: p.hp_after === 0, success: true };
        if (related && last.success !== false) {
          last.pose = "hit";
          Object.assign(last, impact);
        } else emit("hit", "击中" + name, 1550, impact);
        if (enemy && typeof p.hp_after === "number") enemy.hp = p.hp_after;
        break;
      }
      case "EnemyDefeated": {
        const enemy = enemyFor(e);
        if (enemy) enemy.hp = 0;
        break;
      }
      case "DamageApplied":
        emit("hurt", (p.source === "enemy_retaliation" ? "遭到反击" : "受到伤害") + " −" + p.amount, 1050);
        break;
      case "CharacterDied":
        emit("down", "倒下了", 1320);
        c.alive = false;
        break;
    }
  }
  if (latestRound && shots.length) return shots.filter(s => s.round === shots[shots.length - 1].round);
  return shots;
}

// Restrict only the live subtitles. HUD, interventions and save state always use
// the latest engine snapshot, including while the player is reviewing a fight.
export function subtitleEnd(view: UiView, shot: Shot, reveal: boolean) {
  if (shot.pose === "watch" || view.prompt) return null;
  if (shot.pose === "arrive") {
    const start = cycleStart(view.events);
    const at = view.events.findIndex((e, i) => i >= start && e.visibility === "public" &&
      (publicSpeech(e) || storyAction(e) || e.event_type === "ActionSubmitted"));
    return at < 0 ? null : at;
  }
  const key = reveal && shot.endKey || shot.actionEndKey || shot.key;
  const at = view.events.findIndex(e => e.event_id === key && e.visibility === "public");
  if (at < 0) return null;
  return !reveal && !shot.actionEndKey && ["CheckResolved", "EnemyDamaged", "WorldAdvanced"].includes(view.events[at].event_type)
    ? at : at + 1;
}
