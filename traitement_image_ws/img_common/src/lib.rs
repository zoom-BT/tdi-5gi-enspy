// ============================================================================
// img_common : fonctions utilitaires partagees par tous les sous-projets.
//
// Ce module ne contient AUCUN algorithme de traitement d'image.
// Il sert uniquement a :
//   - charger une image depuis un fichier,
//   - sauvegarder une image dans un fichier,
//   - calculer un histogramme,
//   - construire une image de comparaison "avant / apres",
//   - generer une image de test synthetique quand on n'a pas d'image reelle.
//
// On s'appuie sur la crate "image" (version 0.25) uniquement pour la
// lecture / ecriture des fichiers PNG ou JPG. Les algorithmes ecrits
// dans les autres crates travaillent sur des tableaux de pixels bruts.
// ============================================================================

use image::{GrayImage, ImageBuffer, Luma, Rgb, RgbImage};
use plotters::prelude::*;
use std::sync::Once;

// ----------------------------------------------------------------------------
// 1. Chargement d'une image en niveaux de gris.
// ----------------------------------------------------------------------------
pub fn charger_gris(chemin: &str) -> GrayImage {
    let image_dynamique = image::open(chemin)
        .expect("Impossible d'ouvrir l'image demandee");
    image_dynamique.to_luma8()
}

// ----------------------------------------------------------------------------
// 2. Chargement d'une image en couleur (R, G, B).
// ----------------------------------------------------------------------------
pub fn charger_couleur(chemin: &str) -> RgbImage {
    image::open(chemin)
        .expect("Impossible d'ouvrir l'image demandee")
        .to_rgb8()
}

// ----------------------------------------------------------------------------
// 3. Sauvegarde d'une image en niveaux de gris.
// ----------------------------------------------------------------------------
pub fn sauver_gris(image: &GrayImage, chemin: &str) {
    image.save(chemin).expect("Impossible de sauvegarder l'image");
}

// ----------------------------------------------------------------------------
// 4. Sauvegarde d'une image en couleur.
// ----------------------------------------------------------------------------
pub fn sauver_couleur(image: &RgbImage, chemin: &str) {
    image.save(chemin).expect("Impossible de sauvegarder l'image");
}

// ----------------------------------------------------------------------------
// 5. Histogramme d'une image en niveaux de gris.
//
// Un histogramme compte combien de pixels possedent chaque niveau de gris.
// Il contient 256 cases (de 0 a 255). La case i contient le nombre de
// pixels de valeur i dans l'image.
// ----------------------------------------------------------------------------
pub fn histogramme(image: &GrayImage) -> [u32; 256] {
    // Tableau de 256 cases initialisees a zero.
    let mut compteurs: [u32; 256] = [0; 256];

    // On parcourt chaque pixel de l'image.
    for pixel in image.pixels() {
        // Valeur du pixel (un octet entre 0 et 255).
        let valeur = pixel.0[0] as usize;
        compteurs[valeur] += 1;
    }

    compteurs
}

// ----------------------------------------------------------------------------
// 6. Sauvegarde de l'histogramme sous forme de graphique PNG.
//
// Trace realise avec la crate "plotters" :
//   - barres (une par niveau de gris) = nombre de pixels de ce niveau,
//   - axes gradues, grille, titre, libelles d'axes,
//   - ligne verticale rouge = niveau moyen,
//   - bande degradee sous l'axe X : teinte correspondant a chaque niveau,
//   - panneau de statistiques (total, min, max, moyenne, pic) pour aider
//     a choisir les seuils ou le nombre de classes.
//
// La police DejaVu Sans est embarquee (assets/) : aucun besoin de
// fontconfig / freetype sur le systeme.
// ----------------------------------------------------------------------------
const POLICE_DEJAVU: &[u8] = include_bytes!("../assets/DejaVuSans.ttf");
static ENREGISTREMENT_POLICE: Once = Once::new();

fn enregistrer_police() {
    ENREGISTREMENT_POLICE.call_once(|| {
        plotters::style::register_font("sans-serif", FontStyle::Normal, POLICE_DEJAVU)
            .map_err(|_| ())
            .expect("Police DejaVu Sans embarquee invalide");
    });
}

pub fn sauver_histogramme(histogramme: &[u32; 256], chemin: &str) {
    tracer_histogramme(histogramme, chemin)
        .unwrap_or_else(|e| panic!("Impossible de sauvegarder l'histogramme : {e}"));
}

