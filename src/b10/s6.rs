use crate::*;

pub(crate) fn f126(
    inputs: &[PathBuf],
    output_type: ConvertOutputType,
    output: Option<&Path>,
    synthetic_psd: Option<T228>,
    synthetic_psd_grouping: SyntheticPsdGroupingCliMode,
    embed_synthetic_layers: bool,
    embed_psd_bytes: bool,
    parameter_defaults: ParameterDefaultsMode,
    motion_restore: T104<'_>,
    generate_can3: bool,
) -> Result<(), m0::T014> {
    let projects = f176(inputs, output_type)?;
    if projects.is_empty() {
        match output_type.f177() {
            T023::Model => {
                log::error!("No .moc3 or .model3.json files found in inputs")
            }
            T023::Motion => log::error!(
                "No .motion3.json files with resolvable .moc3 or .model3.json models found in inputs"
            ),
        }
        return Err(m0::T014::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "no convertible files found",
        )));
    }

    f142(
        &projects,
        output,
        synthetic_psd,
        synthetic_psd_grouping,
        embed_synthetic_layers,
        embed_psd_bytes,
        parameter_defaults,
        motion_restore,
        output_type,
        generate_can3,
    )
}

pub(crate) fn f142(
    projects: &[T147],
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
    f433(projects, output)?;

    println!(
        "Found {} project(s) to convert\n",
        projects.len().to_string().bold()
    );

    let mut ok = 0usize;
    let mut fail = 0usize;

    for proj in projects {
        match f143(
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
        ) {
            Ok(()) => ok += 1,
            Err(e) => {
                log::error!("[{}] {}", proj.name, e);
                fail += 1;
            }
        }
    }

    f437(ok, fail);
    f036(ok, fail)
}

pub(crate) fn f433(projects: &[T147], output: Option<&Path>) -> Result<(), m0::T014> {
    let mut owners = HashMap::<String, PathBuf>::new();

    for project in projects {
        let output_root = match output {
            Some(base) => base.join(&project.name),
            None => project
                .moc3_path
                .parent()
                .ok_or_else(|| {
                    m0::invalid_input(format!(
                        "project has no output parent: {}",
                        project.moc3_path.display()
                    ))
                })?
                .to_path_buf(),
        };
        let output_key = f019(&output_root).map_err(m0::invalid_input)?;
        let identity = f106(project)?;

        if let Some(owner_identity) = owners.get(&output_key) {
            if owner_identity != &identity {
                return Err(m0::invalid_input(format!(
                    "Live2D projects with distinct canonical identities share output root {}: {} and {}",
                    output_root.display(),
                    owner_identity.display(),
                    identity.display()
                )));
            }
        } else {
            owners.insert(output_key, identity);
        }
    }

    Ok(())
}

pub(crate) fn f127(
    inputs: &[PathBuf],
    output: Option<&Path>,
    synthetic_psd: T228,
    synthetic_psd_grouping: SyntheticPsdGroupingCliMode,
    parameter_defaults: ParameterDefaultsMode,
    motion_restore: T104<'_>,
) -> Result<(), m0::T014> {
    let projects = f175(inputs)?;
    if projects.is_empty() {
        log::error!("No .moc3 or .model3.json files found in inputs");
        return Err(m0::T014::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "no convertible files found",
        )));
    }

    println!(
        "Found {} project(s) for synthetic PSD generation\n",
        projects.len().to_string().bold()
    );
    let mut ok = 0usize;
    let mut fail = 0usize;
    for proj in &projects {
        match f258(
            proj,
            output,
            synthetic_psd,
            synthetic_psd_grouping,
            parameter_defaults,
            motion_restore,
        ) {
            Ok(()) => ok += 1,
            Err(e) => {
                log::error!("[{}] {}", proj.name, e);
                fail += 1;
            }
        }
    }
    f437(ok, fail);
    f036(ok, fail)
}

pub(crate) fn f437(ok: usize, fail: usize) {
    if fail == 0 {
        println!(
            "\n{}",
            format!("=== Done: {} ok, {} failed ===", ok, fail)
                .green()
                .bold()
        );
    } else {
        println!(
            "\n=== Done: {} ok, {} failed ===",
            ok.to_string().green().bold(),
            fail.to_string().red().bold()
        );
    }
}

pub(crate) fn f036(ok: usize, fail: usize) -> Result<(), m0::T014> {
    if ok == 0 && fail > 0 {
        return Err(m0::invalid_input(format!(
            "all {fail} project conversions failed"
        )));
    }
    Ok(())
}

