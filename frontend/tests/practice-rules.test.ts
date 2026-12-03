import {describe, expect, it} from "vitest";
import {
  answerDisplay,
  buildAnswer,
  formatCountdown,
  PHASE1_PRACTICE_MODES,
} from "../src/views/practice/practice-rules.ts";

describe("练习作答规则", () => {
  it("四类客观题构造服务端结构", () => {
    expect(buildAnswer("single_choice", "B")).toEqual({option_key: "B"});
    expect(buildAnswer("multiple_choice", ["A", "C"])).toEqual({option_keys: ["A", "C"]});
    expect(buildAnswer("true_false", true)).toEqual({value: true});
    expect(buildAnswer("fill_blank", "Rust\nowner\n")).toEqual({blanks: ["Rust", "owner"]});
  });

  it("未作答与空多选不会伪造答案", () => {
    expect(buildAnswer("multiple_choice", [])).toEqual({option_keys: []});
    expect(buildAnswer("fill_blank", "  ")).toEqual({blanks: []});
  });

  it("主观题构造与展示使用 text 字段", () => {
    expect(buildAnswer("short_answer", "ε-δ 定义")).toEqual({text: "ε-δ 定义"});
    expect(answerDisplay("short_answer", {text: "ε-δ 定义"})).toBe("ε-δ 定义");
    expect(answerDisplay("programming", {reference_solution: "fn main() {}"})).toBe(
      "fn main() {}",
    );
  });

  it("答案展示与题型对应", () => {
    expect(answerDisplay("single_choice", {option_key: "B"})).toBe("B");
    expect(answerDisplay("multiple_choice", {option_keys: ["A", "C"]})).toBe("A, C");
    expect(answerDisplay("true_false", {value: false})).toBe("错误");
    expect(answerDisplay("fill_blank", {blanks: ["Rust", "owner"]})).toBe("Rust / owner");
    expect(answerDisplay("single_choice", null)).toBe("未作答");
  });

  it("倒计时格式化为 mm:ss 且不出现负数", () => {
    expect(formatCountdown(0)).toBe("00:00");
    expect(formatCountdown(59)).toBe("00:59");
    expect(formatCountdown(60)).toBe("01:00");
    expect(formatCountdown(3599)).toBe("59:59");
    expect(formatCountdown(-5)).toBe("00:00");
  });

  it("暴露全部六种练习模式", () => {
    expect(PHASE1_PRACTICE_MODES.map((item) => item.value)).toEqual([
      "knowledge_point",
      "random",
      "wrong_question",
      "custom",
      "question_set",
      "timed",
    ]);
  });
});
