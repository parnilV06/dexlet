import Link from "next/link";
import { SITE_CONFIG } from "@/config/site";

export function Footer() {
  return (
    <footer className="relative z-10 flex flex-col items-center gap-2 pb-2 pt-8 text-center text-[12px] tracking-wide text-[#8EA3B0]/75">
      <div className="flex flex-wrap items-center justify-center gap-x-5 gap-y-1.5">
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
        <Link href="/privacy/" className="transition hover:text-[#CBEFEB]">
          Privacy
        </Link>
      </div>
      <p>
        Dexlet &middot; Built in Rust &middot; Zero GPU &middot; Local-first &middot;{" "}
        {SITE_CONFIG.license}
      </p>
      <p className="text-[11.5px] text-[#8EA3B0]/65">
        Made by{" "}
        <a
          href={SITE_CONFIG.authorUrl}
          target="_blank"
          rel="noopener noreferrer"
          className="font-medium text-[#CBEFEB]/85 underline-offset-4 transition hover:text-[#2AEAB9] hover:underline"
        >
          {SITE_CONFIG.authorName}
        </a>
      </p>
    </footer>
  );
}
