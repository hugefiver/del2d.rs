use super::{T024, T036, T119, T216, Value, graph_tag_name};
use std::fmt::Display;

mod s0;
mod s1;
mod s2;
mod s3;

pub(super) use s2::Allocation;
use s2::T213;

pub(super) const K091: &str = "71fae776-e218-4aee-873e-78e8ac0cb48a";
pub(super) const K075: &str = "00000000-0000-0000-0000-000000000000";

pub(super) fn validate<A: Allocation>(allocation: &A, document: &T036) -> Result<(), T024> {
    let index = Index::new(allocation, document)?;
    let main = index.object(&document.main, &["CModelSource"], &"main")?;
    s1::validate(&index, main)?;
    s3::validate(&index, main)?;
    s0::validate(&index, document)
}

struct Index<'a, 'h, A: Allocation> {
    allocation: &'h A,
    shared: T213<'h, (usize, &'a T216), A>,
    objects: T213<'h, &'a T119, A>,
    identities: T213<'h, usize, A>,
}

impl<'a, 'h, A: Allocation> Index<'a, 'h, A> {
    fn new(allocation: &'h A, document: &'a T036) -> Result<Self, T024> {
        let mut index = Self {
            allocation,
            shared: T213::with_capacity(allocation, document.shared.len())?,
            objects: T213::new(allocation),
            identities: T213::new(allocation),
        };
        for (ordinal, shared) in document.shared.iter().enumerate() {
            index.shared.push((ordinal, shared))?;
        }
        index
            .shared
            .sort_unstable_by(|left, right| left.1.id.cmp(&right.1.id).then(left.0.cmp(&right.0)));
        if let Some((_, shared)) = index
            .shared
            .windows(2)
            .filter(|pair| pair[0].1.id == pair[1].1.id)
            .map(|pair| pair[1])
            .min_by_key(|(ordinal, _)| *ordinal)
        {
            return Err(invalid(&shared.id, "shared", "duplicate shared ID"));
        }
        index.inspect(&document.main, &"main")?;
        for shared in &document.shared {
            index.inspect(&shared.value, &shared.id)?;
        }
        index.identities = T213::with_capacity(allocation, index.objects.len())?;
        for object in index.objects.iter() {
            index.identities.push(identity(object))?;
        }
        index.identities.sort_unstable();
        Ok(index)
    }

    fn inspect(&mut self, value: &'a Value, path: &dyn Display) -> Result<(), T024> {
        match value {
            Value::SharedRef(reference) => {
                let target = self.reference(&reference.id, path)?;
                let expected = graph_tag_name(&reference.value)
                    .ok_or_else(|| invalid(path, "reference", "unsupported reference tag"))?;
                let actual = graph_tag_name(target)
                    .ok_or_else(|| invalid(path, "reference", "unsupported reference target"))?;
                if expected != actual {
                    return Err(f734(path, &reference.id, expected, actual));
                }
            }
            Value::Ref(id) => {
                self.reference(id, path)?;
            }
            Value::Object(object) => {
                self.objects.push(object)?;
                for field in &object.fields {
                    self.inspect(&field.value, &format_args!("{path}.{}", field.name))?;
                }
            }
            Value::List(items)
            | Value::ArrayList(items)
            | Value::Set(items)
            | Value::LinkedSet(items)
            | Value::TypedArray { items, .. } => {
                for (position, item) in items.iter().enumerate() {
                    self.inspect(item, &format_args!("{path}[{position}]"))?;
                }
            }
            Value::Map(entries) | Value::LinkedMap(entries) => {
                for (position, (key, value)) in entries.iter().enumerate() {
                    self.inspect(key, &format_args!("{path}[{position}].key"))?;
                    self.inspect(value, &format_args!("{path}[{position}].value"))?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn reference(&self, id: &str, path: &dyn Display) -> Result<&'a Value, T024> {
        self.shared
            .binary_search_by(|(_, shared)| shared.id.as_str().cmp(id))
            .map(|position| &self.shared[position].1.value)
            .map_err(|_| f158(path, id))
    }

    fn object(
        &self,
        value: &'a Value,
        classes: &[&str],
        path: &dyn Display,
    ) -> Result<&'a T119, T024> {
        let resolved = match value {
            Value::Ref(id) => self.reference(id, path)?,
            Value::SharedRef(reference) => self.reference(&reference.id, path)?,
            value => value,
        };
        let Value::Object(object) = resolved else {
            return Err(invalid(path, "object", "expected object"));
        };
        if !classes.contains(&object.class_name.as_str()) {
            return Err(f734(
                path,
                &f489(value).map_or_else(|| path.to_string(), str::to_owned),
                &classes.join("|"),
                &object.class_name,
            ));
        }
        Ok(object)
    }

    fn f220(&self, owner: &'a T119, field: &str, classes: &[&str]) -> Result<&'a T119, T024> {
        self.object(required(owner, field)?, classes, &field)
    }

    fn guid(&self, value: &'a Value, classes: &[&str], path: &str) -> Result<&'a str, T024> {
        let uuid = self
            .object(value, classes, &path)?
            .f261("uuid")
            .ok_or_else(|| invalid(path, "uuid", "missing GUID UUID"))?;
        if uuid.len() != 36
            || !uuid.bytes().enumerate().all(|(position, byte)| {
                if matches!(position, 8 | 13 | 18 | 23) {
                    byte == b'-'
                } else {
                    byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)
                }
            })
        {
            return Err(invalid(path, "uuid", "expected canonical lowercase UUID"));
        }
        Ok(uuid)
    }

    fn members(
        &self,
        owner: &'a T119,
        field: &str,
        classes: &[&str],
    ) -> Result<T213<'h, &'a T119, A>, T024> {
        let values = list(owner, field)?;
        let mut members = T213::with_capacity(self.allocation, values.len())?;
        let mut seen = T213::with_capacity(self.allocation, values.len())?;
        let mut error = None;
        for value in values {
            match self.object(value, classes, &field) {
                Ok(object) => {
                    seen.push(identity(object))?;
                    members.push(object)?;
                }
                Err(found) => {
                    error = Some(found);
                    break;
                }
            }
        }
        seen.sort_unstable();
        if seen.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(invalid(&owner.class_name, field, "duplicate member"));
        }
        if let Some(error) = error {
            return Err(error);
        }
        Ok(members)
    }

    fn complete(&self, members: &[&T119], classes: &[&str], field: &str) -> Result<(), T024> {
        let mut registered = T213::with_capacity(self.allocation, members.len())?;
        for object in members {
            registered.push(identity(object))?;
        }
        registered.sort_unstable();
        for object in self.objects.iter() {
            if classes.contains(&object.class_name.as_str())
                && registered.binary_search(&identity(object)).is_err()
            {
                return Err(invalid(&object.class_name, field, "unregistered object"));
            }
        }
        Ok(())
    }

    fn position(&self, object: &T119) -> usize {
        self.identities
            .binary_search(&identity(object))
            .expect("inspected document object")
    }

    fn f552(&self, value: &'a Value, expected: &T119, field: &str) -> Result<(), T024> {
        let actual = self.object(value, &[&expected.class_name], &field)?;
        if !std::ptr::eq(actual, expected) {
            return Err(invalid(&expected.class_name, field, "owner mismatch"));
        }
        Ok(())
    }
}

fn identity(object: &T119) -> usize {
    object as *const T119 as usize
}

fn f489(value: &Value) -> Option<&str> {
    match value {
        Value::SharedRef(shared) => Some(&shared.id),
        Value::Ref(id) => Some(id),
        _ => None,
    }
}

fn required<'a>(owner: &'a T119, field: &str) -> Result<&'a Value, T024> {
    owner
        .f264(field)
        .ok_or_else(|| invalid(&owner.class_name, field, "missing field"))
}

