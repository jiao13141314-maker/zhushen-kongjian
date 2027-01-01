import { useEffect, useState } from "react";
import type { CheckResult, CheckSpec, FeedLine } from "./conversation";
import "./checkRoll.css";

const PIPS: Record<number, number[]> = {
  1: [4], 2: [0, 8], 3: [0, 4, 8], 4: [0, 2, 6, 8], 5: [0, 2, 4, 6, 8], 6: [0, 2, 3, 5, 6, 8],
};
const face = (n: number) => Math.min(6, Math.max(1, Math.round(Number.isFinite(n) ? n : 1)));
const randomValues = (count: number) => Array.from({ length: count }, () => 1 + Math.floor(Math.random() * 6));

function Die({ value, rolling }: { value: number; rolling: boolean }) {
  const pips = PIPS[face(value)] ?? PIPS[1];
  return <span className={"chk-die" + (rolling ? " is-rolling" : "")} role="img"
    aria-label={rolling ? "骰子在转" : `骰面 ${face(value)}`}>
    {Array.from({ length: 9 }, (_, i) => <i key={i} className={pips.includes(i) ? "pip on" : "pip"} />)}
  </span>;
}

// 新出现的判定才播一次掷骰动画：先快速跳面，落定后显示真实点数。
function useRoll(values: number[], animate: boolean, delay = 0) {
  const key = values.join(",");
  const [shown, setShown] = useState<number[]>(animate ? randomValues(values.length) : values);
  const [rolling, setRolling] = useState(animate);
  useEffect(() => {
    if (!animate) {
      setShown(values);
      setRolling(false);
      return;
    }
    let live = true;
    setRolling(true);
    setShown(randomValues(values.length));
    const timer = window.setInterval(() => {
      if (live) setShown(randomValues(values.length));
    }, 70);
    const end = window.setTimeout(() => {
      live = false;
      window.clearInterval(timer);
      setShown(values);
      setRolling(false);
    }, 950 + delay);
    return () => {
      live = false;
      window.clearInterval(timer);
      window.clearTimeout(end);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [animate, delay, key]);
  return { shown, rolling };
}

function ActionRoll({ spec, row, fresh }: { spec: CheckSpec; row: FeedLine; fresh: boolean }) {
  const rolls = spec.rolls ?? [];
  const { shown, rolling } = useRoll(rolls, fresh);
  const ok = spec.success === true;
  const modifier = spec.modifier ?? 0;
  return <div className={"chk-card " + (ok ? "ok" : "fail") + (fresh ? " is-fresh" : "")}
    title={row.text} aria-label={row.text}>
    <div className="chk-head">
      <span className="chk-seal">判定</span>
      <span className="chk-title">
        {row.speaker && <b>{row.speaker}</b>}{row.speaker ? " · " : ""}{spec.label}
      </span>
      <span className="chk-verdict">{ok ? "成功" : "失败"}</span>
    </div>
    <div className="chk-body">
      <span className="chk-dice">{shown.map((v, i) => <Die key={i} value={v} rolling={rolling} />)}</span>
      <span className="chk-math">
        <span>{rolls.join(" + ")}</span>
        {modifier !== 0 && <span>{modifier > 0 ? "+" : "−"} {Math.abs(modifier)}</span>}
        <span className="chk-eq">=</span>
        <b>{spec.total ?? rolls.reduce((a, b) => a + b, 0)}</b>
        <span className="chk-target">/ 目标 {spec.target ?? "?"}</span>
      </span>
    </div>
  </div>;
}

function MemberRoll({ result, fresh, delay }: { result: CheckResult; fresh: boolean; delay: number }) {
  const { shown, rolling } = useRoll(result.rolls, fresh, delay);
  return <div className={"chk-member " + (result.success ? "ok" : "fail")}>
    <span className="chk-who">{result.name}</span>
    <span className="chk-dice small">{shown.map((v, i) => <Die key={i} value={v} rolling={rolling} />)}</span>
    <span className="chk-math">
      <span>{result.rolls.join(" + ")}</span>
      {result.modifier !== 0 && <span>{result.modifier > 0 ? "+" : "−"} {Math.abs(result.modifier)}</span>}
      <span className="chk-eq">=</span>
      <b>{result.total}</b>
      <span className="chk-target">/ {result.target}</span>
    </span>
    <span className="chk-mark">{result.success ? "✓" : "✕"}</span>
  </div>;
}

function IntelRoll({ spec, row, fresh }: { spec: CheckSpec; row: FeedLine; fresh: boolean }) {
  const ok = spec.known === true;
  const results = spec.results ?? [];
  return <div className={"chk-card intel " + (ok ? "ok" : "fail") + (fresh ? " is-fresh" : "")}
    title={row.text} aria-label={row.text}>
    <div className="chk-head">
      <span className="chk-seal">判定</span>
      <span className="chk-title"><b>全队</b> · {spec.label}（{spec.attr}）</span>
      <span className="chk-verdict">{ok ? "看破了路数" : "未能看破"}</span>
    </div>
    <div className="chk-members">
      {results.map((r, i) => <MemberRoll key={i} result={r} fresh={fresh} delay={i * 90} />)}
    </div>
  </div>;
}

// 剧情流里的判定块：一枚醒目的「判定」印记 + 骰子 + 总值/目标。只在新出现时掷一次。
export function CheckRoll({ row, fresh }: { row: FeedLine; fresh?: boolean }) {
  const spec = row.check;
  if (!spec) return null;
  return spec.kind === "intel"
    ? <IntelRoll spec={spec} row={row} fresh={!!fresh} />
    : <ActionRoll spec={spec} row={row} fresh={!!fresh} />;
}
