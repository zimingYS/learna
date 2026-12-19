const QUESTION_TYPE_LABELS: Record<string, string> = {
  single_choice: "单选",
  multiple_choice: "多选",
  true_false: "判断",
  fill_blank: "填空",
  short_answer: "简答",
  essay: "论述",
  calculation: "计算",
  open: "开放题",
  recall: "自评回忆",
};

export function questionTypeLabel(type: string): string {
  return QUESTION_TYPE_LABELS[type] ?? (type || "题目");
}

export const WRONG_STATUS_LABELS: Record<string, string> = {
  open: "待订正",
  corrected: "已订正",
  ignored: "已忽略",
};
