//! All glob handling lives here. Escape file paths before using them as patterns:
//! `Font[opsz-wght].ttf` is a reversed range otherwise.

use ignore::gitignore::{Gitignore, GitignoreBuilder};

pub(crate) fn make_glob(pattern: &str) -> globset::Glob {
    let build = |pattern: &str| {
        globset::GlobBuilder::new(pattern)
            .literal_separator(false)
            .case_insensitive(false)
            .backslash_escape(true) // most paths in crates.io are forward slashes, there are only 214 or so with backslashes
            .build()
    };
    // invalid patterns match literally instead of panicking
    build(pattern).unwrap_or_else(|_| build(&escape(pattern)).expect("an escaped pattern is always a valid glob"))
}

/// Escapes glob metacharacters so `pattern` matches only itself, keeping a leading `!`.
pub(crate) fn escape(pattern: &str) -> String {
    let (negation, rest) = match pattern.strip_prefix('!') {
        Some(rest) => ("!", rest),
        None => ("", pattern),
    };
    let mut out = String::from(negation);
    for c in rest.chars() {
        if matches!(c, '\\' | '[' | ']' | '{' | '}' | '*' | '?') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

pub fn globset_from_patterns(patterns: impl IntoIterator<Item = impl AsRef<str>>) -> globset::GlobSet {
    let mut builder = globset::GlobSetBuilder::new();
    for pattern in patterns.into_iter() {
        builder.add(make_glob(pattern.as_ref()));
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
        builder.add(make_glob(pattern.as_ref()));
    }
    builder.build().expect("multiple globs to always fit into a globset")
}

/// Whether `pattern` parses as a glob, without the literal fallback.
pub(crate) fn is_valid(pattern: &str) -> bool {
    globset::Glob::new(pattern).is_ok()
}

/// Gitignore-semantics matcher for an `include` list, like cargo's.
pub(crate) fn include_matcher(patterns: &[String]) -> Gitignore {
    let mut builder = GitignoreBuilder::new("");
    for pattern in patterns {
        if builder.add_line(None, pattern).is_err() {
            let _ = builder.add_line(None, &escape(pattern));
        }
    }
    builder.build().unwrap_or_else(|_| Gitignore::empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_valid_pattern_still_globs() {
        let glob = make_glob("src/**/*.rs").compile_matcher();
        assert!(glob.is_match("src/a/b.rs"));
        assert!(!glob.is_match("src/a/b.txt"));
    }

    #[test]
    fn an_invalid_range_falls_back_to_matching_the_literal_path() {
        // from gpui-ce-fonts; `z-w` is a reversed range
        let glob = make_glob("fonts/SourceSerif4[opsz-wght].ttf").compile_matcher();
        assert!(glob.is_match("fonts/SourceSerif4[opsz-wght].ttf"));
        assert!(!glob.is_match("fonts/SourceSerif4o.ttf"));
    }

    #[test]
    fn escape_keeps_a_leading_negation() {
        assert_eq!(escape("!a[b]"), "!a\\[b\\]");
        assert_eq!(escape("a*b"), "a\\*b");
    }
}
