//! Transitions **déclarées** (`docs/design/effets.md`) : ce qu'un rendu sur
//! carte graphique jouera plus tard. Le rendu sur processeur n'en joue
//! aucune : il dessine l'état d'arrivée, opaque, tout de suite. Ces types
//! ne sont que des données.

use crate::Material;

/// Pose d'un élément dans une transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Pose {
    /// Opacité (255 : opaque).
    pub opacity: u8,
    /// Échelle (millièmes ; 1 000 : taille réelle).
    pub scale: u16,
    /// Inclinaison autour de l'axe horizontal (degrés ; négatif : le haut
    /// part vers le fond).
    pub tilt: i16,
    /// Recul en profondeur (px ; 0 : dans le plan de l'écran).
    pub depth: i16,
}

impl Pose {
    /// Au repos : opaque, taille réelle, à plat, dans le plan de l'écran.
    pub const REST: Self = Self {
        opacity: u8::MAX,
        scale: 1000,
        tilt: 0,
        depth: 0,
    };
}

/// Transition déclarée d'un ensemble d'éléments (les tuiles d'un lanceur,
/// les vignettes d'un sélecteur), de `from` à `to`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Transition {
    /// Durée pour un élément (ms ; 0 : immédiat, rien à jouer).
    pub duration_ms: u16,
    /// Décalage entre deux éléments successifs (ms).
    pub stagger_ms: u16,
    /// Courbe : cubique de Bézier (millièmes).
    pub curve: [u16; 4],
    /// Pose de départ.
    pub from: Pose,
    /// Pose d'arrivée.
    pub to: Pose,
    /// Matériau du fond pendant et après la transition (`None` : opaque).
    pub backdrop: Option<Material>,
}

impl Transition {
    /// Aucune transition : l'état d'arrivée, opaque, tout de suite. C'est
    /// ce que le rendu sur processeur fait toujours.
    pub const NONE: Self = Self {
        duration_ms: 0,
        stagger_ms: 0,
        curve: [0, 0, 1000, 1000],
        from: Pose::REST,
        to: Pose::REST,
        backdrop: None,
    };

    /// Y a-t-il quelque chose à jouer ?
    #[must_use]
    pub const fn is_animated(&self) -> bool {
        self.duration_ms > 0
    }
}
