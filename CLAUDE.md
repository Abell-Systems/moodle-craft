# moodle-craft: context for whoever continues

Tool for **teachers**; the first person to pilot it is Ana (Valentín decides, Ana validates). Write everything in English (code, comments, docs, READMEs, commit messages). Only text a teacher reads at run time is Spanish: error/warning messages, the audit report, and course content. Chat with Valentín in Spanish.

## Where things are
- Implementation plan: `docs/PLAN.md` (English). Design: `docs/DESIGN.md`.
- Use `superpowers:subagent-driven-development` or `superpowers:executing-plans`.

## Status
- **Direction (2026-12-22): the product becomes a Rust desktop app that writes a Moodle 5.1 `.mbz`.** Design: `docs/superpowers/specs/2026-12-22-rust-desktop-design.md` (approved). Plan 1: `docs/superpowers/plans/2026-12-22-rust-foundation-and-mbz.md`. The Python tool below stays as the reference until plan 2 reaches parity; its "Python only" rule applies to that code. **Plan 1 done (2026-12-22, branch `rust-foundation`):** `course.toml` loader, course plan and a `.mbz` writer whose Atlantica course restores in Moodle 5.1 with the same rows as the Python build; see `docs/RUST-STATUS.md`. **Plan 2 done (2026-12-22, branch `rust-audit`):** validate, report, bank, approve, new-question and a `craft` command line in Rust with parity against Python (plain-text sources only). **Plan 3 done (2026-12-22, branch `rust-sources`):** PPTX, DOCX and PDF readers (`s5`, `h3`, `p3`) with a report note for extracted PDF text. **Plan 4 tasks 1-6 done (branch `rust-desktop`):** egui window `crates/desktop` (binary `moodle-craft`: Curso, Fuentes, Preguntas with the highlighted passage, Revisión, Construir), release workflow, `docs/INSTALL.md`. Task 7 (retire the Python tool and the PHP builder) waits for Valentín's go-ahead. Next after that: plan 5 (forms to edit the course and questions).
- Tasks 0 to 4 done (task 4 manual import into Moodle pending, Valentín). Task 9 Python side done (manual check with Docker pending, Valentín; needs a complete 100-point TOML, the example has total 15; PHP untested here, no php installed). All tasks done. **Next: pilot per `docs/PILOT.md`** (Valentín runs the tool, Ana corrects the drafts; needs local Moodle import and a real 100-point course; university IT service only for production).
- GitHub repository exists (private, Abell-Systems/moodle-craft). Pending for Valentín: manual checks in local Moodle (tasks 4 and 9), confirm with the university IT service whether the university role can import questions, reconcile `horas.toml` (M3 = 15 only in the `diseno-compilador` branch of course-repo).

## Rules
- Rust workspace (`crates/domain`, `application`, `infrastructure`, `desktop`). Dependencies point inward: domain <- application <- infrastructure <- desktop. `domain` has no I/O.
- All names in English (folders, files, TOML keys, enum values, commands, tests).
- Run `cargo test --workspace` and `cargo clippy --workspace -- -D warnings`.
- Tests named `should_x_when_y`; mock only at ports (filesystem, network), never between layers.
- No network or AI calls. No personal data, passwords or keys.
- Points: single source is `curso/horas.toml` in `course-repo` (M1–M5 in `[puntos]`, 65; M6, 35, in `[m6.rubrica.*]`).
- Reference implementation (until plan 2 reaches parity): Python 3.12 standard library only, no pytest: `python3 -m unittest discover -s tests -v`; tests named `shouldXWhenY`.
