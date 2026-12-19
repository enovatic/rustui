//! En-tête, boutons et actions de ligne du bloc de code : d'après `code-block.tsx` (MIT, Keenthemes Inc).

use super::Button;
use super::clipboard::write_text;
use super::code_block::{Block, CodeBlockActiveLine, CodeBlockFoldRegion, CodeBlockLineActionsSide, declare, yes};
use super::generated::{ButtonSize, ButtonVariant};
use crate::cn;
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};
use rustui_highlight::strip_notation_comments;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

/// Posé par l'en-tête pour les boutons placés dedans.
#[derive(Clone, Copy)]
struct InHeader;

fn block(part: &str) -> Block {
    use_context::<Block>().unwrap_or_else(|| panic!("{part} se place dans un CodeBlock"))
}

/// Barre au-dessus du code, pour un titre et des boutons.
#[component]
pub fn CodeBlockHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    if let Some(block) = use_context::<Block>() {
        declare(block.has_header);
    }
    view! {
        <div
            data-slot="code-block-header"
            class=move || {
                cn!(
                    "border-border flex min-h-9 shrink-0 items-center gap-2 border-b px-3 py-0 text-sm",
                    class.get().unwrap_or_default()
                )
            }
        >
            <Provider value=InHeader>{children.map(|c| c())}</Provider>
        </div>
    }
}

#[component]
pub fn CodeBlockTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div
            data-slot="code-block-title"
            class=move || {
                cn!("text-muted-foreground min-w-0 truncate font-mono text-xs", class.get().unwrap_or_default())
            }
        >
            {children.map(|c| c())}
        </div>
    }
}

/// Nom du langage reconnu, ou celui demandé s'il n'est pas disponible.
#[component]
pub fn CodeBlockLanguage(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Remplace le nom du langage.
    #[prop(optional)]
    children: Option<ChildrenFn>,
) -> impl IntoView {
    let block = block("CodeBlockLanguage");
    let children = StoredValue::new(children);
    move || {
        let content = match children.get_value() {
            Some(children) => children(),
            None => block.resolved_language.get().map(str::to_string).or_else(|| block.language.get())?.into_any(),
        };
        Some(view! {
            <span
                data-slot="code-block-language"
                data-unsupported=move || yes(block.resolved_language.get().is_none())
                class=move || {
                    cn!(
                        "border-border bg-muted/60 text-muted-foreground inline-flex shrink-0 items-center rounded-md border px-1.5 py-0.5 font-mono text-[0.6875rem] leading-none uppercase",
                        class.get().unwrap_or_default()
                    )
                }
            >
                {content}
            </span>
        })
    }
}

/// Place d'un bouton du bloc de code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeBlockButtonPosition {
    /// Dans la ligne s'il est dans un en-tête, sinon par-dessus le code.
    #[default]
    Auto,
    /// Par-dessus le code, en haut à droite.
    Pinned,
    /// Dans la ligne.
    Inline,
}

impl CodeBlockButtonPosition {
    fn is_pinned(self) -> bool {
        match self {
            Self::Auto => use_context::<InHeader>().is_none(),
            Self::Pinned => true,
            Self::Inline => false,
        }
    }
}

fn button_size(size: MaybeProp<ButtonSize>, is_pinned: bool) -> Signal<ButtonSize> {
    let default = if is_pinned { ButtonSize::Icon } else { ButtonSize::IconSm };
    Signal::derive(move || size.get().unwrap_or(default))
}

fn button_class(class: MaybeProp<String>, is_pinned: bool, always_visible: bool) -> Signal<String> {
    Signal::derive(move || {
        cn!(
            "shrink-0 [&_svg]:size-3.5",
            if is_pinned { "absolute top-(--code-block-copy-top) right-(--code-block-copy-inset) z-20" } else { "" },
            if is_pinned && !always_visible {
                "opacity-0 transition-opacity group-hover/code-block:opacity-100 focus-visible:opacity-100"
            } else {
                ""
            },
            class.get().unwrap_or_default()
        )
    })
}

