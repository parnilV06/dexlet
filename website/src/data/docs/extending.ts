import type { DocPage } from "./types";

export const EXTENDING_PAGES: DocPage[] = [
  {
    slug: "extending-overview",
    title: "Extending Dexlet",
    shortTitle: "Overview",
    description:
      "Roadmap and planned extension points for custom skins, color themes, accessories, contextual expressions, and community feature modules.",
    category: "Extending Dexlet",
    keywords: ["extending", "plugins", "skins", "themes", "roadmap", "planned", "contribute"],
    badges: ["Planned", "Roadmap"],
    sections: [
      {
        id: "roadmap-status",
        heading: "Roadmap Status",
        blocks: [
          {
            kind: "callout",
            tone: "warn",
            title: "Planned — Not yet shipped as a runtime plugin API",
            text: "Dexlet V1 intentionally locks out dynamic plugin loaders and third-party skin marketplaces to keep binaries featherlight and local-first. The guides in this section document the planned contributor blueprint and point to the exact Rust source files where you can prototype right now.",
          },
          {
            kind: "cards",
            items: [
              {
                title: "Skins & Themes",
                description:
                  "Aurora palette tokens, flat 2D vector geometry constraints, and the planned theme manifest format.",
                href: "/docs/skins-and-themes",
                badge: "Planned",
              },
              {
                title: "Custom Features",
                description:
                  "How a new contextual mood, reminder kind, or popover panel flows across dexlet-core, dexlet-overlay, and dexlet-ui.",
                href: "/docs/custom-features",
                badge: "Planned",
              },
            ],
          },
        ],
      },
      {
        id: "prototype-today",
        heading: "Where to Prototype in Rust Today",
        blocks: [
          {
            kind: "table",
            headers: ["Area", "Source File(s)", "What lives there"],
            rows: [
              ["Brand color tokens", "src/crates/dexlet-core/src/palette.rs", "MIDNIGHT_ABYSS, OCEANIC_SLATE, AURORA_MINT, ICE_MINT_MIST."],
              ["Popover glass tokens", "src/crates/dexlet-ui/src/theme.rs", "Quiet Dark Glass surfaces, rim, text hierarchy, and cpui Theme mapping."],
              ["Mascot geometry", "src/crates/dexlet-overlay/src/render/mascot.rs", "Rounded hexagon body, visor, spark antennae, and MascotPose."],
              ["Expressions & props", "src/crates/dexlet-overlay/src/render/expressions.rs", "Eye/mouth morphs, brows, headphones, water droplet, mug, moon, sparkles."],
              ["Mood state machine", "src/crates/dexlet-overlay/src/pet.rs", "Mood priority, blink cadence, 8 idle micro-actions, and reaction timers."],
              ["Popover views", "src/crates/dexlet-ui/src/views/", "stats.rs, focus.rs, tasks.rs, notes.rs, reminders.rs, settings.rs."],
            ],
          },
        ],
      },
    ],
  },
  {
    slug: "skins-and-themes",
    title: "Skins & Themes",
    shortTitle: "Skins & Themes",
    description:
      "Planned specification outline for Aurora palette tokens, flat 2D mascot geometry constraints, and community skin/theme contributions.",
    category: "Extending Dexlet",
    keywords: ["skins", "themes", "palette", "aurora", "mascot", "vector", "planned"],
    badges: ["Planned", "Roadmap"],
    sections: [
      {
        id: "locked-tokens",
        heading: "Current Locked Aurora Palette",
        blocks: [
          {
            kind: "paragraph",
            text: "Every V1 surface derives from four constants defined in src/crates/dexlet-core/src/palette.rs:",
          },
          {
            kind: "table",
            headers: ["Token", "Hex", "Usage"],
            rows: [
              ["MIDNIGHT_ABYSS", "#061826", "Inner chamfered visor, antennae diamond centers, glass base, dark text on Mint CTAs."],
              ["OCEANIC_SLATE", "#173247", "Elevated surfaces, secondary vector props (headphones), soft glass layers."],
              ["AURORA_MINT", "#2AEAB9", "Outer hexagon body, visor eyes, smile, progress arcs/rings, single primary CTA, active checks."],
              ["ICE_MINT_MIST", "#CBEFEB", "Eye square highlights, primary typography, hairline rim tint, sparkles."],
            ],
          },
        ],
      },
      {
        id: "design-constraints",
        heading: "Mascot Geometry & Flat-2D Rules",
        blocks: [
          {
            kind: "list",
            items: [
              "Keep mascot silhouettes flat 2D vector geometry drawn procedurally with tiny-skia::PathBuilder inside the 56 × 52 logical px footprint centered at (120.0, 188.0).",
              "Zero 3D plastic bevels, bitmap sprite sheets, or limbs (no arms or legs).",
              "Preserve strong figure-ground contrast between the body outline, recessed visor, and eyes so alpha hit-testing and glance readability stay crisp at 100%, 125%, and 150% DPI.",
              "Keep accent color restrained — reserve the primary accent for progress indicators, the single CTA, checks, and the mascot.",
            ],
          },
        ],
      },
      {
        id: "planned-skin-manifest",
        heading: "Planned Community Theme Format (Outline)",
        blocks: [
          {
            kind: "callout",
            tone: "info",
            title: "Future design draft",
            text: "A future minor release may introduce a zero-code JSON theme manifest validated against contrast ratios and loaded locally from %LOCALAPPDATA%\\Dexlet\\themes\\ without adding network access.",
          },
          {
            kind: "code",
            title: "Illustrative future theme manifest (Planned)",
            language: "json",
            code: `{\n  "id": "aurora-default",\n  "name": "Aurora",\n  "tokens": {\n    "abyss": "#061826",\n    "slate": "#173247",\n    "accent": "#2AEAB9",\n    "mist": "#CBEFEB"\n  }\n}`,
          },
        ],
      },
    ],
  },
  {
    slug: "custom-features",
    title: "Custom Features",
    shortTitle: "Custom Features",
    description:
      "Planned contribution blueprint for adding a new contextual mood, reminder style, or popover panel across Dexlet's three Rust crates.",
    category: "Extending Dexlet",
    keywords: ["custom features", "contribute", "mood", "reminder kind", "popover panel", "planned"],
    badges: ["Planned", "Roadmap"],
    sections: [
      {
        id: "adding-a-mood",
        heading: "Pattern: Adding a Contextual Mood or Reaction",
        blocks: [
          {
            kind: "list",
            ordered: true,
            items: [
              "If triggered across processes, add a variant to PetReaction (or PreviewKind) in src/crates/dexlet-core/src/models.rs — serde serializes it over NDJSON automatically.",
              "Define the mood's priority and bounded duration in src/crates/dexlet-overlay/src/pet.rs so transient reactions revert cleanly and idle states return to 0% CPU.",
              "Add flat 2D eye/mouth/prop geometry in src/crates/dexlet-overlay/src/render/expressions.rs using only tiny-skia paths and palette tokens.",
              "Add unit tests in pet.rs verifying priority order, auto-revert timing, and non-empty rendering inside mascot bounds.",
            ],
          },
        ],
      },
      {
        id: "adding-a-reminder-kind",
        heading: "Pattern: Adding a Reminder Style",
        blocks: [
          {
            kind: "list",
            ordered: true,
            items: [
              "Extend ReminderKind in src/crates/dexlet-core/src/models.rs (General, Water, Break today) and ensure from_setting keeps unknown values safely defaulting to General.",
              "Map the new kind to a toast icon/accent in src/crates/dexlet-overlay/src/render/toast.rs and reaction in main.rs.",
              "Expose the selector option in src/crates/dexlet-ui/src/views/reminders.rs and confirm offscreen rendering stays unclipped.",
            ],
          },
        ],
      },
      {
        id: "adding-a-popover-panel",
        heading: "Pattern: Adding a Popover View",
        blocks: [
          {
            kind: "paragraph",
            text: "Before adding any new tab or view, check that it respects the zero-GPU, zero-network guardrails and fits cleanly inside the fixed 368 × 528 glass panel (398 px content height).",
          },
          {
            kind: "list",
            items: [
              "Add a variant and CLI slug to DashboardTab in dexlet-core/src/models.rs.",
              "Build the view module in dexlet-ui/src/views/ using native cpui widgets and the flat tonal helpers in views/mod.rs.",
              "Add an offscreen render test in dexlet-ui verifying layout integrity and run the full verification gate (fmt, clippy -D warnings, test, cargo tree -p dexlet-ui, release build).",
            ],
          },
        ],
      },
    ],
  },
];
