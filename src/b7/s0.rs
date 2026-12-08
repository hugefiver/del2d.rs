use super::{
    s1::{Audio, Cubism, Mapping, Setting, Source, Target},
    *,
};
use m1::{T044, T119, Value};
use std::mem::size_of;

const K106: &str =
    "com.live2d.cubism.doc.model.motionSync.CMotionSyncSettingSource$CEMotionSyncVersion";

#[derive(Clone, Copy, Default, Debug)]
struct T028 {
    nodes: usize,
    bytes: usize,
}

struct T041<'a> {
    build: bool,
    cost: T028,
    allowance: T028,
    next_guid: u64,
    occupied: &'a HashSet<&'a str>,
}

impl T041<'_> {
    fn f109(&mut self, nodes: usize, bytes: usize) -> Result<()> {
        self.cost.nodes = self
            .cost
            .nodes
            .checked_add(nodes)
            .ok_or(Error::Resource("graph nodes"))?;
        self.cost.bytes = self
            .cost
            .bytes
            .checked_add(bytes)
            .ok_or(Error::Resource("graph bytes"))?;
        if self.cost.nodes > self.allowance.nodes || self.cost.bytes > self.allowance.bytes {
            return Err(Error::Resource("MotionSync graph expansion"));
        }
        Ok(())
    }

    fn text(&mut self, text: &str) -> Result<String> {
        self.f109(0, text.len())?;
        let mut out = String::new();
        if self.build {
            out.try_reserve_exact(text.len())
                .map_err(|_| Error::Resource("graph string allocation"))?;
            out.push_str(text);
        }
        Ok(out)
    }

    fn scalar(&mut self, value: Value) -> Result<Value> {
        self.f109(1, size_of::<Value>())?;
        Ok(if self.build { value } else { Value::Null })
    }

    fn string(&mut self, text: &str) -> Result<Value> {
        let text = self.text(text)?;
        self.scalar(Value::String(text))
    }

    fn enumeration(&mut self, class: &str, variant: &str) -> Result<Value> {
        let class_name = self.text(class)?;
        let variant = self.text(variant)?;
        self.scalar(Value::Enum {
            class_name,
            variant,
        })
    }

    fn object<const N: usize>(&mut self, class: &str, fields: [(&str, Value); N]) -> Result<Value> {
        self.f109(
            2 + N,
            size_of::<Value>() + size_of::<T119>() + N * size_of::<T044>(),
        )?;
        let class_name = self.text(class)?;
        let mut result = Vec::new();
        if self.build {
            result
                .try_reserve_exact(N)
                .map_err(|_| Error::Resource("graph fields allocation"))?;
        }
        for (name, value) in fields {
            let name = self.text(name)?;
            if self.build {
                result.push(T044 { name, value });
            }
        }
        Ok(if self.build {
            Value::Object(T119 {
                class_name,
                attributes: Vec::new(),
                fields: result,
            })
        } else {
            Value::Null
        })
    }

    fn f035<const N: usize>(&mut self, class: &str, attrs: [(&str, &str); N]) -> Result<Value> {
        self.f109(
            2,
            size_of::<Value>() + size_of::<T119>() + N * size_of::<(String, String)>(),
        )?;
        let class_name = self.text(class)?;
        let mut attributes = Vec::new();
        if self.build {
            attributes
                .try_reserve_exact(N)
                .map_err(|_| Error::Resource("graph attribute allocation"))?;
        }
        for (key, value) in attrs {
            let key = self.text(key)?;
            let value = self.text(value)?;
            if self.build {
                attributes.push((key, value));
            }
        }
        Ok(if self.build {
            Value::Object(T119 {
                class_name,
                attributes,
                fields: Vec::new(),
            })
        } else {
            Value::Null
        })
    }

    fn guid(&mut self, class: &str) -> Result<Value> {
        if !self.build {
            return self.f035(
                class,
                [
                    ("uuid", "00000000-0000-0000-0000-000000000000"),
                    ("note", ""),
                ],
            );
        }
        loop {
            self.next_guid = self
                .next_guid
                .checked_add(1)
                .ok_or(Error::Resource("GUID space"))?;
            let uuid = format!("f4de12d0-0000-4000-8000-{:012x}", self.next_guid);
            if !self.occupied.contains(uuid.as_str()) {
                return self.f035(class, [("uuid", &uuid), ("note", "")]);
            }
        }
    }

    fn list<T>(
        &mut self,
        input: &[T],
        linked: bool,
        mut emit: impl FnMut(&mut Self, &T) -> Result<Value>,
    ) -> Result<Value> {
        self.f109(1, size_of::<Value>())?;
        let mut output = Vec::new();
        if self.build {
            output
                .try_reserve_exact(input.len())
                .map_err(|_| Error::Resource("graph list allocation"))?;
        }
        for item in input {
            let value = emit(self, item)?;
            if self.build {
                output.push(value);
            }
        }
        Ok(if linked {
            Value::LinkedSet(output)
        } else {
            Value::ArrayList(output)
        })
    }

    fn map<T>(
        &mut self,
        input: &[T],
        mut emit: impl FnMut(&mut Self, &T) -> Result<(Value, Value)>,
    ) -> Result<Value> {
        self.f109(1, size_of::<Value>())?;
        let mut output = Vec::new();
        if self.build {
            output
                .try_reserve_exact(input.len())
                .map_err(|_| Error::Resource("graph map allocation"))?;
        }
        for item in input {
            let value = emit(self, item)?;
            if self.build {
                output.push(value);
            }
        }
        Ok(Value::LinkedMap(output))
    }

    fn cubism(&mut self, p: &Cubism) -> Result<Value> {
        let fields = [
            ("guid", self.guid("SyncCubismParamGuid")?),
            ("parameterId", self.string(&p.id)?),
            ("name", self.string(&p.name)?),
            ("min", self.scalar(Value::Float(p.min))?),
            ("max", self.scalar(Value::Float(p.max))?),
            ("damper", self.scalar(Value::Float(p.damper))?),
            ("smooth", self.scalar(Value::Int(p.smooth))?),
        ];
        self.object("SyncCubismParam", fields)
    }

    fn audio(&mut self, p: &Audio) -> Result<Value> {
        let fields = [
            ("guid", self.guid("SyncAudioParamGuid")?),
            ("audioId", self.string(&p.id)?),
            ("name", self.string(&p.name)?),
            ("min", self.scalar(Value::Float(p.min))?),
            ("max", self.scalar(Value::Float(p.max))?),
            ("scale", self.scalar(Value::Float(p.scale))?),
            ("enabled", self.scalar(Value::Bool(p.enabled))?),
        ];
        self.object("SyncAudioParam", fields)
    }

    fn target(&mut self, p: &Target) -> Result<(Value, Value)> {
        let key = self.string(&p.id)?;
        let parameter_id = self.string(&p.id)?;
        let inherited = self.object("AMappingDetail", [("_audioId", parameter_id)])?;
        let target = self.scalar(Value::Float(p.value))?;
        let detail = self.object(
            "ShapeMappingDetail",
            [("super", inherited), ("target", target)],
        )?;
        Ok((key, detail))
    }

    fn mapping(&mut self, p: &Mapping) -> Result<(Value, Value)> {
        let key = self.string(&p.id)?;
        let fields = [
            ("audioId", self.string(&p.id)?),
            ("type", self.enumeration("SettingType", "Shape")?),
            ("details", self.map(&p.targets, Self::target)?),
        ];
        Ok((key, self.object("MappingItem", fields)?))
    }

    fn setting(&mut self, setting: &Setting, name: &str) -> Result<Value> {
        let post = [
            (
                "blendPercentage",
                self.scalar(Value::Float(setting.post.blend))?,
            ),
            (
                "smoothAmount",
                self.scalar(Value::Int(setting.post.smoothing))?,
            ),
            (
                "sampleRate",
                self.scalar(Value::Float(setting.post.sample_rate))?,
            ),
        ];
        let post = self.object("MotionSyncPostProcSetting", post)?;
        let mapping = [
            ("syncType", self.enumeration("SyncType", "CRI")?),
            (
                "cubismParameters",
                self.list(&setting.cubism, false, Self::cubism)?,
            ),
            (
                "audioParameters",
                self.list(&setting.audio, false, Self::audio)?,
            ),
            ("mappingMap", self.map(&setting.mappings, Self::mapping)?),
        ];
        let mapping = self.object("MotionSyncMappingSetting", mapping)?;
        let fields = [
            (
                "id",
                self.f035("CMotionSyncSettingId", [("idstr", &setting.id)])?,
            ),
            ("name", self.string(name)?),
            (
                "motionSyncVersion",
                self.enumeration("CEMotionSyncVersion", "MOTION_SYNC_1")?,
            ),
            ("guid", self.guid("CMotionSyncSettingGuid")?),
            ("postProcessingSetting", post),
            ("mapping", mapping),
        ];
        self.object("CMotionSyncSettingSource", fields)
    }

    fn source(&mut self, source: &Source) -> Result<Value> {
        let entries = self.list(&source.settings, true, |builder, setting| {
            let name = source
                .meta
                .dictionary
                .iter()
                .find(|item| item.id == setting.id)
                .map_or("__NotInitialized__", |item| item.name.as_str());
            builder.setting(setting, name)
        })?;
        let set = self.object(
            "CMotionSyncSettingSourceSet",
            [("_settingSourceSetMotionSync", entries)],
        )?;
        self.f109(
            1,
            size_of::<T044>() + "motionSyncSettingsSet".len() + size_of::<String>() + K106.len(),
        )?;
        Ok(set)
    }
}