/// Texte du bloc, sans les commentaires `[!code …]`.
fn payload(value: MaybeProp<String>, block: Option<Block>) -> String {
    let text = value.get_untracked().unwrap_or_else(|| {
        let Some(block) = block else { return String::new() };
        let code = block.code.get_untracked();
        if !code.is_empty() {
            return code;
        }
        block.lines.with_untracked(|lines| lines.iter().map(|line| line.text.as_str()).collect::<Vec<_>>().join("\n"))
    });
    strip_notation_comments(&text)
}

/// Copie le code. Dans un en-tête, le bouton tient dans la ligne ; ailleurs, il se pose sur le code et apparaît au survol.
#[component]
pub fn CodeBlockCopyButton(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Texte à copier, à la place du code du bloc.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Durée pendant laquelle la réussite reste affichée. Nulle : elle le reste toujours.
    #[prop(default = Duration::from_secs(2))]
    timeout: Duration,
    /// Reçoit le texte copié.
    #[prop(into, optional)]
    on_copied: Option<Callback<String>>,
    /// Reçoit la raison donnée par le navigateur.
    #[prop(into, optional)]
    on_copy_error: Option<Callback<String>>,
    #[prop(into, default = "Copy code".into())] copy_label: Signal<String>,
    #[prop(into, default = "Copied".into())] copied_label: Signal<String>,
    #[prop(optional)] position: CodeBlockButtonPosition,
    /// Vrai : le bouton posé sur le code n'attend pas le survol.
    #[prop(optional)]
    always_visible: bool,
    #[prop(into, default = ButtonVariant::Ghost.into())] variant: Signal<ButtonVariant>,
    #[prop(into, optional)] size: MaybeProp<ButtonSize>,
    /// Remplace l'icône.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let block = use_context::<Block>();
    let is_pinned = position.is_pinned();
    let copied = lit_for(timeout);
    let copy_failed = lit_for(Duration::from_secs(2));
    let copy = move |_| {
        let text = payload(value, block);
        if text.is_empty() {
            return;
        }
        spawn_local(async move {
            match write_text(&text).await {
                Some(Ok(())) => {
                    copied.try_set(true);
                    if let Some(on_copied) = on_copied {
                        on_copied.run(text);
                    }
                }
                Some(Err(error)) => {
                    copy_failed.try_set(true);
                    if let Some(on_copy_error) = on_copy_error {
                        on_copy_error.run(reason(&error));
                    }
                }
                None => {}
            }
        });
    };
    let content = match children {
        Some(children) => children(),
        None => (move || if copied.get() { done_icon().into_any() } else { copy_icon().into_any() }).into_any(),
    };
    view! {
        <Button
            data_slot="code-block-copy"
            variant=variant
            size=button_size(size, is_pinned)
            class=button_class(class, is_pinned, always_visible)
            attr:data-copied=move || yes(copied.get())
            attr:data-copy-failed=move || yes(copy_failed.get())
            attr:data-position=if is_pinned { "pinned" } else { "inline" }
            attr:aria-label=move || if copied.get() { copied_label.get() } else { copy_label.get() }
            on:click=copy
        >
            {content}
        </Button>
    }
}

/// Signal qui s'éteint seul au bout de `duration`, sauf si elle est nulle.
fn lit_for(duration: Duration) -> RwSignal<bool> {
    let lit = RwSignal::new(false);
    Effect::new(move |_| {
        if lit.get()
            && !duration.is_zero()
            && let Ok(timer) = set_timeout_with_handle(move || lit.set(false), duration)
        {
            on_cleanup(move || timer.clear());
        }
    });
    lit
}

fn reason(error: &JsValue) -> String {
    let message = js_sys::Reflect::get(error, &"message".into()).ok().and_then(|message| message.as_string());
    message.unwrap_or_else(|| format!("{error:?}"))
}

