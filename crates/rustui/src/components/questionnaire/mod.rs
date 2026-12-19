//! Questionnaire posé une question à la fois.
//! D'après le composant `questionnaire` de ReUI et `@shadcn/react` (MIT, Keenthemes Inc / shadcn).

mod check;
mod engine;

pub use engine::{
    QuestionnaireAnswer, QuestionnaireEntry, QuestionnaireProgressState, QuestionnaireShortcuts, QuestionnaireStatus,
};

use super::{ButtonSize, ButtonVariant, button_variants};
use crate::behavior::{ElementSlot, auto_id, flag};
use crate::forward::forward_attrs;
use crate::icons::lucide;
use crate::overlay::Slot;
use crate::overlay::dom::{hold, microtask};
use crate::{As, Icon, cn};
use engine::{Control, Item, Root, next_id, start};
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::prelude::Closure;
use leptos::web_sys::{Event, HtmlInputElement, MouseEvent, MutationObserver, MutationObserverInit, SubmitEvent};

fn root(part: &str) -> Root {
    use_context().unwrap_or_else(|| panic!("{part} doit se trouver dans un Questionnaire"))
}

fn item(part: &str) -> Item {
    use_context().unwrap_or_else(|| panic!("{part} doit se trouver dans un QuestionnaireItem"))
}

fn truth(on: bool) -> Option<&'static str> {
    on.then_some("true")
}

fn or_false(prop: MaybeProp<bool>) -> Signal<bool> {
    Signal::derive(move || prop.get().unwrap_or(false))
}

/// Formulaire qui pose ses questions une par une.
///
/// Les réponses se lisent dans le formulaire à l'envoi, sous le nom de chaque question.
#[component]
pub fn Questionnaire(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Questions, dans l'ordre. Sans cette liste, les étapes sont celles des [`QuestionnaireItem`] affichés.
    #[prop(optional, into)]
    items: Option<Signal<Vec<QuestionnaireEntry>>>,
    /// Question affichée au départ ; la première sinon.
    #[prop(optional, into)]
    default_item: Option<String>,
    /// Question affichée, si l'appelant la pilote avec `on_item_change`.
    #[prop(optional, into)]
    item: Option<Signal<String>>,
    #[prop(optional, into)] on_item_change: Option<Callback<String>>,
    /// Touches qui choisissent une réponse : A, B, C… ou 1, 2, 3…
    #[prop(optional, into)]
    shortcuts: Option<QuestionnaireShortcuts>,
    /// Laisse aussi le navigateur vérifier les champs.
    #[prop(optional)]
    native_validation: bool,
    /// Appelé à l'envoi, une fois toutes les questions vérifiées. `ev.prevent_default()` retient l'envoi au serveur.
    #[prop(optional, into)]
    on_submit: Option<Callback<SubmitEvent>>,
    /// Appelé à la remise à zéro. `ev.prevent_default()` l'annule.
    #[prop(optional, into)]
    on_reset: Option<Callback<Event>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let first = match items {
        Some(items) => start(&items.get_untracked(), default_item.clone()),
        None => default_item.clone(),
    };
    let root = Root {
        entries: items,
        shortcuts,
        native: native_validation,
        form: Slot::new(),
        items: RwSignal::default(),
        order: RwSignal::new(0),
        own: RwSignal::new(first),
        given: item,
        on_item: on_item_change,
        default: StoredValue::new(default_item),
        target: StoredValue::new(None),
    };
    root.follow();
    check::warn_of_gaps(root);
    watch_order(root);
    let progress = Memo::new(move |_| root.progress());
    let reset = move |ev: Event| {
        if let Some(on_reset) = on_reset {
            on_reset.run(ev.clone());
        }
        if !ev.default_prevented() {
            root.reset();
        }
    };
    let submit = move |ev: SubmitEvent| {
        if root.submitted(&ev)
            && let Some(on_submit) = on_submit
        {
            on_submit.run(ev);
        }
    };
    view! {
        <form
            data-slot="questionnaire"
            data-current=move || progress.get().current
            data-first=move || flag(progress.get().first)
            data-last=move || flag(progress.get().last)
            data-total=move || progress.get().total
            data-shortcuts=shortcuts.map(QuestionnaireShortcuts::as_str)
            novalidate=!native_validation
            class=move || cn!("cn-questionnaire flex w-full min-w-0 flex-col", class.get().unwrap_or_default())
            on:keydown=move |ev| root.keydown(ev)
            on:reset=move |ev| reset(ev)
            {..root.form.capture()}
            on:submit=submit
        >
            <Provider value=root>{children.map(|c| c())}</Provider>
        </form>
    }
}

