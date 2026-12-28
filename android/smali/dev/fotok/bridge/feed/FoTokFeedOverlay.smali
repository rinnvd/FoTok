.class public final Ldev/fotok/bridge/FoTokFeedOverlay;
.super Ljava/lang/Object;
.source "FoTokFeedOverlay.java"
.implements Landroid/content/SharedPreferences$OnSharedPreferenceChangeListener;
.annotation system Ldalvik/annotation/MemberClasses;
    value = {
        Ldev/fotok/bridge/FoTokFeedOverlay$PreDraw;
    }
.end annotation

# static fields

.field private static final BUTTONS:Ljava/lang/String; = "buttons"

.field private static final CAPTION:Ljava/lang/String; = "caption"

.field private static final ENABLED:Ljava/lang/String; = "fotok.enabled"

.field private static final HIDE_BUTTONS:Ljava/lang/String; = "fotok.feed.hide_buttons"

.field private static final HIDE_CAPTION:Ljava/lang/String; = "fotok.feed.hide_caption"

.field private static final HIDE_MUSIC:Ljava/lang/String; = "fotok.feed.hide_music"

.field private static final INSTANCE:Ldev/fotok/bridge/FoTokFeedOverlay; = null

.field private static final LISTENERS:Ljava/util/WeakHashMap; = null
    .annotation system Ldalvik/annotation/Signature;
        value = {
            "Ljava/util/WeakHashMap<",
            "Landroid/view/View;",
            "Ldev/fotok/bridge/FoTokFeedOverlay$PreDraw;",
            ">;"
        }
    .end annotation
.end field

.field private static final MUSIC:Ljava/lang/String; = "music"

.field private static final OURS:Ljava/util/WeakHashMap; = null
    .annotation system Ldalvik/annotation/Signature;
        value = {
            "Ljava/util/WeakHashMap<",
            "Landroid/view/View;",
            "Ljava/lang/Boolean;",
            ">;"
        }
    .end annotation
.end field

.field private static final PARTS:Ljava/util/WeakHashMap; = null
    .annotation system Ldalvik/annotation/Signature;
        value = {
            "Ljava/util/WeakHashMap<",
            "Landroid/view/View;",
            "Ljava/lang/String;",
            ">;"
        }
    .end annotation
.end field

.field private static final PREFS:Ljava/lang/String; = "fotok"

.field private static buttons:Z

.field private static caption:Z

.field private static enabled:Z

.field private static music:Z

.field private static prefs:Landroid/content/SharedPreferences;

# direct methods

.method static constructor <clinit>()V
    .registers 1

    new-instance v0, Ldev/fotok/bridge/FoTokFeedOverlay;

    invoke-direct {v0}, Ldev/fotok/bridge/FoTokFeedOverlay;-><init>()V

    sput-object v0, Ldev/fotok/bridge/FoTokFeedOverlay;->INSTANCE:Ldev/fotok/bridge/FoTokFeedOverlay;

    new-instance v0, Ljava/util/WeakHashMap;

    invoke-direct {v0}, Ljava/util/WeakHashMap;-><init>()V

    sput-object v0, Ldev/fotok/bridge/FoTokFeedOverlay;->PARTS:Ljava/util/WeakHashMap;

    new-instance v0, Ljava/util/WeakHashMap;

    invoke-direct {v0}, Ljava/util/WeakHashMap;-><init>()V

    sput-object v0, Ldev/fotok/bridge/FoTokFeedOverlay;->OURS:Ljava/util/WeakHashMap;

    new-instance v0, Ljava/util/WeakHashMap;

    invoke-direct {v0}, Ljava/util/WeakHashMap;-><init>()V

    sput-object v0, Ldev/fotok/bridge/FoTokFeedOverlay;->LISTENERS:Ljava/util/WeakHashMap;

    return-void
.end method

.method private constructor <init>()V
    .registers 1

    invoke-direct {p0}, Ljava/lang/Object;-><init>()V

    return-void
.end method

.method static synthetic access$000(Landroid/view/View;)Z
    .registers 1

    invoke-static {p0}, Ldev/fotok/bridge/FoTokFeedOverlay;->enforce(Landroid/view/View;)Z

    move-result p0

    return p0
.end method

.method private static anyWanted()Z
    .registers 1

    sget-boolean v0, Ldev/fotok/bridge/FoTokFeedOverlay;->buttons:Z

    if-nez v0, :cond_f

    sget-boolean v0, Ldev/fotok/bridge/FoTokFeedOverlay;->music:Z

    if-nez v0, :cond_f

    sget-boolean v0, Ldev/fotok/bridge/FoTokFeedOverlay;->caption:Z

    if-eqz v0, :cond_d

    goto :goto_f

    :cond_d
    const/4 v0, 0x0

    goto :goto_10

    :cond_f
    :goto_f
    const/4 v0, 0x1

    :goto_10
    return v0
