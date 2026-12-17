import type { KbFolder } from "./api";

export interface FolderNode extends KbFolder {
  children: FolderNode[];
}

export interface FolderOption {
  id: string;
  label: string;
}

function compareNames(left: string, right: string): number {
  return left.localeCompare(right, "zh-Hans-CN");
}

export function buildFolderTree(folders: KbFolder[]): FolderNode[] {
  const byParent = new Map<string | null, KbFolder[]>();

  for (const folder of folders) {
    const siblings = byParent.get(folder.parentId) ?? [];
    siblings.push(folder);
    byParent.set(folder.parentId, siblings);
  }

  function build(parentId: string | null): FolderNode[] {
    return (byParent.get(parentId) ?? [])
      .slice()
      .sort((left, right) => compareNames(left.name, right.name))
      .map((folder) => ({
        ...folder,
        children: build(folder.id),
      }));
  }

  return build(null);
}

export function collectDescendantIds(folders: KbFolder[], folderId: string): Set<string> {
  const descendants = new Set<string>();
  const queue = [folderId];

  while (queue.length > 0) {
    const current = queue.pop() as string;
    for (const folder of folders) {
      if (folder.parentId === current && !descendants.has(folder.id)) {
        descendants.add(folder.id);
        queue.push(folder.id);
      }
    }
  }

  return descendants;
}

export function folderOptions(folders: KbFolder[]): FolderOption[] {
  const byId = new Map(folders.map((folder) => [folder.id, folder]));

  function labelFor(folder: KbFolder): string {
    const names: string[] = [];
    const seen = new Set<string>();
    let current: KbFolder | undefined = folder;

    while (current && !seen.has(current.id)) {
      names.unshift(current.name);
      seen.add(current.id);
      current = current.parentId ? byId.get(current.parentId) : undefined;
    }

    return names.join(" / ");
  }

  return folders
    .map((folder) => ({ id: folder.id, label: labelFor(folder) }))
    .sort((left, right) => compareNames(left.label, right.label));
}
