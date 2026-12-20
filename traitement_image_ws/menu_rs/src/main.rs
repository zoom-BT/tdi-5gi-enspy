use std::io::{self, Write};
use std::path::{Path, PathBuf};

use img_common::{
    charger_couleur, charger_gris, comparer_couleur, comparer_gris,
    histogramme, image_test_couleur, image_test_gris,
    sauver_gris, sauver_histogramme,
};
use seuillage_rs::{
    multi_seuillage, seuil_iteratif, seuil_milieu_min_max, seuil_moyenne,
    seuil_otsu, seuillage, seuillage_adaptatif,
};
use kmeans_rs::{segmenter_kmeans_couleur, segmenter_kmeans_gris};
use croissance_regions_rs::{
    carte_vers_image, croissance_multi_germes, croissance_region,
    germes_automatiques,
};

// ── helpers stdin ────────────────────────────────────────────────────────────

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

fn lire_usize(invite: &str, defaut: usize) -> usize {
    let s = lire_ligne(invite);
    if s.is_empty() { defaut } else { s.parse::<usize>().unwrap_or(defaut) }
}

fn lire_seuils(invite: &str, defaut: &[u8]) -> Vec<u8> {
    let s = lire_ligne(invite);
    if s.is_empty() {
        defaut.to_vec()
    } else {
        s.split(',').filter_map(|t| t.trim().parse::<u8>().ok()).collect()
    }
}

// Format attendu : "x,y,seuil;x,y,seuil;..."
fn lire_germes(invite: &str, defaut: &[(u32, u32, u8)]) -> Vec<(u32, u32, u8)> {
    let s = lire_ligne(invite);
    if s.is_empty() {
        return defaut.to_vec();
    }
    let mut germes = Vec::new();
    for partie in s.split(';') {
        let champs: Vec<&str> = partie.split(',').collect();
        if champs.len() == 3 {
            if let (Ok(x), Ok(y), Ok(t)) = (
                champs[0].trim().parse::<u32>(),
                champs[1].trim().parse::<u32>(),
                champs[2].trim().parse::<u8>(),
            ) {
                germes.push((x, y, t));
            }
        }
    }
    if germes.is_empty() { defaut.to_vec() } else { germes }
}

// ── histogramme dans une fenetre systeme ─────────────────────────────────────

fn afficher_histogramme(hist: &[u32; 256], nom_base: &str) {
    let chemin = format!("/tmp/histo_{}.png", nom_base);
    sauver_histogramme(hist, &chemin);
    std::process::Command::new("xdg-open").arg(&chemin).spawn().ok();
    println!("Histogramme ouvert dans une fenetre ({}).", chemin);
}

// ── utilitaire chemin de sortie ───────────────────────────────────────────────

fn sortie(dir: &Path, nom_base: &str, methode: &str) -> String {
    dir.join(format!("{}_{}.png", nom_base, methode))
        .to_str()
        .unwrap()
        .to_string()
}

// ── sous-menus ────────────────────────────────────────────────────────────────

