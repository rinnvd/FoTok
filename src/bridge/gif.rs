//! Adaptive-palette GIF frame encoder used by the Android sticker transcoder.
//!
//! The Java bridge owns `Bitmap` pixel extraction and file output; the pixel
//! quantization, error diffusion and GIF LZW bitstream live here so the hot
//! loop runs natively without Java object allocations.

const ALPHA_THRESHOLD: i32 = 128;
const CLEAR_CODE: i32 = 256;
const END_CODE: i32 = 257;
const HISTOGRAM_SIZE: usize = 32 * 32 * 32;
const LITERALS_PER_RESET: usize = 200;
const MAX_OPAQUE_COLORS: usize = PALETTE_SIZE - 1;
const PALETTE_SIZE: usize = 256;

#[derive(Clone, Copy)]
struct ColorPoint {
    blue: i32,
    count: i32,
    green: i32,
    red: i32,
}

impl ColorPoint {
    fn channel(self, channel: usize) -> i32 {
        match channel {
            0 => self.red,
            1 => self.green,
            _ => self.blue,
        }
    }
}

struct ColorBox {
    points: Vec<ColorPoint>,
    blue_max: i32,
    blue_min: i32,
    green_max: i32,
    green_min: i32,
    red_max: i32,
    red_min: i32,
    weight: i64,
}

impl ColorBox {
    fn new(points: Vec<ColorPoint>) -> Self {
        let mut boxed = Self {
            points,
            blue_max: 0,
            blue_min: 255,
            green_max: 0,
            green_min: 255,
            red_max: 0,
            red_min: 255,
            weight: 0,
        };
        boxed.update_bounds();
        boxed
    }

    fn average_color(&self) -> i32 {
        let mut red = 0_i64;
        let mut green = 0_i64;
        let mut blue = 0_i64;
        for point in &self.points {
            red += i64::from(point.red) * i64::from(point.count);
            green += i64::from(point.green) * i64::from(point.count);
            blue += i64::from(point.blue) * i64::from(point.count);
        }
        let averaged_red = (red / self.weight) as i32 as u32;
        let averaged_green = (green / self.weight) as i32 as u32;
        let averaged_blue = (blue / self.weight) as i32 as u32;
        (0xff00_0000_u32 | (averaged_red << 16) | (averaged_green << 8) | averaged_blue) as i32
    }

    fn can_split(&self) -> bool {
        self.points.len() > 1
            && (self.red_max > self.red_min
                || self.green_max > self.green_min
                || self.blue_max > self.blue_min)
    }

    fn score(&self) -> i64 {
        let range = (self.red_max - self.red_min)
            .max(self.green_max - self.green_min)
            .max(self.blue_max - self.blue_min);
        self.weight * (i64::from(range) + 1)
    }

    fn split(&self) -> Option<(ColorBox, ColorBox)> {
        let red_range = self.red_max - self.red_min;
        let green_range = self.green_max - self.green_min;
        let blue_range = self.blue_max - self.blue_min;
        let channel = if red_range >= green_range && red_range >= blue_range {
            0
        } else if green_range >= blue_range {
            1
        } else {
            2
        };
        let minimum = match channel {
            0 => self.red_min,
            1 => self.green_min,
            _ => self.blue_min,
        };
        let maximum = match channel {
            0 => self.red_max,
            1 => self.green_max,
            _ => self.blue_max,
        };

        let mut weights = [0_i64; 256];
        for point in &self.points {
            weights[point.channel(channel) as usize] += i64::from(point.count);
        }
        let target = (self.weight + 1) / 2;
        let mut cumulative = 0_i64;
        let mut threshold = minimum;
        for value in minimum..maximum {
            cumulative += weights[value as usize];
            threshold = value;
            if cumulative >= target {
                break;
            }
        }

        let mut lower = Vec::new();
        let mut upper = Vec::new();
        for point in &self.points {
            if point.channel(channel) <= threshold {
                lower.push(*point);
            } else {
                upper.push(*point);
            }
        }
        if lower.is_empty() || upper.is_empty() {
            return None;
        }
        Some((ColorBox::new(lower), ColorBox::new(upper)))
    }

