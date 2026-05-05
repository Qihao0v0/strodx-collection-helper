import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import { describe, it, expect, vi } from "vitest";
import { SearchBar } from "./SearchBar";

describe("SearchBar", () => {
  it("renders input and select", () => {
    render(<SearchBar onSearch={vi.fn()} />);
    expect(screen.getByPlaceholderText("Search songs, artists...")).toBeInTheDocument();
    expect(screen.getByText("All Difficulties")).toBeInTheDocument();
  });

  it("calls onSearch with debounced query", async () => {
    const onSearch = vi.fn();
    render(<SearchBar onSearch={onSearch} />);
    fireEvent.change(screen.getByPlaceholderText("Search songs, artists..."), { target: { value: "Future" } });
    await waitFor(() => { expect(onSearch).toHaveBeenCalledWith("Future", undefined); }, { timeout: 500 });
  });

  it("shows clear button when query entered", () => {
    render(<SearchBar onSearch={vi.fn()} />);
    expect(screen.queryByText("Clear")).toBeNull();
    fireEvent.change(screen.getByPlaceholderText("Search songs, artists..."), { target: { value: "test" } });
    expect(screen.getByText("Clear")).toBeInTheDocument();
  });
});
