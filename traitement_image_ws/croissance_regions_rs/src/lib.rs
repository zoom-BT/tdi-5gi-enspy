// ============================================================================
// Famille 3 : CROISSANCE DE REGIONS
//
// Principe :
//   - On choisit un pixel de depart appele "germe".
//   - On regarde ses voisins (haut, bas, gauche, droite).
//   - Un voisin rejoint la region si sa valeur est "assez proche" de celle
//     du germe : |pixel - valeur_germe| <= seuil_similarite.
//   - On recommence depuis ces nouveaux pixels de la region.
//   - On s'arrete quand plus aucun voisin n'est acceptable.
//
// Pour ne pas revisiter les memes pixels, on maintient une matrice
// "etiquettes" : etiquettes[y][x] = numero de la region (0 = non visite).
// Le parcours utilise une file FIFO (VecDeque).
// ============================================================================

// VecDeque = file double-ended de la bibliotheque standard. On l'utilise
// comme une file FIFO : push_back pour ajouter, pop_front pour sortir.
use std::collections::VecDeque;

// Types de la crate "image" pour construire l'image de visualisation.
use image::{GrayImage, ImageBuffer, Luma};

// Alias pour le type de sortie : une matrice d'etiquettes.
// etiquettes[y][x] = numero de region (0 = pixel non affecte).
pub type CarteDesRegions = Vec<Vec<u16>>;

// ----------------------------------------------------------------------------
// 1. croissance_region : croissance a partir d'un seul germe.
// ----------------------------------------------------------------------------
pub fn croissance_region(
    image: &GrayImage,
    germe_x: u32,
    germe_y: u32,
    seuil_similarite: u8,
) -> CarteDesRegions {
    // Dimensions de l'image : utilisees pour creer la matrice et pour
    // verifier qu'on reste a l'interieur quand on regarde les voisins.
    let (largeur, hauteur) = image.dimensions();

    // On cree la matrice d'etiquettes, toutes initialisees a 0.
    // Taille : hauteur lignes, chacune contenant largeur cases.
    let mut etiquettes: CarteDesRegions = vec![vec![0u16; largeur as usize]; hauteur as usize];

    // Verification : si le germe est hors de l'image, on retourne une carte vide.
    if germe_x >= largeur || germe_y >= hauteur {
        return etiquettes;
    }

    // Valeur du germe : c'est la reference pour accepter ou refuser un voisin.
    // On la convertit en i32 pour pouvoir faire des soustractions signees.
    let valeur_germe = image.get_pixel(germe_x, germe_y).0[0] as i32;

    // File FIFO des pixels dont on va examiner les voisins.
    let mut file: VecDeque<(u32, u32)> = VecDeque::new();
    // On y met immediatement le germe.
    file.push_back((germe_x, germe_y));

    // On etiquette le germe comme appartenant a la region 1,
    // ce qui empeche de le re-traiter plus tard.
    etiquettes[germe_y as usize][germe_x as usize] = 1;

    // Tant que la file contient des pixels a explorer, on les traite un par un.
    while let Some((x, y)) = file.pop_front() {
        // On examine les 4 voisins directs : droite, gauche, bas, haut.
        for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            // Coordonnees du voisin, calculees en i32 pour autoriser -1.
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;

            // Si le voisin est hors de l'image, on l'ignore.
            if nx < 0 || ny < 0 || nx >= largeur as i32 || ny >= hauteur as i32 {
                continue;
            }
            // Conversion en u32 une fois qu'on sait qu'on est dans l'image.
            let nx_u = nx as u32;
            let ny_u = ny as u32;

            // Si le voisin a deja une etiquette non nulle, il a deja ete
            // traite : on passe au suivant.
            if etiquettes[ny_u as usize][nx_u as usize] != 0 {
                continue;
            }

            // Valeur du voisin, convertie en i32 pour la soustraction signee.
            let valeur_voisin = image.get_pixel(nx_u, ny_u).0[0] as i32;
            // Difference absolue entre le voisin et le germe.
            let difference = (valeur_voisin - valeur_germe).abs();

            // Si la difference est inferieure ou egale au seuil, le voisin
            // rejoint la region.
            if difference <= seuil_similarite as i32 {
                // On etiquette ce voisin comme membre de la region 1.
                etiquettes[ny_u as usize][nx_u as usize] = 1;
                // On l'ajoute a la file pour explorer ses propres voisins plus tard.
                file.push_back((nx_u, ny_u));
            }
        }
    }

    // On rend la carte complete des etiquettes.
    etiquettes
}

