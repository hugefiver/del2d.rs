use super::*;

pub(super) fn f670(width: u32, height: u32) -> Result<(), T150> {
    if width == 0 || height == 0 {
        return Err(T150::ZeroDimensions);
    }
    let pixels = u64::from(width) * u64::from(height);
    if width > K057 || height > K057 || pixels > K058 {
        return Err(T150::DimensionsTooLarge {
            width,
            height,
            max_dimension: K057,
            max_pixels: K058,
        });
    }
    Ok(())
}

pub fn f729(width: u32, height: u32, rgba: &[u8], layer_name: &str) -> Result<Vec<u8>, T150> {
    let layer = T152 {
        name: layer_name,
        x: 0,
        y: 0,
        width,
        height,
        rgba,
        opacity: 255,
        visible: true,
    };
    f715(width, height, &[layer])
}

pub fn f715(width: u32, height: u32, layers: &[T152<'_>]) -> Result<Vec<u8>, T150> {
    let layers: Vec<T151<'_>> = layers.iter().cloned().map(T151::Raster).collect();
    f722(width, height, &layers)
}

pub fn f722(width: u32, height: u32, layers: &[T151<'_>]) -> Result<Vec<u8>, T150> {
    let mut out = Vec::new();
    f725(&mut out, width, height, layers)?;
    Ok(out)
}

pub fn f725<W: Write>(
    writer: &mut W,
    width: u32,
    height: u32,
    layers: &[T151<'_>],
) -> Result<(), T150> {
    f726(writer, width, height, layers, None, None, None)
}

pub(super) fn f726<W: Write>(
    writer: &mut W,
    width: u32,
    height: u32,
    layers: &[T151<'_>],
    blend_overrides: Option<&[&'static [u8; 4]]>,
    masks: Option<&BTreeMap<usize, Vec<u8>>>,
    materials: Option<&BTreeMap<usize, T153>>,
) -> Result<(), T150> {
    f670(width, height)?;

    let pixel_count = width.checked_mul(height).ok_or(T150::OutOfRange {
        field: "pixel_count",
        value: u64::MAX,
    })? as usize;
    for layer in layers {
        f671(width, height, layer)?;
    }
    if let Some(masks) = masks {
        for (&index, mask) in masks {
            let Some(T151::Raster(layer)) = layers.get(index) else {
                return Err(T150::InvalidMaskLayer { index });
            };
            let expected = layer.width as usize * layer.height as usize;
            if mask.len() != expected {
                return Err(T150::MaskLengthMismatch {
                    expected,
                    actual: mask.len(),
                });
            }
        }
    }

    i32::try_from(height).map_err(|_| T150::OutOfRange {
        field: "height",
        value: height as u64,
    })?;
    i32::try_from(width).map_err(|_| T150::OutOfRange {
        field: "width",
        value: width as u64,
    })?;
    let _pixel_count = pixel_count;
    let mut rows = T160::new(width as usize);
    let planned_layers = f424(layers, blend_overrides, masks, materials, &mut rows)?;
    let unpadded_layer_info_len = layer_info_len(&planned_layers)?;
    let layer_info_len = if unpadded_layer_info_len % 2 != 0 {
        unpadded_layer_info_len + 1
    } else {
        unpadded_layer_info_len
    };
    let layer_and_mask_len = layer_info_len.checked_add(8).ok_or(T150::OutOfRange {
        field: "layer_and_mask_length",
        value: u64::MAX,
    })?;

    let mut header = [0; 26];
    write_header(&mut header.as_mut_slice(), width, height)?;
    writer.write_all(&header)?;
    f732(writer, 0)?;
    f712(writer)?;
    f732(writer, f615("layer_and_mask_length", layer_and_mask_len)?)?;
    f732(writer, f615("layer_info_length", layer_info_len)?)?;
    f710(
        writer,
        i16::try_from(layers.len()).map_err(|_| T150::OutOfRange {
            field: "layer_count",
            value: layers.len() as u64,
        })?,
    )?;

    for planned in &planned_layers {
        f714(writer, planned)?;
    }
    for (index, layer) in layers.iter().enumerate() {
        f713(
            writer,
            layer,
            masks.and_then(|masks| masks.get(&index).map(Vec::as_slice)),
            &mut rows,
        )?;
    }
    if unpadded_layer_info_len % 2 != 0 {
        writer.write_all(&[0])?;
    }
    f732(writer, 0)?;
    f716(writer, height, &mut rows)?;
    Ok(())
}

pub fn f719<W: Write>(
    writer: &mut W,
    width: u32,
    height: u32,
    layers: &[T125],
) -> Result<(), T150> {
    let borrowed_layers: Vec<_> = layers.iter().map(T125::borrowed).collect();
    let blend_overrides: Vec<_> = layers.iter().map(f404).collect();
    f726(
        writer,
        width,
        height,
        &borrowed_layers,
        Some(&blend_overrides),
        None,
        None,
    )
}

pub(crate) fn f720<W: Write>(
    writer: &mut W,
    width: u32,
    height: u32,
    layers: &[T125],
    masks: &BTreeMap<usize, Vec<u8>>,
    materials: &BTreeMap<usize, T153>,
) -> Result<(), T150> {
    let borrowed_layers: Vec<_> = layers.iter().map(T125::borrowed).collect();
    let blend_overrides: Vec<_> = layers.iter().map(f404).collect();
    f726(
        writer,
        width,
        height,
        &borrowed_layers,
        Some(&blend_overrides),
        Some(masks),
        Some(materials),
    )
}

pub(super) fn write_header<W: Write>(writer: &mut W, width: u32, height: u32) -> Result<(), T150> {
    writer.write_all(K088)?;
    f730(writer, K089)?;
    writer.write_all(&[0u8; 6])?;
    f730(writer, K083)?;
    f732(writer, height)?;
    f732(writer, width)?;
    f730(writer, K087)?;
    f730(writer, K084)
}

pub(super) fn f730<W: Write>(writer: &mut W, value: u16) -> Result<(), T150> {
    writer.write_all(&value.to_be_bytes())?;
    Ok(())
}

pub(super) fn f710<W: Write>(writer: &mut W, value: i16) -> Result<(), T150> {
    writer.write_all(&value.to_be_bytes())?;
    Ok(())
}

pub(super) fn f731(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_be_bytes());
}

pub(super) fn f732<W: Write>(writer: &mut W, value: u32) -> Result<(), T150> {
    writer.write_all(&value.to_be_bytes())?;
    Ok(())
}

pub(super) fn f711<W: Write>(writer: &mut W, value: i32) -> Result<(), T150> {
    writer.write_all(&value.to_be_bytes())?;
    Ok(())
}

pub(super) struct T160 {
    raw: Vec<u8>,
    encoded: Vec<u8>,
}

impl T160 {
    pub(super) fn new(width: usize) -> Self {
        Self {
            raw: vec![0; width],
            encoded: Vec::with_capacity(f199(width)),
        }
    }
}

pub(super) const K081: &[u8; 4] = b"pass";

pub(super) fn f424(
    layers: &[T151<'_>],
    blend_overrides: Option<&[&'static [u8; 4]]>,
    masks: Option<&BTreeMap<usize, Vec<u8>>>,
    materials: Option<&BTreeMap<usize, T153>>,
    rows: &mut T160,
) -> Result<Vec<T138>, T150> {
    let mut planned = Vec::with_capacity(layers.len());
    for (index, layer) in layers.iter().enumerate() {
        let mut channel_ids = f308(layer);
        let mut channel_lengths = f309(layer, rows)?;
        let material = materials.and_then(|materials| materials.get(&index));
        let blend_mode = material
            .map(|material| material.blend_key)
            .or_else(|| blend_overrides.and_then(|overrides| overrides.get(index).copied()))
            .unwrap_or(b"norm");
        let mut name_storage = [0u8; 255];
        let name = f556(layer_name(layer), &mut name_storage);
        let mut extra_data = Vec::with_capacity(f463(name.len()));
        if let Some(mask) = masks.and_then(|masks| masks.get(&index)) {
            channel_ids.push(K028);
            channel_lengths.push(f110("mask_channel_length", 2, mask.len())?);
            let (top, left, bottom, right) = f307(layer)?;
            f731(&mut extra_data, 20);
            for coord in [top, left, bottom, right] {
                extra_data.extend_from_slice(&coord.to_be_bytes());
            }
            extra_data.extend_from_slice(&[0, 0, 0, 0]);
        } else {
            f731(&mut extra_data, 0);
        }
        f731(&mut extra_data, 0);
        f721(&mut extra_data, name);
        if let Some(section_divider_type) = f313(layer) {
            f728(&mut extra_data, section_divider_type, K081);
        }
        if matches!(layer, T151::Raster(_))
            && material.is_some_and(|material| !material.transparency_shapes_layer)
        {
            extra_data.extend_from_slice(b"8BIMtsly");
            f731(&mut extra_data, 4);
            extra_data.extend_from_slice(&[0; 4]);
        }
        planned.push(T138 {
            bounds: f307(layer)?,
            channel_ids,
            channel_lengths,
            blend_mode,
            opacity: f312(layer),
            flags: f310(layer),
            extra_data,
        });
    }
    Ok(planned)
}

pub(super) fn layer_info_len(planned_layers: &[T138]) -> Result<usize, T150> {
    let mut len = 2usize;
    for planned in planned_layers {
        let record_len = f429(planned)?;
        len = f110("layer_info_length", len, record_len)?;
    }
    for planned in planned_layers {
        for channel_len in &planned.channel_lengths {
            len = f110("layer_info_length", len, *channel_len)?;
        }
    }
    Ok(len)
}

pub(super) fn f429(planned: &T138) -> Result<usize, T150> {
    let channel_table_len = planned
        .channel_ids
        .len()
        .checked_mul(6)
        .ok_or(T150::OutOfRange {
            field: "layer_record_length",
            value: u64::MAX,
        })?;
    let len = 16usize;
    let len = f110("layer_record_length", len, 2)?;
    let len = f110("layer_record_length", len, channel_table_len)?;
    let len = f110("layer_record_length", len, 4 + 4 + 1 + 1 + 1 + 1 + 4)?;
    f110("layer_record_length", len, planned.extra_data.len())
}

pub(super) fn f714<W: Write>(writer: &mut W, planned: &T138) -> Result<(), T150> {
    let (top, left, bottom, right) = planned.bounds;
    f711(writer, top)?;
    f711(writer, left)?;
    f711(writer, bottom)?;
    f711(writer, right)?;
    f730(
        writer,
        u16::try_from(planned.channel_ids.len()).map_err(|_| T150::OutOfRange {
            field: "layer_channel_count",
            value: planned.channel_ids.len() as u64,
        })?,
    )?;
    for (channel_id, channel_len) in planned.channel_ids.iter().zip(&planned.channel_lengths) {
        f710(writer, *channel_id)?;
        f732(writer, f615("channel_data_length", *channel_len)?)?;
    }
    writer.write_all(b"8BIM")?;
    writer.write_all(planned.blend_mode)?;
    writer.write_all(&[planned.opacity, 0, planned.flags, 0])?;
    f732(
        writer,
        f615("layer_extra_data_length", planned.extra_data.len())?,
    )?;
    writer.write_all(&planned.extra_data)?;
    Ok(())
}

pub(super) fn f615(field: &'static str, len: usize) -> Result<u32, T150> {
    u32::try_from(len).map_err(|_| T150::OutOfRange {
        field,
        value: len as u64,
    })
}

pub(super) fn f110(field: &'static str, lhs: usize, rhs: usize) -> Result<usize, T150> {
    lhs.checked_add(rhs).ok_or(T150::OutOfRange {
        field,
        value: u64::MAX,
    })
}

pub(super) fn f671(width: u32, height: u32, layer: &T151<'_>) -> Result<(), T150> {
    let T151::Raster(layer) = layer else {
        return Ok(());
    };
    if layer.width == 0 || layer.height == 0 {
        return Err(T150::ZeroDimensions);
    }
    if layer.x < 0
        || layer.y < 0
        || layer.x as u32 >= width
        || layer.y as u32 >= height
        || (layer.x as u32).saturating_add(layer.width) > width
        || (layer.y as u32).saturating_add(layer.height) > height
    {
        return Err(T150::OutOfRange {
            field: "layer_bounds",
            value: ((layer.x.max(0) as u64) << 32) | (layer.y.max(0) as u64),
        });
    }

    let expected_len = (layer.width as usize)
        .checked_mul(layer.height as usize)
        .and_then(|count| count.checked_mul(4))
        .ok_or(T150::OutOfRange {
            field: "rgba_length",
            value: u64::MAX,
        })?;

    if layer.rgba.len() != expected_len {
        return Err(T150::RgbaLengthMismatch {
            expected: expected_len,
            actual: layer.rgba.len(),
        });
    }
    Ok(())
}

pub(super) fn f307(layer: &T151<'_>) -> Result<(i32, i32, i32, i32), T150> {
    let T151::Raster(layer) = layer else {
        return Ok((0, 0, 0, 0));
    };
    let top = layer.y;
    let left = layer.x;
    let bottom = top
        .checked_add(i32::try_from(layer.height).map_err(|_| T150::OutOfRange {
            field: "layer_height",
            value: layer.height as u64,
        })?)
        .ok_or(T150::OutOfRange {
            field: "layer_bottom",
            value: u64::MAX,
        })?;
    let right = left
        .checked_add(i32::try_from(layer.width).map_err(|_| T150::OutOfRange {
            field: "layer_width",
            value: layer.width as u64,
        })?)
        .ok_or(T150::OutOfRange {
            field: "layer_right",
            value: u64::MAX,
        })?;
    Ok((top, left, bottom, right))
}

pub(super) fn f308(layer: &T151<'_>) -> Vec<i16> {
    match layer {
        T151::Raster(_) | T151::GroupStart { .. } | T151::GroupEnd => {
            K049.iter().map(|(id, _)| *id).collect()
        }
    }
}

pub(super) fn f309(layer: &T151<'_>, rows: &mut T160) -> Result<Vec<usize>, T150> {
    match layer {
        T151::Raster(layer) => {
            let width = layer.width as usize;
            let height = layer.height as usize;
            let row = &mut rows.raw[..width];
            let encoded = &mut rows.encoded;
            let mut lengths = Vec::with_capacity(4);
            for &(_, channel_index) in &K049 {
                let mut channel_len = 2 + height * 2;
                for y in 0..height {
                    f221(row, width, layer.rgba, y, channel_index);
                    f407(row, encoded);
                    channel_len =
                        channel_len
                            .checked_add(encoded.len())
                            .ok_or(T150::OutOfRange {
                                field: "channel_encoded_length",
                                value: u64::MAX,
                            })?;
                }
                lengths.push(channel_len);
            }
            Ok(lengths)
        }
        T151::GroupStart { .. } | T151::GroupEnd => Ok(vec![2; K049.len()]),
    }
}

pub(super) fn f713<W: Write>(
    writer: &mut W,
    layer: &T151<'_>,
    mask: Option<&[u8]>,
    rows: &mut T160,
) -> Result<(), T150> {
    let T151::Raster(layer) = layer else {
        for _ in &K049 {
            f730(writer, K085)?;
        }
        return Ok(());
    };
    for &(_, channel_index) in &K049 {
        f727(
            writer,
            layer.width,
            layer.height,
            layer.rgba,
            channel_index,
            rows,
        )?;
    }
    if let Some(mask) = mask {
        f730(writer, K086)?;
        writer.write_all(mask)?;
    }
    Ok(())
}

pub(super) fn layer_name<'a>(layer: &'a T151<'a>) -> &'a str {
    match layer {
        T151::Raster(layer) => layer.name,
        T151::GroupStart { name, .. } => name.as_str(),
        T151::GroupEnd => "</Layer group>",
    }
}

pub(super) fn f312(layer: &T151<'_>) -> u8 {
    match layer {
        T151::Raster(layer) => layer.opacity,
        T151::GroupStart { .. } => 255,
        T151::GroupEnd => 0,
    }
}

pub(super) fn f310(layer: &T151<'_>) -> u8 {
    let visible = match layer {
        T151::Raster(layer) => layer.visible,
        T151::GroupStart { visible, .. } => *visible,
        T151::GroupEnd => false,
    };
    if visible { 0 } else { 0b0000_0010 }
}

pub(super) fn f404(layer: &T125) -> &'static [u8; 4] {
    match layer {
        T125::Raster(layer) => match layer.blend_mode.as_deref().and_then(f385) {
            Some("norm") => b"norm",
            Some("lddg") => b"lddg",
            Some("mul ") => b"mul ",
            Some("scrn") => b"scrn",
            _ => b"norm",
        },
        T125::GroupStart { .. } | T125::GroupEnd => b"norm",
    }
}

pub fn f385(value: &str) -> Option<&'static str> {
    let value = value.trim();
    [
        ("norm", &["norm", "normal"][..]),
        (
            "lddg",
            &["lddg", "add", "additive", "lineardodge", "linear_dodge"],
        ),
        ("mul ", &["mul", "multiply"]),
        ("scrn", &["scrn", "scr", "screen"]),
    ]
    .into_iter()
    .find_map(|(key, names)| {
        names
            .iter()
            .any(|n| value.eq_ignore_ascii_case(n))
            .then_some(key)
    })
}

pub(super) fn f313(layer: &T151<'_>) -> Option<u32> {
    match layer {
        T151::Raster(_) => None,
        T151::GroupStart { .. } => Some(1),
        T151::GroupEnd => Some(3),
    }
}

pub(super) fn f728(out: &mut Vec<u8>, divider_type: u32, blend_mode: &[u8; 4]) {
    out.extend_from_slice(b"8BIM");
    out.extend_from_slice(b"lsct");
    f731(out, 12);
    f731(out, divider_type);
    out.extend_from_slice(b"8BIM");
    out.extend_from_slice(blend_mode);
}

pub(super) fn f712<W: Write>(writer: &mut W) -> Result<(), T150> {
    const K000: &[u8; 14] = b"8BIM\x04\x00\x00\x00\x00\x00\x00\x02\x00\x00";
    f732(writer, K000.len() as u32)?;
    writer.write_all(K000)?;
    Ok(())
}

pub(super) fn f556<'a>(layer_name: &str, out: &'a mut [u8; 255]) -> &'a [u8] {
    if layer_name.is_empty() {
        return b"Layer";
    }
    let mut len = 0;
    for (dst, ch) in out.iter_mut().zip(layer_name.chars()) {
        *dst = if ch.is_ascii_graphic() || ch == ' ' {
            ch as u8
        } else {
            b'_'
        };
        len += 1;
    }
    &out[..len]
}

pub(super) fn f721(out: &mut Vec<u8>, bytes: &[u8]) {
    let name_len = bytes.len().min(255);
    out.push(name_len as u8);
    out.extend_from_slice(&bytes[..name_len]);
    let pad = (4 - ((1 + name_len) % 4)) % 4;
    for _ in 0..pad {
        out.push(0);
    }
}

pub(super) fn f727<W: Write>(
    writer: &mut W,
    width: u32,
    height: u32,
    rgba: &[u8],
    channel_index: usize,
    rows: &mut T160,
) -> Result<(), T150> {
    let width = width as usize;
    let height = height as usize;
    f730(writer, K085)?;
    let row = &mut rows.raw[..width];
    let encoded = &mut rows.encoded;

    for y in 0..height {
        f221(row, width, rgba, y, channel_index);
        f407(row, encoded);
        f730(
            writer,
            u16::try_from(encoded.len()).map_err(|_| T150::OutOfRange {
                field: "packbits_row_length",
                value: encoded.len() as u64,
            })?,
        )?;
    }
    for y in 0..height {
        f221(row, width, rgba, y, channel_index);
        f407(row, encoded);
        writer.write_all(encoded)?;
    }
    Ok(())
}

pub(super) fn f221(row: &mut [u8], width: usize, rgba: &[u8], y: usize, channel_index: usize) {
    for (x, value) in row.iter_mut().enumerate() {
        let src = (y * width + x) * 4 + channel_index;
        *value = rgba[src];
    }
}

pub(super) fn f716<W: Write>(writer: &mut W, height: u32, rows: &mut T160) -> Result<(), T150> {
    f730(writer, K085)?;
    let height_usize = height as usize;
    rows.raw.fill(0);
    f407(&rows.raw, &mut rows.encoded);
    let encoded_zero_row = &rows.encoded;
    for _ in 0..4 * height_usize {
        f730(
            writer,
            u16::try_from(encoded_zero_row.len()).map_err(|_| T150::OutOfRange {
                field: "packbits_row_length",
                value: encoded_zero_row.len() as u64,
            })?,
        )?;
    }
    for _ in 0..4 * height_usize {
        writer.write_all(encoded_zero_row)?;
    }
    Ok(())
}

pub fn f406(row: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    f407(row, &mut out);
    out
}

pub(super) fn f407(row: &[u8], out: &mut Vec<u8>) {
    out.clear();
    let mut i = 0;

    while i < row.len() {
        let run_len = f501(row, i);
        if run_len >= 3 {
            let chunk = run_len.min(128);
            out.push((257 - chunk as u16) as u8);
            out.push(row[i]);
            i += chunk;
            continue;
        }

        let lit_start = i;
        i += 1;
        while i < row.len() {
            let next_run = f501(row, i);
            if next_run >= 3 || (i - lit_start) >= 128 {
                break;
            }
            i += 1;
        }

        let lit_len = i - lit_start;
        out.push((lit_len - 1) as u8);
        out.extend_from_slice(&row[lit_start..lit_start + lit_len]);
    }
}

pub(super) fn f501(row: &[u8], start: usize) -> usize {
    let value = row[start];
    let mut len = 1;
    while start + len < row.len() && row[start + len] == value && len < 128 {
        len += 1;
    }
    len
}
