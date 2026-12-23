//! The files a course carries (documents shown to the students): `files.xml` and the blobs under `files/`.

use sha1::{Digest, Sha1};

use super::{course::TIME, xml};

pub struct StoredFile {
    pub id: u32,
    /// The context of the activity the file belongs to.
    pub context: u32,
    pub name: String,
    pub bytes: Vec<u8>,
}

impl StoredFile {
    pub fn hash(&self) -> String {
        Sha1::digest(&self.bytes).iter().map(|b| format!("{b:02x}")).collect()
    }

    /// Where the blob sits in the package: `files/<first two hex digits>/<hash>`.
    pub fn blob_path(&self) -> String {
        let hash = self.hash();
        format!("files/{}/{hash}", &hash[..2])
    }
}

fn mimetype(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or_default().to_lowercase().as_str() {
        "pdf" => "application/pdf",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "md" => "text/markdown",
        "txt" => "text/plain",
        "srt" => "application/x-subrip",
        "vtt" => "text/vtt",
        _ => "application/octet-stream",
    }
}

pub fn files_xml(files: &[StoredFile]) -> String {
    let n = xml::NULL;
    let mut out = format!("{}<files>\n", xml::HEADER);
    for f in files {
        let name = xml::escape(&f.name);
        out += &format!(
            "  <file id=\"{id}\" contenthash=\"{hash}\">
    <contextid>{context}</contextid>
    <component>mod_resource</component>
    <filearea>content</filearea>
    <itemid>0</itemid>
    <filepath>/</filepath>
    <filename>{name}</filename>
    <userid>{n}</userid>
    <filesize>{size}</filesize>
    <mimetype>{mime}</mimetype>
    <status>0</status>
    <timecreated>{TIME}</timecreated>
    <timemodified>{TIME}</timemodified>
    <source>{name}</source>
    <author>{n}</author>
    <license>{n}</license>
    <sortorder>1</sortorder>
    <repositorytype>{n}</repositorytype>
    <repositoryid>{n}</repositoryid>
    <reference>{n}</reference>
  </file>
",
            id = f.id,
            hash = f.hash(),
            context = f.context,
            size = f.bytes.len(),
            mime = mimetype(&f.name),
        );
    }
    out + "</files>"
}
