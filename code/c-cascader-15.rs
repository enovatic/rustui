use futures::channel::oneshot;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::sync::Arc;
use std::time::Duration;

// Un faux registre : chaque niveau arrive après une latence, les fichiers d'une version par pages.

#[derive(Clone, Copy)]
enum Tone {
    Primary,
    Success,
    Info,
    Warning,
}

struct RowMeta {
    badge: String,
    tone: Tone,
}

/// La pastille garde sa teinte quand la ligne est en surbrillance.
fn tone_badge(tone: Tone) -> (BadgeVariant, &'static str) {
    match tone {
        Tone::Primary => (BadgeVariant::PrimaryOutline, "text-primary!"),
        Tone::Success => (BadgeVariant::SuccessOutline, "text-success-foreground!"),
        Tone::Info => (BadgeVariant::InfoOutline, "text-info-foreground!"),
        Tone::Warning => (BadgeVariant::WarningOutline, "text-warning-foreground!"),
    }
}

const LARGE_ASSET_MB: f64 = 5.0;
const REPOSITORIES: [(&str, &str); 8] = [
    ("reui", "components"),
    ("keenicons", "icons"),
    ("metronic", "templates"),
    ("reui-blocks", "blocks"),
    ("reui-icons", "icons"),
    ("rustui-mcp", "mcp"),
    ("reui-templates", "templates"),
    ("reui-cli", "cli"),
];
const RELEASES_PER_REPOSITORY: usize = 4;
const ASSETS_PER_RELEASE: usize = 20;
const PAGE_SIZE: usize = 8;
const LATENCY_MS: u64 = 700;

fn folder_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::FOLDER_ICON class="size-4" /> })
}

fn file_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::FILE_TEXT_ICON class="size-4" /> })
}

fn releases_for(repository: &str) -> Vec<CascaderNode> {
    (0..RELEASES_PER_REPOSITORY)
        .map(|i| {
            let major = RELEASES_PER_REPOSITORY - i;
            let data = if i == 0 {
                RowMeta { badge: "latest".into(), tone: Tone::Primary }
            } else {
                RowMeta { badge: "stable".into(), tone: Tone::Success }
            };
            CascaderNode::new(format!("{repository}/v{major}"), format!("v{major}.0"))
                .icon(folder_icon())
                .has_children(true)
                .count(ASSETS_PER_RELEASE)
                .data(data)
        })
        .collect()
}

fn files_for(release: &str, offset: usize) -> Vec<CascaderNode> {
    let length = PAGE_SIZE.min(ASSETS_PER_RELEASE - offset);
    (0..length)
        .map(|i| {
            let n = offset + i + 1;
            let megabytes = 0.6 + n as f64 * 0.37;
            let tone = if megabytes >= LARGE_ASSET_MB { Tone::Warning } else { Tone::Info };
            CascaderNode::new(format!("{release}/asset-{n}"), format!("asset-{n:02}.tar.gz"))
                .icon(file_icon())
                .data(RowMeta { badge: format!("{megabytes:.1} MB"), tone })
        })
        .collect()
}

async fn wait(ms: u64) {
    let (done, finished) = oneshot::channel();
    set_timeout(
        move || {
            let _ = done.send(());
        },
        Duration::from_millis(ms),
    );
    let _ = finished.await;
}

#[component]
pub fn CCascader15() -> impl IntoView {
    let value = RwSignal::new(String::new());
    let fail_next = RwSignal::new(false);
    let get_children: CascaderGetChildren = Arc::new(move |node, context| {
        // Lu au départ de la demande, comme le ferait un appel déjà parti.
        let fail = fail_next.get_untracked();
        Box::pin(async move {
            wait(LATENCY_MS).await;
            if context.is_aborted() {
                return Err("Aborted".to_string());
            }
            if fail {
                fail_next.try_set(false);
                return Err("The registry is unreachable.".to_string());
            }
            let Some(node) = node else {
                let items = REPOSITORIES
                    .iter()
                    .map(|&(name, kind)| {
                        CascaderNode::new(name, name)
                            .icon(folder_icon())
                            .has_children(true)
                            .count(RELEASES_PER_REPOSITORY)
                            .data(RowMeta { badge: kind.into(), tone: Tone::Info })
                    })
                    .collect::<Vec<_>>();
                return Ok(items.into());
            };
            if REPOSITORIES.iter().any(|&(name, _)| name == node.value) {
                return Ok(releases_for(&node.value).into());
            }
            let offset = context.cursor.as_deref().and_then(|cursor| cursor.parse().ok()).unwrap_or(0);
            let items = files_for(&node.value, offset);
            let next = offset + items.len();
            let more = next < ASSETS_PER_RELEASE;
            let mut result = CascaderLoadResult::new(items).has_more(more);
            if more {
                result = result.next_cursor(next.to_string());
            }
            Ok(result)
        })
    });
    let render_label: CascaderItemView = Arc::new(|node, _state| {
        let badge = node.data_as::<RowMeta>().map(|meta| {
            let (variant, pin) = tone_badge(meta.tone);
            let text = meta.badge.clone();
            view! { <Badge variant=variant class=format!("shrink-0 {pin}")>{text}</Badge> }
        });
        Some(
            view! {
                <span class="flex w-full min-w-0 items-center gap-2">
                    <span class="min-w-0 flex-1 truncate text-start">{node.label.clone()}</span>
                    {badge}
                </span>
            }
            .into_any(),
        )
    });
    let no_items: Vec<CascaderNode> = Vec::new();
    view! {
        <div class="flex w-full flex-col items-center gap-3 p-4">
            <Cascader
                items=no_items
                get_children=get_children
                value=value
                on_value_change=move |next| value.set(next)
                render_label=render_label
            >
                <CascaderTrigger
                    attr:aria-label="Release asset"
                    render=button_as(ButtonVariant::Outline, ButtonSize::Default)
                        .with_class("w-80 justify-between gap-2 font-normal")
                >
                    <CascaderValue placeholder="Select a release asset" />
                </CascaderTrigger>
                // La roue d'une branche passe à 3,5 comme celle de la ligne de pagination ; sa boîte reste à 16 px.
                <CascaderContent class="w-80 **:data-[slot=spinner]:size-3.5">
                    <CascaderPanel>
                        <CascaderNav>
                            <CascaderInput />
                        </CascaderNav>
                        <CascaderBreadcrumb />
                        // Un seul élément passe de chargement à erreur puis à vide.
                        <CascaderEmpty />
                        <CascaderList>
                            <CascaderItems />
                        </CascaderList>
                        <CascaderStatus />
                    </CascaderPanel>
                </CascaderContent>
            </Cascader>
            <p class="text-muted-foreground max-w-80 text-center text-xs text-balance">
                "Each level is fetched on press, " {LATENCY_MS} "ms per request."
            </p>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                disabled=Signal::derive(move || fail_next.get())
                on:click=move |_| fail_next.set(true)
            >
                {move || if fail_next.get() { "Next request will fail" } else { "Fail the next request" }}
            </Button>
        </div>
    }
}
