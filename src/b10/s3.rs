use crate::*;

pub(crate) fn f258(
    proj: &T147,
    output: Option<&Path>,
    synthetic_psd: T228,
    synthetic_psd_grouping: SyntheticPsdGroupingCliMode,
    parameter_defaults: ParameterDefaultsMode,
    motion_restore: T104<'_>,
) -> Result<(), m0::T014> {
    println!(
        "{} Generating synthetic PSD sidecars for {}",
        format!("[{}]", proj.name).cyan(),
        proj.moc3_path.display()
    );

    let moc = f479(&proj.moc3_path, m3::T076::read)?;
    let T148 {
        textures,
        out_dir,
        out_dir_editor_visible,
        physics_json,
        display_info_json,
        parameter_default_overrides,
    } = f324(
        proj,
        &moc,
        T240::V005,
        output,
        parameter_defaults,
        motion_restore,
        None,
        None,
    )?;

    let convert_options = f057(
        proj,
        &textures,
        parameter_default_overrides,
        Some(synthetic_psd),
        synthetic_psd_grouping,
        false,
        false,
        &out_dir_editor_visible,
    );
    let conv_output = m6::f623(
        &m3::T078::f253(moc),
        &textures,
        proj.model3_json.as_ref(),
        physics_json.as_ref(),
        display_info_json.as_ref(),
        &convert_options,
    )
    .map_err(|err| m0::T014::Io(std::io::Error::other(err)))?;

    let psd_sidecar_count = f723(&out_dir, conv_output.psd_sidecar_entries)?;
    if psd_sidecar_count > 0 {
        println!(
            "{} Written {} synthetic PSD sidecar(s) under {}",
            format!("[{}]", proj.name).cyan(),
            psd_sidecar_count.to_string().bold(),
            out_dir.display().to_string().green(),
        );
    }

    Ok(())
}

pub(crate) fn f175(inputs: &[PathBuf]) -> Result<Vec<T147>, m0::T014> {
    let mut projects = Vec::new();
    let mut seen = HashSet::new();

    for input in inputs {
        let input = input.canonicalize().unwrap_or_else(|_| input.to_path_buf());

        if input.is_dir() {
            let mut ordered = Vec::new();
            let mut bare = Vec::new();
            f172(&input, &mut ordered, &mut bare, &mut seen)?;
            for (slot, path) in bare {
                ordered[slot] = f439(&path, &mut seen)?;
            }
            projects.extend(ordered.into_iter().flatten());
        } else if let Some(ext) = input.extension().and_then(|e| e.to_str()) {
            match ext {
                _ if f592(&input.to_string_lossy(), ".model3.json").is_some() => {
                    if let Some(p) = f441(&input, &mut seen)? {
                        projects.push(p);
                    }
                }
                ext if ext.eq_ignore_ascii_case("moc3") => {
                    if let Some(p) = f439(&input, &mut seen)? {
                        projects.push(p);
                    }
                }
                _ => log::warn!("Skipping unsupported file: {}", input.display()),
            }
        }
    }

    Ok(projects)
}

pub(crate) fn f176(
    inputs: &[PathBuf],
    output_type: ConvertOutputType,
) -> Result<Vec<T147>, m0::T014> {
    match output_type.f177() {
        T023::Model => f175(inputs),
        T023::Motion => f173(inputs),
    }
}

pub(crate) fn f592<'a>(name: &'a str, suffix: &str) -> Option<&'a str> {
    let (stem, tail) = name.split_at_checked(name.len().checked_sub(suffix.len())?)?;
    tail.eq_ignore_ascii_case(suffix).then_some(stem)
}

pub(crate) fn f358(name: &str) -> Option<&str> {
    f592(name, ".motion3.json")
}

