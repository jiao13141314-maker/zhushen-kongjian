import type { CharacterView, InnateTalentView } from "../types";
import { Portrait } from "./Interface";
import { InnatePath, Rank } from "./InnateTalent";

const choices = { promote: "上位晋升", train: "训练短板", reinforce: "强化体质", reserve: "保留印记" };

function Decision({ person, talent }: { person: CharacterView; talent: InnateTalentView }) {
  const decision = talent.decision;
  if (!decision) {
    const message = !person.alive ? "已阵亡，本局不再获得或使用印记。"
      : person.in_lineup === false ? "本局未出战，个人印记保留。"
      : talent.pending ? "已返回主神空间，正在考虑如何使用印记。"
      : "本局未获得印记，已有印记保留。";
    return <p className="innate-muted">{message}</p>;
  }
  return (
    <div className="innate-decision">
      <div className="innate-result">
        <b data-choice={decision.choice}>{choices[decision.choice]}</b>
        <span>{decision.effect}</span>
      </div>
      <q>{decision.reason}</q>
      <p className="innate-expense">本局获得 {talent.earned ?? 0} 枚 · 花费 {decision.spent} 枚 · 余额 {decision.before} → {decision.after}</p>
    </div>
  );
}

/** 只展示已保存的个人决策。玩家没有指定受益人、等级或开支的控件。 */
export function InnateAscension({ team }: { team: CharacterView[] }) {
  return (
    <section className="innate-space" aria-label="轮回者的天赋与印记">
      <header>
        <h3>轮回者的选择</h3>
        <p>存活通关得 3 枚个人印记，神赐生效再得 1 枚。回到主神空间后，每人自主决定一次。</p>
      </header>
      <div className="innate-ledger">
        {team.map(person => {
          const t = person.innate_talent;
          if (!t) return <p key={person.id} className="innate-muted">{person.name} · {person.alive ? "旧档将在下个世界补齐神赐。" : "已阵亡"}</p>;
          return (
            <article key={person.id} className="innate-person">
              <div className="innate-person-title">
                <Portrait person={person} />
                <h4>{person.name}</h4>
                <span className="innate-current">神赐 <Rank rank={t.rank}/>{t.name}</span>
                <span className="innate-savings">{t.marks ?? 0} 枚印记</span>
              </div>
              <Decision person={person} talent={t}/>
              <p className="innate-current-effect">{t.description}</p>
              <InnatePath talent={t}/>
              {person.personal_talent_views?.map(item =>
                <div key={item.talent_id} className="innate-common-line">
                  <span className="innate-current">通用天赋 <Rank rank={item.rank}/>{item.name}</span>
                  <p className="innate-current-effect">{item.description}</p>
                  <InnatePath talent={item}/>
                </div>)}
              {person.inborn_talent && <div className="innate-fixed-line">个人天赋 · {person.inborn_talent.name}　{person.inborn_talent.description}</div>}
            </article>
          );
        })}
      </div>
      <p className="innate-muted">个人天赋天生独有，无法升级。神赐和通用天赋每次可择一晋升一阶。训练或强化各消耗 2 枚，属性提高 1 点（上限 5 点）或生命上限提高 1 点。未花掉的印记保留。</p>
    </section>
  );
}