fn inherited<'a>(owner: &'a T119, field: &str) -> Result<&'a Value, T024> {
    f282(owner, field).ok_or_else(|| invalid(&owner.class_name, field, "missing inherited field"))
}

fn f282<'a>(owner: &'a T119, field: &str) -> Option<&'a Value> {
    let mut object = owner;
    loop {
        if let Some(value) = object.f264(field) {
            return Some(value);
        }
        object = object.f264("super").and_then(Value::as_object)?;
    }
}

fn list<'a>(owner: &'a T119, field: &str) -> Result<&'a [Value], T024> {
    required(owner, field)?
        .f027()
        .ok_or_else(|| invalid(&owner.class_name, field, "expected list"))
}

fn invalid(owner: impl Display, field: &str, message: &str) -> T024 {
    T024::CModelGraphInvalidField {
        owner_id: owner.to_string(),
        field: field.to_string(),
        message: message.to_string(),
    }
}

fn f158(field: impl Display, target: &str) -> T024 {
    T024::CModelGraphDanglingReference {
        field: field.to_string(),
        target_id: target.to_string(),
    }
}

fn f734(field: impl Display, target: &str, expected: &str, actual: &str) -> T024 {
    T024::CModelGraphWrongReferenceClass {
        field: field.to_string(),
        target_id: target.to_string(),
        expected_class: expected.to_string(),
        actual_class: actual.to_string(),
    }
}

struct T060<'a, 'h, A: Allocation> {
    entries: T213<'h, (&'a str, usize, &'a T119), A>,
}

impl<'a, A: Allocation> T060<'a, '_, A> {
    fn position(&self, guid: &str) -> Option<usize> {
        self.entries
            .binary_search_by(|(key, _, _)| key.cmp(&guid))
            .ok()
    }
    fn get(&self, guid: &str) -> Option<&'a T119> {
        self.position(guid).map(|position| self.entries[position].2)
    }
    fn len(&self) -> usize {
        self.entries.len()
    }
}

fn f630<'a, 'h, A: Allocation>(
    index: &Index<'a, 'h, A>,
    entries: &[&'a T119],
    guid_classes: &[&str],
) -> Result<T060<'a, 'h, A>, T024> {
    let mut result = T060 {
        entries: T213::with_capacity(index.allocation, entries.len())?,
    };
    let mut error = None;
    for (ordinal, object) in entries.iter().enumerate() {
        match inherited(object, "guid").and_then(|value| index.guid(value, guid_classes, "guid")) {
            Ok(uuid) => result.entries.push((uuid, ordinal, *object))?,
            Err(found) => {
                error = Some(found);
                break;
            }
        }
    }
    result
        .entries
        .sort_unstable_by(|left, right| left.0.cmp(right.0).then(left.1.cmp(&right.1)));
    if let Some((_, _, object)) = result
        .entries
        .windows(2)
        .filter(|pair| pair[0].0 == pair[1].0)
        .map(|pair| pair[1])
        .min_by_key(|(_, ordinal, _)| *ordinal)
    {
        return Err(invalid(&object.class_name, "guid", "duplicate object UUID"));
    }
    if let Some(error) = error {
        return Err(error);
    }
    Ok(result)
}
