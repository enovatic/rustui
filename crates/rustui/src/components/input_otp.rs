//! Saisie d'un code à usage unique : d'après `input-otp.tsx` (MIT, shadcn) et input-otp (MIT, Guilherme Rodz).
//!
//! Un seul champ de texte, invisible, couvre les cases : le clavier, le collage et le remplissage automatique du
//! navigateur y fonctionnent comme dans n'importe quel champ.

use crate::behavior::{Controlled, ElementSlot};
use crate::cn;
use crate::forward::forward_attrs;
use crate::icons::{Icon, lucide};
use crate::overlay::dom::{Slot, active_element, add_rule, html, listen, observe_size, style_of, supports};
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{ClipboardEvent, Event, HtmlElement, HtmlInputElement};
use std::time::Duration;

/// Chiffres seulement, à donner à `pattern`.
pub const REGEXP_ONLY_DIGITS: &str = r"^\d+$";
/// Lettres sans accent seulement.
pub const REGEXP_ONLY_CHARS: &str = "^[a-zA-Z]+$";
/// Chiffres et lettres sans accent.
pub const REGEXP_ONLY_DIGITS_AND_CHARS: &str = "^[a-zA-Z0-9]+$";

/// Place que prend l'icône d'un gestionnaire de mots de passe, en pixels.
const BADGE: f64 = 40.0;
const MANAGERS: &str =
    "[data-lastpass-icon-root],com-1password-button,[data-dashlanecreated],[style$=\"2147483647 !important;\"]";

/// Le champ doit rester invisible même sélectionné ou rempli par le navigateur.
const RULES: &str = "[data-input-otp] + * { pointer-events: all !important; }
@supports (-webkit-touch-callout: none) { [data-input-otp] { letter-spacing: -.6em !important; font-weight: 100 !important; font-stretch: ultra-condensed; font-optical-sizing: none !important; left: -1px !important; right: 1px !important; } }
[data-input-otp]:-webkit-autofill { background: transparent !important; color: transparent !important; border-color: transparent !important; opacity: 0 !important; box-shadow: none !important; -webkit-box-shadow: none !important; -webkit-text-fill-color: transparent !important; }
[data-input-otp]:autofill { background: transparent !important; color: transparent !important; border-color: transparent !important; opacity: 0 !important; box-shadow: none !important; -webkit-box-shadow: none !important; -webkit-text-fill-color: transparent !important; }
[data-input-otp]::selection { background: transparent !important; color: transparent !important; }";

/// Sans JavaScript, les cases ne se remplissent pas : le champ devient visible.
const WITHOUT_SCRIPT: &str = "<style>
[data-input-otp] {
  --nojs-bg: white !important;
  --nojs-fg: black !important;

  background-color: var(--nojs-bg) !important;
  color: var(--nojs-fg) !important;
  caret-color: var(--nojs-fg) !important;
  letter-spacing: .25em !important;
  text-align: center !important;
  border: 1px solid var(--nojs-fg) !important;
  border-radius: 4px !important;
  width: 100% !important;
}
@media (prefers-color-scheme: dark) {
  [data-input-otp] {
    --nojs-bg: black !important;
    --nojs-fg: white !important;
  }
}</style>";

#[derive(Clone, Copy)]
struct Otp {
    state: Controlled<String>,
    max: usize,
    container: Slot,
    input: Slot,
    focused: RwSignal<bool>,
    /// Sélection du champ, recopiée dans les cases.
    selection: RwSignal<(Option<u32>, Option<u32>)>,
    before: StoredValue<(Option<u32>, Option<u32>)>,
    badge: RwSignal<bool>,
    badge_fits: RwSignal<bool>,
}

fn length(text: &str) -> usize {
    text.encode_utf16().count()
}

fn field_of(slot: Slot) -> Option<HtmlInputElement> {
    slot.peek()?.dyn_into().ok()
}

