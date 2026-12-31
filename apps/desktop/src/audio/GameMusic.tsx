import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { MusicPlayer, type Playback } from "./player";
import { defaultVolume, readPreferences, storeKey, titles, type Cue, type Preferences, type Scene } from "./score";
import "./music.css";
import {useVoice} from "./commentary";
import {followSilence} from "./liveSilence";

const statusText: Record<Playback, string> = {
  ready: "等待操作", loading: "载入中", playing: "播放中", paused: "已暂停", muted: "已静音", error: "未能播放",
};

function Speaker({ muted }: { muted: boolean }) {
  return <svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor"
    strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
    <path d="M3 9h4l5-4v14l-5-4H3z" />
    <path d={muted ? "m16 9 6 6m0-6-6 6" : "M16 8a6 6 0 0 1 0 8m3-11a10 10 0 0 1 0 14"} />
  </svg>;
}

export function GameMusic() {
  const [prefs, setPrefs] = useState(readPreferences);
  const {speaking} = useVoice();
  const [cue, setCue] = useState<Cue>("atrium");
  const [status, setStatus] = useState<Playback>("ready");
  const [host, setHost] = useState<HTMLElement | null>(null);
  const [settings, setSettings] = useState<HTMLElement | null>(null);
  const [open, setOpen] = useState(false);
  const engine = useRef<MusicPlayer>();
  const trigger = useRef<HTMLButtonElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  const enabled = prefs.enabled && prefs.volume > 0;

  useLayoutEffect(() => {
    const player = engine.current = new MusicPlayer(readPreferences(), setStatus);
    const releaseSilence=followSilence(value=>player.setHush(value));
    let previousHost: HTMLElement | null = null;
    let previousStage: HTMLElement | null = null;
    let rehearsal: Element | null = null;
    let manualPause = false;
    let lastScene: Scene | undefined;
    let release: number | undefined;

    function apply(scene: Scene) {
      player.setScene(scene);
      if (scene !== "paused") setCue(scene);
    }

    // The menu and game replace their headers. Move the same control via a portal
    // and keep the player alive across screen changes. No animation-frame polling.
    function refresh() {
      const place = document.querySelector<HTMLElement>(".realm-menu, .masthead > .head-tools:not(.run-controls)");
      if (previousHost !== place || document.querySelector("dialog[open]")) setOpen(false);
      if (previousHost !== place) { previousHost = place; setHost(place); }
      setSettings(document.querySelector<HTMLElement>(".settings-panel .dialog-body"));
      const stage = document.querySelector<HTMLElement>("[data-bgm]");
      if (stage !== previousStage) {
        previousStage = stage;
        rehearsal = document.querySelector(".rehearsal");
        manualPause = false;
      }
      let scene = (stage?.dataset.bgm || "atrium") as Scene;
      const held = document.querySelector(".pixel-live[data-held=true],.match-live[data-held=true],.text-playback .lc-trigger[data-status=已暂停]");
      if (held) scene = "paused";
      else if (scene !== "paused" && document.querySelector(".death-dialog")) scene = "alarm";
      else if (scene !== "atrium" && rehearsal && (manualPause || document.querySelector(".power-menu"))) scene = "paused";
      else if (scene === "passage" && document.querySelector(".pixel-live:is([data-pose=hit],[data-pose=hurt],[data-pose=down])")) scene = "alarm";
      if (lastScene === scene) return;
      window.clearTimeout(release);
      // Keep short successive hits in a single cue. A pause or settlement always wins.
      if (lastScene === "alarm" && scene === "passage") release = window.setTimeout(() => apply("passage"), 2200);
      else apply(scene);
      lastScene = scene;
    }

    const gesture = (event: Event) => {
      if (!event.isTrusted || event instanceof KeyboardEvent && (event.repeat || event.altKey || event.ctrlKey || event.metaKey)) return;
      player.unlock();
    };
    const onClick = (e: MouseEvent) => {
      const node = e.target instanceof Element && e.target.closest("button");
      if (node && rehearsal?.contains(node)) {
        manualPause = node.textContent?.trim() === "暂停演练";
        refresh();
      }
    };
    const focus = () => player.setForeground(!document.hidden && document.hasFocus());
    const blur = () => player.setForeground(false);
    const stored = (event: StorageEvent) => { if (event.key === storeKey || !event.key) setPrefs(readPreferences()); };
    const observer = new MutationObserver(refresh);
    observer.observe(document.getElementById("root")!, {
      subtree: true, childList: true, attributes: true, attributeFilter: ["data-bgm", "data-pose", "data-held", "data-status", "open"],
    });
    refresh();
    for (const name of ["pointerdown", "touchend", "keydown", "click"]) window.addEventListener(name, gesture, true);
    window.addEventListener("click", onClick, true);
    window.addEventListener("blur", blur);
    window.addEventListener("focus", focus);
    window.addEventListener("pagehide", blur);
    window.addEventListener("pageshow", focus);
    document.addEventListener("visibilitychange", focus);
    window.addEventListener("storage", stored);
    return () => {
      window.clearTimeout(release);
      observer.disconnect();
      for (const name of ["pointerdown", "touchend", "keydown", "click"]) window.removeEventListener(name, gesture, true);
      window.removeEventListener("click", onClick, true);
      window.removeEventListener("blur", blur);
      window.removeEventListener("focus", focus);
      window.removeEventListener("pagehide", blur);
      window.removeEventListener("pageshow", focus);
      document.removeEventListener("visibilitychange", focus);
      window.removeEventListener("storage", stored);
      releaseSilence();
      player.dispose();
    };
  }, []);

  useLayoutEffect(() => {
    engine.current?.configure(speaking ? {...prefs, volume:prefs.volume*0.37} : prefs);
  }, [prefs,speaking]);

  useEffect(() => {
    if (!open) return;
    const close = (event: Event) => {
      if (event.target instanceof Node && !panel.current?.contains(event.target) && !trigger.current?.contains(event.target)) setOpen(false);
    };
    const escape = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault(); setOpen(false); trigger.current?.focus();
      }
    };
    document.addEventListener("pointerdown", close, true);
    document.addEventListener("focusin", close, true);
    document.addEventListener("keydown", escape);
    return () => {
      document.removeEventListener("pointerdown", close, true);
      document.removeEventListener("focusin", close, true);
      document.removeEventListener("keydown", escape);
    };
  }, [open]);

  function change(next: Preferences) {
    setPrefs(next);
    try { localStorage.setItem(storeKey, JSON.stringify(next)); } catch { /* Session-only fallback. */ }
  }

  const controls = <div className="bgm-mixer" role="group" aria-label="背景音乐"
    onKeyDown={e => { if (e.key.startsWith("Arrow")) e.stopPropagation(); }}>
    <div className="bgm-head"><strong>背景音乐</strong>
      <button type="button" role="switch" aria-checked={enabled} aria-label="播放背景音乐"
        onClick={() => change({ volume: prefs.volume || defaultVolume, enabled: !enabled })}><i/></button>
    </div>
    <div className="bgm-volume"><Speaker muted={!enabled} />
      <input type="range" min="0" max="100" step="1" aria-label="音乐音量" value={prefs.volume}
        aria-valuetext={prefs.volume + "%"} onChange={e => change({volume: Number(e.currentTarget.value), enabled: true})}/>
      <output>{prefs.volume}%</output>
    </div>
    <div className="bgm-now"><span>{titles[cue]}</span>
      {status === "error" ? <button type="button" onClick={() => engine.current?.unlock()}>重新播放</button> : <span>{statusText[status]}</span>}
    </div>
  </div>;

  return <>
    {host && createPortal(<div className="bgm-control" data-cue={cue} data-state={status}>
      <button type="button" className="bgm-toggle" ref={trigger} aria-label="音乐设置" aria-expanded={open}
        title={"背景音乐 · " + statusText[status] + " · " + prefs.volume + "%"} onClick={() => setOpen(!open)}>
        <Speaker muted={!enabled}/>{host.classList.contains("realm-menu") && <span>音乐</span>}
      </button>
      {open && <div className="bgm-popover" ref={panel}>{controls}</div>}
    </div>, host)}
    {settings && createPortal(controls, settings)}
  </>;
}
