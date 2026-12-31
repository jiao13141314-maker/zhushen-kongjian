export type Look = {
  name: string; coat: string; seam: string; flash: string;
  hair: string; lock: string; gloss: string; skin: string; cheek: string; low: string;
};
function set(name: string, s: string, skin = "ffcb91 e38661 9e4d45"): Look {
  const [coat, seam, flash, hair, lock, gloss, face, cheek, low] = (s + " " + skin).split(" ").map(v => "#" + v);
  return { name, coat, seam, flash, hair, lock, gloss, skin: face, cheek, low };
}

const crew = [
  set("沈九", "e7742c 813330 ffcd57 342238 603343 ad6846"),
  set("大孟", "367cdb 1d396b 7ee4ff 151930 26304a 516b94", "edab7b c76b51 844049"),
  set("阿岚", "279680 184559 97ffce 201e39 35314e 5c7190"),
  set("程诺", "e44139 70273c f5ff8b 331c32 743647 c55847"),
  set("老贺", "b5804b 694338 f3d291 353344 67606b b3ae9e"),
  set("李鸿瑞", "c25c35 713337 ffdf8c 242038 4b3545 926052"),
  set("马尔斯", "883451 472237 e3ad67 2e2334 534050 9f7c72"),
  set("胖子", "3482ae 21436f 62efe6 713133 ac5132 fb9a53"),
  set("黑水仙", "72407a 3b2250 f9a8df 391736 71295f b35c94"),
  set("大师兄", "4d5369 27243d f86345 241e32 503045 e6c89b"),
  set("黄亚健", "44746b 233546 dcb168 171a2d 263446 505667"),
  set("拉里", "b66249 71313a ffd494 855335 ca8a4c ffe29c"),
  set("执行官", "5385b3 33315a b0e5ff 683832 a5643e dea662"),
  set("埃德加", "dfe7d8 7d91a0 8af9de 69677d a3aaba e8f9f9"),
  set("市长", "52478c 212047 f5bf4f 57343c 975436 dfa663"),
  set("女警", "3566a4 1c2c57 bdecff 21192e 363047 604b52", "d48c62 ae5542 6d3340"),
  set("秘书", "e4d8c9 503452 e46569 602039 9b303f ea6855"),
  set("威廉", "662b4b 261834 d77b7b 26223b 43425c b8aece"),
  set("守卫", "59684d 2b3337 e5c58c 232935 536140 97ab61"),
  set("看护员", "53b4ae 285778 dcffd5 4d2c34 7c4c3d be8962"),
  set("哈珀", "2d4377 1b2240 ffd665 45415d 858696 c8d5da"),
  set("操作员", "cb963e 66412f ffdf63 46303c 754335 cd8a48"),
  set("深潜者", "1f6a72 152d46 5affc9 1c3e4b 298482 98e5a5", "7cd4ba 34898c 2a495b"),
];
const byName = new Map(crew.map(c => [c.name, c]));
const aliases = new Map([
  ["托尼·黄", "黄亚健"], ["马尔斯·贝鲁奇", "马尔斯"], ["里昂·斯威克", "大师兄"],
  ["凯文·威尔逊", "胖子"], ["艾妮·斯塔罗福斯", "黑水仙"], ["拉里·科什罗尔", "拉里"],
  ["首席执行官", "执行官"], ["埃德加·沙格", "埃德加"], ["市长秘书", "秘书"],
  ["威廉·沙格", "威廉"], ["哈珀局长", "哈珀"], ["马多里克·哈珀", "哈珀"], ["深潜者警官", "深潜者"]
]);
const extras = [
  set("旅客", "9067bc 45305d eac3f8 362045 60334e a15577"),
  set("旅客", "b84559 60234a ffb578 412434 79333c c45047"),
  set("旅客", "729354 303c3a d9fb95 493330 754039 d38745"),
  set("旅客", "4781b1 3c4268 95fbef 945135 e08e54 ffc770"),
];
export function costume(name: string, index: number) {
  const key = name.trim().replace(/^(守卫|看护员|操作员|深潜者)[ ·#]?[甲乙丙丁一二三四五六0-9]+$/u, "$1");
  return byName.get(aliases.get(key) ?? key) ?? extras[Math.abs(index) % extras.length] ?? extras[0];
}
