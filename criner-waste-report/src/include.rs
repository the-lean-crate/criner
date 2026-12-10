use crate::glob;
use crate::{Patterns, TarHeader, result};
use ignore::gitignore::Gitignore;

fn includes(matcher: &Gitignore, path: &str) -> bool {
    matcher.matched_path_or_any_parents(path, false).is_ignore()
}

pub(crate) struct ResolvedInclude {
    pub(crate) patterns: Patterns,
    pub(crate) waste: Vec<TarHeader>,
}

pub(crate) fn resolve(include: Patterns, crate_entries: Vec<TarHeader>) -> ResolvedInclude {
    let matcher = glob::include_matcher(&include);
    let decoded_paths: Vec<&str> = crate_entries
        .iter()
        .map(|entry| result::tar_path_to_utf8_str(&entry.path))
        .collect();
    let included_before_reorder: Vec<bool> = decoded_paths.iter().map(|path| includes(&matcher, path)).collect();

    // A multi-file pattern whose matches were all negated was likely negated on purpose
    let matches_exactly_one_excluded_file = |pattern: &str| {
        pattern.strip_prefix('!').is_none() && {
            glob::matcher(pattern).is_some_and(|glob| {
                let mut matched = decoded_paths
                    .iter()
                    .zip(&included_before_reorder)
                    .filter(|(path, _)| glob.is_match(path));
                matches!((matched.next(), matched.next()), (Some((_, false)), None))
            })
        }
    };
    // for conflicts, last pattern wins, so negations should be last
    let (kept, moved_last): (Vec<_>, Vec<_>) = include
        .into_iter()
        .partition(|pattern| !matches_exactly_one_excluded_file(pattern));
    let patterns: Patterns = kept.into_iter().chain(moved_last).collect();

    let matcher = glob::include_matcher(&patterns);
    let waste = crate_entries
        .into_iter()
        .filter(|entry| {
            let path = result::tar_path_to_utf8_str(&entry.path);
            !cargo_always_packages(path) && !includes(&matcher, path)
        })
        .collect();

    ResolvedInclude { patterns, waste }
}

fn cargo_always_packages(path: &str) -> bool {
    matches!(
        path,
        "Cargo.toml" | "Cargo.toml.orig" | "Cargo.lock" | ".cargo_vcs_info.json"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(path: &str) -> TarHeader {
        TarHeader {
            path: path.as_bytes().to_vec(),
            size: 10,
            entry_type: b'0',
        }
    }

    // from gpui-ce-fonts; `z-w` is a reversed range
    const FONT: &str = "fonts/SourceSerif4[opsz-wght].ttf";

    fn waste_for(include: Vec<String>) -> Vec<String> {
        let resolved = resolve(
            include,
            vec![entry(&format!("c-1.0.0/{FONT}")), entry("c-1.0.0/fonts/other.ttf")],
        );
        resolved
            .waste
            .iter()
            .map(|e| String::from_utf8(e.path.clone()).expect("utf8"))
            .collect()
    }

    #[test]
    fn an_escaped_path_include_keeps_that_exact_file() {
        assert_eq!(waste_for(vec![glob::escape(FONT)]), vec!["c-1.0.0/fonts/other.ttf"]);
    }

    #[test]
    fn an_invalid_include_is_ignored_while_valid_ones_still_apply() {
        let waste = waste_for(vec![FONT.into(), "fonts/other.ttf".into()]);
        assert_eq!(waste, vec![format!("c-1.0.0/{FONT}")]);
    }
}
