use super::{write_common, Activity, ModuleFlags};
use crate::mbz::{course::TIME, package::Package, xml};

/// A page for one unit: its title, as the Python/PHP builder did.
pub fn write_page(package: &mut Package, activity: &Activity, instance: u32, context: u32) {
    write_common(package, activity, &ModuleFlags { version: 2025100601, empty_idnumber: true, visible: true, show_description: false, completion: 0 }, None);
    let title = xml::escape(&activity.title);
    let content = xml::escape(&format!("<p>{}</p>", xml::escape(&activity.title)));
    package.add(
        &format!("{}/page.xml", activity.dir()),
        format!(
            "{header}<activity id=\"{instance}\" moduleid=\"{cmid}\" modulename=\"page\" contextid=\"{context}\">
  <page id=\"{instance}\">
    <name>{title}</name>
    <intro></intro>
    <introformat>1</introformat>
    <content>{content}</content>
    <contentformat>1</contentformat>
    <legacyfiles>0</legacyfiles>
    <legacyfileslast>{n}</legacyfileslast>
    <display>5</display>
    <displayoptions>a:2:{{s:10:\"printintro\";i:0;s:17:\"printlastmodified\";i:1;}}</displayoptions>
    <revision>1</revision>
    <timemodified>{TIME}</timemodified>
  </page>
</activity>",
            header = xml::HEADER,
            cmid = activity.cmid,
            n = xml::NULL,
        ),
    );
}
