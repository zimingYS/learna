import {describe, expect, it} from "vitest";
import {escapeHtml, renderMarkdown} from "../src/rebuild/markdown";

describe("renderMarkdown", () => {
  it("渲染标题、列表、强调与行内代码", () => {
    const html = renderMarkdown("# 标题\n\n- 第一项\n- 第二项\n\n**重点** 与 `code`");
    expect(html).toContain("<h1>标题</h1>");
    expect(html).toContain("<ul><li>第一项</li><li>第二项</li></ul>");
    expect(html).toContain("<strong>重点</strong>");
    expect(html).toContain("<code>code</code>");
  });

  it("渲染引用、代码块和链接", () => {
    const html = renderMarkdown("> 记忆点\n\n```ts\nconst ok = true;\n```\n\n[文档](https://example.com)");
    expect(html).toContain("<blockquote><p>记忆点</p></blockquote>");
    expect(html).toContain('<pre class="md-code"><code class="language-ts">const ok = true;</code></pre>');
    expect(html).toContain('<a href="https://example.com" target="_blank" rel="noopener noreferrer">文档</a>');
  });

  it("转义 HTML 并拒绝非 http(s) 链接", () => {
    const html = renderMarkdown('<script>alert(1)</script>\n\n[坏链接](javascript:alert(1))');
    expect(html).not.toContain("<script>");
    expect(html).toContain("&lt;script&gt;");
    expect(html).not.toContain('href="javascript:');
  });
});

describe("escapeHtml", () => {
  it("转义五个关键字符", () => {
    expect(escapeHtml(`<a href="'">&`)).toBe("&lt;a href=&quot;&#39;&quot;&gt;&amp;");
  });
});