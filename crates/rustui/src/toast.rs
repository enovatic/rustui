//! Notifications, d'après sonner (MIT, Emil Kowalski).
//!
//! Elles s'envoient de n'importe où ; un seul [`Toaster`](crate::Toaster), posé à la racine, les affiche.
//!
//! ```
//! use rustui::{ToastPosition, toast};
//!
//! toast("Invoice sent").description("It reached ada@example.com.").show();
//! let id = toast::error("Upload failed").position(ToastPosition::TopCenter).persistent().show();
//! id.dismiss();
//! ```

use crate::behavior::in_browser;
use leptos::prelude::*;
use leptos::web_sys::MouseEvent;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

/// Les notifications fermées au-delà de ce nombre sont oubliées.
const KEPT: usize = 100;

/// Coin ou bord de l'écran où une notification apparaît.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToastPosition {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    #[default]
    BottomRight,
}

impl ToastPosition {
    pub(crate) const fn sides(self) -> (&'static str, &'static str) {
        match self {
            Self::TopLeft => ("top", "left"),
            Self::TopCenter => ("top", "center"),
            Self::TopRight => ("top", "right"),
            Self::BottomLeft => ("bottom", "left"),
            Self::BottomCenter => ("bottom", "center"),
            Self::BottomRight => ("bottom", "right"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Info,
    Warning,
    Error,
    Loading,
}

impl ToastKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
            Self::Loading => "loading",
        }
    }
}

/// Nom d'une notification. En réutiliser un met à jour celle qui est affichée.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ToastId(String);

impl<T: Into<String>> From<T> for ToastId {
    fn from(id: T) -> Self {
        Self(id.into())
    }
}

impl ToastId {
    /// Ferme cette notification.
    pub fn dismiss(&self) {
        if !in_browser() {
            return;
        }
        let id = self.clone();
        let frame = request_animation_frame_with_handle(move || {
            STATE.with_borrow_mut(|state| state.leaving.remove(&id));
            publish(&Message::Dismiss(id));
        });
        STATE.with_borrow_mut(|state| {
            state.dismissed.insert(self.clone());
            let before = frame.ok().and_then(|frame| state.leaving.insert(self.clone(), frame));
            if let Some(before) = before {
                before.cancel();
            }
        });
    }
}

/// Classes ajoutées à chaque partie d'une notification.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToastClasses {
    pub toast: String,
    pub title: String,
    pub description: String,
    pub content: String,
    pub icon: String,
    pub loader: String,
    pub close_button: String,
    pub cancel_button: String,
    pub action_button: String,
    pub success: String,
    pub info: String,
    pub warning: String,
    pub error: String,
    pub loading: String,
    /// Notification sans type.
    pub default: String,
}

impl ToastClasses {
    pub(crate) fn of(&self, kind: Option<ToastKind>) -> &str {
        match kind {
            Some(ToastKind::Success) => &self.success,
            Some(ToastKind::Info) => &self.info,
            Some(ToastKind::Warning) => &self.warning,
            Some(ToastKind::Error) => &self.error,
            Some(ToastKind::Loading) => &self.loading,
            None => &self.default,
        }
    }
}

/// Vue fournie par l'appelant, égale à elle-même seulement.
pub(crate) struct Drawing<T: 'static = ()>(Arc<dyn Fn(T) -> AnyView + Send + Sync>);

impl<T> Clone for Drawing<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T> PartialEq for Drawing<T> {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl<T> Drawing<T> {
    fn new<V: IntoView + 'static>(view: impl Fn(T) -> V + Send + Sync + 'static) -> Self {
        Self(Arc::new(move |of| view(of).into_any()))
    }

    pub fn draw(&self, of: T) -> AnyView {
        (self.0)(of)
    }
}

#[derive(Clone, PartialEq)]
pub(crate) enum Content {
    Text(String),
    Drawn(Drawing),
}

impl Content {
    pub fn view(&self) -> AnyView {
        match self {
            Self::Text(text) => text.clone().into_any(),
            Self::Drawn(drawing) => drawing.draw(()),
        }
    }
}

#[derive(Clone, PartialEq)]
pub(crate) enum ToastIcon {
    Hidden,
    Drawn(Drawing),
}

/// Action d'une notification. Un `Callback` disparaîtrait avec le composant qui l'a créé, alors que la notification
/// lui survit : « Annuler » après la fermeture du panneau, par exemple.
pub(crate) struct Reaction<T>(Arc<dyn Fn(T) + Send + Sync>);

