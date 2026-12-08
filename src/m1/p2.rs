use std::collections::HashMap;
use std::io::Write;

use super::p0;
use crate::m1::{Result, T036, T119, T249, Value, p1};

pub(super) fn write_to<W: Write + ?Sized>(
    doc: &T036,
    out: &mut W,
    compact_shared_form_keys: bool,
) -> Result<()> {
    let mut definitions = HashMap::with_capacity(doc.shared.len());
    for shared in &doc.shared {
        if definitions
            .insert(shared.id.as_str(), &shared.value)
            .is_some()
        {
            return Err(T249::DuplicateId(shared.id.clone()));
        }
        if matches!(
            shared.value,
            Value::Ref(_) | Value::SharedRef(_) | Value::Null
        ) {
            return Err(T249::Parse(format!(
                "Invalid shared definition: {}",
                shared.id
            )));
        }
    }
    p1::f655(doc)?;
    T248 { out, definitions }.document(doc, compact_shared_form_keys)
}

struct T248<'a, 'd, W: Write + ?Sized> {
    out: &'a mut W,
    definitions: HashMap<&'d str, &'d Value>,
}

impl<W: Write + ?Sized> T248<'_, '_, W> {
    fn document(&mut self, doc: &T036, compact_shared_form_keys: bool) -> Result<()> {
        self.out
            .write_all(b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n")?;

        for (class, ver) in &doc.versions {
            f688(class, "version class")?;
            writeln!(self.out, "<?version {}:{}?>", class, ver)?;
        }

        for import in &doc.imports {
            f669(import, "import processing instruction")?;
            writeln!(self.out, "<?import {}?>", import)?;
        }

        f687(&doc.file_format_version, "root fileFormatVersion")?;
        self.out.write_all(b"<root fileFormatVersion=\"")?;
        self.f204(&doc.file_format_version, true)?;
        self.out.write_all(b"\">\n")?;

        self.out.write_all(b"<shared>\n")?;
        for shared_obj in &doc.shared {
            if compact_shared_form_keys
                && let Value::Object(frame) = &shared_obj.value
                && frame.class_name == "FramePosAndForm"
            {
                self.object(frame, None, Some(&shared_obj.id), true)?;
            } else {
                self.value(&shared_obj.value, None, Some(&shared_obj.id))?;
            }
            self.out.write_all(b"\n")?;
        }
        self.out.write_all(b"</shared>\n")?;

        self.out.write_all(b"<main>\n")?;
        self.value(&doc.main, None, None)?;
        self.out.write_all(b"\n")?;
        self.out.write_all(b"</main>\n")?;

        self.out.write_all(b"</root>\n")?;
        Ok(())
    }

    fn value(&mut self, val: &Value, field_name: Option<&str>, xs_id: Option<&str>) -> Result<()> {
        match val {
            Value::Null => self.f391(field_name)?,
            Value::Bool(v) => {
                self.f612("b", field_name, xs_id, if *v { "true" } else { "false" })?
            }
            Value::Int(v) => self.f612("i", field_name, xs_id, &v.to_string())?,
            Value::Float(v) => self.f612("f", field_name, xs_id, &f249(*v))?,
            Value::Double(v) => self.f612("d", field_name, xs_id, &f248(*v))?,
            Value::Long(v) => self.f612("l", field_name, xs_id, &v.to_string())?,
            Value::Short(v) => self.f612("short", field_name, xs_id, &v.to_string())?,
            Value::Byte(v) => self.f612("byte", field_name, xs_id, &v.to_string())?,
            Value::Char(v) => self.f612("char", field_name, xs_id, &v.to_string())?,
            Value::String(s) => {
                if s.is_empty() {
                    self.f192("s", field_name, xs_id, &[])?;
                } else {
                    self.f612("s", field_name, xs_id, s)?;
                }
            }
            Value::File(s) => {
                self.f192("file", field_name, xs_id, &[("path", s.as_str())])?;
            }
            Value::FileText(s) => {
                self.f612("file", field_name, xs_id, s)?;
            }

            Value::FloatArray(v) => self.f627("float-array", field_name, xs_id, v, |x| f249(*x))?,
            Value::DoubleArray(v) => {
                self.f627("double-array", field_name, xs_id, v, |x| f248(*x))?
            }
            Value::IntArray(v) => {
                self.f627("int-array", field_name, xs_id, v, |x| x.to_string())?
            }
            Value::LongArray(v) => {
                self.f627("long-array", field_name, xs_id, v, |x| x.to_string())?
            }
            Value::ShortArray(v) => {
                self.f627("short-array", field_name, xs_id, v, |x| x.to_string())?
            }
            Value::ByteArray(v) => {
                self.f627("byte-array", field_name, xs_id, v, |x| x.to_string())?
            }
            Value::BoolArray(v) => self.f627("bool-array", field_name, xs_id, v, |x| {
                if *x { "true".into() } else { "false".into() }
            })?,
            Value::CharArray(v) => self.f108(field_name, xs_id, v)?,

            Value::List(items) => self.f133("carray_list", field_name, xs_id, items)?,
            Value::ArrayList(items) => self.f133("array_list", field_name, xs_id, items)?,
            Value::TypedArray { item_type, items } => {
                self.f628(field_name, xs_id, item_type, items)?
            }
            Value::Map(entries) => self.map("hash_map", field_name, xs_id, entries)?,
            Value::LinkedMap(entries) => self.map("linked_map", field_name, xs_id, entries)?,
            Value::Set(items) => self.f133("hash_set", field_name, xs_id, items)?,
            Value::LinkedSet(items) => self.f133("linked_set", field_name, xs_id, items)?,

            Value::Object(obj) => self.object(obj, field_name, xs_id, false)?,
            Value::Enum {
                class_name,
                variant,
            } => {
                self.f192(class_name, field_name, xs_id, &[("v", variant.as_str())])?;
            }
            Value::Ref(id) => {
                let tag = self
                    .definitions
                    .get(id.as_str())
                    .and_then(|value| match value {
                        Value::Object(obj) if p0::f104(&obj.class_name) => {
                            Some(obj.class_name.as_str())
                        }
                        Value::FloatArray(_)
                        | Value::DoubleArray(_)
                        | Value::IntArray(_)
                        | Value::LongArray(_)
                        | Value::ShortArray(_)
                        | Value::ByteArray(_)
                        | Value::BoolArray(_)
                        | Value::CharArray(_)
                        | Value::Map(_)
                        | Value::LinkedMap(_) => shared_ref_tag_name(value),
                        _ => None,
                    })
                    .ok_or_else(|| T249::UnresolvedRef(id.clone()))?;
                self.reference(tag, field_name, id)?;
            }
            Value::SharedRef(shared) => {
                let tag = shared_ref_tag_name(&shared.value).ok_or_else(|| {
                    T249::Parse("SharedRef points to unsupported reference value".to_string())
                })?;
                self.reference(tag, field_name, &shared.id)?;
            }
        }
        Ok(())
    }

    fn f391(&mut self, field_name: Option<&str>) -> Result<()> {
        self.out.write_all(b"<null")?;
        self.f738(field_name)?;
        self.out.write_all(b" />")?;
        Ok(())
    }

    fn reference(&mut self, tag: &str, field_name: Option<&str>, id: &str) -> Result<()> {
        f688(tag, "shared reference tag")?;
        self.out.write_all(b"<")?;
        self.out.write_all(tag.as_bytes())?;
        self.f738(field_name)?;
        self.f706("xs.ref", id, "xs.ref")?;
        self.out.write_all(b" />")?;
        Ok(())
    }

    fn f192(
        &mut self,
        tag: &str,
        field_name: Option<&str>,
        xs_id: Option<&str>,
        extra: &[(&str, &str)],
    ) -> Result<()> {
        f688(tag, "element tag")?;
        self.out.write_all(b"<")?;
        self.out.write_all(tag.as_bytes())?;
        self.f738(field_name)?;
        self.f737(xs_id)?;
        for (k, v) in extra {
            self.f706(k, v, format_args!("{tag}.{k}"))?;
        }
        self.out.write_all(b" />")?;
        Ok(())
    }

    fn f612(
        &mut self,
        tag: &str,
        field_name: Option<&str>,
        xs_id: Option<&str>,
        text: &str,
    ) -> Result<()> {
        f688(tag, "element tag")?;
        f687(text, tag)?;
        self.out.write_all(b"<")?;
        self.out.write_all(tag.as_bytes())?;
        self.f738(field_name)?;
        self.f737(xs_id)?;
        self.out.write_all(b">")?;
        self.f204(text, false)?;
        write!(self.out, "</{}>", tag)?;
        Ok(())
    }

    fn f627<T, F>(
        &mut self,
        tag: &str,
        field_name: Option<&str>,
        xs_id: Option<&str>,
        values: &[T],
        fmt: F,
    ) -> Result<()>
    where
        F: Fn(&T) -> String,
    {
        let count = values.len().to_string();
        if values.is_empty() {
            self.f192(tag, field_name, xs_id, &[("count", &count)])?;
            return Ok(());
        }
        self.f400(tag, field_name, xs_id, &[("count", &count)])?;
        for (i, v) in values.iter().enumerate() {
            if i > 0 {
                self.out.write_all(b" ")?;
            }
            self.out.write_all(fmt(v).as_bytes())?;
        }
        self.f125(tag)?;
        Ok(())
    }

    fn f108(
        &mut self,
        field_name: Option<&str>,
        xs_id: Option<&str>,
        values: &[char],
    ) -> Result<()> {
        let count = values.len().to_string();
        if values.is_empty() {
            self.f192("char-array", field_name, xs_id, &[("count", &count)])?;
            return Ok(());
        }
        self.f400("char-array", field_name, xs_id, &[("count", &count)])?;
        for (i, ch) in values.iter().enumerate() {
            if i > 0 {
                self.out.write_all(b" ")?;
            }
            let mut encoded = [0; 4];
            let text = ch.encode_utf8(&mut encoded);
            f687(text, "char-array")?;
            self.f204(text, false)?;
        }
        self.f125("char-array")?;
        Ok(())
    }

    fn f133(
        &mut self,
        tag: &str,
        field_name: Option<&str>,
        xs_id: Option<&str>,
        items: &[Value],
    ) -> Result<()> {
        let count = items.len().to_string();
        if items.is_empty() {
            self.f192(tag, field_name, xs_id, &[("count", &count)])?;
            return Ok(());
        }
        self.f400(tag, field_name, xs_id, &[("count", &count)])?;
        for item in items {
            self.out.write_all(b"\n")?;
            self.value(item, None, None)?;
        }
        self.out.write_all(b"\n")?;
        self.f125(tag)?;
        Ok(())
    }

    fn f628(
        &mut self,
        field_name: Option<&str>,
        xs_id: Option<&str>,
        item_type: &str,
        items: &[Value],
    ) -> Result<()> {
        let count = items.len().to_string();
        if items.is_empty() {
            self.f192(
                "array",
                field_name,
                xs_id,
                &[("count", &count), ("type", item_type)],
            )?;
            return Ok(());
        }
        self.f400(
            "array",
            field_name,
            xs_id,
            &[("count", &count), ("type", item_type)],
        )?;
        for item in items {
            self.out.write_all(b"\n")?;
            self.value(item, None, None)?;
        }
        self.out.write_all(b"\n")?;
        self.f125("array")?;
        Ok(())
    }

    fn map(
        &mut self,
        tag: &str,
        field_name: Option<&str>,
        xs_id: Option<&str>,
        entries: &[(Value, Value)],
    ) -> Result<()> {
        let count = entries.len().to_string();
        if entries.is_empty() {
            self.f192(
                tag,
                field_name,
                xs_id,
                &[("count", &count), ("keyType", "string")],
            )?;
            return Ok(());
        }

        let all_string = entries
            .iter()
            .all(|(key, _)| matches!(key, Value::String(_)));
        if all_string {
            self.f400(
                tag,
                field_name,
                xs_id,
                &[("count", &count), ("keyType", "string")],
            )?;
            for (key, val) in entries {
                let Value::String(key_str) = key else {
                    unreachable!("all keys checked above")
                };
                self.out.write_all(b"\n")?;
                self.value(val, Some(key_str), None)?;
            }
        } else {
            self.f400(tag, field_name, xs_id, &[("count", &count)])?;
            for (key, val) in entries {
                self.out.write_all(b"\n")?;
                self.out.write_all(b"<entry>")?;
                self.value(key, Some("key"), None)?;
                self.value(val, Some("value"), None)?;
                self.out.write_all(b"</entry>")?;
            }
        }
        self.out.write_all(b"\n")?;
        self.f125(tag)?;
        Ok(())
    }

    fn object(
        &mut self,
        obj: &T119,
        field_name: Option<&str>,
        xs_id: Option<&str>,
        compact: bool,
    ) -> Result<()> {
        f688(&obj.class_name, "object class")?;
        self.out.write_all(b"<")?;
        self.out.write_all(obj.class_name.as_bytes())?;
        self.f738(field_name)?;
        self.f737(xs_id)?;
        for (k, v) in &obj.attributes {
            self.f706(k, v, format_args!("{}.{}", obj.class_name, k))?;
        }

        if obj.fields.is_empty() {
            self.out.write_all(b" />")?;
            return Ok(());
        }

        self.out.write_all(b">")?;
        for field in &obj.fields {
            if !compact {
                self.out.write_all(b"\n")?;
            }
            let name = if field.name.is_empty() {
                None
            } else {
                Some(field.name.as_str())
            };
            if compact
                && let Value::Object(child) = &field.value
                && matches!(
                    (
                        obj.class_name.as_str(),
                        field.name.as_str(),
                        child.class_name.as_str()
                    ),
                    (
                        "FramePosAndForm",
                        "targetForm" | "originalForm",
                        "CArtMeshForm"
                    ) | ("CArtMeshForm", "super", "ACDrawableForm")
                        | ("ACDrawableForm", "super", "ACForm")
                )
            {
                self.object(child, name, None, true)?;
            } else {
                self.value(&field.value, name, None)?;
            }
        }
        if !compact {
            self.out.write_all(b"\n")?;
        }
        write!(self.out, "</{}>", obj.class_name)?;
        Ok(())
    }

    fn f400(
        &mut self,
        tag: &str,
        field_name: Option<&str>,
        xs_id: Option<&str>,
        extra: &[(&str, &str)],
    ) -> Result<()> {
        f688(tag, "element tag")?;
        self.out.write_all(b"<")?;
        self.out.write_all(tag.as_bytes())?;
        self.f738(field_name)?;
        self.f737(xs_id)?;
        for (k, v) in extra {
            self.f706(k, v, format_args!("{tag}.{k}"))?;
        }
        self.out.write_all(b">")?;
        Ok(())
    }

    fn f125(&mut self, tag: &str) -> Result<()> {
        write!(self.out, "</{}>", tag)?;
        Ok(())
    }

    fn f738(&mut self, field_name: Option<&str>) -> Result<()> {
        if let Some(n) = field_name {
            self.f706("xs.n", n, "xs.n")?;
        }
        Ok(())
    }

    fn f737(&mut self, xs_id: Option<&str>) -> Result<()> {
        if let Some(id) = xs_id {
            self.f706("xs.id", id, "xs.id")?;
        }
        Ok(())
    }

    fn f706(&mut self, name: &str, value: &str, context: impl std::fmt::Display) -> Result<()> {
        f688(name, "attribute name")?;
        f687(value, context)?;
        write!(self.out, " {}=\"", name)?;
        self.f204(value, true)?;
        self.out.write_all(b"\"")?;
        Ok(())
    }

    fn f204(&mut self, text: &str, attribute: bool) -> Result<()> {
        let bytes = text.as_bytes();
        let mut start = 0;
        for (index, byte) in bytes.iter().enumerate() {
            let replacement: &[u8] = match byte {
                b'&' => b"&amp;",
                b'<' => b"&lt;",
                b'>' => b"&gt;",
                b'"' if attribute => b"&quot;",
                b'\r' => b"&#13;",
                b'\n' if attribute => b"&#10;",
                b'\t' if attribute => b"&#9;",
                _ => continue,
            };
            self.out.write_all(&bytes[start..index])?;
            self.out.write_all(replacement)?;
            start = index + 1;
        }
        self.out.write_all(&bytes[start..])?;
        Ok(())
    }
}

pub(super) fn shared_ref_tag_name(val: &Value) -> Option<&str> {
    Some(match val {
        Value::Object(obj) => return Some(&obj.class_name),
        Value::Enum { class_name, .. } => return Some(class_name),
        Value::Null => "null",
        Value::Bool(_) => "b",
        Value::Int(_) => "i",
        Value::Float(_) => "f",
        Value::Double(_) => "d",
        Value::Long(_) => "l",
        Value::Short(_) => "short",
        Value::Byte(_) => "byte",
        Value::Char(_) => "char",
        Value::String(_) => "s",
        Value::File(_) | Value::FileText(_) => "file",
        Value::BoolArray(_) => "bool-array",
        Value::IntArray(_) => "int-array",
        Value::FloatArray(_) => "float-array",
        Value::DoubleArray(_) => "double-array",
        Value::LongArray(_) => "long-array",
        Value::ShortArray(_) => "short-array",
        Value::ByteArray(_) => "byte-array",
        Value::CharArray(_) => "char-array",
        Value::List(_) => "carray_list",
        Value::ArrayList(_) => "array_list",
        Value::TypedArray { .. } => "array",
        Value::Map(_) => "hash_map",
        Value::LinkedMap(_) => "linked_map",
        Value::Set(_) => "hash_set",
        Value::LinkedSet(_) => "linked_set",
        Value::Ref(_) | Value::SharedRef(_) => return None,
    })
}

fn f249(v: f32) -> String {
    if v.is_infinite() {
        if v.is_sign_negative() {
            "-Infinity".into()
        } else {
            "Infinity".into()
        }
    } else if v.is_nan() {
        "NaN".into()
    } else if v.fract() == 0.0 {
        format!("{v:.1}")
    } else {
        v.to_string()
    }
}

fn f248(v: f64) -> String {
    if v.is_infinite() {
        if v.is_sign_negative() {
            "-Infinity".into()
        } else {
            "Infinity".into()
        }
    } else if v.is_nan() {
        "NaN".into()
    } else if v.fract() == 0.0 {
        format!("{v:.1}")
    } else {
        v.to_string()
    }
}

pub fn f298(ch: char) -> bool {
    matches!(ch, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')
}

fn f687(s: &str, context: impl std::fmt::Display) -> Result<()> {
    for ch in s.chars() {
        if !f298(ch) {
            return Err(T249::IllegalCharacter {
                context: context.to_string(),
                codepoint: ch as u32,
                ch,
            });
        }
    }
    Ok(())
}

fn f688(name: &str, context: &str) -> Result<()> {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return Err(T249::Parse(format!(
            "Invalid XML name for {context}: empty name"
        )));
    };
    if !f736(first) {
        return Err(T249::Parse(format!(
            "Invalid XML name for {context}: {name:?}"
        )));
    }
    for ch in chars {
        if !f735(ch) {
            return Err(T249::Parse(format!(
                "Invalid XML name for {context}: {name:?}"
            )));
        }
    }
    Ok(())
}

fn f736(ch: char) -> bool {
    ch == '_' || ch == ':' || ch.is_ascii_alphabetic()
}

fn f735(ch: char) -> bool {
    f736(ch) || ch.is_ascii_digit() || matches!(ch, '-' | '.')
}

fn f669(data: &str, context: &str) -> Result<()> {
    f687(data, context)?;
    if data.contains("?>") {
        return Err(T249::Parse(format!(
            "Invalid XML processing instruction data for {context}: contains terminator"
        )));
    }
    Ok(())
}
