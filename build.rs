fn main() {
    // Only run on Windows
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        
        // Set application icon (if you have one)
        // res.set_icon("assets/icon.ico");
        
        // Set application metadata
        res.set("ProductName", env!("CARGO_PKG_NAME"))
            .set("FileDescription", env!("CARGO_PKG_DESCRIPTION"))
            .set("CompanyName", env!("CARGO_PKG_AUTHORS"))
            .set("LegalCopyright", "Copyright © 2025 Ruben Artero")
            .set("OriginalFilename", "modbus-logger.exe")
            .set("InternalName", "modbus-logger");
        
        // Compile the resource
        if let Err(e) = res.compile() {
            eprintln!("Failed to compile Windows resources: {}", e);
        }
    }
    
    // Re-run if build.rs changes
    println!("cargo:rerun-if-changed=build.rs");
}