/// L'ordre des questions et des réponses suit la page, que l'appelant peut réarranger.
fn watch_order(root: Root) {
    Effect::new(move |_| {
        let Some(form) = root.form.get() else { return };
        let changed = Closure::<dyn Fn()>::new(move || {
            root.order.try_update(|order| *order += 1);
        });
        let Ok(observer) = MutationObserver::new(changed.as_ref().unchecked_ref()) else { return };
        let what = MutationObserverInit::new();
        what.set_child_list(true);
        what.set_subtree(true);
        if observer.observe_with_options(&form, &what).is_ok() {
            hold(Observed(observer, changed));
        }
    });
}

/// Garde la fonction en vie aussi longtemps que l'observation.
struct Observed(MutationObserver, #[allow(dead_code)] Closure<dyn Fn()>);

impl Drop for Observed {
    fn drop(&mut self) {
        self.0.disconnect();
    }
}

/// Avancement, annoncé aux lecteurs d'écran : « Question 1 of 3 ».
#[component]
pub fn QuestionnaireProgress(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Texte de l'avancement, à la place de « Question 1 of 3 ».
    #[prop(optional, into)]
    label: Option<Callback<QuestionnaireProgressState, String>>,
    /// Contenu dessiné d'après l'avancement ; le texte reste annoncé aux lecteurs d'écran.
    #[prop(optional, into)]
    render: Option<Callback<Signal<QuestionnaireProgressState>, AnyView>>,
) -> impl IntoView {
    let root = root("QuestionnaireProgress");
    let state = Memo::new(move |_| root.progress());
    let some = move || Some(state.get()).filter(|state| state.total > 0);
    let text = Memo::new(move |_| {
        let state = some()?;
        Some(match label {
            Some(label) => label.run(state),
            None => format!("Question {} of {}", state.current, state.total),
        })
    });
    view! {
        <div
            data-slot="questionnaire-progress"
            role="progressbar"
            aria-label="Questionnaire progress"
            aria-live="polite"
            aria-valuemin=move || some().map(|_| "1")
            aria-valuemax=move || some().map(|state| state.total)
            aria-valuenow=move || some().map(|state| state.current)
            aria-valuetext=move || text.get()
            data-current=move || state.get().current
            data-first=move || flag(state.get().first)
            data-last=move || flag(state.get().last)
            data-total=move || state.get().total
            class=move || {
                cn!(
                    "cn-questionnaire-progress min-h-[1lh] w-fit min-w-[14ch] font-medium text-muted-foreground tabular-nums",
                    class.get().unwrap_or_default()
                )
            }
        >
            {match render {
                Some(render) => render.run(state.into()),
                None => (move || text.get()).into_any(),
            }}
        </div>
    }
}

/// Une question et ses réponses. Seule la question en cours est visible.
#[component]
pub fn QuestionnaireItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Nom de la question, qui est aussi celui du champ envoyé.
    #[prop(into)]
    name: String,
    /// Accepte plusieurs réponses.
    #[prop(into, optional)]
    multiple: MaybeProp<bool>,
    /// Exige une réponse ; sinon [`QuestionnaireSkip`] permet de passer.
    #[prop(into, optional)]
    required: MaybeProp<bool>,
    /// Signale une erreur décidée par l'appelant.
    #[prop(into, optional)]
    invalid: MaybeProp<bool>,
    /// Retire la question du parcours.
    #[prop(into, optional)]
    disabled: MaybeProp<bool>,
    #[prop(optional, into)] on_status_change: Option<Callback<QuestionnaireStatus>>,
    /// Identifiants d'autres éléments qui décrivent la question.
    #[prop(into, optional)]
    described_by: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let root = root("QuestionnaireItem");
    let (disabled, required, multiple) = (or_false(disabled), or_false(required), or_false(multiple));
    let item = Item::new(root, name, disabled, required, multiple, or_false(invalid));
    Effect::new(move |_| root.items.update(|items| items.push(item)));
    on_cleanup(move || {
        root.items.try_update(|items| items.retain(|own| *own != item));
    });
    item.keep_one();
    Effect::new(move |before: Option<QuestionnaireStatus>| {
        let status = item.status.get();
        if before.unwrap_or_default() != status
            && let Some(changed) = on_status_change
        {
            changed.run(status);
        }
        status
    });
    let active = Memo::new(move |_| item.is_active());
    let faulty = Memo::new(move |_| item.is_faulty());
    let description = move || {
        let errors = if faulty.get() { item.errors.get() } else { Vec::new() };
        let ids = item.descriptions.get().into_iter().chain(errors).chain(described_by.get());
        Some(ids.collect::<Vec<_>>().join(" ")).filter(|ids| !ids.is_empty())
    };
    let keys = move || {
        let state = root.progress();
        let keys = [
            ("Meta+Enter Control+Enter", true),
            ("ArrowUp ArrowDown", !item.answers().is_empty()),
            ("ArrowLeft", !state.first),
            ("ArrowRight", !state.last && item.status.get() != QuestionnaireStatus::Unanswered),
        ];
        let keys = keys.into_iter().filter(|(_, on)| *on).map(|(keys, _)| keys);
        active.get().then(|| keys.collect::<Vec<_>>().join(" "))
    };
    view! {
        <fieldset
            data-slot="questionnaire-item"
            tabindex="-1"
            disabled=move || disabled.get()
            hidden=move || !active.get()
            inert=move || !active.get()
            aria-describedby=description
            aria-invalid=move || truth(faulty.get())
            aria-keyshortcuts=keys
            data-active=move || flag(active.get())
            data-disabled=move || flag(disabled.get())
            data-invalid=move || flag(faulty.get())
            data-multiple=move || flag(multiple.get())
            data-required=move || flag(required.get())
            data-status=move || item.status.get().as_str()
            class=move || cn!("cn-questionnaire-item min-w-0 border-0 p-0 outline-none", class.get().unwrap_or_default())
            {..item.element.capture()}
        >
            <Provider value=item>{children.map(|c| c())}</Provider>
        </fieldset>
    }
}

