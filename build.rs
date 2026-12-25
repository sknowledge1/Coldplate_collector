#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::{env, fs, io};

fn catalogues(root: &Path, out: &Path) -> io::Result<PathBuf> {
    let bundled = out.join("lang");
    if bundled.try_exists()? {
        fs::remove_dir_all(&bundled)?;
    }
    fs::create_dir(&bundled)?;
    let list = root.join("lang/LINGUAS");
    println!("cargo::rerun-if-changed={}", list.display());
    let mut embedded = String::from("&[\n");
    for code in fs::read_to_string(list)?.lines() {
        let source = root
            .join("lang")
            .join(code)
            .join("LC_MESSAGES/coldplate-collect.po");
        println!("cargo::rerun-if-changed={}", source.display());
        let folder = bundled.join(code).join("LC_MESSAGES");
        fs::create_dir_all(&folder)?;
        fs::copy(&source, folder.join("coldplate-collect.po"))?;
        embedded.push_str(&format!("    ({code:?}, include_str!({source:?})),\n"));
    }
    embedded.push_str("]\n");
    fs::write(out.join("catalogues.rs"), embedded)?;
    Ok(bundled)
}

fn main() -> io::Result<()> {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("set by Cargo"));
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("set by Cargo"));
    let lang = catalogues(&root, &out)?;

    let config = slint_build::CompilerConfiguration::new()
        .with_edition((1, 18))
        .with_default_translation_context(slint_build::DefaultTranslationContext::None)
        .with_style("fluent".into())
        .with_bundled_translations(&lang);
    let generated = out.join("collector.rs");
    let window = root.join("src/collector.slint");
    let sources = slint_build::compile_with_output_path(window, &generated, config)
        .expect("the collector window compiles");
    for path in sources.into_iter().filter(|path| !path.starts_with(&lang)) {
        println!("cargo::rerun-if-changed={}", path.display());
    }
    for name in [
        "SLINT_STYLE",
        "SLINT_FONT_SIZES",
        "SLINT_SCALE_FACTOR",
        "SLINT_ASSET_SECTION",
        "SLINT_EMBED_RESOURCES",
        "SLINT_EMIT_DEBUG_INFO",
        "SLINT_LIVE_PREVIEW",
        "SLINT_BUNDLE_TRANSLATIONS",
        "SLINT_COMPILER_DENY_WARNINGS",
    ] {
        println!("cargo::rerun-if-env-changed={name}");
    }
    println!(
        "cargo::rustc-env=SLINT_INCLUDE_GENERATED={}",
        generated.display()
    );
    Ok(())
}
