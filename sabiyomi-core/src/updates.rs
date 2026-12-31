use reqwest::Client;
use semver::Version;
use serde::Deserialize;

use crate::error::Result;

const LATEST_RELEASE: &str = "https://api.github.com/repos/aarondyejr/sabiyomi/releases/latest";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

/// The newest version on GitHub, or None if this is already it. Drafts and
/// pre-releases don't count.
pub async fn newer_version(client: &Client) -> Result<Option<String>> {
    find_newer(client, LATEST_RELEASE, env!("CARGO_PKG_VERSION")).await
}

async fn find_newer(client: &Client, url: &str, current: &str) -> Result<Option<String>> {
    let release: Release = client
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let latest = release.tag_name.trim_start_matches('v');

    // Compared as versions, because as text 0.1.9 comes after 0.1.10.
    match (Version::parse(latest), Version::parse(current)) {
        (Ok(newest), Ok(current)) if newest > current => Ok(Some(newest.to_string())),
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::any};

    use super::*;

    async fn check(tag: &str, current: &str) -> Option<String> {
        let api = MockServer::start().await;
        Mock::given(any())
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "tag_name": tag,
                "name": "Sabiyomi",
                "draft": false,
            })))
            .mount(&api)
            .await;

        find_newer(&Client::new(), &api.uri(), current)
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn finds_a_newer_version() {
        assert_eq!(check("v0.1.1", "0.1.0").await.as_deref(), Some("0.1.1"));
        assert_eq!(check("v0.1.10", "0.1.9").await.as_deref(), Some("0.1.10"));
    }

    #[tokio::test]
    async fn says_nothing_if_there_isnt_one() {
        for (tag, current) in [
            ("v0.1.1", "0.1.1"),
            // What you'd have while working on the next release.
            ("v0.1.1", "0.2.0"),
            ("v0.1.9", "0.1.10"),
            ("nightly", "0.1.0"),
        ] {
            assert_eq!(check(tag, current).await, None, "{tag} on {current}");
        }
    }

    #[tokio::test]
    async fn github_being_down_is_an_error() {
        let api = MockServer::start().await;
        Mock::given(any())
            .respond_with(ResponseTemplate::new(503))
            .mount(&api)
            .await;

        let result = find_newer(&Client::new(), &api.uri(), "0.1.0").await;

        assert!(result.is_err());
    }
}