/// Intitulé de la question, dans une `<legend>` sauf avec `render`.
#[component]
pub fn QuestionnaireTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(optional)] render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let class = Signal::derive(move || {
        cn!("cn-questionnaire-title cn-font-heading text-pretty", class.get().unwrap_or_default())
    });
    match render {
        Some(render) => render
            .slot("questionnaire-title")
            .class(class)
            .attrs([("id", Signal::derive(move || id.get()))])
            .view(children),
        None => view! {
            <legend data-slot="questionnaire-title" id=move || id.get() class=move || class.get()>
                {children.map(|c| c())}
            </legend>
        }
        .into_any(),
    }
}

/// Inscrit un identifiant dans une liste tant que l'élément est là.
fn enlist(list: RwSignal<Vec<String>>, id: Signal<Option<String>>) {
    let own = StoredValue::new(None::<String>);
    let replace = move |next: Option<String>| {
        let Some(before) = own.try_get_value() else { return };
        own.try_set_value(next.clone());
        list.try_update(|ids| {
            ids.retain(|id| Some(id) != before.as_ref());
            ids.extend(next);
        });
    };
    Effect::new(move |_| replace(id.get()));
    on_cleanup(move || replace(None));
}

/// Précision sous l'intitulé, lue avec la question.
#[component]
pub fn QuestionnaireDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(optional)] render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let id = auto_id(id);
    enlist(item("QuestionnaireDescription").descriptions, id);
    render
        .unwrap_or_else(As::p)
        .slot("questionnaire-description")
        .class(Signal::derive(move || {
            let base = "cn-questionnaire-description text-pretty text-muted-foreground";
            cn!(base, class.get().unwrap_or_default())
        }))
        .attrs([("id", id)])
        .view(children)
}

