import initial from "../../../data/party_sizes.json" with {type:"json"};
import extra from "../../../data/season07/party_sizes.json" with {type:"json"};
import type { ScenarioOption } from "./types";

const sizes={...initial,...extra};
type PartyWorld=Pick<ScenarioOption,"world_id"|"party">;

export function partyFor(world?:PartyWorld) {
  const id=world?.world_id;
  return world?.party ?? (id&&Object.prototype.hasOwnProperty.call(sizes,id) ? sizes[id as keyof typeof sizes]
      : {min:1,max:99,recommended:3});
}
export function partyLabel(world?:PartyWorld) {
  const {min,max}=partyFor(world);
  return min===max?min+" 人":max>20?"至少 "+min+" 人":min+"–"+max+" 人";
}
