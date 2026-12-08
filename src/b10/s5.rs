use crate::*;

pub(crate) fn f535(context: &str, error: impl std::fmt::Display) -> m0::T014 {
    m0::T014::Io(std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        format!("{context}: {error}"),
    ))
}

pub(crate) fn f546(value: &str) -> Result<b5::T195, m0::T014> {
    b5::T195::new(value).map_err(|error| f535("invalid runtime motion manifest path", error))
}

pub(crate) fn f544(occurrence: &T082) -> Result<b5::T198, m0::T014> {
    Ok(b5::T198 {
        source_base: b5::T193::Model3Reference,
        group: Some(occurrence.group.clone()),
        entry_index: Some(occurrence.entry_index),
        raw_value: occurrence.raw_ref.clone(),
        normalized_value: occurrence.normalized_ref.as_deref().map(f546).transpose()?,
        reason: occurrence.reason.clone(),
    })
}

pub(crate) fn f534(raw_value: Option<String>, normalized_value: b5::T195) -> b5::T198 {
    b5::T198 {
        source_base: b5::T193::ExplicitMotion,
        group: None,
        entry_index: None,
        raw_value,
        normalized_value: Some(normalized_value),
        reason: None,
    }
}

pub(crate) fn f542(occurrence: &T082) -> Result<b5::T192, m0::T014> {
    Ok(b5::T192 {
        motion_key: format!("model3:{}:{}", occurrence.group, occurrence.entry_index),
        source_path: None,
        references: vec![f544(occurrence)?],
        scene_name: None,
        disposition: b5::T171::Rejected,
        phase: b5::T185::Planning,
        reason: occurrence.reason.clone(),
        aggregate_scene_index: None,
        user_data: b5::T204::default(),
        curves: b5::T169::default(),
        curve_items: Vec::new(),
    })
}

pub(crate) fn f547(source: &T196) -> Result<b5::T192, m0::T014> {
    let source_path = f546(&source.motion_ref)?;
    Ok(b5::T192 {
        motion_key: source.motion_ref.clone(),
        source_path: Some(source_path),
        references: source
            .occurrences
            .iter()
            .map(f544)
            .collect::<Result<Vec<_>, _>>()?,
        scene_name: f369(&source.motion_ref),
        disposition: b5::T171::Rejected,
        phase: b5::T185::Planning,
        reason: Some(b5::T189::without_details(b5::T190::MotionFileUnresolved)),
        aggregate_scene_index: None,
        user_data: b5::T204::default(),
        curves: b5::T169::default(),
        curve_items: Vec::new(),
    })
}

pub(crate) fn f545(path: &Path) -> Result<PathBuf, m0::T014> {
    f105(path)
}

pub(crate) fn f510(proj: &T147, explicit_path: &Path) -> PathBuf {
    f507(proj, explicit_path.to_string_lossy().as_ref()).unwrap_or_else(|| {
        if explicit_path.is_absolute() {
            explicit_path.to_path_buf()
        } else {
            proj.moc3_path
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join(explicit_path)
        }
    })
}

pub(crate) fn f533(
    proj: &T147,
    output_type: ConvertOutputType,
    motion_restore: T104<'_>,
) -> Vec<PathBuf> {
    if matches!(output_type, ConvertOutputType::Can3) {
        return proj
            .selected_motions
            .iter()
            .map(|selection| selection.motion_path.clone())
            .collect();
    }

    let mut paths = proj
        .model3_json
        .as_ref()
        .map(f426)
        .into_iter()
        .flat_map(|plans| plans.sources)
        .filter_map(|source| f506(proj, &source.motion_ref))
        .collect::<Vec<_>>();
    if let Some(selection) = proj.selected_motions.first() {
        paths.push(selection.motion_path.clone());
    } else if let Some(explicit_path) = motion_restore.explicit_motion_file {
        paths.push(f510(proj, explicit_path));
    }
    paths
}

pub(crate) fn f435(
    proj: &T147,
    output_type: ConvertOutputType,
    motion_restore: T104<'_>,
) -> Result<T173, m0::T014> {
    let mut documents = T173::new();
    for source_path in f533(proj, output_type, motion_restore) {
        let cache_key = f545(&source_path)?;
        documents
            .entry(cache_key)
            .or_insert_with(|| f480(&source_path));
    }
    Ok(documents)
}

pub(crate) fn f540(documents: &T173) -> HashSet<String> {
    let mut ids = HashSet::new();
    for document in documents.values().flatten() {
        f132(document, &mut ids);
    }
    ids
}

pub(crate) fn f132(document: &b6::T172, ids: &mut HashSet<String>) {
    let Some(curves) = document.json().get("Curves").and_then(|v| v.as_array()) else {
        return;
    };
    for curve in curves {
        if curve.get("Target").and_then(|v| v.as_str()) == Some("PartOpacity")
            && let Some(id) = curve.get("Id").and_then(|v| v.as_str())
            && f539(id)
        {
            ids.insert(id.to_owned());
        }
    }
}

