import type {HuntCameraInput} from "../huntCamera"
import type {PixelActor} from "./types"
export type Body=PixelActor & { visible:boolean; air:boolean; locked:boolean; offset:number; dead:boolean }
export type Pt=[number,number]
export const fit=(f:number)=>Math.max(0,Math.min(1,f))
export const mix=(a:number,b:number,t:number)=>a+(b-a)*t
export const ease=(v:number,a=0,b=1)=>{const u=fit((v-a)/(b-a));return u*u*(3-2*u)}
export const bump=(v:number,a=0,b=1)=>Math.sin(Math.PI*fit((v-a)/(b-a)))
const poses:Record<string,string>= {}
for (const [pose,motions] of Object.entries({
  inspect:"paper portrait ledger dossier inspect compare seal contract brief map message waybill card vials files pages badge dice reveal_dice wrong evidence tape mark monitor silence note slide tower echo timer eavesdrop reef dial portrait meet",
  handover:"enter handover cheque sign keys show pass tray paper divide drop free reveal",
  use:"blind lamp blackout signal blackout alarm siren phone speaker lock pack knock door timer hide stage release loop count snore radio elevator lift button recording gate mask command",
  kneel:"watch kneel grip flinch panic loss rescue empty emptyhand",
  aim:"control aim coverfire target",
  shoot:"friendly crossfire double breach duel fire barrage betray vengeance",
  restrain:"restrain snare seize brace cuff bind push",
  hit:"hurt",
  fight:"slash flank",
  walk:"approach rush arrive stairs lift uniform pass meet trail morning",
  run:"escape intercept roll roof_clear rush run sprint exit",
  cover:"cover sweep breaker silence",
  fall:"fall erase",
  dead:"still",
  horror:"horror flinch burst reveal pulse mist control_loss stare shake",
  tend:"tend",
  glide:"glide",rappel:"rappel",drive:"drive skid pursuit"
})){
  for(const motion of motions.split(" "))poses[motion]=pose
}
const anchors:Record<string,Record<string,Pt>>={
  残梦事务所:{马尔斯:[235,129],胖子:[116,141],李鸿瑞:[295,161],黑水仙:[374,139]},
  犀牛停机坪:{胖子:[154,160],黑水仙:[311,151]},
  大厦天台:{胖子:[130,164],守卫:[343,140]},
  董事会议厅:{执行官:[282,133],胖子:[108,141]},
  别墅玄关:{李鸿瑞:[310,143],胖子:[164,145],黑水仙:[354,161],守卫:[235,129]},
  二楼卧室:{李鸿瑞:[127,150],胖子:[285,152],黑水仙:[208,153],埃德加:[265,144]},
  后院车库:{李鸿瑞:[283,152],黑水仙:[191,143],埃德加:[365,158]},
  钻石赌场:{李鸿瑞:[253,144],黑水仙:[350,148],埃德加:[137,153]},
  五号包间:{大师兄:[246,139],李鸿瑞:[325,169],埃德加:[154,150],黑水仙:[371,138],女警:[93,155]},
  舞池:{大师兄:[139,138],李鸿瑞:[315,150],埃德加:[373,139],黑水仙:[205,140],深潜者:[70,143]},
  地下书房:{李鸿瑞:[312,140],大师兄:[159,144],埃德加:[241,132],黑水仙:[376,158]},
  市长办公室:{市长:[236,136],秘书:[335,133],埃德加:[181,143],李鸿瑞:[285,154],大师兄:[87,141],黑水仙:[384,171],威廉:[346,133],守卫:[112,128]},
  集装箱堆场:{威廉:[301,146],大师兄:[160,140],李鸿瑞:[101,155],黑水仙:[365,185]},
  龙柳林道:{看护员:[324,144],李鸿瑞:[157,144],大师兄:[227,160],黑水仙:[103,132]},
  白塔正门:{李鸿瑞:[162,137],大师兄:[237,153],黑水仙:[101,145],守卫:[317,137]},
  试验大厅:{李鸿瑞:[149,149],大师兄:[266,149],黑水仙:[101,171],黄亚健:[359,174]},
  基地出口:{李鸿瑞:[205,140],黄亚健:[275,151],黑水仙:[126,152]},
  港口码头:{操作员:[310,154],李鸿瑞:[155,153],黑水仙:[379,136]},
  岸防阵地:{操作员:[159,147],李鸿瑞:[324,148],黑水仙:[391,162]},
  运输船:{李鸿瑞:[164,148],黑水仙:[322,151]},
  斯坦福德警局:{哈珀:[243,141],李鸿瑞:[335,156],黑水仙:[131,152]},
}
const stations:Record<string,Record<string,Pt>>={
  残梦事务所:{knock:[89,113],blind:[187,108],dossier:[96,126],cheque:[269,132],contract:[255,149],map:[174,139],paper:[278,132],seal:[152,131],message:[234,126],pack:[133,166]},
  河畔大学:{lift:[269,118],night:[116,152],portrait:[135,154],compare:[168,151],bind:[316,145]},
  城市展厅:{map:[194,125],seal:[301,130],ledger:[227,131]},
  七十八层档案室:{ledger:[171,129],seal:[258,126],timer:[309,144],eavesdrop:[336,119]},
  董事会议厅:{intercept:[136,144],inspect:[286,135],return:[305,131]},
  别墅玄关:{door:[206,131],ledger:[126,124],stairs:[371,127]},
  二楼卧室:{drip:[338,124],lamp:[203,133],compare:[174,142],ceiling:[244,133]},
  后院车库:{message:[258,151],keys:[184,138],phone:[284,151]},
  钻石赌场:{pass:[132,147],duct:[403,116],tray:[343,126],dice:[92,157],reveal_dice:[92,157],reflect:[183,129],tend:[365,165]},
  五号包间:{waybill:[225,130],paper:[233,134],badge:[148,150],meet:[245,129]},
  舞池:{stage:[240,116],rescue:[107,128],signal:[372,138],cover:[196,163]},
  地下书房:{vials:[345,124],pages:[191,129],free:[202,127],recording:[216,124],pack:[321,132],portrait:[281,126],drop:[266,149]},
  市长办公室:{inspect:[321,141],cover:[107,143],pulse:[212,150],stairs:[92,129]},
  集装箱堆场:{crane:[193,154],map:[282,162]},
  地下水道:{ladder:[319,125],tank:[181,136]},
  证物库:{files:[190,147],ledger:[231,154]},
  样本室:{carousel:[205,134],recover:[260,139]},
  斯坦福德警局:{dial:[312,122],evidence:[205,155],tape:[246,128]},
}
const roleX=[[240],[172,293],[146,240,331],[124,200,281,357],[97,163,233,308,382]]
const crowded=(a:Body,b:Body)=>Math.abs(a.x-b.x)<39&&Math.abs(a.y-b.y)<39
const seen=new Map<string,{id:string,last:Map<string,Pt>,origin:Map<string,Pt>,take:number}>()

