//! Malformed-input-safe version of `FoTokPaletteTable.java`.
//!
//! TikTok's wallpaper palette table is a small `resources.arsc` subset. The
//! bridge rewrites style references that point at the 65 generated Material
//! You colors into opaque ARGB literals before handing the file to
//! `ResourcesProvider`.

use std::fmt;
use std::mem::size_of;

const TABLE: u16 = 0x0002;
const PACKAGE: u16 = 0x0200;
const TYPE: u16 = 0x0201;
const STYLE_ID: u8 = 0x12;
const TYPE_REFERENCE: u8 = 0x01;
const TYPE_INT_COLOR_ARGB8: u8 = 0x1c;
const FIRST_PALETTE_ID: i32 = 0x0106_001d;
const PALETTE_SIZE: usize = 65;
const MAP_SIZE: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MalformedTable;

impl fmt::Display for MalformedTable {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Malformed FoTok wallpaper resource table")
    }
}

impl std::error::Error for MalformedTable {}

/// Specializes style references in `table` using the 65 Material You colors.
///
/// Returns the rewritten table. Any malformed structure is rejected with
/// [`MalformedTable`] rather than panicking or reading out of bounds.
pub fn specialize(table: &[u8], colors: &[i32; PALETTE_SIZE]) -> Result<Vec<u8>, MalformedTable> {
    let mut bytes = table.to_vec();
    let length = bytes.len();
    if chunk_end(&bytes, 0, length, 12)? != length || u16_at(&bytes, 0)? != TABLE {
        return Err(MalformedTable);
    }

    let mut child = usize::from(u16_at(&bytes, 2)?);
    while child < length {
        let end = chunk_end(&bytes, child, length, 8)?;
        if u16_at(&bytes, child)? == PACKAGE {
            specialize_package(&mut bytes, child, end, colors)?;
        }
        child = end;
    }
    Ok(bytes)
}

fn specialize_package(
    table: &mut [u8],
    start: usize,
    end: usize,
    colors: &[i32; PALETTE_SIZE],
) -> Result<(), MalformedTable> {
    let header = usize::from(u16_at(table, checked_add(start, 2)?)?);
    if header < 284 {
        return Err(MalformedTable);
    }
    let mut child = checked_add(start, header)?;
    while child < end {
        let child_end = chunk_end(table, child, end, 8)?;
        if u16_at(table, child)? == TYPE {
            let type_header = usize::from(u16_at(table, checked_add(child, 2)?)?);
            if type_header < 20 {
                return Err(MalformedTable);
            }
            if byte_at(table, checked_add(child, 8)?)? == STYLE_ID {
                specialize_styles(table, child, child_end, colors)?;
            }
        }
        child = child_end;
    }
    Ok(())
}

fn specialize_styles(
    table: &mut [u8],
    start: usize,
    end: usize,
    colors: &[i32; PALETTE_SIZE],
) -> Result<(), MalformedTable> {
    let header = usize::from(u16_at(table, checked_add(start, 2)?)?);
    let count = i32_at(table, checked_add(start, 12)?)?;
    let entries_start = i32_at(table, checked_add(start, 16)?)?;
    if byte_at(table, checked_add(start, 9)?)? != 0 {
        return Err(MalformedTable);
    }
    let entries_start = usize::try_from(entries_start).map_err(|_| MalformedTable)?;
    let count = usize::try_from(count).map_err(|_| MalformedTable)?;
    let chunk_length = end.checked_sub(start).ok_or(MalformedTable)?;
    if entries_start < header || entries_start > chunk_length {
        return Err(MalformedTable);
    }
    if count > (entries_start - header) / size_of::<u32>() {
        return Err(MalformedTable);
    }

    let entries_base = checked_add(start, entries_start)?;
    let mut bag = entries_base;
    for index in 0..count {
        let offset_pos = checked_add(
            checked_add(start, header)?,
            index.checked_mul(size_of::<u32>()).ok_or(MalformedTable)?,
        )?;
        let offset = i32_at(table, offset_pos)?;
        if offset == -1 {
            continue;
        }
        if offset < 0 {
            return Err(MalformedTable);
        }
        let expected = bag.checked_sub(entries_base).ok_or(MalformedTable)?;
        if i64::from(offset) != expected as i64 {
            return Err(MalformedTable);
        }
        if end.checked_sub(bag).ok_or(MalformedTable)? < 16 {
            return Err(MalformedTable);
        }
        let bag_header = usize::from(u16_at(table, bag)?);
        let member_count = i32_at(table, checked_add(bag, 12)?)?;
        if u16_at(table, checked_add(bag, 2)?)? & 1 == 0 {
            return Err(MalformedTable);
        }
        if bag_header < 16 || bag_header > end - bag {
            return Err(MalformedTable);
        }
        let member_count = usize::try_from(member_count).map_err(|_| MalformedTable)?;
        let available = end - bag - bag_header;
        if member_count > available / MAP_SIZE {
            return Err(MalformedTable);
        }
        let mut member = checked_add(bag, bag_header)?;
        for _ in 0..member_count {
            if u16_at(table, checked_add(member, 4)?)? != 8 {
                return Err(MalformedTable);
            }
            let value = i32_at(table, checked_add(member, 8)?)?;
            let color_index = i64::from(value) - i64::from(FIRST_PALETTE_ID);
            if byte_at(table, checked_add(member, 7)?)? == TYPE_REFERENCE
                && (0..PALETTE_SIZE as i64).contains(&color_index)
            {
                set_byte(table, checked_add(member, 7)?, TYPE_INT_COLOR_ARGB8)?;
                let color = colors[color_index as usize] | 0xff00_0000_u32 as i32;
                set_i32(table, checked_add(member, 8)?, color)?;
            }
            member = checked_add(member, MAP_SIZE)?;
        }
        bag = member;
    }
    if bag != end {
        return Err(MalformedTable);
    }
    Ok(())
}

