use crate::{Report, TarHeader, TarPackage};

// from gpui-ce-fonts: variable fonts carry their axes in the file name
const FONT: &str = "fonts/source-serif-4/SourceSerif4[opsz-wght].ttf";

fn header(path: &str, size: u64) -> TarHeader {
    TarHeader {
        path: format!("gpui-ce-fonts-1.0.0/{path}").into_bytes(),
        size,
        entry_type: b'0',
    }
}

fn package(cargo_toml_extra: &str) -> TarPackage {
    let manifest = format!("[package]\nname = \"gpui-ce-fonts\"\nversion = \"1.0.0\"\n{cargo_toml_extra}");
    let lib_rs = format!("pub static FONT: &[u8] = include_bytes!(\"../{FONT}\");\n");
    let cargo_toml = header("Cargo.toml", manifest.len() as u64);
    let lib = header("src/lib.rs", lib_rs.len() as u64);
    TarPackage {
        entries_meta_data: vec![
            cargo_toml.clone(),
            lib.clone(),
            header(FONT, 400_000),
            header("fonts/other.ttf", 300_000),
        ],
        entries: vec![(cargo_toml, manifest.into_bytes()), (lib, lib_rs.into_bytes())],
    }
}

fn wasted(report: &Report) -> Vec<String> {
    match report {
        Report::Version { wasted_files, .. } => wasted_files.iter().map(|(path, _)| path.clone()).collect(),
        _ => unreachable!("a package always yields a version report"),
    }
}

#[test]
fn a_font_with_brackets_in_its_name_that_is_include_bytes_d_is_not_waste() {
    let report = Report::from_package("gpui-ce-fonts", "1.0.0", package(""));
    assert_eq!(wasted(&report), vec!["fonts/other.ttf".to_string()]);
}

#[test]
fn the_same_holds_when_the_manifest_only_excludes() {
    let report = Report::from_package("gpui-ce-fonts", "1.0.0", package("exclude = [\"fonts/other.ttf\"]\n"));
    assert!(!wasted(&report).contains(&FONT.to_string()));
}

#[test]
fn an_escaped_include_of_the_font_is_accepted() {
    let include = format!("include = [\"src/**\", \"{}\"]\n", globset::escape(FONT));
    let report = Report::from_package("gpui-ce-fonts", "1.0.0", package(&include));
    assert!(!wasted(&report).contains(&FONT.to_string()));
}