fn copy_icon() -> impl IntoView {
    view! {
        <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            inner_html=r#"<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#
        />
    }
}

fn done_icon() -> impl IntoView {
    view! {
        <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            inner_html=r#"<path d="M20 6 9 17l-5-5"/>"#
        />
    }
}

/// Extension du fichier enregistré.
fn extension(language: Option<&str>) -> &'static str {
    match language.unwrap_or_default() {
        "bash" => "sh",
        "c" => "c",
        "cpp" => "cpp",
        "csharp" => "cs",
        "css" => "css",
        "diff" => "patch",
        "docker" => "dockerfile",
        "go" => "go",
        "graphql" => "graphql",
        "html" => "html",
        "java" => "java",
        "javascript" => "js",
        "json" => "json",
        "jsx" => "jsx",
        "kotlin" => "kt",
        "markdown" => "md",
        "php" => "php",
        "python" => "py",
        "ruby" => "rb",
        "rust" => "rs",
        "sql" => "sql",
        "swift" => "swift",
        "toml" => "toml",
        "tsx" => "tsx",
        "typescript" => "ts",
        "yaml" => "yaml",
        _ => "txt",
    }
}

fn save(text: &str, name: &str) -> Result<(), JsValue> {
    let options = BlobPropertyBag::new();
    options.set_type("text/plain;charset=utf-8");
    let blob = Blob::new_with_str_sequence_and_options(&js_sys::Array::of1(&text.into()), &options)?;
    let url = Url::create_object_url_with_blob(&blob)?;
    let link: HtmlAnchorElement = document().create_element("a")?.unchecked_into();
    link.set_href(&url);
    link.set_download(name);
    link.click();
    // Le navigateur doit avoir commencé l'enregistrement avant que l'adresse ne disparaisse.
    set_timeout(
        move || {
            let _ = Url::revoke_object_url(&url);
        },
        Duration::from_secs(1),
    );
    Ok(())
}

/// Enregistre le code dans un fichier. Se place comme [`CodeBlockCopyButton`].
#[component]
pub fn CodeBlockDownloadButton(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Texte à enregistrer, à la place du code du bloc.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Par défaut `code`, avec l'extension du langage.
    #[prop(into, optional)]
    filename: MaybeProp<String>,
    /// Reçoit le nom du fichier.
    #[prop(into, optional)]
    on_download: Option<Callback<String>>,
    #[prop(optional)] position: CodeBlockButtonPosition,
    /// Vrai : le bouton posé sur le code n'attend pas le survol.
    #[prop(optional)]
    always_visible: bool,
    #[prop(into, default = "Download code".into())] label: Signal<String>,
    #[prop(into, default = ButtonVariant::Ghost.into())] variant: Signal<ButtonVariant>,
    #[prop(into, optional)] size: MaybeProp<ButtonSize>,
    /// Remplace l'icône.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let block = use_context::<Block>();
    let is_pinned = position.is_pinned();
    let download = move |_| {
        let text = payload(value, block);
        if text.is_empty() {
            return;
        }
        let language = block.and_then(|block| block.resolved_language.get_untracked());
        let name = filename.get_untracked().unwrap_or_else(|| format!("code.{}", extension(language)));
        match save(&text, &name) {
            Ok(()) => {
                if let Some(on_download) = on_download {
                    on_download.run(name);
                }
            }
            Err(error) => leptos::web_sys::console::error_1(&error),
        }
    };
    let icon = || {
        view! {
            <svg
                aria-hidden="true"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
                inner_html=r#"<path d="M12 3v12m0 0 4-4m-4 4-4-4M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2"/>"#
            />
        }
        .into_any()
    };
    view! {
        <Button
            data_slot="code-block-download"
            variant=variant
            size=button_size(size, is_pinned)
            class=button_class(class, is_pinned, always_visible)
            attr:data-position=if is_pinned { "pinned" } else { "inline" }
            attr:aria-label=move || label.get()
            on:click=download
        >
            {children.map_or_else(icon, |children| children())}
        </Button>
    }
}

