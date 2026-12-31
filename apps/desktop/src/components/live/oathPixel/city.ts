// 《誓约之血》 by SimonNisk · CC BY-NC-SA 4.0
// Original 480×270 pixel backgrounds for this local adaptation.
import { Pixel } from "./city/pixel";
import { office } from "./city/office";
import { campus, hall } from "./city/day";
import { yard, roof } from "./city/air";
import { archive, board } from "./city/tower";
import { street } from "./city/street";
import { entry, bedroom, garage } from "./city/villa";
import { casino, booth, club } from "./city/casino";
import { bridge } from "./city/bridge";
import { lobby, study, mayor } from "./city/institute";
import { inbound, freight } from "./city/freight";
import { duct } from "./city/duct";
import { woods, towerGate, outside } from "./city/woods";
import { chamber, evidence, samples } from "./city/lab";

// Static targets on the 480 × 270 grid. Pairs are (x,y). Doors use the sill,
// handheld items use the centre of the supporting surface. Keep actors'
// ground contacts in x=86..394, y=133..220. Dialogue focus is (240,153).
// 残梦事务所   左门(72,87) 百叶窗[166..314,4..60] 桌(240,100) 桌下(240,128) 电脑(45,117)
// 河畔大学     捐赠照片(126,64) 馆门(254,96) 台阶(254,116) 长椅(138,120)/(370,119)
// 城市展厅     规划图(240,36) 沙盘(240,90) 展柜(42,134)/(437,134)
// 犀牛停机坪   起降(240,153) 卷帘门(75,109) 风向袋(274,38)
// 大厦天台     起降(240,153) 绳扣(138/159/180/300/321/342,220) 外沿 y=233
// 七十八层档案室 玻璃(135,48) 推车(168,97) 油画(258,44) 磨砂门(337,98)
// 董事会议厅   门(42,106) 桌(234,94) 电脑(234,76) 投影[372..457,21..81] 幕墙(272,36)
// 女王大街     商场(239,110) 斑马线(112,181) 远车道向右 y=157 近车道向左 y=213
// 别墅玄关     钢门[178..302,6..100] 登记簿(117,94) 花盆(57,132) 楼梯(410,113)
// 二楼卧室     窗闩(73,54) 枕头(196,57)/(281,57) 床沿(240,119) 唱机(353,82)
// 后院车库     铁门通道[194..295,108] 后门(402,109) 诊所(298,38)
// 钻石赌场     正门(68,98) 员工门(375,98) 读卡器(340,64) 检修梯(444,110) 通风口(444,17)
//              金翼(157,60)/(221,60) 骰桌(38,160) 冰盘(422,158) 五号门(299,98)
// 五号包间     门缝(48,98) 货单(234,96) 酒杯(284,92)
// 舞池         吧台(59,102) 音响台(235,69) 吊灯(235,29) 读卡器(455,69) 后门(409,106)
// 跨河大桥     护栏 y=120/240 横向全宽路面 y=129..236 双车道均向右 y=157/210
// 地下书房     电梯(136,101) 录音机(199,87) 相册(284,92) 保温箱(344,86) 床(41,128)
// 市长办公室   门(56,102) 窗帘[330..467,10..89] 蜡(360,102) 杯(396,96)
// 集装箱堆场   吊箱[163..315,34..90] 下方(239,153) 排水沟 y=238
// 河畔大学夜间 三部电梯(130/240/350,105) 中间读卡槽(287,72) 讲师名录(40,55) 器材室(439,109)
// 跨河大桥白天 码头方向牌(132,42) 信号灯 x=341/367/393 红黄绿灯 y=40/51/62
// 试验大厅     办公室[6..84,8..100] 录音机(43,68) 大门[200..279,19..110] 空筒 x=114/162/318/366
//              左侧证物库(36,210) 右侧样本室(443,210) 前景按人数沿 y=174 横向排筒
// 证物库       倒柜(141,98) 汇款单(124,119) 碎纸机(350,78)
// 样本室       银盘 x=22+54*n y=39/95 破笼口(438,163)
// 龙柳林道     栅栏锁(104,82) 倒牌[340..393,108..129] 河沿(419,152)
// 白塔正门     塔门[186..291,46..120] 刷卡机(170,85) 值班室登记表(118,98)
// 基地出口     铁门覆盖框[140..340,27..120] 开关(369,81) 徽记(79,65)
// 地下水道     铁梯(319,116) 第七级(319,59) 发光水池[74..254,30..110] 告示(228,91)
type Variant = "day"|"night";
const rooms = new Map<string,(p:Pixel,time?:Variant)=>void>([
  ["残梦事务所",office], ["河畔大学",(p,time)=>(time==="night"?lobby:campus)(p)], ["城市展厅",hall],
  ["犀牛停机坪",yard], ["大厦天台",roof], ["七十八层档案室",archive],
  ["董事会议厅",board], ["女王大街",street],
  ["别墅玄关",entry], ["二楼卧室",bedroom], ["后院车库",garage],
  ["钻石赌场",casino], ["五号包间",booth], ["舞池",club], ["跨河大桥",(p,time)=>(time==="day"?inbound:bridge)(p)],
  ["地下书房",study], ["市长办公室",mayor], ["集装箱堆场",freight],
  ["龙柳林道",woods], ["白塔正门",towerGate], ["地下水道",duct],
  ["试验大厅",chamber], ["证物库",evidence], ["样本室",samples], ["基地出口",outside],
]);

/** Paint one native-resolution background. Cache by both room and variant. */
export function drawCity(g:CanvasRenderingContext2D,room:string,variant?:Variant):boolean {
  const draw=rooms.get(room);
  if(!draw)return false;
  const p=new Pixel(room);
  draw(p,variant);
  g.putImageData(p.image,0,0);
  return true;
}