fn f209<'a>(value: &'a Value, ids: &mut HashSet<&'a str>) {
    match value {
        Value::Object(object) => {
            if let Some(uuid) = object.f261("uuid") {
                ids.insert(uuid);
            }
            for field in &object.fields {
                f209(&field.value, ids);
            }
        }
        Value::List(values)
        | Value::ArrayList(values)
        | Value::Set(values)
        | Value::LinkedSet(values) => {
            for value in values {
                f209(value, ids);
            }
        }
        Value::Map(values) | Value::LinkedMap(values) => {
            for (key, value) in values {
                f209(key, ids);
                f209(value, ids);
            }
        }
        Value::TypedArray { items, .. } => {
            for value in items {
                f209(value, ids);
            }
        }
        Value::SharedRef(shared) => f209(&shared.value, ids),
        _ => {}
    }
}

fn f352(document: &m1::T036) -> Result<HashSet<&str>> {
    let main = document
        .main
        .as_object()
        .ok_or_else(|| invalid("CMO3 has no model object"))?;
    let parameters = main
        .f264("parameterSourceSet")
        .and_then(Value::as_object)
        .and_then(|set| set.f264("_sources"))
        .and_then(Value::f027)
        .ok_or_else(|| invalid("CMO3 has no parameter source set"))?;
    let mut ids = HashSet::new();
    for parameter in parameters {
        let id = parameter
            .as_object()
            .and_then(|p| p.f264("id"))
            .and_then(Value::as_object)
            .and_then(|id| id.f261("idstr"))
            .ok_or_else(|| invalid("CMO3 parameter has no ID"))?;
        if !ids.insert(id) {
            return Err(invalid("CMO3 parameter ID is not unique"));
        }
    }
    Ok(ids)
}

