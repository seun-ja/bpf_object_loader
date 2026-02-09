use std::{env, path::PathBuf};

fn main() {
    pkg_config::Config::new()
        .print_system_libs(false)
        .atleast_version("1.6.2")
        .probe("libbpf")
        .unwrap();

    println!("cargo:rerun-if-changed=libebpf.h");

    let bindings = bindgen::Builder::default()
        .header("libebpf.h")
        .clang_arg("-I/opt/homebrew/include")
        .allowlist_function("bpf_object__load")
        .allowlist_function("bpf_object__open")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}
