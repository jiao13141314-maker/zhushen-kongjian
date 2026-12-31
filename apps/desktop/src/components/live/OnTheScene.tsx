import type {Sight} from "./sight";
import "./sight.css";

type Props={value:Sight; speaker:string; onRead?:()=>void};

export function OnTheScene({value,speaker,onRead}:Props){
  return <details className="speech-sight" onToggle={event=>{
    const panel=event.currentTarget;
    if(!panel.open)return;
    onRead?.();
    // Keep the start of the explanation in the player's reading window.
    const list=panel.closest(".story-feed, .journal-pages");
    if(!list)return;
    const box=list.getBoundingClientRect();
    const at=panel.getBoundingClientRect();
    if(at.bottom>box.bottom-6)list.scrollTop+=Math.max(0,Math.min(at.bottom-box.bottom+10,at.top-box.top-48));
  }}>
    <summary aria-label={speaker+"当时所见，"+value.room}>当时所见<span>{value.room}</span></summary>
    <section>
      <h5>开口时的现场</h5>
      <ul>{value.facts.map(text=><li key={text}>{text}</li>)}</ul>
      {value.discoveries.length>0&&<>
        <h5>{speaker}此前亲自查到</h5>
        {value.discoveries.map((row,i)=><div className="sight-proof" key={i}>
          <small>第 {row.round} 回合 · {row.room}</small>
          <div>{row.text}</div>
        </div>)}
      </>}
    </section>
  </details>;
}
