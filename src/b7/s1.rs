use super::*;

macro_rules! object {
    ($name:ident { $($field:ident : $ty:ty = $default:expr => $key:literal, $read:ident;)* }) => {
        #[derive(Debug)]
        pub(super) struct $name { $(pub(super) $field: $ty,)* }
        impl $name {
            fn read(parser: &mut Parser<'_>) -> Result<Self> {
                parser.node()?;
                parser.expect(b'{')?;
                $(let mut $field: Option<$ty> = None;)*
                let mut count = 0;
                while parser.f342(b'}', count)? {
                    count += 1;
                    let key = parser.f591()?;
                    parser.expect(b':')?;
                    match key.as_str() {
                        $($key => {
                            if $field.is_some() { return Err(invalid(format!("duplicate field {key}"))); }
                            $field = Some(parser.$read()?);
                        },)*
                        _ => return Err(invalid(format!("unknown {} field {key}", stringify!($name)))),
                    }
                }
                Ok(Self { $($field: match $field { Some(value) => value, None => $default },)* })
            }
        }
    };
}

object!(Source {
    version: i32 = 1 => "Version", integer;
    meta: Meta = return Err(invalid("missing Meta")) => "Meta", meta;
    settings: Vec<Setting> = Vec::new() => "Settings", settings;
});
object!(Meta {
    count: i32 = 0 => "SettingCount", integer;
    dictionary: Vec<Dictionary> = Vec::new() => "Dictionary", dictionary;
});
object!(Dictionary {
    id: String = String::new() => "Id", string;
    name: String = String::new() => "Name", string;
});
object!(Setting {
    id: String = String::new() => "Id", string;
    analysis: String = String::new() => "AnalysisType", string;
    use_case: Option<String> = None => "UseCase", f401;
    cubism: Vec<Cubism> = Vec::new() => "CubismParameters", cubism;
    audio: Vec<Audio> = Vec::new() => "AudioParameters", audio;
    mappings: Vec<Mapping> = Vec::new() => "Mappings", mappings;
    post: Post = return Err(invalid("missing PostProcessing")) => "PostProcessing", post;
});
object!(Cubism {
    id: String = String::new() => "Id", string;
    name: String = String::new() => "Name", string;
    min: f32 = -30.0 => "Min", float;
    max: f32 = 30.0 => "Max", float;
    damper: f32 = 0.0 => "Damper", float;
    smooth: i32 = 25 => "Smooth", integer;
});
object!(Audio {
    id: String = String::new() => "Id", string;
    name: String = String::new() => "Name", string;
    min: f32 = 0.0 => "Min", float;
    max: f32 = 1.0 => "Max", float;
    scale: f32 = 1.0 => "Scale", float;
    enabled: bool = true => "Enabled", f055;
});
object!(Mapping {
    id: String = String::new() => "Id", string;
    kind: Option<String> = None => "Type", f401;
    targets: Vec<Target> = Vec::new() => "Targets", targets;
});
object!(Target {
    id: String = String::new() => "Id", string;
    value: f32 = return Err(invalid("missing Shape target Value")) => "Value", float;
});
object!(Post {
    blend: f32 = 0.5 => "BlendRatio", float;
    smoothing: i32 = 60 => "Smoothing", integer;
    sample_rate: f32 = 30.0 => "SampleRate", float;
});

pub(super) fn parse(bytes: &[u8]) -> Result<Source> {
    if bytes.len() > K054 {
        return Err(Error::Resource("input exceeds 64 MiB"));
    }
    let mut parser = Parser {
        bytes,
        position: 0,
        nodes: 0,
        strings: 0,
    };
    let source = Source::read(&mut parser)?;
    parser.space();
    if parser.position != bytes.len() {
        return Err(invalid("trailing input"));
    }
    Ok(source)
}

struct Parser<'a> {
    bytes: &'a [u8],
    position: usize,
    nodes: usize,
    strings: usize,
}

struct T013<'a> {
    strings: &'a mut usize,
}

impl T013<'_> {
    fn copy(self, value: &str) -> Result<String> {
        let total = self
            .strings
            .checked_add(value.len())
            .ok_or(Error::Resource("string bytes"))?;
        if value.len() > K059 || total > K069 {
            return Err(Error::Resource("decoded string bytes"));
        }
        if value.chars().any(|ch| !matches!(ch, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')) {
            return Err(invalid("string contains an illegal XML 1.0 character"));
        }
        *self.strings = total;
        let mut owned = String::new();
        owned
            .try_reserve_exact(value.len())
            .map_err(|_| Error::Resource("string allocation"))?;
        owned.push_str(value);
        Ok(owned)
    }
}

impl<'de> serde::de::Visitor<'de> for T013<'_> {
    type Value = Result<String>;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a JSON string")
    }

    fn visit_str<E: serde::de::Error>(self, value: &str) -> std::result::Result<Self::Value, E> {
        Ok(self.copy(value))
    }
}

macro_rules! array_reader {
    ($($method:ident => $ty:ident),*) => {$(
        fn $method(&mut self) -> Result<Vec<$ty>> { self.array($ty::read) }
    )*};
}

