import type {QuestionType} from "../../api/question";
import type {PracticeMode, PracticeSessionStatus} from "../../api/practice";

export const PHASE1_PRACTICE_MODES: {value: PracticeMode; label: string; hint: string}[] = [
  {value: "knowledge_point", label: "知识点专项", hint: "只抽该知识点下已审核的题"},
  {value: "random", label: "随机练习", hint: "从全部已审核题中随机抽取"},
  {value: "wrong_question", label: "错题重练", hint: "只抽错题本中 active 的题"},
  {value: "custom", label: "自定义练习", hint: "手选题目，允许未审核题作临时练习"},
  {value: "question_set", label: "题组练习", hint: "按题组顺序练习一份试卷"},
  {value: "timed", label: "限时测试", hint: "在限定时间内完成题组或自选题"},
];

export const SUBJECTIVE_QUESTION_TYPES: QuestionType[] = [
  "short_answer",
  "calculation",
  "programming",
  "essay",
  "translation",
];

export function isSubjectiveQuestion(type: QuestionType): boolean {
  return SUBJECTIVE_QUESTION_TYPES.includes(type);
}

export const PRACTICE_MODE_LABELS: Record<PracticeMode, string> = {
  knowledge_point: "知识点专项",
  random: "随机练习",
  wrong_question: "错题重练",
  custom: "自定义练习",
  question_set: "题组练习",
  timed: "限时测试",
};

export const SESSION_STATUS_LABELS: Record<PracticeSessionStatus, string> = {
  in_progress: "进行中",
  completed: "已交卷",
  abandoned: "已放弃",
};

/** 倒计时统一显示 mm:ss；负数与不足 1 秒按 00:00 处理。 */
export function formatCountdown(seconds: number): string {
  const safe = Math.max(0, Math.floor(seconds));
  const minutes = Math.floor(safe / 60);
  const remain = safe % 60;
  return `${String(minutes).padStart(2, "0")}:${String(remain).padStart(2, "0")}`;
}

export function buildAnswer(
  type: QuestionType,
  value: string | string[] | boolean,
): Record<string, unknown> {
  if (type === "single_choice") {
    return {option_key: String(value)};
  }
  if (type === "multiple_choice") {
    return {option_keys: Array.isArray(value) ? value : []};
  }
  if (type === "true_false") {
    return {value: Boolean(value)};
  }
  if (type === "fill_blank") {
    return {
      blanks: String(value)
        .split("\n")
        .map((line) => line.trim())
        .filter((line) => line.length > 0),
    };
  }
  if (isSubjectiveQuestion(type)) {
    return {text: String(value).trim()};
  }
  return {};
}

export function answerDisplay(
  type: QuestionType,
  answer: Record<string, unknown> | null,
): string {
  if (answer === null) {
    return "未作答";
  }
  if (type === "single_choice") {
    return String(answer.option_key ?? "");
  }
  if (type === "multiple_choice") {
    const keys = answer.option_keys;
    return Array.isArray(keys) ? keys.join(", ") : "";
  }
  if (type === "true_false") {
    return answer.value === true ? "正确" : "错误";
  }
  if (type === "fill_blank") {
    const blanks = answer.blanks;
    return Array.isArray(blanks) ? blanks.join(" / ") : "";
  }
  if (isSubjectiveQuestion(type)) {
    const text = answer.text ?? answer.reference_answer ?? answer.reference_solution;
    return typeof text === "string" ? text : "";
  }
  return JSON.stringify(answer);
}
