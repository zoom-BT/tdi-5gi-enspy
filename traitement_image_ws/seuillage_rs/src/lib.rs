// ============================================================================
// Famille 1 : SEUILLAGE
//
// Le seuillage transforme une image en niveaux de gris en une image binaire
// (deux classes : objet / fond) ou segmentee (plusieurs classes). Chaque
// pixel est compare a une valeur appelee "seuil", puis remplace par une
// valeur representative de sa classe (souvent 0 ou 255).
//
// Toutes les fonctions sont ecrites avec des boucles simples, afin d'etre
// relues et reproduites a la main.
// ============================================================================

// On importe depuis la crate "image" les types dont on a besoin.
// GrayImage = image en niveaux de gris, ImageBuffer = conteneur generique,
// Luma = un pixel en niveaux de gris (un seul canal).
use image::{GrayImage, ImageBuffer, Luma};

// On importe la fonction histogramme ecrite dans notre crate utilitaire.
use img_common::histogramme;

// ----------------------------------------------------------------------------
// 1. seuillage : seuillage simple avec un seuil fixe.
// ----------------------------------------------------------------------------
// Fonction publique qui prend une image et un seuil et retourne une
// nouvelle image binaire.
pub fn seuillage(image: &GrayImage, seuil: u8) -> GrayImage {
    // On recupere la largeur et la hauteur de l'image dans deux variables.
    let (largeur, hauteur) = image.dimensions();

    // On cree une image resultat vide de la meme taille que l'image d'entree.
    let mut resultat: GrayImage = ImageBuffer::new(largeur, hauteur);

    // On parcourt l'image ligne par ligne (y = numero de ligne).
    for y in 0..hauteur {
        // Pour chaque ligne, on parcourt tous les pixels (x = numero de colonne).
        for x in 0..largeur {
            // On lit la valeur du pixel courant (un octet entre 0 et 255).
            let pixel = image.get_pixel(x, y).0[0];

            // Si le pixel est plus clair (ou egal) au seuil, on le met en blanc.
            if pixel >= seuil {
                // On ecrit la valeur 255 dans l'image resultat a la position (x, y).
                resultat.put_pixel(x, y, Luma([255u8]));
            } else {
                // Sinon, le pixel est trop sombre, on le met en noir.
                resultat.put_pixel(x, y, Luma([0u8]));
            }
        }
    }

    // On rend l'image resultat 
    resultat
}

// ----------------------------------------------------------------------------
// 2. multi_seuillage : seuillage avec plusieurs seuils (plusieurs classes).
// ----------------------------------------------------------------------------
// Avec N seuils on obtient N+1 classes. Chaque classe est representee par
// un niveau de gris reparti uniformement entre 0 et 255.
pub fn multi_seuillage(image: &GrayImage, seuils: &[u8]) -> GrayImage {
    // Largeur et hauteur de l'image.
    let (largeur, hauteur) = image.dimensions();

    // Image resultat vide de meme taille.
    let mut resultat: GrayImage = ImageBuffer::new(largeur, hauteur);

    // Tri des seuils pour garantir un comptage de classe correct quel que soit l'ordre passe.
    let mut seuils_tries: Vec<u8> = seuils.to_vec();
    seuils_tries.sort_unstable();
    let seuils = seuils_tries.as_slice();

    // Nombre de classes = nombre de seuils + 1 (ex: 2 seuils -> 3 classes).
    let nb_classes = seuils.len() + 1;

    // On prepare un tableau qui donnera le niveau de gris de chaque classe.
    let mut niveau_de_classe: Vec<u8> = Vec::with_capacity(nb_classes);

    // On remplit ce tableau classe par classe.
    for i in 0..nb_classes {
        // Cas particulier : s'il n'y a qu'une seule classe, elle vaut 0.
        if nb_classes == 1 {
            niveau_de_classe.push(0);
        } else {
            // Sinon on repartit les valeurs entre 0 (classe 0) et 255 (derniere).
            let valeur = (i as u32 * 255) / (nb_classes as u32 - 1);
            // On stocke ce niveau de gris dans le tableau.
            niveau_de_classe.push(valeur as u8);
        }
    }

    // On parcourt tous les pixels de l'image.
    for y in 0..hauteur {
        for x in 0..largeur {
            // Valeur du pixel courant.
            let pixel = image.get_pixel(x, y).0[0];

            // On determine la classe en comptant les seuils franchis.
            let mut classe: usize = 0;
            // On examine chaque seuil fourni.
            for &s in seuils.iter() {
                // Si le pixel est >= seuil, il franchit un palier.
                if pixel >= s {
                    classe += 1;
                }
            }

            // On ecrit le niveau de gris associe a cette classe.
            resultat.put_pixel(x, y, Luma([niveau_de_classe[classe]]));
        }
    }

    // Retour de l'image reclassee.
    resultat
}

