// The row order is the same as the four strips in each local WebP atlas.
// No room details come from the map or from an unrevealed branch of a script.
const groups: [string,string,string[]][] = [
  ["请再上来一位","s08-theatre",["台口","道具间","放映间","舞台"]],
  ["末班渡船","s08-ferry",["南岸码头","北岸码头","江心趸船","下游老渡口"]],
  ["偷天换日","s08-repair",["修鞋摊背后"]],
  ["偷天换日","s07-mall",["中庭","监控室","员工通道","保安岗"]],
  ["偷天换日","s07-annex",["","","","卸货口"]],
  ["妈妈来过了","s07-garden",["幼儿园门口","向日葵班"]],
  ["妈妈来过了","s07-annex",["午睡室","后院"]],
  ["第三个劫匪","s07-jewel",["营业厅","卷帘门","经理室","警戒线"]],
  ["第三个劫匪","s07-annex",["","","维修间"]],
  ["零点退房","rain-house",["夜班前台","行李房","布草间","十七号柜"]],
  ["零点退房","rain-road",["廊下公话","发车雨棚","末班车"]],
  ["无光的灯塔","beacon",["卸货栈桥","旧报务室","空灯室"]],
  ["闹鬼屋","rain-house",["","","朝南客厅"]],
  ["闹鬼屋","estate",["","北楼梯"]],
  ["闹鬼屋","doubletake",["夹层小院"]],
  ["闹鬼屋","rain-road",["防盗门"]],
  ["替身先杀青","doubletake",["对白街","玻璃棚","剪辑台","散场门"]],
  ["替身先杀青","rollcall",["","","拟音间"]],
  ["雪线来电","snow",["雪场话务棚","封道岗","","隔音廊"]],
  ["雪线来电","paper",["","道班灶间"]],
  ["纸人开席","paper",["沿河灶棚","纸扎铺","拆迁席"]],
  ["纸人开席","other",["","渡口","","过水巷"]],
  ["请勿替人答到","station1",["","旧泳馆"]],
  ["请勿替人答到","station3",["","","","干池"]],
  ["请勿替人答到","station2",["","跳台底"]],
  ["请勿替人答到","rain-house",["","","","更衣道"]],
  ["请勿替人答到","checkout",["","淋浴间"]],
  ["存档点失火了","checkpoint",["旧赛道","发车棚","风箱弯","交邮台"]],
  ["存档点失火了","station2",["","","倒行区"]],
  ["锈海擂台","ring",["双角拳台","验气台","看台底舱","浮筒坡道"]],
  ["锈海擂台","station2",["岸吊驾驶室"]],
  ["沉城第九站","station1",["玻璃站","断桥站","白杨站","城根站"]],
  ["沉城第九站","station2",["","倒挂站","","午市站"]],
  ["沉城第九站","rain-house",["","","第九站"]],
  ["沉城第九站","station3",["屋顶邮局","煤渣站","天台晾场"]],
  ["沉城第九站","rollcall",["学堂站"]],
  ["沉城第九站","checkpoint",["日出街"]],
  ["无光的灯塔","beacon",["滩头","守望屋","灯室","潮下岩窟"]],
  ["闹鬼屋","estate",["街道","门厅","书房","地窖"]],
  ["雪线来电","snow",["接线室","救援台","空车厢","制动廊"]],
  ["纸人开席","paper",["喜棚","许家后厨","长辈席","喜堂"]],
  ["纸人开席","other",["矮桌","花桥"]],
  ["锈海擂台","ring",["断浪擂台","中场台","龙骨舱","授奖台"]],
  ["零点退房","checkout",["长明前台","送洗口","值夜柜","旋转门"]],
  ["请勿替人答到","rollcall",["三机厂夜校","听写角","校广播室","毕业课"]],
  ["存档点失火了","checkpoint",["新手街","一格市集","回收井","地图边缘"]],
  ["替身先杀青","doubletake",["飘雨街","轨道机位","底片房","杀青席"]],
  ["沉城第九站","station1",["终点以东","断口车门","白棚病区","检修井台"]],
  ["沉城第九站","station2",["救援总机","清障架下","折返岔口","倒行月台"]],
  ["沉城第九站","station3",["高架瞭台","尾车砂厢","脱钩台"]],
];

export function backdrop(world:string,room:string):readonly [string,number] {
  for (const [story,file,rooms] of groups) {
    if (story!==world||!room) continue;
    const index=rooms.indexOf(room);
    if (index>=0) return [file,index];
  }
  if (world==="沉城第九站") return ["station3",3];
  if(world==="妈妈来过了")return ["s07-garden",0];
  if(world==="第三个劫匪")return ["s07-jewel",0];
  if(world==="偷天换日")return ["s07-mall",0];
  if(world==="请再上来一位")return ["s08-theatre",0];
  if(world==="末班渡船")return ["s08-ferry",0];
  return ["other",/街|野|山|滩|外|林|路|村|海|岸|镇|桥/.test(room) ? 2 : 3];
}

// The hand-drawn 352×132 frames have no gutter and share the canvas
// floor at y=109. Previous atlases retain their original edge crop.
export function backdropY(art:string,row:number) {
  return (art.startsWith("s08-")?row*100/3:(row*100+1)/3.07)+"%";
}
