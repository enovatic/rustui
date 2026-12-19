//! Conversation défilante : ouverture au bon endroit, suivi des réponses, ancrage des échanges.
//! D'après le composant `message-scroller` de ReUI et `@shadcn/react` (MIT, Keenthemes Inc / shadcn).

mod engine;

pub use engine::{
    MessageScrollAlign, MessageScrollOptions, MessageScrollPosition, MessageScrollable, MessageVisibility,
};

use super::{ButtonSize, ButtonVariant, button_as};
use crate::behavior::flag;
use crate::icons::lucide;
use crate::overlay::dom::{Frame, current_of, hold, microtask, observe_size};
use crate::{As, Icon, cn};
use engine::{Scroller, Settings};
use leptos::attr::any_attribute::{AnyAttribute, IntoAnyAttribute};
use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use leptos::tachys::html::directive::directive;
use leptos::wasm_bindgen::prelude::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::{Element, HtmlElement, KeyboardEvent, MouseEvent, MutationObserver, MutationObserverInit, Node};
use send_wrapper::SendWrapper;

fn scroller(part: &str) -> Scroller {
    use_context().unwrap_or_else(|| panic!("{part} doit se trouver dans un MessageScrollerProvider"))
}

/// Règle le défilement d'une conversation et le partage avec ce qu'il contient, boutons extérieurs compris.
#[component]
pub fn MessageScrollerProvider(
    /// Suit les réponses tant que le lecteur est à la fin. Le moindre geste de sa part arrête le suivi.
    #[prop(into, optional)]
    auto_scroll: MaybeProp<bool>,
    /// Où s'ouvre la conversation ; changer cette valeur la rouvre.
    #[prop(into, optional)]
    default_position: MaybeProp<MessageScrollPosition>,
    /// Distance d'un bord en dessous de laquelle on le considère atteint, en pixels.
    #[prop(into, optional)]
    edge_threshold: MaybeProp<f64>,
    /// Hauteur du message précédent laissée visible au-dessus d'un échange ancré, en pixels.
    #[prop(into, optional)]
    previous_peek: MaybeProp<f64>,
    /// Marge au-dessus d'un message rejoint, en pixels.
    #[prop(into, optional)]
    scroll_margin: MaybeProp<f64>,
    children: Children,
) -> impl IntoView {
    let follow = Memo::new(move |_| auto_scroll.get().unwrap_or(false));
    let position = Memo::new(move |_| default_position.get().unwrap_or_default());
    let scroller = Scroller::new(Settings {
        follow: follow.into(),
        position: position.into(),
        threshold: Signal::derive(move || edge_threshold.get().unwrap_or(8.0)),
        peek: Signal::derive(move || previous_peek.get().unwrap_or(64.0)),
        margin: Signal::derive(move || scroll_margin.get().unwrap_or(0.0)),
    });
    Effect::new(move |before: Option<()>| {
        position.track();
        match before {
            // Après les messages, qui se comptent dans leurs propres effets.
            None => microtask(move || scroller.start()),
            Some(()) => scroller.reopen(),
        }
    });
    Effect::new(move |before: Option<()>| {
        follow.track();
        if before.is_some() {
            scroller.settle();
        }
    });
    view! { <Provider value=scroller>{children()}</Provider> }
}

/// Cadre du défilement, qui remplit un parent de hauteur bornée.
#[component]
pub fn MessageScroller(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let scroller = scroller("MessageScroller");
    view! {
        <div
            data-slot="message-scroller"
            data-pending-scroll=move || flag(scroller.pending.get())
            class=move || {
                cn!(
                    "cn-message-scroller group/message-scroller relative flex size-full min-h-0 flex-col overflow-hidden",
                    class.get().unwrap_or_default()
                )
            }
            {..scroller.root.capture()}
        >
            {children.map(|c| c())}
        </div>
    }
}

/// Zone défilante, que l'on parcourt aussi au clavier.
#[component]
pub fn MessageScrollerViewport(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Nom lu par les lecteurs d'écran ; « Messages » sinon.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// Garde le message lu à sa place quand d'autres arrivent au-dessus.
    #[prop(default = true)]
    preserve_on_prepend: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let scroller = scroller("MessageScrollerViewport");
    scroller.preserve(preserve_on_prepend);
    follow_size(scroller, scroller.viewport);
    let keys = move |ev: KeyboardEvent| {
        if matches!(ev.key().as_str(), "ArrowDown" | "ArrowUp" | "End" | "Home" | "PageDown" | "PageUp" | " ") {
            scroller.take_over();
        }
    };
    view! {
        <div
            data-slot="message-scroller-viewport"
            role="region"
            tabindex="0"
            aria-label=move || label.get().unwrap_or_else(|| "Messages".to_string())
            data-pending-scroll=move || flag(scroller.pending.get())
            class=move || {
                cn!(
                    "cn-message-scroller-viewport size-full min-h-0 min-w-0 scroll-fade-b scrollbar-thin scrollbar-gutter-stable overflow-y-auto overscroll-contain contain-content data-autoscrolling:scrollbar-thumb-transparent data-autoscrolling:scrollbar-track-transparent data-pending-scroll:invisible",
                    class.get().unwrap_or_default()
                )
            }
            on:keydown=move |ev| keys(ev)
            on:scroll=move |_| scroller.scrolled()
            on:touchmove=move |_| scroller.take_over()
            on:wheel=move |_| scroller.take_over()
            {..scroller.viewport.capture()}
        >
            {children.map(|c| c())}
        </div>
    }
}

