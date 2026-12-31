import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { phaseLabel } from "../../format";
import type { UiView } from "../../types";
import { Icon } from "../Interface";
import { backdrop, backdropY } from "./backdrops";
import { identity07, mall, type Stage07 } from "./scene07";
import { Director } from "./director";
import { hotelAt, hotelSpeaker } from "./hotel";
import { guestAt, guestRole, lineRoom, speakerId } from "./speakers";
import { SpeechBubble, SpeechControls, showSpeech } from "./SpeechBubble";
import { LiveCaption, VoiceControl, useLiveCaptions, type SubtitleUpdate } from "./LiveCaptions";
import { cycleStart, isCliff, pixelStory, parallelWorld, publicSpeech, roomAtLine, roomTitle, subtitleEnd, type Shot } from "./sequence";
import { oathReading } from "./oathLines";
import { OathCaptions, OathContext, OathRecent } from "./OathLive";
import { CliffContext } from "./CliffContext";
import { cliffReadings } from "./cliffReadings";
import { cameraEnd, roomsForFrame, type RoomFeed } from "./roomFeed";
import { paintShot, publicHunt, rescueLeadIn, rescueRate } from "./huntPlayback";
import { HuntSounds } from "./huntSounds";
import { readPreferences } from "../../audio/score";
import { edition09 } from "../../scenarioInfo";
import { cameraInput, HUNT_H, HUNT_W } from "./huntCamera";
import { drawHunt, positionHuntNames, speechPoint } from "./huntView";
import { positionCast, RoomGrid } from "./RoomGrid";
import { nameColor } from "./sprites";
import { H, W, paint, shownRoom } from "./stage";
import "./live.css";

function frameOf(d: Director) {
  return {
    shot: d.shot, room: shownRoom(d.shot, d.progress), reveal: d.progress >= .47,
    replaying: d.replaying, behind: d.behind, feed:undefined as RoomFeed|undefined,
  };
}

type Props = { view: UiView; paused?: boolean; onSubtitle?: SubtitleUpdate };
const effectsKey="mgs.hunt.effects.1";
function initialEffects(){
  try{
    const saved=localStorage.getItem(effectsKey);
    if(saved!=null)return saved==="on";
  }catch{ /* No persistent settings. */ }
  const music=readPreferences();
  return music.enabled && music.volume>0;
}

