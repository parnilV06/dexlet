"use client";

import { createContext, useContext, useEffect, useState, type ReactNode } from "react";

interface MotionContextValue {
  calmMode: boolean;
  toggleMotion: () => void;
}

const MotionContext = createContext<MotionContextValue>({
  calmMode: false,
  toggleMotion: () => {},
});

export function MotionProvider({ children }: { children: ReactNode }) {
  const [calmMode, setCalmMode] = useState(false);

  useEffect(() => {
    const mq = window.matchMedia("(prefers-reduced-motion: reduce)");
    if (mq.matches) {
      setCalmMode(true);
    }
    const handler = (e: MediaQueryListEvent) => setCalmMode(e.matches);
    mq.addEventListener("change", handler);
    return () => mq.removeEventListener("change", handler);
  }, []);

  useEffect(() => {
    document.body.classList.toggle("calm-motion", calmMode);
  }, [calmMode]);

  const toggleMotion = () => setCalmMode((prev) => !prev);

  return (
    <MotionContext.Provider value={{ calmMode, toggleMotion }}>
      {children}
    </MotionContext.Provider>
  );
}

export function useMotion() {
  return useContext(MotionContext);
}
