use super::{write_common, Activity, ModuleFlags};
use crate::mbz::{course::TIME, package::Package, xml};

/// The course question bank. Moodle names and types it itself; the questions live in `questions.xml`.
pub const BANK_NAME: &str = "Banco de preguntas compartido del sistema";

pub fn write_qbank(package: &mut Package, activity: &Activity, instance: u32, context: u32, category_ids: &[u32]) {
    let refs: String = category_ids.iter().map(|id| format!("    <question_category>\n      <id>{id}</id>\n    </question_category>\n")).collect();
    let inforef = format!("{}<inforef>\n  <question_categoryref>\n{refs}  </question_categoryref>\n</inforef>", xml::HEADER);
    write_common(package, activity, &ModuleFlags { version: 2025100601, empty_idnumber: false, visible: false, show_description: true, completion: 0 }, Some(inforef));
    package.add(
        &format!("{}/qbank.xml", activity.dir()),
        format!(
            "{header}<activity id=\"{instance}\" moduleid=\"{cmid}\" modulename=\"qbank\" contextid=\"{context}\">
  <qbank id=\"{instance}\">
    <name>{BANK_NAME}</name>
    <timecreated>{TIME}</timecreated>
    <timemodified>0</timemodified>
    <intro>Este banco de preguntas se creó automáticamente cuando se actualizó el sitio.</intro>
    <introformat>1</introformat>
    <type>system</type>
  </qbank>
</activity>",
            header = xml::HEADER,
            cmid = activity.cmid,
        ),
    );
}
