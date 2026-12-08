use super::{Read, Seek, T077, f113, f482};

const K031: [&str; 18] = [
    "NORMAL",
    "ADD",
    "MULTIPLY",
    "ADD_R2_TSL",
    "ADD_R2",
    "DARKEN",
    "MULTIPLY_R2",
    "COLORBURN_TSL",
    "LINEARBURN_TSL",
    "LIGHTEN",
    "SCREEN",
    "COLORDODGE_TSL",
    "OVERLAY",
    "SOFTLIGHT",
    "HARDLIGHT",
    "LINEARLIGHT_TSL",
    "HSL_HUE",
    "HSL_COLOR",
];
const K001: [&str; 5] = ["OVER", "ATOP", "OUT", "CONJOINT", "DISJOINT"];

#[derive(Clone, Copy, Debug)]
pub(crate) struct T006 {
    color: u8,
    alpha: u8,
}

impl T006 {
    pub(super) fn decode(word: u32, owner: &'static str) -> Result<Self, T077> {
        let [color, alpha, hi0, hi1] = word.to_le_bytes();
        if hi0 != 0 || hi1 != 0 || color as usize >= K031.len() || alpha as usize >= K001.len() {
            return Err(T077::InvalidEnum {
                owner,
                field: "blendMode",
                value: word,
            });
        }
        Ok(Self { color, alpha })
    }

    pub(super) fn f315(self) -> u8 {
        match self.color {
            1 | 2 => self.color,
            _ => 0,
        }
    }

    pub(crate) fn f134(self) -> (&'static str, &'static str) {
        (K031[self.color as usize], K001[self.alpha as usize])
    }
}

pub(super) fn read<R: Read + Seek>(
    r: &mut R,
    offsets: &[u32],
    count: usize,
    file_len: u64,
) -> Result<Vec<T006>, T077> {
    const K101: usize = 153;
    f113(offsets, K101, "ArtMeshes.blendMode", count, 4, file_len)?;
    f482(r, offsets, K101, "ArtMeshes.blendMode", count, file_len)?
        .into_iter()
        .map(|word| T006::decode(word, "ArtMeshes"))
        .collect()
}
