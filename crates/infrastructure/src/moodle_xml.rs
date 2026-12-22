//! The question bank as Moodle XML (the format of "Import questions"), one category per unit.

use moodle_craft_application::{fmt_g, general_feedback};
use moodle_craft_domain::{datasets, Question, QuestionBody};

use crate::mbz::xml;

/// An element: `<tag attrs>text or children</tag>`, written two spaces per level.
struct Node {
    tag: &'static str,
    attrs: Vec<(&'static str, String)>,
    text: Option<String>,
    children: Vec<Node>,
}

fn node(tag: &'static str) -> Node {
    Node { tag, attrs: Vec::new(), text: None, children: Vec::new() }
}

impl Node {
    fn attr(mut self, key: &'static str, value: &str) -> Node {
        self.attrs.push((key, value.to_string()));
        self
    }

    fn with(mut self, child: Node) -> Node {
        self.children.push(child);
        self
    }

    fn write(&self, depth: usize, out: &mut String) {
        let pad = "  ".repeat(depth);
        out.push_str(&format!("{pad}<{}", self.tag));
        for (k, v) in &self.attrs {
            out.push_str(&format!(" {k}=\"{}\"", xml::escape(v).replace('"', "&quot;")));
        }
        match (&self.text, self.children.is_empty()) {
            (Some(t), true) if !t.is_empty() => out.push_str(&format!(">{t}</{}>\n", self.tag)),
            (_, true) => out.push_str(" />\n"),
            _ => {
                out.push_str(">\n");
                for c in &self.children {
                    c.write(depth + 1, out);
                }
                out.push_str(&format!("{pad}</{}>\n", self.tag));
            }
        }
    }
}

/// `<tag>value</tag>` with a value that is already escaped.
fn leaf(tag: &'static str, escaped: String) -> Node {
    Node { text: Some(escaped), ..node(tag) }
}

/// `<tag><text>value</text></tag>`.
fn text_node(tag: &'static str, escaped: String) -> Node {
    node(tag).with(leaf("text", escaped))
}

fn html_node(tag: &'static str, teacher_text: &str) -> Node {
    text_node(tag, xml::html_text(teacher_text)).attr("format", "html")
}

fn answer(text: &str, fraction: &str) -> Node {
    text_node("answer", xml::escape(text)).attr("fraction", fraction)
}

fn calculated(el: Node, q: &Question, formula: &str, variables: &[moodle_craft_domain::Variable], decimals: u8, items: u32, tolerance: f64) -> Node {
    let mut el = el;
    for (tag, value) in [
        ("synchronize", "0"),
        ("single", "0"),
        ("answernumbering", "abc"),
        ("shuffleanswers", "0"),
        ("unitgradingtype", "0"),
        ("unitpenalty", "0.1"),
        ("showunits", "3"),
        ("unitsleft", "0"),
    ] {
        el = el.with(leaf(tag, value.into()));
    }
    let tolerance_value = fmt_g(tolerance);
    let mut a = text_node("answer", xml::escape(formula)).attr("fraction", "100");
    for (tag, value) in [("tolerance", tolerance_value.as_str()), ("tolerancetype", "1"), ("correctanswerformat", "1"), ("correctanswerlength", "2")] {
        a = a.with(leaf(tag, value.into()));
    }
    a = a.with(text_node("feedback", String::new()).attr("format", "html"));
    el = el.with(a);
    let sets = datasets(variables, decimals, items, q.n);
    let mut definitions = node("dataset_definitions");
    for v in variables {
        let mut d = node("dataset_definition")
            .with(text_node("status", "private".into()))
            .with(text_node("name", xml::escape(&v.name)))
            .with(leaf("type", "calculated".into()))
            .with(text_node("distribution", "uniform".into()))
            .with(text_node("minimum", fmt_g(v.min)))
            .with(text_node("maximum", fmt_g(v.max)))
            .with(text_node("decimals", decimals.to_string()))
            .with(leaf("itemcount", items.to_string()));
        let mut list = node("dataset_items");
        for (i, values) in sets.iter().enumerate() {
            list = list.with(
                node("dataset_item")
                    .with(leaf("number", (i + 1).to_string()))
                    .with(leaf("value", format!("{:.*}", decimals as usize, values[&v.name]))),
            );
        }
        d = d.with(list).with(leaf("number_of_items", items.to_string()));
        definitions = definitions.with(d);
    }
    el.with(definitions)
}

fn question_node(q: &Question) -> Node {
    let type_name = match &q.body {
        QuestionBody::Essay => "essay",
        QuestionBody::ShortAnswer { .. } => "shortanswer",
        QuestionBody::MultipleChoice { .. } => "multichoice",
        QuestionBody::TrueFalse { .. } => "truefalse",
        QuestionBody::Numerical { .. } => "numerical",
        QuestionBody::Calculated { .. } => "calculated",
    };
    let mut el = node("question")
        .attr("type", type_name)
        .with(text_node("name", format!("P{}", q.n)))
        .with(html_node("questiontext", &q.prompt))
        .with(html_node("generalfeedback", &general_feedback(q)))
        .with(leaf("defaultgrade", "1".into()));
    match &q.body {
        QuestionBody::ShortAnswer { accept } => {
            el = el.with(leaf("usecase", "0".into()));
            for a in accept {
                el = el.with(answer(a, "100"));
            }
        }
        QuestionBody::MultipleChoice { options, correct } => {
            el = el
                .with(leaf("single", "true".into()))
                .with(leaf("shuffleanswers", "true".into()))
                .with(leaf("answernumbering", "abc".into()));
            for (i, option) in options.iter().enumerate() {
                el = el.with(answer(option, if i + 1 == *correct { "100" } else { "0" }).attr("format", "html"));
            }
        }
        QuestionBody::TrueFalse { correct } => {
            for value in [true, false] {
                el = el.with(answer(&value.to_string(), if value == *correct { "100" } else { "0" }));
            }
        }
        QuestionBody::Numerical { value, tolerance } => {
            el = el.with(answer(&fmt_g(*value), "100").with(leaf("tolerance", fmt_g(*tolerance))));
        }
        QuestionBody::Calculated { formula, variables, decimals, items, tolerance } => {
            el = calculated(el, q, formula, variables, *decimals, *items, *tolerance);
        }
        QuestionBody::Essay => {
            el = el.with(leaf("responseformat", "editor".into())).with(html_node("graderinfo", &q.answer));
        }
    }
    el
}

/// The Moodle XML of `questions`, grouped by unit under `$course$/top/<root_category>/<unit>`.
pub fn bank_xml(questions: &[Question], root_category: &str) -> String {
    let mut quiz = node("quiz");
    let mut units: Vec<&str> = Vec::new();
    for q in questions {
        if !units.contains(&q.unit.as_str()) {
            units.push(&q.unit);
        }
    }
    for unit in units {
        quiz = quiz.with(
            node("question")
                .attr("type", "category")
                .with(node("category").with(leaf("text", xml::escape(&format!("$course$/top/{root_category}/{unit}"))))),
        );
        for q in questions.iter().filter(|q| q.unit == unit) {
            quiz = quiz.with(question_node(q));
        }
    }
    let mut out = String::from(xml::HEADER);
    quiz.write(0, &mut out);
    out
}
