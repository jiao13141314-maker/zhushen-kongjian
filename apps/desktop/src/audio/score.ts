import type { UiView } from "../types";

export const titles = {
  atrium: "星环之上",
  passage: "潮声里的线索",
  alarm: "倒数之前",
};
export type Cue = keyof typeof titles;
export type Scene = Cue | "paused";

// Only public state already available to a spectator may affect the music.
// In particular, an unseen opponent or an eliminated teammate isn't a warning.
export function boardScore(view: UiView, paused?: boolean): Scene {
  if (paused) return "paused";
  if (view.growth.world_ended) return "atrium";
  if (view.prompt) return "alarm";
  const match = view.match_view;
  if (match?.winner) return "atrium";
  if (match?.mode === "deduction") return /投票|唱票|复投|落槌|夜|vote|night/i.test(match.phase) ? "alarm" : "passage";
  if (match) return "alarm";
  const party = view.characters.filter(c => c.in_lineup !== false && c.alive);
  const danger = party.some(c => c.hp <= c.max_hp * .3) ||
    view.enemies?.some(e => e.hp > 0 && party.some(c => (c.scene_id || view.scene_id) === e.scene_id));
  return danger ? "alarm" : "passage";
}

export type Preferences = { enabled: boolean; volume: number };
export const storeKey = "mgs_music_v1";
export const defaultVolume = 32;

export function readPreferences(): Preferences {
  try {
    const data = JSON.parse(localStorage.getItem(storeKey) ?? "null");
    if (typeof data?.enabled === "boolean" && Number.isFinite(data.volume)) {
      return { enabled: data.enabled, volume: Math.min(100, Math.max(0, Math.round(data.volume))) };
    }
  } catch { /* A private window can deny storage. Playback still works for this session. */ }
  return { enabled: true, volume: defaultVolume };
}
