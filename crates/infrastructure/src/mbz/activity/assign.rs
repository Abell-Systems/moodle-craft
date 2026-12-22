use moodle_craft_application::GradedItem;

use super::{write_common, Activity, ModuleFlags};
use crate::mbz::{course::TIME, gradebook, ids::Ids, package::Package, xml};

/// The grade item of an assignment and the grade category it belongs to.
pub struct AssignGrade<'a> {
    pub item: &'a gradebook::Item,
    pub category: u32,
}

const LEVELS: [(&str, f64); 3] = [("No cumple", 0.0), ("Parcial", 0.5), ("Cumple", 1.0)];

fn rubric_xml(item: &GradedItem, ids: &mut Ids) -> String {
    let criteria: String = item
        .criteria
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let levels: String = LEVELS
                .iter()
                .map(|(name, share)| {
                    format!(
                        "                <level id=\"{}\">\n                  <score>{:.5}</score>\n                  <definition>{name}</definition>\n                  <definitionformat>0</definitionformat>\n                </level>\n",
                        ids.next(),
                        c.points * share,
                    )
                })
                .collect();
            format!(
                "            <criterion id=\"{}\">\n              <sortorder>{}</sortorder>\n              <description>{}</description>\n              <descriptionformat>0</descriptionformat>\n              <levels>\n{levels}              </levels>\n            </criterion>\n",
                ids.next(),
                i + 1,
                xml::escape(&c.name),
            )
        })
        .collect();
    format!(
        "{header}<areas>
  <area id=\"{area}\">
    <areaname>submissions</areaname>
    <activemethod>rubric</activemethod>
    <definitions>
      <definition id=\"{definition}\">
        <method>rubric</method>
        <name>{name}</name>
        <description></description>
        <descriptionformat>1</descriptionformat>
        <status>20</status>
        <timecreated>{TIME}</timecreated>
        <timemodified>{TIME}</timemodified>
        <options>{{\"sortlevelsasc\":1,\"lockzeropoints\":1,\"alwaysshowdefinition\":1,\"showdescriptionteacher\":1,\"showdescriptionstudent\":1,\"showscoreteacher\":1,\"showscorestudent\":1,\"enableremarks\":1,\"showremarksstudent\":1}}</options>
        <plugin_gradingform_rubric_definition>
          <criteria>
{criteria}          </criteria>
        </plugin_gradingform_rubric_definition>
        <instances>
        </instances>
      </definition>
    </definitions>
  </area>
</areas>",
        header = xml::HEADER,
        area = ids.next(),
        definition = ids.next(),
        name = xml::escape(&item.name),
    )
}

/// An assignment graded with a rubric: files submitted, three levels per criterion (none, half, full points).
pub fn write_assign(package: &mut Package, activity: &Activity, instance: u32, context: u32, item: &GradedItem, grade: &AssignGrade, ids: &mut Ids) {
    let dir = activity.dir();
    let inforef = format!("{}<inforef>\n  <grade_itemref>\n    <grade_item>\n      <id>{}</id>\n    </grade_item>\n  </grade_itemref>\n</inforef>", xml::HEADER, grade.item.id);
    write_common(package, activity, &ModuleFlags { version: 2025100602, empty_idnumber: true, visible: true, show_description: false, completion: 2 }, Some(inforef));
    package.add(&format!("{dir}/grading.xml"), rubric_xml(item, ids));
    let grade_item = gradebook::grade_item_xml(&gradebook::GradeItem {
        item: grade.item,
        category: Some(grade.category),
        name: Some(&item.name),
        kind: "mod",
        module: Some("assign"),
        instance: Some(instance),
        number: Some(0),
        max: item.max,
    });
    package.add(
        &format!("{dir}/grades.xml"),
        format!("{}<activity_gradebook>\n  <grade_items>\n{grade_item}  </grade_items>\n  <grade_letters>\n  </grade_letters>\n</activity_gradebook>", xml::HEADER),
    );
    let config = |plugin: &str, subtype: &str, name: &str, value: &str, ids: &mut Ids| {
        format!("      <plugin_config id=\"{}\">\n        <plugin>{plugin}</plugin>\n        <subtype>{subtype}</subtype>\n        <name>{name}</name>\n        <value>{value}</value>\n      </plugin_config>\n", ids.next())
    };
    let n = xml::NULL;
    let configs = [
        ("onlinetext", "assignsubmission", "enabled", "0"),
        ("file", "assignsubmission", "enabled", "1"),
        ("file", "assignsubmission", "maxfilesubmissions", n),
        ("file", "assignsubmission", "maxsubmissionsizebytes", n),
        ("file", "assignsubmission", "filetypeslist", ""),
        ("comments", "assignsubmission", "enabled", "0"),
        ("comments", "assignfeedback", "enabled", "0"),
        ("editpdf", "assignfeedback", "enabled", "0"),
        ("offline", "assignfeedback", "enabled", "0"),
        ("file", "assignfeedback", "enabled", "0"),
    ]
    .iter()
    .map(|(p, s, name, v)| config(p, s, name, v, ids))
    .collect::<String>();
    package.add(
        &format!("{dir}/assign.xml"),
        format!(
            "{header}<activity id=\"{instance}\" moduleid=\"{cmid}\" modulename=\"assign\" contextid=\"{context}\">
  <assign id=\"{instance}\">
    <name>{name}</name>
    <intro></intro>
    <introformat>1</introformat>
    <alwaysshowdescription>1</alwaysshowdescription>
    <submissiondrafts>1</submissiondrafts>
    <sendnotifications>0</sendnotifications>
    <sendlatenotifications>0</sendlatenotifications>
    <sendstudentnotifications>1</sendstudentnotifications>
    <duedate>0</duedate>
    <cutoffdate>0</cutoffdate>
    <gradingduedate>0</gradingduedate>
    <allowsubmissionsfromdate>0</allowsubmissionsfromdate>
    <grade>{max}</grade>
    <timemodified>{TIME}</timemodified>
    <completionsubmit>1</completionsubmit>
    <requiresubmissionstatement>0</requiresubmissionstatement>
    <teamsubmission>0</teamsubmission>
    <requireallteammemberssubmit>0</requireallteammemberssubmit>
    <teamsubmissiongroupingid>0</teamsubmissiongroupingid>
    <blindmarking>0</blindmarking>
    <hidegrader>0</hidegrader>
    <revealidentities>0</revealidentities>
    <attemptreopenmethod>untilpass</attemptreopenmethod>
    <maxattempts>1</maxattempts>
    <markingworkflow>0</markingworkflow>
    <markingallocation>0</markingallocation>
    <markinganonymous>0</markinganonymous>
    <preventsubmissionnotingroup>0</preventsubmissionnotingroup>
    <activity>{n}</activity>
    <activityformat>0</activityformat>
    <timelimit>0</timelimit>
    <submissionattachments>0</submissionattachments>
    <gradepenalty>0</gradepenalty>
    <userflags>
    </userflags>
    <submissions>
    </submissions>
    <grades>
    </grades>
    <plugin_configs>
{configs}    </plugin_configs>
    <overrides>
    </overrides>
  </assign>
</activity>",
            header = xml::HEADER,
            cmid = activity.cmid,
            name = xml::escape(&item.name),
            max = item.max,
        ),
    );
}
