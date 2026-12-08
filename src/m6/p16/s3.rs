use super::{
    Allocation, Index, T024, T060, T119, T213, Value, f158, f630, identity, inherited, invalid,
    list, required,
};

pub(super) fn validate<'a, A: Allocation>(
    index: &Index<'a, '_, A>,
    main: &'a T119,
) -> Result<(), T024> {
    let manager = index.f220(main, "textureManager", &["CTextureManager"])?;
    let wrappers = index.members(manager, "_rawImages", &["LayeredImageWrapper"])?;
    let mut raw_images = T213::with_capacity(index.allocation, wrappers.len())?;
    let mut raw_ids = T213::f222(index.allocation, index.objects.len(), false)?;
    for &wrapper in wrappers.iter() {
        let raw = index.f220(wrapper, "image", &["CLayeredImage"])?;
        if std::mem::replace(&mut raw_ids[index.position(raw)], true) {
            return Err(invalid(
                "CTextureManager",
                "_rawImages",
                "duplicate raw image",
            ));
        }
        raw_images.push(raw)?;
    }
    drop(raw_ids);
    drop(wrappers);
    index.complete(&raw_images, &["CLayeredImage"], "_rawImages")?;
    let raw_by_guid = f630(index, &raw_images, &["CLayeredImageGuid"])?;
    let mut layers = T213::new(index.allocation);
    let mut sets = T213::with_capacity(index.allocation, raw_images.len())?;
    let mut layer_raw = T213::f222(index.allocation, index.objects.len(), None)?;
    for &raw in raw_images.iter() {
        let set = index.f220(raw, "layerSet", &["LayerSet"])?;
        sets.push(set)?;
        let entries = f656(index, raw, set)?;
        for &entry in entries.iter() {
            if layer_raw[index.position(entry)].replace(raw).is_some() {
                return Err(invalid(
                    &entry.class_name,
                    "_layeredImage",
                    "multiple raw image owners",
                ));
            }
            layers.push(entry)?;
        }
    }
    drop(raw_images);
    index.complete(&sets, &["LayerSet"], "layerSet")?;
    index.complete(&layers, &["CLayer", "CLayerGroup"], "_layerEntryList")?;
    drop(sets);
    drop(layers);

    let groups = index.members(manager, "_modelImageGroups", &["CModelImageGroup"])?;
    index.complete(&groups, &["CModelImageGroup"], "_modelImageGroups")?;
    let mut images = T213::new(index.allocation);
    let mut image_ids = T213::f222(index.allocation, index.objects.len(), false)?;
    for &group in groups.iter() {
        f657(index, group, "_linkedRawImageGuids", &raw_by_guid)?;
        let members = index.members(group, "_modelImages", &["CModelImage"])?;
        for &image in members.iter() {
            if std::mem::replace(&mut image_ids[index.position(image)], true) {
                return Err(invalid(
                    "CModelImage",
                    "_group",
                    "multiple model image owners",
                ));
            }
            index.f552(required(image, "_group")?, group, "_group")?;
            f657(index, image, "linkedRawImageGuids", &raw_by_guid)?;
            images.push(image)?;
        }
    }
    index.complete(&images, &["CModelImage"], "_modelImages")?;
    f630(index, &images, &["CModelImageGuid"])?;
    drop(images);
    drop(image_ids);
    drop(groups);
    for selector in index.objects.iter() {
        if selector.class_name == "CLayerSelectorMap" {
            f676(index, selector, &raw_by_guid, &layer_raw)?;
        }
    }
    Ok(())
}

fn f657<'a, A: Allocation>(
    index: &Index<'a, '_, A>,
    owner: &'a T119,
    field: &str,
    raw_by_guid: &T060<'_, '_, A>,
) -> Result<(), T024> {
    for value in list(owner, field)? {
        let guid = index.guid(value, &["CLayeredImageGuid"], field)?;
        if raw_by_guid.get(guid).is_none() {
            return Err(f158(field, guid));
        }
    }
    Ok(())
}

