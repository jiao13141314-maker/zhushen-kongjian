import atrium from "./tracks/atrium.mp3";
import passage from "./tracks/passage.mp3";
import alarm from "./tracks/alarm.mp3";
import type { Cue, Preferences, Scene } from "./score";

const files = { atrium, passage, alarm };
export type Playback = "ready" | "loading" | "playing" | "paused" | "muted" | "error";

interface Voice {
  source: AudioBufferSourceNode;
  level: GainNode;
  started: number;
  retire?: number;
}

// AudioParam runs on the audio clock, even while a background tab throttles JS.
function ramp(param: AudioParam, to: number, now: number, seconds: number) {
  if (typeof param.cancelAndHoldAtTime === "function") param.cancelAndHoldAtTime(now);
  else {
    const value = param.value;
    param.cancelScheduledValues(now);
    param.setValueAtTime(value, now);
  }
  param.linearRampToValueAtTime(to, now + seconds);
}

export class MusicPlayer {
  private context?: AudioContext;
  private master?: GainNode;
  private buffers = new Map<Cue, Promise<AudioBuffer>>();
  private voices = new Map<Cue, Voice>();
  private offsets = new Map<Cue, number>();
  private scene: Scene = "atrium";
  private current?: Cue;
  private loading?: Cue;
  private foreground = document.hasFocus() && !document.hidden;
  private unlocked = false;
  private closed = false;
  private hushed = false;
  private sleep?: number;
  private prefs: Preferences;
  private report: (state: Playback) => void;

  constructor(prefs: Preferences, report: (state: Playback) => void) {
    this.prefs = prefs;
    this.report = report;
  }

  private get audible() {
    return !this.closed && !this.hushed && this.unlocked && this.foreground && this.scene !== "paused"
      && this.prefs.enabled && this.prefs.volume > 0;
  }

  // Called synchronously in the gesture, never from an autoplay timer.
  unlock() {
    if (this.closed) return;
    this.unlocked = true;
    this.foreground = !document.hidden && document.hasFocus();
    if (this.audible && (!this.context || this.context.state !== "running" || !this.loading && this.current !== this.scene)) {
      this.sync();
    }
  }

  setForeground(active: boolean) {
    if (this.foreground === active) return;
    this.foreground = active;
    this.sync();
  }

  setHush(value:boolean) {
    if(this.hushed===value)return;
    this.hushed=value;
    this.sync();
  }

  setScene(scene: Scene) {
    if (this.scene === scene) return;
    this.scene = scene;
    this.sync();
  }

  configure(prefs: Preferences) {
    this.prefs = prefs;
    this.sync();
  }

  private sync() {
    if (this.closed) return;
    window.clearTimeout(this.sleep);
    if (!this.audible) {
      const ctx = this.context;
      if (ctx && this.master && ctx.state === "running") {
        if(this.hushed){
          this.master.gain.cancelScheduledValues(ctx.currentTime);
          this.master.gain.setValueAtTime(0,ctx.currentTime);
        }else ramp(this.master.gain, 0, ctx.currentTime, .085);
        this.sleep = window.setTimeout(() => {
          if (!this.audible && !this.closed) void ctx.suspend().catch(() => {});
        }, 115);
      }
      this.report(!this.prefs.enabled || !this.prefs.volume ? "muted" : this.unlocked ? "paused" : "ready");
      return;
    }
    try {
      if (!this.context) {
        const ctx = this.context = new AudioContext();
        this.master = ctx.createGain();
        this.master.gain.value = 0;
        this.master.connect(ctx.destination);
        ctx.onstatechange = () => {
          if (this.closed) return;
          if (!this.audible && ctx.state === "running") this.sync();
          if (this.audible && ctx.state === "suspended") this.report("ready");
          if (this.audible && ctx.state === "running" && this.current === this.scene) this.report("playing");
        };
      }
      const ctx = this.context;
      if (ctx.state !== "running") {
        void ctx.resume().catch(() => { if (this.audible) this.report("error"); });
      }
      ramp(this.master!.gain, this.prefs.volume / 100, ctx.currentTime, .12);
      const key = this.scene;
      if (key === "paused") return;
      if (this.current === key) {
        this.report(ctx.state === "running" ? "playing" : "ready");
        return;
      }
      if (this.loading !== key) void this.change(key, ctx);
    } catch {
      this.report("error");
    }
  }

  private async change(key: Cue, ctx: AudioContext) {
    this.loading = key;
    this.report("loading");
    if (!this.buffers.has(key)) {
      const data = fetch(files[key]).then(response => {
        if (!response.ok) throw Error("Cannot open local music");
        return response.arrayBuffer();
      }).then(raw => ctx.decodeAudioData(raw));
      this.buffers.set(key, data);
    }
    try {
      const buffer = await this.buffers.get(key)!;
      // A new board, a mute or a tab switch can beat a slow decode.
      if (!this.audible || this.scene !== key || this.current === key) return;
      const now = ctx.currentTime;
      let next = this.voices.get(key);
      if (!next) {
        const source = ctx.createBufferSource(), level = ctx.createGain();
        source.buffer = buffer;
        source.loop = true;
        source.connect(level);
        level.gain.value = 0;
        level.connect(this.master!);
        const offset = (this.offsets.get(key) ?? 0) % buffer.duration;
        source.start(now, offset);
        next = { source, level, started: now - offset };
        this.voices.set(key, next);
      }
      window.clearTimeout(next.retire);
      const fade = this.current ? (key === "alarm" ? .75 : 1.35) : .45;
      ramp(next.level.gain, 1, now, fade);
      for (const [id, old] of this.voices) {
        if (id === key) continue;
        if (id !== this.current) {
          window.clearTimeout(old.retire);
          ramp(old.level.gain, 0, now, .035);
          old.retire = window.setTimeout(() => this.stop(id, old), 55);
          continue;
        }
        ramp(old.level.gain, 0, now, fade);
        old.retire = window.setTimeout(() => this.stop(id, old), fade * 1000 + 40);
      }
      this.current = key;
      this.report(ctx.state === "running" ? "playing" : "ready");
    } catch {
      this.buffers.delete(key);
      if (this.audible && this.scene === key) this.report("error");
    } finally {
      if (this.loading === key) this.loading = undefined;
    }
  }

  private stop(id: Cue, v: Voice) {
    window.clearTimeout(v.retire);
    this.offsets.set(id, Math.max(0, v.source.context.currentTime - v.started));
    v.source.stop();
    v.source.disconnect();
    v.level.disconnect();
    this.voices.delete(id);
  }

  dispose() {
    this.closed = true;
    window.clearTimeout(this.sleep);
    for (const [id, voice] of this.voices) this.stop(id, voice);
    this.buffers.clear();
    if (this.context) {
      this.context.onstatechange = null;
      void this.context.close().catch(() => {});
    }
  }
}
