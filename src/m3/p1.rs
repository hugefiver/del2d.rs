use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Version {
    V3_00 = 1,
    V3_03 = 2,
    V4_00 = 3,
    V4_02 = 4,
    V5_00 = 5,
    V5_03 = 6,
}

impl Version {
    pub fn f256(v: u8) -> Result<Self, T077> {
        match v {
            1 => Ok(Version::V3_00),
            2 => Ok(Version::V3_03),
            3 => Ok(Version::V4_00),
            4 => Ok(Version::V4_02),
            5 => Ok(Version::V5_00),
            6 => Ok(Version::V5_03),
            _ => Err(T077::UnsupportedVersion(v)),
        }
    }

    pub fn f395(&self) -> usize {
        if *self >= Version::V5_03 { 1920 } else { 640 }
    }

    pub fn f394(&self) -> usize {
        self.f395() / 4
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Version::V3_00 => write!(f, "V3.0 (SDK 3.0)"),
            Version::V3_03 => write!(f, "V3.3 (SDK 3.3)"),
            Version::V4_00 => write!(f, "V4.0 (SDK 4.0)"),
            Version::V4_02 => write!(f, "V4.2 (SDK 4.2)"),
            Version::V5_00 => write!(f, "V5.0 (SDK 5.0)"),
            Version::V5_03 => write!(f, "V5.3 (SDK 5.3)"),
        }
    }
}

#[derive(Debug)]
pub struct Header {
    pub version: Version,
    pub is_big_endian: bool,
}

#[derive(Debug)]
pub struct T018 {
    pub pixels_per_unit: f32,
    pub origin_x: f32,
    pub origin_y: f32,
    pub width: f32,
    pub height: f32,
    pub flags: u8,
}

#[derive(Debug, Default)]
pub struct T029 {
    pub raw: Vec<u32>,
}

impl T029 {
    pub fn parts(&self) -> u32 {
        self.get(0)
    }
    pub fn deformers(&self) -> u32 {
        self.get(1)
    }
    pub fn warp_deformers(&self) -> u32 {
        self.get(2)
    }
    pub fn rotation_deformers(&self) -> u32 {
        self.get(3)
    }
    pub fn art_meshes(&self) -> u32 {
        self.get(4)
    }
    pub fn parameters(&self) -> u32 {
        self.get(5)
    }
    pub fn part_keyforms(&self) -> u32 {
        self.get(6)
    }
    pub fn warp_deformer_keyforms(&self) -> u32 {
        self.get(7)
    }
    pub fn rotation_deformer_keyforms(&self) -> u32 {
        self.get(8)
    }
    pub fn art_mesh_keyforms(&self) -> u32 {
        self.get(9)
    }
    pub fn keyform_positions(&self) -> u32 {
        self.get(10)
    }
    pub fn parameter_binding_indices(&self) -> u32 {
        self.get(11)
    }
    pub fn keyform_bindings(&self) -> u32 {
        self.get(12)
    }
    pub fn parameter_bindings(&self) -> u32 {
        self.get(13)
    }
    pub fn keys(&self) -> u32 {
        self.get(14)
    }
    pub fn uvs(&self) -> u32 {
        self.get(15)
    }
    pub fn position_indices(&self) -> u32 {
        self.get(16)
    }
    pub fn drawable_masks(&self) -> u32 {
        self.get(17)
    }
    pub fn draw_order_groups(&self) -> u32 {
        self.get(18)
    }
    pub fn draw_order_group_objects(&self) -> u32 {
        self.get(19)
    }
    pub fn glue(&self) -> u32 {
        self.get(20)
    }
    pub fn glue_info(&self) -> u32 {
        self.get(21)
    }
    pub fn glue_keyforms(&self) -> u32 {
        self.get(22)
    }

    pub fn f304(&self) -> u32 {
        self.get(23)
    }
    pub fn f306(&self) -> u32 {
        self.get(24)
    }
    pub fn f049(&self) -> u32 {
        self.get(25)
    }
    pub fn f048(&self) -> u32 {
        self.get(26)
    }
    pub fn f054(&self) -> u32 {
        self.get(27)
    }
    pub fn f050(&self) -> u32 {
        self.get(28)
    }
    pub fn f045(&self) -> u32 {
        self.get(29)
    }
    pub fn f047(&self) -> u32 {
        self.get(30)
    }
    pub fn f046(&self) -> u32 {
        self.get(31)
    }

    pub fn f052(&self) -> u32 {
        self.get(32)
    }
    pub fn f053(&self) -> u32 {
        self.get(33)
    }
    pub fn f051(&self) -> u32 {
        self.get(34)
    }

