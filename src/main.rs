#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
mod device;
#[cfg(not(all(target_os = "linux", target_arch = "aarch64")))]
mod preview;

fn main() -> std::io::Result<()> {
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    {
        device::run()
    }
    #[cfg(not(all(target_os = "linux", target_arch = "aarch64")))]
    {
        preview::run()
    }
}
