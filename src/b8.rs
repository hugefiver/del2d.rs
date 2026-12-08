use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{Value, value::RawValue};

use crate::b7::f206;

fn decode<'a, T: Deserialize<'a>>(text: &'a str, location: &str) -> Result<T, String> {
    serde_json::from_str(text).map_err(|error| format!("{location}: {error}"))
}

fn f586(raw: &RawValue, location: &str) -> Result<f32, String> {
    let token = raw.get();
    let mut value = token
        .parse::<f32>()
        .map_err(|_| format!("{location}: cannot decode f32"))?;
    if !value.is_finite() {
        return Err(format!("{location}: f32 is not finite"));
    }
    let mantissa = token.split(['e', 'E']).next().unwrap_or(token);
    if mantissa.bytes().all(|ch| matches!(ch, b'-' | b'0' | b'.')) {
        value = 0.0;
    }
    Ok(value)
}

fn f387(
    setting: &mut Value,
    fields: &HashMap<String, &RawValue>,
    setting_index: usize,
    role: &str,
) -> Result<(), String> {
    let Some(rows) = setting.get_mut(role).and_then(Value::as_array_mut) else {
        return Ok(());
    };
    let raw_rows = fields
        .get(role)
        .expect("decoded array member exists in source object");
    let location = format!("PhysicsSettings[{setting_index}].{role}");
    let raw_rows: Vec<&RawValue> = decode(raw_rows.get(), &location)?;
    for (row_index, (raw, row)) in raw_rows.iter().zip(rows).enumerate() {
        let Some(row) = row.as_object_mut() else {
            continue;
        };
        let raw_fields: HashMap<String, &RawValue> = decode(raw.get(), &location)?;
        let float_fields: &[&str] = if role == "Output" {
            &["Weight", "Scale"]
        } else {
            &["Weight"]
        };
        for field in float_fields {
            if row.get(*field).is_some_and(Value::is_number) {
                let raw = raw_fields
                    .get(*field)
                    .expect("decoded numeric member exists in source row");
                let location = format!("{location}[{row_index}].{field}");
                row.insert((*field).to_owned(), Value::from(f586(raw, &location)?));
            }
        }
        if role == "Output" && row.get("VertexIndex").is_some_and(Value::is_number) {
            let raw = raw_fields
                .get("VertexIndex")
                .expect("decoded numeric member exists in source row");
            let location = format!("{location}[{row_index}].VertexIndex");
            let index = f206(raw.get()).map_err(|_| format!("{location}: not an exact i32"))?;
            row.insert("VertexIndex".to_owned(), Value::from(index));
        }
    }
    Ok(())
}

fn f386(
    setting: &mut Value,
    fields: &HashMap<String, &RawValue>,
    index: usize,
) -> Result<(), String> {
    let location = format!("PhysicsSettings[{index}].Normalization");
    let object = setting["Normalization"]
        .as_object_mut()
        .ok_or_else(|| format!("{location}: expected an object"))?;
    let axes: HashMap<String, &RawValue> = decode(fields["Normalization"].get(), &location)?;
    for axis in ["Position", "Angle"] {
        let location = format!("{location}.{axis}");
        let range = object
            .get_mut(axis)
            .and_then(Value::as_object_mut)
            .ok_or_else(|| format!("{location}: expected an object"))?;
        let tokens: HashMap<String, &RawValue> = decode(axes[axis].get(), &location)?;
        for key in ["Minimum", "Default", "Maximum"] {
            let value = match range.get(key) {
                None | Some(Value::Null) => Value::from(0),
                Some(Value::Number(_) | Value::String(_)) => {
                    Value::from(f233(tokens[key], &format!("{location}.{key}"))?)
                }
                _ => return Err(format!("{location}.{key}: unsupported normalization value")),
            };
            range.insert(key.into(), value);
        }
    }
    Ok(())
}

