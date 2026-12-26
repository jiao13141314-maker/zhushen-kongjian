// 与 apps/engine 的 serde 输出严格对齐；UI 不缓存推断值，也不直接修改状态。

export interface EventEntry {
  event_id: string;
  timestamp: string;
  event_type: string;
  actor_id: string | null;
  target_id: string | null;
  payload: Record<string, unknown>;
  visibility: "public" | "private" | "main_god_only";
  source: string;
  round_id: number;
  correlation_id: string;
  parent_event_id: string | null;
  save_seq: number;
}

export interface InterventionEntryView {
  kind: string;
  label: string;
  price: number;
  remaining_quota: number;
  enabled: boolean;
  consequence: string;
}

export interface InterventionPromptView {
  decision_id: string;
  character_id: string;
  character_name: string;
  remaining_seconds: number;
  queue_position: number;
  queue_size: number;
}

export interface CharacterView {
  id: string;
  name: string;
  alive: boolean;
  hp: number;
  max_hp: number;
  scene_id: string;
  attributes: Record<string, number>;
  skills: Record<string, number>;
  equipment: string[];
  motivation: string;
  personality: string;
  boundaries: string[];
  memories: unknown[];
  relationships: Record<string, unknown>;
  cognition: unknown[];
  current_goal: string;
}

export interface UiView {
  world_id: string;
  world_name: string;
  round: number;
  max_rounds: number;
  phase: string;
  scene_id: string;
  scene_name: string;
  visible_information: string[];
  characters: CharacterView[];
  treasury: {
    vault_balance: number;
    run_available: number;
    run_spent: number;
  };
  interventions_used: number;
  interventions_remaining: number;
  death_override_used: number;
  death_override_remaining: number;
  intervention_entries: InterventionEntryView[];
  prompt: InterventionPromptView | null;
  world_ended: Record<string, unknown> | null;
  events: EventEntry[];
  save_seq: number;
}

export type RewardKind = "attribute_plus1" | "skill_plus1" | "bloodline";

export type PlayerCommand =
  | { type: "air_drop"; item_id: string; target_character_id?: string | null }
  | { type: "rewrite_fact"; scene_id: string; fact_id: string; new_value: unknown }
  | { type: "reroll"; character_id: string; action_id: string; check_id: string }
  | { type: "reward"; character_id: string; reward: RewardKind; confirmed: boolean }
  | { type: "abort_world"; reason: string };

export interface CommandOutcome {
  status: "Applied" | "ConfirmationRequired" | "Rejected";
  price: number | null;
  message: string;
  event_id: string | null;
}

export interface SubmitOutcome {
  accepted: boolean;
  message: string;
}

export interface StartOptions {
  seed: number;
  save_dir: string;
  resume: boolean;
}

export type InterventionChoice = "intervene" | "decline";
