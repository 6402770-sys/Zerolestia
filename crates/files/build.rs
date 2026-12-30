//! The test program of this crate asks for the current common controls, as `zerolestia.exe` does in its manifest. Without
//! them Windows gives it the old ones, which lack some of the functions used here, and it does not even start.
//! A library has no manifest, so nothing of this reaches the program itself.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg=/MANIFESTDEPENDENCY:type='win32' name='Microsoft.Windows.Common-Controls' version='6.0.0.0' processorArchitecture='*' publicKeyToken='6595b64144ccf1df' language='*'");
}
