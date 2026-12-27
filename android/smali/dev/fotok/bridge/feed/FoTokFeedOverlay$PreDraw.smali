.class final Ldev/fotok/bridge/FoTokFeedOverlay$PreDraw;
.super Ljava/lang/Object;
.source "FoTokFeedOverlay.java"
.implements Landroid/view/ViewTreeObserver$OnPreDrawListener;
.annotation system Ldalvik/annotation/EnclosingClass;
    value = Ldev/fotok/bridge/FoTokFeedOverlay;
.end annotation
.annotation system Ldalvik/annotation/InnerClass;
    accessFlags = 0x1a
    name = "PreDraw"
.end annotation

# instance fields

.field private final view:Ljava/lang/ref/WeakReference;
    .annotation system Ldalvik/annotation/Signature;
        value = {
            "Ljava/lang/ref/WeakReference<",
            "Landroid/view/View;",
            ">;"
        }
    .end annotation
.end field

# direct methods

.method constructor <init>(Landroid/view/View;)V
    .registers 3

    invoke-direct {p0}, Ljava/lang/Object;-><init>()V

    new-instance v0, Ljava/lang/ref/WeakReference;

    invoke-direct {v0, p1}, Ljava/lang/ref/WeakReference;-><init>(Ljava/lang/Object;)V

    iput-object v0, p0, Ldev/fotok/bridge/FoTokFeedOverlay$PreDraw;->view:Ljava/lang/ref/WeakReference;

    return-void
.end method

# virtual methods

.method public onPreDraw()Z
    .registers 3

    iget-object v0, p0, Ldev/fotok/bridge/FoTokFeedOverlay$PreDraw;->view:Ljava/lang/ref/WeakReference;

    invoke-virtual {v0}, Ljava/lang/ref/WeakReference;->get()Ljava/lang/Object;

    move-result-object v0

    check-cast v0, Landroid/view/View;

    const/4 v1, 0x1

    if-nez v0, :cond_c

    return v1

    :cond_c
    invoke-static {v0}, Ldev/fotok/bridge/FoTokFeedOverlay;->access$000(Landroid/view/View;)Z

    move-result v0

    xor-int/2addr v0, v1

    return v0
.end method
