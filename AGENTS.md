# AGENTS.md

Operational guide for AI coding agents working on Glyph. Read this before
changing anything. Deep reference: [`docs/architecture.md`](docs/architecture.md).

Glyph is a cross-platform terminal emulator in Rust: egui/eframe for the UI,
portable-pty + vte for terminal emulation. One small binary crate
(`glyph-terminal`), ~32 focused modules, 79 tests, zero-clippy-warning policy.

## Commands

```bash
cargo check              # fast compile gate
cargo test               # all tests must pass (79+)
cargo clippy             # must report 0 warnings (project policy, not CI-enforced)
cargo build --release    # what CI builds per platform
cargo run --release      # launch the GUI
```

Cross-compile check (Linux target pre-installed):
`cargo check --target x86_64-unknown-linux-gnu` — **required whenever you
touch `#[cfg(target_os = …)]` code** (platform-only paths do not compile on
macOS builds and macOS `cargo check` will not catch it).
The Windows target fails locally in `build.rs` (needs `llvm-rc` for the icon
embed) — pre-existing, CI covers Windows natively. Ignore it.

## Verification protocol — run before every commit

1. `cargo test` — all green.
2. `cargo clippy` — **0 warnings** (fix or justify with an `#[allow]` + comment).
3. `cargo build --release`, launch the binary, wait ~3 s, confirm the process
   is alive, kill it (GUI smoke test). If it dies, you broke startup.
   ```bash
   cargo build --release && (./target/release/glyph-terminal &>/dev/null &) \
     && sleep 3 && pgrep -x glyph-terminal && pkill -x glyph-terminal
   ```
4. One commit per logical change. Conventional Commits
   (`feat:` / `fix:` / `refactor:` / `docs:` / `chore:`), English, body explains
   *why* and lists behavior guarantees verified.

## Invariants — never break these

- **Event-driven rendering**: idle means zero frames. Never add periodic
  repaint loops; animations and toasts schedule their own
  `request_repaint_after` wake-ups and settle with snap.
- **Cursor painting** must use `Terminal::display_cursor()` (the `?2026`
  snapshot's cursor), never `term.cursor` — the live parser cursor is
  mid-redraw while TUIs repaint.
- **All PTY writes go through `Pane::write_input`** (scroll-to-live +
  bracketed-paste semantics live there, nowhere else).
- **App shortcuts never reach the PTY** (`is_app_shortcut` gate in
  `app/input.rs`); plain typing must keep flowing byte-for-byte.
- **Sensitive input stays out of history** (`is_sensitive_command`,
  `looks_like_password_prompt` in `app/history.rs`).
- **URLs**: only http(s) opened externally, via absolute system paths
  (`app/urls.rs`); OSC 52 clipboard is write-only.
- **Parser never writes the PTY**: replies accumulate in
  `Terminal::responses`; `drain_ptys` flushes them.
- **`config.conf` is user data**: keep the `*_version` migration pattern,
  never rename or drop keys silently.
- **No per-frame allocations in the hot path**: use `visible_lines_ref()`
  (zero-clone), avoid cloning themes/strings per pane per frame.

## Conventions

- **Modularity**: one module = one responsibility, aim < ~800 lines. When a
  file grows, extract verbatim (no behavior edits in the same commit), fix
  visibility, `cargo check` + `cargo test` after each extraction, commit per
  phase. Existing patterns to imitate: `git log --oneline` refactors.
- **Visibility**: `pub(super)` inside `app/`; `pub(in crate::app)` for methods
  in nested `app/ui/*` modules; `crate::terminal::*` public API only through
  re-exports in `terminal/mod.rs`.
- **Tests** live next to the code (`#[cfg(test)] mod tests`). Terminal
  behavior tests feed raw bytes with `advance_bytes` and assert the grid or
  `responses` — write tests like that, not against internals.
- **Languages**: UI strings Spanish, code comments English (explain *why*),
  docs for humans Spanish, this file and commit messages English.
- **Formatting**: no rustfmt config; match the surrounding style manually.
- **Dependencies — avoid third-party crates whenever feasible**: prefer
  hand-rolling small, focused code over pulling a crate. Litmus test: *"can
  this be done in under ~300 lines with zero supply-chain and compile-time
  cost?"* If yes, write it ourselves (canonical example: `src/i18n.rs`, a
  self-made translation table that replaces an i18n framework). The existing
  dependencies are justified because they would be unreasonable to
  reimplement: egui/eframe (UI), portable-pty (PTY), vte (VT parser),
  image/png (icon), flate2 (bundled fonts), unicode-width (grid math),
  anyhow/log (ergonomics). New dependencies need justification in the commit
  message.
- When moving code by line ranges, attributes (`#[test]`, `#[derive]`,
  `#[allow]`) and doc comments sit *above* the item — include them, and
  verify boundaries with `cargo check` after every extraction (an off-by-one
  slices tests in half silently).

## Where to add things

`docs/architecture.md` → section **Recetas**: new setting, new shortcut, new
theme, new VT sequence (CSI/OSC/DEC mode), new macOS menu command. It also has
the module tree and the PTY → parser → render data-flow diagram.

## Gotchas

- The app spawns a real PTY + shell on launch: don't run multiple instances in
  tests/scripts without killing them (`pkill -x glyph-terminal`).
- `pkill` after smoke tests can leave the child shell exiting asynchronously —
  that's normal.
- Config and generated shell integration live under
  `~/Library/Application Support/GlyphTerminal/` (macOS); deleting them resets
  user settings — never do it outside an explicit test with its own temp dir.
- egui is immediate-mode: state you don't re-set every frame persists in
  `GlyphApp`; state you set every frame must not fight widgets (see the
  rename-modal select-all handling for the pattern).
