use super::{
    Allocation, Index, T024, T060, T119, T213, Value, f158, f282, f630, inherited, invalid, list,
    required,
};

const K102: &[&str] = &[
    "CPartGuid",
    "CDrawableGuid",
    "CDeformerGuid",
    "CAffecterGuid",
];
const K078: &[&str] = &["CParameterGuid", "CParameterGroupGuid"];

pub(super) fn validate<'a, A: Allocation>(
    index: &Index<'a, '_, A>,
    main: &'a T119,
) -> Result<(), T024> {
    let mut sources = T213::new(index.allocation);
    for (field, set_class, classes) in [
        ("partSourceSet", "CPartSourceSet", &["CPartSource"][..]),
        (
            "drawableSourceSet",
            "CDrawableSourceSet",
            &["CArtMeshSource"][..],
        ),
        (
            "deformerSourceSet",
            "CDeformerSourceSet",
            &["CWarpDeformerSource", "CRotationDeformerSource"][..],
        ),
        (
            "affecterSourceSet",
            "CAffecterSourceSet",
            &["CGlueSource"][..],
        ),
    ] {
        let set = index.f220(main, field, &[set_class])?;
        let members = index.members(set, "_sources", classes)?;
        index.complete(&members, classes, field)?;
        sources.extend(&members)?;
    }
    let root = index.f220(main, "rootPart", &["CPartSource"])?;
    f405(index, &sources, root, "CPartSource", "parentGuid", K102)?;
    targets(index, &sources)?;
    drop(sources);

    let parameters = index.f220(main, "parameterSourceSet", &["CParameterSourceSet"])?;
    let mut entries = index.members(parameters, "_sources", &["CParameterSource"])?;
    index.complete(&entries, &["CParameterSource"], "parameterSourceSet")?;
    let groups = index.f220(main, "parameterGroupSet", &["CParameterGroupSet"])?;
    let groups = index.members(groups, "_groups", &["CParameterGroup"])?;
    index.complete(&groups, &["CParameterGroup"], "parameterGroupSet")?;
    entries.extend(&groups)?;
    drop(groups);
    let root = index.f220(main, "rootParameterGroup", &["CParameterGroup"])?;
    f405(
        index,
        &entries,
        root,
        "CParameterGroup",
        "parentGroupGuid",
        K078,
    )
}

fn f271(object: &T119) -> &str {
    match object.class_name.as_str() {
        "CPartSource" => "CPartGuid",
        "CArtMeshSource" => "CDrawableGuid",
        "CWarpDeformerSource" | "CRotationDeformerSource" => "CDeformerGuid",
        "CGlueSource" => "CAffecterGuid",
        "CParameterSource" => "CParameterGuid",
        "CParameterGroup" => "CParameterGroupGuid",
        _ => unreachable!("registered ownership entry"),
    }
}

fn f405<'a, A: Allocation>(
    index: &Index<'a, '_, A>,
    entries: &[&'a T119],
    root: &'a T119,
    container_class: &str,
    parent_field: &str,
    guid_classes: &[&str],
) -> Result<(), T024> {
    let by_guid = f630(index, entries, guid_classes)?;
    if !entries.iter().any(|object| std::ptr::eq(*object, root)) {
        return Err(invalid(container_class, "root", "root is not registered"));
    }
    let mut owners = T213::f222(index.allocation, by_guid.len(), None)?;
    for object in entries {
        let own_guid = index.guid(inherited(object, "guid")?, &[f271(object)], "guid")?;
        if object.class_name != container_class {
            continue;
        }
        for child in list(object, "_childGuids")? {
            let child_guid = index.guid(child, guid_classes, "_childGuids")?;
            let position = by_guid
                .position(child_guid)
                .ok_or_else(|| f158("_childGuids", child_guid))?;
            index.guid(child, &[f271(by_guid.entries[position].2)], "_childGuids")?;
            if child_guid == own_guid || owners[position].replace(own_guid).is_some() {
                return Err(invalid(
                    container_class,
                    "_childGuids",
                    "duplicate or self owner",
                ));
            }
        }
    }
    for object in entries {
        let own_guid = index.guid(inherited(object, "guid")?, &[f271(object)], "guid")?;
        let position = by_guid.position(own_guid).expect("registered GUID");
        let parent = inherited(object, parent_field)?;
        if std::ptr::eq(*object, root) {
            if !matches!(parent, Value::Null) || owners[position].is_some() {
                return Err(invalid(
                    container_class,
                    parent_field,
                    "root must have no parent",
                ));
            }
        } else {
            let parent_guid = index.guid(parent, &[f271(root)], parent_field)?;
            if owners[position] != Some(parent_guid) {
                return Err(invalid(
                    &object.class_name,
                    parent_field,
                    "parent/child ownership mismatch",
                ));
            }
        }
    }
    drop(owners);
    let root_guid = index.guid(inherited(root, "guid")?, &[f271(root)], "guid")?;
    let mut visited = T213::f222(index.allocation, by_guid.len(), false)?;
    let mut pending = T213::new(index.allocation);
    pending.push(by_guid.position(root_guid).expect("registered root GUID"))?;
    let mut count = 0;
    while let Some(position) = pending.pop() {
        if std::mem::replace(&mut visited[position], true) {
            return Err(invalid(container_class, "_childGuids", "ownership cycle"));
        }
        count += 1;
        let object = by_guid.entries[position].2;
        if object.class_name == container_class {
            for child in list(object, "_childGuids")? {
                let guid = index.guid(child, guid_classes, "_childGuids")?;
                pending.push(by_guid.position(guid).expect("validated child GUID"))?;
            }
        }
    }
    if count != entries.len() {
        return Err(invalid(
            container_class,
            "_childGuids",
            "entries are not root reachable",
        ));
    }
    Ok(())
}