impl Parser<'_> {
    fn node(&mut self) -> Result<()> {
        self.nodes = self
            .nodes
            .checked_add(1)
            .ok_or(Error::Resource("node count"))?;
        if self.nodes > K056 {
            return Err(Error::Resource("JSON nodes"));
        }
        Ok(())
    }

    fn space(&mut self) {
        while self
            .bytes
            .get(self.position)
            .is_some_and(|c| matches!(c, b' ' | b'\r' | b'\n' | b'\t'))
        {
            self.position += 1;
        }
    }

    fn expect(&mut self, ch: u8) -> Result<()> {
        self.space();
        if self.bytes.get(self.position) != Some(&ch) {
            return Err(invalid(format!(
                "expected {} at byte {}",
                char::from(ch),
                self.position
            )));
        }
        self.position += 1;
        Ok(())
    }

    fn f342(&mut self, end: u8, count: usize) -> Result<bool> {
        self.space();
        if self.bytes.get(self.position) == Some(&end) {
            self.position += 1;
            return Ok(false);
        }
        if count >= K055 {
            return Err(Error::Resource("collection members"));
        }
        if count != 0 {
            self.expect(b',')?;
        }
        Ok(true)
    }

    fn string(&mut self) -> Result<String> {
        self.node()?;
        self.f591()
    }

    fn f401(&mut self) -> Result<Option<String>> {
        self.string().map(Some)
    }

    fn f591(&mut self) -> Result<String> {
        self.space();
        let start = self.position;
        self.expect(b'"')?;
        loop {
            match self.bytes.get(self.position) {
                Some(b'"') => {
                    self.position += 1;
                    break;
                }
                Some(b'\\') => self.position += 2,
                Some(_) => self.position += 1,
                None => return Err(invalid("unterminated string")),
            }
        }
        let mut deserializer =
            serde_json::Deserializer::from_slice(&self.bytes[start..self.position]);
        serde::Deserializer::deserialize_str(
            &mut deserializer,
            T013 {
                strings: &mut self.strings,
            },
        )
        .map_err(|error| invalid(error.to_string()))?
    }

    fn token(&mut self) -> Result<&str> {
        self.node()?;
        self.space();
        let start = self.position;
        while self
            .bytes
            .get(self.position)
            .is_some_and(|c| !matches!(c, b' ' | b'\r' | b'\n' | b'\t' | b',' | b']' | b'}'))
        {
            self.position += 1;
        }
        let value: &serde_json::value::RawValue =
            serde_json::from_slice(&self.bytes[start..self.position])
                .map_err(|e| invalid(e.to_string()))?;
        Ok(value.get())
    }

    fn float(&mut self) -> Result<f32> {
        let token = self.token()?;
        if !token
            .as_bytes()
            .first()
            .is_some_and(|c| c.is_ascii_digit() || *c == b'-')
        {
            return Err(invalid("expected numeric Float"));
        }
        let value = token.parse::<f32>().map_err(|_| invalid("invalid Float"))?;
        if !value.is_finite() {
            return Err(invalid("Float is not finite"));
        }
        let mantissa = token.split(['e', 'E']).next().unwrap_or(token);
        let exact_zero = mantissa.bytes().all(|ch| matches!(ch, b'-' | b'0' | b'.'));
        if exact_zero {
            return Ok(0.0);
        }
        if value.to_bits() == 0x8000_0000 {
            return Err(Error::Unsupported(
                "negative decimal underflow produces negative zero that the SDK JSON roundtrip cannot preserve".to_string(),
            ));
        }
        Ok(value)
    }

    fn integer(&mut self) -> Result<i32> {
        let token = self.token()?;
        f206(token)
    }

    fn f055(&mut self) -> Result<bool> {
        match self.token()? {
            "true" => Ok(true),
            "false" => Ok(false),
            _ => Err(invalid("expected Boolean")),
        }
    }

    fn array<T>(&mut self, read: impl Fn(&mut Self) -> Result<T>) -> Result<Vec<T>> {
        self.node()?;
        self.expect(b'[')?;
        let mut values = Vec::new();
        while self.f342(b']', values.len())? {
            values
                .try_reserve(1)
                .map_err(|_| Error::Resource("collection allocation"))?;
            values.push(read(self)?);
        }
        Ok(values)
    }

    fn meta(&mut self) -> Result<Meta> {
        Meta::read(self)
    }
    fn post(&mut self) -> Result<Post> {
        Post::read(self)
    }
    array_reader!(settings => Setting, dictionary => Dictionary, cubism => Cubism, audio => Audio, mappings => Mapping, targets => Target);
}

pub(crate) fn f206(token: &str) -> Result<i32> {
    let error = || invalid("expected an exact i32");
    let negative = token.starts_with('-');
    let unsigned = token.strip_prefix('-').unwrap_or(token);
    let (mantissa, exponent) = unsigned
        .split_once(['e', 'E'])
        .map_or(Ok((unsigned, 0i64)), |(m, e)| {
            e.parse::<i64>().map(|e| (m, e)).map_err(|_| error())
        })?;
    let fractional = mantissa.split_once('.').map_or(0, |(_, f)| f.len());
    let mut magnitude = 0i64;
    let mut digits = 0i64;
    let mut trailing = 0i64;
    for ch in mantissa.bytes().filter(|ch| *ch != b'.') {
        if !ch.is_ascii_digit() {
            return Err(error());
        }
        if ch == b'0' {
            trailing += 1;
        } else {
            for _ in 0..trailing {
                magnitude = magnitude.checked_mul(10).ok_or_else(error)?;
            }
            magnitude = magnitude
                .checked_mul(10)
                .and_then(|n| n.checked_add(i64::from(ch - b'0')))
                .ok_or_else(error)?;
            trailing = 0;
        }
        digits += 1;
    }
    if digits == 0 {
        return Err(error());
    }
    if magnitude == 0 {
        return Ok(0);
    }
    let scale = exponent
        .checked_sub(i64::try_from(fractional).map_err(|_| error())?)
        .and_then(|e| e.checked_add(trailing))
        .ok_or_else(error)?;
    if !(0..=10).contains(&scale) {
        return Err(error());
    }
    magnitude = magnitude
        .checked_mul(10i64.pow(scale as u32))
        .ok_or_else(error)?;
    i32::try_from(if negative { -magnitude } else { magnitude }).map_err(|_| error())
}
