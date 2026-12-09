use crate::LoaderError;
use crate::config::ConfigError;
use crate::config::ConfigErrorKind::PartitionNotFound;
use crate::config::executor::PartRef;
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

pub fn find_partition(part: &PartRef) -> Result<Handle, ConfigError> {
    let handles = boot::find_handles::<BlockIO>().unwrap_or_default();
    match part {
        PartRef::PartUuid(s) => {
            let guid = uefi::Guid::try_parse(s).unwrap();
            for h in &handles {
                let Ok(info) = boot::open_protocol_exclusive::<PartitionInfo>(*h) else {
                    continue;
                };
                let Some(entry) = info.gpt_partition_entry() else {
                    continue;
                };
                let part_guid = entry.unique_partition_guid;
                if part_guid == guid {
                    return Ok(*h);
                }
            }
        }
        PartRef::FsUuid(s) => {
            for h in &handles {
                if let Some(u) = fs_uuid_of(*h)
                    && u == s.to_lowercase()
                {
                    return Ok(*h);
                }
            }
        }
    }
    let name = match part {
        PartRef::PartUuid(s) | PartRef::FsUuid(s) => s.clone(),
    };
    Err(ConfigError::new(PartitionNotFound(name), 0, 0))
}

fn fs_uuid_of(h: Handle) -> Option<String> {
    let params = boot::OpenProtocolParams {
        handle: h,
        agent: boot::image_handle(),
        controller: None,
    };
    let disk = unsafe {
        boot::open_protocol::<DiskIo>(params, boot::OpenProtocolAttributes::GetProtocol).ok()?
    };
    let blk = unsafe {
        boot::open_protocol::<BlockIO>(params, boot::OpenProtocolAttributes::GetProtocol).ok()?
    };
    let media_id = blk.media().media_id();

    let mut sb = [0u8; 1024];
    disk.read_disk(media_id, 1024, &mut sb).ok()?;

    if u16::from_le_bytes([sb[0x38], sb[0x39]]) != 0xEF53 {
        return None;
    }

    let u = &sb[0x68..0x78];
    Some(alloc::format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        u[0],
        u[1],
        u[2],
        u[3],
        u[4],
        u[5],
        u[6],
        u[7],
        u[8],
        u[9],
        u[10],
        u[11],
        u[12],
        u[13],
        u[14],
        u[15]
    ))
}