fn selection_of(input: &HtmlInputElement) -> (Option<u32>, Option<u32>) {
    (input.selection_start().ok().flatten(), input.selection_end().ok().flatten())
}

impl Otp {
    fn mirror(self, selection: (Option<u32>, Option<u32>)) {
        if self.selection.get_untracked() != selection {
            self.selection.set(selection);
        }
    }

    /// Hors de la fin du code, le curseur sélectionne le caractère de sa case, pour que la frappe le remplace.
    fn selection_changed(self) {
        let Some(input) = field_of(self.input) else { return };
        if active_element().as_ref() != Some(&input) {
            return self.mirror((None, None));
        }
        let (start, end) = selection_of(&input);
        let typed = length(&input.value()) as u32;
        let max = self.max as u32;
        let mut chosen = None;
        let single = start.filter(|start| Some(*start) == end && typed != 0);
        if let Some(caret) = single.filter(|caret| !(*caret == typed && typed < max)) {
            if caret == 0 {
                chosen = Some((0, 1, "forward"));
            } else if caret == max {
                chosen = Some((caret - 1, caret, "backward"));
            } else if max > 1 && typed > 1 {
                let mut back = 0;
                let mut direction = None;
                if let (Some(from), Some(to)) = self.before.get_value() {
                    let backward = caret < to;
                    direction = Some(if backward { "backward" } else { "forward" });
                    let was_inserting = from == to && from < max;
                    if backward && !was_inserting {
                        back = 1;
                    }
                }
                let from = caret.saturating_sub(back);
                chosen = Some((from, from + 1, direction.unwrap_or("none")));
            }
        }
        let next = match chosen {
            Some((from, to, direction)) => {
                let _ = input.set_selection_range_with_direction(from, to, direction);
                (Some(from), Some(to))
            }
            None => (start, end),
        };
        self.before.set_value(next);
        self.mirror(next);
    }

    /// Place le curseur après le dernier caractère, ou sur la dernière case si le code est complet.
    fn select_end(self, input: &HtmlInputElement) {
        let end = length(&input.value()) as u32;
        let start = end.min((self.max as u32).saturating_sub(1));
        let _ = input.set_selection_range(start, end);
        self.mirror((Some(start), Some(end)));
    }

    fn is_active(self, index: usize) -> bool {
        let index = index as u32;
        let (Some(start), Some(end)) = self.selection.get() else { return false };
        self.focused.get() && (start == end && index == start || (start..end).contains(&index))
    }

    fn char_at(self, index: usize) -> Option<char> {
        self.state.get().chars().nth(index)
    }

    fn measure_badge_room(self) {
        if let Some(container) = self.container.peek() {
            let fits = room_beside(&container) >= BADGE;
            if self.badge_fits.get_untracked() != fits {
                self.badge_fits.set(fits);
            }
        }
    }

    /// Repousse hors des cases l'icône qu'un gestionnaire de mots de passe pose dans le champ.
    fn find_badge(self) -> bool {
        let Some(container) = self.container.peek() else { return false };
        let bounds = container.get_bounding_client_rect();
        let known = document().query_selector(MANAGERS).ok().flatten().is_some();
        let (x, y) = (
            bounds.left() + f64::from(container.offset_width()) - 18.0,
            bounds.top() + f64::from(container.offset_height()) / 2.0,
        );
        if !known && document().element_from_point(x as f32, y as f32).as_ref() == Some(&*container) {
            return false;
        }
        self.measure_badge_room();
        self.badge.set(true);
        true
    }
}

/// Espace libre entre la droite du champ et celle de la boîte qui le contraint.
fn room_beside(container: &HtmlElement) -> f64 {
    let right = container.get_bounding_client_rect().right();
    let mut at = Some(container.clone());
    while let Some(el) = at {
        if style_of(&el).get_property_value("overflow-x").is_ok_and(|overflow| overflow != "visible") {
            let left = el.get_bounding_client_rect().left();
            return left + f64::from(el.client_left() + el.client_width()) - right;
        }
        at = el.parent_element().and_then(|el| el.dyn_into().ok());
    }
    f64::from(html().client_width()) - right
}

