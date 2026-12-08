use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::m0;
use crate::m1::{T036, T044, T119, T216, Value};

mod p0;
mod p1;
mod p2;
mod p3;
mod p4;
mod p5;

pub use p4::{T015, file_identity};

pub const K044: usize = 256 * 1024 * 1024;

#[derive(Debug)]
pub struct T047;

impl std::fmt::Display for T047 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("CAN3 form-animation archive exceeds the size cap")
    }
}

impl std::error::Error for T047 {}

pub fn f294(error: &m0::T014) -> bool {
    matches!(
        error,
        m0::T014::Io(io)
            if io
                .get_ref()
                .is_some_and(|source| source.is::<T047>())
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum T003 {
    ForSdk,
    ForMovie,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum T031 {
    Smooth,
    Linear,
    Bezier,
    Step,
    InverseStep,
}

#[derive(Debug, Clone)]
pub struct T010 {
    pub frame: f64,
    pub value: f64,
}

#[derive(Debug, Clone)]
pub struct T129 {
    pub frame: i32,
    pub value: f64,
    pub curve_type: T031,
    pub prev_handle: Option<T010>,
    pub next_handle: Option<T010>,
}

#[derive(Debug, Clone)]
pub struct T128 {
    pub parameter_id: String,
    pub parameter_guid: Option<String>,
    pub parameter_display_name: Option<String>,
    pub fade_in_msec: Option<i32>,
    pub fade_out_msec: Option<i32>,
    pub points: Vec<T129>,
}

#[derive(Debug, Clone)]
pub struct T134 {
    pub part_id: String,
    pub part_guid: Option<String>,
    pub part_display_name: Option<String>,
    pub points: Vec<T129>,
}

#[derive(Debug, Clone)]
pub struct T084 {
    pub points: Vec<T129>,
}

#[derive(Debug, Clone)]
pub struct T085 {
    pub points: Vec<T129>,
    pub parameter_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct T111 {
    pub frame: i32,
    pub value: String,
}

#[derive(Debug, Clone)]
pub struct T049 {
    pub tracks: Vec<T051>,
}

#[derive(Debug, Clone)]
pub struct T051 {
    pub art_mesh_guid: String,
    pub name: String,
    pub indices: Vec<i32>,
    pub original_positions: Vec<f32>,
    pub original_visual_state: T052,
    pub frames: Vec<T050>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct T052 {
    pub draw_order: i32,
    pub opacity: f32,
    pub multiply_color: [f32; 4],
    pub screen_color: [f32; 4],
}

impl Default for T052 {
    fn default() -> Self {
        Self {
            draw_order: 0,
            opacity: 1.0,
            multiply_color: [1.0, 1.0, 1.0, 1.0],
            screen_color: [0.0, 0.0, 0.0, 1.0],
        }
    }
}

#[derive(Debug, Clone)]
pub struct T050 {
    pub frame: i32,
    pub positions: Vec<f32>,
    pub visual_state: T052,
}

#[derive(Debug, Clone)]
pub struct T075 {
    pub cmo3_path: PathBuf,
    pub output_path: PathBuf,
    pub canvas_width: i32,
    pub canvas_height: i32,
    pub parameter_curves: Vec<T128>,
    pub part_opacity_curves: Vec<T134>,
    pub model_opacity_curve: Option<T084>,
    pub model_eye_blink_curve: Option<T085>,
    pub model_lip_sync_curve: Option<T085>,
    pub user_data: Vec<T111>,
    pub form_animation: Option<T049>,
    pub target_version: T003,
    pub fps: f64,
    pub duration_frames: i32,
    pub is_loop_motion: bool,
    pub animation_name: String,
    pub scene_name: String,
    pub parameter_group_guid: Option<String>,
}

#[derive(Debug, Clone)]
pub struct T016 {
    pub scene_name: String,
    pub fps: f64,
    pub duration_frames: i32,
    pub is_loop_motion: bool,
    pub parameter_curves: Vec<T128>,
    pub part_opacity_curves: Vec<T134>,
    pub model_opacity_curve: Option<T084>,
    pub model_eye_blink_curve: Option<T085>,
    pub model_lip_sync_curve: Option<T085>,
    pub user_data: Vec<T111>,
    pub form_animation: Option<T049>,
    pub parameter_group_guid: Option<String>,
}

#[derive(Debug, Clone)]
pub struct T118 {
    pub cmo3_path: PathBuf,
    pub output_path: PathBuf,
    pub canvas_width: i32,
    pub canvas_height: i32,
    pub target_version: T003,
    pub animation_name: String,
    pub scenes: Vec<T016>,
    pub parameter_group_guid: Option<String>,
}

impl T075 {
    pub fn validate(&self) -> Result<(), m0::T014> {
        self.f614().validate()
    }
    fn f614(&self) -> T118 {
        p0::f378(&Unbounded, self).expect("unbounded options construction")
    }
}
impl T118 {
    pub fn validate(&self) -> Result<(), m0::T014> {
        p3::f663(&Unbounded, self)
    }
}
impl T016 {
    pub fn validate(&self) -> Result<(), m0::T014> {
        p3::f675(&Unbounded, self)
    }
}

pub fn f717(options: &T075) -> Result<(), m0::T014> {
    let bytes = f068(options)?;

    if let Some(parent) = options.output_path.parent() {
        fs::create_dir_all(parent).map_err(m0::T014::Io)?;
    }

    fs::write(&options.output_path, bytes).map_err(m0::T014::Io)
}

pub fn f068(options: &T075) -> Result<Vec<u8>, m0::T014> {
    f073(&options.f614())
}

pub fn f073(options: &T118) -> Result<Vec<u8>, m0::T014> {
    options.validate()?;

    let bytes = f071(options)?;
    if options
        .scenes
        .iter()
        .any(|scene| scene.form_animation.is_some())
    {
        f200(bytes.len(), K044)?;
    }
    Ok(bytes)
}

fn f071(options: &T118) -> Result<Vec<u8>, m0::T014> {
    let document = f074(options);
    let xml_bytes = crate::m1::p3::write(&document)?;
    m0::p6::animation_bytes(&xml_bytes)
}

fn f200(archive_len: usize, size_cap: usize) -> Result<(), m0::T014> {
    if archive_len > size_cap {
        return Err(m0::T014::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            T047,
        )));
    }
    Ok(())
}

pub fn f069(options: &T075) -> T036 {
    f074(&options.f614())
}

pub fn f074(options: &T118) -> T036 {
    p5::build(&Unbounded, options, Ok).expect("unbounded CAN3 document construction")
}

use p2::T135;

struct Unbounded;
impl p1::Allocation for Unbounded {
    fn capacity<T>(&self, count: usize) -> p1::BuildResult<Vec<T>> {
        Ok(Vec::with_capacity(count))
    }
    fn reserve_vec<T>(&self, values: &mut Vec<T>, additional: usize) -> p1::BuildResult<()> {
        values.reserve(additional);
        Ok(())
    }
    fn boxed<T>(&self, value: T) -> p1::BuildResult<Box<T>> {
        Ok(Box::new(value))
    }
    fn format(&self, args: std::fmt::Arguments<'_>) -> p1::BuildResult<String> {
        Ok(std::fmt::format(args))
    }
    fn scope<T: T135>(
        &self,
        _inputs: usize,
        build: impl FnOnce() -> p1::BuildResult<T>,
    ) -> p1::BuildResult<T> {
        build()
    }
    fn discard<T: T135>(&self, value: T) {
        drop(value);
    }
}