pub(crate) struct T148 {
    pub(crate) textures: Vec<T239>,
    pub(crate) out_dir: PathBuf,
    pub(crate) out_dir_editor_visible: PathBuf,
    pub(crate) physics_json: Option<serde_json::Value>,
    pub(crate) display_info_json: Option<serde_json::Value>,
    pub(crate) parameter_default_overrides: HashMap<String, f32>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn f196(
    document: &m1::T036,
    file_entries: Vec<(String, Vec<u8>)>,
) -> Result<Vec<u8>, m0::T014> {
    b7::validate_document(document).map_err(b7::s2::error)?;
    m6::f637(document).map_err(|error| m0::T014::Io(std::io::Error::other(error)))?;
    b1::s1::f348(&m1::p3::write(document)?, &file_entries)
}

pub(crate) fn f708(
    path: &Path,
    document: &m1::T036,
    file_entries: Vec<(String, Vec<u8>)>,
) -> Result<usize, m0::T014> {
    let bytes = f196(document, file_entries)?;
    fs::write(path, &bytes).map_err(m0::T014::Io)?;
    Ok(bytes.len())
}

pub(crate) fn f145(
    proj: &T147,
    output: Option<&Path>,
    synthetic_psd: Option<T228>,
    synthetic_psd_grouping: SyntheticPsdGroupingCliMode,
    embed_synthetic_layers: bool,
    embed_psd_bytes: bool,
    parameter_defaults: ParameterDefaultsMode,
    motion_restore: T104<'_>,
    output_type: ConvertOutputType,
) -> Result<(), m0::T014> {
    println!(
        "{} Converting {}",
        format!("[{}]", proj.name).cyan(),
        proj.moc3_path.display()
    );

    let motion_sync = b7::s2::load(proj, motion_restore)?;
    let mut runtime_motion_documents = f435(proj, output_type, motion_restore)?;
    let source = f479(&proj.moc3_path, m3::T078::read)?;
    let T148 {
        textures,
        out_dir,
        out_dir_editor_visible,
        physics_json,
        display_info_json,
        parameter_default_overrides,
    } = f324(
        proj,
        source.model(),
        T240::f239(synthetic_psd, embed_synthetic_layers),
        output,
        parameter_defaults,
        motion_restore,
        Some(&runtime_motion_documents),
        motion_sync.as_ref(),
    )?;
    let model_effect_bindings = f538(proj.model3_json.as_ref(), source.model());
    let runtime_motion_extra_part_ids = f540(&runtime_motion_documents);
    let convert_options = f058(
        proj,
        &textures,
        parameter_default_overrides,
        synthetic_psd,
        synthetic_psd_grouping,
        embed_synthetic_layers,
        embed_psd_bytes,
        &out_dir_editor_visible,
        runtime_motion_extra_part_ids,
    );
    let conv_output = m6::f623(
        &source,
        &textures,
        proj.model3_json.as_ref(),
        physics_json.as_ref(),
        display_info_json.as_ref(),
        &convert_options,
    )
    .map_err(|error| m0::T014::Io(std::io::Error::other(error)))?;
    let m6::T217 {
        mut document,
        file_entries,
        psd_sidecar_entries,
        canvas_width,
        canvas_height,
    } = conv_output;
    if let Some(source) = &motion_sync {
        source.inject(&mut document)?;
    }
    b9::f513(proj, motion_sync.as_ref(), &mut document)?;
    let cmo3_bytes = f196(&document, file_entries)?;

    let default_parameter = f564(source.model());
    let parameter_display_name = default_parameter
        .as_ref()
        .and_then(|(_, id, _)| display_info_json.as_ref().and_then(|json| f329(json, id)));
    let T163 {
        mut manifest,
        artifacts,
        explicit_rejection,
    } = f427(
        proj,
        output_type,
        motion_restore,
        source.model(),
        display_info_json.as_ref(),
        &convert_options.extra_part_ids,
        &model_effect_bindings,
        default_parameter,
        parameter_display_name,
        &mut runtime_motion_documents,
    )?;
    let mut plan = T188 {
        out_dir,
        cmo3_relative_path: format!("{}.cmo3", proj.name),
        cmo3_bytes,
        manifest_relative_path: b5::f537().to_string(),
        psd_sidecars: f080(psd_sidecar_entries)?,
        extra_files: proj
            .extra_files
            .iter()
            .filter(|(_, path)| !motion_sync.as_ref().is_some_and(|source| source.f208(path)))
            .map(|(relative_path, source)| T137 {
                relative_path: relative_path.clone(),
                source: source.clone(),
            })
            .collect(),
        can3_artifacts: artifacts,
        motion_sync,
    };
    f434(&mut plan, &mut manifest)?;
    b7::s2::f006(&mut plan)?;
    let cmo3_path = f532(&plan.out_dir, &plan.cmo3_relative_path);
    let cmo3_link_path = f593(f317(&cmo3_path).map_err(m0::invalid_input)?);

    if let Some(diagnostic) = explicit_rejection {
        f490(&mut manifest, &plan.can3_artifacts, false);
        let original = f361(diagnostic);
        if let Err(secondary) = f452(&plan, &manifest) {
            log::warn!(
                "runtime motion conversion failed with {original}; failed to publish in-progress manifest: {secondary}"
            );
        }
        f038(&plan, &manifest, &original);
        return Err(original);
    }

    if let Err(original) = f085(
        &mut plan,
        &mut manifest,
        &cmo3_link_path,
        &b4::T083::f255(&document, proj.model3_json.as_ref())?,
        canvas_width,
        canvas_height,
    ) {
        if !matches!(output_type, ConvertOutputType::Can3) {
            match f452(&plan, &manifest) {
                Ok(()) => {
                    if let Err(secondary) = f453(&plan) {
                        f340(&mut manifest);
                        log::warn!(
                            "runtime CAN3 build failed with {original}; failed to publish model files: {secondary}"
                        );
                    }
                }
                Err(secondary) => {
                    log::warn!(
                        "runtime CAN3 build failed with {original}; model files were not published because the in-progress manifest failed: {secondary}"
                    );
                }
            }
        }
        f490(&mut manifest, &plan.can3_artifacts, false);
        f038(&plan, &manifest, &original);
        return Err(original);
    }

    let archive_size = plan.cmo3_bytes.len();
    let (psd_count, extra_count, can3_count) = f232(&plan, &mut manifest)?;
    println!(
        "{} Written: {} ({} bytes)",
        format!("[{}]", proj.name).cyan(),
        cmo3_path.display().to_string().green(),
        archive_size.to_string().bold()
    );
    if psd_count > 0 {
        println!(
            "{} Written {} synthetic PSD sidecar(s)",
            format!("[{}]", proj.name).cyan(),
            psd_count.to_string().bold()
        );
    }
    if extra_count > 0 {
        println!(
            "{} Copied {} project files",
            format!("[{}]", proj.name).cyan(),
            extra_count
        );
    }
    if can3_count == 0 {
        log::warn!(
            "{}: no runtime motion CAN3 artifact was generated",
            proj.name
        );
    }
    Ok(())
}

pub(crate) fn f144(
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
    println!(
        "{} Converting {}",
        format!("[{}]", proj.name).cyan(),
        proj.moc3_path.display()
    );

    let mut motion_sync = b7::s2::load(proj, motion_restore)?;
    let mut prepared_products: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    let source = f479(&proj.moc3_path, m3::T078::read)?;
    let T148 {
        textures,
        out_dir,
        out_dir_editor_visible,
        physics_json,
        display_info_json,
        parameter_default_overrides,
    } = f324(
        proj,
        source.model(),
        T240::f239(synthetic_psd, embed_synthetic_layers),
        output,
        parameter_defaults,
        motion_restore,
        None,
        motion_sync.as_ref(),
    )?;
    let model_effect_bindings = f538(proj.model3_json.as_ref(), source.model());
    if motion_sync.is_none() {
        fs::create_dir_all(&out_dir).map_err(m0::T014::Io)?;
    }
    let convert_options = f057(
        proj,
        &textures,
        parameter_default_overrides,
        synthetic_psd,
        synthetic_psd_grouping,
        embed_synthetic_layers,
        embed_psd_bytes,
        &out_dir_editor_visible,
    );

    let conv_output = m6::f623(
        &source,
        &textures,
        proj.model3_json.as_ref(),
        physics_json.as_ref(),
        display_info_json.as_ref(),
        &convert_options,
    )
    .map_err(|err| m0::T014::Io(std::io::Error::other(err)))?;
    let m6::T217 {
        mut document,
        file_entries,
        psd_sidecar_entries,
        canvas_width: can3_canvas_width,
        canvas_height: can3_canvas_height,
    } = conv_output;
    if let Some(source) = &motion_sync {
        source.inject(&mut document)?;
    }
    b9::f513(proj, motion_sync.as_ref(), &mut document)?;
    let cmo3_name = format!("{}.cmo3", proj.name);
    let cmo3_path = out_dir.join(&cmo3_name);
    let archive_size = if motion_sync.is_some() {
        let bytes = f196(&document, file_entries)?;
        let len = bytes.len();
        prepared_products.push((cmo3_path.clone(), bytes));
        len
    } else {
        f708(&cmo3_path, &document, file_entries)?
    };
    if motion_sync.is_none() {
        println!(
            "{} Written: {} ({} bytes)",
            format!("[{}]", proj.name).cyan(),
            cmo3_path.display().to_string().green(),
            archive_size.to_string().bold()
        );
    }

    let psd_sidecar_count = if motion_sync.is_some() {
        let sidecars = f080(psd_sidecar_entries)?;
        let count = sidecars.len();
        for sidecar in sidecars {
            let target = f549(&out_dir, &sidecar.relative_path)
                .ok_or_else(|| m0::invalid_input("unsafe PSD sidecar path"))?;
            prepared_products.push((target, sidecar.bytes));
        }
        count
    } else {
        f723(&out_dir, psd_sidecar_entries)?
    };
    if psd_sidecar_count > 0 {
        println!(
            "{} Written {} synthetic PSD sidecar(s) under {}",
            format!("[{}]", proj.name).cyan(),
            psd_sidecar_count.to_string().bold(),
            out_dir.display().to_string().green(),
        );
    }

    if generate_can3 {
        let mut warned_motion_sources = HashSet::new();
        let mut warn_source = |path: &Path, outcome: &T090| {
            if log::log_enabled!(log::Level::Warn)
                && (outcome.duration_mismatch.is_some()
                    || !outcome.count_mismatches.is_empty()
                    || outcome
                        .data
                        .as_ref()
                        .is_some_and(|d| !d.user_data.is_empty()))
            {
                let source_key = f545(path).unwrap_or_else(|_| path.to_owned());
                if warned_motion_sources.insert(source_key) {
                    f697(path, outcome);
                }
            }
        };
        let bindings = b4::T083::f255(&document, proj.model3_json.as_ref())?;
        let can3_cmo3_path = f182(&cmo3_path);
        let default_parameter = f564(source.model());
        let can3_motion_file = f509(proj, motion_restore);

        let mut can3_motion_data = f194(K033, K032);
        let mut primary_runtime_motion_rejected = false;

        if let Some(motion_file) = can3_motion_file {
            match f474(
                &motion_file,
                source.model(),
                display_info_json.as_ref(),
                &convert_options.extra_part_ids,
                &model_effect_bindings,
            ) {
                Ok(outcome) if outcome.data.is_none() => {
                    let message = outcome.report.f498(&motion_file);
                    if matches!(output_type, ConvertOutputType::Can3) {
                        return Err(f361(message));
                    }
                    primary_runtime_motion_rejected = true;
                    log::warn!("{message}");
                }
                Ok(outcome) => {
                    warn_source(&motion_file, &outcome);
                    let motion_data = outcome
                        .data
                        .expect("accepted runtime motion outcome must expose data");
                    can3_motion_data = motion_data;
                }
                Err(error) => {
                    let message = error.to_string();
                    if matches!(output_type, ConvertOutputType::Can3) {
                        return Err(f361(message));
                    }
                    primary_runtime_motion_rejected = true;
                    log::warn!("{message}");
                }
            }
        }

        let parameter_display_name = default_parameter
            .as_ref()
            .and_then(|(_, id, _)| display_info_json.as_ref().and_then(|json| f329(json, id)));
        let can3_motion_data = f224(
            can3_motion_data,
            default_parameter,
            parameter_display_name,
            !matches!(output_type, ConvertOutputType::Can3) && !primary_runtime_motion_rejected,
        );

        if let Some(can3_motion_data) = can3_motion_data {
            let can3_fps = can3_motion_data.fps;
            let can3_duration_frames = can3_motion_data.duration_frames;
            let can3_path = if matches!(output_type, ConvertOutputType::Can3) {
                out_dir.join(
                    f566(proj).unwrap_or_else(|| PathBuf::from(format!("{}.can3", proj.name))),
                )
            } else {
                out_dir.join(format!("{}.can3", proj.name))
            };
            if motion_sync.is_none()
                && let Some(parent) = can3_path.parent()
            {
                fs::create_dir_all(parent).map_err(m0::T014::Io)?;
            }

            if motion_sync.is_some() {
                let metadata = can3_motion_data.metadata;
                let options = f259(
                    &can3_path,
                    &can3_cmo3_path,
                    can3_motion_data,
                    can3_fps,
                    can3_duration_frames,
                    can3_canvas_width,
                    can3_canvas_height,
                );
                prepared_products
                    .push((can3_path.clone(), b4::f067(options, metadata, &bindings)?));
            } else {
                f707(
                    &can3_path,
                    &can3_cmo3_path,
                    can3_motion_data,
                    can3_fps,
                    can3_duration_frames,
                    can3_canvas_width,
                    can3_canvas_height,
                    &bindings,
                )?;
            }
            println!(
                "{} Written: {}",
                format!("[{}]", proj.name).cyan(),
                can3_path.display().to_string().green(),
            );
        } else {
            log::warn!(
                "{}: skipped .can3 generation because no usable runtime curves or userData were recovered",
                proj.name
            );
        }

        if !matches!(output_type, ConvertOutputType::Can3)
            && let Some(model3_json) = proj.model3_json.as_ref()
        {
            let runtime_motion_targets = f428(proj, model3_json);
            let mut runtime_can3_scenes = Vec::new();
            let mut runtime_can3_content_count = 0usize;

            for target in runtime_motion_targets {
                match f474(
                    &target.motion_path,
                    source.model(),
                    display_info_json.as_ref(),
                    &convert_options.extra_part_ids,
                    &model_effect_bindings,
                ) {
                    Ok(outcome) => {
                        warn_source(&target.motion_path, &outcome);
                        match f362(target.scene_name, outcome) {
                            Ok(Some(scene)) => {
                                let content_count = scene.options.parameter_curves.len()
                                    + scene.options.part_opacity_curves.len()
                                    + usize::from(scene.options.model_opacity_curve.is_some())
                                    + usize::from(scene.options.model_eye_blink_curve.is_some())
                                    + usize::from(scene.options.model_lip_sync_curve.is_some())
                                    + scene.options.user_data.len();
                                runtime_can3_content_count += content_count;
                                runtime_can3_scenes.push(scene);
                            }
                            Ok(None) => {
                                log::warn!(
                                    "{}: skipped runtime motion CAN3 for {} because no usable runtime curves or userData were recovered",
                                    proj.name,
                                    target.motion_ref
                                );
                            }
                            Err(report) => {
                                log::warn!("{}", report.f498(&target.motion_path));
                            }
                        }
                    }
                    Err(error) => {
                        log::warn!("{error}");
                    }
                }
            }

            if runtime_can3_scenes.is_empty() {
                log::warn!(
                    "{}: skipped aggregate runtime motion CAN3 because no usable runtime curves or userData were recovered",
                    proj.name
                );
            } else {
                let runtime_can3_path = out_dir.join(f530(proj));
                if motion_sync.is_none()
                    && let Some(parent) = runtime_can3_path.parent()
                {
                    fs::create_dir_all(parent).map_err(m0::T014::Io)?;
                }
                let scene_count = runtime_can3_scenes.len();
                if motion_sync.is_some() {
                    let bytes = f062(
                        &runtime_can3_path,
                        &can3_cmo3_path,
                        runtime_can3_scenes,
                        can3_canvas_width,
                        can3_canvas_height,
                        &bindings,
                        &[],
                    )?;
                    prepared_products.push((runtime_can3_path.clone(), bytes));
                } else {
                    f709(
                        &runtime_can3_path,
                        &can3_cmo3_path,
                        runtime_can3_scenes,
                        can3_canvas_width,
                        can3_canvas_height,
                        &bindings,
                    )?;
                }
                println!(
                    "{} Written aggregate runtime motion CAN3: {} ({} scene(s), {} content item(s))",
                    format!("[{}]", proj.name).cyan(),
                    runtime_can3_path.display().to_string().green(),
                    scene_count.to_string().bold(),
                    runtime_can3_content_count.to_string().bold(),
                );
            }
        }
    }

    let copied = if let Some(source) = &mut motion_sync {
        let paths: Vec<_> = prepared_products
            .iter()
            .map(|(path, _)| path.clone())
            .collect();
        source.admit(&out_dir, &paths, &proj.extra_files)?;
        for (path, bytes) in prepared_products {
            b0::f030(&path, &bytes).map_err(m0::T014::Io)?;
        }
        let copied = source.f450(proj, &out_dir)?;
        println!(
            "{} Written: {} ({} bytes)",
            format!("[{}]", proj.name).cyan(),
            cmo3_path.display().to_string().green(),
            archive_size
        );
        copied
    } else {
        f148(proj, &out_dir)?
    };

    if copied > 0 {
        println!(
            "{} Copied {} project files",
            format!("[{}]", proj.name).cyan(),
            copied
        );
    }

    Ok(())
}

pub(crate) fn f479<T>(
    path: &Path,
    decode: impl FnOnce(&mut Cursor<Vec<u8>>) -> Result<T, m3::T077>,
) -> Result<T, m0::T014> {
    let data = fs::read(path).map_err(m0::T014::Io)?;
    decode(&mut Cursor::new(data))
        .map_err(|e| m0::T014::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, e)))
}

