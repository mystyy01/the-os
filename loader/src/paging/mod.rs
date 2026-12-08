use uefi::boot::{self, AllocateType, MemoryType};

use crate::LoaderError;

const PRESENT_WRITE: u64 = 0x3;
const HUGE: u64 = 0x80;

fn alloc_table() -> Result<*mut u64, LoaderError> {
    let page = boot::allocate_pages(AllocateType::MaxAddress(0xFFFF_FFFF), MemoryType::LOADER_DATA, 1)?;
    let table = page.as_ptr() as *mut u64;
    unsafe {
        core::ptr::write_bytes(table, 0, 512);
    }
    Ok(table)
}

pub fn build_page_tables() -> Result<u64, LoaderError> {
    let pml4 = alloc_table()?;
    let hhdm_pdpt = alloc_table()?;
    let kernel_pdpt = alloc_table()?;
    let kernel_pd = alloc_table()?;

    unsafe {
        for i in 0..512u64 {
            *hhdm_pdpt.add(i as usize) = (i << 30) | PRESENT_WRITE | HUGE;
            *kernel_pd.add(i as usize) = (i << 21) | PRESENT_WRITE | HUGE;
        }

        *kernel_pdpt.add(510) = kernel_pd as u64 | PRESENT_WRITE;

        *pml4.add(0) = hhdm_pdpt as u64 | PRESENT_WRITE;
        *pml4.add(256) = hhdm_pdpt as u64 | PRESENT_WRITE;
        *pml4.add(511) = kernel_pdpt as u64 | PRESENT_WRITE;
    }

    Ok(pml4 as u64)
}
