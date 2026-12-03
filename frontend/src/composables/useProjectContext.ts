import {
  inject,
  provide,
  ref,
  watch,
  type InjectionKey,
  type Ref,
} from "vue";
import {describeError} from "../api/http";
import {fetchProject, type ProjectItem} from "../api/projects";

export interface ProjectContext {
  project: Ref<ProjectItem | null>;
  loading: Ref<boolean>;
  error: Ref<string>;
  reload: () => Promise<void>;
}

const PROJECT_CONTEXT_KEY: InjectionKey<ProjectContext> = Symbol("project-context");

/**
 * 项目上下文以路由参数为唯一来源；请求代际保证切换项目时旧响应不会覆盖新项目。
 */
export function createProjectContext(projectId: Ref<string>): ProjectContext {
  const project = ref<ProjectItem | null>(null);
  const loading = ref(true);
  const error = ref("");
  let generation = 0;

  async function reload(): Promise<void> {
    const current = ++generation;
    loading.value = true;
    error.value = "";

    try {
      const data = await fetchProject(projectId.value);
      if (current === generation) {
        project.value = data;
      }
    } catch (cause: unknown) {
      if (current === generation) {
        project.value = null;
        error.value = describeError(cause);
      }
    } finally {
      if (current === generation) {
        loading.value = false;
      }
    }
  }

  watch(
    projectId,
    (next) => {
      project.value = null;
      if (next === "") {
        generation++;
        loading.value = false;
        error.value = "项目不存在";
        return;
      }
      void reload();
    },
    {immediate: true},
  );

  return {project, loading, error, reload};
}

export function provideProjectContext(context: ProjectContext): void {
  provide(PROJECT_CONTEXT_KEY, context);
}

export function useProjectContext(): ProjectContext {
  const context = inject(PROJECT_CONTEXT_KEY);
  if (context === undefined) {
    throw new Error("useProjectContext 必须在 ProjectWorkspaceLayout 内使用");
  }
  return context;
}
