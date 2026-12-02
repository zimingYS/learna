import {describe, expect, it} from "vitest";
import type {QuestionOptionInput} from "../src/api/question.ts";
import {
  buildAnswerPayload,
  defaultOptions,
  formatAccuracy,
  nextOptionKey,
  validateDraft,
} from "../src/views/question/question-rules.ts";

function option(key: string, correct: boolean, content = "示例"): QuestionOptionInput {
  return {option_key: key, content, is_correct: correct};
}

describe("题库表单规则", () => {
  it("默认选项为 A–D，A 预标记为多选默认", () => {
    const options = defaultOptions();
    expect(options.map((item) => item.option_key)).toEqual(["A", "B", "C", "D"]);
    expect(options[0]?.is_correct).toBe(true);
  });

  it("单选题答案取唯一正确项", () => {
    expect(buildAnswerPayload("single_choice", [option("A", false), option("B", true)], true, "")).toEqual({
      option_key: "B",
    });
  });

  it("多选题答案收集全部正确项", () => {
    expect(
      buildAnswerPayload(
        "multiple_choice",
        [option("A", true), option("B", false), option("C", true)],
        true,
        "",
      ),
    ).toEqual({option_keys: ["A", "C"]});
  });

  it("判断题与填空题构造对应结构", () => {
    expect(buildAnswerPayload("true_false", [], false, "")).toEqual({value: false});
    expect(buildAnswerPayload("fill_blank", [], true, "Rust\nowner\n")).toEqual({
      blanks: ["Rust", "owner"],
    });
  });

  it("主观题构造参考结构与评分要点", () => {
    expect(
      buildAnswerPayload("short_answer", [], true, "参考答案", "要点一\n要点二"),
    ).toEqual({
      reference_answer: "参考答案",
      scoring_points: ["要点一", "要点二"],
    });
    expect(buildAnswerPayload("programming", [], true, "fn main() {}")).toEqual({
      reference_solution: "fn main() {}",
    });
  });

  it("单选题必须恰好一个正确项", () => {
    expect(
      validateDraft("single_choice", "题干", [option("A", true), option("B", true)], ""),
    ).toBe("单选题必须恰好标记 1 个正确选项");
  });

  it("多选题至少两个正确项", () => {
    expect(
      validateDraft("multiple_choice", "题干", [option("A", true), option("B", false)], ""),
    ).toBe("多选题至少标记 2 个正确选项");
  });

  it("题干与填空答案不能为空", () => {
    expect(validateDraft("true_false", "  ", [], "")).toBe("题干不能为空");
    expect(validateDraft("fill_blank", "题干", [], " ")).toBe("填空题至少填写 1 个答案");
    expect(validateDraft("short_answer", "题干", [], " ")).toBe("主观题参考答案不能为空");
  });

  it("正确率格式与选项键递增", () => {
    expect(formatAccuracy(0, 0)).toBe("暂无练习");
    expect(formatAccuracy(4, 3)).toBe("75%");
    expect(nextOptionKey(4)).toBe("E");
  });
});