pub(crate) fn f438<'a>(
    proj: &'a T147,
    role: &str,
    legacy_suffix: Option<&str>,
    motion_sync: Option<&b7::s2::T145>,
) -> Option<&'a Path> {
    let mut files = proj
        .extra_files
        .iter()
        .filter(|(_, path)| !motion_sync.is_some_and(|source| source.f208(path)));
    let (_, path) = if let Some(model3) = &proj.model3_json {
        let rel = f550(model3.get("FileReferences")?.get(role)?.as_str()?)?;
        let source = proj.model3_json_path.as_ref()?.parent()?.join(&rel);
        files.find(|(name, path)| *name == rel && *path == source)
    } else {
        let suffix = legacy_suffix?;
        files.find(|(name, _)| name.ends_with(suffix))
    }?;
    Some(path)
}

pub(crate) fn f324(
    proj: &T147,
    moc: &m3::T076,
    texture_use: T240,
    output: Option<&Path>,
    parameter_defaults: ParameterDefaultsMode,
    motion_restore: T104<'_>,
    runtime_motion_documents: Option<&T173>,
    motion_sync: Option<&b7::s2::T145>,
) -> Result<T148, m0::T014> {
    println!(
        "{} {} parts, {} deformers, {} art meshes, {} params",
        format!("[{}]", proj.name).cyan(),
        moc.counts.parts().to_string().bold(),
        moc.counts.deformers().to_string().bold(),
        moc.counts.art_meshes().to_string().bold(),
        moc.counts.parameters().to_string().bold()
    );

    let textures = f326(proj, texture_use)?;
    if !textures.is_empty() {
        println!(
            "{} Loaded {} texture(s)",
            format!("[{}]", proj.name).cyan(),
            textures.len().to_string().bold()
        );
    }

    let out_dir = if let Some(dir) = output {
        dir.join(&proj.name)
    } else {
        proj.moc3_path.parent().unwrap().to_path_buf()
    };
    let out_dir_editor_visible = f182(&out_dir);

    let physics_path = f438(proj, "Physics", Some(".physics3.json"), motion_sync);
    let physics_json: Option<serde_json::Value> =
        physics_path.and_then(|path| match fs::read_to_string(path) {
            Ok(text) => match b8::normalized(&text) {
                Ok(val) => {
                    println!("{} Loaded physics3.json", format!("[{}]", proj.name).cyan());
                    Some(val)
                }
                Err(e) => {
                    log::warn!("Failed to decode editable physics3.json: {}", e);
                    None
                }
            },
            Err(e) => {
                log::warn!("Failed to read physics3.json: {}", e);
                None
            }
        });

    let display_path = f438(proj, "DisplayInfo", Some(".cdi3.json"), motion_sync);
    let display_info_json: Option<serde_json::Value> =
        display_path.and_then(|path| match fs::read_to_string(path) {
            Ok(text) => match serde_json::from_str(&text) {
                Ok(val) => {
                    println!("{} Loaded display info", format!("[{}]", proj.name).cyan());
                    Some(val)
                }
                Err(e) => {
                    log::warn!("Failed to parse display info JSON: {}", e);
                    None
                }
            },
            Err(e) => {
                log::warn!("Failed to read display info JSON: {}", e);
                None
            }
        });

    let parameter_default_overrides = match parameter_defaults {
        ParameterDefaultsMode::Moc => HashMap::new(),
        ParameterDefaultsMode::Idle0 => match runtime_motion_documents {
            Some(documents) => f323(proj, motion_restore, documents),
            None => f322(proj, motion_restore),
        },
    };
    if !parameter_default_overrides.is_empty() {
        println!(
            "{} Loaded {} motion parameter default override(s)",
            format!("[{}]", proj.name).cyan(),
            parameter_default_overrides.len().to_string().bold()
        );
    }

    Ok(T148 {
        textures,
        out_dir,
        out_dir_editor_visible,
        physics_json,
        display_info_json,
        parameter_default_overrides,
    })
}

