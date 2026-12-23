use super::{write_common, Activity, ModuleFlags};
use crate::mbz::{course::TIME, package::Package, xml};

/// A File resource: the teacher's document, shown to the students. `file_id` is its record in `files.xml`.
pub fn write_resource(package: &mut Package, activity: &Activity, instance: u32, context: u32, file_id: u32) {
    let inforef = format!("{}<inforef>\n  <fileref>\n    <file><id>{file_id}</id></file>\n  </fileref>\n</inforef>", xml::HEADER);
    write_common(package, activity, &ModuleFlags { version: 2025100600, empty_idnumber: true, visible: true, show_description: false, completion: 0 }, Some(inforef));
    package.add(
        &format!("{}/resource.xml", activity.dir()),
        format!(
            "{header}<activity id=\"{instance}\" moduleid=\"{cmid}\" modulename=\"resource\" contextid=\"{context}\">
  <resource id=\"{instance}\">
    <name>{title}</name>
    <intro></intro>
    <introformat>1</introformat>
    <tobemigrated>0</tobemigrated>
    <legacyfiles>0</legacyfiles>
    <legacyfileslast>{n}</legacyfileslast>
    <display>0</display>
    <displayoptions>a:1:{{s:10:\"printintro\";i:0;}}</displayoptions>
    <filterfiles>0</filterfiles>
    <revision>1</revision>
    <timemodified>{TIME}</timemodified>
  </resource>
</activity>",
            header = xml::HEADER,
            cmid = activity.cmid,
            title = xml::escape(&activity.title),
            n = xml::NULL,
        ),
    );
}
