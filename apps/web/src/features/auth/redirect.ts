function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

/**
 * Resolve the page a user should return to after authentication.
 *
 * Only accept internal absolute paths to avoid turning router state into an
 * open redirect if state is ever influenced by an external source.
 */
export function resolvePostAuthTarget(state: unknown): string {
  if (!isRecord(state) || !isRecord(state.from)) {
    return "/";
  }

  const { pathname, search, hash } = state.from;

  if (
    typeof pathname !== "string" ||
    !pathname.startsWith("/") ||
    pathname.startsWith("//")
  ) {
    return "/";
  }

  const safeSearch =
    typeof search === "string" && search.startsWith("?") ? search : "";
  const safeHash =
    typeof hash === "string" && hash.startsWith("#") ? hash : "";

  return `${pathname}${safeSearch}${safeHash}`;
}