pub(crate) fn f173(inputs: &[PathBuf]) -> Result<Vec<T147>, m0::T014> {
    let mut projects = Vec::new();
    let mut seen_motions = HashSet::new();
    let mut model3_cache = T100::default();

    for input in inputs {
        let input = input.canonicalize().unwrap_or_else(|_| input.to_path_buf());

        if input.is_dir() {
            f174(&input, &mut projects, &mut seen_motions, &mut model3_cache)?;
        } else if input
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(f358)
            .is_some()
        {
            if let Some(project) = f442(&input, &mut seen_motions, &mut model3_cache)? {
                projects.push(project);
            }
        } else {
            log::warn!("Skipping unsupported CAN3 input: {}", input.display());
        }
    }

    f270(projects)
}

pub(crate) fn f105(path: &Path) -> Result<PathBuf, m0::T014> {
    match path.canonicalize() {
        Ok(path) => Ok(path),
        Err(_) => f317(path).map_err(m0::invalid_input),
    }
}

pub(crate) fn f106(project: &T147) -> Result<PathBuf, m0::T014> {
    f105(
        project
            .model3_json_path
            .as_deref()
            .unwrap_or(&project.moc3_path),
    )
}

pub(crate) fn f582(motions: Vec<T214>) -> Result<Vec<T214>, m0::T014> {
    let mut keyed = motions
        .into_iter()
        .map(|motion| {
            let canonical_path = f105(&motion.motion_path)?;
            let path_key = f019(&canonical_path).map_err(m0::invalid_input)?;
            let normalized_ref = motion.motion_ref.as_deref().and_then(f550);
            Ok((motion, normalized_ref, path_key, canonical_path))
        })
        .collect::<Result<Vec<_>, m0::T014>>()?;

    keyed.sort_by(|left, right| {
        let left_ref = left.1.as_deref();
        let right_ref = right.1.as_deref();
        match (left_ref, right_ref) {
            (Some(left_ref), Some(right_ref)) => left_ref
                .cmp(right_ref)
                .then_with(|| left.2.cmp(&right.2))
                .then_with(|| left.3.cmp(&right.3)),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => left.2.cmp(&right.2).then_with(|| left.3.cmp(&right.3)),
        }
    });

    let mut seen_sources = HashSet::new();
    Ok(keyed
        .into_iter()
        .filter_map(|(motion, _, _, canonical_path)| {
            seen_sources.insert(canonical_path).then_some(motion)
        })
        .collect())
}

pub(crate) fn f270(projects: Vec<T147>) -> Result<Vec<T147>, m0::T014> {
    let mut grouped = Vec::<T147>::new();
    let mut group_indices = HashMap::<PathBuf, usize>::new();

    for mut project in projects {
        let identity = f106(&project)?;
        if let Some(index) = group_indices.get(&identity).copied() {
            grouped[index]
                .selected_motions
                .append(&mut project.selected_motions);
        } else {
            group_indices.insert(identity, grouped.len());
            grouped.push(project);
        }
    }

    for project in &mut grouped {
        project.selected_motions = f582(std::mem::take(&mut project.selected_motions))?;
    }

    Ok(grouped)
}

pub(crate) fn f174(
    dir: &Path,
    projects: &mut Vec<T147>,
    seen_motions: &mut HashSet<PathBuf>,
    model3_cache: &mut T100,
) -> Result<(), m0::T014> {
    let entries = fs::read_dir(dir).map_err(m0::T014::Io)?;
    for entry in entries {
        let entry = entry.map_err(m0::T014::Io)?;
        let path = entry.path();
        if path.is_dir() {
            f174(&path, projects, seen_motions, model3_cache)?;
        } else if path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(f358)
            .is_some()
            && let Some(project) = f442(&path, seen_motions, model3_cache)?
        {
            projects.push(project);
        }
    }

    Ok(())
}

