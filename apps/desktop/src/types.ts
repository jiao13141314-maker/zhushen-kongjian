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

export interface BoundaryView {
  boundary_id?: string;
  forbidden_action?: string;
  severity?: string;
  trigger?: string;
  exception?: string | null;
}

export interface EquipmentView {
  id?: string;
  name?: string;
  modifier?: number;
  applicable_actions?: string[];
  damage_bonus?: number;
  armor_bonus?: number;
}

export interface CharacterCombatView {
  attack: number;
  defense: number;
  initiative: number;
  attack_skill_level: number;
  damage_bonus: number;
  armor_bonus: number;
  check_bonus: number;
}

export type InnateRank = "D" | "C" | "B" | "A" | "S";

export interface InbornTalentView {
  talent_id: string;
  name: string;
  description: string;
  motto: string;
  history?: { round: number; action: string; before: number; after: number;
    difficulty_target: number; turned_failure: boolean }[];
}

export interface InnateStageView {
  rank: InnateRank;
  name: string;
  description: string;
  cost: number;
  required_clears: number;
  checks?: number;
  heals?: number;
  guards?: number;
  whispers?: number;
}

export interface InnateDecisionView {
  choice: "promote" | "train" | "reinforce" | "reserve";
  talent_id?: string | null;
  reason: string;
  effect: string;
  spent: number;
  before: number;
  after: number;
  rank_before: InnateRank;
  rank_after: InnateRank;
}

export interface InnateTalentView {
  talent_id: string;
  whispers?: number;
  rank?: InnateRank;
  marks?: number;
  clears?: number;
  earned?: number;
  path?: InnateStageView[];
  next?: InnateStageView | null;
  can_promote?: boolean;
  blocker?: string;
  pending?: boolean;
  decision?: InnateDecisionView | null;
  name: string;
  description: string;
  motto: string;
  status?: string;
  history?: {
    round: number;
    name?: string;
    rank?: InnateRank;
    effect?: "check" | "heal" | "guard" | "attack" | "armor";
    scene: string;
    action: string;
    target: string;
    amount: number;
    before: number;
    after: number;
    difficulty_target: number | null;
    heal: boolean;
    turned_failure: boolean;
  }[];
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
  equipment: EquipmentView[];
  motivation: string;
  personality: string;
  boundaries: BoundaryView[];
  memories: unknown[];
  relationships: Record<string, unknown>;
  cognition: unknown[];
  current_goal: string;
  /** 只属于该轮回者的个人点数：AI 自己的钱，和主神的神力分开。 */
  personal_points?: number;
  /** 是否在本局出战名单里；false = 在候选池待命。 */
  in_lineup?: boolean;
  bloodline?: string | null;
  bloodline_name?: string | null;
  personal_talents?: string[];
  personal_talent_names?: string[];
  personal_talent_views?: InnateTalentView[];
  inborn_talent?: InbornTalentView | null;
  innate_talent?: InnateTalentView | null;
  combat?: CharacterCombatView;
}

export interface ShopItemView {
  item_id: string;
  name: string;
  kind: "equipment" | "consumable" | "bloodline" | "talent" | "training";
  price: number;
  description: string;
  grade?: string;
  modifier: number;
  applicable_actions: string[];
  max_hp_bonus: number;
  damage_bonus?: number;
  armor_bonus?: number;
  check_bonus?: number;
  attribute: string;
  keywords: string[];
}

export interface EnemyView {
  enemy_id: string;
  name: string;
  description: string;
  scene_id: string;
  hp: number;
  max_hp: number;
  attack: number;
  defense: number;
}

// P8 永久成长只读投影：与 apps/engine/src/growth_view.rs 严格对齐。
export interface UpgradeView {
  ready: boolean;
  blockers: string[];
  cost: number;
  next_level: number;
  title: string;
  unlock: string;
  character_slots: number;
}

export interface TalentView {
  talent_id: string;
  name: string;
  trigger: string;
  effect: Record<string, unknown>;
  limit: string;
  min_space_level: number;
  holder: string | null;
}

export interface MemoryBodyView {
  memory_id: string;
  character_id: string;
  character_name: string;
  world_id: string;
  round: number;
  attributes: Record<string, number>;
  skills: Record<string, number>;
  experiences: unknown[];
  key_memories: string[];
  relationships: Record<string, unknown>;
  consumed: boolean;
  inheritance_target: string | null;
}

