use core::fmt;
use std::fmt::Write as _;

use crate::core::db;
use crate::core::error::{Error, ParseError};
use crate::core::settings::{get_or_insert_setting, settings_keys};
use crate::core::utils::parse;
use dioxus::prelude::*;

pub const COLOUR_PRIMARY_DEFAULT: RGB = RGB(236, 77, 37);
pub const COLOUR_SECONDARY_DEFAULT: RGB = RGB(43, 207, 206);
pub const COLOUR_GREY_DEFAULT: RGB = RGB(147, 149, 153);
pub const COLOUR_WHITE_DEFAULT: RGB = RGB(250, 250, 250);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HEX(String);
impl HEX {
    pub fn from_rgb(rgb: &RGB) -> Self {
        let RGB(r, g, b) = *rgb;
        Self(format!("#{r:02X}{g:02X}{b:02X}"))
    }
    pub fn from_hsv(hsv: &HSV) -> Self {
        Self::from_rgb(&RGB::from_hsv(&hsv))
    }
}
impl fmt::Display for HEX {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RGB(pub u8, pub u8, pub u8);
impl RGB {
    pub fn from_str(value: &str) -> Result<Self, Error> {
        let values: Vec<&str> = value.trim().split(',').collect();
        if values.len() == 3 {
            Ok(Self(
                parse::str_to_u8(values[0].trim())?,
                parse::str_to_u8(values[1].trim())?,
                parse::str_to_u8(values[2].trim())?,
            ))
        } else {
            Err(ParseError::ParseRGBFailed { message: format!("Failed to parse &str `{}` into RGB. Expected 3 segments (e.g. 255,255,255), received {} segments.", value, values.len()) }.into())
        }
    }
    pub fn as_css_string(&self) -> String {
        format!("rgb({}, {}, {})", self.0, self.1, self.2)
    }

    pub fn as_stored_string(&self) -> String {
        format!("{},{},{}", self.0, self.1, self.2)
    }

    pub fn from_hsv(hsv: &HSV) -> Self {
        let s = hsv.1.min(100) as f32 / 100.0;
        let h = (hsv.0 % 360) as f32;
        let v = hsv.2.min(100) as f32 / 100.0;

        let c = v * s;
        let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
        let m = v - c;

        let (r, g, b) = match h {
            h if h < 60.0 => (c, x, 0.0),
            h if h < 120.0 => (x, c, 0.0),
            h if h < 180.0 => (0.0, c, x),
            h if h < 240.0 => (0.0, x, c),
            h if h < 300.0 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };

        let to_channel = |channel: f32| ((channel + m) * 255.0).round() as u8;
        Self(to_channel(r), to_channel(g), to_channel(b))
    }

    fn darken_rgb(base: &RGB, factor: f32) -> RGB {
        let to_channel = |channel: u8| (channel as f32 * (1.0 - factor)) as u8;
        Self(to_channel(base.0), to_channel(base.1), to_channel(base.2))
    }

