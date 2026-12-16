mod commun;

use commun::{aleatoire, damier, rampe, vide};
use lot02::*;

fn img(l: usize, h: usize, p: &[u8]) -> ImageGris {
    ImageGris::nouvelle(l, h, p.to_vec()).unwrap()
}

// ---------- histogramme ----------

#[test]
fn histogramme_calcule_a_la_main() {
    let h = histogramme(&img(3, 2, &[0, 0, 1, 3, 3, 3]), 256).unwrap();
    assert_eq!(h.len(), 256);
    assert_eq!((h[0], h[1], h[2], h[3]), (2, 1, 0, 3));
    assert_eq!(h.iter().sum::<u64>(), 6);
}

#[test]
fn histogramme_rampe_et_damier() {
    // Équivalent de np.bincount : 16 pixels pour chaque multiple de 16.
    let h = histogramme(&rampe(), 256).unwrap();
    for (k, &c) in h.iter().enumerate() {
        assert_eq!(c, if k % 16 == 0 { 16 } else { 0 }, "niveau {k}");
    }
    let h = histogramme(&damier(), 256).unwrap();
    assert_eq!((h[0], h[255]), (32, 32));
}

#[test]
fn histogramme_regroupe_en_classes() {
    // 4 classes de 64 niveaux : [0,63], [64,127], [128,191], [192,255].
    let h = histogramme(&img(5, 1, &[0, 63, 64, 200, 255]), 4).unwrap();
    assert_eq!(h, vec![2, 1, 0, 2]);
}

#[test]
fn histogramme_parametres_et_cas_limites() {
    assert!(histogramme(&rampe(), 0).is_err());
    assert!(histogramme(&rampe(), 257).is_err());
    assert_eq!(histogramme(&vide(), 256).unwrap(), vec![0; 256]);
    let h = histogramme(&ImageGris::constante(4, 4, 7), 256).unwrap();
    assert_eq!(h[7], 16);
}

#[test]
fn histogramme_par_canal() {
    let c = ImageRvb::nouvelle(2, 1, vec![10, 20, 30, 10, 99, 30]).unwrap();
    let [r, v, b] = histogramme_rvb(&c, 256).unwrap();
    assert_eq!(r[10], 2);
    assert_eq!((v[20], v[99]), (1, 1));
    assert_eq!(b[30], 2);
}

// ---------- normalisé et cumulé ----------

#[test]
fn histogramme_normalise_somme_a_un() {
    let hn = histogramme_normalise(&img(2, 2, &[0, 0, 1, 3])).unwrap();
    assert_eq!((hn[0], hn[1], hn[3]), (0.5, 0.25, 0.25));
    let s: f64 = histogramme_normalise(&aleatoire(37, 23, 1))
        .unwrap()
        .iter()
        .sum();
    assert!((s - 1.0).abs() < 1e-12);
    assert_eq!(histogramme_normalise(&vide()), Err(Erreur::ImageVide));
}

#[test]
fn histogramme_cumule_croissant_et_termine_a_un() {
    let c = histogramme_cumule(&img(2, 2, &[0, 0, 1, 3])).unwrap();
    assert_eq!(
        (c[0], c[1], c[2], c[3], c[255]),
        (0.5, 0.75, 0.75, 1.0, 1.0)
    );
    let c = histogramme_cumule(&aleatoire(50, 50, 2)).unwrap();
    assert!(c.windows(2).all(|w| w[0] <= w[1]));
    assert_eq!(c[255], 1.0);
    assert_eq!(histogramme_cumule(&vide()), Err(Erreur::ImageVide));
}

// ---------- égalisation globale ----------

#[test]
fn egalisation_calculee_a_la_main() {
    // C(0) = 0.5 -> 127.5 -> 128 ; C(1) = 0.75 -> 191.25 -> 191 ; C(3) = 1 -> 255.
    let e = egalisation(&img(2, 2, &[0, 0, 1, 3])).unwrap();
    assert_eq!(e.pixels(), &[128, 128, 191, 255]);
}

#[test]
fn egalisation_etale_la_rampe() {
    // 16 niveaux équiprobables : le niveau i (i-ème valeur) devient round(255 * (i+1) / 16).
    let e = egalisation(&rampe()).unwrap();
    for i in 0..16 {
        let attendu = (255.0 * (i + 1) as f64 / 16.0).round_ties_even() as u8;
        assert_eq!(e.pixel(i, 0), attendu);
    }
}

#[test]
fn egalisation_cas_limites_et_entree_intacte() {
    let c = ImageGris::constante(3, 3, 42);
    assert!(egalisation(&c).unwrap().pixels().iter().all(|&v| v == 255));
    assert_eq!(egalisation(&vide()).unwrap(), vide());
    let a = aleatoire(20, 10, 3);
    let copie = a.clone();
    let e = egalisation(&a).unwrap();
    assert_eq!(a, copie);
    // L'égalisation conserve l'ordre des niveaux.
    for i in 0..a.nb_pixels() {
        for j in 0..a.nb_pixels() {
            if a.pixels()[i] < a.pixels()[j] {
                assert!(e.pixels()[i] <= e.pixels()[j]);
            }
        }
    }
}

