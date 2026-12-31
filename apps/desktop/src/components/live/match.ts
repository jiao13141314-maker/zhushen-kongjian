import type { MatchPlayer, MatchView, UiView } from "../../types";
import { publicSpeech,cycleStart } from "./sequence.ts";

// The arena snapshot can already contain the last seat's closing words.
// Until their turn, do not put that text in tooltips, names or the table.
export function matchAt(view:UiView,match:MatchView,end:number|null):MatchView {
  const first=cycleStart(view.events);
  const messages=view.events.slice(first).filter(e=>e.round_id===view.round && e.event_type==="CommunicationSent");
  const shown=new Set(end===null?messages:view.events.slice(first,end));
  return {...match,players:match.players.map(p=>{
    if(!p.speech)return p;
    const own=messages.filter(e=>e.actor_id===p.id || e.actor_id===p.name);
    if(!own.length && end===null)return p;
    const allowed=own.some(e=>{
      const body=publicSpeech(e);
      return shown.has(e) && !!body && (body===p.speech || body===p.name+"说「"+p.speech+"」");
    });
    return allowed?p:{...p,speech:undefined};
  })};
}

export const incidentLabels = { omen:"前兆", struck:"场外事件", passed:"消散" };

export function currentIncident(match: MatchView, round: number) {
  const cue = match.incident;
  return cue && cue.round === round && Object.prototype.hasOwnProperty.call(incidentLabels,cue.status)
    ? cue : null;
}

export type Move = "fetch" | "escort" | "strike" | "gather" | "guard" | "leave" | "speak" | "vote" | "wait";

export function moveOf(p: MatchPlayer, mode: MatchView["mode"]): Move {
  if (!p.alive) return "leave";
  if (mode === "deduction") return p.vote ? "vote" : p.speech ? "speak" : "wait";
  // The engine appends outcomes such as “固守 · 识破突袭” to the move.
  // Only the first phrase names the move chosen by the player.
  const a = p.action?.split("·",1)[0].trim() ?? "";
  if (/离场|退场/.test(a)) return "leave";
  if (/截击|突袭|攻击|反击/.test(a)) return "strike";
  if (/固守|防守|架盾/.test(a)) return "guard";
  if (/护送|送灯/.test(a)) return "escort";
  if (/取灯|夺灯/.test(a)) return "fetch";
  if (/拾星|采集/.test(a)) return "gather";
  return p.speech ? "speak" : "wait";
}

export const armor = (p: MatchPlayer) => p.hp != null && p.max_hp != null && p.max_hp > 0
  ? Math.round(100 * Math.min(1, Math.max(0, p.hp / p.max_hp))) : null;

export function publicName(players: MatchPlayer[], ref?: string) {
  if (!ref) return "";
  return players.find(p => p.id === ref)?.name ?? ref;
}

export function publicRole(p: MatchPlayer) {
  const role = p.role?.trim();
  return role && !/^(未知|隐藏|保密|未公开|\?+|unknown|hidden)$/i.test(role) ? role : "";
}

// Only use the explicit public echo list. No role is inferred from votes or clues.
export function hasEcho(m: MatchView, id: string) {
  return m.mode === "deduction" && "echo_seats" in m && Array.isArray(m.echo_seats) && m.echo_seats.includes(id);
}

export function team(players: MatchPlayer[], side: string) {
  const roster = players.filter(p => p.team === side);
  return { roster, score: roster.reduce((v, p) => v + (p.score ?? 0), 0) };
}

export function countVotes(players: MatchPlayer[]) {
  const votes = new Map<string, number>();
  for (const p of players) {
    if (!p.vote) continue;
    const recipient = players.find(t => t.id === p.vote) ?? players.find(t => t.name === p.vote);
    if (recipient) votes.set(recipient.id, (votes.get(recipient.id) ?? 0) + 1);
  }
  return votes;
}

export function actionText(p: MatchPlayer, match: MatchView) {
  if (!p.alive) return match.mode === "deduction" && publicRole(p) ? "离场 · " + publicRole(p) : "离场";
  if (match.mode === "deduction") {
    if (match.winner && publicRole(p)) return publicRole(p);
    if (p.vote) return p.vote === "弃票" ? "弃票" : "投给 " + publicName(match.players, p.vote);
    return publicRole(p) || (p.speech ? "发言" : "在席");
  }
  const action = p.action || "待命";
  const to = publicName(match.players, p.target);
  const main = action.split("·",1)[0].trim();
  const short = main.replace(/\s*\+\d+$/, "");
  const base = to ? short + "→" + to : main;
  return action.includes("被挡住") ? base + " · 被挡" : base;
}

export function describePlayer(p: MatchPlayer, match: MatchView) {
  const parts = [p.name, actionText(p, match)];
  if (match.mode === "deduction") {
    const role = publicRole(p);
    if (hasEcho(match,p.id)) parts.push("回声席");
    if (role && !parts.some(s => s.includes(role))) parts.push(role);
    if ((!p.alive || match.winner) && p.vote) parts.push("投票 " + publicName(match.players, p.vote));
  } else {
    if (p.action) {
      const to = publicName(match.players, p.target);
      parts[1] = p.action;
      if (to && !p.action.includes(to)) parts.push("目标 " + to);
    }
    if (armor(p) !== null) parts.push("竞技护甲 " + p.hp + "/" + p.max_hp);
    if (p.shield) parts.push("护盾 " + p.shield);
    if (p.score != null) parts.push((match.mode === "teams" ? "护送 " : "碎片 ") + p.score);
  }
  if (p.speech) parts.push("“" + p.speech + "”");
  return parts.join(" · ");
}

// Match NPCs may have an opaque actor_id and a display name. Keep original
// event IDs, visibility and replay data intact. Only adapt the subtitle copy.
export function matchFeed(view: UiView) {
  const actors = new Map(view.match_view?.players.map(p=>[p.id,p.name]));
  let changed=false;
  const events = view.events.map(e => {
    if (e.event_type !== "CommunicationSent" || e.visibility !== "public" || e.payload.kind !== "public") return e;
    if (e.payload.content_hidden === true || typeof e.payload.body !== "string" || !e.payload.body.trim()) {
      changed=true;
      return {...e,payload:{kind:"public",content_hidden:true}};
    }
    if (!e.actor_id) return e;
    const name = actors.get(e.actor_id);
    if (!name) return e;
    changed=true;
    const start = name + "说「";
    const body = e.payload.body;
    const payload = body.startsWith(start) && body.endsWith("」") ? {...e.payload, body:body.slice(start.length,-1)} : e.payload;
    const actor_id = view.characters.some(p=>p.id===e.actor_id) ? e.actor_id : name;
    return {...e, actor_id, payload};
  });
  return changed ? {...view, events} : view;
}

// A render caused by a log poll must not restart a simultaneous turn.
export function beatKey(m: MatchView, round: number) {
  return JSON.stringify([round, m.phase, m.winner, m.players.map(p =>
    [p.id, p.alive, p.team, p.score, p.hp, p.shield, p.action, p.target, p.speech, p.vote, p.role])]);
}
