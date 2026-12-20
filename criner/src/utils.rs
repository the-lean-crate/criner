use crate::{Error, Result};
use semver::Version;

/// Versions that break the rules for their prerelease or build part are read without it.
pub fn parse_semver(version: &str) -> Result<Version> {
    Version::parse(version)
        .or_else(|err| match version.find(['-', '+']) {
            Some(end) => Version::parse(&version[..end]),
            None => Err(err),
        })
        .map_err(|source| Error::Semver {
            version: version.to_owned(),
            source,
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::plain("1.2.3", true)]
    #[case::prerelease("1.2.3-beta.1", true)]
    #[case::build("1.2.3+abc", true)]
    #[case::numeric_prerelease_with_a_leading_zero("1.0.0-01", true)]
    #[case::not_a_version("latest", false)]
    #[case::not_a_version_before_a_prerelease("x.y.z-beta", false)]
    fn versions_are_read_even_when_their_prerelease_part_breaks_the_rules(#[case] version: &str, #[case] ok: bool) {
        assert_eq!(parse_semver(version).is_ok(), ok);
    }
}
