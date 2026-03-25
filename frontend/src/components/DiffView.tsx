import { useEffect } from 'react';
import { FileX, FileQuestion } from 'lucide-react';
import { useStore } from '../store';

export function DiffView() {
  const { selectedFile, diffResult, computeDiff, loading } = useStore();

  useEffect(() => {
    if (selectedFile.a && selectedFile.b) {
      computeDiff(selectedFile.a, selectedFile.b);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [selectedFile.a, selectedFile.b]);

  // Both files missing
  if (!selectedFile.a && !selectedFile.b) {
    return (
      <div className="diff-view empty">
        <div className="empty-state">
          <FileQuestion size={64} />
          <p>Select a file to compare</p>
          <p className="hint">Click on a file in either space tree</p>
        </div>
      </div>
    );
  }

  // One file missing
  if (!selectedFile.a || !selectedFile.b) {
    const missingSide = !selectedFile.a ? 'Space A' : 'Space B';
    const existingPath = selectedFile.a || selectedFile.b;

    return (
      <div className="diff-view missing">
        <div className="missing-notice">
          <FileX size={48} />
          <p>This file only exists in {missingSide}</p>
          <p className="hint">{existingPath}</p>
        </div>
      </div>
    );
  }

  // Loading
  if (loading) {
    return (
      <div className="diff-view loading">
        <div className="loading-state">
          <div className="spinner" />
          <p>Computing diff...</p>
        </div>
      </div>
    );
  }

  // Error
  if (!diffResult) {
    return (
      <div className="diff-view error">
        <p>Failed to compute diff</p>
      </div>
    );
  }

  // Stats
  const { stats } = diffResult;

  return (
    <div className="diff-view">
      <div className="diff-header">
        <div className="diff-stats">
          <span className="stat additions">+{stats.additions}</span>
          <span className="stat deletions">-{stats.deletions}</span>
          <span className="stat unchanged">{stats.unchanged}</span>
        </div>
      </div>

      <div className="diff-content">
        {diffResult.hunks.map((hunk, hunkIndex) => (
          <div key={hunkIndex} className="hunk">
            <div className="hunk-header">
              @@ -{hunk.start_a},{hunk.end_a - hunk.start_a + 1} +{hunk.start_b},
              {hunk.end_b - hunk.start_b + 1} @@
            </div>
            <div className="hunk-content">
              {hunk.lines.map((line, lineIndex) => (
                <div key={lineIndex} className={`diff-line ${line.change_type}`}>
                  <span className="line-num line-a">{line.line_a || ''}</span>
                  <span className="line-num line-b">{line.line_b || ''}</span>
                  <span className="line-marker">
                    {line.change_type === 'added' && '+'}
                    {line.change_type === 'removed' && '-'}
                    {line.change_type === 'unchanged' && ' '}
                  </span>
                  <span className="line-content">{line.content}</span>
                </div>
              ))}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
