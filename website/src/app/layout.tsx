import type { Metadata, Viewport } from "next";
import { JetBrains_Mono, Plus_Jakarta_Sans } from "next/font/google";
import { MotionProvider } from "@/components/MotionContext";
import { ToastProvider } from "@/components/Toast";
import { SITE_CONFIG, absoluteUrl } from "@/config/site";
import "./globals.css";

const plusJakartaSans = Plus_Jakarta_Sans({
  subsets: ["latin"],
  weight: ["400", "500", "600", "700", "800"],
  variable: "--font-plus-jakarta",
  display: "swap",
});

const jetBrainsMono = JetBrains_Mono({
  subsets: ["latin"],
  weight: ["400", "500"],
  variable: "--font-jetbrains-mono",
  display: "swap",
});

export const viewport: Viewport = {
  themeColor: "#040d15",
  colorScheme: "dark",
};

export const metadata: Metadata = {
  metadataBase: new URL(SITE_CONFIG.siteUrl),
  title: {
    default: "Dexlet — Your desk, quietly alive",
    template: "%s · Dexlet",
  },
  description: SITE_CONFIG.description,
  keywords: [
    "Dexlet",
    "Windows 11 desktop companion",
    "Rust desktop pet",
    "zero GPU productivity app",
    "local-first focus timer",
    "Pomodoro timer Windows",
    "screen time tracker",
    "cpui",
    "tiny-skia",
  ],
  icons: {
    icon: [
      { url: "/favicon.ico", sizes: "32x32", type: "image/x-icon" },
      { url: "/icon.svg", type: "image/svg+xml" },
    ],
    shortcut: "/favicon.ico",
  },
  openGraph: {
    type: "website",
    siteName: SITE_CONFIG.name,
    title: "Dexlet — Your desk, quietly alive",
    description: SITE_CONFIG.description,
    url: absoluteUrl("/"),
    images: [
      {
        url: absoluteUrl(SITE_CONFIG.ogImagePath),
        width: 1200,
        height: 630,
        alt: "Dexlet — Your quiet Windows 11 companion",
      },
    ],
  },
  twitter: {
    card: "summary_large_image",
    title: "Dexlet — Your desk, quietly alive",
    description: SITE_CONFIG.description,
    images: [absoluteUrl(SITE_CONFIG.ogImagePath)],
  },
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html
      lang="en"
      data-scroll-behavior="smooth"
      className={`${plusJakartaSans.variable} ${jetBrainsMono.variable}`}
    >
      <body className="selection:bg-[#2AEAB9]/25 selection:text-[#E9F5F2]">
        <MotionProvider>
          <ToastProvider>{children}</ToastProvider>
        </MotionProvider>
      </body>
    </html>
  );
}