impl<T> Reaction<T> {
    pub fn new(run: impl Fn(T) + Send + Sync + 'static) -> Self {
        Self(Arc::new(run))
    }

    pub fn run(&self, value: T) {
        (self.0)(value);
    }
}

impl<T> Clone for Reaction<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

#[derive(Clone)]
pub(crate) struct Press {
    pub label: String,
    pub on_click: Reaction<MouseEvent>,
}

/// Notification en préparation. Rien ne s'affiche avant [`show`](Toast::show).
#[must_use = "appeler `.show()` pour l'afficher"]
#[derive(Clone, Default)]
pub struct Toast {
    pub(crate) id: Option<ToastId>,
    pub(crate) kind: Option<ToastKind>,
    pub(crate) title: Option<Content>,
    pub(crate) description: Option<Content>,
    pub(crate) custom: Option<Drawing<ToastId>>,
    pub(crate) icon: Option<ToastIcon>,
    pub(crate) action: Option<Press>,
    pub(crate) cancel: Option<Press>,
    /// En millisecondes ; infinie pour une notification qui reste.
    pub(crate) duration: Option<f64>,
    pub(crate) position: Option<ToastPosition>,
    pub(crate) close_button: Option<bool>,
    pub(crate) dismissible: Option<bool>,
    pub(crate) rich_colors: Option<bool>,
    pub(crate) invert: Option<bool>,
    pub(crate) unstyled: Option<bool>,
    pub(crate) class: Option<String>,
    pub(crate) style: Option<String>,
    pub(crate) classes: Option<ToastClasses>,
    pub(crate) toaster: Option<String>,
    pub(crate) on_dismiss: Option<Reaction<ToastId>>,
    pub(crate) on_auto_close: Option<Reaction<ToastId>>,
    pub(crate) is_promise: bool,
    /// Distingue deux envois au même nom.
    pub(crate) revision: u64,
}

/// Notification simple.
pub fn toast(title: impl Into<String>) -> Toast {
    Toast { title: Some(Content::Text(title.into())), ..Toast::default() }
}

pub fn success(title: impl Into<String>) -> Toast {
    toast(title).kind(ToastKind::Success)
}

pub fn info(title: impl Into<String>) -> Toast {
    toast(title).kind(ToastKind::Info)
}

pub fn warning(title: impl Into<String>) -> Toast {
    toast(title).kind(ToastKind::Warning)
}

pub fn error(title: impl Into<String>) -> Toast {
    toast(title).kind(ToastKind::Error)
}

/// Reste affichée tant qu'elle n'est pas remplacée ou fermée.
pub fn loading(title: impl Into<String>) -> Toast {
    toast(title).kind(ToastKind::Loading)
}

/// Contenu entièrement dessiné par l'appelant, sans le cadre habituel.
pub fn custom<V: IntoView + 'static>(view: impl Fn(ToastId) -> V + Send + Sync + 'static) -> Toast {
    Toast { custom: Some(Drawing::new(view)), ..Toast::default() }
}

/// Suit un travail : montre `waiting` pendant qu'il dure, puis la notification choisie d'après son résultat.
///
/// ```
/// # async fn deploy() -> Result<String, String> { Ok("production".into()) }
/// use rustui::toast;
///
/// toast::promise(deploy(), toast::loading("Deploying..."), |result| match result {
///     Ok(target) => toast::success(format!("Deployed to {target}")),
///     Err(reason) => toast::error("Deployment failed").description(reason),
/// });
/// ```
pub fn promise<T: 'static>(
    work: impl Future<Output = T> + 'static,
    waiting: Toast,
    done: impl FnOnce(T) -> Toast + 'static,
) -> ToastId {
    let id = Toast { is_promise: true, ..waiting }.show();
    if in_browser() {
        let shown = id.clone();
        leptos::task::spawn_local(async move {
            let result = done(work.await);
            result.id(shown).show();
        });
    }
    id
}

/// Ferme toutes les notifications.
pub fn dismiss() {
    for id in active() {
        STATE.with_borrow_mut(|state| state.dismissed.insert(id.clone()));
        publish(&Message::Dismiss(id));
    }
}

/// Notifications qui ne sont pas fermées.
pub fn active() -> Vec<ToastId> {
    STATE.with_borrow(|state| state.active().filter_map(|toast| toast.id.clone()).collect())
}

