use std::{borrow::Cow, collections::HashMap};

use serde_json::Value;

#[derive(Clone, Copy)]
pub(super) struct T011 {
    pub(super) parameter: usize,
    pub(super) axis: &'static str,
    pub(super) weight: f32,
    pub(super) reflect: bool,
    pub(super) scale: f32,
    pub(super) vertex_index: i32,
}

pub(super) struct T136 {
    pub(super) inputs: Vec<Option<T011>>,
    pub(super) outputs: Vec<Option<T011>>,
}

enum Invalid {
    V007(String),
    V006(&'static str),
}

fn scalar(value: &Value) -> Option<&Value> {
    let first = match value {
        Value::Array(items) => items.first().unwrap_or(&Value::Null),
        value => value,
    };
    (!matches!(first, Value::Array(_) | Value::Object(_))).then_some(first)
}

fn f525(value: &Value) -> Option<f32> {
    match value {
        Value::Null => Some(0.),
        Value::String(text) => text
            .trim_ascii()
            .parse::<f32>()
            .ok()
            .filter(|v| v.is_finite()),
        Value::Number(n) => {
            if let Some(v) = n.as_i64() {
                return Some(v as f32);
            }
            if let Some(v) = n.as_u64() {
                return Some(v as f32);
            }
            let v = n.as_f64()?;
            let nearest = v as f32;
            if !nearest.is_finite() {
                return None;
            }
            let widened = f64::from(nearest);
            if widened != v {
                let adjacent = if widened < v {
                    nearest.next_up()
                } else {
                    nearest.next_down()
                };

                if v == (widened + f64::from(adjacent)) * 0.5 {
                    return None;
                }
            }
            Some(nearest)
        }
        _ => None,
    }
}

fn f044(row: &Value, owner: &str, ids: &HashMap<&str, usize>) -> Result<T011, Invalid> {
    let weight = f525(&row["Weight"]).ok_or(Invalid::V006("unsupported Weight value"))?;
    let reflect = match &row["Reflect"] {
        Value::Null => false,
        Value::Bool(v) => *v,
        _ => return Err(Invalid::V006("unsupported Reflect value")),
    };
    let (scale, vertex_index) = if owner == "Destination" {
        let scale = f525(&row["Scale"]).ok_or(Invalid::V006("unsupported Scale value"))?;
        let vertex = match &row["VertexIndex"] {
            Value::Null => 0,
            value => value
                .as_f64()
                .filter(|v| {
                    v.fract() == 0. && (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(v)
                })
                .ok_or(Invalid::V006("VertexIndex is not an exact i32"))?
                as i32,
        };
        (scale, vertex)
    } else {
        (0., 0)
    };
    let reference = row
        .get(owner)
        .and_then(Value::as_object)
        .ok_or(Invalid::V006("missing or unsupported parameter reference"))?;
    let id = match reference.get("Id").and_then(scalar) {
        Some(Value::String(id)) => Cow::Borrowed(id.as_str()),
        Some(Value::Bool(b)) => Cow::Borrowed(if *b { "true" } else { "false" }),
        Some(Value::Number(n)) if n.is_i64() || n.is_u64() => Cow::Owned(n.to_string()),

        _ => return Err(Invalid::V006("missing or unsupported parameter Id")),
    };
    let ty = scalar(&row["Type"]).ok_or(Invalid::V006("unsupported Type representation"))?;

    let parameter = *ids
        .get(id.as_ref())
        .ok_or_else(|| Invalid::V007(format!("unbound parameter {id:?}")))?;
    if ty.is_null() {
        return Err(Invalid::V006("missing Type on bound parameter"));
    }
    let axis = match ty.as_str() {
        Some("X") => "SRC_TO_X",
        Some("Y") => "SRC_TO_Y",
        Some("Angle") => "SRC_TO_G_ANGLE",
        _ => return Err(Invalid::V007(format!("unknown type {ty}"))),
    };
    Ok(T011 {
        parameter,
        axis,
        weight,
        reflect,
        scale,
        vertex_index,
    })
}

pub(super) fn f043(physics: &Value, parameter_ids: &[String]) -> Result<Vec<T136>, String> {
    let Some(settings) = physics["PhysicsSettings"].as_array() else {
        return Ok(Vec::new());
    };
    let mut ids = HashMap::with_capacity(parameter_ids.len());
    for (p, id) in parameter_ids.iter().enumerate() {
        ids.entry(id.as_str()).or_insert(p);
    }
    let mut nonzero_quoted_value = false;
    let bindings = settings
        .iter()
        .enumerate()
        .map(|(si, setting)| {
            let mut bind = |role: &str, owner: &str| {
                let rows = match &setting[role] {
                    Value::Null => return Ok(Vec::new()),
                    Value::Array(rows) => rows,
                    _ => return Err(format!("PhysicsSettings[{si}].{role} is not an array")),
                };
                rows.iter()
                    .enumerate()
                    .map(|(ri, row)| match f044(row, owner, &ids) {
                        Ok(binding) => {
                            nonzero_quoted_value |= (binding.weight != 0.0
                                && row["Weight"].is_string())
                                || (binding.scale != 0.0 && row["Scale"].is_string());
                            Ok(Some(binding))
                        }
                        Err(Invalid::V007(why)) => {
                            log::warn!("PhysicsSettings[{si}].{role}[{ri}]: {why}; skipping row");
                            Ok(None)
                        }
                        Err(Invalid::V006(why)) => {
                            Err(format!("PhysicsSettings[{si}].{role}[{ri}]: {why}"))
                        }
                    })
                    .collect()
            };
            Ok(T136 {
                inputs: bind("Input", "Source")?,
                outputs: bind("Output", "Destination")?,
            })
        })
        .collect::<Result<_, String>>()?;
    if nonzero_quoted_value {
        log::warn!(
            "Editable Physics uses Cubism 5.3's decimal values for quoted Weight or Scale. Java Framework 5-r.5 reads the original strings as zero; keep the source physics3.json for that playback."
        );
    }
    Ok(bindings)
}
