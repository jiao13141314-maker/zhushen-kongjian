import type { Person, Pose } from "./sequence";

type Brush = CanvasRenderingContext2D;
const ink = "#0a101d";
const skin = "#ffce99";
const shade = "#cd7959";
const looks = [
  { light: "#ffd16e", coat: "#d88037", dark: "#763822", hair: "#372733", glint: "#8d5540" },
  { light: "#86d6ff", coat: "#387ecd", dark: "#213b75", hair: "#182137", glint: "#465975" },
  { light: "#8ef1c8", coat: "#299782", dark: "#174c50", hair: "#202438", glint: "#43546b" },
  { light: "#ebc2ff", coat: "#a06ad0", dark: "#53396c", hair: "#3d2644", glint: "#97618a" },
  { light: "#ffabb1", coat: "#d85867", dark: "#743043", hair: "#443038", glint: "#95504a" },
  { light: "#ffd5a6", coat: "#bb4c33", dark: "#672d30", hair: "#d8d7df", glint: "#ffffff" },
  { light: "#fe9f92", coat: "#8e3448", dark: "#4c1e42", hair: "#411931", glint: "#ae4555" },
  { light: "#99ddf7", coat: "#295567", dark: "#183552", hair: "#a89774", glint: "#ebd6aa" },
  { light: "#ffe3b5", coat: "#b98c51", dark: "#524346", hair: "#241e29", glint: "#61474a" },
  { light: "#f7ccae", coat: "#b85951", dark: "#70333d", hair: "#512b24", glint: "#f1a259" },
  { light: "#d4e2ed", coat: "#586384", dark: "#2a334b", hair: "#c4c6cb", glint: "#edf9fd" },
  { light: "#d8eb96", coat: "#678154", dark: "#344635", hair: "#342932", glint: "#a65c68" },
  { light: "#f4e6cd", coat: "#455266", dark: "#242638", hair: "#231d2c", glint: "#55414b" },
  { light: "#ece3c8", coat: "#86a7ad", dark: "#394c60", hair: "#332b36", glint: "#7f7273" },
  { light: "#fce7cc", coat: "#984951", dark: "#52283f", hair: "#42303d", glint: "#b3928a" },
  { light: "#b7eee7", coat: "#316960", dark: "#193741", hair: "#172735", glint: "#4d6678" },
  { light: "#fff1a1", coat: "#ddaa31", dark: "#895724", hair: "#50322b", glint: "#875235" },
  { light: "#cee1ed", coat: "#467789", dark: "#253449", hair: "#201c29", glint: "#835159" },
  { light: "#8ed6cd", coat: "#3b5360", dark: "#192639", hair: "#202435", glint: "#394757" },
  { light: "#ffc457", coat: "#64677b", dark: "#353047", hair: "#271f21", glint: "#574647" },
  { light: "#f2f4ec", coat: "#d8dddb", dark: "#86858d", hair: "#f0eee1", glint: "#ffffee" },
  { light: "#cddfa5", coat: "#437767", dark: "#1e3939", hair: "#3c2c33", glint: "#795253" },
  // The uniforms in the mall share a coat colour, independent of dialogue.
  { light: "#92b5c6", coat: "#2c485e", dark: "#19253f", hair: "#252835", glint: "#68554a" },
  { light: "#fbe0d3", coat: "#c2816b", dark: "#743a38", hair: "#3f2936", glint: "#855453" },
  { light: "#8ab8d2", coat: "#345771", dark: "#1b3147", hair: "#182437", glint: "#3e5167" },
  { light: "#f3d7a7", coat: "#8a6749", dark: "#533b30", hair: "#8b8986", glint: "#d6c5a3" },
  { light: "#ffcee0", coat: "#e76083", dark: "#90394d", hair: "#402938", glint: "#804347" },
  { light: "#fff6a0", coat: "#a29038", dark: "#514524", hair: "#59402f", glint: "#b68449" },
  { light: "#cee6ef", coat: "#809eb8", dark: "#293849", hair: "#1f2231", glint: "#454e56" },
  { light: "#f8f6cf", coat: "#eeb858", dark: "#9e5336", hair: "#663d31", glint: "#cb7a4e" },
  { light: "#e8bb8d", coat: "#a05e36", dark: "#6a3d30", hair: "#49372a", glint: "#884d35" },
  { light: "#9ee6d6", coat: "#408679", dark: "#1c504f", hair: "#483443", glint: "#877461" },
  { light: "#ffcf94", coat: "#7a354b", dark: "#421d37", hair: "#392d3c", glint: "#97695b" },
  { light: "#fdead0", coat: "#b46058", dark: "#581e2c", hair: "#252734", glint: "#3a4555" },
  { light: "#9ee6d6", coat: "#408679", dark: "#1c504f", hair: "#1d2434", glint: "#514259" },
  { light: "#ffc6ca", coat: "#ac6c80", dark: "#623552", hair: "#2f2535", glint: "#896461" },
  { light: "#89d8ff", coat: "#2970a0", dark: "#253c54", hair: "#16192a", glint: "#504b56" },
  { light: "#f8c07d", coat: "#d2814a", dark: "#895141", hair: "#5c402c", glint: "#896647" },
  { light: "#a3cef4", coat: "#3d648e", dark: "#1c3152", hair: "#222237", glint: "#5c5461" },
];

