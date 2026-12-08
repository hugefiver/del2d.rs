use super::*;

pub(super) fn f691(
    heap: &impl Allocation,
    attr_id: &str,
    name: &str,
    ids: &T211,
) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "ICMvAttr",
            heap.array([
                fld(heap, "isShyMode", Value::Bool(false))?,
                fld(heap, "isFreezeMode", Value::Bool(false))?,
                fld(heap, "id", f277(heap, "CAttrId", attr_id)?)?,
                fld(heap, "name", Value::String(heap.string(name)?))?,
                fld(heap, "guid", Value::Null)?,
                fld(heap, "isActive", Value::Bool(true))?,
                fld(
                    heap,
                    "adaptType",
                    obj(
                        heap,
                        "AdaptType",
                        heap.array([fld(heap, "text", Value::String(heap.string("Absolute")?))?])?,
                    )?,
                )?,
                fld(heap, "optionParam", Value::Map(Vec::new()))?,
                fld(
                    heap,
                    "track",
                    sref(
                        heap,
                        "CMvTrack_Live2DModel_Source",
                        &ids.model_track_shared_id,
                    )?,
                )?,
            ])?,
        )
    })
}

pub(super) fn f696(heap: &impl Allocation, base_value: f64, attr_ref: &str) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "CMutableSequence",
            heap.array([
                fld(
                    heap,
                    "super",
                    f000(
                        heap, base_value, base_value, base_value, "CMvAttrF", attr_ref,
                    )?,
                )?,
                fld(
                    heap,
                    "points",
                    Value::TypedArray {
                        item_type: heap.string("CBezierPt")?,
                        items: Vec::new(),
                    },
                )?,
                fld(heap, "curveTypes", Value::List(Vec::new()))?,
            ])?,
        )
    })
}

pub(super) fn f235(heap: &impl Allocation, base_value: f64, attr_ref: &str) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "CFixedSequence",
            heap.array([
                fld(heap, "baseValue", Value::Double(base_value))?,
                fld(heap, "curMax", Value::Double(base_value))?,
                fld(heap, "curMin", Value::Double(base_value))?,
                fld(heap, "attr", sref(heap, "CMvAttrF", attr_ref)?)?,
            ])?,
        )
    })
}

pub(super) fn f349(
    heap: &impl Allocation,
    curve: Option<&T084>,
    default_value: f64,
    attr_ref: &str,
) -> BuildResult<Value> {
    heap.scope(0, || {
        curve
            .map(|curve| heap.scope(0, || f154(heap, &curve.points, "CMvAttrF", attr_ref)))
            .unwrap_or_else(|| f696(heap, default_value, attr_ref))
    })
}

pub(super) fn f154(
    heap: &impl Allocation,
    points: &[T129],
    attr_class: &str,
    attr_ref: &str,
) -> BuildResult<Value> {
    heap.scope(0, || {
        Ok({
            let base_value = points.first().map(|p| p.value).unwrap_or(0.0);
            let (cur_min, cur_max) = f155(points, base_value);
            obj(
                heap,
                "CMutableSequence",
                heap.array([
                    fld(
                        heap,
                        "super",
                        f000(heap, base_value, cur_min, cur_max, attr_class, attr_ref)?,
                    )?,
                    fld(
                        heap,
                        "points",
                        Value::TypedArray {
                            item_type: heap.string("CBezierPt")?,
                            items: heap.collect(
                                points
                                    .iter()
                                    .map(|point| heap.scope(0, || f040(heap, point))),
                            )?,
                        },
                    )?,
                    fld(
                        heap,
                        "curveTypes",
                        Value::List(heap.collect(points.iter().map(|point| {
                            heap.scope(0, || f201(heap, "CCurveType", f157(point.curve_type)))
                        }))?),
                    )?,
                ])?,
            )?
        })
    })
}

pub(super) fn f288(heap: &impl Allocation, base_value: i32, attr_ref: &str) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "CIntSequence",
            heap.array([
                fld(
                    heap,
                    "super",
                    f000(
                        heap,
                        f64::from(base_value),
                        f64::from(base_value),
                        f64::from(base_value),
                        "CMvAttrI",
                        attr_ref,
                    )?,
                )?,
                fld(
                    heap,
                    "points",
                    Value::TypedArray {
                        item_type: heap.string("CSeqPt")?,
                        items: Vec::new(),
                    },
                )?,
            ])?,
        )
    })
}

pub(super) fn f155(points: &[T129], default_value: f64) -> (f64, f64) {
    let mut values = points.iter().map(|point| point.value);
    let Some(first) = values.next() else {
        return (default_value, default_value);
    };
    values.fold((first, first), |(min, max), value| {
        (min.min(value), max.max(value))
    })
}

