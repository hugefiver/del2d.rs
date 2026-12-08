use serde_json::Value;
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum T080 {
    IdsNotArray { group_index: usize },
    EmptyGroup { group_index: usize },
    IdNotString { group_index: usize, id_index: usize },
    EmptyId { group_index: usize, id_index: usize },
    ParameterNotBacked { parameter_id: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct T079 {
    pub declared: bool,
    pub parameter_ids: Vec<String>,
    pub issues: Vec<T080>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct T081 {
    pub eye_blink: T079,
    pub lip_sync: T079,
}

struct T012 {
    declared: bool,
    selected_ids: HashSet<String>,
    issues: Vec<T080>,
}

impl T012 {
    fn new() -> Self {
        Self {
            declared: false,
            selected_ids: HashSet::new(),
            issues: Vec::new(),
        }
    }

    fn f004(&mut self, group: &Value, group_index: usize, backed_ids: &HashSet<&str>) {
        self.declared = true;

        let Some(ids) = group.get("Ids").and_then(Value::as_array) else {
            self.issues.push(T080::IdsNotArray { group_index });
            return;
        };

        if ids.is_empty() {
            self.issues.push(T080::EmptyGroup { group_index });
            return;
        }

        for (id_index, id) in ids.iter().enumerate() {
            let Some(parameter_id) = id.as_str() else {
                self.issues.push(T080::IdNotString {
                    group_index,
                    id_index,
                });
                continue;
            };

            if parameter_id.is_empty() {
                self.issues.push(T080::EmptyId {
                    group_index,
                    id_index,
                });
                continue;
            }

            if !self.selected_ids.insert(parameter_id.to_string()) {
                continue;
            }

            if !backed_ids.contains(parameter_id) {
                self.issues.push(T080::ParameterNotBacked {
                    parameter_id: parameter_id.to_string(),
                });
            }
        }
    }

    fn finish(mut self, ordered_parameter_ids: &[String]) -> T079 {
        let parameter_ids = ordered_parameter_ids
            .iter()
            .filter(|parameter_id| self.selected_ids.remove(parameter_id.as_str()))
            .cloned()
            .collect();

        T079 {
            declared: self.declared,
            parameter_ids,
            issues: self.issues,
        }
    }
}

pub fn f011(model3: &Value, ordered_parameter_ids: &[String]) -> T081 {
    let backed_ids: HashSet<&str> = ordered_parameter_ids.iter().map(String::as_str).collect();
    let mut eye_blink = T012::new();
    let mut lip_sync = T012::new();

    if let Some(groups) = model3.get("Groups").and_then(Value::as_array) {
        for (group_index, group) in groups.iter().enumerate() {
            if group.get("Target").and_then(Value::as_str) != Some("Parameter") {
                continue;
            }

            let binding = match group.get("Name").and_then(Value::as_str) {
                Some("EyeBlink") => &mut eye_blink,
                Some("LipSync") => &mut lip_sync,
                _ => continue,
            };
            binding.f004(group, group_index, &backed_ids);
        }
    }

    T081 {
        eye_blink: eye_blink.finish(ordered_parameter_ids),
        lip_sync: lip_sync.finish(ordered_parameter_ids),
    }
}
