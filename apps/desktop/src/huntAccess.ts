import type { ManualSaveInfo } from "./types";

export type HuntAccess = "checking" | "unavailable" | "fresh" | "resume" | "settled";

// round_end still belongs to a live run. Only world_end releases a save.
// A missing or foreign response is not evidence of an empty save slot.
export function huntAccess(save:ManualSaveInfo|null|undefined,world:string,knownActive=false):HuntAccess {
  if(save===null)return knownActive?"unavailable":"fresh";
  if(!save||save.world_id!==world||!save.phase)return "unavailable";
  return save.phase==="world_end"?"settled":"resume";
}

export function canEnterHunt(access:HuntAccess){
  return access==="fresh"||access==="settled";
}

export const huntRule="副本开始后，只有通关或全队阵亡才能结束。暂停或关闭页面，下次仍会接着这一局。";
