use super::{s3::*, *};
use crate::{T104, T147, T188, f532, f550, m0};
use std::path::{Path, PathBuf};

pub(crate) struct T145 {
    source: Source,
    source_path: PathBuf,
    inputs: T064,
    excluded_extras: HashSet<PathBuf>,
    admitted: Option<T000>,
}

pub(crate) fn load(
    project: &T147,
    motion_restore: T104<'_>,
) -> std::result::Result<Option<T145>, m0::T014> {
    let reference = project
        .model3_json
        .as_ref()
        .and_then(|json| json.get("FileReferences"))
        .and_then(|refs| refs.get("MotionSync"));
    let reference = match reference {
        None | Some(serde_json::Value::Null) => return Ok(None),
        Some(value) => value.as_str().ok_or_else(|| {
            m0::invalid_input("FileReferences.MotionSync must be a string or null")
        })?,
    };
    let relative_path = f550(reference)
        .ok_or_else(|| m0::invalid_input("unsafe FileReferences.MotionSync path"))?;
    let model_path = project
        .model3_json_path
        .as_ref()
        .ok_or_else(|| m0::invalid_input("MotionSync requires an associated model3 source path"))?;
    let source_path = model_path
        .parent()
        .ok_or_else(|| m0::invalid_input("model3 has no parent"))?
        .join(&relative_path);
    let mut source_input = f398(&source_path).map_err(m0::T014::Io)?;
    let source_identity = identity(&source_input.file).map_err(m0::T014::Io)?;
    let bytes = f466(&mut source_input.file).map_err(error)?;
    let validated = T242::parse(&bytes).map_err(error)?;
    let file = source_input.file.try_clone().map_err(m0::T014::Io)?;
    let mut inputs = T064::new();
    inputs.insert(source_input);
    inputs.f276(model_path).map_err(m0::T014::Io)?;
    inputs.f276(&project.moc3_path).map_err(m0::T014::Io)?;
    let mut excluded_extras = HashSet::new();
    for (_, path) in &project.extra_files {
        let input = f398(path).map_err(m0::T014::Io)?;
        if identity(&input.file).map_err(m0::T014::Io)? == source_identity {
            excluded_extras.insert(path.clone());
        }
        inputs.insert(input);
    }
    for selection in &project.selected_motions {
        inputs.f276(&selection.motion_path).map_err(m0::T014::Io)?;
    }
    if let Some(textures) = project
        .model3_json
        .as_ref()
        .and_then(|json| json.get("FileReferences"))
        .and_then(|refs| refs.get("Textures"))
        .and_then(serde_json::Value::as_array)
    {
        for relative in textures
            .iter()
            .filter_map(serde_json::Value::as_str)
            .filter_map(f550)
        {
            if project
                .extra_files
                .iter()
                .any(|(path, _)| path == &relative)
            {
                continue;
            }
            let fallback = project
                .moc3_path
                .parent()
                .unwrap_or(Path::new("."))
                .join(relative);
            if fallback.exists() {
                inputs.f276(&fallback).map_err(m0::T014::Io)?;
            }
        }
    }
    if let Some(path) = crate::f509(project, motion_restore) {
        inputs.f276(&path).map_err(m0::T014::Io)?;
    }
    Ok(Some(T145 {
        source: Source {
            relative_path,
            file,
            bytes,
            validated,
        },
        source_path,
        inputs,
        excluded_extras,
        admitted: None,
    }))
}

pub(crate) fn error(error: Error) -> m0::T014 {
    m0::invalid_input(error.to_string())
}

impl T145 {
    pub(crate) fn inject(&self, document: &mut m1::T036) -> std::result::Result<(), m0::T014> {
        self.source.validated.inject(document).map_err(error)
    }

    pub(crate) fn f208(&self, path: &Path) -> bool {
        self.excluded_extras.contains(path)
    }

    pub(crate) fn no_op(&self, path: &Path) -> bool {
        self.admitted
            .as_ref()
            .is_some_and(|admitted| admitted.f295(path))
    }

    pub(crate) fn admit(
        &mut self,
        out_dir: &Path,
        products: &[PathBuf],
        extras: &[(String, PathBuf)],
    ) -> std::result::Result<(), m0::T014> {
        let mut outputs: Vec<_> = products
            .iter()
            .map(|path| Output {
                path: path.clone(),
                passthrough: None,
            })
            .collect();
        for (relative, source) in extras {
            if self.f208(source) {
                continue;
            }
            let relative =
                f550(relative).ok_or_else(|| m0::invalid_input("unsafe sidecar path"))?;
            outputs.push(Output {
                path: out_dir.join(relative),
                passthrough: Some(source),
            });
        }
        outputs.push(Output {
            path: out_dir.join(&self.source.relative_path),
            passthrough: Some(&self.source_path),
        });
        self.admitted = Some(self.inputs.admit(&outputs).map_err(m0::T014::Io)?);
        Ok(())
    }

    pub(crate) fn f455(&self, out_dir: &Path) -> std::result::Result<(), m0::T014> {
        let destination = out_dir.join(&self.source.relative_path);
        if self.admitted.is_none() {
            return Err(m0::invalid_input("MotionSync publication was not admitted"));
        }
        identity(&self.source.file).map_err(m0::T014::Io)?;
        if !self.no_op(&destination) {
            crate::b0::f030(&destination, &self.source.bytes).map_err(m0::T014::Io)?;
        }
        Ok(())
    }

    pub(crate) fn f450(
        &self,
        project: &T147,
        out_dir: &Path,
    ) -> std::result::Result<usize, m0::T014> {
        let mut copied = 0;
        for (relative, path) in &project.extra_files {
            if self.f208(path) {
                continue;
            }
            let destination = out_dir.join(relative);
            if !self.no_op(&destination) {
                crate::b0::f029(path, &destination).map_err(m0::T014::Io)?;
            }
            copied += 1;
        }
        self.f455(out_dir)?;
        Ok(copied + 1)
    }
}

pub(crate) fn f006(plan: &mut T188) -> std::result::Result<(), m0::T014> {
    let Some(prepared) = &mut plan.motion_sync else {
        return Ok(());
    };
    let mut products = vec![
        f532(&plan.out_dir, &plan.cmo3_relative_path),
        f532(&plan.out_dir, &plan.manifest_relative_path),
    ];
    products.extend(
        plan.psd_sidecars
            .iter()
            .map(|sidecar| f532(&plan.out_dir, &sidecar.relative_path)),
    );
    products.extend(
        plan.can3_artifacts
            .iter()
            .map(|artifact| f532(&plan.out_dir, &artifact.relative_path)),
    );
    let extras: Vec<_> = plan
        .extra_files
        .iter()
        .map(|extra| (extra.relative_path.clone(), extra.source.clone()))
        .collect();
    prepared.admit(&plan.out_dir, &products, &extras)
}
