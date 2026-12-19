// @generated par tools/codegen/grammars.mjs depuis shiki 4.6.1 (MIT). Ne pas modifier.

pub(crate) struct Language {
    pub name: &'static str,
    /// Portée de la grammaire principale.
    pub scope: &'static str,
    /// Portées et textes des grammaires dont elle a besoin, la sienne comprise.
    pub grammars: &'static [(&'static str, &'static str)],
}

#[cfg(any(feature = "bash", feature = "ruby", feature = "shell"))]
const SHELLSCRIPT: &str = include_str!("../grammars/shellscript.json");
#[cfg(any(feature = "c", feature = "cpp", feature = "ruby"))]
const C: &str = include_str!("../grammars/c.json");
#[cfg(any(feature = "cpp", feature = "ruby"))]
const REGEXP: &str = include_str!("../grammars/regexp.json");
#[cfg(any(feature = "cpp", feature = "ruby"))]
const GLSL: &str = include_str!("../grammars/glsl.json");
#[cfg(any(feature = "cpp", feature = "ruby"))]
const CPP_MACRO: &str = include_str!("../grammars/cpp-macro.json");
#[cfg(any(feature = "cpp", feature = "ruby"))]
const CPP: &str = include_str!("../grammars/cpp.json");
#[cfg(feature = "csharp")]
const CSHARP: &str = include_str!("../grammars/csharp.json");
#[cfg(any(feature = "css", feature = "html", feature = "php", feature = "ruby", feature = "scss", feature = "vue"))]
const CSS: &str = include_str!("../grammars/css.json");
#[cfg(feature = "diff")]
const DIFF: &str = include_str!("../grammars/diff.json");
#[cfg(feature = "docker")]
const DOCKER: &str = include_str!("../grammars/docker.json");
#[cfg(feature = "go")]
const GO: &str = include_str!("../grammars/go.json");
#[cfg(any(
    feature = "graphql",
    feature = "html",
    feature = "javascript",
    feature = "php",
    feature = "ruby",
    feature = "vue"
))]
const JAVASCRIPT: &str = include_str!("../grammars/javascript.json");
#[cfg(any(feature = "graphql", feature = "ruby", feature = "typescript", feature = "vue"))]
const TYPESCRIPT: &str = include_str!("../grammars/typescript.json");
#[cfg(any(feature = "graphql", feature = "jsx", feature = "ruby"))]
const JSX: &str = include_str!("../grammars/jsx.json");
#[cfg(any(feature = "graphql", feature = "ruby", feature = "tsx"))]
const TSX: &str = include_str!("../grammars/tsx.json");
#[cfg(any(feature = "graphql", feature = "ruby"))]
const GRAPHQL: &str = include_str!("../grammars/graphql.json");
#[cfg(any(feature = "html", feature = "php", feature = "ruby", feature = "vue"))]
const HTML: &str = include_str!("../grammars/html.json");
#[cfg(any(feature = "java", feature = "php", feature = "ruby"))]
const JAVA: &str = include_str!("../grammars/java.json");
#[cfg(any(feature = "json", feature = "php", feature = "vue"))]
const JSON: &str = include_str!("../grammars/json.json");
#[cfg(feature = "kotlin")]
const KOTLIN: &str = include_str!("../grammars/kotlin.json");
#[cfg(feature = "markdown")]
const MARKDOWN: &str = include_str!("../grammars/markdown.json");
#[cfg(any(feature = "php", feature = "ruby"))]
const XML: &str = include_str!("../grammars/xml.json");
#[cfg(any(feature = "php", feature = "ruby", feature = "sql"))]
const SQL: &str = include_str!("../grammars/sql.json");
#[cfg(feature = "php")]
const PHP: &str = include_str!("../grammars/php.json");
#[cfg(feature = "python")]
const PYTHON: &str = include_str!("../grammars/python.json");
#[cfg(feature = "ruby")]
const HAML: &str = include_str!("../grammars/haml.json");
#[cfg(feature = "ruby")]
const LUA: &str = include_str!("../grammars/lua.json");
#[cfg(any(feature = "ruby", feature = "yaml"))]
const YAML: &str = include_str!("../grammars/yaml.json");
#[cfg(feature = "ruby")]
const RUBY: &str = include_str!("../grammars/ruby.json");
#[cfg(feature = "rust")]
const RUST: &str = include_str!("../grammars/rust.json");
#[cfg(feature = "scss")]
const SCSS: &str = include_str!("../grammars/scss.json");
#[cfg(feature = "swift")]
const SWIFT: &str = include_str!("../grammars/swift.json");
#[cfg(feature = "toml")]
const TOML: &str = include_str!("../grammars/toml.json");
#[cfg(feature = "vue")]
const HTML_DERIVATIVE: &str = include_str!("../grammars/html-derivative.json");
#[cfg(feature = "vue")]
const VUE: &str = include_str!("../grammars/vue.json");