impl Toast {
    /// Nom choisi par l'appelant, pour mettre à jour la notification plus tard.
    pub fn id(mut self, id: impl Into<ToastId>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn kind(mut self, kind: ToastKind) -> Self {
        self.kind = Some(kind);
        self
    }

    pub fn title_view<V: IntoView + 'static>(mut self, view: impl Fn() -> V + Send + Sync + 'static) -> Self {
        self.title = Some(Content::Drawn(Drawing::new(move |()| view())));
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(Content::Text(description.into()));
        self
    }

    pub fn description_view<V: IntoView + 'static>(mut self, view: impl Fn() -> V + Send + Sync + 'static) -> Self {
        self.description = Some(Content::Drawn(Drawing::new(move |()| view())));
        self
    }

    /// Remplace l'icône du type.
    pub fn icon<V: IntoView + 'static>(mut self, view: impl Fn() -> V + Send + Sync + 'static) -> Self {
        self.icon = Some(ToastIcon::Drawn(Drawing::new(move |()| view())));
        self
    }

    pub fn without_icon(mut self) -> Self {
        self.icon = Some(ToastIcon::Hidden);
        self
    }

    /// Bouton principal. Il ferme la notification, sauf si l'évènement est annulé par `prevent_default`.
    pub fn action(mut self, label: impl Into<String>, on_click: impl Fn(MouseEvent) + Send + Sync + 'static) -> Self {
        self.action = Some(Press { label: label.into(), on_click: Reaction::new(on_click) });
        self
    }

    /// Bouton secondaire, qui ferme la notification.
    pub fn cancel(mut self, label: impl Into<String>, on_click: impl Fn(MouseEvent) + Send + Sync + 'static) -> Self {
        self.cancel = Some(Press { label: label.into(), on_click: Reaction::new(on_click) });
        self
    }

    /// Temps d'affichage : quatre secondes par défaut. Il s'arrête quand le pointeur survole les notifications.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration.as_secs_f64() * 1000.0);
        self
    }

    /// Reste affichée jusqu'à ce que quelqu'un la ferme.
    pub fn persistent(mut self) -> Self {
        self.duration = Some(f64::INFINITY);
        self
    }

    pub fn position(mut self, position: ToastPosition) -> Self {
        self.position = Some(position);
        self
    }

    pub fn close_button(mut self, shown: bool) -> Self {
        self.close_button = Some(shown);
        self
    }

    /// Faux pour empêcher de la fermer à la main.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = Some(dismissible);
        self
    }

    /// Colore le fond d'après le type.
    pub fn rich_colors(mut self, rich_colors: bool) -> Self {
        self.rich_colors = Some(rich_colors);
        self
    }

    pub fn invert(mut self, invert: bool) -> Self {
        self.invert = Some(invert);
        self
    }

    /// Retire toute la mise en forme par défaut.
    pub fn unstyled(mut self, unstyled: bool) -> Self {
        self.unstyled = Some(unstyled);
        self
    }

    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = Some(class.into());
        self
    }

    pub fn style(mut self, style: impl Into<String>) -> Self {
        self.style = Some(style.into());
        self
    }

    pub fn classes(mut self, classes: ToastClasses) -> Self {
        self.classes = Some(classes);
        self
    }

    /// N'affiche la notification que dans le `Toaster` qui porte ce nom.
    pub fn toaster(mut self, name: impl Into<String>) -> Self {
        self.toaster = Some(name.into());
        self
    }

    /// Appelé quand quelqu'un ferme la notification.
    pub fn on_dismiss(mut self, on_dismiss: impl Fn(ToastId) + Send + Sync + 'static) -> Self {
        self.on_dismiss = Some(Reaction::new(on_dismiss));
        self
    }

    /// Appelé quand elle disparaît d'elle-même.
    pub fn on_auto_close(mut self, on_auto_close: impl Fn(ToastId) + Send + Sync + 'static) -> Self {
        self.on_auto_close = Some(Reaction::new(on_auto_close));
        self
    }

    /// Affiche la notification, ou met à jour celle du même nom.
    pub fn show(mut self) -> ToastId {
        thread_local!(static NEXT: Cell<u64> = const { Cell::new(1) });
        let next = || NEXT.replace(NEXT.get() + 1);
        let id = self.id.get_or_insert_with(|| ToastId(next().to_string())).clone();
        self.revision = next();
        if in_browser() {
            let shown = STATE.with_borrow_mut(|state| state.add(id.clone(), self));
            publish(&Message::Show(Box::new(shown)));
        }
        id
    }

    /// Complète une mise à jour avec ce que l'envoi précédent avait de plus.
    fn over(self, old: &Self) -> Self {
        Self {
            id: self.id,
            kind: self.kind,
            title: self.title,
            description: self.description.or_else(|| old.description.clone()),
            custom: self.custom.or_else(|| old.custom.clone()),
            icon: self.icon.or_else(|| old.icon.clone()),
            action: self.action.or_else(|| old.action.clone()),
            cancel: self.cancel.or_else(|| old.cancel.clone()),
            duration: self.duration.or(old.duration),
            position: self.position.or(old.position),
            close_button: self.close_button.or(old.close_button),
            dismissible: self.dismissible.or(old.dismissible),
            rich_colors: self.rich_colors.or(old.rich_colors),
            invert: self.invert.or(old.invert),
            unstyled: self.unstyled.or(old.unstyled),
            class: self.class.or_else(|| old.class.clone()),
            style: self.style.or_else(|| old.style.clone()),
            classes: self.classes.or_else(|| old.classes.clone()),
            toaster: self.toaster.or_else(|| old.toaster.clone()),
            on_dismiss: self.on_dismiss.or_else(|| old.on_dismiss.clone()),
            on_auto_close: self.on_auto_close.or_else(|| old.on_auto_close.clone()),
            is_promise: self.is_promise || old.is_promise,
            revision: self.revision,
        }
    }
}