.end method

.method private static attach(Landroid/view/View;)V
    .registers 3

    sget-object v0, Ldev/fotok/bridge/FoTokFeedOverlay;->LISTENERS:Ljava/util/WeakHashMap;

    invoke-virtual {v0, p0}, Ljava/util/WeakHashMap;->containsKey(Ljava/lang/Object;)Z

    move-result v0

    if-eqz v0, :cond_9

    return-void

    :cond_9
    new-instance v0, Ldev/fotok/bridge/FoTokFeedOverlay$PreDraw;

    invoke-direct {v0, p0}, Ldev/fotok/bridge/FoTokFeedOverlay$PreDraw;-><init>(Landroid/view/View;)V

    sget-object v1, Ldev/fotok/bridge/FoTokFeedOverlay;->LISTENERS:Ljava/util/WeakHashMap;

    invoke-virtual {v1, p0, v0}, Ljava/util/WeakHashMap;->put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;

    invoke-virtual {p0}, Landroid/view/View;->getViewTreeObserver()Landroid/view/ViewTreeObserver;

    move-result-object p0

    invoke-virtual {p0, v0}, Landroid/view/ViewTreeObserver;->addOnPreDrawListener(Landroid/view/ViewTreeObserver$OnPreDrawListener;)V

    return-void
.end method

.method public static bind(Landroid/view/View;Ljava/lang/String;)V
    .registers 3

    if-eqz p0, :cond_33

    if-nez p1, :cond_5

    goto :goto_33

    :cond_5
    const-string v0, "buttons"

    invoke-virtual {v0, p1}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result v0

    if-nez v0, :cond_1e

    const-string v0, "music"

    invoke-virtual {v0, p1}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result v0

    if-nez v0, :cond_1e

    const-string v0, "caption"

    invoke-virtual {v0, p1}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result v0

    if-nez v0, :cond_1e

    return-void

    :cond_1e
    invoke-static {p0}, Ldev/fotok/bridge/FoTokFeedOverlay;->ensurePrefs(Landroid/view/View;)V

    sget-object v0, Ldev/fotok/bridge/FoTokFeedOverlay;->PARTS:Ljava/util/WeakHashMap;

    invoke-virtual {v0, p0, p1}, Ljava/util/WeakHashMap;->put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;

    invoke-static {}, Ldev/fotok/bridge/FoTokFeedOverlay;->anyWanted()Z

    move-result p1

    if-eqz p1, :cond_2f

    invoke-static {p0}, Ldev/fotok/bridge/FoTokFeedOverlay;->attach(Landroid/view/View;)V

    :cond_2f
    invoke-static {p0}, Ldev/fotok/bridge/FoTokFeedOverlay;->enforce(Landroid/view/View;)Z

    return-void

    :cond_33
    :goto_33
    return-void
.end method

.method private static detach(Landroid/view/View;)V
    .registers 3

    sget-object v0, Ldev/fotok/bridge/FoTokFeedOverlay;->LISTENERS:Ljava/util/WeakHashMap;

    invoke-virtual {v0, p0}, Ljava/util/WeakHashMap;->remove(Ljava/lang/Object;)Ljava/lang/Object;

    move-result-object v0

    check-cast v0, Ldev/fotok/bridge/FoTokFeedOverlay$PreDraw;

    if-nez v0, :cond_b

    return-void

    :cond_b
    invoke-virtual {p0}, Landroid/view/View;->getViewTreeObserver()Landroid/view/ViewTreeObserver;

    move-result-object p0

    invoke-virtual {p0}, Landroid/view/ViewTreeObserver;->isAlive()Z

    move-result v1

    if-eqz v1, :cond_18

    invoke-virtual {p0, v0}, Landroid/view/ViewTreeObserver;->removeOnPreDrawListener(Landroid/view/ViewTreeObserver$OnPreDrawListener;)V

    :cond_18
    return-void
.end method

