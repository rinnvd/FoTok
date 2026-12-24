.class public final Ldev/fotok/bridge/FoTokLanguage;
.super Ljava/lang/Object;
.source "FoTokLanguage.java"

.field public static final AUTO:Ljava/lang/String; = "auto"

.field public static final ENGLISH:Ljava/lang/String; = "en"

.field private static final ENGLISH_TEXT:[[Ljava/lang/String;

.field public static final INDONESIAN:Ljava/lang/String; = "id"

.field private static final KEY_LANGUAGE:Ljava/lang/String; = "fotok.ui.language"

.field private static final PREFERENCES:Ljava/lang/String; = "fotok"

.field private static final RUSSIAN_TEXT:[[Ljava/lang/String;

.field private static applicationContext:Landroid/content/Context;

.method static constructor <clinit>()V
    .registers 24

    # __FOTOK_LANGUAGE_TABLES__

    return-void
.end method

.method private constructor <init>()V
    .registers 1

    .line 513
    invoke-direct {p0}, Ljava/lang/Object;-><init>()V

    return-void
.end method

.method public static init(Landroid/content/Context;)V
    .registers 2

    if-eqz p0, :done

    invoke-virtual {p0}, Landroid/content/Context;->getApplicationContext()Landroid/content/Context;

    move-result-object v0

    if-nez v0, :save

    move-object v0, p0

    :save
    sput-object v0, Ldev/fotok/bridge/FoTokLanguage;->applicationContext:Landroid/content/Context;

    :done
    return-void
.end method

.method public static context()Landroid/content/Context;
    .registers 1

    sget-object v0, Ldev/fotok/bridge/FoTokLanguage;->applicationContext:Landroid/content/Context;

    return-object v0
.end method

.method private static detectTikTokLanguage(Landroid/content/Context;)Ljava/lang/String;
    .registers 3

    .line 640
    invoke-virtual {p0}, Landroid/content/Context;->getResources()Landroid/content/res/Resources;

    move-result-object p0

    invoke-virtual {p0}, Landroid/content/res/Resources;->getConfiguration()Landroid/content/res/Configuration;

    move-result-object p0

    .line 642
    sget v0, Landroid/os/Build$VERSION;->SDK_INT:I

    const/16 v1, 0x18

    if-lt v0, v1, :cond_24

    .line 643
    invoke-virtual {p0}, Landroid/content/res/Configuration;->getLocales()Landroid/os/LocaleList;

    move-result-object v0

    invoke-virtual {v0}, Landroid/os/LocaleList;->isEmpty()Z

    move-result v0

    if-nez v0, :cond_22

    .line 644
    invoke-virtual {p0}, Landroid/content/res/Configuration;->getLocales()Landroid/os/LocaleList;

    move-result-object p0

    const/4 v0, 0x0

    invoke-virtual {p0, v0}, Landroid/os/LocaleList;->get(I)Ljava/util/Locale;

    move-result-object p0

    goto :goto_26

    :cond_22
    const/4 p0, 0x0

    goto :goto_26

    .line 647
    :cond_24
    iget-object p0, p0, Landroid/content/res/Configuration;->locale:Ljava/util/Locale;

    :goto_26
    if-eqz p0, :cond_34

    .line 649
    invoke-virtual {p0}, Ljava/util/Locale;->getLanguage()Ljava/lang/String;

    move-result-object v0

    if-nez v0, :cond_2f

    goto :goto_34

    .line 652
    :cond_2f
    invoke-virtual {p0}, Ljava/util/Locale;->getLanguage()Ljava/lang/String;

    move-result-object p0

    return-object p0

    .line 650
    :cond_34
    :goto_34
    const-string p0, "en"

    return-object p0
.end method

.method private static effective(Landroid/content/Context;)Ljava/lang/String;
    .registers 3

    .line 621
    invoke-static {p0}, Ldev/fotok/bridge/FoTokLanguage;->selected(Landroid/content/Context;)Ljava/lang/String;

    move-result-object v0

    .line 622
    const-string v1, "auto"

    invoke-virtual {v1, v0}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result v1

    if-nez v1, :cond_d

    return-object v0

    .line 625
    :cond_d
    invoke-static {p0}, Ldev/fotok/bridge/FoTokLanguage;->detectTikTokLanguage(Landroid/content/Context;)Ljava/lang/String;

    move-result-object p0

    const-string v0, "id"

    invoke-virtual {v0, p0}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result v1

    if-nez v1, :check_legacy_indonesian

    return-object v0

    :check_legacy_indonesian
    const-string v0, "in"

    invoke-virtual {v0, p0}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result v1

    if-nez v1, :use_english

    const-string p0, "id"

    return-object p0

    :use_english
    const-string p0, "en"

    return-object p0
.end method

.method public static code(Landroid/content/Context;)Ljava/lang/String;
    .registers 1

    invoke-static {p0}, Ldev/fotok/bridge/FoTokLanguage;->effective(Landroid/content/Context;)Ljava/lang/String;

    move-result-object p0

    return-object p0
.end method

.method private static english(Ljava/lang/String;)Ljava/lang/String;
    .registers 4

    .line 677
    sget-object v0, Ldev/fotok/bridge/FoTokLanguage;->ENGLISH_TEXT:[[Ljava/lang/String;

    const/4 v1, 0x0

    const/4 v2, 0x1

    invoke-static {v0, p0, v1, v2}, Ldev/fotok/bridge/FoTokLanguage;->translate([[Ljava/lang/String;Ljava/lang/String;II)Ljava/lang/String;

    move-result-object v0

    .line 678
    invoke-virtual {p0, v0}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result v1

    if-nez v1, :cond_f

    return-object v0

    .line 681
    :cond_f
    const-string v0, "\u0410\u043a\u0442\u0438\u0432\u043d\u043e: "

    invoke-virtual {p0, v0}, Ljava/lang/String;->startsWith(Ljava/lang/String;)Z

    move-result v0

    if-eqz v0, :cond_2c

    .line 682
    new-instance v0, Ljava/lang/StringBuilder;

    const-string v1, "Active: "

    invoke-direct {v0, v1}, Ljava/lang/StringBuilder;-><init>(Ljava/lang/String;)V

    const/16 v1, 0x9

    invoke-virtual {p0, v1}, Ljava/lang/String;->substring(I)Ljava/lang/String;

    move-result-object p0

    invoke-virtual {v0, p0}, Ljava/lang/StringBuilder;->append(Ljava/lang/String;)Ljava/lang/StringBuilder;

    invoke-virtual {v0}, Ljava/lang/StringBuilder;->toString()Ljava/lang/String;

    move-result-object p0

    return-object p0

    .line 684
    :cond_2c
    const-string v0, "\u0421\u043e\u0445\u0440\u0430\u043d\u044f\u0442\u044c \u043a\u0430\u043a "

    invoke-virtual {p0, v0}, Ljava/lang/String;->startsWith(Ljava/lang/String;)Z

    move-result v0

    if-eqz v0, :cond_48

    .line 685
    new-instance v0, Ljava/lang/StringBuilder;

    const-string v1, "Save as "

    invoke-direct {v0, v1}, Ljava/lang/StringBuilder;-><init>(Ljava/lang/String;)V

    const/16 v1, 0xe

    invoke-virtual {p0, v1}, Ljava/lang/String;->substring(I)Ljava/lang/String;

    move-result-object p0

    invoke-virtual {v0, p0}, Ljava/lang/StringBuilder;->append(Ljava/lang/String;)Ljava/lang/StringBuilder;

    invoke-virtual {v0}, Ljava/lang/StringBuilder;->toString()Ljava/lang/String;

    move-result-object p0

    :cond_48
    return-object p0
.end method

.method public static fromIndex(I)Ljava/lang/String;
    .registers 2

    const/4 v0, 0x1

    if-ne p0, v0, :one

    const/4 v0, 0x2

    if-ne p0, v0, :two

    const-string p0, "auto"

    return-object p0

    :one
    const-string p0, "en"

    return-object p0

    :two
    const-string p0, "id"

    return-object p0
.end method

.method private static localized(Ljava/lang/String;)Ljava/lang/String;
    .registers 7

    invoke-static {p0}, Ldev/fotok/bridge/FoTokLanguage;->english(Ljava/lang/String;)Ljava/lang/String;

    move-result-object v0

    sget-object v1, Ldev/fotok/bridge/FoTokLanguage;->ENGLISH_TEXT:[[Ljava/lang/String;

    const/4 v2, 0x1

    const/4 v3, 0x2

    invoke-static {v1, v0, v2, v3}, Ldev/fotok/bridge/FoTokLanguage;->translate([[Ljava/lang/String;Ljava/lang/String;II)Ljava/lang/String;

    move-result-object v3

    invoke-virtual {v0, v3}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result v4

    if-nez v4, :cond_fallback

    return-object v3

    :cond_fallback
    sget-object v1, Ldev/fotok/bridge/FoTokLanguage;->RUSSIAN_TEXT:[[Ljava/lang/String;

    const/4 v2, 0x0

    const/4 v3, 0x1

    invoke-static {v1, v0, v2, v3}, Ldev/fotok/bridge/FoTokLanguage;->translate([[Ljava/lang/String;Ljava/lang/String;II)Ljava/lang/String;

    move-result-object v3

    invoke-virtual {v0, v3}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result v4

    if-nez v4, :cond_prefix

    return-object v3

    :cond_prefix
    const-string v3, "Active: "

    invoke-virtual {v0, v3}, Ljava/lang/String;->startsWith(Ljava/lang/String;)Z

    move-result v4

    if-eqz v4, :cond_save

    sget-object v1, Ldev/fotok/bridge/FoTokLanguage;->ENGLISH_TEXT:[[Ljava/lang/String;

    const/4 v2, 0x1

    const/4 v4, 0x2

    invoke-static {v1, v3, v2, v4}, Ldev/fotok/bridge/FoTokLanguage;->translate([[Ljava/lang/String;Ljava/lang/String;II)Ljava/lang/String;

    move-result-object v3

    new-instance v1, Ljava/lang/StringBuilder;

    invoke-direct {v1}, Ljava/lang/StringBuilder;-><init>()V

    invoke-virtual {v1, v3}, Ljava/lang/StringBuilder;->append(Ljava/lang/String;)Ljava/lang/StringBuilder;

    const/16 v2, 0x8

    invoke-virtual {v0, v2}, Ljava/lang/String;->substring(I)Ljava/lang/String;

    move-result-object v0

    invoke-virtual {v1, v0}, Ljava/lang/StringBuilder;->append(Ljava/lang/String;)Ljava/lang/StringBuilder;

    invoke-virtual {v1}, Ljava/lang/StringBuilder;->toString()Ljava/lang/String;

    move-result-object p0

    return-object p0

    :cond_save
    const-string v3, "Save as "

    invoke-virtual {v0, v3}, Ljava/lang/String;->startsWith(Ljava/lang/String;)Z

    move-result v4

    if-eqz v4, :cond_done

    sget-object v1, Ldev/fotok/bridge/FoTokLanguage;->ENGLISH_TEXT:[[Ljava/lang/String;

    const/4 v2, 0x1

    const/4 v4, 0x2

    invoke-static {v1, v3, v2, v4}, Ldev/fotok/bridge/FoTokLanguage;->translate([[Ljava/lang/String;Ljava/lang/String;II)Ljava/lang/String;

    move-result-object v3

    new-instance v1, Ljava/lang/StringBuilder;

    invoke-direct {v1}, Ljava/lang/StringBuilder;-><init>()V

    invoke-virtual {v1, v3}, Ljava/lang/StringBuilder;->append(Ljava/lang/String;)Ljava/lang/StringBuilder;

    const/16 v2, 0x8

    invoke-virtual {v0, v2}, Ljava/lang/String;->substring(I)Ljava/lang/String;

    move-result-object v0

    invoke-virtual {v1, v0}, Ljava/lang/StringBuilder;->append(Ljava/lang/String;)Ljava/lang/StringBuilder;

    invoke-virtual {v1}, Ljava/lang/StringBuilder;->toString()Ljava/lang/String;

    move-result-object p0

    return-object p0

    :cond_done
    return-object p0
.end method

.method private static normalize(Ljava/lang/String;)Ljava/lang/String;
    .registers 2

    const-string v0, "en"

    invoke-virtual {v0, p0}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result v0

    if-nez v0, :check_id

    return-object p0

    :check_id
    const-string v0, "id"

    invoke-virtual {v0, p0}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result v0

    if-nez v0, :auto

    return-object p0

    :auto
    const-string p0, "auto"

    return-object p0
.end method

.method public static options(Landroid/content/Context;)[Ljava/lang/String;
    .registers 5

    const-string v0, "Automatic"

    invoke-static {p0, v0}, Ldev/fotok/bridge/FoTokLanguage;->text(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/String;

    move-result-object v1

    const-string v2, "English"

    const-string v3, "Bahasa Indonesia"

    filled-new-array {v1, v2, v3}, [Ljava/lang/String;

    move-result-object p0

    return-object p0
.end method


.method public static save(Landroid/content/Context;Ljava/lang/String;)V
    .registers 4

    .line 527
    const-string v0, "fotok"

    const/4 v1, 0x0

    .line 528
    invoke-virtual {p0, v0, v1}, Landroid/content/Context;->getSharedPreferences(Ljava/lang/String;I)Landroid/content/SharedPreferences;

    move-result-object p0

    .line 529
    invoke-interface {p0}, Landroid/content/SharedPreferences;->edit()Landroid/content/SharedPreferences$Editor;

    move-result-object p0

    const-string v0, "fotok.ui.language"

    .line 530
    invoke-static {p1}, Ldev/fotok/bridge/FoTokLanguage;->normalize(Ljava/lang/String;)Ljava/lang/String;

    move-result-object p1

    invoke-interface {p0, v0, p1}, Landroid/content/SharedPreferences$Editor;->putString(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;

    move-result-object p0

    .line 531
    invoke-interface {p0}, Landroid/content/SharedPreferences$Editor;->apply()V

    return-void
.end method

.method public static selected(Landroid/content/Context;)Ljava/lang/String;
    .registers 3

    .line 535
    const-string v0, "fotok"

    const/4 v1, 0x0

    .line 536
    invoke-virtual {p0, v0, v1}, Landroid/content/Context;->getSharedPreferences(Ljava/lang/String;I)Landroid/content/SharedPreferences;

    move-result-object p0

    .line 537
    const-string v0, "fotok.ui.language"

    const-string v1, "auto"

    invoke-interface {p0, v0, v1}, Landroid/content/SharedPreferences;->getString(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;

    move-result-object p0

    invoke-static {p0}, Ldev/fotok/bridge/FoTokLanguage;->normalize(Ljava/lang/String;)Ljava/lang/String;

    move-result-object p0

    return-object p0
.end method

.method public static selectedIndex(Landroid/content/Context;)I
    .registers 2

    invoke-static {p0}, Ldev/fotok/bridge/FoTokLanguage;->selected(Landroid/content/Context;)Ljava/lang/String;

    move-result-object p0

    const-string v0, "en"

    invoke-virtual {v0, p0}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result v0

    if-eqz v0, :check_id

    const/4 p0, 0x1

    return p0

    :check_id
    const-string v0, "id"

    invoke-virtual {v0, p0}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result p0

    if-eqz p0, :auto

    const/4 p0, 0x2

    return p0

    :auto
    const/4 p0, 0x0

    return p0
.end method

.method public static summary(Landroid/content/Context;)Ljava/lang/String;
    .registers 3

    invoke-static {p0}, Ldev/fotok/bridge/FoTokLanguage;->selected(Landroid/content/Context;)Ljava/lang/String;

    move-result-object v0

    const-string v1, "en"

    invoke-virtual {v1, v0}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result v1

    if-eqz v1, :check_id

    const-string p0, "English"

    return-object p0

    :check_id
    const-string v1, "id"

    invoke-virtual {v1, v0}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result v0

    if-eqz v0, :auto

    const-string p0, "Bahasa Indonesia"

    return-object p0

    :auto
    const-string v0, "Automatic"

    invoke-static {p0, v0}, Ldev/fotok/bridge/FoTokLanguage;->text(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/String;

    move-result-object p0

    return-object p0
.end method

.method public static text(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/String;
    .registers 3

    if-eqz p1, :return_source

    invoke-virtual {p1}, Ljava/lang/String;->isEmpty()Z

    move-result v0

    if-eqz v0, :resolve_language

    return-object p1

    :resolve_language
    invoke-static {p0}, Ldev/fotok/bridge/FoTokLanguage;->effective(Landroid/content/Context;)Ljava/lang/String;

    move-result-object p0

    const-string v0, "en"

    invoke-virtual {v0, p0}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result v0

    if-eqz v0, :localized

    invoke-static {p1}, Ldev/fotok/bridge/FoTokLanguage;->english(Ljava/lang/String;)Ljava/lang/String;

    move-result-object p0

    return-object p0

    :localized
    invoke-static {p1}, Ldev/fotok/bridge/FoTokLanguage;->localized(Ljava/lang/String;)Ljava/lang/String;

    move-result-object p0

    return-object p0

    :return_source
    return-object p1
.end method

.method public static text(Ljava/lang/String;)Ljava/lang/String;
    .registers 2

    sget-object v0, Ldev/fotok/bridge/FoTokLanguage;->applicationContext:Landroid/content/Context;

    if-nez v0, :translate

    return-object p0

    :translate
    invoke-static {v0, p0}, Ldev/fotok/bridge/FoTokLanguage;->text(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/String;

    move-result-object p0

    return-object p0
.end method

.method private static translate([[Ljava/lang/String;Ljava/lang/String;II)Ljava/lang/String;
    .registers 8

    .line 668
    array-length v0, p0

    const/4 v1, 0x0

    :goto_2
    if-ge v1, v0, :cond_14

    aget-object v2, p0, v1

    .line 669
    aget-object v3, v2, p2

    invoke-virtual {v3, p1}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result v3

    if-eqz v3, :cond_11

    .line 670
    aget-object p0, v2, p3

    return-object p0

    :cond_11
    add-int/lit8 v1, v1, 0x1

    goto :goto_2

    :cond_14
    return-object p1
.end method
