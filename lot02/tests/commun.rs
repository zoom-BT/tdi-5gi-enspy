//! Images de test partagées (équivalents des fixtures de tests/conftest.py).
#![allow(dead_code)]

use lot02::ImageGris;

/// Image 8x8 en damier 0/255.
pub fn damier() -> ImageGris {
    let p = (0..64)
        .map(|i| if (i / 8 + i % 8) % 2 == 1 { 255 } else { 0 })
        .collect();
    ImageGris::nouvelle(8, 8, p).unwrap()
}

/// Image 16x16, dégradé horizontal 0, 16, ..., 240.
pub fn rampe() -> ImageGris {
    let p = (0..256).map(|i| ((i % 16) * 16) as u8).collect();
    ImageGris::nouvelle(16, 16, p).unwrap()
}

/// Image pseudo-aléatoire reproductible (générateur congruentiel linéaire).
pub fn aleatoire(largeur: usize, hauteur: usize, graine: u64) -> ImageGris {
    let mut etat = graine;
    let p = (0..largeur * hauteur)
        .map(|_| {
            etat = etat
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (etat >> 56) as u8
        })
        .collect();
    ImageGris::nouvelle(largeur, hauteur, p).unwrap()
}

pub fn vide() -> ImageGris {
    ImageGris::nouvelle(0, 0, vec![]).unwrap()
}
