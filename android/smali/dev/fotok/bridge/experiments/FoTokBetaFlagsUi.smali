.class public final Ldev/fotok/bridge/FoTokBetaFlagsUi;
.super Ljava/lang/Object;
.source "FoTokBetaFlagsUi.java"

.method private constructor <init>()V
    .registers 1

    invoke-direct {p0}, Ljava/lang/Object;-><init>()V

    return-void
.end method

.method private static addHeader(Landroid/content/Context;Landroid/widget/LinearLayout;ZLjava/lang/String;)V
    .registers 8

    invoke-static {p2}, Ldev/fotok/bridge/FoTokUi;->getTextSecondaryColor(Z)I

    move-result v0

    const/16 v1, 0xd

    const/4 v2, 0x1

    invoke-static {p0, p3, v1, v0, v2}, Ldev/fotok/bridge/FoTokUi;->text(Landroid/content/Context;Ljava/lang/String;III)Landroid/widget/TextView;

    move-result-object v0

    const/16 v1, 0xc

    invoke-static {p0, v1}, Ldev/fotok/bridge/FoTokUi;->dp(Landroid/content/Context;I)I

    move-result v1

    const/16 v2, 0x8

    invoke-static {p0, v2}, Ldev/fotok/bridge/FoTokUi;->dp(Landroid/content/Context;I)I

    move-result v2

    invoke-virtual {v0, v1, v2, v1, v2}, Landroid/widget/TextView;->setPadding(IIII)V

    invoke-virtual {p1, v0}, Landroid/widget/LinearLayout;->addView(Landroid/view/View;)V

    return-void
.end method

.method private static addNewThemeToggle(Landroid/content/Context;Landroid/widget/LinearLayout;Z)V
    .registers 9

    move-object v0, p0

    const-string v1, "Новая тема TikTok*"

    const-string v2, "Навигация, диалоги, профиль, комментарии и входящие"

    const-string v3, "fotok.quick.new_theme"

    const/4 v4, 0x1

    move v5, p2

    invoke-static/range {v0 .. v5}, Ldev/fotok/bridge/FoTokUi;->toggleRow(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;ZZ)Landroid/view/View;

    move-result-object v0

    invoke-virtual {p1, v0}, Landroid/widget/LinearLayout;->addView(Landroid/view/View;)V

    return-void
.end method

.method private static addNewProfileToggle(Landroid/content/Context;Landroid/widget/LinearLayout;Z)V
    .registers 9

    move-object v0, p0

    const-string v1, "Новый профиль TikTok*"

    const-string v2, "Имя слева, аватар справа и новые кнопки профиля"

    const-string v3, "fotok.quick.new_profile"

    const/4 v4, 0x1

    move v5, p2

    invoke-static/range {v0 .. v5}, Ldev/fotok/bridge/FoTokUi;->toggleRow(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;ZZ)Landroid/view/View;

    move-result-object v0

    invoke-virtual {p1, v0}, Landroid/widget/LinearLayout;->addView(Landroid/view/View;)V

    return-void
.end method

.method private static addProfileBannerToggle(Landroid/content/Context;Landroid/widget/LinearLayout;Z)V
    .registers 9

    move-object v0, p0

    const-string v1, "Баннеры профиля*"

    const-string v2, "Обложка в шапке профиля; работает вместе с новым профилем"

    const-string v3, "fotok.quick.profile_banner"

    const/4 v4, 0x1

    move v5, p2

    invoke-static/range {v0 .. v5}, Ldev/fotok/bridge/FoTokUi;->toggleRow(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;ZZ)Landroid/view/View;

    move-result-object v0

    invoke-virtual {p1, v0}, Landroid/widget/LinearLayout;->addView(Landroid/view/View;)V

    return-void
.end method

