use crate::palette::{Rgb, generate_palette};

/// The seed token: the few colors a theme is generated from.
#[derive(Debug, Clone, PartialEq)]
pub struct SeedToken {
    /// The primary brand color (antd step 6).
    pub color_primary: Rgb,
    /// The success color.
    pub color_success: Rgb,
    /// The warning color.
    pub color_warning: Rgb,
    /// The error color.
    pub color_error: Rgb,
    /// The info color.
    pub color_info: Rgb,
    /// Whether components derive the dark algorithm.
    pub dark: bool,
}

impl Default for SeedToken {
    fn default() -> Self {
        SeedToken {
            color_primary: Rgb::from_hex("#1677ff").unwrap(),
            color_success: Rgb::from_hex("#52c41a").unwrap(),
            color_warning: Rgb::from_hex("#faad14").unwrap(),
            color_error: Rgb::from_hex("#ff4d4f").unwrap(),
            color_info: Rgb::from_hex("#1677ff").unwrap(),
            dark: false,
        }
    }
}

/// Alias tokens every component consumes, derived from the seed palette.
#[derive(Debug, Clone, PartialEq)]
pub struct AliasToken {
    /// Primary color (palette step 6 of the seed).
    pub color_primary: String,
    /// Primary hover color (step 5).
    pub color_primary_hover: String,
    /// Primary active color (step 7).
    pub color_primary_active: String,
    /// Success palette steps.
    pub color_success: String,
    /// Warning palette steps.
    pub color_warning: String,
    /// Error palette steps.
    pub color_error: String,
    /// Background of page bodies.
    pub color_bg_layout: String,
    /// Background of containers.
    pub color_bg_container: String,
    /// Background of elevated containers.
    pub color_bg_elevated: String,
    /// Primary body text color.
    pub color_text: String,
    /// Secondary text color.
    pub color_text_secondary: String,
    /// Disabled text color.
    pub color_text_disabled: String,
    /// Default border color.
    pub color_border: String,
    /// Border radius base, in px.
    pub border_radius: u32,
}

/// Derives alias tokens from a seed token using the antd palette algorithm.
pub fn derive_alias(seed: &SeedToken) -> AliasToken {
    let primary = generate_palette(seed.color_primary);
    let (.., layout_light, container_light, text_light) = if seed.dark {
        ("#141414", "#1f1f1f", "rgba(255, 255, 255, 0.85)")
    } else {
        ("#f5f5f5", "#ffffff", "rgba(0, 0, 0, 0.88)")
    };
    AliasToken {
        color_primary: primary[5].to_hex(),
        color_primary_hover: primary[4].to_hex(),
        color_primary_active: primary[6].to_hex(),
        color_success: seed.color_success.to_hex(),
        color_warning: seed.color_warning.to_hex(),
        color_error: seed.color_error.to_hex(),
        color_bg_layout: layout_light.to_string(),
        color_bg_container: container_light.to_string(),
        color_bg_elevated: if seed.dark {
            "#262626".into()
        } else {
            "#ffffff".into()
        },
        color_text: text_light.to_string(),
        color_text_secondary: if seed.dark {
            "rgba(255, 255, 255, 0.65)".into()
        } else {
            "rgba(0, 0, 0, 0.65)".into()
        },
        color_text_disabled: if seed.dark {
            "rgba(255, 255, 255, 0.25)".into()
        } else {
            "rgba(0, 0, 0, 0.25)".into()
        },
        color_border: if seed.dark {
            "#424242".into()
        } else {
            "#d9d9d9".into()
        },
        border_radius: 6,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_seed_is_antd_blue() {
        let seed = SeedToken::default();
        assert_eq!(seed.color_primary, Rgb::from_hex("#1677ff").unwrap());
        assert!(!seed.dark);
    }

    #[test]
    fn alias_chain_matches_palette() {
        let seed = SeedToken::default();
        let alias = derive_alias(&seed);
        assert_eq!(alias.color_primary, "#1677ff");
        assert_eq!(
            alias.color_primary_hover,
            crate::palette::palette_hex(seed.color_primary, 5)
        );
        assert_eq!(
            alias.color_primary_active,
            crate::palette::palette_hex(seed.color_primary, 7)
        );
    }

    #[test]
    fn dark_theme_switches_surfaces() {
        let seed = SeedToken {
            dark: true,
            ..SeedToken::default()
        };
        let alias = derive_alias(&seed);
        assert_eq!(alias.color_bg_layout, "#141414");
        assert_eq!(alias.color_bg_container, "#1f1f1f");
        assert_eq!(alias.color_bg_elevated, "#262626");
        assert_ne!(
            alias.color_text,
            derive_alias(&SeedToken::default()).color_text
        );
    }

    #[test]
    fn custom_brand_recolors_primary_chain() {
        let seed = SeedToken {
            color_primary: Rgb::from_hex("#722ed1").unwrap(),
            ..SeedToken::default()
        };
        let alias = derive_alias(&seed);
        assert_eq!(alias.color_primary, "#722ed1");
        assert_ne!(alias.color_primary_hover, alias.color_primary);
    }
}
