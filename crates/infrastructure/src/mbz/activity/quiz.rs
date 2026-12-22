use super::{write_common, Activity, ModuleFlags};
use crate::mbz::{course::TIME, ids::Ids, package::Package, xml};

pub struct QuizData<'a> {
    pub name: &'a str,
    /// Bank entry of each slot, in order.
    pub entry_ids: &'a [u32],
    /// Categories this quiz refers to: the course bank's (without `top` and default) and its own two.
    pub category_ids: Vec<u32>,
}

/// An ungraded practice quiz: after an attempt the student sees marks and correctness, never the right answer or the sources.
pub fn write_quiz(package: &mut Package, activity: &Activity, instance: u32, context: u32, quiz: &QuizData, ids: &mut Ids) {
    let refs: String = quiz.category_ids.iter().map(|id| format!("    <question_category>\n      <id>{id}</id>\n    </question_category>\n")).collect();
    let inforef = format!("{}<inforef>\n  <question_categoryref>\n{refs}  </question_categoryref>\n</inforef>", xml::HEADER);
    write_common(package, activity, &ModuleFlags { version: 2025100602, empty_idnumber: true, visible: true, show_description: false, completion: 0 }, Some(inforef));
    let instances: String = quiz
        .entry_ids
        .iter()
        .enumerate()
        .map(|(i, entry)| {
            let slot = i + 1;
            let (id, reference) = (ids.next(), ids.next());
            format!(
                "      <question_instance id=\"{id}\">
        <quizid>{instance}</quizid>
        <slot>{slot}</slot>
        <page>{slot}</page>
        <displaynumber>{n}</displaynumber>
        <requireprevious>0</requireprevious>
        <maxmark>1.0000000</maxmark>
        <quizgradeitemid>{n}</quizgradeitemid>
        <question_reference id=\"{reference}\">
          <usingcontextid>{context}</usingcontextid>
          <component>mod_quiz</component>
          <questionarea>slot</questionarea>
          <questionbankentryid>{entry}</questionbankentryid>
          <version>{n}</version>
        </question_reference>
      </question_instance>
",
                n = xml::NULL,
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
    <timeopen>0</timeopen>
    <timeclose>0</timeclose>
    <timelimit>0</timelimit>
    <overduehandling>autosubmit</overduehandling>
    <graceperiod>86400</graceperiod>
    <preferredbehaviour>deferredfeedback</preferredbehaviour>
    <canredoquestions>0</canredoquestions>
    <attempts_number>0</attempts_number>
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
    <grade>0.00000</grade>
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
        <shufflequestions>0</shufflequestions>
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
            sum = quiz.entry_ids.len(),
            n = xml::NULL,
            section = ids.next(),
        ),
    );
}