pub(crate) fn f057(
    proj: &T147,
    textures: &[T239],
    parameter_default_overrides: HashMap<String, f32>,
    synthetic_psd: Option<T228>,
    synthetic_psd_grouping: SyntheticPsdGroupingCliMode,
    embed_synthetic_layers: bool,
    embed_psd_bytes: bool,
    out_dir_editor_visible: &Path,
) -> m6::T025 {
    let extra_part_ids = proj
        .model3_json
        .as_ref()
        .map(|model3_json| f325(proj, model3_json))
        .unwrap_or_default();
    f058(
        proj,
        textures,
        parameter_default_overrides,
        synthetic_psd,
        synthetic_psd_grouping,
        embed_synthetic_layers,
        embed_psd_bytes,
        out_dir_editor_visible,
        extra_part_ids,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn f058(
    proj: &T147,
    textures: &[T239],
    parameter_default_overrides: HashMap<String, f32>,
    synthetic_psd: Option<T228>,
    synthetic_psd_grouping: SyntheticPsdGroupingCliMode,
    embed_synthetic_layers: bool,
    embed_psd_bytes: bool,
    out_dir_editor_visible: &Path,
    extra_part_ids: HashSet<String>,
) -> m6::T025 {
    m6::T025 {
        parameter_default_overrides,
        extra_part_ids,
        embed_synthetic_layers,
        synthetic_psd: f092(
            synthetic_psd,
            synthetic_psd_grouping,
            &proj.name,
            textures,
            out_dir_editor_visible,
        ),
        embed_psd_bytes,
    }
}

pub(crate) fn f092(
    synthetic_psd: Option<T228>,
    synthetic_psd_grouping: SyntheticPsdGroupingCliMode,
    project_name: &str,
    textures: &[T239],
    out_dir_editor_visible: &Path,
) -> Option<m6::T235> {
    synthetic_psd.map(|mode| {
        let model_path = if matches!(mode, T228::SingleFile) {
            let sidecar_output_path = format!("{project_name}.psd");
            let editor_visible_path = out_dir_editor_visible
                .join(&sidecar_output_path)
                .to_string_lossy()
                .to_string();
            Some(m6::T238 {
                editor_visible_path,
                sidecar_output_path,
            })
        } else {
            None
        };
        let texture_paths = if matches!(mode, T228::PerTexture) {
            textures
                .iter()
                .enumerate()
                .map(|(texture_index, _)| {
                    let sidecar_output_path = format!("psd/texture_{texture_index:02}.psd");
                    let editor_visible_path = out_dir_editor_visible
                        .join(&sidecar_output_path)
                        .to_string_lossy()
                        .to_string();
                    m6::T238 {
                        editor_visible_path,
                        sidecar_output_path,
                    }
                })
                .collect()
        } else {
            Vec::new()
        };
        let mode = match mode {
            T228::SingleFile => m6::T233::SingleFile,
            T228::PerTexture => m6::T233::PerTexture,
        };
        m6::T235 {
            mode,
            grouping_mode: synthetic_psd_grouping.into(),
            model_path,
            texture_paths,
        }
    })
}

pub(crate) fn f723(
    out_dir: &Path,
    psd_sidecar_entries: Vec<impl Into<m6::T144>>,
) -> Result<usize, m0::T014> {
    f724(out_dir, psd_sidecar_entries, false)
}

pub(crate) fn f724(
    out_dir: &Path,
    psd_sidecar_entries: Vec<impl Into<m6::T144>>,
    protected_output: bool,
) -> Result<usize, m0::T014> {
    let mut seen_psd_sidecars = HashSet::new();
    let mut psd_sidecar_count = 0usize;
    for entry in psd_sidecar_entries {
        let sidecar = entry.into();
        if !seen_psd_sidecars.insert(sidecar.path().to_owned()) {
            continue;
        }
        let target = f549(out_dir, sidecar.path()).ok_or_else(|| {
            m0::T014::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("unsafe PSD sidecar path: {}", sidecar.path()),
            ))
        })?;
        if let Some(parent) = target.parent() {
            #[cfg(windows)]
            let _parent_guard = if protected_output {
                Some(f328(parent).map_err(m0::T014::Io)?)
            } else {
                fs::create_dir_all(parent).map_err(m0::T014::Io)?;
                None
            };
            #[cfg(not(windows))]
            if protected_output {
                f149(parent).map_err(m0::T014::Io)?;
            } else {
                fs::create_dir_all(parent).map_err(m0::T014::Io)?;
            }
            if protected_output {
                f496(&target).map_err(m0::T014::Io)?;
                b0::f031(&target, |file| {
                    let mut writer = BufWriter::new(file);
                    sidecar
                        .write_to(&mut writer)
                        .map_err(std::io::Error::other)?;
                    writer.flush()
                })
                .map_err(m0::T014::Io)?;
            } else {
                let file = File::create(&target).map_err(m0::T014::Io)?;
                let mut writer = BufWriter::new(file);
                sidecar
                    .write_to(&mut writer)
                    .map_err(|err| m0::T014::Io(std::io::Error::other(err)))?;
            }
        }
        psd_sidecar_count += 1;
    }

    Ok(psd_sidecar_count)
}

