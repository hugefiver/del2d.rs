use std::collections::{HashMap, HashSet};

use del2d::{m0, m1, m5};

use crate::b6::GlobalFade;

mod s0;
use s0::{T043, f423};

pub(crate) struct T209 {
    pub(crate) options: m5::T016,
    pub(crate) metadata: T212,
}

#[derive(Clone, Copy)]
pub(crate) struct T212 {
    pub(crate) model_track_duration: Option<i32>,
    pub(crate) global_fade: GlobalFade,
    pub(crate) is_bezier_restricted: bool,
    pub(crate) lip_sync_source_qualified: bool,
    pub(crate) lip_sync_source_range: Option<(f64, f64)>,
    pub(crate) eye_blink_source_qualified: bool,
}

impl Default for T212 {
    fn default() -> Self {
        Self {
            model_track_duration: None,
            global_fade: GlobalFade::default(),
            is_bezier_restricted: true,
            lip_sync_source_qualified: false,
            lip_sync_source_range: None,
            eye_blink_source_qualified: false,
        }
    }
}

fn binding_error() -> m0::T014 {
    m0::invalid_input("runtime CAN3 parameter binding does not match the generated CMO3")
}

fn field<'a>(value: &'a m1::Value, name: &str) -> Result<&'a m1::Value, m0::T014> {
    value
        .as_object()
        .and_then(|o| o.f264(name))
        .ok_or_else(binding_error)
}

fn shared_id(value: &m1::Value) -> Result<&str, m0::T014> {
    match value {
        m1::Value::SharedRef(shared) => Ok(&shared.id),
        m1::Value::Ref(id) => Ok(id),
        _ => Err(binding_error()),
    }
}

fn attr<'a>(value: &'a m1::Value, name: &str) -> Result<&'a str, m0::T014> {
    value
        .as_object()
        .and_then(|o| o.f261(name))
        .ok_or_else(binding_error)
}

pub(crate) struct T083<'a> {
    root_guid: &'a str,
    child_groups: Vec<(&'a str, &'a str)>,
    parameter_guids: HashMap<&'a str, &'a str>,
    lip_sync_parameters: Option<Vec<T040<'a>>>,
    eye_blink_parameters: Option<Vec<T040<'a>>>,
}

#[derive(Clone, Copy)]
struct T040<'a> {
    id: &'a str,
    min: f32,
    max: f32,
    default: f32,
    repeat: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct T069 {
    invert: bool,
    relative: bool,
    scale: f64,
    base: f64,
}

struct T039 {
    lip: Option<T069>,
    eye: Option<T043>,
}

impl<'a> T083<'a> {
    pub(crate) fn f252(model: &'a m1::T036) -> Result<Self, m0::T014> {
        let shared: HashMap<_, _> = model
            .shared
            .iter()
            .map(|s| (s.id.as_str(), &s.value))
            .collect();
        let resolve = |value: &m1::Value| {
            shared
                .get(shared_id(value)?)
                .copied()
                .ok_or_else(binding_error)
        };
        let root = resolve(field(&model.main, "rootParameterGroup")?)?;
        let root_guid = attr(resolve(field(root, "guid")?)?, "uuid")?;
        let groups = field(field(&model.main, "parameterGroupSet")?, "_groups")?
            .f027()
            .ok_or_else(binding_error)?;
        let mut group_guids = HashSet::new();
        let mut child_groups = Vec::new();
        for group in groups {
            let group = resolve(group)?;
            let id = attr(field(group, "id")?, "idstr")?;
            let guid = attr(resolve(field(group, "guid")?)?, "uuid")?;
            if !group_guids.insert(guid) {
                return Err(binding_error());
            }
            if guid == root_guid {
                if id != "ParamGroupRoot" {
                    return Err(binding_error());
                }
            } else {
                child_groups.push((id, guid));
            }
        }
        if !group_guids.contains(root_guid) {
            return Err(binding_error());
        }
        let parameters = field(field(&model.main, "parameterSourceSet")?, "_sources")?
            .f027()
            .ok_or_else(binding_error)?;
        let mut parameter_guids = HashMap::new();
        for parameter in parameters {
            let id = attr(field(parameter, "id")?, "idstr")?;
            let guid = attr(resolve(field(parameter, "guid")?)?, "uuid")?;
            let parent = attr(resolve(field(parameter, "parentGroupGuid")?)?, "uuid")?;
            if !group_guids.contains(parent) || parameter_guids.insert(id, guid).is_some() {
                return Err(binding_error());
            }
        }
        Ok(Self {
            root_guid,
            child_groups,
            parameter_guids,
            lip_sync_parameters: None,
            eye_blink_parameters: None,
        })
    }

