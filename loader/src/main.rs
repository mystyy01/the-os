#![no_std]
#![no_main]

extern crate alloc;
use alloc::boxed::Box;
use bootinfo::{BootInfo, MemKind, MemRegion, Module};
use core::arch::asm;
use core::{ptr::copy_nonoverlapping, time::Duration};

use uefi::{
    boot::{AllocateType, MemoryType, allocate_pages},
    mem::memory_map::MemoryMap,
    prelude::*,
};

mod config;
mod disk;
mod elf;
mod error;
mod gop;
mod modules;
mod paging;
mod rsdp;
use error::LoaderError;

fn loader_main() -> Result<Status, LoaderError> {
    let config = config::load_config()?;
    let fb = gop::get_framebuffer()?;
    uefi::println!("{:#x?}", fb);
    let rsdp = rsdp::get_rsdp()?;
    uefi::println!("{:#x}", rsdp);

    let kernel = config.kernel.as_ref().unwrap();
    let guid = uefi::Guid::try_parse(&kernel.partition).unwrap();
    let part = disk::find_partition(guid)?;
    uefi::println!("found partition: {:?}", part);

    let fs = ext4_view::Ext4::load(Box::new(disk::DiskReader::open(part)?))?;
    let k = fs.read("/boot/kernel.elf")?;
    uefi::println!("kernel: {} bytes", k.len());
    let entry = elf::load_kernel(&k)?;
    uefi::println!("kernel entry: {:#x}", entry);

    drop(fs); // have to delete this cuz it holds a exclusive handle on diskio

    let mods = modules::load_modules(&config)?;
    for m in &mods {
        uefi::println!("module: phys={:#x} size={}", m.phys, m.size);
    }

    let pml4 = paging::build_page_tables()?;

    unsafe {
        let modules_page = allocate_pages(AllocateType::AnyPages, MemoryType::LOADER_DATA, 1)?;

        for (i, m) in mods.iter().enumerate() {
            let dst = (modules_page.as_ptr() as *mut Module).add(i);
            copy_nonoverlapping(m, dst, 1);
        }

        let map_entries = boot::memory_map(MemoryType::BOOT_SERVICES_DATA)?.len() + 16;
        let map_bytes = map_entries * size_of::<MemRegion>();
        let map_pages = (map_bytes + 0xFFF) / 0x1000;
        let map_buf = allocate_pages(AllocateType::AnyPages, MemoryType::LOADER_DATA, map_pages)?;

        let binfo = BootInfo {
            magic: bootinfo::BOOTINFO_MAGIC,
            framebuffer: fb,
            rsdp,
            module_count: mods.len() as u64,
            modules: modules_page.as_ptr() as u64,
            memory_map: map_buf.as_ptr() as u64,
            memory_map_count: 0,
        };

        let bootinfo_page = allocate_pages(AllocateType::AnyPages, MemoryType::LOADER_DATA, 1)?;
        copy_nonoverlapping(&binfo, bootinfo_page.as_ptr() as *mut BootInfo, 1);

        let bi = bootinfo_page.as_ptr() as *mut BootInfo;

        let map = boot::exit_boot_services(None);
        let regions = map_buf.as_ptr() as *mut MemRegion;
        let mut n = 0;
        for entry in map.entries() {
            if n == map_entries {
                break;
            }
            let kind = match entry.ty {
                MemoryType::CONVENTIONAL
                | MemoryType::BOOT_SERVICES_CODE
                | MemoryType::BOOT_SERVICES_DATA => MemKind::Usable,
                MemoryType::LOADER_CODE | MemoryType::LOADER_DATA => MemKind::Loader,
                MemoryType::ACPI_RECLAIM => MemKind::AcpiReclaimable,
                _ => MemKind::Reserved,
            };

            let region = MemRegion {
                base: entry.phys_start,
                length: entry.page_count * 0x1000,
                kind,
            };

            copy_nonoverlapping(&region, regions.add(n), 1);

            n += 1;
        }
        (*bi).memory_map_count = n as u64;

        asm!(
            "mov cr3, {pml4}",
            "mov rbx, {bi}",
            "jmp {entry}",
            options(noreturn),
            pml4 = in(reg) pml4,
            bi = in(reg) bi,
            entry = in(reg) entry
        );
    }

    Ok(Status::SUCCESS)
}

#[entry]
fn loader_entry() -> Status {
    uefi::helpers::init().unwrap();

    let _ret = match loader_main() {
        Ok(_ret) => Status::SUCCESS,
        Err(e) => {
            uefi::println!("{}", e);
            return e.status();
        }
    };

    uefi::boot::stall(Duration::from_secs(5));

    Status::SUCCESS
}
