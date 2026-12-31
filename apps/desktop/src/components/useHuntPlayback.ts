import { useLayoutEffect, useMemo, useState } from "react";
import type { UiView } from "../types";

// A poll may contain several cuts followed by a rescue request. Giving that
// request to the player immediately cancels all its pending cuts. Hand it on
// only after they have played, keeping time for the server's real deadline.
const decisionWindow=6;

export function useHuntPlayback(view:UiView|null){
  const [aired,setAired]=useState<UiView|null>(null);
  const [place,setPlace]=useState("");
  const [decision,setDecision]=useState<string>();
  const prompt=view?.prompt;
  const pending=!!prompt&&decision!==prompt.decision_id&&prompt.remaining_seconds>decisionWindow;
  const camera=useMemo(()=>view&&pending?{...view,prompt:null,phase:"resolve"}:view,[view,pending]);

  useLayoutEffect(()=>{
    if(!view){setAired(null);setDecision(undefined);setPlace("");return}
    if(!prompt)setDecision(undefined);
    const stream=document.querySelector(".hunt-board .stream-panel");
    if(!stream)return;
    const reveal=()=>{if(prompt)setDecision(prompt.decision_id)};
    // A held shot, backgrounded tab or lost poll must not use up a rescue.
    const alarm=prompt&&pending?window.setTimeout(reveal,(prompt.remaining_seconds-decisionWindow)*1000):undefined;
    let frame=0;
    const read=()=>{
      cancelAnimationFrame(frame);
      frame=requestAnimationFrame(()=>{
        const live=stream.querySelector<HTMLElement>(".pixel-live");
        setPlace(live?.dataset.room??"");
        if(live?.dataset.playing==="true")return;
        setAired(view);
        reveal();
      });
    };
    const observer=new MutationObserver(read);
    observer.observe(stream,{subtree:true,attributes:true,attributeFilter:["data-playing","data-room"]});
    window.addEventListener("mgs-visible-story",read);
    read();
    return ()=>{
      observer.disconnect();
      window.removeEventListener("mgs-visible-story",read);
      cancelAnimationFrame(frame);
      clearTimeout(alarm);
    };
  },[view,pending,prompt]);

  const published=view&&aired?.world_id===view.world_id&&aired.save_seq<=view.save_seq?aired:null;
  return {camera,published,pending,place};
}
