fn main() {
    println!("cargo:rerun-if-changed=../../assets/app.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("../../assets/app.ico");
    resource.set("FileDescription", "Token 额度面板");
    resource.set("ProductName", "Token 额度面板");
    resource.set("ProductVersion", &version);
    resource.set("FileVersion", &version);
    resource.set("OriginalFilename", "token-quota-rust.exe");
    resource.set("LegalCopyright", "Copyright (c) 2026 TokenQuotaWidget");
    if let Err(error) = resource.compile() {
        panic!("写入 Windows 图标与版本资源失败：{error}");
    }
}