    pub fn f393(&self) -> u32 {
        self.get(35)
    }
    pub fn f392(&self) -> u32 {
        self.get(36)
    }

    pub(super) fn get(&self, idx: usize) -> u32 {
        self.raw.get(idx).copied().unwrap_or(0)
    }
}

#[derive(Debug, Default)]
pub struct Parts {
    pub ids: Vec<String>,
    pub keyform_binding_indices: Vec<i32>,
    pub keyform_sources_begin: Vec<i32>,
    pub keyform_sources_count: Vec<i32>,
    pub is_visible: Vec<u32>,
    pub is_enabled: Vec<u32>,
    pub parent_part_indices: Vec<i32>,

    pub offscreen_rendering_sources_indices: Vec<i32>,
}

#[derive(Debug, Default)]
pub struct T034 {
    pub ids: Vec<String>,
    pub keyform_binding_indices: Vec<i32>,
    pub is_visible: Vec<u32>,
    pub is_enabled: Vec<u32>,
    pub parent_part_indices: Vec<i32>,
    pub parent_deformer_indices: Vec<i32>,
    pub types: Vec<u32>,
    pub specific_sources_indices: Vec<i32>,
}

#[derive(Debug, Default)]
pub struct T246 {
    pub keyform_binding_band_sources_index: Vec<i32>,
    pub keyform_sources_begin: Vec<i32>,
    pub keyform_sources_count: Vec<i32>,
    pub vertex_counts: Vec<i32>,
    pub rows: Vec<i32>,
    pub columns: Vec<i32>,
}

#[derive(Debug, Default)]
pub struct T159 {
    pub keyform_binding_indices: Vec<i32>,
    pub keyform_sources_begin: Vec<i32>,
    pub keyform_sources_count: Vec<i32>,
    pub base_angles: Vec<f32>,
}

#[derive(Debug, Default)]
pub struct T009 {
    pub ids: Vec<String>,
    pub keyform_binding_indices: Vec<i32>,
    pub keyform_sources_begin: Vec<i32>,
    pub keyform_sources_count: Vec<i32>,
    pub is_visible: Vec<u32>,
    pub is_enabled: Vec<u32>,
    pub parent_part_indices: Vec<i32>,
    pub parent_deformer_indices: Vec<i32>,
    pub texture_nos: Vec<u32>,
    pub drawable_flags: Vec<u8>,
    pub vertex_counts: Vec<i32>,
    pub uv_sources_begin: Vec<i32>,
    pub position_index_sources_begin: Vec<i32>,
    pub position_index_sources_count: Vec<i32>,
    pub drawable_mask_sources_begin: Vec<i32>,
    pub drawable_mask_sources_count: Vec<i32>,
}

#[derive(Debug, Default)]
pub struct T131 {
    pub ids: Vec<String>,
    pub max_values: Vec<f32>,
    pub min_values: Vec<f32>,
    pub default_values: Vec<f32>,
    pub is_repeat: Vec<u32>,
    pub decimal_places: Vec<u32>,
    pub parameter_binding_sources_begin: Vec<i32>,
    pub parameter_binding_sources_count: Vec<i32>,
}

#[derive(Debug, Default)]
pub struct T133 {
    pub draw_orders: Vec<f32>,

    pub offscreen_rendering_keyform_sources_indices: Vec<i32>,
}

#[derive(Debug, Default)]
pub struct T123 {
    pub opacities: Vec<f32>,
    pub keyform_multiply_color_sources_begin: Vec<i32>,
    pub keyform_screen_color_sources_begin: Vec<i32>,
}

#[derive(Debug, Default)]
pub struct T244 {
    pub opacities: Vec<f32>,
    pub keyform_position_sources_begin: Vec<i32>,
}

#[derive(Debug, Default)]
pub struct T158 {
    pub opacities: Vec<f32>,
    pub angles: Vec<f32>,
    pub origin_x: Vec<f32>,
    pub origin_y: Vec<f32>,
    pub scales: Vec<f32>,
    pub is_reflect_x: Vec<u32>,
    pub is_reflect_y: Vec<u32>,
}

#[derive(Debug, Default)]
pub struct T005 {
    pub opacities: Vec<f32>,
    pub draw_orders: Vec<f32>,
    pub keyform_position_sources_begin: Vec<i32>,
}

#[derive(Debug, Default)]
pub struct T068 {
    pub parameter_binding_index_sources_begin: Vec<i32>,
    pub parameter_binding_index_sources_count: Vec<i32>,
}

