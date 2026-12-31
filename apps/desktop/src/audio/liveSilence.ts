// A shot can suppress music for its lifetime. Settings, focus and the
// user's own mute choice remain independent. A stale player cannot release
// a new player's hold when changing between the text and pixel channels.
const owners=new Set<symbol>();
const listeners=new Set<(value:boolean)=>void>();

export function silenceChannel(){
  const owner=Symbol();
  return (value:boolean)=>{
    const active=owners.size>0;
    if(value)owners.add(owner);
    else owners.delete(owner);
    if(active!==(owners.size>0))for(const notify of listeners)notify(!active);
  };
}

export function followSilence(listener:(value:boolean)=>void){
  listeners.add(listener);
  listener(owners.size>0);
  return ()=>listeners.delete(listener);
}
