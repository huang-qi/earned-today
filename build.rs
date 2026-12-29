use base64::{engine::general_purpose::STANDARD, Engine as _};
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=src/album");
    println!("cargo:rerun-if-changed=resources/album");
    println!("cargo:rerun-if-changed=assets/icon/coin.svg");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let dir = std::path::Path::new("resources/album");
    let mut art = String::new();
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    files.sort();
    for file in files {
        if file.extension().is_some_and(|e| e == "webp") {
            let id = file.file_stem().unwrap().to_str().unwrap();
            art.push_str(&format!(
                "'{id}':'data:image/webp;base64,{}',",
                STANDARD.encode(fs::read(&file).unwrap())
            ));
        }
    }
    let edition = std::path::Path::new("resources/album/pond");
    let finishes = edition.join("finishes");
    println!("cargo:rerun-if-changed=resources/album/pond/illustrations");
    println!("cargo:rerun-if-changed=resources/album/pond/finishes");
    let mut style = fs::read_to_string(finishes.join("face.css")).unwrap();
    for name in ["PondTitle", "PondText"] {
        let f = format!("fonts/{name}.ttf");
        let src = STANDARD.encode(fs::read(finishes.join(&f)).unwrap());
        style = style.replace(&f, &format!("data:font/ttf;base64,{src}"));
    }
    let mut notices = String::new();
    for name in ["MaShanZheng", "NotoSansSC"] {
        notices
            .push_str(&fs::read_to_string(finishes.join(format!("fonts/{name}-OFL.txt"))).unwrap());
    }
    let mut code = String::from("const pondEdition=(()=>{\n");
    for name in ["cards", "lettering", "surface", "face"] {
        code.push_str(&fs::read_to_string(finishes.join(format!("{name}.js"))).unwrap());
        code.push_str("\n;\n");
    }
    // Large illustrations stay out of the initial WebKit page. A new
    // collection snapshot carries the images for owned cards only.
    let batch = dir.join("shift");
    code.push_str("return {cards:pondSamples,shift:");
    code.push_str(&fs::read_to_string(batch.join("index.json")).unwrap());
    code.push_str(",type:CardType,finish:CardFinish,face:CardFace}})();");
    let mut sources = String::from("&[");
    for (folder, ext, media) in [
        (edition.join("illustrations"), "png", "png"),
        (batch, "webp", "webp"),
    ] {
        let mut files: Vec<_> = fs::read_dir(&folder)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|s| s == ext))
            .collect();
        files.sort();
        for path in files {
            let name = path.file_stem().unwrap().to_str().unwrap();
            let (role, no) = name
                .rsplit_once('-')
                .expect("illustration must end with a card number");
            let role = if role == "pond-cat" { "cat" } else { role };
            let data = STANDARD.encode(fs::read(&path).unwrap());
            let url = format!("data:image/{media};base64,{data}");
            sources.push_str(&format!("({name:?},{role:?},{no:?},{url:?}),"));
        }
    }
    sources.push(']');
    fs::write(out.join("print_sources.rs"), sources).unwrap();
    let html = fs::read_to_string("src/album/index.html")
        .unwrap()
        .replace(
            "/*STYLE*/",
            &fs::read_to_string("src/album/style.css").unwrap(),
        )
        .replace(
            "/*CARDS*/",
            &fs::read_to_string("src/album/render.js").unwrap(),
        )
        .replace(
            "/*ALBUM*/",
            &fs::read_to_string("src/album/view.js").unwrap(),
        )
        .replace(
            "__DECK__",
            &fs::read_to_string(dir.join("index.json")).unwrap(),
        )
        .replace(
            "__ICON__",
            &STANDARD.encode(fs::read("assets/icon/coin.svg").unwrap()),
        )
        .replace("/*EDITION_STYLE*/", &style)
        .replace("__NOTICES__", &notices)
        .replace("/*SHEETS*/", &art)
        .replace("/*EDITION*/", &code);
    fs::write(out.join("album.html"), html).unwrap();
    if env::var("CARGO_CFG_TARGET_OS").unwrap() == "macos" {
        println!("cargo:rustc-link-search=native=/opt/homebrew/lib");
        println!("cargo:rustc-link-search=native=/usr/local/lib");
        let obj = out.join("window.o");
        assert!(Command::new("clang")
            .args(["-fobjc-arc", "-O2", "-c", "src/album/window.m", "-o"])
            .arg(&obj)
            .status()
            .unwrap()
            .success());
        assert!(Command::new("ar")
            .arg("rcs")
            .arg(out.join("libalbum.a"))
            .arg(obj)
            .status()
            .unwrap()
            .success());
        println!("cargo:rustc-link-search=native={}", out.display());
        println!("cargo:rustc-link-lib=static=album");
        for framework in ["Cocoa", "WebKit", "UniformTypeIdentifiers"] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
    }
}