pub(crate) fn f172(
    dir: &Path,
    projects: &mut Vec<Option<T147>>,
    bare: &mut Vec<(usize, PathBuf)>,
    seen: &mut HashSet<PathBuf>,
) -> Result<(), m0::T014> {
    let entries = fs::read_dir(dir).map_err(m0::T014::Io)?;
    let mut manifest_models = HashSet::new();

    let mut moc3_files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(m0::T014::Io)?;
        let path = entry.path();
        if path.is_dir() {
            f172(&path, projects, bare, seen)?;
        } else if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            let project = if f592(name, ".model3.json").is_some() {
                f441(&path, &mut manifest_models)?
            } else {
                if f592(name, ".moc3").is_some() {
                    moc3_files.push(path);
                }
                None
            };
            if let Some(p) = project
                && seen.insert(p.moc3_path.clone())
            {
                projects.push(Some(p));
            }
        }
    }

    if manifest_models.is_empty() {
        for path in moc3_files {
            bare.push((projects.len(), path));
            projects.push(None);
        }
    }

    Ok(())
}

pub(crate) fn f550(raw: &str) -> Option<String> {
    if raw.trim().is_empty() {
        return None;
    }

    let mut parts = Vec::new();
    for component in Path::new(raw).components() {
        match component {
            Component::Normal(part) => parts.push(part.to_str()?.to_string()),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }

    (!parts.is_empty()).then(|| parts.join("/"))
}

pub(crate) fn f699(model3_path: &Path, label: &str, raw: &str) {
    log::warn!(
        "{}: skipped unsafe {} reference: {}",
        model3_path.display(),
        label,
        raw
    );
}

pub(crate) fn f441(
    json_path: &Path,
    seen: &mut HashSet<PathBuf>,
) -> Result<Option<T147>, m0::T014> {
    f321(json_path, None, seen)
}

pub(crate) fn f321(
    json_path: &Path,
    selected_moc: Option<&Path>,
    seen: &mut HashSet<PathBuf>,
) -> Result<Option<T147>, m0::T014> {
    let path = json_path
        .canonicalize()
        .unwrap_or_else(|_| json_path.to_path_buf());
    let source = T132::read(&path).map_err(m0::T014::Io)?;
    f440(path, selected_moc, seen, source)
}

#[derive(Clone)]
pub(crate) struct T132 {
    pub(crate) json: serde_json::Value,
    pub(crate) zero_fade_occurrences: HashMap<(String, usize), bool>,
}

impl T132 {
    pub(crate) fn read(path: &Path) -> std::io::Result<Self> {
        let text = fs::read_to_string(path)?;
        Ok(Self {
            json: serde_json::from_str(&text).map_err(|e| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("bad model3.json at {}: {e}", path.display()),
                )
            })?,
            zero_fade_occurrences: b6::model3_motion_zero_fade_occurrences(&text),
        })
    }
}

