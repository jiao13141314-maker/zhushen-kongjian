import { useLayoutEffect } from "react";
import type { UiView } from "../../types";
import { Icon } from "../Interface";
import { VoiceControl, useLiveCaptions, type SubtitleUpdate } from "./LiveCaptions";

// Use the same queue and speech clock even when no pixel camera is mounted.
export function TranscriptPlayer({view,paused,onSubtitle}:{
  view:UiView; paused:boolean; onSubtitle:SubtitleUpdate;
}) {
  const playback=useLiveCaptions(view,onSubtitle,()=>false);
  const {player,held,hold,busy}=playback;
  useLayoutEffect(()=>{
    const skip=()=>{player.skip();hold(false)};
    window.addEventListener("mgs-next-round",skip);
    return ()=>window.removeEventListener("mgs-next-round",skip);
  },[player,hold]);
  useLayoutEffect(()=>{
    player.setPaused(held||paused);
    if(!busy||held||paused||view.prompt)return;
    let id=0;
    const play=(now:number)=>{
      player.tick(now,1,null,false);
      if(player.pending)id=requestAnimationFrame(play);
    };
    id=requestAnimationFrame(play);
    return ()=>cancelAnimationFrame(id);
  },[player,held,paused,busy,view.prompt,view.events]);
  return <div className="text-playback">
    <VoiceControl playback={playback} paused={paused}/>
    <button type="button" className="text-replay" disabled={paused||!!view.prompt||!player.last}
      title="从本回合第一句重播，人物只显示字幕"
      onClick={()=>{hold(false);player.rewind(view.round);player.tick(performance.now(),1,null,false)}}>
      <Icon name="reset" size={14}/>重播本回合
    </button>
  </div>;
}