pub(crate) fn f013(
    requests: Vec<T199>,
    model3_zero_fades: &HashMap<(String, usize), bool>,
    moc: &m3::T076,
    display_info_json: Option<&serde_json::Value>,
    extra_part_ids: &HashSet<String>,
    model_effect_bindings: &T081,
    documents: &mut T173,
) -> Result<(Vec<T162>, HashMap<PathBuf, usize>), m0::T014> {
    struct T059 {
        cache_key: PathBuf,
        portable_path: b5::T195,
        source_path: PathBuf,
        scene_name: String,
        explicit_artifact_path: Option<String>,
        include_in_aggregate: bool,
        references: Vec<b5::T198>,
    }

    let mut grouped = Vec::<T059>::new();
    let mut cache_indices = HashMap::<PathBuf, usize>::new();
    for request in requests {
        let cache_key = f545(&request.source_path)?;
        if let Some(index) = cache_indices.get(&cache_key).copied() {
            let existing = &mut grouped[index];
            existing.references.extend(request.references);
            existing.include_in_aggregate |= request.include_in_aggregate;
            if existing.explicit_artifact_path.is_none() {
                existing.explicit_artifact_path = request.explicit_artifact_path;
            }
            continue;
        }
        cache_indices.insert(cache_key.clone(), grouped.len());
        grouped.push(T059 {
            cache_key,
            portable_path: request.portable_path,
            source_path: request.source_path,
            scene_name: request.scene_name,
            explicit_artifact_path: request.explicit_artifact_path,
            include_in_aggregate: request.include_in_aggregate,
            references: request.references,
        });
    }

    let mut analyses = Vec::with_capacity(grouped.len());
    let mut analysis_indices = HashMap::new();
    for request in grouped {
        let document = documents.remove(&request.cache_key).ok_or_else(|| {
            m0::invalid_input(format!(
                "runtime motion analysis cache is missing source {}",
                request.source_path.display()
            ))
        })?;
        let outcome = document.map(|motion_json| {
            let mut outcome = f560(
                &motion_json,
                moc,
                display_info_json,
                extra_part_ids,
                model_effect_bindings,
            );
            if let Some(data) = &mut outcome.data {
                let zero_fade_references = request.references.iter().all(|ref_| {
                    if ref_.source_base != b5::T193::Model3Reference {
                        return true;
                    }
                    ref_.group
                        .as_ref()
                        .zip(ref_.entry_index)
                        .and_then(|(group, index)| model3_zero_fades.get(&(group.clone(), index)))
                        == Some(&true)
                });
                data.metadata.lip_sync_source_qualified &= zero_fade_references;
                if !zero_fade_references {
                    data.metadata.lip_sync_source_range = None;
                }
                data.metadata.eye_blink_source_qualified &= zero_fade_references;
            }
            f697(&request.source_path, &outcome);
            outcome
        });
        analysis_indices.insert(request.cache_key, analyses.len());
        analyses.push(T162 {
            identity: b5::T194 {
                motion_key: request.portable_path.value.clone(),
                source_path: Some(request.portable_path),
                references: request.references,
            },
            scene_name: request.scene_name,
            explicit_artifact_path: request.explicit_artifact_path,
            include_in_aggregate: request.include_in_aggregate,
            source_path: request.source_path,
            outcome,
        });
    }
    Ok((analyses, analysis_indices))
}

pub(crate) fn f698(moc: &m3::T076, analyses: &[T162]) {
    if !log::log_enabled!(log::Level::Warn) {
        return;
    }
    let params = &moc.parameters;
    let ranges: HashMap<_, _> = params
        .ids
        .iter()
        .zip(&params.is_repeat)
        .zip(params.min_values.iter().zip(&params.max_values))
        .filter_map(|((id, &repeat), (&min, &max))| {
            (repeat == 0).then_some((id.as_str(), f64::from(min)..=f64::from(max)))
        })
        .collect();
    for analysis in analyses {
        let Some(data) = analysis.outcome.as_ref().ok().and_then(|o| o.data.as_ref()) else {
            continue;
        };
        for curve in &data.parameter_curves {
            let Some(range) = ranges.get(curve.parameter_id.as_str()) else {
                continue;
            };
            let mut anchors = 0usize;
            let mut handles = 0usize;
            for point in &curve.points {
                anchors += usize::from(!range.contains(&point.value));
                handles += point
                    .prev_handle
                    .iter()
                    .chain(&point.next_handle)
                    .filter(|handle| !range.contains(&handle.value))
                    .count();
            }
            if anchors != 0 || handles != 0 {
                log::warn!(
                    "Motion3 {} parameter {}: {anchors} anchors and {handles} Bezier handles outside non-repeating model range [{}, {}]; Cubism 5.3 may clip these values on evaluation",
                    analysis.identity.motion_key,
                    curve.parameter_id,
                    range.start(),
                    range.end()
                );
            }
        }
    }
}

pub(crate) fn f531(disposition: &T093, emitted: bool) -> b5::T170 {
    let (manifest_disposition, accepted_kind, reason) = match &disposition.status {
        T095::Accepted(kind) => (b5::T171::Accepted, Some(f332(*kind)), None),
        T095::Rejected { code } => (b5::T171::Rejected, None, Some(f333(code))),
    };
    b5::T170 {
        source_index: disposition.source_index,
        target: disposition.target.clone(),
        id: disposition.id.clone(),
        disposition: manifest_disposition,
        accepted_kind,
        reason,
        emitted: emitted && matches!(disposition.status, T095::Accepted(_)),
    }
}

pub(crate) fn f548(analysis: &T112) -> b5::T204 {
    use b5::{T200, T201, T202, T203, T204, T205};

    let container = match analysis.container {
        T113::AbsentOrNonArray => T200::AbsentOrNonArray,
        T113::Array => T200::Array,
    };
    let numeric_flags = |flags: &[T116]| {
        flags
            .iter()
            .map(|flag| match flag {
                T116::Float32Quantized => T203::Float32Quantized,
                T116::CastNanToZero => T203::CastNanToZero,
                T116::CastSaturatedMin => T203::CastSaturatedMin,
                T116::CastSaturatedMax => T203::CastSaturatedMax,
                T116::NegativeFrame => T203::NegativeFrame,
                T116::AfterDuration => T203::AfterDuration,
                T116::FrameCollision => T203::FrameCollision,
            })
            .collect::<Vec<_>>()
    };
    let items = analysis
        .dispositions
        .iter()
        .map(|disposition| {
            let outcome = match &disposition.status {
                T115::Accepted => T201::Accepted {
                    mapped_frame: disposition
                        .mapped_frame
                        .expect("accepted UserData disposition must have a mapped frame"),
                    overwrote_source_index: disposition.overwrote_source_index,
                    numeric_flags: numeric_flags(&disposition.numeric_flags),
                    emitted: false,
                },
                T115::Superseded {
                    superseded_by_source_index,
                } => T201::Superseded {
                    mapped_frame: disposition
                        .mapped_frame
                        .expect("superseded UserData disposition must have a mapped frame"),
                    superseded_by_source_index: *superseded_by_source_index,
                    numeric_flags: numeric_flags(&disposition.numeric_flags),
                },
                T115::Skipped(reason) => {
                    debug_assert!(disposition.mapped_frame.is_none());
                    debug_assert!(disposition.overwrote_source_index.is_none());
                    debug_assert!(disposition.numeric_flags.is_empty());
                    T201::Skipped {
                        reason: match reason {
                            T117::EntryNotObject => T205::EntryNotObject,
                            T117::TimeNotNumber => T205::TimeNotNumber,
                            T117::ValueNotString => T205::ValueNotString,
                        },
                    }
                }
            };
            T202 {
                source_index: disposition.source_index,
                outcome,
            }
        })
        .collect::<Vec<_>>();
    let valid = items
        .iter()
        .filter(|item| {
            matches!(
                item.outcome,
                T201::Accepted { .. } | T201::Superseded { .. }
            )
        })
        .count();
    let skipped = items
        .iter()
        .filter(|item| matches!(item.outcome, T201::Skipped { .. }))
        .count();
    let superseded = items
        .iter()
        .filter(|item| matches!(item.outcome, T201::Superseded { .. }))
        .count();
    T204 {
        container,
        input: items.len(),
        valid,
        skipped,
        superseded,
        emitted: 0,
        items,
    }
}

