"use client";

const RAIL_ITEMS = [
  { id: "hero", label: "Hero" },
  { id: "features", label: "Stats" },
  { id: "focus", label: "Focus" },
  { id: "tasks", label: "Tasks & Notes" },
  { id: "reminders", label: "Reminders" },
  { id: "specs", label: "Specs" },
  { id: "docs", label: "Docs" },
  { id: "open-source", label: "Open Source" },
  { id: "download", label: "Download" },
];

export function ProgressDots({ activeSection }: { activeSection: string }) {
  return (
    <aside
      aria-label="Section navigation"
      className="fixed right-5 top-1/2 z-30 hidden -translate-y-1/2 flex-col items-end gap-2.5 lg:flex"
    >
      {RAIL_ITEMS.map((item) => {
        const isActive = activeSection === item.id;
        return (
          <a
            key={item.id}
            href={`#${item.id}`}
            className="rail-item flex items-center gap-2.5 py-0.5"
            aria-label={`Jump to ${item.label}`}
          >
            <span className="rail-tooltip rounded-full border border-white/10 bg-[#081622]/85 px-2 py-0.5 text-[11px] font-medium text-[#CBEFEB]/80">
              {item.label}
            </span>
            <span className={`rail-dot ${isActive ? "active" : ""}`} />
          </a>
        );
      })}
    </aside>
  );
}