.method private static enforce(Landroid/view/View;)Z
    .registers 4

    sget-object v0, Ldev/fotok/bridge/FoTokFeedOverlay;->PARTS:Ljava/util/WeakHashMap;

    invoke-virtual {v0, p0}, Ljava/util/WeakHashMap;->get(Ljava/lang/Object;)Ljava/lang/Object;

    move-result-object v0

    check-cast v0, Ljava/lang/String;

    const/4 v1, 0x0

    if-nez v0, :cond_c

    return v1

    :cond_c
    invoke-static {v0}, Ldev/fotok/bridge/FoTokFeedOverlay;->wanted(Ljava/lang/String;)Z

    move-result v0

    const/4 v2, 0x4

    if-eqz v0, :cond_26

    invoke-virtual {p0}, Landroid/view/View;->getVisibility()I

    move-result v0

    if-nez v0, :cond_25

    sget-object v0, Ldev/fotok/bridge/FoTokFeedOverlay;->OURS:Ljava/util/WeakHashMap;

    sget-object v1, Ljava/lang/Boolean;->TRUE:Ljava/lang/Boolean;

    invoke-virtual {v0, p0, v1}, Ljava/util/WeakHashMap;->put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;

    invoke-virtual {p0, v2}, Landroid/view/View;->setVisibility(I)V

    const/4 p0, 0x1

    return p0

    :cond_25
    return v1

    :cond_26
    sget-object v0, Ldev/fotok/bridge/FoTokFeedOverlay;->OURS:Ljava/util/WeakHashMap;

    invoke-virtual {v0, p0}, Ljava/util/WeakHashMap;->containsKey(Ljava/lang/Object;)Z

    move-result v0

    if-eqz v0, :cond_3c

    sget-object v0, Ldev/fotok/bridge/FoTokFeedOverlay;->OURS:Ljava/util/WeakHashMap;

    invoke-virtual {v0, p0}, Ljava/util/WeakHashMap;->remove(Ljava/lang/Object;)Ljava/lang/Object;

    invoke-virtual {p0}, Landroid/view/View;->getVisibility()I

    move-result v0

    if-ne v0, v2, :cond_3c

    invoke-virtual {p0, v1}, Landroid/view/View;->setVisibility(I)V

    :cond_3c
    return v1
.end method

.method private static ensurePrefs(Landroid/view/View;)V
    .registers 3

    sget-object v0, Ldev/fotok/bridge/FoTokFeedOverlay;->prefs:Landroid/content/SharedPreferences;

    if-eqz v0, :cond_5

    return-void

    :cond_5
    invoke-virtual {p0}, Landroid/view/View;->getContext()Landroid/content/Context;

    move-result-object p0

    if-nez p0, :cond_c

    return-void

    :cond_c
    invoke-virtual {p0}, Landroid/content/Context;->getApplicationContext()Landroid/content/Context;

    move-result-object v0

    if-eqz v0, :cond_13

    move-object p0, v0

    :cond_13
    const-string v0, "fotok"

    const/4 v1, 0x0

    invoke-virtual {p0, v0, v1}, Landroid/content/Context;->getSharedPreferences(Ljava/lang/String;I)Landroid/content/SharedPreferences;

    move-result-object p0

    sput-object p0, Ldev/fotok/bridge/FoTokFeedOverlay;->prefs:Landroid/content/SharedPreferences;

    sget-object p0, Ldev/fotok/bridge/FoTokFeedOverlay;->prefs:Landroid/content/SharedPreferences;

    sget-object v0, Ldev/fotok/bridge/FoTokFeedOverlay;->INSTANCE:Ldev/fotok/bridge/FoTokFeedOverlay;

    invoke-interface {p0, v0}, Landroid/content/SharedPreferences;->registerOnSharedPreferenceChangeListener(Landroid/content/SharedPreferences$OnSharedPreferenceChangeListener;)V

    invoke-static {}, Ldev/fotok/bridge/FoTokFeedOverlay;->load()V

    return-void
.end method

.method private static declared-synchronized load()V
    .registers 5

    const-class v0, Ldev/fotok/bridge/FoTokFeedOverlay;

    monitor-enter v0

    :try_start_3
    sget-object v1, Ldev/fotok/bridge/FoTokFeedOverlay;->prefs:Landroid/content/SharedPreferences;
    :try_end_5
    .catchall {:try_start_3 .. :try_end_5} :catchall_47

    if-nez v1, :cond_9

    monitor-exit v0

    return-void

    :cond_9
    :try_start_9
    const-string v2, "fotok.enabled"

    const/4 v3, 0x1

    invoke-interface {v1, v2, v3}, Landroid/content/SharedPreferences;->getBoolean(Ljava/lang/String;Z)Z

    move-result v2

    sput-boolean v2, Ldev/fotok/bridge/FoTokFeedOverlay;->enabled:Z

    sget-boolean v2, Ldev/fotok/bridge/FoTokFeedOverlay;->enabled:Z

    const/4 v4, 0x0

    if-eqz v2, :cond_21

    const-string v2, "fotok.feed.hide_buttons"

    invoke-interface {v1, v2, v4}, Landroid/content/SharedPreferences;->getBoolean(Ljava/lang/String;Z)Z

    move-result v2

    if-eqz v2, :cond_21

    move v2, v3

    goto :goto_22

    :cond_21
    move v2, v4

    :goto_22
    sput-boolean v2, Ldev/fotok/bridge/FoTokFeedOverlay;->buttons:Z

    sget-boolean v2, Ldev/fotok/bridge/FoTokFeedOverlay;->enabled:Z

    if-eqz v2, :cond_32

    const-string v2, "fotok.feed.hide_music"

    invoke-interface {v1, v2, v4}, Landroid/content/SharedPreferences;->getBoolean(Ljava/lang/String;Z)Z

    move-result v2

    if-eqz v2, :cond_32

    move v2, v3

    goto :goto_33

    :cond_32
    move v2, v4

    :goto_33
    sput-boolean v2, Ldev/fotok/bridge/FoTokFeedOverlay;->music:Z

    sget-boolean v2, Ldev/fotok/bridge/FoTokFeedOverlay;->enabled:Z

    if-eqz v2, :cond_42

    const-string v2, "fotok.feed.hide_caption"

    invoke-interface {v1, v2, v4}, Landroid/content/SharedPreferences;->getBoolean(Ljava/lang/String;Z)Z

    move-result v1

    if-eqz v1, :cond_42

    goto :goto_43

    :cond_42
    move v3, v4

    :goto_43
    sput-boolean v3, Ldev/fotok/bridge/FoTokFeedOverlay;->caption:Z
    :try_end_45
    .catchall {:try_start_9 .. :try_end_45} :catchall_47

    monitor-exit v0

    return-void

    :catchall_47
    move-exception v1

    :try_start_48
    monitor-exit v0
    :try_end_49
    .catchall {:try_start_48 .. :try_end_49} :catchall_47

    throw v1
