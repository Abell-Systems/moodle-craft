//! Activities of a course (pages, forum, question bank): the files every activity has plus its own.

mod forum;
mod assign;
mod page;
mod qbank;
mod resource;
mod url;
mod quiz;

use super::{course::TIME, package::Package, xml};

pub use assign::{write_assign, AssignGrade};
pub use forum::write_forum;
pub use page::write_page;
pub use qbank::{write_qbank, BANK_NAME};
pub use resource::write_resource;
pub use url::write_url;
pub use quiz::{write_quiz, QuizData, Slot};

/// One activity in a section, as the section and the manifest list it.
#[derive(Debug, Clone)]
pub struct Activity {
    /// Course module id.
    pub cmid: u32,
    pub kind: &'static str,
    pub title: String,
    pub section_id: u32,
    pub section_number: usize,
}

impl Activity {
    pub fn dir(&self) -> String {
        format!("activities/{}_{}", self.kind, self.cmid)
    }
}

/// How `module.xml` differs between kinds of activity.
struct ModuleFlags {
    version: u32,
    /// Moodle writes an empty idnumber for pages and NULL for the rest.
    empty_idnumber: bool,
    visible: bool,
    show_description: bool,
    /// 2 = completed when submitted (assignments).
    completion: u8,
}

const COMMON: &[(&str, &str)] = &[
    ("calendar.xml", include_str!("../static/activity/calendar.xml")),
    ("comments.xml", include_str!("../static/activity/comments.xml")),
    ("competencies.xml", include_str!("../static/activity/competencies.xml")),
    ("completion.xml", include_str!("../static/activity/completion.xml")),
    ("filters.xml", include_str!("../static/activity/filters.xml")),
    ("grade_history.xml", include_str!("../static/activity/grade_history.xml")),
    ("grades.xml", include_str!("../static/activity/grades.xml")),
    ("roles.xml", include_str!("../static/activity/roles.xml")),
    ("xapistate.xml", include_str!("../static/activity/xapistate.xml")),
];

const EMPTY_INFOREF: &str = include_str!("../static/activity/inforef.xml");
const GRADING: &str = include_str!("../static/activity/grading.xml");

fn write_common(package: &mut Package, activity: &Activity, flags: &ModuleFlags, inforef: Option<String>) {
    let dir = activity.dir();
    for (name, content) in COMMON {
        package.add(&format!("{dir}/{name}"), (*content).to_string());
    }
    package.add(&format!("{dir}/inforef.xml"), inforef.unwrap_or_else(|| EMPTY_INFOREF.to_string()));
    let n = xml::NULL;
    let idnumber = if flags.empty_idnumber { "" } else { n };
    let flag = |b: bool| u8::from(b);
    package.add(
        &format!("{dir}/module.xml"),
        format!(
            "{header}<module id=\"{cmid}\" version=\"{version}\">
  <modulename>{kind}</modulename>
  <sectionid>{section}</sectionid>
  <sectionnumber>{number}</sectionnumber>
  <idnumber>{idnumber}</idnumber>
  <added>{TIME}</added>
  <score>0</score>
  <indent>0</indent>
  <visible>{visible}</visible>
  <visibleoncoursepage>{visible}</visibleoncoursepage>
  <visibleold>{visible}</visibleold>
  <groupmode>0</groupmode>
  <groupingid>0</groupingid>
  <completion>{completion}</completion>
  <completiongradeitemnumber>{n}</completiongradeitemnumber>
  <completionpassgrade>0</completionpassgrade>
  <completionview>0</completionview>
  <completionexpected>0</completionexpected>
  <availability>{n}</availability>
  <showdescription>{show}</showdescription>
  <downloadcontent>1</downloadcontent>
  <lang>{n}</lang>
  <enableaitools>{n}</enableaitools>
  <enabledaiactions>{n}</enabledaiactions>
  <tags>
  </tags>
</module>",
            header = xml::HEADER,
            cmid = activity.cmid,
            version = flags.version,
            kind = activity.kind,
            section = activity.section_id,
            number = activity.section_number,
            visible = flag(flags.visible),
            show = flag(flags.show_description),
            completion = flags.completion,
        ),
    );
}
