//! Pure URL cleanup used when copying public TikTok share links.
//!
//! The Android bridge still checks the user setting and extracts the model path
//! from TikTok objects (those class and field names depend on the installed
//! TikTok version). URL parsing, validation and rebuilding live here so they
//! can be unit tested on the host without Android classes.

pub const ORIGIN: &str = "https://www.tiktok.com";

const SHARE_KINDS: [&str; 6] = ["video", "photo", "user", "music", "challenge", "live"];
const POST_KINDS: [&str; 4] = ["video", "photo", "story", "playlist"];
const TAG_ROOTS: [&str; 6] = ["tag", "music", "sticker", "effect", "playlist", "place"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ParsedUrl<'a> {
    host: &'a str,
    path: &'a str,
    query: Option<&'a str>,
    fragment: Option<&'a str>,
}

/// Rebuilds the clean public link. `model_path` comes from the share package
/// when the URL itself is a short link or lacks a canonical post path.
pub fn direct(url: Option<&str>, model_path: Option<&str>) -> Option<String> {
    let parsed = url.and_then(parse_tiktok_url);
    if parsed.is_none() && url.is_some_and(|value| !value.is_empty()) {
        return None;
    }

    let path = parsed.map_or("", |value| value.path);
    let mut target = if parsed.is_some_and(is_public_url) && is_public_path(path) {
        Some(path)
    } else {
        None
    };
    if (target.is_none() || path.starts_with("/share/") || path.contains("/video/"))
        && model_path.is_some()
    {
        target = model_path;
    }

    target.map(|target| {
        format!(
            "{ORIGIN}{target}{}",
            destination_suffix(parsed.as_ref(), target)
        )
    })
}

fn parse_tiktok_url(value: &str) -> Option<ParsedUrl<'_>> {
    if !is_uri_safe(value) {
        return None;
    }
    let scheme_end = value.find(':')?;
    let scheme = &value[..scheme_end];
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return None;
    }
    let rest = value.get(scheme_end + 1..)?.strip_prefix("//")?;
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    // The Java URI check rejects user info and any explicit port.
    if authority.is_empty() || authority.contains('@') || authority.contains(':') {
        return None;
    }
    let host = authority;
    if !is_public_host(host)
        && !host.eq_ignore_ascii_case("vm.tiktok.com")
        && !host.eq_ignore_ascii_case("vt.tiktok.com")
    {
        return None;
    }

    let remainder = &rest[authority_end..];
    let (before_fragment, fragment) = match remainder.find('#') {
        Some(index) => (&remainder[..index], Some(&remainder[index + 1..])),
        None => (remainder, None),
    };
    let (path, query) = match before_fragment.find('?') {
        Some(index) => (
            &before_fragment[..index],
            Some(&before_fragment[index + 1..]),
        ),
        None => (before_fragment, None),
    };
    if !valid_percent_escapes(host)
        || !valid_percent_escapes(path)
        || !valid_percent_escapes(query.unwrap_or_default())
        || !valid_percent_escapes(fragment.unwrap_or_default())
    {
        return None;
    }

    Some(ParsedUrl {
        host,
        path,
        query,
        fragment,
    })
}

fn is_public_url(url: ParsedUrl<'_>) -> bool {
    is_public_host(url.host)
}

fn is_public_host(host: &str) -> bool {
    host.eq_ignore_ascii_case("www.tiktok.com")
        || host.eq_ignore_ascii_case("tiktok.com")
        || host.eq_ignore_ascii_case("m.tiktok.com")
}

/// Approximates the character validation performed by `java.net.URI`.
fn is_uri_safe(value: &str) -> bool {
    value.chars().all(|character| {
        if character.is_ascii() {
            let byte = character as u8;
            byte > 0x20
                && byte < 0x7f
                && !matches!(
                    byte,
                    b'"' | b'<' | b'>' | b'\\' | b'^' | b'`' | b'{' | b'|' | b'}'
                )
        } else {
            !character.is_control()
        }
    })
}

fn valid_percent_escapes(value: &str) -> bool {
    let bytes = value.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len()
                || !bytes[index + 1].is_ascii_hexdigit()
                || !bytes[index + 2].is_ascii_hexdigit()
            {
                return false;
            }
            index += 3;
        } else {
            index += 1;
        }
    }
    true
}

/// Matches `FoTokShareLinks.PUBLIC_PATH` without a regex dependency.
fn is_public_path(path: &str) -> bool {
    let Some(rest) = path.strip_prefix('/') else {
        return false;
    };
    let rest = rest.strip_suffix('/').unwrap_or(rest);
    if rest.is_empty() {
        return false;
    }
    let segments: Vec<&str> = rest.split('/').collect();
    if segments.iter().any(|segment| segment.is_empty()) {
        return false;
    }
    match segments.as_slice() {
        ["search"] => true,
        [user] => user.starts_with('@') && user.len() > 1,
        [user, live] if user.starts_with('@') && user.len() > 1 => live == &"live",
        [user, kind, id] if user.starts_with('@') && user.len() > 1 && !id.is_empty() => {
            POST_KINDS.contains(kind)
        }
        [root, id] if !id.is_empty() => TAG_ROOTS.contains(root) || root == &"location",
        ["live", "event", id] if !id.is_empty() => true,
        ["share", kind, id] if !id.is_empty() => SHARE_KINDS.contains(kind),
        _ => false,
    }
}

