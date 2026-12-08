use std::convert::Infallible;
type BuildResult<T, E> = std::result::Result<T, E>;
use super::*;

const K100: &str = "5e9fe1ea-0ec3-4d68-a5fa-018fc7abe301";
const K048: &str = "4083cd1f-40ba-4eda-8400-379019d55ed8";

pub(crate) fn f098<E>(
    heap: &impl T002<Error = E>,
    [set_id, selector_id, image_id, selected_layers]: [&str; 4],
) -> BuildResult<[Value; 4], E> {
    Ok({
        let connector = obj(
            heap,
            "FilterOutputValueConnector",
            heap.array([
                fld(
                    heap,
                    "super",
                    obj(heap, "AValueConnector", heap.array([])?)?,
                )?,
                fld(heap, "instance", sref(heap, "FilterInstance", selector_id)?)?,
                fld(heap, "id", value_id(heap, "ilf_outputLayerData")?)?,
                fld(heap, "valueDef", value_def(heap, "ilf_outputLayerData")?)?,
            ])?,
        )?;
        let selector = f223(
            heap,
            set_id,
            "layer_selector",
            "CLayerSelector",
            K100,
            heap.array([
                (
                    value_id(heap, "ilf_inputLayerData")?,
                    f203(heap, "mi_input_layerInputData")?,
                ),
                (
                    value_id(heap, "ilf_currentImageGuid")?,
                    f203(heap, "mi_currentImageGuid")?,
                ),
            ])?,
            heap.array([(
                value_id(heap, "ilf_outputLayerData")?,
                sref(heap, "FilterOutputValueConnector", selected_layers)?,
            )])?,
        )?;
        let image = f223(
            heap,
            set_id,
            "layer_image",
            "CLayerFilter",
            K048,
            heap.array([(
                value_id(heap, "ilf_inputLayer")?,
                sref(heap, "FilterOutputValueConnector", selected_layers)?,
            )])?,
            Vec::new(),
        )?;
        let set = obj(
            heap,
            "ModelImageFilterSet",
            heap.array([fld(
                heap,
                "super",
                obj(
                    heap,
                    "FilterSet",
                    heap.array([
                        fld(
                            heap,
                            "filterMap",
                            Value::LinkedMap(heap.array([
                                (
                                    f287(heap, "layer_selector")?,
                                    sref(heap, "FilterInstance", selector_id)?,
                                ),
                                (
                                    f287(heap, "layer_image")?,
                                    sref(heap, "FilterInstance", image_id)?,
                                ),
                            ])?),
                        )?,
                        fld(
                            heap,
                            "_externalInputs",
                            Value::LinkedMap(heap.array([
                                f202(
                                    heap,
                                    "mi_input_layerInputData",
                                    selector_id,
                                    "ilf_inputLayerData",
                                )?,
                                f202(
                                    heap,
                                    "mi_currentImageGuid",
                                    selector_id,
                                    "ilf_currentImageGuid",
                                )?,
                            ])?),
                        )?,
                        fld(
                            heap,
                            "_externalOutputs",
                            Value::LinkedMap(heap.array([
                                f202(heap, "mi_output_image", image_id, "ilf_outputImageRes")?,
                                f202(heap, "mi_output_transform", image_id, "ilf_outputTransform")?,
                            ])?),
                        )?,
                    ])?,
                )?,
            )?])?,
        )?;
        [set, selector, image, connector]
    })
}

fn f223<E>(
    heap: &impl T002<Error = E>,
    set_id: &str,
    id: &str,
    name: &str,
    def_guid: &str,
    inputs: Vec<(Value, Value)>,
    outputs: Vec<(Value, Value)>,
) -> BuildResult<Value, E> {
    Ok({
        obj(
            heap,
            "FilterInstance",
            heap.array([
                fld(
                    heap,
                    "filterDefGuid",
                    obj_a(
                        heap,
                        "StaticFilterDefGuid",
                        &[("uuid", def_guid), ("note", "")],
                        heap.array([])?,
                    )?,
                )?,
                fld(heap, "filterDef", Value::Null)?,
                fld(heap, "filterId", f287(heap, id)?)?,
                fld(heap, "filterName", Value::String(heap.string(name)?))?,
                fld(heap, "inputConnectors", Value::Map(inputs))?,
                fld(heap, "outputConnectors", Value::Map(outputs))?,
                fld(
                    heap,
                    "ownerFilterSet",
                    sref(heap, "ModelImageFilterSet", set_id)?,
                )?,
            ])?,
        )?
    })
}

