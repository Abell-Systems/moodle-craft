use super::{write_common, Activity, ModuleFlags};
use crate::mbz::{course::TIME, package::Package, xml};

/// A link to a video or web page, shown to the students.
pub fn write_url(package: &mut Package, activity: &Activity, instance: u32, context: u32, address: &str) {
    write_common(package, activity, &ModuleFlags { version: 2025100600, empty_idnumber: true, visible: true, show_description: false, completion: 0 }, None);
    package.add(
        &format!("{}/url.xml", activity.dir()),
        format!(
            "{header}<activity id=\"{instance}\" moduleid=\"{cmid}\" modulename=\"url\" contextid=\"{context}\">
  <url id=\"{instance}\">
    <name>{title}</name>
    <intro></intro>
    <introformat>1</introformat>
    <externalurl>{address}</externalurl>
    <display>0</display>
    <displayoptions>a:1:{{s:12:\"printintro\";i:0;}}</displayoptions>
    <parameters>a:0:{{}}</parameters>
    <timemodified>{TIME}</timemodified>
  </url>
</activity>",
            header = xml::HEADER,
            cmid = activity.cmid,
            title = xml::escape(&activity.title),
            address = xml::escape(address),
        ),
    );
}