pub(crate) fn f543(analysis: &T162) -> b5::T192 {
    use b5::{T169, T171, T185, T189, T190, T204};

    match &analysis.outcome {
        Err(failure) => b5::T192 {
            motion_key: analysis.identity.motion_key.clone(),
            source_path: analysis.identity.source_path.clone(),
            references: analysis.identity.references.clone(),
            scene_name: Some(analysis.scene_name.clone()),
            disposition: T171::Rejected,
            phase: failure.f335(),
            reason: Some(failure.f336()),
            aggregate_scene_index: None,
            user_data: T204::default(),
            curves: T169::default(),
            curve_items: Vec::new(),
        },
        Ok(outcome) => {
            let rejected = outcome.report.f275();
            let has_content = outcome.data.as_ref().is_some_and(f273);
            let disposition = if rejected {
                T171::Rejected
            } else if has_content {
                T171::Accepted
            } else {
                T171::Empty
            };
            let reason = if rejected {
                outcome
                    .report
                    .scene_rejection
                    .map(f337)
                    .or_else(|| Some(T189::without_details(T190::SourceSceneRejected)))
            } else {
                None
            };
            let curve_items = outcome
                .report
                .dispositions
                .iter()
                .map(|item| f531(item, false))
                .collect::<Vec<_>>();
            let accepted = curve_items
                .iter()
                .filter(|item| item.disposition == T171::Accepted)
                .count();
            let rejected_count = curve_items
                .iter()
                .filter(|item| item.disposition == T171::Rejected)
                .count();
            b5::T192 {
                motion_key: analysis.identity.motion_key.clone(),
                source_path: analysis.identity.source_path.clone(),
                references: analysis.identity.references.clone(),
                scene_name: Some(analysis.scene_name.clone()),
                disposition,
                phase: if rejected {
                    T185::Admission
                } else {
                    T185::Complete
                },
                reason,
                aggregate_scene_index: None,
                user_data: f548(&outcome.user_data_analysis),
                curves: T169 {
                    input: curve_items.len(),
                    accepted,
                    rejected: rejected_count,
                    emitted: 0,
                },
                curve_items,
            }
        }
    }
}

pub(crate) fn f359(data: &T089) -> usize {
    data.parameter_curves.len()
        + data.part_opacity_curves.len()
        + usize::from(data.model_opacity_curve.is_some())
        + usize::from(data.model_eye_blink_curve.is_some())
        + usize::from(data.model_lip_sync_curve.is_some())
}

pub(crate) fn f529(
    role: b5::T166,
    planned_path: &str,
    status: b5::T167,
    source_motion_key: Option<String>,
    reasons: Vec<b5::T189>,
    scene_count: usize,
    curve_count: usize,
    user_data_count: usize,
) -> Result<b5::T165, m0::T014> {
    let normalized_path = f388(planned_path, "runtime motion artifact")?;
    Ok(b5::T165 {
        role,
        planned_path: f546(&normalized_path)?,
        written_path: None,
        status,
        provenance: None,
        source_motion_key,
        reasons,
        scene_count,
        curve_count,
        user_data_count,
    })
}

pub(crate) fn f528(analysis: &T162) -> Option<b5::T189> {
    match &analysis.outcome {
        Err(failure) => Some(failure.f336()),
        Ok(outcome) if outcome.data.is_none() => outcome
            .report
            .scene_rejection
            .map(f337)
            .or_else(|| Some(b5::T189::without_details(b5::T190::SourceSceneRejected))),
        Ok(_) => None,
    }
}

pub(crate) fn f212(
    proj: &T147,
    selection: &T214,
    index: usize,
) -> Result<(b5::T195, String, Option<String>), m0::T014> {
    let relative = selection
        .motion_ref
        .as_deref()
        .and_then(f550)
        .or_else(|| f280(proj, &selection.motion_path));
    if let Some(relative) = relative {
        let artifact = f368(&relative).ok_or_else(|| {
            m0::invalid_input(format!(
                "runtime motion path cannot map to CAN3: {relative}"
            ))
        })?;
        return Ok((
            f546(&relative)?,
            artifact.to_string_lossy().replace('\\', "/"),
            Some(relative),
        ));
    }

    let file_name = selection
        .motion_path
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| {
            m0::invalid_input("explicit runtime motion file name is not valid Unicode")
        })?;
    let stem = f358(file_name).ok_or_else(|| {
        m0::invalid_input(format!(
            "explicit runtime motion is not a .motion3.json file: {}",
            selection.motion_path.display()
        ))
    })?;
    let portable = format!("external/{file_name}");
    let portable = b5::T195::new(&portable)
        .or_else(|_| b5::T195::new(format!("external/motion-{index}.motion3.json")))
        .map_err(|error| f535("invalid explicit motion identity", error))?;
    Ok((portable, format!("can3/{stem}.can3"), None))
}

pub(crate) fn f367(proj: &T147, source: &Path) -> Result<b5::T195, m0::T014> {
    let selection = T214 {
        motion_path: source.to_path_buf(),
        motion_ref: proj
            .model3_json_path
            .as_deref()
            .and_then(|manifest| f499(manifest, source)),
    };
    f212(proj, &selection, 0).map(|(source, _, _)| source)
}

pub(crate) fn f536(proj: &T147) -> Result<b5::T195, m0::T014> {
    let model3_ref = proj
        .model3_json
        .as_ref()
        .and_then(|json| json.get("FileReferences"))
        .and_then(|refs| refs.get("Moc"))
        .and_then(serde_json::Value::as_str)
        .and_then(f550);
    let fallback = proj
        .moc3_path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("model.moc3");
    f546(model3_ref.as_deref().unwrap_or(fallback))
}

