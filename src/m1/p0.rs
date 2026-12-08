pub(super) const K080: &[&str] = &[
    "i", "f", "d", "l", "short", "byte", "char", "b", "s", "file",
];
pub(super) const K004: &[&str] = &[
    "float-array",
    "double-array",
    "int-array",
    "short-array",
    "long-array",
    "byte-array",
    "char-array",
    "bool-array",
];
pub(super) const K029: &[&str] = &[
    "array",
    "array_list",
    "carray_list",
    "hash_map",
    "linked_map",
    "hash_set",
    "linked_set",
];

pub(super) fn f104(tag: &str) -> bool {
    !matches!(tag, "null" | "entry" | "main" | "shared" | "root")
        && !K080.contains(&tag)
        && !K004.contains(&tag)
        && !K029.contains(&tag)
}