function role(c: Person) {
  return c.id === "R01" ? 0 : c.id === "R02" ? 1 : c.id === "R03" ? 2 : c.order===5 ? 27 : 3 + c.order % 2;
}
/** The jointed stage uses the same portrait, clothes and handedness as the roster. */
export function spriteParts(c:Person, uniform?:number) {
  const index=uniform!==undefined && looks[uniform] ? uniform : role(c);
  return {index,colors:looks[index],portrait:head(index)};
}
export const nameColor = (c: Person) => c.alive ? looks[role(c)].light : "#bcc6cc";

// Hand-pixelled three-quarter profiles. Kept separate from the body so the head
// can turn and dip while a foot remains planted or the hands work on a prop.
const heads = [
  [
    ".......xx..xxxx.....",
    "....xxxahxxaaahxx...",
    "..xxaahhhhhhhhhhax..",
    ".xahhhhhhhhaahhhhax.",
    "..xahhaahhhhhhhhhhx.",
    ".xahhhhahhhhhxhahhhx",
    "xahhhhhhhxhhxssxhhx.",
    ".xhhhhhhxshxssssxhhx",
    ".xhhhhhxsstsssssshx.",
    ".xhhxhxxxxxxxxxxxxx.",
    "..xhtshxwxsxffxwxfx.",
    "..xhxtsxfesxssxfesx.",
    "...xhxtsxxxssssxxxsx",
    "....xxtttsssssssssx.",
    "......xxstsssssxxx..",
    "........xxxxxxx.....",
  ],
  [
    "....................",
    ".....xxxxxxxxxxx....",
    "...xxaaaaaaaaaaaxx..",
    "..xahhhhhhhhhhhhhx..",
    ".xahhhhhhhhhhhhhhhx.",
    ".xahhhhhhhhhhhhhhhx.",
    ".xhhhhhxxtttttttthx.",
    ".xhhhhhxtsssssssssx.",
    ".xhhhhhssxxxsssxxsx.",
    ".xhhttxsssssssssssx.",
    ".xhxtsxsswesssswexx.",
    "..xxttxsssesssssesx.",
    "...xxxttssssstssssx.",
    ".....xtttsssssssctx.",
    "......xxcttcttccxx..",
    "........xxxxxxxx....",
  ],
  [
    ".......xxxxxxx......",
    ".....xxaaaaaaaxx....",
    "...xxahhhhhhhhhaax..",
    "..xahhhhhhhhhhhhahx.",
    ".xahhhhhaahhhhhhhhx.",
    ".xahhhhhhhhhhxhahhhx",
    "xahhhhhhhhhhxssxhhhx",
    ".xhhhhhhhhhxssssxhx.",
    ".xhhhhhhhxtsssssshx.",
    "..xhhtxhxsssssssssx.",
    "..xxtsxsswesssswexx.",
    "...xthhsssesssssesx.",
    "....xhhstrrssssrrsx.",
    "....xhxttssssssssx..",
    "....xx..xtsssssxx...",
    ".........xxxxxx.....",
  ],
];
const headCache = new Map<number, HTMLCanvasElement>();
function head(index: number) {
  const cached = headCache.get(index);
  if (cached) return cached;
  const colors = looks[index];
  const pixels: Record<string, string> = {
    x: ink, h: colors.hair, a: colors.glint, s: skin, t: shade,
    f: "#c2c5b9", w: "#fff7dd", e: "#261f2a", c: "#835248", r: "#eb846b",
  };
  const cv = document.createElement("canvas");
  cv.width = 20;
  cv.height = 16;
  const ctx = cv.getContext("2d")!;
  heads[index % 3].forEach((row, y) => [...row].forEach((key, x) => {
    if (pixels[key]) {
      ctx.fillStyle = pixels[key];
      ctx.fillRect(x, y, 1, 1);
    }
  }));
  headCache.set(index, cv);
  return cv;
}

