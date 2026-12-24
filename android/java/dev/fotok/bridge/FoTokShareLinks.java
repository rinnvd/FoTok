package dev.fotok.bridge;

import com.ss.android.ugc.aweme.feed.model.Aweme;
import com.ss.android.ugc.aweme.feed.model.AwemeExtKt;
import com.ss.android.ugc.aweme.profile.model.User;
import com.ss.android.ugc.aweme.share.base.model.BaseSharePackage;
import com.ss.android.ugc.aweme.share.improve.pkg.AwemeSharePackage;
import com.ss.android.ugc.aweme.share.improve.pkg.UserSharePackage;
import java.util.regex.Pattern;

/** Builds public TikTok links before the share sheet requests a shortened URL. */
public final class FoTokShareLinks {
  private static final String ORIGIN = "https://www.tiktok.com";
  private static final Pattern USERNAME = Pattern.compile("[\\p{L}\\p{M}\\p{N}._]+");
  private static final Pattern ID = Pattern.compile("[0-9]+");

  private FoTokShareLinks() {}

  /** A null result delegates to the original share flow, including its error handling. */
  public static String direct(String url, BaseSharePackage item) {
    if (!FoTokContentControls.isEnabled("fotok.links.clean_share")) {
      return null;
    }
    return directNative(url, modelPath(item));
  }

  private static native String directNative(String url, String modelPath);

  private static String modelPath(BaseSharePackage item) {
    if (item instanceof AwemeSharePackage) {
      Aweme post = ((AwemeSharePackage) item).aweme;
      if (post != null && post.getAuthor() != null && validId(post.getAid())) {
        String profile = profilePath(post.getAuthor());
        if (profile != null) {
          return profile + (AwemeExtKt.isPhotoMode(post) ? "/photo/" : "/video/") + post.getAid();
        }
      }
    } else if (item instanceof UserSharePackage) {
      return profilePath(((UserSharePackage) item).user);
    }
    if (item == null || item.extras == null) {
      return null;
    }
    if ("challenge".equals(item.itemType)) {
      String tag = item.extras.getString("challenge_name");
      if (tag != null && !tag.isEmpty()) {
        return "/tag/" + android.net.Uri.encode(tag);
      }
    } else if ("music".equals(item.itemType) && validId(item.identifier)) {
      String name = item.extras.getString("music_name");
      if (name != null && !name.isEmpty()) {
        return "/music/" + android.net.Uri.encode(name.replace(' ', '-')) + "-" + item.identifier;
      }
    }
    return null;
  }

  /** The share sheet may append attribution a second time after choosing the URL. */
  public static String finish(String url) {
    String direct = direct(url, null);
    return direct == null ? url : direct;
  }

  public static String profile(User user) {
    if (!FoTokContentControls.isEnabled("fotok.links.clean_share")) {
      return null;
    }
    String path = profilePath(user);
    return path == null ? null : ORIGIN + path;
  }

  private static String profilePath(User user) {
    String username = user == null ? null : user.getUniqueId();
    return username != null && USERNAME.matcher(username).matches() ? "/@" + username : null;
  }

  private static boolean validId(String value) {
    return value != null && ID.matcher(value).matches();
  }

}
