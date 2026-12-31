import type { MatchPlayer, MatchView } from "../../types";
import { moveOf } from "./match";
import { drawPerson } from "./sprites";
import type { Pose } from "./sequence";

type G = CanvasRenderingContext2D;
const clamp = (x: number) => Math.max(0, Math.min(1, x));
function box(g: G, x: number, y: number, w: number, h: number, color: string | CanvasGradient) {
  g.fillStyle = color;
  g.fillRect(Math.round(x), Math.round(y), w, h);
}
function shine(g: G, x: number, y: number, radius: number, color: string) {
  const glow = g.createRadialGradient(x, y, 0, x, y, radius);
  glow.addColorStop(0, color + "ba");
  glow.addColorStop(1, color + "00");
  box(g, x - radius, y - radius, radius * 2, radius * 2, glow);
}
function glitter(g: G, x: number, y: number, r: number, color: string) {
  box(g, x - r, y, 2*r+1, 1, color);
  box(g, x, y - r, 1, 2*r+1, color);
  box(g, x, y, 1, 1, "#fffde6");
}

// Float only numbers explicitly stated by the match. A missed or intercepted
// move can't manufacture a score popup.
function delta(g: G, amount: string, x: number, time: number, color: string) {
  const age = (time - 1210) / 1260;
  if (age <= 0 || age >= 1) return;
  const y = Math.round(16 - age * 10);
  g.save();
  g.globalAlpha = Math.min(1, age * 9, (1-age)*4);
  g.font = "bold 9px monospace";
  g.textAlign = "center";
  const width = Math.ceil(g.measureText(amount).width);
  box(g,x - width/2 - 2, y-7, width+4,10,"#061326ee");
  g.fillStyle = color;
  g.fillText(amount, Math.round(x), y+1);
  g.restore();
}

function lamp(g: G, x: number, y: number) {
  shine(g, x, y, 13, "#ffb732");
  box(g, x - 1, y - 8, 3, 4, "#ffc867");
  box(g, x - 5, y - 4, 11, 8, "#cf5328");
  box(g, x - 4, y - 4, 9, 8, "#ffad3c");
  box(g, x - 2, y - 4, 5, 8, "#fff8b5");
  box(g, x - 4, y - 5, 9, 2, "#943223");
  box(g, x - 4, y + 3, 9, 2, "#943223");
  box(g, x - 2, y + 5, 5, 1, "#fff8a7");
  box(g, x, y + 6, 1, 4, "#ef6a33");
}

function shard(g: G, x: number, y: number) {
  shine(g, x, y, 12, "#56d9ff");
  for (let i=-5; i<=5; i++) {
    const w = Math.floor((6-Math.abs(i))*.73);
    box(g, x-w, y+i, w*2+1, 1, i < 0 ? "#dfffff" : "#76aaff");
    box(g, x, y+i, w+1, 1, i < 0 ? "#61edff" : "#6061d9");
  }
  glitter(g, x-3, y-3, 2, "#ffffff");
}

function shield(g: G, x: number, y: number, dir: number) {
  g.save();
  g.translate(Math.round(x), y);
  g.scale(dir, 1);
  for (let i=-15; i<=15; i++) {
    const dx = Math.round(Math.sqrt(400 - i*i));
    box(g, dx-7, i, 6, 1, "#4cf2ff60");
    box(g, dx-2, i, 2, 1, "#8dfaff");
  }
  glitter(g, 17, -5, 2, "#eeffff");
  g.restore();
}

function costume(p: MatchPlayer, order: number) {
  if (p.team === "赤队") return 4 + order % 3;
  if (p.id === "R01" || p.name === "沈九") return 0;
  if (p.id === "R02" || p.name === "大孟") return 1;
  if (p.id === "R03" || p.name === "阿岚") return 2;
  return [7,8,9,3,7,8,9,10,11][order % 9];
}

