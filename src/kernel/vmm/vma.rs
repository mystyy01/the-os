use crate::{
    pmm::{self, free_pages},
    vmm::{map_page, unmap_page, virt_to_phys},
};

#[derive(Copy, Clone)]
pub struct VMA {
    pub start: u64,
    pub len: u64,
    pub prot: u32,
    pub flags: u32,
}

pub struct VMATable {
    pub entries: [Option<VMA>; 64],
    pub count: usize,
}

pub const MMAP_BASE: u64 = 0x8000_0000;
pub const PROT_READ: u32 = 1;
pub const PROT_WRITE: u32 = 2;
pub const PROT_EXEC: u32 = 4;

pub fn find_gap(table: &VMATable, len: u64) -> u64 {
    let mut cursor = MMAP_BASE;
    for i in 0..table.count {
        if let Some(e) = table.entries[i] {
            if e.start >= cursor && e.start - cursor >= len {
                return cursor;
            }
            cursor = cursor.max(e.start + e.len);
        }
    }
    return cursor;
}

pub fn insert(table: &mut VMATable, v: VMA) -> i32 {
    if table.count == table.entries.len() {
        return -1;
    }
    let mut pos = table.count;
    for i in 0..table.count {
        if let Some(e) = table.entries[i] {
            if e.start > v.start {
                pos = i;
                break;
            }
        }
    }
    for i in (pos..table.count).rev() {
        table.entries[i + 1] = table.entries[i];
    }

    table.entries[pos] = Some(v);
    table.count += 1;
    0
}

fn pte_flags(prot: u32) -> u64 {
    let mut flags = 0x05;
    if prot & PROT_WRITE != 0 {
        flags |= 0x02;
    }
    return flags;
}

pub unsafe fn mmap(table: &mut VMATable, pml4: *mut u64, len: u64, prot: u32, flags: u32) -> u64 {
    let len = (len + 0xFFF) & !0xFFF;
    if len == 0 {
        return 0;
    }

    let addr = find_gap(table, len);

    for off in (0..len).step_by(4096) {
        let phys = pmm::alloc_pages(0);
        if phys.is_null() {
            unsafe {
                unmap_range(pml4, addr, addr + off);
            }
            return 0;
        }
        unsafe {
            map_page(pml4, addr + off, phys as u64, pte_flags(prot));
        }
    }
    if insert(
        table,
        VMA {
            start: addr,
            len,
            prot,
            flags,
        },
    ) != 0
    {
        unsafe {
            unmap_range(pml4, addr, addr + len);
        }
        return 0;
    }
    addr
}

fn remove(table: &mut VMATable, i: usize) {
    for j in i..table.count - 1 {
        table.entries[j] = table.entries[j + 1];
    }
    table.entries[table.count - 1] = None;
    table.count -= 1;
}

pub unsafe fn unmap_range(pml4: *mut u64, start: u64, end: u64) {
    for va in (start..end).step_by(4096) {
        unsafe {
            let phys = virt_to_phys(pml4 as u64, va);
            unmap_page(pml4, va);
            if phys != 0 {
                free_pages(0, phys);
            }
        }
    }
}

pub unsafe fn munmap(table: &mut VMATable, pml4: *mut u64, addr: u64, len: u64) -> i32 {
    if addr & 0xFFF != 0 {
        return -1;
    }
    let len = (len + 0xFFF) & !0xFFF;
    let end = addr + len;

    for i in (0..table.count).rev() {
        if let Some(mut e) = table.entries[i] {
            let e_end = e.start + e.len;

            let s = e.start.max(addr);
            let en = e_end.min(end);
            if s >= en {
                continue;
            }

            unsafe {
                unmap_range(pml4, s, en);
            }

            if e.start >= addr && e_end <= end {
                remove(table, i);
            } else if e.start < addr && e_end > end {
                e.len = addr - e.start;
                table.entries[i] = Some(e);
                if insert(
                    table,
                    VMA {
                        start: end,
                        len: e_end - end,
                        prot: e.prot,
                        flags: e.flags,
                    },
                ) != 0
                {
                    return -1;
                }
            } else if e.start < addr {
                e.len = addr - e.start;
                table.entries[i] = Some(e);
            } else {
                e.start = end;
                e.len = e_end - end;
                table.entries[i] = Some(e);
            }
        }
    }
    return 0;
}
