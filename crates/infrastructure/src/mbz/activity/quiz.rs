use super::{write_common, Activity, ModuleFlags};
use crate::mbz::{course::TIME, gradebook, ids::Ids, package::Package, xml};

/// A slot asks one fixed question (bank entry) or one at random from a category.
pub enum Slot {
    Fixed(u32),
    Random(u32),
}

pub struct QuizData<'a> {
    pub name: &'a str,
    /// What each slot asks, in order.
    pub slots: &'a [Slot],
    /// Context of the question bank (random slots point at its categories).
    pub bank_context: u32,
    /// Present the slots in a different order to each student.
    pub shuffle: bool,
    /// Categories this quiz refers to: the course bank's (without `top` and default) and its own two.
    pub category_ids: Vec<u32>,
    /// The grade item and category when the quiz counts for points.
    pub grade: Option<(&'a gradebook::Item, u32)>,
    pub max: f64,
    pub time_limit_minutes: u32,
    pub attempts: u32,
    pub open: i64,
    pub close: i64,
}

/// A quiz, graded when it has points (two attempts, the highest counts) and a practice quiz otherwise: after an attempt the student sees marks and correctness, never the right answer or the sources.
pub fn write_quiz(package: &mut Package, activity: &Activity, instance: u32, context: u32, quiz: &QuizData, ids: &mut Ids) {
    let refs: String = quiz.category_ids.iter().map(|id| format!("    <question_category>\n      <id>{id}</id>\n    </question_category>\n")).collect();
    let grade_ref = quiz.grade.map_or_else(String::new, |(item, _)| format!("  <grade_itemref>\n    <grade_item>\n      <id>{}</id>\n    </grade_item>\n  </grade_itemref>\n", item.id));
    let inforef = format!("{}<inforef>\n{grade_ref}  <question_categoryref>\n{refs}  </question_categoryref>\n</inforef>", xml::HEADER);
    write_common(package, activity, &ModuleFlags { version: 2025100602, empty_idnumber: true, visible: true, show_description: false, completion: 0 }, Some(inforef));
    let instances: String = quiz
        .slots
        .iter()
        .enumerate()
        .map(|(i, slot)| {
            let n = i + 1;
            let id = ids.next();
            let reference = match slot {
                Slot::Fixed(entry) => format!(
                    "        <question_reference id=\"{}\">
          <usingcontextid>{context}</usingcontextid>
          <component>mod_quiz</component>
          <questionarea>slot</questionarea>
          <questionbankentryid>{entry}</questionbankentryid>
          <version>{null}</version>
        </question_reference>
",
                    ids.next(),
                    null = xml::NULL,
                ),
                Slot::Random(category) => {
                    let filter = format!(
                        "{{\"filter\":{{\"category\":{{\"jointype\":0,\"values\":[{category}],\"filteroptions\":{{\"includesubcategories\":false}}}}}},\"jointype\":0,\"cat\":\"{category},{bank}\"}}",
                        bank = quiz.bank_context
                    );
                    format!(
                        "        <question_set_reference id=\"{}\">
          <usingcontextid>{context}</usingcontextid>
          <component>mod_quiz</component>
          <questionarea>slot</questionarea>
          <questionscontextid>{bank}</questionscontextid>
          <filtercondition>{filter}</filtercondition>
        </question_set_reference>
",
                        ids.next(),
                        bank = quiz.bank_context,
                        filter = xml::escape(&filter)
                    )
                }
            };
            format!(
                "      <question_instance id=\"{id}\">
        <quizid>{instance}</quizid>
        <slot>{n}</slot>
        <page>{n}</page>
        <displaynumber>{null}</displaynumber>
        <requireprevious>0</requireprevious>
        <maxmark>1.0000000</maxmark>
        <quizgradeitemid>{null}</quizgradeitemid>
{reference}      </question_instance>
",
                null = xml::NULL
            )
        })
        .collect();
    package.add(
        &format!("{}/quiz.xml", activity.dir()),
        format!(
            "{header}<activity id=\"{instance}\" moduleid=\"{cmid}\" modulename=\"quiz\" contextid=\"{context}\">
  <quiz id=\"{instance}\">
    <name>{name}</name>
    <intro></intro>
    <introformat>1</introformat>
    <timeopen>{open}</timeopen>
    <timeclose>{close}</timeclose>
    <timelimit>{limit}</timelimit>
    <overduehandling>autosubmit</overduehandling>
    <graceperiod>86400</graceperiod>
    <preferredbehaviour>deferredfeedback</preferredbehaviour>
    <canredoquestions>0</canredoquestions>
    <attempts_number>{attempts}</attempts_number>
    <attemptonlast>0</attemptonlast>
    <grademethod>1</grademethod>
    <decimalpoints>2</decimalpoints>
    <questiondecimalpoints>-1</questiondecimalpoints>
    <reviewattempt>4096</reviewattempt>
    <reviewcorrectness>4096</reviewcorrectness>
    <reviewmaxmarks>69904</reviewmaxmarks>
    <reviewmarks>4096</reviewmarks>
    <reviewspecificfeedback>0</reviewspecificfeedback>
    <reviewgeneralfeedback>0</reviewgeneralfeedback>
    <reviewrightanswer>0</reviewrightanswer>
    <reviewoverallfeedback>0</reviewoverallfeedback>
    <questionsperpage>1</questionsperpage>
    <navmethod>free</navmethod>
    <shuffleanswers>1</shuffleanswers>
    <sumgrades>{sum}.00000</sumgrades>
    <grade>{max:.5}</grade>
    <timecreated>{TIME}</timecreated>
    <timemodified>{TIME}</timemodified>
    <password></password>
    <subnet></subnet>
    <browsersecurity></browsersecurity>
    <delay1>0</delay1>
    <delay2>0</delay2>
    <showuserpicture>0</showuserpicture>
    <showblocks>0</showblocks>
    <completionattemptsexhausted>0</completionattemptsexhausted>
    <completionminattempts>0</completionminattempts>
    <allowofflineattempts>0</allowofflineattempts>
    <precreateattempts>{n}</precreateattempts>
    <subplugin_quizaccess_seb_quiz>
    </subplugin_quizaccess_seb_quiz>
    <quiz_grade_items>
    </quiz_grade_items>
    <question_instances>
{instances}    </question_instances>
    <sections>
      <section id=\"{section}\">
        <firstslot>1</firstslot>
        <heading></heading>
        <shufflequestions>{shuffle}</shufflequestions>
      </section>
    </sections>
    <feedbacks>
    </feedbacks>
    <overrides>
    </overrides>
    <grades>
    </grades>
    <attempts>
    </attempts>
  </quiz>
</activity>",
            header = xml::HEADER,
            cmid = activity.cmid,
            name = xml::escape(quiz.name),
            sum = quiz.slots.len(),
            shuffle = u8::from(quiz.shuffle),
            attempts = quiz.attempts,
            open = quiz.open,
            close = quiz.close,
            limit = quiz.time_limit_minutes * 60,
            max = if quiz.grade.is_some() { quiz.max } else { 0.0 },
            n = xml::NULL,
            section = ids.next(),
        ),
    );
    if let Some((item, category)) = quiz.grade {
        let grade_item = gradebook::grade_item_xml(&gradebook::GradeItem { item, category: Some(category), name: Some(quiz.name), kind: "mod", module: Some("quiz"), instance: Some(instance), number: Some(0), max: quiz.max });
        package.add(
            &format!("{}/grades.xml", activity.dir()),
            format!("{}<activity_gradebook>\n  <grade_items>\n{grade_item}  </grade_items>\n  <grade_letters>\n  </grade_letters>\n</activity_gradebook>", xml::HEADER),
        );
    }
}
