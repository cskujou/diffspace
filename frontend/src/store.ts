import { create } from 'zustand';

export interface Space {
  id: string;
  name: string;
  space_type: 'folder' | 'file';
  root_path: string;
  is_valid: boolean;
  error?: string;
}

export interface FileNode {
  name: string;
  path: string;
  is_dir: boolean;
  size?: number;
  children: FileNode[];
}

export interface DiffNode {
  name: string;
  path: string;
  is_dir: boolean;
  diff_type?: 'onlyinone' | 'contentdiff' | 'identical';
  children: DiffNode[];
  counts: {
    content_diff: number;
    only_in_a: number;
    only_in_b: number;
  };
}

export interface DiffLine {
  line_a?: number;
  line_b?: number;
  change_type: 'added' | 'removed' | 'unchanged';
  content: string;
}

export interface DiffHunk {
  start_a: number;
  end_a: number;
  start_b: number;
  end_b: number;
  lines: DiffLine[];
}

export interface DiffResult {
  hunks: DiffHunk[];
  stats: {
    additions: number;
    deletions: number;
    unchanged: number;
  };
}

interface AppState {
  spaces: Space[];
  selectedSpaces: { a: string | null; b: string | null };
  diffTree: DiffNode | null;
  selectedFile: { a: string | null; b: string | null };
  diffResult: DiffResult | null;
  loading: boolean;
  error: string | null;

  // Benchmark mode
  benchmarkMode: 'none' | 'a' | 'b';

  // Actions
  fetchSpaces: () => Promise<void>;
  createSpace: (path: string) => Promise<void>;
  selectSpace: (spaceId: string, side: 'a' | 'b') => void;
  compare: (spaceA: string, spaceB: string) => Promise<void>;
  selectFile: (path: string | null, side: 'a' | 'b') => void;
  computeDiff: (pathA: string, pathB: string) => Promise<void>;
  clearError: () => void;
  setBenchmarkMode: (mode: 'none' | 'a' | 'b') => void;
}

const API_BASE = '/api';

export const useStore = create<AppState>((set, get) => ({
  spaces: [],
  selectedSpaces: { a: null, b: null },
  diffTree: null,
  selectedFile: { a: null, b: null },
  diffResult: null,
  loading: false,
  error: null,
  benchmarkMode: 'none',

  fetchSpaces: async () => {
    try {
      set({ loading: true, error: null });
      const res = await fetch(`${API_BASE}/spaces`);
      const data = await res.json();
      if (data.success) {
        set({ spaces: data.data });
        // Auto-select first two spaces
        if (data.data.length >= 2) {
          set({
            selectedSpaces: { a: data.data[0].id, b: data.data[1].id },
          });
        }
      } else {
        set({ error: data.error });
      }
    } catch (e) {
      set({ error: String(e) });
    } finally {
      set({ loading: false });
    }
  },

  createSpace: async (path: string) => {
    try {
      set({ loading: true, error: null });
      const res = await fetch(`${API_BASE}/spaces`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ path }),
      });
      const data = await res.json();
      if (data.success) {
        const { spaces } = get();
        set({ spaces: [...spaces, data.data] });
      } else {
        set({ error: data.error });
      }
    } catch (e) {
      set({ error: String(e) });
    } finally {
      set({ loading: false });
    }
  },

  selectSpace: (spaceId: string, side: 'a' | 'b') => {
    const current = get().selectedSpaces;
    if (side === 'a') {
      set({ selectedSpaces: { a: spaceId, b: current.b } });
    } else {
      set({ selectedSpaces: { a: current.a, b: spaceId } });
    }
  },

  compare: async (spaceA: string, spaceB: string) => {
    try {
      set({ loading: true, error: null });
      const res = await fetch(`${API_BASE}/compare`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ space_a: spaceA, space_b: spaceB }),
      });
      const data = await res.json();
      if (data.success) {
        set({ diffTree: data.data.tree });
      } else {
        set({ error: data.error });
      }
    } catch (e) {
      set({ error: String(e) });
    } finally {
      set({ loading: false });
    }
  },

  selectFile: (path: string | null, side: 'a' | 'b') => {
    const current = get().selectedFile;
    if (side === 'a') {
      set({ selectedFile: { a: path, b: current.b } });
    } else {
      set({ selectedFile: { a: current.a, b: path } });
    }
  },

  computeDiff: async (pathA: string, pathB: string) => {
    const { selectedSpaces } = get();
    if (!selectedSpaces.a || !selectedSpaces.b) return;

    try {
      set({ loading: true, error: null });
      const res = await fetch(`${API_BASE}/diff`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          space_a: selectedSpaces.a,
          space_b: selectedSpaces.b,
          path_a: pathA,
          path_b: pathB,
        }),
      });
      const data = await res.json();
      if (data.success) {
        set({ diffResult: data.data });
      } else {
        set({ error: data.error });
      }
    } catch (e) {
      set({ error: String(e) });
    } finally {
      set({ loading: false });
    }
  },

  clearError: () => set({ error: null }),

  setBenchmarkMode: (mode: 'none' | 'a' | 'b') => set({ benchmarkMode: mode }),
}));
