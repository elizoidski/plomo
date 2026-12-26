//! Collects every file of the game page into the program, and gives the exe its icon.
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::{env, fs};

fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) {
    let mut l: Vec<PathBuf> = fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())).map(|e| e.unwrap().path()).collect();
    l.sort();
    for p in l {
        if p.is_dir() { walk(&p, base, out); continue; }
        let name = p.strip_prefix(base).unwrap().components().map(|c| c.as_os_str().to_str().unwrap().to_string()).collect::<Vec<_>>().join("/");
        out.push((name, p));
    }
}
fn main() {
    let here = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let web = here.join("../web").canonicalize().expect("the web folder next to desktop");
    println!("cargo:rerun-if-changed=../web");
    println!("cargo:rerun-if-changed=fonts");
    println!("cargo:rerun-if-changed=icon");
    let mut l = vec![];
    walk(&web, &web, &mut l);
    let fonts = here.join("fonts");
    let mut f = vec![];
    walk(&fonts, &fonts, &mut f);
    l.extend(f.into_iter().map(|(n, p)| (format!("fonts/{n}"), p)));
    l.push(("icon.png".into(), here.join("icon/plomo.png")));
    // The page normally gets its fonts from the internet. Here they come from the exe.
    let page = fs::read_to_string(web.join("index.html")).unwrap();
    let a = page.find("<link rel=\"stylesheet\" href=\"https://fonts.googleapis.com").expect("the font line in index.html");
    let b = a + page[a..].find('>').unwrap() + 1;
    let page = format!("{}<link rel=\"stylesheet\" href=\"fonts/fonts.css\">\n<link rel=\"icon\" href=\"icon.png\">\n<script src=\"alive.js\"></script>{}", &page[..a], &page[b..]);
    let index = out.join("index.html");
    fs::write(&index, page).unwrap();
    let mut s = String::from("pub static FILES: &[(&str, &[u8])] = &[\n");
    for (n, p) in &l {
        let p = if n == "index.html" { &index } else { p };
        writeln!(s, "    ({n:?}, include_bytes!({:?})),", p.to_str().unwrap()).unwrap();
    }
    s += "];\n";
    fs::write(out.join("files.rs"), s).unwrap();
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let icon = here.join("icon").join(if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") { "plomo.res" } else { "plomo.o" });
        println!("cargo:rustc-link-arg-bins={}", icon.display());
    }
}