fn menu_seuillage(sorties: &Path, chemin_source: &str, nom_base: &str) {
    let image = if chemin_source.is_empty() {
        image_test_gris()
    } else {
        charger_gris(chemin_source)
    };
    let hist = histogramme(&image);

    loop {
        println!();
        println!("=== Seuillage ===");
        println!("  1. Seuillage fixe       (seuil, defaut 128)");
        println!("  2. Multi-seuillage      (seuils csv, defaut 85,170)");
        println!("  3. Seuil moyenne        [auto]");
        println!("  4. Seuil milieu min-max [auto]");
        println!("  5. Seuil iteratif       [auto]");
        println!("  6. Otsu                 [auto]");
        println!("  7. Adaptatif            (fenetre defaut 15, constante defaut 5)");
        println!("  8. Tous (parametres defaut)");
        println!("  0. Retour");

        match lire_ligne("Votre choix : ").as_str() {
            "1" => {
                afficher_histogramme(&hist, nom_base);
                let seuil = lire_u8("Seuil (defaut 128) : ", 128);
                let r = seuillage(&image, seuil);
                let chemin = sortie(sorties, nom_base, &format!("seuillage_fixe_{}", seuil));
                comparer_gris(&image, &r, &chemin);
                println!("-> {}", chemin);
            }
            "2" => {
                afficher_histogramme(&hist, nom_base);
                let seuils = lire_seuils("Seuils csv (defaut 85,170) : ", &vec![85u8, 170u8]);
                let r = multi_seuillage(&image, &seuils);
                let label = seuils.iter().map(|v| v.to_string()).collect::<Vec<_>>().join("_");
                let chemin = sortie(sorties, nom_base, &format!("multi_seuillage_{}", label));
                comparer_gris(&image, &r, &chemin);
                println!("-> {}", chemin);
            }
            "3" => {
                let s = seuil_moyenne(&image);
                println!("Seuil moyenne = {}", s);
                let r = seuillage(&image, s);
                let chemin = sortie(sorties, nom_base, "seuillage_moyenne");
                comparer_gris(&image, &r, &chemin);
                println!("-> {}", chemin);
            }
            "4" => {
                let s = seuil_milieu_min_max(&image);
                println!("Seuil milieu min-max = {}", s);
                let r = seuillage(&image, s);
                let chemin = sortie(sorties, nom_base, "seuillage_milieu_min_max");
                comparer_gris(&image, &r, &chemin);
                println!("-> {}", chemin);
            }
            "5" => {
                let s = seuil_iteratif(&image);
                println!("Seuil iteratif = {}", s);
                let r = seuillage(&image, s);
                let chemin = sortie(sorties, nom_base, "seuillage_iteratif");
                comparer_gris(&image, &r, &chemin);
                println!("-> {}", chemin);
            }
            "6" => {
                let s = seuil_otsu(&image);
                println!("Seuil Otsu = {}", s);
                let r = seuillage(&image, s);
                let chemin = sortie(sorties, nom_base, "seuillage_otsu");
                comparer_gris(&image, &r, &chemin);
                println!("-> {}", chemin);
            }
            "7" => {
                let taille = lire_u32("Taille fenetre (defaut 15) : ", 15);
                let cst = lire_i32("Constante (defaut 5) : ", 5);
                let r = seuillage_adaptatif(&image, taille, cst);
                let chemin = sortie(sorties, nom_base, &format!("seuillage_adaptatif_f{}_c{}", taille, cst));
                comparer_gris(&image, &r, &chemin);
                println!("-> {}", chemin);
            }
            "8" => {
                let r1 = seuillage(&image, 128);
                comparer_gris(&image, &r1, &sortie(sorties, nom_base, "seuillage_fixe_128"));

                let r2 = multi_seuillage(&image, &vec![85u8, 170u8]);
                comparer_gris(&image, &r2, &sortie(sorties, nom_base, "multi_seuillage_85_170"));

                let s = seuil_moyenne(&image);
                let r3 = seuillage(&image, s);
                comparer_gris(&image, &r3, &sortie(sorties, nom_base, "seuillage_moyenne"));

                let s = seuil_milieu_min_max(&image);
                let r4 = seuillage(&image, s);
                comparer_gris(&image, &r4, &sortie(sorties, nom_base, "seuillage_milieu_min_max"));

                let s = seuil_iteratif(&image);
                let r5 = seuillage(&image, s);
                comparer_gris(&image, &r5, &sortie(sorties, nom_base, "seuillage_iteratif"));

                let s = seuil_otsu(&image);
                let r6 = seuillage(&image, s);
                comparer_gris(&image, &r6, &sortie(sorties, nom_base, "seuillage_otsu"));

                let r7 = seuillage_adaptatif(&image, 15, 5);
                comparer_gris(&image, &r7, &sortie(sorties, nom_base, "seuillage_adaptatif_f15_c5"));

                println!("Tous les resultats ecrits dans {}.", sorties.display());
            }
            "0" => break,
            _ => println!("Choix invalide."),
        }
    }
}

fn menu_kmeans(sorties: &Path) {
    let chemin_couleur = lire_ligne("Chemin image couleur (Entree = synthetique) : ");
    let (image_gris, image_couleur, nom_base) = if chemin_couleur.is_empty() {
        println!("Utilisation de l'image synthetique couleur.");
        (image_test_gris(), image_test_couleur(), "synthetique".to_string())
    } else {
        let ic = charger_couleur(&chemin_couleur);
        use image::imageops::colorops::grayscale;
        let ig = grayscale(&ic);
        let nb = Path::new(&chemin_couleur)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("image")
            .to_string();
        (ig, ic, nb)
    };

    let hist = histogramme(&image_gris);

    loop {
        println!();
        println!("=== K-Means ===");
        println!("  1. K-Means gris         (k, defaut 3)");
        println!("  2. K-Means couleur      (k, defaut 3)");
        println!("  3. Gris + couleur       (k commun, defaut 3)");
        println!("  0. Retour");

        match lire_ligne("Votre choix : ").as_str() {
            "1" => {
                afficher_histogramme(&hist, &nom_base);
                let k = lire_usize("k (defaut 3) : ", 3);
                let r = segmenter_kmeans_gris(&image_gris, k);
                let chemin = sortie(sorties, &nom_base, &format!("kmeans_gris_k{}", k));
                comparer_gris(&image_gris, &r, &chemin);
                println!("-> {}", chemin);
            }
            "2" => {
                afficher_histogramme(&hist, &nom_base);
                let k = lire_usize("k (defaut 3) : ", 3);
                let r = segmenter_kmeans_couleur(&image_couleur, k);
                let chemin = sortie(sorties, &nom_base, &format!("kmeans_couleur_k{}", k));
                comparer_couleur(&image_couleur, &r, &chemin);
                println!("-> {}", chemin);
            }
            "3" => {
                afficher_histogramme(&hist, &nom_base);
                let k = lire_usize("k (defaut 3) : ", 3);
                let rg = segmenter_kmeans_gris(&image_gris, k);
                let rc = segmenter_kmeans_couleur(&image_couleur, k);
                let cg = sortie(sorties, &nom_base, &format!("kmeans_gris_k{}", k));
                let cc = sortie(sorties, &nom_base, &format!("kmeans_couleur_k{}", k));
                comparer_gris(&image_gris, &rg, &cg);
                comparer_couleur(&image_couleur, &rc, &cc);
                println!("-> {} et {}", cg, cc);
            }
            "0" => break,
            _ => println!("Choix invalide."),
        }
    }
}