// ---------- égalisation locale ----------

/// Référence naïve : on reconstruit l'histogramme de chaque fenêtre.
fn egalisation_locale_naive(img: &ImageGris, n: usize) -> Vec<u8> {
    let (l, h, r) = (
        img.largeur() as isize,
        img.hauteur() as isize,
        (n / 2) as isize,
    );
    let mut out = Vec::new();
    for y in 0..h {
        for x in 0..l {
            let v = img.pixel(x as usize, y as usize);
            let mut rang = 0;
            for dy in -r..=r {
                for dx in -r..=r {
                    let q = img.pixel(
                        (x + dx).clamp(0, l - 1) as usize,
                        (y + dy).clamp(0, h - 1) as usize,
                    );
                    if q <= v {
                        rang += 1;
                    }
                }
            }
            out.push((255.0 * rang as f64 / (n * n) as f64).round_ties_even() as u8);
        }
    }
    out
}

#[test]
fn egalisation_locale_calculee_a_la_main() {
    let e = egalisation_locale(&img(3, 3, &[0, 1, 2, 3, 4, 5, 6, 7, 8]), 3).unwrap();
    // Centre : 5 pixels <= 4 sur 9 -> 141.67 -> 142.
    assert_eq!(e.pixel(1, 1), 142);
    // Coin (0,0), bords répliqués : fenêtre {0,0,0,0,1,1,3,3,4}, 4 pixels <= 0 -> 113.
    assert_eq!(e.pixel(0, 0), 113);
}

#[test]
fn egalisation_locale_identique_a_la_reference_naive() {
    for &(l, h, n, graine) in &[(17, 9, 3, 4), (8, 13, 7, 5), (5, 5, 11, 6), (1, 6, 3, 7)] {
        let a = aleatoire(l, h, graine);
        let e = egalisation_locale(&a, n).unwrap();
        assert_eq!(
            e.pixels(),
            egalisation_locale_naive(&a, n).as_slice(),
            "{l}x{h}, N={n}"
        );
    }
}

#[test]
fn egalisation_locale_parametres_et_cas_limites() {
    assert!(egalisation_locale(&rampe(), 0).is_err());
    assert!(egalisation_locale(&rampe(), 4).is_err());
    assert_eq!(egalisation_locale(&vide(), 7).unwrap(), vide());
    let c = ImageGris::constante(6, 4, 90);
    assert!(egalisation_locale(&c, 7)
        .unwrap()
        .pixels()
        .iter()
        .all(|&v| v == 255));
    // Fenêtre 1x1 : chaque pixel est seul dans sa fenêtre.
    assert!(egalisation_locale(&rampe(), 1)
        .unwrap()
        .pixels()
        .iter()
        .all(|&v| v == 255));
}

// ---------- spécification ----------

#[test]
fn specification_calculee_a_la_main() {
    let mut cible = vec![0.0; 256];
    cible[100] = 1.0;
    cible[200] = 1.0;
    let s = specification_histogramme(&img(2, 2, &[0, 0, 255, 255]), &cible).unwrap();
    assert_eq!(s.pixels(), &[100, 100, 200, 200]);
}

#[test]
fn specification_vers_son_propre_histogramme_est_identite() {
    let a = aleatoire(30, 20, 8);
    let cible: Vec<f64> = histogramme(&a, 256)
        .unwrap()
        .iter()
        .map(|&c| c as f64)
        .collect();
    assert_eq!(specification_histogramme(&a, &cible).unwrap(), a);
}

#[test]
fn specification_vers_un_histogramme_uniforme() {
    // Le résultat doit avoir à peu près 1/16 des pixels dans chaque bloc de 16 niveaux.
    let a = aleatoire(64, 64, 9);
    let s = specification_histogramme(&egalisation(&a).unwrap(), &[1.0; 256]).unwrap();
    let h = histogramme(&s, 16).unwrap();
    let attendu = a.nb_pixels() as f64 / 16.0;
    assert!(
        h.iter()
            .all(|&c| (c as f64 - attendu).abs() < 0.25 * attendu),
        "{h:?}"
    );
}

#[test]
fn specification_refuse_une_cible_invalide() {
    let a = rampe();
    assert!(specification_histogramme(&a, &[1.0; 10]).is_err());
    assert!(specification_histogramme(&a, &[0.0; 256]).is_err());
    let mut neg = vec![1.0; 256];
    neg[3] = -1.0;
    assert!(specification_histogramme(&a, &neg).is_err());
    neg[3] = f64::NAN;
    assert!(specification_histogramme(&a, &neg).is_err());
    assert_eq!(
        specification_histogramme(&vide(), &[1.0; 256]).unwrap(),
        vide()
    );
}
