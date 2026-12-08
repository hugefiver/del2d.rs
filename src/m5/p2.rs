use super::{T036, T044, T119, T216, Value};
use std::{mem, path::PathBuf};

pub(crate) trait T135 {
    fn payload(&self) -> usize;
}

impl<T: T135> T135 for Option<T> {
    fn payload(&self) -> usize {
        self.as_ref().map_or(0, T135::payload)
    }
}
impl<T: ?Sized> T135 for &T {
    fn payload(&self) -> usize {
        0
    }
}

impl T135 for String {
    fn payload(&self) -> usize {
        self.capacity()
    }
}
impl<T: T135> T135 for Vec<T> {
    fn payload(&self) -> usize {
        self.capacity() * mem::size_of::<T>() + self.iter().map(T135::payload).sum::<usize>()
    }
}
impl<T: T135> T135 for Box<T> {
    fn payload(&self) -> usize {
        mem::size_of::<T>() + (**self).payload()
    }
}
impl<A: T135, B: T135> T135 for (A, B) {
    fn payload(&self) -> usize {
        self.0.payload() + self.1.payload()
    }
}
impl<T: T135, const N: usize> T135 for [T; N] {
    fn payload(&self) -> usize {
        self.iter().map(T135::payload).sum()
    }
}
macro_rules! scalar_payload {
    ($($ty:ty),*) => {$ (impl T135 for $ty { fn payload(&self) -> usize { 0 } })*};
}
scalar_payload!((), u8, i8, i16, i32, u32, i64, f32, f64, bool, char, usize);
impl T135 for T044 {
    fn payload(&self) -> usize {
        self.name.payload() + self.value.payload()
    }
}
impl T135 for T216 {
    fn payload(&self) -> usize {
        self.id.payload() + self.value.payload()
    }
}
impl T135 for T119 {
    fn payload(&self) -> usize {
        self.class_name.payload() + self.attributes.payload() + self.fields.payload()
    }
}
impl T135 for Value {
    fn payload(&self) -> usize {
        match self {
            Self::String(v) | Self::File(v) | Self::FileText(v) | Self::Ref(v) => v.payload(),
            Self::BoolArray(v) => v.payload(),
            Self::IntArray(v) => v.payload(),
            Self::FloatArray(v) => v.payload(),
            Self::DoubleArray(v) => v.payload(),
            Self::LongArray(v) => v.payload(),
            Self::ShortArray(v) => v.payload(),
            Self::ByteArray(v) => v.payload(),
            Self::CharArray(v) => v.payload(),
            Self::List(v) | Self::ArrayList(v) | Self::Set(v) | Self::LinkedSet(v) => v.payload(),
            Self::Map(v) | Self::LinkedMap(v) => v.payload(),
            Self::TypedArray { item_type, items } => item_type.payload() + items.payload(),
            Self::Object(v) => v.payload(),
            Self::Enum {
                class_name,
                variant,
            } => class_name.payload() + variant.payload(),
            Self::SharedRef(v) => v.payload(),
            _ => 0,
        }
    }
}
impl T135 for T036 {
    fn payload(&self) -> usize {
        self.versions.payload()
            + self.imports.payload()
            + self.file_format_version.payload()
            + self.shared.payload()
            + self.main.payload()
    }
}

impl T135 for PathBuf {
    fn payload(&self) -> usize {
        self.capacity()
    }
}
