<?php
// Crea el curso de la microcredencial en una instancia de Moodle from build/course.json.
// Uso (dentro del contenedor): php build_course.php /path/course.json
// Solo para instancias PROPIAS (administrador). No se usa contra la instancia de la university.
define('CLI_SCRIPT', true);
require('/var/www/html/config.php');
require_once($CFG->libdir.'/testing/generator/lib.php');
require_once($CFG->libdir.'/gradelib.php');
require_once($CFG->dirroot.'/course/lib.php');
require_once($CFG->dirroot.'/grade/grading/lib.php');
\core\session\manager::set_user(get_admin());
$spec = json_decode(file_get_contents($argv[1]), true);
$gen = new testing_data_generator();
$course = create_course((object)['fullname'=>$spec['name'],'shortname'=>$spec['short_name'].'-'.date('ymdHi'),'category'=>1,
    'format'=>'topics','numsections'=>count($spec['sections']),'enablecompletion'=>1]);
$cid = $course->id;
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
