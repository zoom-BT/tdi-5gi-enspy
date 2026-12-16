//! Lot 02 - Chapitre 2 : histogrammes et statistiques d'une image.
//!
//! Réimplémentation en Rust (bibliothèque standard seulement) des fonctions
//! de `ch02_base/histogramme.py` et `ch02_base/stats.py` décrites dans le README.
//!
//! Conventions :
//! - une image en niveaux de gris est une [`ImageGris`] : pixels `u8` rangés ligne par ligne,
//!   le pixel (x, y) est `pixels[y * largeur + x]`, origine en haut à gauche ;
//! - une image couleur est une [`ImageRvb`] : trois octets R, V, B entrelacés par pixel ;
//! - les calculs intermédiaires se font en `f64`, les sorties image sont arrondies au plus
//!   proche puis saturées dans [0, 255] ;
//! - l'image d'entrée n'est jamais modifiée ;
//! - les erreurs sont renvoyées par `Result<_, Erreur>`, sans panique.

pub mod histogramme;
pub mod image;
pub mod stats;

pub use histogramme::{
    egalisation, egalisation_locale, histogramme, histogramme_cumule, histogramme_normalise,
    histogramme_rvb, specification_histogramme, NIVEAUX,
};
pub use image::{Erreur, ImageGris, ImageRvb};
pub use stats::{contraste_ecart_type, contraste_min_max, dynamique, luminance};