pub(crate) fn f148(proj: &T147, out_dir: &Path) -> Result<usize, m0::T014> {
    let mut copied = 0usize;
    for (rel, src) in &proj.extra_files {
        let safe_rel = f550(rel).ok_or_else(|| {
            m0::T014::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("unsafe project sidecar path: {rel}"),
            ))
        })?;
        let dest = out_dir.join(safe_rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(m0::T014::Io)?;
        }
        fs::copy(src, &dest).map_err(m0::T014::Io)?;
        copied += 1;
    }
    Ok(copied)
}

pub(crate) fn f182(path: &Path) -> PathBuf {
    let absolute = fs::canonicalize(path)
        .or_else(|_| f317(path))
        .unwrap_or_else(|_| path.to_path_buf());
    f593(absolute)
}

pub(crate) fn f593(path: PathBuf) -> PathBuf {
    {
        let text = path.to_string_lossy();
        if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{rest}"));
        }
        if let Some(rest) = text.strip_prefix(r"\\?\") {
            return PathBuf::from(rest);
        }
    }
    path
}

pub(crate) fn f564(moc: &m3::T076) -> Option<(usize, String, f32)> {
    let index = moc
        .parameters
        .ids
        .iter()
        .position(|id| id == "ParamAngleX")
        .or_else(|| (!moc.parameters.ids.is_empty()).then_some(0))?;
    let parameter_id = moc.parameters.ids.get(index)?.clone();
    let default_value = moc
        .parameters
        .default_values
        .get(index)
        .copied()
        .unwrap_or(0.0);
    Some((index, parameter_id, default_value))
}