pub(super) fn inject(source: &Source, document: &mut m1::T036) -> Result<()> {
    let parameters = f352(document)?;
    for setting in &source.settings {
        for parameter in &setting.cubism {
            if !parameters.contains(parameter.id.as_str()) {
                return Err(invalid(format!(
                    "parameter {} does not exist in the final CMO3",
                    parameter.id
                )));
            }
        }
    }
    let mut occupied = HashSet::new();
    f209(&document.main, &mut occupied);
    for shared in &document.shared {
        f209(&shared.value, &mut occupied);
    }
    let mut emitter = T041 {
        build: false,
        cost: T028::default(),
        allowance: T028 {
            nodes: K056,
            bytes: K053,
        },
        next_guid: 0,
        occupied: &occupied,
    };
    emitter.source(source)?;
    let allowance = emitter.cost;
    emitter.build = true;
    emitter.cost = T028::default();
    emitter.allowance = allowance;
    let set = emitter.source(source)?;
    let Value::Object(main) = &mut document.main else {
        return Err(invalid("CMO3 model is not inline"));
    };
    if main.f264("motionSyncSettingsSet").is_some() {
        return Err(invalid("CMO3 already contains MotionSync settings"));
    }
    let options = main
        .fields
        .iter_mut()
        .find(|field| field.name == "modelOptions")
        .ok_or_else(|| invalid("missing modelOptions"))?;
    let Value::Map(options) = &mut options.value else {
        return Err(invalid("modelOptions is not a map"));
    };
    let export = options
        .iter_mut()
        .find(|(key, _)| key.f028() == Some("MODEL_EXPORT_SETTING_KEY"))
        .ok_or_else(|| invalid("missing model export settings"))?;
    let Value::Object(export) = &mut export.1 else {
        return Err(invalid("model export settings are not an object"));
    };
    let flag = export
        .fields
        .iter_mut()
        .find(|field| field.name == "exportMotionSyncJson")
        .ok_or_else(|| invalid("missing MotionSync export flag"))?;
    flag.value = Value::Bool(true);
    main.fields
        .try_reserve(1)
        .map_err(|_| Error::Resource("model field allocation"))?;
    main.fields.push(T044 {
        name: "motionSyncSettingsSet".to_string(),
        value: set,
    });
    if !document.imports.iter().any(|item| item == K106) {
        document
            .imports
            .try_reserve(1)
            .map_err(|_| Error::Resource("import allocation"))?;
        document.imports.push(K106.to_string());
    }
    validate_document(document)
}

