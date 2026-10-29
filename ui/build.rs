// Compiles the .slint UI into Rust for the STM32F411RE + 1.69" 240x280 panel.
//
// Without this build script nothing in ui/ui/ was ever compiled: `slint::include_modules!()`
// has nothing to include, and the fonts/icons can't be loaded at runtime on a no_std target.

fn main() {
    let config = slint_build::CompilerConfiguration::new()
        // Pre-render every font size the UI uses into glyph bitmaps and every SVG into a
        // texture, all stored in flash. On the MCU there is no file system and no font engine.
        .embed_resources(slint_build::EmbedResourcesKind::EmbedForSoftwareRenderer)
        // 1 logical px == 1 panel pixel. The .slint files are laid out in panel pixels
        // (240x280), and glyphs are baked at exactly the sizes they are drawn at.
        .with_scale_factor(1.0);

    slint_build::compile_with_config("ui/app-window.slint", config).unwrap();
}
