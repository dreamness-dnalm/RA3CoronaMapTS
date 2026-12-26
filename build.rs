use std::{fs, path::Path};
fn main() {
    for path in ["recipes", "metadata/api.json"] {
        println!("cargo:rerun-if-changed={path}");
    }
    let mut recipes: Vec<_> = fs::read_dir("recipes")
        .expect("recipes")
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|s| s == "json"))
        .collect();
    recipes.sort();
    let data: Vec<_> = recipes
        .iter()
        .map(|p| fs::read_to_string(p).unwrap())
        .collect();
    let api = fs::read_to_string("metadata/api.json").expect("metadata/api.json");
    fs::write(
        Path::new(&std::env::var("OUT_DIR").unwrap()).join("catalog.rs"),
        format!("({api:?}, &{data:?})"),
    )
    .unwrap();
    let mut c = cc::Build::new();
    c.include("vendor/lua/include")
        .include("vendor/lua/src")
        .warnings(false);
    for entry in fs::read_dir("vendor/lua/src").unwrap() {
        let p = entry.unwrap().path();
        if !p.ends_with("ldo.c") && p.extension() == Some("c".as_ref()) {
            c.file(p);
        }
    }
    for name in ["lauxlib.c", "lbaselib.c", "lmathlib.c", "lstrlib.c"] {
        c.file(Path::new("vendor/lua/src/lib").join(name));
    }
    c.file("parser.c");
    println!("cargo:rerun-if-changed=parser.c");
    c.compile("lua4");
    println!("cargo:rerun-if-changed=vendor/lua");

    println!("cargo:rerun-if-changed=stdlib/order.txt");
    println!("cargo:rerun-if-changed=stdlib/enums");
    println!("cargo:rerun-if-changed=stdlib/modules");
    for path in ["stdlib/helpers", "stdlib/objects", "stdlib/utils"] {
        println!("cargo:rerun-if-changed={path}");
    }
    let mut ports = Vec::new();
    let mut migrations = String::from("&[");
    let mut table = String::from("&[");
    for line in fs::read_to_string("stdlib/order.txt").unwrap().lines() {
        let (phase, path) = line.split_once(' ').unwrap();
        let stem = Path::new(path).file_stem().unwrap().to_str().unwrap();
        let dir = if path.starts_with("lib/object/") {
            "objects"
        } else if path.starts_with("lib/helper/") {
            "helpers"
        } else if path.starts_with("lib/basic_util/") {
            "utils"
        } else if path.starts_with("lib/enums/") {
            "enums"
        } else {
            "modules"
        };
        let port = format!("stdlib/{dir}/{stem}.ts");
        if Path::new(&port).is_file() {
            let stem = if stem == "RamdomHelper" {
                "RandomHelper"
            } else {
                stem
            };
            ports.push(port.clone());
            migrations.push_str(&format!("({path:?},{stem:?},include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"),\"/{port}\"))),"));
        }
        table.push_str(&format!("({phase:?},{path:?},include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"),\"/stdlib/{path}\")) as &[u8]),"));
    }
    fs::write(
        Path::new(&std::env::var("OUT_DIR").unwrap()).join("ports.rs"),
        format!("&{ports:?}"),
    )
    .unwrap();
    migrations.push(']');
    fs::write(
        Path::new(&std::env::var("OUT_DIR").unwrap()).join("migrations.rs"),
        migrations,
    )
    .unwrap();
    table.push(']');
    fs::write(
        Path::new(&std::env::var("OUT_DIR").unwrap()).join("library.rs"),
        table,
    )
    .unwrap();
}