pub(crate) static LANGUAGES: &[Language] = &[
    #[cfg(feature = "bash")]
    Language { name: "bash", scope: "source.shell", grammars: &[("source.shell", SHELLSCRIPT)] },
    #[cfg(feature = "c")]
    Language { name: "c", scope: "source.c", grammars: &[("source.c", C)] },
    #[cfg(feature = "cpp")]
    Language {
        name: "cpp",
        scope: "source.cpp",
        grammars: &[
            ("source.regexp.python", REGEXP),
            ("source.c", C),
            ("source.glsl", GLSL),
            ("source.cpp.embedded.macro", CPP_MACRO),
            ("source.cpp", CPP),
        ],
    },
    #[cfg(feature = "csharp")]
    Language { name: "csharp", scope: "source.cs", grammars: &[("source.cs", CSHARP)] },
    #[cfg(feature = "css")]
    Language { name: "css", scope: "source.css", grammars: &[("source.css", CSS)] },
    #[cfg(feature = "diff")]
    Language { name: "diff", scope: "source.diff", grammars: &[("source.diff", DIFF)] },
    #[cfg(feature = "docker")]
    Language { name: "docker", scope: "source.dockerfile", grammars: &[("source.dockerfile", DOCKER)] },
    #[cfg(feature = "go")]
    Language { name: "go", scope: "source.go", grammars: &[("source.go", GO)] },
    #[cfg(feature = "graphql")]
    Language {
        name: "graphql",
        scope: "source.graphql",
        grammars: &[
            ("source.js", JAVASCRIPT),
            ("source.ts", TYPESCRIPT),
            ("source.js.jsx", JSX),
            ("source.tsx", TSX),
            ("source.graphql", GRAPHQL),
        ],
    },
    #[cfg(feature = "html")]
    Language {
        name: "html",
        scope: "text.html.basic",
        grammars: &[("source.js", JAVASCRIPT), ("source.css", CSS), ("text.html.basic", HTML)],
    },
    #[cfg(feature = "java")]
    Language { name: "java", scope: "source.java", grammars: &[("source.java", JAVA)] },
    #[cfg(feature = "javascript")]
    Language { name: "javascript", scope: "source.js", grammars: &[("source.js", JAVASCRIPT)] },
    #[cfg(feature = "json")]
    Language { name: "json", scope: "source.json", grammars: &[("source.json", JSON)] },
    #[cfg(feature = "jsx")]
    Language { name: "jsx", scope: "source.js.jsx", grammars: &[("source.js.jsx", JSX)] },
    #[cfg(feature = "kotlin")]
    Language { name: "kotlin", scope: "source.kotlin", grammars: &[("source.kotlin", KOTLIN)] },
    #[cfg(feature = "markdown")]
    Language { name: "markdown", scope: "text.html.markdown", grammars: &[("text.html.markdown", MARKDOWN)] },
    #[cfg(feature = "php")]
    Language {
        name: "php",
        scope: "source.php",
        grammars: &[
            ("source.js", JAVASCRIPT),
            ("source.css", CSS),
            ("text.html.basic", HTML),
            ("source.java", JAVA),
            ("text.xml", XML),
            ("source.sql", SQL),
            ("source.json", JSON),
            ("source.php", PHP),
        ],
    },
    #[cfg(feature = "python")]
    Language { name: "python", scope: "source.python", grammars: &[("source.python", PYTHON)] },
    #[cfg(feature = "ruby")]
    Language {
        name: "ruby",
        scope: "source.ruby",
        grammars: &[
            ("source.js", JAVASCRIPT),
            ("source.css", CSS),
            ("text.html.basic", HTML),
            ("text.haml", HAML),
            ("source.java", JAVA),
            ("text.xml", XML),
            ("source.sql", SQL),
            ("source.ts", TYPESCRIPT),
            ("source.js.jsx", JSX),
            ("source.tsx", TSX),
            ("source.graphql", GRAPHQL),
            ("source.regexp.python", REGEXP),
            ("source.c", C),
            ("source.glsl", GLSL),
            ("source.cpp.embedded.macro", CPP_MACRO),
            ("source.cpp", CPP),
            ("source.shell", SHELLSCRIPT),
            ("source.lua", LUA),
            ("source.yaml", YAML),
            ("source.ruby", RUBY),
        ],
    },
    #[cfg(feature = "rust")]
    Language { name: "rust", scope: "source.rust", grammars: &[("source.rust", RUST)] },
    #[cfg(feature = "scss")]
    Language { name: "scss", scope: "source.css.scss", grammars: &[("source.css", CSS), ("source.css.scss", SCSS)] },
    #[cfg(feature = "shell")]
    Language { name: "shell", scope: "source.shell", grammars: &[("source.shell", SHELLSCRIPT)] },
    #[cfg(feature = "sql")]
    Language { name: "sql", scope: "source.sql", grammars: &[("source.sql", SQL)] },
    #[cfg(feature = "swift")]
    Language { name: "swift", scope: "source.swift", grammars: &[("source.swift", SWIFT)] },
    #[cfg(feature = "toml")]
    Language { name: "toml", scope: "source.toml", grammars: &[("source.toml", TOML)] },
    #[cfg(feature = "tsx")]
    Language { name: "tsx", scope: "source.tsx", grammars: &[("source.tsx", TSX)] },
    #[cfg(feature = "typescript")]
    Language { name: "typescript", scope: "source.ts", grammars: &[("source.ts", TYPESCRIPT)] },
    #[cfg(feature = "vue")]
    Language {
        name: "vue",
        scope: "text.html.vue",
        grammars: &[
            ("source.css", CSS),
            ("source.js", JAVASCRIPT),
            ("source.ts", TYPESCRIPT),
            ("source.json", JSON),
            ("text.html.basic", HTML),
            ("text.html.derivative", HTML_DERIVATIVE),
            ("text.html.vue", VUE),
        ],
    },
    #[cfg(feature = "yaml")]
    Language { name: "yaml", scope: "source.yaml", grammars: &[("source.yaml", YAML)] },
];

pub(crate) static ALIASES: &[(&str, &str)] = &[
    ("c++", "cpp"),
    ("c#", "csharp"),
    ("cs", "csharp"),
    ("dockerfile", "docker"),
    ("htm", "html"),
    ("js", "javascript"),
    ("jsonc", "json"),
    ("md", "markdown"),
    ("mdx", "markdown"),
    ("py", "python"),
    ("rb", "ruby"),
    ("rs", "rust"),
    ("sh", "shell"),
    ("shellscript", "shell"),
    ("ts", "typescript"),
    ("yml", "yaml"),
    ("zsh", "shell"),
];
