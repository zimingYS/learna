import {beforeEach, describe, expect, it, vi} from "vitest";
import {
  createArtifact,
  deleteArtifact,
  fetchArtifact,
  fetchArtifactContents,
  fetchArtifacts,
  replaceArtifactContents,
  updateArtifact,
} from "../src/api/artifact.ts";

const {requestMock} = vi.hoisted(() => ({requestMock: vi.fn()}));

vi.mock("../src/api/http.ts", () => ({
  describeError: vi.fn(),
  request: requestMock,
}));

beforeEach(() => {
  requestMock.mockReset();
  requestMock.mockResolvedValue({});
});

describe("成果档案端点契约", () => {
  it("列表把筛选条件原样带给后端", async () => {
    await fetchArtifacts({
      page: 2,
      page_size: 20,
      project_id: "p-1",
      artifact_type: "code_project",
      keyword: "Rust",
    });

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/artifacts",
      method: "GET",
      params: {
        page: 2,
        page_size: 20,
        project_id: "p-1",
        artifact_type: "code_project",
        keyword: "Rust",
      },
    });
  });

  it("创建走 POST，详情走 GET，更新走 PATCH，删除走 DELETE", async () => {
    await createArtifact({
      project_id: "p-1",
      title: "Rust 仓库",
      artifact_type: "code_project",
      links: [{link_type: "git_repo", url: "https://github.com/demo/repo"}],
    });
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/artifacts",
      method: "POST",
      data: {
        project_id: "p-1",
        title: "Rust 仓库",
        artifact_type: "code_project",
        links: [{link_type: "git_repo", url: "https://github.com/demo/repo"}],
      },
    });

    await fetchArtifact("a-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/artifacts/a-1",
      method: "GET",
    });

    await updateArtifact("a-1", {title: "新标题"});
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/artifacts/a-1",
      method: "PATCH",
      data: {title: "新标题"},
    });

    await deleteArtifact("a-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/artifacts/a-1",
      method: "DELETE",
    });
  });

  it("技能点关联读取与整体替换", async () => {
    await fetchArtifactContents("a-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/artifacts/a-1/contents",
      method: "GET",
    });

    await replaceArtifactContents("a-1", [
      {content_id: "c-1", contribution: "primary"},
    ]);
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/artifacts/a-1/contents",
      method: "PUT",
      data: {items: [{content_id: "c-1", contribution: "primary"}]},
    });
  });
});
