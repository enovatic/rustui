//! Parties repliables d'une trace : d'après `trace.tsx` (MIT, Keenthemes Inc).

use super::{Collapsible, CollapsibleContent, CollapsibleTrigger, TraceIcon};
use crate::icons::{Icon, lucide};
use crate::{As, cn};
use leptos::prelude::*;

/// Ligne de trace dont le détail se replie.
#[component]
pub fn TraceCollapsible(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// État imposé. Sans cette prop, la section gère son état elle-même.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let changed = Callback::new(move |next| {
        if let Some(callback) = on_open_change {
            callback.run(next);
        }
    });
    let class = Signal::derive(move || {
        cn!("cn-trace-collapsible flex w-full min-w-0 flex-col", class.get().unwrap_or_default())
    });
    view! {
        <Collapsible data_slot="trace-collapsible" class open default_open on_open_change=changed disabled>
            {children.map(|c| c())}
        </Collapsible>
    }
}

/// Bouton qui déplie la ligne ; la flèche qui le suit tourne avec lui.
#[component]
pub fn TraceCollapsibleTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Élément à rendre à la place du bouton.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let class = Signal::derive(move || {
        cn!(
            "cn-trace-collapsible-trigger group/trace-collapsible-trigger flex w-fit max-w-full min-w-0 cursor-pointer items-center text-left text-muted-foreground transition-colors outline-none hover:text-foreground has-[[data-status=error]]:text-destructive",
            class.get().unwrap_or_default()
        )
    });
    let render = render.unwrap_or_else(As::button);
    view! {
        <CollapsibleTrigger data_slot="trace-collapsible-trigger" class render>
            {children.map(|c| c())}
            <TraceIcon class="transition-transform group-aria-expanded/trace-collapsible-trigger:rotate-90">
                <Icon icon=lucide::CHEVRON_RIGHT_ICON />
            </TraceIcon>
        </CollapsibleTrigger>
    }
}

/// Détail de la ligne, rendu tant qu'elle est dépliée.
#[component]
pub fn TraceCollapsibleContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Garde le détail dans la page, masqué, quand la ligne est repliée.
    #[prop(optional)]
    keep_mounted: bool,
    children: ChildrenFn,
) -> impl IntoView {
    let children = StoredValue::new(children);
    view! {
        <CollapsibleContent
            data_slot="trace-collapsible-content"
            keep_mounted
            class="cn-trace-collapsible-content h-(--collapsible-panel-height) min-w-0 overflow-hidden transition-[height] data-ending-style:h-0 data-starting-style:h-0"
        >
            <div
                data-slot="trace-collapsible-content-inner"
                class=move || {
                    cn!(
                        "cn-trace-collapsible-content-inner min-w-0 wrap-break-word text-muted-foreground",
                        class.get().unwrap_or_default()
                    )
                }
            >
                {children.with_value(|children| children())}
            </div>
        </CollapsibleContent>
    }
}
