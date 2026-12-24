//! Tools that only read: the course, the documents, the gaps and the proposals.

use std::path::{Component, Path, PathBuf};

use moodle_craft_application::{SourceReader, all_issues, coverage, fold, normalize, place_label};
use moodle_craft_domain::Course;
use moodle_craft_infrastructure::{FileSources, load_course, load_proposal};
use serde_json::{Value, json};

/// Largest source file an AI may ask for (the readers refuse bigger Office entries too).
const MAX_SOURCE_BYTES: u64 = 64 * 1024 * 1024;
const PLACE_TEXT_CHARS: usize = 20_000;
const MAX_HITS: usize = 20;
const MAX_PLACES: usize = 300;
/// A document up to this many characters is listed with the full text of every place, so one call reads it.
const WHOLE_DOCUMENT_CHARS: usize = 30_000;

pub fn base(course: &Path) -> &Path {
    course.parent().unwrap_or(Path::new("."))
}

fn pretty(value: &Value) -> Result<String, String> {
    serde_json::to_string_pretty(value).map_err(|e| e.to_string())
}

fn text_arg<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty())
}

fn preview(text: &str, chars: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() > chars { format!("{}…", flat.chars().take(chars).collect::<String>()) } else { flat }
}

/// A file inside `<course folder>/sources`, named relative to the course folder (`sources/a.pdf`). Nothing else is readable.
pub fn source_path(course: &Path, relative: &str) -> Result<PathBuf, String> {
    let refuse = || format!("Solo se pueden leer archivos de la carpeta «sources» del curso; «{relative}» no está ahí.");
    let rel = Path::new(relative);
    let clean = rel.components().all(|c| matches!(c, Component::Normal(_)));
    if !clean || !rel.starts_with("sources") || rel == Path::new("sources") {
        return Err(refuse());
    }
    let folder = base(course).join("sources").canonicalize().map_err(|_| "El curso no tiene carpeta «sources».".to_string())?;
    let path = base(course).join(rel);
    let real = path.canonicalize().map_err(|_| format!("No existe el archivo «{relative}»."))?;
    if !real.starts_with(&folder) || !real.is_file() {
        return Err(refuse());
    }
    let size = std::fs::metadata(&real).map_err(|e| e.to_string())?.len();
    if size > MAX_SOURCE_BYTES {
        return Err(format!("El archivo «{relative}» es demasiado grande ({} MB).", size / (1024 * 1024)));
    }
    Ok(path)
}

fn proposals(course: &Path) -> Vec<(String, Result<moodle_craft_application::Proposal, String>)> {
    let Ok(entries) = std::fs::read_dir(base(course).join("proposals")) else { return Vec::new() };
    let mut files: Vec<PathBuf> =
        entries.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
    files.sort();
    files
        .into_iter()
        .map(|f| {
            let stem = f.file_stem().map_or_else(String::new, |s| s.to_string_lossy().into_owned());
            (stem, load_proposal(&f).map_err(|e| e.0))
        })
        .collect()
}

fn issue_json(i: &moodle_craft_domain::Issue) -> Value {
    json!({"level": i.level.word(), "about": i.reference, "message": i.message})
}

