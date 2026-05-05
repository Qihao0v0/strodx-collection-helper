import { render, screen } from "@testing-library/react";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import { describe, it, expect, vi } from "vitest";
import { ChartDetail } from "./ChartDetail";

const Wrapper = ({ children }: { children: React.ReactNode }) => (
  <MemoryRouter initialEntries={["/song/Future"]}>
    <Routes>
      <Route path="/song/:levelId" element={children} />
    </Routes>
  </MemoryRouter>
);

describe("ChartDetail", () => {
  const chart = {
    levelId: "Future", title: "Future", artist: "STAR", bpm: 130,
    difficulties: { Lv1: "3", Lv2: "7", Lv3: "7+" },
    charters: { Lv3: "Team" },
    tags: ["01. maimai"],
  };

  it("renders title and artist", () => {
    render(
      <Wrapper>
        <ChartDetail chart={chart} onAddTag={vi.fn()} onRemoveTag={vi.fn()} />
      </Wrapper>
    );
    expect(screen.getByText("Future")).toBeInTheDocument();
    expect(screen.getByText("STAR")).toBeInTheDocument();
  });

  it("renders BPM", () => {
    render(
      <Wrapper>
        <ChartDetail chart={chart} onAddTag={vi.fn()} onRemoveTag={vi.fn()} />
      </Wrapper>
    );
    expect(screen.getByText("BPM: 130")).toBeInTheDocument();
  });

  it("renders difficulty table", () => {
    render(
      <Wrapper>
        <ChartDetail chart={chart} onAddTag={vi.fn()} onRemoveTag={vi.fn()} />
      </Wrapper>
    );
    expect(screen.getByText("7+")).toBeInTheDocument();
  });

  it("renders tags", () => {
    render(
      <Wrapper>
        <ChartDetail chart={chart} onAddTag={vi.fn()} onRemoveTag={vi.fn()} />
      </Wrapper>
    );
    expect(screen.getByText("01. maimai")).toBeInTheDocument();
  });

  it("shows not found when chart is null", () => {
    render(
      <MemoryRouter initialEntries={["/song/Missing"]}>
        <Routes>
          <Route path="/song/:levelId" element={<ChartDetail chart={null} onAddTag={vi.fn()} onRemoveTag={vi.fn()} />} />
        </Routes>
      </MemoryRouter>
    );
    expect(screen.getByText(/not found/)).toBeInTheDocument();
  });
});