fn f287<E>(heap: &impl T002<Error = E>, id: &str) -> BuildResult<Value, E> {
    obj_a(heap, "FilterInstanceId", &[("idstr", id)], heap.array([])?)
}

fn value_id<E>(heap: &impl T002<Error = E>, id: &str) -> BuildResult<Value, E> {
    obj_a(heap, "FilterValueId", &[("idstr", id)], heap.array([])?)
}

fn value_def<E>(heap: &impl T002<Error = E>, id: &str) -> BuildResult<Value, E> {
    Ok({
        obj(
            heap,
            "FilterValue",
            heap.array([
                fld(heap, "name", Value::String(heap.string(id)?))?,
                fld(heap, "id", value_id(heap, id)?)?,
                fld(heap, "defaultValueInitializer", Value::Null)?,
            ])?,
        )?
    })
}

fn f203<E>(heap: &impl T002<Error = E>, id: &str) -> BuildResult<Value, E> {
    Ok({
        obj(
            heap,
            "EnvValueConnector",
            heap.array([
                fld(
                    heap,
                    "super",
                    obj(heap, "AValueConnector", heap.array([])?)?,
                )?,
                fld(heap, "envValueId", value_id(heap, id)?)?,
            ])?,
        )?
    })
}

fn f202<E>(
    heap: &impl T002<Error = E>,
    env: &str,
    filter: &str,
    port: &str,
) -> BuildResult<(Value, Value), E> {
    Ok({
        (
            value_id(heap, env)?,
            obj(
                heap,
                "EnvConnection",
                heap.array([
                    fld(heap, "_envValueDef", value_def(heap, env)?)?,
                    fld(heap, "filter", sref(heap, "FilterInstance", filter)?)?,
                    fld(heap, "filterValueDef", value_def(heap, port)?)?,
                ])?,
            )?,
        )
    })
}

pub(crate) trait T002 {
    type Error;
    fn string(&self, value: &str) -> BuildResult<String, Self::Error>;
    fn array<T, const N: usize>(&self, values: [T; N]) -> BuildResult<Vec<T>, Self::Error>;
    fn boxed<T>(&self, value: T) -> BuildResult<Box<T>, Self::Error>;
}
struct Unbounded;
impl T002 for Unbounded {
    type Error = Infallible;
    fn string(&self, value: &str) -> BuildResult<String, Self::Error> {
        Ok(value.into())
    }
    fn array<T, const N: usize>(&self, values: [T; N]) -> BuildResult<Vec<T>, Self::Error> {
        Ok(Vec::from(values))
    }
    fn boxed<T>(&self, value: T) -> BuildResult<Box<T>, Self::Error> {
        Ok(Box::new(value))
    }
}
pub(super) fn build(ids: [&str; 4]) -> [Value; 4] {
    f098(&Unbounded, ids).unwrap_or_else(|error| match error {})
}

fn fld<E>(heap: &impl T002<Error = E>, name: &str, value: Value) -> BuildResult<T044, E> {
    Ok(T044 {
        name: heap.string(name)?,
        value,
    })
}
fn obj<E>(
    heap: &impl T002<Error = E>,
    class_name: &str,
    fields: Vec<T044>,
) -> BuildResult<Value, E> {
    Ok(Value::Object(T119 {
        class_name: heap.string(class_name)?,
        attributes: Vec::new(),
        fields,
    }))
}
fn obj_a<E, const N: usize>(
    heap: &impl T002<Error = E>,
    class_name: &str,
    attrs: &[(&str, &str); N],
    fields: Vec<T044>,
) -> BuildResult<Value, E> {
    let mut attributes = heap.array(std::array::from_fn::<_, N, _>(|_| {
        (String::new(), String::new())
    }))?;
    for (target, &(name, value)) in attributes.iter_mut().zip(attrs) {
        *target = (heap.string(name)?, heap.string(value)?);
    }
    Ok(Value::Object(T119 {
        class_name: heap.string(class_name)?,
        attributes,
        fields,
    }))
}
fn sref<E>(heap: &impl T002<Error = E>, class_name: &str, id: &str) -> BuildResult<Value, E> {
    Ok(Value::SharedRef(heap.boxed(T216 {
        id: heap.string(id)?,
        value: obj(heap, class_name, Vec::new())?,
    })?))
}