pub(crate) fn f427(
    proj: &T147,
    output_type: ConvertOutputType,
    motion_restore: T104<'_>,
    moc: &m3::T076,
    display_info_json: Option<&serde_json::Value>,
    extra_part_ids: &HashSet<String>,
    model_effect_bindings: &T081,
    default_parameter: Option<(usize, String, f32)>,
    parameter_display_name: Option<String>,
    documents: &mut T173,
) -> Result<T163, m0::T014> {
    use b5::{T164 as Provenance, T166 as Role, T167 as Status, T179 as Mode, T189, T190};

    let explicit_mode = matches!(output_type, ConvertOutputType::Can3);
    let mode = if explicit_mode {
        Mode::ExplicitMotion
    } else {
        Mode::ModelConversion
    };
    let mut manifest = b5::T177::new(mode, proj.name.clone(), f536(proj)?);
    let mut requests = Vec::<T199>::new();
    let mut scene_name_counts = HashMap::<String, usize>::new();
    let mut primary_selector = None::<T186>;
    let mut model_ref_cache_keys = HashMap::<String, PathBuf>::new();
    let mut unresolved_motion_indices = HashMap::<String, usize>::new();
    let mut has_model3_rejection = false;
    let source_plans = proj.model3_json.as_ref().map(f426);

    if explicit_mode {
        for (index, selection) in proj.selected_motions.iter().enumerate() {
            let (portable_path, artifact_path, raw_relative) = f212(proj, selection, index)?;
            let scene_name = f369(&portable_path.value)
                .or_else(|| {
                    selection
                        .motion_path
                        .file_name()
                        .and_then(|value| value.to_str())
                        .and_then(f358)
                        .map(str::to_string)
                })
                .unwrap_or_else(|| format!("motion_{}", index + 1));
            let scene_name = f631(scene_name, &mut scene_name_counts);
            requests.push(T199 {
                references: vec![f534(raw_relative, portable_path.clone())],
                portable_path,
                source_path: selection.motion_path.clone(),
                scene_name,
                explicit_artifact_path: Some(artifact_path),
                include_in_aggregate: false,
            });
        }
    } else if let Some(source_plans) = &source_plans {
        for occurrence in &source_plans.occurrences {
            if occurrence.reason.is_some() {
                manifest.f488(f542(occurrence)?);
                has_model3_rejection = true;
            }
        }

        for source in &source_plans.sources {
            let Some(source_path) = f506(proj, &source.motion_ref) else {
                let motion_index = manifest.f363();
                manifest.f488(f547(source)?);
                unresolved_motion_indices.insert(source.motion_ref.clone(), motion_index);
                has_model3_rejection = true;
                continue;
            };
            let cache_key = f545(&source_path)?;
            model_ref_cache_keys.insert(source.motion_ref.clone(), cache_key);
            let scene_name = f369(&source.motion_ref).unwrap_or_else(|| "motion".to_string());
            let scene_name = f631(scene_name, &mut scene_name_counts);
            requests.push(T199 {
                portable_path: f546(&source.motion_ref)?,
                source_path,
                scene_name,
                explicit_artifact_path: None,
                include_in_aggregate: true,
                references: source
                    .occurrences
                    .iter()
                    .map(f544)
                    .collect::<Result<Vec<_>, _>>()?,
            });
        }

        if let Some(selection) = proj.selected_motions.first() {
            let (portable_path, _, raw_relative) = f212(proj, selection, 0)?;
            let cache_key = f545(&selection.motion_path)?;
            primary_selector = Some(T186::V000(cache_key));
            let scene_name = f369(&portable_path.value).unwrap_or_else(|| "primary".to_string());
            let scene_name = f631(scene_name, &mut scene_name_counts);
            requests.push(T199 {
                references: vec![f534(raw_relative, portable_path.clone())],
                portable_path,
                source_path: selection.motion_path.clone(),
                scene_name,
                explicit_artifact_path: None,
                include_in_aggregate: false,
            });
        } else if let Some(explicit_path) = motion_restore.explicit_motion_file {
            let source_path = f510(proj, explicit_path);
            let cache_key = f545(&source_path)?;
            let portable_path = f367(proj, &cache_key)?;
            primary_selector = Some(T186::V000(cache_key));
            let scene_name = f369(&portable_path.value).unwrap_or_else(|| "primary".to_string());
            let scene_name = f631(scene_name, &mut scene_name_counts);
            requests.push(T199 {
                references: vec![f534(None, portable_path.clone())],
                portable_path,
                source_path,
                scene_name,
                explicit_artifact_path: None,
                include_in_aggregate: false,
            });
        } else {
            let refs = source_plans
                .sources
                .iter()
                .map(|source| source.motion_ref.clone())
                .collect::<Vec<_>>();
            if let Some(primary_ref) = f565(&refs) {
                primary_selector = model_ref_cache_keys
                    .get(primary_ref)
                    .cloned()
                    .map(T186::V000)
                    .or_else(|| Some(T186::V004(primary_ref.to_string())));
            }
        }
    } else if let Some(selection) = proj.selected_motions.first() {
        let (portable_path, _, raw_relative) = f212(proj, selection, 0)?;
        let cache_key = f545(&selection.motion_path)?;
        primary_selector = Some(T186::V000(cache_key));
        let scene_name = f369(&portable_path.value).unwrap_or_else(|| "primary".to_string());
        let scene_name = f631(scene_name, &mut scene_name_counts);
        requests.push(T199 {
            references: vec![f534(raw_relative, portable_path.clone())],
            portable_path,
            source_path: selection.motion_path.clone(),
            scene_name,
            explicit_artifact_path: None,
            include_in_aggregate: false,
        });
    } else if let Some(explicit_path) = motion_restore.explicit_motion_file {
        let source_path = f510(proj, explicit_path);
        let cache_key = f545(&source_path)?;
        let portable_path = f367(proj, &cache_key)?;
        primary_selector = Some(T186::V000(cache_key));
        let scene_name = f369(&portable_path.value).unwrap_or_else(|| "primary".to_string());
        let scene_name = f631(scene_name, &mut scene_name_counts);
        requests.push(T199 {
            references: vec![f534(None, portable_path.clone())],
            portable_path,
            source_path,
            scene_name,
            explicit_artifact_path: None,
            include_in_aggregate: false,
        });
    }

    let (analyses, analysis_indices_by_cache_key) = f013(
        requests,
        &proj.model3_motion_zero_fade_occurrences,
        moc,
        display_info_json,
        extra_part_ids,
        model_effect_bindings,
        documents,
    )?;
    let mut analysis_motion_indices = Vec::with_capacity(analyses.len());
    f698(moc, &analyses);
    for analysis in &analyses {
        if analysis.include_in_aggregate && f528(analysis).is_some() {
            has_model3_rejection = true;
        }
        let motion_index = manifest.f363();
        manifest.f488(f543(analysis));
        analysis_motion_indices.push(motion_index);
    }

    let mut artifacts = Vec::<T140>::new();
    let mut explicit_rejection = None;
    if explicit_mode {
        for (analysis_index, analysis) in analyses.iter().enumerate() {
            let motion_index = analysis_motion_indices[analysis_index];
            let planned_path = analysis
                .explicit_artifact_path
                .as_deref()
                .expect("explicit runtime motion analysis must retain an artifact path");
            let (status, build, provenance, reasons, scene_count, curve_count, user_data_count) =
                match &analysis.outcome {
                    Err(failure) => {
                        explicit_rejection.get_or_insert_with(|| failure.to_string());
                        (Status::Rejected, None, None, vec![failure.f336()], 0, 0, 0)
                    }
                    Ok(outcome) if outcome.data.is_none() => {
                        explicit_rejection
                            .get_or_insert_with(|| outcome.report.f498(&analysis.source_path));
                        (
                            Status::Rejected,
                            None,
                            None,
                            vec![f528(analysis).expect("rejected analysis must expose a reason")],
                            0,
                            0,
                            0,
                        )
                    }
                    Ok(outcome) => {
                        let data = outcome
                            .data
                            .as_ref()
                            .expect("accepted runtime motion analysis must expose data");
                        if f273(data) {
                            (
                                Status::Pending,
                                Some(T141::V003(Box::new(data.clone()))),
                                Some(Provenance::RuntimeDerived),
                                Vec::new(),
                                1,
                                f359(data),
                                data.user_data.len(),
                            )
                        } else {
                            (
                                Status::Skipped,
                                None,
                                None,
                                vec![T189::without_details(T190::NoRuntimeContent)],
                                0,
                                0,
                                0,
                            )
                        }
                    }
                };
            let artifact_index = manifest.f024();
            manifest.f487(f529(
                Role::ExplicitMotion,
                planned_path,
                status,
                Some(analysis.identity.motion_key.clone()),
                reasons,
                scene_count,
                curve_count,
                user_data_count,
            )?);
            artifacts.push(T140 {
                artifact_index,
                relative_path: planned_path.to_string(),
                build,
                bytes: None,
                motion_indices: vec![motion_index],
                motion_user_data_counts: vec![user_data_count],
                provenance,
            });
        }

        if explicit_rejection.is_some() {
            for artifact in &artifacts {
                let record = manifest
                    .f025(artifact.artifact_index)
                    .expect("planned artifact index must remain valid");
                if record.status == Status::Pending {
                    record.status = Status::NotWritten;
                }
            }
        }
    } else {
        let primary_analysis_index = match &primary_selector {
            Some(T186::V000(cache_key)) => analysis_indices_by_cache_key.get(cache_key).copied(),
            _ => None,
        };
        let primary_motion_index = match &primary_selector {
            Some(T186::V000(cache_key)) => analysis_indices_by_cache_key
                .get(cache_key)
                .map(|analysis_index| analysis_motion_indices[*analysis_index]),
            Some(T186::V004(motion_ref)) => unresolved_motion_indices.get(motion_ref).copied(),
            None => None,
        };
        let compatibility_path = format!("{}.can3", proj.name);
        let source_motion_key = primary_motion_index.and_then(|motion_index| {
            manifest
                .f366(motion_index)
                .map(|motion| motion.motion_key.clone())
        });
        let mut compatibility_build = None;
        let mut compatibility_provenance = None;
        let mut compatibility_status = Status::Skipped;
        let mut compatibility_reasons = Vec::new();
        let mut compatibility_counts = (0usize, 0usize, 0usize);

        if let Some(analysis_index) = primary_analysis_index {
            let analysis = &analyses[analysis_index];
            match &analysis.outcome {
                Err(failure) => {
                    compatibility_status = Status::Rejected;
                    compatibility_reasons.push(failure.f336());
                }
                Ok(outcome) if outcome.data.is_none() => {
                    compatibility_status = Status::Rejected;
                    compatibility_reasons.push(
                        f528(analysis).expect("rejected primary analysis must expose a reason"),
                    );
                }
                Ok(outcome) => {
                    let data = outcome
                        .data
                        .as_ref()
                        .expect("accepted primary analysis must expose data");
                    if f273(data) {
                        compatibility_status = Status::Pending;
                        compatibility_counts = (1, f359(data), data.user_data.len());
                        compatibility_build = Some(T141::V003(Box::new(data.clone())));
                        compatibility_provenance = Some(Provenance::RuntimeDerived);
                    } else if let Some(data) = f224(
                        data.clone(),
                        default_parameter.clone(),
                        parameter_display_name.clone(),
                        true,
                    ) {
                        compatibility_status = Status::Pending;
                        compatibility_counts = (1, f359(&data), 0);
                        compatibility_build = Some(T141::V003(Box::new(data)));
                        compatibility_provenance = Some(Provenance::SyntheticScaffold);
                    } else {
                        compatibility_reasons
                            .push(T189::without_details(T190::NoScaffoldParameter));
                    }
                }
            }
        } else if matches!(primary_selector, Some(T186::V004(_))) {
            compatibility_status = Status::Rejected;
            compatibility_reasons.push(T189::without_details(T190::MotionFileUnresolved));
        } else {
            let empty = f194(K033, K032);
            if let Some(data) = f224(empty, default_parameter, parameter_display_name, true) {
                compatibility_status = Status::Pending;
                compatibility_counts = (1, f359(&data), 0);
                compatibility_build = Some(T141::V003(Box::new(data)));
                compatibility_provenance = Some(Provenance::SyntheticScaffold);
            } else {
                compatibility_reasons.push(T189::without_details(T190::NoScaffoldParameter));
            }
        }
        let compatibility_index = manifest.f024();
        manifest.f487(f529(
            Role::Compatibility,
            &compatibility_path,
            compatibility_status,
            source_motion_key,
            compatibility_reasons,
            compatibility_counts.0,
            compatibility_counts.1,
            compatibility_counts.2,
        )?);
        artifacts.push(T140 {
            artifact_index: compatibility_index,
            relative_path: compatibility_path,
            build: compatibility_build,
            bytes: None,
            motion_indices: primary_motion_index.into_iter().collect(),
            motion_user_data_counts: primary_motion_index
                .map(|_| compatibility_counts.2)
                .into_iter()
                .collect(),
            provenance: compatibility_provenance,
        });

        if let Some(model3) = &proj.model3_json {
            let mut scenes = Vec::new();
            let mut scene_references = Vec::new();
            let mut aggregate_motion_indices = Vec::new();
            let mut aggregate_motion_user_data_counts = Vec::new();
            let mut aggregate_curve_count = 0usize;
            let mut aggregate_user_data_count = 0usize;
            for (analysis_index, analysis) in analyses.iter().enumerate() {
                if !analysis.include_in_aggregate {
                    continue;
                }
                let Ok(outcome) = &analysis.outcome else {
                    continue;
                };
                let Some(data) = &outcome.data else {
                    continue;
                };
                if !f273(data) {
                    continue;
                }
                if log::log_enabled!(log::Level::Warn) {
                    for reference in &analysis.identity.references {
                        let (Some(group), Some(index)) = (&reference.group, reference.entry_index)
                        else {
                            continue;
                        };
                        let entry = &model3["FileReferences"]["Motions"][group][index];
                        let fade = data.metadata.global_fade;
                        for (field, scene_ms) in [
                            ("FadeInTime", fade.fade_in_msec),
                            ("FadeOutTime", fade.fade_out_msec),
                        ] {
                            let Some(seconds) = entry[field].as_f64() else {
                                continue;
                            };
                            if (seconds as f32) < 0.0
                                || (scene_ms >= 0 && seconds == f64::from(scene_ms) / 1000.0)
                            {
                                continue;
                            }
                            let setting = if scene_ms < 0 {
                                "default".to_owned()
                            } else {
                                format!("{scene_ms} ms")
                            };
                            let note = if seconds < 0.0 {
                                " (rounds to zero in Native; Web inherits)"
                            } else {
                                ""
                            };
                            log::warn!(
                                "model3 motion {group:?}[{index}] declares {field}={seconds:?} s{note}; CAN3 scene {:?} uses the motion file setting {setting}, not the reference override",
                                analysis.scene_name
                            );
                        }
                        if let Some(sound) = entry["Sound"].as_str().filter(|s| !s.is_empty()) {
                            log::warn!(
                                "model3 motion {group:?}[{index}] declares Sound {sound:?}; CAN3 scene {:?} has no sound track and this reference does not copy audio",
                                analysis.scene_name
                            );
                        }
                    }
                }
                aggregate_curve_count += f359(data);
                aggregate_user_data_count += data.user_data.len();
                aggregate_motion_indices.push(analysis_motion_indices[analysis_index]);
                aggregate_motion_user_data_counts.push(data.user_data.len());
                scene_references.push(analysis.identity.references.as_slice());
                scenes.push(f360(analysis.scene_name.clone(), data.clone()));
            }
            let aggregate_path = f530(proj).to_string_lossy().replace('\\', "/");
            let (status, build, provenance, reasons) = if scenes.is_empty() {
                if has_model3_rejection {
                    (
                        Status::Rejected,
                        None,
                        None,
                        vec![T189::without_details(T190::OneOrMoreScenesRejected)],
                    )
                } else {
                    (
                        Status::Skipped,
                        None,
                        None,
                        vec![T189::without_details(T190::NoRuntimeContent)],
                    )
                }
            } else {
                (
                    Status::Pending,
                    Some(T141::Aggregate {
                        scenes,
                        playlists: b3::f254(model3, &scene_references),
                    }),
                    Some(Provenance::RuntimeDerived),
                    has_model3_rejection
                        .then(|| T189::without_details(T190::OneOrMoreScenesRejected))
                        .into_iter()
                        .collect(),
                )
            };
            let scene_count = aggregate_motion_indices.len();
            let artifact_index = manifest.f024();
            manifest.f487(f529(
                Role::Aggregate,
                &aggregate_path,
                status,
                None,
                reasons,
                scene_count,
                aggregate_curve_count,
                aggregate_user_data_count,
            )?);
            artifacts.push(T140 {
                artifact_index,
                relative_path: aggregate_path,
                build,
                bytes: None,
                motion_indices: aggregate_motion_indices,
                motion_user_data_counts: aggregate_motion_user_data_counts,
                provenance,
            });
        }
    }

    Ok(T163 {
        manifest,
        artifacts,
        explicit_rejection,
    })
}