/// Rappelle le moteur à l'image qui suit un changement de taille.
fn follow_size(scroller: Scroller, slot: crate::overlay::Slot) {
    let frame = Frame::new();
    Effect::new(move |_| {
        if let Some(el) = slot.get() {
            observe_size(&el, move || frame.request(move || scroller.resized()));
        }
    });
}

/// Colonne des messages. Ses enfants directs sont les [`MessageScrollerItem`].
#[component]
pub fn MessageScrollerContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Classes de l'espace ajouté sous un échange ancré trop court pour monter en haut.
    #[prop(into, optional)]
    spacer_class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let scroller = scroller("MessageScrollerContent");
    Effect::new(move |_| {
        let Some(content) = scroller.content.get() else { return };
        scroller.measure_gap();
        scroller.content_changed();
        watch_rows(scroller, &content);
    });
    follow_size(scroller, scroller.content);
    view! {
        <div
            data-slot="message-scroller-content"
            role="log"
            aria-relevant="additions"
            class=move || {
                cn!("cn-message-scroller-content flex h-max min-h-full flex-col", class.get().unwrap_or_default())
            }
            {..scroller.content.capture()}
        >
            {children.map(|c| c())}
            <div
                aria-hidden="true"
                data-message-scroller-spacer=""
                hidden
                class=move || spacer_class.get()
                {..scroller.spacer.capture()}
            ></div>
        </div>
    }
}

/// Prévient le moteur quand des messages arrivent, partent ou changent de place.
fn watch_rows(scroller: Scroller, content: &HtmlElement) {
    let is_element = |nodes: JsValue| {
        let nodes: leptos::web_sys::NodeList = nodes.unchecked_into();
        (0..nodes.length()).any(|at| nodes.item(at).is_some_and(|node| node.node_type() == Node::ELEMENT_NODE))
    };
    let changed = Closure::<dyn Fn(js_sys::Array)>::new(move |records: js_sys::Array| {
        // Leptos pose aussi des commentaires, qui ne sont pas des messages.
        let read = crate::overlay::dom::prop;
        if records.iter().any(|it| is_element(read(&it, "addedNodes")) || is_element(read(&it, "removedNodes"))) {
            scroller.content_changed();
        }
    });
    let Ok(observer) = MutationObserver::new(changed.as_ref().unchecked_ref()) else { return };
    let what = MutationObserverInit::new();
    what.set_child_list(true);
    if observer.observe_with_options(content, &what).is_ok() {
        hold(Observed { observer, _changed: changed });
    }
}

struct Observed {
    observer: MutationObserver,
    _changed: Closure<dyn Fn(js_sys::Array)>,
}

impl Drop for Observed {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// Un message, ou toute autre ligne de la conversation.
#[component]
pub fn MessageScrollerItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Identifiant stable, nécessaire pour rejoindre ce message et savoir s'il est à l'écran.
    #[prop(into, optional)]
    message_id: Option<String>,
    /// Marque le début d'un échange : la question, pas la réponse.
    #[prop(into, optional)]
    scroll_anchor: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let scroller = scroller("MessageScrollerItem");
    let id = message_id.clone().filter(|id| !id.is_empty());
    view! {
        <div
            data-slot="message-scroller-item"
            data-message-id=message_id
            data-scroll-anchor=move || if scroll_anchor.get().unwrap_or(false) { "true" } else { "false" }
            class=move || {
                cn!(
                    "cn-message-scroller-item min-w-0 shrink-0 [contain-intrinsic-size:auto_10rem] [content-visibility:auto]",
                    class.get().unwrap_or_default()
                )
            }
            {..membership(scroller, id)}
        >
            {children.map(|c| c())}
        </div>
    }
}

/// Inscrit le message tant que son élément est là.
fn membership(scroller: Scroller, id: Option<String>) -> Vec<AnyAttribute> {
    #[derive(Clone, Copy)]
    struct Member {
        scroller: Scroller,
        id: StoredValue<String>,
        own: StoredValue<Option<SendWrapper<HtmlElement>>>,
    }
    fn enter(el: Element, member: Member) {
        let Ok(el) = el.dyn_into::<HtmlElement>() else { return };
        member.own.set_value(Some(SendWrapper::new(el.clone())));
        member.scroller.join(member.id.get_value(), el);
    }
    let Some(id) = id else { return Vec::new() };
    let member = Member { scroller, id: StoredValue::new(id), own: StoredValue::new(None) };
    on_cleanup(move || {
        if let (Some(id), Some(Some(el))) = (member.id.try_get_value(), member.own.try_get_value()) {
            member.scroller.leave(&id, &el);
        }
    });
    vec![directive(enter as fn(Element, Member), member).into_any_attr()]
}