// ----------------------------------------------------------------------------
// 3. seuil_moyenne : le seuil est la moyenne des niveaux de gris.
// ----------------------------------------------------------------------------
// Cette fonction ne produit pas d'image : elle CALCULE un seuil (un u8)
// qu'on applique ensuite via `seuillage(image, seuil)`.
pub fn seuil_moyenne(image: &GrayImage) -> u8 {
    // Dimensions de l'image.
    let (largeur, hauteur) = image.dimensions();

    // Accumulateur de la somme de tous les niveaux de gris.
    let mut somme: u64 = 0;
    // Compteur du nombre de pixels (utile pour diviser a la fin).
    let mut nombre: u64 = 0;

    // Parcours de l'image ligne par ligne.
    for y in 0..hauteur {
        for x in 0..largeur {
            // On ajoute la valeur du pixel a la somme totale.
            somme += image.get_pixel(x, y).0[0] as u64;
            // On incremente le nombre de pixels vus.
            nombre += 1;
        }
    }

    // Protection : si l'image est vide, on retourne 0 pour eviter une division par 0.
    if nombre == 0 {
        return 0;
    }

    // Moyenne = somme / nombre. On convertit en u8 car un niveau de gris tient dans un octet.
    (somme / nombre) as u8
}

// ----------------------------------------------------------------------------
// 4. seuil_milieu_min_max : seuil = (min + max) / 2.
// ----------------------------------------------------------------------------
pub fn seuil_milieu_min_max(image: &GrayImage) -> u8 {
    // Dimensions de l'image.
    let (largeur, hauteur) = image.dimensions();

    // On part de la pire valeur possible pour chaque extreme, afin de les
    // comparer et les mettre a jour au fil du parcours.
    let mut valeur_min: u8 = 255; // on commence au max pour trouver le min
    let mut valeur_max: u8 = 0;   // on commence au min pour trouver le max

    // Parcours complet de l'image.
    for y in 0..hauteur {
        for x in 0..largeur {
            // Lecture de la valeur du pixel courant.
            let pixel = image.get_pixel(x, y).0[0];

            // Si on trouve une valeur plus petite que le min actuel, on met a jour.
            if pixel < valeur_min {
                valeur_min = pixel;
            }
            // Si on trouve une valeur plus grande que le max actuel, on met a jour.
            if pixel > valeur_max {
                valeur_max = pixel;
            }
        }
    }

    // On fait le milieu arithmetique (en u16 pour eviter tout depassement d'octet).
    ((valeur_min as u16 + valeur_max as u16) / 2) as u8
}

