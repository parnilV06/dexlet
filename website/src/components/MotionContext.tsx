"use client";

import type { ReactNode } from "react";

/**
 * Spring-only motion wrapper. Calm toggle was intentionally removed from the
 * navbar so the site uses silky, gently damped spring physics everywhere.
 */
export function MotionProvider({ children }: { children: ReactNode }) {
  return <>{children}</>;
}
