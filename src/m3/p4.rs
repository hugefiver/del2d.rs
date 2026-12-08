use super::{T006, T029, T076, T077, f113, f468, f470, f482, f483, f673};
use std::io::{Error, ErrorKind, Read, Seek};
use std::ops::Range;

#[derive(Debug)]
pub(crate) struct T122 {
    pub rows: Vec<T121>,
    pub forms: Vec<T120>,
}

#[derive(Debug)]
pub(crate) struct T121 {
    pub owner: usize,
    pub material: T006,
    pub inverted: bool,
    pub masks: Range<usize>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct T120 {
    pub opacity: f32,
    pub multiply: [f32; 3],
    pub screen: [f32; 3],
}

pub(super) fn validate_spans(c: &T029, offsets: &[u32], len: u64) -> Result<(), T077> {
    let n = c.f393();
    let k = c.f392();
    for (slot, name, count, width) in [
        (152, "Parts.offscreen", c.parts(), 4),
        (154, "Offscreen.runtimeSpace", n, 8),
        (155, "Offscreen.owner", n, 4),
        (156, "Offscreen.flags", n, 1),
        (157, "Offscreen.blendMode", n, 4),
        (158, "Offscreen.maskBegin", n, 4),
        (159, "Offscreen.maskCount", n, 4),
        (160, "PartKeyforms.offscreen", c.part_keyforms(), 4),
        (161, "OffscreenForm.opacity", k, 4),
        (162, "OffscreenForm.multiplyIndex", k, 4),
        (163, "OffscreenForm.screenIndex", k, 4),
    ] {
        f113(offsets, slot, name, count as usize, width, len)?;
    }
    if n > 0 {
        f113(
            offsets,
            80,
            "drawableMasks",
            c.drawable_masks() as usize,
            4,
            len,
        )?;
        for slot in 108..114 {
            let count = if slot < 111 { c.f304() } else { c.f306() };
            f113(offsets, slot, "keyform color plane", count as usize, 4, len)?;
        }
    }
    Ok(())
}

pub(super) fn read<R: Read + Seek>(r: &mut R, moc: &T076, len: u64) -> Result<Option<T122>, T077> {
    let offsets = &moc.offsets;
    let n = moc.counts.f393() as usize;
    let owners = f470(r, offsets, 155, "Offscreen.owner", n, len)?;
    let part_rows = &moc.parts.offscreen_rendering_sources_indices;
    let form_rows = &moc
        .part_keyforms
        .offscreen_rendering_keyform_sources_indices;
    for (part, &row) in part_rows.iter().enumerate() {
        let enabled = row >= 0;
        if enabled && owners[row as usize] != part as i32 {
            return Err(Error::new(
                ErrorKind::InvalidData,
                format!("offscreen row {row} does not belong to Part {part}"),
            )
            .into());
        }
        if enabled {
            f667(moc, part)?;
        }
        let count = moc.parts.keyform_sources_count[part] as usize;
        if count == 0 {
            if enabled {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    format!("offscreen Part {part} has no ordinary keyform"),
                )
                .into());
            }
            continue;
        }
        let begin = moc.parts.keyform_sources_begin[part] as usize;
        for (i, &form) in form_rows[begin..begin + count].iter().enumerate() {
            if enabled != (form >= 0) {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    format!(
                        "offscreen Part {part} and ordinary keyform {} disagree on offscreen use",
                        begin + i
                    ),
                )
                .into());
            }
        }
    }
    for (row, &owner) in owners.iter().enumerate() {
        if part_rows.get(owner as usize) != Some(&(row as i32)) {
            return Err(Error::new(
                ErrorKind::InvalidData,
                format!("offscreen row {row} has no matching Part owner"),
            )
            .into());
        }
    }
    if n == 0 {
        return Ok(None);
    }
    let flags = f483(r, offsets, 156, "Offscreen.flags", n, len)?;
    let blends = f482(r, offsets, 157, "Offscreen.blendMode", n, len)?;
    let begins = f470(r, offsets, 158, "Offscreen.maskBegin", n, len)?;
    let counts = f470(r, offsets, 159, "Offscreen.maskCount", n, len)?;
    let mut rows = Vec::with_capacity(n);
    for i in 0..n {
        let material = T006::decode(blends[i], "Offscreen")?;
        if flags[i] & !0x08 != (0x04 | material.f315()) {
            return Err(T077::InvalidEnum {
                owner: "Offscreen",
                field: "flags",
                value: flags[i].into(),
            });
        }
        let (begin, count) = (begins[i], counts[i]);
        if begin < 0 || count < 0 || begin as u64 + count as u64 > moc.drawable_masks.len() as u64 {
            return Err(T077::InvalidRange {
                owner: "Offscreen",
                field: "masks",
                begin,
                count,
                len: moc.drawable_masks.len(),
            });
        }
        let masks = begin as usize..begin as usize + count as usize;
        rows.push(T121 {
            owner: owners[i] as usize,
            material,
            inverted: flags[i] & 0x08 != 0,
            masks,
        });
    }
    let mut planes = |slot, count| -> Result<[Vec<f32>; 3], T077> {
        Ok([
            f468(r, offsets, slot, "keyform color R", count, len)?,
            f468(r, offsets, slot + 1, "keyform color G", count, len)?,
            f468(r, offsets, slot + 2, "keyform color B", count, len)?,
        ])
    };
    let mul = planes(108, moc.counts.f304() as usize)?;
    let scr = planes(111, moc.counts.f306() as usize)?;
    let k = moc
        .offscreen_rendering_keyforms
        .as_ref()
        .expect("V5.3 keyform table");
    let forms: Vec<_> = (0..k.opacities.len())
        .map(|i| {
            let m = k.keyform_multiply_color_sources_begin[i] as usize;
            let s = k.keyform_screen_color_sources_begin[i] as usize;
            T120 {
                opacity: k.opacities[i],
                multiply: mul.each_ref().map(|p| p[m]),
                screen: scr.each_ref().map(|p| p[s]),
            }
        })
        .collect();
    for (i, &row) in form_rows.iter().enumerate().filter(|(_, row)| **row >= 0) {
        let f = forms[row as usize];
        if !moc.part_keyforms.draw_orders[i].is_finite()
            || !f.opacity.is_finite()
            || !f.multiply.into_iter().chain(f.screen).all(f32::is_finite)
        {
            return Err(Error::new(
                ErrorKind::InvalidData,
                format!("nonfinite value in offscreen Part keyform {i}"),
            )
            .into());
        }
    }
    Ok(Some(T122 { rows, forms }))
}

