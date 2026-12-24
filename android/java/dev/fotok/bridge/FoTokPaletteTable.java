package dev.fotok.bridge;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;

/** Specializes the style-only resource table produced by wallpaper-table.py. */
public final class FoTokPaletteTable {
  private static final int PALETTE_SIZE = 65;

  private FoTokPaletteTable() {}

  public static void write(InputStream input, OutputStream output, int[] colors)
      throws IOException {
    if (colors == null) {
      copy(input, output);
      return;
    }
    if (colors.length != PALETTE_SIZE) {
      throw new IllegalArgumentException("Expected 65 Material You colors");
    }

    ByteArrayOutputStream stored = new ByteArrayOutputStream();
    copy(input, stored);
    output.write(specialize(stored.toByteArray(), colors));
  }

  private static void copy(InputStream input, OutputStream output) throws IOException {
    byte[] buffer = new byte[8192];
    int read;
    while ((read = input.read(buffer)) != -1) {
      output.write(buffer, 0, read);
    }
  }

  private static native byte[] specialize(byte[] table, int[] colors) throws IOException;
}
