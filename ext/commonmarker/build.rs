fn main() {
    let target = std::env::var("TARGET").unwrap_or_default();
    if target.contains("windows-gnu") {
        // Ruby statically bundles Oniguruma in its Windows library (libx64-ucrt-ruby*.a),
        // which collides with onig_sys pulled in by comrak's syntect dependency.
        // Allow the linker to resolve duplicates by picking the first definition.
        println!("cargo:rustc-link-arg=-Wl,--allow-multiple-definition");

        // Rust 1.100+ no longer imports WaitOnAddress/WakeByAddress{All,Single} from
        // api-ms-win-core-synch-l1-2-0.dll directly; it leaves them to the linker, which
        // takes the first import library that defines them. The mingw-w64 7.0 toolchain
        // in the rb-sys x64-mingw-ucrt image still lists them in libkernel32.a even
        // though KERNEL32.dll has never exported them, so the extension failed to load
        // with "The specified procedure could not be found" (#513).
        //
        // Search libsynchronization.a, which binds them to the API-set DLL that exports
        // them, ahead of std's own `-lkernel32`, and mark the three imports undefined up
        // front so the linker pulls them from that archive even when the referencing
        // std code only arrives later in an rlib (i.e. in builds without LTO).
        //
        // Drop these flags once rb-sys ships images built on rake-compiler-dock >= 1.13:
        // its xpack mingw-w64-gcc 12.4 toolchain (rake-compiler/rake-compiler-dock#204,
        // mingw-w64 12.0) no longer lists these functions in libkernel32.a, and std then
        // binds them to the right DLL on its own.
        println!("cargo:rustc-link-lib=synchronization");
        for symbol in ["WaitOnAddress", "WakeByAddressAll", "WakeByAddressSingle"] {
            println!("cargo:rustc-link-arg=-Wl,--undefined=__imp_{symbol}");
        }
    }
}
