#![no_std]

pub const BOOTINFO_MAGIC: u64 = 0xB00710ADED5AFE00;

#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct FbInfo {
    pub phys: u64,
    pub pitch: u32,
    pub width: u32,
    pub height: u32,
    pub bpp: u8,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct Module {
    pub phys: u64,
    pub size: u64,
}

#[repr(u32)]
#[derive(Copy, Clone, PartialEq)]
pub enum MemKind {
    Usable = 1,
    Reserved = 2,
    AcpiReclaimable = 3,
    Loader = 4,
}

#[repr(C)]
pub struct MemRegion {
    pub base: u64,
    pub length: u64,
    pub kind: MemKind,
}
#[repr(C)]
pub struct BootInfo {
    pub magic: u64,
    pub framebuffer: FbInfo,
    pub rsdp: u64,
    pub modules: u64,
    pub module_count: u64,
    pub memory_map: u64,
    pub memory_map_count: u64,
}
