use uefi::Result;
use uefi::prelude::*;
use uefi::table::cfg::ConfigTableEntry;

pub fn get_rsdp() -> Result<u64> {
    let rsdp = uefi::system::with_config_table(|entries| {
        for e in entries {
            if e.guid == ConfigTableEntry::ACPI2_GUID {
                return Some(e.address as u64);
            }
        }
        None
    });
    match rsdp {
        Some(addr) => Ok(addr),
        None => Err(Status::NOT_FOUND.into()),
    }
}
