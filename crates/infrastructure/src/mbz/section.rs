use moodle_craft_application::CoursePlan;

use super::{activity::Activity, course::TIME, ids::Ids, package::Package, xml};

/// A section as the manifest and the section file need it.
pub struct Section {
    pub id: u32,
    /// 0 is the general section, then one per module.
    pub number: usize,
    /// `None` for the general section.
    pub name: Option<String>,
}

impl Section {
    pub fn title(&self) -> String {
        self.name.clone().unwrap_or_else(|| "0".to_string())
    }
}

/// Section 0 (general) plus one section per module, in order.
pub fn allocate(plan: &CoursePlan, ids: &mut Ids) -> Vec<Section> {
    std::iter::once(None)
        .chain(plan.sections.iter().map(|s| Some(s.name.clone())))
        .enumerate()
        .map(|(number, name)| Section { id: ids.next(), number, name })
        .collect()
}

pub fn write_sections(sections: &[Section], activities: &[Activity], package: &mut Package) {
    for s in sections {
        let sequence: Vec<String> = activities.iter().filter(|a| a.section_id == s.id).map(|a| a.cmid.to_string()).collect();
        let n = xml::NULL;
        let name = s.name.as_deref().map_or_else(|| n.to_string(), xml::escape);
        package.add(
            &format!("sections/section_{}/section.xml", s.id),
            format!(
                "{header}<section id=\"{id}\">
  <number>{number}</number>
  <name>{name}</name>
  <summary></summary>
  <summaryformat>1</summaryformat>
  <sequence>{sequence}</sequence>
  <visible>1</visible>
  <availabilityjson>{n}</availabilityjson>
  <component>{n}</component>
  <itemid>{n}</itemid>
  <timemodified>{TIME}</timemodified>
</section>",
                header = xml::HEADER,
                id = s.id,
                number = s.number,
                sequence = sequence.join(","),
            ),
        );
        package.add(&format!("sections/section_{}/inforef.xml", s.id), format!("{}<inforef>\n</inforef>", xml::HEADER));
    }
}