// ------------------------------------------------------------------ état partagé

pub(crate) enum Message {
    Show(Box<Toast>),
    Dismiss(ToastId),
}

type Subscriber = Rc<dyn Fn(&Message)>;

#[derive(Default)]
struct State {
    toasts: Vec<Toast>,
    dismissed: HashSet<ToastId>,
    /// Fermetures annoncées à la prochaine image : un nouvel envoi du même nom les annule.
    leaving: HashMap<ToastId, AnimationFrameRequestHandle>,
    subscribers: Vec<(u64, Subscriber)>,
    last: u64,
}

thread_local!(static STATE: RefCell<State> = RefCell::new(State::default()));

impl State {
    fn active(&self) -> impl Iterator<Item = &Toast> {
        self.toasts.iter().filter(|toast| toast.id.as_ref().is_some_and(|id| !self.dismissed.contains(id)))
    }

    fn add(&mut self, id: ToastId, toast: Toast) -> Toast {
        if let Some(frame) = self.leaving.remove(&id) {
            frame.cancel();
            self.dismissed.remove(&id);
        }
        if self.dismissed.remove(&id) {
            self.toasts.retain(|toast| toast.id.as_ref() != Some(&id));
        }
        if let Some(old) = self.toasts.iter_mut().find(|toast| toast.id.as_ref() == Some(&id)) {
            *old = toast.over(old);
            return old.clone();
        }
        self.toasts.push(toast.clone());
        let mut extra = self.toasts.len().saturating_sub(KEPT);
        let dismissed = &mut self.dismissed;
        self.toasts.retain(|toast| {
            let forgotten = extra > 0 && toast.id.as_ref().is_some_and(|id| dismissed.remove(id));
            extra -= usize::from(forgotten);
            !forgotten
        });
        toast
    }
}

fn publish(message: &Message) {
    let subscribers: Vec<Subscriber> =
        STATE.with_borrow(|state| state.subscribers.iter().map(|(_, subscriber)| subscriber.clone()).collect());
    for subscriber in subscribers {
        subscriber(message);
    }
}

/// Écoute les envois, en commençant par ceux qui ont précédé. Rend la clé qui permet d'arrêter.
pub(crate) fn subscribe(subscriber: impl Fn(&Message) + 'static) -> u64 {
    let subscriber: Subscriber = Rc::new(subscriber);
    let (key, earlier) = STATE.with_borrow_mut(|state| {
        state.last += 1;
        state.subscribers.push((state.last, subscriber.clone()));
        (state.last, state.active().cloned().collect::<Vec<_>>())
    });
    for toast in earlier {
        subscriber(&Message::Show(Box::new(toast)));
    }
    key
}

pub(crate) fn unsubscribe(key: u64) {
    STATE.with_borrow_mut(|state| state.subscribers.retain(|(other, _)| *other != key));
}
