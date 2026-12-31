import { costume, type Look } from "../../oathPixel/actors/cast";
import { Pen, ink, shade, milk, ice, gold, navy } from "../../oathPixel/actors/pixel";
import { portrait, locks } from "../../oathPixel/actors/portrait";
import { proneHead } from "../../oathPixel/actors/items";
import type { Frame } from "../../oathPixel/actors/poses";

type Job = "bed" | "watch" | "doctor" | "visitor" | "elder" | "nurse";
export type Patient = Look & { job: Job; band: string };
function design(name: string, hair: string, band: string, job: Job = "bed",
  cloth = "99c8d3 497495 e2f9ee", tone = "ffd29f dc8c69 9b4a49"): Patient {
  const [coat,seam,flash,h,lock,gloss,skin,cheek,low] = (cloth+" "+hair+" "+tone).split(" ").map(v=>"#"+v);
  return {name,job,band:"#"+band,coat,seam,flash,hair:h,lock,gloss,skin,cheek,low};
}

const roster = new Map<string, Patient>();
for (const name of ["沈九","大孟","阿岚","程诺","老贺"]) {
  const base=costume(name,0);
  roster.set(name,{...base,job:"bed",band:base.coat,coat:"#99c8d3",seam:"#497495",flash:"#e2f9ee"});
}
for (const c of [
  design("王鹭","161b34 333e64 788db1","ae75fd"),
  design("李拓","312031 583333 915240","bb7260","bed",undefined,"ebb07c c67453 823e42"),
  design("张宇","502b2c 8b4937 db8c49","f9c242"),
  design("程诗蕾","322139 613350 a95674","ff80ab"),
  design("俞新杰","172438 244264 3b8496","4dd2d0"),
  design("金丝眼镜","261d32 46364a 8c6160","f3c371","visitor","675063 302941 e7ab64"),
  design("老人甲","625c67 a2999d e9dbc0","b4c066","elder","617357 34414b bdd29b","dfa379 b96a53 853b3a"),
  design("老人乙","473b50 938797 c9bfc5","af5b63","elder","974559 492c4a f69473"),
  design("保安","141b33 384056 988e93","f4c566","watch","3e527f 202945 8fb1d6","de9f76 ae614d 864044"),
  design("白大褂","161e30 30395a 5e6d90","5daba8","doctor","e1ede6 859bab fbffed"),
  design("护士","261d39 50324b a25464","f5727d","nurse","b6d4d3 5391a1 effef3"),
  design("严柯","101426 211f37 4d4256","944651"),
  design("伥鬼","101626 212039 524561","8c544f","bed","72969f 384d6b c6ddda","b7bdac 7c8592 48405d")
]) roster.set(c.name,c);
const aliases=new Map([
  ["短发女人","王鹭"],["小胡子","李拓"],["学生","张宇"],["年轻女人","程诗蕾"],["塑料眼镜","俞新杰"],
  ["金丝眼镜男","金丝眼镜"],["金丝眼镜男人","金丝眼镜"],["刘怡然","护士"],["医生","白大褂"],
  ["老头","老人甲"],["老太太","老人乙"],["值班保安","保安"]
]);
export function patient(name:string,index:number):Patient {
  const raw = name.trim().replace(/[ ·#]?[（(].*[）)]$/u,"");
  const id = raw.replace(/^(保安|白大褂|医生|护士|老人)[ ·#]?([甲乙丙丁一二三四0-9]*)$/u,(_,key,number)=>
    key==="老人"?key+(/^(乙|二|2)$/.test(number) || (!number && index%2)?"乙":"甲"):key);
  const c=roster.get(aliases.get(id)??id);
  if(c) return c;
  const base=costume(raw,index);
  return {...base,name:raw||"病人",job:"bed",band:base.coat,coat:"#99c8d3",seam:"#497495",flash:"#e2f9ee"};
}

// Extra hair cels are placed relative to the chin, so the hair clips,
// spectacle frames and moustache follow the face through every gesture.
const bob=[
  "....############....","..##hhlllllllllh##..",".#ahllgggggglllllh#.",
  "#ahllgllllllllhhhlh#","#alllllllhhhhhh#hlh#","#lllhhhhhhh###.##hh#",
  "#lhhhhlhh##......###","#hhhhhlh#..........#","#hhhlhh#............",
  "#hhlhh#.............","#hlhh#..............","#hlhh#..............",
  ".#hhh#..............",".#hhh#..............","..#hhh#.............","...####............."
];
const mop=[
  "......###.##........","....##gll#ll####....","..##ggllllggglll##..",".#alllllgglllllhll#.",
  "#allhhlllhhlllhlhh#.","#alhhlhhhlhhhhlhhhl#",".#hhhhhhlhh#hhhh#h##","#hhhlhh##hh#.##h###.",
  ".#hhhh#..##....#....","..##hh#.............","....##.............."
];
const braid=[
  "..###...",".#glh#..","#lllhh#.",".#hlhl#.","..#hhl#.","..#llh#.",
  ".#llh#..",".#hlh#..","..#lh#..","..###...","..#pp#..","..#hlh#.","...#hh#.","....##.."
];

function rims(p:Pen,x:number,y:number,wire:boolean,closed:boolean,look:number) {
  const edge=wire?"#a96133":ink;
  p.box(edge,x-6,y-8,16);
  p.box(wire?gold:"#227584",x-6,y-8,5);
  for(const i of [-3,4]){
    const a=x+i;
    p.box(edge,a-1,y-7,7,3);p.box(edge,a,y-8,5,5);
    p.box(wire?"#f9d47d":"#315873",a,y-8,5);
    p.box(wire?gold:"#467e89",a,y-4,5);
    p.box(wire?"#ffe4ad":"#acdce1",a,y-7,5,3);
    if(!closed)p.box(ink,a+3+look,y-6,1,2);
    else p.box(shade,a+1,y-5,3);
    p.box("#faffeb",a,y-7,2);p.box(milk,a,y-6);
    if(wire)p.box(gold,a+5,y-7,1,3);
  }
  p.box(wire?gold:ink,x+2,y-7,2);
}

export function head(p:Pen,c:Patient,f:Frame,mouth:number,look:number,possessed:boolean,raised:number) {
  const {name:n,hair:h,lock:l,gloss:g}=c;
  const palette={"#":ink,h,l,g,a:ice,p:c.band};
  const [x,y]=f.chin;
  const closed=f.closed||f.blink;
  if(f.flat){
    proneHead(p,c,f.chin);
    if(n==="俞新杰"||n==="金丝眼镜")p.box(n==="俞新杰"?navy:gold,x+4,y-3,1,7);
    return;
  }
  if(n==="程诗蕾"||n==="严柯"){
    p.stamp(braid,palette,x-11+Math.min(0,f.hair),y-5);
    p.box(ink,x-9,y-13,5,10);
  }
  if(n==="老人乙"){
    p.box(ink,x-12,y-15,8,8);p.box(l,x-11,y-14,6,6);p.box(g,x-10,y-14,4,2);
  }
  locks(p,c,f.chin,f.hair);
  portrait(p,c,f.chin,closed,mouth,look,f.flinch);
  if(n==="王鹭"){
    p.stamp(bob,palette,x-10,y-16);
    p.line(c.band,[x-7,y-9],[x-4,y-11],2);
    p.line(milk,[x-7,y-10],[x-5,y-11]);
    p.box(h,x-3,y-8,3);p.box(h,x+6,y-8,3);
  }else if(n==="张宇"){
    p.stamp(mop,palette,x-10,y-17);
    p.box(c.cheek,x-3,y-4,2);p.box(milk,x-3,y-4);
  }else if(n==="程诗蕾"||n==="严柯"){
    p.box(h,x-5,y-11,11,2);
    for(const k of [-5,-1,3,6])p.box(h,x+k,y-10,2,2);
    p.box(l,x-8,y-12,8,2);
    p.box(c.band,x-9,y-9,4,2);p.box(milk,x-8,y-10,2);
    p.box("#dd7066",x-3,y-4,2);p.box(h,x-3,y-7);
    if(!mouth)p.box("#a33551",x+2,y-3,3);
  }else if(n==="李拓"||n==="保安"){
    p.box(h,x,y-4,6);p.box(h,x-1,y-3,3);p.box(h,x+5,y-3,2);
    p.box(l,x+1,y-4,2);p.box(h,x+2,y-1,3);
    p.box(h,x-3,y-9,4);p.box(h,x+5,y-9,4);
    if(n==="李拓"){
      p.box(g,x-8,y-11,2,4);p.box(ink,x-5,y-17,6,3);p.box(l,x-4,y-16,5);
      p.box(c.cheek,x+7,y-4);
    }else{
      p.box(ink,x-10,y-16,19,6);p.box(ink,x-7,y-17,13,8);
      p.box(c.coat,x-9,y-15,17,4);p.box(c.flash,x-7,y-16,11);
      p.box(gold,x-8,y-12,16);p.box(c.seam,x-4,y-11,15,2);
      p.box(ink,x-4,y-10,16);p.box(ink,x+1,y-15,5,5);
      p.box(gold,x+2,y-14,3,3);p.box(milk,x+2,y-14,2);
    }
  }else if(n==="俞新杰"||n==="金丝眼镜"){
    const wire=n==="金丝眼镜";
    if(!wire){
      p.box(h,x-4,y-12,11,3);p.box(l,x-6,y-13,12);p.box(g,x-5,y-13,3);
    }else{
      p.box(g,x-8,y-11,2,4);p.line(g,[x-6,y-12],[x,y-15]);
      p.box(h,x+5,y-10,4,2);
    }
    rims(p,x,y-raised,wire,closed,look);
  }else if(n==="老人甲"||n==="老人乙"){
    if(n==="老人甲"){
      p.box(c.cheek,x-6,y-14,13,5);p.box(c.skin,x-4,y-14,10,5);
      p.box(c.skin,x-6,y-12,13,4);p.box(milk,x-4,y-14,6);
      p.box(c.cheek,x-2,y-11,6);p.box(g,x-8,y-11,3,5);p.box(g,x+6,y-12,2,4);
      p.box(l,x,y-4,6);p.box(g,x,y-4,2);p.box(g,x+1,y-1,4);
    }else{p.box(milk,x-6,y-4,2);p.box(g,x-5,y-10,4);}
    p.box(c.low,x-3,y-4,3);p.box(c.cheek,x+5,y-4,3);
  }else if(n==="白大褂"||n==="护士"){
    p.box(shade,x-4,y-5,13,5);p.box("#7daebb",x-3,y-4,11,4);
    p.box("#c6fff5",x-3,y-4,11);p.box("#a2d7d5",x-2,y-2,9);
    p.line(ice,[x-6,y-7],[x-3,y-4]);
    if(n==="护士"){
      p.box(ink,x-8,y-17,14,6);p.box(milk,x-7,y-16,12,4);
      p.box(c.band,x-2,y-16,2,4);p.box(c.band,x-3,y-15,4,2);
    }
  }
  if(possessed){
    for(const dx of [-2,5]){
      p.box("#342f4a",x+dx-1,y-7,5,3);p.box("#768094",x+dx,y-4,2);
      p.box("#d0ede2",x+dx,y-6,3);p.box(ink,x+dx+2,y-6);
    }
    if(!mouth)p.box(shade,x+2,y-3,3,2);
  }
}