pub(crate) fn f440(
    json_path: PathBuf,
    selected_moc: Option<&Path>,
    seen: &mut HashSet<PathBuf>,
    source: T132,
) -> Result<Option<T147>, m0::T014> {
    let dir = json_path.parent().unwrap();
    let v = source.json;

    let refs = match v.get("FileReferences") {
        Some(r) => r,
        None => {
            log::warn!("{}: no FileReferences", json_path.display());
            return Ok(None);
        }
    };

    let moc_rel = match refs.get("Moc").and_then(|m| m.as_str()) {
        Some(m) => match f550(m) {
            Some(rel) => rel,
            None => {
                f699(&json_path, "Moc", m);
                return Ok(None);
            }
        },
        None => {
            log::warn!("{}: no Moc reference", json_path.display());
            return Ok(None);
        }
    };

    let moc3_path = dir.join(&moc_rel);
    let moc3_abs = moc3_path
        .canonicalize()
        .unwrap_or_else(|_| moc3_path.clone());

    if !moc3_abs.is_file() {
        log::warn!(
            "{}: MOC3 reference is not a file: {}",
            json_path.display(),
            moc3_path.display()
        );
        return Ok(None);
    }

    if let Some(selected) = selected_moc
        && selected != moc3_abs
    {
        log::warn!(
            "{} references a different MOC3 ({}); skipping selected {}",
            json_path.display(),
            moc3_abs.display(),
            selected.display()
        );
        return Ok(None);
    }
    if !seen.insert(moc3_abs.clone()) {
        return Ok(None);
    }

    let name = moc3_abs.file_stem().unwrap().to_string_lossy().to_string();

    let mut extra_files = Vec::new();

    if let Some(textures) = refs.get("Textures").and_then(|t| t.as_array()) {
        for t in textures {
            if let Some(raw_rel) = t.as_str() {
                let Some(rel) = f550(raw_rel) else {
                    f699(&json_path, "Texture", raw_rel);
                    continue;
                };
                let abs = dir.join(&rel);
                if abs.exists() {
                    extra_files.push((rel, abs));
                }
            }
        }
    }

    for key in &["Physics", "Pose", "DisplayInfo", "UserData"] {
        if let Some(raw_rel) = refs.get(*key).and_then(|v| v.as_str()) {
            let Some(rel) = f550(raw_rel) else {
                f699(&json_path, key, raw_rel);
                continue;
            };
            let abs = dir.join(&rel);
            if *key == "UserData" && !b9::f296(dir, &abs) {
                log::warn!(
                    "{}: unavailable or outside project: UserData {rel}",
                    json_path.display()
                );
                continue;
            }
            if abs.is_file() {
                if *key == "Pose" {
                    let runtime_rel = format!("runtime/{}", rel);
                    extra_files.push((runtime_rel, abs));
                } else {
                    extra_files.push((rel, abs));
                }
            } else {
                log::warn!("{}: unavailable {key} file: {rel}", json_path.display());
            }
        }
    }

    if let Some(motions) = refs.get("Motions").and_then(|m| m.as_object()) {
        let mut motion_seen = HashSet::new();
        for (_group, entries) in motions {
            if let Some(arr) = entries.as_array() {
                for entry in arr {
                    if let Some(raw_rel) = entry.get("File").and_then(|f| f.as_str()) {
                        let Some(rel) = f550(raw_rel) else {
                            f699(&json_path, "Motion", raw_rel);
                            continue;
                        };
                        if motion_seen.insert(rel.clone()) {
                            let abs = dir.join(&rel);
                            if abs.exists() {
                                extra_files.push((rel, abs));
                            }
                        }
                    }
                }
            }
        }
    }

    if let Some(exprs) = refs.get("Expressions").and_then(|e| e.as_array()) {
        for entry in exprs {
            if let Some(raw_rel) = entry.get("File").and_then(|f| f.as_str()) {
                let Some(rel) = f550(raw_rel) else {
                    f699(&json_path, "Expression", raw_rel);
                    continue;
                };
                let abs = dir.join(&rel);
                if abs.is_file() {
                    let runtime_rel = format!("runtime/{}", rel);
                    extra_files.push((runtime_rel, abs));
                } else {
                    log::warn!(
                        "{}: unavailable Expression file: {rel}",
                        json_path.display()
                    );
                }
            }
        }
    }

    Ok(Some(T147 {
        name,
        moc3_path: moc3_abs,
        model3_json: Some(v),
        model3_motion_zero_fade_occurrences: source.zero_fade_occurrences,
        model3_json_path: Some(json_path),
        extra_files,
        selected_motions: Vec::new(),
    }))
}

pub(crate) fn f439(
    moc3_path: &Path,
    seen: &mut HashSet<PathBuf>,
) -> Result<Option<T147>, m0::T014> {
    let moc3_abs = moc3_path
        .canonicalize()
        .unwrap_or_else(|_| moc3_path.to_path_buf());

    if !moc3_abs.exists() {
        log::warn!("File not found: {}", moc3_abs.display());
        return Ok(None);
    }

    if seen.contains(&moc3_abs) {
        return Ok(None);
    }

    let stem = moc3_abs.file_stem().unwrap().to_string_lossy().to_string();
    let dir = moc3_abs.parent().unwrap();

    let model3_name = format!("{}.model3.json", stem);
    let model3_path = dir.join(&model3_name);
    if model3_path.exists() {
        return f321(&model3_path, Some(&moc3_abs), seen);
    }

    seen.insert(moc3_abs.clone());
    Ok(Some(T147 {
        name: stem,
        moc3_path: moc3_abs,
        model3_json: None,
        model3_motion_zero_fade_occurrences: HashMap::new(),
        model3_json_path: None,
        extra_files: Vec::new(),
        selected_motions: Vec::new(),
    }))
}

