use evdev::Device;
use std::io::{ErrorKind, Result};

pub struct Dev {
    inner: Device,
}

impl Dev {
    pub fn open(path: &str) -> Result<Self> {
        match Device::open(path) {
            Err(e) if e.kind() == ErrorKind::PermissionDenied => {
                eprintln!("EACCES: {}", path);
                std::process::exit(77);
            }
            r => r.map(|inner| Self { inner }),
        }
    }

    pub fn grab(&mut self) -> Result<()> {
        self.inner.grab()
    }

    pub fn ungrab(&mut self) -> Result<()> {
        self.inner.ungrab()
    }

    pub fn fetch_events(&mut self) -> Result<evdev::FetchEventsSynced<'_>> {
        self.inner.fetch_events()
    }

    pub fn inner(&self) -> &Device {
        &self.inner
    }
}
