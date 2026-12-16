//! Gives the Windows executable its icon and its name, which the Explorer, the taskbar and the Task
//! Manager show. The packages of the other platforms hold them beside the executable.

fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(windows)]
    embed_resources()?;
    Ok(())
}

#[cfg(windows)]
fn embed_resources() -> std::io::Result<()> {
    const ICON: &str = "../../packaging/windows/app.ico";
    println!("cargo:rerun-if-changed={ICON}");
    winresource::WindowsResource::new()
        .set_icon(ICON)
        .set("ProductName", "Dashi")
        .set("FileDescription", "Dashi")
        .compile()
}
