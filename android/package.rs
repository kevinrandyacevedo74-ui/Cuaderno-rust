// Compilar con rustc --edition=2024 android/package.rs -o target/package
use std::{env, fs, path::PathBuf, process::Command};
fn run(cmd: &mut Command) {
    let ok = cmd.status().unwrap_or_else(|e| panic!("{cmd:?}: {e}"));
    assert!(ok.success(), "{cmd:?}");
}
fn main() {
    let sdk = PathBuf::from(env::var_os("ANDROID_HOME").expect("ANDROID_HOME"));
    let ndk = PathBuf::from(env::var_os("ANDROID_NDK_HOME").expect("ANDROID_NDK_HOME"));
    let tools = env::var_os("BUILD_TOOLS")
        .map(PathBuf::from)
        .unwrap_or_else(|| sdk.join("build-tools/35.0.0"));
    let platform = env::var_os("ANDROID_JAR")
        .map(PathBuf::from)
        .unwrap_or_else(|| sdk.join("platforms/android-35/android.jar"));
    let unsigned = env::args().nth(1).as_deref() == Some("--unsigned");
    let out = PathBuf::from("target/apk");
    fs::create_dir_all(&out).unwrap();
    run(Command::new(tools.join("aapt2")).args([
        "compile",
        "--dir",
        "android/res",
        "-o",
        "target/apk/res.zip",
    ]));
    run(Command::new(tools.join("aapt2"))
        .args(["link", "-I"])
        .arg(platform)
        .args([
            "--manifest",
            "android/AndroidManifest.xml",
            "-A",
            "android/assets",
            "-o",
            "target/apk/base.apk",
            "target/apk/res.zip",
        ]));
    for (target, abi, cc) in [
        ("x86_64-linux-android", "x86_64", "x86_64-linux-android"),
        (
            "aarch64-linux-android",
            "arm64-v8a",
            "aarch64-linux-android",
        ),
        (
            "armv7-linux-androideabi",
            "armeabi-v7a",
            "armv7a-linux-androideabi",
        ),
    ] {
        let linker = ndk.join(format!(
            "toolchains/llvm/prebuilt/linux-x86_64/bin/{cc}26-clang"
        ));
        run(Command::new("cargo")
            .args([
                "build",
                "--release",
                "--locked",
                "--lib",
                "--target",
                target,
            ])
            .env(
                format!(
                    "CARGO_TARGET_{}_LINKER",
                    target.to_uppercase().replace('-', "_")
                ),
                linker,
            )
            .env("RUSTFLAGS", "-C link-arg=-Wl,-z,max-page-size=16384"));
        let dir = format!("lib/{abi}");
        fs::create_dir_all(out.join(&dir)).unwrap();
        let lib = format!("{dir}/libcuaderno.so");
        fs::copy(
            format!("target/{target}/release/libcuaderno.so"),
            out.join(&lib),
        )
        .unwrap();
        run(Command::new("zip")
            .current_dir(&out)
            .args(["-q", "-0", "base.apk", &lib]));
    }
    run(Command::new(tools.join("zipalign")).args([
        "-f",
        "-P",
        "16",
        "4",
        "target/apk/base.apk",
        "target/apk/aligned.apk",
    ]));
    if unsigned {
        let output = "target/Cuaderno-0.3.0-unsigned.apk";
        fs::copy("target/apk/aligned.apk", output).unwrap();
        run(Command::new(tools.join("zipalign")).args(["-c", "-P", "16", "4", output]));
        return;
    }
    let key = env::var_os("CUADERNO_KEYSTORE").expect("CUADERNO_KEYSTORE");
    env::var("CUADERNO_PASSWORD").expect("CUADERNO_PASSWORD");
    let apk = "target/Cuaderno-0.3.0.apk";
    run(Command::new(tools.join("apksigner"))
        .args(["sign", "--ks"])
        .arg(key)
        .args([
            "--ks-pass",
            "env:CUADERNO_PASSWORD",
            "--out",
            apk,
            "target/apk/aligned.apk",
        ]));
    run(Command::new(tools.join("apksigner")).args(["verify", "--verbose", "--print-certs", apk]));
    run(Command::new(tools.join("zipalign")).args(["-c", "-P", "16", "4", apk]));
}