function rect(g: Brush, color: string, x: number, y: number, w: number, h: number) {
  g.fillStyle = color;
  g.fillRect(Math.round(x), Math.round(y), w, h);
}

function limb(g: Brush, color: string, x: number, y: number, dx: number, dy: number, size: number) {
  const n = Math.max(1, Math.abs(dx), Math.abs(dy));
  for (const [width, fill] of [[size + 2, ink], [size, color]] as const) {
    for (let i = 0; i <= n; i++) {
      rect(g, fill, x + dx * i / n - (width >> 1), y + dy * i / n - (width >> 1), width, width);
    }
  }
}

function spark(g: Brush, x: number, y: number, color: string, r: number) {
  rect(g, color, x - r, y, r * 2 + 1, 1);
  rect(g, color, x, y - r, 1, r * 2 + 1);
  rect(g, "#fff9dc", x, y, 1, 1);
}

function tool(g: Brush, pose: Pose, x: number, y: number, t: number, action:string) {
  g.save();
  g.translate(x, y);
  if(pose==="use" && /手机|回拨|电话|打给|通话/.test(action)){
    rect(g,ink,0,-10,7,13);rect(g,"#457486",1,-9,5,10);
    rect(g,"#8bf4ef",2,-8,3,1);rect(g,"#f18a6b",2,-1,3,1);
    for(let i=0;i<3;i++)rect(g,"#eaffff",2+i,-5,1,1+Math.round(Math.abs(Math.sin(t/90+i))*2));
  }else if(pose==="use" && /钥匙/.test(action)){
    rect(g,ink,0,-3,8,7);rect(g,"#f2c776",1,-2,6,5);rect(g,ink,2,-1,4,3);
    for(let i=0;i<2;i++){
      const k=1+i*4+Math.round(Math.sin(t/220+i));
      rect(g,"#ead5a5",k,3,2,7-i);rect(g,"#c79356",k,8-i,4,2);
    }
  }else if(pose==="use" && /对讲机/.test(action)){
    rect(g,ink,0,-8,7,12);rect(g,ink,5,-13,1,6);
    rect(g,"#475572",1,-7,5,10);rect(g,"#c5feb1",2,-6,3,2);
    rect(g,ink,2,-2,3,1);rect(g,ink,2,0,3,1);
  }else if(pose==="use" && /工牌|刷卡|门禁|门卡|保安证|值班证|工作证/.test(action)){
    rect(g,ink,0,-8,8,12);rect(g,"#ffedca",1,-7,6,10);
    rect(g,"#2d938e",1,-7,6,2);rect(g,"#526480",2,-4,2,4);
  }else if(pose==="use" && /扣子|小兜|箱底/.test(action)){
    rect(g,shade,0,-2,5,2);rect(g,skin,0,-3,4,2);
  }else if ((pose==="loot"||pose==="use") && /剪刀|剪子|剪开|剪断/.test(action)){
    const open=1+Math.round(Math.sin(t/186));
    for(const dir of [-1,1]){
      rect(g,ink,0,dir*2-1,4,3);rect(g,"#d18d56",1,dir*2,2,1);
      limb(g,"#dae3ea",4,0,8,dir*open,1);
    }
    rect(g,"#edb66d",4,0,2,1);
  }else if((pose==="loot"||pose==="use"||pose==="read") && /凭条|车票|存根|号牌|标签|封包|纸条|原单/.test(action)){
    rect(g,ink,0,-6,10,8);rect(g,"#ffe0a6",1,-5,8,6);
    rect(g,"#bd4236",2,-4,2,4);rect(g,"#9b6b41",5,-4,3,1);rect(g,"#9b6b41",5,-2,2,1);
  }else if((pose==="loot"||pose==="use") && /针|麻线|线轮|缝|绕线/.test(action)){
    rect(g,ink,0,-6,6,8);rect(g,"#efd4a4",1,-5,4,6);
    rect(g,"#cf5849",0,-4,6,4);
    for(let i=0;i<10;i++)rect(g,"#ef9682",5+i,Math.round(1.6*Math.sin(t/245+i*.5))-1,1,1);
    limb(g,"#e0e4eb",13,-3,2,5,1);
  }else if (pose === "search") {
    // Hand torch and a short cone that sweeps the floor.
    g.rotate(.34 + Math.sin(t / 230) * .24);
    const cone = g.createLinearGradient(6, 0, 57, 0);
    cone.addColorStop(0, "#fff1aaac");
    cone.addColorStop(1, "#ffe79600");
    g.fillStyle = cone;
    g.beginPath();
    g.moveTo(6, -2); g.lineTo(56, -14); g.lineTo(56, 14); g.lineTo(6, 2);
    g.fill();
    rect(g, ink, -1, -2, 8, 5);
    rect(g, "#8b9daf", 0, -1, 5, 2);
    rect(g, "#ffefa6", 6, -2, 2, 5);
  } else if (pose === "read") {
    rect(g, "#733426", -3, -5, 13, 7);
    rect(g, "#ffe5a8", -3, -6, 6, 6);
    rect(g, "#fffae4", 4, -6, 6, 6);
    rect(g, "#c8955a", 3, -5, 1, 6);
    rect(g, "#aa7653", 5, -4, 4, 1);
    rect(g, "#aa7653", 5, -2, 3, 1);
    rect(g, "#fff9c7", 2 + Math.round(Math.sin(t / 145) * 3), -7, 2, 5);
  } else if (pose === "loot" || pose === "use") {
    rect(g, "#a76b24", 2, -4, 4, 5);
    rect(g, "#ffca54", 3, -5, 3, 4);
    spark(g, 5, -5, "#fff0ac", 2 + Math.round(Math.sin(t / 90)));
  } else if (pose === "hit") {
    rect(g, ink, -1, -4, 10, 9);
    rect(g, "#ad3c31", 0, -3, 8, 7);
    rect(g, "#fe7957", 2, -3, 6, 4);
    rect(g, "#ffd5a0", 4, -3, 3, 1);
    rect(g, "#f0dfca", -1, -2, 2, 5);
  }
  g.restore();
}

