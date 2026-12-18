//! Standalone runner for the Bento 2.0 3-Flow Component Gallery.
//!
//! Run on Windows with:
//! `cargo run --example component_gallery`

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;

#[cfg(target_os = "windows")]
fn main() -> impl std::process::Termination {
    use nsh_platform_windows::{AppOptions, AppSource, Root, run_app};

    run_app(
        AppSource::Rust(Root::of::<app::ComponentGallery>()),
        AppOptions {
            title: "Bento 2.0 Component Gallery".to_owned(),
            app_id: "com.xcmm.bento.gallery".to_owned(),
            size: (1180, 760),
            ..Default::default()
        },
    )
}

#[cfg(not(target_os = "windows"))]
fn main() {
    println!(
        "Bento 2.0 Component Gallery desktop preview is configured for Windows; \
         run `cargo test --test gallery_headless` to exercise all 3 flows headlessly."
    );
}
