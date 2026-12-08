use super::{Allocation, Index, T024, T036, T119, Value, f158, f489, f734, invalid};
use std::fmt::Display;

pub(super) fn validate<A: Allocation>(
    index: &Index<'_, '_, A>,
    document: &T036,
) -> Result<(), T024> {
    for shared in &document.shared {
        if let Value::Object(object) = &shared.value {
            keyforms(index, &shared.id, object)?;
            extensions(index, &shared.id, object)?;
        }
    }
    Ok(())
}

fn keyforms<A: Allocation>(
    index: &Index<'_, '_, A>,
    source_id: &str,
    source: &T119,
) -> Result<(), T024> {
    let Some(keyforms) = source.f264("keyforms").and_then(Value::f027) else {
        return Ok(());
    };
    for (position, keyform) in keyforms.iter().enumerate() {
        let form = keyform.as_object().ok_or_else(|| {
            invalid(
                source_id,
                &format!("keyforms[{position}]"),
                "keyform is not an object",
            )
        })?;
        let depth = match form.class_name.as_str() {
            "CPartForm" => 1,
            "CArtMeshForm" | "CWarpDeformerForm" | "CRotationDeformerForm" | "CGlueForm" => 2,
            _ => continue,
        };
        let ac_form = ancestor(form, depth).ok_or_else(|| {
            invalid(
                source_id,
                &format!("keyforms[{position}].super"),
                "missing ACForm super",
            )
        })?;
        f503(
            index,
            ac_form.f264("guid"),
            "CFormGuid",
            &format_args!("{source_id}.keyforms[{position}].guid"),
        )?;
        let owner = f503(
            index,
            ac_form.f264("_source"),
            &source.class_name,
            &format_args!("{source_id}.keyforms[{position}]._source"),
        )?;
        if owner != source_id {
            return Err(T024::CModelGraphOwnerBackreference {
                owner_id: source_id.to_string(),
                field: format!("keyforms[{position}]._source"),
                extension_id: owner.to_string(),
            });
        }
    }
    Ok(())
}

fn extensions<A: Allocation>(
    index: &Index<'_, '_, A>,
    source_id: &str,
    source: &T119,
) -> Result<(), T024> {
    let depth = match source.class_name.as_str() {
        "CArtMeshSource" | "CWarpDeformerSource" | "CRotationDeformerSource" | "CGlueSource" => 2,
        "CPartSource" => 1,
        _ => return Ok(()),
    };
    let Some(controllable) = ancestor(source, depth) else {
        return Ok(());
    };
    let Some(extensions) = controllable.f264("_extensions").and_then(Value::f027) else {
        return Ok(());
    };
    for (position, extension) in extensions.iter().enumerate() {
        let id = f489(extension).ok_or_else(|| {
            invalid(
                source_id,
                &format!("_extensions[{position}]"),
                "extension is not a shared reference",
            )
        })?;
        let path = format_args!("{source_id}._extensions[{position}]");
        let object = index
            .reference(id, &path)?
            .as_object()
            .ok_or_else(|| f158(path, id))?;
        let extension_super =
            ancestor(object, 1).ok_or_else(|| invalid(id, "super", "missing ACExtension super"))?;
        let owner = f503(
            index,
            extension_super.f264("_owner"),
            &source.class_name,
            &format_args!("{id}._owner"),
        )?;
        if owner != source_id {
            return Err(T024::CModelGraphOwnerBackreference {
                owner_id: source_id.to_string(),
                field: format!("_extensions[{position}]"),
                extension_id: id.to_string(),
            });
        }
    }
    Ok(())
}

fn f503<'a, A: Allocation>(
    index: &Index<'_, '_, A>,
    value: Option<&'a Value>,
    expected: &str,
    field: &dyn Display,
) -> Result<&'a str, T024> {
    let value = value.ok_or_else(|| invalid(field, &field.to_string(), "missing reference"))?;
    let id = f489(value)
        .ok_or_else(|| invalid(field, &field.to_string(), "value is not a shared reference"))?;
    let object = index
        .reference(id, field)?
        .as_object()
        .ok_or_else(|| f158(field, id))?;
    if object.class_name != expected {
        return Err(f734(field, id, expected, &object.class_name));
    }
    Ok(id)
}

fn ancestor(mut object: &T119, depth: usize) -> Option<&T119> {
    for _ in 0..depth {
        object = object.f264("super").and_then(Value::as_object)?;
    }
    Some(object)
}
