//! Types d'image et d'erreur communs au lot 02.

use std::fmt;

/// Erreurs renvoyées par les fonctions du lot.
#[derive(Debug, Clone, PartialEq)]
pub enum Erreur {
    /// Le nombre de pixels ne correspond pas à `largeur * hauteur` (ou `* 3` en RVB).
    DimensionsInvalides { attendu: usize, recu: usize },
    /// L'image ne contient aucun pixel : la grandeur demandée n'est pas définie.
    ImageVide,
    /// Un paramètre est hors de son domaine (le message dit lequel).
    ParametreInvalide(&'static str),
}

impl fmt::Display for Erreur {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Erreur::DimensionsInvalides { attendu, recu } => {
                write!(
                    f,
                    "dimensions invalides : {attendu} valeurs attendues, {recu} reçues"
                )
            }
            Erreur::ImageVide => write!(f, "image vide"),
            Erreur::ParametreInvalide(msg) => write!(f, "paramètre invalide : {msg}"),
        }
    }
}

impl std::error::Error for Erreur {}

/// Image en niveaux de gris 8 bits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageGris {
    largeur: usize,
    hauteur: usize,
    pixels: Vec<u8>,
}

impl ImageGris {
    /// Crée une image à partir de ses pixels rangés ligne par ligne.
    pub fn nouvelle(largeur: usize, hauteur: usize, pixels: Vec<u8>) -> Result<Self, Erreur> {
        let attendu = largeur
            .checked_mul(hauteur)
            .ok_or(Erreur::ParametreInvalide(
                "largeur * hauteur dépasse la capacité mémoire",
            ))?;
        if pixels.len() != attendu {
            return Err(Erreur::DimensionsInvalides {
                attendu,
                recu: pixels.len(),
            });
        }
        Ok(Self {
            largeur,
            hauteur,
            pixels,
        })
    }

    /// Image constante de valeur `valeur`.
    pub fn constante(largeur: usize, hauteur: usize, valeur: u8) -> Self {
        Self {
            largeur,
            hauteur,
            pixels: vec![valeur; largeur * hauteur],
        }
    }

    pub fn largeur(&self) -> usize {
        self.largeur
    }

    pub fn hauteur(&self) -> usize {
        self.hauteur
    }

    /// Nombre de pixels (Nbp dans le cours).
    pub fn nb_pixels(&self) -> usize {
        self.pixels.len()
    }

    pub fn est_vide(&self) -> bool {
        self.pixels.is_empty()
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// Valeur du pixel en colonne `x`, ligne `y`.
    pub fn pixel(&self, x: usize, y: usize) -> u8 {
        self.pixels[y * self.largeur + x]
    }
}

/// Image couleur 8 bits, canaux R, V, B entrelacés.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageRvb {
    largeur: usize,
    hauteur: usize,
    pixels: Vec<u8>,
}

impl ImageRvb {
    /// Crée une image couleur ; `pixels` contient `3 * largeur * hauteur` octets.
    pub fn nouvelle(largeur: usize, hauteur: usize, pixels: Vec<u8>) -> Result<Self, Erreur> {
        let attendu = largeur
            .checked_mul(hauteur)
            .and_then(|n| n.checked_mul(3))
            .ok_or(Erreur::ParametreInvalide(
                "largeur * hauteur * 3 dépasse la capacité",
            ))?;
        if pixels.len() != attendu {
            return Err(Erreur::DimensionsInvalides {
                attendu,
                recu: pixels.len(),
            });
        }
        Ok(Self {
            largeur,
            hauteur,
            pixels,
        })
    }

    pub fn largeur(&self) -> usize {
        self.largeur
    }

    pub fn hauteur(&self) -> usize {
        self.hauteur
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// Extrait le canal `c` (0 = R, 1 = V, 2 = B) sous forme d'image en niveaux de gris.
    pub fn canal(&self, c: usize) -> Result<ImageGris, Erreur> {
        if c > 2 {
            return Err(Erreur::ParametreInvalide("canal doit valoir 0, 1 ou 2"));
        }
        let pixels = self.pixels.iter().skip(c).step_by(3).copied().collect();
        ImageGris::nouvelle(self.largeur, self.hauteur, pixels)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuse_mauvaise_taille() {
        let e = ImageGris::nouvelle(2, 2, vec![0; 3]).unwrap_err();
        assert_eq!(
            e,
            Erreur::DimensionsInvalides {
                attendu: 4,
                recu: 3
            }
        );
        assert!(ImageRvb::nouvelle(1, 1, vec![0; 2]).is_err());
    }

    #[test]
    fn acces_pixel_ligne_colonne() {
        let img = ImageGris::nouvelle(3, 2, vec![1, 2, 3, 4, 5, 6]).unwrap();
        assert_eq!(img.pixel(2, 0), 3);
        assert_eq!(img.pixel(0, 1), 4);
    }

    #[test]
    fn extraction_canal() {
        let img = ImageRvb::nouvelle(2, 1, vec![10, 20, 30, 40, 50, 60]).unwrap();
        assert_eq!(img.canal(1).unwrap().pixels(), &[20, 50]);
        assert!(img.canal(3).is_err());
    }
}
