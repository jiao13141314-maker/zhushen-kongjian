import { useLayoutEffect, useState } from "react";
import { createPortal } from "react-dom";
import type { GuideStep } from "./Board";
import "./tutorialFocus.css";

const hints: Partial<Record<GuideStep,string>> = {
  team:"点这里，查看沈九", watch:"让小队开始调查", open:"点这里，帮小队开路",
  rewrite:"选择改写事实", send:"查看开闸的代价", effect:"看小队怎么走",
  arrive:"看看全队的收获", end:"查看队员的决定",
};
type Frame = {
  target: HTMLButtonElement; rect: DOMRect; top: number;
  side:"left"|"right"|"top"|"bottom"; x:number; y:number; label:string; header:boolean;
};

// Follow the real control, including when the intervention drawer scrolls or folds.
export function TutorialFocus({step}:{step:GuideStep}) {
  const [frame,setFrame]=useState<Frame|null>(null);
  useLayoutEffect(()=>{
    let raf=0;
    let current: HTMLButtonElement|null=null;
    const resize=new ResizeObserver(schedule);
    const coach=document.querySelector(".practice .coach");
    if(coach)resize.observe(coach);
    const board=document.querySelector(".practice .game-board");
    if(board)resize.observe(board);
    function place(){
      raf=0;
      const target=document.querySelector<HTMLButtonElement>(
        ".practice .coach > button.primary, .practice .game-board button.guide-target");
      if(!target||target.disabled||document.querySelector("dialog[open]")){
        if(current)resize.unobserve(current);
        current=null; setFrame(null); return;
      }
      if(current!==target){
        if(current)resize.unobserve(current);
        current=target;resize.observe(target);
        target.scrollIntoView({block:"nearest",inline:"nearest",behavior:"instant"});
        target.focus({preventScroll:true});
      }
      const rect=target.getBoundingClientRect();
      const {left,top,right,bottom,width,height}=rect;
      const w=window.innerWidth,h=window.innerHeight,cx=left+width/2,cy=top+height/2;
      const header=!!target.closest(".coach");
      const label=target.matches('[aria-expanded="false"]')?hints.rewrite:hints[step];
      if(!label||!height||!width||!target.contains(document.elementFromPoint(cx,cy))){
        setFrame(null);return;
      }
      const side=header&&bottom+88<h?"bottom":right+222<w?"right":left>222?"left":bottom+88<h?"bottom":"top";
      const x=side==="left"?left-20:side==="right"?right+20:Math.max(102,Math.min(w-102,cx));
      const y=side==="top"?top-18:side==="bottom"?bottom+18:Math.max(28,Math.min(h-28,cy));
      setFrame({target,rect,top:header?0:Math.min(top-10,coach?.getBoundingClientRect().bottom??0),
        side,x,y,label,header});
    }
    function schedule(){if(!raf)raf=requestAnimationFrame(place)}
    const mutation=new MutationObserver(schedule);
    mutation.observe(document.body,{subtree:true,attributes:true,attributeFilter:["open","aria-expanded"]});
    window.addEventListener("scroll",schedule,true);
    window.addEventListener("resize",schedule);
    place();
    return ()=>{
      cancelAnimationFrame(raf);resize.disconnect();mutation.disconnect();
      window.removeEventListener("scroll",schedule,true);
      window.removeEventListener("resize",schedule);
    };
  },[step]);
  if(!frame)return null;
  const {target,rect,top,side,x,y,label,header}=frame;
  return createPortal(<div className={"guide-overlay"+(header?" header-step":"")} aria-hidden="true">
    <div className="guide-dimmer" style={{top}}>
      <div className="guide-ring" style={{left:rect.left-6,top:rect.top-top-6,width:rect.width+12,height:rect.height+12}}/>
    </div>
    <button type="button" className={"guide-note from-"+side} tabIndex={-1} aria-label="跟随指引"
      onClick={()=>{if(target.isConnected)target.click()}} style={{left:x,top:y}}>
      <svg viewBox="0 0 32 32" width="26" height="26" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round">
        <path d="M10.5 15V7a2.2 2.2 0 0 1 4.4 0v6.2-2a2.2 2.2 0 1 1 4.4 0v3-1.5a2.2 2.2 0 0 1 4.4 0v2.8-1a2.2 2.2 0 0 1 4.4 0v6.3q0 3-4.1 7.6H13L5.7 19a2.3 2.3 0 0 1 3.5-2.9l3 3"/>
        <path d="M4 9h2M5.5 2.5l2 2M12.5.8v1M19.7 2.5l-2 2"/>
      </svg>{label}
    </button>
  </div>,document.body);
}
