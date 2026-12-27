import { invoke } from "@tauri-apps/api/core";
import type {
  CommandOutcome,
  InterventionChoice,
  PlayerCommand,
  ProgressionCommand,
  ProgressionOutcome,
  RosterPreview,
  StartOptions,
  SubmitOutcome,
  UiView,
} from "./types";

// 所有写操作只提交意图给 Engine；UI 不持有规则、不缓存推断值。
export const api = {
  startSession: (options: StartOptions) => invoke<void>("start_session", { options }),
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
