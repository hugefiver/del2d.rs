use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum T181 {
    InProgress,
    Complete,
    Incomplete,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum T179 {
    ModelConversion,
    ExplicitMotion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum T166 {
    Compatibility,
    Aggregate,
    ExplicitMotion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum T167 {
    Pending,
    Generated,
    Skipped,
    Rejected,
    NotWritten,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum T171 {
    Accepted,
    Empty,
    Rejected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum T164 {
    RuntimeDerived,
    SyntheticScaffold,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum T185 {
    Planning,
    Loading,
    Admission,
    Complete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum T161 {
    Parameter,
    PartOpacity,
    ModelOpacity,
    ModelEyeBlink,
    ModelLipSync,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum T183 {
    EyeBlink,
    LipSync,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum T193 {
    Model3Reference,
    ExplicitMotion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum T174 {
    FadeInTime,
    FadeOutTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum T190 {
    MotionRootNotObject,
    CurvesNotArray,
    MotionReadFailed,
    MotionJsonInvalid,
    MotionRefMalformed,
    MotionRefUnsafe,
    MotionFileUnresolved,
    Can3BuildFailed,
    Can3PublishFailed,
    ProjectFilePublishFailed,
    NoRuntimeContent,
    NoScaffoldParameter,
    SourceSceneRejected,
    OneOrMoreScenesRejected,
    CurveNotObject,
    MissingTarget,
    TargetNotString,
    EmptyTarget,
    UnknownTarget,
    MissingId,
    IdNotString,
    EmptyId,
    DuplicateTargetId,
    CrossTargetIdAlias,
    ParameterIdNotBacked,
    PartOpacityIdNotBacked,
    ModelEffectGroupMissing,
    ModelEffectGroupEmpty,
    ModelEffectGroupInvalid,
    ModelEffectGroupParameterNotBacked,
    OverlappingModelEffectParameters,
    MissingSegments,
    SegmentsNotArray,
    InitialPointMissing,
    InitialSegmentMissing,
    NonNumericField,
    UnknownSegmentType,
    TruncatedSegmentPayload,
    NegativeTime,
    TimeMovedBackwards,
    FirstAnchorTimeNotZero,
    MappedAnchorFrameCollision,
    MappedAnchorFrameMovedBackwards,
    FrameBeyondSceneDuration,
    OpacityValueOutOfRange,
    BezierHandleNotFinite,
    BezierTimeNotFinite,
    BezierHandleOutsideAnchorInterval,
    UnknownModelEffect,
    InvalidFadeTime,
    UnsupportedCurveFade,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum T191 {
    FirstSourceIndex {
        first_source_index: usize,
    },
    FieldIndex {
        field_index: usize,
    },
    Segment {
        field_index: usize,
        segment_type: i64,
    },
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
    FadeField {
        field: T174,
    },
    ModelEffect {
        effect: T183,
    },
    ModelEffectParameter {
        effect: T183,
        parameter_id: String,
    },
    ModelEffectParameterOverlap {
        parameter_ids: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct T189 {
    pub(crate) code: T190,
    pub(crate) details: Option<T191>,
}

impl T189 {
    pub(crate) fn without_details(code: T190) -> Self {
        Self {
            code,
            details: None,
        }
    }

    pub(crate) fn f703(code: T190, details: T191) -> Self {
        Self {
            code,
            details: Some(details),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub(crate) struct T195 {
    pub(crate) value: String,
}

impl T195 {
    pub(crate) fn new(value: impl AsRef<str>) -> Result<Self, T073> {
        Ok(Self {
            value: f384(value.as_ref())?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct T198 {
    pub(crate) source_base: T193,
    pub(crate) group: Option<String>,
    pub(crate) entry_index: Option<usize>,
    pub(crate) raw_value: Option<String>,
    pub(crate) normalized_value: Option<T195>,
    pub(crate) reason: Option<T189>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct T194 {
    pub(crate) motion_key: String,
    pub(crate) source_path: Option<T195>,
    pub(crate) references: Vec<T198>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct T180 {
    pub(crate) project_name: String,
    pub(crate) moc3_path: T195,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub(crate) struct T175 {
    pub(crate) motion_sources: usize,
    pub(crate) curve_entries: usize,
    pub(crate) user_data_entries: usize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub(crate) struct T187 {
    pub(crate) motions_accepted: usize,
    pub(crate) motions_empty: usize,
    pub(crate) motions_rejected: usize,
    pub(crate) curves_accepted: usize,
    pub(crate) curves_rejected: usize,
    pub(crate) runtime_derived_can3: usize,
    pub(crate) synthetic_scaffold_can3: usize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub(crate) struct T184 {
    pub(crate) can3_files: usize,
    pub(crate) scenes: usize,
    pub(crate) curve_instances: usize,
    pub(crate) user_data_instances: usize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub(crate) struct T178 {
    pub(crate) input: T175,
    pub(crate) provenance: T187,
    pub(crate) output: T184,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub(crate) struct T169 {
    pub(crate) input: usize,
    pub(crate) accepted: usize,
    pub(crate) rejected: usize,
    pub(crate) emitted: usize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum T200 {
    #[default]
    AbsentOrNonArray,
    Array,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum T205 {
    EntryNotObject,
    TimeNotNumber,
    ValueNotString,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum T203 {
    Float32Quantized,
    CastNanToZero,
    CastSaturatedMin,
    CastSaturatedMax,
    NegativeFrame,
    AfterDuration,
    FrameCollision,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "disposition", rename_all = "snake_case")]
pub(crate) enum T201 {
    Accepted {
        mapped_frame: i32,
        overwrote_source_index: Option<usize>,
        numeric_flags: Vec<T203>,
        emitted: bool,
    },
    Superseded {
        mapped_frame: i32,
        superseded_by_source_index: usize,
        numeric_flags: Vec<T203>,
    },
    Skipped {
        reason: T205,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct T202 {
    pub(crate) source_index: usize,
    #[serde(flatten)]
    pub(crate) outcome: T201,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub(crate) struct T204 {
    pub(crate) container: T200,
    pub(crate) input: usize,
    pub(crate) valid: usize,
    pub(crate) skipped: usize,
    pub(crate) superseded: usize,
    pub(crate) emitted: usize,
    pub(crate) items: Vec<T202>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct T170 {
    pub(crate) source_index: usize,
    pub(crate) target: Option<String>,
    pub(crate) id: Option<String>,
    pub(crate) disposition: T171,
    pub(crate) accepted_kind: Option<T161>,
    pub(crate) reason: Option<T189>,
    pub(crate) emitted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct T192 {
    pub(crate) motion_key: String,
    pub(crate) source_path: Option<T195>,
    pub(crate) references: Vec<T198>,
    pub(crate) scene_name: Option<String>,
    pub(crate) disposition: T171,
    pub(crate) phase: T185,
    pub(crate) reason: Option<T189>,
    pub(crate) aggregate_scene_index: Option<usize>,
    pub(crate) user_data: T204,
    pub(crate) curves: T169,
    pub(crate) curve_items: Vec<T170>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct T165 {
    pub(crate) role: T166,
    pub(crate) planned_path: T195,
    pub(crate) written_path: Option<T195>,
    pub(crate) status: T167,
    pub(crate) provenance: Option<T164>,
    pub(crate) source_motion_key: Option<String>,
    pub(crate) reasons: Vec<T189>,
    pub(crate) scene_count: usize,
    pub(crate) curve_count: usize,
    pub(crate) user_data_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct T182 {
    pub(crate) schema: &'static str,
    pub(crate) status: T181,
    pub(crate) mode: T179,
    pub(crate) source: T180,
    pub(crate) counts: T178,
    pub(crate) artifacts: Vec<T165>,
    pub(crate) motions: Vec<T192>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum T073 {
    #[error("project-relative path is unsafe or not normalized: {value}")]
    UnsafeProjectRelativePath { value: String },
    #[error("motion curve input count does not match curve item count")]
    CurveInputCountMismatch,
    #[error("motion curve source indices are not contiguous at {source_index}")]
    NonContiguousCurveSourceIndex { source_index: usize },
    #[error("motion accepted/rejected curve counts do not match curve items")]
    CurveDispositionCountMismatch,
    #[error("motion emitted curve count does not match curve items")]
    CurveEmittedCountMismatch,
    #[error("motion UserData input count does not match item count")]
    UserDataInputCountMismatch,
    #[error("motion UserData source indices are not contiguous at {source_index}")]
    NonContiguousUserDataSourceIndex { source_index: usize },
    #[error("absent-or-non-array UserData container has entries or nonzero counts")]
    AbsentUserDataContainerHasContent,
    #[error("motion UserData valid/skipped counts do not match entry outcomes")]
    UserDataValidityCountMismatch,
    #[error("motion UserData accepted/superseded counts do not match entry outcomes")]
    UserDataDispositionCountMismatch,
    #[error("motion UserData emitted count does not match accepted entry outcomes")]
    UserDataEmittedCountMismatch,
    #[error("motion UserData emission must contain every retained entry or none")]
    PartialUserDataEmission,
    #[error("superseded UserData entry {source_index} does not link to a later accepted winner")]
    InvalidUserDataSupersessionLink { source_index: usize },
    #[error(
        "accepted UserData entry {source_index} does not link to the prior valid collision entry"
    )]
    InvalidUserDataOverwriteLink { source_index: usize },
    #[error("multiple accepted UserData entries map to frame {mapped_frame}")]
    DuplicateAcceptedUserDataFrame { mapped_frame: i32 },
    #[error("UserData collision flags do not match collision linkage at {source_index}")]
    UserDataCollisionFlagMismatch { source_index: usize },
    #[error("accepted curve is missing its accepted kind at {source_index}")]
    AcceptedCurveMissingKind { source_index: usize },
    #[error("rejected curve has an accepted kind at {source_index}")]
    RejectedCurveHasAcceptedKind { source_index: usize },
    #[error("rejected curve is missing a stable reason at {source_index}")]
    RejectedCurveMissingReason { source_index: usize },
    #[error("rejected curve was emitted at {source_index}")]
    RejectedCurveWasEmitted { source_index: usize },
    #[error("a motion with a rejected curve is not rejected")]
    RejectedCurveDidNotRejectMotion,
    #[error("a rejected motion has an aggregate scene index")]
    RejectedMotionHasAggregateScene,
    #[error("a curve from a rejected motion was emitted at {source_index}")]
    RejectedMotionCurveWasEmitted { source_index: usize },
    #[error("a scene-level rejection did not reject its motion")]
    SceneRejectionDidNotRejectMotion,
    #[error("accepted motion has no accepted curve or admitted UserData input")]
    AcceptedMotionHasNoContent,
    #[error("empty motion has accepted or emitted content")]
    EmptyMotionHasEmittedContent,
    #[error("rejected motion emitted UserData")]
    RejectedMotionUserDataWasEmitted,
    #[error("rejected motion has no stable reason")]
    RejectedMotionMissingReason,
    #[error("generated artifact is missing written path")]
    GeneratedArtifactMissingWrittenPath,
    #[error("generated artifact is missing provenance")]
    GeneratedArtifactMissingProvenance,
    #[error("non-generated artifact has a written path")]
    NonGeneratedArtifactHasWrittenPath,
    #[error("non-generated artifact has provenance")]
    NonGeneratedArtifactHasProvenance,
    #[error("rejected artifact has no stable reason")]
    RejectedArtifactMissingReason,
    #[error("runtime-derived artifact has no source-backed content")]
    RuntimeDerivedArtifactHasNoContent,
    #[error("synthetic scaffold is not a compatibility artifact")]
    SyntheticScaffoldRole,
    #[error("synthetic scaffold is not in model-conversion mode")]
    SyntheticScaffoldMode,
    #[error("synthetic scaffold is associated with a rejected motion")]
    SyntheticScaffoldRejectedMotion,
    #[error("aggregate artifact scene count does not match emitted aggregate scenes")]
    AggregateSceneCountMismatch,
    #[error("pending artifact is present in a terminal manifest")]
    PendingArtifactInTerminalManifest,
    #[error("terminal manifest status does not match its records")]
    TerminalStatusMismatch,
    #[error("complete manifest contains an incomplete artifact")]
    CompleteManifestHasIncompleteArtifact,
    #[error("two artifacts share planned path {planned_path}")]
    DuplicateArtifactPlannedPath { planned_path: String },
    #[error("only a rejected planning record may omit source_path")]
    MissingSourcePathOutsideRejectedPlanning,
}

#[derive(Debug, Clone)]
pub(crate) struct T177 {
    mode: T179,
    source: T180,
    motions: Vec<T192>,
    artifacts: Vec<T165>,
}

impl T177 {
    pub(crate) fn new(mode: T179, project_name: String, moc3_path: T195) -> Self {
        Self {
            mode,
            source: T180 {
                project_name,
                moc3_path,
            },
            motions: Vec::new(),
            artifacts: Vec::new(),
        }
    }

    pub(crate) fn f488(&mut self, record: T192) {
        self.motions.push(record);
    }

    pub(crate) fn f487(&mut self, record: T165) {
        self.artifacts.push(record);
    }

    pub(crate) fn f366(&mut self, index: usize) -> Option<&mut T192> {
        self.motions.get_mut(index)
    }

    pub(crate) fn artifact(&self, index: usize) -> Option<&T165> {
        self.artifacts.get(index)
    }

    pub(crate) fn f025(&mut self, index: usize) -> Option<&mut T165> {
        self.artifacts.get_mut(index)
    }

    pub(crate) fn f363(&self) -> usize {
        self.motions.len()
    }

    pub(crate) fn f024(&self) -> usize {
        self.artifacts.len()
    }

    pub(crate) fn f579(&self) -> Result<T182, T073> {
        self.build(T181::InProgress, false)
    }

    pub(crate) fn finish(&self) -> Result<T182, T073> {
        let status = self.f166();
        self.build(status, true)
    }

    fn f166(&self) -> T181 {
        f167(&self.motions, &self.artifacts)
    }

    fn build(&self, status: T181, terminal: bool) -> Result<T182, T073> {
        f668(&self.source.moc3_path)?;
        let mut motions = self.motions.clone();
        let mut artifacts = self.artifacts.clone();
        for motion in &mut motions {
            motion.curve_items.sort_by_key(|curve| curve.source_index);
            motion.user_data.items.sort_by_key(|item| item.source_index);
        }
        motions.sort_by(|left, right| {
            (
                &left.motion_key,
                left.source_path.as_ref().map(|path| &path.value),
            )
                .cmp(&(
                    &right.motion_key,
                    right.source_path.as_ref().map(|path| &path.value),
                ))
        });
        artifacts.sort_by(|left, right| {
            (left.role, &left.planned_path.value).cmp(&(right.role, &right.planned_path.value))
        });

        f658(self.mode, status, terminal, &motions, &artifacts)?;
        Ok(T182 {
            schema: K098,
            status,
            mode: self.mode,
            source: self.source.clone(),
            counts: f165(&motions, &artifacts),
            artifacts,
            motions,
        })
    }
}

pub(crate) fn f537() -> &'static str {
    K097
}

pub(crate) fn f568(manifest: &T182) -> Result<Vec<u8>, serde_json::Error> {
    let mut bytes = serde_json::to_vec_pretty(manifest)?;
    while bytes.last() == Some(&b'\n') {
        bytes.pop();
    }
    bytes.push(b'\n');
    Ok(bytes)
}
