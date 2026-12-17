import { useState } from "react";
import { useMutation } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import {
  parseRecordText,
  type ParseRecordResponse,
} from "../ai/api";
import { Alert } from "../../shared/ui/states";
import { primaryButtonClass, secondaryButtonClass, textareaClass } from "../../shared/ui/styles";

const redactionLabels: Record<string, string> = {
  email: "邮箱",
  id_card: "证件号",
  bank_card: "银行卡号",
  phone_number: "手机号",
  verification_code: "验证码",
  secret: "密码/密钥",
};

function redactionLabel(category: string): string {
  return redactionLabels[category] ?? category;
}

export function AiParsePanel({
  onApply,
}: {
  onApply: (result: ParseRecordResponse) => void;
}) {
  const [text, setText] = useState("");
  const [result, setResult] = useState<ParseRecordResponse | null>(null);
  const [error, setError] = useState<string | null>(null);

  const parseMutation = useMutation({
    mutationFn: () => parseRecordText(text.trim()),
    onSuccess: (data) => {
      setResult(data);
      setError(null);
    },
    onError: (caught) => {
      setResult(null);
      setError(errorMessage(caught));
    },
  });

  function handleParse() {
    if (!text.trim()) {
      setError("请先输入要解析的学习内容。");
      return;
    }
    setError(null);
    parseMutation.mutate();
  }

  return (
    <section className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
      <h2 className="text-base font-semibold text-slate-950">AI 帮我拆分</h2>
      <p className="mt-1 text-xs leading-5 text-slate-500">
        用自然语言描述你刚学的内容，AI 会尝试拆分到项目、条目和时长。解析结果只是草稿，保存前不会写入服务端；请务必检查项目和时长。
      </p>

      <label htmlFor="ai-parse-text" className="sr-only">
        要解析的学习内容
      </label>
      <textarea
        id="ai-parse-text"
        value={text}
        onChange={(event) => {
          setText(event.target.value);
          setResult(null);
          setError(null);
        }}
        rows={5}
        placeholder="例如：今天数学学了极限定义 40 分钟，英语背了 30 个单词 25 分钟。"
        className={`${textareaClass} mt-3`}
      />

      <div className="mt-3 flex flex-wrap items-center gap-2">
        <button
          type="button"
          onClick={handleParse}
          disabled={parseMutation.isPending}
          className={primaryButtonClass}
        >
          {parseMutation.isPending ? "解析中…" : "AI 解析"}
        </button>
        <span className="text-xs text-slate-500">需要表单中已配置好的项目名称来匹配。</span>
      </div>

      {error ? (
        <div className="mt-3">
          <Alert>{error}</Alert>
        </div>
      ) : null}

      {result ? (
        <div className="mt-4 space-y-3 rounded-xl border border-slate-200 bg-slate-50 p-4 text-sm">
          {result.redactions.length > 0 ? (
            <Alert tone="info">
              已发送前脱敏：{result.redactions.map(redactionLabel).join("、")}
            </Alert>
          ) : null}

          <p className="font-medium text-slate-800">解析结果预览</p>
          {result.candidate.totalMinutes !== null ? (
            <p className="text-xs text-slate-500">
              AI 估计总时长：{result.candidate.totalMinutes} 分钟
            </p>
          ) : null}

          {result.candidate.entries.length === 0 ? (
            <p className="text-xs text-slate-500">没有解析出可用条目。</p>
          ) : (
            <ul className="space-y-2">
              {result.candidate.entries.map((entry, index) => (
                <li key={`${entry.projectId}-${index}`} className="rounded-lg border border-slate-200 bg-white px-3 py-2">
                  <div className="flex flex-wrap items-center justify-between gap-2 text-xs">
                    <span className="font-medium text-slate-700">{entry.projectName}</span>
                    <span className="text-slate-500">
                      {entry.minutes === null ? "时长待补" : `${entry.minutes} 分钟`}
                    </span>
                  </div>
                  <p className="mt-1 whitespace-pre-wrap text-xs leading-5 text-slate-600">
                    {entry.content}
                  </p>
                </li>
              ))}
            </ul>
          )}

          {result.candidate.warnings.length > 0 ? (
            <ul className="list-disc space-y-1 pl-5 text-xs leading-5 text-amber-700">
              {result.candidate.warnings.map((warning, index) => (
                <li key={index}>{warning}</li>
              ))}
            </ul>
          ) : null}

          <button
            type="button"
            onClick={() => onApply(result)}
            disabled={result.candidate.entries.length === 0}
            className={secondaryButtonClass}
          >
            填入表单
          </button>
        </div>
      ) : null}
    </section>
  );
}
