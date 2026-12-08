use super::{Value, fld, obj};

pub(crate) struct T086 {
    pub version: &'static str,
    pub include_invisible: bool,
    pub physics: bool,
    pub display_info: bool,
    pub normal_origin: (f32, f32),
    pub pixels_per_unit: f32,
}

impl T086 {
    pub(crate) fn f290(self) -> Value {
        obj(
            "CModelExportSettingDialogData",
            vec![
                fld(
                    "version",
                    Value::Enum {
                        class_name: "FormatVersion".into(),
                        variant: self.version.into(),
                    },
                ),
                fld("exportInvisiblePart", Value::Bool(self.include_invisible)),
                fld("exportSketchPart", Value::Bool(false)),
                fld(
                    "exportInvisibleArtMesh",
                    Value::Bool(self.include_invisible),
                ),
                fld("exportPhysicsJson", Value::Bool(self.physics)),
                fld("exportUserDataJson", Value::Bool(false)),
                fld("exportDisplayInfoJson", Value::Bool(self.display_info)),
                fld("exportTrackCursorJson", Value::Bool(false)),
                fld("normalOriginX", Value::Float(self.normal_origin.0)),
                fld("normalOriginY", Value::Float(self.normal_origin.1)),
                fld("exportTextureScale", Value::Int(1)),
                fld("pixelsPerUnit", Value::Float(self.pixels_per_unit)),
                fld(
                    "exportType",
                    Value::Enum {
                        class_name: "CMocExportType".into(),
                        variant: "SDK".into(),
                    },
                ),
                fld("enableExtendEdgeColor", Value::Bool(false)),
                fld("exportMotionSyncJson", Value::Bool(false)),
            ],
        )
    }
}