export interface AchievementView {
  key: string;
  label: string;
  threshold: number;
  current: number;
  unlocked: boolean;
}

export interface ShopDecision {
  character_id:string;
  name:string;
  before:number;
  after:number;
  reason:string;
  purchases:{item_id:string;name:string;kind:string;price:number;points_before:number;points_after:number}[];
}

export interface RecruitmentView {
  free_slots?: number;
  cost: number;
  candidates_per_recruit: number;
  refreshes_used: number;
  refreshes_max: number;
  tendencies: string[];
  required_boundary_severity: string;
}

export interface InheritanceRulesView {
  cost: number;
  copies_per_inheritance: number;
  attribute_cap: number;
  skill_cap: number;
  max_per_character: number;
  require_memory_body: boolean;
}

export interface WorldOptionView {
  world_id: string;
  name?: string;
  unlocked: boolean;
}

export interface GrowthView {
  space_level: number;
  space_title: string;
  character_slots: number;
  world_tier: number;
  talent_slots: number;
  talents: TalentView[];
  upgrade: UpgradeView | null;
  memory_bodies: MemoryBodyView[];
  inheritance_records: Record<string, unknown>[];
  counters: Record<string, number>;
  achievements: AchievementView[];
  recruit_candidates: CharacterView[];
  recruitment: RecruitmentView;
  inheritance_rules: InheritanceRulesView;
  worlds: WorldOptionView[];
  world_ended: boolean;
  shop_items: ShopItemView[];
  shop_decisions?: ShopDecision[] | null;
  personal_points_by_grade: Record<string, number>;
}

export interface MatchPlayer {
  id:string;name:string;alive:boolean;team?:string;hp?:number;max_hp?:number;score?:number;
  action?:string;target?:string;speech?:string;vote?:string;role?:string;shield?:number;
}
export interface MatchView {
  mode:"teams"|"free"|"deduction";phase:string;headline:string;players:MatchPlayer[];
  winner?:string;goal?:number;
  incident?:{status:"omen"|"struck"|"passed";title:string;detail:string;round:number};
}
export interface UiView {
  match_view?:MatchView|null;
  world_id: string;
  world_name: string;
  round: number;
  max_rounds: number;
  phase: string;
  scene_id: string;
  scene_name: string;
  visible_information: string[];
  public_objectives?: { description: string; completed: boolean }[];
  editable_facts?: { fact_id: string; value: unknown; allowed_values: unknown[] }[];
  air_drop_items?: string[];
  death_override_price?: number;
  scenarios_played?: string[];
  team_wipe_pending?: boolean;
  characters: CharacterView[];
  enemies?: EnemyView[];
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
  growth: GrowthView;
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

export type ProgressionCommand =
  | { type: "resolve_innate_choices" }
  | { type: "upgrade_space_level" }
  | { type: "activate_talent"; talent_id: string; character_id: string }
  | { type: "recruit"; tendency: string }
  | { type: "refresh_candidates"; tendency: string }
  | { type: "hire_candidate"; candidate_id: string }
  | {
      type: "apply_inheritance";
      memory_id: string;
      target_character_id: string;
      kind: string;
      name: string;
    }
  | { type: "resolve_shopping" }
  | { type: "select_world"; world_id: string; participant_ids?: string[] | null };

export interface ProgressionOutcome {
  accepted: boolean;
  message: string;
  event_id: string | null;
  details: Record<string, unknown>;
}

export interface CommandOutcome {
  status: "applied" | "confirmation_required" | "rejected" | "Applied" | "ConfirmationRequired" | "Rejected";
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
  world_id?: string;
  participant_ids?: string[];
  from_manual?: boolean;
  manual_slot?: number;
}

export interface ScenarioOption {
  party?: {min:number;max:number;recommended:number};
  world_id: string;
  name: string;
  description: string;
  world_tier: number;
}

export interface ManualSaveInfo {
  world_id: string;
  world_name: string;
  round: number;
  save_seq: number;
  phase: string;
}

export interface RosterPreview {
  id: string;
  name: string;
  inborn_talent?: InbornTalentView | null;
  innate_talent?: InnateTalentView | null;
  hp: number;
  max_hp: number;
  attributes: Record<string, number>;
  skills: Record<string, number>;
  motivation: string;
  personality: string;
  current_goal: string;
  personal_points?: number;
}

export type InterventionChoice = "intervene" | "decline";
