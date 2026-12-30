import { ArrowRight, BookOpen, Code2, Palette } from "lucide-react";
import Link from "next/link";
import { RevealOnView } from "./RevealOnView";

const GATEWAY_TILES = [
  {
    href: "/docs/getting-started/",
    title: "User Guide",
    badge: "Stable",
    badgeClass: "bg-[#2AEAB9]/12 text-[#2AEAB9]",
    description:
      "Install Dexlet, explore Stats, Focus, Tasks, Notes, 3-mode Reminders, hotkeys, and privacy settings.",
    icon: BookOpen,
  },
  {
    href: "/docs/architecture/",
    title: "Developer Docs",
    badge: "Rust 1.89+",
    badgeClass: "bg-[#CBEFEB]/10 text-[#CBEFEB]",
    description:
      "3-crate workspace split, dual named-pipe IPC, SQLite WAL schema v2, and Windows CI build steps.",
    icon: Code2,
  },
  {
    href: "/docs/extending-overview/",
    title: "Extending Dexlet",
    badge: "Planned",
    badgeClass: "bg-[#173247] text-[#CBEFEB]/80",
    description:
      "Roadmap for custom skins, Aurora theme tokens, mascot expressions, and community feature modules.",
    icon: Palette,
  },
];

export function DocsGatewaySection() {
  return (
    <section
      id="docs"
      data-section="docs"
      className="snap-section flex min-h-[100dvh] items-center px-6 pb-8 pt-20 lg:h-[100dvh]"
    >
      <RevealOnView className="mx-auto w-full max-w-[1040px] space-y-6">
        <div className="flex flex-col justify-between gap-4 sm:flex-row sm:items-end">
          <div className="max-w-[520px] space-y-2">
            <p className="text-[11.5px] font-medium uppercase tracking-[0.14em] text-[#2AEAB9]/85">
              Documentation
            </p>
            <h2 className="text-[28px] font-semibold leading-[1.1] tracking-[-0.03em] text-[#E9F5F2] sm:text-[36px]">
              Simple to run. Clean to build.
            </h2>
          </div>
          <Link
            href="/docs/"
            className="btn-ghost flex items-center gap-2 self-start px-4 py-2 text-[12.5px] font-medium text-[#CBEFEB] sm:self-auto"
          >
            Browse all docs
            <ArrowRight className="h-3.5 w-3.5 text-[#2AEAB9]" />
          </Link>
        </div>

        <div className="glass-card grid gap-4 p-5 md:grid-cols-3">
          {GATEWAY_TILES.map((tile) => {
            const Icon = tile.icon;
            return (
              <Link
                key={tile.href}
                href={tile.href}
                className="group flex flex-col justify-between rounded-2xl border border-white/[0.07] bg-white/[0.025] p-5 transition hover:border-[#2AEAB9]/35 hover:bg-white/[0.05]"
              >
                <div className="space-y-3">
                  <div className="flex items-center justify-between gap-2">
                    <span className="flex h-9 w-9 items-center justify-center rounded-xl bg-[#173247]/80 text-[#2AEAB9]">
                      <Icon className="h-4 w-4" />
                    </span>
                    <span
                      className={`rounded-full px-2.5 py-0.5 text-[10.5px] font-medium ${tile.badgeClass}`}
                    >
                      {tile.badge}
                    </span>
                  </div>
                  <h3 className="text-[16px] font-semibold text-[#E9F5F2]">{tile.title}</h3>
                  <p className="text-[13px] leading-relaxed text-[#8EA3B0]">{tile.description}</p>
                </div>
                <div className="mt-4 flex items-center gap-1.5 text-[12.5px] font-medium text-[#CBEFEB] transition group-hover:text-[#2AEAB9]">
                  Read guide
                  <ArrowRight className="h-3.5 w-3.5 transition-transform group-hover:translate-x-0.5" />
                </div>
              </Link>
            );
          })}
        </div>
      </RevealOnView>
    </section>
  );
}