    pub(crate) fn f255(
        model: &'a m1::T036,
        model3: Option<&serde_json::Value>,
    ) -> Result<Self, m0::T014> {
        let mut bindings = Self::f252(model)?;
        if let Some(source) = model3
            && let Some((lip, eye)) = f185(model, source)
        {
            bindings.lip_sync_parameters = lip;
            bindings.eye_blink_parameters = eye;
        }
        Ok(bindings)
    }

    fn f184(
        &self,
        metadata: &T212,
        curves: &[m5::T128],
        lip: Option<&m5::T085>,
        eye: Option<&m5::T085>,
    ) -> T039 {
        T039 {
            lip: f425(
                self.lip_sync_parameters.as_deref(),
                metadata,
                curves,
                lip,
                eye,
            ),
            eye: f423(
                self.eye_blink_parameters.as_deref(),
                metadata,
                curves,
                eye,
                lip,
            ),
        }
    }

    fn f042(&self, root_override: Option<&str>, curves: &mut [m5::T128]) -> Result<(), m0::T014> {
        if root_override.is_some_and(|guid| guid != self.root_guid) {
            return Err(binding_error());
        }
        for curve in curves {
            let guid = self
                .parameter_guids
                .get(curve.parameter_id.as_str())
                .ok_or_else(|| {
                    m0::invalid_input(format!(
                        "runtime CAN3 parameter {:?} is absent from the generated CMO3",
                        curve.parameter_id
                    ))
                })?;
            curve.parameter_guid = Some((*guid).to_owned());
        }
        Ok(())
    }
}

fn f185<'a>(
    model: &'a m1::T036,
    model3: &serde_json::Value,
) -> Option<(Option<Vec<T040<'a>>>, Option<Vec<T040<'a>>>)> {
    let shared: HashMap<_, _> = model
        .shared
        .iter()
        .map(|entry| (entry.id.as_str(), &entry.value))
        .collect();
    let resolve = |reference: &m1::Value| shared.get(shared_id(reference).ok()?).copied();
    let sources = field(field(&model.main, "parameterSourceSet").ok()?, "_sources")
        .ok()?
        .f027()?;
    let mut by_guid = HashMap::new();
    for parameter in sources {
        let id = attr(field(parameter, "id").ok()?, "idstr").ok()?;
        let guid = attr(resolve(field(parameter, "guid").ok()?)?, "uuid").ok()?;
        let &m1::Value::Float(min) = field(parameter, "minValue").ok()? else {
            return None;
        };
        let &m1::Value::Float(max) = field(parameter, "maxValue").ok()? else {
            return None;
        };
        let &m1::Value::Float(default) = field(parameter, "defaultValue").ok()? else {
            return None;
        };
        let &m1::Value::Bool(repeat) = field(parameter, "isRepeat").ok()? else {
            return None;
        };
        if by_guid
            .insert(
                guid,
                T040 {
                    id,
                    min,
                    max,
                    default,
                    repeat,
                },
            )
            .is_some()
        {
            return None;
        }
    }
    let groups = field(
        field(&model.main, "modelInfo").ok()?,
        "_effectParameterGroups",
    )
    .ok()?
    .as_object()?
    .f264("_parameterGroups")?;
    let m1::Value::Map(groups) = groups else {
        return None;
    };
    let bind_group = |source_name: &str, group_type: &str| {
        let mut matching = model3.get("Groups")?.as_array()?.iter().filter(|group| {
            group.get("Name").and_then(serde_json::Value::as_str) == Some(source_name)
        });
        let group = matching.next()?;
        if matching.next().is_some()
            || group.get("Target").and_then(serde_json::Value::as_str) != Some("Parameter")
        {
            return None;
        }
        let source_ids = group.get("Ids")?.as_array()?;
        if source_ids.is_empty() || source_ids.len() > 64 {
            return None;
        }
        let mut matching = groups.iter().filter_map(|(key, value)| {
            matches!(key, m1::Value::Enum { variant, .. } if variant == group_type).then_some(value)
        });
        let m1::Value::List(guids) = matching.next()? else {
            return None;
        };
        if matching.next().is_some() || guids.len() != source_ids.len() {
            return None;
        }
        let mut result = Vec::with_capacity(guids.len());
        for (source_id, guid) in source_ids.iter().zip(guids) {
            let id = source_id.as_str().filter(|id| !id.is_empty())?;
            let uuid = attr(resolve(guid)?, "uuid").ok()?;
            let parameter = by_guid.get(uuid)?;
            if parameter.id != id {
                return None;
            }
            result.push(*parameter);
        }
        Some(result)
    };
    Some((
        bind_group("LipSync", "LIPSYNC"),
        bind_group("EyeBlink", "EYE_BLINK"),
    ))
}

