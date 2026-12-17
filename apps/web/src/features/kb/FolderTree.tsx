import type { KbFolder } from "./api";
import { buildFolderTree, type FolderNode } from "./tree";

interface FolderTreeProps {
  folders: KbFolder[];
  selectedFolderId: string | null;
  onSelectFolder: (folderId: string | null) => void;
  onCreateFolder: (parentId: string | null) => void;
  onEditFolder: (folder: KbFolder) => void;
  onDeleteFolder: (folder: KbFolder) => void;
}

function selectionClass(selected: boolean): string {
  return [
    "min-w-0 flex-1 truncate rounded-lg px-2 py-1.5 text-left text-sm transition-colors",
    "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500",
    selected
      ? "bg-emerald-50 font-semibold text-emerald-800"
      : "text-slate-700 hover:bg-slate-100",
  ].join(" ");
}

const iconButtonClass =
  "inline-flex h-7 w-7 shrink-0 items-center justify-center rounded-md text-xs font-medium text-slate-400 transition-colors hover:bg-slate-200 hover:text-slate-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500";

function FolderBranch({
  nodes,
  depth,
  selectedFolderId,
  onSelectFolder,
  onCreateFolder,
  onEditFolder,
  onDeleteFolder,
}: {
  nodes: FolderNode[];
  depth: number;
  selectedFolderId: string | null;
  onSelectFolder: (folderId: string | null) => void;
  onCreateFolder: (parentId: string | null) => void;
  onEditFolder: (folder: KbFolder) => void;
  onDeleteFolder: (folder: KbFolder) => void;
}) {
  return (
    <ul className="space-y-1">
      {nodes.map((folder) => {
        const selected = selectedFolderId === folder.id;
        return (
          <li key={folder.id}>
            <div className="flex items-center gap-0.5 rounded-xl pr-1">
              <button
                type="button"
                onClick={() => onSelectFolder(folder.id)}
                aria-current={selected ? "true" : undefined}
                className={selectionClass(selected)}
                style={{ paddingLeft: `${8 + depth * 12}px` }}
                title={folder.name}
              >
                {folder.name}
              </button>
              <button
                type="button"
                onClick={() => onCreateFolder(folder.id)}
                className={iconButtonClass}
                title="新建子文件夹"
                aria-label={`在「${folder.name}」下新建子文件夹`}
              >
                ＋
              </button>
              <button
                type="button"
                onClick={() => onEditFolder(folder)}
                className={iconButtonClass}
                title="编辑/移动文件夹"
                aria-label={`编辑文件夹「${folder.name}」`}
              >
                改
              </button>
              <button
                type="button"
                onClick={() => onDeleteFolder(folder)}
                className={`${iconButtonClass} hover:bg-rose-50 hover:text-rose-700`}
                title="删除文件夹"
                aria-label={`删除文件夹「${folder.name}」`}
              >
                删
              </button>
            </div>
            {folder.children.length > 0 ? (
              <FolderBranch
                nodes={folder.children}
                depth={depth + 1}
                selectedFolderId={selectedFolderId}
                onSelectFolder={onSelectFolder}
                onCreateFolder={onCreateFolder}
                onEditFolder={onEditFolder}
                onDeleteFolder={onDeleteFolder}
              />
            ) : null}
          </li>
        );
      })}
    </ul>
  );
}

export function FolderTree({
  folders,
  selectedFolderId,
  onSelectFolder,
  onCreateFolder,
  onEditFolder,
  onDeleteFolder,
}: FolderTreeProps) {
  const tree = buildFolderTree(folders);

  return (
    <div>
      <div className="flex items-center justify-between gap-2 px-1">
        <span className="text-xs font-semibold uppercase tracking-wide text-slate-500">
          文件夹
        </span>
        <button
          type="button"
          onClick={() => onCreateFolder(null)}
          className={iconButtonClass}
          title="新建根文件夹"
          aria-label="新建根文件夹"
        >
          ＋
        </button>
      </div>

      <div className="mt-1 flex items-center gap-0.5 rounded-xl pr-1">
        <button
          type="button"
          onClick={() => onSelectFolder(null)}
          aria-current={selectedFolderId === null ? "true" : undefined}
          className={selectionClass(selectedFolderId === null)}
        >
          全部文档
        </button>
      </div>

      {tree.length === 0 ? (
        <p className="px-2 py-3 text-xs leading-5 text-slate-500">
          还没有文件夹，可以用 ＋ 新建文件夹整理文档。
        </p>
      ) : (
        <div className="mt-1">
          <FolderBranch
            nodes={tree}
            depth={0}
            selectedFolderId={selectedFolderId}
            onSelectFolder={onSelectFolder}
            onCreateFolder={onCreateFolder}
            onEditFolder={onEditFolder}
            onDeleteFolder={onDeleteFolder}
          />
        </div>
      )}
    </div>
  );
}