    fn update_bounds(&mut self) {
        self.red_min = 255;
        self.green_min = 255;
        self.blue_min = 255;
        self.red_max = 0;
        self.green_max = 0;
        self.blue_max = 0;
        self.weight = 0;
        for point in &self.points {
            self.red_min = self.red_min.min(point.red);
            self.red_max = self.red_max.max(point.red);
            self.green_min = self.green_min.min(point.green);
            self.green_max = self.green_max.max(point.green);
            self.blue_min = self.blue_min.min(point.blue);
            self.blue_max = self.blue_max.max(point.blue);
            self.weight += i64::from(point.count);
        }
    }
}

struct Palette {
    colors: [i32; PALETTE_SIZE],
    color_count: usize,
}

impl Palette {
    fn create(pixels: &[i32]) -> Self {
        let mut counts = vec![0_i32; HISTOGRAM_SIZE];
        let mut red_sums = vec![0_i64; HISTOGRAM_SIZE];
        let mut green_sums = vec![0_i64; HISTOGRAM_SIZE];
        let mut blue_sums = vec![0_i64; HISTOGRAM_SIZE];
        for &pixel in pixels {
            if (((pixel as u32 >> 24) & 0xff) as i32) < ALPHA_THRESHOLD {
                continue;
            }
            let red = ((pixel as u32 >> 16) & 0xff) as i32;
            let green = ((pixel as u32 >> 8) & 0xff) as i32;
            let blue = (pixel as u32 & 0xff) as i32;
            let key = histogram_key(red, green, blue);
            counts[key] += 1;
            red_sums[key] += i64::from(red);
            green_sums[key] += i64::from(green);
            blue_sums[key] += i64::from(blue);
        }

        let mut points = Vec::new();
        for key in 0..HISTOGRAM_SIZE {
            let count = counts[key];
            if count == 0 {
                continue;
            }
            points.push(ColorPoint {
                red: (red_sums[key] / i64::from(count)) as i32,
                green: (green_sums[key] / i64::from(count)) as i32,
                blue: (blue_sums[key] / i64::from(count)) as i32,
                count,
            });
        }

        let mut colors = [0_i32; PALETTE_SIZE];
        if points.is_empty() {
            return Self {
                colors,
                color_count: 1,
            };
        }
        let mut boxes = vec![ColorBox::new(points)];
        while boxes.len() < MAX_OPAQUE_COLORS {
            let Some(split_index) = best_split_index(&boxes) else {
                break;
            };
            let Some((lower, upper)) = boxes[split_index].split() else {
                break;
            };
            boxes[split_index] = lower;
            boxes.push(upper);
        }

        let mut color_index = 1;
        for color_box in &boxes {
            colors[color_index] = color_box.average_color();
            color_index += 1;
        }
        let filler = colors[1.max(color_index - 1)];
        for color in &mut colors[color_index..] {
            *color = filler;
        }
        Self {
            colors,
            color_count: color_index,
        }
    }

    fn map(&self, pixels: &[i32], width: usize, height: usize) -> Vec<u8> {
        let mut mapped = vec![0_u8; pixels.len()];
        let mut nearest_cache = vec![-1_i32; HISTOGRAM_SIZE];
        let mut current_red = vec![0_i32; width + 2];
        let mut current_green = vec![0_i32; width + 2];
        let mut current_blue = vec![0_i32; width + 2];
        let mut next_red = vec![0_i32; width + 2];
        let mut next_green = vec![0_i32; width + 2];
        let mut next_blue = vec![0_i32; width + 2];

        for y in 0..height {
            next_red.fill(0);
            next_green.fill(0);
            next_blue.fill(0);
            for x in 0..width {
                let offset = y * width + x;
                let pixel = pixels[offset];
                if ((pixel as u32 >> 24) & 0xff) < ALPHA_THRESHOLD as u32 {
                    mapped[offset] = 0;
                    continue;
                }

                let red =
                    clamp(((pixel as u32 >> 16) & 0xff) as i32 + divide_error(current_red[x + 1]));
                let green =
                    clamp(((pixel as u32 >> 8) & 0xff) as i32 + divide_error(current_green[x + 1]));
                let blue = clamp((pixel as u32 & 0xff) as i32 + divide_error(current_blue[x + 1]));
                let palette_index = self.nearest(red, green, blue, &mut nearest_cache);
                mapped[offset] = palette_index as u8;
                let palette_color = self.colors[palette_index as usize];
                let red_error = red - ((palette_color as u32 >> 16) & 0xff) as i32;
                let green_error = green - ((palette_color as u32 >> 8) & 0xff) as i32;
                let blue_error = blue - (palette_color as u32 & 0xff) as i32;
                distribute(&mut current_red, &mut next_red, x, red_error);
                distribute(&mut current_green, &mut next_green, x, green_error);
                distribute(&mut current_blue, &mut next_blue, x, blue_error);
            }
            std::mem::swap(&mut current_red, &mut next_red);
            std::mem::swap(&mut current_green, &mut next_green);
            std::mem::swap(&mut current_blue, &mut next_blue);
        }
        mapped
    }