    fn lighten_rgb(base: &RGB, factor: f32) -> RGB {
        let to_channel = |channel: u8| (channel as f32 + (255.0 - channel as f32) * factor) as u8;
        Self(to_channel(base.0), to_channel(base.1), to_channel(base.2))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RGBA(u8, u8, u8, f32);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HSV(pub u16, pub u16, pub u16);
impl HSV {
    pub fn from_rgb(rgb: &RGB) -> Self {
        let r = rgb.0 as f32 / 255.0;
        let g = rgb.1 as f32 / 255.0;
        let b = rgb.2 as f32 / 255.0;

        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;

        let h = if delta == 0.0 {
            0.0
        } else if max == r {
            60.0 * ((g - b) / delta).rem_euclid(6.0)
        } else if max == g {
            60.0 * ((b - r) / delta + 2.0)
        } else {
            60.0 * ((r - g) / delta + 4.0)
        };

        let s = if max == 0.0 { 0.0 } else { delta / max * 100.0 };

        let h = (h.round() as u16) % 360;
        let s = s.round() as u16;
        let v = (max * 100.0).round() as u16;
        Self(h, s, v)
    }
}

#[derive(Clone)]
pub struct Shades {
    pub _10: RGB,
    pub _20: RGB,
    pub _30: RGB,
    pub _40: RGB,
    pub _50: RGB,
    pub _60: RGB,
    pub _70: RGB,
    pub _80: RGB,
    pub _90: RGB,
}

impl Shades {
    pub fn init_from_base(base: &RGB) -> Self {
        Self {
            _10: RGB::lighten_rgb(&base, 0.8),
            _20: RGB::lighten_rgb(&base, 0.6),
            _30: RGB::lighten_rgb(&base, 0.4),
            _40: RGB::lighten_rgb(&base, 0.2),
            _50: *base,
            _60: RGB::darken_rgb(&base, 0.2),
            _70: RGB::darken_rgb(&base, 0.4),
            _80: RGB::darken_rgb(&base, 0.6),
            _90: RGB::darken_rgb(&base, 0.8),
        }
    }
}

#[derive(Clone)]
pub struct ShadesTrans {
    pub _10: Transparent,
    pub _20: Transparent,
    pub _30: Transparent,
    pub _40: Transparent,
    pub _50: Transparent,
    pub _60: Transparent,
    pub _70: Transparent,
    pub _80: Transparent,
    pub _90: Transparent,
}
impl ShadesTrans {
    pub fn init_from_base(base: &RGB) -> Self {
        let shades = Shades::init_from_base(&base);
        Self {
            _10: Transparent::init_from_base(&shades._10),
            _20: Transparent::init_from_base(&shades._20),
            _30: Transparent::init_from_base(&shades._30),
            _40: Transparent::init_from_base(&shades._40),
            _50: Transparent::init_from_base(&shades._50),
            _60: Transparent::init_from_base(&shades._60),
            _70: Transparent::init_from_base(&shades._70),
            _80: Transparent::init_from_base(&shades._80),
            _90: Transparent::init_from_base(&shades._90),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Transparent {
    pub _10: RGBA,
    pub _20: RGBA,
    pub _30: RGBA,
    pub _40: RGBA,
    pub _50: RGBA,
    pub _60: RGBA,
    pub _70: RGBA,
    pub _80: RGBA,
    pub _90: RGBA,
}
impl Transparent {
    pub fn init_from_base(base: &RGB) -> Self {
        Self {
            _10: RGBA(base.0, base.1, base.2, 0.1),
            _20: RGBA(base.0, base.1, base.2, 0.2),
            _30: RGBA(base.0, base.1, base.2, 0.3),
            _40: RGBA(base.0, base.1, base.2, 0.4),
            _50: RGBA(base.0, base.1, base.2, 0.5),
            _60: RGBA(base.0, base.1, base.2, 0.6),
            _70: RGBA(base.0, base.1, base.2, 0.7),
            _80: RGBA(base.0, base.1, base.2, 0.8),
            _90: RGBA(base.0, base.1, base.2, 0.9),
        }
    }
}

#[derive(Clone)]
pub struct Colour {
    pub base: RGB,
    pub solid: Shades,
    pub transparent: ShadesTrans,
}

impl Colour {
    fn from_base(base: RGB) -> Self {
        Self {
            solid: Shades::init_from_base(&base),
            transparent: ShadesTrans::init_from_base(&base),
            base,
        }
    }
}

#[derive(Clone)]
pub struct ColourProfile {
    pub primary: Colour,
    pub secondary: Colour,
    pub grey: Colour,
    pub white: RGB,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ColourSettings {
    pub primary: RGB,
    pub secondary: RGB,
    pub grey: RGB,
    pub white: RGB,
}

impl ColourSettings {
    pub fn new() -> Self {
        Self {
            primary: COLOUR_PRIMARY_DEFAULT,
            secondary: COLOUR_SECONDARY_DEFAULT,
            grey: COLOUR_GREY_DEFAULT,
            white: COLOUR_WHITE_DEFAULT,
        }
    }
    pub fn profile(&self) -> ColourProfile {
        ColourProfile {
            primary: Colour::from_base(self.primary),
            secondary: Colour::from_base(self.secondary),
            grey: Colour::from_base(self.grey),
            white: self.white.clone(),
        }
    }

    pub fn init(stored_settings: &[db::schema::Settings]) -> Result<ColourSettings, Error> {
        let mut settings = ColourSettings::new();

        let default_primary_string = COLOUR_PRIMARY_DEFAULT.as_stored_string();
        let default_secondary_string = COLOUR_SECONDARY_DEFAULT.as_stored_string();

        let colour_primary = get_or_insert_setting(
            stored_settings,
            settings_keys::COLOUR_PRIMARY,
            &default_primary_string,
        )?;
        settings.primary = RGB::from_str(&colour_primary)?;

        let colour_secondary = get_or_insert_setting(
            stored_settings,
            settings_keys::COLOUR_SECONDARY,
            &default_secondary_string,
        )?;
        settings.secondary = RGB::from_str(&colour_secondary)?;

        settings.grey = COLOUR_GREY_DEFAULT;
        settings.white = COLOUR_WHITE_DEFAULT;

        Ok(settings)
    }
}

pub fn build_css_vars(profile: &ColourProfile) -> String {
    let mut css = String::new();

    let RGB(r, g, b) = profile.white;
    write!(css, "--colour-white: rgb({r}, {g}, {b});").unwrap();

    for (name, colour) in [
        ("primary", &profile.primary),
        ("secondary", &profile.secondary),
        ("grey", &profile.grey),
    ] {
        let RGB(r, g, b) = colour.base;
        write!(css, "--colour-{name}: rgb({r}, {g}, {b});").unwrap();

        let s = &colour.solid;
        let shades = [
            s._10, s._20, s._30, s._40, s._50, s._60, s._70, s._80, s._90,
        ];

        for (i, RGB(r, g, b)) in shades.into_iter().enumerate() {
            let shade = (i + 1) * 10;
            write!(css, "--colour-{name}-{shade}: rgb({r}, {g}, {b});").unwrap();

            for alpha in 1..=9 {
                let opacity = alpha * 10;
                write!(
                    css,
                    "--colour-{name}-{shade}-{opacity}: rgba({r}, {g}, {b}, 0.{alpha});"
                )
                .unwrap();
            }
        }
    }

    css
}
