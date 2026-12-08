use super::*;

pub(super) fn f682(textures: &[T239], options: &T025) -> Result<(), T024> {
    if options.synthetic_psd.is_none() && !options.embed_synthetic_layers {
        return Ok(());
    }
    if textures.is_empty() {
        if options.synthetic_psd.is_none() {
            return Ok(());
        }
        return Err(T024::SyntheticPsdNoTextures);
    }
    if textures.len() > K064 {
        return Err(T024::SyntheticPsdTextureCount {
            actual: textures.len(),
            limit: K064,
        });
    }
    for (texture_index, texture) in textures.iter().enumerate() {
        if texture.png_bytes.len() > K065 {
            return Err(T024::SyntheticPsdTextureBytes {
                texture_index,
                actual: texture.png_bytes.len(),
                limit: K065,
            });
        }
        let pixels = u64::from(texture.width) * u64::from(texture.height);
        if texture.width == 0
            || texture.height == 0
            || texture.width > K066
            || texture.height > K066
            || pixels > K067
        {
            return Err(T024::SyntheticPsdTextureDimensions {
                texture_index,
                width: texture.width,
                height: texture.height,
                max_dimension: K066,
                max_pixels: K067,
            });
        }
    }

    Ok(())
}

pub(super) fn f353(x: f32, y: f32, ppu: f32, origin_x: f32, origin_y: f32) -> (f32, f32) {
    (x * ppu + origin_x, y * ppu + origin_y)
}

pub(super) fn f354(points: &[f32], ppu: f32, origin_x: f32, origin_y: f32) -> Vec<f32> {
    let mut out = Vec::with_capacity(points.len());
    for pair in points.as_chunks::<2>().0 {
        let (x, y) = f353(pair[0], pair[1], ppu, origin_x, origin_y);
        out.extend([x, y]);
    }
    out
}

pub(super) fn f617(affine: T001, x: f32, y: f32) -> (f32, f32) {
    (
        affine.m00 * x + affine.m01 * y + affine.m02,
        affine.m10 * x + affine.m11 * y + affine.m12,
    )
}

pub(super) fn f341(mut values: Vec<f32>) -> Option<f32> {
    values.retain(|value| value.is_finite());
    if values.is_empty() {
        return None;
    }
    values.sort_by(|a, b| a.total_cmp(b));
    Some(values[values.len() / 2])
}

pub(super) fn f107(
    min_x: f32,
    min_y: f32,
    max_x: f32,
    max_y: f32,
    document_width: u32,
    document_height: u32,
) -> Option<(i32, i32, u32, u32)> {
    if document_width == 0 || document_height == 0 {
        return None;
    }
    if !min_x.is_finite() || !min_y.is_finite() || !max_x.is_finite() || !max_y.is_finite() {
        return None;
    }
    if max_x <= min_x || max_y <= min_y {
        return None;
    }

    let doc_w = document_width as f32;
    let doc_h = document_height as f32;
    if max_x <= 0.0 || max_y <= 0.0 || min_x >= doc_w || min_y >= doc_h {
        return None;
    }

    let left = min_x.floor().max(0.0);
    let top = min_y.floor().max(0.0);
    let right = max_x.ceil().min(doc_w);
    let bottom = max_y.ceil().min(doc_h);
    if right <= left || bottom <= top {
        return None;
    }
    let width = (right - left).max(1.0) as u32;
    let height = (bottom - top).max(1.0) as u32;
    if u64::from(width) * u64::from(height) > K063 {
        return None;
    }

    Some((left as i32, top as i32, width, height))
}

pub(super) fn f465(
    min_x: f32,
    min_y: f32,
    max_x: f32,
    max_y: f32,
    document_width: u32,
    document_height: u32,
) -> bool {
    if document_width == 0 || document_height == 0 {
        return false;
    }
    if !min_x.is_finite() || !min_y.is_finite() || !max_x.is_finite() || !max_y.is_finite() {
        return false;
    }
    let raw_w = max_x - min_x;
    let raw_h = max_y - min_y;
    if raw_w <= 0.0 || raw_h <= 0.0 {
        return false;
    }

    let doc_w = document_width as f32;
    let doc_h = document_height as f32;
    if raw_w > doc_w * 1.5 || raw_h > doc_h * 1.5 {
        return false;
    }
    let center_x = (min_x + max_x) * 0.5;
    let center_y = (min_y + max_y) * 0.5;
    if center_x < -doc_w * 0.5
        || center_x > doc_w * 1.5
        || center_y < -doc_h * 0.5
        || center_y > doc_h * 1.5
    {
        return false;
    }

    let left = min_x.floor().max(0.0);
    let top = min_y.floor().max(0.0);
    let right = max_x.ceil().min(doc_w);
    let bottom = max_y.ceil().min(doc_h);
    if right <= left || bottom <= top {
        return false;
    }
    let width = (right - left).max(1.0) as u32;
    let height = (bottom - top).max(1.0) as u32;
    width < document_width || height < document_height
}

pub(super) fn f555(
    min_x: f32,
    min_y: f32,
    max_x: f32,
    max_y: f32,
    document_width: u32,
    document_height: u32,
) -> Option<(i32, i32, u32, u32)> {
    f465(min_x, min_y, max_x, max_y, document_width, document_height).then_some(())?;
    f107(min_x, min_y, max_x, max_y, document_width, document_height)
}

pub(super) fn f278(
    mesh_indices: &[i32],
    mesh_canvas_positions: &[f32],
) -> Option<(f32, f32, f32, f32)> {
    if mesh_canvas_positions.len() < 4 || !mesh_canvas_positions.len().is_multiple_of(2) {
        return None;
    }

    let vertex_count = mesh_canvas_positions.len() / 2;
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;

    let mut add_vertex = |vertex_index: usize| {
        if vertex_index >= vertex_count {
            return false;
        }
        let x = mesh_canvas_positions[vertex_index * 2];
        let y = mesh_canvas_positions[vertex_index * 2 + 1];
        if !x.is_finite() || !y.is_finite() {
            return false;
        }
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
        true
    };

    let mut used_indexed_vertices = false;
    for &index in mesh_indices {
        if index >= 0 && add_vertex(index as usize) {
            used_indexed_vertices = true;
        }
    }
    if !used_indexed_vertices {
        for vertex_index in 0..vertex_count {
            add_vertex(vertex_index);
        }
    }

    if !min_x.is_finite() || !min_y.is_finite() || !max_x.is_finite() || !max_y.is_finite() {
        return None;
    }
    Some((min_x, min_y, max_x, max_y))
}

pub(super) fn f345(
    mesh_indices: &[i32],
    mesh_canvas_positions: &[f32],
    atlas_bbox_width: u32,
    atlas_bbox_height: u32,
    crop_left: u32,
    crop_top: u32,
    document_width: u32,
    document_height: u32,
    crop_width: u32,
    crop_height: u32,
) -> Option<(i32, i32, u32, u32)> {
    if atlas_bbox_width == 0 || atlas_bbox_height == 0 || crop_width == 0 || crop_height == 0 {
        return None;
    }

    let (min_x, min_y, max_x, max_y) = f278(mesh_indices, mesh_canvas_positions)?;
    let mesh_width = max_x - min_x;
    let mesh_height = max_y - min_y;
    if mesh_width <= 0.0 || mesh_height <= 0.0 {
        return None;
    }

    let crop_right = crop_left.checked_add(crop_width)?;
    let crop_bottom = crop_top.checked_add(crop_height)?;
    let x0 = min_x + mesh_width * (crop_left as f32 / atlas_bbox_width as f32);
    let y0 = min_y + mesh_height * (crop_top as f32 / atlas_bbox_height as f32);
    let x1 = min_x + mesh_width * (crop_right as f32 / atlas_bbox_width as f32);
    let y1 = min_y + mesh_height * (crop_bottom as f32 / atlas_bbox_height as f32);

    f555(x0, y0, x1, y1, document_width, document_height)
}

pub(super) fn f007(
    atlas_to_document: T001,
    atlas_x: u32,
    atlas_y: u32,
    width: u32,
    height: u32,
    document_width: u32,
    document_height: u32,
    median_scale: Option<f32>,
) -> Option<(i32, i32, u32, u32)> {
    if width == 0 || height == 0 {
        return None;
    }
    let left = atlas_x as f32;
    let top = atlas_y as f32;
    let right = atlas_x.checked_add(width)? as f32;
    let bottom = atlas_y.checked_add(height)? as f32;
    let corners = [
        f617(atlas_to_document, left, top),
        f617(atlas_to_document, right, top),
        f617(atlas_to_document, left, bottom),
        f617(atlas_to_document, right, bottom),
    ];

    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for (x, y) in corners {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }

    if let Some(median_scale) = median_scale {
        let sx = ((max_x - min_x) / width as f32).abs();
        let sy = ((max_y - min_y) / height as f32).abs();
        if sx < median_scale * 0.25
            || sx > median_scale * 4.0
            || sy < median_scale * 0.25
            || sy > median_scale * 4.0
        {
            return None;
        }
    }

    f555(min_x, min_y, max_x, max_y, document_width, document_height)
}

pub(super) fn f219(
    context: T236,
    crop_width: u32,
    crop_height: u32,
    document_width: u32,
    document_height: u32,
) -> Option<(i32, i32, u32, u32)> {
    if crop_width == 0 || crop_height == 0 || document_width == 0 || document_height == 0 {
        return None;
    }
    let scale = context.median_scale.unwrap_or(1.0).clamp(1.0, 256.0);
    let mut width = (crop_width as f32 * scale).round().max(1.0) as u32;
    let mut height = (crop_height as f32 * scale).round().max(1.0) as u32;
    let max_w = document_width.saturating_sub(1).max(1);
    let max_h = document_height.saturating_sub(1).max(1);
    if width > max_w || height > max_h {
        let shrink = (max_w as f32 / width as f32).min(max_h as f32 / height as f32);
        width = (width as f32 * shrink).floor().max(1.0) as u32;
        height = (height as f32 * shrink).floor().max(1.0) as u32;
    }
    if u64::from(width) * u64::from(height) > K063 {
        return None;
    }

    let (center_x, center_y) = context
        .fallback_center
        .unwrap_or((document_width as f32 * 0.5, document_height as f32 * 0.5));
    let max_x = document_width.saturating_sub(width) as f32;
    let max_y = document_height.saturating_sub(height) as f32;
    let x = (center_x - width as f32 * 0.5).floor().clamp(0.0, max_x);
    let y = (center_y - height as f32 * 0.5).floor().clamp(0.0, max_y);

    Some((x as i32, y as i32, width, height))
}

pub(super) fn f504(
    rgba: &[u8],
    src_width: u32,
    src_height: u32,
    dst_width: u32,
    dst_height: u32,
) -> Option<Vec<u8>> {
    if src_width == 0 || src_height == 0 || dst_width == 0 || dst_height == 0 {
        return None;
    }
    let src_len = (src_width as usize)
        .checked_mul(src_height as usize)
        .and_then(|count| count.checked_mul(4))?;
    if rgba.len() < src_len {
        return None;
    }
    if src_width == dst_width && src_height == dst_height {
        return Some(rgba[..src_len].to_vec());
    }

    let dst_len = (dst_width as usize)
        .checked_mul(dst_height as usize)
        .and_then(|count| count.checked_mul(4))?;
    let mut out = vec![0u8; dst_len];
    let src_stride = src_width as usize * 4;
    let dst_stride = dst_width as usize * 4;
    for dst_y in 0..dst_height as usize {
        let src_y = dst_y * src_height as usize / dst_height as usize;
        for dst_x in 0..dst_width as usize {
            let src_x = dst_x * src_width as usize / dst_width as usize;
            let src_offset = src_y * src_stride + src_x * 4;
            let dst_offset = dst_y * dst_stride + dst_x * 4;
            out[dst_offset..dst_offset + 4].copy_from_slice(&rgba[src_offset..src_offset + 4]);
        }
    }

    Some(out)
}

