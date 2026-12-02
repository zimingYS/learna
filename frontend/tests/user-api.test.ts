import {beforeEach, describe, expect, it, vi} from "vitest";
import {
  changePassword,
  deleteAccount,
  exportAccount,
  fetchProfile,
  updateProfile,
} from "../src/api/user.ts";

const {requestMock} = vi.hoisted(() => ({requestMock: vi.fn()}));

vi.mock("../src/api/http.ts", () => ({
  request: requestMock,
}));

beforeEach(() => {
  requestMock.mockReset();
  requestMock.mockResolvedValue(null);
});

describe("用户账号 API 请求契约", () => {
  it("资料读取与更新走 /users/me", async () => {
    await fetchProfile();
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/users/me",
      method: "GET",
    });

    await updateProfile({display_name: "新昵称"});
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/users/me",
      method: "PATCH",
      data: {display_name: "新昵称"},
    });
  });

  it("改密、导出与注销使用各自的子路径", async () => {
    const password = {current_password: "passw0rd", new_password: "n3wPassw0rd"};
    await changePassword(password);
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/users/me/password",
      method: "POST",
      data: password,
    });

    await exportAccount();
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/users/me/export",
      method: "GET",
    });

    const deletion = {password: "passw0rd", confirm_email: "alice@example.com"};
    await deleteAccount(deletion);
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/users/me",
      method: "DELETE",
      data: deletion,
    });
  });
});
