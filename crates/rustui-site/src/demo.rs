//! Présentation d'un exemple : rendu vivant, code Rust et copie.

use crate::browser;
use crate::catalog;
use crate::lang::{BASE, t};
use leptos::prelude::*;
use leptos::task::spawn_local;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

const FEEDBACK: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, PartialEq)]
enum Copied {
    No,
    Yes,
    Failed,
}

/// Bouton de copie. `source` fournit le texte au moment du clic.
#[component]
pub fn CopyButton<F, Fut>(
    source: F,
    /// Nom de ce qui est copié, pour les lecteurs d'écran.
    #[prop(into)]
    what: String,
) -> impl IntoView
where
    F: Fn() -> Fut + 'static,
    Fut: Future<Output = Option<String>> + 'static,
{
    let state = RwSignal::new(Copied::No);
    let click = move |_| {
        let text = source();
        spawn_local(async move {
            let ok = match text.await {
                Some(text) => browser::copy(&text).await,
                None => false,
            };
            state.set(if ok { Copied::Yes } else { Copied::Failed });
            set_timeout(move || state.set(Copied::No), FEEDBACK);
        });
    };
    let icon = Signal::derive(move || match state.get() {
        Copied::No => lucide::COPY_ICON,
        Copied::Yes => lucide::CHECK_ICON,
        Copied::Failed => lucide::CIRCLE_ALERT_ICON,
    });
    view! {
        <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on:click=click>
            <Icon icon=icon />
            <span aria-live="polite">
                {move || match state.get() {
                    Copied::No => t("Copy", "Copier"),
                    Copied::Yes => t("Copied", "Copié"),
                    Copied::Failed => t("Failed", "Échec"),
                }}
            </span>
            <span class="sr-only">{what}</span>
        </Button>
    }
}

#[derive(Clone, PartialEq)]
enum Code {
    Waiting,
    Ready(String),
    Failed,
}

/// Contenu d'un exemple. Les exemples sans comportement restent le HTML déjà présent dans la page.
fn stage(id: &str) -> AnyView {
    let class = "flex w-full min-w-0 items-center justify-center";
    if shows_today(id) {
        return live(id, class).into_any();
    }
    if let Some((_, view)) = rustui_examples::INTERACTIVE.iter().find(|(name, _)| *name == id) {
        return view! { <div class=class>{view()}</div> }.into_any();
    }
    view! { <div class=class inner_html=prerendered(id) /> }.into_any()
}

/// Exemples qui affichent la date du jour : la page date du jour où le site a été construit.
fn shows_today(id: &str) -> bool {
    id.starts_with("c-calendar-") || id.starts_with("c-date-selector-") || id == "c-combobox-25"
}

/// Le HTML de la page reste visible jusqu'à l'arrivée du script, puis l'exemple est reconstruit à la date du visiteur.
fn live(id: &str, class: &'static str) -> impl IntoView + use<> {
    let root = NodeRef::<leptos::html::Div>::new();
    let view = rustui_examples::INTERACTIVE.iter().find(|(name, _)| *name == id).map(|(_, view)| *view);
    Effect::new(move || {
        let (Some(root), Some(view)) = (root.get(), view) else { return };
        root.set_inner_html("");
        leptos::mount::mount_to(web_sys::HtmlElement::from(root), view).forget();
    });
    view! { <div class=class node_ref=root inner_html=prerendered(id) /> }
}

#[cfg(feature = "ssr")]
pub fn prerendered(id: &str) -> String {
    let (_, _, view) = rustui_examples::EXAMPLES.iter().find(|(name, ..)| *name == id).expect("exemple connu");
    view().to_html()
}

/// À l'hydratation, Leptos conserve le HTML reçu : inutile d'embarquer ces exemples dans le WebAssembly.
#[cfg(not(feature = "ssr"))]
fn prerendered(_: &str) -> String {
    String::new()
}

