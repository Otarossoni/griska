//! Looks for a newer version among the releases, only when the user asks.

use std::{cmp::Ordering, io, time::Duration};

use serde::Deserialize;

/// All of them, because `/latest` leaves out the pre-releases, as every `0.x` is.
const RELEASES: &str = "https://api.github.com/repos/Otarossoni/griska/releases";
const TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    #[serde(default)]
    draft: bool,
}

/// The newest version, if newer than this one.
pub fn check() -> io::Result<Option<String>> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .build()
        .into();
    // GitHub refuses requests without a user agent.
    let body = agent
        .get(RELEASES)
        .header("User-Agent", "griska")
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(io::Error::other)?
        .body_mut()
        .read_to_vec()
        .map_err(io::Error::other)?;
    newer(env!("CARGO_PKG_VERSION"), &body)
}

/// The newest version in the answer of GitHub, if newer than `current`.
fn newer(current: &str, releases: &[u8]) -> io::Result<Option<String>> {
    let releases: Vec<Release> = serde_json::from_slice(releases)?;
    let Some(current) = Version::parse(current) else {
        return Err(io::Error::other("invalid current version"));
    };
    Ok(releases
        .iter()
        .filter(|release| !release.draft)
        .filter_map(|release| {
            let name = release.tag_name.strip_prefix('v')?;
            Some((Version::parse(name)?, name))
        })
        .filter(|(version, _)| *version > current)
        .max_by(|(a, _), (b, _)| a.cmp(b))
        .map(|(_, name)| name.to_owned()))
}

/// `1.2.3`, or `1.2.3-beta` for one that comes before it.
#[derive(PartialEq, Eq)]
struct Version<'a> {
    numbers: [u64; 3],
    suffix: Option<&'a str>,
}

impl<'a> Version<'a> {
    fn parse(text: &'a str) -> Option<Self> {
        let (numbers, suffix) = match text.split_once('-') {
            Some((numbers, suffix)) => (numbers, Some(suffix)),
            None => (text, None),
        };
        let numbers: Vec<u64> = numbers
            .split('.')
            .map(|part| part.parse().ok())
            .collect::<Option<_>>()?;
        Some(Self {
            numbers: numbers.try_into().ok()?,
            suffix,
        })
    }
}

impl Ord for Version<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.numbers
            .cmp(&other.numbers)
            .then_with(|| match (self.suffix, other.suffix) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => a.cmp(b),
            })
    }
}

impl PartialOrd for Version<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn newer_among(current: &str, tags: &[&str]) -> Option<String> {
        let releases: Vec<_> = tags
            .iter()
            .map(|tag| serde_json::json!({ "tag_name": tag, "draft": false, "prerelease": true }))
            .collect();
        newer(current, &serde_json::to_vec(&releases).unwrap()).unwrap()
    }

    #[test]
    fn finds_the_newest_by_number() {
        let tags = ["v0.9.0", "v0.10.0", "v0.2.0"];
        assert_eq!(newer_among("0.9.0", &tags).as_deref(), Some("0.10.0"));
        assert_eq!(newer_among("0.10.0", &tags), None);
        assert_eq!(newer_among("1.0.0", &tags), None);
    }

    #[test]
    fn a_final_version_comes_after_its_beta() {
        assert_eq!(
            newer_among("1.0.0-beta", &["v1.0.0"]).as_deref(),
            Some("1.0.0")
        );
        assert_eq!(newer_among("1.0.0", &["v1.0.0-beta"]), None);
    }

    #[test]
    fn no_release_is_not_an_error() {
        assert_eq!(newer_among("0.1.0", &[]), None);
    }

    #[test]
    fn ignores_drafts_and_other_tags() {
        assert_eq!(
            newer_among("0.1.0", &["nightly", "v2", "2.0.0", "v1.2.x"]),
            None
        );
        let draft = br#"[{ "tag_name": "v9.0.0", "draft": true }]"#;
        assert_eq!(newer("0.1.0", draft).unwrap(), None);
    }

    #[test]
    fn another_answer_is_an_error() {
        assert!(newer("0.1.0", br#"{ "message": "rate limit exceeded" }"#).is_err());
    }

    #[test]
    #[ignore = "uses the network"]
    fn reads_the_real_releases() {
        check().unwrap();
    }

    #[test]
    fn this_version_can_be_compared() {
        assert!(Version::parse(env!("CARGO_PKG_VERSION")).is_some());
    }
}