fn f667(moc: &T076, part: usize) -> Result<(), T077> {
    let binding = moc.parts.keyform_binding_indices[part];
    if binding < 0 {
        return Ok(());
    }
    let grids = &moc.keyform_bindings;
    f673(
        "Parts",
        "keyformBinding",
        binding,
        grids.parameter_binding_index_sources_begin.len(),
    )?;
    let begin = grids.parameter_binding_index_sources_begin[binding as usize];
    let count = grids.parameter_binding_index_sources_count[binding as usize];
    for axis in 0..count as usize {
        let pb = moc.parameter_binding_indices[begin as usize + axis] as usize;
        let owners = moc
            .parameters
            .parameter_binding_sources_begin
            .iter()
            .zip(&moc.parameters.parameter_binding_sources_count)
            .filter(|&(&first, &length)| {
                let first = first as usize;
                (first..first + length as usize).contains(&pb)
            })
            .take(2)
            .count();
        if owners != 1 {
            return Err(Error::new(
                ErrorKind::InvalidData,
                format!(
                    "offscreen Part {part} parameter binding {pb} must have one source parameter"
                ),
            )
            .into());
        }
        let key_begin = moc.parameter_bindings.keys_sources_begin[pb];
        let key_count = moc.parameter_bindings.keys_sources_count[pb];
        for key in 0..key_count as usize {
            if !moc.keys[key_begin as usize + key].is_finite() {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    format!(
                        "nonfinite key in offscreen Part {part}, parameter binding {pb}, key {key}"
                    ),
                )
                .into());
            }
        }
    }
    Ok(())
}
