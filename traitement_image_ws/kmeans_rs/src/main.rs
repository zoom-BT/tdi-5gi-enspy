// ============================================================================
// Demonstration de la segmentation K-means (gris et couleur).
//
// Utilisation :
//   cargo run --release -p kmeans_rs -- images/ma_photo.jpg
//
// Si aucun argument n'est fourni on utilise les images synthetiques de
// img_common.
// ============================================================================

use std::env;
use std::path::PathBuf;

use img_common::{
    charger_couleur, charger_gris, comparer_couleur, comparer_gris,
    image_test_couleur, image_test_gris, sauver_couleur, sauver_gris,
};
use kmeans_rs::{segmenter_kmeans_couleur, segmenter_kmeans_gris};

fn main() {
    let sorties = PathBuf::from("sorties");
    std::fs::create_dir_all(&sorties).ok();

    let arguments: Vec<String> = env::args().collect();

    // ---------- Partie en niveaux de gris ---------------------------------
    let image_gris = if arguments.len() >= 2 {
        println!("Chargement (gris) : {}", arguments[1]);
        charger_gris(&arguments[1])
    } else {
        println!("Image de test gris (synthetique).");
        image_test_gris()
    };

    sauver_gris(&image_gris, sorties.join("kmeans_gris_originale.png").to_str().unwrap());

    for k in [2usize, 3, 4] {
        let r = segmenter_kmeans_gris(&image_gris, k);
        let chemin = format!("kmeans_gris_k{}.png", k);
        comparer_gris(&image_gris, &r, sorties.join(chemin).to_str().unwrap());
        println!("Segmentation gris : k = {} termine.", k);
    }

    // ---------- Partie couleur --------------------------------------------
    let image_couleur = if arguments.len() >= 3 {
        println!("Chargement (couleur) : {}", arguments[2]);
        charger_couleur(&arguments[2])
    } else {
        println!("Image de test couleur (synthetique).");
        image_test_couleur()
    };

    sauver_couleur(&image_couleur, sorties.join("kmeans_couleur_originale.png").to_str().unwrap());

    for k in [2usize, 3, 4, 5] {
        let r = segmenter_kmeans_couleur(&image_couleur, k);
        let chemin = format!("kmeans_couleur_k{}.png", k);
        comparer_couleur(&image_couleur, &r, sorties.join(chemin).to_str().unwrap());
        println!("Segmentation couleur : k = {} termine.", k);
    }

    println!("Resultats ecrits dans le dossier `sorties/`.");
}
