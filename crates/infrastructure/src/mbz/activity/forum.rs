use super::{write_common, Activity, GRADING, ModuleFlags};
use crate::mbz::{course::TIME, package::Package, xml};

/// The announcements forum every course has.
pub fn write_forum(package: &mut Package, activity: &Activity, instance: u32, context: u32) {
    write_common(package, activity, &ModuleFlags { version: 2025100602, empty_idnumber: false, visible: true, show_description: false, completion: 0 }, None);
    package.add(&format!("{}/grading.xml", activity.dir()), GRADING.to_string());
    package.add(
        &format!("{}/forum.xml", activity.dir()),
        format!(
            "{header}<activity id=\"{instance}\" moduleid=\"{cmid}\" modulename=\"forum\" contextid=\"{context}\">
  <forum id=\"{instance}\">
    <type>news</type>
    <name>{title}</name>
    <intro>Avisos y novedades generales</intro>
    <introformat>1</introformat>
    <duedate>0</duedate>
    <cutoffdate>0</cutoffdate>
    <assessed>0</assessed>
    <assesstimestart>0</assesstimestart>
    <assesstimefinish>0</assesstimefinish>
    <scale>0</scale>
    <maxbytes>512000</maxbytes>
    <maxattachments>1</maxattachments>
    <forcesubscribe>1</forcesubscribe>
    <trackingtype>1</trackingtype>
    <rsstype>0</rsstype>
    <rssarticles>0</rssarticles>
    <timemodified>{TIME}</timemodified>
    <warnafter>0</warnafter>
    <blockafter>0</blockafter>
    <blockperiod>0</blockperiod>
    <completiondiscussions>0</completiondiscussions>
    <completionreplies>0</completionreplies>
    <completionposts>0</completionposts>
    <displaywordcount>0</displaywordcount>
    <lockdiscussionafter>0</lockdiscussionafter>
    <grade_forum>0</grade_forum>
    <discussions>
    </discussions>
    <subscriptions>
    </subscriptions>
    <digests>
    </digests>
    <readposts>
    </readposts>
    <trackedprefs>
    </trackedprefs>
    <poststags>
    </poststags>
    <grades>
    </grades>
  </forum>
</activity>",
            header = xml::HEADER,
            cmid = activity.cmid,
            title = xml::escape(&activity.title),
        ),
    );
}
