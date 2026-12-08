use super::{K071, T008, f432};

type T143 = (f64, f64);

fn f180(a: T143, b: T143, p: T143) -> f64 {
    if a < b {
        (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
    } else {
        -((a.0 - b.0) * (p.1 - b.1) - (a.1 - b.1) * (p.0 - b.0))
    }
}

fn top_left(a: T143, b: T143) -> bool {
    b.1 < a.1 || (b.1 == a.1 && b.0 > a.0)
}

fn covered(edge_value: f64, inclusive_edge: bool) -> bool {
    edge_value > 0.0 || (edge_value == 0.0 && inclusive_edge)
}

fn f041(rgba: &[u8], width: u32, height: u32, u: f64, v: f64) -> u8 {
    let x = u * f64::from(width) - 0.5;
    let y = v * f64::from(height) - 0.5;
    let x0 = x.floor() as i64;
    let y0 = y.floor() as i64;
    let fx = x - x.floor();
    let fy = y - y.floor();
    let texel = |px: i64, py: i64| -> f64 {
        if px < 0 || py < 0 || px >= i64::from(width) || py >= i64::from(height) {
            return 0.0;
        }
        f64::from(rgba[((py as usize * width as usize + px as usize) * 4) + 3])
    };
    let a0 = texel(x0, y0) * (1.0 - fx) + texel(x0.saturating_add(1), y0) * fx;
    let a1 = texel(x0, y0.saturating_add(1)) * (1.0 - fx)
        + texel(x0.saturating_add(1), y0.saturating_add(1)) * fx;
    (a0 * (1.0 - fy) + a1 * fy).round().clamp(0.0, 255.0) as u8
}

pub(super) fn f001(
    mask: &mut [u8],
    target_rect: (i32, i32, u32, u32),
    source: &T008,
    rgba: &[u8],
    texture_width: u32,
    texture_height: u32,
) -> bool {
    let (left, top, width, height) = target_rect;
    let Some(pixel_count) = (width as usize).checked_mul(height as usize) else {
        return false;
    };
    let Some(texture_len) = (texture_width as usize)
        .checked_mul(texture_height as usize)
        .and_then(|count| count.checked_mul(4))
    else {
        return false;
    };
    if mask.len() != pixel_count
        || width == 0
        || height == 0
        || texture_width == 0
        || texture_height == 0
        || rgba.len() < texture_len
        || source.canvas_positions.len() < 6
        || source.canvas_positions.len() != source.uvs.len()
        || !source.canvas_positions.len().is_multiple_of(2)
    {
        return false;
    }

    let vertex_count = source.uvs.len() / 2;
    let rect_left = f64::from(left);
    let rect_top = f64::from(top);
    let rect_right = rect_left + f64::from(width);
    let rect_bottom = rect_top + f64::from(height);
    let mut valid_triangle_seen = false;

    for triangle in source.indices.as_chunks::<3>().0 {
        let [Ok(ia), Ok(ib), Ok(ic)] = [triangle[0], triangle[1], triangle[2]].map(usize::try_from)
        else {
            continue;
        };
        if ia >= vertex_count || ib >= vertex_count || ic >= vertex_count {
            continue;
        }
        let positions = &source.canvas_positions;
        let uvs = &source.uvs;
        let coords = [
            (positions[2 * ia], positions[2 * ia + 1]),
            (positions[2 * ib], positions[2 * ib + 1]),
            (positions[2 * ic], positions[2 * ic + 1]),
        ];
        let uv = [
            (uvs[2 * ia], uvs[2 * ia + 1]),
            (uvs[2 * ib], uvs[2 * ib + 1]),
            (uvs[2 * ic], uvs[2 * ic + 1]),
        ];
        if coords
            .iter()
            .any(|&(x, y)| !x.is_finite() || !y.is_finite())
            || uv.iter().any(|&(u, v)| !u.is_finite() || !v.is_finite())
        {
            continue;
        }
        let denominator = f432(coords[0], coords[1], coords[2]);
        if !denominator.is_finite() || denominator.abs() <= K071 {
            continue;
        }
        if source.psd_culling && denominator < 0.0 {
            continue;
        }
        valid_triangle_seen = true;

        let [a, mut b, mut c] = coords.map(|(x, y)| (f64::from(x), f64::from(y)));
        let [uv_a, mut uv_b, mut uv_c] = uv.map(|(u, v)| (f64::from(u), f64::from(v)));
        if denominator < 0.0 {
            std::mem::swap(&mut b, &mut c);
            std::mem::swap(&mut uv_b, &mut uv_c);
        }
        let area = f180(a, b, c);
        let start_x = a.0.min(b.0).min(c.0).floor().max(rect_left);
        let start_y = a.1.min(b.1).min(c.1).floor().max(rect_top);
        let end_x = a.0.max(b.0).max(c.0).ceil().min(rect_right);
        let end_y = a.1.max(b.1).max(c.1).ceil().min(rect_bottom);
        if start_x >= end_x || start_y >= end_y {
            continue;
        }
        let (start_x, end_x) = ((start_x - rect_left) as usize, (end_x - rect_left) as usize);
        let (start_y, end_y) = ((start_y - rect_top) as usize, (end_y - rect_top) as usize);

        for y in start_y..end_y {
            for x in start_x..end_x {
                let p = (rect_left + x as f64 + 0.5, rect_top + y as f64 + 0.5);
                let (ea, eb, ec) = (f180(b, c, p), f180(c, a, p), f180(a, b, p));
                if !covered(ea, top_left(b, c))
                    || !covered(eb, top_left(c, a))
                    || !covered(ec, top_left(a, b))
                {
                    continue;
                }
                let u = (ea * uv_a.0 + eb * uv_b.0 + ec * uv_c.0) / area;
                let v = (ea * uv_a.1 + eb * uv_b.1 + ec * uv_c.1) / area;
                let alpha = f041(rgba, texture_width, texture_height, u, v);
                let dst = &mut mask[y * width as usize + x];
                *dst += ((u16::from(alpha) * u16::from(255 - *dst) + 127) / 255) as u8;
            }
        }
    }
    valid_triangle_seen
}
