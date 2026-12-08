use super::p1::{Allocation, BuildResult};
use super::*;

pub(super) fn build(
    heap: &impl Allocation,
    options: &T118,
    model_track_duration: impl Fn(i32) -> BuildResult<i32>,
) -> BuildResult<T036> {
    heap.scope(0, || {
        Ok({
            let ids = T061::new(heap)?;
            let cmo3_path = f103(heap, &options.cmo3_path, &options.output_path)?;
            let mut link_parts = Path::new(&cmo3_path).components();
            let animation_file = if options.cmo3_path.is_absolute()
                && options.output_path.is_absolute()
                && matches!(
                    link_parts.next(),
                    Some(Component::ParentDir | Component::Normal(_))
                )
                && link_parts.next().is_some()
                && let Some(f314) = options.output_path.file_name().and_then(|s| s.to_str())
            {
                Value::FileText(heap.string(f314)?)
            } else {
                Value::Null
            };
            let target_version_variant = f611(options.target_version);
            let canvas_width = options.canvas_width;
            let canvas_height = options.canvas_height;
            let canvas_center_x = options.canvas_width as f32 / 2.0;
            let canvas_center_y = options.canvas_height as f32 / 2.0;
            let model_name = options
                .cmo3_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("model");
            let has_form_animation = options
                .scenes
                .iter()
                .any(|scene| scene.form_animation.is_some());
            let has_lip_sync = options
                .scenes
                .iter()
                .any(|scene| scene.model_lip_sync_curve.is_some());

            let scene_ids = heap.collect(
                (0..options.scenes.len()).map(|index| heap.scope(0, || T211::new(heap, index))),
            )?;
            let scene_refs =
                heap.collect(scene_ids.iter().map(|ids| {
                    heap.scope(0, || sref(heap, "CSceneSource", &ids.scene_shared_id))
                }))?;
            let current_scene = sref(
                heap,
                "CSceneSource",
                scene_ids
                    .first()
                    .map_or(ID_SCENE, |ids| &ids.scene_shared_id),
            )?;

            let animation = shared(
                heap,
                K045,
                obj(
                    heap,
                    "CAnimation",
                    heap.array([
                        fld(
                            heap,
                            "name",
                            Value::String(heap.string(&options.animation_name)?),
                        )?,
                        fld(heap, "file", animation_file)?,
                        fld(heap, "_scenes", Value::List(scene_refs))?,
                        fld(heap, "currentScene", current_scene)?,
                        fld(
                            heap,
                            "resourceManager",
                            sref(heap, "CResourceManager", K047)?,
                        )?,
                        fld(
                            heap,
                            "editorEdition",
                            obj(heap, "EditorEdition", Vec::new())?,
                        )?,
                        fld(
                            heap,
                            "sceneBlendingSettings",
                            obj(
                                heap,
                                "CSceneBlendingSettingsSource",
                                heap.array([fld(
                                    heap,
                                    "guid",
                                    guid(
                                        heap,
                                        "CSceneBlendingSettingsGuid",
                                        &ids.scene_blending_guid,
                                        "minimal scene blending",
                                    )?,
                                )?])?,
                            )?,
                        )?,
                        fld(heap, "hideAbsolutePathIfLinkError", Value::Bool(false))?,
                        fld(
                            heap,
                            "targetVersion",
                            f201(heap, "Animation", target_version_variant)?,
                        )?,
                        fld(heap, "isSmoothCurveLegacyMode", Value::Bool(false))?,
                    ])?,
                )?,
            )?;

            let resource_manager = shared(
                heap,
                K047,
                obj(
                    heap,
                    "CResourceManager",
                    heap.array([
                        fld(heap, "rootGroup", f512(heap, &ids)?)?,
                        fld(
                            heap,
                            "_resourceRefList",
                            Value::List(heap.array([sref(heap, "CResourceData", K046)?])?),
                        )?,
                        fld(
                            heap,
                            "resourceGuidMap",
                            Value::Map(heap.array([(
                                guid(
                                    heap,
                                    "CResourceGuid",
                                    &ids.resource_guid,
                                    "minimal model resource",
                                )?,
                                sref(heap, "CResourceData", K046)?,
                            )])?),
                        )?,
                        fld(heap, "_resourceGroupList", Value::List(Vec::new()))?,
                        fld(heap, "resourceGroupGuidMap", Value::Map(Vec::new()))?,
                        fld(
                            heap,
                            "_sceneSource",
                            sref(heap, "CSceneSource", &scene_ids[0].scene_shared_id)?,
                        )?,
                    ])?,
                )?,
            )?;

            let mut shared_objects = heap.array([heap.clone_shared(&animation)?])?;
            for (scene, scene_ids) in options.scenes.iter().zip(scene_ids.iter()) {
                heap.append(
                    &mut shared_objects,
                    f087(
                        heap,
                        T210 {
                            options: scene,
                            model_track_duration: model_track_duration(scene.duration_frames)?,
                            parameter_group_guid: scene
                                .parameter_group_guid
                                .as_deref()
                                .or(options.parameter_group_guid.as_deref()),
                            ids: scene_ids,
                            global_ids: &ids,
                            target_version_variant,
                            canvas_width,
                            canvas_height,
                            canvas_center_x,
                            canvas_center_y,
                            model_name,
                        },
                    )?,
                )?;
            }
            heap.push(&mut shared_objects, resource_manager)?;
            heap.push(
                &mut shared_objects,
                shared(heap, K046, f511(heap, &ids, &cmo3_path, model_name)?)?,
            )?;

            let mut versions = heap.array([
                (heap.string("CAnimation")?, 4),
                (heap.string("CSceneSource")?, 3),
                (heap.string("CMvEffect_EyeBlink")?, 1),
                (heap.string("CMvEffect_VisualDefault")?, 1),
                (heap.string("CMvMovieInfo")?, 3),
                (heap.string("CMvParameter_Group")?, 1),
                (heap.string("CBezierCtrlPt")?, 2),
            ])?;
            if has_lip_sync {
                let eye_blink_index = versions
                    .iter()
                    .position(|(class, _)| class == "CMvEffect_EyeBlink")
                    .expect("CMvEffect_EyeBlink version must exist")
                    + 1;
                heap.insert(
                    &mut versions,
                    eye_blink_index,
                    (heap.string("CMvEffect_LipSync")?, 1),
                )?;
            }
            if has_form_animation {
                let movie_info_index = versions
                    .iter()
                    .position(|(class, _)| class == "CMvMovieInfo")
                    .expect("CMvMovieInfo version must exist");
                heap.insert(
                    &mut versions,
                    movie_info_index,
                    (heap.string("CFloatColor")?, 1),
                )?;
                heap.push(&mut versions, (heap.string("FramePosAndForm")?, 1))?;
            }

            T036 {
                versions,
                imports: import_list(heap, has_form_animation, has_lip_sync)?,
                file_format_version: heap.string("401000005")?,
                shared: shared_objects,
                main: Value::SharedRef(heap.boxed(animation)?),
            }
        })
    })
}

