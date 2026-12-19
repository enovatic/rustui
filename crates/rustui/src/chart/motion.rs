//! Animation d'une série : du dernier dessin affiché vers le nouveau, d'après Recharts (MIT).

use super::path::ease;
use crate::behavior::in_browser;
use leptos::leptos_dom::helpers::queue_microtask;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::prelude::Closure;
use send_wrapper::SendWrapper;

/// Réglage de l'animation d'une série, en millisecondes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Timing {
    pub on: bool,
    pub begin: f64,
    pub duration: f64,
}

/// Image en cours d'une animation.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Frame<T> {
    /// Dernier dessin affiché, absent la première fois.
    pub from: Option<T>,
    pub to: T,
    /// Avancement : 0 au départ, 1 à l'arrivée.
    pub t: f64,
}

struct Request {
    id: Option<i32>,
    _callback: Closure<dyn FnMut(f64)>,
}

impl Drop for Request {
    fn drop(&mut self) {
        if let Some(id) = self.id {
            let _ = window().cancel_animation_frame(id);
        }
    }
}

type Pending = StoredValue<Option<SendWrapper<Request>>>;

/// Exécute `run` à la première image affichée après `delay` millisecondes.
fn after(pending: Pending, delay: f64, run: impl FnOnce(f64) + 'static) {
    let asked = window().performance().map_or(0.0, |clock| clock.now());
    look(pending, asked + delay, run);
}

fn look(pending: Pending, from: f64, run: impl FnOnce(f64) + 'static) {
    let callback = Closure::once(move |now: f64| if now >= from { run(now) } else { look(pending, from, run) });
    let id = window().request_animation_frame(callback.as_ref().unchecked_ref()).ok();
    let old =
        pending.try_update_value(|slot| slot.replace(SendWrapper::new(Request { id, _callback: callback }))).flatten();
    // L'ancienne demande peut être celle qui s'exécute : elle n'est libérée qu'ensuite.
    queue_microtask(move || drop(old));
}

/// Suit `target` et l'anime à chaque changement. `shown` donne le dessin d'une image, pour repartir de lui.
pub(crate) fn animate<T>(
    target: Signal<Option<T>>,
    timing: Timing,
    shown: impl Fn(&Frame<T>) -> T + Send + Sync + Copy + 'static,
) -> RwSignal<Option<Frame<T>>>
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let frame = RwSignal::new(None::<Frame<T>>);
    let last = StoredValue::new(None::<T>);
    let pending: Pending = StoredValue::new(None);
    if !in_browser() {
        return frame;
    }
    let calm = calm();
    Effect::new(move || {
        let Some(to) = target.get() else {
            pending.set_value(None);
            frame.set(None);
            return;
        };
        if !timing.on || calm {
            frame.set(Some(Frame { from: None, to, t: 1.0 }));
            return;
        }
        frame.set(Some(Frame { from: last.get_value(), to, t: 0.0 }));
        let step = move |t| {
            frame.update(|frame| {
                let Some(frame) = frame else { return };
                frame.t = t;
                if t > 0.0 {
                    last.set_value(Some(shown(frame)));
                }
            });
        };
        // Les mêmes attentes que Recharts : une image pour commencer, puis le délai, puis une pour partir.
        after(pending, 0.0, move |_| {
            after(pending, timing.begin, move |_| run(pending, timing.duration, None, ease, step))
        });
    });
    on_cleanup(move || drop(pending.try_update_value(Option::take)));
    frame
}

fn run(
    pending: Pending,
    duration: f64,
    start: Option<f64>,
    ease: impl Fn(f64) -> f64 + Clone + 'static,
    step: impl Fn(f64) + Clone + 'static,
) {
    after(pending, 0.0, move |now| {
        let start = start.unwrap_or(now);
        let t = if duration > 0.0 { (now - start) / duration } else { 1.0 };
        step(if t < 1.0 { ease(t) } else { 1.0 });
        if t < 1.0 {
            run(pending, duration, Some(start), ease, step);
        }
    });
}

/// Allure d'un mouvement suivi par [`chart_motion`]. Durées en secondes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChartMotion {
    /// Dépasse un peu l'arrivée, puis s'y pose.
    Spring(f64),
    /// Accélère puis ralentit.
    EaseInOut(f64),
}

