import { useState, useCallback, DragEvent, useEffect } from 'react';
import { useStore } from './store';
import { Header } from './components/Header';
import { SpaceTree } from './components/SpaceTree';
import { DiffView } from './components/DiffView';
import './App.css';

function App() {
  const { spaces, selectedSpaces, compare, createSpace, fetchSpaces, diffTree } = useStore();

  // Fetch spaces on mount
  useEffect(() => {
    fetchSpaces();
  }, [fetchSpaces]);

  // Auto-select first two spaces when loaded
  useEffect(() => {
    if (spaces.length >= 2 && !selectedSpaces.a && !selectedSpaces.b) {
      useStore.setState({
        selectedSpaces: { a: spaces[0].id, b: spaces[1].id },
      });
    }
  }, [spaces, selectedSpaces]);

  const [mirrorMode, setMirrorMode] = useState(true);
  const [benchmarkMode, setBenchmarkMode] = useState<'none' | 'a' | 'b'>('none');
  const [theme, setTheme] = useState<'light' | 'dark'>('light');
  const [accentColor, setAccentColor] = useState('blue');
  const [isDragging, setIsDragging] = useState(false);

  // Auto-compare when two different spaces are selected
  useEffect(() => {
    const a = selectedSpaces.a;
    const b = selectedSpaces.b;
    // Auto compare when both spaces are selected and different
    if (a && b && a !== b && !diffTree) {
      compare(a, b);
    }
    // If same space, clear diff tree (skip directory compare, allow file comparison)
    if (a && b && a === b) {
      useStore.setState({ diffTree: null });
    }
  }, [selectedSpaces.a, selectedSpaces.b, compare, diffTree]);

  const handleSpaceSelect = (spaceId: string, side: 'a' | 'b') => {
    const current = selectedSpaces;
    if (side === 'a') {
      useStore.setState({ selectedSpaces: { a: spaceId, b: current.b } });
    } else {
      useStore.setState({ selectedSpaces: { a: current.a, b: spaceId } });
    }
  };

  const handleCompare = () => {
    const { a, b } = selectedSpaces;
    if (a && b) {
      compare(a, b);
    }
  };

  const handleDragOver = useCallback((e: DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setIsDragging(true);
  }, []);

  const handleDragLeave = useCallback((e: DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setIsDragging(false);
  }, []);

  const handleDrop = useCallback(
    async (e: DragEvent) => {
      e.preventDefault();
      e.stopPropagation();
      setIsDragging(false);

      // Get the file path from the dropped files
      const files = e.dataTransfer.files;
      if (files.length > 0) {
        // Try to get the path from the first file
        // @ts-expect-error - path is available in some browser environments
        const filePath = files[0]?.path;
        if (filePath) {
          await createSpace(filePath);
        }
      }
    },
    [createSpace]
  );

  return (
    <div
      className={`app theme-${theme} accent-${accentColor} ${isDragging ? 'dragging' : ''}`}
      onDragOver={handleDragOver}
      onDragLeave={handleDragLeave}
      onDrop={handleDrop}
    >
      <Header
        theme={theme}
        accentColor={accentColor}
        onThemeChange={setTheme}
        onAccentChange={setAccentColor}
        onCompare={handleCompare}
        mirrorMode={mirrorMode}
        onMirrorChange={setMirrorMode}
        benchmarkMode={benchmarkMode}
        onBenchmarkChange={setBenchmarkMode}
      />

      <div className="main-content">
        <div className="space-panel left">
          <h3>Space A</h3>
          <SpaceTree
            spaceId={selectedSpaces.a}
            side="a"
            onSelect={(id) => handleSpaceSelect(id, 'a')}
            mirrorMode={mirrorMode}
            benchmarkMode={benchmarkMode}
          />
        </div>

        <div className="diff-panel">
          <DiffView />
        </div>

        <div className="space-panel right">
          <h3>Space B</h3>
          <SpaceTree
            spaceId={selectedSpaces.b}
            side="b"
            onSelect={(id) => handleSpaceSelect(id, 'b')}
            mirrorMode={mirrorMode}
            benchmarkMode={benchmarkMode}
          />
        </div>
      </div>
    </div>
  );
}

export default App;
