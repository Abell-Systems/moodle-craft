use moodle_craft_application::CoursePlan;

use super::{package::Package, xml};

/// Fixed so the same plan always gives the same bytes.
pub const TIME: u32 = 1_767_225_600;

pub fn write_course(plan: &CoursePlan, package: &mut Package) {
    let n = xml::NULL;
    let content = format!(
        "{header}<course id=\"1\" contextid=\"1\">
  <shortname>{short}</shortname>
  <fullname>{full}</fullname>
  <idnumber></idnumber>
  <summary>{n}</summary>
  <summaryformat>0</summaryformat>
  <format>topics</format>
  <showgrades>1</showgrades>
  <newsitems>1</newsitems>
  <startdate>0</startdate>
  <enddate>0</enddate>
  <marker>0</marker>
  <maxbytes>0</maxbytes>
  <legacyfiles>0</legacyfiles>
  <showreports>0</showreports>
  <visible>1</visible>
  <groupmode>0</groupmode>
  <groupmodeforce>0</groupmodeforce>
  <defaultgroupingid>0</defaultgroupingid>
  <lang></lang>
  <theme></theme>
  <timecreated>{TIME}</timecreated>
  <timemodified>{TIME}</timemodified>
  <requested>0</requested>
  <showactivitydates>1</showactivitydates>
  <showcompletionconditions>1</showcompletionconditions>
  <pdfexportfont>{n}</pdfexportfont>
  <enablecompletion>1</enablecompletion>
  <completionnotify>0</completionnotify>
  <enableaitools>{n}</enableaitools>
  <category id=\"1\">
    <name>Category</name>
    <description>{n}</description>
  </category>
  <tags>
  </tags>
  <customfields>
  </customfields>
  <courseformatoptions>
    <courseformatoption>
      <format>topics</format>
      <sectionid>0</sectionid>
      <name>coursedisplay</name>
      <value>0</value>
    </courseformatoption>
    <courseformatoption>
      <format>topics</format>
      <sectionid>0</sectionid>
      <name>hiddensections</name>
      <value>1</value>
    </courseformatoption>
  </courseformatoptions>
</course>",
        header = xml::HEADER,
        short = xml::escape(&plan.short_name),
        full = xml::escape(&plan.name),
    );
    package.add("course/course.xml", content);
    package.add(
        "gradebook.xml",
        format!("{}<gradebook>\n  <attributes>\n  </attributes>\n  <grade_categories>\n  </grade_categories>\n  <grade_items>\n  </grade_items>\n  <grade_letters>\n  </grade_letters>\n  <grade_settings>\n    <grade_setting id=\"\">\n      <name>minmaxtouse</name>\n      <value>1</value>\n    </grade_setting>\n  </grade_settings>\n</gradebook>", xml::HEADER),
    );
}
