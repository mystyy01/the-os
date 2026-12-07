use crate::error::LoaderError;
use alloc::string::String;
use uefi::prelude::*;

pub mod parser;

pub struct Config {}
pub fn load_config() -> Result<Config, LoaderError> {
    let mut fs = uefi::fs::FileSystem::new(uefi::boot::get_image_file_system(
        uefi::boot::image_handle(),
    )?);

    let conf_src: String = fs.read_to_string(cstr16!("\\the-os\\boot.cfg"))?;

    let config = parser::parse(conf_src)?;

    Ok(Config {})
}
