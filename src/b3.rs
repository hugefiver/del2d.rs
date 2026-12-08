use super::b5::{T193, T198};
use super::{m0, m1};
use std::collections::HashMap;

pub(super) struct T142 {
    pub(super) name: String,
    pub(super) scenes: Vec<usize>,
}

pub(super) enum Source {
    Model3,
}

fn f502(name: &str) -> bool {
    name.trim_matches([' ', '\t', '\r', '\n']) == name && name.chars().all(del2d::m1::f298)
}

pub(super) fn f254(model3: &serde_json::Value, scene_references: &[&[T198]]) -> Vec<T142> {
    let Some(groups) = model3["FileReferences"]["Motions"].as_object() else {
        return Vec::new();
    };
    let mut by_occurrence = HashMap::new();
    for (scene, &references) in scene_references.iter().enumerate() {
        for reference in references {
            if reference.source_base == T193::Model3Reference
                && let (Some(group), Some(index)) =
                    (reference.group.as_deref(), reference.entry_index)
            {
                by_occurrence
                    .entry((group, index))
                    .and_modify(|prior| {
                        if *prior != Some(scene) {
                            *prior = None;
                        }
                    })
                    .or_insert(Some(scene));
            }
        }
    }
    groups
        .iter()
        .filter_map(|(name, values)| {
            let values = values.as_array()?;
            if values.is_empty() || !f502(name) {
                return None;
            }
            let scenes = (0..values.len())
                .map(|index| {
                    by_occurrence
                        .get(&(name.as_str(), index))
                        .copied()
                        .flatten()
                })
                .collect::<Option<Vec<_>>>()?;
            Some(T142 {
                name: name.clone(),
                scenes,
            })
        })
        .collect()
}

fn field_mut<'a>(value: &'a mut m1::Value, name: &str) -> Option<&'a mut m1::Value> {
    let m1::Value::Object(obj) = value else {
        return None;
    };
    obj.fields
        .iter_mut()
        .find(|f| f.name == name)
        .map(|f| &mut f.value)
}

fn object<const N: usize>(class: &str, fields: [(&str, m1::Value); N]) -> m1::Value {
    let mut obj = m1::T119::new(class);
    obj.fields = fields
        .into_iter()
        .map(|(name, value)| m1::T044 {
            name: name.into(),
            value,
        })
        .collect();
    m1::Value::Object(obj)
}

pub(super) fn f033(
    document: &mut m1::T036,
    playlists: &[T142],
    source: Source,
) -> Result<(), m0::T014> {
    if playlists.is_empty() {
        return Ok(());
    }
    let m1::Value::SharedRef(animation) = &document.main else {
        return Err(m0::invalid_input("missing CAN3 animation reference"));
    };
    let scenes = animation
        .value
        .as_object()
        .and_then(|a| a.f264("_scenes"))
        .and_then(m1::Value::f027)
        .ok_or_else(|| m0::invalid_input("missing CAN3 scene references"))?;
    let (prefix, namespace, note) = match source {
        Source::Model3 => ("sdk3", 0x53444b33, "SDK3 motion group"),
    };
    let scene_guid_id = |i: usize| format!("#{prefix}_playlist_scene_guid_{i}");
    let mut referenced = HashMap::new();
    for &i in playlists.iter().flat_map(|playlist| &playlist.scenes) {
        let scene_id = match scenes.get(i) {
            Some(m1::Value::Ref(id)) => id,
            Some(m1::Value::SharedRef(scene)) => &scene.id,
            _ => return Err(m0::invalid_input("invalid playlist scene reference")),
        };
        referenced.insert(scene_id.as_str(), i);
    }
    let mut shared_guids = Vec::with_capacity(referenced.len());
    for scene in &mut document.shared {
        let Some(i) = referenced.remove(scene.id.as_str()) else {
            continue;
        };
        let guid = field_mut(&mut scene.value, "guid")
            .filter(|guid| {
                guid.as_object()
                    .is_some_and(|o| o.class_name == "CSceneGuid")
            })
            .ok_or_else(|| m0::invalid_input("missing playlist scene GUID"))?;
        let id = scene_guid_id(i);
        shared_guids.push(m1::T216 {
            value: std::mem::replace(guid, m1::Value::Ref(id.clone())),
            id,
        });
    }
    if !referenced.is_empty() {
        return Err(m0::invalid_input("missing playlist scene"));
    }

    let lists = playlists
        .iter()
        .enumerate()
        .map(|(index, playlist)| {
            let mut guid = m1::T119::new("CPlaylistGuid");
            guid.attributes
                .push(("uuid".into(), super::f170(namespace, index)));
            guid.attributes.push(("note".into(), note.into()));
            let items = playlist
                .scenes
                .iter()
                .map(|&i| {
                    object(
                        "PlaylistItemData",
                        [
                            ("super", object("ASceneBlendingData", [])),
                            ("guid", m1::Value::Ref(scene_guid_id(i))),
                        ],
                    )
                })
                .collect();
            object(
                "PlaylistData",
                [
                    ("guid", m1::Value::Object(guid)),
                    ("name", m1::Value::String(playlist.name.clone())),
                    ("list", m1::Value::List(items)),
                ],
            )
        })
        .collect();
    let Some(m1::Value::Object(settings)) = document
        .shared
        .iter_mut()
        .find(|shared| shared.id == animation.id)
        .and_then(|a| field_mut(&mut a.value, "sceneBlendingSettings"))
    else {
        return Err(m0::invalid_input("missing CAN3 scene blending settings"));
    };
    settings.fields.push(m1::T044 {
        name: "playlists".into(),
        value: m1::Value::List(lists),
    });
    document.shared.splice(..0, shared_guids);
    document.imports.extend([
        "com.live2d.cubism.doc.modeling.ui.viewer.sceneBlending.viewerData_SceneBlending.ASceneBlendingData",
        "com.live2d.cubism.doc.modeling.ui.viewer.sceneBlending.viewerData_SceneBlending.PlaylistData",
        "com.live2d.cubism.doc.modeling.ui.viewer.sceneBlending.viewerData_SceneBlending.PlaylistItemData",
        "com.live2d.type.CPlaylistGuid",
    ].map(str::to_owned));
    Ok(())
}
