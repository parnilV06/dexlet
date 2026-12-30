"use client";

import { Check } from "lucide-react";
import { useRef, useState } from "react";
import { RevealOnView } from "./RevealOnView";

interface TaskItem {
  id: number;
  title: string;
  done: boolean;
}

interface NoteItem {
  id: number;
  title: string;
  updated: string;
  body: string;
}

const INITIAL_TASKS: TaskItem[] = [
  { id: 1, title: "Ship v1.0 installer", done: true },
  { id: 2, title: "Review PR comments", done: false },
  { id: 3, title: "Drink water", done: false },
];

const INITIAL_NOTES: NoteItem[] = [
  {
    id: 1,
    title: "Release Notes",
    updated: "Just now",
    body: "Verified 2.29 MiB overlay binary and 0% GPU utilization on Windows 11.",
  },
  {
    id: 2,
    title: "Daily Standup",
    updated: "Today",
    body: "Polished the pet-attached popover, live mini-pill, and Ctrl+Alt+D hotkey.",
  },
  {
    id: 3,
    title: "Design Ideas",
    updated: "2d ago",
    body: "Keep Aurora Mint reserved for moments that matter: progress rings, checks, and Dexlet.",
  },
];

export function TasksNotesSection({ onTaskCompleted }: { onTaskCompleted: () => void }) {
  const [tab, setTab] = useState<"tasks" | "notes">("tasks");
  const [tasks, setTasks] = useState<TaskItem[]>(INITIAL_TASKS);
  const [notes, setNotes] = useState<NoteItem[]>(INITIAL_NOTES);
  const [noteView, setNoteView] = useState<"list" | "editor">("list");
  const [activeNoteId, setActiveNoteId] = useState<number>(1);
  const [saveStatus, setSaveStatus] = useState<"Saved" | "Saving...">("Saved");
  const saveTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  const activeNote = notes.find((n) => n.id === activeNoteId) ?? notes[0];
  const doneCount = tasks.filter((t) => t.done).length;
  const wordCount = activeNote.body.trim()
    ? activeNote.body.trim().split(/\s+/).length
    : 0;

  const toggleTask = (id: number) => {
    setTasks((prev) =>
      prev.map((t) => {
        if (t.id !== id) return t;
        if (!t.done) onTaskCompleted();
        return { ...t, done: !t.done };
      }),
    );
  };

  const updateActiveNote = (patch: Partial<Pick<NoteItem, "title" | "body">>) => {
    setNotes((prev) =>
      prev.map((n) => (n.id === activeNoteId ? { ...n, ...patch, updated: "Just now" } : n)),
    );
    setSaveStatus("Saving...");
    if (saveTimerRef.current) clearTimeout(saveTimerRef.current);
    saveTimerRef.current = setTimeout(() => setSaveStatus("Saved"), 420);
  };

  return (
    <section
      id="tasks"
      data-section="tasks"
      className="snap-section flex min-h-[100dvh] items-center px-6 pb-8 pt-20 lg:h-[100dvh]"
    >
      <RevealOnView className="mx-auto grid w-full max-w-[1100px] items-center gap-8 lg:grid-cols-12 lg:gap-10">
        <div className="order-1 flex flex-col items-center justify-center lg:col-span-5">
          <div id="anchor-tasks" className="mascot-slot flex w-full max-w-[260px] items-center justify-center" />
          <p className="mt-2 text-[12px] text-[#8AA0AE]/75">Check a task to make Dexlet celebrate</p>
        </div>

        <div className="order-2 space-y-5 lg:col-span-7">
          <div className="max-w-[520px] space-y-2">
            <p className="text-[11.5px] font-medium uppercase tracking-[0.14em] text-[#2AEAB9]/85">
              Tasks &amp; Notes
            </p>
            <h2 className="text-[28px] font-semibold leading-[1.1] tracking-[-0.03em] text-[#E9F5F2] sm:text-[36px]">
              Quick capture with instant delight.
            </h2>
            <p className="text-[14.5px] leading-[1.55] text-[#8AA0AE]">
              Check off a priority and Dexlet immediately celebrates with a happy hop and mint
              sparkles. Flip to Notes to browse your saved list or edit in place with automatic
              saving.
            </p>
          </div>

          <div className="glass-card w-full max-w-[420px] space-y-3.5 p-5">
            <div className="flex items-center justify-between">
              <div className="seg-track">
                <button
                  type="button"
                  onClick={() => setTab("tasks")}
                  className={`seg-btn ${tab === "tasks" ? "active" : ""}`}
                >
                  Tasks
                </button>
                <button
                  type="button"
                  onClick={() => {
                    setTab("notes");
                    setNoteView("list");
                  }}
                  className={`seg-btn ${tab === "notes" ? "active" : ""}`}
                >
                  Notes
                </button>
              </div>
              <span className="tabular text-[11px] text-[#8AA0AE]">
                {tab === "tasks" ? `${doneCount} of ${tasks.length} done` : `${notes.length} saved`}
              </span>
            </div>

            {tab === "tasks" ? (
              <div className="space-y-2">
                {tasks.map((task) => (
                  <button
                    key={task.id}
                    type="button"
                    onClick={() => toggleTask(task.id)}
                    className="flex w-full cursor-pointer items-center gap-3 rounded-xl border border-white/[0.05] bg-white/[0.03] p-2.5 text-left transition hover:bg-white/[0.06]"
                  >
                    <span
                      className={`flex h-5 w-5 shrink-0 items-center justify-center rounded-full border transition ${
                        task.done
                          ? "border-[#2AEAB9] bg-[#2AEAB9] text-[#04111B]"
                          : "border-[#CBEFEB]/30 bg-transparent text-transparent"
                      }`}
                    >
                      <Check className="h-3 w-3" strokeWidth={3.2} />
                    </span>
                    <span
                      className={`flex-1 text-[13.5px] ${
                        task.done ? "text-[#8AA0AE] line-through" : "text-[#E9F5F2]"
                      }`}
                    >
                      {task.title}
                    </span>
                  </button>
                ))}
              </div>
            ) : noteView === "list" ? (
              <div className="space-y-2">
                {notes.map((n) => (
                  <button
                    key={n.id}
                    type="button"
                    onClick={() => {
                      setActiveNoteId(n.id);
                      setNoteView("editor");
                    }}
                    className="w-full cursor-pointer rounded-xl border border-white/[0.05] bg-white/[0.03] p-2.5 text-left transition hover:bg-white/[0.06]"
                  >
                    <div className="flex items-center justify-between gap-2">
                      <span className="truncate text-[13px] font-semibold text-[#E9F5F2]">
                        {n.title || "Untitled"}
                      </span>
                      <span className="shrink-0 text-[10.5px] text-[#8AA0AE]">{n.updated}</span>
                    </div>
                    <p className="mt-0.5 truncate text-[12px] text-[#8AA0AE]">{n.body}</p>
                  </button>
                ))}
              </div>
            ) : (
              <div className="space-y-2">
                <div className="flex items-center justify-between">
                  <button
                    type="button"
                    onClick={() => setNoteView("list")}
                    className="flex cursor-pointer items-center gap-1 text-[12px] font-medium text-[#CBEFEB] transition hover:text-[#2AEAB9]"
                  >
                    &#8249; Notes ({notes.length})
                  </button>
                  <span
                    className={`text-[11px] ${
                      saveStatus === "Saved" ? "text-[#2AEAB9]" : "text-[#8AA0AE]"
                    }`}
                  >
                    {saveStatus}
                  </span>
                </div>
                <input
                  type="text"
                  aria-label="Note title"
                  value={activeNote.title}
                  onChange={(e) => updateActiveNote({ title: e.target.value })}
                  className="w-full rounded-xl border border-white/10 bg-[#040e17]/75 px-3 py-1.5 text-[13px] font-semibold text-[#E9F5F2] focus:border-[#2AEAB9]/50 focus:outline-none"
                />
                <textarea
                  rows={3}
                  aria-label="Note body"
                  value={activeNote.body}
                  onChange={(e) => updateActiveNote({ body: e.target.value })}
                  className="w-full resize-none rounded-xl border border-white/10 bg-[#040e17]/75 px-3 py-2 text-[12.5px] leading-relaxed text-[#CBEFEB]/90 focus:border-[#2AEAB9]/50 focus:outline-none"
                />
                <div className="tabular flex items-center justify-between text-[11px] text-[#8AA0AE]">
                  <span>
                    {wordCount} {wordCount === 1 ? "word" : "words"}
                  </span>
                  <span>Auto-saves as you type</span>
                </div>
              </div>
            )}
          </div>
        </div>
      </RevealOnView>
    </section>
  );
}
