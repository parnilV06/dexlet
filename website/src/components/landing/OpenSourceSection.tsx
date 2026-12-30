import { GitFork, Heart, Lock, Star } from "lucide-react";
import { SITE_CONFIG } from "@/config/site";
import { RevealOnView } from "./RevealOnView";

const PILLS = [
  { label: "Free Forever", icon: Heart },
  { label: "100% Local", icon: Lock },
  { label: `Open Source (${SITE_CONFIG.cargoLicense})`, icon: GitFork },
];

export function OpenSourceSection() {
  return (
    <section
      id="open-source"
      data-section="open-source"
      className="snap-section flex min-h-[100dvh] items-center px-6 pb-8 pt-20 lg:h-[100dvh]"
    >
      <RevealOnView className="mx-auto w-full max-w-[920px]">
        <div className="glass-card relative overflow-hidden p-8 text-center sm:p-12">
          <div
            aria-hidden="true"
            className="pointer-events-none absolute -top-24 left-1/2 h-48 w-[420px] -translate-x-1/2 rounded-full bg-[#2AEAB9]/12 blur-3xl"
          />

          <div className="relative z-10 flex flex-col items-center space-y-5">
            <p className="text-[11.5px] font-medium uppercase tracking-[0.14em] text-[#2AEAB9]/85">
              Community &amp; Transparency
            </p>
            <h2 className="text-[30px] font-semibold leading-[1.08] tracking-[-0.03em] text-[#E9F5F2] sm:text-[42px]">
              Free, local, and open source.
            </h2>
            <p className="max-w-[560px] text-[15px] leading-[1.6] text-[#8EA3B0]">
              Dexlet is free forever with zero accounts, zero subscriptions, and zero telemetry.
              Every line of Rust runs locally on your machine and is developed in the open under{" "}
              <span className="font-mono-code text-[13.5px] text-[#CBEFEB]">
                {SITE_CONFIG.cargoLicense}
              </span>
              .
            </p>

            <div className="flex flex-wrap items-center justify-center gap-2.5 pt-1">
              {PILLS.map((pill) => {
                const Icon = pill.icon;
                return (
                  <span
                    key={pill.label}
                    className="inline-flex items-center gap-2 rounded-full border border-[#CBEFEB]/12 bg-white/[0.035] px-4 py-1.5 text-[12.5px] font-medium text-[#CBEFEB]"
                  >
                    <Icon className="h-3.5 w-3.5 text-[#2AEAB9]" />
                    {pill.label}
                  </span>
                );
              })}
            </div>

            <div className="flex flex-wrap items-center justify-center gap-3 pt-2">
              <a
                href={SITE_CONFIG.githubRepoUrl}
                target="_blank"
                rel="noopener noreferrer"
                className="btn-primary inline-flex items-center gap-2 px-6 py-2.5 text-[13.5px]"
              >
                <Star className="h-4 w-4" strokeWidth={2.2} />
                Star on GitHub
              </a>
              <a
                href={SITE_CONFIG.githubIssuesUrl}
                target="_blank"
                rel="noopener noreferrer"
                className="btn-ghost inline-flex items-center gap-2 px-6 py-2.5 text-[13.5px] font-medium"
              >
                <GitFork className="h-4 w-4 text-[#CBEFEB]" />
                Contribute on GitHub
              </a>
            </div>
          </div>
        </div>
      </RevealOnView>
    </section>
  );
}
