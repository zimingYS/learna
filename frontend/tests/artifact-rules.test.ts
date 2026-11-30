import {describe, expect, it} from "vitest";
import {
  ARTIFACT_LINK_TYPE_OPTIONS,
  ARTIFACT_TYPE_OPTIONS,
  CONTRIBUTION_LABELS,
  validateArtifactDraft,
  validateArtifactUrl,
} from "../src/views/artifact/artifact-rules.ts";

describe("成果表单规则", () => {
  it("只接受 http/https 链接", () => {
    expect(validateArtifactUrl("https://github.com/demo/repo")).toBeNull();
    expect(validateArtifactUrl("http://example.com/demo")).toBeNull();
    expect(validateArtifactUrl("git@github.com:demo/repo.git")).not.toBeNull();
    expect(validateArtifactUrl("ssh://github.com/demo/repo")).not.toBeNull();
    expect(validateArtifactUrl("javascript:alert(1)")).not.toBeNull();
    expect(validateArtifactUrl("https://")).not.toBeNull();
  });

  it("标题与链接数量校验", () => {
    expect(validateArtifactDraft("  ", [])).toBe("成果标题不能为空");
    expect(validateArtifactDraft("成果", [])).toBe("至少添加 1 个链接");
    expect(
      validateArtifactDraft(
        "成果",
        Array.from({length: 21}, (_, index) => ({url: `https://example.com/${index}`})),
      ),
    ).toBe("链接不能超过 20 条");
  });

  it("链接 URL 非法时阻止提交", () => {
    expect(validateArtifactDraft("成果", [{url: "not-a-url"}])).not.toBeNull();
    expect(
      validateArtifactDraft("成果", [{url: "https://github.com/demo/repo"}]),
    ).toBeNull();
  });

  it("类型与贡献标签完整", () => {
    expect(ARTIFACT_TYPE_OPTIONS).toHaveLength(7);
    expect(ARTIFACT_LINK_TYPE_OPTIONS).toHaveLength(5);
    expect(CONTRIBUTION_LABELS.primary).toBe("主要展示");
    expect(CONTRIBUTION_LABELS.supporting).toBe("附带涉及");
  });
});
