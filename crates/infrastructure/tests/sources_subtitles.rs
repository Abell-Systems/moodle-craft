use moodle_craft_application::SourceReader;
use moodle_craft_infrastructure::FileSources;

fn read(name: &str, text: &str) -> Vec<(String, String)> {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(name), text).unwrap();
    FileSources { base: dir.path().into() }.read(name).unwrap()
}

#[test]
fn should_group_the_cues_of_a_srt_by_minute() {
    let srt = "1\n00:00:05,000 --> 00:00:08,000\nHola a todos.\n\n2\n00:00:30,500 --> 00:00:33,000\nHoy vemos la oferta.\n\n3\n00:02:10,000 --> 00:02:12,000\nLa demanda cae <i>si sube</i> el precio.\n";
    assert_eq!(read("clase.srt", srt), [("m0".to_string(), "Hola a todos. Hoy vemos la oferta.".to_string()), ("m2".to_string(), "La demanda cae si sube el precio.".to_string())]);
}

#[test]
fn should_read_a_vtt_with_header_identifiers_and_hours() {
    let vtt = "WEBVTT\n\nintro\n00:01.000 --> 00:04.000\n<v Ana>Buenos días\n\n01:05:00.000 --> 01:05:04.000\nCierre\n";
    assert_eq!(read("clase.vtt", vtt), [("m0".to_string(), "Buenos días".to_string()), ("m65".to_string(), "Cierre".to_string())]);
}

#[test]
fn should_give_nothing_when_a_subtitle_file_has_no_cues() {
    assert!(read("vacio.srt", "").is_empty());
}
