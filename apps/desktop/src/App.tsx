import { useCallback, useEffect, useRef, useState } from "react";
import { api, isTauri, localWeb, solWeb } from "./api";
import { SolStatus } from "./components/SolStatus";
import { parseFreeCommand } from "./commandParser";
import { phaseLabel } from "./format";
import { awaitingSettlement } from "./settlement";
import { canEnterHunt, huntAccess, huntRule, type HuntAccess } from "./huntAccess";
import { DeathOverrideModal } from "./components/DeathOverrideModal";
import { GrowthPanel } from "./components/GrowthPanel";
import { Board } from "./components/Board";
import { HuntBoard } from "./components/HuntBoard";
import { useHuntPlayback } from "./components/useHuntPlayback";
import { Prologue } from "./components/Prologue";
import { StoryLedger } from "./components/StoryLedger";
import { Lobby } from "./components/Lobby";
import { TalentCodex } from "./components/TalentCodex";
import { MainMenu } from "./components/MainMenu";
import { Handbook } from "./components/Handbook";
import { Practice } from "./components/Practice";
import { Brand, Dialog, Icon } from "./components/Interface";
import { exercises, practiceRoster } from "./practice";
import { ReviewDrawer, type ReviewFilter } from "./components/ReviewDrawer";
import { UpdatePanel } from "./components/UpdatePanel";
import { useUpdater } from "./updater";
import { edition07, collectionEdition, huntEdition, edition10, edition11, huntId, case08, entry08, worlds08, ready08, mallId, mallWorlds } from "./scenarioInfo";
import type {
  CommandOutcome,
  InterventionChoice,
  ManualSaveInfo,
  PlayerCommand,
  ProgressionCommand,
  ProgressionOutcome,
  RosterPreview,
  ScenarioOption,
  UiView,
} from "./types";

const SessionBoard=huntEdition?HuntBoard:Board;

