// ============================================================================
// Demonstration de la croissance de regions.
//
// Utilisation :
//   cargo run --release -p croissance_regions_rs -- images/ma_photo.png
//
// Si aucune image n'est fournie on utilise l'image de test synthetique.
// ============================================================================

use std::env;
use std::path::PathBuf;

use croissance_regions_rs::{
    carte_vers_image, croissance_multi_germes, croissance_region, germes_automatiques,
};
use img_common::{charger_gris, comparer_gris, image_test_gris, sauver_gris};

fn main() {
    let sorties = PathBuf::from("sorties");
    std::fs::create_dir_all(&sorties).ok();

    let arguments: Vec<String> = env::args().collect();
    let image = if arguments.len() >= 2 {
        println!("Chargement : {}", arguments[1]);
        charger_gris(&arguments[1])
    } else {
        println!("Image de test synthetique.");
        image_test_gris()
    };

    sauver_gris(&image, sorties.join("regions_originale.png").to_str().unwrap());

    // 1. Un seul germe au centre du rectangle sombre de l'image de test.
    let carte1 = croissance_region(&image, 40, 40, 20);
    let image1 = carte_vers_image(&carte1);
    comparer_gris(&image, &image1, sorties.join("regions_un_germe.png").to_str().unwrap());

    // 2. Plusieurs germes choisis a la main.
    let germes = vec![
        (40u32, 40u32, 20u8),
        (90, 90, 20),
        (5, 5, 15),
    ];
    let carte2 = croissance_multi_germes(&image, &germes);
    let image2 = carte_vers_image(&carte2);
    comparer_gris(&image, &image2, sorties.join("regions_multi_germes.png").to_str().unwrap());

    // 3. Germes places automatiquement sur une grille.
    let germes_auto = germes_automatiques(&image, 24, 15);
    println!("Nombre de germes automatiques : {}", germes_auto.len());
    let carte3 = croissance_multi_germes(&image, &germes_auto);
    let image3 = carte_vers_image(&carte3);
    comparer_gris(&image, &image3, sorties.join("regions_germes_auto.png").to_str().unwrap());

    println!("Resultats ecrits dans le dossier `sorties/`.");
}
