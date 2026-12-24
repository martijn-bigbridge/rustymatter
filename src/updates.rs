//! Hourly check for a newer upstream release. When there is one, the title bar shows an icon that
//! opens its release page (app.rs).
use gpui::{App, Global};
use std::time::Duration;

/// The original repository, not the fork this may be built from: that is where releases appear.
const REPO: &str = "AVMG20/rustymatter";
const EVERY: Duration = Duration::from_secs(60 * 60);
const TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    pub url: String,
}

/// The newest upstream release, while it is newer than this build.
#[derive(Default)]
pub struct Available(pub Option<Release>);
impl Global for Available {}

pub fn available(cx: &App) -> Option<&Release> {
    cx.try_global::<Available>().and_then(|a| a.0.as_ref())
}

pub fn init(cx: &mut App) {
    cx.set_global(Available::default());
    cx.spawn(async move |cx| {
        loop {
            match cx.background_executor().spawn(async { latest_tag() }).await {
                Ok(tag) => {
                    let found = newer_release(&tag, env!("CARGO_PKG_VERSION"));
                    cx.update(|cx| {
                        if available(cx) != found.as_ref() {
                            cx.set_global(Available(found));
                        }
                    });
                }
                // Offline or rate limited: keep what is known, the next round tries again.
                Err(e) => log::info!("update check failed: {e}"),
            }
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

/// Tag of the latest published release (GitHub leaves out drafts and prereleases here).
fn latest_tag() -> Result<String, ureq::Error> {
    #[derive(serde::Deserialize)]
    struct Latest {
        tag_name: String,
    }
    let latest: Latest = ureq::get(format!("https://api.github.com/repos/{REPO}/releases/latest"))
        .header("Accept", "application/vnd.github+json")
        .config()
        .timeout_global(Some(TIMEOUT))
        .build()
        .call()?
        .body_mut()
        .read_json()?;
    Ok(latest.tag_name)
}

fn newer_release(tag: &str, current: &str) -> Option<Release> {
    (parse_version(tag)? > parse_version(current)?).then(|| Release {
        version: tag.trim_start_matches('v').to_string(),
        url: format!("https://github.com/{REPO}/releases/tag/{tag}"),
    })
}

/// `v1.2.3` or `1.2.3`; anything else is not a release version.
fn parse_version(s: &str) -> Option<[u64; 3]> {
    let mut parts = s.strip_prefix('v').unwrap_or(s).split('.').map(|p| p.parse().ok());
    let version = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(version)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_newer_versions_are_offered() {
        let release = newer_release("v0.2.10", "0.2.9").unwrap();
        assert_eq!(release.version, "0.2.10");
        assert_eq!(release.url, "https://github.com/AVMG20/rustymatter/releases/tag/v0.2.10");
        assert_eq!(newer_release("v0.2.3", "0.2.3"), None);
        assert_eq!(newer_release("v0.2.3", "0.3.0"), None);
        assert_eq!(newer_release("nightly", "0.2.3"), None);
        assert_eq!(newer_release("v1.0", "0.2.3"), None);
        assert_eq!(newer_release("v1.0.0/../x", "0.2.3"), None);
    }
}
