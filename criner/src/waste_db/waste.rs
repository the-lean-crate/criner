use crate::Result;
use criner_waste_report::{CargoConfig, MANIFEST, Report, TarHeader, TarPackage, tar_path_to_utf8_str};
use std::io::{BufReader, Read, Seek};

/// How much of a source file is kept: enough to find what it includes.
const MAX_SOURCE_BYTES: u64 = 128 * 1024;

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
/// the manifest, the build script, lib and bins, and anything in `src/bin`.
fn exploded_crate(mut crate_file: impl Read + Seek) -> Result<TarPackage> {
    // which files are the build script, lib and bins is only known from the manifest
    let mut config = CargoConfig::default();
    for entry in tar::Archive::new(flate2::read::GzDecoder::new(BufReader::new(&mut crate_file))).entries()? {
        let mut entry = entry?;
        if tar_path_to_utf8_str(&entry.path_bytes()) == MANIFEST {
            let mut manifest = String::new();
            entry.read_to_string(&mut manifest)?;
            config = CargoConfig::from(manifest.as_str());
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
        if config.needs_content(path) {
            selected_entries.push((header.clone(), content_of(&mut entry, path, header.size)?));
        }
        entries_meta_data.push(header);
    }

    Ok(TarPackage {
        entries_meta_data,
        entries: selected_entries,
    })
}

/// All of the manifest, of a source file as much as is needed to find what it includes.
fn content_of(file: &mut impl Read, path: &str, size: u64) -> Result<Vec<u8>> {
    let limit = if path == MANIFEST { u64::MAX } else { MAX_SOURCE_BYTES };
    if size > limit {
        tracing::warn!("{path} is {size} bytes, only its first {limit} are read");
    }
    let mut content = Vec::new();
    file.take(limit).read_to_end(&mut content)?;
    Ok(content)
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
