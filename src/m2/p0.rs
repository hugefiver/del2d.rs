use super::*;

pub(super) const K088: &[u8; 4] = b"8BPS";
pub(super) const K089: u16 = 1;
pub(super) const K083: u16 = 4;
pub(super) const K087: u16 = 8;
pub(super) const K084: u16 = 3;
pub(super) const K057: u32 = 16_384;
pub(super) const K058: u64 = 16_384 * 16_384;
pub(super) const K027: i16 = 0;
pub(super) const K026: i16 = 1;
pub(super) const K025: i16 = 2;
pub(super) const K024: i16 = -1;
pub(super) const K028: i16 = -2;
pub(super) const K086: u16 = 0;
pub(super) const K085: u16 = 1;
pub(super) const K049: [(i16, usize); 4] = [(K024, 3), (K027, 0), (K026, 1), (K025, 2)];

#[derive(Clone, Debug)]
pub struct T152<'a> {
    pub name: &'a str,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub rgba: &'a [u8],
    pub opacity: u8,
    pub visible: bool,
}

#[derive(Clone, Debug)]
pub enum T151<'a> {
    Raster(T152<'a>),
    GroupStart { name: String, visible: bool },
    GroupEnd,
}

#[derive(Clone, Debug)]
pub struct T126 {
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub opacity: u8,
    pub visible: bool,
    pub blend_mode: Option<String>,
}

#[derive(Clone, Debug)]
pub enum T125 {
    Raster(T126),
    GroupStart { name: String, visible: bool },
    GroupEnd,
}

impl T125 {
    pub(super) fn borrowed(&self) -> T151<'_> {
        match self {
            T125::Raster(layer) => T151::Raster(T152 {
                name: &layer.name,
                x: layer.x,
                y: layer.y,
                width: layer.width,
                height: layer.height,
                rgba: &layer.rgba,
                opacity: layer.opacity,
                visible: layer.visible,
            }),
            T125::GroupStart { name, visible } => T151::GroupStart {
                name: name.clone(),
                visible: *visible,
            },
            T125::GroupEnd => T151::GroupEnd,
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum T150 {
    #[error("image dimensions must be non-zero")]
    ZeroDimensions,

    #[error("RGBA buffer length mismatch: expected {expected} bytes, got {actual}")]
    RgbaLengthMismatch { expected: usize, actual: usize },

    #[error("mask buffer length mismatch: expected {expected} bytes, got {actual}")]
    MaskLengthMismatch { expected: usize, actual: usize },

    #[error("mask index {index} does not identify a raster layer")]
    InvalidMaskLayer { index: usize },

    #[error("value out of PSD range: {field}={value}")]
    OutOfRange { field: &'static str, value: u64 },

    #[error(
        "PSD dimensions {width}x{height} exceed limits: max dimension {max_dimension}, max pixels {max_pixels}"
    )]
    DimensionsTooLarge {
        width: u32,
        height: u32,
        max_dimension: u32,
        max_pixels: u64,
    },

    #[error("I/O error while writing PSD: {kind:?}")]
    Io { kind: io::ErrorKind },
}
impl From<io::Error> for T150 {
    fn from(error: io::Error) -> Self {
        Self::Io { kind: error.kind() }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct T153 {
    pub(super) blend_key: &'static [u8; 4],
    pub(super) transparency_shapes_layer: bool,
}

impl T153 {
    pub(crate) fn f257(color: &str, alpha: &str) -> Option<Self> {
        if alpha != "OVER" {
            return None;
        }
        let (blend_key, transparency_shapes_layer) = match color {
            "NORMAL" => (b"norm", true),
            "ADD_R2_TSL" => (b"lddg", true),
            "ADD_R2" => (b"lddg", false),
            "DARKEN" => (b"dark", true),
            "MULTIPLY_R2" => (b"mul ", true),
            "COLORBURN_TSL" => (b"idiv", true),
            "LINEARBURN_TSL" => (b"lbrn", true),
            "LIGHTEN" => (b"lite", true),
            "SCREEN" => (b"scrn", true),
            "COLORDODGE_TSL" => (b"div ", true),
            "OVERLAY" => (b"over", true),
            "SOFTLIGHT" => (b"sLit", true),
            "HARDLIGHT" => (b"hLit", true),
            "LINEARLIGHT_TSL" => (b"lLit", true),
            "HSL_HUE" => (b"hue ", true),
            "HSL_COLOR" => (b"colr", true),
            _ => return None,
        };
        Some(Self {
            blend_key,
            transparency_shapes_layer,
        })
    }
}
