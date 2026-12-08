use super::*;

pub(super) fn f590<R: Read + Seek>(r: &mut R) -> Result<u64, T077> {
    let pos = r.stream_position()?;
    let len = r.seek(SeekFrom::End(0))?;
    r.seek(SeekFrom::Start(pos))?;
    Ok(len)
}

pub(super) fn f111(
    slot: usize,
    name: &'static str,
    offset: u32,
    count: usize,
    elem_size: usize,
    file_len: u64,
) -> Result<Option<u64>, T077> {
    if count == 0 {
        return Ok(None);
    }
    if offset == 0 {
        return Err(T077::MissingSection { slot, name, count });
    }
    let byte_len = count
        .checked_mul(elem_size)
        .ok_or(T077::SectionSizeOverflow {
            slot,
            name,
            count,
            elem_size,
        })?;
    let offset = u64::from(offset);
    let byte_len = byte_len as u64;
    let end = offset
        .checked_add(byte_len)
        .ok_or(T077::SectionOutOfBounds {
            slot,
            name,
            offset,
            byte_len,
            file_len,
        })?;
    if end > file_len {
        return Err(T077::SectionOutOfBounds {
            slot,
            name,
            offset,
            byte_len,
            file_len,
        });
    }
    Ok(Some(offset))
}

pub(super) fn f113(
    offsets: &[u32],
    slot: usize,
    name: &'static str,
    count: usize,
    width: usize,
    file_len: u64,
) -> Result<(), T077> {
    let offset = offsets[slot];
    if let Some(start) = f111(slot, name, offset, count, width, file_len)?
        && let Some(next) = offsets.iter().copied().filter(|&o| o > offset).min()
        && start + (count * width) as u64 > u64::from(next)
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("MOC3 section {slot} ({name}) crosses next section at {next}"),
        )
        .into());
    }
    Ok(())
}

pub(super) fn f470<R: Read + Seek>(
    r: &mut R,
    offsets: &[u32],
    slot: usize,
    name: &'static str,
    count: usize,
    file_len: u64,
) -> Result<Vec<i32>, T077> {
    let Some(offset) = f111(slot, name, off(offsets, slot), count, 4, file_len)? else {
        return Ok(Vec::new());
    };
    r.seek(SeekFrom::Start(offset))?;
    let mut buf = vec![0; count];
    r.read_i32_into::<LE>(&mut buf)?;
    Ok(buf)
}

pub(super) fn f482<R: Read + Seek>(
    r: &mut R,
    offsets: &[u32],
    slot: usize,
    name: &'static str,
    count: usize,
    file_len: u64,
) -> Result<Vec<u32>, T077> {
    let Some(offset) = f111(slot, name, off(offsets, slot), count, 4, file_len)? else {
        return Ok(Vec::new());
    };
    r.seek(SeekFrom::Start(offset))?;
    let mut buf = vec![0; count];
    r.read_u32_into::<LE>(&mut buf)?;
    Ok(buf)
}

pub(super) fn f468<R: Read + Seek>(
    r: &mut R,
    offsets: &[u32],
    slot: usize,
    name: &'static str,
    count: usize,
    file_len: u64,
) -> Result<Vec<f32>, T077> {
    let Some(offset) = f111(slot, name, off(offsets, slot), count, 4, file_len)? else {
        return Ok(Vec::new());
    };
    r.seek(SeekFrom::Start(offset))?;
    let mut buf = vec![0.0; count];
    r.read_f32_into::<LE>(&mut buf)?;
    Ok(buf)
}

pub(super) fn f469<R: Read + Seek>(
    r: &mut R,
    offsets: &[u32],
    slot: usize,
    name: &'static str,
    count: usize,
    file_len: u64,
) -> Result<Vec<i16>, T077> {
    let Some(offset) = f111(slot, name, off(offsets, slot), count, 2, file_len)? else {
        return Ok(Vec::new());
    };
    r.seek(SeekFrom::Start(offset))?;
    let mut buf = vec![0; count];
    r.read_i16_into::<LE>(&mut buf)?;
    Ok(buf)
}

pub(super) fn f483<R: Read + Seek>(
    r: &mut R,
    offsets: &[u32],
    slot: usize,
    name: &'static str,
    count: usize,
    file_len: u64,
) -> Result<Vec<u8>, T077> {
    let Some(offset) = f111(slot, name, off(offsets, slot), count, 1, file_len)? else {
        return Ok(Vec::new());
    };
    r.seek(SeekFrom::Start(offset))?;
    let mut buf = vec![0u8; count];
    r.read_exact(&mut buf)?;
    Ok(buf)
}

pub(super) fn f471<R: Read + Seek>(
    r: &mut R,
    offsets: &[u32],
    slot: usize,
    name: &'static str,
    count: usize,
    file_len: u64,
) -> Result<Vec<String>, T077> {
    let Some(offset) = f111(slot, name, off(offsets, slot), count, 64, file_len)? else {
        return Ok(Vec::new());
    };
    r.seek(SeekFrom::Start(offset))?;
    let mut ids = Vec::with_capacity(count);
    let mut buf = [0u8; 64];
    for _ in 0..count {
        r.read_exact(&mut buf)?;
        let end = buf.iter().position(|&b| b == 0).unwrap_or(64);
        let raw = buf[..end].to_vec();
        let id = String::from_utf8(raw).map_err(|source| T077::InvalidUtf8 {
            section: name,
            index: ids.len(),
            source,
        })?;
        ids.push(id);
    }
    Ok(ids)
}

pub(super) fn f210(
    section: &'static str,
    field: &'static str,
    actual: usize,
    expected: usize,
) -> Result<(), T077> {
    if actual != expected {
        return Err(T077::ParallelArrayLength {
            section,
            field,
            expected,
            actual,
        });
    }
    Ok(())
}

pub(super) fn f665(
    owner: &'static str,
    field: &'static str,
    index: i32,
    len: usize,
) -> Result<(), T077> {
    if index < 0 {
        return Ok(());
    }
    if (index as usize) >= len {
        return Err(T077::InvalidIndex {
            owner,
            field,
            index,
            len,
        });
    }
    Ok(())
}

pub(super) fn f673(
    owner: &'static str,
    field: &'static str,
    index: i32,
    len: usize,
) -> Result<(), T077> {
    if index < 0 || (index as usize) >= len {
        return Err(T077::InvalidIndex {
            owner,
            field,
            index,
            len,
        });
    }
    Ok(())
}

pub(super) fn f672(
    owner: &'static str,
    field: &'static str,
    begin: i32,
    count: i32,
    len: usize,
) -> Result<(), T077> {
    if count == 0 && begin == -1 {
        return Ok(());
    }
    if begin < 0 || count < 0 {
        return Err(T077::InvalidRange {
            owner,
            field,
            begin,
            count,
            len,
        });
    }
    let begin_usize = begin as usize;
    let count_usize = count as usize;
    let end = begin_usize
        .checked_add(count_usize)
        .ok_or(T077::InvalidRange {
            owner,
            field,
            begin,
            count,
            len,
        })?;
    if end > len {
        return Err(T077::InvalidRange {
            owner,
            field,
            begin,
            count,
            len,
        });
    }
    Ok(())
}

pub(super) fn f645(
    owner: &'static str,
    field: &'static str,
    begin: i32,
    vertex_count: i32,
    len: usize,
) -> Result<(), T077> {
    let count = vertex_count.checked_mul(2).ok_or(T077::InvalidRange {
        owner,
        field,
        begin,
        count: vertex_count,
        len,
    })?;
    f672(owner, field, begin, count, len)
}