fn f343<'a>(
    parameters: &[T040<'a>],
    curve: &m5::T085,
    other: Option<&m5::T085>,
) -> Option<HashMap<&'a str, usize>> {
    let mut counts = HashMap::new();
    for parameter in parameters {
        *counts.entry(parameter.id).or_default() += 1;
    }
    (counts.len() == curve.parameter_ids.len()
        && curve
            .parameter_ids
            .iter()
            .all(|id| counts.contains_key(id.as_str()))
        && !other.is_some_and(|other| {
            other
                .parameter_ids
                .iter()
                .any(|id| counts.contains_key(id.as_str()))
        }))
    .then_some(counts)
}

fn f156(points: &[m5::T129]) -> impl Iterator<Item = f64> + '_ {
    points.iter().flat_map(|p| {
        std::iter::once(p.value).chain(
            p.prev_handle
                .iter()
                .chain(&p.next_handle)
                .map(|handle| handle.value),
        )
    })
}

pub(crate) fn f140(points: &[m5::T129]) -> Option<f64> {
    let first = points.first()?.value;
    (first.is_finite() && f156(points).all(|v| v == first)).then_some(first)
}

fn f425(
    parameters: Option<&[T040<'_>]>,
    metadata: &T212,
    curves: &[m5::T128],
    lip_curve: Option<&m5::T085>,
    eye_curve: Option<&m5::T085>,
) -> Option<T069> {
    let parameters = parameters?;
    let lip_curve = lip_curve?;
    if !metadata.lip_sync_source_qualified
        || metadata.global_fade.fade_in_msec != 0
        || metadata.global_fade.fade_out_msec != 0
    {
        return None;
    }
    let occurrences = f343(parameters, lip_curve, eye_curve)?;
    let keyed: HashSet<_> = curves
        .iter()
        .map(|curve| curve.parameter_id.as_str())
        .collect();
    let width = f64::from(parameters[0].max) - f64::from(parameters[0].min);
    if f156(&lip_curve.points).any(|v| !(0.0..=1.0).contains(&v)) {
        return None;
    }
    for parameter in parameters {
        let min = f64::from(parameter.min);
        let max = f64::from(parameter.max);
        let default = f64::from(parameter.default);
        let w = max - min;
        let error = 16.0 * f64::from(f32::EPSILON) * min.abs().max(max.abs()).max(w).max(1.0);
        if parameter.repeat
            || !min.is_finite()
            || !max.is_finite()
            || !default.is_finite()
            || !w.is_finite()
            || w < 0.25
            || w != width
            || !(min..=max).contains(&default)
            || error > 0.001
        {
            return None;
        }
        for curve in curves
            .iter()
            .filter(|curve| curve.parameter_id == parameter.id)
        {
            if curve.fade_in_msec.is_some_and(|fade| fade != 0)
                || curve.fade_out_msec.is_some_and(|fade| fade != 0)
                || f156(&curve.points).any(|v| !(min..=max).contains(&v))
            {
                return None;
            }
        }
    }
    let scale = 1.0 / width;
    if !scale.is_finite() || scale.abs() > 4.0 {
        return None;
    }
    if parameters
        .iter()
        .all(|parameter| !keyed.contains(parameter.id) || occurrences[parameter.id] > 1)
        && parameters
            .iter()
            .all(|p| p.min == parameters[0].min && p.max == parameters[0].max)
    {
        let min = f64::from(parameters[0].min);
        let max = f64::from(parameters[0].max);
        if (0.0..=1.0).contains(&min) {
            return Some(T069 {
                invert: false,
                relative: false,
                scale,
                base: min,
            });
        }
        if (0.0..=1.0).contains(&max) {
            return Some(T069 {
                invert: true,
                relative: false,
                scale: -scale,
                base: max,
            });
        }
    }
    if parameters.iter().all(|parameter| {
        if keyed.contains(parameter.id) {
            occurrences[parameter.id] == 1
        } else {
            parameter.default == 0.0
        }
    }) {
        return Some(T069 {
            invert: false,
            relative: true,
            scale,
            base: 0.0,
        });
    }
    if let Some((source_min, source_max)) = metadata.lip_sync_source_range {
        let base = f64::from(parameters[0].default);
        if base != 0.0
            && (0.0..=1.0).contains(&base)
            && parameters.iter().all(|parameter| {
                !keyed.contains(parameter.id) && f64::from(parameter.default) == base
            })
        {
            if source_min >= base && f156(&lip_curve.points).all(|value| value >= base) {
                return Some(T069 {
                    invert: false,
                    relative: true,
                    scale,
                    base,
                });
            }
            if source_max <= base && f156(&lip_curve.points).all(|value| value <= base) {
                return Some(T069 {
                    invert: true,
                    relative: true,
                    scale: -scale,
                    base,
                });
            }
        }
    }
    None
}

pub(crate) fn f067(
    mut options: m5::T075,
    metadata: T212,
    bindings: &T083<'_>,
) -> Result<Vec<u8>, m0::T014> {
    bindings.f042(
        options.parameter_group_guid.as_deref(),
        &mut options.parameter_curves,
    )?;
    options.parameter_group_guid = Some(bindings.root_guid.to_owned());
    options.validate()?;
    let modes = [bindings.f184(
        &metadata,
        &options.parameter_curves,
        options.model_lip_sync_curve.as_ref(),
        options.model_eye_blink_curve.as_ref(),
    )];
    let events = std::mem::take(&mut options.user_data);
    let mut document = m5::f069(&options);
    f576(&mut document, &[metadata], vec![events], &modes, bindings)?;
    crate::b2::f195(&document)
}

pub(crate) fn f072(
    mut options: m5::T118,
    metadata: &[T212],
    bindings: &T083<'_>,
    playlists: &[crate::b3::T142],
) -> Result<Vec<u8>, m0::T014> {
    for scene in &mut options.scenes {
        bindings.f042(
            scene
                .parameter_group_guid
                .as_deref()
                .or(options.parameter_group_guid.as_deref()),
            &mut scene.parameter_curves,
        )?;
    }
    options.parameter_group_guid = Some(bindings.root_guid.to_owned());
    options.validate()?;
    let modes: Vec<_> = options
        .scenes
        .iter()
        .zip(metadata)
        .map(|(scene, metadata)| {
            bindings.f184(
                metadata,
                &scene.parameter_curves,
                scene.model_lip_sync_curve.as_ref(),
                scene.model_eye_blink_curve.as_ref(),
            )
        })
        .collect();
    let events = options
        .scenes
        .iter_mut()
        .map(|scene| std::mem::take(&mut scene.user_data))
        .collect();
    let mut document = m5::f074(&options);
    f576(&mut document, metadata, events, &modes, bindings)?;
    crate::b3::f033(&mut document, playlists, crate::b3::Source::Model3)?;
    crate::b2::f195(&document)
}

fn f616<const N: usize>(
    document: &m1::T036,
    index: &HashMap<String, usize>,
    track_index: usize,
    effect_field: &str,
    effect_class: &str,
    attr_names: [&str; N],
) -> Result<(usize, [usize; N]), m0::T014> {
    let index_of = |value: &m1::Value| {
        index
            .get(shared_id(value)?)
            .copied()
            .ok_or_else(binding_error)
    };
    let track = document.shared.get(track_index).ok_or_else(binding_error)?;
    let effect_index = index_of(field(&track.value, effect_field)?)?;
    let effect = &document
        .shared
        .get(effect_index)
        .ok_or_else(binding_error)?
        .value;
    if effect
        .as_object()
        .is_none_or(|object| object.class_name != effect_class)
    {
        return Err(binding_error());
    }
    let m1::Value::Map(attrs) = field(field(effect, "super")?, "attrMap")? else {
        return Err(binding_error());
    };
    let mut attr_indices = [0; N];
    for (index, name) in attr_indices.iter_mut().zip(attr_names) {
        let (_, value) = attrs
            .iter()
            .find(|(key, _)| attr(key, "idstr").ok() == Some(name))
            .ok_or_else(binding_error)?;
        *index = index_of(value)?;
    }
    Ok((effect_index, attr_indices))
}

fn f017(
    document: &mut m1::T036,
    index: &HashMap<String, usize>,
    track_index: usize,
    mode: T069,
) -> Result<(), m0::T014> {
    let (effect_index, [scale_index, base_index]) = f616(
        document,
        index,
        track_index,
        "lipSyncEffect",
        "CMvEffect_LipSync",
        ["lipSyncScale", "lipSyncBase"],
    )?;
    f571(
        &mut document.shared[effect_index].value,
        "isInvert",
        mode.invert,
    )?;
    f571(
        &mut document.shared[effect_index].value,
        "isRelative",
        mode.relative,
    )?;
    f575(&mut document.shared[scale_index].value, mode.scale)?;
    f575(&mut document.shared[base_index].value, mode.base)?;
    Ok(())
}

fn f016(
    document: &mut m1::T036,
    index: &HashMap<String, usize>,
    track_index: usize,
    mode: T043,
) -> Result<(), m0::T014> {
    let (effect_index, [attr_index]) = f616(
        document,
        index,
        track_index,
        "eyeBlinkEffect",
        "CMvEffect_EyeBlink",
        ["effectLevel"],
    )?;
    let sequence = field_mut(&mut document.shared[attr_index].value, "valueData")?;
    if sequence
        .as_object()
        .is_none_or(|o| o.class_name != "CMutableSequence")
        || !matches!(field(sequence, "points")?, m1::Value::TypedArray { items, .. } if items.is_empty())
        || !matches!(field(sequence, "curveTypes")?, m1::Value::List(types) if types.is_empty())
    {
        return Err(binding_error());
    }
    f573(field_mut(sequence, "super")?, mode.level)?;
    let effect = &mut document.shared[effect_index].value;
    f571(effect, "relative", mode.relative)?;
    f571(effect, "invert", mode.invert)
}

fn field_mut<'a>(value: &'a mut m1::Value, name: &str) -> Result<&'a mut m1::Value, m0::T014> {
    let m1::Value::Object(object) = value else {
        return Err(binding_error());
    };
    object
        .fields
        .iter_mut()
        .find(|field| field.name == name)
        .map(|field| &mut field.value)
        .ok_or_else(binding_error)
}

