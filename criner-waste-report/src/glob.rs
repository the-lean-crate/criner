//! All glob handling lives here. Escape file paths before using them as patterns
//! (`Font[opsz-wght].ttf` is a reversed range otherwise). Invalid patterns are warned about and skipped.

use ignore::gitignore::{Gitignore, GitignoreBuilder};

pub(crate) use globset::escape;

/// `None` (with a warning) for a pattern that isn't a valid glob.
pub(crate) fn make_glob(pattern: &str) -> Option<globset::Glob> {
    let glob = globset::GlobBuilder::new(pattern)
        .literal_separator(false)
        .case_insensitive(false)
        .backslash_escape(true) // most paths in crates.io are forward slashes, there are only 214 or so with backslashes
        .build();
    match glob {
        Ok(glob) => Some(glob),
        Err(err) => {
            log::warn!("ignoring invalid glob pattern {pattern:?}: {err}");
            None
        }
    }
}

pub(crate) fn matcher(pattern: &str) -> Option<globset::GlobMatcher> {
    make_glob(pattern).map(|glob| glob.compile_matcher())
}

/// For our own constant patterns, which are valid by construction.
pub(crate) fn standard(pattern: &str) -> globset::Glob {
    make_glob(pattern).expect("standard patterns are valid globs")
}

pub fn globset_from_patterns(patterns: impl IntoIterator<Item = impl AsRef<str>>) -> globset::GlobSet {
    let mut builder = globset::GlobSetBuilder::new();
    for pattern in patterns.into_iter() {
        if let Some(glob) = make_glob(pattern.as_ref()) {
            builder.add(glob);
        }
    }
    builder.build().expect("multiple globs to always fit into a globset")
}

pub fn globset_from_globs_and_patterns(
    globs: &[globset::Glob],
    patterns: impl IntoIterator<Item = impl AsRef<str>>,
) -> globset::GlobSet {
    let mut builder = globset::GlobSetBuilder::new();
    for glob in globs.iter() {
        builder.add(glob.clone());
    }
    for pattern in patterns.into_iter() {
        if let Some(glob) = make_glob(pattern.as_ref()) {
            builder.add(glob);
        }
    }
    builder.build().expect("multiple globs to always fit into a globset")
}

/// Gitignore-semantics matcher for an `include` list, like cargo's.
pub(crate) fn include_matcher(patterns: &[String]) -> Gitignore {
    let mut builder = GitignoreBuilder::new("");
    for pattern in patterns {
        if let Err(err) = builder.add_line(None, pattern) {
            log::warn!("ignoring invalid include pattern {pattern:?}: {err}");
        }
    }
    builder.build().unwrap_or_else(|_| Gitignore::empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_valid_pattern_still_globs() {
        let glob = matcher("src/**/*.rs").unwrap();
        assert!(glob.is_match("src/a/b.rs"));
        assert!(!glob.is_match("src/a/b.txt"));
    }

    struct Capture(std::sync::Mutex<Vec<String>>);
    impl log::Log for Capture {
        fn enabled(&self, _: &log::Metadata) -> bool {
            true
        }
        fn log(&self, record: &log::Record) {
            self.0
                .lock()
                .unwrap()
                .push(format!("{}: {}", record.level(), record.args()));
        }
        fn flush(&self) {}
    }

    #[test]
    fn an_invalid_pattern_is_warned_about() {
        static CAPTURE: Capture = Capture(std::sync::Mutex::new(Vec::new()));
        log::set_logger(&CAPTURE).expect("only this test installs a logger");
        log::set_max_level(log::LevelFilter::Warn);

        assert!(make_glob("fonts/SourceSerif4[opsz-wght].ttf").is_none());

        // other tests warn too, so look for ours instead of counting
        let logged = CAPTURE.0.lock().unwrap();
        assert!(
            logged
                .iter()
                .any(|l| l.starts_with("WARN: ignoring invalid glob pattern")
                    && l.contains("SourceSerif4[opsz-wght].ttf")),
            "{logged:?}"
        );
    }

    #[test]
    fn an_invalid_pattern_is_ignored_not_fatal() {
        // `z-w` is a reversed range
        assert!(make_glob("fonts/SourceSerif4[opsz-wght].ttf").is_none());
        let set = globset_from_patterns(["fonts/SourceSerif4[opsz-wght].ttf", "src/*.rs"]);
        assert!(set.is_match("src/lib.rs"));
        assert!(!set.is_match("fonts/SourceSerif4o.ttf"));
    }

    #[test]
    fn an_escaped_path_matches_only_itself() {
        let path = "fonts/SourceSerif4[opsz-wght].ttf";
        let set = globset_from_patterns([escape(path)]);
        assert!(set.is_match(path));
        assert!(!set.is_match("fonts/SourceSerif4o.ttf"));
    }
}