pub(super) fn off(offsets: &[u32], slot: usize) -> u32 {
    offsets.get(slot).copied().unwrap_or(0)
}

impl T076 {
    pub(crate) fn f023<E>(
        &self,
        index: usize,
        invalid: impl Fn(&'static str, i32, i32, usize) -> E,
    ) -> Result<(&[f32], &[i16]), E> {
        let span = |field, begin: i32, count: i32, len: usize| {
            if (begin, count) == (-1, 0) {
                return Ok(0..0);
            }
            match begin.checked_add(count) {
                Some(end) if begin >= 0 && count >= 0 && end as usize <= len => {
                    Ok(begin as usize..end as usize)
                }
                _ => Err(invalid(field, begin, count, len)),
            }
        };
        let meshes = &self.art_meshes;
        let uv_begin = meshes.uv_sources_begin[index];
        let vertices = meshes.vertex_counts[index];
        let uv_count = vertices
            .checked_mul(2)
            .ok_or_else(|| invalid("uvSourcesBegin", uv_begin, vertices, self.uvs.len()))?;
        let uvs = span("uvSourcesBegin", uv_begin, uv_count, self.uvs.len())?;
        let indices = span(
            "positionIndexSources",
            meshes.position_index_sources_begin[index],
            meshes.position_index_sources_count[index],
            self.position_indices.len(),
        )?;
        Ok((&self.uvs[uvs], &self.position_indices[indices]))
    }

    pub fn f639(&self) -> Result<(), T077> {
        let parts = self.counts.parts() as usize;
        let deformers = self.counts.deformers() as usize;
        let warp = self.counts.warp_deformers() as usize;
        let rotation = self.counts.rotation_deformers() as usize;
        let art_meshes = self.counts.art_meshes() as usize;
        let parameters = self.counts.parameters() as usize;
        let part_keyforms = self.counts.part_keyforms() as usize;
        let warp_keyforms = self.counts.warp_deformer_keyforms() as usize;
        let rotation_keyforms = self.counts.rotation_deformer_keyforms() as usize;
        let art_mesh_keyforms = self.counts.art_mesh_keyforms() as usize;
        let parameter_binding_indices = self.counts.parameter_binding_indices() as usize;
        let keyform_bindings = self.counts.keyform_bindings() as usize;
        let parameter_bindings = self.counts.parameter_bindings() as usize;
        let drawable_masks = self.counts.drawable_masks() as usize;
        let draw_order_groups = self.counts.draw_order_groups() as usize;
        let draw_order_group_objects = self.counts.draw_order_group_objects() as usize;
        let glue = self.counts.glue() as usize;
        let glue_info = self.counts.glue_info() as usize;
        let glue_keyforms = self.counts.glue_keyforms() as usize;

        f210("Parts", "ids", self.parts.ids.len(), parts)?;
        f210(
            "Parts",
            "keyformBindingIndices",
            self.parts.keyform_binding_indices.len(),
            parts,
        )?;
        f210(
            "Parts",
            "keyformSourcesBegin",
            self.parts.keyform_sources_begin.len(),
            parts,
        )?;
        f210(
            "Parts",
            "keyformSourcesCount",
            self.parts.keyform_sources_count.len(),
            parts,
        )?;
        f210("Parts", "isVisible", self.parts.is_visible.len(), parts)?;
        f210("Parts", "isEnabled", self.parts.is_enabled.len(), parts)?;
        f210(
            "Parts",
            "parentPartIndices",
            self.parts.parent_part_indices.len(),
            parts,
        )?;
        for &idx in &self.parts.parent_part_indices {
            f665("Parts", "parentPartIndices", idx, parts)?;
        }
        for (&begin, &count) in self
            .parts
            .keyform_sources_begin
            .iter()
            .zip(&self.parts.keyform_sources_count)
        {
            f672(
                "Parts",
                "keyformSources",
                begin,
                count,
                self.part_keyforms.draw_orders.len(),
            )?;
        }

        f210("Deformers", "ids", self.deformers.ids.len(), deformers)?;
        f210(
            "Deformers",
            "keyformBindingIndices",
            self.deformers.keyform_binding_indices.len(),
            deformers,
        )?;
        f210(
            "Deformers",
            "isVisible",
            self.deformers.is_visible.len(),
            deformers,
        )?;
        f210(
            "Deformers",
            "isEnabled",
            self.deformers.is_enabled.len(),
            deformers,
        )?;
        f210(
            "Deformers",
            "parentPartIndices",
            self.deformers.parent_part_indices.len(),
            deformers,
        )?;
        f210(
            "Deformers",
            "parentDeformerIndices",
            self.deformers.parent_deformer_indices.len(),
            deformers,
        )?;
        f210("Deformers", "types", self.deformers.types.len(), deformers)?;
        f210(
            "Deformers",
            "specificSourcesIndices",
            self.deformers.specific_sources_indices.len(),
            deformers,
        )?;
        for &idx in &self.deformers.parent_part_indices {
            f665("Deformers", "parentPartIndices", idx, parts)?;
        }
        for &idx in &self.deformers.parent_deformer_indices {
            f665("Deformers", "parentDeformerIndices", idx, deformers)?;
        }
        for (&ty, &idx) in self
            .deformers
            .types
            .iter()
            .zip(&self.deformers.specific_sources_indices)
        {
            match ty {
                0 => f673("Deformers", "specificSourcesIndices", idx, warp)?,
                1 => f673("Deformers", "specificSourcesIndices", idx, rotation)?,
                value => {
                    return Err(T077::InvalidEnum {
                        owner: "Deformers",
                        field: "types",
                        value,
                    });
                }
            }
        }

        f210(
            "WarpDeformers",
            "keyformBindingBandSourcesIndex",
            self.warp_deformers.keyform_binding_band_sources_index.len(),
            warp,
        )?;
        f210(
            "WarpDeformers",
            "keyformSourcesBegin",
            self.warp_deformers.keyform_sources_begin.len(),
            warp,
        )?;
        f210(
            "WarpDeformers",
            "keyformSourcesCount",
            self.warp_deformers.keyform_sources_count.len(),
            warp,
        )?;
        f210(
            "WarpDeformers",
            "vertexCounts",
            self.warp_deformers.vertex_counts.len(),
            warp,
        )?;
        f210(
            "WarpDeformers",
            "rows",
            self.warp_deformers.rows.len(),
            warp,
        )?;
        f210(
            "WarpDeformers",
            "columns",
            self.warp_deformers.columns.len(),
            warp,
        )?;
        for &row in &self.warp_deformers.rows {
            if row < 0 {
                return Err(T077::InvalidRange {
                    owner: "WarpDeformers",
                    field: "rows",
                    begin: row,
                    count: 0,
                    len: 0,
                });
            }
        }
        for &column in &self.warp_deformers.columns {
            if column < 0 {
                return Err(T077::InvalidRange {
                    owner: "WarpDeformers",
                    field: "columns",
                    begin: column,
                    count: 0,
                    len: 0,
                });
            }
        }
        f210(
            "WarpDeformerKeyforms",
            "opacities",
            self.warp_deformer_keyforms.opacities.len(),
            warp_keyforms,
        )?;
        f210(
            "WarpDeformerKeyforms",
            "keyformPositionSourcesBegin",
            self.warp_deformer_keyforms
                .keyform_position_sources_begin
                .len(),
            warp_keyforms,
        )?;
        for (warp_index, (&begin, &count)) in self
            .warp_deformers
            .keyform_sources_begin
            .iter()
            .zip(&self.warp_deformers.keyform_sources_count)
            .enumerate()
        {
            f672(
                "WarpDeformers",
                "keyformSources",
                begin,
                count,
                warp_keyforms,
            )?;
            let vertex_count = self.warp_deformers.vertex_counts[warp_index];
            if vertex_count > 0 {
                for keyform_index in begin as usize..begin as usize + count as usize {
                    f645(
                        "WarpDeformerKeyforms",
                        "keyformPositionSourcesBegin",
                        self.warp_deformer_keyforms.keyform_position_sources_begin[keyform_index],
                        vertex_count,
                        self.keyform_positions.len(),
                    )?;
                }
            }
        }

        f210(
            "RotationDeformers",
            "keyformBindingIndices",
            self.rotation_deformers.keyform_binding_indices.len(),
            rotation,
        )?;
        f210(
            "RotationDeformers",
            "keyformSourcesBegin",
            self.rotation_deformers.keyform_sources_begin.len(),
            rotation,
        )?;
        f210(
            "RotationDeformers",
            "keyformSourcesCount",
            self.rotation_deformers.keyform_sources_count.len(),
            rotation,
        )?;
        f210(
            "RotationDeformers",
            "baseAngles",
            self.rotation_deformers.base_angles.len(),
            rotation,
        )?;
        for (&begin, &count) in self
            .rotation_deformers
            .keyform_sources_begin
            .iter()
            .zip(&self.rotation_deformers.keyform_sources_count)
        {
            f672(
                "RotationDeformers",
                "keyformSources",
                begin,
                count,
                rotation_keyforms,
            )?;
        }

        f210(
            "RotationDeformerKeyforms",
            "opacities",
            self.rotation_deformer_keyforms.opacities.len(),
            rotation_keyforms,
        )?;
        f210(
            "RotationDeformerKeyforms",
            "angles",
            self.rotation_deformer_keyforms.angles.len(),
            rotation_keyforms,
        )?;
        f210(
            "RotationDeformerKeyforms",
            "originX",
            self.rotation_deformer_keyforms.origin_x.len(),
            rotation_keyforms,
        )?;
        f210(
            "RotationDeformerKeyforms",
            "originY",
            self.rotation_deformer_keyforms.origin_y.len(),
            rotation_keyforms,
        )?;
        f210(
            "RotationDeformerKeyforms",
            "scales",
            self.rotation_deformer_keyforms.scales.len(),
            rotation_keyforms,
        )?;
        f210(
            "RotationDeformerKeyforms",
            "isReflectX",
            self.rotation_deformer_keyforms.is_reflect_x.len(),
            rotation_keyforms,
        )?;
        f210(
            "RotationDeformerKeyforms",
            "isReflectY",
            self.rotation_deformer_keyforms.is_reflect_y.len(),
            rotation_keyforms,
        )?;

        self.f633(art_meshes, deformers, drawable_masks, art_mesh_keyforms)?;
        self.f635(
            parameters,
            parameter_bindings,
            parameter_binding_indices,
            keyform_bindings,
        )?;
        self.f642(
            draw_order_groups,
            draw_order_group_objects,
            art_meshes,
            parts,
        )?;
        self.f649(glue, glue_info, glue_keyforms, art_meshes)?;

        if let Some(v3_3) = &self.warp_deformer_keyforms_v3_3 {
            f210(
                "WarpDeformerKeyformsV3_3",
                "isQuadSource",
                v3_3.is_quad_source.len(),
                warp,
            )?;
        }

        if let Some(offscreen) = &self.offscreen_rendering_keyforms {
            let offscreen_count = self.counts.f392() as usize;
            f210(
                "OffscreenRenderingKeyforms",
                "opacities",
                offscreen.opacities.len(),
                offscreen_count,
            )?;
            f210(
                "OffscreenRenderingKeyforms",
                "keyformMultiplyColorSourcesBegin",
                offscreen.keyform_multiply_color_sources_begin.len(),
                offscreen_count,
            )?;
            f210(
                "OffscreenRenderingKeyforms",
                "keyformScreenColorSourcesBegin",
                offscreen.keyform_screen_color_sources_begin.len(),
                offscreen_count,
            )?;
            for &idx in &offscreen.keyform_multiply_color_sources_begin {
                f673(
                    "OffscreenRenderingKeyforms",
                    "keyformMultiplyColorSourcesBegin",
                    idx,
                    self.counts.f304() as usize,
                )?;
            }
            for &idx in &offscreen.keyform_screen_color_sources_begin {
                f673(
                    "OffscreenRenderingKeyforms",
                    "keyformScreenColorSourcesBegin",
                    idx,
                    self.counts.f306() as usize,
                )?;
            }
            f210(
                "Parts",
                "offscreenRenderingSourcesIndices",
                self.parts.offscreen_rendering_sources_indices.len(),
                parts,
            )?;
            for &idx in &self.parts.offscreen_rendering_sources_indices {
                f665(
                    "Parts",
                    "offscreenRenderingSourcesIndices",
                    idx,
                    self.counts.f393() as usize,
                )?;
            }
            f210(
                "PartKeyforms",
                "offscreenRenderingKeyformSourcesIndices",
                self.part_keyforms
                    .offscreen_rendering_keyform_sources_indices
                    .len(),
                part_keyforms,
            )?;
            for &idx in &self
                .part_keyforms
                .offscreen_rendering_keyform_sources_indices
            {
                f665(
                    "PartKeyforms",
                    "offscreenRenderingKeyformSourcesIndices",
                    idx,
                    offscreen_count,
                )?;
            }
        }

        Ok(())
    }

    fn f633(
        &self,
        art_meshes: usize,
        deformers: usize,
        drawable_masks: usize,
        art_mesh_keyforms: usize,
    ) -> Result<(), T077> {
        f210("ArtMeshes", "ids", self.art_meshes.ids.len(), art_meshes)?;
        f210(
            "ArtMeshes",
            "keyformBindingIndices",
            self.art_meshes.keyform_binding_indices.len(),
            art_meshes,
        )?;
        f210(
            "ArtMeshes",
            "keyformSourcesBegin",
            self.art_meshes.keyform_sources_begin.len(),
            art_meshes,
        )?;
        f210(
            "ArtMeshes",
            "keyformSourcesCount",
            self.art_meshes.keyform_sources_count.len(),
            art_meshes,
        )?;
        f210(
            "ArtMeshes",
            "isVisible",
            self.art_meshes.is_visible.len(),
            art_meshes,
        )?;
        f210(
            "ArtMeshes",
            "isEnabled",
            self.art_meshes.is_enabled.len(),
            art_meshes,
        )?;
        f210(
            "ArtMeshes",
            "parentPartIndices",
            self.art_meshes.parent_part_indices.len(),
            art_meshes,
        )?;
        f210(
            "ArtMeshes",
            "parentDeformerIndices",
            self.art_meshes.parent_deformer_indices.len(),
            art_meshes,
        )?;
        f210(
            "ArtMeshes",
            "textureNos",
            self.art_meshes.texture_nos.len(),
            art_meshes,
        )?;
        f210(
            "ArtMeshes",
            "drawableFlags",
            self.art_meshes.drawable_flags.len(),
            art_meshes,
        )?;
        f210(
            "ArtMeshes",
            "vertexCounts",
            self.art_meshes.vertex_counts.len(),
            art_meshes,
        )?;
        f210(
            "ArtMeshes",
            "uvSourcesBegin",
            self.art_meshes.uv_sources_begin.len(),
            art_meshes,
        )?;
        f210(
            "ArtMeshes",
            "positionIndexSourcesBegin",
            self.art_meshes.position_index_sources_begin.len(),
            art_meshes,
        )?;
        f210(
            "ArtMeshes",
            "positionIndexSourcesCount",
            self.art_meshes.position_index_sources_count.len(),
            art_meshes,
        )?;
        f210(
            "ArtMeshes",
            "drawableMaskSourcesBegin",
            self.art_meshes.drawable_mask_sources_begin.len(),
            art_meshes,
        )?;
        f210(
            "ArtMeshes",
            "drawableMaskSourcesCount",
            self.art_meshes.drawable_mask_sources_count.len(),
            art_meshes,
        )?;
        for &idx in &self.art_meshes.parent_part_indices {
            f665(
                "ArtMeshes",
                "parentPartIndices",
                idx,
                self.counts.parts() as usize,
            )?;
        }
        for &idx in &self.art_meshes.parent_deformer_indices {
            f665("ArtMeshes", "parentDeformerIndices", idx, deformers)?;
        }
        f210(
            "ArtMeshKeyforms",
            "opacities",
            self.art_mesh_keyforms.opacities.len(),
            art_mesh_keyforms,
        )?;
        f210(
            "ArtMeshKeyforms",
            "drawOrders",
            self.art_mesh_keyforms.draw_orders.len(),
            art_mesh_keyforms,
        )?;
        f210(
            "ArtMeshKeyforms",
            "keyformPositionSourcesBegin",
            self.art_mesh_keyforms.keyform_position_sources_begin.len(),
            art_mesh_keyforms,
        )?;
        for (mesh_index, (&begin, &count)) in self
            .art_meshes
            .keyform_sources_begin
            .iter()
            .zip(&self.art_meshes.keyform_sources_count)
            .enumerate()
        {
            f672(
                "ArtMeshes",
                "keyformSources",
                begin,
                count,
                art_mesh_keyforms,
            )?;
            let vertex_count = self.art_meshes.vertex_counts[mesh_index];
            self.f023(mesh_index, |field, begin, count, len| T077::InvalidRange {
                owner: "ArtMeshes",
                field,
                begin,
                count,
                len,
            })?;
            f672(
                "ArtMeshes",
                "drawableMaskSources",
                self.art_meshes.drawable_mask_sources_begin[mesh_index],
                self.art_meshes.drawable_mask_sources_count[mesh_index],
                drawable_masks,
            )?;
            for keyform_index in begin as usize..begin as usize + count as usize {
                let pos_begin =
                    self.art_mesh_keyforms.keyform_position_sources_begin[keyform_index];
                if pos_begin >= 0 {
                    f645(
                        "ArtMeshKeyforms",
                        "keyformPositionSourcesBegin",
                        pos_begin,
                        vertex_count,
                        self.keyform_positions.len(),
                    )?;
                }
            }
        }
        Ok(())
    }

    fn f635(
        &self,
        parameters: usize,
        parameter_bindings: usize,
        parameter_binding_indices: usize,
        keyform_bindings: usize,
    ) -> Result<(), T077> {
        f210("Parameters", "ids", self.parameters.ids.len(), parameters)?;
        f210(
            "Parameters",
            "maxValues",
            self.parameters.max_values.len(),
            parameters,
        )?;
        f210(
            "Parameters",
            "minValues",
            self.parameters.min_values.len(),
            parameters,
        )?;
        f210(
            "Parameters",
            "defaultValues",
            self.parameters.default_values.len(),
            parameters,
        )?;
        f210(
            "Parameters",
            "isRepeat",
            self.parameters.is_repeat.len(),
            parameters,
        )?;
        f210(
            "Parameters",
            "decimalPlaces",
            self.parameters.decimal_places.len(),
            parameters,
        )?;
        f210(
            "Parameters",
            "parameterBindingSourcesBegin",
            self.parameters.parameter_binding_sources_begin.len(),
            parameters,
        )?;
        f210(
            "Parameters",
            "parameterBindingSourcesCount",
            self.parameters.parameter_binding_sources_count.len(),
            parameters,
        )?;
        for (&begin, &count) in self
            .parameters
            .parameter_binding_sources_begin
            .iter()
            .zip(&self.parameters.parameter_binding_sources_count)
        {
            f672(
                "Parameters",
                "parameterBindingSources",
                begin,
                count,
                parameter_bindings,
            )?;
        }

        f210(
            "KeyformBindings",
            "parameterBindingIndexSourcesBegin",
            self.keyform_bindings
                .parameter_binding_index_sources_begin
                .len(),
            keyform_bindings,
        )?;
        f210(
            "KeyformBindings",
            "parameterBindingIndexSourcesCount",
            self.keyform_bindings
                .parameter_binding_index_sources_count
                .len(),
            keyform_bindings,
        )?;
        for (&begin, &count) in self
            .keyform_bindings
            .parameter_binding_index_sources_begin
            .iter()
            .zip(&self.keyform_bindings.parameter_binding_index_sources_count)
        {
            f672(
                "KeyformBindings",
                "parameterBindingIndexSources",
                begin,
                count,
                parameter_binding_indices,
            )?;
        }

        f210(
            "ParameterBindings",
            "keysSourcesBegin",
            self.parameter_bindings.keys_sources_begin.len(),
            parameter_bindings,
        )?;
        f210(
            "ParameterBindings",
            "keysSourcesCount",
            self.parameter_bindings.keys_sources_count.len(),
            parameter_bindings,
        )?;
        for (&begin, &count) in self
            .parameter_bindings
            .keys_sources_begin
            .iter()
            .zip(&self.parameter_bindings.keys_sources_count)
        {
            f672(
                "ParameterBindings",
                "keysSources",
                begin,
                count,
                self.keys.len(),
            )?;
        }
        if let Some(extensions) = &self.parameter_extensions {
            f210(
                "ParameterExtensions",
                "keysSourcesBegin",
                extensions.keys_sources_begin.len(),
                parameters,
            )?;
            f210(
                "ParameterExtensions",
                "keysSourcesCount",
                extensions.keys_sources_count.len(),
                parameters,
            )?;
            for (&begin, &count) in extensions
                .keys_sources_begin
                .iter()
                .zip(&extensions.keys_sources_count)
            {
                f672(
                    "ParameterExtensions",
                    "keysSources",
                    begin,
                    count,
                    self.keys.len(),
                )?;
            }
        }
        f210(
            "ParameterBindingIndices",
            "indices",
            self.parameter_binding_indices.len(),
            parameter_binding_indices,
        )?;
        for &idx in &self.parameter_binding_indices {
            f673(
                "ParameterBindingIndices",
                "indices",
                idx,
                parameter_bindings,
            )?;
        }
        Ok(())
    }

    fn f642(
        &self,
        draw_order_groups: usize,
        draw_order_group_objects: usize,
        art_meshes: usize,
        parts: usize,
    ) -> Result<(), T077> {
        f210(
            "DrawableMasks",
            "artMeshSourcesIndices",
            self.drawable_masks.len(),
            self.counts.drawable_masks() as usize,
        )?;
        for &idx in &self.drawable_masks {
            f673("DrawableMasks", "artMeshSourcesIndices", idx, art_meshes)?;
        }
        f210(
            "DrawOrderGroups",
            "objectSourcesBegin",
            self.draw_order_groups.object_sources_begin.len(),
            draw_order_groups,
        )?;
        f210(
            "DrawOrderGroups",
            "objectSourcesCount",
            self.draw_order_groups.object_sources_count.len(),
            draw_order_groups,
        )?;
        f210(
            "DrawOrderGroups",
            "objectSourcesTotalCount",
            self.draw_order_groups.object_sources_total_count.len(),
            draw_order_groups,
        )?;
        f210(
            "DrawOrderGroups",
            "maximumDrawOrders",
            self.draw_order_groups.maximum_draw_orders.len(),
            draw_order_groups,
        )?;
        f210(
            "DrawOrderGroups",
            "minimumDrawOrders",
            self.draw_order_groups.minimum_draw_orders.len(),
            draw_order_groups,
        )?;
        for ((&begin, &count), &total_count) in self
            .draw_order_groups
            .object_sources_begin
            .iter()
            .zip(&self.draw_order_groups.object_sources_count)
            .zip(&self.draw_order_groups.object_sources_total_count)
        {
            f672(
                "DrawOrderGroups",
                "objectSources",
                begin,
                count,
                draw_order_group_objects,
            )?;
            if total_count < count {
                return Err(T077::InvalidRange {
                    owner: "DrawOrderGroups",
                    field: "objectSourcesTotalCount",
                    begin: total_count,
                    count,
                    len: draw_order_group_objects,
                });
            }
        }

        f210(
            "DrawOrderGroupObjects",
            "types",
            self.draw_order_group_objects.types.len(),
            draw_order_group_objects,
        )?;
        f210(
            "DrawOrderGroupObjects",
            "indices",
            self.draw_order_group_objects.indices.len(),
            draw_order_group_objects,
        )?;
        f210(
            "DrawOrderGroupObjects",
            "selfIndices",
            self.draw_order_group_objects.self_indices.len(),
            draw_order_group_objects,
        )?;
        for (&ty, &idx) in self
            .draw_order_group_objects
            .types
            .iter()
            .zip(&self.draw_order_group_objects.indices)
        {
            match ty {
                0 => f673("DrawOrderGroupObjects", "indices", idx, art_meshes)?,
                1 => f673("DrawOrderGroupObjects", "indices", idx, parts)?,
                value => {
                    return Err(T077::InvalidEnum {
                        owner: "DrawOrderGroupObjects",
                        field: "types",
                        value,
                    });
                }
            }
        }
        for &idx in &self.draw_order_group_objects.self_indices {
            f665(
                "DrawOrderGroupObjects",
                "selfIndices",
                idx,
                draw_order_group_objects,
            )?;
        }
        Ok(())
    }

    pub(super) fn f649(
        &self,
        glue: usize,
        glue_info: usize,
        glue_keyforms: usize,
        art_meshes: usize,
    ) -> Result<(), T077> {
        f210("Glue", "ids", self.glue.ids.len(), glue)?;
        f210(
            "Glue",
            "keyformBindingIndices",
            self.glue.keyform_binding_indices.len(),
            glue,
        )?;
        f210(
            "Glue",
            "keyformSourcesBegin",
            self.glue.keyform_sources_begin.len(),
            glue,
        )?;
        f210(
            "Glue",
            "keyformSourcesCount",
            self.glue.keyform_sources_count.len(),
            glue,
        )?;
        f210(
            "Glue",
            "artMeshIndicesA",
            self.glue.art_mesh_indices_a.len(),
            glue,
        )?;
        f210(
            "Glue",
            "artMeshIndicesB",
            self.glue.art_mesh_indices_b.len(),
            glue,
        )?;
        f210(
            "Glue",
            "glueInfoSourcesBegin",
            self.glue.glue_info_sources_begin.len(),
            glue,
        )?;
        f210(
            "Glue",
            "glueInfoSourcesCount",
            self.glue.glue_info_sources_count.len(),
            glue,
        )?;
        for &idx in &self.glue.art_mesh_indices_a {
            f673("Glue", "artMeshIndicesA", idx, art_meshes)?;
        }
        for &idx in &self.glue.art_mesh_indices_b {
            f673("Glue", "artMeshIndicesB", idx, art_meshes)?;
        }
        for (&begin, &count) in self
            .glue
            .keyform_sources_begin
            .iter()
            .zip(&self.glue.keyform_sources_count)
        {
            f672("Glue", "keyformSources", begin, count, glue_keyforms)?;
        }
        for (&begin, &count) in self
            .glue
            .glue_info_sources_begin
            .iter()
            .zip(&self.glue.glue_info_sources_count)
        {
            f672("Glue", "glueInfoSources", begin, count, glue_info)?;
        }

        f210(
            "GlueInfo",
            "weights",
            self.glue_info.weights.len(),
            glue_info,
        )?;
        f210(
            "GlueInfo",
            "positionIndices",
            self.glue_info.position_indices.len(),
            glue_info,
        )?;
        for i in 0..glue {
            let count = self.glue.glue_info_sources_count[i] as usize;
            if count == 0 {
                continue;
            }
            let begin = self.glue.glue_info_sources_begin[i] as usize;
            let vertices = &self.glue_info.position_indices[begin..begin + count];
            let a = self.glue.art_mesh_indices_a[i] as usize;
            let b = self.glue.art_mesh_indices_b[i] as usize;
            let limits = [a, b].map(|mesh| self.art_meshes.vertex_counts[mesh] as usize);
            f650(
                vertices,
                limits,
                || T077::ParallelArrayLength {
                    section: "GlueInfo",
                    field: "B endpoints",
                    expected: count.div_ceil(2),
                    actual: count / 2,
                },
                |field, index, len| T077::InvalidIndex {
                    owner: "GlueInfo",
                    field,
                    index,
                    len,
                },
            )?;
        }
        f210(
            "GlueKeyforms",
            "intensities",
            self.glue_keyforms.intensities.len(),
            glue_keyforms,
        )?;
        Ok(())
    }

    pub fn read<R: Read + Seek>(r: &mut R) -> Result<Self, T077> {
        Ok(T078::f473(r, false)?.model)
    }
}

impl T078 {
    pub fn read<R: Read + Seek>(r: &mut R) -> Result<Self, T077> {
        Self::f473(r, true)
    }