/// Groupe des réponses.
#[component]
pub fn QuestionnaireChoices(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let shortcuts = item("QuestionnaireChoices").root.shortcuts;
    view! {
        <div
            data-slot="questionnaire-choices"
            data-shortcuts=shortcuts.map(QuestionnaireShortcuts::as_str)
            class=move || {
                cn!("cn-questionnaire-choices group/questionnaire-choices grid min-w-0", class.get().unwrap_or_default())
            }
        >
            {children.map(|c| c())}
        </div>
    }
}

/// Réponse à choisir : bouton radio, ou case à cocher si la question accepte plusieurs réponses.
#[component]
pub fn QuestionnaireChoice(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into)] value: String,
    /// Choisie au départ, et après une remise à zéro.
    #[prop(optional)]
    default_checked: bool,
    /// État piloté par l'appelant, avec `on_checked_change`.
    #[prop(optional, into)]
    checked: Option<Signal<bool>>,
    #[prop(optional, into)] on_checked_change: Option<Callback<bool>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let item = item("QuestionnaireChoice");
    let own_disabled = or_false(disabled);
    let control = Control {
        id: next_id(),
        element: Slot::new(),
        value: Some(StoredValue::new(value.clone())),
        own_disabled,
        disabled: Signal::derive(move || own_disabled.get() || item.disabled.get()),
    };
    item.register(control, default_checked);
    let skipped = move || item.status.get() == QuestionnaireStatus::Skipped;
    let on = Memo::new(move |_| match checked {
        Some(checked) => checked.get() && !skipped(),
        None => item.chosen.with(|ids| ids.contains(&control.id)),
    });
    if let Some(checked) = checked {
        Effect::new(move |_| {
            item.resets.track();
            if checked.get() {
                item.choose(control.id, true);
            } else {
                item.mark(control.id, false);
            }
        });
    }
    // Le navigateur coche de lui-même, et décoche les voisins : on remet l'état connu à chaque occasion.
    let refused = RwSignal::new(0_u32);
    Effect::new(move |_| {
        item.resets.track();
        refused.track();
        let on = on.get();
        let by_default = checked.map_or(default_checked, |checked| checked.get());
        if let Some(input) = control.input() {
            input.set_default_checked(by_default);
            input.set_checked(on);
        }
    });
    let change = move |ev: Event| {
        let now = event_target::<HtmlInputElement>(&ev).checked();
        if let Some(changed) = on_checked_change {
            changed.run(now);
        }
        match checked {
            None => item.choose(control.id, now),
            Some(checked) => {
                if skipped() && checked.get_untracked() == now {
                    item.choose(control.id, now);
                }
                microtask(move || {
                    refused.try_update(|count| *count += 1);
                });
            }
        }
    };
    let id = auto_id(MaybeProp::default());
    let off = control.disabled;
    let kind = move || if item.multiple.get() { "checkbox" } else { "radio" };
    let key = Memo::new({
        let value = value.clone();
        move |_| item.key_of(control.id, &value).map(String::from)
    });
    let faulty = Memo::new(move |_| item.is_faulty());
    let keys = move || {
        let keys = [key.get(), (on.get() && !off.get()).then(|| "Enter".to_string())];
        Some(keys.into_iter().flatten().collect::<Vec<_>>().join(" ")).filter(|keys| !keys.is_empty())
    };
    let is_alone = move || item.answers().iter().all(|control| control.value.is_some());
    view! {
        <label
            data-slot="questionnaire-choice"
            data-checked=move || flag(on.get())
            data-unchecked=move || flag(!on.get())
            data-disabled=move || flag(off.get())
            data-invalid=move || flag(faulty.get())
            data-shortcut=move || key.get()
            data-type=kind
            class=move || {
                cn!(
                    "cn-questionnaire-choice group/questionnaire-choice relative flex min-h-11 cursor-pointer items-start text-start transition-colors outline-none select-none data-disabled:pointer-events-none data-disabled:cursor-not-allowed data-disabled:opacity-50",
                    class.get().unwrap_or_default()
                )
            }
        >
            <input
                data-slot="questionnaire-choice-input"
                data-checked=move || flag(on.get())
                data-unchecked=move || flag(!on.get())
                data-disabled=move || flag(off.get())
                data-invalid=move || flag(faulty.get())
                data-shortcut=move || key.get()
                data-type=kind
                aria-invalid=move || truth(faulty.get())
                aria-keyshortcuts=keys
                id=move || id.get()
                type=kind
                name=move || (!skipped()).then(|| item.name.get_value())
                value=value
                disabled=move || off.get()
                required=move || item.required.get() && !item.multiple.get() && is_alone()
                class="cn-questionnaire-choice-input absolute inset-0 z-10 size-full cursor-pointer opacity-0"
                {..control.element.capture()}
                on:change=change
            />
            <span
                aria-hidden="true"
                data-slot="questionnaire-choice-indicator"
                class="cn-questionnaire-choice-indicator pointer-events-none relative flex shrink-0 items-center justify-center border group-data-[type=radio]/questionnaire-choice:rounded-full"
            >
                <span
                    data-slot="questionnaire-choice-indicator-dot"
                    class="cn-questionnaire-choice-indicator-dot hidden rounded-full group-data-[type=checkbox]/questionnaire-choice:hidden group-data-checked/questionnaire-choice:block"
                ></span>
                <Icon
                    icon=lucide::CHECK_ICON
                    class="cn-questionnaire-choice-indicator-check hidden group-data-[type=radio]/questionnaire-choice:hidden group-data-checked/questionnaire-choice:block"
                    attr:data-slot="questionnaire-choice-indicator-check"
                />
            </span>
            <span
                data-slot="questionnaire-choice-label"
                class="cn-questionnaire-choice-label cn-questionnaire-choice-content flex min-w-0 flex-1 flex-col leading-snug"
            >
                {children.map(|c| c())}
            </span>
            <span
                data-slot="questionnaire-choice-shortcut"
                data-shortcut=move || key.get()
                aria-hidden="true"
                hidden=move || key.get().is_none()
                class="cn-questionnaire-choice-shortcut cn-questionnaire-shortcut pointer-events-none ms-auto hidden shrink-0 group-data-[shortcut]/questionnaire-choice:inline-flex"
            >
                {move || key.get()}
            </span>
        </label>
    }
}