// ----------------------------------------------------------------------------
// 2. croissance_multi_germes : croissance depuis plusieurs germes.
// ----------------------------------------------------------------------------
// Chaque germe donne une region numerotee de 1 a N. Un pixel appartient a
// la premiere region qui l'atteint.
pub fn croissance_multi_germes(
    image: &GrayImage,
    germes: &[(u32, u32, u8)],
) -> CarteDesRegions {
    // Dimensions de l'image.
    let (largeur, hauteur) = image.dimensions();

    // Matrice d'etiquettes, initialisee a 0 partout (aucune region encore).
    let mut etiquettes: CarteDesRegions = vec![vec![0u16; largeur as usize]; hauteur as usize];

    // On traite les germes dans l'ordre fourni, en les numerotant a partir de 1.
    for (indice, &(gx, gy, seuil)) in germes.iter().enumerate() {
        // Securite : si le germe est hors de l'image, on l'ignore.
        if gx >= largeur || gy >= hauteur {
            continue;
        }
        // Si ce germe est deja absorbe par une region precedente, on le saute.
        if etiquettes[gy as usize][gx as usize] != 0 {
            continue;
        }

        // Numero de la nouvelle region (1 pour le premier germe, 2 pour le second...).
        let numero_region: u16 = (indice as u16) + 1;

        // Valeur du germe : reference pour decider de l'appartenance des voisins.
        let valeur_germe = image.get_pixel(gx, gy).0[0] as i32;

        // Nouvelle file FIFO propre a ce germe.
        let mut file: VecDeque<(u32, u32)> = VecDeque::new();
        // On y met le germe.
        file.push_back((gx, gy));
        // On l'etiquette avec son numero de region.
        etiquettes[gy as usize][gx as usize] = numero_region;

        // Croissance identique a la fonction precedente.
        while let Some((x, y)) = file.pop_front() {
            // On parcourt les 4 voisins immediats.
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                // Coordonnees du voisin.
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                // On ignore ceux qui sortent de l'image.
                if nx < 0 || ny < 0 || nx >= largeur as i32 || ny >= hauteur as i32 {
                    continue;
                }
                // Conversion en indices u32 valides.
                let nx_u = nx as u32;
                let ny_u = ny as u32;

                // Deja affecte (par cette region ou une autre) : on passe.
                if etiquettes[ny_u as usize][nx_u as usize] != 0 {
                    continue;
                }

                // Lecture de la valeur du voisin.
                let valeur_voisin = image.get_pixel(nx_u, ny_u).0[0] as i32;
                // Difference absolue avec la valeur du germe de cette region.
                let difference = (valeur_voisin - valeur_germe).abs();

                // Si la similarite est suffisante, on l'integre.
                if difference <= seuil as i32 {
                    // Etiquette = numero de la region courante.
                    etiquettes[ny_u as usize][nx_u as usize] = numero_region;
                    // On ajoute le voisin a la file pour explorer plus loin.
                    file.push_back((nx_u, ny_u));
                }
            }
        }
    }

    // Carte finale avec toutes les regions numerotees.
    etiquettes
}

