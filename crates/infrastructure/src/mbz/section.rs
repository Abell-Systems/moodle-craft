use moodle_craft_application::CoursePlan;

use super::{ids::Ids, package::Package, xml};

/// A section as the manifest needs it.
pub struct WrittenSection {
    pub id: u32,
    pub title: String,
}

const TIME: u32 = super::course::TIME;

fn section_xml(id: u32, number: usize, name: Option<&str>) -> String {
    let name = name.map_or_else(|| xml::NULL.to_string(), xml::escape);
    format!(
        "{}<section id=\"{id}\">\n  <number>{number}</number>\n  <name>{name}</name>\n  <summary></summary>\n  <summaryformat>1</summaryformat>\n  <sequence></sequence>\n  <visible>1</visible>\n  <availabilityjson>{n}</availabilityjson>\n  <component>{n}</component>\n  <itemid>{n}</itemid>\n  <timemodified>{TIME}</timemodified>\n</section>",
        xml::HEADER,
        n = xml::NULL,
    )
}

/// Section 0 (general) plus one section per module, in order.
pub fn write_sections(plan: &CoursePlan, ids: &mut Ids, package: &mut Package) -> Vec<WrittenSection> {
    let names = std::iter::once(None).chain(plan.sections.iter().map(|s| Some(s.name.as_str())));
    names
        .enumerate()
        .map(|(number, name)| {
            let id = ids.next();
            package.add(&format!("sections/section_{id}/section.xml"), section_xml(id, number, name));
            package.add(&format!("sections/section_{id}/inforef.xml"), format!("{}<inforef>\n</inforef>", xml::HEADER));
            WrittenSection { id, title: name.map_or_else(|| "0".to_string(), str::to_string) }
        })
        .collect()
}
