use semver::Version;

pub fn parse_semver(version: &str) -> Version {
    Version::parse(version)
        .or_else(|_| {
            Version::parse(
                &version[..version
                    .find('-')
                    .or_else(|| version.find('+'))
                    .expect("some prerelease version")],
            )
        })
        .expect("semver parsing to work if violating prerelease versions are stripped")
}
