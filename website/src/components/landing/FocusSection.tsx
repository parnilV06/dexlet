"use client";

export const FOCUS_TOTAL_SECS = 25 * 60;

export function formatMMSS(sec: number): string {
  const m = Math.floor(sec / 60);
  const s = sec % 60;
  return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
}

interface FocusSectionProps {
  remaining: number;
  running: boolean;
  onToggleRun: () => void;
  onSkip: () => void;
  onReset: () => void;
}

export function FocusSection({
  remaining,
  running,
  onToggleRun,
  onSkip,
  onReset,
}: FocusSectionProps) {
  const isIdle = !running && remaining === FOCUS_TOTAL_SECS;
  const progress = 1 - remaining / FOCUS_TOTAL_SECS;
  const dashOffset = 477.52 * (1 - progress);

  return (
    <section id="focus" data-section="focus" className="px-6 py-24 lg:py-32">
      <div className="mx-auto grid max-w-[1140px] items-center gap-10 lg:grid-cols-12 lg:gap-12">
        <div className="order-2 space-y-7 lg:order-1 lg:col-span-7">
          <div className="max-w-[520px] space-y-3">
            <p className="text-[12px] font-medium uppercase tracking-[0.14em] text-[#2AEAB9]/85">
              Focus Timer &middot; Overlay-Owned
            </p>
            <h2 className="text-[32px] font-semibold leading-[1.1] tracking-[-0.03em] text-[#E9F5F2] sm:text-[40px]">
              Deep focus without another app.
            </h2>
            <p className="text-[15.5px] leading-[1.6] text-[#8AA0AE]">
              The timer lives inside the resident overlay&mdash;so closing the popover keeps your
              session ticking on a quiet floating mini-pill beside Dexlet while it wears its
              over-ear headphones.
            </p>
          </div>

          <div className="glass-card w-full max-w-[400px] space-y-5 p-6">
            <div className="flex items-center justify-between">
              <span className="rounded-full border border-[#2AEAB9]/20 bg-[#2AEAB9]/12 px-2.5 py-1 text-[11px] font-semibold text-[#2AEAB9]">
                Focus Session
              </span>
              <div className="flex items-center gap-1.5" aria-label="Focus block progress: 2 of 4">
                <span className="h-2 w-2 rounded-full bg-[#2AEAB9]" />
                <span className="h-2 w-2 rounded-full bg-[#2AEAB9]" />
                <span className="h-2 w-2 rounded-full bg-white/15" />
                <span className="h-2 w-2 rounded-full bg-white/15" />
              </div>
            </div>

            <div className="flex justify-center py-2">
              <div className="relative flex h-[176px] w-[176px] items-center justify-center">
                <svg width="176" height="176" viewBox="0 0 176 176" className="-rotate-90">
                  <circle
                    cx="88"
                    cy="88"
                    r="76"
                    stroke="rgba(203,239,235,0.09)"
                    strokeWidth="6"
                    fill="none"
                  />
                  <circle
                    cx="88"
                    cy="88"
                    r="76"
                    stroke="#2AEAB9"
                    strokeWidth="6"
                    fill="none"
                    strokeLinecap="round"
                    strokeDasharray="477.52"
                    strokeDashoffset={dashOffset}
                    style={{ transition: "stroke-dashoffset 0.35s linear" }}
                  />
                </svg>
                <div className="absolute text-center">
                  <div className="tabular text-[40px] font-semibold leading-none tracking-[-0.03em] text-[#E9F5F2]">
                    {formatMMSS(remaining)}
                  </div>
                  <div className="mt-1.5 text-[11.5px] text-[#8AA0AE]">
                    {running ? "Focusing..." : isIdle ? "Idle" : "Paused"}
                  </div>
                </div>
              </div>
            </div>

            <div className="flex items-center justify-center gap-2.5">
              <button
                type="button"
                onClick={onToggleRun}
                className="btn-primary min-w-[136px] px-6 py-2.5 text-[13.5px]"
              >
                {running ? "Pause" : isIdle ? "Start Focus" : "Resume"}
              </button>
              <button
                type="button"
                onClick={onSkip}
                disabled={isIdle}
                className="btn-ghost px-3.5 py-2.5 text-[13px] font-medium disabled:pointer-events-none disabled:opacity-35"
              >
                Skip
              </button>
              <button
                type="button"
                onClick={onReset}
                disabled={isIdle}
                className="btn-ghost px-3.5 py-2.5 text-[13px] font-medium disabled:pointer-events-none disabled:opacity-35"
              >
                Reset
              </button>
            </div>
          </div>
        </div>

        <div className="order-1 flex flex-col items-center justify-center lg:order-2 lg:col-span-5">
          <div id="anchor-focus" className="mascot-slot flex w-full max-w-[280px] items-center justify-center" />
          <p className="mt-2 text-[12px] text-[#8AA0AE]/75">Over-ear headphones &amp; live mini-pill</p>
        </div>
      </div>
    </section>
  );
}