pub(super) fn f581(mut a: [[f32; 3]; 3], mut b: [f32; 3]) -> Option<[f32; 3]> {
    for pivot in 0..3 {
        let mut best = pivot;
        for row in (pivot + 1)..3 {
            if a[row][pivot].abs() > a[best][pivot].abs() {
                best = row;
            }
        }
        if a[best][pivot].abs() < 1e-8 {
            return None;
        }
        if best != pivot {
            a.swap(best, pivot);
            b.swap(best, pivot);
        }
        let div = a[pivot][pivot];
        for col in pivot..3 {
            a[pivot][col] /= div;
        }
        b[pivot] /= div;
        for row in 0..3 {
            if row == pivot {
                continue;
            }
            let factor = a[row][pivot];
            if factor.abs() < 1e-8 {
                continue;
            }
            for col in pivot..3 {
                a[row][col] -= factor * a[pivot][col];
            }
            b[row] -= factor * b[pivot];
        }
    }
    Some(b)
}

pub(super) fn f136(
    uvs: &[f32],
    canvas_positions: &[f32],
    n_verts: usize,
    atlas_w: f32,
    atlas_h: f32,
) -> T001 {
    if n_verts == 0 {
        return T001 {
            m00: 1.0,
            m01: 0.0,
            m02: 0.0,
            m10: 0.0,
            m11: 1.0,
            m12: 0.0,
        };
    }

    let mut sum_xx = 0.0f32;
    let mut sum_xy = 0.0f32;
    let mut sum_yy = 0.0f32;
    let mut sum_x = 0.0f32;
    let mut sum_y = 0.0f32;
    let mut sum_cx = 0.0f32;
    let mut sum_cy = 0.0f32;
    let mut sum_xcx = 0.0f32;
    let mut sum_ycx = 0.0f32;
    let mut sum_xcy = 0.0f32;
    let mut sum_ycy = 0.0f32;

    for i in 0..n_verts {
        let x = uvs[i * 2] * atlas_w;
        let y = uvs[i * 2 + 1] * atlas_h;
        let cx = canvas_positions.get(i * 2).copied().unwrap_or(0.0);
        let cy = canvas_positions.get(i * 2 + 1).copied().unwrap_or(0.0);
        sum_xx += x * x;
        sum_xy += x * y;
        sum_yy += y * y;
        sum_x += x;
        sum_y += y;
        sum_cx += cx;
        sum_cy += cy;
        sum_xcx += x * cx;
        sum_ycx += y * cx;
        sum_xcy += x * cy;
        sum_ycy += y * cy;
    }

    let normal = [
        [sum_xx, sum_xy, sum_x],
        [sum_xy, sum_yy, sum_y],
        [sum_x, sum_y, n_verts as f32],
    ];

    if let (Some(sol_x), Some(sol_y)) = (
        f581(normal, [sum_xcx, sum_ycx, sum_cx]),
        f581(normal, [sum_xcy, sum_ycy, sum_cy]),
    ) {
        return T001 {
            m00: sol_x[0],
            m01: sol_x[1],
            m02: sol_x[2],
            m10: sol_y[0],
            m11: sol_y[1],
            m12: sol_y[2],
        };
    }

    if n_verts < 2 {
        return T001 {
            m00: 1.0,
            m01: 0.0,
            m02: 0.0,
            m10: 0.0,
            m11: 1.0,
            m12: 0.0,
        };
    }
    let mut best_dx = 0.0_f32;
    let mut best_pair: Option<(usize, usize)> = None;
    for a in 0..n_verts.min(8) {
        for b in (a + 1)..n_verts.min(8) {
            let ax = uvs[a * 2] * atlas_w;
            let bx = uvs[b * 2] * atlas_w;
            let ay = uvs[a * 2 + 1] * atlas_h;
            let by = uvs[b * 2 + 1] * atlas_h;
            let spread = (bx - ax).abs() + (by - ay).abs();
            if spread > best_dx {
                best_dx = spread;
                best_pair = Some((a, b));
            }
        }
    }
    let (ia, ib) = best_pair.unwrap_or((0, 1.min(n_verts - 1)));
    let ax = uvs[ia * 2] * atlas_w;
    let bx = uvs[ib * 2] * atlas_w;
    let ay = uvs[ia * 2 + 1] * atlas_h;
    let by = uvs[ib * 2 + 1] * atlas_h;
    let cx_a = canvas_positions[ia * 2];
    let cx_b = canvas_positions[ib * 2];
    let cy_a = canvas_positions[ia * 2 + 1];
    let cy_b = canvas_positions[ib * 2 + 1];

    let dx_atlas = bx - ax;
    let dy_atlas = by - ay;
    let m00 = if dx_atlas.abs() > 1e-6 {
        (cx_b - cx_a) / dx_atlas
    } else {
        1.0
    };
    let m11 = if dy_atlas.abs() > 1e-6 {
        (cy_b - cy_a) / dy_atlas
    } else {
        1.0
    };
    let m02 = cx_a - m00 * ax;
    let m12 = cy_a - m11 * ay;
    T001 {
        m00,
        m01: 0.0,
        m02,
        m10: 0.0,
        m11,
        m12,
    }
}

pub(super) fn f161(
    texture_index: usize,
    texture_png_bytes: &[u8],
    expected_width: u32,
    expected_height: u32,
) -> Result<(u32, u32, Vec<u8>), T024> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(texture_png_bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);

    let mut reader = decoder
        .read_info()
        .map_err(|err| T024::SyntheticPsdPngDecode {
            texture_index,
            message: err.to_string(),
        })?;
    let header_info = reader.info();
    if header_info.width != expected_width || header_info.height != expected_height {
        return Err(T024::SyntheticPsdTextureDimensionMismatch {
            texture_index,
            expected_width,
            expected_height,
            actual_width: header_info.width,
            actual_height: header_info.height,
        });
    }
    let expected_len = f211(texture_index, expected_width, expected_height)?;
    let output_buffer_size = reader.output_buffer_size();
    if output_buffer_size > expected_len {
        return Err(T024::SyntheticPsdPngDecode {
            texture_index,
            message: format!(
                "decoded PNG buffer too large for declared texture dimensions: limit {expected_len}, got {output_buffer_size}"
            ),
        });
    }
    let mut pixels = vec![0u8; output_buffer_size];
    let info = reader
        .next_frame(&mut pixels)
        .map_err(|err| T024::SyntheticPsdPngDecode {
            texture_index,
            message: err.to_string(),
        })?;
    pixels.truncate(info.buffer_size());

    let rgba = match info.color_type {
        png::ColorType::Rgba => pixels,
        png::ColorType::Rgb => {
            let mut rgba = Vec::with_capacity((info.width as usize) * (info.height as usize) * 4);
            for rgb in pixels.as_chunks::<3>().0 {
                rgba.push(rgb[0]);
                rgba.push(rgb[1]);
                rgba.push(rgb[2]);
                rgba.push(255);
            }
            rgba
        }
        png::ColorType::GrayscaleAlpha => {
            let mut rgba = Vec::with_capacity((info.width as usize) * (info.height as usize) * 4);
            for ga in pixels.as_chunks::<2>().0 {
                rgba.push(ga[0]);
                rgba.push(ga[0]);
                rgba.push(ga[0]);
                rgba.push(ga[1]);
            }
            rgba
        }
        png::ColorType::Grayscale => {
            let mut rgba = Vec::with_capacity((info.width as usize) * (info.height as usize) * 4);
            for &g in &pixels {
                rgba.push(g);
                rgba.push(g);
                rgba.push(g);
                rgba.push(255);
            }
            rgba
        }
        png::ColorType::Indexed => {
            return Err(T024::SyntheticPsdPngDecode {
                texture_index,
                message: "indexed PNG was not expanded".to_string(),
            });
        }
    };

    if rgba.len() != expected_len {
        return Err(T024::SyntheticPsdPngDecode {
            texture_index,
            message: format!(
                "unexpected RGBA byte count: expected {expected_len}, got {}",
                rgba.len()
            ),
        });
    }

    Ok((info.width, info.height, rgba))
}

pub(super) fn f613(value: u32) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

pub(super) fn f197(
    texture_index: usize,
    layer_index: usize,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> Result<Vec<u8>, T024> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|err| T024::SyntheticPsdPngEncode {
                texture_index,
                layer_index,
                message: err.to_string(),
            })?;
        writer
            .write_image_data(rgba)
            .map_err(|err| T024::SyntheticPsdPngEncode {
                texture_index,
                layer_index,
                message: err.to_string(),
            })?;
    }
    Ok(out)
}