// ----------------------------------------------------------------------------
// 3. germes_automatiques : choix automatique des germes (grille reguliere).
// ----------------------------------------------------------------------------
pub fn germes_automatiques(
    image: &GrayImage,
    pas: u32,
    seuil_similarite: u8,
) -> Vec<(u32, u32, u8)> {
    // Dimensions de l'image.
    let (largeur, hauteur) = image.dimensions();

    // Liste de germes qu'on va construire et retourner.
    let mut germes: Vec<(u32, u32, u8)> = Vec::new();

    // Garde-fou : un pas de 0 provoquerait une boucle infinie, on force 1.
    let pas_effectif = if pas == 0 { 1 } else { pas };

    // On commence au demi-pas pour decaler legerement la grille des bords.
    let mut y = pas_effectif / 2;
    // Boucle sur les lignes de la grille.
    while y < hauteur {
        // Position de depart horizontale pour cette ligne.
        let mut x = pas_effectif / 2;
        // Boucle sur les colonnes de la grille.
        while x < largeur {
            // On ajoute un germe (x, y) avec le seuil commun.
            germes.push((x, y, seuil_similarite));
            // On avance d'un pas en x.
            x += pas_effectif;
        }
        // On descend d'un pas en y.
        y += pas_effectif;
    }

    // Liste complete des germes places sur la grille.
    germes
}

// ----------------------------------------------------------------------------
// Visualisation : transforme une carte d'etiquettes en image grise
// ou chaque region recoit un niveau de gris distinct. Les pixels non
// affectes (valeur 0) restent noirs.
// ----------------------------------------------------------------------------
pub fn carte_vers_image(carte: &CarteDesRegions) -> GrayImage {
    // Hauteur = nombre de lignes de la matrice.
    let hauteur = carte.len() as u32;
    // Largeur = nombre de colonnes (on prend la premiere ligne, si elle existe).
    let largeur = if hauteur == 0 { 0 } else { carte[0].len() as u32 };
    // Image vide de la taille de la matrice.
    let mut image: GrayImage = ImageBuffer::new(largeur, hauteur);

    // On cherche le plus grand numero de region present dans la carte,
    // pour repartir les niveaux de gris proportionnellement.
    let mut max_region: u16 = 0;
    // Parcours de chaque ligne de la matrice.
    for ligne in carte.iter() {
        // Puis de chaque case de la ligne.
        for &v in ligne.iter() {
            // On met a jour le max si necessaire.
            if v > max_region {
                max_region = v;
            }
        }
    }

    // Deuxieme parcours pour transformer chaque etiquette en niveau de gris.
    for y in 0..hauteur {
        for x in 0..largeur {
            // Numero de region du pixel courant.
            let region = carte[y as usize][x as usize];

            // Niveau de gris a ecrire pour ce pixel.
            let gris: u8 = if region == 0 {
                // Pas de region : pixel noir.
                0
            } else if max_region <= 1 {
                // S'il n'y a qu'une seule region, on la peint en blanc.
                255
            } else {
                // Sinon on reserve 0 au fond et on repartit les regions
                // entre 40 et 255 pour qu'elles soient distinguables.
                let base: u32 = 40;
                let intervalle: u32 = 215; // 255 - 40
                // Interpolation lineaire entre les regions.
                let valeur = base + ((region as u32 - 1) * intervalle) / (max_region as u32);
                // On borne a 255 pour ne pas deborder.
                valeur.min(255) as u8
            };

            // Ecriture du pixel dans l'image de sortie.
            image.put_pixel(x, y, Luma([gris]));
        }
    }

    // Image de visualisation prete a etre sauvegardee.
    image
}

// ----------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use img_common::image_test_gris;

    #[test]
    fn test_croissance_simple_sur_image_test() {
        let image = image_test_gris();
        let carte = croissance_region(&image, 40, 40, 20);
        let mut compte = 0;
        for ligne in carte.iter() {
            for &v in ligne.iter() {
                if v == 1 { compte += 1; }
            }
        }
        assert!(compte > 100);
    }

    #[test]
    fn test_multi_germes_plusieurs_regions() {
        let image = image_test_gris();
        let germes = vec![(40, 40, 10), (90, 90, 10)];
        let carte = croissance_multi_germes(&image, &germes);
        let mut trouve_1 = false;
        let mut trouve_2 = false;
        for ligne in &carte {
            for &v in ligne {
                if v == 1 { trouve_1 = true; }
                if v == 2 { trouve_2 = true; }
            }
        }
        assert!(trouve_1 && trouve_2);
    }

    #[test]
    fn test_germes_auto_non_vide() {
        let image = image_test_gris();
        let germes = germes_automatiques(&image, 32, 10);
        assert!(!germes.is_empty());
    }
}
