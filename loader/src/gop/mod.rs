use bootinfo::FbInfo;
use uefi::{
    Result,
    prelude::*,
    proto::console::gop::{GraphicsOutput, PixelFormat},
};

pub fn get_framebuffer() -> Result<bootinfo::FbInfo> {
    let handle = boot::get_handle_for_protocol::<GraphicsOutput>()?;
    let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(handle)?;
    let modeinfo = gop.current_mode_info();
    let (width, height) = modeinfo.resolution();
    let pformat = modeinfo.pixel_format();
    let bpp = if pformat == PixelFormat::Rgb || pformat == PixelFormat::Bgr {
        32
    } else {
        return Err(Status::UNSUPPORTED.into());
    };

    let pitch = modeinfo.stride() * 4;
    let fbinfo = FbInfo {
        phys: gop.frame_buffer().as_mut_ptr() as u64,
        width: width as u32,
        height: height as u32,
        bpp,
        pitch: pitch as u32,
    };

    Ok(fbinfo)
}
