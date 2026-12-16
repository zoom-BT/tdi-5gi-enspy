mod commun;

use commun::{damier, rampe, vide};
use lot02::*;

fn img(p: &[u8]) -> ImageGris {
    ImageGris::nouvelle(p.len(), 1, p.to_vec()).unwrap()
}

fn proche(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn luminance_calculee_a_la_main() {
    assert!(proche(luminance(&img(&[0, 50, 100, 250])).unwrap(), 100.0));
    assert!(proche(luminance(&damier()).unwrap(), 127.5));
    assert!(proche(luminance(&rampe()).unwrap(), 120.0));
}

#[test]
fn contraste_ecart_type_calcule_a_la_main() {
    // Écarts -100, -50, 0, 150 : variance 35000 / 4 = 8750.
    assert!(proche(
        contraste_ecart_type(&img(&[0, 50, 100, 250])).unwrap(),
        8750f64.sqrt()
    ));
    assert!(proche(contraste_ecart_type(&damier()).unwrap(), 127.5));
    assert_eq!(
        contraste_ecart_type(&ImageGris::constante(5, 5, 33)).unwrap(),
        0.0
    );
}

#[test]
fn contraste_min_max_michelson() {
    assert!(proche(
        contraste_min_max(&img(&[100, 150, 120])).unwrap(),
        0.2
    ));
    assert!(proche(contraste_min_max(&damier()).unwrap(), 1.0));
    assert_eq!(
        contraste_min_max(&ImageGris::constante(3, 3, 0)).unwrap(),
        0.0
    );
    assert_eq!(
        contraste_min_max(&ImageGris::constante(3, 3, 80)).unwrap(),
        0.0
    );
}

#[test]
fn dynamique_min_et_max() {
    assert_eq!(dynamique(&img(&[7, 3, 200, 45])).unwrap(), (3, 200));
    assert_eq!(dynamique(&rampe()).unwrap(), (0, 240));
    assert_eq!(dynamique(&ImageGris::constante(2, 2, 9)).unwrap(), (9, 9));
}

#[test]
fn image_vide_refusee() {
    assert_eq!(luminance(&vide()), Err(Erreur::ImageVide));
    assert_eq!(contraste_ecart_type(&vide()), Err(Erreur::ImageVide));
    assert_eq!(contraste_min_max(&vide()), Err(Erreur::ImageVide));
    assert_eq!(dynamique(&vide()), Err(Erreur::ImageVide));
}