#[derive(Debug, Default)]
pub struct T127 {
    pub keys_sources_begin: Vec<i32>,
    pub keys_sources_count: Vec<i32>,
}

#[derive(Debug, Default)]
pub struct T130 {
    pub keys_sources_begin: Vec<i32>,
    pub keys_sources_count: Vec<i32>,
}

#[derive(Debug, Default)]
pub struct T038 {
    pub object_sources_begin: Vec<i32>,
    pub object_sources_count: Vec<i32>,
    pub object_sources_total_count: Vec<i32>,
    pub maximum_draw_orders: Vec<u32>,
    pub minimum_draw_orders: Vec<u32>,
}

#[derive(Debug, Default)]
pub struct T037 {
    pub types: Vec<u32>,
    pub indices: Vec<i32>,
    pub self_indices: Vec<i32>,
}

#[derive(Debug, Default)]
pub struct T056 {
    pub ids: Vec<String>,
    pub keyform_binding_indices: Vec<i32>,
    pub keyform_sources_begin: Vec<i32>,
    pub keyform_sources_count: Vec<i32>,
    pub art_mesh_indices_a: Vec<i32>,
    pub art_mesh_indices_b: Vec<i32>,
    pub glue_info_sources_begin: Vec<i32>,
    pub glue_info_sources_count: Vec<i32>,
}

#[derive(Debug, Default)]
pub struct T057 {
    pub weights: Vec<f32>,

    pub position_indices: Vec<i16>,
}

pub(crate) fn f650<E>(
    indices: &[i16],
    limits: [usize; 2],
    unpaired: impl FnOnce() -> E,
    invalid: impl Fn(&'static str, i32, usize) -> E,
) -> Result<(), E> {
    let (pairs, remainder) = indices.as_chunks::<2>();
    if !remainder.is_empty() {
        return Err(unpaired());
    }
    for pair in pairs {
        for (field, vertex, limit) in [
            ("vertexA", pair[0], limits[0]),
            ("vertexB", pair[1], limits[1]),
        ] {
            if vertex < 0 || vertex as usize >= limit {
                return Err(invalid(field, i32::from(vertex), limit));
            }
        }
    }
    Ok(())
}

#[derive(Debug, Default)]
pub struct T058 {
    pub intensities: Vec<f32>,
}

#[derive(Debug, Default)]
pub struct T245 {
    pub is_quad_source: Vec<u32>,
}

#[derive(Debug)]
pub struct T076 {
    pub header: Header,
    pub canvas: T018,
    pub counts: T029,
    pub parts: Parts,
    pub deformers: T034,
    pub warp_deformers: T246,
    pub rotation_deformers: T159,
    pub art_meshes: T009,
    pub parameters: T131,
    pub part_keyforms: T133,
    pub offscreen_rendering_keyforms: Option<T123>,
    pub warp_deformer_keyforms: T244,
    pub rotation_deformer_keyforms: T158,
    pub art_mesh_keyforms: T005,
    pub keyform_positions: Vec<f32>,
    pub parameter_binding_indices: Vec<i32>,
    pub keyform_bindings: T068,
    pub parameter_bindings: T127,
    pub parameter_extensions: Option<T130>,
    pub keys: Vec<f32>,
    pub uvs: Vec<f32>,
    pub position_indices: Vec<i16>,
    pub drawable_masks: Vec<i32>,
    pub draw_order_groups: T038,
    pub draw_order_group_objects: T037,
    pub glue: T056,
    pub glue_info: T057,
    pub glue_keyforms: T058,

    pub warp_deformer_keyforms_v3_3: Option<T245>,

    pub offsets: Vec<u32>,
}

#[derive(Debug)]
pub struct T078 {
    pub(super) model: T076,
    pub(super) art_mesh_materials: Option<Vec<T006>>,
    pub(super) offscreen_parts: Option<T122>,
    pub(super) scalar_morphs: Option<T208>,
}

impl T078 {
    pub fn f253(model: T076) -> Self {
        Self {
            model,
            art_mesh_materials: None,
            offscreen_parts: None,
            scalar_morphs: None,
        }
    }

    pub fn model(&self) -> &T076 {
        &self.model
    }

    pub(crate) fn art_mesh_materials(&self) -> Option<&[T006]> {
        self.art_mesh_materials.as_deref()
    }

    pub(crate) fn offscreen_parts(&self) -> Option<&T122> {
        self.offscreen_parts.as_ref()
    }

    pub(crate) fn scalar_morphs(&self) -> Option<&T208> {
        self.scalar_morphs.as_ref()
    }
}