fn chunk_end(
    table: &[u8],
    start: usize,
    limit: usize,
    min_header: usize,
) -> Result<usize, MalformedTable> {
    let available = limit.checked_sub(start).ok_or(MalformedTable)?;
    if available < 8 {
        return Err(MalformedTable);
    }
    let header = usize::from(u16_at(table, checked_add(start, 2)?)?);
    let size = i32_at(table, checked_add(start, 4)?)?;
    let size = usize::try_from(size).map_err(|_| MalformedTable)?;
    if header < min_header || size < header || size > available {
        return Err(MalformedTable);
    }
    checked_add(start, size)
}

fn checked_add(left: usize, right: usize) -> Result<usize, MalformedTable> {
    left.checked_add(right).ok_or(MalformedTable)
}

fn bytes_at<const N: usize>(table: &[u8], offset: usize) -> Result<[u8; N], MalformedTable> {
    let end = checked_add(offset, N)?;
    let slice = table.get(offset..end).ok_or(MalformedTable)?;
    let mut bytes = [0; N];
    bytes.copy_from_slice(slice);
    Ok(bytes)
}

fn u16_at(table: &[u8], offset: usize) -> Result<u16, MalformedTable> {
    Ok(u16::from_le_bytes(bytes_at(table, offset)?))
}

fn i32_at(table: &[u8], offset: usize) -> Result<i32, MalformedTable> {
    Ok(i32::from_le_bytes(bytes_at(table, offset)?))
}

fn byte_at(table: &[u8], offset: usize) -> Result<u8, MalformedTable> {
    table.get(offset).copied().ok_or(MalformedTable)
}

fn set_byte(table: &mut [u8], offset: usize, value: u8) -> Result<(), MalformedTable> {
    *table.get_mut(offset).ok_or(MalformedTable)? = value;
    Ok(())
}

