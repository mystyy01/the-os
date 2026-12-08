#![no_std]
#![no_main]

extern crate alloc;
use alloc::boxed::Box;
use core::time::Duration;

use uefi::prelude::*;

mod config;
mod disk;
mod elf;
mod error;
mod gop;
mod modules;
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
