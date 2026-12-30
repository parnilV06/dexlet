"use client";

import { Download } from "lucide-react";
import Link from "next/link";
import { usePathname } from "next/navigation";
import { DexletMark } from "./DexletMark";

interface NavbarProps {
  activeSection?: string;
  onOpenDownload?: () => void;
}

export function Navbar({ activeSection, onOpenDownload }: NavbarProps) {
  const pathname = usePathname();
  const isDocsRoute = pathname.startsWith("/docs");

  const featuresActive =
    !isDocsRoute &&
    (activeSection === "features" ||
      activeSection === "focus" ||
      activeSection === "tasks" ||
      activeSection === "reminders");
  const specsActive = !isDocsRoute && activeSection === "specs";
  const docsActive = isDocsRoute || activeSection === "docs";

  return (
    <header className="pointer-events-none fixed top-[16px] left-0 right-0 z-40 flex justify-center px-4">
      <nav
        aria-label="Primary navigation"
        className="glass-pill pointer-events-auto flex h-12 w-full max-w-[600px] items-center justify-between gap-3 px-2.5 sm:px-4"
      >
        <Link
          href={isDocsRoute ? "/" : "/#hero"}
          className="flex items-center gap-2 pl-1 pr-1 text-[14px] font-semibold tracking-tight text-[#E9F5F2] transition hover:opacity-90"
        >
          <DexletMark size={22} />
          <span>Dexlet</span>
        </Link>

        <div className="hidden items-center gap-1 text-[13px] font-medium text-[#8EA3B0] md:flex">
          <Link
            href="/#features"
            className={`flex items-center gap-1.5 rounded-full px-3 py-1.5 transition hover:text-[#E9F5F2] ${
              featuresActive ? "text-[#E9F5F2]" : ""
            }`}
          >
            <span
              className={`h-1 w-1 rounded-full bg-[#2AEAB9] transition-opacity ${
                featuresActive ? "opacity-100" : "opacity-0"
              }`}
            />
            Features
          </Link>
          <Link
            href="/#specs"
            className={`flex items-center gap-1.5 rounded-full px-3 py-1.5 transition hover:text-[#E9F5F2] ${
              specsActive ? "text-[#E9F5F2]" : ""
            }`}
          >
            <span
              className={`h-1 w-1 rounded-full bg-[#2AEAB9] transition-opacity ${
                specsActive ? "opacity-100" : "opacity-0"
              }`}
            />
            Specs
          </Link>
          <Link
            href="/docs/"
            className={`flex items-center gap-1.5 rounded-full px-3 py-1.5 transition hover:text-[#E9F5F2] ${
              docsActive ? "text-[#E9F5F2]" : ""
            }`}
          >
            <span
              className={`h-1 w-1 rounded-full bg-[#2AEAB9] transition-opacity ${
                docsActive ? "opacity-100" : "opacity-0"
              }`}
            />
            Docs
          </Link>
        </div>

        {onOpenDownload ? (
          <button
            type="button"
            onClick={onOpenDownload}
            className="btn-primary flex items-center gap-1.5 px-3.5 py-1.5 text-[12.5px]"
          >
            <Download className="h-3.5 w-3.5" strokeWidth={2.4} />
            <span>Download</span>
          </button>
        ) : (
          <Link
            href="/#download"
            className="btn-primary flex items-center gap-1.5 px-3.5 py-1.5 text-[12.5px]"
          >
            <Download className="h-3.5 w-3.5" strokeWidth={2.4} />
            <span>Download</span>
          </Link>
        )}
      </nav>
    </header>
  );
}
