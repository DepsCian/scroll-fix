use evdev::{uinput::VirtualDevice, AbsoluteAxisCode, UinputAbsSetup, Device};
use std::io::Result;

pub fn mk(dev: &Device) -> Result<VirtualDevice> {
    let mut b = VirtualDevice::builder()?.name(dev.name().unwrap_or("virt"));

    if let Some(keys) = dev.supported_keys() {
        b = b.with_keys(keys)?;
    }
    if let Some(rel) = dev.supported_relative_axes() {
        b = b.with_relative_axes(rel)?;
    }
    if let Some(abs) = dev.supported_absolute_axes() {
        let absinfo: Vec<_> = dev.get_absinfo()?.collect();
        for code in abs.iter() {
            if let Some(info) = absinfo.iter().find(|(c, _)| c.0 == code.0) {
                b = b.with_absolute_axis(&UinputAbsSetup::new(AbsoluteAxisCode(code.0), info.1))?;
            }
        }
    }

    b.build()
}
