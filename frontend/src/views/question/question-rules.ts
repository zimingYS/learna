import type {QuestionOptionInput, QuestionReviewStatus, QuestionSource, QuestionType} from "../../api/question";

export const PHASE1_QUESTION_TYPES: {value: QuestionType; label: string}[] = [
  {value: "single_choice", label: "单选题"},
  {value: "multiple_choice", label: "多选题"},
  {value: "true_false", label: "判断题"},
  {value: "fill_blank", label: "填空题"},
  {value: "short_answer", label: "简答题"},
  {value: "calculation", label: "计算题"},
  {value: "programming", label: "编程题"},
  {value: "essay", label: "主观论述题"},
  {value: "translation", label: "英语作文/翻译"},
];

/** AI 生成首版开放的题型：四类客观题 + 简答题。 */
export const AI_QUESTION_TYPES: {value: QuestionType; label: string}[] =
  PHASE1_QUESTION_TYPES.slice(0, 5);

export const QUESTION_TYPE_LABELS: Record<QuestionType, string> = {
  single_choice: "单选题",
  multiple_choice: "多选题",
  true_false: "判断题",
  fill_blank: "填空题",
  short_answer: "简答题",
  calculation: "计算题",
  programming: "编程题",
  essay: "主观论述题",
  translation: "英语作文/翻译",
};

export const REVIEW_STATUS_LABELS: Record<QuestionReviewStatus, string> = {
  draft: "草稿",
  pending_review: "待审核",
  approved: "已审核",
  rejected: "已驳回",
};

export const REVIEW_STATUS_TONES: Record<QuestionReviewStatus, string> = {
  draft: "neutral",
  pending_review: "warning",
  approved: "success",
  rejected: "danger",
};

export const SOURCE_LABELS: Record<QuestionSource, string> = {
  user_created: "用户创建",
  ai_generated: "AI 生成",
  imported: "导入",
  image_ocr: "拍照识别",
};

export function isChoiceType(type: QuestionType): boolean {
  return type === "single_choice" || type === "multiple_choice";
}

export function isPhase1Type(type: QuestionType): boolean {
  return PHASE1_QUESTION_TYPES.some((item) => item.value === type);
}

export function isSubjectiveType(type: QuestionType): boolean {
  return ["short_answer", "calculation", "programming", "essay", "translation"].includes(type);
}

export function defaultOptions(): QuestionOptionInput[] {
  return ["A", "B", "C", "D"].map((key) => ({
    option_key: key,
    content: "",
    is_correct: key === "A",
  }));
}

export function nextOptionKey(count: number): string {
  return String.fromCharCode(65 + count);
}

export function buildAnswerPayload(
  type: QuestionType,
  options: QuestionOptionInput[],
  trueFalse: boolean,
  fillText: string,
  scoringPoints = "",
): Record<string, unknown> {
  if (type === "single_choice") {
    const correct = options.find((option) => option.is_correct);
    return {option_key: correct?.option_key ?? ""};
  }
  if (type === "multiple_choice") {
    return {option_keys: options.filter((option) => option.is_correct).map((option) => option.option_key)};
  }
  if (type === "true_false") {
    return {value: trueFalse};
  }
  if (type === "fill_blank") {
    return {
      blanks: fillText
        .split("\n")
        .map((line) => line.trim())
        .filter((line) => line.length > 0),
    };
  }
  if (isSubjectiveType(type)) {
    const points = scoringPoints
      .split("\n")
      .map((line) => line.trim())
      .filter((line) => line.length > 0);
    if (type === "programming") {
      return {reference_solution: fillText.trim()};
    }
    return {
      reference_answer: fillText.trim(),
      ...(points.length > 0 ? {scoring_points: points} : {}),
    };
  }
  return {};
}

export function validateDraft(
  type: QuestionType,
  stem: string,
  options: QuestionOptionInput[],
  fillText: string,
): string | null {
  if (stem.trim().length === 0) {
    return "题干不能为空";
  }
  if (isChoiceType(type)) {
    if (options.length < 2) {
      return "选择题至少需要 2 个选项";
    }
    if (options.some((option) => option.content.trim().length === 0)) {
      return "选项内容不能为空";
    }
    const correctCount = options.filter((option) => option.is_correct).length;
    if (type === "single_choice" && correctCount !== 1) {
      return "单选题必须恰好标记 1 个正确选项";
    }
    if (type === "multiple_choice" && correctCount < 2) {
      return "多选题至少标记 2 个正确选项";
    }
  }
  if (type === "fill_blank" && fillText.trim().length === 0) {
    return "填空题至少填写 1 个答案";
  }
  if (isSubjectiveType(type) && fillText.trim().length === 0) {
    return "主观题参考答案不能为空";
  }
  return null;
}

export function formatAccuracy(attemptCount: number, correctCount: number): string {
  if (attemptCount <= 0) {
    return "暂无练习";
  }
  return `${Math.round((correctCount / attemptCount) * 100)}%`;
}
