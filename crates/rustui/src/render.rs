//! Choix de l'élément HTML rendu par un composant (équivalent de la prop `render` de Base UI).

use crate::cn;
use leptos::attr::any_attribute::{AnyAttribute, IntoAnyAttribute};
use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;
use leptos::tachys::html::event::on;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, KeyboardEvent};

/// Élément à rendre, avec sa classe et ses attributs.
pub struct As {
    tag: Tag,
    class: Vec<Signal<String>>,
    /// Classes du composant imité, dans lesquelles `class` est fusionné.
    base: Option<Signal<String>>,
    slot: Option<&'static str>,
    attrs: Vec<(&'static str, Signal<Option<String>>)>,
    extra: Vec<AnyAttribute>,
    /// Ce qui entoure les enfants, par exemple un contexte.
    around: Option<Box<dyn FnOnce(Children) -> AnyView + Send>>,
}

macro_rules! tags {
    ($($tag:ident => $variant:ident),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        enum Tag { $($variant),+ }

        impl As {
            $(
                #[doc = concat!("Rend un élément `<", stringify!($tag), ">`.")]
                pub fn $tag() -> Self { Self::new(Tag::$variant) }
            )+

            fn build(tag: Tag, attrs: Vec<AnyAttribute>, children: Option<Children>) -> AnyView {
                let children = children.map(|c| c());
                match tag {
                    $(Tag::$variant => leptos::html::$tag().child(children).add_any_attr(attrs).into_any()),+
                }
            }
        }
    };
}

tags! {
    a => A, article => Article, button => Button, div => Div, h1 => H1, h2 => H2, h3 => H3, h4 => H4,
    label => Label, li => Li, nav => Nav, p => P, section => Section, span => Span, time => Time,
}

impl As {
    fn new(tag: Tag) -> Self {
        Self { tag, class: Vec::new(), base: None, slot: None, attrs: Vec::new(), extra: Vec::new(), around: None }
    }

    /// Ajoute un attribut HTML. Il l'emporte sur celui que le composant aurait posé.
    pub fn attr(self, name: &'static str, value: impl Into<Signal<String>>) -> Self {
        let value = value.into();
        self.replace_attrs([(name, Signal::derive(move || Some(value.get())))])
    }

    pub(crate) fn slot(mut self, slot: &'static str) -> Self {
        self.slot.get_or_insert(slot);
        self
    }

    pub(crate) fn base(mut self, base: Signal<String>) -> Self {
        self.base = Some(base);
        self
    }

    /// Ajoute des classes, fusionnées avec celles du composant.
    pub fn with_class(self, class: impl Into<Signal<String>>) -> Self {
        self.class(class.into())
    }

    /// Ajoute une réaction au clic, à côté de celle du composant.
    pub fn on_click(mut self, mut handler: impl FnMut() + 'static) -> Self {
        self.extra.push(on(leptos::ev::click, move |_| handler()).into_any_attr());
        self
    }

    pub(crate) fn on<E, F>(self, event: E, handler: F) -> Self
    where
        E: leptos::tachys::html::event::EventDescriptor + Send + 'static,
        E::EventType: leptos::wasm_bindgen::convert::FromWasmAbi + From<leptos::wasm_bindgen::JsValue> + 'static,
        F: FnMut(E::EventType) + 'static,
    {
        self.with(on(event, handler).into_any_attr())
    }

    pub(crate) fn with(mut self, attr: AnyAttribute) -> Self {
        self.extra.push(attr);
        self
    }

    pub(crate) fn class(mut self, class: Signal<String>) -> Self {
        self.class.push(class);
        self
    }

    pub(crate) fn attrs<const N: usize>(mut self, attrs: [(&'static str, Signal<Option<String>>); N]) -> Self {
        for (name, value) in attrs {
            match self.attrs.iter_mut().find(|(own, _)| *own == name) {
                None => self.attrs.push((name, value)),
                // Un bouton qui ouvre à la fois une infobulle et un menu est marqué dès que l'un des deux est ouvert.
                Some((_, own)) if name == "data-popup-open" => {
                    let first = *own;
                    *own = Signal::derive(move || first.get().or_else(|| value.get()));
                }
                Some(_) => {}
            }
        }
        self
    }

    /// Comme [`As::attrs`], mais remplace les attributs déjà posés.
    pub(crate) fn replace_attrs<const N: usize>(mut self, attrs: [(&'static str, Signal<Option<String>>); N]) -> Self {
        self.attrs.retain(|(name, _)| !attrs.iter().any(|(new, _)| new == name));
        self.attrs.extend(attrs);
        self
    }

    /// Attribut déjà posé, s'il y en a un.
    pub(crate) fn given(&self, name: &str) -> Option<Signal<Option<String>>> {
        self.attrs.iter().find(|(own, _)| *own == name).map(|(_, value)| *value)
    }

    pub(crate) fn around(mut self, wrap: impl FnOnce(Children) -> AnyView + Send + 'static) -> Self {
        self.around = Some(Box::new(wrap));
        self
    }

    pub(crate) fn is_link(&self) -> bool {
        self.tag == Tag::A
    }

    pub(crate) fn is_native_button(&self) -> bool {
        self.tag == Tag::Button
    }

    /// Rend Entrée et Espace équivalents à un clic sur un élément qui n'est ni un bouton ni un lien.
    pub(crate) fn keyboard_click(mut self) -> Self {
        if !matches!(self.tag, Tag::A | Tag::Button) {
            self.extra.push(
                on(leptos::ev::keydown, |ev: KeyboardEvent| {
                    if matches!(ev.key().as_str(), "Enter" | " ")
                        && ev.target() == ev.current_target()
                        && let Some(el) = ev.target().and_then(|t| t.dyn_into::<HtmlElement>().ok())
                    {
                        ev.prevent_default();
                        el.click();
                    }
                })
                .into_any_attr(),
            );
        }
        self
    }

    pub(crate) fn view(self, children: Option<Children>) -> AnyView {
        let mut all = self.extra;
        if let Some(slot) = self.slot {
            all.push(custom_attribute("data-slot", slot).into_any_attr());
        }
        for (name, value) in self.attrs {
            all.push(custom_attribute(name, move || value.get()).into_any_attr());
        }
        let (class, base) = (self.class, self.base);
        let class = move || {
            let own = class.iter().map(|c| c.get()).filter(|c| !c.is_empty()).collect::<Vec<_>>().join(" ");
            match base {
                Some(base) => cn!(base.get(), own),
                None => own,
            }
        };
        all.push(custom_attribute("class", class).into_any_attr());
        let children = match self.around {
            Some(wrap) => children.map(|children| -> Children { Box::new(move || wrap(children)) }),
            None => children,
        };
        Self::build(self.tag, all, children)
    }
}
