use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, Read};

use del2d::m1;

mod s0;
mod s1;
pub(crate) mod s2;
mod s3;

pub(crate) use s1::f206;

const K054: usize = 64 * 1024 * 1024;
const K056: usize = 262_144;
const K055: usize = 65_536;
const K059: usize = 1024 * 1024;
const K069: usize = 8 * 1024 * 1024;
const K053: usize = 64 * 1024 * 1024;

type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error("MotionSync source format: {0}")]
    Format(String),
    #[error("MotionSync family is not losslessly supported by Cubism 5.3: {0}")]
    Unsupported(String),
    #[error("MotionSync resource limit: {0}")]
    Resource(&'static str),
    #[error("MotionSync source I/O: {0}")]
    Io(#[from] io::Error),
}

fn invalid(message: impl Into<String>) -> Error {
    Error::Format(message.into())
}

pub(crate) fn f466(reader: impl Read) -> Result<Vec<u8>> {
    f485(reader, K054)
}

fn f485(reader: impl Read, limit: usize) -> Result<Vec<u8>> {
    let take = limit.checked_add(1).ok_or(Error::Resource("input size"))?;
    let mut reader = reader.take(u64::try_from(take).map_err(|_| Error::Resource("input size"))?);
    let mut bytes = Vec::new();
    let mut chunk = [0; 8192];
    loop {
        let count = reader.read(&mut chunk)?;
        if count == 0 {
            break;
        }
        if bytes
            .len()
            .checked_add(count)
            .ok_or(Error::Resource("input size"))?
            > limit
        {
            return Err(Error::Resource("input exceeds 64 MiB"));
        }
        bytes
            .try_reserve(count)
            .map_err(|_| Error::Resource("input allocation"))?;
        bytes.extend_from_slice(&chunk[..count]);
    }
    Ok(bytes)
}

#[derive(Debug)]
pub(crate) struct T242 {
    source: s1::Source,
}

impl T242 {
    pub(crate) fn parse(bytes: &[u8]) -> Result<Self> {
        let source = s1::parse(bytes)?;
        validate(&source)?;
        Ok(Self { source })
    }

    pub(crate) fn inject(&self, document: &mut m1::T036) -> Result<()> {
        s0::inject(&self.source, document)
    }
}

pub(crate) struct Source {
    pub(crate) relative_path: String,
    pub(crate) file: File,
    pub(crate) bytes: Vec<u8>,
    pub(crate) validated: T242,
}

pub(crate) fn validate_document(document: &m1::T036) -> Result<()> {
    s0::validate_document(document)
}

fn f629<'a>(values: impl IntoIterator<Item = &'a str>, kind: &str) -> Result<HashSet<&'a str>> {
    let mut set = HashSet::new();
    for value in values {
        set.try_reserve(1)
            .map_err(|_| Error::Resource("ID index allocation"))?;
        if value.is_empty() || !set.insert(value) {
            return Err(invalid(format!("empty or duplicate {kind}: {value:?}")));
        }
    }
    Ok(set)
}

fn validate(source: &s1::Source) -> Result<()> {
    if source.version != 1 {
        return Err(Error::Unsupported(format!("Version {}", source.version)));
    }
    if source.settings.is_empty()
        || source.meta.count < 0
        || source.meta.count as usize != source.settings.len()
    {
        return Err(invalid(
            "Settings must be nonempty and match Meta.SettingCount",
        ));
    }
    let ids = f629(source.settings.iter().map(|s| s.id.as_str()), "setting ID")?;
    for id in &ids {
        if id.len() >= 64
            || id.as_bytes()[0].is_ascii_digit()
            || !id
                .bytes()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == b'_' || ch == b'@')
        {
            return Err(invalid(format!("invalid Cubism setting ID: {id:?}")));
        }
    }
    f629(
        source.meta.dictionary.iter().map(|entry| entry.id.as_str()),
        "dictionary ID",
    )?;
    if source
        .meta
        .dictionary
        .iter()
        .any(|entry| !ids.contains(entry.id.as_str()))
    {
        return Err(invalid("Dictionary references a missing setting"));
    }
    for setting in &source.settings {
        f677(setting)?;
    }
    Ok(())
}

fn f677(setting: &s1::Setting) -> Result<()> {
    if setting.analysis.is_empty() {
        return Err(invalid("missing AnalysisType"));
    }
    let use_case = setting.use_case.as_deref().unwrap_or("Common");
    if setting.analysis != "CRI" || use_case != "Mouth" {
        return Err(Error::Unsupported(format!(
            "AnalysisType={}, UseCase={use_case}",
            setting.analysis
        )));
    }
    if setting.cubism.is_empty() {
        return Err(invalid("CubismParameters must not be empty"));
    }
    let cubism_ids = f629(
        setting.cubism.iter().map(|p| p.id.as_str()),
        "Cubism parameter ID",
    )?;
    let audio_ids = f629(setting.audio.iter().map(|p| p.id.as_str()), "audio ID")?;
    let cri = ["Silence", "A", "I", "U", "E", "O"];
    if audio_ids.len() != cri.len() || cri.iter().any(|id| !audio_ids.contains(id)) {
        return Err(invalid(
            "CRI audio parameters must contain Silence/A/I/U/E/O exactly once",
        ));
    }
    let rows = f629(setting.mappings.iter().map(|p| p.id.as_str()), "mapping ID")?;
    if rows != audio_ids {
        return Err(invalid("Mappings must cover all audio parameters"));
    }
    let mut ranges = HashMap::new();
    ranges
        .try_reserve(setting.cubism.len())
        .map_err(|_| Error::Resource("parameter index allocation"))?;
    for parameter in &setting.cubism {
        ranges.insert(parameter.id.as_str(), (parameter.min, parameter.max));
    }
    for p in &setting.cubism {
        if p.min > p.max {
            return Err(invalid("Cubism parameter Min exceeds Max"));
        }
    }
    for p in &setting.audio {
        if p.min > p.max || !(0.1..=10.0).contains(&p.scale) {
            return Err(invalid("invalid audio range or Scale"));
        }
    }
    for row in &setting.mappings {
        let kind = row.kind.as_deref().unwrap_or("Shape");
        if kind != "Shape" {
            return Err(Error::Unsupported(format!("mapping Type={kind}")));
        }
        let targets = f629(row.targets.iter().map(|t| t.id.as_str()), "target ID")?;
        if targets != cubism_ids {
            return Err(invalid(
                "each mapping must target every Cubism parameter exactly once",
            ));
        }
        for target in &row.targets {
            let (min, max) = ranges[target.id.as_str()];
            if !(min..=max).contains(&target.value) {
                return Err(invalid(format!(
                    "Shape target {} exceeds its configured range",
                    target.id
                )));
            }
        }
    }
    let post = &setting.post;
    if !(0.0..=1.0).contains(&post.blend)
        || !(1..=100).contains(&post.smoothing)
        || !(1.0..=120.0).contains(&post.sample_rate)
    {
        return Err(invalid("invalid PostProcessing range"));
    }
    Ok(())
}
