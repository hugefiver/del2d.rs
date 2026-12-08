pub(super) struct T138 {
    pub bounds: (i32, i32, i32, i32),
    pub channel_ids: Vec<i16>,
    pub channel_lengths: Vec<usize>,
    pub blend_mode: &'static [u8; 4],
    pub opacity: u8,
    pub flags: u8,
    pub extra_data: Vec<u8>,
}

pub(super) fn f463(name_bytes: usize) -> usize {
    8 + (1 + name_bytes.min(255)).next_multiple_of(4)
}

pub(super) fn f199(width: usize) -> usize {
    width + width.div_ceil(128)
}