pub(crate) fn f170(category: u32, index: usize) -> String {
    format!(
        "{:08x}-{:04x}-4001-8000-{:012x}",
        category,
        ((index >> 32) & 0xffff) as u16,
        index & 0xffff_ffff_ffff
    )
}

pub(crate) fn f329(display_info_json: &serde_json::Value, parameter_id: &str) -> Option<String> {
    let parameters = display_info_json.get("Parameters")?.as_array()?;
    parameters.iter().find_map(|entry| {
        let obj = entry.as_object()?;
        let id = obj.get("Id")?.as_str()?;
        if id != parameter_id {
            return None;
        }
        let name = obj.get("Name")?.as_str()?;
        if name.is_empty() {
            None
        } else {
            Some(name.to_string())
        }
    })
}

pub(crate) fn f563() -> m5::T003 {
    m5::T003::ForSdk
}

pub(crate) fn f509(proj: &T147, motion_restore: T104<'_>) -> Option<PathBuf> {
    if let Some(selection) = proj.selected_motions.first() {
        return Some(selection.motion_path.clone());
    }

    if let Some(model3_json) = proj.model3_json.as_ref() {
        f508(proj, model3_json, motion_restore.explicit_motion_file)
    } else {
        motion_restore
            .explicit_motion_file
            .and_then(|path| f507(proj, path.to_string_lossy().as_ref()))
    }
}