fn f656<'a, 'h, A: Allocation>(
    index: &Index<'a, 'h, A>,
    raw: &'a T119,
    set: &'a T119,
) -> Result<T213<'h, &'a T119, A>, T024> {
    index.f552(
        required(set, "_layeredImage")?,
        raw,
        "layerSet._layeredImage",
    )?;
    let entries = index.members(set, "_layerEntryList", &["CLayer", "CLayerGroup"])?;
    f630(index, &entries, &["CLayerGuid"])?;
    let mut registered = T213::with_capacity(index.allocation, entries.len())?;
    for entry in entries.iter() {
        registered.push(identity(entry))?;
    }
    registered.sort_unstable();
    let root_value = required(raw, "_rootLayer")?;
    if matches!(root_value, Value::Null) {
        if !entries.is_empty() {
            return Err(invalid(
                "CLayeredImage",
                "_rootLayer",
                "registered layers without root",
            ));
        }
        return Ok(entries);
    }
    let root = index.object(root_value, &["CLayerGroup"], &"_rootLayer")?;
    let mut visited = T213::f222(index.allocation, entries.len(), false)?;
    let mut pending = T213::new(index.allocation);
    pending.push((root, None))?;
    let mut count = 0;
    while let Some((entry, parent)) = pending.pop() {
        let position = registered.binary_search(&identity(entry)).ok();
        if position.is_none_or(|position| std::mem::replace(&mut visited[position], true)) {
            return Err(invalid(
                &entry.class_name,
                "_layerEntryList",
                "unregistered or multiply owned layer",
            ));
        }
        count += 1;
        index.f552(inherited(entry, "_layeredImage")?, raw, "_layeredImage")?;
        let group = inherited(entry, "group")?;
        match parent {
            Some(parent) => index.f552(group, parent, "group")?,
            None if matches!(group, Value::Null) => {}
            None => {
                return Err(invalid(
                    "CLayerGroup",
                    "group",
                    "root layer must have no parent",
                ));
            }
        }
        if entry.class_name == "CLayerGroup" {
            let children = inherited(entry, "_children")?
                .f027()
                .ok_or_else(|| invalid("CLayerGroup", "_children", "expected list"))?;
            for child in children {
                pending.push((
                    index.object(child, &["CLayer", "CLayerGroup"], &"_children")?,
                    Some(entry),
                ))?;
            }
        }
    }
    if count != entries.len() {
        return Err(invalid(
            "LayerSet",
            "_layerEntryList",
            "registry differs from reachable layers",
        ));
    }
    Ok(entries)
}

fn f676<'a, A: Allocation>(
    index: &Index<'a, '_, A>,
    selector: &'a T119,
    raw_by_guid: &T060<'_, '_, A>,
    layer_raw: &[Option<&T119>],
) -> Result<(), T024> {
    let entries = match required(selector, "_imageToLayerInput")? {
        Value::Map(entries) | Value::LinkedMap(entries) => entries,
        _ => {
            return Err(invalid(
                "CLayerSelectorMap",
                "_imageToLayerInput",
                "expected map",
            ));
        }
    };
    for (key, value) in entries {
        let guid = index.guid(key, &["CLayeredImageGuid"], "_imageToLayerInput.key")?;
        let raw = raw_by_guid
            .get(guid)
            .ok_or_else(|| f158("_imageToLayerInput.key", guid))?;
        let inputs = value.f027().ok_or_else(|| {
            invalid(
                "CLayerSelectorMap",
                "_imageToLayerInput.value",
                "expected list",
            )
        })?;
        for input in inputs {
            let input = index.object(input, &["CLayerInputData"], &"_imageToLayerInput.value")?;
            let layer = index.f220(input, "layer", &["CLayer"])?;
            if !layer_raw[index.position(layer)].is_some_and(|owner| std::ptr::eq(owner, raw)) {
                return Err(invalid(
                    "CLayerSelectorMap",
                    "layer",
                    "selector layer does not belong to its raw image",
                ));
            }
        }
    }
    Ok(())
}
