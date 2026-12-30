import type { Metadata } from "next";
import Link from "next/link";
import { Footer } from "@/components/Footer";
import { Navbar } from "@/components/Navbar";
import { SITE_CONFIG, absoluteUrl } from "@/config/site";

export const metadata: Metadata = {
  title: "Privacy Policy",
  description:
    "Dexlet is 100% local-first: zero telemetry, zero analytics, zero network requests, and local SQLite storage on your Windows device.",
  alternates: { canonical: absoluteUrl("/privacy/") },
  openGraph: {
    title: `Privacy Policy · ${SITE_CONFIG.name}`,
    description:
      "Dexlet processes all Screen Time, Focus, Tasks, Notes, and Reminders strictly locally on your PC with zero network access.",
    url: absoluteUrl("/privacy/"),
    type: "article",
    images: [absoluteUrl(SITE_CONFIG.ogImagePath)],
  },
};

const SECTIONS = [
  {
    title: "1. Information Dexlet Collects — None Off-Device",
    body: [
      "Dexlet does not collect, transmit, sell, rent, or share any personal information or usage data with the developer or any third party.",
    ],
    bullets: [
      "Zero network requests: no HTTP client, analytics SDK, crash-reporting SDK, advertising SDK, or cloud sync service.",
      "Zero accounts: no sign-up, login, email address, or subscription required.",
      "Zero telemetry: no diagnostics, metrics, or behavioral events ever leave your computer.",
    ],
  },
  {
    title: "2. Information Processed Locally on Your Device",
    body: [
      "All data stays exclusively in your local SQLite database at %LOCALAPPDATA%\\Dexlet\\dexlet.db (or the app's isolated package LocalCache\\Local\\Dexlet\\dexlet.db folder when installed via the Microsoft Store).",
    ],
    bullets: [
      "Screen Time activity: queries the foreground executable filename (e.g., Code.exe) and idle duration locally. Window titles, document contents, keystrokes, screenshots, and clipboard contents are never recorded. Dexlet's own processes are excluded.",
      "Fullscreen detection: checks foreground window bounds locally only to hide Dexlet during fullscreen games or videos.",
      "Productivity data: Focus sessions, Tasks, Notes, Reminders, pet name, window anchor, and settings are stored only in local SQLite.",
      "Local IPC: dexlet-overlay.exe and dexlet-ui.exe talk solely over local Windows named pipes (\\\\.\\pipe\\dexlet-ipc and \\\\.\\pipe\\dexlet-ui-ipc). Nothing is exposed over TCP/UDP.",
    ],
  },
  {
    title: "3. Windows Permissions & Capabilities",
    body: [
      "Microsoft Store builds request only runFullTrust (required for the transparent Win32 desktop overlay, global hotkey, local named-pipe IPC, active-window tracking, and PlaySoundW micro-audio) and intentionally omit internetClient.",
    ],
  },
  {
    title: "4. Deleting Your Data & Uninstalling",
    body: [
      "Microsoft Store installs are deleted automatically by Windows when you uninstall Dexlet via Settings › Apps › Installed apps. For Inno Setup or portable installs, close Dexlet from the tray, run the uninstaller (or delete the folder), and remove %LOCALAPPDATA%\\Dexlet\\ to erase local history.",
    ],
  },
  {
    title: "5. Children's Privacy & Policy Changes",
    body: [
      "Because Dexlet collects and transmits no personal data of any kind, it does not knowingly collect personal information from children or anyone else. Any future change to data handling will be published here and in the repository PRIVACY.md before shipping.",
    ],
  },
];

export default function PrivacyPage() {
  return (
    <div className="min-h-screen bg-[#040d15] text-[#E9F5F2]">
      <Navbar />
      <main className="mx-auto max-w-[780px] px-6 pb-16 pt-28">
        <div className="glass-card space-y-8 p-7 sm:p-10">
          <header className="space-y-2 border-b border-[#CBEFEB]/10 pb-6">
            <p className="text-[11.5px] font-medium uppercase tracking-[0.14em] text-[#2AEAB9]/85">
              100% Local-First Guarantee
            </p>
            <h1 className="text-[30px] font-semibold tracking-[-0.03em] text-[#E9F5F2] sm:text-[38px]">
              Privacy Policy
            </h1>
            <p className="text-[13px] text-[#8EA3B0]">Last updated: December 30, 2026</p>
          </header>

          <div className="space-y-7 text-[14.5px] leading-[1.68] text-[#CBEFEB]/85">
            {SECTIONS.map((section) => (
              <section key={section.title} className="space-y-2.5">
                <h2 className="text-[17px] font-semibold tracking-[-0.015em] text-[#E9F5F2]">
                  {section.title}
                </h2>
                {section.body.map((p) => (
                  <p key={p} className="text-[#8EA3B0]">
                    {p}
                  </p>
                ))}
                {section.bullets && (
                  <ul className="list-disc space-y-1.5 pl-5 text-[#8EA3B0]">
                    {section.bullets.map((item) => (
                      <li key={item}>{item}</li>
                    ))}
                  </ul>
                )}
              </section>
            ))}

            <section className="space-y-2 border-t border-[#CBEFEB]/10 pt-6">
              <h2 className="text-[17px] font-semibold tracking-[-0.015em] text-[#E9F5F2]">
                6. Contact
              </h2>
              <p className="text-[#8EA3B0]">
                Questions about this policy or Dexlet&apos;s local data handling? Open an issue on{" "}
                <a
                  href={SITE_CONFIG.githubIssuesUrl}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="font-medium text-[#2AEAB9] hover:underline"
                >
                  GitHub Issues
                </a>{" "}
                or review the{" "}
                <Link href="/docs/" className="font-medium text-[#CBEFEB] hover:text-[#2AEAB9]">
                  documentation
                </Link>
                .
              </p>
            </section>
          </div>
        </div>
      </main>
      <Footer />
    </div>
  );
}
