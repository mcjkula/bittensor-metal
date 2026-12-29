//! Translates the header's types and macros, and lists its functions.

use std::cell::RefCell;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::{env, fs};

use bindgen::callbacks::{ItemInfo, ItemKind, ParseCallbacks};

/// Collects the name of every function the header declares.
#[derive(Debug)]
struct Declared(Rc<RefCell<Vec<String>>>);

impl ParseCallbacks for Declared {
    fn generated_name_override(&self, item: ItemInfo<'_>) -> Option<String> {
        if matches!(item.kind, ItemKind::Function) && item.name.starts_with("bt_") {
            self.0.borrow_mut().push(item.name.to_owned());
        }
        None
    }
}

fn main() {
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    let include_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../include");
    let header = include_dir.join("bittensor.h");
    println!("cargo::rerun-if-changed={}", header.display());
    let wrapper = concat!(
        "#include \"bittensor.h\"\n",
        "enum {\n",
        "    BT_EVAL_TIMELOCK_QUICKNET_GENESIS_TIME = BT_TIMELOCK_QUICKNET_GENESIS_TIME,\n",
        "    BT_EVAL_TIMELOCK_QUICKNET_PERIOD = BT_TIMELOCK_QUICKNET_PERIOD,\n",
        "    BT_EVAL_SUBTENSOR_VERSIONED_ORDER_BYTES = BT_SUBTENSOR_VERSIONED_ORDER_BYTES,\n",
        "    BT_EVAL_SUBTENSOR_VERSIONED_ORDER_ALIGNMENT = BT_SUBTENSOR_VERSIONED_ORDER_ALIGNMENT,\n",
        "};\n",
    );
    let declared = Rc::new(RefCell::new(Vec::new()));
    bindgen::Builder::default()
        .header_contents("binding.h", wrapper)
        .clang_arg(format!("-I{}", include_dir.to_str().expect("the checkout path is UTF-8")))
        .clang_arg("-std=c11")
        .clang_arg("-DBT_STATIC")
        .allowlist_type("Bt.*")
        .allowlist_var("BT_.*")
        .allowlist_function("bt_.*")
        .layout_tests(false)
        .parse_callbacks(Box::new(Declared(Rc::clone(&declared))))
        .generate()
        .expect("bindgen translates the header")
        .write_to_file(output.join("header.rs"))
        .expect("OUT_DIR is writable");
    let mut names = declared.take();
    names.sort_unstable();
    names.dedup();
    let mut list = String::from("&[\n");
    let mut pointers = String::from("&[\n");
    for name in &names {
        writeln!(list, "    \"{name}\",").expect("writing to a String succeeds");
        writeln!(pointers, "    (\"{name}\", header::{name} as *const ()),")
            .expect("writing to a String succeeds");
    }
    list.push(']');
    pointers.push(']');
    fs::write(output.join("declared.rs"), list).expect("OUT_DIR is writable");
    fs::write(output.join("declared_pointers.rs"), pointers).expect("OUT_DIR is writable");
}
