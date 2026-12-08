use alloc::boxed::Box;
use alloc::vec::Vec;
use bootinfo::Module;
use uefi::boot::{self, AllocateType, MemoryType};

use crate::LoaderError;
use crate::config::Config;
use crate::disk;

pub fn load_modules(conf: &Config) -> Result<Vec<Module>, LoaderError> {
    let mut mods: Vec<Module> = Vec::new();
    for m in &conf.modules {
        let guid = uefi::Guid::try_parse(&m.partition).unwrap();
        let part = disk::find_partition(guid)?;
        let fs = ext4_view::Ext4::load(Box::new(disk::DiskReader::open(part)?))?;
        let bytes = fs.read(m.path.as_str())?;

        let pages = (bytes.len() + 0xFFF) / 0x1000;

        let dst = boot::allocate_pages(AllocateType::AnyPages, MemoryType::LOADER_DATA, pages)?;

        unsafe {
            core::ptr::copy_nonoverlapping(bytes.as_ptr(), dst.as_ptr(), bytes.len());
        }

        mods.push(Module {
            phys: dst.as_ptr() as u64,
            size: bytes.len() as u64,
        });
    }
    Ok(mods)
}