/// Précision sous l'intitulé d'une réponse.
#[component]
pub fn QuestionnaireChoiceDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <span
            data-slot="questionnaire-choice-description"
            class=move || cn!("cn-questionnaire-choice-description", class.get().unwrap_or_default())
        >
            {children.map(|c| c())}
        </span>
    }
}

/// Réponse libre. Elle porte le même nom de champ que les choix : écrire retire le choix, et inversement.
#[component]
pub fn QuestionnaireInput(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(default = "text")] r#type: &'static str,
    /// Texte au départ, et après une remise à zéro.
    #[prop(optional, into)]
    default_value: Option<String>,
    /// Texte piloté par l'appelant, avec `on_value_change`.
    #[prop(optional, into)]
    value: Option<Signal<String>>,
    #[prop(optional, into)] on_value_change: Option<Callback<String>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
) -> impl IntoView {
    let item = item("QuestionnaireInput");
    let own_disabled = or_false(disabled);
    let control = Control {
        id: next_id(),
        element: Slot::new(),
        value: None,
        own_disabled,
        disabled: Signal::derive(move || own_disabled.get() || item.disabled.get()),
    };
    let is_text = |text: &str| !text.trim().is_empty();
    let filled_first = default_value.as_deref().is_some_and(is_text);
    item.register(control, filled_first);
    let typed = RwSignal::new(filled_first);
    let filled = Memo::new(move |_| value.map_or_else(|| typed.get(), |value| value.with(|text| is_text(text))));
    Effect::new(move |before: Option<u32>| {
        let resets = item.resets.get();
        match value {
            Some(_) if filled.get() => item.choose(control.id, true),
            Some(_) => item.mark(control.id, false),
            None if before.is_some() => typed.set(filled_first),
            None => {}
        }
        resets
    });
    let input = move |ev: Event| {
        let text = event_target_value(&ev);
        let now = is_text(&text);
        if let Some(changed) = on_value_change {
            changed.run(text);
        }
        if value.is_none() {
            typed.set(now);
            item.choose(control.id, now);
        } else if let (Some(value), Some(input)) = (value, control.input()) {
            // Un texte refusé par l'appelant ne reste pas à l'écran.
            microtask(move || {
                if let Some(text) = value.try_get_untracked().filter(|text| *text != input.value()) {
                    input.set_value(&text);
                }
            });
        }
    };
    let chosen = move || item.chosen.with(|ids| ids.contains(&control.id));
    let id = auto_id(id);
    let off = control.disabled;
    let faulty = Memo::new(move |_| item.is_faulty());
    let text = StoredValue::new(default_value);
    let shown = move || value.map_or_else(|| text.get_value(), |value| Some(value.get()));
    let target = ElementSlot::new();
    forward_attrs(target, move |attrs| {
        view! {
            <div
                data-slot="questionnaire-input-wrapper"
                class="cn-questionnaire-input-wrapper group/questionnaire-input relative min-w-0"
            >
                <input
                    data-slot="questionnaire-input"
                    data-filled=move || flag(filled.get())
                    data-empty=move || flag(!filled.get())
                    data-disabled=move || flag(off.get())
                    data-invalid=move || flag(faulty.get())
                    aria-invalid=move || truth(faulty.get())
                    aria-keyshortcuts=move || (filled.get() && chosen() && !off.get()).then_some("Enter")
                    id=move || id.get()
                    type=r#type
                    name=move || chosen().then(|| item.name.get_value())
                    form=move || (!chosen()).then_some("")
                    value=shown
                    prop:value=move || value.map(|value| value.get())
                    placeholder=move || placeholder.get()
                    disabled=move || off.get()
                    class=move || {
                        cn!(
                            "cn-questionnaire-input min-h-11 w-full min-w-0 transition-[color,box-shadow,background-color] outline-none disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 sm:min-h-0 selection:bg-primary selection:text-primary-foreground placeholder:text-muted-foreground",
                            class.get().unwrap_or_default()
                        )
                    }
                    {..attrs}
                    {..target.capture()}
                    {..control.element.capture()}
                    on:input=input
                />
            </div>
        }
        .into_any()
    })
}