fn targets<'a, A: Allocation>(index: &Index<'a, '_, A>, sources: &[&'a T119]) -> Result<(), T024> {
    let by_guid = f630(index, sources, K102)?;
    let mut targets = T213::f222(index.allocation, by_guid.len(), None)?;
    let mut starts = T213::new(index.allocation);
    for source in sources {
        let target = if source.class_name == "CGlueSource" {
            f282(source, "targetDeformerGuid")
        } else {
            Some(inherited(source, "targetDeformerGuid")?)
        };
        if let Some(target) = target {
            let target = index.guid(target, &["CDeformerGuid"], "targetDeformerGuid")?;
            if target != super::K091 && target != super::K075 {
                f160(&by_guid, target, "CDeformerGuid", "targetDeformerGuid")?;
                if f271(source) == "CDeformerGuid" {
                    let guid =
                        index.guid(inherited(source, "guid")?, &["CDeformerGuid"], "guid")?;
                    let position = by_guid.position(guid).expect("registered deformer GUID");
                    targets[position] = by_guid.position(target);
                    starts.push(position)?;
                }
            }
        }
        let clips = match source.class_name.as_str() {
            "CArtMeshSource" => Some(inherited(source, "clipGuidList")?),
            "CPartSource" => f282(source, "clipGuidList"),
            _ => None,
        };
        if let Some(clips) = clips {
            let clips = clips
                .f027()
                .ok_or_else(|| invalid(&source.class_name, "clipGuidList", "expected list"))?;
            for clip in clips {
                let guid = index.guid(clip, &["CDrawableGuid"], "clipGuidList")?;
                f160(&by_guid, guid, "CDrawableGuid", "clipGuidList")?;
            }
        }
        if source.class_name == "CGlueSource" {
            for field in ["targetArtMeshA_guid", "targetArtMeshB_guid"] {
                let guid = index.guid(required(source, field)?, &["CDrawableGuid"], field)?;
                f160(&by_guid, guid, "CDrawableGuid", field)?;
            }
            f267(source)?;
        }
    }
    let mut states = T213::f222(index.allocation, by_guid.len(), 0u8)?;
    for &start in starts.iter() {
        let mut current = Some(start);
        while let Some(position) = current {
            match states[position] {
                2 => break,
                1 => {
                    return Err(T024::CModelGraphDeformerCycle {
                        guid_id: by_guid.entries[position].0.to_string(),
                    });
                }
                _ => states[position] = 1,
            }
            current = targets[position];
        }
        current = Some(start);
        while let Some(position) = current {
            if states[position] != 1 {
                break;
            }
            states[position] = 2;
            current = targets[position];
        }
    }
    Ok(())
}

fn f160<A: Allocation>(
    by_guid: &T060<'_, '_, A>,
    guid: &str,
    expected: &str,
    field: &str,
) -> Result<(), T024> {
    match by_guid.get(guid) {
        Some(object) if f271(object) == expected => Ok(()),
        _ => Err(f158(field, guid)),
    }
}

fn f267(glue: &T119) -> Result<(), T024> {
    let Value::FloatArray(weights) = required(glue, "weights")? else {
        return Err(invalid("CGlueSource", "weights", "expected float array"));
    };
    let Value::LongArray(bind_uids) = required(glue, "bindVertexUids")? else {
        return Err(invalid(
            "CGlueSource",
            "bindVertexUids",
            "expected long array",
        ));
    };
    if weights.len() != bind_uids.len() {
        return Err(T024::CModelGraphGlueVertexArrayLength {
            glue_id: glue.class_name.clone(),
            weights_len: weights.len(),
            bind_uids_len: bind_uids.len(),
        });
    }
    Ok(())
}
