//! `gradebook.xml` and the grade items of the course: one category per module, natural (sum) aggregation.

use moodle_craft_application::CoursePlan;

use super::{course::TIME, ids::Ids, package::Package, xml};

/// A grade item: where it sits and how much of its category it weighs.
#[derive(Debug, Clone)]
pub struct Item {
    pub id: u32,
    pub weight: f64,
    pub sortorder: u32,
}

pub struct SectionGrades {
    pub category: u32,
    pub category_item: Item,
    pub manual: Option<Item>,
    /// The quiz's grade item, when the quiz counts for points.
    pub quiz: Option<Item>,
    /// One per graded item (assignment), in plan order.
    pub assigns: Vec<Item>,
    max: f64,
    exercises_max: f64,
}

pub struct Gradebook {
    pub course_category: u32,
    course_item: u32,
    pub sections: Vec<SectionGrades>,
    total: f64,
}

fn ratio(part: f64, whole: f64) -> f64 {
    if whole == 0.0 { 0.0 } else { part / whole }
}

/// `None` when the course has no modules: Moodle creates its own empty gradebook on restore.
pub fn allocate(plan: &CoursePlan, ids: &mut Ids) -> Option<Gradebook> {
    if plan.sections.is_empty() {
        return None;
    }
    let course_category = ids.next();
    let course_item = ids.next();
    let mut sortorder = 1;
    let mut next_sort = || {
        sortorder += 1;
        sortorder
    };
    let maxes: Vec<f64> = plan
        .sections
        .iter()
        .map(|s| s.exercises.as_ref().map_or(0.0, |e| e.max) + s.quiz.as_ref().map_or(0.0, |q| q.max) + s.graded_items.iter().map(|i| i.max).sum::<f64>())
        .collect();
    let total: f64 = maxes.iter().sum();
    let sections = plan
        .sections
        .iter()
        .zip(&maxes)
        .map(|(s, &max)| {
            let category = ids.next();
            let category_item = Item { id: ids.next(), weight: ratio(max, total), sortorder: next_sort() };
            let manual = s.exercises.as_ref().map(|e| Item { id: ids.next(), weight: ratio(e.max, max), sortorder: next_sort() });
            let quiz = s.quiz.as_ref().filter(|q| q.max > 0.0).map(|q| Item { id: ids.next(), weight: ratio(q.max, max), sortorder: next_sort() });
            let assigns = s.graded_items.iter().map(|i| Item { id: ids.next(), weight: ratio(i.max, max), sortorder: next_sort() }).collect();
            SectionGrades { category, category_item, manual, quiz, assigns, max, exercises_max: s.exercises.as_ref().map_or(0.0, |e| e.max) }
        })
        .collect();
    Some(Gradebook { course_category, course_item, sections, total })
}

/// What a `<grade_item>` says about itself.
#[derive(Clone, Copy)]
pub struct GradeItem<'a> {
    pub item: &'a Item,
    pub category: Option<u32>,
    pub name: Option<&'a str>,
    pub kind: &'a str,
    pub module: Option<&'a str>,
    pub instance: Option<u32>,
    pub number: Option<u32>,
    pub max: f64,
}

