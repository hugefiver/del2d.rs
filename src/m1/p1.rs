use super::{Result, T036, T119, T249, Value};

const K005: &[(&str, &[&str])] = &[
    ("CLabelColor", &["customizedColorInt"]),
    ("GEditableMesh2", &["nextPointUid"]),
];

pub fn f655(doc: &T036) -> Result<()> {
    f686(&doc.main)?;
    for shared in &doc.shared {
        f686(&shared.value)?;
    }
    Ok(())
}

fn f686(value: &Value) -> Result<()> {
    match value {
        Value::Object(obj) => f664(obj),
        Value::SharedRef(_) => Ok(()),
        Value::List(items)
        | Value::ArrayList(items)
        | Value::Set(items)
        | Value::LinkedSet(items)
        | Value::TypedArray { items, .. } => {
            for item in items {
                f686(item)?;
            }
            Ok(())
        }
        Value::Map(entries) | Value::LinkedMap(entries) => {
            for (key, value) in entries {
                f686(key)?;
                f686(value)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn f664(obj: &T119) -> Result<()> {
    if let Some((_, required)) = K005
        .iter()
        .find(|(class_name, _)| *class_name == obj.class_name)
    {
        for field in &obj.fields {
            if required.contains(&field.name.as_str()) {
                return Err(T249::FieldShape {
                    class_name: obj.class_name.clone(),
                    field_name: field.name.clone(),
                    message:
                        "field must be serialized as an XML attribute for Cubism Editor 5.3 readers"
                            .to_string(),
                });
            }
        }
    }
    for field in &obj.fields {
        f686(&field.value)?;
    }
    Ok(())
}
