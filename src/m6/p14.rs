use super::{T216, Value, fld, obj, obj_a, sref};

pub(super) fn build(
    shared: &mut Vec<T216>,
    [
        set,
        image_filter,
        image_port,
        transform_filter,
        transform_port,
        affine,
    ]: [String; 6],
    resource: Value,
    material: Value,
) -> (Value, Value) {
    let material_ref = sref("CAffine", &affine);
    shared.push(T216 {
        id: affine,
        value: material,
    });
    let mut filters = Vec::new();
    let mut outputs = Vec::new();
    for (instance, port, id, output, name, constant) in [
        (
            image_filter,
            image_port,
            "filter0",
            "mi_output_image",
            "Image",
            resource,
        ),
        (
            transform_filter,
            transform_port,
            "filter1",
            "mi_output_transform",
            "Transform",
            material_ref.clone(),
        ),
    ] {
        let value_id = || obj_a("FilterValueId", &[("idstr", output)], vec![]);
        let value_def = |name: &str| {
            obj(
                "FilterValue",
                vec![
                    fld("name", Value::String(name.into())),
                    fld("id", value_id()),
                    fld("defaultValueInitializer", Value::Null),
                ],
            )
        };
        let port_ref = sref("FilterValue", &port);
        let instance_ref = sref("FilterInstance", &instance);
        let filter_id = obj_a("FilterInstanceId", &[("idstr", id)], vec![]);
        shared.push(T216 {
            id: port,
            value: value_def(name),
        });
        filters.push((filter_id.clone(), instance_ref.clone()));
        outputs.push((
            value_id(),
            obj(
                "EnvConnection",
                vec![
                    fld("_envValueDef", value_def(output)),
                    fld("filter", instance_ref),
                    fld("filterValueDef", port_ref.clone()),
                ],
            ),
        ));
        let definition = obj(
            "AFilterDef",
            vec![
                fld("filterName", Value::String("EmptyFilter".into())),
                fld("inputDefs", Value::List(vec![port_ref.clone()])),
                fld("outputDefs", Value::List(vec![port_ref])),
            ],
        );
        let connector = obj(
            "ConstValueConnector",
            vec![
                fld("super", obj("AValueConnector", vec![])),
                fld("_value", constant),
            ],
        );
        shared.push(T216 {
            id: instance,
            value: obj_a(
                "FilterInstance",
                &[("filterName", "EmptyFilter")],
                vec![
                    fld(
                        "filterDefGuid",
                        obj_a(
                            "FilterDefGuid",
                            &[
                                ("uuid", "1f08a61a-881d-49ac-8a64-ac3f76837f73"),
                                ("note", "(no debug info)"),
                            ],
                            vec![],
                        ),
                    ),
                    fld(
                        "filterDef",
                        obj("EmptyFilter", vec![fld("super", definition)]),
                    ),
                    fld("filterId", filter_id),
                    fld("inputConnectors", Value::Map(vec![(value_id(), connector)])),
                    fld("outputConnectors", Value::Map(vec![])),
                    fld("ownerFilterSet", sref("ModelImageFilterSet", &set)),
                ],
            ),
        });
    }
    let set_ref = sref("ModelImageFilterSet", &set);
    shared.push(T216 {
        id: set,
        value: obj(
            "ModelImageFilterSet",
            vec![fld(
                "super",
                obj(
                    "FilterSet",
                    vec![
                        fld("filterMap", Value::LinkedMap(filters)),
                        fld("_externalInputs", Value::LinkedMap(vec![])),
                        fld("_externalOutputs", Value::LinkedMap(outputs)),
                    ],
                ),
            )],
        ),
    });
    (set_ref, material_ref)
}