pub fn get_course(course: &Path) -> Result<String, String> {
    let draft = base(course).join("course.draft.toml").is_file();
    if !course.is_file() {
        return pretty(&json!({"exists": false, "draft": draft, "hint": "There is no course.toml yet: call get_format_guide, read the sources and send propose_course_draft."}));
    }
    let c = match load_course(course) {
        Ok(c) => c,
        Err(e) => return pretty(&json!({"exists": true, "readable": false, "error": e.0})),
    };
    let issues = all_issues(&c, &FileSources { base: base(course).into() });
    let mut counts = serde_json::Map::new();
    for (_, p) in proposals(course) {
        let status = p.map_or_else(|_| "unreadable".to_string(), |p| p.status);
        let n = counts.get(&status).and_then(Value::as_u64).unwrap_or(0);
        counts.insert(status, json!(n + 1));
    }
    pretty(&json!({
        "exists": true, "readable": true, "draft": draft,
        "name": c.name, "total_points": c.total_points, "outcomes": c.outcomes,
        "sources": c.sources.iter().map(|s| json!({"id": s.id, "file": s.file, "version": s.version, "status": format!("{:?}", s.status).to_lowercase()})).collect::<Vec<_>>(),
        "modules": c.modules.iter().map(|m| json!({
            "id": m.id, "name": m.name, "hours": m.hours, "points": m.points, "exercise_points": m.exercise_points, "quiz_points": m.quiz_points, "quiz_minutes": m.quiz_minutes, "hide_ai_prompt": m.hide_ai_prompt, "quiz_draw": m.quiz_draw, "quiz_attempts": m.quiz_attempts, "quiz_open": m.quiz_open.map(|t| t.local_text()), "quiz_close": m.quiz_close.map(|t| t.local_text()),
            "units": m.units.iter().map(|u| json!({"id": u.id, "title": u.title, "outcomes": u.outcomes, "evidence_for": u.evidence_for})).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "rubrics": c.rubrics.iter().map(|r| json!({"id": r.id, "module": r.module, "criteria": r.criteria.iter().map(|k| json!({"name": k.name, "points": k.points})).collect::<Vec<_>>()})).collect::<Vec<_>>(),
        "approved_questions": c.questions.len(),
        "proposals": counts,
        "issues": issues.iter().map(issue_json).collect::<Vec<_>>(),
    }))
}

fn walk(dir: &Path, base: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.filter_map(Result::ok) {
        let p = e.path();
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            walk(&p, base, out);
        } else if e.file_type().is_ok_and(|t| t.is_file()) && out.len() < 1000 {
            out.push(p.strip_prefix(base).map_or(p.clone(), Path::to_path_buf));
        }
    }
}

pub fn list_source_files(course: &Path) -> Result<String, String> {
    let root = base(course);
    let mut files = Vec::new();
    walk(&root.join("sources"), root, &mut files);
    files.sort();
    let syllabus = moodle_craft_infrastructure::syllabus_file(root);
    let registered: Vec<String> = load_course(course).map(|c| c.sources.iter().map(|s| s.file.clone()).collect()).unwrap_or_default();
    let rows: Vec<Value> = files
        .iter()
        .map(|f| {
            let name = f.to_string_lossy().replace('\\', "/");
            let kind = match name.rsplit('.').next().unwrap_or_default().to_lowercase().as_str() {
                "pdf" => "pdf",
                "docx" => "docx",
                "pptx" => "pptx",
                "xlsx" => "xlsx",
                "srt" | "vtt" => "transcript",
                _ => "text",
            };
            let size = std::fs::metadata(root.join(f)).map_or(0, |m| m.len());
            json!({"file": name, "kind": kind, "bytes": size, "registered": registered.contains(&name), "syllabus": syllabus.as_deref() == Some(name.as_str())})
        })
        .collect();
    pretty(&json!({"files": rows}))
}

pub fn read_source(args: &Value, course: &Path) -> Result<String, String> {
    let file = match (text_arg(args, "file"), text_arg(args, "source")) {
        (Some(f), _) => f.replace('\\', "/"),
        (None, Some(id)) => load_course(course)
            .map_err(|e| e.0)?
            .sources
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.file.clone())
            .ok_or_else(|| format!("No hay ninguna fuente con id «{id}»."))?,
        _ => return Err("Indica «file» (por ejemplo sources/tema1.pdf) o «source» (el id de una fuente registrada).".into()),
    };
    source_path(course, &file)?;
    let places = FileSources { base: base(course).into() }.read(&file).map_err(|e| e.0)?;
    match text_arg(args, "place") {
        None => {
            let complete = places.len() <= MAX_PLACES && places.iter().map(|(_, t)| t.chars().count()).sum::<usize>() <= WHOLE_DOCUMENT_CHARS;
            let rows: Vec<Value> = places
                .iter()
                .take(MAX_PLACES)
                .map(|(p, t)| if complete { json!({"place": p, "label": place_label(p), "text": t}) } else { json!({"place": p, "label": place_label(p), "preview": preview(t, 120)}) })
                .collect();
            pretty(&json!({"file": file, "places": places.len(), "listed": rows.len(), "complete": complete, "items": rows}))
        }
        Some(place) => {
            let Some((_, text)) = places.iter().find(|(p, _)| p == place) else {
                return Err(format!("«{file}» no tiene el lugar «{place}» (tiene {} lugares).", places.len()));
            };
            let cut = text.chars().count() > PLACE_TEXT_CHARS;
            let shown: String = text.chars().take(PLACE_TEXT_CHARS).collect();
            pretty(&json!({"file": file, "place": place, "label": place_label(place), "truncated": cut, "text": shown}))
        }
    }
}

pub fn search_sources(args: &Value, course: &Path) -> Result<String, String> {
    let Some(query) = text_arg(args, "text") else { return Err("Indica el texto que buscar en «text».".into()) };
    let c = load_course(course).map_err(|e| e.0)?;
    let wanted = text_arg(args, "source");
    let needle = fold(query);
    let reader = FileSources { base: base(course).into() };
    let mut hits = Vec::new();
    for s in c.sources.iter().filter(|s| wanted.is_none_or(|w| w == s.id)) {
        let Ok(places) = reader.read(&s.file) else { continue };
        for (place, text) in places {
            let (folded, shown) = (fold(&text), normalize(&text));
            if let Some(at) = folded.find(&needle) {
                let start = folded[..at].chars().count().saturating_sub(60);
                let snippet: String = shown.chars().skip(start).take(200 + query.chars().count()).collect();
                hits.push(json!({"source": s.id, "place": place, "label": place_label(&place), "snippet": snippet}));
            }
        }
    }
    let total = hits.len();
    hits.truncate(MAX_HITS);
    pretty(&json!({"matches": total, "shown": hits.len(), "hits": hits}))
}

pub fn list_gaps(course: &Path) -> Result<String, String> {
    let c: Course = load_course(course).map_err(|e| e.0)?;
    let reader = FileSources { base: base(course).into() };
    let pending: Vec<_> = proposals(course).into_iter().filter_map(|(_, p)| p.ok()).filter(|p| p.status == "proposed").collect();
    let questions = || c.questions.iter().chain(pending.iter().map(|p| &p.question));
    let units: Vec<&str> = c.modules.iter().flat_map(|m| m.units.iter().map(|u| u.id.as_str())).filter(|u| !questions().any(|q| q.unit == *u)).collect();
    let criteria: Vec<&str> = c.rubrics.iter().flat_map(|r| r.criteria.iter().map(|k| k.name.as_str())).filter(|k| !questions().any(|q| q.criterion == *k)).collect();
    let places: Vec<Value> = coverage(&c, &reader)
        .into_iter()
        .map(|(source, uncited)| {
            let uncited: Vec<&String> = uncited.iter().filter(|p| !pending.iter().any(|q| q.question.checks.iter().any(|ch| ch.source == source && &ch.place == *p))).collect();
            json!({"source": source, "places_without_question": uncited})
        })
        .collect();
    pretty(&json!({"units_without_question": units, "criteria_without_question": criteria, "sources": places, "note": "Pending proposals count as covered."}))
}

pub fn list_proposals(course: &Path) -> Result<String, String> {
    let rows: Vec<Value> = proposals(course)
        .into_iter()
        .map(|(id, p)| match p {
            Ok(p) => json!({"id": id, "status": p.status, "model": p.model, "unit": p.question.unit, "criterion": p.question.criterion, "prompt": p.question.prompt}),
            Err(problem) => json!({"id": id, "status": "unreadable", "problem": problem}),
        })
        .collect();
    pretty(&json!({"proposals": rows}))
}