fn object<'a>(value: &'a Value, class: &str) -> Result<&'a T119> {
    value
        .as_object()
        .filter(|object| object.class_name == class)
        .ok_or_else(|| invalid(format!("expected {class}")))
}

fn field<'a>(object: &'a T119, name: &str) -> Result<&'a Value> {
    object
        .f264(name)
        .ok_or_else(|| invalid(format!("missing {}.{name}", object.class_name)))
}

fn string<'a>(object: &'a T119, name: &str) -> Result<&'a str> {
    field(object, name)?
        .f028()
        .ok_or_else(|| invalid(format!("{name} must be a string")))
}

fn float(object: &T119, name: &str) -> Result<f32> {
    match field(object, name)? {
        Value::Float(value) if value.is_finite() => Ok(*value),
        _ => Err(invalid(format!("{name} must be a finite Float"))),
    }
}

fn integer(object: &T119, name: &str) -> Result<i32> {
    match field(object, name)? {
        Value::Int(value) => Ok(*value),
        _ => Err(invalid(format!("{name} must be an Integer"))),
    }
}

fn enumeration(object: &T119, name: &str, class: &str, variant: &str) -> Result<()> {
    match field(object, name)? {
        Value::Enum {
            class_name,
            variant: actual,
        } if class_name == class && actual == variant => Ok(()),
        _ => Err(invalid(format!("invalid enum {name}"))),
    }
}

pub(super) fn validate_document(document: &m1::T036) -> Result<()> {
    let Some(main) = document.main.as_object() else {
        return Ok(());
    };
    let Some(set) = main.f264("motionSyncSettingsSet") else {
        return Ok(());
    };
    if !document.imports.iter().any(|import| import == K106) {
        return Err(invalid("missing MotionSync version import"));
    }
    let set = object(set, "CMotionSyncSettingSourceSet")?;
    let Value::LinkedSet(settings) = field(set, "_settingSourceSetMotionSync")? else {
        return Err(invalid("MotionSync settings must be a linked_set"));
    };
    if settings.is_empty() {
        return Err(invalid("empty MotionSync source set"));
    }
    let parameters = f352(document)?;
    let mut setting_ids = HashSet::new();
    let mut guids = HashSet::new();
    for field in &main.fields {
        if field.name != "motionSyncSettingsSet" {
            f209(&field.value, &mut guids);
        }
    }
    for shared in &document.shared {
        f209(&shared.value, &mut guids);
    }
    for setting in settings {
        let setting = object(setting, "CMotionSyncSettingSource")?;
        f651(
            field(setting, "guid")?,
            "CMotionSyncSettingGuid",
            &mut guids,
        )?;
        let id = object(field(setting, "id")?, "CMotionSyncSettingId")?
            .f261("idstr")
            .ok_or_else(|| invalid("missing setting ID"))?;
        if !setting_ids.insert(id) {
            return Err(invalid("duplicate setting ID"));
        }
        string(setting, "name")?;
        enumeration(
            setting,
            "motionSyncVersion",
            "CEMotionSyncVersion",
            "MOTION_SYNC_1",
        )?;
        let post = object(
            field(setting, "postProcessingSetting")?,
            "MotionSyncPostProcSetting",
        )?;
        if !(0.0..=1.0).contains(&float(post, "blendPercentage")?)
            || !(1..=100).contains(&integer(post, "smoothAmount")?)
            || !(1.0..=120.0).contains(&float(post, "sampleRate")?)
        {
            return Err(invalid("invalid MotionSync graph post-processing range"));
        }
        f659(
            object(field(setting, "mapping")?, "MotionSyncMappingSetting")?,
            &parameters,
            &mut guids,
        )?;
    }
    let Value::Map(options) = field(main, "modelOptions")? else {
        return Err(invalid("missing model options"));
    };
    let export = options
        .iter()
        .find(|(key, _)| key.f028() == Some("MODEL_EXPORT_SETTING_KEY"))
        .map(|(_, value)| value)
        .and_then(Value::as_object)
        .ok_or_else(|| invalid("missing model export options"))?;
    if field(export, "exportMotionSyncJson")? != &Value::Bool(true) {
        return Err(invalid("MotionSync export is disabled"));
    }
    Ok(())
}