#[component]
pub fn Demo(id: String) -> impl IntoView {
    let title = catalog::title(&id).unwrap_or_default();
    let anchor = format!("#{id}");
    let stage = stage(&id);
    let open = RwSignal::new(false);
    let code = RwSignal::new(Code::Waiting);
    let name = StoredValue::new(id.clone());
    let load = move || {
        code.set(Code::Waiting);
        spawn_local(async move {
            let html = browser::fetch_text(&format!("{BASE}/code/{}.html", name.read_value().as_str())).await;
            code.set(html.map_or(Code::Failed, Code::Ready));
        });
    };
    let toggle = Callback::new(move |now: bool| {
        open.set(now);
        if now && !matches!(code.get_untracked(), Code::Ready(_)) {
            load();
        }
    });
    let source = move || {
        let url = format!("{BASE}/code/{}.rs", name.read_value().as_str());
        async move { browser::fetch_text(&url).await }
    };
    view! {
        <Collapsible open=open on_open_change=toggle class="h-full">
            <Frame class="h-full" spacing=FrameSpacing::Sm>
                <FrameHeader class="flex-row flex-wrap items-center justify-between gap-x-3 gap-y-1">
                    <FrameTitle class="min-w-0">
                        <h3>
                            <a href=anchor class="underline-offset-4 hover:underline">{title}</a>
                        </h3>
                    </FrameTitle>
                    <div class="-my-1 flex items-center">
                        <CollapsibleTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Sm)>
                            <Icon icon=lucide::CODE_ICON />
                            {move || if open.get() { t("Hide", "Masquer") } else { "Code" }}
                            <span class="sr-only">{format!(" : {title}")}</span>
                        </CollapsibleTrigger>
                        <CopyButton source=source what=format!(" {} {title}", t("the code:", "le code :")) />
                    </div>
                </FrameHeader>
                <FramePanel class="flex min-h-32 grow items-center overflow-x-auto p-6! max-sm:p-4!">
                    {stage}
                </FramePanel>
                <CollapsibleContent>
                    {move || match code.get() {
                        Code::Waiting => {
                            view! {
                                <p class="text-muted-foreground flex items-center gap-2 px-3 py-4 text-sm">
                                    <Spinner />
                                    {t("Loading the code", "Chargement du code")}
                                </p>
                            }
                                .into_any()
                        }
                        Code::Ready(html) => {
                            view! {
                                <pre
                                    class="code scrollbar max-h-112 overflow-auto"
                                    tabindex="0"
                                    role="region"
                                    aria-label=format!("{} {title}", t("Code:", "Code :"))
                                >
                                    <code inner_html=html />
                                </pre>
                            }
                                .into_any()
                        }
                        Code::Failed => {
                            view! {
                                <Alert variant=AlertVariant::Destructive class="mt-1">
                                    <Icon icon=lucide::CIRCLE_ALERT_ICON />
                                    <AlertTitle>{t("The code could not be loaded", "Le code n'a pas pu être chargé")}</AlertTitle>
                                    <AlertDescription>{t("Check the connection, then try again.", "Vérifiez la connexion, puis réessayez.")}</AlertDescription>
                                    <AlertAction>
                                        <Button
                                            variant=ButtonVariant::Outline
                                            size=ButtonSize::Xs
                                            on:click=move |_| load()
                                        >
                                            {t("Retry", "Réessayer")}
                                        </Button>
                                    </AlertAction>
                                </Alert>
                            }
                                .into_any()
                        }
                    }}
                </CollapsibleContent>
            </Frame>
        </Collapsible>
    }
}

/// Bouton de copie du bloc de code voisin (`[data-code]` dans le même parent).
#[component]
pub fn CopySnippet(target: String) -> impl IntoView {
    let source = move || {
        let text = document()
            .get_element_by_id(&target)
            .and_then(|el| el.query_selector("code").ok().flatten())
            .and_then(|el| el.text_content());
        async move { text }
    };
    view! { <CopyButton source=source what=t(" this code", " ce code") /> }
}
