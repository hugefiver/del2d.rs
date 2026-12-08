use super::*;

pub(super) struct T155 {
    pub(super) documents: Vec<Vec<usize>>,
    document_for_texture: Vec<usize>,
    embedded: bool,
}

pub(super) fn f311(
    name: String,
    guid: &str,
    raw_id: &str,
    parent: Value,
    blend_id: &str,
    children: Vec<Value>,
) -> Value {
    obj(
        "CLayerGroup",
        vec![
            fld(
                "super",
                obj(
                    "ACLayerGroup",
                    vec![
                        fld(
                            "super",
                            obj(
                                "ACLayerEntry",
                                f596(
                                    name,
                                    true,
                                    sref("CBlend_Normal", blend_id),
                                    guid,
                                    parent,
                                    255,
                                    raw_id,
                                ),
                            ),
                        ),
                        fld("_children", Value::List(children)),
                    ],
                ),
            ),
            fld("layerIdentifier", Value::Null),
        ],
    )
}

impl T155 {
    pub(super) fn new(texture_count: usize, embedded: bool, mode: Option<T233>) -> Self {
        let merged = embedded && mode != Some(T233::PerTexture);
        let documents = if merged && texture_count > 0 {
            vec![(0..texture_count).collect()]
        } else {
            (0..texture_count).map(|texture| vec![texture]).collect()
        };
        Self {
            documents,
            document_for_texture: (0..texture_count)
                .map(|texture| if merged { 0 } else { texture })
                .collect(),
            embedded,
        }
    }

    pub(super) fn document(&self, texture: usize) -> usize {
        self.document_for_texture[texture]
    }

    pub(super) fn group(&self, texture: usize) -> usize {
        if self.embedded {
            self.document(texture)
        } else {
            0
        }
    }

    pub(super) fn f268(&self) -> usize {
        if self.embedded {
            self.documents.len()
        } else {
            1
        }
    }

    pub(super) fn f269(&self, group: usize) -> std::ops::Range<usize> {
        if self.embedded {
            group..group + 1
        } else {
            0..self.documents.len()
        }
    }
}
