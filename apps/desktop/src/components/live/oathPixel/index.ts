import type {HuntCameraInput,HuntProjection} from "../huntCamera"
import {drawActor} from "./actors"
import {drawCity} from "./city"
import {drawCoast} from "./coast"
import {stage,bump} from "./stage"
import {brush,motors,driverPosition} from "./motors"
import {behind,figure,foreground} from "./effects"

const W=480,H=270
const canvas=()=>{
  const c=document.createElement("canvas")
  c.width=W;c.height=H
  return c
}
const art=new Map<string,HTMLCanvasElement>()
let surface:HTMLCanvasElement|undefined
function background(room:string,hour:string){
  const h=Number(hour.match(/(\d{2}):\d{2}/)?.[1]??12)
  const night=h>=18||h<6
  const variant=night?"night":"day"
  const key=room+":"+variant
  const saved=art.get(key)
  if(saved)return saved
  const c=canvas(),g=c.getContext("2d")
  if(!g||(!drawCity(g,room,variant)&&!drawCoast(g,room)))return
  art.set(key,c)
  return c
}

/** All geometry, including actors and effects, is rasterized on the same integer grid.
 * Anchors are published only for people who are actually in the current shot. */
export function paintOath(ctx:CanvasRenderingContext2D,input:HuntCameraInput):HuntProjection|undefined{
  if(input.world!=="誓约之血")return
  const image=background(input.room,String(input.hunt?.timeLabel??""))
  if(!image)return
  const c=stage(input)
  const source=surface??(surface=canvas())
  const g=source.getContext("2d")
  if(!g)return
  g.imageSmoothingEnabled=false
  g.drawImage(image,0,0)
  const p=brush(g)
  behind(g,c)
  const projection:HuntProjection={points:[]}
  if(!c.car)motors(p,c)
  const shake=["blast","burst","shatter","slam","deluge","barrage","breakout","wave"].includes(c.m)?bump(c.u,.19,.73):0
  const dx=Math.round(Math.sin(c.tick*37)*3*shake),dy=Math.round(Math.cos(c.tick*46)*2*shake)
  for(const a of c.seats.sort((a,b)=>a.y-b.y)){
    const view=a.visible&&a.x>=-5&&a.x<485&&a.y>5&&a.y<278&&!["news","epilogue"].includes(c.m)
    const flat=a.pose==="dead"||a.pose==="fall"&&a.phase>.64
    const low=["kneel","tend","cover"].includes(a.pose)
    const yHead=a.y-(flat?12:low?30:38)
    const point={name:a.name,x:(a.x+dx)*2,y:(a.y+dy)*2,headX:(a.x+dx)*2,headY:(yHead+dy)*2,visible:view}
    projection.points.push(point)
    if(!view)continue
    figure(g,c,a,()=>drawActor(g,a))
    if(a.name===c.speaker)projection.mouth={x:point.headX,y:point.headY}
  }
  if(c.car)motors(p,c)
  if(c.speaker&&!projection.mouth&&c.talking){
    const roof=driverPosition(c)
    if(roof)projection.mouth={x:Math.round(roof.x+dx)*2,y:Math.round(roof.y+dy-36)*2}
  }
  foreground(g,c)
  ctx.save()
  ctx.imageSmoothingEnabled=false
  if(dx||dy){ctx.fillStyle="#0b1122";ctx.fillRect(0,0,W*2,H*2)}
  ctx.drawImage(source,dx*2,dy*2,W*2,H*2)
  ctx.restore()
  return projection
}