struct T210<'a> {
    options: &'a T016,
    model_track_duration: i32,
    parameter_group_guid: Option<&'a str>,
    ids: &'a T211,
    global_ids: &'a T061,
    target_version_variant: &'a str,
    canvas_width: i32,
    canvas_height: i32,
    canvas_center_x: f32,
    canvas_center_y: f32,
    model_name: &'a str,
}

fn f087(heap: &impl Allocation, context: T210<'_>) -> BuildResult<Vec<T216>> {
    heap.scope(0, || {
        Ok({
            let T210 {
                options,
                model_track_duration,
                parameter_group_guid,
                ids,
                global_ids,
                target_version_variant,
                canvas_width,
                canvas_height,
                canvas_center_x,
                canvas_center_y,
                model_name,
            } = context;
            let form_track_ids = options
                .form_animation
                .as_ref()
                .map(|animation| {
                    heap.scope(0, || {
                        heap.collect(animation.tracks.iter().enumerate().map(
                            |(track_index, track)| {
                                heap.scope(0, || {
                                    ids.form_track_ids(heap, track_index, track.frames.len())
                                })
                            },
                        ))
                    })
                })
                .transpose()?
                .unwrap_or_default();
            let scene_obj = shared(
                heap,
                &ids.scene_shared_id,
                obj(
                    heap,
                    "CSceneSource",
                    heap.array([
                        fld(
                            heap,
                            "sceneName",
                            Value::String(heap.string(&options.scene_name)?),
                        )?,
                        fld(heap, "canvas", canvas(heap, canvas_width, canvas_height)?)?,
                        fld(
                            heap,
                            "guid",
                            guid(heap, "CSceneGuid", &ids.scene_guid, "generated scene")?,
                        )?,
                        fld(heap, "tag", Value::String(String::new()))?,
                        fld(
                            heap,
                            "trackSourceSet",
                            obj(
                                heap,
                                "CTrackSourceSet",
                                heap.array([fld(
                                    heap,
                                    "_sources",
                                    Value::List(heap.array([
                                        sref(
                                            heap,
                                            "CMvTrack_Group_Source",
                                            &ids.root_track_shared_id,
                                        )?,
                                        sref(
                                            heap,
                                            "CMvTrack_Live2DModel_Source",
                                            &ids.model_track_shared_id,
                                        )?,
                                    ])?),
                                )?])?,
                            )?,
                        )?,
                        fld(
                            heap,
                            "rootTrack",
                            sref(heap, "CMvTrack_Group_Source", &ids.root_track_shared_id)?,
                        )?,
                        fld(
                            heap,
                            "movieInfo",
                            movie_info(heap, options, canvas_width, canvas_height)?,
                        )?,
                        fld(heap, "_animation", sref(heap, "CAnimation", K045)?)?,
                        fld(heap, "marker", Value::Map(Vec::new()))?,
                        fld(
                            heap,
                            "defaultParameterCurveType",
                            f201(heap, "CCurveType", "SMOOTH")?,
                        )?,
                        fld(
                            heap,
                            "defaultPartCurveType",
                            f201(heap, "CCurveType", "STEP")?,
                        )?,
                        fld(heap, "fixAspect", Value::Bool(true))?,
                        fld(
                            heap,
                            "targetVersion",
                            f201(heap, "Animation", target_version_variant)?,
                        )?,
                        fld(heap, "lockMarker", Value::Bool(false))?,
                        fld(heap, "onionSkinMarker", Value::List(Vec::new()))?,
                        fld(heap, "lockOnionSkinMarker", Value::Bool(false))?,
                        fld(heap, "exportMotionFile", Value::Bool(true))?,
                        fld(
                            heap,
                            "parameterBookmarkCarrierTrackSet",
                            obj(
                                heap,
                                "ParameterBookmarkLabelCarrierTrackSet",
                                heap.array([
                                    fld(
                                        heap,
                                        "_owner",
                                        sref(heap, "CSceneSource", &ids.scene_shared_id)?,
                                    )?,
                                    fld(heap, "_trackSortInfo", Value::List(Vec::new()))?,
                                ])?,
                            )?,
                        )?,
                        fld(heap, "loopMotionEditAssist", Value::Bool(false))?,
                    ])?,
                )?,
            )?;

            let root_track = shared(
                heap,
                &ids.root_track_shared_id,
                obj(
                    heap,
                    "CMvTrack_Group_Source",
                    heap.array([
                        fld(
                            heap,
                            "super",
                            obj(
                                heap,
                                "ICMvTrack_Source",
                                f589(
                                    heap,
                                    T218 {
                                        name: "Root",
                                        guid_value: &ids.root_track_guid,
                                        parent_guid: None,
                                        duration: options.duration_frames,
                                        visual_effect: Value::Null,
                                        effect_manager: f191(heap)?,
                                        user_data: &[],
                                        is_visual_track: false,
                                        scene_shared_id: &ids.scene_shared_id,
                                    },
                                )?,
                            )?,
                        )?,
                        fld(
                            heap,
                            "_childTrackGuids",
                            Value::List(heap.array([guid(
                                heap,
                                "CTrackGuid",
                                &ids.model_track_guid,
                                "generated model track",
                            )?])?),
                        )?,
                        fld(
                            heap,
                            "bounds",
                            rect(heap, 0.0, 0.0, canvas_width as f32, canvas_height as f32)?,
                        )?,
                    ])?,
                )?,
            )?;

            let key_param_effect = sref(
                heap,
                "CMvEffect_Live2DParameter",
                &ids.parameter_effect_shared_id,
            )?;
            let visual_effect = sref(
                heap,
                "CMvEffect_VisualDefault",
                &ids.visual_effect_shared_id,
            )?;
            let parts_visible_effect = sref(
                heap,
                "CMvEffect_Live2DPartsVisible",
                &ids.parts_visible_effect_shared_id,
            )?;
            let eye_blink_effect = options
                .model_eye_blink_curve
                .as_ref()
                .map(|_| {
                    heap.scope(0, || {
                        sref(heap, "CMvEffect_EyeBlink", &ids.eye_blink_effect_shared_id)
                    })
                })
                .transpose()?;
            let lip_sync_effect = options
                .model_lip_sync_curve
                .as_ref()
                .map(|_| {
                    heap.scope(0, || {
                        sref(heap, "CMvEffect_LipSync", &ids.lip_sync_effect_shared_id)
                    })
                })
                .transpose()?;
            let mut effect_list = heap.array([
                heap.clone_value(&key_param_effect)?,
                heap.clone_value(&parts_visible_effect)?,
                heap.clone_value(&visual_effect)?,
            ])?;
            if let Some(effect) = eye_blink_effect
                .as_ref()
                .map(|value| heap.scope(0, || heap.clone_value(value)))
                .transpose()?
            {
                heap.push(&mut effect_list, effect)?;
            }
            if let Some(effect) = lip_sync_effect
                .as_ref()
                .map(|value| heap.scope(0, || heap.clone_value(value)))
                .transpose()?
            {
                heap.push(&mut effect_list, effect)?;
            }
            let model_effect_manager = obj(
                heap,
                "CMvEffectManager",
                heap.array([fld(heap, "effectList", f183(heap, effect_list)?)?])?,
            )?;
            let model_track_obj = shared(
                heap,
                &ids.model_track_shared_id,
                obj(
                    heap,
                    "CMvTrack_Live2DModel_Source",
                    heap.array([
                        fld(
                            heap,
                            "super",
                            obj(
                                heap,
                                "ICMvTrack_Linked",
                                heap.array([
                                    fld(
                                        heap,
                                        "super",
                                        obj(
                                            heap,
                                            "ICMvTrack_Source",
                                            f589(
                                                heap,
                                                T218 {
                                                    name: model_name,
                                                    guid_value: &ids.model_track_guid,
                                                    parent_guid: Some(&ids.root_track_guid),
                                                    duration: model_track_duration,
                                                    visual_effect,
                                                    effect_manager: model_effect_manager,
                                                    user_data: &options.user_data,
                                                    is_visual_track: false,
                                                    scene_shared_id: &ids.scene_shared_id,
                                                },
                                            )?,
                                        )?,
                                    )?,
                                    fld(
                                        heap,
                                        "_resourceGuid",
                                        guid(
                                            heap,
                                            "CResourceGuid",
                                            &global_ids.resource_guid,
                                            "generated model resource",
                                        )?,
                                    )?,
                                ])?,
                            )?,
                        )?,
                        fld(heap, "keyParamEffect", key_param_effect)?,
                        fld(heap, "partsVisibleEffect", parts_visible_effect)?,
                        fld(
                            heap,
                            "lipSyncEffect",
                            lip_sync_effect.unwrap_or(Value::Null),
                        )?,
                        fld(
                            heap,
                            "eyeBlinkEffect",
                            eye_blink_effect.unwrap_or(Value::Null),
                        )?,
                        fld(
                            heap,
                            "formEditEffect",
                            options
                                .form_animation
                                .as_ref()
                                .map(|animation| {
                                    heap.scope(0, || f242(heap, animation, ids, &form_track_ids))
                                })
                                .transpose()?
                                .unwrap_or(Value::Null),
                        )?,
                        fld(
                            heap,
                            "formAnimationSet",
                            options
                                .form_animation
                                .as_ref()
                                .map(|animation| {
                                    heap.scope(0, || f240(heap, animation, ids, &form_track_ids))
                                })
                                .unwrap_or_else(|| f193(heap, ids))?,
                        )?,
                        fld(
                            heap,
                            "bounds",
                            rect(heap, 0.0, 0.0, canvas_width as f32, canvas_height as f32)?,
                        )?,
                        fld(
                            heap,
                            "parameterBookmarkLabelSet",
                            obj(
                                heap,
                                "ParameterBookmarkLabelSet",
                                heap.array([fld(heap, "labelSet", Value::Set(Vec::new()))?])?,
                            )?,
                        )?,
                    ])?,
                )?,
            )?;

            heap.collect(
                heap.array([
                    scene_obj,
                    root_track,
                    f693(
                        heap,
                        &ids.attr_xy_shared_id,
                        "xy",
                        "Coordinate",
                        canvas_center_x,
                        canvas_center_y,
                        ids,
                    )?,
                    f694(
                        heap,
                        &ids.attr_scale_x_shared_id,
                        "scalex",
                        "Scale X",
                        f696(heap, 100.0, &ids.attr_scale_x_shared_id)?,
                        ids,
                    )?,
                    f694(
                        heap,
                        &ids.attr_scale_y_shared_id,
                        "scaley",
                        "Scale Y",
                        f696(heap, 100.0, &ids.attr_scale_y_shared_id)?,
                        ids,
                    )?,
                    f694(
                        heap,
                        &ids.attr_rotate_shared_id,
                        "rotate",
                        "Rotate",
                        f696(heap, 0.0, &ids.attr_rotate_shared_id)?,
                        ids,
                    )?,
                    f694(
                        heap,
                        &ids.attr_shear_shared_id,
                        "shear",
                        "Shear",
                        f696(heap, 0.0, &ids.attr_shear_shared_id)?,
                        ids,
                    )?,
                    f693(
                        heap,
                        &ids.attr_anchor_shared_id,
                        "anchor",
                        "Anchor",
                        canvas_center_x,
                        canvas_center_y,
                        ids,
                    )?,
                    f694(
                        heap,
                        &ids.attr_opacity_shared_id,
                        "opacity",
                        "Opacity",
                        f349(
                            heap,
                            options.model_opacity_curve.as_ref(),
                            1.0,
                            &ids.attr_opacity_shared_id,
                        )?,
                        ids,
                    )?,
                    f692(
                        heap,
                        &ids.attr_frame_step_shared_id,
                        "frameStep",
                        "Frame Step",
                        1,
                        0,
                        100,
                        ids,
                    )?,
                    f694(
                        heap,
                        &ids.attr_art_path_width_shared_id,
                        "artPathWidth",
                        "Art Path Width",
                        f696(heap, 100.0, &ids.attr_art_path_width_shared_id)?,
                        ids,
                    )?,
                    shared(heap, &ids.visual_effect_shared_id, f695(heap, ids)?)?,
                    shared(
                        heap,
                        &ids.parts_visible_effect_shared_id,
                        f320(heap, options, ids)?,
                    )?,
                    shared(
                        heap,
                        &ids.parameter_effect_shared_id,
                        f319(heap, options, ids, parameter_group_guid)?,
                    )?,
                    model_track_obj,
                ])?
                .into_iter()
                .chain(f411(heap, options, ids)?)
                .chain(f418(heap, options, ids)?)
                .chain(f218(heap, options, ids)?)
                .chain(f318(heap, options, ids)?)
                .chain(f241(heap, options, ids, &form_track_ids)?)
                .map(Ok),
            )?
        })
    })
}

mod s0;
mod s1;
mod s2;
mod s3;
mod s4;

use s0::*;
use s1::*;
use s2::*;
use s3::*;
use s4::*;
