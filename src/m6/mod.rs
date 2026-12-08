use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use crate::m1::{T036, T044, T119, T216, Value};
use crate::m3::{T006, T076, T078, T120, T122, T208};
use crate::m4::f011;
use thiserror::Error;

mod p0;
mod p1;
mod p10;
mod p11;
mod p12;
mod p13;
mod p14;
mod p15;
mod p16;
mod p2;
pub(crate) mod p3;
mod p4;
mod p5;
mod p6;
mod p7;
mod p8;
mod p9;

use crate::m1::p3::shared_ref_tag_name as graph_tag_name;
use p7::{T136, f043};
use p16::{K075, K091};

use p0::*;
use p1::*;
use p2::*;
use p13::*;
use p15::*;

pub use p0::{K082, T024, T025, T026, T154, T230, T233, T235, T238, T239};
pub use p1::f637;
pub use p10::{T144, T217};
pub(crate) use p13::f014;
pub use p15::{convert, f146, f356, f448, f623, f624};
