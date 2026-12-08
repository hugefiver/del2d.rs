use std::collections::HashMap;

use serde_json::Value as Json;

use super::{K093, T024, T027, Value, fld, make_uuid, obj, obj_a, sref};

const K092: &str = "ParamGroupRoot";
const K019: u32 = 2;

#[derive(Clone, Copy)]
enum T019 {
    Group(usize),
    Parameter(usize),
}

struct Group<'a> {
    id: &'a str,
    name: &'a str,
    parent: usize,
    children: Vec<T019>,
}

#[derive(Clone, Default)]
pub(super) struct Parameter<'a> {
    pub(super) parent: usize,
    pub(super) name: Option<&'a str>,
    pub(super) combined: bool,
    rank: Option<usize>,
}

pub(super) struct T241<'a> {
    groups: Vec<Group<'a>>,
    parameters: Vec<Parameter<'a>>,
}

fn invalid(field: &str, message: impl Into<String>) -> T024 {
    T024::CModelGraphInvalidField {
        owner_id: "CDI".into(),
        field: field.into(),
        message: message.into(),
    }
}

fn rows<'a>(cdi: Option<&'a Json>, field: &str) -> Result<&'a [Json], T024> {
    match cdi.and_then(|j| j.get(field)) {
        Some(v) => v
            .as_array()
            .map(Vec::as_slice)
            .ok_or_else(|| invalid(field, "expected an array")),
        None => Ok(&[]),
    }
}

fn string<'a>(row: &'a Json, key: &str, field: &str) -> Result<Option<&'a str>, T024> {
    row.get(key)
        .map(|v| {
            v.as_str()
                .ok_or_else(|| invalid(field, format!("{key} must be a string")))
        })
        .transpose()
}

fn id<'a>(row: &'a Json, field: &str) -> Result<&'a str, T024> {
    string(row, "Id", field)?
        .filter(|s| !s.is_empty())
        .ok_or_else(|| invalid(field, "expected a nonempty Id"))
}

impl<'a> T241<'a> {
    pub(super) fn f251(cdi: Option<&'a Json>, ids: &[String]) -> Result<Self, T024> {
        if cdi.is_some_and(|j| !j.is_object()) {
            return Err(invalid("DisplayInfo", "expected an object"));
        }
        let mut groups = vec![Group {
            id: K092,
            name: "Root",
            parent: 0,
            children: Vec::new(),
        }];
        let mut by_group = HashMap::from([("", 0)]);
        let group_rows = rows(cdi, "ParameterGroups")?;
        for row in group_rows {
            let id = id(row, "ParameterGroups")?;
            if id == K092 || by_group.insert(id, groups.len()).is_some() {
                return Err(invalid(
                    "ParameterGroups",
                    format!("reserved or duplicate Id {id}"),
                ));
            }
            groups.push(Group {
                id,
                name: string(row, "Name", "ParameterGroups")?
                    .filter(|s| !s.is_empty())
                    .unwrap_or(id),
                parent: 0,
                children: Vec::new(),
            });
        }
        let parent = |row: &Json, field: &str| -> Result<usize, T024> {
            let group = string(row, "GroupId", field)?.unwrap_or("");
            by_group
                .get(group)
                .copied()
                .ok_or_else(|| invalid(field, format!("unknown parent GroupId {group}")))
        };
        for (i, row) in group_rows.iter().enumerate() {
            let parent = parent(row, "ParameterGroups")?;
            groups[i + 1].parent = parent;
            groups[parent].children.push(T019::Group(i + 1));
        }

        let mut parameters = vec![Parameter::default(); ids.len()];
        let parameter_rows = rows(cdi, "Parameters")?;
        let combined_rows = match cdi.and_then(|j| j.get("CombinedParameters")) {
            None => &[][..],
            Some(Json::Array(rows)) => rows.as_slice(),
            Some(_) => {
                log::warn!("Skipping CDI CombinedParameters: expected an array");
                &[]
            }
        };
        let mut by_parameter = HashMap::new();
        if !parameter_rows.is_empty() || !combined_rows.is_empty() {
            for (i, id) in ids.iter().enumerate() {
                by_parameter
                    .entry(id.as_str())
                    .and_modify(|index| *index = None)
                    .or_insert(Some(i));
            }
            for (rank, row) in parameter_rows.iter().enumerate() {
                let id = id(row, "Parameters")?;
                let Some(index) = by_parameter.get(id) else {
                    continue;
                };
                let i =
                    index.ok_or_else(|| invalid("Parameters", format!("ambiguous MOC Id {id}")))?;
                if parameters[i].rank.is_some() {
                    return Err(invalid(
                        "Parameters",
                        format!("duplicate binding for Id {id}"),
                    ));
                }
                let parent = parent(row, "Parameters")?;
                parameters[i] = Parameter {
                    parent,
                    name: string(row, "Name", "Parameters")?.filter(|s| !s.is_empty()),
                    rank: Some(rank),
                    combined: false,
                };
                groups[parent].children.push(T019::Parameter(i));
            }
        }
        let mut tree = Self { groups, parameters };
        if group_rows.is_empty() && combined_rows.is_empty() {
            tree.groups[0].children = (0..ids.len()).map(T019::Parameter).collect();
        } else {
            if !group_rows.is_empty() {
                tree.f402()?;
            }
            for (i, p) in tree.parameters.iter().enumerate() {
                if p.rank.is_none() {
                    tree.groups[0].children.push(T019::Parameter(i));
                }
            }
            if !combined_rows.is_empty() {
                tree.f514(combined_rows, &by_parameter, parameter_rows.len());
            }
        }
        Ok(tree)
    }

