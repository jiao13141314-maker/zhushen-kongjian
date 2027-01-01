import { invoke as tauriInvoke } from "@tauri-apps/api/core";
import type {
  CommandOutcome,
  InterventionChoice,
  ManualSaveInfo,
  PlayerCommand,
  ProgressionCommand,
  ProgressionOutcome,
  RosterPreview,
  ScenarioOption,
  StartOptions,
  SubmitOutcome,
  UiView,
} from "./types";

export const localWeb = typeof document !== "undefined" &&
  document.querySelector('meta[name="mgs-platform"]')?.getAttribute("content") === "local-web";

export const solWeb = localWeb &&
  document.querySelector('meta[name="mgs-roles"]')?.getAttribute("content") === "codex-sol";

async function invoke<T>(method:string, args?:Record<string,unknown>):Promise<T> {
  if (!localWeb) return tauriInvoke<T>(method, args);
  let response: Response;
  try {
    response = await fetch("/api/session", {
      method: "POST", headers: {"Content-Type": "application/json"},
      body: JSON.stringify({method, args:args??{}}), cache: "no-store",
      keepalive: method === "web_leave",
    });
  } catch {
    throw new Error("暂时连不上本机游戏服务，恢复连接后可继续自动档。");
  }
  if (!response.ok) throw new Error("当前连接暂不可用，请重新打开游戏页面。");
  const packet = await response.json();
  if (packet.error) throw new Error(packet.error);
  return packet.result as T;
}

export interface SessionPoll {
  revision: number;
  view: UiView | null;
  outcomes: CommandOutcome[] | null;
  progression: ProgressionOutcome[] | null;
  running: boolean;
  paused: boolean;
  error: string | null;
}

// 所有写操作只提交意图给 Engine；UI 不持有规则、不缓存推断值。
export const api = {
  pollSession: (known:number|null) => invoke<SessionPoll>("poll_session", {known}),
  webStatus: () => invoke<{running:boolean; paused:boolean; delay:number}>("web_status"),
  webLeave: () => invoke<void>("web_leave"),
  playbackBusy: (busy:boolean) => invoke<void>("set_playback_busy", {busy}),
  skipPlayback: () => invoke<void>("skip_playback"),
  readCaption: async (speaker:string,text:string,signal:AbortSignal) => {
    if(localWeb){
      const response=await fetch("/api/voice",{
        method:"POST",headers:{"Content-Type":"application/json"},
        body:JSON.stringify({speaker,text}),cache:"no-store",signal
      });
      if(!response.ok)throw new Error("设备朗读不可用");
      return response.blob();
    }
    if(!isTauri())throw new Error("使用浏览器本机语音");
    const wave=await tauriInvoke<ArrayBuffer>("read_caption",{line:{speaker,text}});
    return new Blob([wave],{type:"audio/wav"});
  },
  startSession: (options: StartOptions) => invoke<void>("start_session", solWeb?{options,allowSol:true}:{options}),
  scenarioPreview: () => invoke<ScenarioOption[]>("scenario_preview"),
  autosaveInfo: (saveDir: string) => invoke<ManualSaveInfo | null>("autosave_info", {saveDir}),
  hasAiConfig: () => invoke<boolean>("has_ai_config"),
  setObservationDelay: (delayMs: number) => invoke<void>("set_observation_delay", {delayMs}),
  manualSaveInfo: (saveDir?: string) =>
    invoke<ManualSaveInfo | null>("manual_save_info", {
      saveDir: saveDir && saveDir.trim() ? saveDir.trim() : null,
    }),
  manualSave: () => invoke<ManualSaveInfo>("manual_save"),
  manualSlots: (saveDir?: string) =>
    invoke<Array<ManualSaveInfo | null>>("manual_slots", {
      saveDir: saveDir?.trim() ?? null,
    }),
  manualSaveSlot: (slot: number) => invoke<ManualSaveInfo>("manual_save_slot", { slot }),
  deleteManualSlot: (slot:number, saveDir?:string) => invoke<void>("delete_manual_slot", {slot, saveDir:saveDir?.trim()??null}),
  deleteAutosave: (saveDir?:string) => invoke<void>("delete_autosave", {saveDir:saveDir?.trim()??null}),
  aiSelectNextWorld: (participantIds:string[]) => invoke<string>("ai_select_next_world", {participantIds}),
  setPaused: (paused: boolean) => invoke<boolean>("set_paused", { paused }),
  reloadAutosave: () => invoke<void>("reload_autosave"),
  resetForNewGame: () => invoke<void>("reset_for_new_game"),
  rosterPreview: () => invoke<RosterPreview[]>("roster_preview"),
  uiView: () => invoke<UiView>("ui_view"),
  submitCommand: (command: PlayerCommand) =>
    invoke<SubmitOutcome>("submit_command", { command }),
  submitDeathChoice: (
    decisionId: string,
    characterId: string,
    choice: InterventionChoice,
  ) =>
    invoke<SubmitOutcome>("submit_death_choice", {
      decisionId,
      characterId,
      choice,
    }),
  submitProgressionCommand: (command: ProgressionCommand) =>
    invoke<SubmitOutcome>("submit_progression_command", { command }),
  recentOutcomes: () => invoke<CommandOutcome[]>("recent_outcomes"),
  recentProgressionOutcomes: () => invoke<ProgressionOutcome[]>("recent_progression_outcomes"),
  lastError: () => invoke<string | null>("last_error"),
  saveRemainingClock: () => invoke<void>("save_remaining_clock"),
};

export function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}