pub(super) fn f430(points: &[f32]) -> Option<(f32, f32, f32, f32)> {
    if points.len() < 2 || !points.len().is_multiple_of(2) {
        return None;
    }
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for pair in points.as_chunks::<2>().0 {
        let x = pair[0];
        let y = pair[1];
        if !x.is_finite() || !y.is_finite() {
            continue;
        }
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    if min_x.is_finite() {
        Some((min_x, min_y, max_x, max_y))
    } else {
        None
    }
}

pub(super) fn f037(b: (f32, f32, f32, f32)) -> f32 {
    (b.2 - b.0).abs().max((b.3 - b.1).abs())
}

pub(super) fn f577(points: &mut [f32], shift_x: f32, shift_y: f32) {
    debug_assert_eq!(points.len() % 2, 0);
    if shift_x.abs() <= f32::EPSILON && shift_y.abs() <= f32::EPSILON {
        return;
    }
    for pair in points.as_chunks_mut::<2>().0 {
        pair[0] += shift_x;
        pair[1] += shift_y;
    }
}

pub(super) fn f381(rgba: &[u8], width: u32, height: u32) -> Option<(u32, u32, u32, u32)> {
    if width == 0 || height == 0 {
        return None;
    }

    let expected_len = (width as usize)
        .checked_mul(height as usize)
        .and_then(|count| count.checked_mul(4))?;
    if rgba.len() < expected_len {
        return None;
    }

    let mut min_x = width;
    let mut min_y = height;
    let mut max_x = 0u32;
    let mut max_y = 0u32;
    let mut found = false;
    let width_usize = width as usize;

    for y in 0..height as usize {
        let row_start = y * width_usize * 4;
        for x in 0..width_usize {
            let alpha = rgba[row_start + x * 4 + 3];
            if alpha == 0 {
                continue;
            }

            let x_u32 = x as u32;
            let y_u32 = y as u32;
            min_x = min_x.min(x_u32);
            min_y = min_y.min(y_u32);
            max_x = max_x.max(x_u32);
            max_y = max_y.max(y_u32);
            found = true;
        }
    }

    found.then_some((
        min_x,
        min_y,
        max_x.saturating_add(1),
        max_y.saturating_add(1),
    ))
}

pub(super) fn f151(
    rgba: &[u8],
    src_width: u32,
    src_height: u32,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> Option<Vec<u8>> {
    if width == 0 || height == 0 {
        return None;
    }
    if x.checked_add(width)? > src_width || y.checked_add(height)? > src_height {
        return None;
    }

    let src_len = (src_width as usize)
        .checked_mul(src_height as usize)
        .and_then(|count| count.checked_mul(4))?;
    if rgba.len() < src_len {
        return None;
    }

    let dst_stride = (width as usize).checked_mul(4)?;
    let dst_len = dst_stride.checked_mul(height as usize)?;
    let mut out = vec![0u8; dst_len];

    let src_stride = (src_width as usize).checked_mul(4)?;
    for row in 0..height as usize {
        let src_offset = ((y as usize + row) * src_stride) + (x as usize * 4);
        let dst_offset = row * dst_stride;
        out[dst_offset..dst_offset + dst_stride]
            .copy_from_slice(&rgba[src_offset..src_offset + dst_stride]);
    }

    Some(out)
}

pub(super) const K071: f32 = 1e-8;

pub(super) fn f432(a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> f32 {
    (b.1 - c.1) * (a.0 - c.0) + (c.0 - b.0) * (a.1 - c.1)
}

pub(super) fn f431(
    mesh_indices: &[i32],
    mesh_canvas_positions: &[f32],
) -> (bool, Option<(f32, f32, f32, f32)>) {
    let mut rejected = false;
    let mut bounds: Option<(f32, f32, f32, f32)> = None;
    for &[a, b, c] in mesh_indices.as_chunks::<3>().0 {
        let [Some((ax, ay)), Some((bx, by)), Some((cx, cy))] = [a, b, c].map(|index| {
            let index = usize::try_from(index).ok()?;
            let x = *mesh_canvas_positions.get(index.checked_mul(2)?)?;
            let y = *mesh_canvas_positions.get(index.checked_mul(2)?.checked_add(1)?)?;
            (x.is_finite() && y.is_finite()).then_some((x, y))
        }) else {
            continue;
        };
        let denominator = f432((ax, ay), (bx, by), (cx, cy));
        if !denominator.is_finite() || denominator.abs() <= K071 {
            continue;
        }
        if denominator < 0.0 {
            rejected = true;
            continue;
        }
        let (min_x, min_y) = (ax.min(bx).min(cx), ay.min(by).min(cy));
        let (max_x, max_y) = (ax.max(bx).max(cx), ay.max(by).max(cy));
        bounds = Some(match bounds {
            Some((x0, y0, x1, y1)) => (x0.min(min_x), y0.min(min_y), x1.max(max_x), y1.max(max_y)),
            None => (min_x, min_y, max_x, max_y),
        });
    }
    (rejected, bounds)
}

pub(super) fn f464(
    texture_rgba: &[u8],
    texture_width: u32,
    texture_height: u32,
    document_width: u32,
    document_height: u32,
    mesh_indices: &[i32],
    mesh_uvs: &[f32],
    mesh_canvas_positions: &[f32],
    cull_backfaces: bool,
    visible_bounds: Option<(f32, f32, f32, f32)>,
) -> Option<(i32, i32, u32, u32, Vec<u8>)> {
    if texture_width == 0
        || texture_height == 0
        || mesh_indices.len() < 3
        || mesh_uvs.len() < 6
        || !mesh_uvs.len().is_multiple_of(2)
        || mesh_canvas_positions.len() < 6
        || !mesh_canvas_positions.len().is_multiple_of(2)
        || mesh_uvs.len() != mesh_canvas_positions.len()
    {
        return None;
    }

    let texture_len = (texture_width as usize)
        .checked_mul(texture_height as usize)
        .and_then(|count| count.checked_mul(4))?;
    if texture_rgba.len() < texture_len {
        return None;
    }

    let vertex_count = mesh_uvs.len() / 2;
    if vertex_count < 3 {
        return None;
    }

    let (min_x, min_y, max_x, max_y) =
        visible_bounds.or_else(|| f278(mesh_indices, mesh_canvas_positions))?;
    let (doc_x, doc_y, doc_w, doc_h) =
        f555(min_x, min_y, max_x, max_y, document_width, document_height)?;

    let raster_pixel_count = u64::from(doc_w).checked_mul(u64::from(doc_h))?;
    if raster_pixel_count == 0 || raster_pixel_count > K063 {
        return None;
    }

    let out_len = (doc_w as usize)
        .checked_mul(doc_h as usize)
        .and_then(|count| count.checked_mul(4))?;
    let mut out = vec![0u8; out_len];

    let layer_left = doc_x as f32;
    let layer_top = doc_y as f32;
    let layer_right = layer_left + doc_w as f32;
    let layer_bottom = layer_top + doc_h as f32;

    let texture_stride = (texture_width as usize).checked_mul(4)?;
    let out_stride = (doc_w as usize).checked_mul(4)?;
    let tex_max_x = texture_width.saturating_sub(1) as f32;
    let tex_max_y = texture_height.saturating_sub(1) as f32;

    let mut valid_triangle_seen = false;
    let mut covered_pixel_seen = false;
    let mut nontransparent_pixel_seen = false;
    const K006: f32 = 1e-5;

    for triangle in mesh_indices.as_chunks::<3>().0 {
        let [a_idx, b_idx, c_idx] = [triangle[0], triangle[1], triangle[2]];
        if a_idx < 0 || b_idx < 0 || c_idx < 0 {
            continue;
        }

        let ia = a_idx as usize;
        let ib = b_idx as usize;
        let ic = c_idx as usize;
        if ia >= vertex_count || ib >= vertex_count || ic >= vertex_count {
            continue;
        }

        let ax = mesh_canvas_positions[ia * 2];
        let ay = mesh_canvas_positions[ia * 2 + 1];
        let bx = mesh_canvas_positions[ib * 2];
        let by = mesh_canvas_positions[ib * 2 + 1];
        let cx = mesh_canvas_positions[ic * 2];
        let cy = mesh_canvas_positions[ic * 2 + 1];

        let ua = mesh_uvs[ia * 2];
        let va = mesh_uvs[ia * 2 + 1];
        let ub = mesh_uvs[ib * 2];
        let vb = mesh_uvs[ib * 2 + 1];
        let uc = mesh_uvs[ic * 2];
        let vc = mesh_uvs[ic * 2 + 1];

        if !ax.is_finite()
            || !ay.is_finite()
            || !bx.is_finite()
            || !by.is_finite()
            || !cx.is_finite()
            || !cy.is_finite()
            || !ua.is_finite()
            || !va.is_finite()
            || !ub.is_finite()
            || !vb.is_finite()
            || !uc.is_finite()
            || !vc.is_finite()
        {
            continue;
        }

        let denominator = f432((ax, ay), (bx, by), (cx, cy));
        if !denominator.is_finite() || denominator.abs() <= K071 {
            continue;
        }
        if cull_backfaces && denominator < 0.0 {
            continue;
        }
        valid_triangle_seen = true;

        let tri_min_x = ax.min(bx).min(cx).floor().max(layer_left);
        let tri_min_y = ay.min(by).min(cy).floor().max(layer_top);
        let tri_max_x = ax.max(bx).max(cx).ceil().min(layer_right);
        let tri_max_y = ay.max(by).max(cy).ceil().min(layer_bottom);
        if tri_max_x <= tri_min_x || tri_max_y <= tri_min_y {
            continue;
        }

        let local_x_start = (tri_min_x - layer_left).max(0.0) as u32;
        let local_y_start = (tri_min_y - layer_top).max(0.0) as u32;
        let local_x_end = (tri_max_x - layer_left).min(doc_w as f32) as u32;
        let local_y_end = (tri_max_y - layer_top).min(doc_h as f32) as u32;
        if local_x_end <= local_x_start || local_y_end <= local_y_start {
            continue;
        }

        for local_y in local_y_start..local_y_end {
            let py = layer_top + local_y as f32 + 0.5;
            let row_offset = local_y as usize * out_stride;
            for local_x in local_x_start..local_x_end {
                let px = layer_left + local_x as f32 + 0.5;

                let w_a = ((by - cy) * (px - cx) + (cx - bx) * (py - cy)) / denominator;
                let w_b = ((cy - ay) * (px - cx) + (ax - cx) * (py - cy)) / denominator;
                let w_c = 1.0 - w_a - w_b;
                if w_a < -K006 || w_b < -K006 || w_c < -K006 {
                    continue;
                }
                if w_a > 1.0 + K006 || w_b > 1.0 + K006 || w_c > 1.0 + K006 {
                    continue;
                }

                let u = (w_a * ua + w_b * ub + w_c * uc).clamp(0.0, 1.0);
                let v = (w_a * va + w_b * vb + w_c * vc).clamp(0.0, 1.0);
                if !u.is_finite() || !v.is_finite() {
                    continue;
                }

                let tex_x = (u * tex_max_x).round().clamp(0.0, tex_max_x) as usize;
                let tex_y = (v * tex_max_y).round().clamp(0.0, tex_max_y) as usize;
                let src_offset = tex_y * texture_stride + tex_x * 4;
                let dst_offset = row_offset + local_x as usize * 4;
                out[dst_offset..dst_offset + 4]
                    .copy_from_slice(&texture_rgba[src_offset..src_offset + 4]);

                covered_pixel_seen = true;
                if texture_rgba[src_offset + 3] > 0 {
                    nontransparent_pixel_seen = true;
                }
            }
        }
    }

    if !valid_triangle_seen || !covered_pixel_seen || !nontransparent_pixel_seen {
        return None;
    }

    Some((doc_x, doc_y, doc_w, doc_h, out))
}

pub(super) fn f215(
    texture_rgba: &[u8],
    texture_width: u32,
    texture_height: u32,
    document_width: u32,
    document_height: u32,
    layer_meta: T232,
    mesh_indices: &[i32],
    mesh_uvs: &[f32],
    mesh_canvas_positions: &[f32],
    atlas_to_document: T001,
    placement_context: T236,
) -> Option<T237> {
    let component_crop = f216(
        texture_rgba,
        texture_width,
        texture_height,
        mesh_indices,
        mesh_uvs,
    )?;
    let (doc_x, doc_y, doc_w, doc_h) = f345(
        mesh_indices,
        mesh_canvas_positions,
        component_crop.uv_bbox_width,
        component_crop.uv_bbox_height,
        component_crop.crop_left,
        component_crop.crop_top,
        document_width,
        document_height,
        component_crop.width,
        component_crop.height,
    )
    .or_else(|| {
        f007(
            atlas_to_document,
            component_crop.atlas_x,
            component_crop.atlas_y,
            component_crop.width,
            component_crop.height,
            document_width,
            document_height,
            placement_context.median_scale,
        )
    })
    .or_else(|| {
        f219(
            placement_context,
            component_crop.width,
            component_crop.height,
            document_width,
            document_height,
        )
    })?;
    let scaled_rgba = f504(
        &component_crop.rgba,
        component_crop.width,
        component_crop.height,
        doc_w,
        doc_h,
    )?;

    Some(T237 {
        meta: layer_meta,
        atlas_origin: None,
        doc_x,
        doc_y,
        width: doc_w,
        height: doc_h,
        rgba: scaled_rgba,
    })
}

pub(super) fn f214(
    texture_rgba: &[u8],
    texture_width: u32,
    texture_height: u32,
    document_width: u32,
    document_height: u32,
    layer_meta: T232,
    mesh_indices: &[i32],
    mesh_uvs: &[f32],
    mesh_canvas_positions: &[f32],
    atlas_to_document: T001,
    placement_context: T236,
    cull_backfaces: bool,
) -> Option<T237> {
    let (rejected, visible_bounds) = if cull_backfaces {
        f431(mesh_indices, mesh_canvas_positions)
    } else {
        (false, None)
    };

    if rejected && visible_bounds.is_none() {
        return Some(f620(
            layer_meta,
            mesh_indices,
            mesh_canvas_positions,
            None,
            document_width,
            document_height,
        ));
    }
    if let Some((doc_x, doc_y, doc_w, doc_h, rgba)) = f464(
        texture_rgba,
        texture_width,
        texture_height,
        document_width,
        document_height,
        mesh_indices,
        mesh_uvs,
        mesh_canvas_positions,
        cull_backfaces,
        if rejected { visible_bounds } else { None },
    ) {
        return Some(T237 {
            meta: layer_meta,
            atlas_origin: None,
            doc_x,
            doc_y,
            width: doc_w,
            height: doc_h,
            rgba,
        });
    }

    if rejected {
        return Some(f620(
            layer_meta,
            mesh_indices,
            mesh_canvas_positions,
            visible_bounds,
            document_width,
            document_height,
        ));
    }

    f215(
        texture_rgba,
        texture_width,
        texture_height,
        document_width,
        document_height,
        layer_meta,
        mesh_indices,
        mesh_uvs,
        mesh_canvas_positions,
        atlas_to_document,
        placement_context,
    )
}

pub(super) fn f620(
    meta: T232,
    mesh_indices: &[i32],
    mesh_canvas_positions: &[f32],
    visible_bounds: Option<(f32, f32, f32, f32)>,
    document_width: u32,
    document_height: u32,
) -> T237 {
    let rect = visible_bounds
        .or_else(|| f278(mesh_indices, mesh_canvas_positions))
        .and_then(|(min_x, min_y, max_x, max_y)| {
            f555(min_x, min_y, max_x, max_y, document_width, document_height)
        })
        .filter(|(_, _, width, height)| u64::from(*width) * u64::from(*height) <= K063)
        .unwrap_or((0, 0, 1, 1));
    let (doc_x, doc_y, width, height) = rect;
    T237 {
        meta,
        atlas_origin: None,
        doc_x,
        doc_y,
        width,
        height,
        rgba: vec![0; width as usize * height as usize * 4],
    }
}

pub(super) struct T063 {
    pub(super) atlas_x: u32,
    pub(super) atlas_y: u32,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) rgba: Vec<u8>,
    pub(super) uv_bbox_width: u32,
    pub(super) uv_bbox_height: u32,
    pub(super) crop_left: u32,
    pub(super) crop_top: u32,
}

pub(super) fn f216(
    texture_rgba: &[u8],
    texture_width: u32,
    texture_height: u32,
    mesh_indices: &[i32],
    mesh_uvs: &[f32],
) -> Option<T063> {
    if texture_width == 0 || texture_height == 0 {
        return None;
    }
    if mesh_uvs.len() < 6 || !mesh_uvs.len().is_multiple_of(2) {
        return None;
    }

    let vertex_count = mesh_uvs.len() / 2;
    let mut min_u = f32::INFINITY;
    let mut min_v = f32::INFINITY;
    let mut max_u = f32::NEG_INFINITY;
    let mut max_v = f32::NEG_INFINITY;
    let mut used_indexed_vertices = false;

    for &index in mesh_indices {
        if index < 0 {
            continue;
        }
        let vertex_index = index as usize;
        if vertex_index >= vertex_count {
            continue;
        }
        let u = mesh_uvs[vertex_index * 2];
        let v = mesh_uvs[vertex_index * 2 + 1];
        if !u.is_finite() || !v.is_finite() {
            continue;
        }
        min_u = min_u.min(u);
        min_v = min_v.min(v);
        max_u = max_u.max(u);
        max_v = max_v.max(v);
        used_indexed_vertices = true;
    }

    if !used_indexed_vertices {
        for uv in mesh_uvs.as_chunks::<2>().0 {
            let u = uv[0];
            let v = uv[1];
            if !u.is_finite() || !v.is_finite() {
                continue;
            }
            min_u = min_u.min(u);
            min_v = min_v.min(v);
            max_u = max_u.max(u);
            max_v = max_v.max(v);
        }
    }

    if !min_u.is_finite() || !min_v.is_finite() || !max_u.is_finite() || !max_v.is_finite() {
        return None;
    }

    let min_u = min_u.clamp(0.0, 1.0);
    let min_v = min_v.clamp(0.0, 1.0);
    let max_u = max_u.clamp(0.0, 1.0);
    let max_v = max_v.clamp(0.0, 1.0);

    let atlas_left = (min_u * texture_width as f32).floor();
    let atlas_top = (min_v * texture_height as f32).floor();
    let atlas_right = (max_u * texture_width as f32).ceil();
    let atlas_bottom = (max_v * texture_height as f32).ceil();

    let left = atlas_left.max(0.0).min(texture_width as f32) as u32;
    let top = atlas_top.max(0.0).min(texture_height as f32) as u32;
    let right = atlas_right.max(0.0).min(texture_width as f32) as u32;
    let bottom = atlas_bottom.max(0.0).min(texture_height as f32) as u32;

    let uv_bbox_width = right.checked_sub(left)?;
    let uv_bbox_height = bottom.checked_sub(top)?;
    if uv_bbox_width == 0 || uv_bbox_height == 0 {
        return None;
    }

    let atlas_crop_rgba = f151(
        texture_rgba,
        texture_width,
        texture_height,
        left,
        top,
        uv_bbox_width,
        uv_bbox_height,
    )?;

    let (crop_left, crop_top, crop_right, crop_bottom) =
        f381(&atlas_crop_rgba, uv_bbox_width, uv_bbox_height)?;
    let width = crop_right.checked_sub(crop_left)?;
    let height = crop_bottom.checked_sub(crop_top)?;
    let rgba = f151(
        &atlas_crop_rgba,
        uv_bbox_width,
        uv_bbox_height,
        crop_left,
        crop_top,
        width,
        height,
    )?;

    Some(T063 {
        atlas_x: left.checked_add(crop_left)?,
        atlas_y: top.checked_add(crop_top)?,
        width,
        height,
        rgba,
        uv_bbox_width,
        uv_bbox_height,
        crop_left,
        crop_top,
    })
}

pub(super) fn f584(texture_index: usize, art_mesh_results: &[T008]) -> Vec<&T008> {
    let mut sorted_meshes: Vec<&T008> = art_mesh_results
        .iter()
        .filter(|mesh| mesh.tex_no == texture_index)
        .collect();
    sorted_meshes.sort_by(|a, b| {
        a.draw_order
            .cmp(&b.draw_order)
            .then_with(|| a.source_index.cmp(&b.source_index))
            .then_with(|| a.source_id.cmp(&b.source_id))
    });
    sorted_meshes
}

pub(super) fn f600(
    mesh: &T008,
    texture_index: usize,
    layer_idx: usize,
    used_layer_names: &mut HashSet<String>,
    next_suffix_by_base: &mut HashMap<String, usize>,
) -> T232 {
    let opacity255 = f026(mesh.effective_default_opacity);
    let layer_name = f610(f594(mesh), used_layer_names, next_suffix_by_base);
    let layer_guid_uuid = make_uuid(K014, 0x10_000 + texture_index * 100_000 + layer_idx);
    T232 {
        name: layer_name,
        layer_guid_uuid,
        art_mesh_source_id: mesh.source_id.clone(),
        art_mesh_source_guid_id: Some(mesh.source_guid_id.clone()),
        source_index: mesh.source_index,
        parent_part_idx: mesh.parent_part_idx,
        parent_deformer_idx: mesh.parent_deformer_idx,
        draw_order: mesh.draw_order,
        visible: mesh.is_visible && opacity255 > 0,
        opacity255,
        blend_mode: mesh.psd_blend_mode.map(str::to_string),
    }
}

pub(super) fn f316(color_composition: &str) -> Option<&'static str> {
    match color_composition {
        "ADD" => Some("lddg"),
        "MULTIPLY" => Some("mul "),
        "SCREEN" => Some("scrn"),
        _ => None,
    }
}

pub(super) fn f238(value: f32) -> Option<i32> {
    if !value.is_finite() || value < i32::MIN as f32 || value > i32::MAX as f32 {
        return None;
    }
    Some(value.floor() as i32)
}

pub(super) fn f595(atlas_to_document: T001, atlas_x: u32, atlas_y: u32) -> Option<(i32, i32)> {
    let (doc_x, doc_y) = f617(atlas_to_document, atlas_x as f32, atlas_y as f32);
    Some((f238(doc_x)?, f238(doc_y)?))
}

pub(super) fn f061(
    texture_index: usize,
    texture_rgba: &[u8],
    texture_width: u32,
    texture_height: u32,
    art_mesh_results: &[T008],
) -> Result<Vec<T237>, T024> {
    let sorted_meshes = f584(texture_index, art_mesh_results);
    let mut out = Vec::new();
    let mut budget = T231::default();
    let mut used_layer_names = HashSet::new();
    let mut next_suffix_by_base = HashMap::new();
    for (layer_idx, mesh) in sorted_meshes.into_iter().enumerate() {
        let layer_meta = f600(
            mesh,
            texture_index,
            layer_idx,
            &mut used_layer_names,
            &mut next_suffix_by_base,
        );
        let Some(component_crop) = f216(
            texture_rgba,
            texture_width,
            texture_height,
            &mesh.indices,
            &mesh.uvs,
        ) else {
            continue;
        };
        let Some((doc_x, doc_y)) = f595(
            mesh.embedded_atlas_to_canvas
                .expect("embedded layers require a component placement affine"),
            component_crop.atlas_x,
            component_crop.atlas_y,
        ) else {
            continue;
        };
        budget.push(component_crop.width, component_crop.height)?;
        out.push(T237 {
            meta: layer_meta,
            atlas_origin: Some((component_crop.atlas_x, component_crop.atlas_y)),
            doc_x,
            doc_y,
            width: component_crop.width,
            height: component_crop.height,
            rgba: component_crop.rgba,
        });
    }
    Ok(out)
}

pub(super) fn f026(opacity: f32) -> i32 {
    let alpha = (opacity.clamp(0.0, 1.0) * 255.0).round() as i32;
    alpha.clamp(0, 255)
}

pub(super) fn f604(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut previous_was_underscore = false;
    for ch in input.chars() {
        let mapped = if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.') {
            ch
        } else {
            '_'
        };
        if mapped == '_' {
            if previous_was_underscore {
                continue;
            }
            previous_was_underscore = true;
        } else {
            previous_was_underscore = false;
        }
        out.push(mapped);
    }

    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        "unnamed".to_string()
    } else {
        trimmed.to_string()
    }
}

