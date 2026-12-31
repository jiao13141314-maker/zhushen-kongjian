import {drawBeast} from "./beasts"
import {brush,type Ink,type Paint} from "./motors"
import {ease,mix,bump,fit,type Cut,type Body} from "./stage"

const ink=0x081323, snow=0xfff2ca,amber=0xf7b963,red=0xe34c3e,cyan=0x68efdc,lilac=0x9facd3
function dots(n:number){const s=Math.sin(n*12.9898+301)*43758.5453;return s-Math.floor(s)}
const one=(s:string,choices:string)=>choices.split(" ").includes(s)
function rain(p:Ink,t:number,h:number,x=0,w=480){
  for(let i=0;i<72;i++){
    const y=Math.round(((dots(i)*h+t*(96+22*dots(i+41)))%h))
    const px=x+Math.round(dots(i+111)*w)
    p.l(px,y,px-2,y+4,0xc9dee3,.34)
  }
}
export function flash(p:Ink,x:number,y:number,t:number,energy=1,color=amber){
  const q=Math.sin(Math.PI*Math.min(1,t*1.5))
  p.shine(x,y,43*energy,color,.72*q)
  for(let i=0;i<27;i++){
    const s=i*.73,v=(13+37*dots(i+2))*energy
    const u=x+Math.cos(s)*v*t, k=y+Math.sin(s)*v*t+29*t*t
    const a=Math.round(energy*(1+2*dots(i)))
    p.b(u,k,a,a,i%3?color:snow,1-t)
  }
}
function tent(g:Paint,c:Cut,x:number,y:number,face:1|-1){
  drawBeast(g,"whip",x,y,c.u,c.tick,face)
}
export function behind(g:Paint,c:Cut){
  const p=brush(g),{room,m,u,tick:t,act}=c
  if(["港口码头","岸防阵地","运输船"].includes(room)){
    const seen=m!=="sirens"
    for(let i=0;i<35;i++)p.b(i*14+Math.cos(t+i)*5,86+Math.round(dots(i)*28),3+i%11,1,cyan,.5)
    if(seen){
      const arrival=m==="leviathan"?ease(u,.06,.81):1
      const sink=one(m,"watch news epilogue")?m==="watch"?ease(u,.08,.69):1:0
      g.save();g.beginPath();g.rect(0,0,480,116);g.clip()
      drawBeast(g,"big",240,115+(1-arrival)*110+sink*116+2*Math.sin(t*1.65),u,t,1)
      const hits=Number(c.h?.hits)||0
      for(let k=0;k<Math.min(7,hits);k++){
        const x=205+dots(k)*74,y=48+dots(k+15)*57+sink*120
        p.oval(x,y,4,3,0x37c984);p.oval(x,y,2,1,0xcdff9b)
        p.shine(x,y,13+((hits>=7)?15:0),0x72fe83,.7)
      }
      if(shot(m)&&sink===0){
        const v=ease(u,.16,.67)
        for(let k=0;k<5;k++){
          const x=125+k*60,y=103
          p.l(x,y,mix(x,236,v),mix(y,65+k*4,v),snow,.8*bump(u,.12,.71))
        }
        flash(p,230,74,ease(u,.38,.81),1.3)
      }
      g.restore()
      if(m==="beam"){for(let i=0;i<39;i++)p.l(36,75,157+i+136*ease(u),16,snow,.27)}
      if(m==="tentacle"||m==="sweep")tent(g,c,278,90,-1)
    }
    rain(p,t,115)
  }else if(room==="龙柳林道"){
    if(one(m,"deer roo web roll bait rush burst")){
      const a=one(m,"roll bait rush")?bump(u,.06,.86):0
      if(m!=="burst"||u<.42)drawBeast(g,"roo",334-52*a,178-24*a,u,t,-1)
      if(!one(m,"deer roo")){
        const y=m==="web"?mix(28,113,ease(u)):119
        for(let i=0;i<6;i++)p.l(348+i*6,41,364,y-11,0xf4f1e3,.31)
        drawBeast(g,"spider",365+Math.sin(t)*3,y,u,t,-1)
      }
    }
    for(let j=0;j<18;j++)p.b(24+dots(j)*421,42+dots(j+7)*127+Math.sin(t+j)*4,1,1,0xfaf3ab,.55+.45*Math.sin(j+t*2))
  }else if(room==="样本室"){
    drawBeast(g,"spider",438-(m==="recover"?76*bump(u):0),175,u,t,-1)
  }else if(room==="七十八层档案室"&&m==="rappel"&&act){
    for(let i=0;i<2;i++)p.l(143+i,0,act.x+i+6,act.y-15,i?amber:ink)
  }else if(room==="二楼卧室"&&one(m,"control ceiling drip friendly loss restrain crossfire push form")){
    const phase=m==="form"?ease(u):m==="ceiling"?1-ease(u):0
    drawBeast(g,"slime",246,67+(m==="form"?70*phase:-51*phase),u,t,1)
    if(m!=="form")for(let i=0;i<8;i++){const x=212+i*11;p.b(x,43+(t*38+i*21)%74,2,3,ink,.9)}
    const ann=c.find("黑水仙")
    if(ann&&one(m,"control friendly")){
      for(let j=0;j<3;j++)p.l(237+j,54,ann.x+8+j,ann.y-17,0x362040,.9)
    }
  }else if(room==="地下书房"&&one(m,"tide reel")){
    p.b(158,9,164,64,ink);p.b(161,12,158,58,0x40747a)
    drawBeast(g,"slime",244,71,u,t,1);p.b(166,14+(t*22)%53,147,1,snow,.34)
  }else if(room==="市长办公室"){
    if(m==="seize"||m==="rescue"||m==="breach")tent(g,c,320,127,-1)
    if(m==="mark"){p.shine(339,116,24,red,.75)}
  }else if(room==="集装箱堆场"&&one(m,"unfold flank dose crane map snare double")){
    drawBeast(g,"slime",304,133,u,t,-1)
    if(m==="snare"||m==="double")tent(g,c,301,156,-1)
  }else if(room==="斯坦福德警局")rain(p,t,74,19,84)
  if(room==="试验大厅"&&m==="grow")drawBeast(g,"slime",c.find("大师兄")?.x??240,146,u,t,1)
  if(m==="glide"||m==="jump"||m==="window"||m==="approach"||m==="land")for(let j=0;j<42;j++){
    const y=270-((t*210+51*j)%290)
    p.l(j*13,y,j*13+2,y-16,snow,.17)
  }
  if(m==="door"&&room==="别墅玄关"){
    p.b(237,8,40*ease(u),92,ink,.88);p.l(236,8,236,100,amber,.45)
  }
  if(m==="blind"&&room==="残梦事务所"){
    const shade=Math.round(53*ease(u,.09,.63))
    for(let y=4;y<shade+4;y+=4){p.b(166,y,148,4,0x543434,.78);p.b(166,y+2,148,1,0xc77845)}
  }
  if(room==="舞池"){
    for(let i=0;i<3;i++){
      const x=88+139*i,lx=x+Math.cos(i+t*1.7)*33
      const light=[0x3bced0,0xed5467,0xa372ea][i]
      for(let j=0;j<36;j++)p.l(x,15,lx-35+j*2,181,light,.08)
      p.oval(lx,185,39,11,light,.23)
    }
  }
}
const shot=(m:string)=>m==="barrage"||m==="fail_fire"
function tube(p:Ink,x:number,y:number,progress:number,fog:boolean,t:number){
  const a=1-progress
  if(a>0){
    p.oval(x,y-58,19,6,0x253856,a);p.oval(x,y-57,16,4,cyan,.73*a)
    p.b(x-17,y-56,35,59,0x6bf6e5,.14*a)
    p.b(x-18,y-57,2,58,0xb4eff9,.76*a);p.b(x+17,y-57,2,58,cyan,.49*a)
    p.b(x-14,y-53,2,49,snow,.46*a);p.b(x+11,y-39,1,23,snow,.35*a)
    p.oval(x,y+1,19,5,ink,.77*a);p.b(x-14,y+4,28,2,0x8dc9cd,.8*a)
    if(fog){
      for(let i=0;i<18;i++)p.oval(x+Math.round(Math.cos(i)*10),y-((t*23+i*11)%47),6,4,red,.24*a)
      p.oval(x,y-57,12,3,red,a)
    }
  }
}
export function figure(g:Paint,c:Cut,b:Body,draw:()=>void){
  const {room,m,tick:t,u,mode}=c
  const p=brush(g)
  const inside=mode&&b.name!=="黄亚健"
  const fish=(b.name==="执行官"&&one(m,"transform pulse splash jump blast")||
     b.name==="女警"&&one(m,"reveal duel")||b.name==="深潜者"||
     b.name==="马尔斯"&&one(m,"mask escape"))&&(!one(m,"mask transform reveal")||u>.49)
  const sh=inside?(m==="breakout"?1:m==="shatter"?ease(u,.11,.77):m==="release"? .4:0):0
  if(!b.air){
    p.oval(b.x,b.y+1,b.pose==="dead"?20:14,4,ink,.55)
    if(b.talk||c.who===b.name){
      p.oval(b.x,b.y,15,4,b.kind==="role"?cyan:amber,.66)
      p.oval(b.x,b.y,13,3,ink,.75)
    }else if(b.kind==="role")p.b(b.x-5,b.y+3,10,1,cyan,.71)
  }
  if(fish){
    if(m==="duel"&&u>.51){p.oval(b.x,b.y-2,20,5,0x1a4846);p.oval(b.x+10,b.y-3,6,3,0x699876)}
    else drawBeast(g,one(m,"splash fire")?"fishAttack":"fish",b.x,b.y,u,t,b.facing)
  }else draw()
  if(inside)tube(p,b.x,b.y,sh,b.name==="大师兄"&&one(m,"mist fog flat grow"),t)
  if(room==="地下水道"){p.b(b.x-12,b.y-6,24,7,0x2b5864,.8);p.b(b.x-9,b.y-5,15+Math.cos(t*4)*6,1,cyan,.68)}
}

