#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[repr(align(64))]
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct AlignedBlock(pub [u8; 24]);

#[repr(align(64))]
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct AlignedItem(pub u64);
