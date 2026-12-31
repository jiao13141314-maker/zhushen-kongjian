import type { UiView } from "./types";

// A WorldEnd checkpoint can be saved before rewards. Only the current cycle's
// public progression receipt confirms that balances and marks have been applied.
export function awaitingSettlement(view:Pick<UiView,"events"|"growth"|"round"|"save_seq">,practice=false){
  if(practice || !view.growth.world_ended)return false;
  for(let i=view.events.length-1;i>=0;i--){
    const e=view.events[i];
    if(e.event_type==="CycleStarted")break;
    if(e.visibility!=="public")continue;
    if(e.event_type==="WorldEnded")break;
    if(e.event_type==="ProgressCounterUpdated" && e.payload.reason==="world_end" &&
       e.round_id===view.round && e.save_seq<view.save_seq)return false;
  }
  return true;
}
