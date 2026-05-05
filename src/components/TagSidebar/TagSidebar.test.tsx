import { render, screen, fireEvent } from "@testing-library/react";
import { describe, it, expect, vi } from "vitest";
import { TagSidebar } from "./TagSidebar";

describe("TagSidebar", () => {
  const tags = [
    { name: "Favorites", songCount: 10 },
    { name: "Recent", songCount: 3 },
  ];

  it("renders all tags with counts", () => {
    render(<TagSidebar tags={tags} selectedTag={null} onSelectTag={vi.fn()} onCreateTag={vi.fn()} onRenameTag={vi.fn()} onDeleteTag={vi.fn()} />);
    expect(screen.getByText("Favorites")).toBeInTheDocument();
    expect(screen.getByText("Recent")).toBeInTheDocument();
  });

  it("renders All Charts with total count", () => {
    render(<TagSidebar tags={tags} selectedTag={null} onSelectTag={vi.fn()} onCreateTag={vi.fn()} onRenameTag={vi.fn()} onDeleteTag={vi.fn()} />);
    expect(screen.getByText(/All Charts/)).toBeInTheDocument();
  });

  it("calls onSelectTag when tag clicked", () => {
    const onSelect = vi.fn();
    render(<TagSidebar tags={tags} selectedTag={null} onSelectTag={onSelect} onCreateTag={vi.fn()} onRenameTag={vi.fn()} onDeleteTag={vi.fn()} />);
    fireEvent.click(screen.getByText("Favorites"));
    expect(onSelect).toHaveBeenCalledWith("Favorites");
  });
});
