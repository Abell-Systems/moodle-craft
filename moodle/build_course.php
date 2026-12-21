<?php
// Crea el curso de la microcredencial en una instancia de Moodle from build/course.json.
// Uso (dentro del contenedor): php build_course.php /path/course.json [/path/bank.xml]
// Con bank.xml, importa el banco al curso y crea un cuestionario por módulo con sus preguntas.
// Solo para instancias PROPIAS (administrador). No se usa contra la instancia de la university.
define('CLI_SCRIPT', true);
require('/var/www/html/config.php');
require_once($CFG->libdir.'/testing/generator/lib.php');
require_once($CFG->libdir.'/gradelib.php');
require_once($CFG->dirroot.'/course/lib.php');
require_once($CFG->dirroot.'/grade/grading/lib.php');
require_once($CFG->dirroot.'/mod/quiz/locallib.php');
require_once($CFG->dirroot.'/question/format.php');
require_once($CFG->dirroot.'/question/format/xml/format.php');
\core\session\manager::set_user(get_admin());
$spec = json_decode(file_get_contents($argv[1]), true);
$gen = new testing_data_generator();
$course = create_course((object)['fullname'=>$spec['name'],'shortname'=>$spec['short_name'].'-'.date('ymdHis'),'category'=>1,
    'format'=>'topics','numsections'=>count($spec['sections']),'enablecompletion'=>1]);
