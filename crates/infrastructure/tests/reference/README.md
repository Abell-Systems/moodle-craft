# Reference backup

`atlantica/` is the extracted content of a `.mbz` that Moodle 5.1.10 itself produced for `examples/atlantica-studio/course.toml`,
built with the former Python + PHP path on 2026-12-22. The ignored oracle test packs this folder into a `.mbz` and compares it with the Rust build. The Rust writer must give a package that restores to the same
rows (see `scripts/moodle_oracle.sh compare`).

- A Moodle 5.1 `.mbz` is a **gzip-compressed tar archive** (`tar tzf course.mbz`), not a zip.
- Ids, timestamps, the site hash and the original course ids in these files belong to the Moodle that made them; the Rust
  writer assigns its own and Moodle remaps them on restore.

## Python reference outputs

`python-report-*.md`, `python-bank-*.xml` and `python-validate-*.txt` (first line `exit=N`, then stdout; `broken` is the mini fixture with one fragment changed to `veinte días`) come from the Python tool, now retired,
on `tests/fixtures/mini` and `examples/atlantica-studio` (2026-12-22). The Rust tests compare against them after masking
what differs by design: the numbers of calculated-question datasets and the worked example line.