export function PixelLive({ view, paused = false, onSubtitle }: Props) {
  const [director] = useState(() => new Director(view));
  const [frame, setFrame] = useState(() => frameOf(director));
  const [wide, setWide] = useState(false);
  const [outside,setOutside]=useState(false);
  const [rate, setRate] = useState(1);
  const canvas = useRef<HTMLCanvasElement>(null);
  const tags = useRef<HTMLDivElement>(null);
  const guestLabel=useRef<HTMLSpanElement>(null);
  const locals=useRef<HTMLDivElement>(null);
  const nightShift=view.world_id===mall;
  const parallel=parallelWorld(view) && !view.match_view;
  const oath=parallel && pixelStory(view);
  const cliff=parallel && isCliff(view);
  const [inspecting,inspect]=useState(false);
  const hunting=useMemo(()=>parallel && (oath || edition09 || view.events.slice(cycleStart(view.events)).some(e=>publicHunt(e))),[parallel,view,oath]);
  const leadIn=useMemo(()=>hunting?rescueLeadIn(view):undefined,[hunting,view]);
  const deadline=useRef<number>();
  const speedLabel=useRef<HTMLButtonElement>(null);
  useLayoutEffect(()=>{
    deadline.current=leadIn?.seconds?performance.now()+leadIn.seconds*1000:undefined;
  },[leadIn?.id,leadIn?.seconds]);
  const [sounds]=useState(()=>new HuntSounds());
  const [effects,setEffects]=useState(initialEffects);
  useLayoutEffect(()=>{
    if(!hunting || !effects)return;
    const unlock=()=>sounds.unlock(), quiet=()=>sounds.hush();
    if(navigator.userActivation?.hasBeenActive)unlock();
    window.addEventListener("pointerdown",unlock);
    window.addEventListener("keydown",unlock);
    window.addEventListener("blur",quiet);
    document.addEventListener("visibilitychange",quiet);
    return ()=>{
      window.removeEventListener("pointerdown",unlock);
      window.removeEventListener("keydown",unlock);
      window.removeEventListener("blur",quiet);
      document.removeEventListener("visibilitychange",quiet);
      sounds.dispose();
    };
  },[sounds,hunting,effects]);
  const bubble = useRef<HTMLDivElement>(null);
  const speech = useRef<HTMLDivElement>(null);
  const speechFrame=useRef<{anchor:Parameters<typeof showSpeech>[2]; role?:string}>();
  const positionLabels=useRef<()=>void>();
  const bar = useRef<HTMLDivElement>(null);
  const curtain = useRef<HTMLDivElement>(null);
  const lastBeat = useRef({id:"",start:0});
  const innBeat=useRef({id:"",start:0});
  const lastHunt=useRef<string>();
  const dialog = useRef<HTMLDialogElement>(null);
  useLayoutEffect(() => {
    director.accept(view);
    if (view.prompt && dialog.current?.open) dialog.current.close();
  }, [director, view]);
  const playback = useLiveCaptions(view,onSubtitle,()=>director.busy);
  const {player,line:caption} = playback;
  const held=playback.held || (cliff && inspecting && !leadIn && !view.prompt);
  const {hold} = playback;
  const skip=useCallback(()=>{
    lastHunt.current=undefined;
    sounds.hush();
    director.follow();
    player.skip();
    hold(false);
    const next=frameOf(director);
    if(parallel){
      next.feed=roomsForFrame(view,view.events.length,next.room,undefined,false,hunting);
      next.room=next.feed.active.room;
    }
    setFrame(next);
  },[director,player,hold,parallel,view,sounds,hunting]);
  useLayoutEffect(()=>{
    window.addEventListener("mgs-next-round",skip);
    return ()=>window.removeEventListener("mgs-next-round",skip);
  },[skip]);
  const { shot, room, reveal, behind, feed } = frame;
  const split=!!feed && feed.visible.length>1;
  const reached=Math.min(feed?.end??0,playback.cursor??Infinity);
  const reading=useMemo(()=>oath?oathReading(view,room.id,playback.lines,reached,caption):undefined,
    [oath,view,room.id,playback.lines,reached,caption]);
  const hospital=useMemo(()=>cliff?cliffReadings(view,reached,caption):undefined,[cliff,view,reached,caption]);
  const place=nightShift && room.id==="卸货口" && outside ? "街对面" : roomTitle(view,room.id);
  const replaying=frame.replaying || (parallel && player.replaying);
  const [art, row] = backdrop(view.world_id, room.id);
  const ended = view.growth.world_ended;
  const acting = shot.pose !== "watch" && shot.pose !== "arrive";
  const active = room.people.filter(c => shot.actors.includes(c.id));
  const who = shot.travel || active.length === room.people.length && active.length > 1 ? "小队" : active.map(c => c.name).join("、");
  const success = reveal ? shot.success : undefined;
  const enemies = room.enemies.filter(e => !(reveal && shot.defeated && shot.enemy === e.id));
  const result = reveal && shot.result;
  const locations = feed ? [...feed.visible.map(c=>c.room.id),...feed.others.map(r=>r.id)] :
    [...new Set(view.characters.filter(c => c.in_lineup !== false && c.scene_id).map(c => c.scene_id))];
  const canReplay = useMemo(() => view.events.slice(cycleStart(view.events)).some(e =>
    e.visibility === "public" && (["KeeperBeatPlayed","ActionSubmitted", "CheckResolved", "DamageApplied", "CharacterDied", "EnemyDamaged",
      "WorldFactChanged", "ItemGranted", "CharacterRevived"].includes(e.event_type)
      || (e.event_type === "WorldAdvanced" && (e.payload.scene_to || e.payload.heal || e.payload.story_action))
      || publicSpeech(e))), [view.events]);
  const info = nightShift && outside && room.id==="卸货口" && !playback.busy
    ? (ended ? "天亮了。点「重看本局」，可以从岗亭的那通电话重新看起。" : "队员已经过了马路，正在交班。")
    : !playback.busy && room.id === view.scene_id ? view.visible_information.join("　·　") :
    room.people.map(c => c.name).join("、");
  const line = acting ? [who, shot.label, success === undefined ? "" : success ? "成功" : "失败", result].filter(Boolean).join(" · ") : info;
  const status = held ? "直播暂停" : replaying ? "回看中" : paused ? "已暂停" : ended && !acting ? "已结算" :
    shot.round < view.round || ended ? "行动回顾" : phaseLabel(view.phase);
  const end = useMemo(() => subtitleEnd(view, shot, reveal), [view, shot, reveal]);
  const lit = useMemo(() => {
    if (view.world_id !== "无光的灯塔" || room.id !== "灯室") return false;
    for (let i = (end ?? view.events.length) - 1; i >= 0; i--) {
      const event = view.events[i];
      if (event.visibility !== "public") continue;
      if (event.event_type === "CycleStarted" || event.event_type === "WorldStarted") break;
      if (event.event_type === "WorldFactChanged" && event.payload.fact_id === "塔灯") return event.payload.new === true;
    }
    return view.visible_information.includes("转动的透镜") && !replaying;
  }, [view, room.id, end, replaying]);

  useLayoutEffect(() => {
    const g = canvas.current?.getContext("2d");
    if (!g) return;
    let request = 0;
    let last = 0;
    let drawn = frameOf(director);
    let first = true;
    let previousShot:typeof director.shot | undefined;
    let previousReveal = false;
    let limit: number | null = null;
    let hotel:ReturnType<typeof hotelAt>;
    let hotelEnd = -1;
    let guest:ReturnType<typeof guestAt>;
    let roster:Stage07|undefined;
    let innCaption="";
    let lastCue:string|undefined, lastRoom:string|undefined;
    let eventRoom:ReturnType<typeof roomAtLine>|undefined;
    let location:string|undefined;
    let lineKey:string|undefined;
    let person:string|undefined;
    let roomEnd=-1;
    let panels:RoomFeed|undefined;
    let panelRoom:string|undefined;
    let finalPose=false;
    let frozenProjection:ReturnType<typeof drawHunt>|undefined;
    const render = (now: number) => {
      request = requestAnimationFrame(render);
      const animating=director.busy || (parallel && !!player.active);
      if (now - last < (animating ? 30 : 75) && !first) return;
      last = now;
      const deciding=hunting && !!view.prompt;
      const frozen = deciding || held || (paused && !director.replaying && !player.replaying);
      player.setPaused(frozen);
      const revealing = director.progress >= (hunting && director.shot.from?.id ? .5 : .47);
      if (director.shot !== previousShot || revealing !== previousReveal) {
        previousShot = director.shot;
        previousReveal = revealing;
        limit = subtitleEnd(view, director.shot, revealing);
      }
      const pace=deadline.current==null?rate:rescueRate(rate,player.queuedMs,deadline.current-now);
      const button=speedLabel.current;
      if(button){
        const display=pace>rate?"救援 · "+(Math.ceil(pace*10)/10)+"×":rate+"×";
        if(button.textContent!==display)button.textContent=display;
      }
      const reading = player.tick(now,pace,limit,director.busy);
      const before = director.beforeAction(player.active?.key);
      if (!held && !deciding) director.tick(now,paused && !(parallel && player.replaying && !director.busy),pace,reading,before);
      const next = frameOf(director);
      const cue=player.presented;
      // Long unbroken notes must keep a single voice request. Move the
      // viewport over that one cue and let a paused reader scroll freely.
      if(parallel && cue && (oath || cue.kind!=="台词") && !frozen){
        const body=bar.current?.querySelector<HTMLElement>(".lc-line");
        if(body?.dataset.caption===cue.key && body.scrollHeight>body.clientHeight+1){
          const progress=Math.min(1,Math.max(0,(player.readingProgress-.15)/.68));
          body.scrollTop=(body.scrollHeight-body.clientHeight)*progress;
        }
      }
      if(lineKey!==cue?.key){
        lineKey=cue?.key;
        location=lineRoom(view,cue)??(parallel && cue?.kind==="私聊"?cue.room:undefined);
        person=speakerId(view,cue);
      }
      const holdRoom=!cue && !director.busy && !view.prompt && lastHunt.current;
      if(holdRoom && holdRoom!==next.room.id){
        next.room={...next.room,id:holdRoom};
      }else if(cue && location && location!==next.room.id){
        if(roomEnd!==cue.end || eventRoom?.id!==location)eventRoom=roomAtLine(view,roomEnd=cue.end,location);
        if(eventRoom)next.room=eventRoom;
      }
      const p = director.progress;
      let cursor = Math.min(player.cursor,limit ?? view.events.length);
      if(parallel){
        cursor=cameraEnd(view,next.shot,p,cursor,cue);
        const down=next.shot.pose==="down";
        if(!panels || panels.end!==cursor || lastCue!==cue?.key || panelRoom!==next.room.id || finalPose!==down){
          panelRoom=next.room.id;
          finalPose=down;
          panels=roomsForFrame(view,cursor,next.room,cue,down,hunting);
          lastHunt.current=panels.active.room.hunt?panels.active.room.id:undefined;
        }
        next.feed=panels;
        next.room=panels.active.room;
      }
      const changed = first || drawn.shot !== next.shot || drawn.room !== next.room ||
        drawn.reveal !== next.reveal || drawn.replaying !== next.replaying || drawn.behind !== next.behind;
      first = false;
      if (changed) {
        drawn = next;
        setFrame(next);
      }
      // Finish the previous speaker's turn before the party starts walking.
      // On entry, let them stand still instead of marching in place.
      const waiting = before || (parallel && !!cue && next.shot.pose==="arrive") ||
        ((parallel || (cue && location)) && next.room.id!==shownRoom(next.shot,p).id) ||
        (reading && (next.shot.pose==="arrive" || !!next.shot.from) && p>=.91);
      const shown:Shot = waiting || (parallel && next.shot.pose==="watch")
        ? {room:next.room,key:"",actors:[],pose:"watch",label:"",round:cue?.round??next.shot.round,duration:Infinity}
        : next.shot;
      if(cursor!==hotelEnd || cue?.key!==lastCue || next.room.id!==lastRoom) {
        hotelEnd=cursor;lastCue=cue?.key;lastRoom=next.room.id;
        hotel=hotelAt(view,cursor);
        if(hotel && lastBeat.current.id!==hotel.beat) lastBeat.current={id:hotel.beat,start:director.time};
        if(panels){
          roster=panels.active.roster;
          guest=panels.active.guest;
          setOutside(!!roster?.night?.street);
        }
        else guest=guestAt(view,next.room.id,cursor,cue);
        const origin=roster?.night?.falling ? cue?.key??"" :
          (view.events[(cue?.end??0)-1]?.event_id??"")+(roster?.night?.shutter==="opening"?"/opening":"");
        if(innBeat.current.id!==origin)innBeat.current={id:origin,start:director.time};
        innCaption=cue?.kind==="旁白" || cue?.kind==="线索"?(cue.transcript?.text??cue.text):"";
        if(view.world_id==="零点退房" && cue?.kind==="台词"){
          const e=view.events[cue.end-1];
          if(e?.event_type==="KeeperBeatPlayed" && typeof e.payload.narration==="string")
            innCaption=e.payload.narration.split("\n")[0];
        }
      }
      const name=cue?.kind==="台词"&&!person?cue.speaker:undefined;
      const scenery=hotel && hotel.legacy && hotel.room===next.room.id
        ? {...hotel,speaker:name,age:director.time-lastBeat.current.start}:undefined;
      const fixed=scenery && hotelSpeaker(next.room.id,scenery);
      const visitor=scenery && (fixed || !name) ? undefined : guest;
      const stageShot=paintShot(shown,next.room,p,player.active,player.elapsed);
      if(curtain.current)curtain.current.style.opacity=String(next.shot.from?Math.max(0,1-Math.abs(.5-p)*10):0);
      if(hunting){
        const here=next.room.hunt?shownRoom(stageShot,p):next.room;
        const input=cameraInput(here,roster,director.time,true,cue,shown,p);
        sounds.tick(here.hunt,player.active?.cut?player.playId:undefined,effects && !frozen && !cue?.hush,here.world);
        // The pause button freezes both camera and animation. Reuse this
        // projection for bubble pagination and window resizes on pause.
        const output=frozen && !changed && frozenProjection?frozenProjection:drawHunt(g,input);
        frozenProjection=frozen?output:undefined;
        const screen=g.canvas.parentElement!;
        if(guestLabel.current)guestLabel.current.hidden=true;
        positionLabels.current=()=>{
          if(!oath)positionHuntNames(screen,input,output);
          const source=roster?.voice?.source;
          const role=source==="phone"?"电话":source==="radio"?"对讲机":source==="recording"?"录音":
            source==="cabinet"?"柜里":roster?.cast.find(c=>c.name===input.speaker)?.role;
          const anchor=input.speaker?speechPoint(screen,output,input.speaker):undefined;
          const point=anchor?{...anchor,oath,source:source??(person?"person" as const:"npc" as const)}:
            input.speaker?{x:.5,y:.02,source:"offscreen" as const}:undefined;
          speechFrame.current={anchor:point,role};
          showSpeech(speech.current,player,point,role);
          if(oath)positionHuntNames(screen,input,output);
        };
        positionLabels.current();
        return;
      }
      const painted = paint(g, stageShot, p, director.time, next.room.id === "救援台" || next.room.id==="封道岗",
        scenery,visitor,name,view.world_id==="零点退房" ? innCaption : undefined,director.time-innBeat.current.start,roster,
        parallel ? player.stageMotion : undefined);
      const { figures, actor, mouth, guestPoint }=painted;
      if(locals.current && roster){
        positionCast(locals.current,roster.cast,painted,roster.night?.source||roster.voice?undefined:name);
      }
      if(guestLabel.current){
        const badge=guestLabel.current;
        badge.hidden=!guestPoint || !visitor || !!name && !visitor.attendant || figures.some(f=>Math.abs(f.x-guestPoint.x)<34);
        if(!badge.hidden && guestPoint && visitor){
          const label=visitor.attendant?.name??visitor.name;
          if(badge.textContent!==label)badge.textContent=label;
          badge.style.left=guestPoint.x*100/W+"%";
        }
      }
      const talker=person && figures.find(f=>f.c.id===person);
      const anchor=talker ? {x:talker.x,y:talker.y-39,source:"person" as const} : fixed ?
        {...fixed,source:guest?.source??"npc" as const} : mouth??roster?.voice;
      const source=roster?.voice?.source??roster?.night?.source;
      const role=name?(source==="cabinet"?"柜里":source==="lift"?"员工电梯":source==="recording"?(next.room.id==="保安岗"?"录音":"录像"):source==="radio"?"对讲机":
          source==="phone"?"电话":identity07(view.world_id,name)?.role||guestRole(view.world_id,visitor)):undefined;
      const point=anchor && {...anchor,x:anchor.x/W,y:anchor.y/H};
      speechFrame.current={anchor:point,role};
      showSpeech(speech.current,player,point,role);
      // DOM labels keep the Chinese names crisp at fractional window scales.
      // Only the lightweight canvas and anchor positions change between shots.
      positionLabels.current=()=>{
        for (const el of tags.current?.children ?? []) {
          const tag = el as HTMLElement;
          const f = figures.find(a => a.c.id === tag.dataset.person);
          if (!f) { tag.style.visibility="hidden"; continue; }
          const crowded = !f.active && actor && Math.abs(actor.x - f.x) < (roster?28:36);
          tag.style.visibility = crowded || f.x < 10 || f.x > W - 10 ? "hidden" : "visible";
          tag.classList.toggle("is-speaking",!!talker && talker.c.id===f.c.id);
          tag.style.left = f.x * 100 / W + "%";
        }
      };
      positionLabels.current();
      if (actor && bubble.current) bubble.current.style.left = Math.min(73, Math.max(27, actor.x * 100 / W)) + "%";
    };
    render(performance.now());
    return () => cancelAnimationFrame(request);
  }, [director, paused, held, player, rate, wide, view, parallel,hunting,sounds,effects,oath]);

  // A change of speaker can move the primary canvas to a different-sized
  // cell. Paginate against the new width before its first visible frame.
  useLayoutEffect(()=>{
    if(feed)positionLabels.current?.();
    const current=speechFrame.current;
    if(feed && current)showSpeech(speech.current,player,current.anchor,current.role);
  },[feed,player]);

  useEffect(() => {
    if (wide && dialog.current && !dialog.current.open) dialog.current.showModal();
  }, [wide]);

  const stage = <section className="pixel-live" aria-label={hunting && !oath?"3D 直播":"像素直播"} data-pose={shot.pose} data-room={room.id}
    data-hunt={hunting||undefined} data-oath={oath||undefined} data-cliff={cliff||undefined}
    data-hush={caption?.hush||undefined}
    data-split={split?feed.visible.length:undefined}
    data-ensemble={nightShift?"night":undefined}
    data-stagger={!hunting && !split && nightShift && room.people.length>3 && room.people.some(c=>c.name.length>2 || !c.alive) || undefined}
    data-playing={playback.busy} data-held={held}>
    {reading && hospital?<CliffContext current={hospital} reading={reading} place={place} frame={room.hunt}
      blocked={!!leadIn || !!view.prompt} freeze={inspect} split={split}
      round={caption?.round??reading.latest?.round??shot.round}
      status={held || paused?"已暂停":replaying?"回看中":playback.busy?"直播中":status}/>:
      reading && <OathContext reading={reading} place={place} split={split} round={caption?.round??reading.latest?.round??shot.round}
      status={held?"已暂停":replaying?"回看中":paused?"已暂停":playback.busy?"直播中":status}/>}
    <RoomGrid view={view} feed={feed} place={place} director={director} hunting={hunting}>
    <div className="pl-screen">
      {!hunting && <div className={"pl-scenery pl-" + art} style={{ backgroundPositionY: backdropY(art,row) }} />}
      {lit && <div className="pl-beam" />}
      <canvas ref={canvas} width={hunting?HUNT_W:W} height={hunting?HUNT_H:H} aria-hidden="true"/>
      <div className="pl-labels" ref={tags} aria-hidden="true">
        {room.people.map(c => <span key={c.id} data-person={c.id} style={{color: nameColor(c)}}>
          {c.name}{c.downed ? "（倒下）" : c.alive ? "" : nightShift ? "（亡）" : " · 阵亡"}
        </span>)}
      </div>
      <div className="pl-labels" aria-hidden="true"><span className="pl-guest" ref={guestLabel} hidden/></div>
      {parallel && <div ref={locals} className="pl-labels" aria-hidden="true">
        {Array.from({length:hunting?Math.max(5,feed?.active.roster?.cast.length??0):5},(_,i)=><span className="pl-civilian" key={i} hidden/>)}
      </div>}
      <div ref={curtain} className="pl-curtain"/>
      <SpeechBubble node={speech}/>
      {!oath && <div className="pl-heading">
        <div><span className="pl-world"><Icon name="pin" size={14}/>{view.world_name}
          {playback.chapter && <span className="lv-chapter" title={playback.chapter}>{playback.chapter}</span>}</span>
          <h1>{nightShift && shot.from && room.id===shot.room.id &&
            <small>{roomTitle(view,shot.from.id)} → </small>}{place}</h1></div>
        <span className="pl-phase"><i className={paused || ended || replaying ? "still" : ""}/>第 {caption?.round??shot.round} 回合 · {status}</span>
      </div>}
      {!oath && acting && !shot.speech && !shot.from && !caption && <div ref={bubble}
        className={"pl-bubble " + (success === false || shot.pose === "hurt" || shot.pose === "down" ? "bad" : success ? "good" : "")}
        title={line} aria-hidden="true">
        {result || (success === undefined ? shot.label : success ? "检定成功" : "检定失败")}
      </div>}
      {enemies.length > 0 && <span className="pl-enemies">{enemies.map(e => e.name).join("、")}</span>}
    </div>
    </RoomGrid>
    <div className="pl-bar" ref={bar}>
      {!oath && caption?.reply?.separated && <div className="pl-reminder">
        <b>{caption.reply.speaker}{/[？?]/.test(caption.reply.text)?"刚才问":"刚才说"}</b>
        <span>{caption.reply.text}</span>
      </div>}
      {caption?.silentShot?<div className="ol-lines" aria-hidden="true" data-silent-cut={caption.key}/>:
      reading ? <OathCaptions reading={reading} caption={caption}
        travel={!caption && shot.from && feed?.end && room.id===shot.room.id?shot.label:undefined}/> :
      caption ? <LiveCaption line={caption}/> : <span className="pl-caption" role="status" title={line}>
        {acting ? <><strong>{who}</strong>{shot.label}
          {success !== undefined && <b className={success ? "good" : "bad"}>{success ? "成功" : "失败"}</b>}
          {result && <em>{result}</em>}</> : info || "等待小队行动"}
      </span>}
      <div className="pl-tools">
        {reading ? <OathRecent reading={reading} room={room.id} held={held} hold={hold} blocked={!!leadIn || !!view.prompt}/> :
        split ? <span className="pl-line-room">第 {caption?.round??shot.round} 回合{held?" · 已暂停":replaying?" · 回看":<span className="pl-current-place"> · {place}</span>}</span>
          :caption?.kind==="台词" && <span className="pl-line-room">{place}</span>}
        <SpeechControls node={speech} player={player} hold={hold} held={held} paused={paused && !replaying}/>
        <VoiceControl playback={playback} paused={paused && !replaying}/>
        {hunting && <button type="button" className="pl-effects" aria-label="危险音效" aria-pressed={effects}
          title={effects?"关闭危险音效":"开启危险音效"} onClick={()=>{
            if(!effects)sounds.unlock();
            setEffects(!effects);
            try{localStorage.setItem(effectsKey,effects?"off":"on")}catch{ /* Session only. */ }
          }}>
          <svg width="16" height="16" viewBox="0 0 18 18" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true">
            <path d="M2 7v4M5.5 4v10M9 1v16M12.5 5v8M16 7v4"/>
            {!effects && <path d="M1 1l16 16" strokeWidth="2.1"/>}
          </svg>音效
        </button>}
        {locations.length > (parallel?4:1) && !replaying && !playback.busy && <select aria-label="切换小队所在地点"
          value={locations.includes(room.id) ? room.id : ""}
          onChange={e => { player.skip(); director.follow(e.target.value); }}>
          {!locations.includes(room.id) && <option value="" disabled>切换地点</option>}
          {locations.map(id => <option key={id} value={id}>{roomTitle(view, id)}</option>)}
        </select>}
        {replaying || behind
          ? <button type="button" onClick={skip}><Icon name="next" size={14}/>{ended ? "回到结算" : "回到现场"}</button>
          : <button type="button" disabled={!canReplay || !!view.prompt}
              title={ended ? "按公开记录重看本局行动" : "重看最近一轮的行动和字幕"}
              onClick={() => {
                const round=parallel && !ended ? player.active?.round??player.latestRound : undefined;
                director.replay(round);
                player.rewind(ended ? undefined : round??director.shot.round);
                playback.hold(false);
              }}><Icon name="reset" size={14}/>{ended ? "重看本局" : "重看行动"}</button>}
        <button ref={speedLabel} type="button" title={leadIn?"临近救援时会短暂加快画面，为选择留出时间":"调节画面和字幕速度"} aria-label={"画面速度 " + rate + " 倍"}
          onClick={() => setRate(rate === 1 ? 2 : rate === 2 ? .5 : 1)}>{rate+"×"}</button>
        <button type="button" title={wide ? "退出放大 (Esc)" : "放大画面"} aria-label={wide ? "退出放大" : "放大画面"}
          onClick={() => wide ? dialog.current?.close() : setWide(true)}>
          <svg width="16" height="16" fill="none" stroke="currentColor" strokeWidth="1.65" viewBox="0 0 20 20" aria-hidden="true">
            <path d={wide ? "M2 7h5V2m6 0v5h5m0 6h-5v5M7 18v-5H2" : "M2 7V2h5m6 0h5v5m0 6v5h-5M7 18H2v-5"}/>
          </svg>
        </button>
      </div>
    </div>
  </section>;
  return <>
    <dialog className="pl-wide" aria-label="放大直播画面" ref={dialog} onClose={() => setWide(false)}/>
    {wide && dialog.current ? createPortal(stage, dialog.current) : stage}
  </>;
}
