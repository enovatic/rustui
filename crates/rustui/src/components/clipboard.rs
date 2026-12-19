//! Copie dans le presse-papiers.

use leptos::leptos_dom::helpers::set_timeout;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys;
use std::time::Duration;
use wasm_bindgen_futures::{JsFuture, spawn_local};

/// Presse-papiers rendu par [`use_clipboard`].
#[derive(Clone, Copy)]
pub struct Clipboard {
    copied: RwSignal<bool>,
    reset: Duration,
}

/// Copie du texte, et signale la réussite pendant `reset`. Une durée nulle garde le signal allumé.
pub fn use_clipboard(reset: Duration) -> Clipboard {
    Clipboard { copied: RwSignal::new(false), reset }
}

/// Copie `text`. Rien si la page n'a pas accès au presse-papiers.
pub(super) async fn write_text(text: &str) -> Option<Result<(), JsValue>> {
    // Hors d'une page sécurisée, le navigateur ne fournit pas cet objet.
    let found = js_sys::Reflect::get(&window().navigator(), &"clipboard".into()).ok()?;
    let clipboard = found.dyn_into::<web_sys::Clipboard>().ok()?;
    Some(JsFuture::from(clipboard.write_text(text)).await.map(|_| ()))
}

impl Clipboard {
    /// Vrai juste après une copie réussie.
    pub fn copied(self) -> bool {
        self.copied.get()
    }

    /// Éteint le signal, quand le texte copié n'est plus le bon.
    pub fn clear(self) {
        self.copied.set(false);
    }

    /// Copie `text`. Sans effet si le texte est vide, ou si la page n'a pas accès au presse-papiers.
    pub fn copy(self, text: impl Into<String>) {
        let text = text.into();
        if text.is_empty() {
            return;
        }
        spawn_local(async move {
            match write_text(&text).await {
                Some(Ok(())) => {}
                Some(Err(error)) => return web_sys::console::error_1(&error),
                None => return,
            }
            self.copied.try_set(true);
            if !self.reset.is_zero() {
                set_timeout(
                    move || {
                        self.copied.try_set(false);
                    },
                    self.reset,
                );
            }
        });
    }
}