export function App() {
  const [view, setView] = useState<UiView | null>(null);
  const [outcomes, setOutcomes] = useState<CommandOutcome[]>([]);
  const [progressionOutcomes, setProgressionOutcomes] = useState<ProgressionOutcome[]>([]);
  const [notice, setNotice] = useState("");
  const [started, setStarted] = useState(false);
  const [access,setAccess]=useState<HuntAccess>("checking");
  const [interrupted,setInterrupted]=useState(false);
  const checkId=useRef(0);
  // Once a run is known to exist, losing its save during reconnection cannot unlock a new run.
  const activeHunt=useRef(false);
  const canOpen=!huntEdition||(!started&&canEnterHunt(access));
  const [entryWorld]=useState(()=>collectionEdition ? (localWeb?entry08(location.pathname):"") : edition07 && localWeb ? (location.pathname==="/mall"?mallId:"") : localWeb ? location.pathname==="/midnight"?"零点退房":
    location.pathname==="/city"?"沉城第九站":"" : "");
  const [spotlight,setSpotlight]=useState(Boolean(entryWorld));
  const [preparing, setPreparing] = useState(spotlight&&!huntEdition);
  type Departure = { world: string; ids: string[]; next: boolean };
  const [departure, setDeparture] = useState<Departure|null>(null);
  const openPrologue = (world: string, ids: string[], next=false) => {
    setNotice("");
    if(!canOpen||huntEdition&&next)return;
    if(collectionEdition&&!ready08(scenarios.find(s=>s.world_id===world))){
      setNotice(edition11?"正在查找病房资料，请稍后重试。":edition10?"暂时无法进入残梦事务所，请稍后重试。":huntEdition?"暂时无法进入商场，请稍后重试。":"这部剧本暂时无法进入，请返回主菜单选择其他剧本。");
      return;
    }
    setDeparture({world, ids:[...ids], next});
  };
  const [paused, setPaused] = useState(false);
  const [journal,setJournal]=useState<{view:UiView;resume:boolean}|null>(null);
  const shown=useRef<{world:string;events:UiView["events"]}|null>(null);
  useEffect(()=>{
    const receive=(e:Event)=>{
      const item=(e as CustomEvent).detail;
      if(item && typeof item.world==="string" && Array.isArray(item.events))shown.current=item;
    };
    window.addEventListener("mgs-visible-story",receive);
    return ()=>window.removeEventListener("mgs-visible-story",receive);
  },[]);
  useEffect(()=>{
    if(!started || !view){shown.current=null;setJournal(null)}
    if(view?.prompt)setJournal(null);
  },[started,!!view,view?.prompt?.decision_id]);
  const [powerMode,setPowerMode]=useState<"automatic"|"manual"|null>(null);
  const [seed, setSeed] = useState(()=>String(1+Math.floor(Math.random()*1_000_000_000)));
  const [worldId, setWorldId] = useState(entryWorld);
  const [saveDir, setSaveDir] = useState("");
  const [practice,setPractice]=useState<"guided"|"free"|null>(null);
  const [learned,setLearned]=useState(()=>{try{return localStorage.getItem("mgs_tutorial_complete_v1")==="yes"}catch{return false}});
  const [sheet,setSheet]=useState<"archive"|"settings"|"handbook"|"talents"|null>(null);
  const [hasAI,setHasAI]=useState(solWeb);
  const [pace,setPace]=useState(18000);
  const [autoInfo,setAutoInfo]=useState<ManualSaveInfo|null>(null);
  const [autoError,setAutoError]=useState("");
  const [waitingChoice,setWaitingChoice]=useState("");
  const [rosterPreview, setRosterPreview] = useState<RosterPreview[]>([]);
  const [initialLineup, setInitialLineup] = useState<string[]>([]);
  const [scenarios, setScenarios] = useState<ScenarioOption[]>([]);
  const [manualSlots, setManualSlots] = useState<Array<ManualSaveInfo | null>>([null, null, null]);

  const [drawerOpen, setDrawerOpen] = useState(false);
  const [growthContext, setGrowthContext] = useState<"permanent" | "space" | null>(null);
  const [updateOpen, setUpdateOpen] = useState(false);
  const [reviewFilter, setReviewFilter] = useState<ReviewFilter>("all");
  const [reviewScrollTop, setReviewScrollTop] = useState(0);
  const [freeConfirm, setFreeConfirm] = useState<{
    command: PlayerCommand;
    label: string;
    detail: string;
  } | null>(null);
  const native = isTauri() || localWeb;
  const readyToRead = !huntEdition&&(!started || paused || !!view?.growth.world_ended);
  const updater = useUpdater(isTauri());
  const inFlight = useRef<Promise<void> | null>(null);
  const lastSnapshot = useRef<number|null>(null);
  const [running, setRunning] = useState(false);
  const revision = useRef(0);
  const [syncError, setSyncError] = useState("");
  const [busy, setBusy] = useState("");
  const [slotStatus, setSlotStatus] = useState("读取中…");
  const [rosterStatus, setRosterStatus] = useState("正在读取名册…");
  const [scenarioStatus, setScenarioStatus] = useState("正在扫描剧本…");
  const scenario = scenarios.find((s) => s.world_id === worldId);
  const featured=spotlight && worldId===entryWorld;
  useEffect(()=>{
    if(collectionEdition&&localWeb){
      const active=case08(started?view?.world_id:preparing?worldId:"");
      document.title=edition11?huntId+" · 主神空间 11":edition10?huntId+" · 主神空间 10":(active?active.id+" · ":"")+(huntEdition?"主神空间 09 · 追猎篇":"主神空间 08")+(solWeb?" · Sol":"");
      const path=active?.path??(edition11?"/cliff":edition10?"/oath":huntEdition&&featured?"/mall":"/");
      if(!started&&location.pathname!==path)history.replaceState(history.state,"",path+location.search+location.hash);
     }else if (localWeb) document.title=(edition07?mallId+" · 主神空间 07":(featured?entryWorld+" · ":"")+"主神空间 v0.17.1")+(solWeb?" · Sol":" · 本地");
  },[featured,entryWorld,worldId,preparing,started,view?.world_id]);
  const ended = !!view?.growth.world_ended;
  const hunt=useHuntPlayback(huntEdition?view:null);
  const presented=huntEdition?hunt.published:view;
  const finished=!!presented?.growth.world_ended;
  const settled=huntEdition&&ended&&!!view&&!awaitingSettlement(view);
  const stopped=huntEdition&&started&&interrupted&&!settled;
  const canLeave=huntEdition?finished&&settled:finished||paused||(!view&&!!syncError);
  // 极速可能在一个镜头期间算完几十轮。仅在这一局刚结束时对齐最终画面，
  // 不触发服务端再走一步，也不打断结算后手动选择的回放。
  useEffect(()=>{
    if(edition07 && localWeb && !solWeb && pace===0 && started && ended) {
      window.dispatchEvent(new Event("mgs-next-round"));
    }
  },[started,ended,pace]);
  // 结算发生时，留在屏幕上的「永久成长」不能当作已点击「返回主神空间」。
  const currentGrowthContext = ended ? "space" : "permanent";
  const growthOpen = growthContext === currentGrowthContext;
  const setGrowthOpen = (open: boolean) => setGrowthContext(open ? currentGrowthContext : null);
  const status=(busy||[syncError,notice].filter(Boolean).join(" · ")).replace(/Engine/g,"游戏");
  useEffect(()=>{
    if(!native){
      if(collectionEdition){setScenarioStatus(edition11?"请从《长夜有崖》的游戏入口打开。":edition10?"请从《誓约之血》的网页入口打开游戏。":huntEdition?"请从追猎篇网页入口打开游戏。":"请从 08 版网页入口打开游戏。");return}
      setScenarios(exercises);setWorldId(exercises[0].world_id);setRosterPreview(practiceRoster);
      setInitialLineup(practiceRoster.map(c=>c.id));setRosterStatus("");setScenarioStatus("");
      return;
    }
    void api.hasAiConfig().then(setHasAI).catch(()=>setHasAI(false));
    if (!localWeb) {
      void api.setObservationDelay(18000).catch(()=>setNotice("此客户端不支持调整回合节奏。"));
      return;
    }
    if(huntEdition)return;
    let mounted = true;
    void api.webStatus().then(status=>{
      if(!mounted) return;
      setPace(status.delay);
      if(status.running) {
        setStarted(true);
        setPreparing(false);
        setPaused(status.paused);
      }
    }).catch(()=>setNotice("未能连接网页版，请检查本机游戏服务。"));
    return ()=>{ mounted=false; };
  },[native]);
  // Recheck the live process and the saved run as one admission decision.
  // Never expose new-game controls while either answer is missing.
  const inspectHunt=useCallback(async(continueLive=false)=>{
    const id=++checkId.current;
    try{
      if(!native)throw new Error("无法连接游戏");
      if(localWeb){
        const status=await api.webStatus();
        if(id!==checkId.current)return;
        if(typeof status?.running!=="boolean")throw new Error("无法确认本局进度");
        setPace(status.delay);
        if(status.running){
          activeHunt.current=true;
          setAccess("resume");setPreparing(false);setDeparture(null);setSheet(null);
          setStarted(true);setPaused(status.paused);setInterrupted(false);setNotice("");
          if(continueLive&&status.paused){
            try{setPaused(await api.setPaused(false))}
            catch{setNotice("本局仍在暂停，请点「继续」。")}
          }
          return "live" as const;
        }
      }
      const info=await api.autosaveInfo("");
      if(id!==checkId.current)return;
      const result=huntAccess(info,huntId,activeHunt.current);
      if(result==="resume"||result==="settled")activeHunt.current=result==="resume";
      setAutoInfo(result==="unavailable"?null:info);
      setAccess(result);
      if(!canEnterHunt(result)){setPreparing(false);setDeparture(null)}
      return result;
    }catch{
      if(id!==checkId.current)return;
      setAccess("unavailable");setPreparing(false);setDeparture(null);
      return "unavailable" as const;
    }
  },[native]);
  useEffect(()=>{
    if(!huntEdition||started)return;
    const check=()=>{void inspectHunt()};
    const restore=(e:PageTransitionEvent)=>{if(e.persisted)check()};
    check();
    window.addEventListener("online",check);
    window.addEventListener("focus",check);
    window.addEventListener("pageshow",restore);
    return ()=>{
      checkId.current++;
      window.removeEventListener("online",check);
      window.removeEventListener("focus",check);
      window.removeEventListener("pageshow",restore);
    };
  },[started,inspectHunt]);
  useEffect(()=>{
    if(huntEdition||!native||(started&&sheet!=="archive"))return;
    let active=true;setAutoInfo(null);setAutoError("");
    const timer=window.setTimeout(()=>{
      void api.autosaveInfo(saveDir.trim()).then(info=>{if(active)setAutoInfo(collectionEdition&&info&&!case08(info.world_id)?null:info)})
        .catch(e=>{if(active)setAutoError("读取自动档失败，请检查存档目录。"+String(e))});
    },120);
    return ()=>{active=false;window.clearTimeout(timer)};
  },[native,started,saveDir,sheet]);
  useEffect(()=>{
    if(!localWeb || !started || ended) return;
    const leave=()=>{ void api.webLeave().catch(()=>{}); };
    const background=()=>{ if(document.hidden) leave(); };
    window.addEventListener("pagehide",leave);
    if(solWeb) {
      document.addEventListener("visibilitychange",background);
      background();
    }
    return ()=>{
      window.removeEventListener("pagehide",leave);
      document.removeEventListener("visibilitychange",background);
    };
  },[started,ended]);
  useEffect(()=>{setWaitingChoice("");if(view?.prompt){setSheet(null);setGrowthOpen(false);setDrawerOpen(false);setFreeConfirm(null);setUpdateOpen(false)}},[view?.prompt?.decision_id]);
  useEffect(()=>{if(ended)setPaused(false)},[ended]);
  useEffect(()=>{
    if(!started||!paused||ended||stopped||view?.prompt||!view){setPowerMode(null);setFreeConfirm(null)}
    if(stopped)setWaitingChoice("");
  },[started,paused,ended,stopped,!!view?.prompt,!!view]);
  useEffect(()=>{if(!notice||notice.includes("失败")||notice.includes("拒绝")||notice.includes("等待首个"))return;
    const timer=window.setTimeout(()=>setNotice(""),5500);return ()=>window.clearTimeout(timer);
  },[notice]);
  const runSessionAction = async (label: string, action: () => Promise<void>) => {
    if (busy) return;
    setBusy(label);
    try {
      await action();
    } finally {
      setBusy("");
    }
  };

  // 600ms 轮询复用在途请求，且仅在 Engine 投影实际变化时触发 React 重渲染；
  // 交互提交后以 force=true 立即拉取最新裁定结果。
  const refresh = useCallback(async (force = false): Promise<void> => {
    if (!force && inFlight.current) return inFlight.current;
    const request = ++revision.current;
    const task = (async () => {
      try {
        const packet = await api.pollSession(force ? null : lastSnapshot.current);
        if (request !== revision.current) return;
        lastSnapshot.current = packet.revision;
        setSyncError(packet.error ? '引擎错误：'+packet.error : "");
        setRunning(packet.running);
        if(huntEdition)setInterrupted(!packet.running);
        if (packet.view) {
          setView(packet.view);
          setNotice(prev => prev === "正在等待首个快照…" ? "" : prev);
        }
        if (packet.outcomes) setOutcomes(packet.outcomes);
        if (packet.progression) setProgressionOutcomes(packet.progression);
        if (localWeb && packet.running) setPaused(packet.paused);
      } catch (e) {
        const error = huntEdition?null:await api.lastError().catch(() => null);
        if (request === revision.current) {
          if(huntEdition)lastSnapshot.current=null;
          setSyncError(huntEdition?"连接中断，正在重连本局。":error ? `引擎错误：${error}` : `暂未读到快照，正在重试：${String(e)}`);
        }
      }
    })();
    inFlight.current = task;
    try {
      await task;
    } finally {
      if (inFlight.current === task) inFlight.current = null;
    }
  }, []);

  useEffect(() => {
    if (!started) return;
    void refresh(true);
    const timer = window.setInterval(() => void refresh(), 600);
    return () => {
      window.clearInterval(timer);
      revision.current++;
      lastSnapshot.current = null;
    };
  }, [started, refresh]);

  // Defer hunt previews until entry is allowed. A reconnect then fetches a fresh
  // roster and scenario list, without reselecting a team on every window focus.
  const loadPreviews=native&&(!huntEdition||canOpen);
  useEffect(() => {
    if (!loadPreviews) return;
    let alive = true;
    void api.rosterPreview()
      .then((list) => {
        if (!alive) return;
        setRosterStatus(list?.length ? "" : "名册为空，无法新开世界。");
        setRosterPreview(list ?? []);
        setInitialLineup((list ?? []).map((c) => c.id));
      })
      .catch((e) => { if (alive) setRosterStatus(huntEdition?"暂时无法获取出战名单。":`名册读取失败：${String(e)}`); });
    return () => {
      alive = false;
    };
  }, [loadPreviews]);

  // D-029：程序启动即扫描 data/worlds/*.json；添加到该文件夹的剧本全部进入下拉。
  useEffect(() => {
    if (!loadPreviews) return;
    let alive = true;
    void api.scenarioPreview()
      .then((list) => {
        if (!alive) return;
        const choices=collectionEdition?worlds08(list??[]):edition07?mallWorlds(list??[]):[...(list??[])].sort((a,b)=>Number(b.world_id==="无光的灯塔")-Number(a.world_id==="无光的灯塔"));
        setScenarioStatus(choices.length?"":collectionEdition?"暂时没有可用的剧本，请稍后刷新。":"data/worlds/ 中没有可读剧本");
        setScenarios(choices);
        setWorldId(prev=>(collectionEdition&&case08(prev))||choices.some(s=>s.world_id===prev)?prev:(choices[0]?.world_id??""));
      })
      .catch((e) => { if (alive) setScenarioStatus(huntEdition?"暂时无法获取剧本。":`剧本读取失败：${String(e)}`); });
    return () => { alive = false; };
  }, [loadPreviews]);

  // D-030：手动存档的只读摘要；读取路径与当前「自动存档目录」同一规则。
  useEffect(() => {
    if (huntEdition||!native) return;
    let alive = true;
    setSlotStatus("读取中…");
    const timer = window.setTimeout(() => {
      void api.manualSlots(saveDir.trim())
        .then((list) => {
          if (!alive) return;
          setManualSlots(list);
          setSlotStatus("");
        })
        .catch((e) => { if (alive) setSlotStatus(`手动槽读取失败：${String(e)}`); });
    }, 150);
    return () => { alive = false; window.clearTimeout(timer); };
  }, [native, saveDir, started, sheet === "archive"]);

  const openJournal=async()=>{
    if(!view||view.prompt||journal)return;
    // Freeze the projection before waiting for the engine; a later poll
    // must not add dialogue which the viewer has not seen yet.
    const events=shown.current?.world===view.world_id?shown.current.events:[];
    const copy={...view,events};
    const resume=!(paused||ended);
    if(resume){
      try{
        if(!await api.setPaused(true)){setNotice("这一步暂时无法暂停，请稍后再查看回顾。");return}
        setPaused(true);
      }catch{setNotice("未能暂停。请稍后再打开回顾。");return}
    }
    setJournal({view:copy,resume});
  };
  const closeJournal=async()=>{
    const resume=journal?.resume;
    setJournal(null);
    if(resume&&!ended&&!stopped&&!view?.prompt&&!(solWeb&&document.hidden)){
      try{setPaused(await api.setPaused(false))}
      catch{setNotice("已保留暂停，点「继续」可以回到现场。")}
    }
  };

  // A short-lived pause gives players time to read the consequences of an intervention.
  // Only a pause taken here is released by cancelling or submitting its form.
  const openPower = async () => {
    if (!view || ended || view.prompt) return;
    if(huntEdition)setNotice("");
    if (paused) { setPowerMode("manual"); return; }
    try {
      const held = await api.setPaused(true);
      if (!held) { setNotice("当前无法暂停，请稍后再试。"); return; }
      setPaused(true);
      setPowerMode("automatic");
      setNotice("");
      await refresh(true);
    } catch (e) {
      setNotice("暂时无法打开干预，请核对当前回合。"+String(e));
      await refresh(true);
    }
  };

  const closePower = async () => {
    setPowerMode(null);
    if (powerMode==="automatic" && paused && !ended && !view?.prompt) {
      const result=await api.setPaused(false);
      setPaused(result);
    }
  };

  const submitCommand = async (command: PlayerCommand) => {
    if(stopped)return;
    if(huntEdition&&command.type==="abort_world"){setNotice(huntRule);return}
    try {
      const result = await api.submitCommand(command);
      if (result.accepted) {
        const resume = powerMode==="automatic";
        setNotice(resume ? "干预已提交，正在等待结果。" : "干预已提交，点顶栏「继续」后生效。");
        try { await closePower(); }
        catch { setNotice("干预已提交，自动继续失败。请点顶栏「继续」。"); }
      } else {
        setNotice("指令未提交。" + result.message);
      }
      await refresh(true);
    } catch (e) {
      setNotice(`提交失败：${String(e)}`);
    }
  };

  const nextWorldStarted = (message: string) => {
    setDeparture(null);
    setGrowthOpen(false);
    setPaused(false);
    setReviewScrollTop(0);
    setNotice(message);
  };

  const vote = async (lineup:string[]) => {
    setBusy("正在等待当前出战队员投票选本…");
    try {
      const chosen = await api.aiSelectNextWorld(lineup);
      openPrologue(chosen, lineup, true);
    } catch (e) {
      setNotice(`AI 选本或启动失败：${String(e)}。请核对当前进度，可单独重试投票或手动选本。`);
    }
  };

  const submitProgressionCommand = async (command: ProgressionCommand | {type:"vote";participant_ids:string[]}) => {
    if (busy) return;
    if(huntEdition&&(!canLeave||command.type==="select_world"||command.type==="vote"))return;
    if (command.type === "select_world" && !departure) {
      openPrologue(command.world_id,command.participant_ids ?? view?.characters
        .filter(c=>c.alive && c.in_lineup!==false).map(c=>c.id) ?? [],true);
      return;
    }
    setBusy("正在提交局间操作…");
    try {
      if (command.type === "vote") {
        await vote(command.participant_ids);
        return;
      }
      const result = await api.submitProgressionCommand(command);
      if (command.type === "select_world" && result.accepted) {
        try {
          await api.startSession({ seed: Number(seed) || 0, save_dir: saveDir.trim(), resume: true });
          nextWorldStarted("已切换剧本，正在进入新世界。");
        } catch (e) {
          setDeparture(null);
          setGrowthOpen(false);
          setNotice(`已选本，但启动失败：${String(e)}。请读取自动档继续。`);
        }
      } else {
        setNotice(result.message);
      }
    } catch (e) {
      setNotice(`成长指令提交失败：${String(e)}`);
    } finally {
      await refresh(true);
      setBusy("");
    }
  };

  // 结算页只读。进入局间主神空间才通知轮回者作决定，随后购物读取他们最新的属性。
  const innateRequest = useRef("");
  const pendingInnate = view?.characters.some(c => c.innate_talent?.pending);
  useEffect(() => {
    if (!growthOpen || !ended || !pendingInnate) {
      innateRequest.current = "";
      return;
    }
    if (!native || practice || busy || running || !view || innateRequest.current === view.world_id) return;
    innateRequest.current = view.world_id;
    void submitProgressionCommand({ type: "resolve_innate_choices" });
  }, [growthOpen, ended, pendingInnate, native, practice, busy, running, view?.world_id]);

  const shoppingRequest = useRef("");
  useEffect(() => {
    if (!growthOpen || !ended || view?.growth.shop_decisions != null) {
      shoppingRequest.current = "";
      return;
    }
    if (!native || practice || busy || running || !view || pendingInnate || shoppingRequest.current === view.world_id) return;
    shoppingRequest.current = view.world_id;
    void submitProgressionCommand({ type: "resolve_shopping" });
  }, [growthOpen, ended, native, practice, busy, running, pendingInnate, view?.world_id, view?.growth.shop_decisions]);

  const submitChoice = async (choice: InterventionChoice) => {
    if (!view?.prompt || waitingChoice || stopped) return;
    setWaitingChoice(view.prompt.decision_id);
    try {
      const result = await api.submitDeathChoice(
        view.prompt.decision_id,
        view.prompt.character_id,
        choice,
      );
      if(!result.accepted)setWaitingChoice("");
      setNotice(result.message);
      await refresh(true);
    } catch (e) {
      setWaitingChoice("");
      setNotice(`决策提交失败：${String(e)}`);
    }
  };

  const beginSession = (message: string) => {
    if(huntEdition){checkId.current++;activeHunt.current=true;setInterrupted(false);setAccess("resume")}
    setDeparture(null);
    revision.current++;
    lastSnapshot.current = null;
    setSyncError("");
    setView(null);
    setReviewScrollTop(0);setSheet(null);setDrawerOpen(false);setGrowthOpen(false);setFreeConfirm(null);
    setStarted(true);
    setPaused(false);
    setNotice(message);
  };

  const startSession = async (resume=false) => {
    if(huntEdition){
      if(started?(!resume||!stopped):(!resume&&!canOpen))return;
      const viewingResult=resume&&!started&&access==="settled";
      const current=await inspectHunt(resume&&!viewingResult);
      if(!current||current==="live")return;
      if(current==="unavailable"||resume&&current==="fresh"){
        setNotice("暂时无法确认原局进度，请重试。");return;
      }
      if((!resume||viewingResult)&&current==="resume"){
        setNotice(edition11?"本局还在进行，请继续原来的小队。":edition10?"委托还没结束，只能继续本局。":"小队还在商场里，只能继续本局。");return;
      }
      if(!resume&&current==="settled"&&!window.confirm("上一局已经结算。开始新一局会替换上次的自动存档，确定开始吗？"))return;
    }
    if (!huntEdition && paused && resume) {
      await loadAutosave();
      return;
    }
    const parsed = resume ? 0 : Number(seed);
    if ((!resume && !seed.trim()) || !Number.isSafeInteger(parsed) || parsed < 0) {
      setNotice("种子必须是 0 到 9007199254740991 之间的整数。");
      return;
    }
    if(collectionEdition&&!resume&&(!ready08(scenario)||departure?.world!==worldId)){
      setNotice("剧本信息已变动，请返回组队后重新选择。");
      return;
    }
    if (!resume && !worldId) {
      setNotice("剧本文件夹里没有可读剧本，请先放入 .json 剧本文件。");
      return;
    }
    if (!resume && rosterPreview.length > 0 && initialLineup.length === 0) {
      setNotice("出战名单至少要选择一名轮回者。");
      return;
    }
    if (!huntEdition&&!resume) {
      let existing:ManualSaveInfo|null;
      try {existing=await api.autosaveInfo(saveDir.trim())}
      catch {setNotice("无法核对自动档。请在设置中检查存档目录，或选择其他目录再试。");return}
      if(collectionEdition&&existing&&!case08(existing.world_id)){
        setNotice("当前自动存档属于其他版本。请检查游戏的存档目录。");return;
      }
      if ((paused||existing)&&!window.confirm("新开局会替换"+(existing?"《"+existing.world_name+"》第 "+existing.round+" 回合的":"暂停中的")+"自动进度。手动存档将保留。确认开始？"))return;
    }
    try {
      await api.startSession({
        seed: parsed,
        save_dir: saveDir.trim(),
        resume,
        world_id: resume ? undefined : worldId,
        participant_ids: resume || rosterPreview.length === 0 ? undefined : initialLineup,
      });
      if(!resume)setSeed(String(1+Math.floor(Math.random()*1_000_000_000)));
      beginSession("正在等待首个快照…");
    } catch (e) {
      if(huntEdition&&await inspectHunt()==="live")return;
      setNotice(`启动失败：${String(e)}`);
    }
  };

  const saveManual = async (manualSlot:number) => {
    if(huntEdition)return;
    const manualInfo=manualSlots[manualSlot-1];
    try {
      if (manualInfo && !window.confirm(`手动槽 ${manualSlot} 已有存档（${manualInfo.world_name} · 第 ${manualInfo.round} 回合），覆盖它吗？`)) return;
      const info = await api.manualSaveSlot(manualSlot);
      setManualSlots((prev) => prev.map((x, i) => (i === manualSlot - 1 ? info : x)));
      setNotice(`已存入手动槽 ${manualSlot}：${info.world_name} · 第 ${info.round} 回合。自动存档不受影响。`);
    } catch (e) {
      setNotice(`主动存档失败：${String(e)}`);
    }
  };

  // 手动槽会替换自动档，先确认所选快照。
  const loadManual = async (manualSlot:number) => {
    if(huntEdition)return;
    const manualInfo=manualSlots[manualSlot-1];
    if (!manualInfo || slotStatus || !window.confirm(`读取槽 ${manualSlot}「${manualInfo.world_name}」第 ${manualInfo.round} 回合将替换当前自动档。确定继续？`)) return;
    try {
      await api.startSession({
        seed: 0,
        save_dir: saveDir.trim(),
        resume: false,
        from_manual: true,
        manual_slot: manualSlot,
      });
      beginSession("已读取手动存档，会话从该存档继续。");
    } catch (e) {
      setNotice(`读取手动存档失败：${String(e)}`);
    }
  };



  const deleteManual = async (manualSlot:number) => {
    if(huntEdition)return;
    const info=manualSlots[manualSlot-1];
    if(!info)return;
    if(!window.confirm(`删除手动槽 ${manualSlot}「${info.world_name}」第 ${info.round} 回合的存档吗？删除后不能恢复，自动存档不受影响。`))return;
    await runSessionAction("正在删除手动存档…",async()=>{
      try{
        await api.deleteManualSlot(manualSlot,saveDir.trim());
        setManualSlots(prev=>prev.map((x,i)=>i===manualSlot-1?null:x));
        setNotice(`已删除手动槽 ${manualSlot}。自动存档不受影响。`);
      }catch(e){setNotice(`删除手动存档失败：${String(e)}`);}
    });
  };

  const deleteAuto = async () => {
    if(huntEdition||started)return;
    if(!autoInfo&&!autoError)return;
    const which=autoInfo?`「${autoInfo.world_name}」第 ${autoInfo.round} 回合`:"（当前自动档无法读取）";
    if(!window.confirm(`删除自动存档${which}吗？手动槽和角色配置不受影响，删除后不能恢复。`))return;
    await runSessionAction("正在删除自动存档…",async()=>{
      try{
        await api.deleteAutosave(saveDir.trim());
        setAutoInfo(null);setAutoError("");
        setNotice("已删除自动存档。手动槽和角色配置未改动。");
      }catch(e){setNotice(`删除自动存档失败：${String(e)}`);}
    });
  };

  const togglePause = async () => {
    try {
      const next = await api.setPaused(!paused);
      setPaused(next);
      setNotice(huntEdition?"":next ? "已请求暂停：当前回合边界停下，之后可手动存档或读档。" : "已继续运行。");
    } catch (e) {
      setNotice(`暂停操作失败：${String(e)}`);
    }
  };

  const loadAutosave = async () => {
    if(huntEdition)return;
    try {
      await api.reloadAutosave();
      beginSession("已重新读取自动存档，从暂停前的进度继续。");
    } catch (e) {
      setNotice(`读取自动存档失败：${String(e)}`);
    }
  };

  const goHome = () => {
    if(huntEdition){
      if(!canLeave)return;
      activeHunt.current=false;setAccess("checking");setAutoInfo(null);setInterrupted(false);
    }
    if (solWeb && !paused && !ended && !view) void api.webLeave().catch(()=>{});
    if (!paused && !ended && view) {
      setNotice("先点暂停，再回主界面。");
      return;
    }
    setStarted(false);
    setPreparing(false);
    setSpotlight(false);
    setView(null);
    setOutcomes([]);
    setProgressionOutcomes([]);
    setSyncError("");
    setSheet(null);setGrowthOpen(false);setDrawerOpen(false);
    setNotice(ended ? (huntEdition?"本局已结束。可以重新组队开局。":collectionEdition?"本局已结束。选一张封面就能重新组队。":"本局已结算，可读自动档返回局间。") : paused ? "当前会话已请求暂停。" : "尚未读到快照，请检查存档与引擎状态。");
  };

  const resumePaused = async () => {
    try {
      await api.setPaused(false);
      setPaused(false);
      setStarted(true);
      setNotice("继续当前会话。");
      await refresh(true);
    } catch (e) {
      setNotice(`继续失败：${String(e)}`);
    }
  };

  const restartRun = async () => {
    if(huntEdition)return;
    if (!window.confirm("重头开始会清空当前自动存档并回到选人界面（手动存档保留），确定吗？")) return;
    try {
      await api.resetForNewGame();
      setInitialLineup(rosterPreview.map((c) => c.id));
      setSyncError("");
      setSeed(String(1+Math.floor(Math.random()*1_000_000_000)));
      setWorldId(scenarios[0]?.world_id ?? "");
      setSheet(null);setGrowthOpen(false);setDrawerOpen(false);
      setStarted(false);
      setPreparing(true);
      setPaused(false);
      setView(null);
      setOutcomes([]);
      setProgressionOutcomes([]);
      setNotice("已重头开始：请重新选择出战名单和起始世界。");
    } catch (e) {
      setNotice(`重头开始失败：${String(e)}`);
    }
  };

  const handleFreeText = (text: string) => {
    const parsed = parseFreeCommand(text);
    if (!parsed.ok) {
      setNotice(parsed.message);
      return;
    }
    if(huntEdition&&parsed.command.type==="abort_world"){setNotice(huntRule);return}
    const kind=parsed.command.type==="reward"?"reward_"+parsed.command.reward:parsed.command.type;
    const entry=view?.intervention_entries.find(item=>item.kind===kind);
    if(!entry?.enabled){setNotice("这项操作当前不可用。");return}
    setFreeConfirm({command:parsed.command,label:entry.label,detail:text.trim()+"。生效后消耗 "+entry.price+" 神力和 1 次干预。"});
  };
  const closeSheet=()=>setSheet(null);
  const beginGuide=()=>{closeSheet();setPractice("guided")};
  const finishGuide=()=>{
    setPreparing(true);
    setLearned(true);
    try{localStorage.setItem("mgs_tutorial_complete_v1","yes")}catch{/* Optional preference only. */}
    setPractice(null);
    setNotice(native?"教程完成。选好小队后点「进入序章」，读完再点「开始行动」。":"教程完成。选择任意剧本，点「自由演练」再试一次。");
  };
  const changePace=async (value:number)=>{
    try{await api.setObservationDelay(value);setPace(value)}
    catch{setNotice("调整节奏失败，请稍后重试。")}
  };
  const pacing=<select aria-label="回合节奏" value={pace} onChange={e=>void changePace(Number(e.target.value))}>
    <option value={18000}>慢读 · 18 秒起</option><option value={12000}>标准 · 12 秒起</option><option value={6500}>紧凑 · 6.5 秒起</option>
    <option value={2500}>快速 · 2.5 秒</option><option value={0}>极速 · 不等待</option>
  </select>;
  const noticeEl=status?<div className={"session-status "+(syncError||/失败|拒绝|不足|无法/.test(status)?"error":"")} role="status">
    <span>{status}</span>{!busy&&!syncError&&<button className="link" aria-label="关闭提示" onClick={()=>setNotice("")}><Icon name="close" size={16}/></button>}
  </div>:null;
  const showSettings=()=>setSheet("settings");
  const showArchive=()=>{if(!huntEdition){setNotice("");setSheet("archive")}};
  const otherEdition=(slot:ManualSaveInfo|null)=>collectionEdition&&!!slot&&!case08(slot.world_id);
  const describeSlot=(slot:ManualSaveInfo|null)=>otherEdition(slot)?"其他版本的存档":slot?slot.world_name+" · 第 "+slot.round+" 回合 · "+phaseLabel(slot.phase):"空";
  const reconnect=()=>void runSessionAction("正在重连本局…",()=>startSession(true));
  const huntContinue=access==="resume"||access==="settled"?()=>void runSessionAction(
    access==="resume"?"正在继续本局…":"正在打开上次结算…",()=>startSession(true)):undefined;
  if(!huntEdition&&practice)return <Practice guided={practice==="guided"} worldId={worldId} ids={initialLineup} native={native} onExit={()=>setPractice(null)} onFinish={finishGuide}/>;
  return (
    <div className={"app "+(started?"playing":"at-home")+(edition11?" hunt-edition cliff-edition":edition10?" hunt-edition oath-edition":huntEdition?" hunt-edition":"")}>
      {!started&&(!preparing||!canOpen)?<MainMenu native={native} solWeb={solWeb} scenarioCount={scenarios.length} localWeb={localWeb} learned={learned} busy={!!busy} hasAI={hasAI}
        access={access} onRetry={()=>{setAccess("checking");void inspectHunt()}}
        roster={rosterPreview} onEnter={(id,ids)=>{
          if(!canOpen)return;
          setWorldId(id);setPreparing(true);setInitialLineup(ids);openPrologue(id,ids);
        }}
        worlds={scenarios} status={huntEdition?scenarioStatus||rosterStatus:scenarioStatus} onPick={id=>{if(!canOpen)return;setWorldId(id);setNotice("");setPreparing(true)}}
        onTalents={()=>setSheet("talents")} autosave={autoInfo} onLearn={beginGuide} onPrepare={()=>{if(canOpen){setNotice("");setPreparing(true)}}}
        onContinue={huntEdition?huntContinue:paused?()=>void runSessionAction("正在继续游戏…",resumePaused):
          autoInfo?()=>void runSessionAction("正在读取自动存档…",()=>startSession(true)):undefined}
        onArchive={showArchive} onSettings={showSettings} onCheckUpdate={()=>{closeSheet();setUpdateOpen(true);void updater.checkForUpdate()}} onHelp={()=>setSheet("handbook")} notice={noticeEl}/>:
        !started?<Lobby native={native} solWeb={solWeb} learned={learned} busy={!!busy} hasAI={hasAI}
        onTalents={()=>setSheet("talents")} onMenu={()=>{setSpotlight(false);setPreparing(false);setNotice("")}}
        worlds={scenarios} world={scenario} setWorld={setWorldId} roster={rosterPreview}
        selected={initialLineup} setSelected={setInitialLineup}
        loading={scenarioStatus||rosterStatus} error={[scenarioStatus,rosterStatus].filter(t=>t&&!t.includes("正在")).join(" · ")}
        onHelp={()=>setSheet("handbook")} onSettings={showSettings} onArchive={showArchive}
        onLearn={beginGuide} onStart={()=>native?openPrologue(worldId,initialLineup):setPractice("free")}
        onResume={huntEdition?undefined:paused&&(!collectionEdition||autoInfo?.world_id===worldId)?()=>void runSessionAction("正在继续游戏…",resumePaused):
          (edition07&&autoInfo?.world_id===mallId)||(collectionEdition&&!!autoInfo&&autoInfo.world_id===worldId)?()=>void runSessionAction("正在读取自动存档…",()=>startSession(true)):undefined} notice={noticeEl}/>:<>
        <header className="masthead session-head">
          <Brand/>
          <div className="session-caption">{finished?(huntEdition&&!settled?"正在结算":"结算完毕"):paused?"已请求暂停":huntEdition&&view&&!presented?"小队已入场":solWeb?<SolStatus view={presented}/>:hasAI?"AI 自主行动":"本地剧本"}{presented&&<span>第 {presented.round} 回合</span>}</div>
          {stopped?<button className="primary hunt-reconnect" disabled={!!busy} onClick={reconnect}>继续本局</button>:
          view&&!finished&&<div className="head-tools run-controls">
              {pacing}
              {!huntEdition && !paused && !view.prompt && pace>0 && <button className="secondary next-beat" title="看完了，直接推进下一回合" aria-label="下一回合"
                disabled={!!busy||view.phase!=="round_end"} onClick={()=>void runSessionAction("正在进入下一回合…",async()=>{
                  window.dispatchEvent(new Event("mgs-next-round"));
                  await api.skipPlayback().catch(e=>setNotice(String(e)));
                })}><Icon name="next"/><span>下一回合</span></button>}
              <button className={paused?"primary":"secondary"} disabled={!!busy} onClick={()=>void runSessionAction("正在切换暂停状态…",togglePause)}>
                <Icon name={paused?"play":"pause"}/>{paused?"继续":"暂停"}
              </button>
          </div>}
          <div className="head-tools">
            <button onClick={()=>setSheet("handbook")}><Icon name="book"/>玩法手册</button>
            {!huntEdition&&<button onClick={showArchive}><Icon name="archive"/>存档管理</button>}
            <button className="session-menu" onClick={showSettings}><Icon name="menu"/>菜单</button>
            {canLeave&&<button disabled={!!busy} onClick={goHome}><Icon name="home"/>{huntEdition?"回主菜单":"返回大厅"}</button>}
          </div>
        </header>
        {noticeEl}
        {stopped&&<p className="hunt-disconnected" role="status">连接中断，点「继续本局」接回原来的小队。</p>}
        {!view?<div className="empty loading">{huntEdition?(stopped?"本局尚未结束。":syncError?"正在重连本局。":edition11?"正在接入病房…":edition10?"正在接入布里斯班的现场…":"正在接入商场现场…"):syncError?"暂时无法显示世界，可通过菜单返回大厅。":solWeb?"正在启动角色：已配 API 的使用各自模型，未配者走本地。":"小队正在进入世界，稍后会自动显示第一回合。"}
          {!huntEdition&&<button className="link" onClick={goHome}>返回大厅</button>}</div>:
        <SessionBoard key={view.world_id} view={view} camera={hunt.camera} published={hunt.published} place={hunt.place} feedback={syncError||notice} paused={paused||stopped} outcomes={outcomes} busy={!!busy||stopped}
          onRecap={()=>void runSessionAction("正在翻开回顾…",openJournal)}
          onReview={()=>setDrawerOpen(true)} onGrowth={()=>{setNotice("");setGrowthOpen(true)}}
          powerMode={stopped?null:powerMode} onOpenPower={()=>void runSessionAction("正在暂停以便干预…",openPower)}
          onClosePower={()=>void runSessionAction("正在收起干预…",async()=>{
            try { await closePower(); } catch {setNotice("自动继续失败，请点顶栏「继续」。")}
          })}
          onCommand={cmd=>void runSessionAction("正在提交干预…",()=>submitCommand(cmd))} onFreeText={handleFreeText}/>}
      </>}
      {started&&journal&&view?.world_id===journal.view.world_id&&!view?.prompt&&<StoryLedger view={journal.view}
        resume={journal.resume&&!ended} onClose={()=>void runSessionAction("正在回到现场…",closeJournal)}/>}
      {sheet==="talents"&&<TalentCodex onClose={closeSheet}/>}
      {canOpen&&departure && <Prologue worldId={departure.world} solWeb={solWeb} hasAI={hasAI} busy={!!busy} error={busy?"":notice}
        members={departure.ids.flatMap(id=>{
          const card=(departure.next?view?.characters:rosterPreview)?.find(c=>c.id===id);
          return card?[{id,name:card.name,motivation:card.motivation}]:[];
        })}
        onBack={()=>{setDeparture(null);setNotice("")}}
        onStart={()=>{
          setNotice("");
          return departure.next
            ? submitProgressionCommand({type:"select_world",world_id:departure.world,participant_ids:departure.ids})
            : runSessionAction("正在进入世界…",()=>startSession());
        }}/>}
      {sheet==="handbook"&&<Handbook native={native} onClose={closeSheet} onLearn={started||edition07||collectionEdition?undefined:beginGuide}/>}
      {!huntEdition&&sheet==="archive"&&<Dialog title="存档管理" className="save-panel" onClose={closeSheet}>
        <p className="muted">{solWeb&&"读档会继续调用已配置的 API。"}{readyToRead?"读取手动存档会替换当前自动进度，原手动档仍保留。":"正在游戏中。可随时另存，先暂停游戏再读档。"}</p>
        {noticeEl}
        <div className="slot-row auto-slot"><div><b>自动存档</b><small>{autoError||(autoInfo?describeSlot(autoInfo):"未找到自动存档")}</small></div>
          <button className="secondary" disabled={!autoInfo||!!busy||!readyToRead}
            onClick={()=>void runSessionAction("正在读取自动存档…",()=>started?loadAutosave():startSession(true))}>读取自动档</button>
          {(autoInfo||autoError)&&<button className="secondary" disabled={!!busy||started} onClick={()=>void deleteAuto()} aria-label="删除自动存档">删除</button>}
        </div>
        {slotStatus&&<p role="status" className="muted">{slotStatus}</p>}
        {!slotStatus&&manualSlots.map((slot,i)=>
          <div key={i} className="slot-row">
            <div><b>手动槽 {i+1}</b><small>{describeSlot(slot)}</small></div>
            {view&&<button className="secondary" disabled={!!busy||otherEdition(slot)} onClick={()=>void runSessionAction("正在保存…",()=>saveManual(i+1))} aria-label={"保存到手动槽 "+(i+1)}>{slot?"覆盖":"保存"}</button>}
            <button className="secondary" disabled={!!busy||!slot||otherEdition(slot)||!readyToRead} onClick={()=>void runSessionAction("正在读档…",()=>loadManual(i+1))} aria-label={"读取手动槽 "+(i+1)}>读取</button>
            {slot&&<button className="secondary" disabled={!!busy} onClick={()=>void deleteManual(i+1)} aria-label={"删除手动槽 "+(i+1)}>删除</button>}
          </div>)}
        {started&&!readyToRead&&<button className="primary full" disabled={!!busy} onClick={()=>void runSessionAction("正在请求暂停…",togglePause)}>暂停后读档</button>}
      </Dialog>}
      {sheet==="settings"&&<Dialog title={started?"游戏菜单":"游戏设置"} onClose={closeSheet} className="settings-panel">
        {noticeEl}
        <div className="setting"><b>回合节奏</b>{pacing}</div>
        <p className="muted">慢读、标准和紧凑会等当前字幕播完。快速和极速可跳过演出。免死倒计时不受影响。</p>
        {huntEdition&&!canOpen?<div className="form">
          <p className="muted">{canLeave?"本局已结束，可以回到主菜单。":edition11?"游戏会自动保存。暂停或关闭页面后，可以继续本局。":huntRule}</p>
          <button className="secondary full" onClick={()=>setSheet("handbook")}><Icon name="book"/>玩法手册</button>
          {started&&view&&<div className="setting"><b>当前进度</b><span>{presented?describeSlot(presented):"正在入场"}</span></div>}
          {canLeave?<button className="secondary full" disabled={!!busy} onClick={goHome}><Icon name="home"/>回主菜单</button>:
           stopped?<button className="primary full" disabled={!!busy} onClick={reconnect}>继续本局</button>:
           started&&view&&!ended&&<button className="secondary full" disabled={!!busy} onClick={()=>
             void runSessionAction("正在切换暂停状态…",async()=>{await togglePause();closeSheet()})}>
             <Icon name={paused?"play":"pause"}/>{paused?"继续本局":"暂停游戏"}</button>}
        </div>:!started?<div className="form">
          <div className="seed-picker"><label>世界种子<input inputMode="numeric" value={seed} onChange={e=>setSeed(e.target.value)}/></label>
            <button className="secondary" onClick={()=>setSeed(String(1+Math.floor(Math.random()*1_000_000_000)))}>随机</button></div>
          <small className="muted">{collectionEdition?"世界种子会影响开局。即使种子相同，人物也可能作出不同的选择。":edition07?"相同种子保留同一宗案情。人物可以重新做决定，经过和结局可能不同。":"种子决定骰子和场外异象。填回原来的数值可以复测相同局面。"}</small>
          {huntEdition?<small className="muted">{edition11?"进度会自动保存。暂停后可以关闭页面，下次接着玩。":huntRule}</small>:localWeb?<small className="muted">网页版使用独立的本机存档，刷新页面后可继续，桌面版进度不受影响。</small>:<>
          <label>存档目录<input disabled={paused} placeholder="留空使用默认存档目录" value={saveDir}
            onChange={e=>{setSlotStatus("正在读取…");setSaveDir(e.target.value)}}/></label>
          <small className="muted">第一次玩可以保留默认设置。改变目录会同时切换自动档和手动档。</small></>}
        </div>:<>
          <div className="setting"><b>当前进度</b><span>{view?describeSlot(view):"正在载入"}</span></div>
          {view&&!ended&&!paused?<button className="secondary full" disabled={!!busy} onClick={()=>void runSessionAction("正在请求暂停…",togglePause)}>暂停游戏</button>:
          <button className="secondary full" disabled={!!busy} onClick={goHome}><Icon name="home"/>返回大厅</button>}
          {view&&<details className="advanced"><summary>重新开局</summary>
            <p className="muted">清除本局自动进度，保留手动存档。想保留这局请先手动保存。</p>
            <button className="danger-btn secondary" disabled={!!busy} onClick={()=>void runSessionAction("正在重置…",restartRun)}>重头开始</button>
          </details>}
        </>}
        <div className="modal-actions">{localWeb&&!isTauri()?<span className="muted">本机网页版 · 独立存档</span>:<button className="link" onClick={()=>{closeSheet();setUpdateOpen(true);void updater.checkForUpdate()}}>检查更新</button>}<button className="primary" onClick={closeSheet}>完成</button></div>
      </Dialog>}
      {view?.prompt&&!stopped&&!hunt.pending&&<DeathOverrideModal view={view} disabled={!!waitingChoice} onSubmit={choice=>void submitChoice(choice)}/>}
      <ReviewDrawer
        view={presented}
        open={drawerOpen}
        filter={reviewFilter}
        onFilter={setReviewFilter}
        onClose={() => setDrawerOpen(false)}
        scrollTop={reviewScrollTop}
        onScrollChange={setReviewScrollTop}
      />

      {growthOpen&&<GrowthPanel
        paceControls={<label>回合节奏{pacing}{pace===0&&<small className="pace-warning">极速会跳过回合间的阅读时间。</small>}</label>}
        hasAI={hasAI} view={view}
        outcomes={progressionOutcomes}
        scenarios={scenarios}
        key={view?.world_id}
        busy={!!busy}
        notice={status}
        open={growthOpen}
        onClose={() => setGrowthOpen(false)}
        onMenu={!huntEdition||canLeave?goHome:undefined}
        onSubmit={(cmd) => void submitProgressionCommand(cmd)}
      />}

      <UpdatePanel
        state={updater.state}
        open={updateOpen}
        onClose={() => setUpdateOpen(false)}
        onCheck={() => void updater.checkForUpdate()}
        onDownload={() => void updater.downloadUpdate()}
        onInstall={() => void updater.installUpdate()}
      />

      {freeConfirm && !stopped && (
        <Dialog title={"确认指令 · "+freeConfirm.label} onClose={()=>setFreeConfirm(null)}>
          <p className="dialog-lead">{freeConfirm.detail}</p>
          <p className="muted">{powerMode==="automatic"?"指令提交后自动继续游戏。":"手动暂停中，请在提交后点「继续」。"}</p>
          <div className="modal-actions">
            <button className="secondary" onClick={()=>setFreeConfirm(null)}>取消</button>
            <button className="primary" disabled={!!busy} onClick={()=>{
              const cmd=freeConfirm.command;
              setFreeConfirm(null);
              void runSessionAction("正在提交干预…",()=>submitCommand(cmd.type==="reward"?{...cmd,confirmed:true}:cmd));
            }}>确认执行</button>
          </div>
        </Dialog>
      )}
    </div>
  );
}
