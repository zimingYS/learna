import type { QueryClient } from "@tanstack/react-query";

export async function invalidateProjectQueries(
  queryClient: QueryClient,
  projectId?: string,
): Promise<void> {
  const invalidations: Promise<unknown>[] = [
    queryClient.invalidateQueries({ queryKey: ["projects"] }),
    queryClient.invalidateQueries({ queryKey: ["stats"] }),
    queryClient.invalidateQueries({ queryKey: ["plan"] }),
    queryClient.invalidateQueries({ queryKey: ["projectStats"] }),
  ];
  if (projectId) {
    invalidations.push(
      queryClient.invalidateQueries({ queryKey: ["project", projectId] }),
      queryClient.invalidateQueries({ queryKey: ["projectStats", projectId] }),
    );
  }
  await Promise.all(invalidations);
}