pub(crate) fn f080(entries: Vec<m6::T144>) -> Result<Vec<T139>, m0::T014> {
    let mut seen = HashSet::new();
    let mut planned = Vec::new();
    for sidecar in entries {
        if !seen.insert(sidecar.path().to_owned()) {
            continue;
        }
        let mut cursor = Cursor::new(Vec::new());
        sidecar
            .write_to(&mut cursor)
            .map_err(|error| m0::T014::Io(std::io::Error::other(error)))?;
        planned.push(T139 {
            relative_path: sidecar.path().to_owned(),
            bytes: cursor.into_inner(),
        });
    }
    Ok(planned)
}

pub(crate) fn f388(raw: &str, owner: &str) -> Result<String, m0::T014> {
    f389(raw).map_err(|error| {
        m0::invalid_input(format!(
            "invalid planned runtime-motion destination for {owner}: {raw:?}: {error}"
        ))
    })
}

pub(crate) fn f434(plan: &mut T188, manifest: &mut b5::T177) -> Result<(), m0::T014> {
    let mut destinations = Vec::<(String, String)>::new();

    plan.cmo3_relative_path = f388(&plan.cmo3_relative_path, "CMO3")?;
    destinations.push(("CMO3".to_string(), plan.cmo3_relative_path.clone()));
    plan.manifest_relative_path = f388(&plan.manifest_relative_path, "manifest")?;
    destinations.push((
        "runtime motion manifest".to_string(),
        plan.manifest_relative_path.clone(),
    ));

    for (index, sidecar) in plan.psd_sidecars.iter_mut().enumerate() {
        let owner = format!("PSD sidecar[{index}]");
        sidecar.relative_path = f388(&sidecar.relative_path, &owner)?;
        destinations.push((owner, sidecar.relative_path.clone()));
    }
    for (index, extra) in plan.extra_files.iter_mut().enumerate() {
        let owner = format!("project extra[{index}]");
        extra.relative_path = f388(&extra.relative_path, &owner)?;
        destinations.push((owner, extra.relative_path.clone()));
    }
    for (index, artifact) in plan.can3_artifacts.iter_mut().enumerate() {
        let owner = format!("CAN3 artifact[{index}]");
        artifact.relative_path = f388(&artifact.relative_path, &owner)?;
        let record = manifest
            .f025(artifact.artifact_index)
            .expect("planned runtime motion artifact index must remain valid");
        record.planned_path = f546(&artifact.relative_path)?;
        destinations.push((owner, artifact.relative_path.clone()));
    }

    let keyed = destinations
        .iter()
        .map(|(owner, relative)| {
            let destination = relative
                .split('/')
                .fold(plan.out_dir.clone(), |path, component| path.join(component));
            let key = f019(&destination).map_err(m0::invalid_input)?;
            Ok((owner, relative, key))
        })
        .collect::<Result<Vec<_>, m0::T014>>()?;
    for first in 0..keyed.len() {
        for second in (first + 1)..keyed.len() {
            if f020(&keyed[first].2, &keyed[second].2) {
                return Err(m0::invalid_input(format!(
                    "planned runtime-motion output collision: {} {:?} conflicts with {} {:?}",
                    keyed[first].0, keyed[first].1, keyed[second].0, keyed[second].1
                )));
            }
        }
    }
    Ok(())
}

