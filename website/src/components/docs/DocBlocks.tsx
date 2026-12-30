"use client";

import { AlertTriangle, ArrowRight, Check, Copy, Info, Lightbulb } from "lucide-react";
import Link from "next/link";
import { useState, type ReactNode } from "react";
import { useToast } from "@/components/Toast";
import type { DocBadge, DocBlock } from "@/data/docs/types";

export function Badge({ label }: { label: DocBadge }) {
  const styles: Record<DocBadge, string> = {
    Stable: "border-[#2AEAB9]/25 bg-[#2AEAB9]/12 text-[#2AEAB9]",
    "Windows 11": "border-[#CBEFEB]/18 bg-[#CBEFEB]/[0.08] text-[#CBEFEB]",
    "Rust 1.89+": "border-[#CBEFEB]/18 bg-[#173247]/80 text-[#CBEFEB]",
    Planned: "border-amber-300/20 bg-amber-300/[0.08] text-amber-200/90",
    Roadmap: "border-[#CBEFEB]/15 bg-[#173247]/70 text-[#CBEFEB]/80",
  };
  return (
    <span
      className={`inline-flex items-center rounded-full border px-2.5 py-0.5 text-[11px] font-medium ${styles[label]}`}
    >
      {label}
    </span>
  );
}

export function Keycap({ children }: { children: ReactNode }) {
  return <kbd className="kbd-key">{children}</kbd>;
}

function highlightLine(line: string, language?: string): ReactNode {
  const trimmed = line.trimStart();
  if (
    trimmed.startsWith("#") ||
    trimmed.startsWith("//") ||
    (language === "sql" && trimmed.startsWith("--"))
  ) {
    return <span className="tok-com">{line}</span>;
  }
  if (language === "powershell") {
    const parts = line.split(/(\s+)/);
    return parts.map((part, idx) => {
      if (idx === 0 || (parts[idx - 2] === "" && idx === 1)) {
        return (
          <span key={idx} className="tok-cmd">
            {part}
          </span>
        );
      }
      if (part.startsWith("--") || part.startsWith("-")) {
        return (
          <span key={idx} className="tok-flag">
            {part}
          </span>
        );
      }
      if (part.startsWith('"') || part.endsWith('"')) {
        return (
          <span key={idx} className="tok-str">
            {part}
          </span>
        );
      }
      return <span key={idx}>{part}</span>;
    });
  }
  if (language === "json") {
    return line.replace(/^(\s*)"([^"]+)"(\s*:)/, "$1\u0000$2\u0001$3").split(/(\u0000[^\u0001]+\u0001)/).map((seg, i) => {
      if (seg.startsWith("\u0000") && seg.endsWith("\u0001")) {
        return (
          <span key={i} className="tok-key">
            &quot;{seg.slice(1, -1)}&quot;
          </span>
        );
      }
      return <span key={i}>{seg}</span>;
    });
  }
  if (language === "sql" || language === "toml") {
    const eqIdx = line.indexOf("=");
    if (eqIdx > 0) {
      return (
        <>
          <span className="tok-key">{line.slice(0, eqIdx)}</span>
          <span>=</span>
          <span className="tok-str">{line.slice(eqIdx + 1)}</span>
        </>
      );
    }
    if (trimmed.startsWith("[") && trimmed.endsWith("]")) {
      return <span className="tok-cmd">{line}</span>;
    }
  }
  return line;
}

export function CodeBlock({
  title,
  language,
  code,
}: {
  title?: string;
  language?: string;
  code: string;
}) {
  const { showToast } = useToast();
  const [copied, setCopied] = useState(false);

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(code);
    } catch {
      const ta = document.createElement("textarea");
      ta.value = code;
      document.body.appendChild(ta);
      ta.select();
      document.execCommand("copy");
      document.body.removeChild(ta);
    }
    setCopied(true);
    showToast("Copied to clipboard");
    setTimeout(() => setCopied(false), 1600);
  };

  const lines = code.split("\n");

  return (
    <div className="overflow-hidden rounded-2xl border border-white/[0.08] bg-[#040e17]/90">
      <div className="flex items-center justify-between border-b border-white/[0.06] bg-white/[0.02] px-4 py-2">
        <span className="font-mono-code text-[11.5px] text-[#8EA3B0]">
          {title || language || "snippet"}
        </span>
        <button
          type="button"
          onClick={handleCopy}
          className="flex cursor-pointer items-center gap-1.5 rounded-full border border-white/10 bg-white/[0.05] px-2.5 py-1 text-[11px] font-medium text-[#CBEFEB] transition hover:bg-white/[0.12]"
        >
          {copied ? (
            <>
              <Check className="h-3 w-3 text-[#2AEAB9]" />
              Copied
            </>
          ) : (
            <>
              <Copy className="h-3 w-3" />
              Copy
            </>
          )}
        </button>
      </div>
      <pre className="font-mono-code m-0 overflow-x-auto p-4 text-[12.5px] leading-[1.65] text-[#CBEFEB]">
        {lines.map((line, i) => (
          <div key={i}>{highlightLine(line, language) || " "}</div>
        ))}
      </pre>
    </div>
  );
}

