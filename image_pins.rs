use super::Image;

pub(super) fn select(target: &str) -> Image {
    match target {
        "aarch64-apple-darwin" => Image {
            key: "DEP_COAKKA_RUNTIME_RUST_NATIVE_MACOS_AARCH64_ROOT",
            path: "native/macos-aarch64/libcoakka_runtime_v2.dylib",
            bytes: 5994088,
            sha256: "dfdbc6a5998eee07be2f6c1e4cdfda386f2afbf8f476a2aef984537520322764",
        },
        "x86_64-unknown-linux-gnu" => Image {
            key: "DEP_COAKKA_RUNTIME_RUST_NATIVE_LINUX_X86_64_ROOT",
            path: "native/linux-x86_64/libcoakka_runtime_v2.so",
            bytes: 7897584,
            sha256: "71729e8c8291b77fa70fa2022ec4643886106031b84cd1d3307a676aef8a6f2f",
        },
        "aarch64-unknown-linux-gnu" => Image {
            key: "DEP_COAKKA_RUNTIME_RUST_NATIVE_LINUX_AARCH64_ROOT",
            path: "native/linux-aarch64/libcoakka_runtime_v2.so",
            bytes: 8091296,
            sha256: "4f428b1dcae65c789cd0af46b9c953e405b0073230aa782811b4f9685b70096e",
        },
        "x86_64-pc-windows-msvc" => Image {
            key: "DEP_COAKKA_RUNTIME_RUST_NATIVE_WINDOWS_X86_64_ROOT",
            path: "native/windows-x86_64/libcoakka_runtime_v2.dll",
            bytes: 7683072,
            sha256: "c155a8d6d44f3bdf16e1328f1f3b89045b7b034fe2e9e52ed29c3e67e36f8660",
        },
        "aarch64-pc-windows-msvc" => Image {
            key: "DEP_COAKKA_RUNTIME_RUST_NATIVE_WINDOWS_AARCH64_ROOT",
            path: "native/windows-aarch64/libcoakka_runtime_v2.dll",
            bytes: 6555136,
            sha256: "cdce8abc16bf679bc6d5831fed190cc609b56908ca7eda62ffb353ede1b14b6a",
        },
        _ => panic!("unsupported Runtime target {target}"),
    }
}