pub(crate) fn f490(manifest: &mut b5::T177, artifacts: &[T140], include_pending: bool) {
    use b5::{T166, T167};

    for index in 0..manifest.f363() {
        let motion = manifest
            .f366(index)
            .expect("runtime motion index must remain valid");
        motion.aggregate_scene_index = None;
        motion.curves.emitted = 0;
        motion.user_data.emitted = 0;
        for item in &mut motion.user_data.items {
            if let b5::T201::Accepted { emitted, .. } = &mut item.outcome {
                *emitted = false;
            }
        }
        for curve in &mut motion.curve_items {
            curve.emitted = false;
        }
    }

    for artifact in artifacts {
        let record = manifest
            .artifact(artifact.artifact_index)
            .expect("runtime motion artifact index must remain valid");
        let active =
            record.status == T167::Generated || (include_pending && record.status == T167::Pending);
        if !active {
            continue;
        }
        let role = record.role;
        for (scene_index, motion_index) in artifact.motion_indices.iter().copied().enumerate() {
            let motion = manifest
                .f366(motion_index)
                .expect("runtime motion artifact association must remain valid");
            if motion.disposition != b5::T171::Accepted {
                continue;
            }
            if role == T166::Aggregate {
                motion.aggregate_scene_index = Some(scene_index);
            }
            for curve in &mut motion.curve_items {
                if curve.disposition == b5::T171::Accepted {
                    curve.emitted = true;
                }
            }
            motion.curves.emitted = motion.curves.accepted;
            let emitted_user_data = artifact
                .motion_user_data_counts
                .get(scene_index)
                .copied()
                .unwrap_or(0);
            let retained_user_data = motion.user_data.valid - motion.user_data.superseded;
            assert!(
                emitted_user_data == 0 || emitted_user_data == retained_user_data,
                "runtime motion artifact must carry all retained UserData entries or none"
            );
            if emitted_user_data == retained_user_data && retained_user_data != 0 {
                for item in &mut motion.user_data.items {
                    if let b5::T201::Accepted { emitted, .. } = &mut item.outcome {
                        *emitted = true;
                    }
                }
                motion.user_data.emitted = retained_user_data;
            }
        }
    }
}