export function drawPerson(g: Brush, c: Person, pose: Pose, dir: number, t: number, progress: number, uniform?: number, action="") {
  const index = uniform ?? role(c), colors = looks[index], broad = index === 1 || uniform === 4 || uniform === 7 || index===13 ? 1 : 0;
  const walking = pose === "walk" || pose === "arrive";
  const gait = walking ? Math.sin(t / 86 + c.order * 1.2) : 0;
  const beat = Math.sin(t / 230 + c.order);
  const crouch = (pose === "search" || pose === "use" || pose === "read") ? 3 : 0;
  const fall = !c.alive ? 1 : pose === "down" ? Math.min(1, progress * 1.6) : 0;
  const strike = pose === "hit" ? Math.sin(Math.PI * progress) ** 8 : 0;
  const wound = pose === "hurt" ? Math.sin(Math.PI * progress) : 0;
  const step = Math.round(gait * 4), bob = walking ? (Math.abs(gait) > .6 ? -1 : 0) : (beat > .45 ? -1 : 0);
  const lean = Math.round(strike * 6 - wound * 5) + crouch;
  const shoulder = -19 + bob + crouch - broad;
  const reaching = ["talk", "use", "read", "search", "hit", "loot"].includes(pose);
  const handX = reaching ? 9 + Math.round(strike * 5 + beat) : 5 - step;
  const handY = reaching ? shoulder - (pose === "loot" ? 6 : 0) + Math.round(beat * 2) : shoulder + 6;

  g.save();
  g.scale(dir, 1);
  rect(g, "#060c19a6", -13, -2, 26, 4);
  rect(g, "#060a14ae", -9, -1, 19, 2);
  if (fall) {
    g.translate(Math.round(fall * 14), -Math.round(fall * 10));
    g.rotate(-fall * Math.PI / 2);
    g.globalAlpha = 1 - fall * .32;
  }
  // Opposed leg swing with a lifted trailing boot.
  for (const side of [1, -1]) {
    const x = side * (3 + step);
    const lift = walking && side * Math.cos(t / 86 + c.order * 1.2) > .1 ? 2 : 0;
    limb(g, side > 0 ? "#263247" : "#394960", side * 3, -10 + crouch, step * side, 7 - crouch - lift, 4);
    rect(g, ink, x - 3, -5 - lift, 7, 6);
    rect(g, "#63534d", x - 2, -4 - lift, 4, 2);
    rect(g, "#a6a1a0", x, -2 - lift, 3, 1);
  }
  g.translate(lean, 0);
  limb(g, colors.dark, 4, shoulder, handX - 4, handY - shoulder, 4);
  rect(g, skin, handX - 1, handY - 1, 3, 3);
  if (reaching) tool(g, pose, handX + 1, handY, t,action);

  // Field jacket, belt, backpack and the three portrait-specific silhouettes.
  rect(g, ink, -9 - broad, shoulder - 2, 16 + broad * 2, 15);
  rect(g, colors.dark, -8 - broad, shoulder - 1, 14 + broad * 2, 13);
  rect(g, colors.coat, -4 - broad, shoulder - 1, 10 + broad * 2, 11);
  rect(g, colors.light, 3, shoulder - 1, 1, 11);
  rect(g, "#212330", -6, shoulder + 7, 13, 2);
  rect(g, "#c59a5c", 2, shoulder + 7, 3, 2);
  rect(g, "#5c4540", -10 - broad, shoulder, 4, 8);
  rect(g, "#b39168", -10 - broad, shoulder, 4, 2);
  limb(g, colors.coat, -5 - broad, shoulder + 1, reaching ? 4 : step, reaching ? 3 : 6, 4);
  rect(g, colors.light, -7 - broad, shoulder, 4, 2);
  rect(g, shade, -6 - broad + (reaching ? 4 : step), shoulder + (reaching ? 5 : 8), 4, 3);
  rect(g, skin, -5 - broad + (reaching ? 4 : step), shoulder + (reaching ? 5 : 8), 3, 2);
  if (index === 0) {
    rect(g, "#a34822", -10, shoulder - 2, 17, 4);
    rect(g, "#ffb749", -7, shoulder - 2, 14, 2);
    rect(g, "#b85223", -11, shoulder, 5, 3);
    rect(g, "#f79332", -13, shoulder + 1 + bob, 5, 2);
    rect(g, "#ffba52", -15, shoulder + 3 + bob, 4, 2);
    rect(g, "#e0752c", -14, shoulder + 5 + bob, 2, 1);
  } else if (index === 1) {
    rect(g, "#fe7447", -8, shoulder + 1, 5, 2);
    rect(g, "#88bef2", -7, shoulder - 3, 14, 2);
  } else if (index === 2) {
    rect(g, "#edffe9", -7, shoulder + 2, 5, 1);
    rect(g, "#edffe9", -5, shoulder, 1, 5);
    limb(g, colors.hair, -8, shoulder - 11, -5 - bob, 10 + bob, 5);
    rect(g, "#9df2c3", -12, shoulder - 10, 4, 2);
  }
  if(pose==="look"||pose==="turn"){
    const lift=Math.min(1,Math.max(0,(progress-.12)*4),Math.max(0,(1-progress)*5));
    g.save();
    g.translate(0,shoulder-1);
    g.rotate(-(pose==="look"?.52:.16)*lift);
    g.drawImage(head(index),-10,-16);
    g.restore();
  }else g.drawImage(head(index), -10, shoulder - 17 + (crouch ? 2 : 0));
  if(index===12 || index===13){
    rect(g,colors.light,-7,shoulder+3,5,3);
    rect(g,colors.light,-3,shoulder,6,2);
    rect(g,colors.light,2,shoulder+1,2,6);
    if(index===12)rect(g,"#f3c465",-4,shoulder+3,4,2);
    else rect(g,"#465153",-4,shoulder+4,4,3);
  }else if(index===14){
    rect(g,ink,-13,shoulder-17,8,8);
    rect(g,colors.hair,-12,shoulder-16,6,6);
    rect(g,colors.glint,-11,shoulder-16,3,1);
    rect(g,"#ede1b4",-7,shoulder+2,5,2);
    rect(g,"#fffde5",-7,shoulder+1,2,2);
    rect(g,"#c4b6a6",-1,shoulder+3,4,5);
  }else if(index===19){
    rect(g,ink,-9,shoulder-19,18,7);rect(g,"#ca7c24",-9,shoulder-17,18,5);
    rect(g,"#fdb939",-8,shoulder-18,16,6);rect(g,"#ffd973",-5,shoulder-18,3,5);
    rect(g,ink,-10,shoulder-13,22,3);rect(g,"#fbb543",-9,shoulder-13,21,2);
    rect(g,colors.light,-5,shoulder+5,10,2);
  }else if(index===20){
    rect(g,colors.light,-5,shoulder-11,12,9);rect(g,colors.coat,6,shoulder-10,3,8);
    rect(g,ink,4,shoulder-7,1,1);
    rect(g,colors.light,-7,shoulder-1,14,18);
    rect(g,colors.coat,-6,shoulder+1,3,14);rect(g,colors.coat,2,shoulder+4,2,12);
  }else if(index===18){
    rect(g,ink,-13,shoulder-3,6,14);rect(g,"#d49d36",-12,shoulder-2,4,12);
    rect(g,ink,-8,shoulder-9,19,7);rect(g,"#8dbbcc",-7,shoulder-8,17,5);
    rect(g,"#2c4651",-6,shoulder-7,15,3);
    rect(g,"#8eced6",-4,shoulder-7,6,1);rect(g,"#f5e37b",4,shoulder-7,2,2);
    rect(g,ink,3,shoulder-3,6,5);rect(g,"#808887",4,shoulder-2,3,2);
  }else if(index===17){
    limb(g,colors.hair,-7,shoulder-10,-4,7+bob,4);
    rect(g,"#da9158",-10,shoulder-10,3,2);
    rect(g,"#c3cbbd",-4,shoulder+2,7,2);
    rect(g,"#e2c071",-3,shoulder+6,3,2);
  }else if(index===16){
    rect(g,ink,-9,shoulder-20,16,6);
    rect(g,colors.coat,-9,shoulder-18,17,7);
    rect(g,colors.light,-7,shoulder-19,12,2);
    rect(g,colors.coat,-11,shoulder-15,5,16);
    rect(g,colors.dark,-8,shoulder-11,18,10);
    rect(g,ink,-6,shoulder-11,15,9);
    rect(g,colors.light,-10,shoulder-12,2,10);
    rect(g,colors.light,-8,shoulder+5,14,2);
  }
  if(index===21 || index===17 && c.name==="程杏"){
    for(let j=0;j<10;j++)rect(g,"#cbaf6d",5-j,shoulder+j,2,2);
    rect(g,ink,-10,shoulder+6,12,8);rect(g,"#266842",-9,shoulder+7,10,6);
    rect(g,"#54975f",-9,shoulder+7,10,3);rect(g,"#edd087",-5,shoulder+9,2,2);
  }
  if (uniform === 4 || uniform === 5 || uniform === 6) {
    rect(g, "#721e39", -11, shoulder - 12, 21, 3);
    rect(g, "#e6534a", -10, shoulder - 12, 19, 1);
    rect(g, "#fee294", 4, shoulder - 12, 2, 3);
    rect(g, "#be3344", -15, shoulder - 10 + bob, 6, 2);
    if(uniform===6){
      rect(g,ink,handX-1,handY-3,7,7);
      rect(g,"#b93138",handX,handY-2,5,5);rect(g,"#ff956d",handX+1,handY-2,3,1);
    }
  }
  if (pose === "talk" && beat > 0) rect(g, "#82392b", 4, shoulder - 4, 2, 1);
  if (pose === "heal" || pose === "hurt" || strike > .45) {
    for (let i = 0; i < 5; i++) {
      const phase = (progress + i / 5) % 1;
      spark(g, Math.round(Math.cos(1.9 * i) * 13), -Math.round(phase * 38),
        pose === "heal" ? "#89ffb3" : strike ? "#ffedbc" : "#ff726c", 2);
    }
  }
  g.restore();
}

