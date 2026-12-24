//! The `.pptx` of approved notes: a title slide, then one slide per section that has bullets.
//! The speaker notes of each slide hold the section text and its sources.

use moodle_craft_domain::Notes;

use crate::docx::zip_bytes;
use crate::mbz::xml::escape;

const NS: &str = "xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\"";
const HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>";
const GROUP: &str = "<p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>";
const CLR_MAP: &str = "<p:clrMap bg1=\"lt1\" tx1=\"dk1\" bg2=\"lt2\" tx2=\"dk2\" accent1=\"accent1\" accent2=\"accent2\" accent3=\"accent3\" accent4=\"accent4\" accent5=\"accent5\" accent6=\"accent6\" hlink=\"hlink\" folHlink=\"folHlink\"/>";
const OVERRIDE_CLR: &str = "<p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const CT: &str = "application/vnd.openxmlformats-officedocument";

fn rels(items: &[(&str, &str, &str)]) -> String {
    let each: String = items.iter().map(|(id, kind, target)| format!("<Relationship Id=\"{id}\" Type=\"{REL}/{kind}\" Target=\"{target}\"/>")).collect();
    format!("{HEAD}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{each}</Relationships>")
}

fn paragraph(text: &str, plain: bool) -> String {
    let ppr = if plain { "<a:pPr marL=\"0\" indent=\"0\"><a:buNone/></a:pPr>" } else { "" };
    format!("<a:p>{ppr}<a:r><a:rPr lang=\"es-ES\"/><a:t>{}</a:t></a:r></a:p>", escape(text))
}

fn placeholder(id: u32, name: &str, ph: &str, paragraphs: &str) -> String {
    format!("<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"{name}\"/><p:cNvSpPr><a:spLocks noGrp=\"1\"/></p:cNvSpPr><p:nvPr><p:ph {ph}/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:lstStyle/>{paragraphs}</p:txBody></p:sp>")
}

fn slide(title: &str, lines: &[String], plain: bool) -> String {
    let body: String = lines.iter().map(|l| paragraph(l, plain)).collect();
    format!("{HEAD}<p:sld {NS}><p:cSld><p:spTree>{GROUP}{}{}</p:spTree></p:cSld>{OVERRIDE_CLR}</p:sld>", placeholder(2, "Title", "type=\"title\"", &paragraph(title, false)), placeholder(3, "Content", "idx=\"1\"", &body))
}

fn notes_slide(lines: &[String]) -> String {
    let body: String = lines.iter().map(|l| paragraph(l, false)).collect();
    let image = "<p:sp><p:nvSpPr><p:cNvPr id=\"2\" name=\"Slide image\"/><p:cNvSpPr><a:spLocks noGrp=\"1\" noRot=\"1\" noChangeAspect=\"1\"/></p:cNvSpPr><p:nvPr><p:ph type=\"sldImg\"/></p:nvPr></p:nvSpPr><p:spPr/></p:sp>";
    format!("{HEAD}<p:notes {NS}><p:cSld><p:spTree>{GROUP}{image}{}</p:spTree></p:cSld>{OVERRIDE_CLR}</p:notes>", placeholder(3, "Notes", "type=\"body\" idx=\"1\"", &body))
}

fn theme(name: &str) -> String {
    let line = "<a:ln w=\"9525\"><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill></a:ln>";
    let fill = "<a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill>";
    let colors: String = ["accent1:2E75B6", "accent2:C55A11", "accent3:548235", "accent4:BF9000", "accent5:7030A0", "accent6:2F5496"].iter().map(|c| c.split_once(':').map_or_else(String::new, |(n, v)| format!("<a:{n}><a:srgbClr val=\"{v}\"/></a:{n}>"))).collect();
    format!("{HEAD}<a:theme xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" name=\"{name}\"><a:themeElements><a:clrScheme name=\"{name}\"><a:dk1><a:srgbClr val=\"000000\"/></a:dk1><a:lt1><a:srgbClr val=\"FFFFFF\"/></a:lt1><a:dk2><a:srgbClr val=\"1F3864\"/></a:dk2><a:lt2><a:srgbClr val=\"F2F2F2\"/></a:lt2>{colors}<a:hlink><a:srgbClr val=\"0563C1\"/></a:hlink><a:folHlink><a:srgbClr val=\"954F72\"/></a:folHlink></a:clrScheme><a:fontScheme name=\"{name}\"><a:majorFont><a:latin typeface=\"Calibri\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/></a:majorFont><a:minorFont><a:latin typeface=\"Calibri\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/></a:minorFont></a:fontScheme><a:fmtScheme name=\"{name}\"><a:fillStyleLst>{fill}{fill}{fill}</a:fillStyleLst><a:lnStyleLst>{line}{line}{line}</a:lnStyleLst><a:effectStyleLst><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle></a:effectStyleLst><a:bgFillStyleLst>{fill}{fill}{fill}</a:bgFillStyleLst></a:fmtScheme></a:themeElements></a:theme>")
}

