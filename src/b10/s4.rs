use crate::*;

pub(crate) const K033: f64 = 30.0;
pub(crate) const K032: i32 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum T107 {
    Meta,
    Fps,
    Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum T109 {
    NotObject,
    NotNumber,
    NonFinite,
    NonPositive,
    FrameOutOfRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct T108 {
    pub(crate) field: T107,
    pub(crate) code: T109,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct T110 {
    pub(crate) fps: f64,
    pub(crate) duration_frames: i32,
    pub(crate) rejection: Option<T108>,
}

pub(crate) fn f364(motion_json: &serde_json::Value) -> T110 {
    let mut settings = T110 {
        fps: K033,
        duration_frames: K032,
        rejection: None,
    };
    let Some(meta) = motion_json.get("Meta") else {
        return settings;
    };
    let positive_number = |value: &serde_json::Value, field| {
        let reject = |code| T108 { field, code };
        let value = value.as_f64().ok_or_else(|| reject(T109::NotNumber))?;
        if !value.is_finite() {
            return Err(reject(T109::NonFinite));
        }
        if value <= 0.0 {
            return Err(reject(T109::NonPositive));
        }
        Ok(value)
    };
    settings.rejection = (|| {
        let meta = meta.as_object().ok_or(T108 {
            field: T107::Meta,
            code: T109::NotObject,
        })?;
        if let Some(fps) = meta.get("Fps") {
            settings.fps = positive_number(fps, T107::Fps)?;
        }
        if let Some(duration) = meta.get("Duration") {
            let seconds = positive_number(duration, T107::Duration)?;
            let frames = (seconds * settings.fps).round();
            if !frames.is_finite() || frames < 1.0 || frames > f64::from(i32::MAX) {
                return Err(T108 {
                    field: T107::Duration,
                    code: T109::FrameOutOfRange,
                });
            }
            settings.duration_frames = frames as i32;
        }
        Ok(())
    })()
    .err();
    settings
}

pub(crate) fn f497(
    source_index: usize,
    target: Option<String>,
    id: Option<String>,
    code: T097,
) -> T093 {
    T093 {
        source_index,
        target,
        id,
        status: T095::Rejected { code },
    }
}

pub(crate) fn f541(
    part_id: &str,
    moc_part_index: &HashMap<&str, usize>,
    extra_part_ids: &HashSet<String>,
    display_info_json: Option<&serde_json::Value>,
) -> bool {
    if moc_part_index.contains_key(part_id) {
        return true;
    }
    if !f539(part_id) {
        return false;
    }
    if !matches!(part_id, "PartBackground" | "PartSketch") {
        return extra_part_ids.contains(part_id);
    }
    display_info_json
        .and_then(|json| json.get("Parts"))
        .and_then(|value| value.as_array())
        .is_some_and(|parts| {
            parts.iter().any(|entry| {
                entry
                    .as_object()
                    .and_then(|object| object.get("Id"))
                    .and_then(|value| value.as_str())
                    == Some(part_id)
            })
        })
}

pub(crate) fn f539(part_id: &str) -> bool {
    !part_id.trim().is_empty() && !matches!(part_id, "__RootPart__" | "__NotInitialized__")
}

pub(crate) fn f538(model3_json: Option<&serde_json::Value>, moc: &m3::T076) -> T081 {
    match model3_json {
        Some(model3_json) => m4::f011(model3_json, &moc.parameters.ids),
        None => m4::f011(&serde_json::Value::Null, &moc.parameters.ids),
    }
}

pub(crate) fn f350(effect: T102, binding: &T079) -> Option<T097> {
    if !binding.declared {
        return Some(T097::ModelEffectGroupMissing { effect });
    }
    if let Some(issue) = binding.issues.first() {
        return Some(match issue {
            T080::EmptyGroup { .. } => T097::ModelEffectGroupEmpty { effect },
            T080::IdsNotArray { .. } | T080::IdNotString { .. } | T080::EmptyId { .. } => {
                T097::ModelEffectGroupInvalid { effect }
            }
            T080::ParameterNotBacked { parameter_id } => T097::ModelEffectGroupParameterNotBacked {
                effect,
                parameter_id: parameter_id.clone(),
            },
        });
    }
    binding
        .parameter_ids
        .is_empty()
        .then_some(T097::ModelEffectGroupEmpty { effect })
}

pub(crate) fn f495(report: &mut T094, data: &mut T089, model_effect_bindings: &T081) {
    let eye_blink_index = report
        .dispositions
        .iter()
        .position(|disposition| matches!(disposition.status, T095::Accepted(T092::ModelEyeBlink)));
    let lip_sync_index = report
        .dispositions
        .iter()
        .position(|disposition| matches!(disposition.status, T095::Accepted(T092::ModelLipSync)));
    let (Some(eye_blink_index), Some(lip_sync_index)) = (eye_blink_index, lip_sync_index) else {
        return;
    };

    let lip_sync_ids = model_effect_bindings
        .lip_sync
        .parameter_ids
        .iter()
        .map(String::as_str)
        .collect::<HashSet<_>>();
    let parameter_ids = model_effect_bindings
        .eye_blink
        .parameter_ids
        .iter()
        .filter(|parameter_id| lip_sync_ids.contains(parameter_id.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    if parameter_ids.is_empty() {
        return;
    }

    let status = T095::Rejected {
        code: T097::OverlappingModelEffectParameters { parameter_ids },
    };
    report.dispositions[eye_blink_index].status = status.clone();
    report.dispositions[lip_sync_index].status = status;
    data.model_eye_blink_curve = None;
    data.model_lip_sync_curve = None;
}

pub(crate) fn f559(
    motion_json: &serde_json::Value,
    curve_fades: &[b6::T030],
    fps: f64,
    duration_frames: i32,
    moc: &m3::T076,
    display_info_json: Option<&serde_json::Value>,
    extra_part_ids: &HashSet<String>,
    model_effect_bindings: &T081,
) -> T090 {
    let mut report = T094::default();
    let mut recovered_counts = T157::default();
    let Some(motion) = motion_json.as_object() else {
        report.scene_rejection = Some(T105::MotionRootNotObject);
        return T090 {
            data: None,
            report,
            user_data_analysis: T112 {
                container: T113::AbsentOrNonArray,
                dispositions: Vec::new(),
                entries: Vec::new(),
            },
            recovered_counts,
            count_mismatches: Vec::new(),
            duration_mismatch: None,
        };
    };
    let user_data_analysis = f012(motion_json, fps, duration_frames);
    let Some(curves_value) = motion.get("Curves") else {
        let mut data = f194(fps, duration_frames);
        data.user_data = user_data_analysis.entries.clone();
        return T090 {
            data: Some(data),
            report,
            user_data_analysis,
            recovered_counts,
            count_mismatches: Vec::new(),
            duration_mismatch: None,
        };
    };
    let Some(curves) = curves_value.as_array() else {
        report.scene_rejection = Some(T105::CurvesNotArray);
        return T090 {
            data: None,
            report,
            user_data_analysis,
            recovered_counts,
            count_mismatches: Vec::new(),
            duration_mismatch: None,
        };
    };

    let moc_parameter_index: HashMap<&str, usize> = moc
        .parameters
        .ids
        .iter()
        .enumerate()
        .map(|(index, id)| (id.as_str(), index))
        .collect();
    let moc_part_index: HashMap<&str, usize> = moc
        .parts
        .ids
        .iter()
        .enumerate()
        .map(|(index, id)| (id.as_str(), index))
        .collect();
    let mut first_target_id_source = HashMap::<(String, String), usize>::new();
    let mut first_id_source = HashMap::<String, (String, usize)>::new();
    let mut data = f194(fps, duration_frames);

    for (source_index, curve_value) in curves.iter().enumerate() {
        let Some(curve) = curve_value.as_object() else {
            report
                .dispositions
                .push(f497(source_index, None, None, T097::CurveNotObject));
            continue;
        };

        let target_value = curve.get("Target");
        let target = match target_value {
            None => {
                report.dispositions.push(f497(
                    source_index,
                    None,
                    curve
                        .get("Id")
                        .and_then(|value| value.as_str())
                        .map(str::to_string),
                    T097::MissingTarget,
                ));
                continue;
            }
            Some(value) => match value.as_str() {
                Some(target) if target.trim().is_empty() => {
                    report.dispositions.push(f497(
                        source_index,
                        Some(target.to_string()),
                        curve
                            .get("Id")
                            .and_then(|value| value.as_str())
                            .map(str::to_string),
                        T097::EmptyTarget,
                    ));
                    continue;
                }
                Some(target) => target.to_string(),
                None => {
                    report.dispositions.push(f497(
                        source_index,
                        None,
                        curve
                            .get("Id")
                            .and_then(|value| value.as_str())
                            .map(str::to_string),
                        T097::TargetNotString,
                    ));
                    continue;
                }
            },
        };

        let id_value = curve.get("Id");
        let id = match id_value {
            None => {
                report
                    .dispositions
                    .push(f497(source_index, Some(target), None, T097::MissingId));
                continue;
            }
            Some(value) => match value.as_str() {
                Some(id) if id.trim().is_empty() => {
                    report.dispositions.push(f497(
                        source_index,
                        Some(target),
                        Some(id.to_string()),
                        T097::EmptyId,
                    ));
                    continue;
                }
                Some(id) => id.to_string(),
                None => {
                    report.dispositions.push(f497(
                        source_index,
                        Some(target),
                        None,
                        T097::IdNotString,
                    ));
                    continue;
                }
            },
        };

        let target_id = (target.clone(), id.clone());
        if let Some(&first_source_index) = first_target_id_source.get(&target_id) {
            report.dispositions.push(f497(
                source_index,
                Some(target),
                Some(id),
                T097::DuplicateTargetId { first_source_index },
            ));
            continue;
        }
        if let Some((first_target, first_source_index)) = first_id_source.get(&id)
            && first_target != &target
        {
            report.dispositions.push(f497(
                source_index,
                Some(target.clone()),
                Some(id.clone()),
                T097::CrossTargetIdAlias {
                    first_source_index: *first_source_index,
                },
            ));
            first_target_id_source.insert(target_id, source_index);
            continue;
        }
        first_target_id_source.insert(target_id, source_index);
        first_id_source
            .entry(id.clone())
            .or_insert_with(|| (target.clone(), source_index));

        let accepted_kind = match target.as_str() {
            "Parameter" => {
                if !moc_parameter_index.contains_key(id.as_str()) {
                    report.dispositions.push(f497(
                        source_index,
                        Some(target),
                        Some(id),
                        T097::ParameterIdNotBacked,
                    ));
                    continue;
                }
                T092::Parameter
            }
            "PartOpacity" => {
                if !f541(&id, &moc_part_index, extra_part_ids, display_info_json) {
                    report.dispositions.push(f497(
                        source_index,
                        Some(target),
                        Some(id),
                        T097::PartOpacityIdNotBacked,
                    ));
                    continue;
                }
                T092::PartOpacity
            }
            "Model" => match id.as_str() {
                "Opacity" => T092::ModelOpacity,
                "EyeBlink" => {
                    if let Some(code) = f350(T102::EyeBlink, &model_effect_bindings.eye_blink) {
                        report
                            .dispositions
                            .push(f497(source_index, Some(target), Some(id), code));
                        continue;
                    }
                    T092::ModelEyeBlink
                }
                "LipSync" => {
                    if let Some(code) = f350(T102::LipSync, &model_effect_bindings.lip_sync) {
                        report
                            .dispositions
                            .push(f497(source_index, Some(target), Some(id), code));
                        continue;
                    }
                    T092::ModelLipSync
                }
                _ => {
                    report.dispositions.push(f497(
                        source_index,
                        Some(target),
                        Some(id),
                        T097::UnknownModelEffect,
                    ));
                    continue;
                }
            },
            _ => {
                report.dispositions.push(f497(
                    source_index,
                    Some(target),
                    Some(id),
                    T097::UnknownTarget,
                ));
                continue;
            }
        };

        let segments_value = match curve.get("Segments") {
            Some(value) => value,
            None => {
                report.dispositions.push(f497(
                    source_index,
                    Some(target),
                    Some(id),
                    T097::MissingSegments,
                ));
                continue;
            }
        };
        let Some(segments) = segments_value.as_array() else {
            report.dispositions.push(f497(
                source_index,
                Some(target),
                Some(id),
                T097::SegmentsNotArray,
            ));
            continue;
        };
        let unit_interval = matches!(
            accepted_kind,
            T092::PartOpacity | T092::ModelOpacity | T092::ModelEyeBlink | T092::ModelLipSync
        );
        let points = match f412(segments, fps, duration_frames, unit_interval) {
            Ok(points) => points,
            Err(code) => {
                report
                    .dispositions
                    .push(f497(source_index, Some(target), Some(id), code));
                continue;
            }
        };

        let fade = curve_fades[source_index];
        let fade_in_msec = match fade.fade_in_msec {
            Ok(value) => value,
            Err(_) => {
                report.dispositions.push(f497(
                    source_index,
                    Some(target),
                    Some(id),
                    T097::InvalidFadeTime {
                        field: T096::FadeInTime,
                    },
                ));
                continue;
            }
        };
        let fade_out_msec = match fade.fade_out_msec {
            Ok(value) => value,
            Err(_) => {
                report.dispositions.push(f497(
                    source_index,
                    Some(target),
                    Some(id),
                    T097::InvalidFadeTime {
                        field: T096::FadeOutTime,
                    },
                ));
                continue;
            }
        };
        if !matches!(accepted_kind, T092::Parameter) {
            let unsupported_fade = fade_in_msec
                .map(|_| T096::FadeInTime)
                .or_else(|| fade_out_msec.map(|_| T096::FadeOutTime));
            if let Some(field) = unsupported_fade {
                report.dispositions.push(f497(
                    source_index,
                    Some(target),
                    Some(id),
                    T097::UnsupportedCurveFade { field },
                ));
                continue;
            }
        }
        let segment_count = points.len() - 1;
        recovered_counts.curves += 1;
        recovered_counts.segments += segment_count;
        recovered_counts.points += (segments.len() - segment_count) / 2;
        match accepted_kind {
            T092::Parameter => {
                let parameter_index = moc_parameter_index[id.as_str()];
                data.parameter_curves.push(m5::T128 {
                    parameter_id: id.clone(),
                    parameter_guid: Some(f170(1, parameter_index)),
                    parameter_display_name: display_info_json.and_then(|json| f329(json, &id)),
                    fade_in_msec,
                    fade_out_msec,
                    points,
                });
            }
            T092::PartOpacity => {
                let part_guid = moc_part_index
                    .get(id.as_str())
                    .map(|part_index| f170(5, *part_index));
                data.part_opacity_curves.push(m5::T134 {
                    part_id: id.clone(),
                    part_guid,
                    part_display_name: None,
                    points,
                });
            }
            T092::ModelOpacity => {
                data.model_opacity_curve = Some(m5::T084 { points });
            }
            T092::ModelEyeBlink => {
                data.model_eye_blink_curve = Some(m5::T085 {
                    points,
                    parameter_ids: model_effect_bindings.eye_blink.parameter_ids.clone(),
                });
            }
            T092::ModelLipSync => {
                data.model_lip_sync_curve = Some(m5::T085 {
                    points,
                    parameter_ids: model_effect_bindings.lip_sync.parameter_ids.clone(),
                });
            }
        }
        report.dispositions.push(T093 {
            source_index,
            target: Some(target),
            id: Some(id),
            status: T095::Accepted(accepted_kind),
        });
    }

    f495(&mut report, &mut data, model_effect_bindings);
    data.user_data = user_data_analysis.entries.clone();
    let data = (!report.f275()).then_some(data);
    T090 {
        data,
        report,
        user_data_analysis,
        recovered_counts,
        count_mismatches: Vec::new(),
        duration_mismatch: None,
    }
}

pub(crate) fn f325(proj: &T147, model3_json: &serde_json::Value) -> HashSet<String> {
    let mut ids = HashSet::new();
    for motion_ref in f129(model3_json) {
        let Some(motion_path) = f506(proj, &motion_ref) else {
            continue;
        };
        let motion_json = match f480(&motion_path) {
            Ok(document) => document,
            Err(error) => {
                log::warn!("{error}");
                continue;
            }
        };
        f132(&motion_json, &mut ids);
    }
    ids
}

pub(crate) fn f299(value: f64) -> i32 {
    value as i32
}

pub(crate) fn f375(time: &serde_json::Number) -> f32 {
    if let Some(value) = time.as_i64() {
        value as f32
    } else if let Some(value) = time.as_u64() {
        value as f32
    } else {
        time.as_f64()
            .expect("serde_json::Number always has a numeric representation") as f32
    }
}

pub(crate) fn f376(time: &serde_json::Number, float_value: f32) -> bool {
    if let Some(value) = time.as_i64() {
        i128::from(value) != float_value as i128
    } else if let Some(value) = time.as_u64() {
        i128::from(value) != float_value as i128
    } else {
        time.as_f64() != Some(f64::from(float_value))
    }
}

pub(crate) fn f300(time: &serde_json::Number, fps: f64) -> i32 {
    f299(f64::from(f375(time)) * fps)
}

pub(crate) fn f012(motion_json: &serde_json::Value, fps: f64, duration_frames: i32) -> T112 {
    let Some(entries) = motion_json
        .get("UserData")
        .and_then(|value| value.as_array())
    else {
        return T112 {
            container: T113::AbsentOrNonArray,
            dispositions: Vec::new(),
            entries: Vec::new(),
        };
    };

    let mut dispositions = Vec::with_capacity(entries.len());
    let mut winners = HashMap::new();
    for (source_index, entry) in entries.iter().enumerate() {
        let Some(entry) = entry.as_object() else {
            dispositions.push(T114 {
                source_index,
                mapped_frame: None,
                overwrote_source_index: None,
                numeric_flags: Vec::new(),
                status: T115::Skipped(T117::EntryNotObject),
            });
            continue;
        };
        let Some(time) = entry.get("Time").and_then(|value| value.as_number()) else {
            dispositions.push(T114 {
                source_index,
                mapped_frame: None,
                overwrote_source_index: None,
                numeric_flags: Vec::new(),
                status: T115::Skipped(T117::TimeNotNumber),
            });
            continue;
        };
        let Some(value) = entry.get("Value").and_then(|value| value.as_str()) else {
            dispositions.push(T114 {
                source_index,
                mapped_frame: None,
                overwrote_source_index: None,
                numeric_flags: Vec::new(),
                status: T115::Skipped(T117::ValueNotString),
            });
            continue;
        };

        let float_value = f375(time);
        let scaled = f64::from(float_value) * fps;
        let mapped_frame = f300(time, fps);
        let mut numeric_flags = Vec::new();
        if f376(time, float_value) {
            numeric_flags.push(T116::Float32Quantized);
        }
        if scaled.is_nan() {
            numeric_flags.push(T116::CastNanToZero);
        } else if scaled < f64::from(i32::MIN) {
            numeric_flags.push(T116::CastSaturatedMin);
        } else if scaled > f64::from(i32::MAX) {
            numeric_flags.push(T116::CastSaturatedMax);
        }
        if mapped_frame < 0 {
            numeric_flags.push(T116::NegativeFrame);
        }
        if mapped_frame > duration_frames {
            numeric_flags.push(T116::AfterDuration);
        }

        let overwrote_source_index = winners
            .insert(mapped_frame, (source_index, value))
            .map(|(previous, _)| previous);
        dispositions.push(T114 {
            source_index,
            mapped_frame: Some(mapped_frame),
            overwrote_source_index,
            numeric_flags,
            status: T115::Accepted,
        });
    }

    let mut final_entries = Vec::with_capacity(winners.len());
    for item in &mut dispositions {
        let Some(frame) = item.mapped_frame else {
            continue;
        };
        let (winner, value) = winners[&frame];
        if item.source_index != winner || item.overwrote_source_index.is_some() {
            item.numeric_flags.push(T116::FrameCollision);
        }
        if item.source_index == winner {
            final_entries.push(m5::T111 {
                frame,
                value: value.to_owned(),
            });
        } else {
            item.status = T115::Superseded {
                superseded_by_source_index: winner,
            };
        }
    }
    T112 {
        container: T113::Array,
        dispositions,
        entries: final_entries,
    }
}

pub(crate) fn f474(
    motion_path: &Path,
    moc: &m3::T076,
    display_info_json: Option<&serde_json::Value>,
    extra_part_ids: &HashSet<String>,
    model_effect_bindings: &T081,
) -> Result<T090, T176> {
    let motion_json = f480(motion_path)?;
    Ok(f560(
        &motion_json,
        moc,
        display_info_json,
        extra_part_ids,
        model_effect_bindings,
    ))
}

pub(crate) fn f480(motion_path: &Path) -> Result<b6::T172, T176> {
    let text = fs::read_to_string(motion_path).map_err(|error| T176::Read {
        path: motion_path.to_path_buf(),
        error,
    })?;
    b6::T172::parse(&text).map_err(|error| {
        use b6::T106;
        let path = motion_path.to_path_buf();
        match error {
            T106::Json(error) => T176::Json { path, error },
            T106::RootNotObject => T176::RootNotObject { path },
            T106::Version(reason) => T176::Version { path, reason },
        }
    })
}

pub(crate) fn f181(value: &str) -> bool {
    let space = [' ', '\t', '\r', '\n'];
    !value.starts_with(space) && !value.ends_with(space) && value.chars().all(del2d::m1::f298)
}

pub(crate) fn f560(
    document: &b6::T172,
    moc: &m3::T076,
    display_info_json: Option<&serde_json::Value>,
    extra_part_ids: &HashSet<String>,
    model_effect_bindings: &T081,
) -> T090 {
    let motion_json = document.json();
    let timeline = f364(motion_json);
    let mut outcome = f559(
        motion_json,
        document.curve_fades(),
        timeline.fps,
        timeline.duration_frames,
        moc,
        display_info_json,
        extra_part_ids,
        model_effect_bindings,
    );
    match document.global_fade() {
        Ok(global_fade) => {
            if let Some(data) = &mut outcome.data {
                data.metadata.global_fade = global_fade;
            }
        }
        Err(rejection) => {
            outcome
                .report
                .scene_rejection
                .get_or_insert(T105::GlobalFade(rejection));
            outcome.data = None;
        }
    }
    if let Some(rejection) = timeline.rejection {
        outcome
            .report
            .scene_rejection
            .get_or_insert(T105::Timeline(rejection));
        outcome.data = None;
    }
    let restricted = motion_json
        .get("Meta")
        .and_then(serde_json::Value::as_object)
        .and_then(|meta| meta.get("AreBeziersRestricted"));
    match restricted {
        None | Some(serde_json::Value::Bool(false)) => {
            if let Some(data) = &mut outcome.data {
                data.metadata.is_bezier_restricted = false;
            }
        }
        Some(serde_json::Value::Bool(true)) => {}
        Some(_) => {
            outcome
                .report
                .scene_rejection
                .get_or_insert(T105::AreBeziersRestrictedNotBool);
            outcome.data = None;
        }
    }
    if let Some(event) = outcome
        .data
        .as_ref()
        .and_then(|data| data.user_data.iter().find(|event| !f181(&event.value)))
    {
        outcome.report.scene_rejection = Some(T105::UserDataNotPersistable { frame: event.frame });
        outcome.data = None;
    }
    let mut curve_counts_match = false;
    if outcome.data.is_some() {
        curve_counts_match = true;
        let declared = document.declared_counts();
        let recovered = outcome.recovered_counts;
        for (field, value, count) in [
            ("CurveCount", declared.curve_count, recovered.curves),
            (
                "TotalSegmentCount",
                declared.total_segment_count,
                recovered.segments,
            ),
            (
                "TotalPointCount",
                declared.total_point_count,
                recovered.points,
            ),
        ] {
            if value.and_then(|n| usize::try_from(n).ok()) != Some(count) {
                curve_counts_match = false;
                if motion_json["Meta"].get(field).is_some() {
                    outcome.count_mismatches.push(T091 {
                        field,
                        declared: value,
                        recovered: count,
                    });
                }
            }
        }
    }
    if let Some(data) = &outcome.data
        && let Some(seconds) = motion_json
            .pointer("/Meta/Duration")
            .and_then(|v| v.as_f64())
    {
        outcome.duration_mismatch = f302(data, seconds as f32);
    }
    if outcome.data.is_some() {
        let entries = outcome.user_data_analysis.dispositions.len();
        let declared = document.declared_counts().user_data_count;
        if (entries != 0 || motion_json["Meta"].get("UserDataCount").is_some())
            && declared.and_then(|n| usize::try_from(n).ok()) != Some(entries)
        {
            outcome.count_mismatches.push(T091 {
                field: "UserDataCount",
                declared,
                recovered: entries,
            });
        }
    }
    if let Some(data) = &mut outcome.data {
        let lip_sync_source_range = f527(document, moc, &outcome.report, data, T102::LipSync);
        data.metadata.lip_sync_source_qualified = lip_sync_source_range.is_some();
        data.metadata.lip_sync_source_range = if curve_counts_match {
            lip_sync_source_range
        } else {
            None
        };
        data.metadata.eye_blink_source_qualified = curve_counts_match
            && f527(document, moc, &outcome.report, data, T102::EyeBlink).is_some();
    }
    if let Some(data) = &mut outcome.data
        && f273(data)
    {
        if let Some(length) = data.duration_frames.checked_add(1) {
            data.metadata.model_track_duration = Some(length);
        } else {
            outcome
                .report
                .scene_rejection
                .get_or_insert(T105::Timeline(T108 {
                    field: T107::Duration,
                    code: T109::FrameOutOfRange,
                }));
            outcome.data = None;
        }
    }
    outcome
}

pub(crate) fn f527(
    document: &b6::T172,
    moc: &m3::T076,
    report: &T094,
    data: &T089,
    effect: T102,
) -> Option<(f64, f64)> {
    let (kind, effect_curve) = match effect {
        T102::EyeBlink => (T092::ModelEyeBlink, &data.model_eye_blink_curve),
        T102::LipSync => (T092::ModelLipSync, &data.model_lip_sync_curve),
    };
    let effect_curve = effect_curve.as_ref()?;
    let curve_qualified = |source_index: usize, points: &[m5::T129], min, max| {
        let constant = match effect {
            T102::EyeBlink => b4::f140(points),
            T102::LipSync => None,
        };
        document
            .f153(source_index)
            .then(|| {
                f526(
                    &document.json()["Curves"][source_index]["Segments"],
                    min,
                    max,
                    constant,
                )
            })
            .flatten()
    };
    let item = report
        .dispositions
        .iter()
        .find(|item| item.status == T095::Accepted(kind))?;
    let effect_range = curve_qualified(item.source_index, &effect_curve.points, 0.0, 1.0)?;
    let parameters = report
        .dispositions
        .iter()
        .filter(|item| item.status == T095::Accepted(T092::Parameter));
    for (item, curve) in parameters.zip(&data.parameter_curves) {
        if !effect_curve.parameter_ids.contains(&curve.parameter_id) {
            continue;
        }
        let index = moc
            .parameters
            .ids
            .iter()
            .position(|parameter| parameter == &curve.parameter_id)?;
        curve_qualified(
            item.source_index,
            &curve.points,
            f64::from(moc.parameters.min_values[index]),
            f64::from(moc.parameters.max_values[index]),
        )?;
    }
    Some(effect_range)
}

pub(crate) fn f526(
    segments: &serde_json::Value,
    min: f64,
    max: f64,
    constant: Option<f64>,
) -> Option<(f64, f64)> {
    let segments = segments.as_array()?;
    let mut interval = (f64::INFINITY, f64::NEG_INFINITY);
    let mut include = |index: usize| {
        let value = segments.get(index)?.as_f64()?;
        if !value.is_finite()
            || !(min..=max).contains(&value)
            || constant.is_some_and(|expected| value != expected)
        {
            return None;
        }
        interval.0 = interval.0.min(value);
        interval.1 = interval.1.max(value);
        Some(())
    };
    if segments.len() < 3 {
        return None;
    }
    include(1)?;
    let mut index = 2;
    while index < segments.len() {
        match segments[index].as_i64() {
            Some(0 | 2 | 3) if index + 2 < segments.len() => {
                include(index + 2)?;
                index += 3;
            }
            Some(1) if index + 6 < segments.len() => {
                include(index + 2)?;
                include(index + 4)?;
                include(index + 6)?;
                index += 7;
            }
            _ => return None,
        }
    }
    Some(interval)
}

pub(crate) fn f303(data: &T089) -> Option<usize> {
    if data.model_eye_blink_curve.is_some() || data.model_lip_sync_curve.is_some() {
        Some(3)
    } else if data.model_opacity_curve.is_some() || !data.part_opacity_curves.is_empty() {
        Some(2)
    } else if !data.parameter_curves.is_empty() {
        Some(3)
    } else {
        None
    }
}

pub(crate) fn f443(frame: i32, fps: f64, fraction_digits: usize) -> f32 {
    let seconds = f64::from(frame) / fps;
    format!("{seconds:.fraction_digits$}")
        .parse::<f64>()
        .expect("formatted seconds") as f32
}

pub(crate) fn f494(frame: i32, fps: f64, fraction_digits: usize) -> i32 {
    let seconds = f443(frame, fps, fraction_digits);
    f299(f64::from(seconds) * fps)
}

pub(crate) fn f302(data: &T089, source_seconds: f32) -> Option<T098> {
    let sdk_fps = data.fps as f32;
    if !(source_seconds.is_finite() && source_seconds > 0.0 && sdk_fps.is_finite() && sdk_fps > 0.0)
    {
        return None;
    }
    let fraction_digits = f303(data)?;
    let projected_seconds = f443(data.duration_frames, data.fps, fraction_digits);
    (projected_seconds != source_seconds).then_some(T098 {
        source_seconds,
        projected_seconds,
        fraction_digits,
    })
}

pub(crate) fn f697(path: &Path, outcome: &T090) {
    if !log::log_enabled!(log::Level::Warn) {
        return;
    }
    if let Some(data) = &outcome.data
        && !data.user_data.is_empty()
    {
        let superseded = outcome
            .user_data_analysis
            .dispositions
            .iter()
            .filter(|item| matches!(item.status, T115::Superseded { .. }))
            .count();
        if superseded != 0 {
            log::warn!(
                "Motion3 {}: superseded UserData entries on the same frame: {superseded}; see the source motion for the original callback sequence",
                path.display()
            );
        }
        if data
            .user_data
            .iter()
            .all(|e| (0..=data.duration_frames).contains(&e.frame))
        {
            let digits = f303(data).unwrap_or(3);
            let mut drift = data.user_data.iter().filter_map(|event| {
                let reimported = f494(event.frame, data.fps, digits);
                (reimported != event.frame).then_some((event.frame, reimported))
            });
            if let Some((from, to)) = drift.next() {
                log::warn!(
                    "Motion3 {}: retained UserData keys with a frame change in full-scene 5.3 keyed-field export/reimport: {} ({digits} fractional digits; first {from} -> {to}); CAN3 keys are unchanged",
                    path.display(),
                    1 + drift.count()
                );
            }
        }
    }
    if let Some(mismatch) = outcome.duration_mismatch {
        log::warn!(
            "Motion3 {} duration: source {} s, full-scene 5.3 keyed-field projection {} s ({} fractional digits); use the source Motion3 when exact playback duration is required",
            path.display(),
            mismatch.source_seconds,
            mismatch.projected_seconds,
            mismatch.fraction_digits
        );
    }
    if outcome.count_mismatches.is_empty() {
        return;
    }
    let differences = outcome
        .count_mismatches
        .iter()
        .map(|mismatch| {
            format!(
                "{} declared {}, array count {}",
                mismatch.field,
                mismatch
                    .declared
                    .map_or_else(|| "missing or not an exact i32".into(), |v| v.to_string()),
                mismatch.recovered
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    log::warn!(
        "Motion3 {} Meta counts disagree with source arrays: {differences}; project recovery does not establish equivalent SDK playback",
        path.display()
    );
}

pub(crate) fn f361(message: String) -> m0::T014 {
    m0::invalid_input(message)
}

pub(crate) fn f412(
    segments: &[serde_json::Value],
    fps: f64,
    duration_frames: i32,
    unit_interval: bool,
) -> Result<Vec<m5::T129>, T097> {
    if segments.len() < 2 {
        return Err(T097::InitialPointMissing);
    }
    if segments.len() == 2 {
        return Err(T097::InitialSegmentMissing);
    }
    let first_time = f373(segments, 0)?;
    if first_time < 0.0 {
        return Err(T097::NegativeTime { field_index: 0 });
    }
    if first_time != 0.0 {
        return Err(T097::FirstAnchorTimeNotZero);
    }
    let first_value = f373(segments, 1)?;
    f661(first_value, 1, unit_interval)?;
    let first_frame = f562(first_time, fps).ok_or(T097::NonNumericField { field_index: 0 })?;
    if first_frame > duration_frames {
        return Err(T097::FrameBeyondSceneDuration {
            mapped_frame: first_frame,
            duration_frames,
        });
    }
    let mut points = vec![m5::T129 {
        frame: first_frame,
        value: first_value,
        curve_type: m5::T031::Smooth,
        prev_handle: None,
        next_handle: None,
    }];

    let mut i = 2usize;
    let mut previous_time = first_time;
    let mut previous_frame = first_frame;
    let mut previous_time_field_index = 0usize;
    while i < segments.len() {
        let segment_type = segments
            .get(i)
            .and_then(|value| value.as_i64())
            .ok_or(T097::NonNumericField { field_index: i })?;
        let curve_type = f374(segment_type).ok_or(T097::UnknownSegmentType {
            field_index: i,
            segment_type,
        })?;
        if let Some(previous_point) = points.last_mut() {
            previous_point.curve_type = curve_type;
        }
        match segment_type {
            0 | 2 | 3 => {
                if i + 2 >= segments.len() {
                    return Err(T097::TruncatedSegmentPayload {
                        field_index: i,
                        segment_type,
                    });
                }
                let end_time_index = i + 1;
                let end_time = f373(segments, end_time_index)?;
                let end_value = f373(segments, i + 2)?;
                f661(end_value, i + 2, unit_interval)?;
                let end_frame = f660(
                    end_time,
                    end_time,
                    end_time_index,
                    previous_time,
                    previous_frame,
                    previous_time_field_index,
                    fps,
                    duration_frames,
                )?;
                points.push(m5::T129 {
                    frame: end_frame,
                    value: end_value,
                    curve_type: m5::T031::Smooth,
                    prev_handle: None,
                    next_handle: None,
                });
                previous_time = end_time;
                previous_frame = end_frame;
                previous_time_field_index = end_time_index;
                i += 3;
            }
            1 => {
                if i + 6 >= segments.len() {
                    return Err(T097::TruncatedSegmentPayload {
                        field_index: i,
                        segment_type,
                    });
                }
                let cp1_time_index = i + 1;
                let (cp1_time, cp1_frame) = f370(segments, cp1_time_index, fps)?;
                let cp1_value = f372(segments, i + 2)?;
                let cp2_time_index = i + 3;
                let (cp2_time, cp2_frame) = f370(segments, cp2_time_index, fps)?;
                let cp2_value = f372(segments, i + 4)?;
                let end_time_index = i + 5;
                let (end_time, mapped_end_time) = f371(segments, end_time_index)?;
                let end_value = f373(segments, i + 6)?;
                f661(cp1_value, i + 2, unit_interval)?;
                f661(cp2_value, i + 4, unit_interval)?;
                f661(end_value, i + 6, unit_interval)?;
                let end_frame = f660(
                    end_time,
                    mapped_end_time,
                    end_time_index,
                    previous_time,
                    previous_frame,
                    previous_time_field_index,
                    fps,
                    duration_frames,
                )?;
                for (handle_time, field_index) in
                    [(cp1_time, cp1_time_index), (cp2_time, cp2_time_index)]
                {
                    if handle_time < previous_time || handle_time > end_time {
                        return Err(T097::BezierHandleOutsideAnchorInterval { field_index });
                    }
                }

                if let Some(last) = points.last_mut() {
                    last.next_handle = Some(m5::T010 {
                        frame: cp1_frame,
                        value: cp1_value,
                    });
                }

                points.push(m5::T129 {
                    frame: end_frame,
                    value: end_value,
                    curve_type: m5::T031::Smooth,
                    prev_handle: Some(m5::T010 {
                        frame: cp2_frame,
                        value: cp2_value,
                    }),
                    next_handle: None,
                });
                previous_time = end_time;
                previous_frame = end_frame;
                previous_time_field_index = end_time_index;
                i += 7;
            }
            _ => unreachable!("segment type was validated above"),
        }
    }

    Ok(points)
}

pub(crate) fn f373(segments: &[serde_json::Value], field_index: usize) -> Result<f64, T097> {
    segments
        .get(field_index)
        .and_then(|value| value.as_f64())
        .filter(|value| value.is_finite())
        .ok_or(T097::NonNumericField { field_index })
}

pub(crate) fn f372(segments: &[serde_json::Value], field_index: usize) -> Result<f64, T097> {
    let Some(value) = segments.get(field_index).and_then(|value| value.as_f64()) else {
        return Err(T097::NonNumericField { field_index });
    };
    if !value.is_finite() {
        return Err(T097::BezierHandleNotFinite { field_index });
    }
    Ok(value)
}

pub(crate) fn f371(segments: &[serde_json::Value], field_index: usize) -> Result<(f64, f64), T097> {
    let Some(value) = segments.get(field_index).and_then(|value| value.as_f64()) else {
        return Err(T097::NonNumericField { field_index });
    };
    let quantized = value as f32;
    if !value.is_finite() || !quantized.is_finite() {
        return Err(T097::BezierTimeNotFinite { field_index });
    }
    Ok((value, f64::from(quantized)))
}

pub(crate) fn f370(
    segments: &[serde_json::Value],
    field_index: usize,
    fps: f64,
) -> Result<(f64, f64), T097> {
    let Some(value) = segments.get(field_index).and_then(|value| value.as_f64()) else {
        return Err(T097::NonNumericField { field_index });
    };
    let frame = value * fps;
    let quantized_frame = frame as f32;
    if !value.is_finite() || !frame.is_finite() || !quantized_frame.is_finite() {
        return Err(T097::BezierTimeNotFinite { field_index });
    }
    Ok((value, f64::from(quantized_frame)))
}

pub(crate) fn f661(value: f64, field_index: usize, unit_interval: bool) -> Result<(), T097> {
    if unit_interval && !(0.0..=1.0).contains(&value) {
        return Err(T097::OpacityValueOutOfRange { field_index });
    }
    if !(value as f32).is_finite() {
        return Err(T097::NonNumericField { field_index });
    }
    Ok(())
}

pub(crate) fn f660(
    source_time: f64,
    mapped_time: f64,
    field_index: usize,
    previous_time: f64,
    previous_frame: i32,
    previous_field_index: usize,
    fps: f64,
    duration_frames: i32,
) -> Result<i32, T097> {
    if source_time < 0.0 {
        return Err(T097::NegativeTime { field_index });
    }
    if source_time <= previous_time {
        return Err(T097::TimeMovedBackwards { field_index });
    }
    let mapped_frame = f562(mapped_time, fps).ok_or(T097::NonNumericField { field_index })?;
    if mapped_frame == previous_frame {
        return Err(T097::MappedAnchorFrameCollision {
            previous_field_index,
            field_index,
            mapped_frame,
        });
    }
    if mapped_frame < previous_frame {
        return Err(T097::MappedAnchorFrameMovedBackwards {
            previous_field_index,
            field_index,
            previous_frame,
            mapped_frame,
        });
    }
    if mapped_frame > duration_frames {
        return Err(T097::FrameBeyondSceneDuration {
            mapped_frame,
            duration_frames,
        });
    }
    Ok(mapped_frame)
}

pub(crate) fn f374(segment_type: i64) -> Option<m5::T031> {
    match segment_type {
        0 => Some(m5::T031::Linear),
        1 => Some(m5::T031::Bezier),
        2 => Some(m5::T031::Step),
        3 => Some(m5::T031::InverseStep),
        _ => None,
    }
}

pub(crate) fn f562(seconds: f64, fps: f64) -> Option<i32> {
    if !seconds.is_finite() || !fps.is_finite() || fps <= 0.0 {
        return None;
    }
    let frame_f = (seconds * fps).round();
    (frame_f.is_finite() && frame_f >= 0.0 && frame_f <= f64::from(i32::MAX))
        .then_some(frame_f as i32)
}

pub(crate) fn f322(proj: &T147, options: T104<'_>) -> HashMap<String, f32> {
    if options.disabled {
        return HashMap::new();
    }

    let Some(model3_json) = proj.model3_json.as_ref() else {
        log::warn!(
            "{}: --parameter-defaults idle0 requires model3.json",
            proj.name
        );
        return HashMap::new();
    };
    let Some(motion_file) = f508(proj, model3_json, options.explicit_motion_file) else {
        log::warn!(
            "{}: no motion file found for parameter restoration",
            proj.name
        );
        return HashMap::new();
    };

    match f480(&motion_file) {
        Ok(document) => f476(document.json()),
        Err(error) => {
            log::warn!("{error}");
            HashMap::new()
        }
    }
}

pub(crate) fn f323(proj: &T147, options: T104<'_>, documents: &T173) -> HashMap<String, f32> {
    if options.disabled {
        return HashMap::new();
    }

    let Some(model3_json) = proj.model3_json.as_ref() else {
        log::warn!(
            "{}: --parameter-defaults idle0 requires model3.json",
            proj.name
        );
        return HashMap::new();
    };
    let Some(motion_file) = f508(proj, model3_json, options.explicit_motion_file) else {
        log::warn!(
            "{}: no motion file found for parameter restoration",
            proj.name
        );
        return HashMap::new();
    };
    let Ok(cache_key) = f545(&motion_file) else {
        log::warn!(
            "{}: failed to resolve motion identity for parameter restoration: {}",
            proj.name,
            motion_file.display()
        );
        return HashMap::new();
    };
    match documents.get(&cache_key) {
        Some(Ok(motion_json)) => f476(motion_json.json()),
        Some(Err(error)) => {
            log::warn!("{error}");
            HashMap::new()
        }
        None => {
            log::warn!(
                "{}: parameter restoration motion was not present in the runtime motion cache: {}",
                proj.name,
                motion_file.display()
            );
            HashMap::new()
        }
    }
}

pub(crate) fn f508(
    proj: &T147,
    model3_json: &serde_json::Value,
    explicit_motion_file: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(selection) = proj.selected_motions.first() {
        return Some(selection.motion_path.clone());
    }

    if let Some(path) = explicit_motion_file {
        return f507(proj, path.to_string_lossy().as_ref());
    }

    let motions = f129(model3_json);
    f565(&motions).and_then(|rel| f506(proj, rel))
}

pub(crate) fn f129(model3_json: &serde_json::Value) -> Vec<String> {
    f426(model3_json)
        .sources
        .into_iter()
        .map(|source| source.motion_ref)
        .collect()
}

pub(crate) fn f426(model3_json: &serde_json::Value) -> T197 {
    use b5::{T189, T190};

    let Some(motions) = model3_json
        .get("FileReferences")
        .and_then(|refs| refs.get("Motions"))
        .and_then(|motions| motions.as_object())
    else {
        return T197 {
            occurrences: Vec::new(),
            sources: Vec::new(),
        };
    };

    let mut groups = motions.iter().collect::<Vec<_>>();
    groups.sort_by(|left, right| left.0.cmp(right.0));

    let mut occurrences = Vec::new();
    let mut sources = BTreeMap::<String, Vec<T082>>::new();
    for (group, entries) in groups {
        let Some(entries) = entries.as_array() else {
            continue;
        };
        for (entry_index, entry) in entries.iter().enumerate() {
            let raw_ref = entry
                .as_object()
                .and_then(|entry| entry.get("File"))
                .and_then(|file| file.as_str())
                .map(str::to_string);
            let (normalized_ref, reason) = match raw_ref.as_deref() {
                Some(raw_ref) => match f550(raw_ref).and_then(|value| f389(&value).ok()) {
                    Some(normalized_ref) => (Some(normalized_ref), None),
                    None => (None, Some(T189::without_details(T190::MotionRefUnsafe))),
                },
                None => (None, Some(T189::without_details(T190::MotionRefMalformed))),
            };
            let occurrence = T082 {
                group: group.clone(),
                entry_index,
                raw_ref,
                normalized_ref: normalized_ref.clone(),
                reason,
            };
            if let Some(normalized_ref) = normalized_ref {
                sources
                    .entry(normalized_ref)
                    .or_default()
                    .push(occurrence.clone());
            }
            occurrences.push(occurrence);
        }
    }

    T197 {
        occurrences,
        sources: sources
            .into_iter()
            .map(|(motion_ref, occurrences)| T196 {
                motion_ref,
                occurrences,
            })
            .collect(),
    }
}

pub(crate) fn f368(motion_ref: &str) -> Option<PathBuf> {
    let motion_path = Path::new(motion_ref);
    let file_name = motion_path.file_name()?.to_str()?;
    let can3_file_name = format!("{}.can3", f358(file_name)?);

    let mut out = PathBuf::from("can3");
    if let Some(parent) = motion_path.parent() {
        for component in parent.components() {
            match component {
                std::path::Component::Normal(part) => out.push(part),
                std::path::Component::CurDir => {}
                _ => return None,
            }
        }
    }
    out.push(can3_file_name);
    Some(out)
}

pub(crate) fn f428(proj: &T147, model3_json: &serde_json::Value) -> Vec<T168> {
    let mut targets = Vec::new();
    let mut scene_name_counts: HashMap<String, usize> = HashMap::new();

    for motion_ref in f129(model3_json) {
        let Some(scene_name) = f369(&motion_ref) else {
            log::warn!(
                "{}: skipped runtime motion CAN3 for {} because the motion ref is not a relative .motion3.json path",
                proj.name,
                motion_ref
            );
            continue;
        };
        let unique_scene_name = f631(scene_name, &mut scene_name_counts);
        let Some(motion_path) = f506(proj, &motion_ref) else {
            log::warn!(
                "{}: skipped runtime motion CAN3 for {} because the motion file could not be resolved",
                proj.name,
                motion_ref
            );
            continue;
        };
        targets.push(T168 {
            motion_ref,
            motion_path,
            scene_name: unique_scene_name,
        });
    }

    targets
}

pub(crate) fn f530(proj: &T147) -> PathBuf {
    PathBuf::from("can3").join(format!("{}.can3", proj.name))
}

pub(crate) fn f369(motion_ref: &str) -> Option<String> {
    if motion_ref.contains("..") {
        return None;
    }
    let normalized = motion_ref.replace('\\', "/");
    let rel = Path::new(&normalized);
    if rel.is_absolute() {
        return None;
    }
    for component in rel.components() {
        match component {
            std::path::Component::Normal(_) | std::path::Component::CurDir => {}
            _ => return None,
        }
    }
    let file_name = rel.file_name()?.to_str()?;
    let stem = f358(file_name)?;
    (!stem.is_empty()).then(|| stem.to_string())
}

pub(crate) fn f631(scene_name: String, counts: &mut HashMap<String, usize>) -> String {
    let trimmed = scene_name.trim_matches([' ', '\t', '\r', '\n']);
    let scene_name = if trimmed.is_empty() {
        "motion".to_owned()
    } else if trimmed.len() != scene_name.len() {
        trimmed.to_owned()
    } else {
        scene_name
    };
    let Some(&last) = counts.get(&scene_name) else {
        counts.insert(scene_name.clone(), 1);
        return scene_name;
    };
    let mut suffix = last;
    loop {
        suffix += 1;
        let candidate = format!("{scene_name}_{suffix}");
        if !counts.contains_key(&candidate) {
            counts.insert(scene_name, suffix);
            counts.insert(candidate.clone(), 1);
            return candidate;
        }
    }
}

pub(crate) fn f565(motions: &[String]) -> Option<&str> {
    motions
        .iter()
        .find(|rel| {
            rel.rsplit(['/', '\\'])
                .next()
                .unwrap_or(rel)
                .to_ascii_lowercase()
                .contains("idle")
        })
        .or_else(|| motions.first())
        .map(|rel| rel.as_str())
}

pub(crate) fn f506(proj: &T147, relative: &str) -> Option<PathBuf> {
    if let Some(manifest) = &proj.model3_json_path {
        let path = manifest.parent()?.join(relative);
        return path.exists().then_some(path);
    }
    f507(proj, relative)
}

pub(crate) fn f507(proj: &T147, rel_or_path: &str) -> Option<PathBuf> {
    if let Some((_, path)) = proj
        .extra_files
        .iter()
        .find(|(extra_rel, _)| extra_rel == rel_or_path)
    {
        return Some(path.clone());
    }

    let raw_path = Path::new(rel_or_path);
    if raw_path.is_absolute() && raw_path.exists() {
        return Some(raw_path.to_path_buf());
    }

    let fallback = proj
        .moc3_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(rel_or_path);
    fallback.exists().then_some(fallback)
}

pub(crate) fn f476(motion_json: &serde_json::Value) -> HashMap<String, f32> {
    let mut out = HashMap::new();
    let Some(curves) = motion_json.get("Curves").and_then(|value| value.as_array()) else {
        return out;
    };

    for curve in curves {
        if curve.get("Target").and_then(|value| value.as_str()) != Some("Parameter") {
            continue;
        }
        let Some(id) = curve.get("Id").and_then(|value| value.as_str()) else {
            continue;
        };
        let Some(segments) = curve.get("Segments").and_then(|value| value.as_array()) else {
            continue;
        };
        let Some(first_time) = segments.first().and_then(|value| value.as_f64()) else {
            continue;
        };
        if first_time.abs() > 1.0e-4 {
            continue;
        }
        let Some(first_value) = segments.get(1).and_then(|value| value.as_f64()) else {
            continue;
        };
        let default = first_value as f32;
        if default.is_finite() {
            out.insert(id.to_string(), default);
        }
    }

    out
}
