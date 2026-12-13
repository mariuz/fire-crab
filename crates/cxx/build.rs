// Compiles cpp/bridge.cpp and every cpp/snippets/*.cpp with the Firebird
// headers and links the Firebird client library. With no Firebird on the
// box the crate still builds: `fc_cxx_off` is set and every call answers
// "not available" (the tests then skip).
//
//   FIREBIRD_INCLUDE  the headers            (default /opt/firebird/include)
//   FIREBIRD_LIB      where libfbclient is   (default /opt/firebird/lib)
//   FIREBIRD_SRC      a Firebird source tree, optional: its src/include and
//                     src are added to the include path, for a snippet
//                     that needs an engine header
//   CXX               the compiler           (default g++)
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo::rustc-check-cfg=cfg(fc_cxx_off)");
    for v in ["FIREBIRD_INCLUDE", "FIREBIRD_LIB", "FIREBIRD_SRC", "CXX"] {
        println!("cargo:rerun-if-env-changed={}", v);
    }
    println!("cargo:rerun-if-changed=cpp");
    let inc = std::env::var("FIREBIRD_INCLUDE").unwrap_or_else(|_| "/opt/firebird/include".into());
    let lib = std::env::var("FIREBIRD_LIB").unwrap_or_else(|_| "/opt/firebird/lib".into());
    let cxx = std::env::var("CXX").unwrap_or_else(|_| "g++".into());
    let off = |why: &str| {
        println!("cargo:warning=fire-crab-cxx is built WITHOUT the C++ side: {}", why);
        println!("cargo:rustc-cfg=fc_cxx_off");
    };
    if !Path::new(&inc).join("firebird/Interface.h").exists() {
        return off(&format!("no firebird/Interface.h under {} (set FIREBIRD_INCLUDE)", inc));
    }
    if !Path::new(&lib).join("libfbclient.so").exists() {
        return off(&format!("no libfbclient.so under {} (set FIREBIRD_LIB)", lib));
    }
    if Command::new(&cxx).arg("--version").output().is_err() {
        return off(&format!("no C++ compiler '{}' (set CXX)", cxx));
    }
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let mut sources = vec![PathBuf::from("cpp/bridge.cpp")];
    let mut snippets: Vec<PathBuf> = std::fs::read_dir("cpp/snippets")
        .map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "cpp")).collect())
        .unwrap_or_default();
    snippets.sort();
    sources.extend(snippets);
    let mut objects = Vec::new();
    for (i, src) in sources.iter().enumerate() {
        let obj = out.join(format!("{}-{}.o", i, src.file_stem().unwrap().to_string_lossy()));
        let mut c = Command::new(&cxx);
        c.args(["-std=c++17", "-O1", "-g", "-fPIC", "-Wall", "-c"]).arg("-I").arg(&inc);
        if let Ok(s) = std::env::var("FIREBIRD_SRC") {
            c.arg("-I").arg(Path::new(&s).join("src/include")).arg("-I").arg(Path::new(&s).join("src"));
        }
        c.arg(src).arg("-o").arg(&obj);
        let st = c.status().expect("running the C++ compiler");
        if !st.success() {
            panic!("{} failed to compile", src.display());
        }
        objects.push(obj);
    }
    let a = out.join("libfccxx.a");
    let _ = std::fs::remove_file(&a);
    let st = Command::new("ar").arg("crs").arg(&a).args(&objects).status().expect("running ar");
    assert!(st.success(), "ar failed");
    println!("cargo:rustc-link-search=native={}", out.display());
    // whole-archive: a snippet registers itself from a static initialiser
    // nothing refers to, and the linker would drop it otherwise
    println!("cargo:rustc-link-lib=static:+whole-archive=fccxx");
    println!("cargo:rustc-link-search=native={}", lib);
    println!("cargo:rustc-link-lib=dylib=fbclient");
    println!("cargo:rustc-link-lib=dylib=stdc++");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", lib);
}