fn master() -> String {
    let shape = |id: u32, name: &str, ph: &str, y: u32, h: u32| format!("<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"{name}\"/><p:cNvSpPr><a:spLocks noGrp=\"1\"/></p:cNvSpPr><p:nvPr><p:ph {ph}/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x=\"609600\" y=\"{y}\"/><a:ext cx=\"10972800\" cy=\"{h}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:endParaRPr lang=\"es-ES\"/></a:p></p:txBody></p:sp>");
    format!("{HEAD}<p:sldMaster {NS}><p:cSld><p:spTree>{GROUP}{}{}</p:spTree></p:cSld>{CLR_MAP}<p:sldLayoutIdLst><p:sldLayoutId id=\"2147483649\" r:id=\"rId1\"/></p:sldLayoutIdLst><p:txStyles><p:titleStyle><a:lvl1pPr><a:defRPr sz=\"3600\" b=\"1\"/></a:lvl1pPr></p:titleStyle><p:bodyStyle><a:lvl1pPr marL=\"342900\" indent=\"-342900\"><a:spcBef><a:spcPts val=\"900\"/></a:spcBef><a:buChar char=\"•\"/><a:defRPr sz=\"2800\"/></a:lvl1pPr></p:bodyStyle><p:otherStyle><a:lvl1pPr><a:defRPr sz=\"1800\"/></a:lvl1pPr></p:otherStyle></p:txStyles></p:sldMaster>", shape(2, "Title", "type=\"title\"", 365125, 1325563), shape(3, "Content", "type=\"body\" idx=\"1\"", 1825625, 4351338))
}

fn layout() -> String {
    let ph = |id: u32, name: &str, ph: &str| format!("<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"{name}\"/><p:cNvSpPr><a:spLocks noGrp=\"1\"/></p:cNvSpPr><p:nvPr><p:ph {ph}/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:endParaRPr lang=\"es-ES\"/></a:p></p:txBody></p:sp>");
    format!("{HEAD}<p:sldLayout {NS} type=\"obj\" preserve=\"1\"><p:cSld name=\"Title and content\"><p:spTree>{GROUP}{}{}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>", ph(2, "Title", "type=\"title\""), ph(3, "Content", "idx=\"1\""))
}

fn notes_master() -> String {
    let image = "<p:sp><p:nvSpPr><p:cNvPr id=\"2\" name=\"Slide image\"/><p:cNvSpPr><a:spLocks noGrp=\"1\" noRot=\"1\" noChangeAspect=\"1\"/></p:cNvSpPr><p:nvPr><p:ph type=\"sldImg\" idx=\"2\"/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x=\"685800\" y=\"1143000\"/><a:ext cx=\"5486400\" cy=\"3086100\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr></p:sp>";
    let text = "<p:sp><p:nvSpPr><p:cNvPr id=\"3\" name=\"Notes\"/><p:cNvSpPr><a:spLocks noGrp=\"1\"/></p:cNvSpPr><p:nvPr><p:ph type=\"body\" sz=\"quarter\" idx=\"3\"/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x=\"685800\" y=\"4400550\"/><a:ext cx=\"5486400\" cy=\"3600450\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:endParaRPr lang=\"es-ES\"/></a:p></p:txBody></p:sp>";
    format!("{HEAD}<p:notesMaster {NS}><p:cSld><p:bg><p:bgRef idx=\"1001\"><a:schemeClr val=\"bg1\"/></p:bgRef></p:bg><p:spTree>{GROUP}{image}{text}</p:spTree></p:cSld>{CLR_MAP}<p:notesStyle><a:lvl1pPr><a:defRPr sz=\"1200\"/></a:lvl1pPr></p:notesStyle></p:notesMaster>")
}

