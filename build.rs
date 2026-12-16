fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icon.ico");

    #[cfg(windows)]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
            let mut res = winres::WindowsResource::new();
            if std::path::Path::new("assets/icon.ico").exists() {
                res.set_icon("assets/icon.ico");
            }
            res.set(
                "FileDescription",
                "Antigravity SmartDNS Desktop Control Center (FA/EN)",
            );
            res.set("ProductName", "ANTIGRAVITY-SMARTDNS-DESKTOP");
            res.set("OriginalFilename", "antigravity-smartdns-desktop.exe");
            res.set(
                "LegalCopyright",
                "Copyright (c) 2026 naderloocodelab & Antigravity Contributors",
            );
            let ver = std::env::var("CARGO_PKG_VERSION").expect("Cargo package version");
            res.set("FileVersion", &ver);
            res.set("ProductVersion", &ver);

            res.set_manifest(
                r#"
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<dependency>
    <dependentAssembly>
        <assemblyIdentity
            type="win32"
            name="Microsoft.Windows.Common-Controls"
            version="6.0.0.0"
            processorArchitecture="*"
            publicKeyToken="6595b64144ccf1df"
            language="*" />
    </dependentAssembly>
</dependency>
<trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
        <requestedPrivileges>
            <requestedExecutionLevel level="asInvoker" uiAccess="false" />
        </requestedPrivileges>
    </security>
</trustInfo>
</assembly>
"#,
            );
            res.compile()
                .expect("Windows resources/manifest compilation failed");
        }
    }
}
