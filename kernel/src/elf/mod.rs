use core::ptr::copy_nonoverlapping;

use elfparse::Elf;

use crate::{pmm, vmm};

const OSABI_NUM: u8 = 0xAE;

pub unsafe fn load(data: *const u8, size: usize, pml4: *mut u64) -> Option<u64> {
    unsafe {
        let bytes = core::slice::from_raw_parts(data, size);
        let elf = Elf::parse(bytes)?;
        if elf.osabi != OSABI_NUM {
            return None;
        }

        for seg in elf.load_segments() {
            let seg = seg?;
            let filesz = seg.data.len() as u64;
            let memsz = seg.memsz;

            let delta = seg.vaddr & 0xFFF;
            let vaddr_aligned = seg.vaddr & !0xFFF;

            let page_count = (delta + memsz + 0xFFF) / 0x1000;
            for page_num in 0..page_count {
                let phys_page = pmm::alloc_pages(0);
                if phys_page.is_null() {
                    return None;
                }
                let virt_page = vmm::phys_to_virt(phys_page as u64);

                core::ptr::write_bytes(virt_page as *mut u8, 0, 0x1000);

                let page_start = page_num * 0x1000;
                let copy_start = page_start.max(delta);
                let copy_end = (delta + filesz).min(page_start + 0x1000);

                if copy_end > copy_start {
                    let dst_off = copy_start - page_start;
                    let src_rel = copy_start - delta;
                    let len = copy_end - copy_start;
                    copy_nonoverlapping(
                        seg.data.as_ptr().add(src_rel as usize),
                        (virt_page as *mut u8).add(dst_off as usize),
                        len as usize,
                    );
                }

                vmm::map_page(
                    pml4,
                    vaddr_aligned + page_num as u64 * 0x1000,
                    phys_page as u64,
                    0x07,
                );
            }
        }
        return Some(elf.entry);
    }
}
