/* Lot 03 - Filtres d'ordre (cours 03-Convolution, p. 21-24).
 *
 * Chaque pixel est remplace par une statistique de son voisinage
 * taille x taille, canal par canal. Bords : replication du pixel le plus proche.
 *
 * Parametres communs :
 *   a      : image d'entree, jamais modifiee ;
 *   taille : cote de la fenetre, impair et >= 1 (3 = voisinage 3x3, dit V8) ;
 *   res    : image de sortie deja allouee, memes dimensions que a,
 *            obligatoirement differente de a (pas de calcul en place).
 * Retour : OK, ERR_NULL, ERR_DIMENSIONS, ERR_PARAM (taille invalide ou trop
 *          grande, calcul en place) ou ERR_MEMOIRE. */
#ifndef ORDRE_H
#define ORDRE_H

#include "image.h"

/* Mediane du voisinage : elimine le bruit poivre et sel. */
int filtre_median(const Image *a, int taille, Image *res);
/* Minimum du voisinage : etend les zones sombres. */
int filtre_min(const Image *a, int taille, Image *res);
/* Maximum du voisinage : etend les zones claires. */
int filtre_max(const Image *a, int taille, Image *res);

#endif