    fn f402(&mut self) -> Result<(), T024> {
        let mut preorder = Vec::with_capacity(self.groups.len());
        let mut pending = vec![0];
        while let Some(g) = pending.pop() {
            preorder.push(g);
            for child in &self.groups[g].children {
                if let T019::Group(i) = child {
                    pending.push(*i);
                }
            }
        }

        if preorder.len() != self.groups.len() {
            return Err(invalid("ParameterGroups", "cycle in group parents"));
        }
        let incompatible = || {
            invalid(
                "Parameters",
                "parameter order conflicts with group subtrees",
            )
        };
        let mut first = vec![usize::MAX; self.groups.len()];
        for g in preorder.into_iter().rev() {
            let children = &mut self.groups[g].children;
            let mut next = usize::MAX;
            for child in children.iter().rev() {
                if let T019::Group(i) = *child {
                    if first[i] == usize::MAX {
                        first[i] = next;
                    } else if first[i] > next {
                        return Err(incompatible());
                    }
                    next = first[i];
                }
            }
            let rank = |child: &T019| match *child {
                T019::Group(i) => first[i],
                T019::Parameter(i) => self.parameters[i].rank.expect("CDI parameter"),
            };
            children.sort_by_key(rank);
            first[g] = children.first().map(rank).unwrap_or(usize::MAX);
        }

        let mut pending = vec![T019::Group(0)];
        let mut previous = None;
        while let Some(child) = pending.pop() {
            match child {
                T019::Group(i) => pending.extend(self.groups[i].children.iter().rev().copied()),
                T019::Parameter(i) => {
                    let rank = self.parameters[i].rank.expect("CDI parameter");
                    if previous.is_some_and(|p| p >= rank) {
                        return Err(incompatible());
                    }
                    previous = Some(rank);
                }
            }
        }
        Ok(())
    }

    fn f514(&mut self, rows: &[Json], by_id: &HashMap<&str, Option<usize>>, source_len: usize) {
        let mut pairs = Vec::new();
        let mut uses = vec![0; self.parameters.len()];
        for (n, row) in rows.iter().enumerate() {
            let Some([Json::String(a), Json::String(b)]) = row.as_array().map(Vec::as_slice) else {
                log::warn!("Skipping CDI CombinedParameters[{n}] {row}: expected two IDs");
                continue;
            };
            if a.is_empty() || b.is_empty() || a == b {
                log::warn!(
                    "Skipping CDI CombinedParameters[{n}] {row}: expected distinct nonempty IDs"
                );
                continue;
            }
            let a = by_id.get(a.as_str()).copied().flatten();
            let b = by_id.get(b.as_str()).copied().flatten();
            for i in a.into_iter().chain(b) {
                uses[i] += 1;
            }
            if let (Some(a), Some(b)) = (a, b) {
                pairs.push((n, a, b));
            } else {
                log::warn!(
                    "Skipping CDI CombinedParameters[{n}] {row}: missing or ambiguous MOC ID"
                );
            }
        }
        pairs.retain(|&(n, a, b)| {
            let ranks = (self.parameters[a].rank, self.parameters[b].rank);
            let keep =
                uses[a] == 1 && uses[b] == 1 && !matches!(ranks, (Some(x), Some(y)) if x + 1 != y);
            if !keep {
                log::warn!(
                    "Skipping CDI CombinedParameters[{n}] {}: conflicting endpoint or source order",
                    rows[n]
                );
            }
            keep
        });

        let mut keep = self.f005(&pairs, source_len, false);
        if self.groups.len() == 1
            && !pairs.iter().zip(&keep).any(|(&(_, a, b), &ok)| {
                ok && self.parameters[a].rank.is_some() && self.parameters[b].rank.is_some()
            })
        {
            self.groups[0].children = (0..self.parameters.len()).map(T019::Parameter).collect();
            keep = self.f005(&pairs, source_len, true);
        }
        for ((n, a, _), ok) in pairs.into_iter().zip(keep) {
            if ok {
                self.parameters[a].combined = true;
            } else {
                log::warn!(
                    "Skipping CDI CombinedParameters[{n}] {}: not adjacent in panel order or out of export order",
                    rows[n]
                );
            }
        }
    }

