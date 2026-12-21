# moodle-craft

Command-line tool for teachers. From a course data file (TOML) it validates consistency (points, learning outcomes, sources), generates the question bank in Moodle XML, and produces an audit report that traces every question back to its source.

It makes no network calls and no calls to AI services. Python 3.12 standard library only.

## Tests
```
python3 -m unittest discover -s tests -v
```

## Docs
- [Spec format](docs/SPEC-FORMAT.md)
- [Workflow: adding a question](docs/WORKFLOW.md)
- [Design](docs/DESIGN.md)
- [Implementation plan](docs/PLAN.md)
