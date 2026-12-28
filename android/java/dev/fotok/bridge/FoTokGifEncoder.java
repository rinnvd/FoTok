package dev.fotok.bridge;

import android.graphics.Bitmap;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;

/** Streaming GIF89a encoder backed by the Rust native frame encoder. */
final class FoTokGifEncoder {
  private final int height;
  private final OutputStream output;
  private final int width;

  FoTokGifEncoder(OutputStream output, int width, int height) throws IOException {
    this.output = output;
    this.width = width;
    this.height = height;
    writeHeader();
  }

  public void addFrame(Bitmap bitmap, int durationMs) throws IOException {
    int[] pixels = new int[width * height];
    bitmap.getPixels(pixels, 0, width, 0, 0, width, height);
    byte[] frame = encodeFrame(pixels, width, height, durationMs);
    if (frame == null) {
      throw new IOException("GIF frame encoding failed");
    }
    output.write(frame);
  }

  public void finish() throws IOException {
    output.write(0x3b);
    output.flush();
  }

  private void writeHeader() throws IOException {
    output.write("GIF89a".getBytes(StandardCharsets.US_ASCII));
    writeLittleEndian(width);
    writeLittleEndian(height);
    output.write(0x70);
    output.write(0);
    output.write(0);

    output.write(0x21);
    output.write(0xff);
    output.write(11);
    output.write("NETSCAPE2.0".getBytes(StandardCharsets.US_ASCII));
    output.write(3);
    output.write(1);
    writeLittleEndian(0);
    output.write(0);
  }

  private void writeLittleEndian(int value) throws IOException {
    output.write(value & 0xff);
    output.write((value >>> 8) & 0xff);
  }

  private static native byte[] encodeFrame(int[] pixels, int width, int height, int durationMs);
}
