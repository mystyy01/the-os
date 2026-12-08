use elfparse::Elf;
use uefi::boot::{self, AllocateType, MemoryType};

use crate::LoaderError;

pub fn load_kernel(data: &[u8]) -> Result<u64, LoaderError> {
    let elf = Elf::parse(data).ok_or(LoaderError::InvalidElf)?;

    for seg in elf.load_segments() {
        let seg = seg.ok_or(LoaderError::InvalidElf)?;
        let delta = seg.paddr & 0xFFF;
        let base = seg.paddr & !0xFFF;
        let pages = ((delta + seg.memsz + 0xFFF) / 0x1000) as usize;

        let dst = boot::allocate_pages(AllocateType::Address(base), MemoryType::LOADER_DATA, pages)?;
        unsafe {
            core::ptr::write_bytes(dst.as_ptr(), 0, pages * 0x1000);
            core::ptr::copy_nonoverlapping(
                seg.data.as_ptr(),
                dst.as_ptr().add(delta as usize),
                seg.data.len(),
            );
        }
    }

    Ok(elf.entry)
}