pub(super) fn f594(art_mesh: &T008) -> String {
    let preferred = f604(&art_mesh.art_mesh_id);
    if preferred != "unnamed" {
        return preferred;
    }

    let fallback = f604(&art_mesh.source_id);
    if fallback != "unnamed" {
        return fallback;
    }

    format!("layer_{:04}", art_mesh.source_index)
}

pub(super) fn f610(
    base_name: String,
    used_names: &mut HashSet<String>,
    next_suffix_by_base: &mut HashMap<String, usize>,
) -> String {
    if used_names.insert(base_name.clone()) {
        return base_name;
    }

    let next_suffix = next_suffix_by_base.entry(base_name.clone()).or_insert(2);
    loop {
        let candidate = format!("{base_name}_{:02}", *next_suffix);
        *next_suffix += 1;
        if used_names.insert(candidate.clone()) {
            return candidate;
        }
    }
}

pub(super) fn f609(texture_index: usize) -> String {
    format!("texture_{texture_index:02}")
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(super) enum T220 {
    Part,
}

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub(super) struct T219 {
    pub(super) parent_group_id: String,
    pub(super) kind: T220,
    pub(super) source_index: i32,
}

#[derive(Clone)]
pub(super) struct T221 {
    pub(super) group_id: String,
    pub(super) parent_group_id: String,
    pub(super) name: String,
    pub(super) layer_guid_uuid: String,
}

pub(super) struct T224 {
    pub(super) root_children: Vec<Value>,
    pub(super) layer_entry_refs: Vec<Value>,
    pub(super) extra_group_shared: Vec<(String, Value)>,
    pub(super) leaf_layers: Vec<T225>,
}

#[derive(Clone)]
pub(super) struct T225 {
    pub(super) art_mesh_source_id: String,
    pub(super) layer_shared_id: String,
    pub(super) image_resource_id: String,
    pub(super) atlas_origin: Option<(u32, u32)>,
    pub(super) doc_x: i32,
    pub(super) doc_y: i32,
    pub(super) width: u32,
    pub(super) height: u32,
}

pub(super) struct T222 {
    pub(super) id: String,
}

pub(super) fn f599(
    texture_index: usize,
    layer_index: usize,
    layer: &T237,
) -> Result<(Value, (String, Vec<u8>)), T024> {
    let png_bytes = f197(
        texture_index,
        layer_index,
        layer.width,
        layer.height,
        &layer.rgba,
    )?;
    let archive_path = format!("psd/l{texture_index:02}/{layer_index:04}.png");
    let resource = Value::Object(T119 {
        class_name: "CImageResource".into(),
        attributes: vec![
            ("width".into(), layer.width.to_string()),
            ("height".into(), layer.height.to_string()),
            ("type".into(), "INT_ARGB".into()),
            ("imageFileBuf_size".into(), png_bytes.len().to_string()),
            ("previewFileBuf_size".into(), "0".into()),
        ],
        fields: vec![fld("imageFileBuf", Value::File(archive_path.clone()))],
    });
    Ok((resource, (archive_path, png_bytes)))
}

#[derive(Clone, Debug)]
pub(super) struct T229 {
    pub(super) name: String,
    pub(super) visible: bool,
    pub(super) contains_layout_only_layer: bool,
    pub(super) children: Vec<T234>,
}

#[derive(Clone, Debug)]
pub(super) enum T234 {
    Group(usize, T229),
    Layer { index: usize, part_owned: bool },
}

pub(crate) fn f014(shared: &mut Vec<T216>, ids: [String; 4]) -> Value {
    let set = sref("ModelImageFilterSet", &ids[0]);
    let filters = p5::build(ids.each_ref().map(String::as_str));
    for (id, value) in ids.into_iter().zip(filters) {
        shared.push(T216 { id, value });
    }
    set
}

pub(super) fn f596(
    name: String,
    visible: bool,
    blend: Value,
    layer_guid_uuid: &str,
    group_field: Value,
    opacity255: i32,
    layered_image_id: &str,
) -> Vec<T044> {
    vec![
        fld("name", Value::String(name)),
        fld("memo", Value::String(String::new())),
        fld("isVisible", Value::Bool(visible)),
        fld("isClipping", Value::Bool(false)),
        fld("blend", blend),
        fld(
            "guid",
            obj_a(
                "CLayerGuid",
                &[("uuid", layer_guid_uuid), ("note", "(no debug info)")],
                vec![],
            ),
        ),
        fld("group", group_field),
        fld("opacity255", Value::Int(opacity255)),
        fld("_optionOfIOption", Value::Map(vec![])),
        fld("_layeredImage", sref("CLayeredImage", layered_image_id)),
    ]
}

pub(super) fn f603(
    layer: &T237,
    image_resource_id: &str,
    li_id: &str,
    parent_group_id: &str,
    blend: Value,
) -> Value {
    let mut layer_info = vec![
        (
            Value::String("artMeshSource".to_string()),
            Value::String(layer.meta.art_mesh_source_id.clone()),
        ),
        (
            Value::String("drawOrder".to_string()),
            Value::Int(layer.meta.draw_order),
        ),
    ];
    if let Some(source_guid_id) = &layer.meta.art_mesh_source_guid_id {
        layer_info.push((
            Value::String("artMeshSourceGuid".to_string()),
            sref("CDrawableGuid", source_guid_id),
        ));
    }
    obj(
        "CLayer",
        vec![
            fld(
                "super",
                obj(
                    "ACImageLayer",
                    vec![fld(
                        "super",
                        obj(
                            "ACLayerEntry",
                            f596(
                                layer.meta.name.clone(),
                                layer.meta.visible,
                                blend,
                                &layer.meta.layer_guid_uuid,
                                sref("CLayerGroup", parent_group_id),
                                layer.meta.opacity255,
                                li_id,
                            ),
                        ),
                    )],
                ),
            ),
            fld(
                "layerIdentifier",
                obj(
                    "CLayerIdentifier",
                    vec![
                        fld("layerName", Value::String(layer.meta.name.clone())),
                        fld("layerId", Value::Null),
                        fld(
                            "layerIdValue_testImpl",
                            Value::Int(layer.meta.source_index as i32),
                        ),
                    ],
                ),
            ),
            fld(
                "boundsOnImageDoc",
                obj(
                    "CRect",
                    vec![
                        fld("x", Value::Int(layer.doc_x)),
                        fld("y", Value::Int(layer.doc_y)),
                        fld("width", Value::Int(f613(layer.width))),
                        fld("height", Value::Int(f613(layer.height))),
                    ],
                ),
            ),
            fld("imageResource", sref("CImageResource", image_resource_id)),
            fld("layerInfo", Value::LinkedMap(layer_info)),
            fld("icon16", Value::Null),
            fld("icon64", Value::Null),
        ],
    )
}

pub(super) fn f088(
    converter: &mut T027<'_>,
    li_id: &str,
    root_layer_id: &str,
    texture_index: usize,
    synthetic_layers: &[T237],
    layer_image_resources: &[T222],
    blend_normal_id: &str,
) -> T224 {
    let mut layer_entry_refs: Vec<Value> = vec![sref("CLayerGroup", root_layer_id)];

    if synthetic_layers.is_empty() {
        return T224 {
            root_children: Vec::new(),
            layer_entry_refs,
            extra_group_shared: Vec::new(),
            leaf_layers: Vec::new(),
        };
    }

    let moc = converter.moc;
    let group_seed_base = 0x20_000 + texture_index * 100_000;
    let mut next_group_seed = 0usize;

    let mut group_meta_by_key: HashMap<T219, T221> = HashMap::new();
    let mut ordered_groups: Vec<T221> = Vec::new();
    let mut group_children: HashMap<String, Vec<T124>> = HashMap::new();
    let mut group_first_descendant_rank: HashMap<String, usize> = HashMap::new();
    let mut root_children_entries: Vec<T124> = Vec::new();
    let mut leaf_layers: Vec<T225> = Vec::with_capacity(synthetic_layers.len());
    let layer_part_chains = f598(moc, synthetic_layers);

    for (stable_index, layer) in synthetic_layers.iter().enumerate() {
        let image_resource_id = &layer_image_resources
            .get(stable_index)
            .expect("synthetic layer image resource count should match layer count")
            .id;
        let mut parent_group_id = root_layer_id.to_string();
        let mut chain_group_ids: Vec<String> = Vec::new();
        for part in &layer_part_chains[stable_index].groups {
            let part_idx = part.index;
            let parent_key = T219 {
                parent_group_id: parent_group_id.clone(),
                kind: T220::Part,
                source_index: part_idx as i32,
            };
            let group_meta = group_meta_by_key
                .entry(parent_key.clone())
                .or_insert_with(|| {
                    let group_id = converter.f010();
                    let source_id = moc
                        .parts
                        .ids
                        .get(part_idx)
                        .map(String::as_str)
                        .unwrap_or("part");
                    let layer_guid_uuid = make_uuid(K014, group_seed_base + next_group_seed);
                    next_group_seed += 1;

                    let meta = T221 {
                        group_id,
                        parent_group_id: parent_key.parent_group_id.clone(),
                        name: f597(T220::Part, part_idx as i32, Some(source_id)),
                        layer_guid_uuid,
                    };
                    ordered_groups.push(meta.clone());
                    meta
                })
                .clone();

            parent_group_id = group_meta.group_id.clone();
            chain_group_ids.push(parent_group_id.clone());
        }

        for group_id in chain_group_ids {
            group_first_descendant_rank
                .entry(group_id)
                .and_modify(|rank| *rank = (*rank).min(stable_index))
                .or_insert(stable_index);
        }

        let child_layer = f603(
            layer,
            image_resource_id,
            li_id,
            &parent_group_id,
            sref("CBlend_Normal", blend_normal_id),
        );
        let child_layer_id = converter.f457(child_layer);
        leaf_layers.push(T225 {
            art_mesh_source_id: layer.meta.art_mesh_source_id.clone(),
            layer_shared_id: child_layer_id.clone(),
            image_resource_id: image_resource_id.clone(),
            atlas_origin: layer.atlas_origin,
            doc_x: layer.doc_x,
            doc_y: layer.doc_y,
            width: layer.width,
            height: layer.height,
        });
        layer_entry_refs.push(sref("CLayer", &child_layer_id));

        let ordered_child = T124 {
            value: sref("CLayer", &child_layer_id),
            traversal_rank: Some(stable_index),
            stable_index,
        };

        if parent_group_id == root_layer_id {
            root_children_entries.push(ordered_child);
        } else {
            group_children
                .entry(parent_group_id)
                .or_default()
                .push(ordered_child);
        }
    }

    for (stable_index, group_meta) in ordered_groups.iter().enumerate() {
        layer_entry_refs.push(sref("CLayerGroup", &group_meta.group_id));
        let ordered_child = T124 {
            value: sref("CLayerGroup", &group_meta.group_id),
            traversal_rank: group_first_descendant_rank
                .get(&group_meta.group_id)
                .copied(),
            stable_index,
        };

        if group_meta.parent_group_id == root_layer_id {
            root_children_entries.push(ordered_child);
        } else {
            group_children
                .entry(group_meta.parent_group_id.clone())
                .or_default()
                .push(ordered_child);
        }
    }

    let mut extra_group_shared = Vec::with_capacity(ordered_groups.len());
    for group_meta in ordered_groups {
        let children = f403(
            group_children
                .remove(&group_meta.group_id)
                .unwrap_or_default(),
        );
        let group_object = p11::f311(
            group_meta.name,
            &group_meta.layer_guid_uuid,
            li_id,
            sref("CLayerGroup", &group_meta.parent_group_id),
            blend_normal_id,
            children,
        );

        extra_group_shared.push((group_meta.group_id, group_object));
    }

    T224 {
        root_children: f403(root_children_entries),
        layer_entry_refs,
        extra_group_shared,
        leaf_layers,
    }
}

pub(super) fn f597(_kind: T220, source_index: i32, source_id: Option<&str>) -> String {
    if let Some(source_id) = source_id {
        let source_segment = f604(source_id);
        if source_segment != "unnamed" {
            return source_segment;
        }
    }

    if source_index >= 0 {
        format!("part_{source_index:03}")
    } else {
        "part".to_string()
    }
}

pub(super) fn f286(
    children: &mut Vec<T234>,
    part_chain: &[T226],
    part_names: &[String],
    mode: T230,
    layer_index: usize,
    part_owned: bool,
) {
    let Some((part, rest)) = part_chain.split_first() else {
        children.push(T234::Layer {
            index: layer_index,
            part_owned,
        });
        return;
    };

    let part_idx = part.index;
    let same_part = |node: &T234| matches!(node, T234::Group(owner, _) if *owner == part_idx);
    let existing = match mode {
        T230::MergedPartGroups => children.iter().position(same_part),
        T230::SplitPartGroups => children
            .len()
            .checked_sub(1)
            .filter(|&last| same_part(&children[last])),
    };
    let index = existing.unwrap_or_else(|| {
        let name = f597(
            T220::Part,
            part_idx as i32,
            Some(
                part_names
                    .get(part_idx)
                    .map(String::as_str)
                    .unwrap_or("part"),
            ),
        );
        children.push(T234::Group(
            part_idx,
            T229 {
                name,
                visible: part.visible,
                contains_layout_only_layer: false,
                children: Vec::new(),
            },
        ));
        children.len() - 1
    });
    let T234::Group(_, group) = &mut children[index] else {
        unreachable!("selected a part group")
    };
    group.contains_layout_only_layer |= !part_owned;
    f286(
        &mut group.children,
        rest,
        part_names,
        mode,
        layer_index,
        part_owned,
    );
}

pub(super) fn f094(
    moc: &T076,
    texture_index: usize,
    synthetic_layers: &[T237],
    grouping_mode: T230,
) -> T229 {
    let mut root = T229 {
        name: f609(texture_index),
        visible: true,
        contains_layout_only_layer: false,
        children: Vec::new(),
    };
    for (layer_index, chain) in f598(moc, synthetic_layers).iter().enumerate() {
        f286(
            &mut root.children,
            &chain.groups,
            &moc.parts.ids,
            grouping_mode,
            layer_index,
            chain.part_owned,
        );
    }
    root
}

pub(super) fn f236(
    node: &T229,
    deferred_hide: bool,
    synthetic_layers: &[T237],
    out: &mut Vec<crate::m2::T125>,
    mask_planes_by_source_index: &mut HashMap<usize, Vec<u8>>,
    record_masks: &mut std::collections::BTreeMap<usize, Vec<u8>>,
    art_mesh_materials: Option<&[T006]>,
    record_materials: &mut std::collections::BTreeMap<usize, crate::m2::T153>,
) {
    let hide = deferred_hide || !node.visible;
    let hide_children = hide && node.contains_layout_only_layer;
    out.push(crate::m2::T125::GroupEnd);
    for child in &node.children {
        match child {
            T234::Group(_, group) => {
                f236(
                    group,
                    hide_children,
                    synthetic_layers,
                    out,
                    mask_planes_by_source_index,
                    record_masks,
                    art_mesh_materials,
                    record_materials,
                );
            }
            T234::Layer { index, part_owned } => {
                let layer = &synthetic_layers[*index];
                if layer.meta.art_mesh_source_guid_id.is_some()
                    && let Some(mask) = mask_planes_by_source_index.remove(&layer.meta.source_index)
                {
                    record_masks.insert(out.len(), mask);
                }
                if layer.meta.art_mesh_source_guid_id.is_some()
                    && let Some(material) = art_mesh_materials
                        .and_then(|materials| materials.get(layer.meta.source_index))
                    && let Some(material) =
                        crate::m2::T153::f257(material.f134().0, material.f134().1)
                {
                    record_materials.insert(out.len(), material);
                }
                out.push(crate::m2::T125::Raster(crate::m2::T126 {
                    name: layer.meta.name.clone(),
                    x: layer.doc_x,
                    y: layer.doc_y,
                    width: layer.width,
                    height: layer.height,
                    rgba: layer.rgba.clone(),
                    opacity: layer.meta.opacity255 as u8,
                    visible: layer.meta.visible && !(hide_children && *part_owned),
                    blend_mode: layer.meta.blend_mode.clone(),
                }));
            }
        }
    }
    out.push(crate::m2::T125::GroupStart {
        name: node.name.clone(),
        visible: !hide || node.contains_layout_only_layer,
    });
}

pub(super) fn f602(
    moc: &T076,
    texture_index: usize,
    document_width: u32,
    document_height: u32,
    synthetic_layers: &[T237],
    grouping_mode: T230,
    mask_planes_by_source_index: &mut HashMap<usize, Vec<u8>>,
    art_mesh_materials: Option<&[T006]>,
    record_materials: &mut std::collections::BTreeMap<usize, crate::m2::T153>,
) -> Option<(
    u32,
    u32,
    Vec<crate::m2::T125>,
    std::collections::BTreeMap<usize, Vec<u8>>,
)> {
    if document_width == 0 || document_height == 0 || synthetic_layers.is_empty() {
        return None;
    }
    let tree = f094(moc, texture_index, synthetic_layers, grouping_mode);
    let mut layers = Vec::new();
    let mut record_masks = std::collections::BTreeMap::new();
    f236(
        &tree,
        false,
        synthetic_layers,
        &mut layers,
        mask_planes_by_source_index,
        &mut record_masks,
        art_mesh_materials,
        record_materials,
    );
    Some((document_width, document_height, layers, record_masks))
}

pub(super) fn f344(
    documents: Vec<(u32, u32, Vec<crate::m2::T125>)>,
) -> Option<(u32, u32, Vec<crate::m2::T125>)> {
    let mut width = 0u32;
    let mut height = 0u32;
    let mut layers = Vec::new();
    for (doc_width, doc_height, mut doc_layers) in documents {
        width = width.max(doc_width);
        height = height.max(doc_height);
        layers.append(&mut doc_layers);
    }
    (!layers.is_empty()).then_some((width.max(1), height.max(1), layers))
}

pub(super) fn f130(moc: &T076, parent_part_idx: i32) -> Vec<usize> {
    let mut chain_reversed = Vec::new();
    let mut visited = HashSet::new();
    let mut cursor = parent_part_idx;

    while cursor >= 0 {
        let idx = cursor as usize;
        if idx >= moc.parts.ids.len() || !visited.insert(cursor) {
            break;
        }
        chain_reversed.push(idx);
        cursor = *moc.parts.parent_part_indices.get(idx).unwrap_or(&-1);
    }

    chain_reversed.reverse();
    chain_reversed
}

pub(super) fn f601(
    moc: &T076,
    parent_part_idx: i32,
    parent_deformer_idx: i32,
) -> (Vec<usize>, bool) {
    let art_mesh_part_chain = f130(moc, parent_part_idx);
    if !art_mesh_part_chain.is_empty() {
        return (art_mesh_part_chain, true);
    }

    let mut visited = HashSet::new();
    let mut cursor = parent_deformer_idx;
    while cursor >= 0 {
        let idx = cursor as usize;
        if idx >= moc.deformers.ids.len() || !visited.insert(cursor) {
            break;
        }

        let deformer_parent_part_idx = *moc.deformers.parent_part_indices.get(idx).unwrap_or(&-1);
        let deformer_part_chain = f130(moc, deformer_parent_part_idx);
        if !deformer_part_chain.is_empty() {
            return (deformer_part_chain, false);
        }

        cursor = *moc
            .deformers
            .parent_deformer_indices
            .get(idx)
            .unwrap_or(&-1);
    }

    (Vec::new(), false)
}

pub(super) struct T226 {
    pub(super) index: usize,
    pub(super) visible: bool,
}

pub(super) struct T223 {
    pub(super) groups: Vec<T226>,
    pub(super) part_owned: bool,
}

#[derive(Default)]
pub(super) struct T227 {
    pub(super) direct_layers: usize,
    pub(super) children: HashMap<usize, T227>,
}

pub(super) fn f285(node: &mut T227, chain: &[usize]) {
    if let Some((&head, tail)) = chain.split_first() {
        f285(node.children.entry(head).or_default(), tail);
    } else {
        node.direct_layers += 1;
    }
}

pub(super) fn f605(node: &T227) -> bool {
    node.direct_layers == 0 && node.children.len() == 1
}

pub(super) fn f598(moc: &T076, synthetic_layers: &[T237]) -> Vec<T223> {
    let chains: Vec<_> = synthetic_layers
        .iter()
        .map(|layer| {
            f601(
                moc,
                layer.meta.parent_part_idx,
                layer.meta.parent_deformer_idx,
            )
        })
        .collect();
    let mut root = T227::default();
    for (chain, _) in &chains {
        f285(&mut root, chain);
    }

    chains
        .into_iter()
        .map(|(chain, part_owned)| {
            let mut groups = Vec::with_capacity(chain.len());
            let mut cursor = &root;
            let mut visible = true;
            for index in chain {
                cursor = &cursor.children[&index];
                visible &= moc.parts.is_visible[index] != 0;
                if !f605(cursor) {
                    groups.push(T226 { index, visible });
                    visible = true;
                }
            }
            T223 { groups, part_owned }
        })
        .collect()
}

pub(super) fn f279(
    mesh_indices: &[i32],
    mesh_uvs: &[f32],
    texture_width: u32,
    texture_height: u32,
) -> Option<(u32, u32)> {
    if texture_width == 0
        || texture_height == 0
        || mesh_uvs.len() < 6
        || !mesh_uvs.len().is_multiple_of(2)
    {
        return None;
    }

    let vertex_count = mesh_uvs.len() / 2;
    let mut min_u = f32::INFINITY;
    let mut min_v = f32::INFINITY;
    let mut max_u = f32::NEG_INFINITY;
    let mut max_v = f32::NEG_INFINITY;
    let mut used_indexed_vertices = false;

    for &index in mesh_indices {
        if index < 0 {
            continue;
        }
        let vertex_index = index as usize;
        if vertex_index >= vertex_count {
            continue;
        }
        let u = mesh_uvs[vertex_index * 2];
        let v = mesh_uvs[vertex_index * 2 + 1];
        if !u.is_finite() || !v.is_finite() {
            continue;
        }
        min_u = min_u.min(u);
        min_v = min_v.min(v);
        max_u = max_u.max(u);
        max_v = max_v.max(v);
        used_indexed_vertices = true;
    }

    if !used_indexed_vertices {
        for uv in mesh_uvs.as_chunks::<2>().0 {
            let u = uv[0];
            let v = uv[1];
            if !u.is_finite() || !v.is_finite() {
                continue;
            }
            min_u = min_u.min(u);
            min_v = min_v.min(v);
            max_u = max_u.max(u);
            max_v = max_v.max(v);
        }
    }

    if !min_u.is_finite() || !min_v.is_finite() || !max_u.is_finite() || !max_v.is_finite() {
        return None;
    }
    let left = (min_u.clamp(0.0, 1.0) * texture_width as f32)
        .floor()
        .max(0.0)
        .min(texture_width as f32) as u32;
    let top = (min_v.clamp(0.0, 1.0) * texture_height as f32)
        .floor()
        .max(0.0)
        .min(texture_height as f32) as u32;
    let right = (max_u.clamp(0.0, 1.0) * texture_width as f32)
        .ceil()
        .max(0.0)
        .min(texture_width as f32) as u32;
    let bottom = (max_v.clamp(0.0, 1.0) * texture_height as f32)
        .ceil()
        .max(0.0)
        .min(texture_height as f32) as u32;
    let width = right.checked_sub(left)?;
    let height = bottom.checked_sub(top)?;
    (width > 0 && height > 0).then_some((width, height))
}

pub(super) fn f093(
    meshes: &[&T008],
    texture_width: u32,
    texture_height: u32,
    document_width: u32,
    document_height: u32,
) -> T236 {
    let mut scales = Vec::new();
    let mut centers_x = Vec::new();
    let mut centers_y = Vec::new();

    for mesh in meshes {
        let Some((atlas_w, atlas_h)) =
            f279(&mesh.indices, &mesh.uvs, texture_width, texture_height)
        else {
            continue;
        };
        let Some((min_x, min_y, max_x, max_y)) = f278(&mesh.indices, &mesh.canvas_positions) else {
            continue;
        };
        if !f465(min_x, min_y, max_x, max_y, document_width, document_height) {
            continue;
        }

        let mesh_w = max_x - min_x;
        let mesh_h = max_y - min_y;
        let sx = mesh_w / atlas_w as f32;
        let sy = mesh_h / atlas_h as f32;
        if sx.is_finite() && sy.is_finite() && sx > 0.0 && sy > 0.0 {
            scales.push((sx * sy).sqrt());
        }
        centers_x.push((min_x + max_x) * 0.5);
        centers_y.push((min_y + max_y) * 0.5);
    }

    T236 {
        median_scale: f341(scales),
        fallback_center: f341(centers_x).zip(f341(centers_y)),
    }
}

pub(super) fn f090(
    texture_index: usize,
    texture_rgba: &[u8],
    texture_width: u32,
    texture_height: u32,
    document_width: u32,
    document_height: u32,
    art_mesh_results: &[T008],
) -> Vec<T237> {
    let sorted_meshes = f584(texture_index, art_mesh_results);

    let placement_context = f093(
        &sorted_meshes,
        texture_width,
        texture_height,
        document_width,
        document_height,
    );
    let mut out = Vec::new();
    let mut used_layer_names = HashSet::new();
    let mut next_suffix_by_base = HashMap::new();
    for (layer_idx, mesh) in sorted_meshes.into_iter().enumerate() {
        let layer_meta = f600(
            mesh,
            texture_index,
            layer_idx,
            &mut used_layer_names,
            &mut next_suffix_by_base,
        );

        if let Some(layer) = f214(
            texture_rgba,
            texture_width,
            texture_height,
            document_width,
            document_height,
            layer_meta,
            &mesh.indices,
            &mesh.uvs,
            &mesh.canvas_positions,
            mesh.psd_atlas_to_canvas
                .expect("posed PSD layers require a posed affine"),
            placement_context,
            mesh.psd_culling,
        ) {
            out.push(layer);
        }
    }

    out
}

pub(super) fn f683(synthetic_layers: &[T237]) -> Result<(), T024> {
    let mut budget = T231::default();
    for layer in synthetic_layers {
        budget.push(layer.width, layer.height)?;
    }

    Ok(())
}

#[derive(Default)]
pub(super) struct T231 {
    pub(super) layer_count: usize,
    pub(super) total_pixels: u64,
}

impl T231 {
    pub(super) fn push(&mut self, width: u32, height: u32) -> Result<(), T024> {
        let next_layer_count = self.layer_count + 1;
        if next_layer_count > K062 {
            return Err(T024::SyntheticPsdLayerCount {
                actual: next_layer_count,
                limit: K062,
            });
        }

        let layer_pixels = u64::from(width) * u64::from(height);
        let next_total_pixels =
            self.total_pixels
                .checked_add(layer_pixels)
                .ok_or(T024::SyntheticPsdRasterPixels {
                    actual: u64::MAX,
                    limit: K063,
                })?;
        if next_total_pixels > K063 {
            return Err(T024::SyntheticPsdRasterPixels {
                actual: next_total_pixels,
                limit: K063,
            });
        }

        self.layer_count = next_layer_count;
        self.total_pixels = next_total_pixels;
        Ok(())
    }
}

pub(super) fn f681(width: u32, height: u32) -> Result<(), T024> {
    let pixels = u64::from(width) * u64::from(height);
    if width == 0 || height == 0 || width > K060 || height > K060 || pixels > K061 {
        return Err(T024::SyntheticPsdDocumentDimensions {
            width,
            height,
            max_dimension: K060,
            max_pixels: K061,
        });
    }

    Ok(())
}

pub(super) fn f608(
    texture_index: usize,
    texture_width: u32,
    texture_height: u32,
    texture_rgba: Vec<u8>,
) -> T237 {
    T237 {
        meta: T232 {
            name: format!("texture_{texture_index:02}_fallback"),
            layer_guid_uuid: make_uuid(K014, 0x10_000 + texture_index * 100_000),
            art_mesh_source_id: String::new(),
            art_mesh_source_guid_id: None,
            source_index: 0,
            parent_part_idx: -1,
            parent_deformer_idx: -1,
            draw_order: 0,
            visible: true,
            opacity255: 255,
            blend_mode: None,
        },
        doc_x: 0,
        doc_y: 0,
        width: texture_width,
        height: texture_height,
        rgba: texture_rgba,
        atlas_origin: None,
    }
}

pub(super) fn f347(raw: &[i16], vertex_count: usize, id: &str) -> Result<Vec<i32>, T024> {
    if !raw.len().is_multiple_of(3) {
        return Err(T024::CModelGraphInvalidField {
            owner_id: format!("CArtMeshSource:{id}"),
            field: "indices".into(),
            message: format!("{} indices do not form complete triangles", raw.len()),
        });
    }
    let mut indices = Vec::with_capacity(raw.len());
    for triangle in raw.as_chunks::<3>().0 {
        let limit = if triangle[0] == triangle[1]
            || triangle[1] == triangle[2]
            || triangle[2] == triangle[0]
        {
            vertex_count
        } else {
            vertex_count.min(i16::MAX as usize)
        };
        for &bits in triangle {
            let index = i32::from(bits as u16);
            if index as usize >= limit {
                return Err(T024::SourceGraphInvalidIndex {
                    owner: format!("CArtMeshSource:{id}"),
                    field: "indices".into(),
                    index,
                    len: limit,
                });
            }
            indices.push(index);
        }
    }
    Ok(indices)
}

pub(super) fn f621(indices: &[i32]) -> Vec<i16> {
    use std::collections::BTreeSet;

    let mut unique_edges: BTreeSet<(i32, i32)> = BTreeSet::new();
    for triangle in indices.as_chunks::<3>().0 {
        let [a, b, c] = [triangle[0], triangle[1], triangle[2]];

        if a == b || b == c || c == a {
            continue;
        }

        unique_edges.insert((a.min(b), a.max(b)));
        unique_edges.insert((b.min(c), b.max(c)));
        unique_edges.insert((c.min(a), c.max(a)));
    }

    unique_edges
        .into_iter()
        .flat_map(|(lo, hi)| [lo as i16, hi as i16])
        .collect()
}

pub(super) enum T149 {
    Warp {
        document_grid: Vec<f32>,
        rows: usize,
        cols: usize,
        is_quad_transform: bool,
    },
    Rotation {
        origin_x: f32,
        origin_y: f32,
        angle_rad: f32,
        total_scale: f32,
        reflect_x: bool,
        reflect_y: bool,
    },
}

pub(super) fn f701(
    local_x: f32,
    local_y: f32,
    grid: &[f32],
    rows: usize,
    cols: usize,
    is_quad_transform: bool,
) -> (f32, f32) {
    if cols == 0 || rows == 0 || grid.len() < 2 * (cols + 1) * (rows + 1) {
        return (local_x, local_y);
    }

    let stride = cols + 1;
    let point = |col: usize, row: usize| -> (f32, f32) {
        let idx = 2 * (col + row * stride);
        (grid[idx], grid[idx + 1])
    };
    let tri = |a: (f32, f32), b: (f32, f32), c: (f32, f32), u: f32, v: f32| -> (f32, f32) {
        (
            a.0 + (b.0 - a.0) * u + (c.0 - a.0) * v,
            a.1 + (b.1 - a.1) * u + (c.1 - a.1) * v,
        )
    };

    let gx = local_x * cols as f32;
    let gy = local_y * rows as f32;
    if gx >= 0.0 && gy >= 0.0 && gx < cols as f32 && gy < rows as f32 {
        let col = gx as usize;
        let row = gy as usize;
        let fx = gx - col as f32;
        let fy = gy - row as f32;
        let p00 = point(col, row);
        let p10 = point(col + 1, row);
        let p01 = point(col, row + 1);
        let p11 = point(col + 1, row + 1);

        let sx = 1.0 - fx;
        let sy = 1.0 - fy;
        let interpolate = |a: f32, b: f32, c: f32, d: f32| {
            if is_quad_transform {
                a * sx * sy + b * fx * sy + c * sx * fy + d * fx * fy
            } else if fx + fy < 1.0 {
                a * (sx - fy) + b * fx + c * fy
            } else {
                d * ((fx - 1.0) + fy) + c * sx + b * sy
            }
        };
        return (
            interpolate(p00.0, p10.0, p01.0, p11.0),
            interpolate(p00.1, p10.1, p01.1, p11.1),
        );
    }

    let p00 = point(0, 0);
    let p10 = point(cols, 0);
    let p01 = point(0, rows);
    let p11 = point(cols, rows);
    let center_x = 0.25 * (p00.0 + p10.0 + p01.0 + p11.0);
    let center_y = 0.25 * (p00.1 + p10.1 + p01.1 + p11.1);
    let d0 = (p11.0 - p00.0, p11.1 - p00.1);
    let d1 = (p10.0 - p01.0, p10.1 - p01.1);
    let axis_x = ((d0.0 + d1.0) * 0.5, (d0.1 + d1.1) * 0.5);
    let axis_y = ((d0.0 - d1.0) * 0.5, (d0.1 - d1.1) * 0.5);
    let base = (
        center_x - 0.5 * (axis_x.0 + axis_y.0),
        center_y - 0.5 * (axis_x.1 + axis_y.1),
    );
    let extrapolated = |x: f32, y: f32| -> (f32, f32) {
        (
            base.0 + x * axis_x.0 + y * axis_y.0,
            base.1 + x * axis_x.1 + y * axis_y.1,
        )
    };

    if local_x <= -2.0 || local_x >= 3.0 || local_y <= -2.0 || local_y >= 3.0 {
        return extrapolated(local_x, local_y);
    }

    if local_x <= 0.0 {
        if local_y <= 0.0 {
            let u = 0.5 * (local_x + 2.0);
            let v = 0.5 * (local_y + 2.0);
            let left_top = extrapolated(-2.0, 0.0);
            let top_left = extrapolated(0.0, -2.0);
            let corner = extrapolated(-2.0, -2.0);
            if u + v <= 1.0 {
                return tri(corner, top_left, left_top, u, v);
            }
            return tri(p00, left_top, top_left, 1.0 - u, 1.0 - v);
        }
        if local_y >= 1.0 {
            let u = 0.5 * (local_x + 2.0);
            let v = 0.5 * (local_y - 1.0);
            let left_bottom = extrapolated(-2.0, 1.0);
            let bottom_left = extrapolated(0.0, 3.0);
            let corner = extrapolated(-2.0, 3.0);
            if u + v <= 1.0 {
                return tri(left_bottom, p01, corner, u, v);
            }
            return tri(bottom_left, corner, p01, 1.0 - u, 1.0 - v);
        }
        let row = (gy as usize).min(rows - 1);
        let u = 0.5 * (local_x + 2.0);
        let v = gy - row as f32;
        let y0 = row as f32 / rows as f32;
        let y1 = (row + 1) as f32 / rows as f32;
        let left0 = point(0, row);
        let left1 = point(0, row + 1);
        let ext0 = extrapolated(-2.0, y0);
        let ext1 = extrapolated(-2.0, y1);
        if u + v <= 1.0 {
            return tri(ext0, left0, ext1, u, v);
        }
        return tri(left1, ext1, left0, 1.0 - u, 1.0 - v);
    }

    if local_x >= 1.0 {
        if local_y <= 0.0 {
            let u = 0.5 * (local_x - 1.0);
            let v = 0.5 * (local_y + 2.0);
            let top_right = extrapolated(1.0, -2.0);
            let right_top = extrapolated(3.0, 0.0);
            let corner = extrapolated(3.0, -2.0);
            if u + v <= 1.0 {
                return tri(top_right, corner, p10, u, v);
            }
            return tri(right_top, p10, corner, 1.0 - u, 1.0 - v);
        }
        if local_y >= 1.0 {
            let u = 0.5 * (local_x - 1.0);
            let v = 0.5 * (local_y - 1.0);
            let right_bottom = extrapolated(3.0, 1.0);
            let bottom_right = extrapolated(1.0, 3.0);
            let corner = extrapolated(3.0, 3.0);
            if u + v <= 1.0 {
                return tri(p11, right_bottom, bottom_right, u, v);
            }
            return tri(corner, bottom_right, right_bottom, 1.0 - u, 1.0 - v);
        }
        let row = (gy as usize).min(rows - 1);
        let u = 0.5 * (local_x - 1.0);
        let v = gy - row as f32;
        let y0 = row as f32 / rows as f32;
        let y1 = (row + 1) as f32 / rows as f32;
        let right0 = point(cols, row);
        let right1 = point(cols, row + 1);
        let ext0 = extrapolated(3.0, y0);
        let ext1 = extrapolated(3.0, y1);
        if u + v <= 1.0 {
            return tri(right0, ext0, right1, u, v);
        }
        return tri(ext1, right1, ext0, 1.0 - u, 1.0 - v);
    }

    if local_y <= 0.0 {
        let col = (gx as usize).min(cols - 1);
        let u = gx - col as f32;
        let v = 0.5 * (local_y + 2.0);
        let x0 = col as f32 / cols as f32;
        let x1 = (col + 1) as f32 / cols as f32;
        let top0 = point(col, 0);
        let top1 = point(col + 1, 0);
        let ext0 = extrapolated(x0, -2.0);
        let ext1 = extrapolated(x1, -2.0);
        if u + v <= 1.0 {
            return tri(ext0, ext1, top0, u, v);
        }
        return tri(top1, top0, ext1, 1.0 - u, 1.0 - v);
    }

    if local_y >= 1.0 {
        let col = (gx as usize).min(cols - 1);
        let u = gx - col as f32;
        let v = 0.5 * (local_y - 1.0);
        let x0 = col as f32 / cols as f32;
        let x1 = (col + 1) as f32 / cols as f32;
        let bottom0 = point(col, rows);
        let bottom1 = point(col + 1, rows);
        let ext0 = extrapolated(x0, 3.0);
        let ext1 = extrapolated(x1, 3.0);
        if u + v <= 1.0 {
            return tri(bottom0, bottom1, ext0, u, v);
        }
        return tri(ext1, ext0, bottom1, 1.0 - u, 1.0 - v);
    }

    (local_x, local_y)
}

pub(super) fn f444(deformer: &T149, local_x: f32, local_y: f32) -> (f32, f32) {
    match deformer {
        T149::Warp {
            document_grid,
            rows,
            cols,
            is_quad_transform,
        } => f701(
            local_x,
            local_y,
            document_grid,
            *rows,
            *cols,
            *is_quad_transform,
        ),
        T149::Rotation {
            origin_x,
            origin_y,
            angle_rad,
            total_scale,
            reflect_x,
            reflect_y,
        } => {
            let cos_a = f64::from(*angle_rad).cos() as f32;
            let sin_a = f64::from(*angle_rad).sin() as f32;
            let rx = if *reflect_x { -1.0 } else { 1.0 };
            let ry = if *reflect_y { -1.0 } else { 1.0 };
            (
                (cos_a * total_scale * rx) * local_x
                    + (-sin_a * total_scale * ry) * local_y
                    + origin_x,
                (sin_a * total_scale * rx) * local_x
                    + (cos_a * total_scale * ry) * local_y
                    + origin_y,
            )
        }
    }
}

pub(super) fn f619(deformer: &T149, points: &[f32]) -> Vec<f32> {
    let n = points.len() / 2;
    let mut result = Vec::with_capacity(points.len());
    for i in 0..n {
        let (x, y) = f444(deformer, points[i * 2], points[i * 2 + 1]);
        result.push(x);
        result.push(y);
    }
    result
}

pub(super) fn f446(
    origin: (f32, f32),
    rotation_parent: bool,
    sample_at_offset: impl Fn(f32) -> (f32, f32),
) -> (f32, f32) {
    let length = if rotation_parent { -10.0 } else { -0.1 };
    let mut factor = 1.0_f32;
    for _ in 0..10 {
        let dy = factor * length;
        let forward = sample_at_offset(dy);
        let delta = (forward.0 - origin.0, forward.1 - origin.1);
        if delta.0 != 0.0 || delta.1 != 0.0 {
            return delta;
        }
        let backward = sample_at_offset(-dy);
        let delta = (origin.0 - backward.0, origin.1 - backward.1);
        if delta.0 != 0.0 || delta.1 != 0.0 {
            return delta;
        }
        factor *= 0.1;
    }
    (0.0, 0.0)
}

pub(super) fn f445(dx: f32, dy: f32) -> f32 {
    let mut delta = -std::f64::consts::FRAC_PI_2 - f64::from(dy).atan2(f64::from(dx));
    if delta < -std::f64::consts::PI {
        delta += std::f64::consts::TAU;
    }
    -(delta as f32).to_degrees()
}

pub(super) fn f447(parent: &T149, local_origin_x: f32, local_origin_y: f32) -> ((f32, f32), f32) {
    let sample = |dy| f444(parent, local_origin_x, local_origin_y + dy);
    let origin = sample(0.0);
    let rotation_parent = matches!(parent, T149::Rotation { .. });
    let (dx, dy) = f446(origin, rotation_parent, sample);
    (origin, f445(dx, dy))
}

pub(super) fn f632(deformers: &[T017], parent_deformer_idx: i32, positions: &[f32]) -> bool {
    let Some(mesh_box) = f430(positions) else {
        return false;
    };
    let Some(T017::Warp { .. }) = deformers.get(parent_deformer_idx as usize) else {
        return false;
    };

    f037(mesh_box) > 128.0
        || mesh_box.0.abs() > 128.0
        || mesh_box.1.abs() > 128.0
        || mesh_box.2.abs() > 128.0
        || mesh_box.3.abs() > 128.0
}

pub(super) fn f163(
    moc: &T076,
    pb_to_param: &[i32],
    parameter_default_overrides: &HashMap<String, f32>,
) -> Vec<usize> {
    (0..moc.deformers.ids.len())
        .map(|di| {
            let si = moc.deformers.specific_sources_indices[di] as usize;
            let (begin, count) = match moc.deformers.types[di] {
                0 => (
                    moc.warp_deformers.keyform_sources_begin[si],
                    moc.warp_deformers.keyform_sources_count[si],
                ),
                1 => (
                    moc.rotation_deformers.keyform_sources_begin[si],
                    moc.rotation_deformers.keyform_sources_count[si],
                ),
                _ => return 0,
            };
            f505(
                moc,
                pb_to_param,
                parameter_default_overrides,
                moc.deformers.keyform_binding_indices[di],
                begin as usize,
                count as usize,
            )
        })
        .collect()
}

pub(super) fn f137(
    moc: &T076,
    default_rows: &[usize],
    ppu: f32,
    origin_x: f32,
    origin_y: f32,
) -> Vec<T017> {
    let n = moc.deformers.ids.len();
    let mut result: Vec<T017> = Vec::with_capacity(n);

    for (di, &kf_default) in default_rows.iter().enumerate() {
        let parent = moc.deformers.parent_deformer_indices[di];
        let def_type = moc.deformers.types[di];
        let ssi = moc.deformers.specific_sources_indices[di] as usize;

        let deformer = match def_type {
            0 => {
                let rows = moc.warp_deformers.rows[ssi] as usize;
                let cols = moc.warp_deformers.columns[ssi] as usize;
                let n_pts = (rows + 1) * (cols + 1);
                let pb = moc
                    .warp_deformer_keyforms
                    .keyform_position_sources_begin
                    .get(kf_default)
                    .copied()
                    .unwrap_or(0) as usize;
                let local_grid = f551(&moc.keyform_positions, pb, n_pts * 2).unwrap_or_default();

                let canvas_grid = if parent < 0 {
                    f354(&local_grid, ppu, origin_x, origin_y)
                } else {
                    f618(&result, parent, &local_grid, ppu, origin_x, origin_y)
                };

                T017::Warp {
                    canvas_grid,
                    rows,
                    cols,
                }
            }
            1 => {
                let base_angle = moc.rotation_deformers.base_angles[ssi];

                let kf_angle = moc
                    .rotation_deformer_keyforms
                    .angles
                    .get(kf_default)
                    .copied()
                    .unwrap_or(0.0);
                let kf_origin_x = moc
                    .rotation_deformer_keyforms
                    .origin_x
                    .get(kf_default)
                    .copied()
                    .unwrap_or(0.0);
                let kf_origin_y = moc
                    .rotation_deformer_keyforms
                    .origin_y
                    .get(kf_default)
                    .copied()
                    .unwrap_or(0.0);
                let kf_scale = moc
                    .rotation_deformer_keyforms
                    .scales
                    .get(kf_default)
                    .copied()
                    .unwrap_or(1.0);
                let kf_reflect_x = moc
                    .rotation_deformer_keyforms
                    .is_reflect_x
                    .get(kf_default)
                    .copied()
                    .unwrap_or(0)
                    != 0;
                let kf_reflect_y = moc
                    .rotation_deformer_keyforms
                    .is_reflect_y
                    .get(kf_default)
                    .copied()
                    .unwrap_or(0)
                    != 0;

                let angle_deg = base_angle + kf_angle;
                let angle_rad = angle_deg * std::f32::consts::PI / 180.0;

                T017::Rotation {
                    origin_x: kf_origin_x,
                    origin_y: kf_origin_y,
                    angle_rad,
                    scale: kf_scale,
                    reflect_x: kf_reflect_x,
                    reflect_y: kf_reflect_y,
                    parent_idx: parent,
                }
            }
            _ => T017::Warp {
                canvas_grid: vec![],
                rows: 0,
                cols: 0,
            },
        };

        result.push(deformer);
    }

    result
}

pub(super) fn f138(
    converter: &T027<'_>,
    default_rows: &[usize],
    rotation_scale_factors: &[f32],
) -> Result<(Vec<T149>, Vec<Option<T149>>), T024> {
    let moc = converter.moc;
    let n = moc.deformers.ids.len();
    let mut primary = Vec::with_capacity(n);
    let both = converter.synthetic_psd.is_some() && converter.embed_synthetic_layers;
    let mut placement: Vec<Option<T149>> = Vec::with_capacity(if both { n } else { 0 });
    let mut total_scales = Vec::with_capacity(n);
    for di in 0..n {
        let parent = moc.deformers.parent_deformer_indices[di];
        let parent_scale = if parent < 0 {
            1.0
        } else {
            total_scales[parent as usize]
        };
        let calculate = |overrides: &[Option<T149>], for_placement| {
            f102(
                converter,
                di,
                default_rows[di],
                rotation_scale_factors[di],
                parent_scale,
                &primary,
                overrides,
                for_placement,
            )
        };
        let (form, changed_root) = calculate(&[], converter.synthetic_psd.is_none())?;
        if both {
            let affected = changed_root || (parent >= 0 && placement[parent as usize].is_some());
            placement.push(if affected {
                Some(calculate(&placement, true)?.0)
            } else {
                None
            });
        }
        total_scales.push(match &form {
            T149::Warp { .. } => parent_scale,
            T149::Rotation { total_scale, .. } => *total_scale,
        });
        primary.push(form);
    }
    Ok((primary, placement))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn f102(
    converter: &T027<'_>,
    di: usize,
    kf_default: usize,
    rotation_scale_factor: f32,
    parent_total_scale: f32,
    posed: &[T149],
    placement: &[Option<T149>],
    for_placement: bool,
) -> Result<(T149, bool), T024> {
    let moc = converter.moc;
    let parent = moc.deformers.parent_deformer_indices[di];
    let ssi = moc.deformers.specific_sources_indices[di] as usize;
    let calculated_parent = (parent >= 0).then(|| {
        placement
            .get(parent as usize)
            .and_then(Option::as_ref)
            .unwrap_or(&posed[parent as usize])
    });
    let mut changed_root = false;
    let form = match moc.deformers.types[di] {
        0 => {
            let rows = moc.warp_deformers.rows[ssi] as usize;
            let cols = moc.warp_deformers.columns[ssi] as usize;
            let n_pts = (rows + 1) * (cols + 1);
            let pb = moc
                .warp_deformer_keyforms
                .keyform_position_sources_begin
                .get(kf_default)
                .copied()
                .unwrap_or(0) as usize;
            let local_grid = f551(&moc.keyform_positions, pb, n_pts * 2).unwrap_or_default();

            let is_quad_transform = moc
                .warp_deformer_keyforms_v3_3
                .as_ref()
                .and_then(|v| v.is_quad_source.get(ssi))
                .copied()
                .unwrap_or(0)
                != 0;

            let document_grid = if parent < 0 {
                if !for_placement
                    && moc.warp_deformers.keyform_sources_count[ssi] > 0
                    && kf_default < moc.warp_deformer_keyforms.opacities.len()
                    && kf_default
                        < moc
                            .warp_deformer_keyforms
                            .keyform_position_sources_begin
                            .len()
                {
                    let (grid, changed) = converter.f523(di, kf_default, &local_grid, true)?;
                    changed_root = changed;
                    grid
                } else {
                    converter.f518(&local_grid)
                }
            } else {
                f619(calculated_parent.unwrap(), &local_grid)
            };

            T149::Warp {
                document_grid,
                rows,
                cols,
                is_quad_transform,
            }
        }
        1 => {
            let base_angle = moc.rotation_deformers.base_angles[ssi];

            let local_origin_x = moc
                .rotation_deformer_keyforms
                .origin_x
                .get(kf_default)
                .copied()
                .unwrap_or(0.0);
            let local_origin_y = moc
                .rotation_deformer_keyforms
                .origin_y
                .get(kf_default)
                .copied()
                .unwrap_or(0.0);
            let form_angle = moc
                .rotation_deformer_keyforms
                .angles
                .get(kf_default)
                .copied()
                .unwrap_or(0.0);
            let local_scale = if moc.rotation_deformers.keyform_sources_count[ssi] == 0 {
                1.0
            } else {
                moc.rotation_deformer_keyforms
                    .scales
                    .get(kf_default)
                    .map_or(1.0, |raw| raw * rotation_scale_factor)
            };
            let calculated_total_scale = parent_total_scale * local_scale;
            let local_reflect_x = moc
                .rotation_deformer_keyforms
                .is_reflect_x
                .get(kf_default)
                .copied()
                .unwrap_or(0)
                != 0;
            let local_reflect_y = moc
                .rotation_deformer_keyforms
                .is_reflect_y
                .get(kf_default)
                .copied()
                .unwrap_or(0)
                != 0;

            let ((x, y), calculated_angle) = if parent < 0 {
                changed_root = true;
                let [x, y] = if !for_placement
                    && moc.rotation_deformers.keyform_sources_count[ssi] > 0
                    && kf_default < moc.rotation_deformer_keyforms.opacities.len()
                {
                    converter.f522(di, kf_default, [local_origin_x, local_origin_y])?
                } else {
                    let y = if for_placement {
                        -local_origin_y
                    } else {
                        local_origin_y
                    };
                    let (x, y) = f353(
                        local_origin_x,
                        y,
                        converter.ppu,
                        converter.canvas_origin_x,
                        converter.canvas_origin_y,
                    );
                    [
                        x + converter.display_canvas.shift_x,
                        y + converter.display_canvas.shift_y,
                    ]
                };
                ((x, y), form_angle)
            } else {
                let (origin, inherited) =
                    f447(calculated_parent.unwrap(), local_origin_x, local_origin_y);
                (origin, form_angle + inherited)
            };
            T149::Rotation {
                origin_x: x,
                origin_y: y,
                angle_rad: (calculated_angle + base_angle).to_radians(),
                total_scale: calculated_total_scale,
                reflect_x: local_reflect_x,
                reflect_y: local_reflect_y,
            }
        }
        _ => T149::Warp {
            document_grid: vec![],
            rows: 0,
            cols: 0,
            is_quad_transform: true,
        },
    };
    Ok((form, changed_root))
}
