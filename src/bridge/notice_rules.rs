//! Notification filtering rules mirrored from `FoTokNoticeRules.java`.
//!
//! Keeping these pure rules in Rust makes them easy to test on the host and
//! removes the Java string-switch bytecode that previously ran for every push.

pub const FOLLOW: i32 = 1 << 3;
pub const MENTION: i32 = 1 << 4;
pub const REPOST_REPLY: i32 = 1 << 5;
pub const REPLY: i32 = 1 << 6;
pub const COMMENT: i32 = 1 << 7;
pub const POST: i32 = 1 << 8;
pub const PROFILE: i32 = 1 << 9;
pub const OTHER: i32 = 1 << 10;
pub const ALL_ACTIVITY: i32 = 1 << 11;

pub fn category(tag: Option<&str>) -> i32 {
    let Some(tag) = tag else {
        return 0;
    };
    match tag.to_lowercase().as_str() {
        "follow" | "fans" | "new_follower" | "follow_accept" => FOLLOW,
        "at" | "at_me" | "mention" | "tag" => MENTION,
        "repost_comment" | "comment_repost" | "repost_reply" => REPOST_REPLY,
        "reply" | "comment_reply" | "video_reply_comment" | "video_reply_reply" => REPLY,
        "comment" => COMMENT,
        "repost_digg" | "digg_repost" | "repost_like" | "like_repost" => 2,
        "comment_digg" | "digg_comment" | "comment_like" | "like_comment" => 4,
        "video_like" | "like_video" | "digg_video" => 1,
        "follow_new_video" | "post" => POST,
        "profile_view" => PROFILE,
        "duet" | "stitch" | "friend" | "live" | "recommend_video" => OTHER,
        _ => 0,
    }
}

