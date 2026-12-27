use super::{TransformResult, external_links::method_entry_offset};
use anyhow::{Context, bail};
use regex::Regex;

const BRIDGE: &str =
    "Ldev/fotok/bridge/FoTokFeedOverlay;->bind(Landroid/view/View;Ljava/lang/String;)V";
const MARKER: &str = "# FOTOK_FEED_OVERLAY";

const COMPONENTS: &[(&str, &str)] = &[
    (
        "Lcom/ss/android/ugc/aweme/feed/assem/avatar/FeedAvatarAssemWrap;",
        "buttons",
    ),
    (
        "Lcom/ss/android/ugc/aweme/feed/assem/digg/VideoDiggAssem;",
        "buttons",
    ),
    (
        "Lcom/ss/android/ugc/aweme/feed/assem/videocomment/VideoCommentAssem;",
        "buttons",
    ),
    (
        "Lcom/ss/android/ugc/aweme/feed/favorite/VideoFavoriteAssem;",
        "buttons",
    ),
    (
        "Lcom/ss/android/ugc/aweme/feed/assem/share/VideoShareAssem;",
        "buttons",
    ),
    (
        "Lcom/ss/android/ugc/aweme/feed/assem/music/VideoMusicCoverAssem;",
        "music",
    ),
    (
        "Lcom/ss/android/ugc/aweme/feed/assem/videoauthorinfo/VideoAuthorInfoRelationAssem;",
        "caption",
    ),
    (
        "Lcom/ss/android/ugc/aweme/feed/assem/desc/VideoDescAssem;",
        "caption",
    ),
    (
        "Lcom/ss/android/ugc/aweme/feed/assem/music/VideoMusicTitleAssem;",
        "caption",
    ),
    (
        "Lcom/ss/android/ugc/aweme/feed/assem/videoauthorinfo/VideoInfoGenreTagContainerAssem;",
        "caption",
    ),
];

pub(in crate::smali_patcher) fn patch_fotok_feed_overlay(content: &str) -> TransformResult<'_> {
    let Some(descriptor) = content
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().last())
    else {
        return Ok((content.into(), 0));
    };
    let Some((_, kind)) = COMPONENTS.iter().find(|(class, _)| *class == descriptor) else {
        return Ok((content.into(), 0));
    };
    if content.contains(BRIDGE) || content.contains(MARKER) {
        return Ok((content.into(), 0));
    }

    let method_pattern = Regex::new(
        r"(?ms)^\.method public(?: final)? onViewCreated\(Landroid/view/View;\)V\r?\n.*?^\.end method\r?$",
    )?;
    let methods = method_pattern.find_iter(content).collect::<Vec<_>>();
    if methods.len() != 1 {
        bail!(
            "feed overlay target {descriptor} must contain exactly one onViewCreated method, found {}",
            methods.len()
        );
    }
    let method_match = methods[0];
    let method = method_match.as_str();
    let directive = Regex::new(r"(?m)^    \.(registers|locals) (?P<count>\d+)\r?$")?;
    let registers = directive
        .captures(method)
        .context("feed overlay target has no register directive")?;
    let count = registers["count"].parse::<usize>()?;
    let has_locals = if &registers[1] == "locals" {
        count >= 2
    } else {
        count >= 4
    };
    if !has_locals {
        bail!("feed overlay target {descriptor} has no local scratch registers");
    }

    let entry = method_entry_offset(method, "feed overlay onViewCreated")?;
    let hook = format!(
        "\n\n    {MARKER}\n    const-string v1, \"{kind}\"\n\n    move-object/from16 v0, p1\n\n    invoke-static {{v0, v1}}, {BRIDGE}\n"
    );
    let mut patched_method = String::with_capacity(method.len() + hook.len());
    patched_method.push_str(&method[..entry]);
    patched_method.push_str(&hook);
    patched_method.push_str(&method[entry..]);

    let mut patched = String::with_capacity(content.len() + hook.len());
    patched.push_str(&content[..method_match.start()]);
    patched.push_str(&patched_method);
    patched.push_str(&content[method_match.end()..]);
    Ok((patched.into(), 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(descriptor: &str, body: &str) -> String {
        format!(
            ".class public final {descriptor}\n.super Landroid/view/View;\n\n.method public final onViewCreated(Landroid/view/View;)V\n    .registers 7\n\n{body}\n.end method\n"
        )
    }

    #[test]
    fn binds_known_feed_component_views_once() {
        let descriptor = COMPONENTS[0].0;
        let input = source(
            descriptor,
            "    invoke-super {p0, p1}, Landroid/view/View;->onViewCreated(Landroid/view/View;)V\n\n    return-void",
        );
        let (patched, count) = patch_fotok_feed_overlay(&input).unwrap();
        assert_eq!(count, 1);
        assert!(patched.contains("# FOTOK_FEED_OVERLAY"));
        assert!(patched.contains("const-string v1, \"buttons\""));
        assert!(patched.contains("move-object/from16 v0, p1"));
        assert!(patched.contains(BRIDGE));
        assert!(
            patched.find(BRIDGE).unwrap()
                < patched
                    .find("invoke-super {p0, p1}, Landroid/view/View;->onViewCreated")
                    .unwrap()
        );
        assert_eq!(patch_fotok_feed_overlay(&patched).unwrap().1, 0);
    }

    #[test]
    fn maps_music_and_caption_components_to_their_kinds() {
        for (descriptor, kind) in COMPONENTS {
            let input = source(descriptor, "    return-void");
            let (patched, count) = patch_fotok_feed_overlay(&input).unwrap();
            assert_eq!(count, 1, "descriptor {descriptor}");
            assert!(patched.contains(&format!("const-string v1, \"{kind}\"")));
        }
    }

    #[test]
    fn ignores_unrelated_classes_and_missing_scratch_register() {
        let unrelated = source("Lother/Class;", "    return-void");
        assert_eq!(patch_fotok_feed_overlay(&unrelated).unwrap().1, 0);

        let no_local = format!(
            ".class public final {}\n.super Ljava/lang/Object;\n.method public final onViewCreated(Landroid/view/View;)V\n    .locals 0\n    return-void\n.end method\n",
            COMPONENTS[0].0
        );
        assert!(patch_fotok_feed_overlay(&no_local).is_err());
    }
}
