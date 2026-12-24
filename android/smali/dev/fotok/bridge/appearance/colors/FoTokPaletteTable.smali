.class public final Ldev/fotok/bridge/FoTokPaletteTable;
.super Ljava/lang/Object;
.source "FoTokPaletteTable.java"


# direct methods
.method private constructor <init>()V
    .registers 1

    invoke-direct {p0}, Ljava/lang/Object;-><init>()V

    return-void
.end method

.method private static native specialize([B[I)[B
    .annotation system Ldalvik/annotation/Throws;
        value = {
            Ljava/io/IOException;
        }
    .end annotation
.end method

.method public static write(Ljava/io/InputStream;Ljava/io/OutputStream;[I)V
    .registers 10
    .annotation system Ldalvik/annotation/Throws;
        value = {
            Ljava/io/IOException;
        }
    .end annotation

    if-eqz p2, :copy

    array-length v0, p2

    const/16 v1, 0x41

    if-ne v0, v1, :colors_ok

    new-instance v0, Ljava/lang/IllegalArgumentException;

    const-string v1, "Expected 65 Material You colors"

    invoke-direct {v0, v1}, Ljava/lang/IllegalArgumentException;-><init>(Ljava/lang/String;)V

    throw v0

    :colors_ok
    new-instance v3, Ljava/io/ByteArrayOutputStream;

    invoke-direct {v3}, Ljava/io/ByteArrayOutputStream;-><init>()V

    move-object v4, v3

    goto :read_setup

    :copy
    move-object v4, p1

    :read_setup
    const/16 v5, 0x2000

    new-array v5, v5, [B

    const/4 v2, 0x0

    :read_loop
    invoke-virtual {p0, v5}, Ljava/io/InputStream;->read([B)I

    move-result v0

    const/4 v1, -0x1

    if-eq v0, v1, :read_done

    invoke-virtual {v4, v5, v2, v0}, Ljava/io/OutputStream;->write([BII)V

    goto :read_loop

    :read_done
    if-eqz p2, :done

    invoke-virtual {v3}, Ljava/io/ByteArrayOutputStream;->toByteArray()[B

    move-result-object v5

    invoke-static {v5, p2}, Ldev/fotok/bridge/FoTokPaletteTable;->specialize([B[I)[B

    move-result-object v5

    invoke-virtual {p1, v5}, Ljava/io/OutputStream;->write([B)V

    :done
    return-void
.end method