pub fn hide_push_with_mask(
    mask: i32,
    subtype: Option<&str>,
    item: Option<&str>,
    channel: Option<&str>,
) -> bool {
    if mask == 0 {
        return false;
    }

    let mut id = channel.unwrap_or_default().to_lowercase();
    if let Some(suffix) = id.find("_associated_") {
        id.truncate(suffix);
    }
    if id == "im_push" {
        return false;
    }

    let mut kind = category(subtype);
    if kind == 0 {
        kind = category(item);
    }
    if kind == 0 {
        kind = match id.as_str() {
            "follow_push" => FOLLOW,
            "mention_push" => MENTION,
            "follow_new_video_push" => POST,
            "live_push" | "recommend_video_push" | "other_channel" => OTHER,
            "comment_push" => COMMENT | REPLY | REPOST_REPLY,
            "digg_push" => 1 | 2 | 4,
            _ => return false,
        };
    }

    (mask & ALL_ACTIVITY) != 0 || (mask & kind) == kind
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_covers_every_known_tag_case_insensitively() {
        let cases = [
            (Some("Follow"), FOLLOW),
            (Some("fans"), FOLLOW),
            (Some("new_follower"), FOLLOW),
            (Some("follow_accept"), FOLLOW),
            (Some("at"), MENTION),
            (Some("at_me"), MENTION),
            (Some("mention"), MENTION),
            (Some("tag"), MENTION),
            (Some("repost_comment"), REPOST_REPLY),
            (Some("comment_repost"), REPOST_REPLY),
            (Some("repost_reply"), REPOST_REPLY),
            (Some("reply"), REPLY),
            (Some("comment_reply"), REPLY),
            (Some("video_reply_comment"), REPLY),
            (Some("video_reply_reply"), REPLY),
            (Some("comment"), COMMENT),
            (Some("repost_digg"), 2),
            (Some("digg_repost"), 2),
            (Some("repost_like"), 2),
            (Some("like_repost"), 2),
            (Some("comment_digg"), 4),
            (Some("digg_comment"), 4),
            (Some("comment_like"), 4),
            (Some("like_comment"), 4),
            (Some("video_like"), 1),
            (Some("like_video"), 1),
            (Some("digg_video"), 1),
            (Some("follow_new_video"), POST),
            (Some("post"), POST),
            (Some("profile_view"), PROFILE),
            (Some("duet"), OTHER),
            (Some("stitch"), OTHER),
            (Some("friend"), OTHER),
            (Some("live"), OTHER),
            (Some("recommend_video"), OTHER),
            (Some(""), 0),
            (Some("unknown"), 0),
            (None, 0),
        ];
        for (tag, expected) in cases {
            assert_eq!(category(tag), expected, "tag={tag:?}");
        }
    }

    #[test]
    fn hide_push_requires_every_bit_for_combined_kinds() {
        let comment = COMMENT | REPLY | REPOST_REPLY;
        assert!(!hide_push_with_mask(0, None, None, Some("comment_push")));
        assert!(!hide_push_with_mask(
            REPLY,
            None,
            None,
            Some("comment_push")
        ));
        assert!(!hide_push_with_mask(
            COMMENT | REPLY,
            None,
            None,
            Some("comment_push")
        ));
        assert!(hide_push_with_mask(
            comment,
            None,
            None,
            Some("comment_push")
        ));
        assert!(hide_push_with_mask(
            ALL_ACTIVITY,
            None,
            None,
            Some("comment_push")
        ));
        assert!(!hide_push_with_mask(1 | 2, None, None, Some("digg_push")));
        assert!(hide_push_with_mask(
            1 | 2 | 4,
            None,
            None,
            Some("digg_push")
        ));
    }

    #[test]
    fn hide_push_honours_all_activity_and_ignores_direct_messages() {
        assert!(hide_push_with_mask(
            ALL_ACTIVITY,
            Some("unknown"),
            None,
            Some("follow_push")
        ));
        // The Java switch returns early for unknown channels, before the ALL check.
        assert!(!hide_push_with_mask(
            ALL_ACTIVITY,
            Some("unknown"),
            None,
            Some("mystery_channel")
        ));
        assert!(!hide_push_with_mask(
            ALL_ACTIVITY,
            None,
            None,
            Some("im_push")
        ));
        assert!(!hide_push_with_mask(
            ALL_ACTIVITY,
            None,
            None,
            Some("im_push_associated_1")
        ));
        assert!(!hide_push_with_mask(ALL_ACTIVITY, None, None, Some("")));
        assert!(!hide_push_with_mask(ALL_ACTIVITY, None, None, None));
    }

    #[test]
    fn hide_push_prefers_subtype_then_item_then_channel() {
        // Subtype wins over item and channel.
        assert!(hide_push_with_mask(
            FOLLOW,
            Some("follow"),
            Some("comment"),
            Some("comment_push")
        ));
        // Item is used when the subtype is unknown.
        assert!(hide_push_with_mask(
            COMMENT,
            Some("unknown"),
            Some("Comment"),
            Some("digg_push")
        ));
        // Channel fallback covers the standard push channels.
        let channels = [
            ("follow_push", FOLLOW),
            ("mention_push", MENTION),
            ("follow_new_video_push", POST),
            ("live_push", OTHER),
            ("recommend_video_push", OTHER),
            ("other_channel", OTHER),
        ];
        for (channel, bit) in channels {
            assert!(hide_push_with_mask(bit, None, None, Some(channel)));
            // Unrelated bits are ignored; combined kinds require all their bits.
            assert!(hide_push_with_mask(bit | 1, None, None, Some(channel)));
            assert!(!hide_push_with_mask(0, None, None, Some(channel)));
        }
    }

    #[test]
    fn hide_push_normalises_channel_and_truncates_associated_suffix() {
        assert!(hide_push_with_mask(
            FOLLOW,
            None,
            None,
            Some("FOLLOW_PUSH_associated_push")
        ));
        assert!(hide_push_with_mask(
            FOLLOW,
            None,
            None,
            Some("Follow_Push_ASSOCIATED_x")
        ));
        assert!(!hide_push_with_mask(
            FOLLOW,
            None,
            None,
            Some("follow_push_associated")
        ));
    }

    #[test]
    fn hide_push_handles_null_and_blank_inputs() {
        assert!(!hide_push_with_mask(FOLLOW, None, None, None));
        assert!(!hide_push_with_mask(FOLLOW, Some(""), Some(""), Some("")));
        assert!(hide_push_with_mask(FOLLOW, None, Some("fans"), None));
        assert!(!hide_push_with_mask(ALL_ACTIVITY, None, None, Some("")));
    }
}
