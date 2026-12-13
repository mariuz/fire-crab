// Compiles cpp/bridge.cpp and every cpp/snippets/*.cpp with the Firebird
// headers and links the Firebird client library. With no Firebird on the
// box the crate still builds: `fc_cxx_off` is set and every call answers
// "not available" (the tests then skip).
//
//   FIREBIRD_INCLUDE  the headers            (default /opt/firebird/include)
//   FIREBIRD_LIB      where libfbclient is   (default /opt/firebird/lib)
//   FIREBIRD_BUILD    a CONFIGURED AND BUILT Firebird source tree, optional
//                     (qa/fbsrc-build.sh makes one). With it the snippets
//                     in cpp/internal/ are compiled too - as the engine is
//                     compiled, against the tree's headers - and linked
//                     with the engine's own objects, so they can call
//                     anything under src/jrd, src/dsql, src/common.
//                     `fc_cxx_internal` is set.
//   CXX               the compiler           (default g++)
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo::rustc-check-cfg=cfg(fc_cxx_off)");
    println!("cargo::rustc-check-cfg=cfg(fc_cxx_internal)");
    for v in ["FIREBIRD_INCLUDE", "FIREBIRD_LIB", "FIREBIRD_BUILD", "CXX"] {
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
    // the engine-internal side: a tree with its generated headers and the
    // archive of the engine's objects
    let tree = std::env::var("FIREBIRD_BUILD").ok().filter(|t| !t.is_empty()).map(PathBuf::from);
    if let Some(t) = &tree {
        for need in ["src/include/gen/autoconfig.h", "temp/Release/libfcengine.a"] {
            if !t.join(need).exists() {
                panic!("FIREBIRD_BUILD={} has no {} - run qa/fbsrc-build.sh", t.display(), need);
            }
        }
    }
    let list = |dir: &str| -> Vec<PathBuf> {
        let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
            .map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "cpp")).collect())
            .unwrap_or_default();
        v.sort();
        v
    };
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let mut sources = vec![PathBuf::from("cpp/bridge.cpp")];
    sources.extend(list("cpp/snippets"));
    let public = sources.len();
    if tree.is_some() {
        sources.push(PathBuf::from("cpp/internal_support.cpp"));
        sources.extend(list("cpp/internal"));
    }
    let mut objects = Vec::new();
    for (i, src) in sources.iter().enumerate() {
        let obj = out.join(format!("{}-{}.o", i, src.file_stem().unwrap().to_string_lossy()));
        let mut c = Command::new(&cxx);
        match &tree {
            // an engine-internal file is compiled the way the engine is
            // (gen/make.platform, gen/make.defaults, gen/make.rules)
            Some(t) if i >= public => {
                c.args(["-std=c++20", "-fno-rtti", "-O1", "-g", "-fPIC", "-c"]);
                c.args(["-DLINUX", "-DAMD64", "-DFB_SEND_FLAGS=MSG_NOSIGNAL", "-DCDS_BUILD_STATIC_LIB"]);
                // the installed Firebird's root, for the linked engine
                if let Some(root) = Path::new(&lib).parent() {
                    c.arg(format!("-DFC_FIREBIRD_ROOT=\"{}\"", root.display()));
                }
                c.args(["-Wno-invalid-offsetof", "-Wno-class-memaccess", "-Wno-narrowing"]);
                for d in [
                    "src/include",
                    "src/include/gen",
                    "temp/Release/include/gen",
                    "extern/libcds",
                    "extern/boost",
                    "extern/re2",
                    "extern/libtommath",
                    "extern/libtomcrypt/src/headers",
                ] {
                    c.arg("-I").arg(t.join(d));
                }
            }
            _ => {
                c.args(["-std=c++17", "-O1", "-g", "-fPIC", "-Wall", "-c"]).arg("-I").arg(&inc);
            }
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
    if let Some(t) = &tree {
        // the engine's objects and the static libraries of its own link
        // line, as one archive; then what that line names dynamically
        let tlib = t.join("gen/Release/firebird/lib");
        println!("cargo:rustc-link-search=native={}", t.join("temp/Release").display());
        println!("cargo:rustc-link-lib=static=fcengine");
        println!("cargo:rustc-link-search=native={}", tlib.display());
        println!("cargo:rustc-link-lib=dylib=tommath");
        println!("cargo:rustc-link-lib=dylib=tomcrypt");
        println!("cargo:rustc-link-arg=-Wl,-rpath,{}", lib);
        println!("cargo:rustc-link-arg=-Wl,-rpath,{}", tlib.display());
        // a bugcheck needs a database to mark; here it is an error of the
        // snippet (cpp/internal_support.cpp)
        for sym in ["_Z12ERR_bugcheckiPKci", "_Z17ERR_soft_bugcheckiPKci", "_Z16ERR_bugcheck_msgPKc", "_Z11ERR_corrupti", "_Z9ERR_errori"] {
            println!("cargo:rustc-link-arg=-Wl,--wrap={}", sym);
        }
        println!("cargo:rustc-cfg=fc_cxx_internal");
    }
    println!("cargo:rustc-link-lib=dylib=fbclient");
    println!("cargo:rustc-link-lib=dylib=stdc++");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", lib);
}
