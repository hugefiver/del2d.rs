use super::{Error, HashMap, HashSet, T036, T076, T078, Value};

pub(super) const K064: usize = 32;
pub(super) const K065: usize = 256 * 1024 * 1024;
pub(super) const K066: u32 = 8_192;
pub(super) const K067: u64 = 8_192 * 8_192;
pub(super) const K060: u32 = 16_384;
pub(super) const K061: u64 = 16_384 * 16_384;
pub(super) const K062: usize = 8_192;
pub(super) const K063: u64 = 512 * 1024 * 1024;
pub const K082: usize = 102_400;

pub struct T239 {
    pub width: u32,
    pub height: u32,
    pub png_bytes: Vec<u8>,
    pub archive_path: String,
}

pub struct T026 {
    pub document: T036,
    pub file_entries: Vec<(String, Vec<u8>)>,
    pub psd_sidecar_entries: Vec<T154>,
    pub canvas_width: i32,
    pub canvas_height: i32,
}

pub struct T154 {
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub layers: Vec<crate::m2::T125>,
}

#[derive(Debug, Error)]
pub enum T024 {
    #[error("synthetic PSD requested but no textures are available")]
    SyntheticPsdNoTextures,

    #[error("synthetic PSD supports at most {limit} textures, got {actual}")]
    SyntheticPsdTextureCount { actual: usize, limit: usize },

    #[error("synthetic PSD texture {texture_index} is {actual} bytes, exceeding limit {limit}")]
    SyntheticPsdTextureBytes {
        texture_index: usize,
        actual: usize,
        limit: usize,
    },

