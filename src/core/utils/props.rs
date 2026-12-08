#[derive(Clone, PartialEq)]
pub enum AlignProp {
    Left,
}

impl AlignProp {
    pub fn as_str(&self) -> &'static str {
        match self {
            AlignProp::Left => "left",
        }
    }
}

#[derive(Clone, PartialEq)]
pub enum ColourProp {
    Primary,
    Secondary,
    Light,
    Dark,
}

impl ColourProp {
    pub fn as_str(&self) -> &'static str {
        match self {
            ColourProp::Primary => "primary",
            ColourProp::Secondary => "secondary",
            ColourProp::Dark => "dark",
            ColourProp::Light => "light",
        }
    }
}

#[derive(Clone, PartialEq)]
pub enum PositionProp {
    TopRight,
}

impl PositionProp {
    pub fn as_str(&self) -> &'static str {
        match self {
            PositionProp::TopRight => "top-right",
        }
    }
}

#[derive(Clone, PartialEq)]
pub enum SizeProp {
    Small,
    Medium,
    Large,
}

impl SizeProp {
    pub fn as_str(&self) -> &'static str {
        match self {
            SizeProp::Small => "small",
            SizeProp::Medium => "medium",
            SizeProp::Large => "large",
        }
    }
}
