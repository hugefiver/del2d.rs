use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};

const K098: &str = "del2d.runtime-motion-can3-manifest.v2";
const K097: &str = "can3/runtime_motion_manifest.json";

mod s0;
mod s1;

pub(crate) use s0::*;
use s1::*;