// ----------------------------------------------------------------------------
// 5. seuil_iteratif : seuil calcule par iterations successives.
// ----------------------------------------------------------------------------
// On part d'un seuil initial (la moyenne) puis on l'ajuste jusqu'a la
// stabilisation en prenant le milieu des moyennes des deux classes.
pub fn seuil_iteratif(image: &GrayImage) -> u8 {
    // Seuil initial : moyenne de l'image. On garde en u16 pour les additions.
    let mut seuil: u16 = seuil_moyenne(image) as u16;

    // Dimensions, utilisees dans chaque iteration.
    let (largeur, hauteur) = image.dimensions();

    // On autorise au plus 100 iterations pour eviter toute boucle infinie.
    for _iteration in 0..100 {
        // Accumulateurs pour la classe "basse" (pixels < seuil).
        let mut somme_basse: u64 = 0;
        let mut nombre_bas: u64 = 0;
        // Accumulateurs pour la classe "haute" (pixels >= seuil).
        let mut somme_haute: u64 = 0;
        let mut nombre_haut: u64 = 0;

        // Parcours de toute l'image pour repartir les pixels.
        for y in 0..hauteur {
            for x in 0..largeur {
                // Valeur du pixel courant, lue comme un entier 64 bits.
                let pixel = image.get_pixel(x, y).0[0] as u64;

                // Si le pixel est strictement sous le seuil, il va dans la classe basse.
                if (pixel as u16) < seuil {
                    somme_basse += pixel;
                    nombre_bas += 1;
                } else {
                    // Sinon il va dans la classe haute.
                    somme_haute += pixel;
                    nombre_haut += 1;
                }
            }
        }

        // Securite : si l'une des deux classes est vide, on sort de la boucle.
        if nombre_bas == 0 || nombre_haut == 0 {
            break;
        }

        // Moyenne de la classe basse.
        let moyenne_basse = somme_basse / nombre_bas;
        // Moyenne de la classe haute.
        let moyenne_haute = somme_haute / nombre_haut;

        // Nouveau seuil = milieu des deux moyennes.
        let nouveau_seuil = ((moyenne_basse + moyenne_haute) / 2) as u16;

        // Si le seuil ne change plus, on considere que l'algorithme a converge.
        if nouveau_seuil == seuil {
            break;
        }
        // Sinon, on met a jour le seuil pour l'iteration suivante.
        seuil = nouveau_seuil;
    }

    // Conversion finale en u8 pour l'utilisation dans `seuillage`.
    seuil as u8
}

// ----------------------------------------------------------------------------
// 6. seuil_otsu : le seuil qui maximise la variance INTER-CLASSES.
// ----------------------------------------------------------------------------
// On teste chaque seuil candidat T de 0 a 255 et on garde celui qui
// separe le mieux les deux populations de pixels.
pub fn seuil_otsu(image: &GrayImage) -> u8 {
    // On commence par calculer l'histogramme (nombre de pixels par niveau).
    let hist = histogramme(image);

    // Nombre total de pixels = somme de toutes les cases de l'histogramme.
    let mut total: u64 = 0;
    for &c in hist.iter() {
        total += c as u64;
    }
    // Protection image vide.
    if total == 0 {
        return 0;
    }

    // Somme totale ponderee : somme sur i de (i * hist[i]).
    // Utile pour retrouver la moyenne de la classe haute sans tout recalculer.
    let mut somme_totale: u64 = 0;
    for i in 0..256usize {
        somme_totale += (i as u64) * (hist[i] as u64);
    }

    // Variables incrementales qu'on met a jour au fil des seuils.
    let mut somme_basse: u64 = 0; // somme ponderee des niveaux 0..=t
    let mut nombre_bas: u64 = 0;  // nombre de pixels dans la classe basse

    // Memoire du meilleur resultat trouve jusqu'ici.
    let mut meilleure_variance: f64 = 0.0;
    let mut meilleur_seuil: u8 = 0;

    // On essaie chaque seuil candidat t = 0, 1, ..., 255.
    for t in 0..256usize {
        // On ajoute la contribution du niveau t a la classe basse.
        nombre_bas += hist[t] as u64;
        somme_basse += (t as u64) * (hist[t] as u64);

        // Nombre de pixels dans la classe haute = ce qu'il reste.
        let nombre_haut = total - nombre_bas;

        // Si une classe est vide, on ne peut pas calculer : on passe.
        if nombre_bas == 0 || nombre_haut == 0 {
            continue;
        }

        // Proportion (probabilite) de chaque classe.
        let w0 = nombre_bas as f64 / total as f64;
        let w1 = nombre_haut as f64 / total as f64;

        // Moyenne des niveaux dans la classe basse.
        let mu0 = somme_basse as f64 / nombre_bas as f64;
        // Somme ponderee de la classe haute = total moins celle de la classe basse.
        let somme_haute = somme_totale - somme_basse;
        // Moyenne des niveaux dans la classe haute.
        let mu1 = somme_haute as f64 / nombre_haut as f64;

        // Formule d'Otsu : variance inter-classes = w0 * w1 * (mu0 - mu1)^2.
        let variance_inter = w0 * w1 * (mu0 - mu1) * (mu0 - mu1);

        // Si on bat le record precedent, on retient ce seuil.
        if variance_inter > meilleure_variance {
            meilleure_variance = variance_inter;
            meilleur_seuil = t as u8;
        }
    }

    // On retourne le seuil qui maximise la variance inter-classes.
    meilleur_seuil
}

