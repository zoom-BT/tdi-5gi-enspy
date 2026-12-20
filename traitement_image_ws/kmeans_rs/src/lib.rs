// ============================================================================
// Famille 2 : CLASSIFICATION K-MEANS
//
// K-means regroupe des points (ici des pixels) en K classes. Chaque classe
// est representee par un "centroide" qui est le point moyen de ses membres.
//
// Les 4 etapes a comprendre :
//   1) Initialisation : on choisit K centroides de depart.
//   2) Affectation    : chaque pixel va vers le centroide le plus proche
//                       au sens de la distance euclidienne.
//   3) Mise a jour    : chaque centroide devient la moyenne des pixels
//                       qui lui sont affectes.
//   4) Arret          : on repete 2 et 3 jusqu'a ce que plus aucune
//                       affectation ne change (ou jusqu'au max d'iterations).
// ============================================================================

// Import des types necessaires de la crate "image" pour lire/ecrire des pixels.
use image::{GrayImage, ImageBuffer, Luma, Rgb, RgbImage};

// ----------------------------------------------------------------------------
// 1. kmeans : version generique sur des points multi-dimensionnels.
// ----------------------------------------------------------------------------
pub fn kmeans(
    points: &[Vec<f64>],
    k: usize,
    nb_iterations_max: usize,
) -> (Vec<usize>, Vec<Vec<f64>>) {
    // On refuse explicitement le cas  k = 0.
    assert!(k > 0, "k doit etre au moins egal a 1");
    // On refuse de travailler sur un tableau de points vide.
    assert!(!points.is_empty(), "il faut au moins un point");

    // Nombre de composantes d'un point (1 pour du gris, 3 pour du RGB, etc.).
    let dimension = points[0].len();

    // ---------- Etape 1 : initialisation des centroides -------------------

    // On alloue le tableau qui contiendra les K centroides.
    let mut centroides: Vec<Vec<f64>> = Vec::with_capacity(k);

    // On choisit K points a intervalle regulier dans le tableau d'entree.
    // Ce choix est deterministe, ce qui facilite les tests et la relecture.
    for i in 0..k {
        // Indice du point qu'on prend comme centroide de la classe i.
        let indice = (i * points.len()) / k;
        // On copie ce point dans la liste des centroides.
        centroides.push(points[indice].clone());
    }

    // Tableau des affectations : affectations[i] = index de la classe du point i.
    let mut affectations: Vec<usize> = vec![0; points.len()];

    // ---------- Boucle principale -----------------------------------------
    // On repete l'affectation puis la mise a jour, au plus nb_iterations_max fois.
    for _iteration in 0..nb_iterations_max {

        // --- Etape 2 : affectation -----------------------------------------

        // Drapeau qui permet de detecter la convergence.
        let mut quelque_chose_a_change = false;

        // On parcourt chaque point avec son index.
        for (indice_point, point) in points.iter().enumerate() {
            // Plus petite distance (au carre) trouvee jusqu'ici pour ce point.
            let mut meilleure_distance = f64::MAX;
            // Index du centroide le plus proche trouve jusqu'ici.
            let mut meilleur_centroide: usize = 0;

            // On compare le point a chaque centroide.
            for (indice_centre, centre) in centroides.iter().enumerate() {
                // Distance euclidienne AU CARRE (on n'a pas besoin de sqrt).
                let mut distance: f64 = 0.0;

                // On accumule les (p[d] - c[d])^2 pour toutes les dimensions.
                for d in 0..dimension {
                    // Difference sur la composante d.
                    let diff = point[d] - centre[d];
                    // On eleve au carre et on ajoute a la distance totale.
                    distance += diff * diff;
                }

                // Si ce centroide est plus proche que le record precedent,
                // on met a jour la meilleure distance et l'index retenu.
                if distance < meilleure_distance {
                    meilleure_distance = distance;
                    meilleur_centroide = indice_centre;
                }
            }

            // Si l'affectation precedente du point n'etait pas la meme,
            // on la met a jour et on signale qu'il y a eu un changement.
            if affectations[indice_point] != meilleur_centroide {
                affectations[indice_point] = meilleur_centroide;
                quelque_chose_a_change = true;
            }
        }

        // --- Etape 3 : mise a jour des centroides --------------------------

        // Pour chaque classe, on va cumuler la somme des coordonnees des
        // points qui lui sont affectes, puis diviser par leur nombre.
        let mut sommes: Vec<Vec<f64>> = vec![vec![0.0; dimension]; k];
        // Compteur du nombre de points par classe.
        let mut compteurs: Vec<u64> = vec![0; k];

        // On parcourt a nouveau les points pour accumuler les contributions.
        for (indice_point, point) in points.iter().enumerate() {
            // Classe actuelle de ce point.
            let classe = affectations[indice_point];
            // On ajoute chaque composante du point a la somme de sa classe.
            for d in 0..dimension {
                sommes[classe][d] += point[d];
            }
            // On incremente le nombre de points de cette classe.
            compteurs[classe] += 1;
        }

        // On recalcule chaque centroide : somme / compteur.
        for classe in 0..k {
            // Si la classe est vide, on ne divise pas par 0 : on la laisse telle quelle.
            if compteurs[classe] == 0 {
                continue;
            }
            // Sinon on divise chaque composante par le nombre de points de la classe.
            for d in 0..dimension {
                centroides[classe][d] = sommes[classe][d] / compteurs[classe] as f64;
            }
        }

        // --- Etape 4 : critere d'arret -------------------------------------
        // Si aucune affectation n'a change, l'algorithme a converge : on sort.
        if !quelque_chose_a_change {
            break;
        }
    }

    // On rend les affectations finales et les centroides finaux.
    (affectations, centroides)
}

