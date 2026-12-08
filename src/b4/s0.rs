use del2d::m5;

use super::{T040, T212, f140, f156, f343};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct T043 {
    pub(super) relative: bool,
    pub(super) invert: bool,
    pub(super) level: f64,
}

struct T074 {
    min: f64,
    max: f64,
    p: [f64; 2],
    multiply: bool,
}

fn f580(members: &[T074], eye: [f64; 2], relative: bool, invert: bool) -> Option<T043> {
    let mut level = None;
    for m in members {
        let width = m.max - m.min;
        for p in m.p {
            for b in eye {
                let close = 1.0 - b;
                let target_delta = match (relative, invert) {
                    (true, false) => -width * close,
                    (true, true) => width * close,
                    (false, false) => (m.min - p) + width * b,
                    (false, true) => (m.max - p) - width * b,
                };
                let sdk_delta = if m.multiply { -p * close } else { b - p };
                if target_delta == 0.0 {
                    if sdk_delta != 0.0 {
                        return None;
                    }
                    continue;
                }
                let required = sdk_delta / target_delta;
                if !(0.0..=1.0).contains(&required) || level.is_some_and(|l| l != required) {
                    return None;
                }
                level = Some(required);
            }
        }
    }
    Some(T043 {
        relative,
        invert,
        level: 100.0 * level.unwrap_or(1.0),
    })
}

pub(super) fn f423(
    parameters: Option<&[T040<'_>]>,
    metadata: &T212,
    curves: &[m5::T128],
    eye: Option<&m5::T085>,
    lip: Option<&m5::T085>,
) -> Option<T043> {
    let parameters = parameters?;
    let eye = eye?;
    if !metadata.eye_blink_source_qualified
        || metadata.global_fade.fade_in_msec != 0
        || metadata.global_fade.fade_out_msec != 0
        || f156(&eye.points).any(|b| !(0.0..=1.0).contains(&b))
    {
        return None;
    }
    let counts = f343(parameters, eye, lip)?;
    let b = f140(&eye.points).map_or([0.0, 1.0], |b| [b; 2]);
    let mut members = Vec::with_capacity(counts.len());
    for id in &eye.parameter_ids {
        let parameter = parameters.iter().find(|parameter| parameter.id == id)?;
        let min = f64::from(parameter.min);
        let max = f64::from(parameter.max);
        let default = f64::from(parameter.default);
        let width = max - min;
        let error = 16.0 * f64::from(f32::EPSILON) * min.abs().max(max.abs()).max(width).max(1.0);
        if parameter.repeat
            || !width.is_finite()
            || width <= 0.0
            || !(min..=max).contains(&default)
            || error > 0.001
        {
            return None;
        }
        let keyed = curves.iter().find(|curve| curve.parameter_id == *id);
        let p = if let Some(curve) = keyed {
            if curve.fade_in_msec.is_some_and(|fade| fade != 0)
                || curve.fade_out_msec.is_some_and(|fade| fade != 0)
                || f156(&curve.points).any(|v| !(min..=max).contains(&v))
            {
                return None;
            }
            f140(&curve.points).map_or([min, max], |v| [v; 2])
        } else {
            [default; 2]
        };
        members.push(T074 {
            min,
            max,
            p,
            multiply: keyed.is_some() && counts[parameter.id] == 1,
        });
    }

    let usual = f580(&members, b, true, false);
    if usual.is_some_and(|mode| mode.level == 100.0) {
        return None;
    }
    let prefer_relative = members.iter().any(|f342| f342.multiply);
    for relative in [prefer_relative, !prefer_relative] {
        for invert in [false, true] {
            let mode = if relative && !invert {
                usual
            } else {
                f580(&members, b, relative, invert)
            };
            if mode.is_some() {
                return mode;
            }
        }
    }
    None
}
