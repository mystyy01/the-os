#![no_std]
#![no_main]

extern crate alloc;
use core::time::Duration;

use uefi::prelude::*;

mod config;
mod error;
use error::LoaderError;

fn loader_main() -> Result<Status, LoaderError> {
    config::load_config()?;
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
