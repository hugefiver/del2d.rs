use super::*;

pub(super) fn f384(value: &str) -> Result<String, T073> {
    let normalized = value.replace('\\', "/");
    let unsafe_path = normalized.is_empty()
        || normalized.starts_with('/')
        || normalized.ends_with('/')
        || normalized.contains("//")
        || normalized
            .as_bytes()
            .get(1)
            .is_some_and(|separator| *separator == b':')
        || normalized
            .split('/')
            .any(|component| component.is_empty() || component == "." || component == "..");
    if unsafe_path {
        return Err(T073::UnsafeProjectRelativePath {
            value: value.to_string(),
        });
    }

    let path = Path::new(&normalized);
    if path.is_absolute()
        || path.components().any(|component| {
            matches!(
                component,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return Err(T073::UnsafeProjectRelativePath {
            value: value.to_string(),
        });
    }
    Ok(normalized)
}

pub(super) fn f668(path: &T195) -> Result<(), T073> {
    if f384(&path.value)? != path.value {
        return Err(T073::UnsafeProjectRelativePath {
            value: path.value.clone(),
        });
    }
    Ok(())
}

pub(super) fn f658(
    mode: T179,
    status: T181,
    terminal: bool,
    motions: &[T192],
    artifacts: &[T165],
) -> Result<(), T073> {
    let mut aggregate_scene_count = 0usize;
    for motion in motions {
        match &motion.source_path {
            Some(source_path) => f668(source_path)?,
            None if motion.phase == T185::Planning && motion.disposition == T171::Rejected => {}
            None => return Err(T073::MissingSourcePathOutsideRejectedPlanning),
        }
        for reference in &motion.references {
            if let Some(path) = &reference.normalized_value {
                f668(path)?;
            }
        }
        f662(motion)?;
        aggregate_scene_count += usize::from(motion.aggregate_scene_index.is_some());
    }

    let mut planned_paths = BTreeSet::new();
    let mut artifact_aggregate_scenes = 0usize;
    for artifact in artifacts {
        f668(&artifact.planned_path)?;
        if !planned_paths.insert(artifact.planned_path.value.clone()) {
            return Err(T073::DuplicateArtifactPlannedPath {
                planned_path: artifact.planned_path.value.clone(),
            });
        }
        if let Some(written_path) = &artifact.written_path {
            f668(written_path)?;
        }
        f634(mode, artifact, motions)?;
        if artifact.role == T166::Aggregate
            && matches!(artifact.status, T167::Pending | T167::Generated)
        {
            artifact_aggregate_scenes += artifact.scene_count;
        }
    }

    if artifact_aggregate_scenes != aggregate_scene_count {
        return Err(T073::AggregateSceneCountMismatch);
    }
    if terminal {
        if artifacts
            .iter()
            .any(|artifact| artifact.status == T167::Pending)
        {
            return Err(T073::PendingArtifactInTerminalManifest);
        }
        if status != f167(motions, artifacts) {
            return Err(T073::TerminalStatusMismatch);
        }
        if status == T181::Complete
            && artifacts.iter().any(|artifact| {
                matches!(
                    artifact.status,
                    T167::Pending | T167::Skipped | T167::Rejected | T167::NotWritten
                )
            })
        {
            return Err(T073::CompleteManifestHasIncompleteArtifact);
        }
    }
    Ok(())
}

pub(super) fn f662(motion: &T192) -> Result<(), T073> {
    if motion.curves.input != motion.curve_items.len() {
        return Err(T073::CurveInputCountMismatch);
    }
    for (expected, curve) in motion.curve_items.iter().enumerate() {
        if curve.source_index != expected {
            return Err(T073::NonContiguousCurveSourceIndex {
                source_index: curve.source_index,
            });
        }
        match curve.disposition {
            T171::Accepted => {
                if curve.accepted_kind.is_none() {
                    return Err(T073::AcceptedCurveMissingKind {
                        source_index: curve.source_index,
                    });
                }
            }
            T171::Rejected => {
                if curve.accepted_kind.is_some() {
                    return Err(T073::RejectedCurveHasAcceptedKind {
                        source_index: curve.source_index,
                    });
                }
                if curve.reason.is_none() {
                    return Err(T073::RejectedCurveMissingReason {
                        source_index: curve.source_index,
                    });
                }
                if curve.emitted {
                    return Err(T073::RejectedCurveWasEmitted {
                        source_index: curve.source_index,
                    });
                }
            }
            T171::Empty => {
                return Err(T073::CurveDispositionCountMismatch);
            }
        }
    }

    let accepted = motion
        .curve_items
        .iter()
        .filter(|curve| curve.disposition == T171::Accepted)
        .count();
    let rejected = motion
        .curve_items
        .iter()
        .filter(|curve| curve.disposition == T171::Rejected)
        .count();
    let emitted = motion
        .curve_items
        .iter()
        .filter(|curve| curve.emitted)
        .count();
    if accepted != motion.curves.accepted
        || rejected != motion.curves.rejected
        || accepted + rejected != motion.curves.input
    {
        return Err(T073::CurveDispositionCountMismatch);
    }
    if emitted != motion.curves.emitted {
        return Err(T073::CurveEmittedCountMismatch);
    }

    f685(&motion.user_data)?;
    let retained_user_data = motion.user_data.valid - motion.user_data.superseded;

    let has_rejected_curve = rejected != 0;
    let has_scene_rejection = motion.reason.as_ref().is_some_and(|reason| {
        matches!(
            reason.code,
            T190::MotionRootNotObject | T190::CurvesNotArray
        )
    });
    if has_rejected_curve && motion.disposition != T171::Rejected {
        return Err(T073::RejectedCurveDidNotRejectMotion);
    }
    if has_scene_rejection && motion.disposition != T171::Rejected {
        return Err(T073::SceneRejectionDidNotRejectMotion);
    }
    match motion.disposition {
        T171::Accepted => {
            if accepted == 0 && retained_user_data == 0 {
                return Err(T073::AcceptedMotionHasNoContent);
            }
        }
        T171::Empty => {
            if accepted != 0
                || emitted != 0
                || retained_user_data != 0
                || motion.user_data.emitted != 0
            {
                return Err(T073::EmptyMotionHasEmittedContent);
            }
        }
        T171::Rejected => {
            if motion.user_data.emitted != 0 {
                return Err(T073::RejectedMotionUserDataWasEmitted);
            }
            if rejected == 0 && motion.reason.is_none() {
                return Err(T073::RejectedMotionMissingReason);
            }
            if motion.aggregate_scene_index.is_some() {
                return Err(T073::RejectedMotionHasAggregateScene);
            }
            if let Some(curve) = motion.curve_items.iter().find(|curve| curve.emitted) {
                return Err(T073::RejectedMotionCurveWasEmitted {
                    source_index: curve.source_index,
                });
            }
        }
    }
    Ok(())
}

pub(super) fn f685(user_data: &T204) -> Result<(), T073> {
    if user_data.input != user_data.items.len() {
        return Err(T073::UserDataInputCountMismatch);
    }
    for (expected, item) in user_data.items.iter().enumerate() {
        if item.source_index != expected {
            return Err(T073::NonContiguousUserDataSourceIndex {
                source_index: item.source_index,
            });
        }
    }
    if user_data.container == T200::AbsentOrNonArray
        && (user_data.input != 0
            || user_data.valid != 0
            || user_data.skipped != 0
            || user_data.superseded != 0
            || user_data.emitted != 0
            || !user_data.items.is_empty())
    {
        return Err(T073::AbsentUserDataContainerHasContent);
    }

    let accepted = user_data
        .items
        .iter()
        .filter(|item| matches!(item.outcome, T201::Accepted { .. }))
        .count();
    let superseded = user_data
        .items
        .iter()
        .filter(|item| matches!(item.outcome, T201::Superseded { .. }))
        .count();
    let skipped = user_data
        .items
        .iter()
        .filter(|item| matches!(item.outcome, T201::Skipped { .. }))
        .count();
    let emitted = user_data
        .items
        .iter()
        .filter(|item| matches!(item.outcome, T201::Accepted { emitted: true, .. }))
        .count();

    if user_data.valid + user_data.skipped != user_data.input || skipped != user_data.skipped {
        return Err(T073::UserDataValidityCountMismatch);
    }
    if accepted + superseded != user_data.valid || superseded != user_data.superseded {
        return Err(T073::UserDataDispositionCountMismatch);
    }
    if emitted != user_data.emitted {
        return Err(T073::UserDataEmittedCountMismatch);
    }
    if emitted != 0 && emitted != accepted {
        return Err(T073::PartialUserDataEmission);
    }

    let mut frame_sources = BTreeMap::<i32, Vec<usize>>::new();
    for item in &user_data.items {
        let mapped_frame = match item.outcome {
            T201::Accepted { mapped_frame, .. } | T201::Superseded { mapped_frame, .. } => {
                mapped_frame
            }
            T201::Skipped { .. } => continue,
        };
        frame_sources
            .entry(mapped_frame)
            .or_default()
            .push(item.source_index);
    }

    for (mapped_frame, sources) in &frame_sources {
        let winners = sources
            .iter()
            .filter(|source_index| {
                matches!(
                    user_data.items[**source_index].outcome,
                    T201::Accepted { .. }
                )
            })
            .count();
        if winners > 1 {
            return Err(T073::DuplicateAcceptedUserDataFrame {
                mapped_frame: *mapped_frame,
            });
        }
    }

    for item in &user_data.items {
        match &item.outcome {
            T201::Accepted {
                mapped_frame,
                overwrote_source_index,
                numeric_flags,
                ..
            } => {
                let sources = &frame_sources[mapped_frame];
                let expected_overwrite = sources
                    .iter()
                    .copied()
                    .filter(|source_index| *source_index < item.source_index)
                    .max();
                if *overwrote_source_index != expected_overwrite
                    || sources
                        .iter()
                        .any(|source_index| *source_index > item.source_index)
                {
                    return Err(T073::InvalidUserDataOverwriteLink {
                        source_index: item.source_index,
                    });
                }
                if numeric_flags.contains(&T203::FrameCollision) != (sources.len() > 1) {
                    return Err(T073::UserDataCollisionFlagMismatch {
                        source_index: item.source_index,
                    });
                }
            }
            T201::Superseded {
                mapped_frame,
                superseded_by_source_index,
                numeric_flags,
            } => {
                let target = user_data.items.get(*superseded_by_source_index);
                let target_is_later_accepted_same_frame = *superseded_by_source_index
                    > item.source_index
                    && target.is_some_and(|target| {
                        matches!(
                            target.outcome,
                            T201::Accepted {
                                mapped_frame: target_frame,
                                ..
                            } if target_frame == *mapped_frame
                        )
                    });
                if !target_is_later_accepted_same_frame {
                    return Err(T073::InvalidUserDataSupersessionLink {
                        source_index: item.source_index,
                    });
                }
                if !numeric_flags.contains(&T203::FrameCollision) {
                    return Err(T073::UserDataCollisionFlagMismatch {
                        source_index: item.source_index,
                    });
                }
            }
            T201::Skipped { .. } => {}
        }
    }

    Ok(())
}

pub(super) fn f634(mode: T179, artifact: &T165, motions: &[T192]) -> Result<(), T073> {
    if artifact.status == T167::Generated {
        if artifact.written_path.is_none() {
            return Err(T073::GeneratedArtifactMissingWrittenPath);
        }
        let Some(provenance) = artifact.provenance else {
            return Err(T073::GeneratedArtifactMissingProvenance);
        };
        match provenance {
            T164::RuntimeDerived => {
                if artifact.curve_count == 0 && artifact.user_data_count == 0 {
                    return Err(T073::RuntimeDerivedArtifactHasNoContent);
                }
            }
            T164::SyntheticScaffold => {
                if artifact.role != T166::Compatibility {
                    return Err(T073::SyntheticScaffoldRole);
                }
                if mode != T179::ModelConversion {
                    return Err(T073::SyntheticScaffoldMode);
                }
                if artifact.source_motion_key.as_ref().is_some_and(|key| {
                    motions.iter().any(|motion| {
                        &motion.motion_key == key && motion.disposition == T171::Rejected
                    })
                }) {
                    return Err(T073::SyntheticScaffoldRejectedMotion);
                }
            }
        }
    } else {
        if artifact.written_path.is_some() {
            return Err(T073::NonGeneratedArtifactHasWrittenPath);
        }
        if artifact.provenance.is_some() {
            return Err(T073::NonGeneratedArtifactHasProvenance);
        }
        if artifact.status == T167::Rejected && artifact.reasons.is_empty() {
            return Err(T073::RejectedArtifactMissingReason);
        }
    }
    Ok(())
}

pub(super) fn f167(motions: &[T192], artifacts: &[T165]) -> T181 {
    if motions
        .iter()
        .any(|motion| motion.disposition == T171::Rejected)
        || artifacts
            .iter()
            .any(|artifact| artifact.status == T167::Rejected)
    {
        T181::Failed
    } else if artifacts
        .iter()
        .any(|artifact| matches!(artifact.status, T167::Skipped | T167::NotWritten))
    {
        T181::Incomplete
    } else {
        T181::Complete
    }
}

pub(super) fn f165(motions: &[T192], artifacts: &[T165]) -> T178 {
    let input = T175 {
        motion_sources: motions.len(),
        curve_entries: motions.iter().map(|motion| motion.curves.input).sum(),
        user_data_entries: motions.iter().map(|motion| motion.user_data.input).sum(),
    };
    let provenance = T187 {
        motions_accepted: motions
            .iter()
            .filter(|motion| motion.disposition == T171::Accepted)
            .count(),
        motions_empty: motions
            .iter()
            .filter(|motion| motion.disposition == T171::Empty)
            .count(),
        motions_rejected: motions
            .iter()
            .filter(|motion| motion.disposition == T171::Rejected)
            .count(),
        curves_accepted: motions.iter().map(|motion| motion.curves.accepted).sum(),
        curves_rejected: motions.iter().map(|motion| motion.curves.rejected).sum(),
        runtime_derived_can3: artifacts
            .iter()
            .filter(|artifact| {
                artifact.status == T167::Generated
                    && artifact.provenance == Some(T164::RuntimeDerived)
            })
            .count(),
        synthetic_scaffold_can3: artifacts
            .iter()
            .filter(|artifact| {
                artifact.status == T167::Generated
                    && artifact.provenance == Some(T164::SyntheticScaffold)
            })
            .count(),
    };
    let generated = artifacts
        .iter()
        .filter(|artifact| artifact.status == T167::Generated);
    let output = T184 {
        can3_files: generated.clone().count(),
        scenes: generated.clone().map(|artifact| artifact.scene_count).sum(),
        curve_instances: generated.clone().map(|artifact| artifact.curve_count).sum(),
        user_data_instances: generated.map(|artifact| artifact.user_data_count).sum(),
    };
    T178 {
        input,
        provenance,
        output,
    }
}
