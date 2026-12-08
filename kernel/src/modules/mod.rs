use bootinfo::{BootInfo, Module};

use crate::pmm::PAGE_SIZE;
use crate::vmm::phys_to_virt;
use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

pub const MAX_MODULES: usize = 4;

static MOD_START: [AtomicU64; MAX_MODULES] = [const { AtomicU64::new(0) }; MAX_MODULES];
static MOD_END: [AtomicU64; MAX_MODULES] = [const { AtomicU64::new(0) }; MAX_MODULES];
static MOD_COUNT: AtomicUsize = AtomicUsize::new(0);

pub fn init(bi: *const BootInfo) {
    unsafe {
        let mods = phys_to_virt((*bi).modules) as *const Module;
        for i in 0..(*bi).module_count as usize {
            let n = MOD_COUNT.load(Ordering::SeqCst);
            if n >= MAX_MODULES {
                break;
            }
            let m = *mods.add(i);
            if m.size > 0 {
                MOD_START[n].store(m.phys, Ordering::SeqCst);
                MOD_END[n].store(m.phys + m.size, Ordering::SeqCst);
                MOD_COUNT.store(n + 1, Ordering::SeqCst);
            }
        }
    }
}

pub fn count() -> usize {
    MOD_COUNT.load(Ordering::SeqCst)
}

pub fn get(idx: usize) -> Option<(u64, u64)> {
    if idx >= count() {
        return None;
    }
    let start = MOD_START[idx].load(Ordering::SeqCst);
    let end = MOD_END[idx].load(Ordering::SeqCst);
    Some((start, end - start))
}

pub fn overlaps(base: u64, size: u64) -> bool {
    let n = count();
    let mut i = 0;
    while i < n {
        let start = MOD_START[i].load(Ordering::SeqCst) & !(PAGE_SIZE - 1);
        let end = (MOD_END[i].load(Ordering::SeqCst) + PAGE_SIZE - 1) & !(PAGE_SIZE - 1);
        if base < end && start < base + size {
            return true;
        }
        i += 1;
    }
    false
}
