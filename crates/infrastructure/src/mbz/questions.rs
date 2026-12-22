//! `questions.xml`: the question bank of the course, one category per unit.

use moodle_craft_application::general_feedback;
use moodle_craft_domain::{Question, QuestionBody};

use super::{activity::BANK_NAME, course::TIME, ids::Ids, xml, MbzError};

pub struct Bank {
    pub xml: String,
    pub category_ids: Vec<u32>,
}

struct Category<'a> {
    id: u32,
    name: &'a str,
    info: String,
    parent: u32,
    sortorder: u32,
}

fn category_xml(c: &Category, bank_context: u32, bank_cmid: u32, entries: &str) -> String {
    format!(
        "  <question_category id=\"{id}\">
    <name>{name}</name>
    <contextid>{bank_context}</contextid>
    <contextlevel>70</contextlevel>
    <contextinstanceid>{bank_cmid}</contextinstanceid>
    <info>{info}</info>
    <infoformat>0</infoformat>
    <stamp>moodle-craft+category{id}</stamp>
    <parent>{parent}</parent>
    <sortorder>{sortorder}</sortorder>
    <idnumber>{n}</idnumber>
    <question_bank_entries>
{entries}    </question_bank_entries>
  </question_category>
",
        id = c.id,
        name = xml::escape(c.name),
        info = xml::escape(&c.info),
        parent = c.parent,
        sortorder = c.sortorder,
        n = xml::NULL,
    )
}

fn type_xml(question: &Question, ids: &mut Ids) -> Result<String, MbzError> {
    match &question.body {
        QuestionBody::ShortAnswer { accept } => {
            let answers: String = accept
                .iter()
                .map(|a| {
                    format!(
                        "                    <answer id=\"{}\">\n                      <answertext>{}</answertext>\n                      <answerformat>0</answerformat>\n                      <fraction>1.0000000</fraction>\n                      <feedback></feedback>\n                      <feedbackformat>1</feedbackformat>\n                    </answer>\n",
                        ids.next(),
                        xml::escape(a)
                    )
                })
                .collect();
            Ok(format!(
                "                <plugin_qtype_shortanswer_question>\n                  <answers>\n{answers}                  </answers>\n                  <shortanswer id=\"{}\">\n                    <usecase>0</usecase>\n                  </shortanswer>\n                </plugin_qtype_shortanswer_question>\n",
                ids.next()
            ))
        }
        QuestionBody::Essay => Ok(format!(
            "                <plugin_qtype_essay_question>
                  <essay id=\"{id}\">
                    <responseformat>editor</responseformat>
                    <responserequired>1</responserequired>
                    <responsefieldlines>15</responsefieldlines>
                    <minwordlimit>{n}</minwordlimit>
                    <maxwordlimit>{n}</maxwordlimit>
                    <attachments>0</attachments>
                    <attachmentsrequired>0</attachmentsrequired>
                    <graderinfo>{graderinfo}</graderinfo>
                    <graderinfoformat>1</graderinfoformat>
                    <responsetemplate></responsetemplate>
                    <responsetemplateformat>1</responsetemplateformat>
                    <filetypeslist>{n}</filetypeslist>
                    <maxbytes>0</maxbytes>
                  </essay>
                </plugin_qtype_essay_question>
",
            id = ids.next(),
            n = xml::NULL,
            graderinfo = xml::html_text(&question.answer),
        )),
        _ => Err(MbzError(format!("la pregunta {} es de un tipo que todavía no se puede escribir", question.n))),
    }
}

fn qtype_name(body: &QuestionBody) -> &'static str {
    match body {
        QuestionBody::Essay => "essay",
        QuestionBody::ShortAnswer { .. } => "shortanswer",
        QuestionBody::MultipleChoice { .. } => "multichoice",
        QuestionBody::TrueFalse { .. } => "truefalse",
        QuestionBody::Numerical { .. } => "numerical",
        QuestionBody::Calculated { .. } => "calculated",
    }
}

