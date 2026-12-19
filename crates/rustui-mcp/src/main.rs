//! Serveur MCP (stdio) qui sert les composants et les tableaux de bord de RustUI. Ses textes sont en anglais : ils
//! s'adressent à un assistant, quelle que soit la langue du projet.

mod registry;

use registry::Registry;
use rmcp::{
    ServerHandler, ServiceExt, handler::server::wrapper::Parameters, schemars, tool, tool_handler, tool_router,
    transport::stdio,
};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::Path;

const STYLES: [&str; 8] = ["vega", "nova", "maia", "lyra", "mira", "luma", "sera", "rhea"];
const DEFAULT_LIMIT: usize = 15;

struct Server {
    registry: Registry,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct SetupArgs {
    /// Visual style: vega, nova (default), maia, lyra, mira, luma, sera or rhea.
    style: Option<String>,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct SearchArgs {
    /// Words to find, in English, for example "alert success".
    query: String,
    /// Restricts to a category, for example "button-group".
    category: Option<String>,
    /// Maximum number of results (15 by default).
    limit: Option<usize>,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct ListArgs {
    /// Category to detail. Without it, returns the summary.
    category: Option<String>,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct ComponentArgs {
    /// Name of the component, for example "ButtonGroup" or "button-group".
    name: String,
    /// Adds the Rust source of the component.
    #[serde(default)]
    include_source: bool,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct ExampleArgs {
    /// Id of the example, for example "c-alert-7".
    id: String,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct DashboardArgs {
    /// Name of the dashboard: sales, clinic, project, support, operations or treasury. Without it, returns the list.
    name: Option<String>,
    /// Language of the texts: en (default) or fr.
    language: Option<String>,
}

#[tool_router]
impl Server {
    #[tool(
        description = "Explains how to add rustui to a Leptos project: Cargo.toml, Tailwind and visual style. Call it once per project."
    )]
    fn setup(&self, Parameters(args): Parameters<SetupArgs>) -> Result<String, String> {
        let style = args.style.as_deref().unwrap_or("nova").to_lowercase();
        if !STYLES.contains(&style.as_str()) {
            return Err(format!("Unknown style: {style}. Available styles: {}.", STYLES.join(", ")));
        }
        // Compilé ailleurs, l'exécutable ne connaît pas le dossier de la bibliothèque : il faut la cloner.
        let library = Path::new(env!("CARGO_MANIFEST_DIR")).with_file_name("rustui");
        let (library, clone) = if library.is_dir() && !library.components().any(|part| part.as_os_str() == ".cargo") {
            (library.display().to_string().replace('\\', "/"), "")
        } else {
            let clone = "0. Next to the project: git clone https://github.com/enovatic/rustui\n\n";
            ("../rustui/crates/rustui".to_string(), clone)
        };
        Ok(format!(
            r#"{clone}1. Cargo.toml

[dependencies]
leptos = "0.8"
rustui = {{ path = "{library}" }}

# `CodeBlock` can highlight 29 languages. To bundle only yours:
# rustui = {{ path = "{library}", default-features = false, features = ["lang-rust", "lang-json"] }}

[features]
ssr = ["leptos/ssr", "rustui/ssr"]
hydrate = ["leptos/hydrate", "rustui/hydrate"]
csr = ["leptos/csr", "rustui/csr"]

2. Tailwind v4 sheet of the project (no npm package needed with the standalone `tailwindcss` binary)

@import "tailwindcss";
@import "{library}/styles/style-{style}.css" layer(base);
@import "{library}/styles/base.css";
@source "./src";

   Paths are relative to the project folder: adjust them if the sheet is elsewhere.
   To offer the 8 styles at once: import `styles/rustui.css` instead of these two files (about 2.4 MB before minification).
   Font: `Inter` if installed or loaded by the project, otherwise the system font. Set another font with `--font-inter`.

3. Visual style and theme: on <body>, class="style-{style}". Add "dark" on <html> for the dark theme.

4. In the code: `use rustui::*;` and, for icons, `use rustui::icons::lucide;`.
   - `class` and the variants accept a plain value or a signal.
   - HTML attributes are passed with `attr:`, for example `attr:id="email"`.
   - `render=As::a().attr("href", "/")` changes the rendered element.

Compiling with RUSTFLAGS="--cfg erase_components" speeds up development a lot.
"#
        ))
    }

    #[tool(
        description = "Finds interface examples ready to copy, by keywords. For a whole screen, see `get_dashboard`."
    )]
    fn search(&self, Parameters(args): Parameters<SearchArgs>) -> String {
        let found = self.registry.search(&args.query, args.category.as_deref());
        if found.is_empty() {
            return format!(
                "No example for \"{}\". Use English words; `list` gives the available categories.",
                args.query
            );
        }
        let limit = args.limit.unwrap_or(DEFAULT_LIMIT);
        let mut out = format!("{} result(s)\n", found.len());
        for e in found.iter().take(limit) {
            let about = if e.best_for.is_empty() { &e.description } else { &e.best_for };
            let _ = writeln!(out, "- {} — {}: {about} [{}]", e.id, e.title, e.uses.join(", "));
        }
        if found.len() > limit {
            let _ = writeln!(out, "… {} more: narrow the query or raise `limit`.", found.len() - limit);
        }
        out
    }

    #[tool(
        description = "Summary of the dashboards, components and categories, or detail of one category: its examples."
    )]
    fn list(&self, Parameters(args): Parameters<ListArgs>) -> Result<String, String> {
        let r = &self.registry;
        let mut out = String::new();
        let Some(category) = args.category else {
            let mut counts: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
            for e in &r.examples {
                counts.entry(&e.category).or_default().0 += 1;
            }
            for m in &r.missing {
                counts.entry(&m.category).or_default().1 += 1;
            }
            let total = r.examples.len() + r.missing.len();
            let names: Vec<_> = r.components.iter().map(|c| c.name.as_str()).collect();
            out.push_str("Dashboards (see `get_dashboard`):\n");
            for d in &r.dashboards {
                let _ = writeln!(out, "- {}: {}", d.name, d.about);
            }
            let _ = writeln!(out, "\nComponents ({}): {}\n", names.len(), names.join(", "));
            let _ = writeln!(out, "Examples: {} of {total} in ReUI. By category:", r.examples.len());
            for (name, (done, todo)) in counts {
                let _ = writeln!(out, "- {name}: {done}/{}", done + todo);
            }
            return Ok(out);
        };
        let matches = |c: &str| c.eq_ignore_ascii_case(category.trim());
        for e in r.examples.iter().filter(|e| matches(&e.category)) {
            let _ = writeln!(out, "- {} — {}", e.id, e.title);
        }
        let todo: Vec<_> = r.missing.iter().filter(|m| matches(&m.category)).map(|m| m.id.as_str()).collect();
        if !todo.is_empty() {
            let _ = writeln!(out, "Not ported yet ({}): {}", todo.len(), todo.join(", "));
        }
        if out.is_empty() {
            return Err(format!("Unknown category: {category}. Call `list` without argument for the summary."));
        }
        Ok(out)
    }

