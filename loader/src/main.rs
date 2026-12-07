#![no_std]
#![no_main]

use core::time::Duration;

use uefi::prelude::*;

#[entry]
fn loader_main() -> Status {
    uefi::helpers::init().unwrap();
    uefi::println!("Hello world!");
    uefi::boot::stall(Duration::from_secs(5));
    Status::SUCCESS
}