fn f651<'a>(value: &'a Value, class: &str, guids: &mut HashSet<&'a str>) -> Result<()> {
    let guid = object(value, class)?;
    let uuid = guid
        .f261("uuid")
        .ok_or_else(|| invalid("missing GUID uuid"))?;
    if uuid.len() != 36
        || !uuid.bytes().enumerate().all(|(i, ch)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                ch == b'-'
            } else {
                ch.is_ascii_hexdigit()
            }
        })
        || guid.f261("note").is_none()
        || !guids.insert(uuid)
    {
        return Err(invalid(
            "MotionSync GUID must be typed, unique and contain uuid/note attributes",
        ));
    }
    Ok(())
}

fn f659<'a>(
    mapping: &'a T119,
    parameters: &HashSet<&str>,
    guids: &mut HashSet<&'a str>,
) -> Result<()> {
    enumeration(mapping, "syncType", "SyncType", "CRI")?;
    let Value::ArrayList(cubism) = field(mapping, "cubismParameters")? else {
        return Err(invalid("expected Cubism array_list"));
    };
    let mut ranges = HashMap::new();
    for parameter in cubism {
        let parameter = object(parameter, "SyncCubismParam")?;
        f651(field(parameter, "guid")?, "SyncCubismParamGuid", guids)?;
        let id = string(parameter, "parameterId")?;
        let min = float(parameter, "min")?;
        let max = float(parameter, "max")?;
        if !parameters.contains(id) || min > max || ranges.insert(id, (min, max)).is_some() {
            return Err(invalid("invalid MotionSync Cubism binding"));
        }
        string(parameter, "name")?;
        float(parameter, "damper")?;
        integer(parameter, "smooth")?;
    }
    if ranges.is_empty() {
        return Err(invalid("empty MotionSync Cubism binding"));
    }
    let Value::ArrayList(audio) = field(mapping, "audioParameters")? else {
        return Err(invalid("expected audio array_list"));
    };
    let mut audio_ids = HashSet::new();
    for parameter in audio {
        let parameter = object(parameter, "SyncAudioParam")?;
        f651(field(parameter, "guid")?, "SyncAudioParamGuid", guids)?;
        let id = string(parameter, "audioId")?;
        if !["Silence", "A", "I", "U", "E", "O"].contains(&id)
            || !audio_ids.insert(id)
            || float(parameter, "min")? > float(parameter, "max")?
            || !(0.1..=10.0).contains(&float(parameter, "scale")?)
        {
            return Err(invalid("invalid MotionSync audio parameter"));
        }
        string(parameter, "name")?;
        if !matches!(field(parameter, "enabled")?, Value::Bool(_)) {
            return Err(invalid("invalid audio enabled flag"));
        }
    }
    if audio_ids.len() != 6 {
        return Err(invalid("incomplete MotionSync audio set"));
    }
    let Value::LinkedMap(rows) = field(mapping, "mappingMap")? else {
        return Err(invalid("expected mapping linked_map"));
    };
    let mut row_ids = HashSet::new();
    for (key, row) in rows {
        let row = object(row, "MappingItem")?;
        let id = string(row, "audioId")?;
        if key.f028() != Some(id) || !audio_ids.contains(id) || !row_ids.insert(id) {
            return Err(invalid("invalid MotionSync mapping row"));
        }
        enumeration(row, "type", "SettingType", "Shape")?;
        let Value::LinkedMap(targets) = field(row, "details")? else {
            return Err(invalid("expected details linked_map"));
        };
        let mut target_ids = HashSet::new();
        for (key, target) in targets {
            let target = object(target, "ShapeMappingDetail")?;
            let inherited = object(field(target, "super")?, "AMappingDetail")?;
            let id = string(inherited, "_audioId")?;
            let value = float(target, "target")?;
            if key.f028() != Some(id)
                || !target_ids.insert(id)
                || !ranges
                    .get(id)
                    .is_some_and(|(min, max)| (*min..=*max).contains(&value))
            {
                return Err(invalid("invalid MotionSync Shape target"));
            }
        }
        if target_ids.len() != ranges.len() {
            return Err(invalid("incomplete MotionSync target matrix"));
        }
    }
    if row_ids != audio_ids {
        return Err(invalid("incomplete MotionSync mapping rows"));
    }
    Ok(())
}