/// Extrémité vers laquelle mène un [`MessageScrollerButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageScrollDirection {
    Start,
    #[default]
    End,
}

impl MessageScrollDirection {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// Bouton qui mène à la fin de la conversation, ou au début. Il s'efface quand on y est.
#[component]
pub fn MessageScrollerButton(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = MessageScrollDirection::End)] direction: MessageScrollDirection,
    #[prop(default = ButtonVariant::Secondary)] variant: ButtonVariant,
    #[prop(default = ButtonSize::IconSm)] size: ButtonSize,
    /// Défilement animé.
    #[prop(default = true)]
    smooth: bool,
    #[prop(optional)] render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let scroller = scroller("MessageScrollerButton");
    let active = Memo::new(move |_| match direction {
        MessageScrollDirection::Start => scroller.scrollable.get().start,
        MessageScrollDirection::End => scroller.scrollable.get().end,
    });
    let fixed = |value: &'static str| Signal::stored(Some(value.to_string()));
    let press = move |ev: MouseEvent| {
        if !active.get_untracked() || ev.default_prevented() {
            return;
        }
        if let Some(button) = current_of(&ev) {
            let _ = button.blur();
        }
        match direction {
            MessageScrollDirection::Start => scroller.to_start(smooth),
            MessageScrollDirection::End => scroller.to_end(smooth),
        };
    };
    let usual = move || {
        view! {
            <Icon icon=lucide::ARROW_DOWN_ICON />
            <span class="sr-only">
                {match direction {
                    MessageScrollDirection::Start => "Scroll to start",
                    MessageScrollDirection::End => "Scroll to end",
                }}
            </span>
        }
    };
    let base = "cn-message-scroller-button absolute inset-s-1/2 -translate-x-1/2 border-border bg-background text-foreground transition-[translate,scale,opacity] duration-200 hover:bg-muted hover:text-foreground data-[active=false]:pointer-events-none data-[active=false]:scale-95 data-[active=false]:opacity-0 data-[active=false]:duration-400 data-[active=false]:ease-[cubic-bezier(0.7,0,0.84,0)] data-[active=true]:translate-y-0 data-[active=true]:scale-100 data-[active=true]:opacity-100 data-[active=true]:ease-[cubic-bezier(0.23,1,0.32,1)] data-[direction=end]:bottom-4 data-[direction=end]:data-[active=false]:translate-y-full data-[direction=start]:top-4 data-[direction=start]:data-[active=false]:-translate-y-full rtl:translate-x-1/2 data-[direction=start]:[&_svg]:rotate-180";
    render
        .unwrap_or_else(|| button_as(variant, size))
        .slot("message-scroller-button")
        .class(Signal::derive(move || cn!(base, class.get().unwrap_or_default())))
        .replace_attrs([("tabindex", Signal::derive(move || Some(if active.get() { "0" } else { "-1" }.to_string())))])
        .attrs([
            ("data-active", Signal::derive(move || Some(active.get().to_string()))),
            ("data-direction", fixed(direction.as_str())),
            ("data-variant", fixed(variant.as_str())),
            ("data-size", fixed(size.as_str())),
            ("inert", Signal::derive(move || (!active.get()).then(String::new))),
        ])
        .on(ev::click, press)
        .view(Some(children.unwrap_or_else(|| ToChildren::to_children(usual))))
}

/// Commandes d'une conversation défilante, données par [`use_message_scroller`].
#[derive(Clone, Copy)]
pub struct MessageScrollerHandle(Scroller);

impl MessageScrollerHandle {
    /// Rejoint le dernier message. Rend faux si la conversation n'est pas affichée.
    pub fn scroll_to_end(self, smooth: bool) -> bool {
        self.0.to_end(smooth)
    }

    pub fn scroll_to_start(self, smooth: bool) -> bool {
        self.0.to_start(smooth)
    }

    /// Rejoint un message d'après son `message_id`. Demandé avant l'arrivée des messages, le défilement attend.
    pub fn scroll_to_message(self, id: &str, options: MessageScrollOptions) -> bool {
        self.0.to_message(id, options)
    }
}

/// Commandes de la conversation, pour tout composant placé dans un [`MessageScrollerProvider`].
pub fn use_message_scroller() -> MessageScrollerHandle {
    MessageScrollerHandle(scroller("use_message_scroller"))
}

/// Dit s'il reste des messages hors de vue, au début et à la fin.
pub fn use_message_scrollable() -> Signal<MessageScrollable> {
    scroller("use_message_scrollable").scrollable.into()
}

/// Messages à l'écran et échange en cours de lecture. Rien n'est observé tant que personne ne l'appelle.
pub fn use_message_visibility() -> Signal<MessageVisibility> {
    let scroller = scroller("use_message_visibility");
    let watching = StoredValue::new(false);
    Effect::new(move |_| {
        if scroller.viewport.get().is_some() && !watching.get_value() {
            watching.set_value(true);
            scroller.watch();
        }
    });
    on_cleanup(move || {
        if watching.try_get_value() == Some(true) {
            scroller.unwatch();
        }
    });
    scroller.visibility.into()
}
