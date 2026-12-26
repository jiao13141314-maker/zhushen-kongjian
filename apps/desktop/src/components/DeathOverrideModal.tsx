import type { InterventionChoice, InterventionPromptView } from "../types";

interface Props {
  prompt: InterventionPromptView;
  onSubmit: (choice: InterventionChoice) => void;
  disabled: boolean;
}

export function DeathOverrideModal({ prompt, onSubmit, disabled }: Props) {
  const seconds = Math.max(0, Math.ceil(prompt.remaining_seconds));
  return (
    <div className="modal-mask">
      <div className="modal">
        <h2>免死判定</h2>
        <p>
          角色 <b>{prompt.character_name}</b>（{prompt.character_id}）即将死亡。
        </p>
        <p className="muted">
          倒计时 {seconds} 秒 · 队列 {prompt.queue_position} / {prompt.queue_size} · 超时按「不干预」处理
        </p>
        <div className="modal-actions">
          <button className="primary" disabled={disabled} onClick={() => onSubmit("intervene")}>
            干预
          </button>
          <button className="secondary" disabled={disabled} onClick={() => onSubmit("decline")}>
            不干预
          </button>
        </div>
      </div>
    </div>
  );
}
