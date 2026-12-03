import {reactive} from "vue";

/** 跨模块数据域；页面订阅自己的域，提案 / 练习等操作负责失效。 */
export type RefreshScope =
  | "plans"
  | "sessions"
  | "reports"
  | "reviews"
  | "mastery"
  | "projects";

const versions = reactive<Record<RefreshScope, number>>({
  plans: 0,
  sessions: 0,
  reports: 0,
  reviews: 0,
  mastery: 0,
  projects: 0,
});

export function useRefreshStore() {
  function invalidate(...scopes: RefreshScope[]): void {
    scopes.forEach((scope) => {
      versions[scope] += 1;
    });
  }

  return {versions, invalidate};
}
