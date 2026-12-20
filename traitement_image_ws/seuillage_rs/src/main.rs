// ============================================================================
// Point d'entree interactif pour les algorithmes de seuillage.
//
// L'utilisateur choisit l'image source et l'algorithme via stdin.
// Les resultats sont ecrits dans le dossier `sorties/`.
// ============================================================================

use std::io::{self, Write};
use std::path::PathBuf;

use img_common::{
    charger_gris, comparer_gris, histogramme, image_test_gris,
    sauver_gris, sauver_histogramme,
};
use seuillage_rs::{
    multi_seuillage, seuil_iteratif, seuil_milieu_min_max, seuil_moyenne,
    seuil_otsu, seuillage, seuillage_adaptatif,
};

fn lire_ligne(invite: &str) -> String {
    print!("{}", invite);
    io::stdout().flush().ok();
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).ok();
    buf.trim().to_string()
}

fn lire_u8(invite: &str, defaut: u8) -> u8 {
    let s = lire_ligne(invite);
    if s.is_empty() { defaut } else { s.parse::<u8>().unwrap_or(defaut) }
}

fn lire_u32(invite: &str, defaut: u32) -> u32 {
    let s = lire_ligne(invite);
    if s.is_empty() { defaut } else { s.parse::<u32>().unwrap_or(defaut) }
}

fn lire_i32(invite: &str, defaut: i32) -> i32 {
    let s = lire_ligne(invite);
    if s.is_empty() { defaut } else { s.parse::<i32>().unwrap_or(defaut) }
}

fn lire_seuils(invite: &str, defaut: &[u8]) -> Vec<u8> {
    let s = lire_ligne(invite);
    if s.is_empty() {
        defaut.to_vec()
    } else {
        s.split(',').filter_map(|t| t.trim().parse::<u8>().ok()).collect()
    }
}

fn main() {
    let sorties = PathBuf::from("sorties");
    std::fs::create_dir_all(&sorties).ok();

    println!("=== Seuillage ===");

    // Choix de l'image source.
    let chemin = lire_ligne("Chemin de l'image (Entree = image synthetique) : ");
    let image = if chemin.is_empty() {
        println!("Utilisation de l'image synthetique.");
        image_test_gris()
    } else {
        println!("Chargement : {}", chemin);
        charger_gris(&chemin)
    };

    sauver_gris(&image, sorties.join("seuillage_originale.png").to_str().unwrap());
    let hist = histogramme(&image);
    sauver_histogramme(&hist, sorties.join("seuillage_histogramme.png").to_str().unwrap());

    println!();
    println!("Algorithmes disponibles :");
    println!("  1. Seuillage fixe       (seuil, defaut 128)");
    println!("  2. Multi-seuillage      (seuils csv, defaut 85,170)");
    println!("  3. Seuil moyenne");
    println!("  4. Seuil milieu min-max");
    println!("  5. Seuil iteratif");
    println!("  6. Otsu");
    println!("  7. Adaptatif            (taille_fenetre defaut 15, constante defaut 5)");
    println!("  8. Tous (parametres par defaut)");

    let choix = lire_ligne("Votre choix : ");

    match choix.as_str() {
        "1" => {
            let seuil = lire_u8("Seuil (defaut 128) : ", 128);
            let r = seuillage(&image, seuil);
            comparer_gris(&image, &r, sorties.join("seuillage_fixe.png").to_str().unwrap());
            println!("Seuillage fixe {} -> sorties/seuillage_fixe.png", seuil);
        }
        "2" => {
            let seuils = lire_seuils("Seuils csv (defaut 85,170) : ", &vec![85u8, 170u8]);
            let r = multi_seuillage(&image, &seuils);
            comparer_gris(&image, &r, sorties.join("seuillage_multi.png").to_str().unwrap());
            println!("Multi-seuillage {:?} -> sorties/seuillage_multi.png", seuils);
        }
        "3" => {
            let s = seuil_moyenne(&image);
            println!("Seuil moyenne = {}", s);
            let r = seuillage(&image, s);
            comparer_gris(&image, &r, sorties.join("seuillage_moyenne.png").to_str().unwrap());
            println!("-> sorties/seuillage_moyenne.png");
        }
        "4" => {
            let s = seuil_milieu_min_max(&image);
            println!("Seuil milieu min-max = {}", s);
            let r = seuillage(&image, s);
            comparer_gris(&image, &r, sorties.join("seuillage_milieu_min_max.png").to_str().unwrap());
            println!("-> sorties/seuillage_milieu_min_max.png");
        }
        "5" => {
            let s = seuil_iteratif(&image);
            println!("Seuil iteratif = {}", s);
            let r = seuillage(&image, s);
            comparer_gris(&image, &r, sorties.join("seuillage_iteratif.png").to_str().unwrap());
            println!("-> sorties/seuillage_iteratif.png");
        }
        "6" => {
            let s = seuil_otsu(&image);
            println!("Seuil Otsu = {}", s);
            let r = seuillage(&image, s);
            comparer_gris(&image, &r, sorties.join("seuillage_otsu.png").to_str().unwrap());
            println!("-> sorties/seuillage_otsu.png");
        }
        "7" => {
            let taille = lire_u32("Taille fenetre (defaut 15) : ", 15);
            let cst = lire_i32("Constante (defaut 5) : ", 5);
            let r = seuillage_adaptatif(&image, taille, cst);
            comparer_gris(&image, &r, sorties.join("seuillage_adaptatif.png").to_str().unwrap());
            println!("Adaptatif taille={} constante={} -> sorties/seuillage_adaptatif.png", taille, cst);
        }
        _ => {
            let r1 = seuillage(&image, 128);
            comparer_gris(&image, &r1, sorties.join("seuillage_fixe_128.png").to_str().unwrap());

            let r2 = multi_seuillage(&image, &vec![85u8, 170u8]);
            comparer_gris(&image, &r2, sorties.join("seuillage_multi_85_170.png").to_str().unwrap());

            let s_moy = seuil_moyenne(&image);
            println!("Seuil moyenne = {}", s_moy);
            let r3 = seuillage(&image, s_moy);
            comparer_gris(&image, &r3, sorties.join("seuillage_moyenne.png").to_str().unwrap());

            let s_mm = seuil_milieu_min_max(&image);
            println!("Seuil milieu min-max = {}", s_mm);
            let r4 = seuillage(&image, s_mm);
            comparer_gris(&image, &r4, sorties.join("seuillage_milieu_min_max.png").to_str().unwrap());

            let s_it = seuil_iteratif(&image);
            println!("Seuil iteratif = {}", s_it);
            let r5 = seuillage(&image, s_it);
            comparer_gris(&image, &r5, sorties.join("seuillage_iteratif.png").to_str().unwrap());

            let s_otsu = seuil_otsu(&image);
            println!("Seuil Otsu = {}", s_otsu);
            let r6 = seuillage(&image, s_otsu);
            comparer_gris(&image, &r6, sorties.join("seuillage_otsu.png").to_str().unwrap());

            let r7 = seuillage_adaptatif(&image, 15, 5);
            comparer_gris(&image, &r7, sorties.join("seuillage_adaptatif.png").to_str().unwrap());

            println!("Tous les resultats ecrits dans sorties/.");
        }
    }
}
