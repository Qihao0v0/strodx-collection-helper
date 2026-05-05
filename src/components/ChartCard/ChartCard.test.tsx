import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { describe, it, expect, vi } from "vitest";
import { ChartCard } from "./ChartCard";

vi.mock("react-router-dom", async () => {
  const actual = await vi.importActual("react-router-dom");
  return { ...actual, useNavigate: vi.fn() };
});

describe("ChartCard", () => {
  const props = {
    levelId: "Future",
    title: "Future",
    artist: "STAR",
    difficulties: { "Exp": "7+", "Mas": "9" },
    tags: ["01. maimai"],
  };

  it("renders level ID and artist", () => {
    render(<MemoryRouter><ChartCard {...props} /></MemoryRouter>);
    expect(screen.getByText("Future")).toBeInTheDocument();
    expect(screen.getByText("STAR")).toBeInTheDocument();
  });

  it("renders difficulty string", () => {
    render(<MemoryRouter><ChartCard {...props} /></MemoryRouter>);
    expect(screen.getByText(/Exp=7\+.*Mas=9/)).toBeInTheDocument();
  });

  it("renders tag badges", () => {
    render(<MemoryRouter><ChartCard {...props} /></MemoryRouter>);
    expect(screen.getByText("01. maimai")).toBeInTheDocument();
  });
});
