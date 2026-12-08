use del2d::{m0, m1};

pub(crate) fn f195(document: &m1::T036) -> Result<Vec<u8>, m0::T014> {
    f198(m1::p3::write(document)?)
}

pub(crate) fn f198(xml: Vec<u8>) -> Result<Vec<u8>, m0::T014> {
    crate::b1::s1::animation_bytes(&xml)
}
