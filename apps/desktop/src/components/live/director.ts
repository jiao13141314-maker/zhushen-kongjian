import type { UiView } from "../../types";
import { sameEvent } from "./captions.ts";
import { publicHunt,rescueLeadIn } from "./huntPlayback.ts";
import { currentRoom, cycleStart, makeShots, parallelWorld, type Shot } from "./sequence.ts";

function still(view: UiView, roomId?: string): Shot {
  return {
    key: "", room: currentRoom(view, roomId), actors: [], round: view.round,
    pose: "watch", label: "", duration: Infinity,
  };
}

// One clock per mounted stage. The animation cursor never advances the game.
// A pause freezes both the walk cycle and scene cut, even during a snapshot poll.
export class Director {
  private view?: UiView;
  private pending: Shot[] = [];
  private idle: Shot;
  private elapsed = 0;
  private previousTime = 0;
  private lastScene?: string;
  time = 0;
  private replayLeft = 0;

  constructor(view: UiView) {
    this.idle = still(view);
    this.accept(view);
  }

  get shot() { return this.pending[0] ?? this.idle; }
  get progress() { return Math.min(1, this.elapsed / this.shot.duration); }
  get busy() { return this.pending.length > 0; }
  get replaying() { return this.replayLeft>0; }
  get behind() { return !this.replaying && this.pending.length > 5; }

  accept(view: UiView) {
    const before = this.view;
    if (before === view) return;
    this.view = view;
    const n = before?.events.length ?? 0;
    const leadIn=parallelWorld(view)?rescueLeadIn(view):undefined;
    const reset = !before || before.world_id !== view.world_id || view.save_seq < before.save_seq
      || view.round < before.round || view.events.length < n
      || (n > 0 && !sameEvent(before.events[n - 1], view.events[n - 1]))
      || cycleStart(view.events) > n;
    if (reset) {
      this.follow();
      // Joining mid-session or restoring an earlier save should never trigger a
      // replay of old actions. Explicit replay is available for those snapshots.
      if (!leadIn && (view.round > 1 || view.growth.world_ended || view.prompt || before)) return;
    }
    if (view.prompt) {
      this.follow(view.characters.find(c => c.id === view.prompt?.character_id)?.scene_id);
      return;
    }
    if (before && view.events[0]?.correlation_id==="practice" && before.round !== view.round) this.follow();
    this.idle = still(view, this.lastScene);
    // A checkpoint can land between two people using the same door. Rebuild
    // only the pending crossing, retaining its clock and any earlier shots.
    const tail=this.pending[this.pending.length-1];
    const crossing=!reset && parallelWorld(view) && tail?.from &&
      view.events.slice(n).some(e=>e.visibility==="public" && e.event_type==="WorldAdvanced" &&
        e.payload.content_hidden!==true && e.payload.scene_to && e.round_id===tail.round);
    const start=crossing?view.events.findIndex(e=>e.event_id===tail.key):-1;
    const shots = makeShots(view, start>=0?start:reset?leadIn?.first??0:n);
    if(start>=0 && shots[0]?.key===tail.key)this.pending.pop();
    if (reset && this.idle.room.people.some(c => c.alive) && !shots[0]?.from &&
        !(parallelWorld(view) && view.events.slice(cycleStart(view.events)).some(e=>publicHunt(e)))) {
      const room=shots[0]?.room??this.idle.room;
      this.pending.push({ ...this.idle, room, key: "entrance", pose: "arrive", duration: 1200,
        actors: room.people.filter(c => c.alive).map(c => c.id) });
    }
    if (!shots.length) return;
    // A batch of fast-forwarded rounds must not leave the viewer minutes behind.
    this.pending.push(...shots);
    if (!parallelWorld(view) && !this.replaying && this.shot.round < shots[shots.length - 1].round - 1) {
      this.pending = this.pending.filter(s => s.round === shots[shots.length - 1].round);
      this.elapsed = 0;
    }
    this.lastScene = shots[shots.length - 1].room.id;
    this.idle = still(view, this.lastScene);
  }

  follow(roomId?: string) {
    this.replayLeft = 0;
    this.pending = [];
    this.lastScene = roomId;
    this.elapsed = 0;
    if (this.view) this.idle = still(this.view, roomId);
  }

  replay(round?:number) {
    if (!this.view || this.view.prompt) return;
    // A round made entirely of NPC speech has no actor shots of its own.
    // Never run the previous round's actions underneath those subtitles.
    const keepNewer=parallelWorld(this.view);
    const shots = round===undefined ? makeShots(this.view, 0, !this.view.growth.world_ended)
      : makeShots(this.view,0).filter(s=>s.round===round || (keepNewer && s.round>round));
    if(round!==undefined && !shots.length)this.follow();
    if (shots.length) {
      this.pending = shots;
      // Polls can append new shots while the viewer is reading a replay.
      // Only the original part of the queue may bypass a game pause.
      this.replayLeft = round===undefined?shots.length:shots.filter(s=>s.round===round).length;
      this.elapsed = 0;
    }
  }

  beforeAction(captionKey?:string) {
    const shot = this.shot;
    return !!captionKey && this.busy && shot.pose !== "arrive" && this.progress < .47 &&
      captionKey !== shot.key && captionKey !== shot.endKey;
  }

  tick(now: number, paused: boolean, speed: number, reading = false, beforeAction = false) {
    const delta = this.previousTime ? Math.max(0, Math.min(100, now - this.previousTime)) : 0;
    this.previousTime = now;
    if (paused && !this.replaying) return;
    const rate = speed;
    const onAir=this.busy || (reading && this.view && parallelWorld(this.view));
    this.time += delta * (onAir ? rate : 1);
    if (!this.busy || beforeAction) return;
    // Hold before revealing a result, or before the next cut. Idle details
    // still breathe while a voice clip or a longer line is finishing.
    const stop=this.shot.actionEndKey ? (this.shot.from?.id ? .91 : .66) :
      this.shot.pose!=="arrive" && this.progress < .47 ? .40 : .91;
    const limit = reading ? this.shot.duration * stop : this.shot.duration;
    this.elapsed = Math.max(this.elapsed, Math.min(limit, this.elapsed + delta * rate));
    if (this.elapsed >= this.shot.duration) {
      this.pending.shift();
      this.elapsed = 0;
      if (this.replaying) {
        this.replayLeft--;
        if (!this.busy) this.follow();
      }
    }
  }
}
