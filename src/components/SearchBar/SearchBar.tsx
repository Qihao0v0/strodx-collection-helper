import { useState, useEffect, useCallback } from "react";
import "./SearchBar.css";

interface SearchBarProps {
  onSearch: (query: string, difficulty?: string) => void;
  difficultyOptions?: string[];
}

export function SearchBar({ onSearch, difficultyOptions = [] }: SearchBarProps) {
  const [query, setQuery] = useState("");
  const [difficulty, setDifficulty] = useState("");
  const [debouncedQuery, setDebouncedQuery] = useState("");

  // Debounce text input
  useEffect(() => {
    const timer = setTimeout(() => setDebouncedQuery(query), 300);
    return () => clearTimeout(timer);
  }, [query]);

  const handleSearch = useCallback(() => {
    onSearch(debouncedQuery, difficulty || undefined);
  }, [debouncedQuery, difficulty, onSearch]);

  useEffect(() => {
    handleSearch();
  }, [debouncedQuery, difficulty, handleSearch]);

  const handleClear = () => {
    setQuery("");
    setDifficulty("");
  };

  return (
    <div className="search-bar">
      <input
        className="search-input"
        type="text"
        placeholder="Search songs, artists..."
        value={query}
        onChange={e => setQuery(e.target.value)}
      />
      <select
        className="difficulty-select"
        value={difficulty}
        onChange={e => setDifficulty(e.target.value)}
      >
        <option value="">All Difficulties</option>
        {difficultyOptions.map(opt => (
          <option key={opt} value={opt}>{opt}</option>
        ))}
      </select>
      {(query || difficulty) && (
        <button className="clear-btn" onClick={handleClear}>Clear</button>
      )}
    </div>
  );
}