pub(crate) enum T103 {
    Model3(PathBuf),
    T076(PathBuf),
}

#[derive(Default)]
pub(crate) struct T100 {
    pub(crate) directories: HashMap<PathBuf, Vec<PathBuf>>,
    pub(crate) sources: HashMap<PathBuf, std::io::Result<T101>>,
}

pub(crate) struct T101 {
    pub(crate) source: T132,
    pub(crate) declared_motion_paths: HashSet<PathBuf>,
}

impl T100 {
    pub(crate) fn f171(&mut self, directory: &Path) -> &[PathBuf] {
        self.directories
            .entry(directory.to_path_buf())
            .or_insert_with(|| {
                let mut paths = Vec::new();
                if let Ok(entries) = fs::read_dir(directory) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path
                            .file_name()
                            .and_then(|name| name.to_str())
                            .is_some_and(|name| f592(name, ".model3.json").is_some())
                            && path.is_file()
                        {
                            paths.push(path.canonicalize().unwrap_or(path));
                        }
                    }
                }
                paths.sort();
                paths.dedup();
                paths
            })
    }

    pub(crate) fn index(&mut self, path: &Path) -> Result<&T101, &std::io::Error> {
        self.sources
            .entry(path.to_path_buf())
            .or_insert_with(|| {
                let source = T132::read(path)?;
                let declared_motion_paths = f426(&source.json)
                    .sources
                    .into_iter()
                    .filter_map(|reference| {
                        path.parent()?
                            .join(reference.motion_ref)
                            .canonicalize()
                            .ok()
                    })
                    .collect();
                Ok(T101 {
                    source,
                    declared_motion_paths,
                })
            })
            .as_ref()
    }

    pub(crate) fn owners(&mut self, motion_path: &Path) -> Vec<PathBuf> {
        let mut owners = Vec::new();
        for root in f365(motion_path) {
            let manifests = self.f171(&root).to_vec();
            for path in manifests {
                if owners.contains(&path) {
                    continue;
                }
                if self
                    .index(&path)
                    .is_ok_and(|index| index.declared_motion_paths.contains(motion_path))
                {
                    owners.push(path);
                }
            }
        }
        owners
    }
}

pub(crate) fn f442(
    motion_path: &Path,
    seen_motions: &mut HashSet<PathBuf>,
    model3_cache: &mut T100,
) -> Result<Option<T147>, m0::T014> {
    let motion_abs = motion_path
        .canonicalize()
        .unwrap_or_else(|_| motion_path.to_path_buf());

    if !motion_abs.exists() {
        log::warn!("Motion file not found: {}", motion_abs.display());
        return Ok(None);
    }

    if !seen_motions.insert(motion_abs.clone()) {
        return Ok(None);
    }

    let owners = model3_cache.owners(&motion_abs);
    let project_path = match owners.as_slice() {
        [path] => T103::Model3(path.clone()),
        [] => {
            let Some(path) = f229(&motion_abs) else {
                log::warn!(
                    "{}: no nearby .model3.json or .moc3 model found for CAN3 generation",
                    motion_abs.display()
                );
                return Ok(None);
            };
            path
        }
        _ => {
            log::warn!(
                "{}: multiple model3 manifests declare this motion: {}",
                motion_abs.display(),
                owners
                    .iter()
                    .map(|path| path.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            return Ok(None);
        }
    };

    let mut seen_models = HashSet::new();
    let mut project = match project_path {
        T103::Model3(path) => {
            let path = path.canonicalize().unwrap_or(path);
            let source = model3_cache
                .index(&path)
                .map_err(|err| m0::T014::Io(std::io::Error::new(err.kind(), err.to_string())))?
                .source
                .clone();
            f440(path, None, &mut seen_models, source)?
        }
        T103::T076(path) => f439(&path, &mut seen_models)?,
    };

    if let Some(project) = project.as_mut() {
        project.selected_motions.push(T214 {
            motion_ref: f280(project, &motion_abs),
            motion_path: motion_abs,
        });
    }

    Ok(project)
}

pub(crate) fn f229(motion_path: &Path) -> Option<T103> {
    for root in f365(motion_path) {
        if let Some(path) = f228(&root) {
            return Some(T103::Model3(path));
        }
        if let Some(path) = f227(&root) {
            return Some(T103::T076(path));
        }
    }
    None
}

pub(crate) fn f365(motion_path: &Path) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let Some(parent) = motion_path.parent() else {
        return roots;
    };

    if parent
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.eq_ignore_ascii_case("motions"))
        && let Some(model_root) = parent.parent()
    {
        f459(&mut roots, model_root.to_path_buf());
    }

    f459(&mut roots, parent.to_path_buf());
    let mut ancestor = parent.parent();
    let mut depth = 0usize;
    while let Some(path) = ancestor {
        f459(&mut roots, path.to_path_buf());
        depth += 1;
        if depth >= 4 {
            break;
        }
        ancestor = path.parent();
    }

    roots
}

