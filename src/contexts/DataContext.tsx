import { createContext, useContext, useState, ReactNode } from "react";

interface DataContextType {
  dataDir: string;
  setDataDir: (dir: string) => void;
}

const DataContext = createContext<DataContextType>({
  dataDir: "",
  setDataDir: () => {},
});

export function DataProvider({ children }: { children: ReactNode }) {
  const [dataDir, setDataDir] = useState("");
  return (
    <DataContext.Provider value={{ dataDir, setDataDir }}>
      {children}
    </DataContext.Provider>
  );
}

export function useDataDir() {
  const ctx = useContext(DataContext);
  if (!ctx) {
    throw new Error("useDataDir must be used within a DataProvider");
  }
  return ctx;
}
