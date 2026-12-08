use std::collections::HashMap;

use crate::m3::T076;

use super::{K079, T008, T024, T237, T239, f161, f186, p8, raw_binding_keys};

fn binding_contains_default(
    moc: &T076,
    binding_index: i32,
    pb_to_param: &[i32],
    parameter_default_overrides: &HashMap<String, f32>,
) -> bool {
    if binding_index < 0 {
        return true;
    }
    let binding = binding_index as usize;
    let count = moc.keyform_bindings.parameter_binding_index_sources_count[binding] as usize;
    if count == 0 {
        return true;
    }
    let begin = moc.keyform_bindings.parameter_binding_index_sources_begin[binding] as usize;
    for &pb in &moc.parameter_binding_indices[begin..begin + count] {
        let parameter = pb_to_param[pb as usize] as usize;
        if moc.parameters.is_repeat[parameter] != 0 {
            continue;
        }
        let keys = raw_binding_keys(moc, pb as usize);
        let first = keys
            .iter()
            .copied()
            .reduce(f32::min)
            .expect("preflighted grid axis");
        let last = keys
            .iter()
            .copied()
            .reduce(f32::max)
            .expect("preflighted grid axis");
        let default = f186(moc, parameter_default_overrides, parameter);
        if !(first - K079 < default && default < last + K079) {
            return false;
        }
    }
    true
}

fn f413(
    moc: &T076,
    mut part_index: i32,
    binding_contains_default: &mut impl FnMut(i32) -> bool,
) -> bool {
    while part_index >= 0 {
        let index = part_index as usize;
        if !binding_contains_default(moc.parts.keyform_binding_indices[index]) {
            return false;
        }
        part_index = moc.parts.parent_part_indices[index];
    }
    true
}

fn f588(moc: &T076, mut part_index: i32) -> bool {
    while part_index >= 0 {
        let index = part_index as usize;
        if moc.parts.is_visible[index] == 0 {
            return false;
        }
        part_index = moc.parts.parent_part_indices[index];
    }
    true
}

fn f587(moc: &T076, source: &T008, binding_contains_default: &mut impl FnMut(i32) -> bool) -> bool {
    if !source.is_visible
        || !binding_contains_default(moc.art_meshes.keyform_binding_indices[source.source_index])
        || !f588(moc, source.parent_part_idx)
        || !f413(moc, source.parent_part_idx, binding_contains_default)
    {
        return false;
    }

    let mut deformer_index = source.posed_mask_parent_deformer_idx;
    while deformer_index >= 0 {
        let index = deformer_index as usize;
        if !binding_contains_default(moc.deformers.keyform_binding_indices[index])
            || !f413(
                moc,
                moc.deformers.parent_part_indices[index],
                binding_contains_default,
            )
        {
            return false;
        }
        deformer_index = moc.deformers.parent_deformer_indices[index];
    }
    true
}

pub(super) fn f091(
    moc: &T076,
    textures: &[T239],
    art_mesh_results: &[T008],
    layers_by_texture: &[Option<Vec<T237>>],
    pb_to_param: &[i32],
    parameter_default_overrides: &HashMap<String, f32>,
) -> Result<HashMap<usize, Vec<u8>>, T024> {
    let mut masks = HashMap::new();
    let mut decoded_page: Option<(usize, Vec<u8>)> = None;
    let mut binding_domain_cache = HashMap::new();
    let mut binding_contains_default = |binding_index: i32| {
        *binding_domain_cache
            .entry(binding_index)
            .or_insert_with(|| {
                binding_contains_default(
                    moc,
                    binding_index,
                    pb_to_param,
                    parameter_default_overrides,
                )
            })
    };

    for layers in layers_by_texture.iter().flatten() {
        for layer in layers {
            if layer.meta.art_mesh_source_guid_id.is_none() {
                continue;
            }
            let target_index = layer.meta.source_index;
            let begin = moc.art_meshes.drawable_mask_sources_begin[target_index] as usize;
            let count = moc.art_meshes.drawable_mask_sources_count[target_index] as usize;
            if count == 0 {
                continue;
            }

            let sources = &moc.drawable_masks[begin..begin + count];
            let visible_sources: Vec<_> = sources
                .iter()
                .copied()
                .filter(|&index| index >= 0)
                .map(|index| &art_mesh_results[index as usize])
                .filter(|source| f587(moc, source, &mut binding_contains_default))
                .collect();
            if visible_sources.is_empty() {
                continue;
            }

            let mut coverage = vec![0; layer.width as usize * layer.height as usize];
            for source in visible_sources {
                if moc.art_meshes.keyform_sources_count[source.source_index] == 0 {
                    return Err(T024::SourceGraphInvalidIndex {
                        owner: format!("PSD mask source {}", source.art_mesh_id),
                        field: "posed default keyform".into(),
                        index: 0,
                        len: 0,
                    });
                }
                let texture =
                    textures
                        .get(source.tex_no)
                        .ok_or_else(|| T024::SourceGraphInvalidIndex {
                            owner: format!("CArtMeshSource:{}", source.art_mesh_id),
                            field: "textureNos".into(),
                            index: i32::try_from(source.tex_no).unwrap_or(i32::MAX),
                            len: textures.len(),
                        })?;
                if decoded_page.as_ref().map(|(index, _)| *index) != Some(source.tex_no) {
                    let (_, _, rgba) = f161(
                        source.tex_no,
                        &texture.png_bytes,
                        texture.width,
                        texture.height,
                    )?;
                    decoded_page = Some((source.tex_no, rgba));
                }
                let rgba = &decoded_page.as_ref().expect("decoded source page").1;
                p8::f001(
                    &mut coverage,
                    (layer.doc_x, layer.doc_y, layer.width, layer.height),
                    source,
                    rgba,
                    texture.width,
                    texture.height,
                );
            }

            if moc.art_meshes.drawable_flags[target_index] & 0x08 != 0 {
                for alpha in &mut coverage {
                    *alpha = 255 - *alpha;
                }
            }
            masks.insert(target_index, coverage);
        }
    }

    Ok(masks)
}