/// A `<grade_item>`; assignments write theirs in their own `grades.xml`.
pub fn grade_item_xml(g: &GradeItem) -> String {
    let GradeItem { item, category, name, kind, module, instance, number, max } = *g;
    let null = xml::NULL;
    let opt = |v: Option<String>| v.unwrap_or_else(|| null.to_string());
    format!(
        "    <grade_item id=\"{id}\">
      <categoryid>{category}</categoryid>
      <itemname>{name}</itemname>
      <itemtype>{kind}</itemtype>
      <itemmodule>{module}</itemmodule>
      <iteminstance>{instance}</iteminstance>
      <itemnumber>{number}</itemnumber>
      <iteminfo>{null}</iteminfo>
      <idnumber>{idnumber}</idnumber>
      <calculation>{null}</calculation>
      <gradetype>1</gradetype>
      <grademax>{max:.5}</grademax>
      <grademin>0.00000</grademin>
      <scaleid>{null}</scaleid>
      <outcomeid>{null}</outcomeid>
      <gradepass>0.00000</gradepass>
      <multfactor>1.00000</multfactor>
      <plusfactor>0.00000</plusfactor>
      <aggregationcoef>0.00000</aggregationcoef>
      <aggregationcoef2>{weight:.5}</aggregationcoef2>
      <weightoverride>0</weightoverride>
      <sortorder>{sortorder}</sortorder>
      <display>0</display>
      <decimals>{null}</decimals>
      <hidden>0</hidden>
      <locked>0</locked>
      <locktime>0</locktime>
      <needsupdate>0</needsupdate>
      <timecreated>{TIME}</timecreated>
      <timemodified>{TIME}</timemodified>
      <grade_grades>
      </grade_grades>
    </grade_item>
",
        id = item.id,
        category = opt(category.map(|c| c.to_string())),
        name = name.map_or_else(|| null.to_string(), xml::escape),
        module = module.unwrap_or(null),
        instance = opt(instance.map(|i| i.to_string())),
        number = opt(number.map(|n| n.to_string())),
        idnumber = if module.is_some() { "" } else { null },
        weight = item.weight,
        sortorder = item.sortorder,
    )
}

fn category_xml(id: u32, parent: Option<u32>, path: &str, depth: u8, name: &str, only_graded: bool) -> String {
    format!(
        "    <grade_category id=\"{id}\">
      <parent>{parent}</parent>
      <depth>{depth}</depth>
      <path>{path}</path>
      <fullname>{name}</fullname>
      <aggregation>13</aggregation>
      <keephigh>0</keephigh>
      <droplow>0</droplow>
      <aggregateonlygraded>{only_graded}</aggregateonlygraded>
      <aggregateoutcomes>0</aggregateoutcomes>
      <timecreated>{TIME}</timecreated>
      <timemodified>{TIME}</timemodified>
      <hidden>0</hidden>
    </grade_category>
",
        parent = parent.map_or_else(|| xml::NULL.to_string(), |p| p.to_string()),
        name = xml::escape(name),
        only_graded = u8::from(only_graded),
    )
}

pub fn write_gradebook(plan: &CoursePlan, gradebook: Option<&Gradebook>, package: &mut Package) {
    let (categories, items) = gradebook.map_or_else(Default::default, |gb| {
        let mut categories = category_xml(gb.course_category, None, &format!("/{}/", gb.course_category), 1, "?", true);
        let course_item = Item { id: gb.course_item, weight: 0.0, sortorder: 1 };
        let base = GradeItem { item: &course_item, category: None, name: None, kind: "course", module: None, instance: Some(gb.course_category), number: None, max: gb.total };
        let mut items = grade_item_xml(&base);
        for (section, planned) in gb.sections.iter().zip(&plan.sections) {
            let path = format!("/{}/{}/", gb.course_category, section.category);
            categories += &category_xml(section.category, Some(gb.course_category), &path, 2, &planned.category, false);
            items += &grade_item_xml(&GradeItem { item: &section.category_item, instance: Some(section.category), kind: "category", max: section.max, ..base });
            if let (Some(item), Some(exercises)) = (&section.manual, &planned.exercises) {
                items += &grade_item_xml(&GradeItem { item, category: Some(section.category), name: Some(&exercises.name), kind: "manual", instance: None, number: Some(0), max: section.exercises_max, ..base });
            }
        }
        (categories, items)
    });
    package.add(
        "gradebook.xml",
        format!(
            "{}<gradebook>\n  <attributes>\n  </attributes>\n  <grade_categories>\n{categories}  </grade_categories>\n  <grade_items>\n{items}  </grade_items>\n  <grade_letters>\n  </grade_letters>\n  <grade_settings>\n    <grade_setting id=\"\">\n      <name>minmaxtouse</name>\n      <value>1</value>\n    </grade_setting>\n  </grade_settings>\n</gradebook>",
            xml::HEADER
        ),
    );
}
