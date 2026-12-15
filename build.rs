fn main() {
    println!("cargo:rerun-if-changed=assets/veloce.rc");
    println!("cargo:rerun-if-changed=assets/veloce.ico");
    #[cfg(windows)]
    {
        if std::path::Path::new("assets/veloce.ico").exists() {
            let _ = embed_resource::compile("assets/veloce.rc", embed_resource::NONE);
        }
        copy_webview2_loader();
    }
}

#[cfg(windows)]
fn copy_webview2_loader() {
    use std::{env, fs, path::PathBuf};

    let Ok(out_dir) = env::var("OUT_DIR").map(PathBuf::from) else {
        return;
    };
    // OUT_DIR is target/<profile>/build/veloce-browser/<hash>/out (or .../veloce-browser-<hash>/out)
    let Some(profile_dir) = out_dir.ancestors().find(|p| p.join("build").is_dir()) else {
        return;
    };
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => "x64",
        Ok("aarch64") => "arm64",
        Ok("x86") => "x86",
        _ => "x64",
    };

    let build_dir = profile_dir.join("build");
    let mut found_dll: Option<PathBuf> = None;

    if let Ok(entries) = fs::read_dir(&build_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if name == "webview2-com-sys" {
                if let Ok(subs) = fs::read_dir(&path) {
                    for sub in subs.flatten() {
                        let cand = sub.path().join("out").join(arch).join("WebView2Loader.dll");
                        if cand.is_file() {
                            found_dll = Some(cand);
                            break;
                        }
                    }
                }
            } else if name.starts_with("webview2-com-sys-") {
                let cand = path.join("out").join(arch).join("WebView2Loader.dll");
                if cand.is_file() {
                    found_dll = Some(cand);
                }
            }
            if found_dll.is_some() {
                break;
            }
        }
    }

    if let Some(src) = found_dll {
        let dest = profile_dir.join("WebView2Loader.dll");
        let _ = fs::copy(&src, &dest);
        let deps_dir = profile_dir.join("deps");
        if deps_dir.is_dir() {
            let _ = fs::copy(&src, deps_dir.join("WebView2Loader.dll"));
        }
    }
}
