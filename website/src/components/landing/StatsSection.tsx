"use client";

import { Settings, X } from "lucide-react";
import { useState } from "react";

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
  const circ = 169.64;
  const dashOffset = circ * (1 - d.codingPct / 100);

  return (
    <section id="features" data-section="features" className="px-6 py-24 lg:py-32">
      <div className="mx-auto grid max-w-[1140px] items-center gap-10 lg:grid-cols-12 lg:gap-12">
        <div className="order-1 flex flex-col items-center justify-center lg:col-span-5">
          <div id="anchor-features" className="mascot-slot flex w-full max-w-[280px] items-center justify-center" />
        </div>

        <div className="order-2 space-y-7 lg:col-span-7">
          <div className="max-w-[520px] space-y-3">
            <p className="text-[12px] font-medium uppercase tracking-[0.14em] text-[#2AEAB9]/85">
              Screen Time &middot; Default View
            </p>
            <h2 className="text-[32px] font-semibold leading-[1.1] tracking-[-0.03em] text-[#E9F5F2] sm:text-[40px]">
              Glanceable stats, right off the pet.
            </h2>
            <p className="text-[15.5px] leading-[1.6] text-[#8AA0AE]">
              Click Dexlet once and its compact glass popover grows right above it&mdash;opening
              directly to today&rsquo;s active apps and coding share, with Dexlet&rsquo;s own
              windows neatly excluded.
            </p>
          </div>

          <div className="glass-card w-full max-w-[392px] space-y-4 p-4">
            <div className="flex items-center justify-between">
              <div>
                <div className="text-[14px] font-semibold leading-tight text-[#E9F5F2]">Dexlet</div>
                <div className="text-[11px] text-[#8AA0AE]">Local-first activity</div>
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

            <div className="seg-track w-full justify-between text-[11.5px]">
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

            <div className="flex items-center justify-between pt-0.5">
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

            <div className="flex items-center gap-4 rounded-2xl border border-white/[0.05] bg-white/[0.025] p-3">
              <div className="relative flex h-[68px] w-[68px] shrink-0 items-center justify-center">
                <svg width="68" height="68" viewBox="0 0 68 68" className="-rotate-90">
                  <circle
                    cx="34"
                    cy="34"
                    r="27"
                    stroke="rgba(203,239,235,0.12)"
                    strokeWidth="5.5"
                    fill="none"
                  />
                  <circle
                    cx="34"
                    cy="34"
                    r="27"
                    stroke="#2AEAB9"
                    strokeWidth="5.5"
                    fill="none"
                    strokeLinecap="round"
                    strokeDasharray={circ}
                    strokeDashoffset={dashOffset}
                    style={{ transition: "stroke-dashoffset 0.55s cubic-bezier(0.22,1,0.36,1)" }}
                  />
                </svg>
                <span className="tabular absolute text-[14px] font-semibold text-[#E9F5F2]">
                  {d.codingPct}%
                </span>
              </div>
              <div className="space-y-1">
                <div className="text-[11px] font-medium uppercase tracking-wider text-[#8AA0AE]">
                  Coding Share
                </div>
                <div className="tabular text-[24px] font-semibold leading-none tracking-tight text-[#E9F5F2]">
                  {d.total}
                </div>
                <div className="text-[11.5px] text-[#8AA0AE]">Total active time</div>
              </div>
            </div>

            <div className="space-y-2.5 pt-0.5">
              {d.apps.map((app) => (
                <div
                  key={app.name}
                  onMouseEnter={() => onAppHover(true)}
                  onMouseLeave={() => onAppHover(false)}
                  className="-mx-2 cursor-pointer rounded-lg px-2 py-1.5 transition hover:bg-white/[0.04]"
                >
                  <div className="mb-1 flex items-center justify-between text-[12.5px]">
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
      </div>
    </section>
  );
}
