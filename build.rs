//! Embeds the icon and version info into the Windows executable.

use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let var = |name: &str| std::env::var(name).unwrap_or_default();
    let (major, minor, patch, version) = (
        var("CARGO_PKG_VERSION_MAJOR"),
        var("CARGO_PKG_VERSION_MINOR"),
        var("CARGO_PKG_VERSION_PATCH"),
        var("CARGO_PKG_VERSION"),
    );
    let icon = Path::new(&var("CARGO_MANIFEST_DIR")).join("assets").join("icon.ico");
    let icon = icon.display().to_string().replace('\\', "\\\\");

    let rc = format!(
        r#"#include <winver.h>
1 ICON "{icon}"
VS_VERSION_INFO VERSIONINFO
FILEVERSION {major},{minor},{patch},0
PRODUCTVERSION {major},{minor},{patch},0
FILEOS VOS_NT_WINDOWS32
FILETYPE VFT_APP
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "CompanyName", "CfxLens Contributors"
      VALUE "FileDescription", "CfxLens - FiveM & RedM server browser"
      VALUE "FileVersion", "{version}"
      VALUE "InternalName", "cfxlens"
      VALUE "LegalCopyright", "MIT License"
      VALUE "OriginalFilename", "CfxLens.exe"
      VALUE "ProductName", "CfxLens"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0409, 1200
  END
END
"#
    );
    let path = Path::new(&var("OUT_DIR")).join("app.rc");
    if let Err(e) = std::fs::write(&path, rc) {
        println!("cargo:warning=could not write resource file: {e}");
        return;
    }
    if let Err(e) = embed_resource::compile(&path, embed_resource::NONE).manifest_optional() {
        println!("cargo:warning=Windows resources not embedded: {e}");
    }
}
