fn main() {
    let mut r = winresource::WindowsResource::new();
    r.set_icon("ikon.ico")
        .set_icon_with_id("ikon-mati.ico", "2")
        .set("ProductName", "Temaram")
        .set("FileDescription", "Temaram")
        .set("CompanyName", "Okai Wahyudi")
        .set("LegalCopyright", "Okai Wahyudi");
    r.compile().unwrap();
    println!("cargo:rerun-if-changed=ikon.ico");
    println!("cargo:rerun-if-changed=ikon-mati.ico");
}