fn set_i32(table: &mut [u8], offset: usize, value: i32) -> Result<(), MalformedTable> {
    let end = checked_add(offset, size_of::<i32>())?;
    let destination = table.get_mut(offset..end).ok_or(MalformedTable)?;
    destination.copy_from_slice(&value.to_le_bytes());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT_START: usize = 0;
    const PACKAGE_START: usize = 12;
    const TYPE_START: usize = PACKAGE_START + 284;
    const BAG_START: usize = TYPE_START + 24;
    const MEMBER_START: usize = BAG_START + 16;
    const TABLE_LENGTH: usize = MEMBER_START + MAP_SIZE;

    fn test_colors() -> [i32; PALETTE_SIZE] {
        let mut colors = [0; PALETTE_SIZE];
        for (index, color) in colors.iter_mut().enumerate() {
            *color = (0x80_u32.wrapping_add(index as u32) << 16) as i32
                | ((index as u32) << 8) as i32
                | 0x42;
        }
        colors
    }

    fn put_u16(bytes: &mut [u8], offset: usize, value: u16) {
        bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
    }

    fn put_u32(bytes: &mut [u8], offset: usize, value: u32) {
        bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }

    fn put_i32(bytes: &mut [u8], offset: usize, value: i32) {
        bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }

    fn table_with_member(member_type: u8, member_data: i32) -> Vec<u8> {
        let mut bytes = vec![0; TABLE_LENGTH];
        put_u16(&mut bytes, ROOT_START, TABLE);
        put_u16(&mut bytes, ROOT_START + 2, 12);
        put_u32(&mut bytes, ROOT_START + 4, TABLE_LENGTH as u32);
        put_u32(&mut bytes, ROOT_START + 8, 1);

        put_u16(&mut bytes, PACKAGE_START, PACKAGE);
        put_u16(&mut bytes, PACKAGE_START + 2, 284);
        put_u32(
            &mut bytes,
            PACKAGE_START + 4,
            (TABLE_LENGTH - PACKAGE_START) as u32,
        );

        put_u16(&mut bytes, TYPE_START, TYPE);
        put_u16(&mut bytes, TYPE_START + 2, 20);
        put_u32(
            &mut bytes,
            TYPE_START + 4,
            (TABLE_LENGTH - TYPE_START) as u32,
        );
        bytes[TYPE_START + 8] = STYLE_ID;
        bytes[TYPE_START + 9] = 0;
        put_i32(&mut bytes, TYPE_START + 12, 1);
        put_i32(&mut bytes, TYPE_START + 16, 24);
        put_i32(&mut bytes, TYPE_START + 20, 0);

        put_u16(&mut bytes, BAG_START, 16);
        put_u16(&mut bytes, BAG_START + 2, 1);
        put_i32(&mut bytes, BAG_START + 12, 1);

        put_u16(&mut bytes, MEMBER_START + 4, 8);
        bytes[MEMBER_START + 7] = member_type;
        put_i32(&mut bytes, MEMBER_START + 8, member_data);
        bytes
    }

    #[test]
    fn rewrites_palette_references_to_opaque_argb_colors() {
        let colors = test_colors();
        let input = table_with_member(TYPE_REFERENCE, FIRST_PALETTE_ID + 7);
        let output = specialize(&input, &colors).expect("valid table");
        assert_eq!(output[MEMBER_START + 7], TYPE_INT_COLOR_ARGB8);
        assert_eq!(
            i32::from_le_bytes(
                output[MEMBER_START + 8..MEMBER_START + 12]
                    .try_into()
                    .unwrap()
            ),
            colors[7] | 0xff00_0000_u32 as i32
        );
        // Unrelated bytes are untouched.
        assert_eq!(&output[..MEMBER_START + 7], &input[..MEMBER_START + 7]);
        assert_eq!(&output[MEMBER_START + 12..], &input[MEMBER_START + 12..]);
    }

    #[test]
    fn leaves_non_palette_references_and_other_types_unchanged() {
        let colors = test_colors();
        for input in [
            table_with_member(TYPE_REFERENCE, FIRST_PALETTE_ID - 1),
            table_with_member(TYPE_REFERENCE, FIRST_PALETTE_ID + 65),
            table_with_member(TYPE_INT_COLOR_ARGB8, FIRST_PALETTE_ID + 1),
        ] {
            assert_eq!(specialize(&input, &colors).expect("valid table"), input);
        }
    }

    #[test]
    fn accepts_all_65_palette_ids() {
        let colors = test_colors();
        for index in 0..PALETTE_SIZE {
            let input = table_with_member(TYPE_REFERENCE, FIRST_PALETTE_ID + index as i32);
            let output = specialize(&input, &colors).expect("valid table");
            let actual = i32::from_le_bytes(
                output[MEMBER_START + 8..MEMBER_START + 12]
                    .try_into()
                    .unwrap(),
            );
            assert_eq!(actual, colors[index] | 0xff00_0000_u32 as i32);
        }
    }

    #[test]
    fn rejects_every_truncation_and_trailing_bytes() {
        let colors = test_colors();
        let input = table_with_member(TYPE_REFERENCE, FIRST_PALETTE_ID);
        for length in 0..input.len() {
            assert_eq!(
                specialize(&input[..length], &colors),
                Err(MalformedTable),
                "length={length}"
            );
        }
        let mut trailing = input.clone();
        trailing.push(0);
        assert_eq!(specialize(&trailing, &colors), Err(MalformedTable));
    }

    #[test]
    fn rejects_malformed_headers_counts_and_flags() {
        let colors = test_colors();
        let valid = table_with_member(TYPE_REFERENCE, FIRST_PALETTE_ID);

        let mut wrong_root = valid.clone();
        put_u16(&mut wrong_root, 0, 0x0003);
        assert_eq!(specialize(&wrong_root, &colors), Err(MalformedTable));

        let mut small_package_header = valid.clone();
        put_u16(&mut small_package_header, PACKAGE_START + 2, 283);
        assert_eq!(
            specialize(&small_package_header, &colors),
            Err(MalformedTable)
        );

        let mut small_type_header = valid.clone();
        put_u16(&mut small_type_header, TYPE_START + 2, 19);
        assert_eq!(specialize(&small_type_header, &colors), Err(MalformedTable));

        let mut sparse_entries = valid.clone();
        sparse_entries[TYPE_START + 9] = 1;
        assert_eq!(specialize(&sparse_entries, &colors), Err(MalformedTable));

        let mut negative_count = valid.clone();
        put_i32(&mut negative_count, TYPE_START + 12, -1);
        assert_eq!(specialize(&negative_count, &colors), Err(MalformedTable));

        let mut entry_before_header = valid.clone();
        put_i32(&mut entry_before_header, TYPE_START + 16, 16);
        assert_eq!(
            specialize(&entry_before_header, &colors),
            Err(MalformedTable)
        );

        let mut entry_after_chunk = valid.clone();
        put_i32(&mut entry_after_chunk, TYPE_START + 16, 500);
        assert_eq!(specialize(&entry_after_chunk, &colors), Err(MalformedTable));

        let mut bad_offset = valid.clone();
        put_i32(&mut bad_offset, TYPE_START + 20, 4);
        assert_eq!(specialize(&bad_offset, &colors), Err(MalformedTable));

        let mut skipped_entry = valid.clone();
        put_i32(&mut skipped_entry, TYPE_START + 20, -1);
        assert_eq!(specialize(&skipped_entry, &colors), Err(MalformedTable));

        let mut bag_without_flags = valid.clone();
        put_u16(&mut bag_without_flags, BAG_START + 2, 0);
        assert_eq!(specialize(&bag_without_flags, &colors), Err(MalformedTable));

        let mut bag_header_too_small = valid.clone();
        put_u16(&mut bag_header_too_small, BAG_START, 12);
        assert_eq!(
            specialize(&bag_header_too_small, &colors),
            Err(MalformedTable)
        );

        let mut negative_members = valid.clone();
        put_i32(&mut negative_members, BAG_START + 12, -1);
        assert_eq!(specialize(&negative_members, &colors), Err(MalformedTable));

        let mut too_many_members = valid.clone();
        put_i32(&mut too_many_members, BAG_START + 12, 2);
        assert_eq!(specialize(&too_many_members, &colors), Err(MalformedTable));

        let mut wrong_member_size = valid.clone();
        put_u16(&mut wrong_member_size, MEMBER_START + 4, 7);
        assert_eq!(specialize(&wrong_member_size, &colors), Err(MalformedTable));
    }

    #[test]
    fn accepts_multiple_entries_and_skips_absent_ones() {
        // Two entries: index 0 is absent, index 1 points at the bag.
        let length = TYPE_START + 28 + 16 + MAP_SIZE;
        let mut bytes = vec![0; length];
        put_u16(&mut bytes, ROOT_START, TABLE);
        put_u16(&mut bytes, ROOT_START + 2, 12);
        put_u32(&mut bytes, ROOT_START + 4, length as u32);
        put_u16(&mut bytes, PACKAGE_START, PACKAGE);
        put_u16(&mut bytes, PACKAGE_START + 2, 284);
        put_u32(
            &mut bytes,
            PACKAGE_START + 4,
            (length - PACKAGE_START) as u32,
        );
        put_u16(&mut bytes, TYPE_START, TYPE);
        put_u16(&mut bytes, TYPE_START + 2, 20);
        put_u32(&mut bytes, TYPE_START + 4, (length - TYPE_START) as u32);
        bytes[TYPE_START + 8] = STYLE_ID;
        bytes[TYPE_START + 9] = 0;
        put_i32(&mut bytes, TYPE_START + 12, 2);
        // Two 4-byte offsets occupy 8 bytes, so entries start at 28.
        put_i32(&mut bytes, TYPE_START + 16, 28);
        put_i32(&mut bytes, TYPE_START + 20, -1);
        put_i32(&mut bytes, TYPE_START + 24, 0);

        let bag = TYPE_START + 28;
        let member = bag + 16;
        put_u16(&mut bytes, bag, 16);
        put_u16(&mut bytes, bag + 2, 1);
        put_i32(&mut bytes, bag + 12, 1);
        put_u16(&mut bytes, member + 4, 8);
        bytes[member + 7] = TYPE_REFERENCE;
        put_i32(&mut bytes, member + 8, FIRST_PALETTE_ID + 2);

        let colors = test_colors();
        let output = specialize(&bytes, &colors).expect("valid table");
        let actual = i32::from_le_bytes(output[member + 8..member + 12].try_into().unwrap());
        assert_eq!(actual, colors[2] | 0xff00_0000_u32 as i32);
    }
}