/// Message d'erreur, montré quand l'utilisateur avance sans avoir répondu ou quand la question est `invalid`.
#[component]
pub fn QuestionnaireError(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    /// Texte à la place du message habituel ; sans valeur, celui-ci revient.
    #[prop(into, optional)]
    message: MaybeProp<String>,
) -> impl IntoView {
    let item = item("QuestionnaireError");
    let id = auto_id(id);
    enlist(item.errors, id);
    let faulty = Memo::new(move |_| item.is_faulty());
    let text = move || {
        let usual = if item.required.get() {
            "Choose an answer to continue."
        } else {
            "Choose an answer or skip this question."
        };
        message.get().unwrap_or_else(|| usual.to_string())
    };
    view! {
        <p
            data-slot="questionnaire-error"
            data-invalid=move || flag(faulty.get())
            id=move || id.get()
            role=move || faulty.get().then_some("alert")
            hidden=move || !faulty.get()
            class=move || cn!("cn-questionnaire-error text-destructive", class.get().unwrap_or_default())
        >
            {text}
        </p>
    }
}

/// Rangée des boutons du questionnaire.
#[component]
pub fn QuestionnaireActions(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div
            data-slot="questionnaire-actions"
            class=move || {
                cn!(
                    "cn-questionnaire-actions grid min-h-11 w-full grid-cols-[minmax(0,1fr)_auto_auto] items-center",
                    class.get().unwrap_or_default()
                )
            }
        >
            {children.map(|c| c())}
        </div>
    }
}

/// Apparence et état d'un bouton du questionnaire.
struct Step {
    slot: &'static str,
    class: &'static str,
    label: &'static str,
    /// Entrée déclenche-t-elle aussi ce bouton ?
    enter: bool,
    visible: Memo<bool>,
    action: Option<fn(Root)>,
    root: Root,
    given: MaybeProp<String>,
    variant: Signal<ButtonVariant>,
    size: Signal<ButtonSize>,
    disabled: Signal<bool>,
}

