//! Histogrammes et transformations d'histogramme (cours 02 - Notions de base).

use crate::image::{Erreur, ImageGris, ImageRvb};

/// Nombre de niveaux de gris d'une image 8 bits.
pub const NIVEAUX: usize = 256;

/// Arrondi au plus proche (égalité vers le pair, comme `np.rint`) puis saturation dans [0, 255].
fn vers_u8(v: f64) -> u8 {
    v.round_ties_even().clamp(0.0, 255.0) as u8
}

/// Histogramme : H(k) = nombre de pixels de valeur k.
///
/// `n_niveaux` (1 à 256) est le nombre de classes. Avec 256 classes, la classe k contient
/// exactement les pixels de valeur k. Avec moins de classes, les niveaux sont regroupés
/// par intervalles égaux : un pixel de valeur v va dans la classe `v * n_niveaux / 256`.
///
/// Cours 02, histogramme d'une image.
pub fn histogramme(img: &ImageGris, n_niveaux: usize) -> Result<Vec<u64>, Erreur> {
    if n_niveaux == 0 || n_niveaux > NIVEAUX {
        return Err(Erreur::ParametreInvalide(
            "n_niveaux doit être compris entre 1 et 256",
        ));
    }
    let mut h = vec![0u64; n_niveaux];
    for &v in img.pixels() {
        h[v as usize * n_niveaux / NIVEAUX] += 1;
    }
    Ok(h)
}

/// Histogramme de chaque canal d'une image couleur : `[H_R, H_V, H_B]`.
pub fn histogramme_rvb(img: &ImageRvb, n_niveaux: usize) -> Result<[Vec<u64>; 3], Erreur> {
    Ok([
        histogramme(&img.canal(0)?, n_niveaux)?,
        histogramme(&img.canal(1)?, n_niveaux)?,
        histogramme(&img.canal(2)?, n_niveaux)?,
    ])
}

/// Histogramme normalisé : hn(k) = H(k) / Nbp, sur 256 niveaux.
///
/// hn(k) est la probabilité qu'un pixel pris au hasard vaille k ; la somme vaut 1.
/// Erreur [`Erreur::ImageVide`] si l'image n'a aucun pixel (Nbp = 0).
pub fn histogramme_normalise(img: &ImageGris) -> Result<Vec<f64>, Erreur> {
    if img.est_vide() {
        return Err(Erreur::ImageVide);
    }
    let nbp = img.nb_pixels() as f64;
    Ok(histogramme(img, NIVEAUX)?
        .into_iter()
        .map(|c| c as f64 / nbp)
        .collect())
}

/// Histogramme cumulé normalisé : C(i) = somme_{j <= i} hn(j).
///
/// Le cumul est fait sur les effectifs entiers puis divisé par Nbp : C(255) vaut exactement 1.
pub fn histogramme_cumule(img: &ImageGris) -> Result<Vec<f64>, Erreur> {
    if img.est_vide() {
        return Err(Erreur::ImageVide);
    }
    Ok(cumul_normalise(&histogramme(img, NIVEAUX)?))
}

/// Cumul d'un histogramme d'effectifs, divisé par l'effectif total.
fn cumul_normalise(h: &[u64]) -> Vec<f64> {
    let total = h.iter().sum::<u64>() as f64;
    let mut cumul = 0u64;
    h.iter()
        .map(|&c| {
            cumul += c;
            cumul as f64 / total
        })
        .collect()
}

/// Applique une table de correspondance (LUT) de 256 entrées à chaque pixel.
fn appliquer_lut(img: &ImageGris, lut: &[u8; NIVEAUX]) -> ImageGris {
    let pixels = img.pixels().iter().map(|&v| lut[v as usize]).collect();
    ImageGris::nouvelle(img.largeur(), img.hauteur(), pixels)
        .expect("même taille que l'image d'entrée")
}

/// Égalisation globale : f'(x, y) = C(f(x, y)) * 255.
///
/// C est l'histogramme cumulé normalisé de l'image. Le résultat est arrondi au plus proche.
/// Une image constante de valeur v devient entièrement blanche (C(v) = 1).
/// Une image vide est renvoyée telle quelle.
///
/// Cours 02, égalisation d'histogramme.
pub fn egalisation(img: &ImageGris) -> Result<ImageGris, Erreur> {
    if img.est_vide() {
        return Ok(img.clone());
    }
    let c = histogramme_cumule(img)?;
    let mut lut = [0u8; NIVEAUX];
    for (k, sortie) in lut.iter_mut().enumerate() {
        *sortie = vers_u8(c[k] * 255.0);
    }
    Ok(appliquer_lut(img, &lut))
}