pub(crate) fn f566(proj: &T147) -> Option<PathBuf> {
    let selection = proj.selected_motions.first()?;
    if let Some(motion_ref) = selection.motion_ref.as_deref() {
        return f368(motion_ref);
    }

    let motion_path = &selection.motion_path;
    let file_name = motion_path.file_name()?.to_str()?;
    let can3_file_name = format!("{}.can3", f358(file_name)?);
    Some(PathBuf::from("can3").join(can3_file_name))
}

pub(crate) fn f707(
    output_path: &Path,
    cmo3_path: &Path,
    motion_data: T089,
    fps: f64,
    duration_frames: i32,
    canvas_width: i32,
    canvas_height: i32,
    bindings: &b4::T083<'_>,
) -> Result<(), m0::T014> {
    let metadata = motion_data.metadata;
    let options = f259(
        output_path,
        cmo3_path,
        motion_data,
        fps,
        duration_frames,
        canvas_width,
        canvas_height,
    );
    let bytes = b4::f067(options, metadata, bindings)?;
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(m0::T014::Io)?;
    }
    fs::write(output_path, bytes).map_err(m0::T014::Io)
}

pub(crate) fn f259(
    output_path: &Path,
    cmo3_path: &Path,
    motion_data: T089,
    fps: f64,
    duration_frames: i32,
    canvas_width: i32,
    canvas_height: i32,
) -> m5::T075 {
    m5::T075 {
        cmo3_path: cmo3_path.to_path_buf(),
        output_path: output_path.to_path_buf(),
        parameter_curves: motion_data.parameter_curves,
        part_opacity_curves: motion_data.part_opacity_curves,
        model_opacity_curve: motion_data.model_opacity_curve,
        model_eye_blink_curve: motion_data.model_eye_blink_curve,
        model_lip_sync_curve: motion_data.model_lip_sync_curve,
        user_data: motion_data.user_data,
        form_animation: None,
        target_version: f563(),
        fps,
        duration_frames,
        is_loop_motion: true,
        canvas_width,
        canvas_height,
        animation_name: "GeneratedAnimation".to_string(),
        scene_name: "Scene1".to_string(),
        parameter_group_guid: None,
    }
}

