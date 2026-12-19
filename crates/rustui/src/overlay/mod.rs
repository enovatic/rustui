//! Moteur commun aux surfaces qui s'affichent au-dessus de la page : fenêtres, menus, listes, infobulles.
//!
//! Il reproduit les mécanismes de Base UI 1.5 et de Floating UI 1.8 (MIT, voir `LICENSES/`).

pub(crate) mod align;
pub(crate) mod combobox;
pub(crate) mod command;
pub(crate) mod dismiss;
pub(crate) mod dom;
pub(crate) mod drawer;
pub(crate) mod filter;
pub(crate) mod focus;
pub(crate) mod hover;
pub(crate) mod list;
mod lock;
pub(crate) mod menu;
pub(crate) mod navigation_menu;
pub(crate) mod parts;
pub(crate) mod popup;
pub(crate) mod position;
mod score;
pub(crate) mod select;
pub(crate) mod swipe;

pub(crate) use dismiss::{Dismiss, Outside, Press, dismiss};
pub(crate) use dom::Slot;
pub use drawer::{SnapPoint, SwipeDirection};
pub(crate) use focus::{Focus, Restore, focus_scope};
pub(crate) use popup::{Change, Forwarded, Popup, Reason, inner_backdrop, portal};
pub(crate) use position::Position;
pub use position::{Align, Side};
