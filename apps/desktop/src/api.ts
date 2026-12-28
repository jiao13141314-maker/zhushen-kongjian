import { invoke } from "@tauri-apps/api/core";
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

// 所有写操作只提交意图给 Engine；UI 不持有规则、不缓存推断值。
export const api = {
  startSession: (options: StartOptions) => invoke<void>("start_session", { options }),
  scenarioPreview: () => invoke<ScenarioOption[]>("scenario_preview"),
  manualSaveInfo: (saveDir?: string) =>
    invoke<ManualSaveInfo | null>("manual_save_info", {
      saveDir: saveDir && saveDir.trim() ? saveDir.trim() : null,
    }),
  manualSave: () => invoke<ManualSaveInfo>("manual_save"),
  manualSlots: (saveDir?: string) =>
    invoke<Array<ManualSaveInfo | null>>("manual_slots", {
      saveDir: saveDir && saveDir.trim() ? saveDir.trim() : null,
    }),
  manualSaveSlot: (slot: number) => invoke<ManualSaveInfo>("manual_save_slot", { slot }),
  aiSelectNextWorld: () => invoke<string>("ai_select_next_world"),
  setPaused: (paused: boolean) => invoke<boolean>("set_paused", { paused }),
  reloadAutosave: () => invoke<void>("reload_autosave"),
  resetForNewGame: () => invoke<void>("reset_for_new_game"),
  rosterPreview: (seed?: number) =>
    invoke<RosterPreview[]>("roster_preview", { seed: seed ?? null }),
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