pub(crate) fn f339(manifest: &mut b5::T177, artifact_index: usize, reason_code: b5::T190) {
    let artifact = manifest
        .f025(artifact_index)
        .expect("runtime motion artifact index must remain valid");
    artifact.status = b5::T167::Rejected;
    artifact.written_path = None;
    artifact.provenance = None;
    artifact
        .reasons
        .push(b5::T189::without_details(reason_code));
}

pub(crate) fn f338(manifest: &mut b5::T177, except: Option<usize>) {
    for index in 0..manifest.f024() {
        if except == Some(index) {
            continue;
        }
        let artifact = manifest
            .f025(index)
            .expect("runtime motion artifact index must remain valid");
        if artifact.status == b5::T167::Pending {
            artifact.status = b5::T167::NotWritten;
            artifact.written_path = None;
            artifact.provenance = None;
        }
    }
}

pub(crate) fn f085(
    plan: &mut T188,
    manifest: &mut b5::T177,
    cmo3_link_path: &Path,
    bindings: &b4::T083<'_>,
    canvas_width: i32,
    canvas_height: i32,
) -> Result<(), m0::T014> {
    for artifact_position in 0..plan.can3_artifacts.len() {
        let (artifact_index, relative_path, build) = {
            let artifact = &mut plan.can3_artifacts[artifact_position];
            (
                artifact.artifact_index,
                artifact.relative_path.clone(),
                artifact.build.take(),
            )
        };
        let Some(build) = build else {
            continue;
        };
        let result = {
            let output_path = PathBuf::from(relative_path);
            match build {
                T141::V003(data) => {
                    let metadata = data.metadata;
                    let options = m5::T075 {
                        cmo3_path: cmo3_link_path.to_path_buf(),
                        output_path,
                        parameter_curves: data.parameter_curves,
                        part_opacity_curves: data.part_opacity_curves,
                        model_opacity_curve: data.model_opacity_curve,
                        model_eye_blink_curve: data.model_eye_blink_curve,
                        model_lip_sync_curve: data.model_lip_sync_curve,
                        user_data: data.user_data,
                        form_animation: None,
                        target_version: f563(),
                        fps: data.fps,
                        duration_frames: data.duration_frames,
                        is_loop_motion: true,
                        canvas_width,
                        canvas_height,
                        animation_name: "GeneratedAnimation".to_string(),
                        scene_name: "Scene1".to_string(),
                        parameter_group_guid: None,
                    };
                    b4::f067(options, metadata, bindings)
                }
                T141::Aggregate { scenes, playlists } => f062(
                    &output_path,
                    cmo3_link_path,
                    scenes,
                    canvas_width,
                    canvas_height,
                    bindings,
                    &playlists,
                ),
            }
        };
        match result {
            Ok(bytes) => plan.can3_artifacts[artifact_position].bytes = Some(bytes),
            Err(error) => {
                f339(manifest, artifact_index, b5::T190::Can3BuildFailed);
                f338(manifest, Some(artifact_index));
                for planned in &mut plan.can3_artifacts {
                    if planned.artifact_index != artifact_index {
                        planned.bytes = None;
                    }
                }
                f490(manifest, &plan.can3_artifacts, false);
                return Err(error);
            }
        }
    }
    Ok(())
}

