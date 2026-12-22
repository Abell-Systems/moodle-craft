# Reference backup

`atlantica/` is the extracted content of a `.mbz` that Moodle 5.1.10 itself produced for `examples/atlantica-studio/course.toml`,
built with `moodle/build.sh` (Python + PHP path) on 2026-12-22. The Rust writer must give a package that restores to the same
rows (see `scripts/moodle_oracle.sh compare`).

- A Moodle 5.1 `.mbz` is a **gzip-compressed tar archive** (`tar tzf course.mbz`), not a zip.
- Ids, timestamps, the site hash and the original course ids in these files belong to the Moodle that made them; the Rust
  writer assigns its own and Moodle remaps them on restore.