    fn nearest(&self, red: i32, green: i32, blue: i32, cache: &mut [i32]) -> i32 {
        let key = histogram_key(red, green, blue);
        let cached = cache[key];
        if cached >= 0 {
            return cached;
        }
        let mut best_index = 1_i32;
        let mut best_distance = i32::MAX;
        for index in 1..self.color_count {
            let color = self.colors[index];
            let red_difference = red - ((color as u32 >> 16) & 0xff) as i32;
            let green_difference = green - ((color as u32 >> 8) & 0xff) as i32;
            let blue_difference = blue - (color as u32 & 0xff) as i32;
            let distance = red_difference
                .wrapping_mul(red_difference)
                .wrapping_add(green_difference.wrapping_mul(green_difference))
                .wrapping_add(blue_difference.wrapping_mul(blue_difference));
            if distance < best_distance {
                best_distance = distance;
                best_index = index as i32;
            }
        }
        cache[key] = best_index;
        best_index
    }
}

fn best_split_index(boxes: &[ColorBox]) -> Option<usize> {
    let mut best_index = None;
    let mut best_score = -1_i64;
    for (index, color_box) in boxes.iter().enumerate() {
        if color_box.can_split() {
            let score = color_box.score();
            if score > best_score {
                best_score = score;
                best_index = Some(index);
            }
        }
    }
    best_index
}

fn clamp(value: i32) -> i32 {
    value.clamp(0, 255)
}

fn distribute(current: &mut [i32], next: &mut [i32], x: usize, error: i32) {
    current[x + 2] = current[x + 2].wrapping_add(error.wrapping_mul(7));
    next[x] = next[x].wrapping_add(error.wrapping_mul(3));
    next[x + 1] = next[x + 1].wrapping_add(error.wrapping_mul(5));
    next[x + 2] = next[x + 2].wrapping_add(error);
}

fn divide_error(value: i32) -> i32 {
    if value >= 0 {
        (value + 8) / 16
    } else {
        (value - 8) / 16
    }
}

fn histogram_key(red: i32, green: i32, blue: i32) -> usize {
    ((((red as u32) >> 3) << 10) | (((green as u32) >> 3) << 5) | ((blue as u32) >> 3)) as usize
}

struct BitWriter {
    bytes: Vec<u8>,
    bit_count: u32,
    buffer: u32,
}

impl BitWriter {
    fn new() -> Self {
        Self {
            bytes: Vec::new(),
            bit_count: 0,
            buffer: 0,
        }
    }

    fn write(&mut self, value: i32, width: u32) {
        self.buffer |= (value as u32) << self.bit_count;
        self.bit_count += width;
        while self.bit_count >= 8 {
            self.bytes.push((self.buffer & 0xff) as u8);
            self.buffer >>= 8;
            self.bit_count -= 8;
        }
    }

    fn finish(mut self) -> Vec<u8> {
        if self.bit_count > 0 {
            self.bytes.push((self.buffer & 0xff) as u8);
        }
        self.bytes
    }
}