pub(crate) fn f459(paths: &mut Vec<PathBuf>, path: PathBuf) {
    if !paths.iter().any(|existing| existing == &path) {
        paths.push(path);
    }
}

pub(crate) fn f228(root: &Path) -> Option<PathBuf> {
    f231(root, ".model3.json")
}

pub(crate) fn f227(root: &Path) -> Option<PathBuf> {
    f231(root, ".moc3")
}

pub(crate) fn f231(root: &Path, suffix: &str) -> Option<PathBuf> {
    let mut matches = Vec::new();
    f131(root, suffix, &mut matches);
    matches.sort();

    if let Some(root_name) = root.file_name().and_then(|name| name.to_str()) {
        let expected = format!("{root_name}{suffix}");
        if let Some(path) = matches.iter().find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.eq_ignore_ascii_case(&expected))
        }) {
            return Some(path.clone());
        }
    }

    matches.into_iter().next()
}

pub(crate) fn f131(dir: &Path, suffix: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            f131(&path, suffix, out);
        } else if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| f592(name, suffix).is_some())
        {
            out.push(path);
        }
    }
}

pub(crate) fn f280(project: &T147, motion_path: &Path) -> Option<String> {
    let motion_abs = motion_path
        .canonicalize()
        .unwrap_or_else(|_| motion_path.to_path_buf());

    for (rel, path) in &project.extra_files {
        if f358(rel).is_none() {
            continue;
        }
        let extra_abs = path.canonicalize().unwrap_or_else(|_| path.clone());
        if extra_abs == motion_abs {
            return Some(rel.clone());
        }
    }

    f499(&project.moc3_path, &motion_abs)
}

pub(crate) fn f499(base_file: &Path, motion_abs: &Path) -> Option<String> {
    let rel = motion_abs.strip_prefix(base_file.parent()?).ok()?;
    f550(rel.to_string_lossy().as_ref())
}

pub(crate) fn f143(
    proj: &T147,
    output: Option<&Path>,
    synthetic_psd: Option<T228>,
    synthetic_psd_grouping: SyntheticPsdGroupingCliMode,
    embed_synthetic_layers: bool,
    embed_psd_bytes: bool,
    parameter_defaults: ParameterDefaultsMode,
    motion_restore: T104<'_>,
    output_type: ConvertOutputType,
    generate_can3: bool,
) -> Result<(), m0::T014> {
    if !generate_can3 {
        return f144(
            proj,
            output,
            synthetic_psd,
            synthetic_psd_grouping,
            embed_synthetic_layers,
            embed_psd_bytes,
            parameter_defaults,
            motion_restore,
            output_type,
            generate_can3,
        );
    }

    f145(
        proj,
        output,
        synthetic_psd,
        synthetic_psd_grouping,
        embed_synthetic_layers,
        embed_psd_bytes,
        parameter_defaults,
        motion_restore,
        output_type,
    )
}
