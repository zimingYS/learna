import {describe, expect, it} from "vitest";

import {
  PROJECT_SETUP_STEPS,
  isProjectSetupStep,
  projectSetupStorageKey,
  setupStepIndex,
} from "../src/rebuild/types/project-setup";

describe("项目初始化步骤模型", () => {
  it("按冻结顺序定义 5 个主步骤", () => {
    expect(PROJECT_SETUP_STEPS.map((step) => step.id)).toEqual([
      "outcome",
      "planning",
      "stage-goals",
      "tasks",
      "first-schedule",
    ]);
  });

  it("只接受合法步骤 id", () => {
    expect(isProjectSetupStep("outcome")).toBe(true);
    expect(isProjectSetupStep("first-schedule")).toBe(true);
    expect(isProjectSetupStep("completed")).toBe(false);
    expect(isProjectSetupStep("unknown")).toBe(false);
  });

  it("completed 位于最后一步之后", () => {
    expect(setupStepIndex("outcome")).toBe(0);
    expect(setupStepIndex("first-schedule")).toBe(4);
    expect(setupStepIndex("completed")).toBe(5);
  });

  it("进度存储键按项目隔离", () => {
    expect(projectSetupStorageKey("a")).toBe("learna:project-setup:a");
    expect(projectSetupStorageKey("a")).not.toBe(projectSetupStorageKey("b"));
  });
});