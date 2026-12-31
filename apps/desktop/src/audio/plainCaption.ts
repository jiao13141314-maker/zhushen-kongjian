// 只有显式标注的两类内容允许进入朗读通道。缺省或未知说话人一律静音。
export function plainCaption(speaker:string|undefined,raw:string):string{
  if(!["旁白","线索"].includes(speaker??"")||!raw)return "";
  const simple=raw.split(/\r?\n/).filter(line=>!/^.{1,15}[：:]\s*[“「"『]/u.test(line.trim()));
  return simple.join("。")
    .replace(/(?:[说问喊答道叫念读]|低语|开口)[道着了]?[：:，]?\s*[“「"『][^”」"』]*[”」"』]/gu,"")
    .replace(/[“「"『][^”」"』]*[”」"』]/gu,(phrase)=>{
      const value=phrase.slice(1,-1);
      return speaker==="线索" && value.length<15 && !/[？！。!?.]/.test(value) ? value : "";
    })
    .replace(/[“「"『][^”」"』]*$/gu,"")
    .replace(/[”」"』]/gu,"")
    .replace(/[ \t]+/g," ")
    .replace(/。{2,}/g,"。")
    .replace(/^[，。？！：\s]+/u,"")
    .trim().slice(0,420);
}