export function foreground(g:Paint,c:Cut){
  const {u,tick:t,m,room,act,to}=c
  const p=brush(g),{b,l,oval,shine}=p
  if(act&&to&&["betray","friendly","double","breach","vengeance","duel","crossfire"].includes(m)){
    const ray=(at:number)=>{
      const power=bump(u,at-.032,at+.054)
      if(power<=0)return
      const x=act.x+act.facing*17,y=act.y-20
      l(x,y,to.x,to.y-15,snow,power);shine(x,y,14,amber,power)
    }
    ray(.33);if(m==="double")ray(.625)
  }
  if(m==="lamp"||m==="ceiling"||m==="gate"||m==="inspect"&&room==="七十八层档案室"){
    const x=act?.x??218,y=(act?.y??140)-19
    for(let j=-12;j<12;j++)l(x,y,243+j*2,45+Math.sin(t*2)*5,snow,.073)
    shine(243,44,26,0xf6d5ab,.37)
  }
  if(one(m,"dice reveal_dice")){
    const count=m==="dice"?3:6
    for(let i=0;i<count;i++){
      const x=21+(i%3)*10+Math.round(13*(1-ease(u))*Math.sin(30*u+i)),y=143+Math.floor(i/3)*11-13*bump(u,.17,.68)
      b(x,y,9,9,ink);b(x+1,y+1,7,7,snow);b(x+4,y+4,1,1,red)
      if(i%3!==1){b(x+2,y+2,1,1,ink);b(x+6,y+6,1,1,ink)}
    }
  }
  if(m==="timer"||m==="blackout")b(0,0,480,270,0x070b21,m==="blackout"? .51*ease(u):.19*(1-ease(u)))
  if(m==="dark")b(0,0,480,270,0x030713,.96*ease(u,.24,.95))
  if(["alarm","siren","echo","radio"].includes(m)){
    b(0,0,480,270,Math.cos(t*5)>0?0x5666fd:0xf63648,.115)
    for(let i=0;i<5;i++)b(0,8+17*i,480,4,lilac,.065)
  }
  if(m==="hurt"||m==="horror"||m==="still")for(let i=0;i<5;i++){
    const a=.22*bump(u,.04,.91)
    b(0,i*6,480,6,red,a*(1-i/5));b(0,264-i*6,480,6,red,a*(1-i/5))
  }
  if(m==="message"||m==="phone"||m==="dial"){
    const left=(act?.x??260)+(act?.facing??1)*12,top=(act?.y??173)-19
    b(left,top-5,6,9,ink);b(left+1,top-4,4,6,cyan);shine(left+2,top,8,cyan)
  }
  if(one(m,"card keys divide pass vials pack dose")&&act&&!c.car){
    const x=act.x+act.facing*14,y=act.y-17
    if(one(m,"vials dose divide")){
      b(x-3,y-6,7,14,ink);b(x-2,y-4,5,9,0x4dc876);b(x-1,y-3,1,5,snow);shine(x,y,12,cyan)
    }else if(m==="card"){b(x-6,y-6,13,9,ink);b(x-5,y-5,11,7,0x32b163);b(x-3,y-4,3,3,snow)}
    else if(m==="keys"){oval(x,y,3,3,amber);oval(x,y,2,2,ink);b(x,y+2,2,6,amber);b(x+1,y+6,2,2,snow)}
  }
  if(m==="shatter"||m==="breakout"||m==="blast"||m==="window"){
    const blast=m==="blast"
    if(blast||m==="breakout")flash(p,240,82,ease(u,.12,.91),3,blast?amber:red)
    const v=ease(u,.1,.78)
    for(let i=0;i<94;i++){
      const x=(m==="window"?390:240)+((dots(i+4)-.5)*(60+410*v)),y=88+(141*dots(i)-62)*v+145*v*v-58*bump(v)
      const d=dots(i+795)*4+2
      l(x,y,x+(i%2?1:-1)*d,y+d*.8,i%4?lilac:snow,1-v*.68)
    }
  }
  if(m==="mist"||m==="fog"){b(0,0,480,270,0x7b1928,.06*bump(u))}
  if(m==="grow"||m==="breakout")shine(248,119,92,red,.19)
  if(m==="splash"&&act){
    const enemy=c.find("执行官")
    const x=enemy?.x??279
    for(let i=0;i<19;i++){
      const v=fit((u-dots(i)*.2)*1.61)
      b(mix(x,act.x+(i%9)*5,v),mix(113,act.y,v)-32*bump(v),3,2,0x8ee409,1-.72*v)
    }
  }
  if(m==="siren"&&room==="二楼卧室"){for(let i=0;i<6;i++)b(34,27+i*8,77,3,i%2?red:0x83b2ff,.34)}
  if(room==="基地出口"&&m==="slam"){
    const h=Math.round(90*ease(u,.06,.44));for(let j=0;j<h;j+=7){b(141,28+j,198,6,0x354759);b(141,28+j,198,1,0x708790)}
    b(141,26+h,198,4,ink)
  }
  if(room==="龙柳林道"&&m==="burst")flash(p,342,154,ease(u,.21,.76),1.7,0x8c3b4f)
  if(m==="wave"||m==="deluge"||m==="watch"||m==="undertow"){
    const flood=m==="deluge"||m==="watch",pull=m==="undertow"
    for(let j=0;j<96;j++){
      const y=(flood?286-291*ease(u,.25,.98):pull?248+19*ease(u):251-92*bump(u))+Math.sin(t*4+j/4)*7+Math.sin(t+j/12)*4
      b(j*5,y,5,275-y,0x122c4c,.9);b(j*5,y,5,3,0x86a8b4,.87)
      b(j*5,y+5+Math.sin(j*3)*3,5,1,snow,.54)
    }
    if(m==="watch")b(0,0,480,270,snow,ease(u,.68,.97))
  }
  if(m==="news"||m==="epilogue"){
    b(0,0,480,270,ink,.63)
    const x=159,y=Math.round(65+81*(1-ease(u,0,.37)))
    b(x+5,y+4,160,120,ink);b(x,y,160,120,0xe6c890);b(x+3,y+3,154,114,0xf4e1b4)
    b(x+9,y+11,143,3,0x623829)
    if(m==="news"){
      for(let i=0;i<23;i++)b(x+9+i*6,y+17,5-(i%2),10,0x413042)
      b(x+10,y+34,77,57,0x5d6475);b(x+10,y+75,77,16,0x31384c)
      for(let i=0;i<11;i++)b(x+10+i*7,y+63-(i*7)%26,6,23+(i*7)%26,0x353243)
      for(let i=0;i<14;i++)b(x+93,y+34+i*4,39+(i*31)%19,2,0x735855)
      for(let i=0;i<4;i++)b(x+10,y+96+i*4,135-i*7,2,0x735855)
    }else{
      b(x+15,y+21,130,77,0x463946);b(x+18,y+24,124,72,0xb49973)
      for(let k=0;k<3;k++)for(let i=0;i<7;i++){
        const a=x+28+17*i,z=y+37+k*21
        b(a-6,z+4,13,13,k%2?0x514e55:0x313042);oval(a,z,5,6,0xead0a0);b(a-5,z-5,11,4,0x36282d);b(a-3,z,1,1,ink);b(a+3,z,1,1,ink)
      }
      for(let k=12;k>=10;k--)for(let i=0;i<50;i++)b(x+80+Math.cos(i*.13)*k,y+60+Math.sin(i*.13)*k,1,1,0xb53838)
      b(x+32,y+107,96,1,0x975e4a)
    }
  }
}