fn destination_suffix(uri: Option<&ParsedUrl<'_>>, path: &str) -> String {
    let Some(uri) = uri else {
        return String::new();
    };
    let mut suffix = String::new();
    if let Some(query) = uri.query {
        for parameter in query.split('&') {
            let key = parameter.split('=').next().unwrap_or_default();
            let keep =
                is_destination_param(key) || (path.starts_with("/share/user/") && key == "sec_uid");
            if keep {
                suffix.push(if suffix.is_empty() { '?' } else { '&' });
                suffix.push_str(parameter);
            }
        }
    }
    if let Some(fragment) = uri.fragment {
        suffix.push('#');
        suffix.push_str(fragment);
    }
    suffix
}

fn is_destination_param(key: &str) -> bool {
    matches!(
        key,
        "comment_id"
            | "reply_comment_id"
            | "referenced_comment_id"
            | "photo_id"
            | "photo_index"
            | "img_index"
            | "slide"
            | "t"
            | "lang"
            | "q"
            | "search_query"
            | "story_uid"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clean(url: &str, model: Option<&str>) -> Option<String> {
        direct(Some(url), model)
    }

    #[test]
    fn keeps_public_post_links_and_strips_tracking_parameters() {
        assert_eq!(
            clean(
                "https://www.tiktok.com/@alice/video/7400000000000000000?is_from_webapp=1&sender_device=pc&t=1720000000#comments",
                None
            )
            .as_deref(),
            Some("https://www.tiktok.com/@alice/video/7400000000000000000?t=1720000000#comments")
        );
        assert_eq!(
            clean("HTTP://TikTok.com/@alice/photo/42/", None).as_deref(),
            Some("https://www.tiktok.com/@alice/photo/42/")
        );
        assert_eq!(
            clean("https://m.tiktok.com/@alice/live?lang=en&foo=bar", None).as_deref(),
            Some("https://www.tiktok.com/@alice/live?lang=en")
        );
    }

    #[test]
    fn recognises_every_public_path_shape() {
        let valid = [
            "/@alice",
            "/@alice/",
            "/@alice/live",
            "/@alice/live/",
            "/@alice/video/123",
            "/@alice/photo/123",
            "/@alice/story/123",
            "/@alice/playlist/123",
            "/tag/cats",
            "/music/song-1",
            "/sticker/123",
            "/effect/glow",
            "/playlist/123",
            "/place/park",
            "/location/berlin",
            "/live/event/abc",
            "/share/video/123",
            "/share/photo/123",
            "/share/user/123",
            "/share/music/123",
            "/share/challenge/123",
            "/share/live/123",
            "/search",
            "/search/",
        ];
        for path in valid {
            let url = format!("https://www.tiktok.com{path}");
            assert_eq!(
                clean(&url, None).as_deref(),
                Some(format!("https://www.tiktok.com{path}").as_str()),
                "path={path}"
            );
        }
        let invalid = [
            "/",
            "",
            "/@",
            "/@alice/followers",
            "/@alice/video",
            "/@alice/video/123/extra",
            "/tag",
            "/tag/",
            "/tag/a/b",
            "/live/event",
            "/share/video",
            "/search/foo",
            "/unknown",
        ];
        for path in invalid {
            let url = format!("https://www.tiktok.com{path}");
            assert_eq!(clean(&url, None), None, "path={path}");
        }
    }

    #[test]
    fn model_path_replaces_share_video_and_short_links() {
        let model = Some("/@bob/video/999");
        // Legacy /video/ links are replaced by the canonical model path.
        assert_eq!(
            clean(
                "https://www.tiktok.com/@alice/video/123?t=5&utm_source=x",
                model
            )
            .as_deref(),
            Some("https://www.tiktok.com/@bob/video/999?t=5")
        );
        // /share/ links always prefer the model path.
        assert_eq!(
            clean("https://www.tiktok.com/share/video/123?lang=ru", model).as_deref(),
            Some("https://www.tiktok.com/@bob/video/999?lang=ru")
        );
        // Short links have no public path, so model data supplies the target.
        assert_eq!(
            clean("https://vm.tiktok.com/ZM123/?q=hello", model).as_deref(),
            Some("https://www.tiktok.com/@bob/video/999?q=hello")
        );
        assert_eq!(
            clean("https://vt.tiktok.com/ZS/abc", model).as_deref(),
            Some("https://www.tiktok.com/@bob/video/999")
        );
        // Without a model path the original public path is kept.
        assert_eq!(
            clean("https://www.tiktok.com/share/video/123?t=5", None).as_deref(),
            Some("https://www.tiktok.com/share/video/123?t=5")
        );
        // Short links without model data cannot be rebuilt.
        assert_eq!(clean("https://vm.tiktok.com/ZM123/", None), None);
    }

    #[test]
    fn handles_missing_or_empty_urls_through_model_path() {
        assert_eq!(
            direct(None, Some("/@bob")).as_deref(),
            Some("https://www.tiktok.com/@bob")
        );
        assert_eq!(
            direct(Some(""), Some("/@bob")).as_deref(),
            Some("https://www.tiktok.com/@bob")
        );
        assert_eq!(direct(None, None), None);
        assert_eq!(direct(Some(""), None), None);
    }

    #[test]
    fn rejects_foreign_malformed_and_unsafe_urls() {
        let model = Some("/@bob");
        let invalid = [
            "https://evil.com/@alice/video/1",
            "https://www.tiktok.com.evil.com/@alice",
            "https://user@www.tiktok.com/@alice",
            "https://www.tiktok.com:443/@alice",
            "https://www.tiktok.com:/@alice",
            "ftp://www.tiktok.com/@alice",
            "www.tiktok.com/@alice",
            "https://www.tiktok.com/@al ice",
            "https://www.tiktok.com/@alice?x=%2",
            "https://www.tiktok.com/@al ice?q=hello",
            "https://www.tiktok.com/@alice\\video",
            "https://www.tiktok.com/@alice\n",
            "https://www.tiktok.com/@пример test",
        ];
        for url in invalid {
            assert_eq!(clean(url, model), None, "url={url:?}");
        }
        // Invalid percent escapes in the fragment are rejected as well.
        assert_eq!(clean("https://www.tiktok.com/@alice#%zz", model), None);
    }

    #[test]
    fn destination_parameters_are_kept_exactly() {
        let url = "https://www.tiktok.com/@alice/video/1?comment_id=1&reply_comment_id=2&referenced_comment_id=3&photo_id=4&photo_index=5&img_index=6&slide=7&t=8&lang=9&q=10&search_query=11&story_uid=12&tt=13&x=14";
        let expected = "https://www.tiktok.com/@alice/video/1?comment_id=1&reply_comment_id=2&referenced_comment_id=3&photo_id=4&photo_index=5&img_index=6&slide=7&t=8&lang=9&q=10&search_query=11&story_uid=12";
        // A model path avoids the /video/ replacement so the public path is kept.
        assert_eq!(
            clean(url, Some("/@alice/video/1")).as_deref(),
            Some(expected)
        );
        assert_eq!(
            clean("https://www.tiktok.com/@alice?t=1&tt=2&t=3", None).as_deref(),
            Some("https://www.tiktok.com/@alice?t=1&t=3")
        );
        assert_eq!(
            clean("https://www.tiktok.com/@alice#", None).as_deref(),
            Some("https://www.tiktok.com/@alice#")
        );
        assert_eq!(
            clean("https://www.tiktok.com/@alice?t=", None).as_deref(),
            Some("https://www.tiktok.com/@alice?t=")
        );
    }

    #[test]
    fn sec_uid_is_kept_only_for_user_share_links() {
        assert_eq!(
            clean(
                "https://www.tiktok.com/share/user/123?sec_uid=abc&t=1",
                None
            )
            .as_deref(),
            Some("https://www.tiktok.com/share/user/123?sec_uid=abc&t=1")
        );
        assert_eq!(
            clean("https://www.tiktok.com/@alice?sec_uid=abc&t=1", None).as_deref(),
            Some("https://www.tiktok.com/@alice?t=1")
        );
        assert_eq!(
            clean(
                "https://www.tiktok.com/share/user/123?sec_uid=abc",
                Some("/@bob")
            )
            .as_deref(),
            Some("https://www.tiktok.com/@bob")
        );
    }

    #[test]
    fn percent_escapes_and_unicode_paths_remain_untouched() {
        assert_eq!(
            clean(
                "https://www.tiktok.com/@%E2%9C%A8user/video/1?q=%C3%A9",
                Some("/@user/video/1")
            )
            .as_deref(),
            Some("https://www.tiktok.com/@user/video/1?q=%C3%A9")
        );
        assert_eq!(
            clean("https://www.tiktok.com/tag/%D0%BA%D0%BE%D1%82", None).as_deref(),
            Some("https://www.tiktok.com/tag/%D0%BA%D0%BE%D1%82")
        );
    }

    #[test]
    fn uri_safety_accepts_unicode_and_rejects_controls() {
        assert!(is_uri_safe("https://www.tiktok.com/@пример"));
        assert!(!is_uri_safe("https://www.tiktok.com/@a b"));
        assert!(!is_uri_safe("https://www.tiktok.com/@a\u{7f}"));
        assert!(valid_percent_escapes("abc%20def"));
        assert!(!valid_percent_escapes("abc%2"));
        assert!(!valid_percent_escapes("abc%zz"));
    }
}