export function Callout({
  tone,
  title,
  text,
}: {
  tone: "info" | "tip" | "warn";
  title: string;
  text: string;
}) {
  const meta = {
    info: {
      border: "border-[#CBEFEB]/15 bg-[#173247]/30",
      iconColor: "text-[#CBEFEB]",
      Icon: Info,
    },
    tip: {
      border: "border-[#2AEAB9]/25 bg-[#2AEAB9]/[0.06]",
      iconColor: "text-[#2AEAB9]",
      Icon: Lightbulb,
    },
    warn: {
      border: "border-amber-300/25 bg-amber-300/[0.05]",
      iconColor: "text-amber-200",
      Icon: AlertTriangle,
    },
  }[tone];
  const Icon = meta.Icon;

  return (
    <div className={`flex gap-3 rounded-2xl border p-4 ${meta.border}`}>
      <Icon className={`mt-0.5 h-4 w-4 shrink-0 ${meta.iconColor}`} />
      <div className="space-y-1 text-[13.5px] leading-relaxed">
        <div className="font-semibold text-[#E9F5F2]">{title}</div>
        <p className="text-[#9DB2BE]">{text}</p>
      </div>
    </div>
  );
}

export function DataTable({ headers, rows }: { headers: string[]; rows: string[][] }) {
  return (
    <div className="overflow-x-auto rounded-2xl border border-white/[0.08] bg-[#040e17]/55">
      <table className="w-full min-w-[480px] border-collapse text-left text-[13px]">
        <thead>
          <tr className="border-b border-white/[0.08] bg-white/[0.03] text-[11.5px] uppercase tracking-wider text-[#8EA3B0]">
            {headers.map((h) => (
              <th key={h} className="px-4 py-3 font-medium">
                {h}
              </th>
            ))}
          </tr>
        </thead>
        <tbody className="divide-y divide-white/[0.06]">
          {rows.map((row, idx) => (
            <tr key={idx} className="align-top">
              {row.map((cell, cIdx) => (
                <td
                  key={cIdx}
                  className={`px-4 py-3 leading-relaxed ${
                    cIdx === 0 ? "font-mono-code font-medium text-[#2AEAB9]" : "text-[#A7BAC6]"
                  }`}
                >
                  {cell}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export function renderDocBlock(block: DocBlock, idx: number): ReactNode {
  switch (block.kind) {
    case "paragraph":
      return (
        <p key={idx} className="text-[14.5px] leading-[1.72] text-[#A8BCC8]">
          {block.text}
        </p>
      );
    case "list": {
      const Tag = block.ordered ? "ol" : "ul";
      return (
        <Tag
          key={idx}
          className={`space-y-2 pl-5 text-[14.5px] leading-[1.68] text-[#A8BCC8] ${
            block.ordered ? "list-decimal" : "list-disc marker:text-[#2AEAB9]/70"
          }`}
        >
          {block.items.map((item, i) => (
            <li key={i}>{item}</li>
          ))}
        </Tag>
      );
    }
    case "callout":
      return <Callout key={idx} tone={block.tone} title={block.title} text={block.text} />;
    case "code":
      return (
        <CodeBlock
          key={idx}
          title={block.title}
          language={block.language}
          code={block.code}
        />
      );
    case "table":
      return <DataTable key={idx} headers={block.headers} rows={block.rows} />;
    case "keys":
      return (
        <div
          key={idx}
          className="divide-y divide-white/[0.06] overflow-hidden rounded-2xl border border-white/[0.08] bg-[#040e17]/55"
        >
          {block.items.map((item, i) => (
            <div
              key={i}
              className="flex flex-col gap-2 px-4 py-3 sm:flex-row sm:items-center sm:justify-between"
            >
              <div className="flex flex-wrap items-center gap-1.5">
                {item.keys.map((k, ki) => (
                  <span key={k} className="flex items-center gap-1">
                    <Keycap>{k}</Keycap>
                    {ki < item.keys.length - 1 && (
                      <span className="text-[11px] text-[#8EA3B0]">+</span>
                    )}
                  </span>
                ))}
              </div>
              <span className="text-[13px] text-[#A7BAC6] sm:text-right">{item.description}</span>
            </div>
          ))}
        </div>
      );
    case "cards":
      return (
        <div key={idx} className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
          {block.items.map((card) => {
            const inner = (
              <>
                <div className="space-y-2">
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-[14.5px] font-semibold text-[#E9F5F2]">
                      {card.title}
                    </span>
                    {card.badge && <Badge label={card.badge} />}
                  </div>
                  <p className="text-[12.5px] leading-relaxed text-[#8EA3B0]">
                    {card.description}
                  </p>
                </div>
                {card.href && (
                  <span className="mt-4 inline-flex items-center gap-1 text-[12px] font-medium text-[#2AEAB9]">
                    Open <ArrowRight className="h-3 w-3" />
                  </span>
                )}
              </>
            );
            return card.href ? (
              <Link
                key={card.title}
                href={`${card.href}/`}
                className="flex flex-col justify-between rounded-2xl border border-white/[0.08] bg-white/[0.03] p-4 transition hover:border-[#2AEAB9]/35 hover:bg-white/[0.055]"
              >
                {inner}
              </Link>
            ) : (
              <div
                key={card.title}
                className="flex flex-col justify-between rounded-2xl border border-white/[0.08] bg-white/[0.03] p-4"
              >
                {inner}
              </div>
            );
          })}
        </div>
      );
  }
}
