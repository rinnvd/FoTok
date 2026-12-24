use std::sync::OnceLock;

use anyhow::{Context, Result, bail, ensure};

pub(crate) struct ColorRole {
    pub attr: u32,
    pub light: &'static str,
    pub dark: &'static str,
    pub field: &'static str,
}

// The attribute registry and the Compose palette use the same Tux role names.
pub(crate) fn roles() -> Result<&'static [ColorRole]> {
    static ROLES: OnceLock<std::result::Result<Vec<ColorRole>, String>> = OnceLock::new();
    match ROLES.get_or_init(|| {
        parse_roles(include_str!("../../../compat/wallpaper-colors.txt"))
            .map_err(|error| error.to_string())
    }) {
        Ok(roles) => Ok(roles),
        Err(message) => bail!("{message}"),
    }
}

fn parse_roles(source: &'static str) -> Result<Vec<ColorRole>> {
    let newer = usize::from(crate::class_profile::tiktok_version() == "48.0.4");
    let mut roles = Vec::new();
    for (index, row) in source.lines().enumerate() {
        if row.starts_with('#') || row.is_empty() {
            continue;
        }
        let columns: Vec<_> = row.split_ascii_whitespace().collect();
        ensure!(
            columns.len() == 7,
            "invalid wallpaper role on line {}: {row}",
            index + 1
        );
        let attr = columns[1 + newer]
            .strip_prefix("0x")
            .with_context(|| format!("invalid wallpaper attribute on line {}: {row}", index + 1))?;
        ensure!(
            !attr.is_empty(),
            "invalid wallpaper attribute on line {}: {row}",
            index + 1
        );
        let attr = u32::from_str_radix(attr, 16)
            .with_context(|| format!("invalid wallpaper attribute on line {}: {row}", index + 1))?;
        roles.push(ColorRole {
            attr,
            light: columns[3],
            dark: columns[4],
            field: columns[5 + newer],
        });
    }
    ensure!(!roles.is_empty(), "wallpaper role table is empty");
    roles.sort_by_key(|role| role.attr);
    Ok(roles)
}

pub(crate) fn render_lookup(template: &str) -> Result<String> {
    let mut cases = String::new();
    let mut entries = String::new();
    let mut pairs = std::collections::BTreeSet::new();
    for role in roles()? {
        let label = format!(":{}_{}", role.light, role.dark);
        entries.push_str(&format!("        {:#x} -> {label}\n", role.attr));
        if pairs.insert((role.light, role.dark)) {
            cases.push_str(&format!(
                "    {label}\n    if-eqz p1, {label}_dark\n    sget v0, Landroid/R$color;->system_{}:I\n    return v0\n    {label}_dark\n    sget v0, Landroid/R$color;->system_{}:I\n    return v0\n",
                role.light, role.dark
            ));
        }
    }
    let page = if crate::class_profile::tiktok_version() == "48.0.4" {
        "0x7f0603a3"
    } else {
        "0x7f0603a0"
    };
    Ok(template
        .replace("# WALLPAPER_CASES", &cases)
        .replace("# WALLPAPER_ENTRIES", &entries)
        .replace("__FOTOK_PAGE_ATTR__", page))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_roles_parse() {
        let roles = parse_roles(include_str!("../../../compat/wallpaper-colors.txt"))
            .expect("bundled wallpaper roles");
        assert!(!roles.is_empty());
        assert!(roles.windows(2).all(|pair| pair[0].attr <= pair[1].attr));
    }

    #[test]
    fn malformed_roles_return_errors_instead_of_panicking() {
        assert!(parse_roles("Role 0x7f06\tx\n").is_err());
        assert!(parse_roles("Role nope a b c d\n").is_err());
        assert!(parse_roles("Role 0x a b c d\n").is_err());
        assert!(parse_roles("Role 0x7f060001 accent1_100 accent1_100 f1 f2 f3\n").is_ok());
    }
}