/// Égalisation locale : chaque pixel est égalisé avec l'histogramme de la fenêtre
/// `taille_fenetre x taille_fenetre` centrée sur lui.
///
/// f'(x, y) = 255 * Cw(f(x, y)), où Cw(v) = (nombre de pixels de la fenêtre <= v) / N².
///
/// - `taille_fenetre` doit être impaire et >= 1 (7 dans la version Python).
/// - Bords : réplication du pixel de bord (les coordonnées sont ramenées dans l'image).
/// - L'histogramme de la fenêtre est mis à jour en glissant le long de chaque ligne :
///   on retire la colonne qui sort et on ajoute celle qui entre, ce qui coûte
///   O(N) par pixel au lieu de O(N²).
pub fn egalisation_locale(img: &ImageGris, taille_fenetre: usize) -> Result<ImageGris, Erreur> {
    if taille_fenetre.is_multiple_of(2) {
        return Err(Erreur::ParametreInvalide(
            "taille_fenetre doit être impaire et >= 1",
        ));
    }
    if img.est_vide() {
        return Ok(img.clone());
    }
    let (l, h) = (img.largeur() as isize, img.hauteur() as isize);
    let r = (taille_fenetre / 2) as isize;
    let surface = (taille_fenetre * taille_fenetre) as f64;
    let px = |x: isize, y: isize| img.pixel(x.clamp(0, l - 1) as usize, y.clamp(0, h - 1) as usize);

    let mut sortie = Vec::with_capacity(img.nb_pixels());
    for y in 0..h {
        // Histogramme de la fenêtre centrée en (0, y).
        let mut hist = [0u32; NIVEAUX];
        for dy in -r..=r {
            for dx in -r..=r {
                hist[px(dx, y + dy) as usize] += 1;
            }
        }
        for x in 0..l {
            let v = px(x, y) as usize;
            let rang: u32 = hist[..=v].iter().sum();
            sortie.push(vers_u8(255.0 * rang as f64 / surface));
            // Glissement vers la fenêtre centrée en (x + 1, y).
            for dy in -r..=r {
                hist[px(x - r, y + dy) as usize] -= 1;
                hist[px(x + r + 1, y + dy) as usize] += 1;
            }
        }
    }
    ImageGris::nouvelle(img.largeur(), img.hauteur(), sortie)
}

/// Spécification (matching) d'histogramme vers un histogramme cible.
///
/// `hist_cible` contient 256 poids positifs ou nuls (effectifs ou probabilités : il est
/// normalisé ici). Avec C_src le cumul de l'image et C_cible celui de la cible, chaque
/// niveau k devient le plus petit niveau j tel que C_cible(j) >= C_src(k).
///
/// Erreurs : longueur différente de 256, valeur négative ou non finie, somme nulle.
/// Une image vide est renvoyée telle quelle.
///
/// Cours 02, spécification d'histogramme.
pub fn specification_histogramme(img: &ImageGris, hist_cible: &[f64]) -> Result<ImageGris, Erreur> {
    if hist_cible.len() != NIVEAUX {
        return Err(Erreur::ParametreInvalide(
            "hist_cible doit contenir 256 valeurs",
        ));
    }
    if hist_cible.iter().any(|v| !v.is_finite() || *v < 0.0) {
        return Err(Erreur::ParametreInvalide(
            "hist_cible doit être positif et fini",
        ));
    }
    let total: f64 = hist_cible.iter().sum();
    if total <= 0.0 {
        return Err(Erreur::ParametreInvalide("hist_cible ne doit pas être nul"));
    }
    if img.est_vide() {
        return Ok(img.clone());
    }

    let mut c_cible = [0.0f64; NIVEAUX];
    let mut cumul = 0.0;
    for (j, &v) in hist_cible.iter().enumerate() {
        cumul += v;
        c_cible[j] = cumul / total;
    }
    c_cible[NIVEAUX - 1] = 1.0; // évite qu'une erreur d'arrondi laisse le cumul sous 1

    // Tolérance pour comparer deux cumuls calculés différemment.
    const EPS: f64 = 1e-12;
    let c_src = histogramme_cumule(img)?;
    let mut lut = [0u8; NIVEAUX];
    let mut j = 0usize;
    for k in 0..NIVEAUX {
        // C_src est croissant : la recherche de j reprend là où elle s'est arrêtée.
        while c_cible[j] + EPS < c_src[k] {
            j += 1;
        }
        lut[k] = j as u8;
    }
    Ok(appliquer_lut(img, &lut))
}
