use moodle_craft_application::CoursePlan;

use super::{activity::Activity, course::TIME, package::Package, section::Section, xml};

const ROOT_SETTINGS: &[(&str, u8)] = &[
    ("imscc11", 0), ("users", 0), ("anonymize", 0), ("role_assignments", 0), ("activities", 1), ("blocks", 0),
    ("files", 1), ("filters", 0), ("comments", 0), ("badges", 0), ("calendarevents", 0), ("userscompletion", 0),
    ("logs", 0), ("grade_histories", 0), ("groups", 0), ("competencies", 0), ("customfield", 0),
    ("contentbankcontent", 0), ("xapistate", 0), ("legacyfiles", 0),
];

fn setting(level: &str, scope: Option<(&str, &str)>, name: &str, value: &str) -> String {
    let scope = scope.map_or(String::new(), |(tag, id)| format!("        <{tag}>{id}</{tag}>\n"));
    format!("      <setting>\n        <level>{level}</level>\n{scope}        <name>{name}</name>\n        <value>{value}</value>\n      </setting>\n")
}

pub fn write_manifest(plan: &CoursePlan, sections: &[Section], activities: &[Activity], package: &mut Package) {
    let file = "course.mbz";
    let section_list: String = sections
        .iter()
        .map(|s| {
            format!(
                "        <section>\n          <sectionid>{id}</sectionid>\n          <title>{title}</title>\n          <directory>sections/section_{id}</directory>\n          <parentcmid></parentcmid>\n          <modname></modname>\n        </section>\n",
                id = s.id,
                title = xml::escape(&s.title()),
            )
        })
        .collect();
    let activity_list: String = activities
        .iter()
        .map(|a| {
            format!(
                "        <activity>\n          <moduleid>{cmid}</moduleid>\n          <sectionid>{section}</sectionid>\n          <modulename>{kind}</modulename>\n          <title>{title}</title>\n          <directory>{dir}</directory>\n          <insubsection></insubsection>\n        </activity>\n",
                cmid = a.cmid,
                section = a.section_id,
                kind = a.kind,
                title = xml::escape(&a.title),
                dir = a.dir(),
            )
        })
        .collect();
    let mut settings = setting("root", None, "filename", file);
    for (name, value) in ROOT_SETTINGS {
        settings += &setting("root", None, name, &value.to_string());
    }
    for s in sections {
        let key = format!("section_{}", s.id);
        settings += &setting("section", Some(("section", &key)), &format!("{key}_included"), "1");
        settings += &setting("section", Some(("section", &key)), &format!("{key}_userinfo"), "0");
        for a in activities.iter().filter(|a| a.section_id == s.id) {
            let key = format!("{}_{}", a.kind, a.cmid);
            settings += &setting("activity", Some(("activity", &key)), &format!("{key}_included"), "1");
            settings += &setting("activity", Some(("activity", &key)), &format!("{key}_userinfo"), "0");
        }
    }
    let content = format!(
        "{header}<moodle_backup>
  <information>
    <name>{file}</name>
    <moodle_version>2025100610.01</moodle_version>
    <moodle_release>5.1</moodle_release>
    <backup_version>2025100600</backup_version>
    <backup_release>5.1</backup_release>
    <backup_date>{TIME}</backup_date>
    <mnet_remoteusers>0</mnet_remoteusers>
    <include_files>1</include_files>
    <include_file_references_to_external_content>0</include_file_references_to_external_content>
    <original_wwwroot>http://localhost</original_wwwroot>
    <original_site_identifier_hash>00000000000000000000000000000000</original_site_identifier_hash>
    <original_course_id>1</original_course_id>
    <original_course_format>topics</original_course_format>
    <original_course_fullname>{full}</original_course_fullname>
    <original_course_shortname>{short}</original_course_shortname>
    <original_course_startdate>0</original_course_startdate>
    <original_course_enddate>0</original_course_enddate>
    <original_course_contextid>1</original_course_contextid>
    <original_system_contextid>1</original_system_contextid>
    <details>
      <detail backup_id=\"00000000000000000000000000000000\">
        <type>course</type>
        <format>moodle2</format>
        <interactive>1</interactive>
        <mode>10</mode>
        <execution>1</execution>
        <executiontime>0</executiontime>
      </detail>
    </details>
    <contents>
      <activities>
{activity_list}      </activities>
      <sections>
{section_list}      </sections>
      <course>
        <courseid>1</courseid>
        <title>{short}</title>
        <directory>course</directory>
      </course>
    </contents>
    <settings>
{settings}    </settings>
  </information>
</moodle_backup>",
        header = xml::HEADER,
        full = xml::escape(&plan.name),
        short = xml::escape(&plan.short_name),
    );
    package.add("moodle_backup.xml", content);
}