.method public static betaFlagsPage(Landroid/app/Activity;)Landroid/view/View;
    .registers 14

    invoke-static {p0}, Ldev/fotok/bridge/FoTokUi;->isDarkMode(Landroid/content/Context;)Z

    move-result v0

    new-instance v1, Landroid/widget/LinearLayout;

    invoke-direct {v1, p0}, Landroid/widget/LinearLayout;-><init>(Landroid/content/Context;)V

    const/4 v2, 0x1

    invoke-virtual {v1, v2}, Landroid/widget/LinearLayout;->setOrientation(I)V

    invoke-static {v0}, Ldev/fotok/bridge/FoTokUi;->getBgColor(Z)I

    move-result v3

    invoke-virtual {v1, v3}, Landroid/widget/LinearLayout;->setBackgroundColor(I)V

    invoke-static {p0, v0}, Ldev/fotok/bridge/FoTokUi;->toolbar(Landroid/app/Activity;Z)Landroid/view/View;

    move-result-object v3

    invoke-virtual {v1, v3}, Landroid/widget/LinearLayout;->addView(Landroid/view/View;)V

    new-instance v3, Landroid/widget/ScrollView;

    invoke-direct {v3, p0}, Landroid/widget/ScrollView;-><init>(Landroid/content/Context;)V

    invoke-virtual {v3, v2}, Landroid/widget/ScrollView;->setFillViewport(Z)V

    new-instance v4, Landroid/widget/LinearLayout;

    invoke-direct {v4, p0}, Landroid/widget/LinearLayout;-><init>(Landroid/content/Context;)V

    invoke-virtual {v4, v2}, Landroid/widget/LinearLayout;->setOrientation(I)V

    const/16 v2, 0x10

    invoke-static {p0, v2}, Ldev/fotok/bridge/FoTokUi;->dp(Landroid/content/Context;I)I

    move-result v5

    invoke-virtual {v4, v5, v5, v5, v5}, Landroid/widget/LinearLayout;->setPadding(IIII)V

    new-instance v5, Landroid/widget/LinearLayout;

    invoke-direct {v5, p0}, Landroid/widget/LinearLayout;-><init>(Landroid/content/Context;)V

    invoke-static {p0, v5, v0}, Ldev/fotok/bridge/FoTokUi;->styleCard(Landroid/content/Context;Landroid/widget/LinearLayout;Z)V

    const-string v6, "FoTok presets"

    invoke-static {p0, v5, v0, v6}, Ldev/fotok/bridge/FoTokBetaFlagsUi;->addHeader(Landroid/content/Context;Landroid/widget/LinearLayout;ZLjava/lang/String;)V

    invoke-static {p0, v5, v0}, Ldev/fotok/bridge/FoTokBetaFlagsUi;->addNewThemeToggle(Landroid/content/Context;Landroid/widget/LinearLayout;Z)V

    invoke-static {p0, v5, v0}, Ldev/fotok/bridge/FoTokBetaFlagsUi;->addNewProfileToggle(Landroid/content/Context;Landroid/widget/LinearLayout;Z)V

    invoke-static {p0, v5, v0}, Ldev/fotok/bridge/FoTokBetaFlagsUi;->addProfileBannerToggle(Landroid/content/Context;Landroid/widget/LinearLayout;Z)V

    invoke-virtual {v4, v5}, Landroid/widget/LinearLayout;->addView(Landroid/view/View;)V

    invoke-static {p0, v4, v2}, Ldev/fotok/bridge/FoTokUi;->addGap(Landroid/content/Context;Landroid/widget/LinearLayout;I)V

    invoke-virtual {v3, v4}, Landroid/widget/ScrollView;->addView(Landroid/view/View;)V

    new-instance p0, Landroid/widget/LinearLayout$LayoutParams;

    const/4 v0, 0x0

    const/high16 v2, 0x3f800000    # 1.0f

    const/4 v4, -0x1

    invoke-direct {p0, v4, v0, v2}, Landroid/widget/LinearLayout$LayoutParams;-><init>(IIF)V

    invoke-virtual {v1, v3, p0}, Landroid/widget/LinearLayout;->addView(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V

    return-object v1
.end method
