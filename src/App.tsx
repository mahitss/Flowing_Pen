export default function App() {
  return (
    <main className="flex min-h-screen items-center justify-center bg-slate-950 p-6 text-slate-100">
      <section className="w-full max-w-xl rounded-xl border border-slate-800 bg-slate-900/70 p-8 shadow-sm">
        <p className="text-xs font-medium tracking-wider text-slate-400 uppercase">
          Milestone M001.2 &middot; Foundation Baseline
        </p>
        <h1 className="mt-2 text-2xl font-semibold tracking-tight text-slate-50">
          Flowing Pen &mdash; v0.1.0 Foundation Shell
        </h1>
        <p className="mt-3 text-sm leading-6 text-slate-300">
          Minimal Tauri v2 desktop shell (Rust + React + TypeScript + Vite +
          Tailwind CSS). Voice capture, transcription, global hotkeys, and
          clipboard integration are not yet implemented.
        </p>
      </section>
    </main>
  );
}