/// The slides of approved notes, or `None` when no section has bullets.
pub fn notes_pptx(notes: &Notes, approver: &str, date: &str) -> Option<Vec<u8>> {
    // (title, bullets, speaker notes)
    let mut slides: Vec<(String, Vec<String>, Vec<String>)> = vec![(notes.title.clone(), vec![format!("Revisado por {approver}, {date}.")], vec![])];
    for (i, s) in notes.sections.iter().enumerate().filter(|(_, s)| !s.bullets.is_empty()) {
        let mut spoken: Vec<String> = s.body.split("\n\n").map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect();
        spoken.push(crate::docx::cite_line(notes, i));
        slides.push((s.heading.clone(), s.bullets.clone(), spoken));
    }
    if slides.len() == 1 {
        return None;
    }
    let mut types = format!("<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/ppt/presentation.xml\" ContentType=\"{CT}.presentationml.presentation.main+xml\"/><Override PartName=\"/ppt/slideMasters/slideMaster1.xml\" ContentType=\"{CT}.presentationml.slideMaster+xml\"/><Override PartName=\"/ppt/slideLayouts/slideLayout1.xml\" ContentType=\"{CT}.presentationml.slideLayout+xml\"/><Override PartName=\"/ppt/notesMasters/notesMaster1.xml\" ContentType=\"{CT}.presentationml.notesMaster+xml\"/><Override PartName=\"/ppt/theme/theme1.xml\" ContentType=\"{CT}.theme+xml\"/><Override PartName=\"/ppt/theme/theme2.xml\" ContentType=\"{CT}.theme+xml\"/>");
    let mut presentation_rels = vec![("rId1".to_string(), "slideMaster", "slideMasters/slideMaster1.xml".to_string()), ("rId2".to_string(), "notesMaster", "notesMasters/notesMaster1.xml".to_string())];
    let mut ids = String::new();
    let mut files: Vec<(String, String)> = Vec::new();
    for (i, (title, bullets, spoken)) in slides.iter().enumerate() {
        let k = i + 1;
        types += &format!("<Override PartName=\"/ppt/slides/slide{k}.xml\" ContentType=\"{CT}.presentationml.slide+xml\"/><Override PartName=\"/ppt/notesSlides/notesSlide{k}.xml\" ContentType=\"{CT}.presentationml.notesSlide+xml\"/>");
        presentation_rels.push((format!("rId{}", k + 2), "slide", format!("slides/slide{k}.xml")));
        ids += &format!("<p:sldId id=\"{}\" r:id=\"rId{}\"/>", 255 + k, k + 2);
        files.push((format!("ppt/slides/slide{k}.xml"), slide(title, bullets, i == 0)));
        files.push((format!("ppt/slides/_rels/slide{k}.xml.rels"), rels(&[("rId1", "slideLayout", "../slideLayouts/slideLayout1.xml"), ("rId2", "notesSlide", &format!("../notesSlides/notesSlide{k}.xml"))])));
        files.push((format!("ppt/notesSlides/notesSlide{k}.xml"), notes_slide(spoken)));
        files.push((format!("ppt/notesSlides/_rels/notesSlide{k}.xml.rels"), rels(&[("rId1", "notesMaster", "../notesMasters/notesMaster1.xml"), ("rId2", "slide", &format!("../slides/slide{k}.xml"))])));
    }
    let prels: Vec<(&str, &str, &str)> = presentation_rels.iter().map(|(a, b, c)| (a.as_str(), *b, c.as_str())).collect();
    let presentation = format!("{HEAD}<p:presentation {NS}><p:sldMasterIdLst><p:sldMasterId id=\"2147483648\" r:id=\"rId1\"/></p:sldMasterIdLst><p:notesMasterIdLst><p:notesMasterId r:id=\"rId2\"/></p:notesMasterIdLst><p:sldIdLst>{ids}</p:sldIdLst><p:sldSz cx=\"12192000\" cy=\"6858000\"/><p:notesSz cx=\"6858000\" cy=\"9144000\"/></p:presentation>");
    let mut all = vec![
        ("[Content_Types].xml".to_string(), format!("{HEAD}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">{types}</Types>")),
        ("_rels/.rels".to_string(), rels(&[("rId1", "officeDocument", "ppt/presentation.xml")])),
        ("ppt/presentation.xml".to_string(), presentation),
        ("ppt/_rels/presentation.xml.rels".to_string(), rels(&prels)),
        ("ppt/slideMasters/slideMaster1.xml".to_string(), master()),
        ("ppt/slideMasters/_rels/slideMaster1.xml.rels".to_string(), rels(&[("rId1", "slideLayout", "../slideLayouts/slideLayout1.xml"), ("rId2", "theme", "../theme/theme1.xml")])),
        ("ppt/slideLayouts/slideLayout1.xml".to_string(), layout()),
        ("ppt/slideLayouts/_rels/slideLayout1.xml.rels".to_string(), rels(&[("rId1", "slideMaster", "../slideMasters/slideMaster1.xml")])),
        ("ppt/notesMasters/notesMaster1.xml".to_string(), notes_master()),
        ("ppt/notesMasters/_rels/notesMaster1.xml.rels".to_string(), rels(&[("rId1", "theme", "../theme/theme2.xml")])),
        ("ppt/theme/theme1.xml".to_string(), theme("Slides")),
        ("ppt/theme/theme2.xml".to_string(), theme("Notes")),
    ];
    all.extend(files);
    Some(zip_bytes(all.iter().map(|(n, c)| (n.as_str(), c.clone()))))
}