fn menu_croissance(sorties: &Path, chemin_source: &str, nom_base: &str) {
    let image = if chemin_source.is_empty() {
        image_test_gris()
    } else {
        charger_gris(chemin_source)
    };
    let hist = histogramme(&image);

    loop {
        println!();
        println!("=== Croissance de regions ===");
        println!("  1. Mono-germe           (x, y, seuil  -- defauts 40,40,20)");
        println!("  2. Multi-germes manuel  (\"x,y,seuil;x,y,seuil...\" -- defaut \"40,40,20;80,80,15\")");
        println!("  3. Germes automatiques  (pas defaut 24, seuil defaut 15)");
        println!("  0. Retour");

        match lire_ligne("Votre choix : ").as_str() {
            "1" => {
                afficher_histogramme(&hist, nom_base);
                let x = lire_u32("x (defaut 40) : ", 40);
                let y = lire_u32("y (defaut 40) : ", 40);
                let seuil = lire_u8("Seuil similarite (defaut 20) : ", 20);
                let carte = croissance_region(&image, x, y, seuil);
                let r = carte_vers_image(&carte);
                let chemin = sortie(sorties, nom_base, &format!("croissance_mono_x{}_y{}_s{}", x, y, seuil));
                sauver_gris(&r, &chemin);
                println!("-> {}", chemin);
            }
            "2" => {
                afficher_histogramme(&hist, nom_base);
                let defaut = vec![(40u32, 40u32, 20u8), (80u32, 80u32, 15u8)];
                let germes = lire_germes(
                    "Germes \"x,y,seuil;...\" (defaut \"40,40,20;80,80,15\") : ",
                    &defaut,
                );
                let carte = croissance_multi_germes(&image, &germes);
                let r = carte_vers_image(&carte);
                let chemin = sortie(sorties, nom_base, &format!("croissance_multi_{}germes", germes.len()));
                sauver_gris(&r, &chemin);
                println!("-> {}", chemin);
            }
            "3" => {
                afficher_histogramme(&hist, nom_base);
                let pas = lire_u32("Pas (defaut 24) : ", 24);
                let seuil = lire_u8("Seuil (defaut 15) : ", 15);
                let germes = germes_automatiques(&image, pas, seuil);
                println!("{} germes generes.", germes.len());
                let carte = croissance_multi_germes(&image, &germes);
                let r = carte_vers_image(&carte);
                let chemin = sortie(sorties, nom_base, &format!("croissance_auto_p{}_s{}", pas, seuil));
                sauver_gris(&r, &chemin);
                println!("-> {}", chemin);
            }
            "0" => break,
            _ => println!("Choix invalide."),
        }
    }
}

// ── point d'entree ────────────────────────────────────────────────────────────

fn main() {
    let sorties = PathBuf::from("sorties");
    std::fs::create_dir_all(&sorties).ok();

    println!("=== Traitement d'images ===");

    let chemin_gris = lire_ligne("Chemin image gris (Entree = synthetique) : ");
    let nom_base = if chemin_gris.is_empty() {
        println!("Utilisation de l'image synthetique.");
        "synthetique".to_string()
    } else {
        Path::new(&chemin_gris)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("image")
            .to_string()
    };

    let image_gris_initiale = if chemin_gris.is_empty() {
        image_test_gris()
    } else {
        charger_gris(&chemin_gris)
    };
    sauver_gris(&image_gris_initiale, &sortie(&sorties, &nom_base, "originale"));

    loop {
        println!();
        println!("Module :");
        println!("  1. Seuillage");
        println!("  2. K-Means");
        println!("  3. Croissance de regions");
        println!("  0. Quitter");

        match lire_ligne("Votre choix : ").as_str() {
            "1" => menu_seuillage(&sorties, &chemin_gris, &nom_base),
            "2" => menu_kmeans(&sorties),
            "3" => menu_croissance(&sorties, &chemin_gris, &nom_base),
            "0" => {
                println!("Au revoir.");
                break;
            }
            _ => println!("Choix invalide."),
        }
    }
}