// ----------------------------------------------------------------------------
// 7. seuillage_adaptatif : un seuil different par region.
// ----------------------------------------------------------------------------
// Pour chaque pixel, on calcule la moyenne locale dans une fenetre carree,
// puis on compare le pixel a (moyenne_locale - constante).
pub fn seuillage_adaptatif(image: &GrayImage, taille_fenetre: u32, constante: i32) -> GrayImage {
    // Dimensions de l'image.
    let (largeur, hauteur) = image.dimensions();

    // Image resultat de meme taille.
    let mut resultat: GrayImage = ImageBuffer::new(largeur, hauteur);

    // Demi-cote de la fenetre (ex: taille=15 -> demi=7).
    let demi = taille_fenetre / 2;

    // Parcours de tous les pixels.
    for y in 0..hauteur {
        for x in 0..largeur {
            // Bornes de la fenetre, en evitant de sortir de l'image.
            let x_min = if x > demi { x - demi } else { 0 };
            let y_min = if y > demi { y - demi } else { 0 };
            let x_max = if x + demi < largeur { x + demi } else { largeur - 1 };
            let y_max = if y + demi < hauteur { y + demi } else { hauteur - 1 };

            // Somme et comptage pour calculer la moyenne locale.
            let mut somme: u64 = 0;
            let mut nombre: u64 = 0;

            // Parcours des pixels de la fenetre centree sur (x, y).
            for yy in y_min..=y_max {
                for xx in x_min..=x_max {
                    // On ajoute chaque voisin a la somme.
                    somme += image.get_pixel(xx, yy).0[0] as u64;
                    // On incremente le nombre de voisins vus.
                    nombre += 1;
                }
            }
            // Moyenne locale convertie en i32 pour pouvoir soustraire la constante.
            // nombre est toujours >= 1 (fenetre contient au moins le pixel lui-meme),
            // mais on protege contre taille_fenetre == 0 qui produirait nombre == 0.
            if nombre == 0 {
                continue;
            }
            let moyenne_locale = (somme / nombre) as i32;

            // Seuil local = moyenne locale - constante de biais.
            let seuil_local = moyenne_locale - constante;

            // On recupere le pixel courant en i32 pour la comparaison signee.
            let pixel = image.get_pixel(x, y).0[0] as i32;

            // Si le pixel est plus clair que le seuil local, on met blanc.
            if pixel > seuil_local {
                resultat.put_pixel(x, y, Luma([255u8]));
            } else {
                // Sinon on met noir.
                resultat.put_pixel(x, y, Luma([0u8]));
            }
        }
    }

    // Image binaire finale.
    resultat
}

// ----------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use img_common::image_test_gris;

    #[test]
    fn test_seuillage_binaire() {
        let image = image_test_gris();
        let resultat = seuillage(&image, 128);
        for p in resultat.pixels() {
            assert!(p.0[0] == 0 || p.0[0] == 255);
        }
    }

    #[test]
    fn test_seuil_moyenne_dans_bornes() {
        let image = image_test_gris();
        let s = seuil_moyenne(&image);
        assert!(s > 0 && s < 255);
    }

    #[test]
    fn test_otsu_dans_bornes() {
        let image = image_test_gris();
        let s = seuil_otsu(&image);
        assert!(s > 0 && s < 255);
    }

    #[test]
    fn test_iteratif_converge() {
        let image = image_test_gris();
        let s = seuil_iteratif(&image);
        assert!(s > 0 && s < 255);
    }

    #[test]
    fn test_multi_seuillage_classes() {
        let image = image_test_gris();
        let resultat = multi_seuillage(&image, &vec![85u8, 170u8]);
        // Niveaux attendus calcules par la formule : (i * 255) / (nb_classes - 1)
        // avec nb_classes = 3 : 0, 127, 255.
        let valeurs_valides: Vec<u8> = (0..3u32)
            .map(|i| ((i * 255) / 2) as u8)
            .collect();
        for p in resultat.pixels() {
            let v = p.0[0];
            assert!(valeurs_valides.contains(&v), "valeur inattendue : {}", v);
        }
    }

    #[test]
    fn test_adaptatif_meme_taille() {
        let image = image_test_gris();
        let resultat = seuillage_adaptatif(&image, 15, 5);
        assert_eq!(resultat.dimensions(), image.dimensions());
    }
}
