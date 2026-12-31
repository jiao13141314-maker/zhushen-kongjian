// Materialize an isolated, version-locked pursuit data directory. No legacy campaign overlay.
import fs from "node:fs";
import path from "node:path";
import {fileURLToPath} from "node:url";
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),"..");
const source=path.join(root,"data"),season=path.join(source,"season11"),flags=process.argv.slice(2);
const out=path.resolve(flags.includes("--out")?flags[flags.indexOf("--out")+1]:path.join(root,"target","season11","data"));
if(out===root||out===source||out.startsWith(source+path.sep)||source.startsWith(out+path.sep))throw Error("请选择独立的数据目录");
const read=f=>JSON.parse(fs.readFileSync(f,"utf8").replace(/^\uFEFF/,""));
const write=(f,v)=>{fs.mkdirSync(path.dirname(f),{recursive:true});fs.writeFileSync(f,JSON.stringify(v,null,2)+"\n")};
const fail=(w,t)=>{throw Error(w+" · "+t)};
const jsonNames=dir=>fs.readdirSync(dir).filter(f=>f.endsWith(".json")).map(f=>f.slice(0,-5)).sort();

const sizes=read(path.join(season,"party_sizes.json")), expected=["长夜有崖"],worlds={};
const catalog=read(path.join(source,"keeper.json")),combat=read(path.join(source,"combat.json"));
catalog.keeper_version="2.2.2";
catalog.worlds={};
combat.combat_version="2.2.2";combat.enemies=[];
for(const id of expected){
 const w=read(path.join(season,id+".json")),intro=read(path.join(season,"intros",id+".json"));
 if(w.world_id!==id || w.name!==id || w.world_data_version!=="2.2.2" || w.world_rules[0]!==intro.question ||
    !intro.synopsis || !intro.acts.length || !intro.cast.length)fail(id,"序章或数据版本不匹配");
 const keys=new Set(w.scenes.map(r=>r.scene_id));
 if(keys.size!==w.scenes.length||!keys.has(w.starting_scene_id)||keys.size!==14)fail(id,"不完整的场景");
 for(const scene of w.scenes){
    if(scene.legal_actions.map(a=>a.action_id).sort().join(",")!=="observe,wait" || !scene.description)fail(id,"场地描述或实时动作配置不正确");
    for(const f of scene.facts)if(!f.mutable||f.allowed_values.length!==2||
        f.allowed_values[0]!==f.initial_value ||f.allowed_values[0]===f.allowed_values[1])fail(id,"机关配置无效");
 }
 worlds[id]=w;
}
fs.mkdirSync(out,{recursive:true});
if(fs.existsSync(path.join(out,"worlds"))&&jsonNames(path.join(out,"worlds")).some(id=>!expected.includes(id)))throw Error("输出目录有其他剧本，请改用空目录");
for(const ent of fs.readdirSync(source,{withFileTypes:true})){
  if(["season11","keeper.json","combat.json","worlds","constants.json"].includes(ent.name))continue;
  if(ent.isDirectory() ? !["characters","items","prompts","schema","skills","talents"].includes(ent.name)
     : !["progression.json","rules.json","shop.json"].includes(ent.name)) continue;
  fs.cpSync(path.join(source,ent.name),path.join(out,ent.name),{recursive:true,force:true});
}

// The five starting characters are available to the four-person roster, the shared roster is untouched.
for (const [i,goal] of ["把亲手试过的事记下来","不能再把同伴落下","别让受伤的人独自留在原地"].entries()) {
  const name=path.join(out,"characters","R0"+(i+1)+".json");
  write(name,{...read(name),current_goal:goal});
}
for(const no of ["R04","R05"])write(path.join(out,"characters",no+".json"),{...read(path.join(source,"season10","characters",no+".json")),current_goal:no==="R04"?"检查这栋楼的出口":"核实别人告诉我的每句话"});
for(const [file,extra] of Object.entries({inborn:{R04:"IN_STEADY",R05:"IN_LEDGER"},innate:{R04:"IT_DANGER",R05:"IT_DEDUCTION"}})){
  const f=path.join(out,"talents",file+".json"),cat=read(f);
  Object.assign(cat.starters,extra);write(f,cat);
}
const prog=read(path.join(out,"progression.json"));
for(const level of prog.space_levels){level.character_slots=Math.max(level.character_slots,5); level.worlds=expected}
write(path.join(out,"progression.json"),prog);
for (const id of expected) {
  const p=sizes[id];
  if (!p || ![p.min,p.max,p.recommended].every(Number.isInteger) || !(p.min>=1&&p.max<=6&&p.min<=p.recommended&&p.recommended<=p.max))fail(id,"人数范围非法");
}
write(path.join(out,"party_sizes.json"),Object.fromEntries(expected.map(id=>[id,sizes[id]])));
const constantFile=path.join(source,"constants.json");
if(flags.includes("--web-budget")){
  const constants=read(constantFile);

  Object.assign(constants.ai_budget,{stage_limits_seconds:{communication:90,private_reply:90,action:270},
    round_deadline_seconds:460, request_timeout_seconds:85});
  constants.constants_version="1.4.4-web11";
  write(path.join(out,"constants.json"),constants);
}else fs.copyFileSync(constantFile,path.join(out,"constants.json"));
for(const id of expected)write(path.join(out,"worlds",id+".json"),worlds[id]);
write(path.join(out,"keeper.json"),catalog);write(path.join(out,"combat.json"),combat);
console.log("11 · "+expected.map(id=>id+" · "+worlds[id].scenes.length+" 处").join("、"));
