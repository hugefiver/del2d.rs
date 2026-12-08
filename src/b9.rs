use super::{T147, b7, f438, m0, m1};
use m1::Value;
use serde_json::Value as Json;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub(super) fn f296(dir: &Path, path: &Path) -> bool {
    match (dir.canonicalize(), path.canonicalize()) {
        (Ok(dir), Ok(path)) => path.starts_with(dir) && path.is_file(),
        _ => false,
    }
}

pub(super) fn f513(
    project: &T147,
    sync: Option<&b7::s2::T145>,
    document: &mut m1::T036,
) -> Result<(), m0::T014> {
    let Some(path) = f438(project, "UserData", None, sync) else {
        return Ok(());
    };
    let source = match fs::File::open(path).and_then(|f| {
        serde_json::from_reader::<_, Json>(std::io::BufReader::new(f)).map_err(Into::into)
    }) {
        Ok(source) => source,
        Err(e) => {
            log::warn!("{}: cannot read model user data: {e}", path.display());
            return Ok(());
        }
    };
    bind(&source, document)
}

fn field_mut<'a>(value: &'a mut Value, name: &str) -> Option<&'a mut Value> {
    let Value::Object(obj) = value else {
        return None;
    };
    obj.fields
        .iter_mut()
        .find(|f| f.name == name)
        .map(|f| &mut f.value)
}

fn bind(source: &Json, document: &mut m1::T036) -> Result<(), m0::T014> {
    let Some(rows) = source["UserData"]
        .as_array()
        .filter(|_| source["Version"].as_u64() == Some(3))
    else {
        log::warn!("Ignoring model user data without a version 3 UserData array");
        return Ok(());
    };
    let mut records = HashMap::new();
    for row in rows.iter().filter(|r| r["Target"] == "ArtMesh") {
        let Some(id) = row["Id"].as_str() else {
            log::warn!("Ignoring ArtMesh user data without a string ID");
            continue;
        };
        records
            .entry(id)
            .and_modify(|v| *v = None)
            .or_insert(Some(row));
    }
    if records.is_empty() {
        return Ok(());
    }
    let mut targets = HashMap::new();
    for (i, entry) in document.shared.iter().enumerate() {
        let Some(mesh) = entry
            .value
            .as_object()
            .filter(|o| o.class_name == "CArtMeshSource")
        else {
            continue;
        };
        let id = mesh
            .f264("super")
            .and_then(Value::as_object)
            .and_then(|o| o.f264("id"))
            .and_then(Value::as_object)
            .and_then(|o| o.f261("idstr"))
            .ok_or_else(|| m0::invalid_input("generated ArtMesh has no drawable ID"))?;
        if let Some((&key, _)) = records.get_key_value(id) {
            targets
                .entry(key)
                .and_modify(|v| *v = None)
                .or_insert(Some(i));
        }
    }
    let mut wrote = false;
    for (id, row) in records {
        let (Some(row), Some(&Some(index))) = (row, targets.get(id)) else {
            log::warn!("Ignoring missing or ambiguous ArtMesh user data binding: {id}");
            continue;
        };
        let Some(text) = row["Value"].as_str().filter(|s| super::f181(s)) else {
            log::warn!("Ignoring non-persistable ArtMesh user data: {id}");
            continue;
        };
        if !text.is_empty() {
            let Some(Value::String(dest)) =
                field_mut(&mut document.shared[index].value, "userData")
            else {
                return Err(m0::invalid_input(
                    "generated ArtMesh lacks its userData string",
                ));
            };
            text.clone_into(dest);
            wrote = true;
        }
    }
    if wrote {
        let flag = match field_mut(&mut document.main, "modelOptions") {
            Some(Value::Map(options)) => options
                .iter_mut()
                .find(|(k, _)| k.f028() == Some("MODEL_EXPORT_SETTING_KEY"))
                .and_then(|(_, v)| field_mut(v, "exportUserDataJson")),
            _ => None,
        };
        let Some(Value::Bool(flag)) = flag else {
            return Err(m0::invalid_input(
                "generated model lacks its user data export flag",
            ));
        };
        *flag = true;
    }
    Ok(())
}
