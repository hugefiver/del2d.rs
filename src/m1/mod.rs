mod p0;
pub mod p1;
mod p2;
pub mod p3;
pub use p2::f298;

use std::fmt;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum T249 {
    #[error("XML parse error: {0}")]
    Parse(String),

    #[error("Missing required attribute '{attr}' on element '{element}'")]
    MissingAttribute { element: String, attr: String },

    #[error("Unresolved reference: {0}")]
    UnresolvedRef(String),

    #[error("Duplicate shared ID: {0}")]
    DuplicateId(String),

    #[error("Illegal XML 1.0 character U+{codepoint:04X} in {context}")]
    IllegalCharacter {
        context: String,
        codepoint: u32,
        ch: char,
    },

    #[error("Invalid XML field shape for {class_name}.{field_name}: {message}")]
    FieldShape {
        class_name: String,
        field_name: String,
        message: String,
    },

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, T249>;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i32),
    Float(f32),
    Double(f64),
    Long(i64),
    Short(i16),
    Byte(i8),
    Char(char),
    String(String),
    File(String),
    FileText(String),

    BoolArray(Vec<bool>),
    IntArray(Vec<i32>),
    FloatArray(Vec<f32>),
    DoubleArray(Vec<f64>),
    LongArray(Vec<i64>),
    ShortArray(Vec<i16>),
    ByteArray(Vec<i8>),
    CharArray(Vec<char>),

    List(Vec<Value>),

    ArrayList(Vec<Value>),

    TypedArray {
        item_type: String,
        items: Vec<Value>,
    },

    Map(Vec<(Value, Value)>),

    LinkedMap(Vec<(Value, Value)>),

    Set(Vec<Value>),

    LinkedSet(Vec<Value>),

    Object(T119),

    Enum {
        class_name: String,
        variant: String,
    },

    Ref(String),

    SharedRef(Box<T216>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct T216 {
    pub id: String,
    pub value: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub struct T119 {
    pub class_name: String,
    pub attributes: Vec<(String, String)>,
    pub fields: Vec<T044>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct T044 {
    pub name: String,
    pub value: Value,
}

impl T119 {
    pub fn new(class_name: impl Into<String>) -> Self {
        Self {
            class_name: class_name.into(),
            attributes: Vec::new(),
            fields: Vec::new(),
        }
    }

    pub fn f264(&self, name: &str) -> Option<&Value> {
        self.fields
            .iter()
            .find(|f| f.name == name)
            .map(|f| &f.value)
    }

    pub fn f261(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
}

#[derive(Debug, Clone)]
pub struct T036 {
    pub versions: Vec<(String, u32)>,
    pub imports: Vec<String>,
    pub file_format_version: String,
    pub shared: Vec<T216>,
    pub main: Value,
}

impl Value {
    pub fn as_object(&self) -> Option<&T119> {
        match self {
            Value::Object(obj) => Some(obj),
            Value::SharedRef(shared) => shared.value.as_object(),
            _ => None,
        }
    }

    pub fn f028(&self) -> Option<&str> {
        match self {
            Value::String(s) | Value::File(s) | Value::FileText(s) => Some(s),
            _ => None,
        }
    }

    pub fn f027(&self) -> Option<&[Value]> {
        match self {
            Value::List(v) | Value::ArrayList(v) | Value::Set(v) | Value::LinkedSet(v) => Some(v),
            _ => None,
        }
    }

    pub fn f626(&self) -> String {
        match self {
            Value::Null => "null".into(),
            Value::Bool(_) => "bool".into(),
            Value::Int(_) => "int".into(),
            Value::Float(_) => "float".into(),
            Value::Double(_) => "double".into(),
            Value::Long(_) => "long".into(),
            Value::Short(_) => "short".into(),
            Value::Byte(_) => "byte".into(),
            Value::Char(_) => "char".into(),
            Value::String(_) => "string".into(),
            Value::File(_) | Value::FileText(_) => "file".into(),
            Value::BoolArray(_) => "bool-array".into(),
            Value::IntArray(_) => "int-array".into(),
            Value::FloatArray(_) => "float-array".into(),
            Value::DoubleArray(_) => "double-array".into(),
            Value::LongArray(_) => "long-array".into(),
            Value::ShortArray(_) => "short-array".into(),
            Value::ByteArray(_) => "byte-array".into(),
            Value::CharArray(_) => "char-array".into(),
            Value::List(_) | Value::ArrayList(_) | Value::TypedArray { .. } => "list".into(),
            Value::Map(_) | Value::LinkedMap(_) => "map".into(),
            Value::Set(_) | Value::LinkedSet(_) => "set".into(),
            Value::Object(o) => o.class_name.clone(),
            Value::Enum { .. } => "enum".into(),
            Value::Ref(_) => "ref".into(),
            Value::SharedRef(_) => "shared-ref".into(),
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Null => write!(f, "null"),
            Value::Bool(v) => write!(f, "{v}"),
            Value::Int(v) => write!(f, "{v}"),
            Value::Float(v) => write!(f, "{v}"),
            Value::Double(v) => write!(f, "{v}"),
            Value::Long(v) => write!(f, "{v}"),
            Value::Short(v) => write!(f, "{v}"),
            Value::Byte(v) => write!(f, "{v}"),
            Value::Char(v) => write!(f, "{v}"),
            Value::String(v) | Value::File(v) | Value::FileText(v) => write!(f, "{v}"),
            Value::BoolArray(v) => write!(f, "[bool; {}]", v.len()),
            Value::IntArray(v) => write!(f, "[int; {}]", v.len()),
            Value::FloatArray(v) => write!(f, "[float; {}]", v.len()),
            Value::DoubleArray(v) => write!(f, "[double; {}]", v.len()),
            Value::LongArray(v) => write!(f, "[long; {}]", v.len()),
            Value::ShortArray(v) => write!(f, "[short; {}]", v.len()),
            Value::ByteArray(v) => write!(f, "[byte; {}]", v.len()),
            Value::CharArray(v) => write!(f, "[char; {}]", v.len()),
            Value::List(v) => write!(f, "List({})", v.len()),
            Value::ArrayList(v) => write!(f, "ArrayList({})", v.len()),
            Value::TypedArray { item_type, items } => {
                write!(f, "Array<{}>({})", item_type, items.len())
            }
            Value::Map(v) | Value::LinkedMap(v) => write!(f, "Map({})", v.len()),
            Value::Set(v) => write!(f, "Set({})", v.len()),
            Value::LinkedSet(v) => write!(f, "LinkedSet({})", v.len()),
            Value::Object(o) => write!(f, "<{}>", o.class_name),
            Value::Enum {
                class_name,
                variant,
            } => write!(f, "{class_name}::{variant}"),
            Value::Ref(id) => write!(f, "ref({id})"),
            Value::SharedRef(shared) => write!(f, "shared({})", shared.id),
        }
    }
}
