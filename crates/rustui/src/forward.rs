//! Transmission des attributs reçus par un composant vers un élément qui n'est pas sa racine.

use crate::behavior::ElementSlot;
use leptos::attr::Attribute;
use leptos::attr::any_attribute::{AnyAttribute, IntoAnyAttribute};
use leptos::prelude::*;
use leptos::tachys::hydration::Cursor;
use leptos::tachys::view::{Mountable, Position, PositionState};
use leptos::web_sys::{Element, Node};

type Build = Box<dyn FnOnce(Vec<AnyAttribute>) -> AnyView + Send>;

/// Vue construite seulement une fois connus les attributs passés au composant (`attr:…`, `on:…`).
///
/// `AttributeInterceptor` de Leptos construit la vue deux fois, ce qui exclut les enfants à usage unique (`Children`).
/// Ici, elle l'est une seule fois, avec le propriétaire réactif du composant pour que les contextes restent visibles.
///
/// Avec `--cfg erase_components`, Leptos pose les attributs après coup sur les éléments annoncés par l'état de la vue,
/// et côté serveur il les transmet au rendu : les deux chemins mènent ici à `target`.
pub(crate) struct ForwardAttrs {
    target: ElementSlot,
    owner: Option<Owner>,
    attrs: Vec<AnyAttribute>,
    build: Option<Build>,
    ready: Option<AnyView>,
}

/// `target` doit être posé sur l'élément destinataire avec [`ElementSlot::capture`].
pub(crate) fn forward_attrs(
    target: ElementSlot,
    build: impl FnOnce(Vec<AnyAttribute>) -> AnyView + Send + 'static,
) -> ForwardAttrs {
    ForwardAttrs { target, owner: Owner::current(), attrs: Vec::new(), build: Some(Box::new(build)), ready: None }
}

impl ForwardAttrs {
    fn prepare(&mut self) {
        if let Some(build) = self.build.take() {
            let attrs = std::mem::take(&mut self.attrs);
            self.ready = Some(match &self.owner {
                Some(owner) => owner.with(|| build(attrs)),
                None => build(attrs),
            });
        }
    }

    fn finish(mut self) -> AnyView {
        self.prepare();
        self.ready.take().unwrap_or_else(|| ().into_any())
    }
}

/// État de la vue, qui ne présente que la cible à qui veut ajouter des attributs.
pub(crate) struct ForwardState {
    view: <AnyView as Render>::State,
    target: ElementSlot,
}

impl Mountable for ForwardState {
    fn unmount(&mut self) {
        self.view.unmount();
    }

    fn mount(&mut self, parent: &Element, marker: Option<&Node>) {
        self.view.mount(parent, marker);
    }

    fn insert_before_this(&self, child: &mut dyn Mountable) -> bool {
        self.view.insert_before_this(child)
    }

    fn elements(&self) -> Vec<Element> {
        self.target.get().map(Element::from).into_iter().collect()
    }
}

impl Render for ForwardAttrs {
    type State = ForwardState;

    fn build(self) -> Self::State {
        let target = self.target;
        ForwardState { view: self.finish().build(), target }
    }

    fn rebuild(self, state: &mut Self::State) {
        self.finish().rebuild(&mut state.view);
    }
}

impl AddAnyAttr for ForwardAttrs {
    type Output<SomeNewAttr: Attribute> = Self;

    fn add_any_attr<NewAttr: Attribute>(mut self, attr: NewAttr) -> Self::Output<NewAttr>
    where
        Self::Output<NewAttr>: RenderHtml,
    {
        self.attrs.push(attr.into_cloneable_owned().into_any_attr());
        self
    }
}

impl RenderHtml for ForwardAttrs {
    type AsyncOutput = AnyView;
    type Owned = Self;

    const MIN_LENGTH: usize = 0;

    fn dry_resolve(&mut self) {
        self.prepare();
        if let Some(view) = &mut self.ready {
            view.dry_resolve();
        }
    }

    async fn resolve(self) -> Self::AsyncOutput {
        self.finish().resolve().await
    }

    fn to_html_with_buf(
        mut self,
        buf: &mut String,
        position: &mut Position,
        escape: bool,
        mark_branches: bool,
        extra_attrs: Vec<AnyAttribute>,
    ) {
        self.attrs.extend(extra_attrs);
        self.finish().to_html_with_buf(buf, position, escape, mark_branches, Vec::new());
    }

    fn to_html_async_with_buf<const OUT_OF_ORDER: bool>(
        mut self,
        buf: &mut leptos::tachys::ssr::StreamBuilder,
        position: &mut Position,
        escape: bool,
        mark_branches: bool,
        extra_attrs: Vec<AnyAttribute>,
    ) where
        Self: Sized,
    {
        self.attrs.extend(extra_attrs);
        self.finish().to_html_async_with_buf::<OUT_OF_ORDER>(buf, position, escape, mark_branches, Vec::new());
    }

    fn hydrate<const FROM_SERVER: bool>(self, cursor: &Cursor, position: &PositionState) -> Self::State {
        let target = self.target;
        ForwardState { view: self.finish().hydrate::<FROM_SERVER>(cursor, position), target }
    }

    async fn hydrate_async(self, cursor: &Cursor, position: &PositionState) -> Self::State {
        let target = self.target;
        ForwardState { view: self.finish().hydrate_async(cursor, position).await, target }
    }

    fn into_owned(self) -> Self::Owned {
        self
    }
}