export function stage(input:HuntCameraInput){
  const room=input.room, h=input.hunt, talking=h?.motion==="call"
  const clip=talking?h?.lastAction:h
  const m=clip?.motion??"", who=clip?.focus??"", other=clip?.other??""
  const speaker=input.speaker??(talking?h?.focus:"")
  const u=talking?1:fit(input.progress), tick=input.time/1000
  const p=new Map<string,Body>()
  const add=(name:string,order:number,index:number,kind:Body["kind"],x:number,y:number,dead=false)=>{
     if(!name||p.has(name))return
     const pose=dead?"dead":name===who?poses[m]??"idle":"idle"
     p.set(name,{name,index,kind,pose,tick:tick+order*.045,x,y,phase:u,facing:x>239?-1:1,
        talk:speaker===name,visible:true,air:false,offset:0,locked:false,dead})
  }
  const crew=h?.cast?h.cast:input.people.map(a=>a.name)
  const people=[...new Set(crew)]
  if(h?.focus&&["still","breath","erase"].includes(h.motion)&&!people.includes(h.focus))people.push(h.focus)
  people.forEach((name,i)=>{
     const player=input.people.find(a=>a.name===name)
     const x=roleX[Math.min(4,people.length-1)]?.[i]??(60+i*60)
     const down=!!player&&!player.alive&&name!==who
     add(name,i,player?.order??i,"role",x,198+(i%2)*13,down)
  })
  const locals=h?.present??input.npcs.map(a=>a.name)
  locals.forEach((n,i)=>{
     const [x,y]=anchors[room]?.[n]??[240+(i-(locals.length-1)/2)*66,139]
     add(n,i+5,i,n==="深潜者"?"enemy":"npc",x,y)
  })
  const find=(name:string)=>p.get(name)
  const act=find(who),to=find(other)
  const at=(a:Body|undefined,x:number,y:number,pose?:string,face?:-1|1)=>{
    if(!a)return
    a.x=x;a.y=y;a.locked=true;if(pose)a.pose=pose;if(face)a.facing=face
  }
  const gap=stations[room]?.[m]
  if(gap)at(act,...gap)
  if(m==="enter"&&room==="残梦事务所"){at(act,mix(75,292,ease(u,.05,.82)),mix(105,161,ease(u,.04,.74)),u<.82?"walk":"handover",u<.84?1:-1)}
  if(m==="badge")at(act,mix(50,175,ease(u,.03,.63)),mix(112,150,ease(u,.02,.65)),u<.6?"walk":"handover",1)
  if(m==="intercept"){at(act,mix(57,186,ease(u,.02,.43)),147,u<.45?"run":"cover",1);at(to,262,144,u<.54?"walk":"horror",-1)}
  if(["push","cuff","seize","snare","grip","slash","tend","restrain","bind","rescue","vengeance","friendly","crossfire","control","aim","betray","double","duel"].includes(m)&&act&&to&&act!==to){
    const west=act.x<to.x?-1:1
    const ranged=["friendly","crossfire","control","aim","betray","duel","double"].includes(m)
    const help=["tend","rescue","restrain"].includes(m)
    const distance=ranged?100:m==="snare"?69:help?30:31
    let tx=Math.max(102,Math.min(372,to.x))
    if(!ranged)tx=Math.max(125,Math.min(346,tx))
    const ty=Math.max(140,Math.min(198,to.y))
    at(to,tx,ty,undefined,west)
    at(act,tx+west*(distance+(!ranged?40*(1-ease(u,0,.34)):0)),ty+2,!ranged&&u<.27?"run":poses[m],west===1?-1:1)
    if(m==="cuff"||m==="seize"||m==="snare"||m==="grip")to.pose=u>.38?"horror":"idle"
    if(m==="slash"||m==="push")to.pose=u>.42?"hit":"idle"
    if(m==="push"){to.x-=west*14*ease(u,.4,.74);to.pose=u>.52?"fall":"idle"}
    if(["friendly","betray","duel","crossfire","vengeance"].includes(m)){
      to.pose=u<.42?"idle":m==="betray"?"hit":"fall";to.phase=ease(u,.42,.83)
    }
    if(help&&m!=="restrain")to.pose="fall",to.phase=1
  }
  if(m==="loss"){if(room==="基地出口"||who==="埃德加"){if(act){act.pose="dead";act.phase=1}}else if(to){to.pose="dead";to.phase=1}}
  if(m==="breath"&&act){act.pose=u<.63?"fall":"kneel";act.phase=1-ease(u,.18,.79)}
  if(m==="command"){for(const a of p.values())if(a.name!==who&&a.name!=="李鸿瑞")a.pose=u>.27?"kneel":"horror"}
  if(room==="二楼卧室"&&["kneel","restrain","crossfire"].includes(m)){const kevin=find("胖子");if(kevin){kevin.pose="dead";kevin.phase=1}}
  if(room==="基地出口"&&["feign","rush","call","gate"].includes(m)){const hu=find("黄亚健");if(hu){hu.pose="dead";hu.phase=1}}
  // Only public names are on this layer. Calls keep the physical positions of their parent shot.
  const seats=[...p.values()]
  const mode=room==="试验大厅"&&["tube","tray","speaker","monitor","mist","fog","flat","grow","release","shatter","breakout"].includes(m)
  if(mode){
    const held=seats.filter(a=>a.name!=="黄亚健")
    const stride=Math.min(72,375/held.length)
    held.forEach((b,j)=>{
      const free=m==="breakout"||m==="shatter"&&u>.64
      const leo=b.name==="大师兄"
      const down=leo&&["fog","flat","grow"].includes(m)
      const pos=240+(j-(held.length-1)/2)*stride
      at(b,pos,free?202:174,free?"cover":down?"fall":leo&&m==="mist"?"horror":b.name==="李鸿瑞"&&m==="tube"?"fight":"idle",pos<286?1:-1)
      if(m==="flat"||m==="grow")b.phase=1
      if(m==="breakout")b.visible=!leo
    })
    at(find("黄亚健"),352+(m==="breakout"?142*ease(u):0),217,["speaker","monitor","mist"].includes(m)?"use":"walk",-1)
  }
  if(room==="试验大厅"&&m==="loop")at(act,116,138,"inspect",-1)
  if(room==="证物库"&&act)at(act,146,155,"inspect",-1)
  if(room==="样本室"&&act)at(act,292,137,m==="recover"?"use":"inspect",1)
  if(m==="duct"&&act){act.x=441;act.y=mix(147,54,ease(u));act.pose="rappel";act.air=true}
  if(m==="rappel"&&act){at(act,143+Math.sin(u*Math.PI)*9,mix(12,148,ease(u,0,.92)),"rappel");act.air=u<.91}
  if(m==="jump"||m==="window"||m==="glide"||m==="approach"||m==="land"||m==="lift_off"){
    const air=room==="犀牛停机坪",road=room==="女王大街"
    const landing=m==="land"||m==="approach"||m==="glide"&&road
    const depart=m==="jump"||m==="window"||m==="lift_off"
    for(const [i,a] of seats.entries()){
      if(m==="window"&&a!==act||m==="jump"&&a.kind!=="role"&&a.name!=="胖子"||a.name==="守卫")continue
      if(a.kind!=="role"&&a!==act&&a.name!=="胖子"&&a.name!=="黑水仙")continue
      const t=fit((u-.035*i)*1.31)
      const x=480/(seats.length+1)*(i+1)
      let py=mix(35+i*6,a.y,ease(t))-(landing?0:26)*bump(t)
      let px=mix(x-54,x,ease(t))
      let pose=landing&&t>.78?"kneel":"glide"
      if(depart){
        if(m==="lift_off"&&t>.38){a.visible=false;continue}
        if(m==="window"||m==="jump"){
          px=mix(a.x,room==="市长办公室"?387:271,ease(t,0,.6))
          py=mix(a.y,-36,ease(t,.24,.92))-27*bump(t,.38,.79)
          pose=t<.28?"run":"glide"
        }else{px=mix(a.x,215,ease(t,0,.39));py=163;pose="run"}
      }
      if(air&&m==="glide"){py=mix(55,207,t);px=mix(x-25,x+30,t)}
      at(a,px,py,pose,1);a.air=pose==="glide"
    }
  }
  const car=["drive","skid","pursuit","trail","wreck","traffic"].includes(m)
  if(car){
    const z=room==="跨河大桥"||room==="出城公路"
    seats.forEach((a,i)=>{
      const shift=z?1:ease(u,.21,.68)
      at(a,mix(a.x,231+i*4,shift),mix(a.y,183,shift),shift<.88?"run":"drive")
      if(shift>.92)a.visible=false
    })
  }
  if(m==="board"&&act){at(act,mix(63,227,ease(u)),197-37*bump(u,.1,.68),u<.68?"run":"kneel",1)}
  if(m==="flight"&&act)act.visible=false
  if(m==="mist"&&act)act.pose="horror"
  if(m==="fog"&&act)act.pose="fall"
  if(m==="knock"&&room==="残梦事务所"&&act){act.facing=-1;act.pose="inspect"}
  if(m==="dead"||m==="still")if(act){act.pose="dead";act.phase=1}
  if(m==="fall"&&room==="别墅玄关")at(act,234,133,"fall")
  if(m==="skid"&&room==="跨河大桥")for(const a of seats)a.visible=false
  if(m==="splash"){if(act)act.pose="cover";for(const b of seats)if(!b.locked&&b.kind==="role")b.pose="run"}
  if(m==="roll"&&act){at(act,mix(178,324,ease(u)),206-6*bump(u),"run",1);if(u>.24&&u<.67)act.pose="cover"}
  if(m==="kneel"&&to)to.pose="dead"
  if(m==="burst"||m==="blast"||m==="deluge"||m==="wave")for(const b of seats)if(!b.dead)b.pose="cover"
  if(room==="董事会议厅"&&m==="blast")for(const a of seats)if(a.name!=="执行官")a.visible=false
  if(m==="knock"&&room==="五号包间"){at(act,116,145,"inspect",-1)}
  if(room==="龙柳林道"&&["roo","web","roll","bait","rush","burst","deer"].includes(m)){
    for(let i=0;i<seats.length;i++){
      const b=seats[i];if(b===act&&["roll","rush"].includes(m))continue
      at(b,72+(i%4)*49,141+Math.floor(i/4)*57,i%3===0?"cover":"horror",1)
    }
  }
  const priority=[...new Set([act,to,...seats])].filter((a):a is Body=>!!a&&a.visible)
  const placed:Body[]=[]
  for(const a of priority){
    if(!mode&&!a.locked&&a!==act&&placed.some(b=>crowded(a,b))){
      const x=a.x,y=a.y
      fix:for (const dy of [0,41,-42,61,-61])for(const dx of [0,43,-43,83,-83,123,-123,160,-160,200,-200,248,-248,296,-296]){
        a.x=Math.min(409,Math.max(69,x+dx));a.y=Math.min(216,Math.max(128,y+dy))
        if(!placed.some(b=>crowded(a,b)))break fix
      }
    }
    placed.push(a)
  }
  // Keep the last on-camera contact points between consecutive cuts. A replay
  // or a seek builds its pose independently of a later, already seen frame.
  const key=h?.eventId??"", take=h?.take??0
  let state=seen.get(room)
  if(!state||state.id!==key){
    const origin=state&&take>state.take&&take-state.take<=6?state.last:new Map<string,Pt>()
    state={id:key,take,last:new Map(),origin};seen.set(room,state)
  }
  const noTween=car||mode||["jump","approach","window","glide","rappel","land","roll","enter","badge","lift_off","intercept","board","duct","still","breath"].includes(m)
  for(const a of seats){
    const last=state.origin.get(a.name)
    if(talking&&last){a.x=last[0];a.y=last[1]}
    else if(!noTween&&!talking&&last&&u<.31&&!a.dead&&a.visible){
      const dist=Math.hypot(a.x-last[0],a.y-last[1])
      const via=ease(u,0,Math.min(.31,dist/300+.1))
      if(dist>6&&via<.98){
        a.pose=dist>81?"run":"walk"
        if(Math.abs(a.x-last[0])>3)a.facing=a.x>last[0]?1:-1
        a.x=mix(last[0],a.x,via);a.y=mix(last[1],a.y,via)
      }
    }
    if(talking&&!a.dead&&!["fall","dead","horror","kneel","cover","glide","rappel"].includes(a.pose)){
      a.pose=a.talk?"talk":"idle"
    }
    if(a.talk&&a.pose==="idle")a.pose="talk"
    if(a.visible&&!a.locked&&a.pose!=="run"&&a.pose!=="walk"){
      const partner=a!==act?act:to
      if(partner&&Math.abs(partner.x-a.x)>4)a.facing=partner.x>a.x?1:-1
    }
    if(input.walking?.names.includes(a.name)){
      const w=input.walking
      a.x=w.entering?mix(31,a.x,ease(w.progress)):mix(a.x,453,ease(w.progress))
      a.pose="walk";a.facing=1
    }
    a.x=Math.round(a.x);a.y=Math.round(a.y)
    if(a.visible)state.last.set(a.name,[a.x,a.y])
  }
  return {input,room,h,m,who,other,act,to,seats,mode,talking,u,tick,car,find,speaker}
}
export type Cut=ReturnType<typeof stage>

