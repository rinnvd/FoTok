use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

static PROFILE: OnceLock<Profile> = OnceLock::new();
const DEFAULT_PROFILE: &str = include_str!("../../../compat/47.1.3.json");

pub(crate) const STICKER_SHEET_47: (&str, &str) = ("LX/1DNw;", "LX/1DNv;");
pub(crate) const STICKER_SHEET_48: (&str, &str) = ("LX/17Ot;", "LX/17Oy;");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    tiktok_version: String,
    bridge_adapter: Option<String>,
    classes: Classes,
}

#[derive(Deserialize)]
pub(crate) struct Classes {
    pub feed_panel: String,
    pub player: String,
    pub first_frame_event: String,
    pub like_drawable: String,
    pub comment_like: String,
    pub compact_comment_like: String,
    pub photo_comment_like: String,
    pub photo_comment_like_v2: String,
    #[serde(flatten)]
    pub template_classes: BTreeMap<String, String>,
}

pub(crate) fn read(path: &Path) -> Result<Classes> {
    read_profile(path).map(|profile| profile.classes)
}

fn read_profile(path: &Path) -> Result<Profile> {
    let json = std::fs::read_to_string(path)
        .with_context(|| format!("read class profile {}", path.display()))?;
    parse(&json).with_context(|| format!("load class profile {}", path.display()))
}

pub(crate) fn load(path: &Path) -> Result<()> {
    let profile = read_profile(path)?;
    ensure!(PROFILE.set(profile).is_ok(), "class profile already loaded");
    Ok(())
}

pub(crate) fn classes() -> &'static Classes {
    if let Some(profile) = profile() {
        return &profile.classes;
    }
    static EMPTY: OnceLock<Classes> = OnceLock::new();
    EMPTY.get_or_init(|| Classes {
        feed_panel: String::new(),
        player: String::new(),
        first_frame_event: String::new(),
        like_drawable: String::new(),
        comment_like: String::new(),
        compact_comment_like: String::new(),
        photo_comment_like: String::new(),
        photo_comment_like_v2: String::new(),
        template_classes: BTreeMap::new(),
    })
}

pub(crate) fn tiktok_version() -> &'static str {
    profile().map_or("", |profile| profile.tiktok_version.as_str())
}

pub(crate) fn hook_classes() -> &'static BTreeMap<String, String> {
    static HOOKS: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    static EMPTY: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    if tiktok_version() == "48.0.4" {
        HOOKS.get_or_init(|| {
            serde_json::from_str(include_str!("../../../compat/48.0.4/hooks.json"))
                .unwrap_or_default()
        })
    } else {
        EMPTY.get_or_init(BTreeMap::new)
    }
}

pub(crate) fn bridge_adapter_dir(project_root: &Path) -> Result<PathBuf> {
    let adapter = profile()
        .and_then(|profile| profile.bridge_adapter.as_deref())
        .or_else(|| bundled_profile().and_then(|profile| profile.bridge_adapter.as_deref()))
        .context("bundled profile must select a bridge adapter")?;
    Ok(project_root.join("compat").join(adapter))
}

/// Verify the profiles embedded in the binary before starting a command.
pub(crate) fn validate_bundled() -> Result<()> {
    parse(DEFAULT_PROFILE).context("load bundled TikTok profile")?;
    let _: BTreeMap<String, String> =
        serde_json::from_str(include_str!("../../../compat/48.0.4/hooks.json"))
            .context("load bundled hook class map")?;
    Ok(())
}

fn profile() -> Option<&'static Profile> {
    PROFILE.get().or_else(bundled_profile)
}

fn bundled_profile() -> Option<&'static Profile> {
    static BUNDLED: OnceLock<Option<Profile>> = OnceLock::new();
    BUNDLED.get_or_init(|| parse(DEFAULT_PROFILE).ok()).as_ref()
}

fn parse(json: &str) -> Result<Profile> {
    let profile: Profile = serde_json::from_str(json)?;
    ensure!(
        !profile.tiktok_version.trim().is_empty(),
        "missing TikTok version"
    );
    if let Some(adapter) = &profile.bridge_adapter {
        ensure!(
            adapter
                .split('.')
                .all(|part| { !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()) }),
            "invalid bridge adapter version {adapter:?}"
        );
    }
    let classes = &profile.classes;
    let mut seen = HashSet::new();
    for descriptor in classes
        .template_classes
        .keys()
        .map(String::as_str)
        .chain(classes.descriptors())
    {
        let valid = descriptor
            .strip_prefix('L')
            .and_then(|s| s.strip_suffix(';'))
            .is_some_and(|s| {
                s.split('/').all(|part| {
                    !part.is_empty()
                        && part
                            .chars()
                            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '$' | '-'))
                })
            });
        ensure!(valid, "invalid class descriptor {descriptor:?}");
    }
    for descriptor in classes.named_roles() {
        ensure!(seen.insert(descriptor), "multiple roles use {descriptor}");
    }
    Ok(profile)
}

impl Classes {
    pub(crate) fn resolve<'a>(&'a self, descriptor: &'a str) -> &'a str {
        self.template_classes
            .get(descriptor)
            .map_or(descriptor, String::as_str)
    }

    pub(crate) fn descriptors(&self) -> impl Iterator<Item = &str> {
        self.named_roles()
            .into_iter()
            .chain(self.template_classes.values().map(String::as_str))
    }

    fn named_roles(&self) -> [&str; 8] {
        [
            &self.feed_panel,
            &self.player,
            &self.first_frame_event,
            &self.like_drawable,
            &self.comment_like,
            &self.compact_comment_like,
            &self.photo_comment_like,
            &self.photo_comment_like_v2,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_profiles_validate() {
        validate_bundled().expect("bundled profiles");
        let profile = bundled_profile().expect("bundled profile");
        assert!(!profile.tiktok_version.is_empty());
        assert!(profile.bridge_adapter.is_some());
    }

    #[test]
    fn invalid_profiles_report_errors() {
        assert!(parse("{}").is_err());
        assert!(parse(r#"{"tiktok_version":"","classes":{}}"#).is_err());
    }
}
