//! Lecture d'un nom de fichier, d'une adresse ou d'un type MIME.

use super::FileTypeCategory;
use super::tables::{ALIASES, FILE_NAMES, FORMATS, Format, MIME_TYPES};

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Resolved {
    pub name: String,
    pub category: FileTypeCategory,
    /// Texte de la bande, absent pour une famille ou un fichier sans extension.
    pub label: Option<String>,
    pub color: &'static str,
}

fn format(name: &str) -> Option<&'static Format> {
    FORMATS.iter().find(|format| format.name == name)
}

fn lookup(table: &[(&str, &'static str)], key: &str) -> Option<&'static str> {
    table.iter().find(|(name, _)| *name == key).map(|(_, to)| *to)
}

pub(super) fn resolve(value: &str) -> Resolved {
    let lower = value.trim().to_lowercase();
    let key = lower.trim_start_matches('.');
    let family = |category: FileTypeCategory| Resolved {
        name: category.as_str().to_string(),
        category,
        label: None,
        color: category.color(),
    };
    if key.is_empty() {
        return family(FileTypeCategory::Empty);
    }
    if let Some(known) = format(key) {
        return Resolved {
            name: key.to_string(),
            category: known.category,
            label: Some(known.label.map_or_else(|| key.to_uppercase(), str::to_string)),
            color: known.color,
        };
    }
    FileTypeCategory::parse(key).map(family).unwrap_or_else(|| Resolved {
        name: key.to_string(),
        category: FileTypeCategory::File,
        label: Some(key.to_uppercase()),
        color: FileTypeCategory::File.color(),
    })
}

/// Reste d'une adresse après son protocole et son hôte.
fn url_path(input: &str) -> Option<&str> {
    let (scheme, rest) = input.split_once("://")?;
    let valid = scheme.starts_with(|c: char| c.is_ascii_lowercase()) && scheme.chars().all(|c| is_word(c, "+.-"));
    valid.then(|| rest.find('/').map_or("", |at| &rest[at..]))
}

fn is_word(c: char, also: &str) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || also.contains(c)
}

/// Vrai si la valeur finit par une extension ou une barre : un « ? » ou un « # » fait alors partie du nom.
fn ends_like_a_name(input: &str) -> bool {
    let is_extension = |end: &str| {
        end.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()) && end.chars().any(|c| c.is_ascii_lowercase())
    };
    input.ends_with(['/', '\\']) || input.rsplit_once('.').is_some_and(|(_, end)| is_extension(end))
}

fn without_query(input: &str) -> &str {
    input.split(['?', '#']).next().unwrap_or_default()
}

/// Sépare un type MIME en famille et sous-type.
fn mime_parts(value: &str) -> Option<(&str, &str)> {
    const FAMILIES: [&str; 9] =
        ["application", "audio", "font", "image", "message", "model", "multipart", "text", "video"];
    let (family, subtype) = value.split_once('/')?;
    let valid = FAMILIES.contains(&family) && !subtype.is_empty() && subtype.chars().all(|c| is_word(c, ".+-"));
    valid.then_some((family, subtype))
}

/// Familles de noms : « .env.local », « Dockerfile.dev », « .eslintignore ».
fn family_of_name(name: &str) -> Option<&'static str> {
    if name.starts_with(".env.") {
        return Some("env");
    }
    if name.starts_with("dockerfile.") || name.starts_with("containerfile.") {
        return Some("dockerfile");
    }
    let middle = name.strip_prefix('.')?.strip_suffix("ignore")?;
    (!middle.is_empty() && middle.chars().all(|c| is_word(c, "-"))).then_some("ignore")
}

/// Type d'un nom de fichier, d'un chemin, d'une adresse, d'une extension ou d'un type MIME, à passer à la
/// prop `type` de [`FileType`](super::FileType()).
///
/// Un chemin qui finit par une barre est un dossier, un nom connu donne son type (Dockerfile, .env.local,
/// go.mod, LICENSE), tout autre nom sans extension est un fichier vide. Une extension inconnue est rendue
/// telle quelle.
pub fn get_file_type(value: &str) -> String {
    let lower = value.trim().to_lowercase();
    let mut input = lower.as_str();
    if url_path(input).is_some() {
        input = url_path(without_query(input)).unwrap_or_default();
        if input == "/" {
            return "empty".into();
        }
    } else if !ends_like_a_name(input) {
        input = without_query(input);
    }
    if input.is_empty() {
        return "empty".into();
    }
    if input.ends_with(['/', '\\']) {
        return "folder".into();
    }

    let mime = input.split(';').next().unwrap_or_default().trim();
    if let Some((family, subtype)) = mime_parts(mime) {
        return of_mime(mime, family, subtype).into();
    }

    let name = input.rsplit(['/', '\\']).next().unwrap_or_default();
    if let Some(known) = lookup(FILE_NAMES, name) {
        return known.into();
    }
    let dot = name.rfind('.');
    let extension = dot.map_or(name, |at| &name[at + 1..]);
    if let Some(known) = lookup(ALIASES, extension) {
        return known.into();
    }
    if format(extension).is_none()
        && let Some(known) = family_of_name(name)
    {
        return known.into();
    }
    // Sans point, ou avec un seul en tête : « pdf », « .pdf » et « image » se lisent, « notes » et « .hidden » non.
    if dot.is_none_or(|at| at == 0) {
        let known = resolve(extension).category != FileTypeCategory::File;
        return if known { extension.into() } else { "empty".into() };
    }
    if extension.is_empty() { "empty".into() } else { extension.into() }
}

fn of_mime<'a>(mime: &str, family: &'a str, subtype: &'a str) -> &'a str {
    if let Some(known) = lookup(MIME_TYPES, mime) {
        return known;
    }
    // Une extension connue après un point : c'est une clé de stockage, comme « image/a.png ».
    if let Some((_, tail)) = subtype.rsplit_once('.')
        && format(tail).is_some()
    {
        return tail;
    }
    // Un sous-type ne compte que dans sa propre famille : audio/webm est un son.
    let own = |known: &Format| matches!(family, "application" | "text") || known.category.as_str() == family;
    if format(subtype).is_some_and(own) {
        return subtype;
    }
    match family {
        "image" | "video" | "audio" | "font" => family,
        "text" => "txt",
        _ => "empty",
    }
}

/// Famille d'un `type`, pour regrouper ou filtrer une liste de fichiers.
pub fn get_file_type_category(value: &str) -> FileTypeCategory {
    resolve(value).category
}

/// Extensions connues, dans l'ordre des familles.
pub fn file_type_extensions() -> impl Iterator<Item = &'static str> {
    FORMATS.iter().map(|format| format.name)
}

#[cfg(test)]
mod tests {
    use super::{get_file_type, resolve};

    /// Le corpus est calculé par le code d'origine (`tools/codegen/file-types.mjs`).
    #[test]
    fn types_identiques_a_l_original() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/file-types.json");
        let cases: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        assert!(cases.len() > 2000);
        for case in &cases {
            let input = case["input"].as_str().unwrap();
            let want = &case["resolved"];
            let got = resolve(input);
            assert_eq!(get_file_type(input), case["type"].as_str().unwrap(), "{input:?}");
            let got = serde_json::json!([got.name, got.category.as_str(), got.label, got.color]);
            assert_eq!(&got, want, "{input:?}");
        }
    }
}