    #[tool(
        description = "What a component does, its props explained, possible values, the components that go with it and the examples that use it."
    )]
    fn get_component(&self, Parameters(args): Parameters<ComponentArgs>) -> Result<String, String> {
        let c = self
            .registry
            .component(&args.name)
            .ok_or_else(|| format!("No component \"{}\". `list` gives the available components.", args.name))?;
        let mut out = format!("{} ({})\n\n", c.name, c.file);
        if !c.doc_en.is_empty() {
            let _ = writeln!(out, "{}\n", c.doc_en);
        }
        out.push_str("Props:\n");
        for p in &c.props {
            let _ = write!(out, "- {}: {}", p.name, p.ty);
            if !p.values.is_empty() {
                let _ = write!(out, " = {}", p.values.join(" | "));
            }
            if let Some(default) = &p.default {
                let _ = write!(out, " (default: {default})");
            }
            if !p.doc_en.is_empty() {
                let _ = write!(out, ": {}", p.doc_en);
            }
            out.push('\n');
        }
        let family = self.registry.family(c);
        if !family.is_empty() {
            let _ = writeln!(out, "\nGoes with: {}", family.join(", "));
        }
        if !c.examples.is_empty() {
            let _ = writeln!(out, "\nExamples: {}", c.examples.join(", "));
        }
        if args.include_source {
            let _ = write!(out, "\n```rust\n{}```\n", c.source);
        }
        Ok(out)
    }

    #[tool(
        description = "Complete Rust file of a ready-made dashboard (sales, clinic schedule, project planning, support, operations, treasury), in English or French. Without a name, lists them."
    )]
    fn get_dashboard(&self, Parameters(args): Parameters<DashboardArgs>) -> Result<String, String> {
        let all = &self.registry.dashboards;
        let Some(name) = args.name else {
            return Ok(all.iter().map(|d| format!("- {}: {}\n", d.name, d.about)).collect());
        };
        let Some(found) = all.iter().find(|d| d.name.eq_ignore_ascii_case(name.trim())) else {
            let names: Vec<_> = all.iter().map(|d| d.name.as_str()).collect();
            return Err(format!("Unknown dashboard: {name}. Available: {}.", names.join(", ")));
        };
        let code = match args.language.as_deref().map(str::to_lowercase).as_deref() {
            None | Some("en") => &found.en,
            Some("fr") => &found.fr,
            Some(other) => return Err(format!("Unknown language: {other}. Available: en, fr.")),
        };
        Ok(format!(
            "{}\nUses: {}\nSave as src/{}.rs and render its public component. It only needs `leptos` and `rustui`.\n\n```rust\n{code}```\n",
            found.about,
            found.uses.join(", "),
            found.name,
        ))
    }

    #[tool(description = "Complete Rust code of an example, ready to paste into a project configured with `setup`.")]
    fn get_example(&self, Parameters(args): Parameters<ExampleArgs>) -> Result<String, String> {
        if let Some(e) = self.registry.example(&args.id) {
            let check = if e.dom_identical {
                "same DOM as the ReUI original"
            } else {
                "known difference with the ReUI original"
            };
            let mut needs = String::new();
            if e.source.contains("js_sys::") {
                needs.push_str("Dependency to add: js-sys.\n\n");
            }
            if e.source.contains("use web_sys::") {
                needs.push_str("Dependency to add: web-sys, with the imported items as features.\n\n");
            }
            let notifies = ["toast(", "toast::"].iter().any(|call| e.source.contains(call));
            if notifies && !e.source.contains("<Toaster") {
                needs.push_str("Place once, near the root of the application: `<Toaster />`.\n\n");
            }
            return Ok(format!("{} — {} ({check})\n\n{needs}```rust\n{}```\n", e.id, e.title, e.source));
        }
        Err(match self.registry.missing(&args.id) {
            Some(m) => format!("{} (\"{}\") is not ported to Rust yet: {}.", m.id, m.title, m.reason),
            None => format!("Unknown example: {}. Use `search` or `list`.", args.id),
        })
    }
}

#[tool_handler(
    name = "rustui",
    instructions = "RustUI: interface components and ready-made dashboards for Leptos, in Rust (port of the MIT components of ReUI and shadcn/ui). Call `setup` once per project. For a whole screen, start from `get_dashboard`; for a part of it, `search` or `list` to find an example, `get_example` for its code and `get_component` for the props. Do not invent components or props: what is not listed does not exist here. The paid blocks of ReUI are not part of the catalogue."
)]
impl ServerHandler for Server {}

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    let server = Server { registry: Registry::load()? };
    server.serve(stdio()).await?.waiting().await?;
    Ok(())
}
