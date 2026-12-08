use std::ops::BitXor;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct T067(u32);

impl T067 {
    pub const K107: T067 = T067(0);

    pub fn new(value: u32) -> Self {
        T067(value)
    }
}

impl From<u32> for T067 {
    fn from(value: u32) -> Self {
        T067(value)
    }
}

impl From<T067> for u32 {
    fn from(key: T067) -> Self {
        key.0
    }
}

impl From<T067> for u16 {
    fn from(key: T067) -> Self {
        (key.0 & 0xFFFF) as u16
    }
}

impl From<T067> for u8 {
    fn from(key: T067) -> Self {
        (key.0 & 0xFF) as u8
    }
}

impl From<T067> for u64 {
    fn from(key: T067) -> Self {
        let k = key.0 as i32 as i64 as u64;
        (k << 32) | k
    }
}

impl BitXor<T067> for u8 {
    type Output = u8;
    fn bitxor(self, key: T067) -> u8 {
        self ^ u8::from(key)
    }
}

impl BitXor<T067> for u16 {
    type Output = u16;
    fn bitxor(self, key: T067) -> u16 {
        self ^ u16::from(key)
    }
}

impl BitXor<T067> for u32 {
    type Output = u32;
    fn bitxor(self, key: T067) -> u32 {
        self ^ u32::from(key)
    }
}

impl BitXor<T067> for u64 {
    type Output = u64;
    fn bitxor(self, key: T067) -> u64 {
        self ^ u64::from(key)
    }
}

impl std::fmt::Display for T067 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Key({:#010X})", self.0)
    }
}