function recycler(g: Brush, t: number, brass: string, bob: number) {
  // The two banks of legs alternate. The abacus beads slide across three rods.
  for (const side of [-1,1]) {
    for (let k=0;k<3;k++) {
      const step = Math.round(2*Math.sin(t/160+k*2+side));
      const joint = (13+4*k)*side;
      limb(g,"#963d30",side*6,-13,joint-side*6,-3+k*2,3);
      limb(g,"#d94031",joint,-16+k*2,side*(2+step),14-k*2,3);
    }
    const dy = bob*side;
    limb(g,"#b52c24",side*10,-20,side*10,-6+dy,4);
    rect(g,ink,side*21-7,-34+dy,14,11);
    rect(g,"#ed582f",side*21-6,-33+dy,12,8);
    rect(g,brass,side*21-6,-33+dy,10,2);
    rect(g,ink,side*21-2,-34+dy,3,4+dy);
    rect(g,ink,side*7-3,-32+bob,6,11);
    rect(g,"#fef7ad",side*7-2,-31+bob,4,4);
  }
  g.translate(0,bob);
  rect(g,ink,-15,-25,30,18);
  rect(g,"#ef6435",-14,-24,28,13);
  rect(g,brass,-12,-23,24,2);
  rect(g,"#502129",-11,-20,22,11);
  for (let i=0;i<3;i++) {
    const y=-18+3*i;
    rect(g,"#af7751",-10,y,20,1);
    for (let k=0;k<3;k++) rect(g,brass,k*4-5+Math.round(4*Math.sin(t/290+i)),y-1,3,3);
  }
}

