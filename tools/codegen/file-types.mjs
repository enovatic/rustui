// Extrait de `file-type.tsx` (MIT, Keenthemes Inc) les tables de formats de fichiers, et un corpus de controle.
//   node file-types.mjs -> crates/rustui/src/components/file_type/tables.rs + crates/rustui/tests/fixtures/file-types.json
import { writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { load } from "./upstream.mjs";

const ROOT = resolve(import.meta.dirname, "../..");
const source = await load("registry-reui/bases/base/reui/file-type.tsx", ["FILE_TYPE_EXTENSIONS", "MIME_TYPES", "FILE_NAMES", "EXTENSION_ALIASES", "CATEGORY_COLORS", "CATEGORY_NAMES", "resolveFileType"]);
const { FILE_TYPE_EXTENSIONS, MIME_TYPES, FILE_NAMES, EXTENSION_ALIASES, CATEGORY_COLORS, CATEGORY_NAMES, resolveFileType, getFileType } = source;

const pascal = (s) => s[0].toUpperCase() + s.slice(1);
const q = JSON.stringify;
const pairs = (name, doc, table) => `/// ${doc}\npub(super) const ${name}: &[(&str, &str)] = &[\n${Object.entries(table).map(([k, v]) => `    (${q(k)}, ${q(v)}),`).join("\n")}\n];\n`;
const families = Object.keys(CATEGORY_COLORS);

writeFileSync(join(ROOT, "crates/rustui/src/components/file_type/tables.rs"), `// @generated par tools/codegen/file-types.mjs depuis registry-reui/bases/base/reui/file-type.tsx (MIT, Keenthemes Inc). Ne pas modifier.
use super::FileTypeCategory::{self, *};

pub(super) struct Format {
    pub name: &'static str,
    pub category: FileTypeCategory,
    pub color: &'static str,
    /// Texte court, quand le nom est trop long pour la bande.
    pub label: Option<&'static str>,
}

const fn format(name: &'static str, category: FileTypeCategory, color: &'static str, label: Option<&'static str>) -> Format {
    Format { name, category, color, label }
}

/// Formats connus.
pub(super) const FORMATS: &[Format] = &[
${Object.entries(FILE_TYPE_EXTENSIONS).map(([k, v]) => `    format(${q(k)}, ${pascal(v.category)}, ${q(v.color)}, ${v.label ? `Some(${q(v.label)})` : "None"}),`).join("\n")}
];

impl FileTypeCategory {
    pub(super) const fn color(self) -> &'static str {
        match self {
${families.map((f) => `            ${pascal(f)} => ${q(CATEGORY_COLORS[f])},`).join("\n")}
        }
    }

    pub(super) const fn label(self) -> &'static str {
        match self {
${families.map((f) => `            ${pascal(f)} => ${q(CATEGORY_NAMES[f])},`).join("\n")}
        }
    }
}

${pairs("MIME_TYPES", "Types MIME dont le sous-type ne donne pas l'extension.", MIME_TYPES)}
${pairs("FILE_NAMES", "Noms de fichier qui disent leur type sans extension.", FILE_NAMES)}
${pairs("ALIASES", "Autres extensions d'un format connu.", EXTENSION_ALIASES)}`);

// Chaque entree des tables, sous toutes les formes admises, et les cas limites decrits dans la source.
const names = ["", " ", "/", "\\", "a/", "a\\b\\", "notes", ".hidden", ".pdf", "PDF", "image", "a.b", "a.b.c.zip", "invoice #12.pdf", "draft?", "a.pdf?v=1.2", "a.pdf?dl=1#x", "?x", "#", ".",
  "https://reui.io", "https://reui.io/", "https://reui.io/a/b.docx?x=1", "https://reui.io/docs", "https://reui.io?x=a.pdf", "ftp://h/x.tar.gz", "C:\\Temp\\Plan.XLSX", "report.final.pdf", "x.unknown", "x.7z", "x.mp3 ", "a.123", "b.1a",
  ".env", ".env.local", ".env.production.local", "Dockerfile", "Dockerfile.dev", "Dockerfile.md", "docker-compose.yml", "containerfile.prod", ".dockerignore", ".eslintignore", ".my_x-ignore", "ignore", "xignore", "go.mod", "LICENSE", "license.md", "tsconfig.json",
  "image/a.png", "image/png", "image/unknown", "audio/webm", "video/webm", "application/x-unknown", "text/x-foo", "text/plain; charset=utf-8", "model/gltf+json", "multipart/form-data", "font/woff2", "image/", "image/a b", "application/wasm", "text/jpg", "image/x.y.css", "application/a.b", "énoncé.pdf", "İ.pdf", "a.tar.", "a..", "..a", "a.é"];
const inputs = new Set(names);
for (const k of Object.keys(FILE_TYPE_EXTENSIONS)) for (const f of [k, `.${k}`, `Nom de fichier.${k.toUpperCase()}`, `image/${k}`, `audio/${k}`, `video/${k}`, `application/${k}`, `font/x.${k}`]) inputs.add(f);
for (const t of [MIME_TYPES, FILE_NAMES, EXTENSION_ALIASES]) for (const k of Object.keys(t)) for (const f of [k, `dir/${k}`, `x.${k}`, `${k}.md`, `${k};q=1`]) inputs.add(f);
const cases = [...inputs].map((input) => { const r = resolveFileType(input); return { input, type: getFileType(input), resolved: [r.type, r.category, r.label ?? null, r.color] }; });
writeFileSync(join(ROOT, "crates/rustui/tests/fixtures/file-types.json"), `[\n${cases.map((c) => JSON.stringify(c)).join(",\n")}\n]\n`);
console.log(`${Object.keys(FILE_TYPE_EXTENSIONS).length} formats, ${cases.length} cas de controle`);