pub(crate) fn f709(
    output_path: &Path,
    cmo3_path: &Path,
    scenes: Vec<b4::T209>,
    canvas_width: i32,
    canvas_height: i32,
    bindings: &b4::T083<'_>,
) -> Result<(), m0::T014> {
    let bytes = f062(
        output_path,
        cmo3_path,
        scenes,
        canvas_width,
        canvas_height,
        bindings,
        &[],
    )?;
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(m0::T014::Io)?;
    }
    fs::write(output_path, bytes).map_err(m0::T014::Io)
}

pub(crate) fn f062(
    output_path: &Path,
    cmo3_path: &Path,
    scenes: Vec<b4::T209>,
    canvas_width: i32,
    canvas_height: i32,
    bindings: &b4::T083<'_>,
    playlists: &[b3::T142],
) -> Result<Vec<u8>, m0::T014> {
    let (scenes, metadata): (Vec<_>, Vec<_>) = scenes
        .into_iter()
        .map(|scene| (scene.options, scene.metadata))
        .unzip();
    let options = m5::T118 {
        cmo3_path: cmo3_path.to_path_buf(),
        output_path: output_path.to_path_buf(),
        canvas_width,
        canvas_height,
        target_version: f563(),
        animation_name: "GeneratedAnimation".to_string(),
        scenes,
        parameter_group_guid: None,
    };
    b4::f072(options, &metadata, bindings, playlists)
}

#[derive(Clone, Copy)]
pub(crate) enum T240 {
    V001,
    V005,
}

impl T240 {
    pub(crate) fn f239(psd: Option<T228>, embed_layers: bool) -> Self {
        if psd.is_some() || embed_layers {
            Self::V005
        } else {
            Self::V001
        }
    }
}

pub(crate) fn f326(proj: &T147, usage: T240) -> Result<Vec<T239>, m0::T014> {
    let mut paths = Vec::<(&str, &Path)>::new();
    if let Some(model3) = &proj.model3_json {
        if let Some(declared) = model3.pointer("/FileReferences/Textures") {
            let entries = declared
                .as_array()
                .ok_or_else(|| m0::invalid_input("invalid Model3 texture page list"))?;
            let root = proj
                .model3_json_path
                .as_deref()
                .unwrap_or(&proj.moc3_path)
                .parent()
                .unwrap_or(Path::new("."));
            for (page, entry) in entries.iter().enumerate() {
                let rel = entry.as_str().and_then(f550).ok_or_else(|| {
                    m0::invalid_input(format!("invalid Model3 texture page {page}"))
                })?;
                let expected = root.join(&rel);
                let (name, path) = proj
                    .extra_files
                    .iter()
                    .find(|(name, path)| *name == rel && *path == expected)
                    .ok_or_else(|| {
                        m0::invalid_input(format!("missing Model3 texture page {page}: {rel}"))
                    })?;
                paths.push((name, path));
            }
        }
    } else {
        paths.extend(
            proj.extra_files
                .iter()
                .filter(|(name, _)| f592(name, ".png").is_some())
                .map(|(name, path)| (name.as_str(), path.as_path())),
        );
        paths.sort_by_key(|(name, _)| *name);
    }
    paths
        .into_iter()
        .enumerate()
        .map(|(page, (name, path))| {
            let png_bytes = fs::read(path).map_err(|e| {
                m0::T014::Io(std::io::Error::new(
                    e.kind(),
                    format!("cannot read texture page {page} ({name}): {e}"),
                ))
            })?;
            let invalid_page =
                |e| m0::invalid_input(format!("invalid PNG at texture page {page} ({name}): {e}"));
            let mut reader = png::Decoder::new(png_bytes.as_slice())
                .read_info()
                .map_err(invalid_page)?;
            if matches!(usage, T240::V001) {
                while reader.next_row().map_err(invalid_page)?.is_some() {}
            }
            Ok(T239 {
                width: reader.info().width,
                height: reader.info().height,
                png_bytes,
                archive_path: name.to_owned(),
            })
        })
        .collect()
}