function floodGate(g: Brush, t: number, brass: string, bob: number) {
  const drop = Math.round(5 * Math.sin(t/800)**4);
  for (const offset of [-9,7]) {
    rect(g,ink,offset-2,-110,7,86+drop);
    rect(g,"#596678",offset-1,-110,4,86+drop);
    rect(g,"#b0c8c9",offset,-110,1,86+drop);
  }
  g.translate(0,drop+bob);
  rect(g,ink,-14,-41,28,20);
  rect(g,"#925124",-13,-40,26,16);
  rect(g,brass,-11,-39,22,3);
  rect(g,ink,-10,-35,20,7);
  rect(g,"#fb603d",-9,-34,18,4);
  rect(g,"#fffac9",Math.round(7*Math.sin(t/220))-2,-34,4,3);
  rect(g,ink,-22,-26,44,14);
  rect(g,brass,-21,-25,42,10);
  for (let k=0;k<5;k++) {
    const x=-18+k*8;
    for (let dy=0;dy<6;dy++) rect(g,ink,x+2-(dy>>1),-23+dy,4,1);
    rect(g,ink,x-1,-13,7,7);
    rect(g,"#a7b0bd",x,-13,5,6);
    rect(g,"#4c5362",x,-12,2,5);
  }
}

export function drawEnemy(g: Brush, name: string, x: number, y: number, t: number, hit: boolean) {
  if (/铜锁|拳王|裁判机|裁判械|裁判铁|回收蟹|清障架/.test(name)) {
    g.save();
    g.translate(x, y);
    const bob = Math.round(Math.sin(t / 240));
    const brass = hit ? "#fff5b1" : "#eeb266";
    rect(g, "#020815aa", -21, -2, 42, 4);
    if (name.includes("回收蟹")) {
      recycler(g,t,brass,bob);
    } else if (name.includes("清障架")) {
      floodGate(g,t,brass,bob);
    } else if (/铜锁|拳王/.test(name)) {
      for (const sign of [-1, 1]) {
        limb(g, "#405365", sign * 6, -18, sign * 2, 14, 8);
        rect(g, "#2a3446", sign * 8 - 7, -6, 12, 5);
        rect(g, brass, sign * 8 - 6, -5, 8, 1);
      }
      g.translate(0, bob);
      rect(g, ink, -9, -46, 17, 14);
      rect(g, "#85604b", -8, -45, 15, 11);
      rect(g, brass, -7, -45, 12, 2);
      rect(g, ink, -9, -42, 13, 5);
      rect(g, "#f45c45", -9, -41, 10, 2);
      rect(g, ink, -15, -35, 30, 21);
      rect(g, "#425567", -14, -33, 28, 16);
      rect(g, "#233340", -14, -30, 18, 11);
      rect(g, brass, -11, -29, 6, 5);
      rect(g, "#443123", -10, -28, 4, 4);
      rect(g, brass, -12, -26, 8, 6);
      rect(g, "#743728", -9, -25, 2, 4);
      for (const sign of [-1, 1]) {
        limb(g, "#53483d", sign * 14, -31, sign * 4, 15 + bob, 8);
        rect(g, "#944326", sign * 14 - 5, -35, 11, 8);
        rect(g, brass, sign * 14 - 4, -35, 8, 2);
        rect(g, "#2c3747", sign * 18 - 5, -21, 11, 10);
        rect(g, brass, sign * 18 - 5, -20, 11, 2);
      }
    } else {
      for (const side of [-1,1]) for (let i=3; i>=0; i--) {
        const dx = side * (10 + i * 4);
        const dy = -15 - i * 4 + bob;
        limb(g, "#646d73", 0, -17, dx, dy + 17, 3);
        limb(g, "#7a4e38", dx, dy, side * 4, -dy - 2, 3);
        rect(g, brass, dx - 2, dy - 2, 5, 4);
      }
      g.translate(0, bob);
      rect(g, ink, -13, -33, 26, 21);
      rect(g, "#53616d", -12, -31, 24, 16);
      rect(g, brass, -10, -31, 20, 2);
      rect(g, ink, -11, -27, 18, 10);
      rect(g, "#e7523c", -9, -26, 10, 8);
      rect(g, "#ffebad", -8, -24, 4, 4);
    }
    if (hit) for (let i=0; i<8; i++) {
      spark(g, -12 + Math.sin(i * 2.4 + t / 90) * 16, -22 + Math.cos(i * 2.4 + t / 90) * 14, "#ffe580", i % 3 + 1);
    }
    g.restore();
    return;
  }
  const glow = hit ? "#ff9e69" : "#70374d";
  rect(g, "#10091799", x - 15, y - 2, 30, 4);
  const top = y - 38 + Math.round(Math.sin(t / 290) * 2);
  rect(g, glow, x - 10, top, 18, 25);
  rect(g, "#1c1525", x - 8, top + 1, 15, 23);
  for (let i = -4; i <= 4; i++) rect(g, i % 2 ? "#301e33" : "#24132a", x + i * 3, top + 15, 3, 16 + (i * i % 5));
  rect(g, "#ff5666", x - 9, top + 8, 4, 2);
  rect(g, "#ff5666", x - 2, top + 8, 3, 2);
}