/// Minuterie arrêtée au prochain nettoyage de la portée réactive.
fn after(ms: u64, action: impl FnOnce() + 'static) {
    if let Ok(timer) = set_timeout_with_handle(action, Duration::from_millis(ms)) {
        on_cleanup(move || timer.clear());
    }
}

/// Saisie d'un code, case par case. Les attributs `attr:…` vont au champ de texte.
#[component]
pub fn InputOTP(
    /// Classes du champ de texte, invisible.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Classes de la rangée de cases.
    #[prop(into, optional)]
    container_class: MaybeProp<String>,
    /// Nombre de caractères du code.
    max_length: usize,
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] default_value: String,
    #[prop(into, optional)] on_change: Option<Callback<String>>,
    /// Appelé quand la dernière case se remplit.
    #[prop(into, optional)]
    on_complete: Option<Callback<String>>,
    /// Expression régulière que tout le texte doit respecter, par exemple [`REGEXP_ONLY_DIGITS`].
    #[prop(into, optional)]
    pattern: Option<String>,
    /// Clavier proposé sur téléphone.
    #[prop(into, default = "numeric".into())]
    input_mode: String,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    /// Transforme un texte collé, par exemple pour en retirer les tirets.
    #[prop(into, optional)]
    paste_transformer: Option<Callback<String, String>>,
    /// Fait de la place à l'icône d'un gestionnaire de mots de passe.
    #[prop(default = true)]
    push_password_manager: bool,
    children: Children,
) -> impl IntoView {
    let otp = Otp {
        state: Controlled::new(move || value.get(), default_value, on_change),
        max: max_length,
        container: Slot::new(),
        input: Slot::new(),
        focused: RwSignal::new(false),
        selection: RwSignal::new((None, None)),
        before: StoredValue::new((None, None)),
        badge: RwSignal::new(false),
        badge_fits: RwSignal::new(false),
    };
    let rule = pattern.as_deref().and_then(|pattern| regex_lite::Regex::new(pattern).ok());
    let rule = StoredValue::new(rule);
    let allowed = move |text: &str| {
        text.is_empty() || rule.with_value(|rule| rule.as_ref().is_none_or(|rule| rule.is_match(text)))
    };
    let cut = move |text: &str| -> String {
        let mut left = max_length;
        text.chars()
            .take_while(|c| {
                let fits = c.len_utf16() <= left;
                left = left.saturating_sub(c.len_utf16());
                fits
            })
            .collect()
    };
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    let height = RwSignal::new(None::<i32>);

    Effect::new(move |_| {
        let (Some(input), Some(_)) = (otp.input.get(), otp.container.get()) else { return };
        let Ok(input) = input.dyn_into::<HtmlInputElement>() else { return };
        // Le navigateur a pu restaurer une saisie avant que la page ne soit vivante.
        let typed = input.value();
        if typed != otp.state.get_untracked() {
            otp.state.set(typed);
        }
        otp.before.set_value(selection_of(&input));
        let changes = listen(&document(), "selectionchange", true, move |_: Event| otp.selection_changed());
        crate::overlay::dom::hold(changes);
        otp.selection_changed();
        if active_element().as_ref() == Some(&input) {
            otp.focused.set(true);
        }
        add_rule("input-otp-style", RULES);
        let own = input.clone();
        let measure = move || height.set(Some(own.client_height()));
        measure();
        observe_size(&input, measure);
    });
    Effect::new(move |_| {
        otp.state.get();
        otp.focused.get();
        for delay in [0, 10, 50] {
            after(delay, move || {
                let Some(input) = field_of(otp.input) else { return };
                // Efface l'état « rempli par le navigateur », qui impose sa couleur.
                if let Ok(event) = Event::new("input") {
                    let _ = input.dispatch_event(&event);
                }
                let selection = selection_of(&input);
                if selection.0.is_some() && selection.1.is_some() {
                    otp.mirror(selection);
                    otp.before.set_value(selection);
                }
            });
        }
    });
    Effect::new(move |before: Option<String>| {
        let code = otp.state.get();
        let filled = before.is_some_and(|before| length(&before) < max_length) && length(&code) == max_length;
        if let Some(on_complete) = on_complete.filter(|_| filled) {
            on_complete.run(code.clone());
        }
        code
    });
    if push_password_manager {
        Effect::new(move |_| {
            if otp.container.get().is_none() {
                return;
            }
            otp.measure_badge_room();
            if let Ok(timer) = set_interval_with_handle(move || otp.measure_badge_room(), Duration::from_secs(1)) {
                on_cleanup(move || timer.clear());
            }
        });
        let done = StoredValue::new(false);
        Effect::new(move |_| {
            if !otp.focused.get() || done.get_value() {
                return;
            }
            // L'icône arrive un moment après le focus.
            for delay in [0, 2000, 5000] {
                after(delay, move || {
                    if !done.get_value() {
                        done.set_value(otp.find_badge());
                    }
                });
            }
            after(6000, move || done.set_value(true));
        });
    }

    let on_input = move |ev: Event| {
        // L'évènement fabriqué plus haut ne remonte pas, contrairement à ceux du navigateur.
        if !ev.bubbles() {
            return;
        }
        let input = event_target::<HtmlInputElement>(&ev);
        let next = cut(&input.value());
        let current = otp.state.get_untracked();
        if !allowed(&next) {
            return input.set_value(&current);
        }
        // Effacer du texte ne prévient pas toujours que la sélection a changé.
        if length(&next) < length(&current)
            && let Ok(event) = Event::new("selectionchange")
        {
            let _ = document().dispatch_event(&event);
        }
        otp.state.set(next);
        let kept = otp.state.get_untracked();
        if input.value() != kept {
            input.set_value(&kept);
        }
    };
    let on_focus = move |_| {
        if let Some(input) = field_of(otp.input) {
            otp.select_end(&input);
        }
        otp.focused.set(true);
    };
    let on_paste = move |ev: ClipboardEvent| {
        // Safari sur iPhone colle mal dans un champ si serré : le collage y est refait à la main.
        if paste_transformer.is_none() && !supports("-webkit-touch-callout", "none") {
            return;
        }
        let (Some(data), Some(input)) = (ev.clipboard_data(), field_of(otp.input)) else { return };
        let text = data.get_data("text/plain").unwrap_or_default();
        let text = paste_transformer.map_or(text.clone(), |transform| transform.run(text));
        ev.prevent_default();
        let current: Vec<u16> = otp.state.get_untracked().encode_utf16().collect();
        let (start, end) = selection_of(&input);
        let at = |place: Option<u32>| (place.unwrap_or(0) as usize).min(current.len());
        let (head, tail) = (&current[..at(start)], &current[at(end).max(at(start))..]);
        let next = cut(&format!("{}{text}{}", String::from_utf16_lossy(head), String::from_utf16_lossy(tail)));
        if allowed(&next) {
            input.set_value(&next);
            otp.state.set(next);
            otp.select_end(&input);
        }
    };
    let root_style = move || {
        let cursor = if disabled.get() { "default" } else { "text" };
        let height = height.get().map(|height| format!(";--root-height:{height}px")).unwrap_or_default();
        format!(
            "position:relative;cursor:{cursor};user-select:none;-webkit-user-select:none;pointer-events:none{height}"
        )
    };
    let input_style = move || {
        let width = if otp.badge.get() && otp.badge_fits.get() {
            "width:calc(100% + 40px);clip-path:inset(0 40px 0 0)"
        } else {
            "width:100%"
        };
        format!(
            "position:absolute;inset:0;{width};height:100%;display:flex;text-align:left;opacity:1;color:transparent;pointer-events:all;background:transparent;caret-color:transparent;border:0 solid transparent;outline:0 solid transparent;box-shadow:none;line-height:1;letter-spacing:-.5em;font-size:var(--root-height, 16px);font-family:monospace;font-variant-numeric:tabular-nums"
        )
    };
    let text = move || otp.state.get();
    // Un navigateur qui exécute la page n'affiche jamais ce repli.
    let fallback = if cfg!(feature = "csr") { "" } else { WITHOUT_SCRIPT };
    let target = ElementSlot::new();
    forward_attrs(target, move |attrs| {
        view! {
            <noscript inner_html=fallback />
            <div
                data-input-otp-container="true"
                translate="no"
                style=root_style
                class=move || {
                    cn!("cn-input-otp flex items-center has-disabled:opacity-50", container_class.get().unwrap_or_default())
                }
                {..otp.container.capture()}
            >
                <Provider value=otp>{children()}</Provider>
                <div style="position:absolute;inset:0;pointer-events:none">
                    <input
                        autocomplete="one-time-code"
                        data-slot="input-otp"
                        data-input-otp-placeholder-shown=move || text().is_empty().then_some("true")
                        data-input-otp-mss=move || otp.selection.get().0.map(|at| at.to_string())
                        data-input-otp-mse=move || otp.selection.get().1.map(|at| at.to_string())
                        inputmode=input_mode
                        pattern=pattern
                        aria-placeholder=move || placeholder.get()
                        maxlength=max_length.to_string()
                        spellcheck="false"
                        disabled=move || disabled.get()
                        class=move || {
                            cn!("cn-input-otp-input disabled:cursor-not-allowed", class.get().unwrap_or_default())
                        }
                        style=input_style
                        value=text
                        prop:value=text
                        on:input=on_input
                        on:focus=on_focus
                        on:blur=move |_| otp.focused.set(false)
                        on:paste=on_paste
                        data-input-otp="true"
                        {..attrs}
                        {..otp.input.capture()}
                        {..target.capture()}
                    />
                </div>
            </div>
        }
        .into_any()
    })
}

