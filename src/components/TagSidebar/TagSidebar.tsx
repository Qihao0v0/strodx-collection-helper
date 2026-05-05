import { useState } from "react";
import "./TagSidebar.css";

export interface TagInfo {
  name: string;
  songCount: number;
}

interface TagSidebarProps {
  tags: TagInfo[];
  selectedTag: string | null;
  onSelectTag: (name: string | null) => void;
  onCreateTag: (name: string) => void;
  onRenameTag: (oldName: string, newName: string) => void;
  onDeleteTag: (name: string) => void;
  quickTagMode?: boolean;
  quickTagName?: string | null;
  onToggleQuickTagMode?: () => void;
}

export function TagSidebar({
  tags,
  selectedTag,
  onSelectTag,
  onCreateTag,
  onRenameTag,
  onDeleteTag,
  quickTagMode = false,
  quickTagName = null,
  onToggleQuickTagMode = () => {},
}: TagSidebarProps) {
  const [newTagName, setNewTagName] = useState("");
  const [renaming, setRenaming] = useState<string | null>(null);
  const [renameValue, setRenameValue] = useState("");

  const handleCreate = () => {
    const name = newTagName.trim();
    if (!name) return;
    onCreateTag(name);
    setNewTagName("");
  };

  const handleRename = (oldName: string) => {
    const name = renameValue.trim();
    if (!name || name === oldName) {
      setRenaming(null);
      setRenameValue("");
      return;
    }
    onRenameTag(oldName, name);
    setRenaming(null);
    setRenameValue("");
  };

  return (
    <div className="tag-sidebar">
      <h3 className="tag-sidebar-title">Tags</h3>
      <button
        className={`quick-tag-btn ${quickTagMode ? "active" : ""}`}
        onClick={onToggleQuickTagMode}
        title="Choose a tag, then click chart cards to add or remove it."
      >
        Quick Tag
      </button>
      {quickTagMode && (
        <div className="quick-tag-hint">
          {quickTagName ? `Target: ${quickTagName}` : "Select a tag below"}
        </div>
      )}
      <ul className="tag-list">
        <li
          className={`tag-item ${selectedTag === null ? "selected" : ""}`}
          onClick={() => onSelectTag(null)}
        >
          All Charts ({tags.reduce((s, t) => s + t.songCount, 0)})
        </li>
        {tags.map(tag => (
          <li
            key={tag.name}
            className={`tag-item ${selectedTag === tag.name ? "selected" : ""} ${quickTagMode && quickTagName === tag.name ? "quick-target" : ""}`}
            onClick={() => onSelectTag(tag.name)}
          >
            {renaming === tag.name ? (
              <input
                className="rename-input"
                value={renameValue}
                onChange={e => setRenameValue(e.target.value)}
                onBlur={() => handleRename(tag.name)}
                onKeyDown={e => {
                  if (e.key === "Enter") handleRename(tag.name);
                  if (e.key === "Escape") {
                    setRenaming(null);
                    setRenameValue("");
                  }
                }}
                autoFocus
                onClick={e => e.stopPropagation()}
              />
            ) : (
              <>
                <span className="tag-name">{tag.name}</span>
                <span className="tag-count">{tag.songCount}</span>
                <span className="tag-actions">
                  <button
                    onClick={e => {
                      e.stopPropagation();
                      setRenaming(tag.name);
                      setRenameValue(tag.name);
                    }}
                    title="Rename"
                  >
                    Rename
                  </button>
                  <button
                    onClick={e => {
                      e.stopPropagation();
                      onDeleteTag(tag.name);
                    }}
                    title="Delete"
                  >
                    Delete
                  </button>
                </span>
              </>
            )}
          </li>
        ))}
      </ul>
      <div className="tag-create">
        <input
          placeholder="New tag..."
          value={newTagName}
          onChange={e => setNewTagName(e.target.value)}
          onKeyDown={e => {
            if (e.key === "Enter") handleCreate();
          }}
        />
        <button onClick={handleCreate}>+</button>
      </div>
    </div>
  );
}
