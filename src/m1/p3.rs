use super::{Result, T036, Value};

use super::p2;

pub fn write(doc: &T036) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(64 * 1024);
    p2::write_to(doc, &mut out, false)?;
    Ok(out)
}

pub fn shared_ref_tag_name(val: &Value) -> Option<&str> {
    p2::shared_ref_tag_name(val)
}