fn f233(raw: &RawValue, location: &str) -> Result<f32, String> {
    if raw.get().starts_with('"') {
        let decimal: String = decode(raw.get(), location)?;
        return decimal
            .trim_ascii()
            .parse::<f32>()
            .ok()
            .filter(|v| v.is_finite())
            .ok_or_else(|| format!("{location}: expected a finite decimal"));
    }
    f586(raw, location)
}

fn f382(
    setting: &mut Value,
    fields: &HashMap<String, &RawValue>,
    index: usize,
) -> Result<(), String> {
    let location = format!("PhysicsSettings[{index}].Vertices");
    let vertices = setting
        .get_mut("Vertices")
        .and_then(Value::as_array_mut)
        .filter(|v| !v.is_empty())
        .ok_or_else(|| format!("{location}: expected a nonempty particle chain"))?;
    let source: Vec<HashMap<String, &RawValue>> = decode(fields["Vertices"].get(), &location)?;
    let mut y = 0.0_f32;
    for (i, (v, fields)) in vertices.iter_mut().zip(source).enumerate() {
        let location = format!("{location}[{i}]");
        let position = fields
            .get("Position")
            .ok_or_else(|| format!("{location}: missing Position"))?;
        let coords: HashMap<String, &RawValue> = decode(position.get(), &location)?;
        for axis in ["X", "Y"] {
            if coords.get(axis).is_none_or(|v| v.get() == "null") {
                return Err(format!("{location}.Position: missing {axis}"));
            }
        }
        for (key, raw) in coords {
            if raw.get() != "null" {
                f233(raw, &format!("{location}.Position.{key}"))?;
            }
        }
        for key in ["Mobility", "Delay", "Acceleration", "Radius"] {
            let value = match fields.get(key) {
                Some(raw) if raw.get() != "null" => f233(raw, &format!("{location}.{key}"))?,
                _ => 0.0,
            };
            v[key] = Value::from(value);
            if key == "Radius" && i != 0 {
                y += value;
            }
        }
        if !y.is_finite() {
            return Err(format!("{location}: nonfinite accumulated radius"));
        }
        v["Position"]["X"] = Value::from(0);
        v["Position"]["Y"] = Value::from(y);
    }
    Ok(())
}

pub(super) fn normalized(text: &str) -> Result<Value, String> {
    let mut value: Value = decode(text, "physics3.json")?;
    if !value.is_object() {
        return Ok(value);
    }
    let root: HashMap<String, &RawValue> = decode(text, "physics root")?;
    if let Some(fps) = value.pointer_mut("/Meta/Fps").filter(|v| !v.is_null()) {
        let meta: HashMap<String, &RawValue> = decode(root["Meta"].get(), "Meta")?;
        let raw = meta["Fps"];
        let rate = match fps {
            Value::Number(_) => raw
                .get()
                .parse::<f32>()
                .map_err(|_| "Meta.Fps: cannot decode f32")?,
            Value::String(_) => f233(raw, "Meta.Fps")?,
            _ => return Err("Meta.Fps: expected a decimal".into()),
        };
        *fps = Value::from(rate as i32);
    }
    let Some(settings) = value
        .get_mut("PhysicsSettings")
        .and_then(Value::as_array_mut)
    else {
        return Ok(value);
    };
    let raw_settings = root
        .get("PhysicsSettings")
        .expect("decoded array member exists in source root");
    let raw_settings: Vec<&RawValue> = decode(raw_settings.get(), "PhysicsSettings")?;
    for (index, (raw, setting)) in raw_settings.iter().zip(settings).enumerate() {
        let fields: HashMap<String, &RawValue> = decode(raw.get(), "PhysicsSettings setting")?;
        f386(setting, &fields, index)?;
        f387(setting, &fields, index, "Input")?;
        f387(setting, &fields, index, "Output")?;
        f382(setting, &fields, index)?;
    }
    Ok(value)
}