    fn f005(
        &self,
        pairs: &[(usize, usize, usize)],
        source_len: usize,
        moc_order: bool,
    ) -> Vec<bool> {
        let mut next = vec![None; self.parameters.len()];
        for group in &self.groups {
            for children in group.children.windows(2) {
                if let [T019::Parameter(a), T019::Parameter(b)] = children {
                    next[*a] = Some(*b);
                }
            }
        }
        let mut keep = vec![false; pairs.len()];
        let mut display_order = Vec::new();
        let mut source_order = Vec::new();
        for (i, &(_, a, b)) in pairs.iter().enumerate() {
            let (left, right) = (self.parameters[a].rank, self.parameters[b].rank);

            if moc_order
                && (next[a] == Some(b) || left.is_some() && right.is_some())
                && let Some(rank) = left.or(right)
            {
                source_order.push((i, rank));
            }
            if next[a] != Some(b) {
                continue;
            }
            keep[i] = true;

            display_order.push((
                i,
                if moc_order {
                    a
                } else {
                    left.unwrap_or(source_len + a)
                },
            ));
        }
        f396(&display_order, &mut keep);
        f396(&source_order, &mut keep);
        keep
    }

    pub(super) fn serialize(self, converter: &mut T027<'_>) -> (Value, Value, Value) {
        let mut guids = vec![converter.f493("CParameterGroupGuid", K093)];
        for i in 1..self.groups.len() {
            guids.push(converter.f493("CParameterGroupGuid", &make_uuid(K019, i)));
        }
        let mut refs = Vec::with_capacity(self.groups.len());
        for (i, group) in self.groups.into_iter().enumerate() {
            let children = group
                .children
                .into_iter()
                .map(|child| match child {
                    T019::Group(g) => sref("CParameterGroupGuid", &guids[g]),
                    T019::Parameter(p) => sref("CParameterGuid", &converter.param_guid_ids[p]),
                })
                .collect();
            let value = obj(
                "CParameterGroup",
                vec![
                    fld("name", Value::String(group.name.into())),
                    fld("description", Value::String(String::new())),
                    fld("folderIsOpened", Value::Bool(true)),
                    fld("guid", sref("CParameterGroupGuid", &guids[i])),
                    fld(
                        "parentGroupGuid",
                        if i == 0 {
                            Value::Null
                        } else {
                            sref("CParameterGroupGuid", &guids[group.parent])
                        },
                    ),
                    fld("_childGuids", Value::List(children)),
                    fld(
                        "id",
                        obj_a("CParameterGroupId", &[("idstr", group.id)], vec![]),
                    ),
                ],
            );
            refs.push(sref("CParameterGroup", &converter.f457(value)));
        }
        let root = refs[0].clone();
        let set = obj(
            "CParameterGroupSet",
            vec![fld("_groups", Value::List(refs))],
        );
        (set, root, converter.f075(&self.parameters, &guids))
    }
}

fn f396(order: &[(usize, usize)], keep: &mut [bool]) {
    let mut max = 0;
    for &(i, position) in order {
        keep[i] &= position >= max;
        max = max.max(position);
    }
    let mut min = usize::MAX;
    for &(i, position) in order.iter().rev() {
        keep[i] &= position <= min;
        min = min.min(position);
    }
}