// ----------------------------------------------------------------------------
// 2. segmenter_kmeans_gris : segmentation d'une image en niveaux de gris.
// ----------------------------------------------------------------------------
pub fn segmenter_kmeans_gris(image: &GrayImage, k: usize) -> GrayImage {
    // Dimensions de l'image.
    let (largeur, hauteur) = image.dimensions();

    // Tableau qui va contenir tous les pixels sous forme de points.
    // Chaque pixel devient un petit vecteur [valeur_gris].
    let mut points: Vec<Vec<f64>> = Vec::with_capacity((largeur * hauteur) as usize);

    // Parcours de l'image pour construire la liste des points.
    for y in 0..hauteur {
        for x in 0..largeur {
            // Valeur de gris lue au pixel courant, convertie en f64.
            let valeur = image.get_pixel(x, y).0[0] as f64;
            // On ajoute ce point (a une seule dimension) au tableau.
            points.push(vec![valeur]);
        }
    }

    // On lance k-means avec un maximum de 100 iterations.
    let (affectations, centroides) = kmeans(&points, k, 100);

    // Image resultat de meme taille que l'originale.
    let mut resultat: GrayImage = ImageBuffer::new(largeur, hauteur);

    // Indice qui parcourt le tableau d'affectations dans le meme ordre
    // que celui dans lequel on a ajoute les points.
    let mut indice: usize = 0;

    // On reconstruit l'image pixel par pixel.
    for y in 0..hauteur {
        for x in 0..largeur {
            // Classe du pixel courant.
            let classe = affectations[indice];
            // Valeur du centroide de cette classe, arrondie puis bornee a [0, 255].
            let valeur = centroides[classe][0].round().clamp(0.0, 255.0) as u8;
            // On ecrit cette valeur dans l'image resultat.
            resultat.put_pixel(x, y, Luma([valeur]));
            // On avance a la position suivante dans le tableau d'affectations.
            indice += 1;
        }
    }

    // Image segmentee.
    resultat
}

// ----------------------------------------------------------------------------
// 3. segmenter_kmeans_couleur : segmentation d'une image couleur.
// ----------------------------------------------------------------------------
pub fn segmenter_kmeans_couleur(image: &RgbImage, k: usize) -> RgbImage {
    // Dimensions de l'image.
    let (largeur, hauteur) = image.dimensions();

    // Tableau des points. Chaque pixel devient un vecteur [R, G, B].
    let mut points: Vec<Vec<f64>> = Vec::with_capacity((largeur * hauteur) as usize);

    // Construction de la liste des points en parcourant l'image.
    for y in 0..hauteur {
        for x in 0..largeur {
            // Trois composantes du pixel : p[0]=R, p[1]=G, p[2]=B.
            let p = image.get_pixel(x, y).0;
            // On stocke le pixel sous forme de vecteur a 3 dimensions en f64.
            points.push(vec![p[0] as f64, p[1] as f64, p[2] as f64]);
        }
    }

    // Classification k-means sur l'ensemble des points.
    let (affectations, centroides) = kmeans(&points, k, 100);

    // Image resultat vierge.
    let mut resultat: RgbImage = ImageBuffer::new(largeur, hauteur);

    // Indice courant dans le tableau d'affectations.
    let mut indice: usize = 0;

    // Reconstruction de l'image : chaque pixel prend la couleur de son centroide.
    for y in 0..hauteur {
        for x in 0..largeur {
            // Classe du pixel courant.
            let classe = affectations[indice];
            // Composante R du centroide, arrondie et bornee.
            let r = centroides[classe][0].round().clamp(0.0, 255.0) as u8;
            // Composante G du centroide.
            let g = centroides[classe][1].round().clamp(0.0, 255.0) as u8;
            // Composante B du centroide.
            let b = centroides[classe][2].round().clamp(0.0, 255.0) as u8;
            // On ecrit ce pixel RGB dans l'image resultat.
            resultat.put_pixel(x, y, Rgb([r, g, b]));
            // Avance a l'affectation suivante.
            indice += 1;
        }
    }

    // Image segmentee en k couleurs.
    resultat
}

// ----------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use img_common::{image_test_couleur, image_test_gris};

    #[test]
    fn test_kmeans_sur_points_simples() {
        let points = vec![
            vec![10.0], vec![12.0], vec![9.0], vec![11.0],
            vec![200.0], vec![198.0], vec![202.0], vec![201.0],
        ];
        let (affectations, centroides) = kmeans(&points, 2, 50);
        assert_eq!(affectations.len(), points.len());
        assert_eq!(centroides.len(), 2);
        let c0 = affectations[0];
        for i in 1..4 {
            assert_eq!(affectations[i], c0);
        }
        let c1 = affectations[4];
        assert_ne!(c0, c1);
        for i in 5..8 {
            assert_eq!(affectations[i], c1);
        }
    }

    #[test]
    fn test_segmenter_gris_dim() {
        let image = image_test_gris();
        let resultat = segmenter_kmeans_gris(&image, 3);
        assert_eq!(resultat.dimensions(), image.dimensions());
    }

    #[test]
    fn test_segmenter_couleur_dim() {
        let image = image_test_couleur();
        let resultat = segmenter_kmeans_couleur(&image, 4);
        assert_eq!(resultat.dimensions(), image.dimensions());
    }
}