/// Active ou coupe le retour à la ligne.
#[component]
pub fn CodeBlockWrapToggle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = ButtonVariant::Ghost.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::Sm.into())] size: Signal<ButtonSize>,
    /// Remplace le libellé.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let wrap = block("CodeBlockWrapToggle").wrap;
    let content = match children {
        Some(children) => children(),
        None => (move || if wrap.get() { "No wrap" } else { "Wrap" }).into_any(),
    };
    view! {
        <Button
            data_slot="code-block-wrap-toggle"
            variant=variant
            size=size
            class=Signal::derive(move || cn!("shrink-0", class.get().unwrap_or_default()))
            attr:data-state=move || if wrap.get() { "on" } else { "off" }
            attr:aria-pressed=move || if wrap.get() { "true" } else { "false" }
            on:click=move |_| wrap.set(!wrap.get_untracked())
        >
            {content}
        </Button>
    }
}

/// Déplie un bloc réduit par `max_lines`. Absent quand le code est plus court que cette limite.
#[component]
pub fn CodeBlockExpandButton(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = ButtonVariant::Ghost.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::Sm.into())] size: Signal<ButtonSize>,
    /// Remplace le libellé.
    #[prop(optional)]
    children: Option<ChildrenFn>,
) -> impl IntoView {
    let block = block("CodeBlockExpandButton");
    let children = StoredValue::new(children);
    let is_expanded = Memo::new(move |_| block.is_expanded());
    let content = move || match children.get_value() {
        Some(children) => children(),
        None => (move || if is_expanded.get() { "Show less" } else { "Show more" }).into_any(),
    };
    move || {
        block.collapsible.get().then(|| {
            view! {
                <div
                    data-slot="code-block-expand"
                    data-state=move || if is_expanded.get() { "expanded" } else { "collapsed" }
                    class=move || {
                        cn!(
                            "absolute inset-x-0 bottom-0 z-10 order-last flex items-end justify-center pt-10 pb-2",
                            if is_expanded.get() {
                                ""
                            } else {
                                "from-card via-card/85 bg-gradient-to-t to-transparent"
                            },
                            class.get().unwrap_or_default()
                        )
                    }
                >
                    <Button
                        variant=variant
                        size=size
                        attr:aria-expanded=move || if is_expanded.get() { "true" } else { "false" }
                        attr:aria-controls=move || block.content_id.get()
                        on:click=move |_| block.set_expanded(!is_expanded.get_untracked())
                    >
                        {content()}
                    </Button>
                </div>
            }
        })
    }
}

/// Actions de la ligne survolée ou parcourue au clavier : `<CodeBlockLineActions let:line>…</CodeBlockLineActions>`.
///
/// Un bloc n'affiche qu'un groupe d'actions, dans la ligne active ; le dernier posé l'emporte.
#[component]
pub fn CodeBlockLineActions<F, V>(
    /// Une flèche de pliage occupe déjà la marge : sur sa ligne, l'action passe au bout.
    #[prop(optional)]
    side: CodeBlockLineActionsSide,
    children: F,
) -> impl IntoView
where
    F: Fn(CodeBlockActiveLine) -> V + Send + Sync + 'static,
    V: IntoView + 'static,
{
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let owner = NEXT.fetch_add(1, Ordering::Relaxed);
    if let Some(block) = use_context::<Block>() {
        block.actions.set(Some((owner, Arc::new(move |line| children(line).into_any()), side)));
        on_cleanup(move || {
            if block.actions.try_with_untracked(|actions| actions.as_ref().is_some_and(|a| a.0 == owner)) == Some(true)
            {
                block.actions.set(None);
            }
        });
    }
}