$cid = $course->id;
// Imports the question bank into the course's default question bank and returns [name => question id].
$import_bank = function($file) use ($course, $DB) {
    $bankcm = \core_question\local\bank\question_bank_helper::get_default_open_instance_system_type($course, true);
    $context = context_module::instance($bankcm->id);
    $qformat = new qformat_xml();
    $qformat->setCategory(question_get_default_category($context->id, true));
    $qformat->setContexts(new core_question\local\bank\question_edit_contexts($context));
    $qformat->setCourse($course);
    $qformat->setFilename($file);
    $qformat->setRealfilename('bank.xml');
    $qformat->setMatchgrades('error');
    $qformat->setCatfromfile(true);
    $qformat->setContextfromfile(false);
    $qformat->setStoponerror(true);
    if (!$qformat->importpreprocess() || !$qformat->importprocess() || !$qformat->importpostprocess()) {
        throw new Exception('No se pudo importar el banco de preguntas');
    }
    return $DB->get_records_sql_menu("SELECT q.name, q.id FROM {question} q
        JOIN {question_versions} qv ON qv.questionid = q.id
        JOIN {question_bank_entries} qbe ON qbe.id = qv.questionbankentryid
        JOIN {question_categories} qc ON qc.id = qbe.questioncategoryid WHERE qc.contextid = ?", [$context->id]);
};
$bank = (!empty($argv[2]) && array_filter(array_column($spec['sections'], 'quiz'))) ? $import_bank($argv[2]) : [];
// Practice quiz: the student sees marks and correctness right after the attempt, never the right answer or the sources.
$REVIEW_AFTER_ATTEMPT = 0x01000;
$catid = function($nombre) use ($cid){ global $DB;
    $id = $DB->get_field('grade_categories','id',['courseid'=>$cid,'fullname'=>$nombre]);
    if ($id) return $id;
    $g = new grade_category(['courseid'=>$cid,'fullname'=>$nombre,'aggregation'=>GRADE_AGGREGATE_SUM],false); $g->insert(); return $g->id; };
$root = grade_category::fetch_course_category($cid); $root->aggregation = GRADE_AGGREGATE_SUM; $root->update();
foreach ($spec['sections'] as $i => $sec) {
    $n = $i + 1;
    course_create_sections_if_missing($course, $n);
    course_update_section($course, $DB->get_record('course_sections',['course'=>$cid,'section'=>$n]), ['name'=>$sec['name']]);
    foreach ($sec['activities'] as $a) {
        $gen->create_module($a['type'], ['course'=>$cid,'section'=>$n,'name'=>$a['name'],
            'intro'=>'']);
    }
    if (!empty($sec['quiz'])) {
        $quiz = $gen->create_module('quiz', ['course'=>$cid,'section'=>$n,'name'=>$sec['quiz']['name'],'grade'=>0,'attempts'=>0,
            'preferredbehaviour'=>'deferredfeedback']);
        // The generator ignores the review options, so they are set on the record.
        $DB->update_record('quiz', (object)['id'=>$quiz->id,'reviewattempt'=>$REVIEW_AFTER_ATTEMPT,'reviewcorrectness'=>$REVIEW_AFTER_ATTEMPT,
            'reviewmarks'=>$REVIEW_AFTER_ATTEMPT,'reviewspecificfeedback'=>0,'reviewgeneralfeedback'=>0,'reviewrightanswer'=>0,
            'reviewoverallfeedback'=>0]);
        foreach ($sec['quiz']['questions'] as $qname) {
            if (!isset($bank[$qname])) { throw new Exception("La pregunta $qname no está en el banco importado"); }
            quiz_add_quiz_question($bank[$qname], $quiz, 0, 1);
        }
        \mod_quiz\grade_calculator::create(\mod_quiz\quiz_settings::create($quiz->id))->recompute_quiz_sumgrades();
        echo "Cuestionario «{$sec['quiz']['name']}»: ".count($sec['quiz']['questions'])." preguntas\n";
    }
    $cat = $catid($sec['category']);
    if (!empty($sec['exercises'])) {
        $gi = new grade_item(['courseid'=>$cid,'categoryid'=>$cat,'itemname'=>$sec['exercises']['name'],'itemtype'=>'manual',
            'grademax'=>$sec['exercises']['max'],'grademin'=>0],false); $gi->insert();
    }
    foreach ($sec['graded_items'] as $nota) {
        $cm = $gen->create_module('assign', ['course'=>$cid,'section'=>$n,'name'=>$nota['name'],'grade'=>$nota['max'],
            'assignsubmission_file_enabled'=>1,'completion'=>2,'completionsubmit'=>1]);
        $gi = grade_item::fetch(['courseid'=>$cid,'itemtype'=>'mod','itemmodule'=>'assign','iteminstance'=>$cm->id]);
        $gi->set_parent($cat);
        // rúbrica
        $ctx = context_module::instance($cm->cmid);
        $gm = get_grading_manager($ctx,'mod_assign','submissions'); $gm->set_active_method('rubric'); $c = $gm->get_controller('rubric');
        $crit = []; $k = 1;
        foreach ($nota['criteria'] as $cr) {
            $p = $cr['points'];
            $crit['NEWID'.$k] = ['description'=>$cr['name'],'sortorder'=>$k,'levels'=>[
                'NEWID1'=>['definition'=>'No cumple','score'=>0],'NEWID2'=>['definition'=>'Parcial','score'=>round($p/2,3)],'NEWID3'=>['definition'=>'Cumple','score'=>$p]]];
            $k++;
        }
        $c->update_definition((object)['name'=>'Rúbrica '.$nota['name'],'description_editor'=>['text'=>'','format'=>FORMAT_HTML],
            'status'=>gradingform_controller::DEFINITION_STATUS_READY,'rubric'=>['criteria'=>$crit,'options'=>['sortlevelsasc'=>1,
            'lockzeropoints'=>1,'alwaysshowdefinition'=>1,'showdescriptionteacher'=>1,'showdescriptionstudent'=>1,'showscoreteacher'=>1,
            'showscorestudent'=>1,'enableremarks'=>1,'showremarksstudent'=>1]]]);
    }
}
// Los elementos de categoría puntúan por puntos: sin crédito extra ni pesos manuales.
foreach ($DB->get_records_select('grade_items','courseid=? AND itemtype=?',[$cid,'category']) as $r) {
    $gi = grade_item::fetch(['id'=>$r->id]); $gi->aggregationcoef = 0; $gi->update(); }
foreach ($DB->get_records('grade_categories',['courseid'=>$cid]) as $r) { $cg = grade_category::fetch(['id'=>$r->id]); $cg->aggregation = GRADE_AGGREGATE_SUM; $cg->update(); }
$DB->set_field('grade_items','needsupdate',1,['courseid'=>$cid]); grade_regrade_final_grades($cid);
$ci = grade_item::fetch_course_item($cid);
echo "CURSO $cid creado: máximo de nota ".round($ci->grademax,2)." (esperado {$spec['total_points']})\n";
file_put_contents('/tmp/courseid', $cid);