impl Step {
    fn view(self, children: Option<Children>) -> impl IntoView {
        let Step { slot, class, label, enter, visible, action, root, given, variant, size, disabled } = self;
        let key = move || (enter && visible.get() && !disabled.get()).then_some("Enter");
        let press = move |ev: MouseEvent| {
            if let Some(action) = action.filter(|_| !ev.default_prevented()) {
                action(root);
            }
        };
        view! {
            <button
                data-slot=slot
                type=if action.is_some() { "button" } else { "submit" }
                data-size=move || size.get().as_str()
                data-variant=move || variant.get().as_str()
                data-disabled=move || flag(disabled.get())
                data-shortcut=key
                data-status=move || root.status().map(QuestionnaireStatus::as_str)
                data-visible=move || flag(visible.get())
                data-hidden=move || flag(!visible.get())
                aria-hidden=move || truth(!visible.get())
                aria-keyshortcuts=key
                disabled=move || disabled.get()
                hidden=move || !visible.get()
                inert=move || !visible.get()
                tabindex=move || (!visible.get()).then_some("-1")
                class=move || {
                    let base = button_variants(Some(variant.get()), Some(size.get()));
                    cn!(base, class, given.get().unwrap_or_default())
                }
                on:click=press
            >
                {match children {
                    Some(children) => children().into_any(),
                    None => label.into_any(),
                }}
            </button>
        }
    }
}

/// Revient à la question précédente. Caché sur la première.
#[component]
pub fn QuestionnairePrevious(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = ButtonVariant::Outline.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::Default.into())] size: Signal<ButtonSize>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let root = root("QuestionnairePrevious");
    Step {
        slot: "questionnaire-previous",
        class: "cn-questionnaire-previous col-start-1 row-start-1 min-h-11 justify-self-start sm:min-h-0",
        label: "Previous",
        enter: false,
        visible: Memo::new(move |_| root.progress().total > 1 && !root.progress().first),
        action: Some(Root::previous),
        root,
        given: class,
        variant,
        size,
        disabled: or_false(disabled),
    }
    .view(children)
}

/// Passe la question sans y répondre. Caché si elle est obligatoire.
#[component]
pub fn QuestionnaireSkip(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = ButtonVariant::Outline.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::Default.into())] size: Signal<ButtonSize>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let root = root("QuestionnaireSkip");
    Step {
        slot: "questionnaire-skip",
        class: "cn-questionnaire-skip col-start-2 row-start-1 min-h-11 justify-self-end sm:min-h-0",
        label: "Skip",
        enter: false,
        visible: Memo::new(move |_| root.required() == Some(false)),
        action: Some(Root::skip),
        root,
        given: class,
        variant,
        size,
        disabled: or_false(disabled),
    }
    .view(children)
}

/// Avance à la question suivante si celle-ci a une réponse. Caché sur la dernière.
#[component]
pub fn QuestionnaireNext(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = ButtonVariant::Default.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::Default.into())] size: Signal<ButtonSize>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let root = root("QuestionnaireNext");
    Step {
        slot: "questionnaire-next",
        class: "cn-questionnaire-next col-start-3 row-start-1 min-h-11 justify-self-end sm:min-h-0",
        label: "Next",
        enter: true,
        visible: Memo::new(move |_| root.progress().total > 1 && !root.progress().last),
        action: Some(Root::next),
        root,
        given: class,
        variant,
        size,
        disabled: or_false(disabled),
    }
    .view(children)
}

/// Envoie les réponses. Visible sur la dernière question seulement.
#[component]
pub fn QuestionnaireSubmit(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = ButtonVariant::Default.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::Default.into())] size: Signal<ButtonSize>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let root = root("QuestionnaireSubmit");
    Step {
        slot: "questionnaire-submit",
        class: "cn-questionnaire-submit col-start-3 row-start-1 min-h-11 justify-self-end sm:min-h-0",
        label: "Submit",
        enter: true,
        visible: Memo::new(move |_| root.progress().last),
        action: None,
        root,
        given: class,
        variant,
        size,
        disabled: or_false(disabled),
    }
    .view(children)
}