pub(super) fn f000(
    heap: &impl Allocation,
    base_value: f64,
    cur_min: f64,
    cur_max: f64,
    attr_class: &str,
    attr_ref: &str,
) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "ACValueSequence",
            heap.array([
                fld(heap, "curMin", Value::Double(cur_min))?,
                fld(heap, "curMax", Value::Double(cur_max))?,
                fld(heap, "posStart", Value::Int(0))?,
                fld(heap, "keyPts2", Value::Null)?,
                fld(heap, "keyMin", Value::Int(i32::MAX))?,
                fld(heap, "keyMax", Value::Int(i32::MIN))?,
                fld(heap, "lastValue", Value::Double(f64::NAN))?,
                fld(heap, "lastPos", Value::Int(-1))?,
                fld(heap, "attr", sref(heap, attr_class, attr_ref)?)?,
                fld(heap, "baseValue", Value::Double(base_value))?,
            ])?,
        )
    })
}

pub(super) fn f739(heap: &impl Allocation, x: f32, y: f32, attr_ref: &str) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "CXY_TNSSequence",
            heap.array([
                fld(
                    heap,
                    "points",
                    Value::TypedArray {
                        item_type: heap.string("CPtTNS")?,
                        items: heap.array([f449(heap, x, y, 0)?])?,
                    },
                )?,
                fld(heap, "basePt", f689(heap, 0.0, 0.0)?)?,
                fld(heap, "attr", sref(heap, "CMvAttrPt", attr_ref)?)?,
            ])?,
        )
    })
}

pub(super) fn f449(heap: &impl Allocation, x: f32, y: f32, pos: i32) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "CPtTNS",
            heap.array([
                fld(heap, "super", f689(heap, x, y)?)?,
                fld(heap, "isCorner", Value::Bool(false))?,
                fld(heap, "value", f689(heap, x, y)?)?,
                fld(heap, "pos", Value::Int(pos))?,
            ])?,
        )
    })
}

pub(super) fn f689(heap: &impl Allocation, x: f32, y: f32) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "GVector2",
            heap.array([
                fld(heap, "x", Value::Float(x))?,
                fld(heap, "y", Value::Float(y))?,
            ])?,
        )
    })
}

pub(super) fn f040(heap: &impl Allocation, point: &T129) -> BuildResult<Value> {
    heap.scope(0, || {
        Ok({
            let anchor = f567(heap, point.frame, point.value)?;
            let prev = point
                .prev_handle
                .as_ref()
                .map(|point| heap.scope(0, || f039(heap, point)))
                .unwrap_or_else(|| f152(heap, point.frame, point.value))?;
            let next = point
                .next_handle
                .as_ref()
                .map(|point| heap.scope(0, || f039(heap, point)))
                .unwrap_or_else(|| f152(heap, point.frame, point.value))?;
            obj(
                heap,
                "CBezierPt",
                heap.array([
                    fld(heap, "anchor", anchor)?,
                    fld(heap, "prev", prev)?,
                    fld(heap, "next", next)?,
                ])?,
            )?
        })
    })
}

pub(super) fn f039(heap: &impl Allocation, ctrl: &T010) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "CBezierCtrlPt",
            heap.array([
                fld(heap, "posF", Value::Float(ctrl.frame as f32))?,
                fld(heap, "pos", Value::Int(ctrl.frame.round() as i32))?,
                fld(heap, "doubleValue", Value::Double(ctrl.value))?,
                fld(heap, "isPosOptimized", Value::Bool(false))?,
            ])?,
        )
    })
}

pub(super) fn f567(heap: &impl Allocation, pos: i32, value: f64) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "CSeqPt",
            heap.array([
                fld(heap, "pos", Value::Int(pos))?,
                fld(heap, "doubleValue", Value::Double(value))?,
                fld(heap, "isCorner", Value::Bool(false))?,
            ])?,
        )
    })
}

pub(super) fn f152(heap: &impl Allocation, pos: i32, value: f64) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "CBezierCtrlPt",
            heap.array([
                fld(heap, "posF", Value::Float(pos as f32))?,
                fld(heap, "pos", Value::Int(pos))?,
                fld(heap, "doubleValue", Value::Double(value))?,
                fld(heap, "isPosOptimized", Value::Bool(false))?,
            ])?,
        )
    })
}

pub(super) fn f191(heap: &impl Allocation) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "CMvEffectManager",
            heap.array([fld(heap, "effectList", f183(heap, Vec::new())?)?])?,
        )
    })
}

pub(super) fn f183(heap: &impl Allocation, items: Vec<Value>) -> BuildResult<Value> {
    heap.scope(items.payload(), move || {
        Ok(Value::TypedArray {
            item_type: heap.string("ICMvEffect")?,
            items,
        })
    })
}
