use super::*;

pub(super) struct T218<'a> {
    pub(super) name: &'a str,
    pub(super) guid_value: &'a str,
    pub(super) parent_guid: Option<&'a str>,
    pub(super) duration: i32,
    pub(super) visual_effect: Value,
    pub(super) effect_manager: Value,
    pub(super) user_data: &'a [T111],
    pub(super) is_visual_track: bool,
    pub(super) scene_shared_id: &'a str,
}

pub(super) fn f589(heap: &impl Allocation, fields: T218<'_>) -> BuildResult<Vec<T044>> {
    heap.scope(fields.payload(), move || {
        Ok({
            let T218 {
                name,
                guid_value,
                parent_guid,
                duration,
                visual_effect,
                effect_manager,
                user_data,
                is_visual_track,
                scene_shared_id,
            } = fields;
            heap.array([
                fld(heap, "name", Value::String(heap.string(name)?))?,
                fld(heap, "isUserRenamed", Value::Bool(false))?,
                fld(heap, "guid", guid(heap, "CTrackGuid", guid_value, name)?)?,
                fld(heap, "start", Value::Int(0))?,
                fld(heap, "internalOffset", Value::Int(0))?,
                fld(heap, "duration", Value::Int(duration.max(1)))?,
                fld(heap, "editable", Value::Bool(true))?,
                fld(heap, "visible", Value::Bool(true))?,
                fld(heap, "mute", Value::Bool(false))?,
                fld(heap, "isGuide", Value::Bool(false))?,
                fld(heap, "isRepeat", Value::Bool(false))?,
                fld(heap, "soloSwitch", Value::Bool(false))?,
                fld(heap, "visualEffect", visual_effect)?,
                fld(heap, "soundEffect", Value::Null)?,
                fld(heap, "effectManager", effect_manager)?,
                fld(
                    heap,
                    "parentGuid",
                    parent_guid
                        .map(|g| heap.scope(0, || guid(heap, "CTrackGuid", g, "parent track")))
                        .transpose()?
                        .unwrap_or(Value::Null),
                )?,
                fld(
                    heap,
                    "_sceneSource",
                    sref(heap, "CSceneSource", scene_shared_id)?,
                )?,
                fld(heap, "userData", f377(heap, user_data)?)?,
                fld(heap, "isVisualTrack", Value::Bool(is_visual_track))?,
                fld(heap, "isSoundTrack", Value::Bool(false))?,
            ])?
        })
    })
}

pub(super) fn f377(heap: &impl Allocation, user_data: &[T111]) -> BuildResult<Value> {
    heap.scope(0, || {
        let mut indices = heap.capacity(user_data.len())?;
        indices.extend(0..user_data.len());

        indices.sort_unstable_by_key(|&i| (user_data[i].frame, std::cmp::Reverse(i)));
        indices.dedup_by_key(|i| user_data[*i].frame);
        Ok(Value::Map(heap.collect(indices.iter().map(|&i| {
            let entry = &user_data[i];
            heap.scope(0, || {
                Ok((
                    Value::Int(entry.frame),
                    Value::String(heap.string(&entry.value)?),
                ))
            })
        }))?))
    })
}

pub(super) fn f512(heap: &impl Allocation, ids: &T061) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "CResourceGroup",
            heap.array([
                fld(
                    heap,
                    "super",
                    obj(
                        heap,
                        "ACResourceEntry",
                        heap.array([
                            fld(heap, "parentGuid", Value::Null)?,
                            fld(
                                heap,
                                "_resourceManager",
                                sref(heap, "CResourceManager", K047)?,
                            )?,
                        ])?,
                    )?,
                )?,
                fld(
                    heap,
                    "guid",
                    guid(heap, "CResourceGroupGuid", K095, "root resource group")?,
                )?,
                fld(
                    heap,
                    "_childGuids",
                    Value::List(heap.array([guid(
                        heap,
                        "CResourceGuid",
                        &ids.resource_guid,
                        "minimal model resource",
                    )?])?),
                )?,
                fld(heap, "name", Value::String(heap.string("Resources")?))?,
            ])?,
        )
    })
}

pub(super) fn f511(
    heap: &impl Allocation,
    ids: &T061,
    cmo3_path: &str,
    model_name: &str,
) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "CResourceData",
            heap.array([
                fld(
                    heap,
                    "super",
                    obj(
                        heap,
                        "ACResourceEntry",
                        heap.array([
                            fld(
                                heap,
                                "parentGuid",
                                guid(heap, "CResourceGroupGuid", K095, "root resource group")?,
                            )?,
                            fld(
                                heap,
                                "_resourceManager",
                                sref(heap, "CResourceManager", K047)?,
                            )?,
                        ])?,
                    )?,
                )?,
                fld(heap, "customName", Value::Null)?,
                fld(
                    heap,
                    "resourceRef",
                    obj(
                        heap,
                        "CResource_Linked_Model",
                        heap.array([fld(
                            heap,
                            "super",
                            obj(
                                heap,
                                "ACResource_File",
                                heap.array([
                                    fld(heap, "srcFile", Value::FileText(heap.string(cmo3_path)?))?,
                                    fld(
                                        heap,
                                        "guid",
                                        guid(
                                            heap,
                                            "CResourceGuid",
                                            &ids.resource_guid,
                                            "minimal model resource",
                                        )?,
                                    )?,
                                    fld(heap, "name", Value::String(heap.string(model_name)?))?,
                                ])?,
                            )?,
                        )?])?,
                    )?,
                )?,
            ])?,
        )
    })
}

pub(super) fn movie_info(
    heap: &impl Allocation,
    options: &T016,
    canvas_width: i32,
    canvas_height: i32,
) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "CMvMovieInfo",
            heap.array([
                fld(heap, "width", Value::Int(canvas_width))?,
                fld(heap, "height", Value::Int(canvas_height))?,
                fld(heap, "duration", Value::Int(options.duration_frames.max(1)))?,
                fld(heap, "fps", Value::Double(options.fps))?,
                fld(heap, "workspaceStart", Value::Int(0))?,
                fld(
                    heap,
                    "workspaceEnd",
                    Value::Int(options.duration_frames.max(1)),
                )?,
                fld(heap, "background", color(heap, 255, 255, 255, 255)?)?,
                fld(heap, "fadeInMSec", Value::Int(-1))?,
                fld(heap, "fadeOutMSec", Value::Int(-1))?,
                fld(heap, "isBezierRestricted", Value::Bool(true))?,
                fld(heap, "isLoopMotion", Value::Bool(options.is_loop_motion))?,
                fld(heap, "startFrame", Value::Int(0))?,
                fld(
                    heap,
                    "frameIndexType",
                    f201(heap, "CFrameIndexType", "ZERO_INDEX")?,
                )?,
                fld(heap, "durationLock", Value::Bool(false))?,
            ])?,
        )
    })
}

impl T135 for T218<'_> {
    fn payload(&self) -> usize {
        self.visual_effect.payload() + self.effect_manager.payload()
    }
}
