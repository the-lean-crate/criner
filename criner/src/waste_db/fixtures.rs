//! Builders shared by the tests of the sibling modules.

use crate::model::db_dump;
use std::time::SystemTime;

pub(super) fn version(semver: &str, is_yanked: bool, downloads_last_30_days: Option<u32>) -> db_dump::CrateVersion {
    db_dump::CrateVersion {
        crate_size: Some(1000),
        created_at: SystemTime::UNIX_EPOCH,
        updated_at: SystemTime::UNIX_EPOCH,
        downloads: 0,
        features: Vec::new(),
        license: String::new(),
        semver: semver.into(),
        published_by: None,
        is_yanked,
        downloads_last_30_days,
        downloads_last_90_days: downloads_last_30_days,
    }
}

pub(super) fn krate(name: &str, versions: Vec<db_dump::CrateVersion>) -> db_dump::Crate {
    db_dump::Crate {
        name: name.into(),
        stored_at: SystemTime::UNIX_EPOCH,
        created_at: SystemTime::UNIX_EPOCH,
        updated_at: SystemTime::UNIX_EPOCH,
        description: None,
        documentation: None,
        downloads: 0,
        homepage: None,
        readme: None,
        repository: None,
        versions,
        keywords: Vec::new(),
        categories: Vec::new(),
        created_by: None,
        owners: Vec::new(),
    }
}

/// A `.crate` with 81 bytes in 3 files, 23 of them in `tests/slow.rs` that a user would not need.
pub(super) fn package() -> Vec<u8> {
    let files = [
        ("Cargo.toml", "[package]\nname = \"foo\"\nversion = \"1.0.0\"\n"),
        ("src/lib.rs", "pub fn used() {}\n"),
        ("tests/slow.rs", "// only for the author\n"),
    ];
    let mut archive = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast()));
    for (path, content) in files {
        let mut header = tar::Header::new_gnu();
        header.set_size(content.len() as u64);
        header.set_mode(0o644);
        archive
            .append_data(&mut header, format!("foo-1.0.0/{path}"), content.as_bytes())
            .unwrap();
    }
    archive.into_inner().unwrap().finish().unwrap()
}
