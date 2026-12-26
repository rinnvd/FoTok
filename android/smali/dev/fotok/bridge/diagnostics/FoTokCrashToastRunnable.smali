.class public final Ldev/fotok/bridge/FoTokCrashToastRunnable;
.super Ljava/lang/Object;
.source "FoTokCrashToastRunnable.java"

.implements Ljava/lang/Runnable;

.field private final context:Landroid/content/Context;

.field private final message:Ljava/lang/String;

.method public constructor <init>(Landroid/content/Context;Ljava/lang/String;)V
    .registers 3

    invoke-direct {p0}, Ljava/lang/Object;-><init>()V

    iput-object p1, p0, Ldev/fotok/bridge/FoTokCrashToastRunnable;->context:Landroid/content/Context;

    iput-object p2, p0, Ldev/fotok/bridge/FoTokCrashToastRunnable;->message:Ljava/lang/String;

    return-void
.end method

.method public static post(Landroid/content/Context;Ljava/lang/String;)V
    .registers 4

    :try_start_0
    new-instance v0, Ldev/fotok/bridge/FoTokCrashToastRunnable;

    invoke-direct {v0, p0, p1}, Ldev/fotok/bridge/FoTokCrashToastRunnable;-><init>(Landroid/content/Context;Ljava/lang/String;)V

    new-instance v1, Landroid/os/Handler;

    invoke-static {}, Landroid/os/Looper;->getMainLooper()Landroid/os/Looper;

    move-result-object v2

    invoke-direct {v1, v2}, Landroid/os/Handler;-><init>(Landroid/os/Looper;)V

    invoke-virtual {v1, v0}, Landroid/os/Handler;->post(Ljava/lang/Runnable;)Z
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_0

    goto :goto_0

    :catchall_0
    move-exception v0

    :goto_0
    return-void
.end method

.method public run()V
    .registers 4

    :try_start_0
    iget-object v0, p0, Ldev/fotok/bridge/FoTokCrashToastRunnable;->context:Landroid/content/Context;

    iget-object v1, p0, Ldev/fotok/bridge/FoTokCrashToastRunnable;->message:Ljava/lang/String;

    const/4 v2, 0x1

    invoke-static {v0, v1, v2}, Landroid/widget/Toast;->makeText(Landroid/content/Context;Ljava/lang/CharSequence;I)Landroid/widget/Toast;

    move-result-object v0

    invoke-virtual {v0}, Landroid/widget/Toast;->show()V
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_0

    goto :goto_0

    :catchall_0
    move-exception v0

    :goto_0
    return-void
.end method
