//! Démo du lot 02 : statistiques, égalisation globale et locale, spécification.
//!
//!     cargo run --release --example demo                 # image synthétique
//!     cargo run --release --example demo -- photo.pgm    # image PGM (P5 ou P2)
//!
//! Les résultats sont écrits en PGM dans `sorties/`.

use std::error::Error;
use std::fs;
use std::path::Path;

use lot02::*;

/// Lit un PGM binaire (P5) ou texte (P2) 8 bits. Les commentaires `#` sont ignorés.
fn lire_pgm(chemin: &Path) -> Result<ImageGris, Box<dyn Error>> {
    let octets = fs::read(chemin)?;
    let mut pos = 0;
    let mut jetons = Vec::new();
    // En-tête : magique, largeur, hauteur, maxval.
    while jetons.len() < 4 {
        while pos < octets.len() && octets[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if pos < octets.len() && octets[pos] == b'#' {
            while pos < octets.len() && octets[pos] != b'\n' {
                pos += 1;
            }
            continue;
        }
        let debut = pos;
        while pos < octets.len() && !octets[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if debut == pos {
            return Err("en-tête PGM incomplet".into());
        }
        jetons.push(String::from_utf8_lossy(&octets[debut..pos]).into_owned());
    }
    let (l, h, maxval): (usize, usize, usize) =
        (jetons[1].parse()?, jetons[2].parse()?, jetons[3].parse()?);
    if maxval == 0 || maxval > 255 {
        return Err("seuls les PGM 8 bits sont pris en charge".into());
    }
    let pixels: Vec<u8> = match jetons[0].as_str() {
        "P5" => octets
            .get(pos + 1..pos + 1 + l * h)
            .ok_or("données PGM tronquées")?
            .to_vec(),
        "P2" => String::from_utf8_lossy(&octets[pos..])
            .split_ascii_whitespace()
            .take(l * h)
            .map(|t| t.parse::<u8>())
            .collect::<Result<_, _>>()?,
        _ => return Err("format attendu : P5 ou P2".into()),
    };
    Ok(ImageGris::nouvelle(l, h, pixels)?)
}

fn ecrire_pgm(chemin: &Path, img: &ImageGris) -> Result<(), Box<dyn Error>> {
    let mut donnees = format!("P5\n{} {}\n255\n", img.largeur(), img.hauteur()).into_bytes();
    donnees.extend_from_slice(img.pixels());
    fs::write(chemin, donnees)?;
    Ok(())
}

/// Image synthétique peu contrastée : dégradé diagonal tassé dans [80, 140].
fn image_synthetique() -> ImageGris {
    let (l, h) = (256, 192);
    let p = (0..l * h)
        .map(|i| (80 + ((i % l) + (i / l)) * 60 / (l + h)) as u8)
        .collect();
    ImageGris::nouvelle(l, h, p).expect("dimensions cohérentes")
}

fn resume(nom: &str, img: &ImageGris) -> Result<(), Erreur> {
    let (min, max) = dynamique(img)?;
    println!(
        "{nom:<22} luminance {:7.2}  écart-type {:6.2}  Michelson {:.3}  dynamique [{min}, {max}]",
        luminance(img)?,
        contraste_ecart_type(img)?,
        contraste_min_max(img)?,
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let img = match std::env::args().nth(1) {
        Some(chemin) => lire_pgm(Path::new(&chemin))?,
        None => image_synthetique(),
    };
    fs::create_dir_all("sorties")?;

    let globale = egalisation(&img)?;
    let locale = egalisation_locale(&img, 7)?;
    // Cible : histogramme en triangle centré sur 128.
    let cible: Vec<f64> = (0..256).map(|k| 128.0 - (k as f64 - 128.0).abs()).collect();
    let specifiee = specification_histogramme(&img, &cible)?;

    for (nom, im) in [
        ("originale", &img),
        ("egalisation", &globale),
        ("egalisation_locale_7", &locale),
        ("specification", &specifiee),
    ] {
        resume(nom, im)?;
        ecrire_pgm(&Path::new("sorties").join(format!("{nom}.pgm")), im)?;
    }
    println!("Images écrites dans sorties/");
    Ok(())
}
