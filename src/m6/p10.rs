use super::{T024, T026, T036, T154, Value, f189};
use std::{collections::BTreeMap, io::Write};

pub struct T217 {
    pub document: T036,
    pub file_entries: Vec<(String, Vec<u8>)>,
    pub psd_sidecar_entries: Vec<T144>,
    pub canvas_width: i32,
    pub canvas_height: i32,
}

impl T217 {
    pub(super) fn f289(self) -> T026 {
        T026 {
            document: self.document,
            file_entries: self.file_entries,
            psd_sidecar_entries: self
                .psd_sidecar_entries
                .into_iter()
                .map(|s| s.raster)
                .collect(),
            canvas_width: self.canvas_width,
            canvas_height: self.canvas_height,
        }
    }
}

pub struct T144 {
    raster: T154,
    masks: BTreeMap<usize, Vec<u8>>,
    materials: BTreeMap<usize, crate::m2::T153>,
}

impl T144 {
    pub(super) fn new(raster: T154, masks: BTreeMap<usize, Vec<u8>>) -> Self {
        Self {
            raster,
            masks,
            materials: BTreeMap::new(),
        }
    }

    pub(super) fn f704(
        raster: T154,
        masks: BTreeMap<usize, Vec<u8>>,
        materials: BTreeMap<usize, crate::m2::T153>,
    ) -> Self {
        Self {
            raster,
            masks,
            materials,
        }
    }

    pub fn path(&self) -> &str {
        &self.raster.path
    }

    pub fn write_to(&self, writer: &mut impl Write) -> Result<(), crate::m2::T150> {
        crate::m2::f720(
            writer,
            self.raster.width,
            self.raster.height,
            &self.raster.layers,
            &self.masks,
            &self.materials,
        )
    }

    pub(super) fn f190(&self) -> Result<Value, T024> {
        let mut bytes = Vec::new();
        self.write_to(&mut bytes)
            .map_err(|err| T024::PsdBytesSerialize {
                path: self.path().to_owned(),
                message: err.to_string(),
            })?;
        Ok(f189(self.path(), bytes))
    }
}

impl From<T154> for T144 {
    fn from(raster: T154) -> Self {
        Self::new(raster, BTreeMap::new())
    }
}