.end method

.method private static refresh()V
    .registers 3

    invoke-static {}, Ldev/fotok/bridge/FoTokFeedOverlay;->anyWanted()Z

    move-result v0

    new-instance v1, Ljava/util/ArrayList;

    sget-object v2, Ldev/fotok/bridge/FoTokFeedOverlay;->PARTS:Ljava/util/WeakHashMap;

    invoke-virtual {v2}, Ljava/util/WeakHashMap;->keySet()Ljava/util/Set;

    move-result-object v2

    invoke-direct {v1, v2}, Ljava/util/ArrayList;-><init>(Ljava/util/Collection;)V

    invoke-virtual {v1}, Ljava/util/ArrayList;->iterator()Ljava/util/Iterator;

    move-result-object v1

    :goto_13
    invoke-interface {v1}, Ljava/util/Iterator;->hasNext()Z

    move-result v2

    if-eqz v2, :cond_2f

    invoke-interface {v1}, Ljava/util/Iterator;->next()Ljava/lang/Object;

    move-result-object v2

    check-cast v2, Landroid/view/View;

    if-nez v2, :cond_22

    goto :goto_13

    :cond_22
    if-eqz v0, :cond_28

    invoke-static {v2}, Ldev/fotok/bridge/FoTokFeedOverlay;->attach(Landroid/view/View;)V

    goto :goto_2b

    :cond_28
    invoke-static {v2}, Ldev/fotok/bridge/FoTokFeedOverlay;->detach(Landroid/view/View;)V

    :goto_2b
    invoke-static {v2}, Ldev/fotok/bridge/FoTokFeedOverlay;->enforce(Landroid/view/View;)Z

    goto :goto_13

    :cond_2f
    return-void
.end method

.method private static wanted(Ljava/lang/String;)Z
    .registers 2

    const-string v0, "buttons"

    invoke-virtual {v0, p0}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result v0

    if-eqz v0, :cond_b

    sget-boolean p0, Ldev/fotok/bridge/FoTokFeedOverlay;->buttons:Z

    return p0

    :cond_b
    const-string v0, "music"

    invoke-virtual {v0, p0}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result p0

    if-eqz p0, :cond_16

    sget-boolean p0, Ldev/fotok/bridge/FoTokFeedOverlay;->music:Z

    return p0

    :cond_16
    sget-boolean p0, Ldev/fotok/bridge/FoTokFeedOverlay;->caption:Z

    return p0
.end method

# virtual methods

.method public onSharedPreferenceChanged(Landroid/content/SharedPreferences;Ljava/lang/String;)V
    .registers 3

    if-eqz p2, :cond_23

    const-string p1, "fotok.enabled"

    invoke-virtual {p1, p2}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result p1

    if-nez p1, :cond_23

    const-string p1, "fotok.feed.hide_buttons"

    invoke-virtual {p1, p2}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result p1

    if-nez p1, :cond_23

    const-string p1, "fotok.feed.hide_music"

    invoke-virtual {p1, p2}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result p1

    if-nez p1, :cond_23

    const-string p1, "fotok.feed.hide_caption"

    invoke-virtual {p1, p2}, Ljava/lang/String;->equals(Ljava/lang/Object;)Z

    move-result p1

    if-nez p1, :cond_23

    return-void

    :cond_23
    invoke-static {}, Ldev/fotok/bridge/FoTokFeedOverlay;->load()V

    invoke-static {}, Ldev/fotok/bridge/FoTokFeedOverlay;->refresh()V

    return-void
.end method
