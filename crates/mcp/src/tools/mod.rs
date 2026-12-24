//! The tools an AI can call. Reading tools and draft-writing tools only: nothing here approves, accepts, builds or deletes.

mod draft;
mod propose;
mod read;

use std::path::Path;

use serde_json::{Value, json};

const FORMAT_GUIDE: &str = include_str!("../format_guide.md");

fn tool(name: &str, description: &str, properties: Value, required: &[&str]) -> Value {
    json!({"name": name, "description": description, "inputSchema": {"type": "object", "properties": properties, "required": required}})
}

pub fn list() -> Vec<Value> {
    let by_file_or_source = json!({
        "file": {"type": "string", "description": "Path of a file in the course, starting with sources/ (see list_source_files). May be unregistered."},
        "source": {"type": "string", "description": "Id of a registered source (alternative to file)."},
        "place": {"type": "string", "description": "Optional. A place: an article number (12), p3 (PDF page), s5 (slide) or h3 (Word heading). Without it the places are listed."},
    });
    vec![
        tool(
            "get_format_guide",
            "How a course and its questions are described, which question types exist and the order in which to work. Read it first.",
            json!({}),
            &[],
        ),
        tool("get_course", "The course as it is now: modules, units, rubric, points, registered sources, proposal counts and the audit findings. Says exists=false when there is no course.toml yet.", json!({}), &[]),
        tool("list_source_files", "The documents the teacher put in the sources folder, and whether the course already registers each one. Once a course exists, the Moodle Craft window registers any new document by itself within seconds, so do NOT propose a new draft just to register one; if it still says registered=false, ask the teacher to open the window.", json!({}), &[]),
        tool("read_source", "Read a document. Without place: a short document comes whole (complete=true, the text of every place); a long one lists its places with a preview, then read each place you need. With place: that place in full. Read the document before writing about it.", by_file_or_source, &[]),
        tool(
            "search_sources",
            "Find text in the registered sources, ignoring case and accents. Up to 20 hits with the place and a snippet.",
            json!({"text": {"type": "string"}, "source": {"type": "string", "description": "Optional source id."}}),
            &["text"],
        ),
        tool("list_gaps", "Units, rubric criteria and document places that no question (or pending proposal) covers yet.", json!({}), &[]),
        tool(
            "propose_course_draft",
            "Save the course SKELETON as a draft: name, total_points, outcomes, sources (file starting with sources/), modules with units, rubrics with criteria. No questions. Replaces the previous draft. Returns the audit findings in Spanish (points that do not add up, unreadable sources, outcomes without a unit); fix them and send the whole draft again. The teacher accepts the draft in the window.",
            json!({
                "name": {"type": "string"}, "total_points": {"type": "number"}, "outcomes": {"type": "array", "items": {"type": "string"}},
                "sources": {"type": "array", "items": {"type": "object", "properties": {"id": {"type": "string"}, "file": {"type": "string"}, "version": {"type": "string"}, "status": {"type": "string", "enum": ["current", "deprecated"]}}, "required": ["id", "file", "version", "status"]}},
                "modules": {"type": "array", "items": {"type": "object", "properties": {"id": {"type": "string"}, "name": {"type": "string"}, "hours": {"type": "integer"}, "points": {"type": "number"}, "exercise_points": {"type": "number"}, "quiz_points": {"type": "number", "description": "Part of points that the module quiz grades by itself. Ask the teacher; 0 keeps a practice quiz."}, "quiz_attempts": {"type": "integer", "description": "Attempts a graded quiz allows (1 to 5; leave out for two). An exam usually has 1."}, "quiz_open": {"type": "string", "description": "When a graded quiz opens, with the UTC offset, like 2027-01-20T09:00:00+01:00. Ask the teacher for day and time; Spain is +01:00 in winter and +02:00 in summer."}, "quiz_close": {"type": "string", "description": "When a graded quiz closes, same format as quiz_open."}, "quiz_draw": {"type": "integer", "description": "Questions a graded quiz draws at random from each unit's pool (each student gets a different draw and order). Needs at least 3 times that many approved questions per unit, or calculated questions. 0 asks every question."}, "hide_ai_prompt": {"type": "boolean", "description": "Hide an instruction for AI assistants in the questions of a graded quiz. Off by default: a screen reader reads it aloud, and a screenshot bypasses it. Turn it on only if the teacher asks."}, "quiz_minutes": {"type": "integer", "description": "Minutes a graded quiz lasts. Leave it out to get one worked out from the questions (1 min multichoice, 2 numerical, 3 calculated, 10 essay)."},
                    "units": {"type": "array", "items": {"type": "object", "properties": {"id": {"type": "string"}, "title": {"type": "string"}, "outcomes": {"type": "array", "items": {"type": "string"}}, "evidence_for": {"type": "array", "items": {"type": "string"}}}, "required": ["id", "title", "outcomes", "evidence_for"]}}},
                    "required": ["id", "name", "hours", "points", "units"]}},
                "rubrics": {"type": "array", "items": {"type": "object", "properties": {"id": {"type": "string"}, "name": {"type": "string"}, "module": {"type": "string"},
                    "criteria": {"type": "array", "items": {"type": "object", "properties": {"name": {"type": "string"}, "points": {"type": "number"}}, "required": ["name", "points"]}}}, "required": ["id", "name", "module", "criteria"]}}
            }),
            &["name", "total_points", "outcomes", "sources", "modules", "rubrics"],
        ),
        tool("get_course_draft", "The saved course draft with its audit findings, or exists=false.", json!({}), &[]),
        tool(
            "propose_question",
            "Propose ONE question. It is checked like an approval (the quoted fragment must appear word for word in that place of that source, the unit and criterion must exist). If it passes it is saved as a pending proposal the teacher reviews; if not you get the reason in Spanish and nothing is saved, so fix it and send it again. You cannot approve.",
            json!({
                "id": {"type": "string", "description": "Lowercase letters, digits and hyphens, unique among proposals."},
                "model": {"type": "string", "description": "Your model name, for the record."},
                "input": {"type": "string", "description": "What the question was made from (document and place)."},
                "prompt": {"type": "string"}, "answer": {"type": "string", "description": "Expected answer, an explanation for the grader."},
                "kind": {"type": "string", "description": "normal, original (answer not from a source: no checks needed), absent, deprecated, ..."},
                "unit": {"type": "string"}, "criterion": {"type": "string"},
                "checks": {"type": "array", "items": {"type": "string"}, "description": "\"source#place#literal fragment\"; place: 12 article, p3 page, s5 slide, h3 Word heading. ABSENT#-#fragment for a kind=absent question."},
                "type": {"type": "string", "enum": ["essay", "shortanswer", "multichoice", "truefalse", "numerical", "calculated"]},
                "accept": {"type": "array", "items": {"type": "string"}}, "options": {"type": "array", "items": {"type": "string"}},
                "correct": {"description": "multichoice: number of the right option from 1; truefalse: true or false."},
                "value": {"type": "number"}, "tolerance": {"type": "number"}, "formula": {"type": "string"},
                "variables": {"type": "object", "description": "calculated: name -> [min, max]"},
                "decimals": {"type": "integer"}, "items": {"type": "integer"}
            }),
            &["id", "model", "input", "prompt", "answer", "kind", "unit", "criterion"],
        ),
        tool(
            "propose_notes",
            "Propose lecture NOTES for ONE unit, only when the teacher asks for them. Every section needs at least one cite, \"source#place#literal fragment\" (same rule as question checks: the fragment must appear word for word in that place). Write for students, in clear Spanish; separate paragraphs with a blank line. Add `bullets` to a section to get a slide for it. If it passes it is saved as a pending proposal the teacher reviews and approves in the window; if not you get the reason in Spanish and nothing is saved. You cannot approve.",
            json!({
                "id": {"type": "string", "description": "Lowercase letters, digits and hyphens, unique among notes and sources."},
                "model": {"type": "string", "description": "Your model name, for the record."},
                "input": {"type": "string", "description": "What the notes were made from (documents)."},
                "unit": {"type": "string"}, "title": {"type": "string"},
                "sections": {"type": "array", "items": {"type": "object", "properties": {"heading": {"type": "string"}, "body": {"type": "string"}, "bullets": {"type": "array", "items": {"type": "string"}, "description": "Optional slide for this section: 2-5 short lines (max 6, each max 160 characters). Without bullets the section has no slide."}, "cites": {"type": "array", "items": {"type": "string"}}}, "required": ["heading", "body", "cites"]}}
            }),
            &["id", "model", "input", "unit", "title", "sections"],
        ),
        tool("list_proposals", "Every proposed question with its status (proposed, approved, rejected). Look before proposing to avoid repeating one.", json!({}), &[]),
    ]
}

/// `Ok` is the text for the AI; `Err` is a Spanish sentence the teacher can also read.
pub fn call(name: &str, args: &Value, course: &Path) -> Result<String, String> {
    match name {
        "get_format_guide" => Ok(FORMAT_GUIDE.to_string()),
        "get_course" => read::get_course(course),
        "list_source_files" => read::list_source_files(course),
        "read_source" => read::read_source(args, course),
        "search_sources" => read::search_sources(args, course),
        "list_gaps" => read::list_gaps(course),
        "propose_course_draft" => draft::propose_course_draft(args, course),
        "get_course_draft" => draft::get_course_draft(course),
        "propose_question" => propose::propose_question(args, course),
        "propose_notes" => propose::propose_notes(args, course),
        "list_proposals" => read::list_proposals(course),
        other => Err(format!("No existe la herramienta «{other}».")),
    }
}