fn tracer_histogramme(
    histogramme: &[u32; 256],
    chemin: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    enregistrer_police();

    // Statistiques.
    let total: u64 = histogramme.iter().map(|&v| v as u64).sum();
    let maximum: u32 = histogramme.iter().copied().max().unwrap_or(0).max(1);
    let niveau_min = histogramme.iter().position(|&v| v > 0);
    let niveau_max = histogramme.iter().rposition(|&v| v > 0);
    let niveaux_presents = histogramme.iter().filter(|&&v| v > 0).count();
    let somme_ponderee: u64 = histogramme
        .iter()
        .enumerate()
        .map(|(i, &v)| i as u64 * v as u64)
        .sum();
    let moyenne = if total > 0 { somme_ponderee as f64 / total as f64 } else { 0.0 };
    let (niveau_pic, effectif_pic) = histogramme
        .iter()
        .enumerate()
        .max_by_key(|&(_, &v)| v)
        .map(|(i, &v)| (i, v))
        .unwrap_or((0, 0));

    let bleu = RGBColor(30, 70, 160);

    let racine = BitMapBackend::new(chemin, (1100, 560)).into_drawing_area();
    racine.fill(&WHITE)?;
    let (zone_trace, zone_stats) = racine.split_horizontally(820);
    let (zone_graphique, zone_bande) = zone_trace.split_vertically(480);

    // Graphique principal.
    // 25 % de marge au-dessus du pic : la legende (en haut) ne masque aucune barre.
    let y_max = maximum + maximum / 4 + 1;
    let mut graphique = ChartBuilder::on(&zone_graphique)
        .caption("Histogramme des niveaux de gris", ("sans-serif", 26))
        .margin(10)
        .x_label_area_size(40)
        .y_label_area_size(75)
        .build_cartesian_2d((0u32..256u32).into_segmented(), 0u32..y_max)?;

    let format_niveau = |v: &SegmentValue<u32>| match v {
        SegmentValue::Exact(n) | SegmentValue::CenterOf(n) => n.to_string(),
        SegmentValue::Last => String::new(),
    };
    graphique
        .configure_mesh()
        .disable_x_mesh()
        .x_labels(9)
        .x_label_formatter(&format_niveau)
        .y_labels(6)
        .x_desc("Niveau de gris")
        .y_desc("Nombre de pixels")
        .axis_desc_style(("sans-serif", 16))
        .label_style(("sans-serif", 14))
        .draw()?;

    graphique
        .draw_series(
            Histogram::vertical(&graphique)
                .margin(0)
                .style(bleu.filled())
                .data(histogramme.iter().enumerate().map(|(i, &v)| (i as u32, v))),
        )?
        .label("Pixels par niveau")
        .legend(move |(x, y)| Rectangle::new([(x, y - 6), (x + 16, y + 6)], bleu.filled()));

    let x_moyenne = SegmentValue::Exact(moyenne.round() as u32);
    graphique
        .draw_series(LineSeries::new(
            [(x_moyenne.clone(), 0), (x_moyenne, y_max)],
            RED.stroke_width(2),
        ))?
        .label(format!("Moyenne ({moyenne:.1})"))
        .legend(|(x, y)| PathElement::new([(x, y), (x + 16, y)], RED.stroke_width(2)));

    graphique
        .configure_series_labels()
        .position(SeriesLabelPosition::UpperLeft)
        .label_font(("sans-serif", 14))
        .background_style(WHITE.mix(0.85))
        .border_style(BLACK)
        .draw()?;

    // Bande degradee alignee sur la zone de trace (coordonnees pixel).
    let (plage_x, _) = graphique.plotting_area().get_pixel_range();
    let largeur = (plage_x.end - plage_x.start).max(1);
    for px in plage_x.clone() {
        let niveau = ((px - plage_x.start) * 256 / largeur).clamp(0, 255) as u8;
        zone_bande.draw(&Rectangle::new(
            [(px, 8), (px + 1, 30)],
            RGBColor(niveau, niveau, niveau).filled(),
        ))?;
    }
    zone_bande.draw(&Rectangle::new([(plage_x.start, 8), (plage_x.end, 30)], BLACK))?;
    zone_bande.draw(&Text::new(
        "Teinte : 0 = noir  ->  255 = blanc",
        (plage_x.start, 42),
        ("sans-serif", 14),
    ))?;

    // Panneau de statistiques.
    let fmt_niveau = |n: Option<usize>| n.map_or("-".to_string(), |v| v.to_string());
    let lignes = [
        "Statistiques".to_string(),
        format!("Total : {total} pixels"),
        format!("Niveaux presents : {niveaux_presents}"),
        format!("Niveau min : {}", fmt_niveau(niveau_min)),
        format!("Niveau max : {}", fmt_niveau(niveau_max)),
        format!("Moyenne : {moyenne:.1}"),
        format!("Pic : niveau {niveau_pic}"),
        format!("        ({effectif_pic} pixels)"),
    ];
    let hauteur_panneau = 30 + lignes.len() as i32 * 26;
    zone_stats.draw(&Rectangle::new([(10, 50), (265, 50 + hauteur_panneau)], BLACK))?;
    for (i, ligne) in lignes.iter().enumerate() {
        let taille = if i == 0 { 18 } else { 15 };
        zone_stats.draw(&Text::new(
            ligne.as_str(),
            (22, 64 + i as i32 * 26),
            ("sans-serif", taille),
        ))?;
    }

    racine.present()?;
    Ok(())
}

