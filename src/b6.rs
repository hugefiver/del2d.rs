use crate::b7::f206;
use serde::de::{Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum T243 {
    #[error("missing Version")]
    Missing,
    #[error("Version must be a JSON number")]
    NotNumber,
    #[error("Version is not exactly the supported value 3")]
    Unsupported,
    #[error("duplicate top-level Version")]
    Duplicate,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum T106 {
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("runtime motion root must be an object")]
    RootNotObject,
    #[error(transparent)]
    Version(#[from] T243),
}

#[derive(Debug)]
pub(crate) struct T172 {
    json: serde_json::Value,
    global_fade: Result<GlobalFade, T054>,
    curve_fades: Vec<T030>,
    declared_counts: T099,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct T099 {
    pub(crate) curve_count: Option<i32>,
    pub(crate) total_segment_count: Option<i32>,
    pub(crate) total_point_count: Option<i32>,
    pub(crate) user_data_count: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct T030 {
    pub(crate) fade_in_msec: Result<Option<i32>, T055>,
    pub(crate) fade_out_msec: Result<Option<i32>, T055>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct GlobalFade {
    pub(crate) fade_in_msec: i32,
    pub(crate) fade_out_msec: i32,
}

impl Default for GlobalFade {
    fn default() -> Self {
        Self {
            fade_in_msec: -1,
            fade_out_msec: -1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum T053 {
    FadeInTime,
    FadeOutTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum T055 {
    NotNumber,
    NonFinite,
    SdkUnderflow,
    NonIntegralMilliseconds,
    OutOfRange,
    ExportPrecision,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct T054 {
    pub(crate) field: T053,
    pub(crate) code: T055,
}

impl T172 {
    pub(crate) fn parse(text: &str) -> Result<Self, T106> {
        let raw: &RawValue = serde_json::from_str(text)?;
        if !raw.get().starts_with('{') {
            let _: serde_json::Value = serde_json::from_str(raw.get())?;
            return Err(T106::RootNotObject);
        }
        let fields: T156<'_> = serde_json::from_str(raw.get())?;
        let mut versions = fields.0.iter().filter(|(key, _)| key == "Version");
        let version = versions.next().map(|(_, value)| (*value).get());
        let duplicate_version = versions.next().is_some();

        let mut object = serde_json::Map::new();
        let raw_meta = fields.last("Meta");
        let raw_curves = fields.last("Curves");
        let raw_events = fields.last("UserData");
        for (key, value) in fields.0 {
            let value = if key == "Version"
                && matches!(value.get().as_bytes().first(), Some(b'-' | b'0'..=b'9'))
            {
                serde_json::Value::from(3)
            } else {
                serde_json::from_str(value.get())?
            };
            object.insert(key, value);
        }
        let Some(token) = version else {
            return Err(T243::Missing.into());
        };
        if duplicate_version {
            return Err(T243::Duplicate.into());
        }
        if !matches!(token.as_bytes().first(), Some(b'-' | b'0'..=b'9')) {
            return Err(T243::NotNumber.into());
        }
        if !f690(token) {
            return Err(T243::Unsupported.into());
        }
        let (global_fade, declared_counts) = f477(raw_meta.zip(object.get_mut("Meta")))?;
        let curve_fades = f475(raw_curves.zip(object.get_mut("Curves")))?;
        if let Some((raw, events)) =
            raw_events.zip(object.get_mut("UserData").and_then(|v| v.as_array_mut()))
            && events
                .iter()
                .any(|e| e.get("Time").is_some_and(|t| t.is_f64()))
        {
            let raw: Vec<&RawValue> = serde_json::from_str(raw)?;
            for (event, raw) in events.iter_mut().zip(raw) {
                if let Some(time) = event.get_mut("Time").filter(|v| v.is_f64()) {
                    let fields: T156<'_> = serde_json::from_str(raw.get())?;
                    f478(time, fields.last("Time").expect("decoded event time"))?;
                }
            }
        }
        Ok(Self {
            json: serde_json::Value::Object(object),
            global_fade,
            curve_fades,
            declared_counts,
        })
    }

    pub(crate) fn json(&self) -> &serde_json::Value {
        &self.json
    }

    pub(crate) fn global_fade(&self) -> Result<GlobalFade, T054> {
        self.global_fade
    }

    pub(crate) fn curve_fades(&self) -> &[T030] {
        &self.curve_fades
    }

    pub(crate) fn f153(&self, source_index: usize) -> bool {
        self.f266()
            && self.curve_fades.get(source_index).is_some_and(|curve| {
                matches!(curve.fade_in_msec, Ok(None | Some(0)))
                    && matches!(curve.fade_out_msec, Ok(None | Some(0)))
            })
    }

    fn f266(&self) -> bool {
        matches!(
            self.global_fade,
            Ok(GlobalFade {
                fade_in_msec: 0,
                fade_out_msec: 0
            })
        )
    }

    pub(crate) fn declared_counts(&self) -> T099 {
        self.declared_counts
    }
}

fn f475(curves: Option<(&str, &mut serde_json::Value)>) -> Result<Vec<T030>, serde_json::Error> {
    let Some((raw, curves)) = curves.and_then(|(r, v)| Some((r, v.as_array_mut()?))) else {
        return Ok(Vec::new());
    };
    let raw: Vec<&RawValue> = serde_json::from_str(raw)?;
    raw.into_iter()
        .zip(curves)
        .map(|(raw, curve)| {
            let mut fade_in = None;
            let mut fade_out = None;
            if curve.is_object() {
                let fields: T156<'_> = serde_json::from_str(raw.get())?;
                fade_in = fields.last("FadeInTime");
                fade_out = fields.last("FadeOutTime");
                if let Some(values) = curve.get_mut("Segments").and_then(|v| v.as_array_mut())
                    && values.iter().any(|v| v.is_f64())
                {
                    let tokens: Vec<&RawValue> = serde_json::from_str(
                        fields.last("Segments").expect("decoded Segments field"),
                    )?;
                    let mut next_tag = Some(2);
                    for (index, (value, token)) in values.iter_mut().zip(tokens).enumerate() {
                        if next_tag == Some(index) {
                            if value.is_f64()
                                && let Ok(code @ 0..=3) = f206(token.get())
                            {
                                *value = code.into();
                            }
                            next_tag = match value.as_i64() {
                                Some(1) => Some(index + 7),
                                Some(0 | 2 | 3) => Some(index + 3),
                                _ => None,
                            };
                        }
                        f478(value, token.get())?;
                    }
                }
            }
            Ok(T030 {
                fade_in_msec: f460(fade_in),
                fade_out_msec: f460(fade_out),
            })
        })
        .collect()
}

pub(crate) fn model3_motion_zero_fade_occurrences(text: &str) -> HashMap<(String, usize), bool> {
    let mut qualified = HashMap::new();
    let Ok(root) = serde_json::from_str::<T156<'_>>(text) else {
        return qualified;
    };
    let Some(refs) = root
        .last("FileReferences")
        .and_then(|raw| serde_json::from_str::<T156<'_>>(raw).ok())
    else {
        return qualified;
    };
    let Some(motions) = refs
        .last("Motions")
        .and_then(|raw| serde_json::from_str::<T156<'_>>(raw).ok())
    else {
        return qualified;
    };
    for (group, raw_entries) in motions.0 {
        let Ok(entries) = serde_json::from_str::<Vec<&RawValue>>(raw_entries.get()) else {
            continue;
        };
        for (index, raw_entry) in entries.into_iter().enumerate() {
            let zero = serde_json::from_str::<T156<'_>>(raw_entry.get())
                .ok()
                .is_some_and(|entry| {
                    ["FadeInTime", "FadeOutTime"].into_iter().all(|field| {
                        entry
                            .last(field)
                            .is_none_or(|token| matches!(f460(Some(token)), Ok(Some(0))))
                    })
                });
            qualified.insert((group.clone(), index), zero);
        }
    }
    qualified
}

fn f477(
    meta: Option<(&str, &mut serde_json::Value)>,
) -> Result<(Result<GlobalFade, T054>, T099), serde_json::Error> {
    let Some((raw, meta)) = meta.filter(|(_, value)| value.is_object()) else {
        return Ok((Ok(GlobalFade::default()), T099::default()));
    };
    let fields: T156<'_> = serde_json::from_str(raw)?;
    let count = |key| fields.last(key).and_then(|token| f206(token).ok());
    let declared_counts = T099 {
        curve_count: count("CurveCount"),
        total_segment_count: count("TotalSegmentCount"),
        total_point_count: count("TotalPointCount"),
        user_data_count: count("UserDataCount"),
    };
    for key in ["Fps", "Duration"] {
        if let Some(slot) = meta.get_mut(key) {
            f478(slot, fields.last(key).expect("decoded timeline field"))?;
        }
    }
    let global_fade = (|| {
        let read = |token, field| f461(token).map_err(|code| T054 { field, code });
        Ok(GlobalFade {
            fade_in_msec: read(fields.last("FadeInTime"), T053::FadeInTime)?,
            fade_out_msec: read(fields.last("FadeOutTime"), T053::FadeOutTime)?,
        })
    })();
    Ok((global_fade, declared_counts))
}

fn f478(value: &mut serde_json::Value, token: &str) -> Result<(), serde_json::Error> {
    if value.is_f64() {
        let number = token.parse::<f64>().map_err(serde_json::Error::custom)?;
        *value = serde_json::Number::from_f64(number)
            .ok_or_else(|| serde_json::Error::custom("number out of range"))?
            .into();
    }
    Ok(())
}

fn f461(token: Option<&str>) -> Result<i32, T055> {
    f460(token).map(|milliseconds| milliseconds.unwrap_or(-1))
}

fn f460(token: Option<&str>) -> Result<Option<i32>, T055> {
    use T055 as Rejection;
    let Some(token) = token else {
        return Ok(None);
    };
    if !matches!(token.as_bytes().first(), Some(b'-' | b'0'..=b'9')) {
        return Err(Rejection::NotNumber);
    }
    let source = token.parse::<f64>().map_err(|_| Rejection::NonFinite)?;
    let sdk_source = token.parse::<f32>().map_err(|_| Rejection::NonFinite)?;
    let java_sdk_source = source as f32;
    if !java_sdk_source.is_finite() || !sdk_source.is_finite() {
        return Err(Rejection::NonFinite);
    }
    let (coefficient, exponent) = token.split_once(['e', 'E']).unwrap_or((token, "0"));
    let digits = coefficient.trim_start_matches('-').replace('.', "");
    let significant = digits.trim_start_matches('0');
    if significant.is_empty() {
        return Ok(Some(0));
    }
    if coefficient.starts_with('-') {
        return if sdk_source < 0.0 && java_sdk_source < 0.0 {
            Ok(None)
        } else {
            Err(Rejection::SdkUnderflow)
        };
    }

    let exponent = exponent.parse::<i64>().map_err(|_| {
        if exponent.starts_with('-') {
            Rejection::NonIntegralMilliseconds
        } else {
            Rejection::OutOfRange
        }
    })?;
    let fractional_digits = coefficient
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.len());
    let trimmed = significant.trim_end_matches('0');
    let trailing_zeros = significant.len() - trimmed.len();
    let shift = i128::from(exponent) + 3 - fractional_digits as i128 + trailing_zeros as i128;
    if shift < 0 {
        return Err(Rejection::NonIntegralMilliseconds);
    }
    if trimmed.len() as i128 + shift > 10 {
        return Err(Rejection::OutOfRange);
    }
    let mut milliseconds = trimmed
        .bytes()
        .fold(0i64, |value, digit| value * 10 + i64::from(digit - b'0'));
    for _ in 0..shift {
        milliseconds *= 10;
    }
    let milliseconds = i32::try_from(milliseconds).map_err(|_| Rejection::OutOfRange)?;
    let exported = f64::from(milliseconds) / 1000.0;
    if source != exported || sdk_source != exported as f32 {
        return Err(Rejection::ExportPrecision);
    }
    Ok(Some(milliseconds))
}

struct T156<'a>(Vec<(String, &'a RawValue)>);

impl<'a> T156<'a> {
    fn last(&self, key: &str) -> Option<&'a str> {
        self.0
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.get())
    }
}

impl<'de> Deserialize<'de> for T156<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct T045;

        impl<'de> Visitor<'de> for T045 {
            type Value = T156<'de>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a runtime motion object")
            }

            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
                let mut fields = Vec::new();
                while let Some(field) = map.next_entry()? {
                    fields.push(field);
                }
                Ok(T156(fields))
            }
        }

        deserializer.deserialize_map(T045)
    }
}

fn f690(token: &str) -> bool {
    let (coefficient, exponent) = token.split_once(['e', 'E']).unwrap_or((token, "0"));
    if coefficient.starts_with('-') {
        return false;
    }
    let fractional_digits = coefficient
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.len());
    let mut found_three = false;
    let mut trailing_zeros = 0usize;
    for digit in coefficient.bytes().filter(|digit| *digit != b'.') {
        if found_three {
            if digit != b'0' {
                return false;
            }
            trailing_zeros += 1;
        } else if digit == b'3' {
            found_three = true;
        } else if digit != b'0' {
            return false;
        }
    }
    if !found_three {
        return false;
    }

    let (negative, magnitude) = if let Some(magnitude) = exponent.strip_prefix('-') {
        (true, magnitude)
    } else {
        (false, exponent.strip_prefix('+').unwrap_or(exponent))
    };
    let Some(magnitude) = magnitude.bytes().try_fold(0usize, |value, digit| {
        value
            .checked_mul(10)?
            .checked_add(usize::from(digit - b'0'))
    }) else {
        return false;
    };
    if fractional_digits >= trailing_zeros {
        (!negative || magnitude == 0) && magnitude == fractional_digits - trailing_zeros
    } else {
        negative && magnitude == trailing_zeros - fractional_digits
    }
}