/// Cases accolées.
#[component]
pub fn InputOTPGroup(#[prop(into, optional)] class: MaybeProp<String>, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="input-otp-group"
            class=move || cn!("cn-input-otp-group flex items-center", class.get().unwrap_or_default())
        >
            {children()}
        </div>
    }
}

/// Case d'un caractère, comptée à partir de 0.
#[component]
pub fn InputOTPSlot(index: usize, #[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let otp = expect_context::<Otp>();
    let active = Memo::new(move |_| otp.is_active(index));
    let char = Memo::new(move |_| otp.char_at(index));
    view! {
        <div
            data-slot="input-otp-slot"
            data-active=move || if active.get() { "true" } else { "false" }
            class=move || {
                cn!(
                    "cn-input-otp-slot relative flex items-center justify-center data-[active=true]:z-10",
                    class.get().unwrap_or_default()
                )
            }
        >
            {move || char.get().map(|char| char.to_string())}
            {move || {
                (active.get() && char.get().is_none())
                    .then(|| {
                        view! {
                            <div class="cn-input-otp-caret pointer-events-none absolute inset-0 flex items-center justify-center">
                                <div class="cn-input-otp-caret-line"></div>
                            </div>
                        }
                    })
            }}
        </div>
    }
}

/// Trait entre deux groupes de cases.
#[component]
pub fn InputOTPSeparator() -> impl IntoView {
    view! {
        <div data-slot="input-otp-separator" class="cn-input-otp-separator flex items-center" role="separator">
            <Icon icon=lucide::MINUS_ICON />
        </div>
    }
}
