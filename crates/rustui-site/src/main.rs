//! Génère le site (`rustui-site build <dossier>`) ou le sert en local (`rustui-site serve <dossier> [port]`).

use rustui_site::dashboards::SCREENS;
use rustui_site::highlight::highlight;
use rustui_site::lang::{BASE, Lang};
use rustui_site::pages::{REGISTRY, pages, preview};
use std::io::{self, BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::{env, fs, thread};

const DEFAULT_PORT: u16 = 4300;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["build", out] => build(Path::new(out)),
        ["serve", out] => serve(Path::new(out), DEFAULT_PORT),
        ["serve", out, port] => match port.parse() {
            Ok(port) => serve(Path::new(out), port),
            Err(_) => Err(io::Error::other(format!("port invalide : {port}"))),
        },
        _ => Err(io::Error::other("usage : rustui-site build <dossier> | serve <dossier> [port]")),
    }
}

fn build(out: &Path) -> io::Result<()> {
    let pages = pages();
    for page in &pages {
        let path = page.path();
        let path = path.strip_prefix(BASE).unwrap_or(&path).trim_start_matches('/');
        let file = if path.ends_with(".html") { out.join(path) } else { out.join(path).join("index.html") };
        fs::create_dir_all(file.parent().unwrap_or(out))?;
        fs::write(file, page.html())?;
    }
    for lang in Lang::ALL {
        for screen in SCREENS {
            let dir = out.join("preview").join(lang.code()).join(screen.slug);
            fs::create_dir_all(&dir)?;
            fs::write(dir.join("index.html"), preview(screen, lang))?;
        }
    }
    let code = out.join("code");
    fs::create_dir_all(&code)?;
    for example in &REGISTRY.examples {
        fs::write(code.join(format!("{}.rs", example.id)), &example.source)?;
        fs::write(code.join(format!("{}.html", example.id)), highlight(example.source.trim()))?;
    }
    println!("{} pages, {} exemples dans {}", pages.len(), REGISTRY.examples.len(), out.display());
    Ok(())
}

fn serve(root: &Path, port: u16) -> io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    println!("http://localhost:{port}");
    for stream in listener.incoming().flatten() {
        let root = root.to_path_buf();
        // Un navigateur qui coupe la connexion ne doit pas arrêter le serveur.
        thread::spawn(move || answer(stream, &root));
    }
    Ok(())
}

/// Fichier demandé, ou `None` si le chemin sort du dossier servi.
fn resolve(root: &Path, url: &str) -> Option<PathBuf> {
    let path = Path::new(url.split(['?', '#']).next()?.trim_start_matches('/'));
    if !path.components().all(|c| matches!(c, Component::Normal(_))) {
        return None;
    }
    let file = root.join(path);
    Some(if file.is_dir() { file.join("index.html") } else { file })
}

fn answer(mut stream: TcpStream, root: &Path) -> io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request = String::new();
    reader.read_line(&mut request)?;
    let mut header = String::new();
    while reader.read_line(&mut header)? > "\r\n".len() {
        header.clear();
    }
    let url = request.split_whitespace().nth(1).unwrap_or("/");
    let found = resolve(root, url).and_then(|file| fs::read(&file).ok().map(|body| (file, body)));
    let (status, file, body) = match found {
        Some((file, body)) => ("200 OK", file, body),
        None => {
            let page = if url.starts_with("/fr/") { "fr/404.html" } else { "404.html" };
            ("404 Not Found", PathBuf::from(page), fs::read(root.join(page)).unwrap_or_default())
        }
    };
    let kind = match file.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css",
        Some("js") => "text/javascript",
        Some("wasm") => "application/wasm",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("woff2") => "font/woff2",
        _ => "text/plain; charset=utf-8",
    };
    let length = body.len();
    write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: {kind}\r\ncontent-length: {length}\r\ncache-control: no-cache\r\nconnection: close\r\n\r\n"
    )?;
    stream.write_all(&body)
}

#[cfg(test)]
mod tests {
    use super::resolve;
    use std::path::Path;

    #[test]
    fn le_serveur_ne_sort_pas_de_son_dossier() {
        let root = Path::new("site");
        assert!(resolve(root, "/../Cargo.toml").is_none());
        assert!(resolve(root, "/composants/../../x").is_none());
        assert_eq!(resolve(root, "/css/nova.css?v=1"), Some(root.join("css/nova.css")));
    }
}