// ----------------------------------------------------------------------------
// 7. Image de comparaison "avant / apres" (cote a cote, en gris).
// ----------------------------------------------------------------------------
pub fn comparer_gris(originale: &GrayImage, resultat: &GrayImage, chemin: &str) {
    let (largeur, hauteur) = originale.dimensions();
    assert_eq!(resultat.dimensions(), (largeur, hauteur));

    // Largeur totale = image1 + separateur (4 pixels) + image2.
    let largeur_totale = largeur * 2 + 4;
    let mut sortie: GrayImage = ImageBuffer::from_pixel(largeur_totale, hauteur, Luma([255u8]));

    // Copie de l'originale a gauche.
    for y in 0..hauteur {
        for x in 0..largeur {
            sortie.put_pixel(x, y, *originale.get_pixel(x, y));
        }
    }
    // Copie du resultat a droite.
    for y in 0..hauteur {
        for x in 0..largeur {
            sortie.put_pixel(largeur + 4 + x, y, *resultat.get_pixel(x, y));
        }
    }

    sauver_gris(&sortie, chemin);
}

// ----------------------------------------------------------------------------
// 8. Meme principe en couleur.
// ----------------------------------------------------------------------------
pub fn comparer_couleur(originale: &RgbImage, resultat: &RgbImage, chemin: &str) {
    let (largeur, hauteur) = originale.dimensions();
    assert_eq!(resultat.dimensions(), (largeur, hauteur));

    let largeur_totale = largeur * 2 + 4;
    let mut sortie: RgbImage = ImageBuffer::from_pixel(largeur_totale, hauteur, Rgb([255u8, 255, 255]));

    for y in 0..hauteur {
        for x in 0..largeur {
            sortie.put_pixel(x, y, *originale.get_pixel(x, y));
        }
    }
    for y in 0..hauteur {
        for x in 0..largeur {
            sortie.put_pixel(largeur + 4 + x, y, *resultat.get_pixel(x, y));
        }
    }

    sauver_couleur(&sortie, chemin);
}

// ----------------------------------------------------------------------------
// 9. Image de test synthetique en niveaux de gris.
//
// Utile quand aucun fichier n'est fourni. Produit une image 128x128
// composee de deux rectangles sombres sur un fond clair plus un leger
// degrade. On peut ainsi verifier que les algorithmes de seuillage
// separent correctement l'objet du fond.
// ----------------------------------------------------------------------------
pub fn image_test_gris() -> GrayImage {
    let largeur: u32 = 128;
    let hauteur: u32 = 128;
    let mut image: GrayImage = ImageBuffer::new(largeur, hauteur);

    for y in 0..hauteur {
        for x in 0..largeur {
            // Fond clair avec un degrade horizontal : de 180 a 220.
            let mut valeur: u8 = 180 + ((x * 40) / largeur) as u8;

            // Rectangle sombre (objet 1).
            if x >= 20 && x < 60 && y >= 20 && y < 60 {
                valeur = 50;
            }
            // Deuxieme rectangle (objet 2), un peu plus clair.
            if x >= 70 && x < 110 && y >= 70 && y < 110 {
                valeur = 100;
            }

            image.put_pixel(x, y, Luma([valeur]));
        }
    }

    image
}

// ----------------------------------------------------------------------------
// 10. Image de test synthetique en couleur (3 zones distinctes).
// ----------------------------------------------------------------------------
pub fn image_test_couleur() -> RgbImage {
    let largeur: u32 = 128;
    let hauteur: u32 = 128;
    let mut image: RgbImage = ImageBuffer::new(largeur, hauteur);

    for y in 0..hauteur {
        for x in 0..largeur {
            // Fond gris clair par defaut.
            let mut couleur = Rgb([200u8, 200u8, 200u8]);

            // Zone rouge en haut a gauche.
            if x < 50 && y < 50 {
                couleur = Rgb([200u8, 40u8, 40u8]);
            }
            // Zone verte en haut a droite.
            if x >= 70 && y < 50 {
                couleur = Rgb([40u8, 180u8, 60u8]);
            }
            // Zone bleue en bas au centre.
            if x >= 30 && x < 100 && y >= 70 {
                couleur = Rgb([40u8, 60u8, 200u8]);
            }

            image.put_pixel(x, y, couleur);
        }
    }

    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_image_test_gris_dimensions() {
        let image = image_test_gris();
        assert_eq!(image.dimensions(), (128, 128));
    }

    #[test]
    fn test_histogramme_somme_egale_nombre_pixels() {
        let image = image_test_gris();
        let hist = histogramme(&image);
        let somme: u32 = hist.iter().sum();
        assert_eq!(somme, 128 * 128);
    }

    #[test]
    fn test_sauver_histogramme_produit_un_graphique() {
        let hist = histogramme(&image_test_gris());
        let chemin = std::env::temp_dir().join("test_img_common_histogramme.png");
        let chemin = chemin.to_str().unwrap();
        sauver_histogramme(&hist, chemin);
        let relu = image::open(chemin).unwrap().to_rgb8();
        assert_eq!(relu.dimensions(), (1100, 560));
        std::fs::remove_file(chemin).ok();
    }
}
