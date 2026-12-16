//! Statistiques globales d'une image en niveaux de gris (cours 02 - Notions de base).

use crate::image::{Erreur, ImageGris};

fn non_vide(img: &ImageGris) -> Result<&[u8], Erreur> {
    if img.est_vide() {
        Err(Erreur::ImageVide)
    } else {
        Ok(img.pixels())
    }
}

/// Luminance (brillance) : moyenne de tous les pixels.
///
/// L = (1 / Nbp) * somme_{x,y} f(x, y)
pub fn luminance(img: &ImageGris) -> Result<f64, Erreur> {
    let p = non_vide(img)?;
    Ok(p.iter().map(|&v| v as u64).sum::<u64>() as f64 / p.len() as f64)
}

/// Contraste défini comme l'écart-type des niveaux de gris.
///
/// C = sqrt( (1 / Nbp) * somme_{x,y} (f(x, y) - L)² ), avec L la luminance.
/// Écart-type de population (division par Nbp, comme `np.std`).
pub fn contraste_ecart_type(img: &ImageGris) -> Result<f64, Erreur> {
    let moyenne = luminance(img)?;
    let p = img.pixels();
    let variance = p.iter().map(|&v| (v as f64 - moyenne).powi(2)).sum::<f64>() / p.len() as f64;
    Ok(variance.sqrt())
}

/// Contraste de Michelson : C = (max - min) / (max + min), dans [0, 1].
///
/// Choix documenté : on prend la forme normalisée plutôt que `max - min`, qui est déjà
/// donnée par [`dynamique`]. Pour une image entièrement noire (max + min = 0), le
/// contraste vaut 0.
pub fn contraste_min_max(img: &ImageGris) -> Result<f64, Erreur> {
    let (min, max) = dynamique(img)?;
    let somme = min as f64 + max as f64;
    if somme == 0.0 {
        return Ok(0.0);
    }
    Ok((max as f64 - min as f64) / somme)
}

/// Dynamique : `(valeur_min, valeur_max)` des niveaux de gris présents.
pub fn dynamique(img: &ImageGris) -> Result<(u8, u8), Erreur> {
    let p = non_vide(img)?;
    let (min, max) = p
        .iter()
        .fold((u8::MAX, u8::MIN), |(lo, hi), &v| (lo.min(v), hi.max(v)));
    Ok((min, max))
}
