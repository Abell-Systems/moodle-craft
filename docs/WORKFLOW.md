# Workflow: adding a question

All commands run from the folder of the tool. `course.toml` is your course file.

1. **Create a template.**
   `python3 -m moodle_craft new-question course.toml --id my-question --out proposals`
   (the `proposals` folder must exist). It writes `proposals/my-question.toml` with the next free question number and, in comments, the units, rubric criteria and sources you can use.
2. **Fill it in.** Edit the file: `prompt`, `answer`, `unit`, `criterion` and `checks`. Each check is `"source#article#fragment"`, where the fragment is text that really appears in that article. If the answer is not in the sources, use kind `absent` and `"ABSENT#-#fragment"`.
3. **Approve it.**
   `python3 -m moodle_craft approve course.toml proposals/my-question.toml --by "Your name"`
   If any check fails, nothing is changed and the error tells you the code and why. Fix the file and repeat. If it passes, the question is added to `course.toml`.
4. **Validate the whole course.** `python3 -m moodle_craft validate course.toml`. Exit code 0 means no errors.
5. **Generate the question bank.** `python3 -m moodle_craft bank course.toml --out bank.xml`, then import it in Moodle: Question bank, Import, Moodle XML.
6. **Read the audit report.** `python3 -m moodle_craft report course.toml --out report.md`. Errors come first; then every question with its origin and checks; then the articles no question covers.

## Codes

| Code | Meaning |
|---|---|
| P001 | Module points do not add up to the course total |
| P002 | A rubric does not add up to its module's points (minus `exercise_points`) |
| T001 | A learning outcome has no unit |
| T002 | A rubric criterion has no unit giving evidence for it |
| T003 | A question points to a unit or criterion that does not exist |
| V001 | The cited source does not exist or cannot be read |
| V002 | The cited article is not in the source |
| V003 | The fragment is not in the article |
| V004 | The question has no checks |
| V005 | An `absent` question: the fragment does appear in a source |
| V006 | A non-`deprecated` question cites a deprecated source |
| V007 | Warning: the fragment is shorter than 6 characters, so it proves little |
