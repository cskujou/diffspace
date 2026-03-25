import { useCallback, useRef } from 'react';
import {
  Settings,
  Play,
  Moon,
  Sun,
  FolderOpen,
  Link,
  Link2Off,
  Upload,
  Target,
} from 'lucide-react';
import { useStore } from '../store';

interface HeaderProps {
  theme: 'light' | 'dark';
  accentColor: string;
  onThemeChange: (theme: 'light' | 'dark') => void;
  onAccentChange: (color: string) => void;
  onCompare: () => void;
  mirrorMode: boolean;
  onMirrorChange: (enabled: boolean) => void;
  benchmarkMode: 'none' | 'a' | 'b';
  onBenchmarkChange: (mode: 'none' | 'a' | 'b') => void;
}

const ACCENT_COLORS = [
  { name: 'gray', color: '#6b7280' },
  { name: 'white', color: '#f3f4f6' },
  { name: 'pink', color: '#ec4899' },
  { name: 'blue', color: '#3b82f6' },
  { name: 'green', color: '#22c55e' },
  { name: 'yellow', color: '#eab308' },
  { name: 'purple', color: '#a855f7' },
];

const API_BASE = '/api';

export function Header({
  theme,
  accentColor,
  onThemeChange,
  onAccentChange,
  onCompare,
  mirrorMode,
  onMirrorChange,
  benchmarkMode,
  onBenchmarkChange,
}: HeaderProps) {
  const { createSpace, loading, error, clearError } = useStore();
  const fileInputRef = useRef<HTMLInputElement>(null);
  const folderInputRef = useRef<HTMLInputElement>(null);

  // Upload files to backend and create space
  const uploadFiles = useCallback(
    async (files: FileList, isFolder: boolean) => {
      const fileArray = Array.from(files);
      if (fileArray.length === 0) return;

      // Create form data
      const formData = new FormData();
      formData.append('is_folder', String(isFolder));

      for (const file of fileArray) {
        formData.append('files', file);
      }

      try {
        const res = await fetch(`${API_BASE}/upload`, {
          method: 'POST',
          body: formData,
        });
        const data = await res.json();
        if (data.success && data.data?.path) {
          await createSpace(data.data.path);
        } else {
          alert(data.error || 'Failed to upload files');
        }
      } catch (e) {
        console.error('Upload failed:', e);
        alert('Upload failed: ' + e);
      }
    },
    [createSpace]
  );

  const handleFileSelect = () => {
    fileInputRef.current?.click();
  };

  const handleFolderSelect = () => {
    folderInputRef.current?.click();
  };

  const handleFileChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const files = e.target.files;
    if (files) {
      uploadFiles(files, false);
    }
    e.target.value = '';
  };

  const handleFolderChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const files = e.target.files;
    if (files) {
      uploadFiles(files, true);
    }
    e.target.value = '';
  };

  return (
    <header className="header">
      <div className="header-left">
        <h1 className="logo">Diffspace</h1>
        <div className="add-space-buttons">
          <button
            className="btn btn-secondary"
            onClick={handleFolderSelect}
            disabled={loading}
            title="Select folder to upload"
          >
            <FolderOpen size={16} />
            Add Folder
          </button>
          <button
            className="btn btn-secondary"
            onClick={handleFileSelect}
            disabled={loading}
            title="Select files to upload"
          >
            <Upload size={16} />
            Add Files
          </button>
        </div>
        {/* Hidden file inputs */}
        <input
          ref={folderInputRef}
          type="file"
          // @ts-expect-error - webkitdirectory is a valid attribute
          webkitdirectory=""
          directory=""
          multiple
          style={{ display: 'none' }}
          onChange={handleFolderChange}
        />
        <input
          ref={fileInputRef}
          type="file"
          multiple
          style={{ display: 'none' }}
          onChange={handleFileChange}
        />
      </div>

      <div className="header-center">
        <div className="mode-toggle">
          <button
            className={`mode-btn ${mirrorMode ? 'active' : ''}`}
            onClick={() => onMirrorChange(!mirrorMode)}
            title={mirrorMode ? 'Mirror mode on' : 'Mirror mode off'}
          >
            {mirrorMode ? <Link size={16} /> : <Link2Off size={16} />}
            <span>Mirror</span>
          </button>

          <button
            className={`mode-btn ${benchmarkMode !== 'none' ? 'active' : ''}`}
            onClick={() => {
              if (benchmarkMode === 'none') {
                onBenchmarkChange('a');
              } else if (benchmarkMode === 'a') {
                onBenchmarkChange('b');
              } else {
                onBenchmarkChange('none');
              }
            }}
            title={
              benchmarkMode === 'none'
                ? 'Benchmark mode: off'
                : benchmarkMode === 'a'
                  ? 'Benchmark: Space A'
                  : 'Benchmark: Space B'
            }
          >
            <Target size={16} />
            <span>
              {benchmarkMode === 'none' ? '基准' : benchmarkMode === 'a' ? 'A 基准' : 'B 基准'}
            </span>
          </button>
        </div>

        <button className="btn btn-primary" onClick={onCompare} disabled={loading}>
          <Play size={16} />
          Compare
        </button>
      </div>

      <div className="header-right">
        <button
          className="theme-btn"
          onClick={() => onThemeChange(theme === 'dark' ? 'light' : 'dark')}
          title={`Switch to ${theme === 'dark' ? 'light' : 'dark'} mode`}
        >
          {theme === 'dark' ? <Sun size={16} /> : <Moon size={16} />}
        </button>

        <div className="accent-colors">
          {ACCENT_COLORS.map((c) => (
            <button
              key={c.name}
              className={`color-btn ${accentColor === c.name ? 'active' : ''}`}
              style={{ backgroundColor: c.color }}
              onClick={() => onAccentChange(c.name)}
              title={c.name}
            />
          ))}
        </div>

        <button className="btn btn-icon" title="Settings">
          <Settings size={16} />
        </button>
      </div>

      {error && (
        <div className="error-toast" onClick={clearError}>
          {error}
        </div>
      )}
    </header>
  );
}
