fn main() {
    let config = slint_build::CompilerConfiguration::new().embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);
    if let Err(e) = slint_build::compile_with_config("ui/demo.slint", config) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
