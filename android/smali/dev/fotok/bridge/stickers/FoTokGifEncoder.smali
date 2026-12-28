.class final Ldev/fotok/bridge/FoTokGifEncoder;
.super Ljava/lang/Object;
.source "FoTokGifEncoder.java"

# instance fields

.field private final height:I

.field private final output:Ljava/io/OutputStream;

.field private final width:I

# direct methods

.method constructor <init>(Ljava/io/OutputStream;II)V
    .registers 4
    .annotation system Ldalvik/annotation/Throws;
        value = {
            Ljava/io/IOException;
        }
    .end annotation

    invoke-direct {p0}, Ljava/lang/Object;-><init>()V

    iput-object p1, p0, Ldev/fotok/bridge/FoTokGifEncoder;->output:Ljava/io/OutputStream;

    iput p2, p0, Ldev/fotok/bridge/FoTokGifEncoder;->width:I

    iput p3, p0, Ldev/fotok/bridge/FoTokGifEncoder;->height:I

    invoke-direct {p0}, Ldev/fotok/bridge/FoTokGifEncoder;->writeHeader()V

    return-void
.end method

.method private static native encodeFrame([IIII)[B
.end method

.method private writeHeader()V
    .registers 5
    .annotation system Ldalvik/annotation/Throws;
        value = {
            Ljava/io/IOException;
        }
    .end annotation

    iget-object v0, p0, Ldev/fotok/bridge/FoTokGifEncoder;->output:Ljava/io/OutputStream;

    const-string v1, "GIF89a"

    sget-object v2, Ljava/nio/charset/StandardCharsets;->US_ASCII:Ljava/nio/charset/Charset;

    invoke-virtual {v1, v2}, Ljava/lang/String;->getBytes(Ljava/nio/charset/Charset;)[B

    move-result-object v1

    invoke-virtual {v0, v1}, Ljava/io/OutputStream;->write([B)V

    iget v0, p0, Ldev/fotok/bridge/FoTokGifEncoder;->width:I

    invoke-direct {p0, v0}, Ldev/fotok/bridge/FoTokGifEncoder;->writeLittleEndian(I)V

    iget v0, p0, Ldev/fotok/bridge/FoTokGifEncoder;->height:I

    invoke-direct {p0, v0}, Ldev/fotok/bridge/FoTokGifEncoder;->writeLittleEndian(I)V

    iget-object v0, p0, Ldev/fotok/bridge/FoTokGifEncoder;->output:Ljava/io/OutputStream;

    const/16 v1, 0x70

    invoke-virtual {v0, v1}, Ljava/io/OutputStream;->write(I)V

    iget-object v0, p0, Ldev/fotok/bridge/FoTokGifEncoder;->output:Ljava/io/OutputStream;

    const/4 v1, 0x0

    invoke-virtual {v0, v1}, Ljava/io/OutputStream;->write(I)V

    iget-object v0, p0, Ldev/fotok/bridge/FoTokGifEncoder;->output:Ljava/io/OutputStream;

    invoke-virtual {v0, v1}, Ljava/io/OutputStream;->write(I)V

    iget-object v0, p0, Ldev/fotok/bridge/FoTokGifEncoder;->output:Ljava/io/OutputStream;

    const/16 v2, 0x21

    invoke-virtual {v0, v2}, Ljava/io/OutputStream;->write(I)V

    iget-object v0, p0, Ldev/fotok/bridge/FoTokGifEncoder;->output:Ljava/io/OutputStream;

    const/16 v2, 0xff

    invoke-virtual {v0, v2}, Ljava/io/OutputStream;->write(I)V

    iget-object v0, p0, Ldev/fotok/bridge/FoTokGifEncoder;->output:Ljava/io/OutputStream;

    const/16 v2, 0xb

    invoke-virtual {v0, v2}, Ljava/io/OutputStream;->write(I)V

    iget-object v0, p0, Ldev/fotok/bridge/FoTokGifEncoder;->output:Ljava/io/OutputStream;

    const-string v2, "NETSCAPE2.0"

    sget-object v3, Ljava/nio/charset/StandardCharsets;->US_ASCII:Ljava/nio/charset/Charset;

    invoke-virtual {v2, v3}, Ljava/lang/String;->getBytes(Ljava/nio/charset/Charset;)[B

    move-result-object v2

    invoke-virtual {v0, v2}, Ljava/io/OutputStream;->write([B)V

    iget-object v0, p0, Ldev/fotok/bridge/FoTokGifEncoder;->output:Ljava/io/OutputStream;

    const/4 v2, 0x3

    invoke-virtual {v0, v2}, Ljava/io/OutputStream;->write(I)V

    iget-object v0, p0, Ldev/fotok/bridge/FoTokGifEncoder;->output:Ljava/io/OutputStream;

    const/4 v2, 0x1

    invoke-virtual {v0, v2}, Ljava/io/OutputStream;->write(I)V

    invoke-direct {p0, v1}, Ldev/fotok/bridge/FoTokGifEncoder;->writeLittleEndian(I)V

    iget-object v0, p0, Ldev/fotok/bridge/FoTokGifEncoder;->output:Ljava/io/OutputStream;

    invoke-virtual {v0, v1}, Ljava/io/OutputStream;->write(I)V

    return-void
.end method

.method private writeLittleEndian(I)V
    .registers 4
    .annotation system Ldalvik/annotation/Throws;
        value = {
            Ljava/io/IOException;
        }
    .end annotation

    iget-object v0, p0, Ldev/fotok/bridge/FoTokGifEncoder;->output:Ljava/io/OutputStream;

    and-int/lit16 v1, p1, 0xff

    invoke-virtual {v0, v1}, Ljava/io/OutputStream;->write(I)V

    iget-object v0, p0, Ldev/fotok/bridge/FoTokGifEncoder;->output:Ljava/io/OutputStream;

    ushr-int/lit8 p1, p1, 0x8

    and-int/lit16 p1, p1, 0xff

    invoke-virtual {v0, p1}, Ljava/io/OutputStream;->write(I)V

    return-void
.end method

# virtual methods

.method public addFrame(Landroid/graphics/Bitmap;I)V
    .registers 12
    .annotation system Ldalvik/annotation/Throws;
        value = {
            Ljava/io/IOException;
        }
    .end annotation

    iget v0, p0, Ldev/fotok/bridge/FoTokGifEncoder;->width:I

    iget v1, p0, Ldev/fotok/bridge/FoTokGifEncoder;->height:I

    mul-int/2addr v0, v1

    new-array v2, v0, [I

    iget v4, p0, Ldev/fotok/bridge/FoTokGifEncoder;->width:I

    iget v7, p0, Ldev/fotok/bridge/FoTokGifEncoder;->width:I

    iget v8, p0, Ldev/fotok/bridge/FoTokGifEncoder;->height:I

    const/4 v3, 0x0

    const/4 v5, 0x0

    const/4 v6, 0x0

    move-object v1, p1

    invoke-virtual/range {v1 .. v8}, Landroid/graphics/Bitmap;->getPixels([IIIIIII)V

    iget p1, p0, Ldev/fotok/bridge/FoTokGifEncoder;->width:I

    iget v0, p0, Ldev/fotok/bridge/FoTokGifEncoder;->height:I

    invoke-static {v2, p1, v0, p2}, Ldev/fotok/bridge/FoTokGifEncoder;->encodeFrame([IIII)[B

    move-result-object p1

    if-eqz p1, :cond_24

    iget-object p2, p0, Ldev/fotok/bridge/FoTokGifEncoder;->output:Ljava/io/OutputStream;

    invoke-virtual {p2, p1}, Ljava/io/OutputStream;->write([B)V

    return-void

    :cond_24
    new-instance p1, Ljava/io/IOException;

    const-string p2, "GIF frame encoding failed"

    invoke-direct {p1, p2}, Ljava/io/IOException;-><init>(Ljava/lang/String;)V

    throw p1
.end method

.method public finish()V
    .registers 3
    .annotation system Ldalvik/annotation/Throws;
        value = {
            Ljava/io/IOException;
        }
    .end annotation

    iget-object v0, p0, Ldev/fotok/bridge/FoTokGifEncoder;->output:Ljava/io/OutputStream;

    const/16 v1, 0x3b

    invoke-virtual {v0, v1}, Ljava/io/OutputStream;->write(I)V

    iget-object v0, p0, Ldev/fotok/bridge/FoTokGifEncoder;->output:Ljava/io/OutputStream;

    invoke-virtual {v0}, Ljava/io/OutputStream;->flush()V

    return-void
.end method
