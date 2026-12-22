# moodle-craft: context for whoever continues

Tool for **teachers**; the first person to pilot it is the teacher (Valentín decides, the teacher validates). Write everything in English (code, comments, docs, READMEs, commit messages). Only text a teacher reads at run time is Spanish: error/warning messages, the audit report, and course content. Chat with Valentín in Spanish.

## Where things are
- Implementation plan: `docs/PLAN.md` (English). Design: `docs/DESIGN.md`.
- Use `superpowers:subagent-driven-development` or `superpowers:executing-plans`.

## Status
- **Direction (2026-12-22): the product becomes a Rust desktop app that writes a Moodle 5.1 `.mbz`.** Design: `docs/superpowers/specs/2026-12-22-rust-desktop-design.md` (approved). Plan 1: `docs/superpowers/plans/2026-12-22-rust-foundation-and-mbz.md`. **Plan 1 done (2026-12-22, branch `rust-foundation`):** `course.toml` loader, course plan and a `.mbz` writer whose Atlantica course restores in Moodle 5.1 with the same rows as the Python build; see `docs/RUST-STATUS.md`. **Plan 2 done (2026-12-22, branch `rust-audit`):** validate, report, bank, approve, new-question and a `craft` command line in Rust with parity against Python (plain-text sources only). **Plan 3 done (2026-12-22, branch `rust-sources`):** PPTX, DOCX and PDF readers (`s5`, `h3`, `p3`) with a report note for extracted PDF text. **Plan 4 tasks 1-6 done (branch `rust-desktop`):** egui window `crates/desktop` (binary `moodle-craft`: Curso, Fuentes, Preguntas with the highlighted passage, Revisión, Construir), release workflow, `docs/INSTALL.md`. **Polish and Windows/Linux integration done (PR #5).** **Plan 4 task 7 done (branch `retire-python`):** the Python tool, the PHP builder and `tools/` are gone (in git history); `crates/infrastructure/tests/reference/python-*` are golden files. **Plan 5 (branch `ai-mcp`): an AI drafts the whole course through `moodle-craft-mcp`** (`docs/AI.md`, plan `docs/superpowers/plans/2026-12-22-ai-connection.md`); Valentín's final validation on Windows is still pending. **Plan 6 (branch `updater`): in-app updater** (banner, SHA-256 check, MSI upgrade in place; `docs/superpowers/plans/2026-12-22-updater.md`). Forms to edit by hand are not planned.
- **Next: pilot per `docs/PILOT.md`** (Valentín runs the tool, the teacher corrects the drafts; needs a real 100-point course; university IT service only for production).
- GitHub repository exists (public, Abell-Systems/moodle-craft; the old private history is in moodle-craft-private-archive). Pending for Valentín: manual checks in local Moodle (tasks 4 and 9), confirm with the university IT service whether the university role can import questions, reconcile `horas.toml` (M3 = 15 only in the `diseno-compilador` branch of the course repository).

## Rules
- Rust workspace (`crates/domain`, `application`, `infrastructure`, `desktop`). Dependencies point inward: domain <- application <- infrastructure <- desktop. `domain` has no I/O.
- All names in English (folders, files, TOML keys, enum values, commands, tests).
- Run `cargo test --workspace` and `cargo clippy --workspace -- -D warnings`.
- Tests named `should_x_when_y`; mock only at ports (filesystem, network), never between layers.
- No network or AI calls. No personal data, passwords or keys.
- Points: single source is `curso/horas.toml` in the course repository (M1–M5 in `[puntos]`, 65; M6, 35, in `[m6.rubrica.*]`).
