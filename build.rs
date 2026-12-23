fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/atlas.ico");
        if let Err(err) = res.compile() {
            println!("cargo:warning=failed to compile Windows icon resource: {err}");
        }
    }
}
