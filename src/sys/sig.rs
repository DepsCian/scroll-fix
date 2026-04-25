use std::sync::{
    atomic::{AtomicBool, Ordering::Relaxed},
    Arc,
};

pub type Flag = Arc<AtomicBool>;

pub fn init() -> std::io::Result<Flag> {
    let f = Arc::new(AtomicBool::new(false));
    let c = Arc::clone(&f);
    ctrlc::set_handler(move || {
        c.store(true, Relaxed);
    }).map_err(|e| std::io::Error::other(e))?;
    Ok(f)
}