/// Réglages du bloc de code qui entoure l'appelant. Rendu par [`use_code_block_config`].
#[derive(Clone, Copy)]
pub struct CodeBlockConfig {
    pub code: Signal<String>,
    pub language: MaybeProp<String>,
    /// Absent si le langage n'est pas disponible.
    pub resolved_language: Signal<Option<&'static str>>,
    pub show_line_numbers: Signal<bool>,
    pub wrap: Signal<bool>,
    pub expanded: Signal<bool>,
    /// Vrai si le code dépasse `max_lines`.
    pub collapsible: Signal<bool>,
    pub streaming: Signal<bool>,
    /// Identifiant de la zone qui contient le code. Absent avant le montage.
    pub content_id: Signal<Option<String>>,
    block: Block,
}

impl CodeBlockConfig {
    pub fn set_wrap(self, wrap: bool) {
        self.block.wrap.set(wrap);
    }

    pub fn set_expanded(self, expanded: bool) {
        self.block.set_expanded(expanded);
    }
}

/// Donne accès au bloc de code depuis un composant placé dedans.
pub fn use_code_block_config() -> CodeBlockConfig {
    let block = block("use_code_block_config");
    CodeBlockConfig {
        code: block.code.into(),
        language: block.language,
        resolved_language: block.resolved_language.into(),
        show_line_numbers: block.show_line_numbers,
        wrap: Signal::derive(move || block.wrap.get()),
        expanded: Signal::derive(move || block.is_expanded()),
        collapsible: block.collapsible.into(),
        streaming: block.streaming,
        content_id: block.content_id,
        block,
    }
}

/// Lignes choisies, rendues par [`use_code_block_selection`].
#[derive(Clone, Copy)]
pub struct CodeBlockSelection {
    pub selectable: Signal<bool>,
    /// Dans l'ordre, numérotées depuis 1 dans la source.
    pub selected_lines: Signal<Vec<usize>>,
    block: Block,
}

impl CodeBlockSelection {
    /// Choisit ou retire une ligne. `extend` choisit tout depuis la dernière ligne cliquée.
    pub fn toggle_line(self, line: usize, extend: bool) {
        self.block.toggle_line(line, extend);
    }

    pub fn clear(self) {
        self.block.selected.set(Vec::new());
    }
}

/// Donne accès à la sélection depuis un composant placé dans le bloc, par exemple une action de ligne.
pub fn use_code_block_selection() -> CodeBlockSelection {
    let block = block("use_code_block_selection");
    CodeBlockSelection { selectable: block.selectable, selected_lines: sorted(move || block.selected.get()), block }
}

/// Parties repliables, rendues par [`use_code_block_folding`].
#[derive(Clone, Copy)]
pub struct CodeBlockFolding {
    pub foldable: Signal<bool>,
    pub regions: Signal<Vec<CodeBlockFoldRegion>>,
    /// Première ligne de chaque partie repliée, dans l'ordre.
    pub folded: Signal<Vec<usize>>,
    block: Block,
}

impl CodeBlockFolding {
    /// Replie ou déplie la partie qui commence à `start`.
    pub fn toggle(self, start: usize) {
        self.block.toggle_fold(start);
    }

    pub fn fold_all(self) {
        let starts = self.block.regions.with_untracked(|regions| regions.iter().map(|region| region.start).collect());
        self.block.folded.set(starts);
    }

    pub fn unfold_all(self) {
        self.block.folded.set(Vec::new());
    }
}

/// Donne accès au pliage depuis un composant placé dans le bloc, par exemple un bouton « tout replier ».
pub fn use_code_block_folding() -> CodeBlockFolding {
    let block = block("use_code_block_folding");
    CodeBlockFolding {
        foldable: block.foldable,
        regions: block.regions.into(),
        folded: sorted(move || block.folded.get()),
        block,
    }
}

fn sorted(values: impl Fn() -> Vec<usize> + Send + Sync + 'static) -> Signal<Vec<usize>> {
    Signal::derive(move || {
        let mut values = values();
        values.sort_unstable();
        values.dedup();
        values
    })
}