/// Encodes one GIF frame: graphic control extension, image descriptor, local
/// palette, LZW-compressed image data and its block terminator.
pub fn encode_frame(
    pixels: &[i32],
    width: usize,
    height: usize,
    duration_ms: i32,
) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || width.checked_mul(height)? != pixels.len() {
        return None;
    }
    let palette = Palette::create(pixels);
    let mapped = palette.map(pixels, width, height);
    let mut output = Vec::with_capacity(1024 + mapped.len());

    output.extend_from_slice(&[0x21, 0xf9, 4, 0x05]);
    let delay = (duration_ms / 10).clamp(2, 0xffff);
    push_le16(&mut output, delay as u32);
    output.extend_from_slice(&[0, 0]);
    output.push(0x2c);
    output.extend_from_slice(&[0, 0, 0, 0]);
    push_le16(&mut output, width as u32);
    push_le16(&mut output, height as u32);
    output.push(0x87);
    for &color in &palette.colors {
        output.push(((color as u32 >> 16) & 0xff) as u8);
        output.push(((color as u32 >> 8) & 0xff) as u8);
        output.push((color as u32 & 0xff) as u8);
    }
    output.push(8);

    let mut bits = BitWriter::new();
    bits.write(CLEAR_CODE, 9);
    let mut literals_since_reset = 0;
    for &index in &mapped {
        if literals_since_reset == LITERALS_PER_RESET {
            bits.write(CLEAR_CODE, 9);
            literals_since_reset = 0;
        }
        bits.write(i32::from(index), 9);
        literals_since_reset += 1;
    }
    bits.write(END_CODE, 9);
    let compressed = bits.finish();
    let mut offset = 0;
    while offset < compressed.len() {
        let count = (compressed.len() - offset).min(255);
        output.push(count as u8);
        output.extend_from_slice(&compressed[offset..offset + count]);
        offset += count;
    }
    output.push(0);
    Some(output)
}

fn push_le16(output: &mut Vec<u8>, value: u32) {
    output.push((value & 0xff) as u8);
    output.push(((value >> 8) & 0xff) as u8);
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURES: &[u8] = include_bytes!("../../tests/fixtures/gif/reference.bin");

    fn fixture_pixels(width: usize, height: usize, frame: usize) -> Vec<i32> {
        let mut pixels = vec![0_i32; width * height];
        for y in 0..height {
            for x in 0..width {
                let index = y * width + x;
                if (x + y + frame).is_multiple_of(11) {
                    let alpha = ((index * 37) & 0x7f) as u32;
                    pixels[index] = (alpha << 24) as i32;
                    continue;
                }
                let red = ((x * 255 / (width - 1) + frame * 29) & 255) as u32;
                let green = ((y * 255 / (height - 1) + frame * 53) & 255) as u32;
                let blue = ((x * y * 13 + frame * 97) & 255) as u32;
                let alpha = if (x * 7 + y * 5 + frame * 3).is_multiple_of(9) {
                    180_u32
                } else {
                    255_u32
                };
                pixels[index] = ((alpha << 24) | (red << 16) | (green << 8) | blue) as i32;
            }
        }
        pixels
    }

    fn gif_header(width: usize, height: usize) -> Vec<u8> {
        let mut header = Vec::new();
        header.extend_from_slice(b"GIF89a");
        push_le16(&mut header, width as u32);
        push_le16(&mut header, height as u32);
        header.extend_from_slice(&[0x70, 0, 0]);
        header.extend_from_slice(&[0x21, 0xff, 11]);
        header.extend_from_slice(b"NETSCAPE2.0");
        header.extend_from_slice(&[3, 1, 0, 0, 0]);
        header
    }

    fn encode_gif(width: usize, height: usize, durations: &[i32]) -> Vec<u8> {
        let mut out = gif_header(width, height);
        for (frame, &duration) in durations.iter().enumerate() {
            let pixels = fixture_pixels(width, height, frame);
            let encoded = encode_frame(&pixels, width, height, duration).unwrap();
            out.extend_from_slice(&encoded);
        }
        out.push(0x3b);
        out
    }

    #[test]
    fn encoded_gif_bytes_match_java_reference() {
        let fixtures = [
            (12, 8, vec![5, 100, 1234]),
            (48, 32, vec![80, 80]),
            (1, 1, vec![500]),
        ];
        let mut cursor = 0;
        let count = FIXTURES[cursor] as usize;
        cursor += 1;
        assert_eq!(count, fixtures.len());
        for (width, height, durations) in fixtures {
            let length =
                u32::from_le_bytes(FIXTURES[cursor..cursor + 4].try_into().unwrap()) as usize;
            cursor += 4;
            let expected = &FIXTURES[cursor..cursor + length];
            cursor += length;
            assert_eq!(
                encode_gif(width, height, &durations),
                expected,
                "GIF fixture {width}x{height} frames={}",
                durations.len()
            );
        }
        assert_eq!(cursor, FIXTURES.len());
    }

    #[test]
    fn rejects_mismatched_pixel_count() {
        assert!(encode_frame(&[0; 3], 2, 2, 100).is_none());
        assert!(encode_frame(&[], 0, 0, 100).is_none());
    }
}