    #[error(
        "synthetic PSD texture {texture_index} has unsupported dimensions {width}x{height}; max dimension {max_dimension}, max pixels {max_pixels}"
    )]
    SyntheticPsdTextureDimensions {
        texture_index: usize,
        width: u32,
        height: u32,
        max_dimension: u32,
        max_pixels: u64,
    },

    #[error("failed to decode texture {texture_index} PNG for synthetic PSD: {message}")]
    SyntheticPsdPngDecode {
        texture_index: usize,
        message: String,
    },

    #[error(
        "failed to encode synthetic PSD layer PNG for texture {texture_index} layer {layer_index}: {message}"
    )]
    SyntheticPsdPngEncode {
        texture_index: usize,
        layer_index: usize,
        message: String,
    },

    #[error(
        "decoded synthetic PSD texture {texture_index} dimensions mismatch: expected {expected_width}x{expected_height}, got {actual_width}x{actual_height}"
    )]
    SyntheticPsdTextureDimensionMismatch {
        texture_index: usize,
        expected_width: u32,
        expected_height: u32,
        actual_width: u32,
        actual_height: u32,
    },

    #[error("synthetic PSD generated {actual} layers, exceeding limit {limit}")]
    SyntheticPsdLayerCount { actual: usize, limit: usize },

    #[error("synthetic PSD raster layer pixels total {actual}, exceeding limit {limit}")]
    SyntheticPsdRasterPixels { actual: u64, limit: u64 },

    #[error(
        "synthetic PSD document has unsupported dimensions {width}x{height}; max dimension {max_dimension}, max pixels {max_pixels}"
    )]
    SyntheticPsdDocumentDimensions {
        width: u32,
        height: u32,
        max_dimension: u32,
        max_pixels: u64,
    },

    #[error("keyform grid '{owner}' has no parameter bindings for binding index {binding_index}")]
    KeyformGridEmptyBinding { owner: String, binding_index: i32 },

    #[error(
        "keyform grid '{owner}' binding index {binding_index} range {begin}..{end} exceeds parameter binding indices length {len}"
    )]
    KeyformGridBindingRange {
        owner: String,
        binding_index: i32,
        begin: i32,
        end: i32,
        len: usize,
    },

    #[error(
        "keyform grid '{owner}' binding index {binding_index} references parameter binding {parameter_binding_index}, but length is {len}"
    )]
    KeyformGridParameterBindingIndex {
        owner: String,
        binding_index: i32,
        parameter_binding_index: i32,
        len: usize,
    },

    #[error(
        "keyform grid '{owner}' parameter binding {parameter_binding_index} key range {begin}..{end} exceeds keys length {len}"
    )]
    KeyformGridParameterBindingRange {
        owner: String,
        parameter_binding_index: i32,
        begin: i32,
        end: i32,
        len: usize,
    },

    #[error(
        "keyform grid '{owner}' parameter binding {parameter_binding_index} is not owned by any parameter"
    )]
    KeyformGridParameterBindingOwner {
        owner: String,
        parameter_binding_index: i32,
    },

    #[error(
        "keyform grid '{owner}' binding index {binding_index} repeats parameter axis {parameter_index}"
    )]
    KeyformGridDuplicateAxis {
        owner: String,
        binding_index: i32,
        parameter_index: i32,
    },

    #[error(
        "keyform grid '{owner}' parameter binding {parameter_binding_index} repeats key value {value} at key offset {key_index}"
    )]
    KeyformGridDuplicateKey {
        owner: String,
        parameter_binding_index: i32,
        key_index: usize,
        value: f32,
    },

    #[error(
        "keyform grid '{owner}' binding index {binding_index} has {keyform_count} forms, but parameter axes require {cartesian_count} Cartesian cells"
    )]
    KeyformGridCartesianCellCount {
        owner: String,
        binding_index: i32,
        keyform_count: usize,
        cartesian_count: usize,
    },

    #[error(
        "keyform grid '{owner}' binding index {binding_index} maps cell {cell_index} to raw keyform {raw_index}, outside 0..{keyform_count}"
    )]
    KeyformGridCellIndex {
        owner: String,
        binding_index: i32,
        cell_index: usize,
        raw_index: usize,
        keyform_count: usize,
    },

    #[error(
        "keyform grid '{owner}' binding index {binding_index} maps duplicate raw keyform cell {raw_index}"
    )]
    KeyformGridDuplicateCell {
        owner: String,
        binding_index: i32,
        raw_index: usize,
    },

    #[error(
        "keyform grid '{owner}' binding index {binding_index} is missing raw keyform cell {raw_index}"
    )]
    KeyformGridMissingCell {
        owner: String,
        binding_index: i32,
        raw_index: usize,
    },

    #[error("source graph '{owner}' field {field} index {index} is outside 0..{len}")]
    SourceGraphInvalidIndex {
        owner: String,
        field: String,
        index: i32,
        len: usize,
    },

    #[error("source graph '{owner}' field {field} range {begin}..{end} exceeds length {len}")]
    SourceGraphInvalidRange {
        owner: String,
        field: String,
        begin: i32,
        end: i32,
        len: usize,
    },

    #[error("source graph deformer cycle reaches source index {index}")]
    SourceGraphDeformerCycle { index: usize },

    #[error("CModelSource graph field {field} references missing shared object {target_id}")]
    CModelGraphDanglingReference { field: String, target_id: String },

    #[error(
        "CModelSource graph field {field} references {target_id} as {actual_class}, expected {expected_class}"
    )]
    CModelGraphWrongReferenceClass {
        field: String,
        target_id: String,
        expected_class: String,
        actual_class: String,
    },

    #[error("CModelSource graph object {owner_id} field {field} is invalid: {message}")]
    CModelGraphInvalidField {
        owner_id: String,
        field: String,
        message: String,
    },

    #[error("CModelSource graph deformer target cycle includes guid {guid_id}")]
    CModelGraphDeformerCycle { guid_id: String },

    #[error(
        "CModelSource graph glue {glue_id} has weights length {weights_len} but bindVertexUids length {bind_uids_len}"
    )]
    CModelGraphGlueVertexArrayLength {
        glue_id: String,
        weights_len: usize,
        bind_uids_len: usize,
    },

    #[error(
        "CModelSource graph extension {extension_id} in {owner_id}.{field} does not back-reference its owner"
    )]
    CModelGraphOwnerBackreference {
        owner_id: String,
        field: String,
        extension_id: String,
    },

    #[error("failed to serialize PSD sidecar '{path}' for psdBytes embedding: {message}")]
    PsdBytesSerialize { path: String, message: String },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum T233 {
    SingleFile,
    PerTexture,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum T230 {
    SplitPartGroups,
    MergedPartGroups,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct T238 {
    pub editor_visible_path: String,
    pub sidecar_output_path: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct T235 {
    pub mode: T233,
    pub grouping_mode: T230,
    pub model_path: Option<T238>,
    pub texture_paths: Vec<T238>,
}

pub struct T025 {
    pub parameter_default_overrides: HashMap<String, f32>,
    pub extra_part_ids: HashSet<String>,
    pub embed_synthetic_layers: bool,
    pub synthetic_psd: Option<T235>,
    pub embed_psd_bytes: bool,
}

impl Default for T025 {
    fn default() -> Self {
        Self {
            parameter_default_overrides: HashMap::new(),
            extra_part_ids: HashSet::new(),
            embed_synthetic_layers: true,
            synthetic_psd: None,
            embed_psd_bytes: false,
        }
    }
}

pub(super) enum T087<'a> {
    V002(&'a T076),
    Source(&'a T078),
}
#[derive(Clone, Copy)]
pub(super) struct T001 {
    pub(super) m00: f32,
    pub(super) m01: f32,
    pub(super) m02: f32,
    pub(super) m10: f32,
    pub(super) m11: f32,
    pub(super) m12: f32,
}

#[derive(Clone, Copy, Default)]
pub(super) struct T236 {
    pub(super) median_scale: Option<f32>,
    pub(super) fallback_center: Option<(f32, f32)>,
}
pub(super) struct T008 {
    pub(super) source_id: String,
    pub(super) source_guid_id: String,
    pub(super) source_index: usize,
    pub(super) reference_binding: Option<T007>,
    pub(super) art_mesh_id: String,
    pub(super) tex_no: usize,
    pub(super) parent_part_idx: i32,
    pub(super) parent_deformer_idx: i32,
    pub(super) posed_mask_parent_deformer_idx: i32,
    pub(super) draw_order: i32,
    pub(super) is_visible: bool,
    pub(super) effective_default_opacity: f32,
    pub(super) psd_blend_mode: Option<&'static str>,
    pub(super) psd_culling: bool,
    pub(super) indices: Vec<i32>,
    pub(super) uvs: Vec<f32>,

    pub(super) canvas_positions: Vec<f32>,

    pub(super) embedded_atlas_to_canvas: Option<T001>,

    pub(super) psd_atlas_to_canvas: Option<T001>,
}

pub(super) struct T007 {
    pub(super) source_shared_index: usize,
    pub(super) editable_shared_index: usize,
    pub(super) atlas_input_shared_index: usize,
}

pub(super) const K016: u32 = 0;
pub(super) const K018: u32 = 1;
pub(super) const K008: u32 = 3;
pub(super) const K009: u32 = 4;
pub(super) const K020: u32 = 5;
pub(super) const K012: u32 = 6;
pub(super) const K011: u32 = 7;
pub(super) const K010: u32 = 8;
pub(super) const K015: u32 = 9;
pub(super) const K017: u32 = 10;
pub(super) const K013: u32 = 11;
pub(super) const K014: u32 = 12;
pub(super) const K021: u32 = 13;
pub(super) const K023: u32 = 14;
pub(super) const K022: u32 = 15;

pub(super) const K094: &str = "6559ef49-287d-4b5d-a05c-e251af81b47f";
pub(super) const K093: &str = "e9fe6eff-953b-4ce2-be7c-4a7c3913686b";
pub(super) const K037: f32 = 32.0;
pub(super) const K038: f32 = 0.10;

#[derive(Clone, Copy)]
pub(super) struct T035 {
    pub(super) pixel_width: i32,
    pub(super) pixel_height: i32,
    pub(super) shift_x: f32,
    pub(super) shift_y: f32,
}

#[derive(Clone)]
pub(super) struct T232 {
    pub(super) name: String,
    pub(super) layer_guid_uuid: String,
    pub(super) art_mesh_source_id: String,
    pub(super) art_mesh_source_guid_id: Option<String>,
    pub(super) source_index: usize,
    pub(super) parent_part_idx: i32,
    pub(super) parent_deformer_idx: i32,
    pub(super) draw_order: i32,
    pub(super) visible: bool,
    pub(super) opacity255: i32,
    pub(super) blend_mode: Option<String>,
}

pub(super) struct T237 {
    pub(super) meta: T232,
    pub(super) atlas_origin: Option<(u32, u32)>,
    pub(super) doc_x: i32,
    pub(super) doc_y: i32,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) rgba: Vec<u8>,
}

impl T035 {
    pub(super) fn f380(moc: &T076) -> Self {
        Self {
            pixel_width: moc.canvas.width as i32,
            pixel_height: moc.canvas.height as i32,
            shift_x: 0.0,
            shift_y: 0.0,
        }
    }
}
pub(super) struct T124 {
    pub(super) value: Value,
    pub(super) traversal_rank: Option<usize>,
    pub(super) stable_index: usize,
}
