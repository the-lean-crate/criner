use crate::Result;
use criner_waste_report::{CargoConfig, Report, TarHeader, TarPackage, tar_path_to_utf8_str};
use std::io::{BufReader, Read, Seek};
use std::sync::LazyLock;

/// Cargo reads these two files, and the waste report needs all of them.
const MANIFEST: &str = "Cargo.toml";
const LOCK_FILE: &str = "Cargo.lock";

/// How much of a source file is kept: enough to find what it includes.
const MAX_STORED_FILE_BYTES: u64 = 128 * 1024;

/// Where cargo finds a package's extra binaries when the manifest doesn't say.
const STANDARD_BIN_PATH: &str = "src/bin/*.rs";
static BIN_PATH: LazyLock<globset::GlobMatcher> = LazyLock::new(|| {
    globset::Glob::new(STANDARD_BIN_PATH)
        .expect("valid statically known glob")
        .compile_matcher()
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Waste {
    pub(super) total_bytes: u64,
    pub(super) total_files: u64,
    pub(super) waste_bytes: u64,
    pub(super) wasted_files: u64,
}

pub(super) fn waste_of_crate_file(name: &str, version: &str, crate_file: Vec<u8>) -> Result<Waste> {
    let package = exploded_crate(std::io::Cursor::new(crate_file))?;
    Ok(waste_of(name, version, package))
}

/// All entries of a `.crate` and the contents of the ones the waste report needs to read:
/// the manifest and lock file, the build script, lib and bins, and anything in `src/bin`.
fn exploded_crate(mut crate_file: impl Read + Seek) -> Result<TarPackage> {
    // which files are the build script, lib and bins is only known from the manifest
    let mut paths_to_store = vec![MANIFEST.to_string(), LOCK_FILE.into()];
    for entry in tar::Archive::new(flate2::read::GzDecoder::new(BufReader::new(&mut crate_file))).entries()? {
        let mut entry = entry?;
        if tar_path_to_utf8_str(&entry.path_bytes()) == MANIFEST {
            let mut manifest = String::new();
            entry.read_to_string(&mut manifest)?;
            let config = CargoConfig::from(manifest.as_str());
            paths_to_store.push(config.actual_or_expected_build_script_path().to_owned());
            paths_to_store.push(config.lib_path().to_owned());
            paths_to_store.extend(config.bin_paths().into_iter().map(str::to_owned));
            break;
        }
    }

    crate_file.seek(std::io::SeekFrom::Start(0))?;
    let mut entries_meta_data = Vec::new();
    let mut selected_entries = Vec::new();
    for entry in tar::Archive::new(flate2::read::GzDecoder::new(BufReader::new(crate_file))).entries()? {
        let mut entry = entry?;
        let header = TarHeader {
            path: entry.path_bytes().to_vec(),
            size: entry.header().size()?,
            entry_type: entry.header().entry_type().as_byte(),
        };
        let path = tar_path_to_utf8_str(&header.path);
        if paths_to_store.iter().any(|p| p == path) || BIN_PATH.is_match(path) {
            let limit = match path {
                MANIFEST | LOCK_FILE => u64::MAX,
                _ => MAX_STORED_FILE_BYTES,
            };
            let mut content = Vec::new();
            entry.by_ref().take(limit).read_to_end(&mut content)?;
            selected_entries.push((header.clone(), content));
        }
        entries_meta_data.push(header);
    }

    Ok(TarPackage {
        entries_meta_data,
        entries: selected_entries,
    })
}

fn waste_of(name: &str, version: &str, package: TarPackage) -> Waste {
    match Report::from_package(name, version, package) {
        Report::Version {
            total_size_in_bytes,
            total_files,
            wasted_files,
            ..
        } => Waste {
            total_bytes: total_size_in_bytes,
            total_files,
            waste_bytes: wasted_files.iter().map(|(_, size)| size).sum(),
            wasted_files: wasted_files.len() as u64,
        },
        _ => unreachable!("a package always yields a version report"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::waste_db::fixtures::package;

    #[test]
    fn a_crate_file_is_measured_by_what_a_user_would_not_need() {
        assert_eq!(
            waste_of_crate_file("foo", "1.0.0", package()).unwrap(),
            Waste {
                total_bytes: 81,
                total_files: 3,
                waste_bytes: 23,
                wasted_files: 1
            }
        );
    }

    #[test]
    fn bytes_that_are_no_crate_file_are_an_error() {
        assert!(waste_of_crate_file("foo", "1.0.0", b"not a crate".to_vec()).is_err());
    }
}
