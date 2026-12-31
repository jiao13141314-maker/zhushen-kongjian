import type { RefObject } from "react";
import type { Caption, CaptionPlayer } from "./captions";
import { dialoguePages, type SpeakerPoint } from "./speakers";
import { clearHeads,type Neighbour } from "./huntCamera";
import "./speech.css";

type SpeechAnchor=SpeakerPoint & {heads?:Neighbour[];feet?:number;oath?:boolean};
type BubbleLayout={
  line:Caption;
  width:number;
  font:number;
  pages:ReturnType<typeof dialoguePages>;
  page:number;
  anchor:SpeechAnchor;
};
const layouts=new WeakMap<HTMLElement,BubbleLayout>();

// The full sentence remains available to screen readers in LiveCaption.
// This visual copy follows the canvas in its own coordinate system.
export function SpeechBubble({node}:{node:RefObject<HTMLDivElement>}) {
  return <div className="lv-speech" ref={node} hidden aria-hidden="true">
    <strong/><span/><small/>
  </div>;
}

export function turnPage(el:HTMLElement|null,player:CaptionPlayer,delta:number) {
  const layout=el && layouts.get(el);
  if(!layout || layout.line!==player.active)return;
  const page=layout.pages[layout.page+delta];
  if(!page)return;
  player.seekDialogue(page.start+.00001);
  return true;
}

// x/y are fractions of the screen, not viewport pixels. The pointer stays
// over the speaker even when an edge forces the body away from centre.
export function showSpeech(el:HTMLElement|null,player:CaptionPlayer,anchor?:SpeechAnchor,role?:string) {
  const line=player.presented;
  const parent=el?.parentElement;
  if(!el || !parent)return;
  if(line?.kind!=="台词"){
    if(!el.hidden)el.hidden=true;
    return;
  }
  const point=anchor && anchor.x>.025 && anchor.x<.975 ? anchor :
    {x:.5,y:.48,source:"offscreen" as const};
  const w=parent.clientWidth, h=parent.clientHeight;
  if(w===0||h===0)return;
  const name=el.children[0] as HTMLElement, words=el.children[1],count=el.children[2] as HTMLElement;
  let layout=layouts.get(el);
  if(!layout || layout.line!==line || layout.width!==w || layout.anchor.source!==point.source || el.hidden){
    el.hidden=false;
    el.dataset.source=point.source;
    el.dataset.speaker=line.speaker;
    el.dataset.event=line.key;
    const remote=point.source==="offscreen";
    const to=line.addressedTo;
    const named=to && line.text.startsWith(to) && /^[，,、！!？?：:\s]/u.test(line.text.slice(to.length));
    const channel=point.source==="recording" || point.source==="radio";
    const suffix=remote?"":to&&!named?(channel&&role?" · "+role:"")+" → "+to:role?" · "+role:"";
    name.textContent=(remote?"画外 · ":"")+line.speaker+suffix;
    const font=parseFloat(getComputedStyle(el).fontSize);
    // Back-row actors may have only one text row above their hair. Page
    // there, instead of dropping a large bubble over the front row.
    const compact=!!point.oath && !remote && point.y*h<font*4.25+10;
    const measure=Math.min(w-24,Math.ceil(font*(compact?31:25)));
    const columns=Math.floor((measure-24)/font);
    // Reserve room for the name badge, page counter and CJK punctuation.
    const extra=point.source==="phone"?2:point.source==="curtain"||point.source==="cabinet"?4:0;
    const cap=Math.max(9,(compact?1:2)*columns-Math.min(14,Array.from(name.textContent).length+extra)-6);
    const pages=dialoguePages(line.text,cap);
    layout={line,width:w,font,pages,page:-1,anchor:point};
    el.toggleAttribute("data-compact",compact);
    layouts.set(el,layout);
    el.dataset.pages=String(pages.length);
    el.style.maxWidth=measure+"px";
  }
  const {pages}=layout;
  const current=player.readingProgress;
  const page=pages.findIndex(part=>current<part.end);
  const index=page<0?pages.length-1:page;
  if(index<0){el.hidden=true;return;}
  if(layout.page!==index){
    layout.page=index;el.dataset.page=String(index+1);
    el.dataset.last=String(index+1===pages.length);
    words.textContent=pages[index].text;
    count.textContent=pages.length===1?"":(index+1)+"/"+pages.length;
    const size=layout.font;
    const compact=el.hasAttribute("data-compact");
    const available=Math.min(w-24,Math.ceil(size*(compact?31:25)));
    const label=Math.ceil(name.offsetWidth/size)+1;
    const units=Array.from(pages[index].text).length+label+(pages.length>1?4:0);
    const snug=(Math.ceil(units/2)+3)*size;
    el.style.maxWidth=(!compact && units*size>available-2*size ? Math.min(available,Math.ceil(snug)):available)+"px";
  }
  layout.anchor=point;
  const bw=el.offsetWidth,bh=el.offsetHeight;
  const tip=Math.round(point.x*w);
  const center=Math.min(w-bw-6,Math.max(6,Math.round(tip-bw/2)));
  const floor=point.feet!=null?Math.round(point.feet*h)+30:h;
  const occupied=point.oath && point.heads?.some(q=>q.feet*h>floor && q.y*h<floor+bh &&
    q.x*w>=center-20 && q.x*w<=center+bw+20);
  const below=!occupied && point.y*h<(point.oath?bh+1:bh+12) && floor+bh<h-5;
  el.toggleAttribute("data-below",below);
  const top=below?floor:Math.max(4,Math.min(h-bh-8,Math.round(point.y*h)-bh-10));
  const safe=point.heads?clearHeads(point.heads,w,h,tip,center,top,bw,bh):{x:center,y:top};
  const x=safe.x,y=below?top:point.oath?Math.max(1,Math.min(safe.y,Math.round(point.y*h)-bh-7)):safe.y;
  el.toggleAttribute("data-tight",!!point.oath && !below && y+bh+6>point.y*h);
  if(point.heads)el.style.setProperty("--leader",top-y+"px");
  else el.style.removeProperty("--leader");
  el.style.transform="translate("+x+"px,"+y+"px)";
  el.style.setProperty("--tail",Math.min(bw-13,Math.max(13,tip-x))+"px");
}

export function SpeechControls({node,player,hold,held,paused}:{
  node:RefObject<HTMLDivElement>;player:CaptionPlayer;hold:(v:boolean)=>void;held:boolean;paused:boolean;
}) {
  const jump=(delta:number)=>{
    if(!turnPage(node.current,player,delta))return;
    if(!paused)hold(true);
    const el=node.current;
    const entry=el && layouts.get(el);
    if(entry)showSpeech(el,player,entry.anchor);
  };
  return <>
    <button className="lv-turn" type="button" aria-label="上一页台词" title="上一页台词" onClick={()=>jump(-1)}>‹</button>
    <button className="lv-hold" type="button" aria-label={held?"继续画面与字幕":"暂停画面与字幕"} disabled={paused}
      title={held?"继续画面与字幕":"暂停画面与字幕"} onClick={()=>hold(!held)}>
      <svg width="15" height="15" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
        <path d={held?"M4 2L14 8 4 14Z":"M3 2H6V14H3ZM10 2H13V14H10Z"}/>
      </svg>
    </button>
    <button className="lv-turn" type="button" aria-label="下一页台词" title="下一页台词" onClick={()=>jump(1)}>›</button>
  </>;
}