    fn f473<R: Read + Seek>(r: &mut R, full: bool) -> Result<Self, T077> {
        let mut magic = [0u8; 4];
        r.read_exact(&mut magic)?;
        if &magic != b"MOC3" {
            return Err(T077::BadMagic(magic[0], magic[1], magic[2], magic[3]));
        }

        let version_byte = r.read_u8()?;
        let version = Version::f256(version_byte)?;
        let is_big_endian = r.read_u8()? != 0;

        if is_big_endian {
            return Err(T077::BigEndianUnsupported);
        }

        r.seek(SeekFrom::Start(64))?;

        debug!(
            "MOC3 header: version={}, big_endian={}",
            version, is_big_endian
        );

        let header = Header {
            version,
            is_big_endian,
        };

        let slot_count = version.f394();
        let mut offsets = vec![0; slot_count];
        r.read_u32_into::<LE>(&mut offsets)?;

        let non_zero = offsets.iter().filter(|&&o| o != 0).count();
        debug!("Offset table: {} slots, {} non-zero", slot_count, non_zero);

        for (i, &o) in offsets.iter().enumerate() {
            if o != 0 {
                trace!("  slot {:>3}: {:#010X}", i, o);
            }
        }

        let file_len = f590(r)?;

        let max_counts = if version >= Version::V5_03 {
            38
        } else if version >= Version::V5_00 {
            35
        } else if version >= Version::V4_02 {
            32
        } else {
            23
        };
        let raw = f482(r, &offsets, 0, "CountInfo", max_counts, file_len)?;
        debug!("CountInfo: {} values read", raw.len());
        for (i, &c) in raw.iter().enumerate() {
            if c != 0 {
                trace!("  count[{:>2}] = {}", i, c);
            }
        }
        let counts = T029 { raw };
        let read_scalar_morphs = full
            && version >= Version::V4_02
            && (counts.f054() > 0
                || counts.f050() > 0
                || counts.f051() > 0
                || counts.f052() > 0
                || counts.f053() > 0
                || (version == Version::V5_03 && counts.get(37) > 0));
        if read_scalar_morphs {
            p5::validate_spans(&counts, &offsets, file_len, version)?;
        }
        let read_offscreen = full && version == Version::V5_03;
        if read_offscreen {
            p4::validate_spans(&counts, &offsets, file_len)?;
        }

        let canvas_offset = f111(1, "CanvasInfo", off(&offsets, 1), 21, 1, file_len)?
            .expect("nonzero CanvasInfo field byte count requires an offset");
        r.seek(SeekFrom::Start(canvas_offset))?;
        let canvas = T018 {
            pixels_per_unit: r.read_f32::<LE>()?,
            origin_x: r.read_f32::<LE>()?,
            origin_y: r.read_f32::<LE>()?,
            width: r.read_f32::<LE>()?,
            height: r.read_f32::<LE>()?,
            flags: r.read_u8()?,
        };
        debug!(
            "Canvas: {}x{}, origin=({},{}), ppu={}, flags={}",
            canvas.width,
            canvas.height,
            canvas.origin_x,
            canvas.origin_y,
            canvas.pixels_per_unit,
            canvas.flags
        );

        let n_parts = counts.parts() as usize;
        let n_deformers = counts.deformers() as usize;
        let n_warp = counts.warp_deformers() as usize;
        let n_rot = counts.rotation_deformers() as usize;
        let n_art = counts.art_meshes() as usize;
        let art_mesh_materials = if version == Version::V5_03 {
            Some(p2::read(r, &offsets, n_art, file_len)?)
        } else {
            None
        };
        let n_params = counts.parameters() as usize;
        let n_part_kf = counts.part_keyforms() as usize;
        let n_warp_kf = counts.warp_deformer_keyforms() as usize;
        let n_rot_kf = counts.rotation_deformer_keyforms() as usize;
        let n_art_kf = counts.art_mesh_keyforms() as usize;
        let n_kf_pos = counts.keyform_positions() as usize;
        let n_param_bind_idx = counts.parameter_binding_indices() as usize;
        let n_kf_bind = counts.keyform_bindings() as usize;
        let n_param_bind = counts.parameter_bindings() as usize;
        let n_keys = counts.keys() as usize;
        let n_uvs = counts.uvs() as usize;
        let n_pos_idx = counts.position_indices() as usize;
        let n_draw_masks = counts.drawable_masks() as usize;
        let n_dog = counts.draw_order_groups() as usize;
        let n_dogo = counts.draw_order_group_objects() as usize;
        let n_glue = counts.glue() as usize;
        let n_glue_info = counts.glue_info() as usize;
        let n_glue_kf = counts.glue_keyforms() as usize;
        let n_offscreen_kf = counts.f392() as usize;

        debug!("Reading Parts: count={}", n_parts);
        let parts = Parts {
            ids: f471(r, &offsets, 3, "Parts.ids", n_parts, file_len)?,
            keyform_binding_indices: f470(
                r,
                &offsets,
                4,
                "Parts.keyformBindingIndices",
                n_parts,
                file_len,
            )?,
            keyform_sources_begin: f470(
                r,
                &offsets,
                5,
                "Parts.keyformSourcesBegin",
                n_parts,
                file_len,
            )?,
            keyform_sources_count: f470(
                r,
                &offsets,
                6,
                "Parts.keyformSourcesCount",
                n_parts,
                file_len,
            )?,
            is_visible: f482(r, &offsets, 7, "Parts.isVisible", n_parts, file_len)?,
            is_enabled: f482(r, &offsets, 8, "Parts.isEnabled", n_parts, file_len)?,
            parent_part_indices: f470(
                r,
                &offsets,
                9,
                "Parts.parentPartIndices",
                n_parts,
                file_len,
            )?,
            offscreen_rendering_sources_indices: if version >= Version::V5_03 {
                f470(
                    r,
                    &offsets,
                    152,
                    "Parts.offscreenRenderingSourcesIndices",
                    n_parts,
                    file_len,
                )?
            } else {
                Vec::new()
            },
        };

        debug!("Reading Deformers: count={}", n_deformers);
        let deformers = T034 {
            ids: f471(r, &offsets, 11, "Deformers.ids", n_deformers, file_len)?,
            keyform_binding_indices: f470(
                r,
                &offsets,
                12,
                "Deformers.keyformBindingIndices",
                n_deformers,
                file_len,
            )?,
            is_visible: f482(
                r,
                &offsets,
                13,
                "Deformers.isVisible",
                n_deformers,
                file_len,
            )?,
            is_enabled: f482(
                r,
                &offsets,
                14,
                "Deformers.isEnabled",
                n_deformers,
                file_len,
            )?,
            parent_part_indices: f470(
                r,
                &offsets,
                15,
                "Deformers.parentPartIndices",
                n_deformers,
                file_len,
            )?,
            parent_deformer_indices: f470(
                r,
                &offsets,
                16,
                "Deformers.parentDeformerIndices",
                n_deformers,
                file_len,
            )?,
            types: f482(r, &offsets, 17, "Deformers.types", n_deformers, file_len)?,
            specific_sources_indices: f470(
                r,
                &offsets,
                18,
                "Deformers.specificSourcesIndices",
                n_deformers,
                file_len,
            )?,
        };

        debug!("Reading WarpDeformers: count={}", n_warp);
        let warp_deformers = T246 {
            keyform_binding_band_sources_index: f470(
                r,
                &offsets,
                19,
                "WarpDeformers.keyformBindingBandSourcesIndex",
                n_warp,
                file_len,
            )?,
            keyform_sources_begin: f470(
                r,
                &offsets,
                20,
                "WarpDeformers.keyformSourcesBegin",
                n_warp,
                file_len,
            )?,
            keyform_sources_count: f470(
                r,
                &offsets,
                21,
                "WarpDeformers.keyformSourcesCount",
                n_warp,
                file_len,
            )?,
            vertex_counts: f470(
                r,
                &offsets,
                22,
                "WarpDeformers.vertexCounts",
                n_warp,
                file_len,
            )?,
            rows: f470(r, &offsets, 23, "WarpDeformers.rows", n_warp, file_len)?,
            columns: f470(r, &offsets, 24, "WarpDeformers.columns", n_warp, file_len)?,
        };

        debug!("Reading RotationDeformers: count={}", n_rot);
        let rotation_deformers = T159 {
            keyform_binding_indices: f470(
                r,
                &offsets,
                25,
                "RotationDeformers.keyformBindingIndices",
                n_rot,
                file_len,
            )?,
            keyform_sources_begin: f470(
                r,
                &offsets,
                26,
                "RotationDeformers.keyformSourcesBegin",
                n_rot,
                file_len,
            )?,
            keyform_sources_count: f470(
                r,
                &offsets,
                27,
                "RotationDeformers.keyformSourcesCount",
                n_rot,
                file_len,
            )?,
            base_angles: f468(
                r,
                &offsets,
                28,
                "RotationDeformers.baseAngles",
                n_rot,
                file_len,
            )?,
        };

        debug!("Reading ArtMeshes: count={}", n_art);
        let art_meshes = T009 {
            ids: f471(r, &offsets, 33, "ArtMeshes.ids", n_art, file_len)?,
            keyform_binding_indices: f470(
                r,
                &offsets,
                34,
                "ArtMeshes.keyformBindingIndices",
                n_art,
                file_len,
            )?,
            keyform_sources_begin: f470(
                r,
                &offsets,
                35,
                "ArtMeshes.keyformSourcesBegin",
                n_art,
                file_len,
            )?,
            keyform_sources_count: f470(
                r,
                &offsets,
                36,
                "ArtMeshes.keyformSourcesCount",
                n_art,
                file_len,
            )?,
            is_visible: f482(r, &offsets, 37, "ArtMeshes.isVisible", n_art, file_len)?,
            is_enabled: f482(r, &offsets, 38, "ArtMeshes.isEnabled", n_art, file_len)?,
            parent_part_indices: f470(
                r,
                &offsets,
                39,
                "ArtMeshes.parentPartIndices",
                n_art,
                file_len,
            )?,
            parent_deformer_indices: f470(
                r,
                &offsets,
                40,
                "ArtMeshes.parentDeformerIndices",
                n_art,
                file_len,
            )?,
            texture_nos: f482(r, &offsets, 41, "ArtMeshes.textureNos", n_art, file_len)?,
            drawable_flags: f483(r, &offsets, 42, "ArtMeshes.drawableFlags", n_art, file_len)?,
            vertex_counts: f470(r, &offsets, 43, "ArtMeshes.vertexCounts", n_art, file_len)?,
            uv_sources_begin: f470(r, &offsets, 44, "ArtMeshes.uvSourcesBegin", n_art, file_len)?,
            position_index_sources_begin: f470(
                r,
                &offsets,
                45,
                "ArtMeshes.positionIndexSourcesBegin",
                n_art,
                file_len,
            )?,
            position_index_sources_count: f470(
                r,
                &offsets,
                46,
                "ArtMeshes.positionIndexSourcesCount",
                n_art,
                file_len,
            )?,
            drawable_mask_sources_begin: f470(
                r,
                &offsets,
                47,
                "ArtMeshes.drawableMaskSourcesBegin",
                n_art,
                file_len,
            )?,
            drawable_mask_sources_count: f470(
                r,
                &offsets,
                48,
                "ArtMeshes.drawableMaskSourcesCount",
                n_art,
                file_len,
            )?,
        };

        debug!("Reading Parameters: count={}", n_params);
        let parameters = T131 {
            ids: f471(r, &offsets, 50, "Parameters.ids", n_params, file_len)?,
            max_values: f468(r, &offsets, 51, "Parameters.maxValues", n_params, file_len)?,
            min_values: f468(r, &offsets, 52, "Parameters.minValues", n_params, file_len)?,
            default_values: f468(
                r,
                &offsets,
                53,
                "Parameters.defaultValues",
                n_params,
                file_len,
            )?,
            is_repeat: f482(r, &offsets, 54, "Parameters.isRepeat", n_params, file_len)?,
            decimal_places: f482(
                r,
                &offsets,
                55,
                "Parameters.decimalPlaces",
                n_params,
                file_len,
            )?,
            parameter_binding_sources_begin: f470(
                r,
                &offsets,
                56,
                "Parameters.parameterBindingSourcesBegin",
                n_params,
                file_len,
            )?,
            parameter_binding_sources_count: f470(
                r,
                &offsets,
                57,
                "Parameters.parameterBindingSourcesCount",
                n_params,
                file_len,
            )?,
        };

        debug!("Reading PartKeyforms: count={}", n_part_kf);
        let part_keyforms = T133 {
            draw_orders: f468(
                r,
                &offsets,
                58,
                "PartKeyforms.drawOrders",
                n_part_kf,
                file_len,
            )?,
            offscreen_rendering_keyform_sources_indices: if version >= Version::V5_03 {
                f470(
                    r,
                    &offsets,
                    160,
                    "PartKeyforms.offscreenRenderingKeyformSourcesIndices",
                    n_part_kf,
                    file_len,
                )?
            } else {
                Vec::new()
            },
        };

        debug!("Reading WarpDeformerKeyforms: count={}", n_warp_kf);
        let warp_deformer_keyforms = T244 {
            opacities: f468(
                r,
                &offsets,
                59,
                "WarpDeformerKeyforms.opacities",
                n_warp_kf,
                file_len,
            )?,
            keyform_position_sources_begin: f470(
                r,
                &offsets,
                60,
                "WarpDeformerKeyforms.keyformPositionSourcesBegin",
                n_warp_kf,
                file_len,
            )?,
        };

        debug!("Reading RotationDeformerKeyforms: count={}", n_rot_kf);
        let rotation_deformer_keyforms = T158 {
            opacities: f468(
                r,
                &offsets,
                61,
                "RotationDeformerKeyforms.opacities",
                n_rot_kf,
                file_len,
            )?,
            angles: f468(
                r,
                &offsets,
                62,
                "RotationDeformerKeyforms.angles",
                n_rot_kf,
                file_len,
            )?,
            origin_x: f468(
                r,
                &offsets,
                63,
                "RotationDeformerKeyforms.originX",
                n_rot_kf,
                file_len,
            )?,
            origin_y: f468(
                r,
                &offsets,
                64,
                "RotationDeformerKeyforms.originY",
                n_rot_kf,
                file_len,
            )?,
            scales: f468(
                r,
                &offsets,
                65,
                "RotationDeformerKeyforms.scales",
                n_rot_kf,
                file_len,
            )?,
            is_reflect_x: f482(
                r,
                &offsets,
                66,
                "RotationDeformerKeyforms.isReflectX",
                n_rot_kf,
                file_len,
            )?,
            is_reflect_y: f482(
                r,
                &offsets,
                67,
                "RotationDeformerKeyforms.isReflectY",
                n_rot_kf,
                file_len,
            )?,
        };

        debug!("Reading ArtMeshKeyforms: count={}", n_art_kf);
        let art_mesh_keyforms = T005 {
            opacities: f468(
                r,
                &offsets,
                68,
                "ArtMeshKeyforms.opacities",
                n_art_kf,
                file_len,
            )?,
            draw_orders: f468(
                r,
                &offsets,
                69,
                "ArtMeshKeyforms.drawOrders",
                n_art_kf,
                file_len,
            )?,
            keyform_position_sources_begin: f470(
                r,
                &offsets,
                70,
                "ArtMeshKeyforms.keyformPositionSourcesBegin",
                n_art_kf,
                file_len,
            )?,
        };

        debug!("Reading KeyformPositions: count={}", n_kf_pos);
        let keyform_positions = f468(r, &offsets, 71, "KeyformPositions.xy", n_kf_pos, file_len)?;

        debug!(
            "Reading ParameterBindingIndices: count={}",
            n_param_bind_idx
        );
        let parameter_binding_indices = f470(
            r,
            &offsets,
            72,
            "ParameterBindingIndices.indices",
            n_param_bind_idx,
            file_len,
        )?;

        debug!("Reading KeyformBindings: count={}", n_kf_bind);
        let keyform_bindings = T068 {
            parameter_binding_index_sources_begin: f470(
                r,
                &offsets,
                73,
                "KeyformBindings.parameterBindingIndexSourcesBegin",
                n_kf_bind,
                file_len,
            )?,
            parameter_binding_index_sources_count: f470(
                r,
                &offsets,
                74,
                "KeyformBindings.parameterBindingIndexSourcesCount",
                n_kf_bind,
                file_len,
            )?,
        };

        debug!("Reading ParameterBindings: count={}", n_param_bind);
        let parameter_bindings = T127 {
            keys_sources_begin: f470(
                r,
                &offsets,
                75,
                "ParameterBindings.keysSourcesBegin",
                n_param_bind,
                file_len,
            )?,
            keys_sources_count: f470(
                r,
                &offsets,
                76,
                "ParameterBindings.keysSourcesCount",
                n_param_bind,
                file_len,
            )?,
        };

        let parameter_extensions = if version >= Version::V4_02 {
            debug!("Reading ParameterExtensions: count={}", n_params);
            Some(T130 {
                keys_sources_begin: f470(
                    r,
                    &offsets,
                    103,
                    "ParameterExtensions.keysSourcesBegin",
                    n_params,
                    file_len,
                )?,
                keys_sources_count: f470(
                    r,
                    &offsets,
                    104,
                    "ParameterExtensions.keysSourcesCount",
                    n_params,
                    file_len,
                )?,
            })
        } else {
            None
        };

        debug!("Reading Keys: count={}", n_keys);
        let keys = f468(r, &offsets, 77, "Keys.values", n_keys, file_len)?;

        debug!("Reading UVs: count={}", n_uvs);
        let uvs = f468(r, &offsets, 78, "UVs.values", n_uvs, file_len)?;

        debug!("Reading PositionIndices: count={}", n_pos_idx);
        let position_indices = f469(
            r,
            &offsets,
            79,
            "PositionIndices.indices",
            n_pos_idx,
            file_len,
        )?;

        debug!("Reading DrawableMasks: count={}", n_draw_masks);
        let drawable_masks = f470(
            r,
            &offsets,
            80,
            "DrawableMasks.artMeshSourcesIndices",
            n_draw_masks,
            file_len,
        )?;

        debug!("Reading DrawOrderGroups: count={}", n_dog);
        let draw_order_groups = T038 {
            object_sources_begin: f470(
                r,
                &offsets,
                81,
                "DrawOrderGroups.objectSourcesBegin",
                n_dog,
                file_len,
            )?,
            object_sources_count: f470(
                r,
                &offsets,
                82,
                "DrawOrderGroups.objectSourcesCount",
                n_dog,
                file_len,
            )?,
            object_sources_total_count: f470(
                r,
                &offsets,
                83,
                "DrawOrderGroups.objectSourcesTotalCount",
                n_dog,
                file_len,
            )?,
            maximum_draw_orders: f482(
                r,
                &offsets,
                84,
                "DrawOrderGroups.maximumDrawOrders",
                n_dog,
                file_len,
            )?,
            minimum_draw_orders: f482(
                r,
                &offsets,
                85,
                "DrawOrderGroups.minimumDrawOrders",
                n_dog,
                file_len,
            )?,
        };

        debug!("Reading DrawOrderGroupObjects: count={}", n_dogo);
        let draw_order_group_objects = T037 {
            types: f482(
                r,
                &offsets,
                86,
                "DrawOrderGroupObjects.types",
                n_dogo,
                file_len,
            )?,
            indices: f470(
                r,
                &offsets,
                87,
                "DrawOrderGroupObjects.indices",
                n_dogo,
                file_len,
            )?,
            self_indices: f470(
                r,
                &offsets,
                88,
                "DrawOrderGroupObjects.selfIndices",
                n_dogo,
                file_len,
            )?,
        };

        debug!("Reading Glue: count={}", n_glue);
        let glue = T056 {
            ids: f471(r, &offsets, 90, "Glue.ids", n_glue, file_len)?,
            keyform_binding_indices: f470(
                r,
                &offsets,
                91,
                "Glue.keyformBindingIndices",
                n_glue,
                file_len,
            )?,
            keyform_sources_begin: f470(
                r,
                &offsets,
                92,
                "Glue.keyformSourcesBegin",
                n_glue,
                file_len,
            )?,
            keyform_sources_count: f470(
                r,
                &offsets,
                93,
                "Glue.keyformSourcesCount",
                n_glue,
                file_len,
            )?,
            art_mesh_indices_a: f470(r, &offsets, 94, "Glue.artMeshIndicesA", n_glue, file_len)?,
            art_mesh_indices_b: f470(r, &offsets, 95, "Glue.artMeshIndicesB", n_glue, file_len)?,
            glue_info_sources_begin: f470(
                r,
                &offsets,
                96,
                "Glue.glueInfoSourcesBegin",
                n_glue,
                file_len,
            )?,
            glue_info_sources_count: f470(
                r,
                &offsets,
                97,
                "Glue.glueInfoSourcesCount",
                n_glue,
                file_len,
            )?,
        };

        debug!("Reading GlueInfo: count={}", n_glue_info);
        let glue_info = T057 {
            weights: f468(r, &offsets, 98, "GlueInfo.weights", n_glue_info, file_len)?,
            position_indices: f469(
                r,
                &offsets,
                99,
                "GlueInfo.positionIndices",
                n_glue_info,
                file_len,
            )?,
        };

        debug!("Reading GlueKeyforms: count={}", n_glue_kf);
        let glue_keyforms = T058 {
            intensities: f468(
                r,
                &offsets,
                100,
                "GlueKeyforms.intensities",
                n_glue_kf,
                file_len,
            )?,
        };

        let warp_deformer_keyforms_v3_3 = if version >= Version::V3_03 {
            debug!(
                "Reading V3.3 WarpDeformerKeyforms extension: count={}",
                n_warp
            );
            Some(T245 {
                is_quad_source: f482(
                    r,
                    &offsets,
                    101,
                    "WarpDeformerKeyformsV3_3.isQuadSource",
                    n_warp,
                    file_len,
                )?,
            })
        } else {
            None
        };

        if version >= Version::V4_02 {
            let v42_non_zero = (105..137).filter(|&i| off(&offsets, i) != 0).count();
            debug!(
                "V4.2+ sections: {} non-zero offsets in slots 105-136 (not yet parsed)",
                v42_non_zero
            );
        }

        if version >= Version::V5_00 {
            let v50_non_zero = (137..152).filter(|&i| off(&offsets, i) != 0).count();
            debug!(
                "V5.0+ sections: {} non-zero offsets in slots 137-151 (not yet parsed)",
                v50_non_zero
            );
        }

        let offscreen_rendering_keyforms = if version >= Version::V5_03 {
            debug!(
                "Reading V5.3 OffscreenRenderingKeyforms: count={}",
                n_offscreen_kf
            );
            Some(T123 {
                opacities: f468(
                    r,
                    &offsets,
                    161,
                    "OffscreenRenderingKeyforms.opacities",
                    n_offscreen_kf,
                    file_len,
                )?,
                keyform_multiply_color_sources_begin: f470(
                    r,
                    &offsets,
                    162,
                    "OffscreenRenderingKeyforms.keyformMultiplyColorSourcesBegin",
                    n_offscreen_kf,
                    file_len,
                )?,
                keyform_screen_color_sources_begin: f470(
                    r,
                    &offsets,
                    163,
                    "OffscreenRenderingKeyforms.keyformScreenColorSourcesBegin",
                    n_offscreen_kf,
                    file_len,
                )?,
            })
        } else {
            None
        };

        let moc = T076 {
            header,
            canvas,
            counts,
            parts,
            deformers,
            warp_deformers,
            rotation_deformers,
            art_meshes,
            parameters,
            part_keyforms,
            offscreen_rendering_keyforms,
            warp_deformer_keyforms,
            rotation_deformer_keyforms,
            art_mesh_keyforms,
            keyform_positions,
            parameter_binding_indices,
            keyform_bindings,
            parameter_bindings,
            parameter_extensions,
            keys,
            uvs,
            position_indices,
            drawable_masks,
            draw_order_groups,
            draw_order_group_objects,
            glue,
            glue_info,
            glue_keyforms,
            warp_deformer_keyforms_v3_3,
            offsets,
        };
        moc.f639()?;
        let offscreen_parts = if read_offscreen {
            p4::read(r, &moc, file_len)?
        } else {
            None
        };
        let scalar_morphs = if read_scalar_morphs {
            Some(p5::read(r, &moc, offscreen_parts.as_ref(), file_len)?)
        } else {
            None
        };
        Ok(Self {
            model: moc,
            art_mesh_materials,
            offscreen_parts,
            scalar_morphs,
        })
    }
}