fn f571(value: &mut m1::Value, name: &str, new_value: bool) -> Result<(), m0::T014> {
    let m1::Value::Bool(value) = field_mut(value, name)? else {
        return Err(binding_error());
    };
    *value = new_value;
    Ok(())
}

fn f575(value: &mut m1::Value, new_value: f64) -> Result<(), m0::T014> {
    let sequence = field_mut(value, "valueData")?;
    if sequence
        .as_object()
        .is_none_or(|object| object.class_name != "CFixedSequence")
    {
        return Err(binding_error());
    }
    f573(sequence, new_value)
}

fn f573(sequence: &mut m1::Value, new_value: f64) -> Result<(), m0::T014> {
    for name in ["baseValue", "curMin", "curMax"] {
        let m1::Value::Double(value) = field_mut(sequence, name)? else {
            return Err(binding_error());
        };
        *value = new_value;
    }
    Ok(())
}

fn f576(
    document: &mut m1::T036,
    metadata: &[T212],
    events: Vec<Vec<m5::T111>>,
    modes: &[T039],
    bindings: &T083<'_>,
) -> Result<(), m0::T014> {
    let binding_error = || m0::invalid_input("runtime CAN3 scene metadata binding is invalid");
    let scene_refs = document
        .main
        .as_object()
        .and_then(|animation| animation.f264("_scenes"))
        .and_then(m1::Value::f027)
        .ok_or_else(binding_error)?;
    if scene_refs.len() != metadata.len()
        || scene_refs.len() != events.len()
        || scene_refs.len() != modes.len()
    {
        return Err(binding_error());
    }
    let index: HashMap<_, _> = document
        .shared
        .iter()
        .enumerate()
        .map(|(i, s)| (s.id.clone(), i))
        .collect();
    let index_of = |reference: &m1::Value| {
        index
            .get(shared_id(reference)?)
            .copied()
            .ok_or_else(binding_error)
    };
    let scene_indices = scene_refs
        .iter()
        .map(index_of)
        .collect::<Result<Vec<_>, _>>()?;
    for (((scene_index, metadata), events), modes) in
        scene_indices.iter().zip(metadata).zip(events).zip(modes)
    {
        let scene = &mut document.shared[*scene_index];
        let m1::Value::Object(scene) = &mut scene.value else {
            return Err(binding_error());
        };
        let movie_info = scene
            .fields
            .iter_mut()
            .find(|field| field.name == "movieInfo")
            .ok_or_else(binding_error)?;
        let m1::Value::Object(movie_info) = &mut movie_info.value else {
            return Err(binding_error());
        };
        for (name, milliseconds) in [
            ("fadeInMSec", metadata.global_fade.fade_in_msec),
            ("fadeOutMSec", metadata.global_fade.fade_out_msec),
        ] {
            let field = movie_info
                .fields
                .iter_mut()
                .find(|field| field.name == name)
                .ok_or_else(binding_error)?;
            let m1::Value::Int(value) = &mut field.value else {
                return Err(binding_error());
            };
            *value = milliseconds;
        }
        let restricted = movie_info
            .fields
            .iter_mut()
            .find(|field| field.name == "isBezierRestricted")
            .ok_or_else(binding_error)?;
        let m1::Value::Bool(value) = &mut restricted.value else {
            return Err(binding_error());
        };
        *value = metadata.is_bezier_restricted;

        if metadata.model_track_duration.is_none()
            && events.is_empty()
            && bindings.child_groups.is_empty()
            && modes.lip.is_none()
            && modes.eye.is_none()
        {
            continue;
        }
        let tracks = scene
            .f264("trackSourceSet")
            .and_then(m1::Value::as_object)
            .and_then(|set| set.f264("_sources"))
            .and_then(m1::Value::f027)
            .ok_or_else(binding_error)?
            .iter()
            .map(index_of)
            .collect::<Result<Vec<_>, _>>()?;
        let mut model_track = None;
        for i in tracks {
            let track = document.shared[i]
                .value
                .as_object()
                .ok_or_else(binding_error)?;
            if track.class_name == "CMvTrack_Live2DModel_Source" && model_track.replace(i).is_some()
            {
                return Err(binding_error());
            }
        }
        let track_index = model_track.ok_or_else(binding_error)?;
        let track = &mut document.shared[track_index].value;
        if let Some(length) = metadata.model_track_duration {
            let base = field_mut(field_mut(track, "super")?, "super")?;
            let m1::Value::Int(duration) = field_mut(base, "duration")? else {
                return Err(binding_error());
            };
            *duration = length;
        }
        if !events.is_empty() {
            let mut field = &mut *track;
            for name in ["super", "super", "userData"] {
                let m1::Value::Object(object) = field else {
                    return Err(binding_error());
                };
                field = object
                    .fields
                    .iter_mut()
                    .find(|f| f.name == name)
                    .map(|f| &mut f.value)
                    .ok_or_else(binding_error)?;
            }
            *field = m1::Value::LinkedMap(
                events
                    .into_iter()
                    .map(|entry| (m1::Value::Int(entry.frame), m1::Value::String(entry.value)))
                    .collect(),
            );
        }
        if !bindings.child_groups.is_empty() {
            let effect = index_of(field(track, "keyParamEffect")?)?;
            let m1::Value::Object(effect) = &mut document.shared[effect].value else {
                return Err(binding_error());
            };
            let Some(m1::Value::List(groups)) = effect
                .fields
                .iter_mut()
                .find(|f| f.name == "parameterGroupList")
                .map(|f| &mut f.value)
            else {
                return Err(binding_error());
            };
            groups.extend(
                bindings
                    .child_groups
                    .iter()
                    .map(|&(id, guid)| f114(id, guid)),
            );
        }
        if let Some(mode) = modes.lip {
            f017(document, &index, track_index, mode)?;
        }
        if let Some(mode) = modes.eye {
            f016(document, &index, track_index, mode)?;
        }
    }
    Ok(())
}

fn f114(id: &str, guid: &str) -> m1::Value {
    let identity = |class: &str, attributes| {
        m1::Value::Object(m1::T119 {
            class_name: class.into(),
            attributes,
            fields: vec![],
        })
    };
    m1::Value::Object(m1::T119 {
        class_name: "CMvParameter_Group".into(),
        attributes: vec![],
        fields: [
            (
                "guid",
                identity(
                    "CParameterGroupGuid",
                    vec![("uuid".into(), guid.into()), ("note".into(), String::new())],
                ),
            ),
            ("isShyMode", m1::Value::Bool(false)),
            ("isFreezeMode", m1::Value::Bool(false)),
            (
                "id",
                identity("CMvParameterGroupId", vec![("idstr".into(), id.into())]),
            ),
            ("attrFrameStep", m1::Value::Null),
        ]
        .into_iter()
        .map(|(name, value)| m1::T044 {
            name: name.into(),
            value,
        })
        .collect(),
    })
}
