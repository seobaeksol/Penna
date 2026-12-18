//! Embeds the Windows application icon and PE `VersionInfo` into `penna.exe`.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=../../assets/icons/penna.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/icons/penna.ico");
        res.set("ProductName", "Penna");
        res.set("FileDescription", "Penna Native Markdown Viewer & Editor");
        res.set("CompanyName", "Penna Contributors");
        res.set("LegalCopyright", "Copyright (c) 2026 Penna Contributors");
        res.compile()?;
    }
    Ok(())
}