// Each pane has its own pixel grid. All actors share one frame clock and a single
// action phase. The choreography never changes a score or decides whether a hit landed.
export function drawMatchPlayer(g: G, p: MatchPlayer, match: MatchView, i: number, t: number, active: boolean) {
  const w = g.canvas.width, h = g.canvas.height;
  g.clearRect(0,0,w,h);
  const seated = match.mode === "deduction";
  const duel = match.mode === "free";
  const move = moveOf(p, match.mode);
  const red = p.team === "赤队";
  const target = match.players.findIndex(q => q.id === p.target || q.name === p.target);
  const dir = seated ? (i < Math.ceil(match.players.length / 2) ? 1 : -1) :
    duel ? (target >= 0 ? (target % 2 ? 1 : -1) : (i % 2 ? -1 : 1)) : red ? -1 : 1;
  const beat = clamp(t / 3050);
  const progress = clamp((beat - .18) / .56);
  const attack = move === "strike";
  const guarding = move === "guard";
  const pickup = move === "fetch" || move === "gather";
  const interrupted = /被截|被打断/.test(p.action ?? "");
  const blocked = /被挡住/.test(p.action ?? "");
  const damage = /护甲\s*[−-](\d+)/.exec(p.action ?? "");
  const carrying = move === "escort";
  const running = attack || pickup || carrying;
  const distance = Math.min(w/2 - (attack ? 28 : 18), duel ? Math.min(44,w*.22) : 19);
  const lead = Math.sin(Math.PI * clamp(beat * 1.1)) ** 2;
  const x = Math.round(w/2 + (running ? dir * distance * (1.35 * lead - .42 * Math.sin(Math.PI * clamp(beat*3))) : 0));
  const y = h - (seated ? 4 : 6);
  const hop = Math.round(Math.sin(Math.PI * progress) * (attack ? 5 : pickup ? 3 : 0));
  const head = {x,y:y-hop-38};
  const accent = seated ? "#f8cc83" : duel ? "#bbcbff" : red ? "#ff8379" : "#65edeb";
  const bob = Math.round(1.6 * Math.sin(t/290 + i));
  const alive = p.alive && move !== "leave";
  if (alive && !seated) {
    for (let k=0; k<7; k++) {
      const drift = (t / (32 + 4*k) + i*5 + 13*k) % 54;
      const sx = (k*23 + i*37 + Math.sin(t/490 + k)*4 + w) % w;
      box(g, sx, y-drift, 1, 1, accent+"ac");
    }
    if (running && beat > .08 && beat < .82) {
      for (let k = 1; k<5; k++) {
        const dx = (t*.084 + k*6) % 25;
        box(g, x - dir*(9+dx), y-1-k*2, 5, 1, accent+"a0");
      }
    }
    if (pickup && progress < .47) {
      const spot = w/2 + dir * Math.min(w/2-8, distance+10);
      if (duel) shard(g, spot, y-14+bob);
      else lamp(g, spot, y-13+bob);
    }
  }
  let pose: Pose = "watch";
  if (alive) {
    if ((interrupted || damage) && progress > .56 && progress < .90) pose = "hurt";
    else if (attack && progress > .18 && progress < .87) pose = "hit";
    else if (pickup && progress > .32 && progress < .8) pose = "use";
    else if (running && beat < .91) pose = "walk";
    else if ((active && seated) || (!seated && move === "speak")) pose = "talk";
    else if (guarding || move === "vote") pose = "stop";
  }
  if (!alive) g.globalAlpha = .45;
  g.save();
  g.translate(x,y-hop);
  drawPerson(g, { id:p.id, name:p.name, alive:seated || alive, order:i }, pose, dir, t, progress, costume(p,i));
  g.restore();
  g.globalAlpha = 1;
  if (!seated) {
    const bonus = /\+(\d+)/.exec(p.action ?? "");
    if (bonus) delta(g, "+" + bonus[1], w/2 - dir*14, t, "#ffe49c");
    if (damage) delta(g, "−" + damage[1], w/2 + dir*14, t, "#ff968f");
  }
  if (!alive) return seated?head:undefined;
  if (seated) {
    if (move === "vote") {
      box(g, x+dir*11-4, y-25+bob, 9, 11, "#674230");
      box(g, x+dir*11-3, y-24+bob, 7, 9, "#ffedc2");
      box(g, x+dir*11-1, y-20+bob, 3, 3, "#b64432");
    }
    return head;
  }
  if (guarding || (p.shield ?? 0) > 0) shield(g, x, y-18, dir);
  if (carrying || pickup && !interrupted && progress >= .47) {
    const tx = x + dir*7, ty = y - 47 + bob;
    if (duel) shard(g, tx, ty);
    else lamp(g, tx, ty);
    if (progress > .45 && progress < .93) glitter(g,tx-dir*9,ty-2,2,"#fffb9b");
  }
  if (attack && progress > .32 && progress < .75) {
    if (blocked) {
      shield(g, x+dir*41, y-19, -dir);
      return head;
    }
    const fraction = (progress-.32)/.43;
    for (let k=0; k<9; k++) {
      const angle = k/8 * 2.4 - 1.2;
      const d = 8 + fraction*15;
      box(g,x+dir*(12+d*Math.cos(angle)),y-22+d*Math.sin(angle),3,2,k%2 ? accent : "#fff4bd");
    }
    glitter(g,x+dir*23,y-22,Math.round(5*(1-fraction)),"#fff6c7");
  }
  if (active) glitter(g,x-dir*13,y-38+bob,2,"#ffcf72");
  return head;
}
