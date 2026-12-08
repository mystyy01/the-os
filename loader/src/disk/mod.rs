use crate::LoaderError;
use crate::config::ConfigError;
use crate::config::ConfigErrorKind::PartitionNotFound;
use crate::error::BoxedError;
use alloc::string::String;
use alloc::string::ToString;
use uefi::Guid;
use uefi::Handle;
use uefi::boot::ScopedProtocol;
use uefi::proto::media::disk::DiskIo;
use uefi::proto::media::partition::PartitionInfo;
use uefi::{boot, proto::media::block::BlockIO};

pub struct DiskReader {
    disk: ScopedProtocol<DiskIo>,
    media_id: u32,
}

impl DiskReader {
    pub fn open(h: Handle) -> Result<Self, LoaderError> {
        let disk = boot::open_protocol_exclusive::<DiskIo>(h)?;
        let blk = unsafe {
            boot::open_protocol::<BlockIO>(
                boot::OpenProtocolParams {
                    handle: h,
                    agent: boot::image_handle(),
                    controller: None,
                },
                boot::OpenProtocolAttributes::GetProtocol,
            )?
        };
        let media_id = blk.media().media_id();
        Ok(DiskReader { disk, media_id })
    }
}

impl ext4_view::Ext4Read for DiskReader {
    fn read(&mut self, start_byte: u64, dst: &mut [u8]) -> Result<(), BoxedError> {
        self.disk.read_disk(self.media_id, start_byte, dst)?;
        Ok(())
    }
}

pub fn find_partition(guid: Guid) -> Result<Handle, ConfigError> {
    let handles = boot::find_handles::<BlockIO>().unwrap_or_default();
    for h in handles {
        let Ok(info) = boot::open_protocol_exclusive::<PartitionInfo>(h) else {
            continue;
        };
        let Some(entry) = info.gpt_partition_entry() else {
            continue;
        };
        let part_guid = entry.unique_partition_guid;
        if part_guid == guid {
            return Ok(h);
        }
    }
    Err(ConfigError::new(PartitionNotFound(guid.to_string()), 0, 0))
}
