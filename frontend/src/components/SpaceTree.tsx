import { useState } from 'react';
import { Folder, File, ChevronRight, ChevronDown, FileDiff, FilePlus } from 'lucide-react';
import { useStore, DiffNode } from '../store';

interface SpaceTreeProps {
  spaceId: string | null;
  side: 'a' | 'b';
  onSelect: (path: string) => void;
  mirrorMode: boolean;
  benchmarkMode: 'none' | 'a' | 'b';
}

// eslint-disable-next-line @typescript-eslint/no-unused-vars
export function SpaceTree({ spaceId, side, onSelect, mirrorMode, benchmarkMode }: SpaceTreeProps) {
  const { diffTree, selectedFile, selectFile, spaces } = useStore();
  const [expanded, setExpanded] = useState<Set<string>>(new Set(['/']));

  const space = spaces.find((s) => s.id === spaceId);
  const selectedPath = side === 'a' ? selectedFile.a : selectedFile.b;

  const toggleExpand = (path: string) => {
    const newExpanded = new Set(expanded);
    if (newExpanded.has(path)) {
      newExpanded.delete(path);
    } else {
      newExpanded.add(path);
    }
    setExpanded(newExpanded);
  };

  const handleSelect = (path: string) => {
    if (side === 'a') {
      selectFile(path, 'a');
      if (mirrorMode && diffTree) {
        // Try to find the same relative path in space B
        const pathB = findMatchingPath(path, diffTree.children, side);
        if (pathB) {
          selectFile(pathB, 'b');
        }
      }
    } else {
      selectFile(path, 'b');
      if (mirrorMode && diffTree) {
        const pathA = findMatchingPath(path, diffTree.children, side);
        if (pathA) {
          selectFile(pathA, 'a');
        }
      }
    }
  };

  // Find matching path in the other space
  const findMatchingPath = (
    currentPath: string,
    nodes: DiffNode[],
    currentSide: 'a' | 'b'
  ): string | null => {
    // Note: targetSide would be used for future extension

    for (const node of nodes) {
      if (!node.is_dir && node.path === currentPath) {
        return node.path;
      }
      if (node.is_dir && node.children.length > 0) {
        const found = findMatchingPath(currentPath, node.children, currentSide);
        if (found) return found;
      }
    }
    return null;
  };

  if (!space) {
    return (
      <div className="space-tree empty">
        <div className="empty-state">
          <Folder size={48} />
          <p>No space selected</p>
          <p className="hint">Add a space to get started</p>
        </div>
      </div>
    );
  }

  if (!diffTree) {
    return (
      <div className="space-tree">
        <div className="space-header">
          <span className="space-name">{space.name}</span>
          <span className="space-type">{space.space_type}</span>
        </div>
        <p className="hint">Click "Compare" to see the diff tree</p>
      </div>
    );
  }

  const renderNode = (node: DiffNode, depth: number = 0) => {
    const isExpanded = expanded.has(node.path);
    const isSelected = selectedPath === node.path;

    // Filter out nodes based on benchmark mode
    if (benchmarkMode !== 'none') {
      // If benchmark is A, hide items only in B (extra in B)
      // If benchmark is B, hide items only in A (extra in A)
      if (node.diff_type === 'onlyinone') {
        if (benchmarkMode === 'a' && side === 'b' && node.counts.only_in_b > 0) return null;
        if (benchmarkMode === 'b' && side === 'a' && node.counts.only_in_a > 0) return null;
      }
    }

    // Determine badge colors
    const counts = node.counts;
    const showYellow = counts.content_diff > 0;
    const showGreen = side === 'a' ? counts.only_in_a > 0 : counts.only_in_b > 0;
    const showRed = side === 'a' ? counts.only_in_b > 0 : counts.only_in_a > 0;

    // Determine row class based on diff type
    let rowClass = 'node-row';
    if (isSelected) rowClass += ' selected';
    if (node.diff_type === 'onlyinone' && side === 'a') rowClass += ' only-in-a';
    if (node.diff_type === 'onlyinone' && side === 'b') rowClass += ' only-in-b';
    if (node.diff_type === 'contentdiff') rowClass += ' content-diff';

    return (
      <div key={node.path} className="tree-node">
        <div
          className={rowClass}
          style={{ paddingLeft: `${depth * 16 + 8}px` }}
          onClick={() => !node.is_dir && handleSelect(node.path)}
        >
          {node.is_dir ? (
            <button
              className="expand-btn"
              onClick={(e) => {
                e.stopPropagation();
                toggleExpand(node.path);
              }}
            >
              {isExpanded ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
            </button>
          ) : (
            <span className="node-icon">
              {node.diff_type === 'contentdiff' && (
                <FileDiff size={14} className="diff-icon yellow" />
              )}
              {node.diff_type === 'onlyinone' && <FilePlus size={14} className="diff-icon green" />}
              {!node.diff_type && <File size={14} />}
            </span>
          )}

          <span className="node-name">{node.name}</span>

          {node.is_dir && (showYellow || showRed || showGreen) && (
            <span className="badges">
              {showYellow && <span className="badge yellow">{counts.content_diff}</span>}
              {showRed && (
                <span className="badge red">
                  {side === 'a' ? counts.only_in_b : counts.only_in_a}
                </span>
              )}
              {showGreen && (
                <span className="badge green">
                  {side === 'a' ? counts.only_in_a : counts.only_in_b}
                </span>
              )}
            </span>
          )}
        </div>

        {node.is_dir && isExpanded && node.children.map((child) => renderNode(child, depth + 1))}
      </div>
    );
  };

  return (
    <div className="space-tree">
      <div className="space-header">
        <span className="space-name">{space.name}</span>
        <span className="space-type">{space.space_type}</span>
      </div>
      <div className="tree-content">{diffTree.children.map((node) => renderNode(node))}</div>
    </div>
  );
}
