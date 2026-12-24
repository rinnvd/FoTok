.class public final Ldev/fotok/bridge/FoTokNoticeRules;
.super Ljava/lang/Object;
.source "FoTokNoticeRules.java"

# static fields

.field private static final ALL:I = 0x800

.field private static final COMMENT:I = 0x80

.field private static final FOLLOW:I = 0x8

.field private static final KEYS:[Ljava/lang/String; = null

.field private static final MENTION:I = 0x10

.field private static final OTHER:I = 0x400

.field private static final POST:I = 0x100

.field private static final PREFIX:Ljava/lang/String; = "fotok.notifications.hide_"

.field private static final PROFILE:I = 0x200

.field private static final REPLY:I = 0x40

.field private static final REPOST_REPLY:I = 0x20

.field private static final TITLES:[Ljava/lang/String;

# direct methods

.method static constructor <clinit>()V
    .registers 12

    const-string v10, "other"

    const-string v11, "all_activity"

    const-string v0, "video_likes"

    const-string v1, "repost_likes"

    const-string v2, "comment_likes"

    const-string v3, "followers"

    const-string v4, "mentions"

    const-string v5, "repost_replies"

    const-string v6, "replies"

    const-string v7, "comments"

    const-string v8, "posts"

    const-string v9, "profile_views"

    filled-new-array/range {v0 .. v11}, [Ljava/lang/String;

    move-result-object v0

    sput-object v0, Ldev/fotok/bridge/FoTokNoticeRules;->KEYS:[Ljava/lang/String;

    const-string v8, "\u041f\u0440\u043e\u0447\u0430\u044f \u0430\u043a\u0442\u0438\u0432\u043d\u043e\u0441\u0442\u044c"

    const-string v9, "\u0421\u043a\u0440\u044b\u0442\u044c \u0432\u0441\u044e \u0430\u043a\u0442\u0438\u0432\u043d\u043e\u0441\u0442\u044c"

    const-string v1, "\u041d\u043e\u0432\u044b\u0435 \u043f\u043e\u0434\u043f\u0438\u0441\u0447\u0438\u043a\u0438"

    const-string v2, "\u0423\u043f\u043e\u043c\u0438\u043d\u0430\u043d\u0438\u044f \u0438 \u043e\u0442\u043c\u0435\u0442\u043a\u0438"

    const-string v3, "\u041e\u0442\u0432\u0435\u0442\u044b \u043d\u0430 \u0440\u0435\u043f\u043e\u0441\u0442\u044b"

    const-string v4, "\u041e\u0442\u0432\u0435\u0442\u044b \u043d\u0430 \u043a\u043e\u043c\u043c\u0435\u043d\u0442\u0430\u0440\u0438\u0438"

    const-string v5, "\u041a\u043e\u043c\u043c\u0435\u043d\u0442\u0430\u0440\u0438\u0438 \u043a \u043f\u0443\u0431\u043b\u0438\u043a\u0430\u0446\u0438\u044f\u043c"

    const-string v6, "\u041d\u043e\u0432\u044b\u0435 \u043f\u0443\u0431\u043b\u0438\u043a\u0430\u0446\u0438\u0438"

    const-string v7, "\u041f\u0440\u043e\u0441\u043c\u043e\u0442\u0440\u044b \u043f\u0440\u043e\u0444\u0438\u043b\u044f"

    filled-new-array/range {v1 .. v9}, [Ljava/lang/String;

    move-result-object v0

    sput-object v0, Ldev/fotok/bridge/FoTokNoticeRules;->TITLES:[Ljava/lang/String;

    return-void
.end method

.method private constructor <init>()V
    .registers 1

    invoke-direct {p0}, Ljava/lang/Object;-><init>()V

    return-void
.end method

.method public static addRows(Landroid/content/Context;Landroid/widget/LinearLayout;Z)V
    .registers 12

    const/4 v0, 0x3

    :goto_1
    sget-object v1, Ldev/fotok/bridge/FoTokNoticeRules;->KEYS:[Ljava/lang/String;

    array-length v1, v1

    if-ge v0, v1, :cond_3a

    invoke-static {p0, p2}, Ldev/fotok/bridge/FoTokUi;->divider(Landroid/content/Context;Z)Landroid/view/View;

    move-result-object v1

    invoke-virtual {p1, v1}, Landroid/widget/LinearLayout;->addView(Landroid/view/View;)V

    sget-object v1, Ldev/fotok/bridge/FoTokNoticeRules;->TITLES:[Ljava/lang/String;

    add-int/lit8 v2, v0, -0x3

    aget-object v4, v1, v2

    new-instance v1, Ljava/lang/StringBuilder;

    invoke-direct {v1}, Ljava/lang/StringBuilder;-><init>()V

    const-string v2, "fotok.notifications.hide_"

    invoke-virtual {v1, v2}, Ljava/lang/StringBuilder;->append(Ljava/lang/String;)Ljava/lang/StringBuilder;

    move-result-object v1

    sget-object v2, Ldev/fotok/bridge/FoTokNoticeRules;->KEYS:[Ljava/lang/String;

    aget-object v2, v2, v0

    invoke-virtual {v1, v2}, Ljava/lang/StringBuilder;->append(Ljava/lang/String;)Ljava/lang/StringBuilder;

    move-result-object v1

    invoke-virtual {v1}, Ljava/lang/StringBuilder;->toString()Ljava/lang/String;

    move-result-object v6

    const/4 v7, 0x0

    const-string v5, "\u0421\u043a\u0440\u044b\u0432\u0430\u0442\u044c \u0443\u0432\u0435\u0434\u043e\u043c\u043b\u0435\u043d\u0438\u044f"

    move-object v3, p0

    move v8, p2

    invoke-static/range {v3 .. v8}, Ldev/fotok/bridge/FoTokUi;->toggleRow(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;ZZ)Landroid/view/View;

    move-result-object p0

    invoke-virtual {p1, p0}, Landroid/widget/LinearLayout;->addView(Landroid/view/View;)V

    add-int/lit8 v0, v0, 0x1

    move-object p0, v3

    goto :goto_1

    :cond_3a
    return-void
.end method

.method static native category(Ljava/lang/String;)I
.end method

.method public static hideActivity(Lcom/ss/android/ugc/aweme/notice/repo/list/bean/BaseNotice;I)Z
    .registers 6

    and-int/lit16 v0, p1, 0x800

    const/4 v1, 0x1

    if-eqz v0, :cond_6

    return v1

    :cond_6
    iget-object v0, p0, Lcom/ss/android/ugc/aweme/notice/repo/list/bean/BaseNotice;->diggNotice:Lcom/ss/android/ugc/aweme/notice/repo/list/bean/DiggNotice;

    const/4 v2, 0x0

    if-eqz v0, :cond_c

    return v2

    :cond_c
    iget-object v0, p0, Lcom/ss/android/ugc/aweme/notice/repo/list/bean/BaseNotice;->atMe:Lcom/ss/android/ugc/aweme/notice/repo/list/bean/AtMe;

    if-nez v0, :cond_6e

    iget v0, p0, Lcom/ss/android/ugc/aweme/notice/repo/list/bean/BaseNotice;->type:I

    const/16 v3, 0x2d

    if-ne v0, v3, :cond_17

    goto :goto_6e

    :cond_17
    iget-object v0, p0, Lcom/ss/android/ugc/aweme/notice/repo/list/bean/BaseNotice;->followNotice:Lcom/ss/android/ugc/aweme/notice/repo/list/bean/FollowNotice;

    if-nez v0, :cond_6b

    iget-object v0, p0, Lcom/ss/android/ugc/aweme/notice/repo/list/bean/BaseNotice;->followApproveNotice:Lcom/ss/android/ugc/aweme/notice/repo/list/bean/FollowApproveNotice;

    if-nez v0, :cond_6b

    iget v0, p0, Lcom/ss/android/ugc/aweme/notice/repo/list/bean/BaseNotice;->type:I

    const/16 v3, 0x21

    if-eq v0, v3, :cond_6b

    iget v0, p0, Lcom/ss/android/ugc/aweme/notice/repo/list/bean/BaseNotice;->type:I

    const/16 v3, 0x17

    if-ne v0, v3, :cond_2c

    goto :goto_6b

    :cond_2c
    iget-object v0, p0, Lcom/ss/android/ugc/aweme/notice/repo/list/bean/BaseNotice;->commentNotice:Lcom/ss/android/ugc/aweme/notice/repo/list/bean/CommentNotice;

    if-eqz v0, :cond_50

    iget-object p0, p0, Lcom/ss/android/ugc/aweme/notice/repo/list/bean/BaseNotice;->commentNotice:Lcom/ss/android/ugc/aweme/notice/repo/list/bean/CommentNotice;

    iget-object v0, p0, Lcom/ss/android/ugc/aweme/notice/repo/list/bean/CommentNotice;->forwardId:Ljava/lang/String;

    invoke-static {v0}, Ldev/fotok/bridge/FoTokNoticeRules;->present(Ljava/lang/String;)Z

    move-result v0

    if-eqz v0, :cond_3d

    const/16 p0, 0x20

    goto :goto_4f

    :cond_3d
    iget-object v0, p0, Lcom/ss/android/ugc/aweme/notice/repo/list/bean/CommentNotice;->replyComment:Lcom/ss/android/ugc/aweme/comment/model/Comment;

    if-nez v0, :cond_4d

    iget-object p0, p0, Lcom/ss/android/ugc/aweme/notice/repo/list/bean/CommentNotice;->parentId:Ljava/lang/String;

    invoke-static {p0}, Ldev/fotok/bridge/FoTokNoticeRules;->present(Ljava/lang/String;)Z

    move-result p0

    if-eqz p0, :cond_4a

    goto :goto_4d

    :cond_4a
    const/16 p0, 0x80

    goto :goto_4f

    :cond_4d
    :goto_4d
    const/16 p0, 0x40

    :goto_4f
    goto :goto_70

    :cond_50
    iget-object v0, p0, Lcom/ss/android/ugc/aweme/notice/repo/list/bean/BaseNotice;->postNotice:Lcom/ss/android/ugc/aweme/notice/repo/list/bean/PostNotice;

    if-eqz v0, :cond_57

    const/16 p0, 0x100

    goto :goto_70

    :cond_57
    iget-object v0, p0, Lcom/ss/android/ugc/aweme/notice/repo/list/bean/BaseNotice;->checkProfileNotice:Lcom/ss/android/ugc/aweme/notice/repo/list/bean/CheckProfileNotice;

    if-eqz v0, :cond_5e

    const/16 p0, 0x200

    goto :goto_70

    :cond_5e
    invoke-virtual {p0}, Lcom/ss/android/ugc/aweme/notice/repo/list/bean/BaseNotice;->getAccountType()Ljava/lang/String;

    move-result-object p0

    invoke-static {p0}, Ldev/fotok/bridge/FoTokNoticeRules;->category(Ljava/lang/String;)I

    move-result p0

    if-nez p0, :cond_70

    const/16 p0, 0x400

    goto :goto_70

    :cond_6b
    :goto_6b
    const/16 p0, 0x8

    goto :goto_70

    :cond_6e
    :goto_6e
    const/16 p0, 0x10

    :cond_70
    :goto_70
    and-int/2addr p0, p1

    if-eqz p0, :cond_74

    goto :goto_75

    :cond_74
    move v1, v2

    :goto_75
    return v1
.end method

.method public static hidePush(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Z
    .registers 4

    invoke-static {p0}, Ldev/fotok/bridge/FoTokNoticeRules;->mask(Landroid/content/Context;)I

    move-result p0

    invoke-static {p0, p1, p2, p3}, Ldev/fotok/bridge/FoTokNoticeRules;->hidePushWithMask(ILjava/lang/String;Ljava/lang/String;Ljava/lang/String;)Z

    move-result p0

    return p0
.end method

.method static native hidePushWithMask(ILjava/lang/String;Ljava/lang/String;Ljava/lang/String;)Z
.end method

.method public static mask(Landroid/content/Context;)I
    .registers 7

    const/4 v0, 0x0

    if-nez p0, :cond_4

    return v0

    :cond_4
    const-string v1, "fotok"

    invoke-virtual {p0, v1, v0}, Landroid/content/Context;->getSharedPreferences(Ljava/lang/String;I)Landroid/content/SharedPreferences;

    move-result-object p0

    const-string v1, "fotok.enabled"

    const/4 v2, 0x1

    invoke-interface {p0, v1, v2}, Landroid/content/SharedPreferences;->getBoolean(Ljava/lang/String;Z)Z

    move-result v1

    if-nez v1, :cond_14

    return v0

    :cond_14
    nop

    move v1, v0

    move v3, v1

    :goto_17
    sget-object v4, Ldev/fotok/bridge/FoTokNoticeRules;->KEYS:[Ljava/lang/String;

    array-length v4, v4

    if-ge v1, v4, :cond_3f

    new-instance v4, Ljava/lang/StringBuilder;

    invoke-direct {v4}, Ljava/lang/StringBuilder;-><init>()V

    const-string v5, "fotok.notifications.hide_"

    invoke-virtual {v4, v5}, Ljava/lang/StringBuilder;->append(Ljava/lang/String;)Ljava/lang/StringBuilder;

    move-result-object v4

    sget-object v5, Ldev/fotok/bridge/FoTokNoticeRules;->KEYS:[Ljava/lang/String;

    aget-object v5, v5, v1

    invoke-virtual {v4, v5}, Ljava/lang/StringBuilder;->append(Ljava/lang/String;)Ljava/lang/StringBuilder;

    move-result-object v4

    invoke-virtual {v4}, Ljava/lang/StringBuilder;->toString()Ljava/lang/String;

    move-result-object v4

    invoke-interface {p0, v4, v0}, Landroid/content/SharedPreferences;->getBoolean(Ljava/lang/String;Z)Z

    move-result v4

    if-eqz v4, :cond_3c

    shl-int v4, v2, v1

    or-int/2addr v3, v4

    :cond_3c
    add-int/lit8 v1, v1, 0x1

    goto :goto_17

    :cond_3f
    return v3
.end method

.method private static present(Ljava/lang/String;)Z
    .registers 2

    if-eqz p0, :cond_12

    invoke-virtual {p0}, Ljava/lang/String;->isEmpty()Z

    move-result v0

    if-nez v0, :cond_12

    const-string v0, "0"

    invoke-virtual {v0, p0}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result p0

    if-nez p0, :cond_12

    const/4 p0, 0x1

    goto :goto_13

    :cond_12
    const/4 p0, 0x0

    :goto_13
    return p0
.end method