fn entry_xml(question: &Question, category: u32, ids: &mut Ids) -> Result<String, MbzError> {
    let entry = ids.next();
    let id = ids.next();
    let plugin = type_xml(question, ids)?;
    Ok(format!(
        "      <question_bank_entry id=\"{entry}\">
        <questioncategoryid>{category}</questioncategoryid>
        <idnumber>{n}</idnumber>
        <ownerid>2</ownerid>
        <nextversion>2</nextversion>
        <question_version>
          <question_versions id=\"{entry}\">
            <version>1</version>
            <status>ready</status>
            <questions>
              <question id=\"{id}\">
                <parent>0</parent>
                <name>P{number}</name>
                <questiontext>{text}</questiontext>
                <questiontextformat>1</questiontextformat>
                <generalfeedback>{feedback}</generalfeedback>
                <generalfeedbackformat>1</generalfeedbackformat>
                <defaultmark>1.0000000</defaultmark>
                <penalty>0.3333333</penalty>
                <qtype>{qtype}</qtype>
                <length>1</length>
                <stamp>moodle-craft+question{id}</stamp>
                <timecreated>{TIME}</timecreated>
                <timemodified>{TIME}</timemodified>
                <createdby>2</createdby>
                <modifiedby>2</modifiedby>
{plugin}                <plugin_qbank_comment_question>
                  <comments>
                  </comments>
                </plugin_qbank_comment_question>
                <plugin_qbank_customfields_question>
                  <customfields>
                  </customfields>
                </plugin_qbank_customfields_question>
                <question_hints>
                </question_hints>
                <tags>
                </tags>
              </question>
            </questions>
          </question_versions>
        </question_version>
      </question_bank_entry>
",
        n = xml::NULL,
        number = question.n,
        text = xml::html_text(&question.prompt),
        feedback = xml::html_text(&general_feedback(question)),
        qtype = qtype_name(&question.body),
    ))
}

/// The bank: `top`, Moodle's default category, the course, and one category per unit that has questions.
pub fn write_questions_xml(course_name: &str, bank_context: u32, bank_cmid: u32, questions: &[&Question], ids: &mut Ids) -> Result<Bank, MbzError> {
    let top = Category { id: ids.next(), name: "top", info: String::new(), parent: 0, sortorder: 0 };
    let default_name = format!("Por defecto en {BANK_NAME}");
    let default = Category {
        id: ids.next(),
        name: &default_name,
        info: format!("Categoría por defecto para preguntas compartidas en el contexto {BANK_NAME}."),
        parent: top.id,
        sortorder: 999,
    };
    let course = Category { id: ids.next(), name: course_name, info: String::new(), parent: top.id, sortorder: 999 };
    let mut units: Vec<&str> = Vec::new();
    for q in questions {
        if !units.contains(&q.unit.as_str()) {
            units.push(&q.unit);
        }
    }
    let unit_categories: Vec<Category> = units
        .iter()
        .map(|u| Category { id: ids.next(), name: u, info: String::new(), parent: course.id, sortorder: 999 })
        .collect();

    let mut body = String::new();
    let mut category_ids = vec![top.id, default.id, course.id];
    body += &category_xml(&top, bank_context, bank_cmid, "");
    body += &category_xml(&default, bank_context, bank_cmid, "");
    body += &category_xml(&course, bank_context, bank_cmid, "");
    for category in &unit_categories {
        let mut entries = String::new();
        for q in questions.iter().filter(|q| q.unit == category.name) {
            entries += &entry_xml(q, category.id, ids)?;
        }
        body += &category_xml(category, bank_context, bank_cmid, &entries);
        category_ids.push(category.id);
    }
    Ok(Bank { xml: format!("{}<question_categories>\n{body}</question_categories>", xml::HEADER), category_ids })
}
