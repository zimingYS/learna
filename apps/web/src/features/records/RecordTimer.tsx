import { useEffect, useState } from "react";

import { secondaryButtonClass, smallButtonClass } from "../../shared/ui/styles";

function formatElapsed(totalSeconds: number): string {
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = totalSeconds % 60;

  return [hours, minutes, seconds]
    .map((part) => String(part).padStart(2, "0"))
    .join(":");
}

export function RecordTimer({ onFill }: { onFill: (minutes: number) => void }) {
  const [seconds, setSeconds] = useState(0);
  const [running, setRunning] = useState(false);

  useEffect(() => {
    if (!running) {
      return;
    }
    const id = window.setInterval(() => {
      setSeconds((current) => current + 1);
    }, 1000);
    return () => window.clearInterval(id);
  }, [running]);

  function handleReset() {
    setRunning(false);
    setSeconds(0);
  }

  function handleFill() {
    const minutes = Math.max(1, Math.ceil(seconds / 60));
    onFill(minutes);
  }

  return (
    <section className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
      <h2 className="text-base font-semibold text-slate-950">计时器</h2>
      <p className="mt-1 text-xs leading-5 text-slate-500">
        仅保存在当前页面；刷新页面会丢失。停止计时后可将累计时长填入总时长。
      </p>
      <p className="mt-4 font-mono text-4xl font-semibold tracking-tight text-slate-950">
        {formatElapsed(seconds)}
      </p>
      <div className="mt-4 flex flex-wrap gap-2">
        <button
          type="button"
          onClick={() => setRunning((value) => !value)}
          className={secondaryButtonClass}
        >
          {running ? "暂停" : seconds > 0 ? "继续" : "开始"}
        </button>
        <button
          type="button"
          onClick={handleReset}
          disabled={seconds === 0 && !running}
          className={secondaryButtonClass}
        >
          重置
        </button>
        <button
          type="button"
          onClick={handleFill}
          disabled={running || seconds === 0}
          className={smallButtonClass}
        >
          填入总时长
        </button>
      </div>
    </section>
  );
}
