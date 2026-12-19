//! Greffons du carrousel.

use super::api::CarouselApi;
use std::sync::Arc;

/// Ajoute un comportement à un carrousel. [`CarouselAutoplay`](super::CarouselAutoplay) en est un.
pub trait CarouselPlugin: Send + Sync + 'static {
    /// Appelé à l'affichage, puis après chaque nouvelle mesure.
    fn init(&self, api: CarouselApi);

    /// Retire tout ce que [`init`](Self::init) a mis en place : appelé avant chaque nouvelle mesure et au démontage.
    fn destroy(&self, api: CarouselApi);

    fn is_active(&self) -> bool {
        true
    }

    /// Requêtes média dont le changement demande de repartir de zéro.
    fn media_queries(&self) -> Vec<String> {
        Vec::new()
    }
}

/// Greffons d'un carrousel : un seul, converti sans rien écrire, ou plusieurs avec [`CarouselPlugins::with`].
#[derive(Clone, Default)]
pub struct CarouselPlugins(pub(super) Vec<Arc<dyn CarouselPlugin>>);

impl CarouselPlugins {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with(mut self, plugin: impl CarouselPlugin) -> Self {
        self.0.push(Arc::new(plugin));
        self
    }
}

impl<P: CarouselPlugin> From<P> for CarouselPlugins {
    fn from(plugin: P) -> Self {
        Self::new().with(plugin)
    }
}
