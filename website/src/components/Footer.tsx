import Link from "next/link";
import { SITE_CONFIG } from "@/config/site";

export function Footer() {
  return (
    <footer className="relative z-10 flex flex-col items-center gap-3 pb-4 pt-16 text-center text-[12px] tracking-wide text-[#8EA3B0]/75">
      <div className="flex flex-wrap items-center justify-center gap-x-5 gap-y-2">
        <Link href="/docs/" className="transition hover:text-[#CBEFEB]">
          Docs
        </Link>
        <Link href="/docs/getting-started/" className="transition hover:text-[#CBEFEB]">
          Getting Started
        </Link>
        <Link href="/docs/building-from-source/" className="transition hover:text-[#CBEFEB]">
          Build from Source
        </Link>
        <Link href="/docs/extending-overview/" className="transition hover:text-[#CBEFEB]">
          Extending Dexlet
        </Link>
        <a
          href={SITE_CONFIG.githubRepoUrl}
          target="_blank"
          rel="noopener noreferrer"
          className="transition hover:text-[#CBEFEB]"
        >
          GitHub
        </a>
      </div>
      <p>
        Dexlet &middot; Built in Rust &middot; Zero GPU &middot; Local-first &middot;{" "}
        {SITE_CONFIG.license} License
      </p>
    </footer>
  );
}