impl ChartMotion {
    fn seconds(self) -> f64 {
        match self {
            Self::Spring(seconds) | Self::EaseInOut(seconds) => seconds,
        }
    }

    /// Part du chemin parcourue à l'instant `t`, de 0 à 1. Mêmes courbes que la bibliothèque Motion (MIT).
    fn at(self, t: f64) -> f64 {
        if t >= 1.0 {
            return 1.0;
        }
        match self {
            Self::Spring(_) => {
                const DAMPING: f64 = 0.7;
                let wave = (1.0 - DAMPING * DAMPING).sqrt();
                // Pulsation pour laquelle l'écart n'est plus que d'un millième à la fin.
                let pulse = (1000.0 * DAMPING / wave).ln() / DAMPING;
                let (sin, cos) = (wave * pulse * t).sin_cos();
                1.0 - (-DAMPING * pulse * t).exp() * (DAMPING / wave * sin + cos)
            }
            Self::EaseInOut(_) => {
                let bezier = |c1: f64, c2: f64, u: f64| {
                    let v = 1.0 - u;
                    3.0 * v * v * u * c1 + 3.0 * v * u * u * c2 + u * u * u
                };
                let (mut low, mut high, mut middle) = (0.0, 1.0, 0.5);
                for _ in 0..12 {
                    middle = (low + high) / 2.0;
                    let off = bezier(0.42, 0.58, middle) - t;
                    if off.abs() < 1e-7 {
                        break;
                    }
                    if off > 0.0 { high = middle } else { low = middle }
                }
                bezier(0.0, 1.0, middle)
            }
        }
    }
}

/// Nombre qui part de `from`, rejoint `target` et le suit à chaque changement.
/// `motion` est lu au départ de chaque mouvement. Sans mouvement si le système en demande moins.
///
/// ```ignore
/// let width = chart_motion(6.0, move || if open.get() { 24.0 } else { 6.0 }, || ChartMotion::Spring(0.5));
/// ```
pub fn chart_motion(
    from: f64,
    target: impl Fn() -> f64 + Send + Sync + 'static,
    motion: impl Fn() -> ChartMotion + Send + Sync + 'static,
) -> Signal<f64> {
    let shown = RwSignal::new(from);
    if !in_browser() {
        return shown.into();
    }
    let pending: Pending = StoredValue::new(None);
    let target = Memo::new(move |_| target());
    Effect::new(move || {
        let (from, to) = (shown.get_untracked(), target.get());
        let motion = untrack(&motion);
        if from == to {
            pending.set_value(None);
        } else if calm() {
            shown.set(to);
        } else {
            run(
                pending,
                motion.seconds() * 1000.0,
                None,
                move |t| motion.at(t),
                move |t| {
                    shown.set(if t == 1.0 { to } else { from + (to - from) * t });
                },
            );
        }
    });
    on_cleanup(move || drop(pending.try_update_value(Option::take)));
    shown.into()
}

/// Vrai si le système demande moins de mouvement.
fn calm() -> bool {
    window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curves_match_motion() {
        // Valeurs calculées par `spring` et `easeInOut` de Motion 12.43.
        let spring = ChartMotion::Spring(0.5);
        let eased = ChartMotion::EaseInOut(0.1);
        for (motion, t, value) in CURVES.map(|(kind, t, value)| (if kind == 's' { spring } else { eased }, t, value)) {
            assert!((motion.at(t) - value).abs() < 1e-6, "{motion:?} {t}: {} {value}", motion.at(t));
        }
        assert_eq!(spring.at(1.0), 1.0);
    }

    const CURVES: [(char, f64, f64); 8] = [
        ('s', 0.1, 0.2986501268099052),
        ('e', 0.1, 0.01963864322169684),
        ('s', 0.3, 0.9581683772038968),
        ('e', 0.3, 0.18721229801303707),
        ('s', 0.5, 1.0411334187995553),
        ('e', 0.5, 0.5),
        ('s', 0.8, 0.9992446580889804),
        ('e', 0.8, 0.9183779167651664),
    ];
}
