export type TreeFileNode = {
  kind: "file";
  key: string;
  name: string;
  baseName: string;
  depth: number;
  index: number;
};

export type TreeFolderNode = {
  kind: "folder";
  key: string;
  path: string;
  name: string;
  depth: number;
  children: TreeNode[];
  fileIndices: number[];
};

export type TreeNode = TreeFolderNode | TreeFileNode;

export type BuiltFileTree = {
  nodes: TreeNode[];
  folderKeys: string[];
  topFolderKeys: string[];
  hasFolders: boolean;
};

type MutableFolder = {
  path: string;
  name: string;
  depth: number;
  folders: Map<string, MutableFolder>;
  files: TreeFileNode[];
  fileIndices: number[];
};

function makeFolder(path: string, name: string, depth: number): MutableFolder {
  return {
    path,
    name,
    depth,
    folders: new Map(),
    files: [],
    fileIndices: [],
  };
}

/**
 * Builds a deterministic collapsible folder tree from relative `/`-separated paths.
 * Keys incorporate the job ID and full relative path so duplicate basenames across
 * folders remain strictly distinct and never collide.
 */
export function buildFileTree(jobId: string, fileNames: string[]): BuiltFileTree {
  const root = makeFolder("", "", -1);
  const folderKeys: string[] = [];
  const topFolderKeys: string[] = [];
  let hasFolders = false;

  for (let index = 0; index < fileNames.length; index++) {
    const rawName = fileNames[index];
    const parts = rawName.split("/").filter((part) => part.length > 0);
    if (parts.length <= 1) {
      root.files.push({
        kind: "file",
        key: `${jobId}::file::${rawName}`,
        name: rawName,
        baseName: parts[0] ?? rawName,
        depth: 0,
        index,
      });
      root.fileIndices.push(index);
      continue;
    }

    hasFolders = true;
    let current = root;
    let prefix = "";
    for (let d = 0; d < parts.length - 1; d++) {
      const seg = parts[d];
      prefix = prefix ? `${prefix}/${seg}` : seg;
      let next = current.folders.get(seg);
      if (!next) {
        next = makeFolder(prefix, seg, d);
        current.folders.set(seg, next);
      }
      next.fileIndices.push(index);
      current = next;
    }

    current.files.push({
      kind: "file",
      key: `${jobId}::file::${rawName}`,
      name: rawName,
      baseName: parts[parts.length - 1],
      depth: parts.length - 1,
      index,
    });
  }

  function finalize(folder: MutableFolder): TreeNode[] {
    const sortedFolders = [...folder.folders.values()].sort((a, b) =>
      a.name.localeCompare(b.name, undefined, { numeric: true, sensitivity: "base" }),
    );
    const folderNodes: TreeFolderNode[] = sortedFolders.map((sub) => {
      const key = `${jobId}::dir::${sub.path}`;
      folderKeys.push(key);
      if (sub.depth === 0) topFolderKeys.push(key);
      return {
        kind: "folder",
        key,
        path: sub.path,
        name: sub.name,
        depth: sub.depth,
        children: finalize(sub),
        fileIndices: sub.fileIndices,
      };
    });
    const sortedFiles = [...folder.files].sort((a, b) =>
      a.baseName.localeCompare(b.baseName, undefined, {
        numeric: true,
        sensitivity: "base",
      }),
    );
    return [...folderNodes, ...sortedFiles];
  }

  return {
    nodes: finalize(root),
    folderKeys,
    topFolderKeys,
    hasFolders,
  };
}

export function flattenVisibleTree(
  nodes: TreeNode[],
  openFolders: ReadonlySet<string>,
): TreeNode[] {
  const out: TreeNode[] = [];
  function walk(list: TreeNode[]) {
    for (const node of list) {
      out.push(node);
      if (node.kind === "folder" && openFolders.has(node.key)) {
        walk(node.children);
      }
    }
  }
  walk(nodes);
  return out;
}
