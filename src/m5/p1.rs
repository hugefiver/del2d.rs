use super::{T044, T119, T135, T216, Value, m0};
use std::{
    ffi::OsString,
    fmt,
    path::{Path, PathBuf},
};

pub(crate) type BuildResult<T> = std::result::Result<T, m0::T014>;

pub(crate) trait Allocation {
    fn capacity<T>(&self, count: usize) -> BuildResult<Vec<T>>;
    fn reserve_vec<T>(&self, values: &mut Vec<T>, additional: usize) -> BuildResult<()>;
    fn boxed<T>(&self, value: T) -> BuildResult<Box<T>>;
    fn format(&self, arguments: fmt::Arguments<'_>) -> BuildResult<String>;
    fn scope<T: T135>(
        &self,
        inputs: usize,
        build: impl FnOnce() -> BuildResult<T>,
    ) -> BuildResult<T>;
    fn discard<T: T135>(&self, value: T);

    fn array<T, const N: usize>(&self, values: [T; N]) -> BuildResult<Vec<T>> {
        let mut result = self.capacity(N)?;
        result.extend(values);
        Ok(result)
    }
    fn copy<T: Copy>(&self, values: &[T]) -> BuildResult<Vec<T>> {
        let mut result = self.capacity(values.len())?;
        result.extend_from_slice(values);
        Ok(result)
    }
    fn repeat<T: Copy>(&self, value: T, count: usize) -> BuildResult<Vec<T>> {
        let mut result = self.capacity(count)?;
        result.resize(count, value);
        Ok(result)
    }
    fn string(&self, value: &str) -> BuildResult<String> {
        Ok(unsafe { String::from_utf8_unchecked(self.copy(value.as_bytes())?) })
    }
    fn push<T>(&self, values: &mut Vec<T>, value: T) -> BuildResult<()> {
        self.reserve_vec(values, 1)?;
        values.push(value);
        Ok(())
    }
    fn insert<T>(&self, values: &mut Vec<T>, index: usize, value: T) -> BuildResult<()> {
        self.reserve_vec(values, 1)?;
        values.insert(index, value);
        Ok(())
    }
    fn collect<T>(&self, values: impl IntoIterator<Item = BuildResult<T>>) -> BuildResult<Vec<T>> {
        let values = values.into_iter();
        let mut output = self.capacity(values.size_hint().0)?;
        for value in values {
            self.push(&mut output, value?)?;
        }
        Ok(output)
    }
    fn append<T: T135>(&self, target: &mut Vec<T>, mut source: Vec<T>) -> BuildResult<()> {
        self.reserve_vec(target, source.len())?;
        target.append(&mut source);
        self.discard(source);
        Ok(())
    }
    fn path(&self, path: &Path, extra: usize) -> BuildResult<PathBuf> {
        let bytes = path.as_os_str().as_encoded_bytes();
        let capacity = bytes
            .len()
            .checked_add(extra)
            .ok_or_else(|| std::io::Error::other("CAN3 path size overflow"))?;
        let mut copied = self.capacity(capacity)?;
        copied.extend_from_slice(bytes);

        Ok(PathBuf::from(unsafe {
            OsString::from_encoded_bytes_unchecked(copied)
        }))
    }
    fn clone_shared(&self, value: &T216) -> BuildResult<T216> {
        Ok(T216 {
            id: self.string(&value.id)?,
            value: self.clone_value(&value.value)?,
        })
    }
    fn clone_value(&self, value: &Value) -> BuildResult<Value> {
        Ok(match value {
            Value::Null
            | Value::Bool(_)
            | Value::Int(_)
            | Value::Float(_)
            | Value::Double(_)
            | Value::Long(_)
            | Value::Short(_)
            | Value::Byte(_)
            | Value::Char(_) => value.clone(),
            Value::String(v) => Value::String(self.string(v)?),
            Value::File(v) => Value::File(self.string(v)?),
            Value::FileText(v) => Value::FileText(self.string(v)?),
            Value::Ref(v) => Value::Ref(self.string(v)?),
            Value::BoolArray(v) => Value::BoolArray(self.copy(v)?),
            Value::IntArray(v) => Value::IntArray(self.copy(v)?),
            Value::FloatArray(v) => Value::FloatArray(self.copy(v)?),
            Value::DoubleArray(v) => Value::DoubleArray(self.copy(v)?),
            Value::LongArray(v) => Value::LongArray(self.copy(v)?),
            Value::ShortArray(v) => Value::ShortArray(self.copy(v)?),
            Value::ByteArray(v) => Value::ByteArray(self.copy(v)?),
            Value::CharArray(v) => Value::CharArray(self.copy(v)?),
            Value::List(v) => Value::List(self.collect(v.iter().map(|v| self.clone_value(v)))?),
            Value::ArrayList(v) => {
                Value::ArrayList(self.collect(v.iter().map(|v| self.clone_value(v)))?)
            }
            Value::Set(v) => Value::Set(self.collect(v.iter().map(|v| self.clone_value(v)))?),
            Value::LinkedSet(v) => {
                Value::LinkedSet(self.collect(v.iter().map(|v| self.clone_value(v)))?)
            }
            Value::Map(v) => Value::Map(
                self.collect(
                    v.iter()
                        .map(|(k, v)| Ok((self.clone_value(k)?, self.clone_value(v)?))),
                )?,
            ),
            Value::LinkedMap(v) => Value::LinkedMap(
                self.collect(
                    v.iter()
                        .map(|(k, v)| Ok((self.clone_value(k)?, self.clone_value(v)?))),
                )?,
            ),
            Value::TypedArray { item_type, items } => Value::TypedArray {
                item_type: self.string(item_type)?,
                items: self.collect(items.iter().map(|v| self.clone_value(v)))?,
            },
            Value::Enum {
                class_name,
                variant,
            } => Value::Enum {
                class_name: self.string(class_name)?,
                variant: self.string(variant)?,
            },
            Value::Object(v) => Value::Object(T119 {
                class_name: self.string(&v.class_name)?,
                attributes: self.collect(
                    v.attributes
                        .iter()
                        .map(|(k, v)| Ok((self.string(k)?, self.string(v)?))),
                )?,
                fields: self.collect(v.fields.iter().map(|v| {
                    Ok(T044 {
                        name: self.string(&v.name)?,
                        value: self.clone_value(&v.value)?,
                    })
                }))?,
            }),
            Value::SharedRef(v) => Value::SharedRef(self.boxed(self.clone_shared(v)?)?),
        })
    }
}
