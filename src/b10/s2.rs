use crate::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct T214 {
    pub(crate) motion_path: PathBuf,
    pub(crate) motion_ref: Option<String>,
}

pub(crate) struct T147 {
    pub(crate) name: String,
    pub(crate) moc3_path: PathBuf,
    pub(crate) model3_json: Option<serde_json::Value>,
    pub(crate) model3_motion_zero_fade_occurrences: HashMap<(String, usize), bool>,
    pub(crate) model3_json_path: Option<PathBuf>,
    pub(crate) extra_files: Vec<(String, PathBuf)>,
    pub(crate) selected_motions: Vec<T214>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct T082 {
    pub(crate) group: String,
    pub(crate) entry_index: usize,
    pub(crate) raw_ref: Option<String>,
    pub(crate) normalized_ref: Option<String>,
    pub(crate) reason: Option<b5::T189>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct T196 {
    pub(crate) motion_ref: String,
    pub(crate) occurrences: Vec<T082>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct T197 {
    pub(crate) occurrences: Vec<T082>,
    pub(crate) sources: Vec<T196>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct T168 {
    pub(crate) motion_ref: String,
    pub(crate) motion_path: PathBuf,
    pub(crate) scene_name: String,
}

#[derive(Clone)]
pub(crate) struct T089 {
    pub(crate) fps: f64,
    pub(crate) duration_frames: i32,
    pub(crate) metadata: b4::T212,
    pub(crate) parameter_curves: Vec<m5::T128>,
    pub(crate) part_opacity_curves: Vec<m5::T134>,
    pub(crate) model_opacity_curve: Option<m5::T084>,
    pub(crate) model_eye_blink_curve: Option<m5::T085>,
    pub(crate) model_lip_sync_curve: Option<m5::T085>,
    pub(crate) user_data: Vec<m5::T111>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum T092 {
    Parameter,
    PartOpacity,
    ModelOpacity,
    ModelEyeBlink,
    ModelLipSync,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum T102 {
    EyeBlink,
    LipSync,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum T097 {
    CurveNotObject,
    MissingTarget,
    TargetNotString,
    EmptyTarget,
    UnknownTarget,
    MissingId,
    IdNotString,
    EmptyId,
    DuplicateTargetId {
        first_source_index: usize,
    },
    CrossTargetIdAlias {
        first_source_index: usize,
    },
    ParameterIdNotBacked,
    PartOpacityIdNotBacked,
    ModelEffectGroupMissing {
        effect: T102,
    },
    ModelEffectGroupEmpty {
        effect: T102,
    },
    ModelEffectGroupInvalid {
        effect: T102,
    },
    ModelEffectGroupParameterNotBacked {
        effect: T102,
        parameter_id: String,
    },
    OverlappingModelEffectParameters {
        parameter_ids: Vec<String>,
    },
    MissingSegments,
    SegmentsNotArray,
    InitialPointMissing,
    InitialSegmentMissing,
    NonNumericField {
        field_index: usize,
    },
    UnknownSegmentType {
        field_index: usize,
        segment_type: i64,
    },
    TruncatedSegmentPayload {
        field_index: usize,
        segment_type: i64,
    },
    NegativeTime {
        field_index: usize,
    },
    TimeMovedBackwards {
        field_index: usize,
    },
    FirstAnchorTimeNotZero,
    MappedAnchorFrameCollision {
        previous_field_index: usize,
        field_index: usize,
        mapped_frame: i32,
    },
    MappedAnchorFrameMovedBackwards {
        previous_field_index: usize,
        field_index: usize,
        previous_frame: i32,
        mapped_frame: i32,
    },
    FrameBeyondSceneDuration {
        mapped_frame: i32,
        duration_frames: i32,
    },
    OpacityValueOutOfRange {
        field_index: usize,
    },
    BezierHandleNotFinite {
        field_index: usize,
    },
    BezierTimeNotFinite {
        field_index: usize,
    },
    BezierHandleOutsideAnchorInterval {
        field_index: usize,
    },
    UnknownModelEffect,
    InvalidFadeTime {
        field: T096,
    },
    UnsupportedCurveFade {
        field: T096,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum T096 {
    FadeInTime,
    FadeOutTime,
}

pub(crate) fn f337(code: T105) -> b5::T189 {
    use b5::{T189, T190};

    T189::without_details(match code {
        T105::MotionRootNotObject => T190::MotionRootNotObject,
        T105::CurvesNotArray => T190::CurvesNotArray,
        T105::GlobalFade(_)
        | T105::Timeline(_)
        | T105::AreBeziersRestrictedNotBool
        | T105::UserDataNotPersistable { .. } => T190::SourceSceneRejected,
    })
}

pub(crate) fn f332(kind: T092) -> b5::T161 {
    match kind {
        T092::Parameter => b5::T161::Parameter,
        T092::PartOpacity => b5::T161::PartOpacity,
        T092::ModelOpacity => b5::T161::ModelOpacity,
        T092::ModelEyeBlink => b5::T161::ModelEyeBlink,
        T092::ModelLipSync => b5::T161::ModelLipSync,
    }
}

pub(crate) fn f334(effect: T102) -> b5::T183 {
    match effect {
        T102::EyeBlink => b5::T183::EyeBlink,
        T102::LipSync => b5::T183::LipSync,
    }
}

pub(crate) fn f333(code: &T097) -> b5::T189 {
    use b5::{T174, T189, T190, T191};

    let without_details = |code| T189::without_details(code);
    match code {
        T097::CurveNotObject => without_details(T190::CurveNotObject),
        T097::MissingTarget => without_details(T190::MissingTarget),
        T097::TargetNotString => without_details(T190::TargetNotString),
        T097::EmptyTarget => without_details(T190::EmptyTarget),
        T097::UnknownTarget => without_details(T190::UnknownTarget),
        T097::MissingId => without_details(T190::MissingId),
        T097::IdNotString => without_details(T190::IdNotString),
        T097::EmptyId => without_details(T190::EmptyId),
        T097::DuplicateTargetId { first_source_index } => T189::f703(
            T190::DuplicateTargetId,
            T191::FirstSourceIndex {
                first_source_index: *first_source_index,
            },
        ),
        T097::CrossTargetIdAlias { first_source_index } => T189::f703(
            T190::CrossTargetIdAlias,
            T191::FirstSourceIndex {
                first_source_index: *first_source_index,
            },
        ),
        T097::ParameterIdNotBacked => without_details(T190::ParameterIdNotBacked),
        T097::PartOpacityIdNotBacked => without_details(T190::PartOpacityIdNotBacked),
        T097::ModelEffectGroupMissing { effect } => T189::f703(
            T190::ModelEffectGroupMissing,
            T191::ModelEffect {
                effect: f334(*effect),
            },
        ),
        T097::ModelEffectGroupEmpty { effect } => T189::f703(
            T190::ModelEffectGroupEmpty,
            T191::ModelEffect {
                effect: f334(*effect),
            },
        ),
        T097::ModelEffectGroupInvalid { effect } => T189::f703(
            T190::ModelEffectGroupInvalid,
            T191::ModelEffect {
                effect: f334(*effect),
            },
        ),
        T097::ModelEffectGroupParameterNotBacked {
            effect,
            parameter_id,
        } => T189::f703(
            T190::ModelEffectGroupParameterNotBacked,
            T191::ModelEffectParameter {
                effect: f334(*effect),
                parameter_id: parameter_id.clone(),
            },
        ),
        T097::OverlappingModelEffectParameters { parameter_ids } => T189::f703(
            T190::OverlappingModelEffectParameters,
            T191::ModelEffectParameterOverlap {
                parameter_ids: parameter_ids.clone(),
            },
        ),
        T097::MissingSegments => without_details(T190::MissingSegments),
        T097::SegmentsNotArray => without_details(T190::SegmentsNotArray),
        T097::InitialPointMissing => without_details(T190::InitialPointMissing),
        T097::InitialSegmentMissing => without_details(T190::InitialSegmentMissing),
        T097::NonNumericField { field_index } => T189::f703(
            T190::NonNumericField,
            T191::FieldIndex {
                field_index: *field_index,
            },
        ),
        T097::UnknownSegmentType {
            field_index,
            segment_type,
        } => T189::f703(
            T190::UnknownSegmentType,
            T191::Segment {
                field_index: *field_index,
                segment_type: *segment_type,
            },
        ),
        T097::TruncatedSegmentPayload {
            field_index,
            segment_type,
        } => T189::f703(
            T190::TruncatedSegmentPayload,
            T191::Segment {
                field_index: *field_index,
                segment_type: *segment_type,
            },
        ),
        T097::NegativeTime { field_index } => T189::f703(
            T190::NegativeTime,
            T191::FieldIndex {
                field_index: *field_index,
            },
        ),
        T097::TimeMovedBackwards { field_index } => T189::f703(
            T190::TimeMovedBackwards,
            T191::FieldIndex {
                field_index: *field_index,
            },
        ),
        T097::FirstAnchorTimeNotZero => without_details(T190::FirstAnchorTimeNotZero),
        T097::MappedAnchorFrameCollision {
            previous_field_index,
            field_index,
            mapped_frame,
        } => T189::f703(
            T190::MappedAnchorFrameCollision,
            T191::MappedAnchorFrameCollision {
                previous_field_index: *previous_field_index,
                field_index: *field_index,
                mapped_frame: *mapped_frame,
            },
        ),
        T097::MappedAnchorFrameMovedBackwards {
            previous_field_index,
            field_index,
            previous_frame,
            mapped_frame,
        } => T189::f703(
            T190::MappedAnchorFrameMovedBackwards,
            T191::MappedAnchorFrameMovedBackwards {
                previous_field_index: *previous_field_index,
                field_index: *field_index,
                previous_frame: *previous_frame,
                mapped_frame: *mapped_frame,
            },
        ),
        T097::FrameBeyondSceneDuration {
            mapped_frame,
            duration_frames,
        } => T189::f703(
            T190::FrameBeyondSceneDuration,
            T191::FrameBeyondSceneDuration {
                mapped_frame: *mapped_frame,
                duration_frames: *duration_frames,
            },
        ),
        T097::OpacityValueOutOfRange { field_index } => T189::f703(
            T190::OpacityValueOutOfRange,
            T191::FieldIndex {
                field_index: *field_index,
            },
        ),
        T097::BezierHandleNotFinite { field_index } => T189::f703(
            T190::BezierHandleNotFinite,
            T191::FieldIndex {
                field_index: *field_index,
            },
        ),
        T097::BezierTimeNotFinite { field_index } => T189::f703(
            T190::BezierTimeNotFinite,
            T191::FieldIndex {
                field_index: *field_index,
            },
        ),
        T097::BezierHandleOutsideAnchorInterval { field_index } => T189::f703(
            T190::BezierHandleOutsideAnchorInterval,
            T191::FieldIndex {
                field_index: *field_index,
            },
        ),
        T097::UnknownModelEffect => without_details(T190::UnknownModelEffect),
        T097::InvalidFadeTime { field } => T189::f703(
            T190::InvalidFadeTime,
            T191::FadeField {
                field: match field {
                    T096::FadeInTime => T174::FadeInTime,
                    T096::FadeOutTime => T174::FadeOutTime,
                },
            },
        ),
        T097::UnsupportedCurveFade { field } => T189::f703(
            T190::UnsupportedCurveFade,
            T191::FadeField {
                field: match field {
                    T096::FadeInTime => T174::FadeInTime,
                    T096::FadeOutTime => T174::FadeOutTime,
                },
            },
        ),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum T095 {
    Accepted(T092),
    Rejected { code: T097 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct T093 {
    pub(crate) source_index: usize,
    pub(crate) target: Option<String>,
    pub(crate) id: Option<String>,
    pub(crate) status: T095,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum T113 {
    AbsentOrNonArray,
    Array,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum T117 {
    EntryNotObject,
    TimeNotNumber,
    ValueNotString,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum T116 {
    Float32Quantized,
    CastNanToZero,
    CastSaturatedMin,
    CastSaturatedMax,
    NegativeFrame,
    AfterDuration,
    FrameCollision,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum T115 {
    Accepted,
    Superseded { superseded_by_source_index: usize },
    Skipped(T117),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct T114 {
    pub(crate) source_index: usize,
    pub(crate) mapped_frame: Option<i32>,
    pub(crate) overwrote_source_index: Option<usize>,
    pub(crate) numeric_flags: Vec<T116>,
    pub(crate) status: T115,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct T112 {
    pub(crate) container: T113,
    pub(crate) dispositions: Vec<T114>,
    pub(crate) entries: Vec<m5::T111>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum T105 {
    MotionRootNotObject,
    CurvesNotArray,
    GlobalFade(b6::T054),
    Timeline(T108),
    AreBeziersRestrictedNotBool,
    UserDataNotPersistable { frame: i32 },
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct T094 {
    pub(crate) dispositions: Vec<T093>,
    pub(crate) scene_rejection: Option<T105>,
}

impl T094 {
    pub(crate) fn f275(&self) -> bool {
        self.scene_rejection.is_some()
            || self
                .dispositions
                .iter()
                .any(|disposition| matches!(disposition.status, T095::Rejected { .. }))
    }

    pub(crate) fn f498(&self, motion_path: &Path) -> String {
        let mut details = Vec::new();
        if let Some(code) = self.scene_rejection {
            details.push(format!("scene:{code:?}"));
        }
        for disposition in &self.dispositions {
            if let T095::Rejected { code } = &disposition.status {
                details.push(format!(
                    "curve[{}] target={:?} id={:?}: {code:?}",
                    disposition.source_index, disposition.target, disposition.id
                ));
            }
        }
        format!(
            "Rejected runtime motion scene {}: {}",
            motion_path.display(),
            details.join("; ")
        )
    }
}

#[derive(Clone)]
pub(crate) struct T090 {
    pub(crate) data: Option<T089>,
    pub(crate) report: T094,
    pub(crate) user_data_analysis: T112,
    pub(crate) recovered_counts: T157,
    pub(crate) count_mismatches: Vec<T091>,
    pub(crate) duration_mismatch: Option<T098>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct T098 {
    pub(crate) source_seconds: f32,
    pub(crate) projected_seconds: f32,
    pub(crate) fraction_digits: usize,
}

#[derive(Default, Clone, Copy)]
pub(crate) struct T157 {
    pub(crate) curves: usize,
    pub(crate) segments: usize,
    pub(crate) points: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct T091 {
    pub(crate) field: &'static str,
    pub(crate) declared: Option<i32>,
    pub(crate) recovered: usize,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum T176 {
    #[error("failed to read runtime motion {path}: {error}")]
    Read {
        path: PathBuf,
        #[source]
        error: std::io::Error,
    },
    #[error("failed to parse runtime motion JSON {path}: {error}")]
    Json {
        path: PathBuf,
        #[source]
        error: serde_json::Error,
    },
    #[error("runtime motion {path} rejected: {reason}")]
    Version { path: PathBuf, reason: b6::T243 },
    #[error("runtime motion {path} root must be an object")]
    RootNotObject { path: PathBuf },
}

impl T176 {
    pub(crate) fn f336(&self) -> b5::T189 {
        use b5::{T189, T190};

        T189::without_details(match self {
            Self::Read { .. } => T190::MotionReadFailed,
            Self::Json { .. } => T190::MotionJsonInvalid,
            Self::Version { .. } => T190::SourceSceneRejected,
            Self::RootNotObject { .. } => T190::MotionRootNotObject,
        })
    }

    pub(crate) fn f335(&self) -> b5::T185 {
        use b5::T185;
        match self {
            Self::Read { .. } | Self::Json { .. } => T185::Loading,
            Self::Version { .. } | Self::RootNotObject { .. } => T185::Admission,
        }
    }
}

pub(crate) type T173 = HashMap<PathBuf, Result<b6::T172, T176>>;

pub(crate) struct T162 {
    pub(crate) identity: b5::T194,
    pub(crate) scene_name: String,
    pub(crate) explicit_artifact_path: Option<String>,
    pub(crate) include_in_aggregate: bool,
    pub(crate) source_path: PathBuf,
    pub(crate) outcome: Result<T090, T176>,
}

pub(crate) struct T199 {
    pub(crate) portable_path: b5::T195,
    pub(crate) source_path: PathBuf,
    pub(crate) scene_name: String,
    pub(crate) explicit_artifact_path: Option<String>,
    pub(crate) include_in_aggregate: bool,
    pub(crate) references: Vec<b5::T198>,
}

pub(crate) enum T186 {
    V000(PathBuf),
    V004(String),
}

pub(crate) struct T163 {
    pub(crate) manifest: b5::T177,
    pub(crate) artifacts: Vec<T140>,
    pub(crate) explicit_rejection: Option<String>,
}

pub(crate) enum T141 {
    V003(Box<T089>),
    Aggregate {
        scenes: Vec<b4::T209>,
        playlists: Vec<b3::T142>,
    },
}

pub(crate) struct T140 {
    pub(crate) artifact_index: usize,
    pub(crate) relative_path: String,
    pub(crate) build: Option<T141>,
    pub(crate) bytes: Option<Vec<u8>>,
    pub(crate) motion_indices: Vec<usize>,
    pub(crate) motion_user_data_counts: Vec<usize>,
    pub(crate) provenance: Option<b5::T164>,
}

pub(crate) struct T139 {
    pub(crate) relative_path: String,
    pub(crate) bytes: Vec<u8>,
}

pub(crate) struct T137 {
    pub(crate) relative_path: String,
    pub(crate) source: PathBuf,
}

pub(crate) struct T188 {
    pub(crate) out_dir: PathBuf,
    pub(crate) cmo3_relative_path: String,
    pub(crate) cmo3_bytes: Vec<u8>,
    pub(crate) manifest_relative_path: String,
    pub(crate) psd_sidecars: Vec<T139>,
    pub(crate) extra_files: Vec<T137>,
    pub(crate) can3_artifacts: Vec<T140>,
    pub(crate) motion_sync: Option<b7::s2::T145>,
}

pub(crate) fn f194(fps: f64, duration_frames: i32) -> T089 {
    T089 {
        fps,
        duration_frames,
        metadata: b4::T212::default(),
        parameter_curves: Vec::new(),
        part_opacity_curves: Vec::new(),
        model_opacity_curve: None,
        model_eye_blink_curve: None,
        model_lip_sync_curve: None,
        user_data: Vec::new(),
    }
}

pub(crate) fn f273(data: &T089) -> bool {
    !data.user_data.is_empty() || f359(data) != 0
}

pub(crate) fn f224(
    mut data: T089,
    default_parameter: Option<(usize, String, f32)>,
    parameter_display_name: Option<String>,
    allow_synthetic_scaffold: bool,
) -> Option<T089> {
    if f273(&data) {
        return Some(data);
    }
    if !allow_synthetic_scaffold {
        return None;
    }

    let (parameter_index, parameter_id, start_value) = default_parameter?;
    data.fps = K033;
    data.duration_frames = K032;
    data.parameter_curves.push(m5::T128 {
        parameter_id,
        parameter_guid: Some(f170(1, parameter_index)),
        parameter_display_name,
        fade_in_msec: None,
        fade_out_msec: None,
        points: vec![
            m5::T129 {
                frame: 0,
                value: f64::from(start_value),
                curve_type: m5::T031::Linear,
                prev_handle: None,
                next_handle: None,
            },
            m5::T129 {
                frame: K032,
                value: f64::from(start_value),
                curve_type: m5::T031::Linear,
                prev_handle: None,
                next_handle: None,
            },
        ],
    });
    Some(data)
}

pub(crate) fn f360(scene_name: String, data: T089) -> b4::T209 {
    b4::T209 {
        metadata: data.metadata,
        options: m5::T016 {
            scene_name,
            fps: data.fps,
            duration_frames: data.duration_frames,
            is_loop_motion: true,
            parameter_curves: data.parameter_curves,
            part_opacity_curves: data.part_opacity_curves,
            model_opacity_curve: data.model_opacity_curve,
            model_eye_blink_curve: data.model_eye_blink_curve,
            model_lip_sync_curve: data.model_lip_sync_curve,
            user_data: data.user_data,
            form_animation: None,
            parameter_group_guid: None,
        },
    }
}

pub(crate) fn f362(scene_name: String, outcome: T090) -> Result<Option<b4::T209>, T094> {
    let Some(data) = outcome.data else {
        return Err(outcome.report);
    };
    if !f273(&data) {
        return Ok(None);
    }
    Ok(Some(f360(scene_name, data)))
}
