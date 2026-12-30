"use client";

import { Settings, X } from "lucide-react";
import { useState } from "react";
import { RevealOnView } from "./RevealOnView";

const STATS_DATA = {
  today: {
    label: "Dec 30",
    total: "4h 12m",
    codingPct: 64,
    apps: [
      { name: "Antigravity IDE", time: "2h 18m", pct: 55 },
      { name: "Google Chrome", time: "54m", pct: 21 },
      { name: "WhatsApp", time: "38m", pct: 15 },
      { name: "Snipping Tool", time: "22m", pct: 9 },
    ],
  },
  week: {
    label: "Last 7 days",
    total: "29h 40m",
    codingPct: 68,
    apps: [
      { name: "Antigravity IDE", time: "17h 12m", pct: 58 },
      { name: "Google Chrome", time: "6h 05m", pct: 20 },
      { name: "WhatsApp", time: "4h 18m", pct: 15 },
      { name: "Snipping Tool", time: "2h 05m", pct: 7 },
    ],
  },
} as const;

export function StatsSection({ onAppHover }: { onAppHover: (hovering: boolean) => void }) {
  const [range, setRange] = useState<"today" | "week">("today");
  const d = STATS_DATA[range];
  const circ = 157.08;
  const dashOffset = circ * (1 - d.codingPct / 100);

  return (
    <section
      id="features"
      data-section="features"
      className="snap-section flex min-h-[100dvh] items-center px-6 pb-8 pt-20 lg:h-[100dvh]"
    >
      <RevealOnView className="mx-auto grid w-full max-w-[1100px] items-center gap-8 lg:grid-cols-12 lg:gap-10">
        <div className="order-1 flex flex-col items-center justify-center lg:col-span-5">
          <div id="anchor-features" className="mascot-slot flex w-full max-w-[260px] items-center justify-center" />
        </div>

        <div className="order-2 space-y-4 lg:col-span-7">
          <div className="max-w-[520px] space-y-2">
            <p className="text-[11.5px] font-medium uppercase tracking-[0.14em] text-[#2AEAB9]/85">
              Screen Time &middot; Default View
            </p>
            <h2 className="text-[28px] font-semibold leading-[1.1] tracking-[-0.03em] text-[#E9F5F2] sm:text-[36px]">
              Glanceable stats, right off the pet.
            </h2>
            <p className="text-[14.5px] leading-[1.55] text-[#8AA0AE]">
              Click Dexlet once and its compact glass popover grows right above it&mdash;opening
              directly to today&rsquo;s active apps and coding share, excluding Dexlet itself.
            </p>
          </div>

          <div className="glass-card w-full max-w-[392px] space-y-3 p-4">
            <div className="flex items-center justify-between">
              <div>
                <div className="text-[13.5px] font-semibold leading-tight text-[#E9F5F2]">Dexlet</div>
                <div className="text-[10.5px] text-[#8AA0AE]">Local-first activity</div>
              </div>
              <div className="flex items-center gap-1.5 text-[#8AA0AE]">
                <span className="flex h-6 w-6 items-center justify-center rounded-full bg-white/[0.04]">
                  <Settings className="h-3 w-3" />
                </span>
                <span className="flex h-6 w-6 items-center justify-center rounded-full bg-white/[0.04]">
                  <X className="h-3 w-3" />
                </span>
              </div>
            </div>

            <div className="seg-track w-full justify-between text-[11px]">
              <span className="seg-btn active flex-1 px-2 py-1 text-center">Stats</span>
              <a href="#focus" className="seg-btn flex-1 px-2 py-1 text-center">
                Focus
              </a>
              <a href="#tasks" className="seg-btn flex-1 px-2 py-1 text-center">
                Tasks
              </a>
              <a href="#tasks" className="seg-btn flex-1 px-2 py-1 text-center">
                Notes
              </a>
              <a href="#reminders" className="seg-btn flex-1 px-2 py-1 text-center">
                Remind
              </a>
            </div>

            <div className="flex items-center justify-between">
              <div className="seg-track">
                <button
                  type="button"
                  onClick={() => setRange("today")}
                  className={`seg-btn ${range === "today" ? "active" : ""}`}
                >
                  Today
                </button>
                <button
                  type="button"
                  onClick={() => setRange("week")}
                  className={`seg-btn ${range === "week" ? "active" : ""}`}
                >
                  7 Days
                </button>
              </div>
              <span className="tabular text-[11px] text-[#8AA0AE]">{d.label}</span>
            </div>

            <div className="flex items-center gap-4 rounded-2xl border border-white/[0.05] bg-white/[0.025] p-2.5">
              <div className="relative flex h-[60px] w-[60px] shrink-0 items-center justify-center">
                <svg width="60" height="60" viewBox="0 0 60 60" className="-rotate-90">
                  <circle
                    cx="30"
                    cy="30"
                    r="25"
                    stroke="rgba(203,239,235,0.12)"
                    strokeWidth="5"
                    fill="none"
                  />
                  <circle
                    cx="30"
                    cy="30"
                    r="25"
                    stroke="#2AEAB9"
                    strokeWidth="5"
                    fill="none"
                    strokeLinecap="round"
                    strokeDasharray={circ}
                    strokeDashoffset={dashOffset}
                    style={{ transition: "stroke-dashoffset 0.55s cubic-bezier(0.22,1,0.36,1)" }}
                  />
                </svg>
                <span className="tabular absolute text-[13px] font-semibold text-[#E9F5F2]">
                  {d.codingPct}%
                </span>
              </div>
              <div className="space-y-0.5">
                <div className="text-[10.5px] font-medium uppercase tracking-wider text-[#8AA0AE]">
                  Coding Share
                </div>
                <div className="tabular text-[22px] font-semibold leading-none tracking-tight text-[#E9F5F2]">
                  {d.total}
                </div>
                <div className="text-[11px] text-[#8AA0AE]">Total active time</div>
              </div>
            </div>

            <div className="space-y-1.5">
              {d.apps.map((app) => (
                <div
                  key={app.name}
                  onMouseEnter={() => onAppHover(true)}
                  onMouseLeave={() => onAppHover(false)}
                  className="-mx-2 cursor-pointer rounded-lg px-2 py-1 transition hover:bg-white/[0.04]"
                >
                  <div className="mb-1 flex items-center justify-between text-[12px]">
                    <span className="font-medium text-[#E9F5F2]">{app.name}</span>
                    <span className="tabular text-[#8AA0AE]">
                      {app.time} &middot; {app.pct}%
                    </span>
                  </div>
                  <div className="h-1.5 w-full overflow-hidden rounded-full bg-white/[0.07]">
                    <div
                      className="h-full rounded-full bg-[#2AEAB9] transition-all duration-500"
                      style={{ width: `${app.pct}%` }}
                    />
                  </div>
                </div>
              ))}
            </div>
          </div>
        </div>
      </RevealOnView>
    </section>
  );
}