pub(crate) fn f532(out_dir: &Path, relative_path: &str) -> PathBuf {
    relative_path
        .split('/')
        .fold(out_dir.to_path_buf(), |path, component| {
            path.join(component)
        })
}

pub(crate) fn f569(manifest: &b5::T182, context: &str) -> Result<Vec<u8>, m0::T014> {
    b5::f568(manifest).map_err(|error| f535(context, error))
}

pub(crate) fn f452(plan: &T188, manifest: &b5::T177) -> Result<(), m0::T014> {
    let snapshot = manifest
        .f579()
        .map_err(|error| f535("failed to build in-progress runtime motion manifest", error))?;
    let bytes = f569(
        &snapshot,
        "failed to serialize in-progress runtime motion manifest",
    )?;
    b0::f030(&f532(&plan.out_dir, &plan.manifest_relative_path), &bytes).map_err(m0::T014::Io)
}

pub(crate) fn f454(plan: &T188, manifest: &b5::T177) -> Result<(), m0::T014> {
    let terminal = manifest
        .finish()
        .map_err(|error| f535("failed to build terminal runtime motion manifest", error))?;
    let bytes = f569(
        &terminal,
        "failed to serialize terminal runtime motion manifest",
    )?;
    b0::f030(&f532(&plan.out_dir, &plan.manifest_relative_path), &bytes).map_err(m0::T014::Io)
}

pub(crate) fn f038(plan: &T188, manifest: &b5::T177, original: &m0::T014) {
    if let Err(secondary) = f454(plan, manifest) {
        log::warn!(
            "runtime motion conversion failed with {original}; failed to publish terminal manifest: {secondary}"
        );
    }
}

pub(crate) fn f453(plan: &T188) -> Result<(usize, usize), m0::T014> {
    b0::f030(
        &f532(&plan.out_dir, &plan.cmo3_relative_path),
        &plan.cmo3_bytes,
    )
    .map_err(m0::T014::Io)?;

    for sidecar in &plan.psd_sidecars {
        b0::f030(&f532(&plan.out_dir, &sidecar.relative_path), &sidecar.bytes)
            .map_err(m0::T014::Io)?;
    }
    for extra in &plan.extra_files {
        let destination = f532(&plan.out_dir, &extra.relative_path);
        if plan
            .motion_sync
            .as_ref()
            .is_some_and(|source| source.no_op(&destination))
        {
            continue;
        }
        b0::f029(&extra.source, &destination).map_err(m0::T014::Io)?;
    }
    if let Some(source) = &plan.motion_sync {
        source.f455(&plan.out_dir)?;
    }
    Ok((plan.psd_sidecars.len(), plan.extra_files.len()))
}

pub(crate) fn f340(manifest: &mut b5::T177) {
    use b5::{T167 as Status, T190};

    let artifact_index = (0..manifest.f024())
        .find(|index| {
            manifest
                .artifact(*index)
                .is_some_and(|artifact| artifact.status != Status::Generated)
        })
        .or_else(|| (manifest.f024() != 0).then_some(0));
    if let Some(artifact_index) = artifact_index {
        f339(manifest, artifact_index, T190::ProjectFilePublishFailed);
    }
    f338(manifest, artifact_index);
}

pub(crate) fn f451(plan: &T188, manifest: &mut b5::T177) -> Result<usize, m0::T014> {
    let mut published = 0usize;
    for planned in &plan.can3_artifacts {
        let Some(bytes) = &planned.bytes else {
            continue;
        };
        let result =
            b0::f030(&f532(&plan.out_dir, &planned.relative_path), bytes).map_err(m0::T014::Io);
        if let Err(error) = result {
            f339(
                manifest,
                planned.artifact_index,
                b5::T190::Can3PublishFailed,
            );
            f338(manifest, Some(planned.artifact_index));
            f490(manifest, &plan.can3_artifacts, false);
            return Err(error);
        }

        let artifact = manifest
            .f025(planned.artifact_index)
            .expect("runtime motion artifact index must remain valid");
        artifact.status = b5::T167::Generated;
        artifact.written_path = Some(artifact.planned_path.clone());
        artifact.provenance = planned.provenance;
        published += 1;
    }
    Ok(published)
}

pub(crate) fn f232(
    plan: &T188,
    manifest: &mut b5::T177,
) -> Result<(usize, usize, usize), m0::T014> {
    f490(manifest, &plan.can3_artifacts, true);
    f452(plan, manifest)?;

    let (psd_count, extra_count) = match f453(plan) {
        Ok(counts) => counts,
        Err(original) => {
            f340(manifest);
            f490(manifest, &plan.can3_artifacts, false);
            f038(plan, manifest, &original);
            return Err(original);
        }
    };
    let can3_count = match f451(plan, manifest) {
        Ok(count) => count,
        Err(original) => {
            f038(plan, manifest, &original);
            return Err(original);
        }
    };
    f490(manifest, &plan.can3_artifacts, false);
    f454(plan, manifest)?;
    Ok((psd_count, extra_count, can3_count))
}
