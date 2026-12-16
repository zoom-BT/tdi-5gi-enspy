/*
 * Lot 02 - Chapitre 2 : histogrammes et statistiques d'une image.
 * Membre 02 - branche m02/ch02-histogramme.
 *
 * Fonctions : histogramme, histogramme_rvb, histogramme_normalise, histogramme_cumule,
 * egalisation, egalisation_locale, specification_histogramme (histogramme.c) ;
 * luminance, contraste_ecart_type, contraste_min_max, dynamique (stats.c).
 *
 * Conventions (les memes que le lot 07) :
 *  - image en niveaux de gris 8 bits : tableau de uint8_t, ligne par ligne,
 *    pixel (x, y) = img[y * largeur + x], origine en haut a gauche ;
 *  - image couleur : 3 octets R, V, B entrelaces par pixel ;
 *  - bords : replication du pixel de bord ;
 *  - erreurs : code de retour (LOT02_OK = 0, negatif sinon) ;
 *  - l'image d'entree n'est jamais modifiee ; les sorties sont allouees par l'appelant ;
 *  - les sorties image sont arrondies au plus proche (egalite vers le pair, comme
 *    np.rint) puis saturees dans [0, 255].
 */
#ifndef LOT02_HISTOGRAMME_H
#define LOT02_HISTOGRAMME_H

#include <stdint.h>

#define LOT02_NIVEAUX 256

/* Codes de retour. */
#define LOT02_OK          0
#define LOT02_ERR_NULL  (-1)   /* pointeur NULL */
#define LOT02_ERR_DIM   (-2)   /* largeur ou hauteur <= 0 */
#define LOT02_ERR_PARAM (-3)   /* parametre invalide (le commentaire de la fonction dit lequel) */

/* ---------- histogramme.c ---------- */

/*
 * histogramme : H(k) = nombre de pixels de valeur k.
 *   n_niveaux : nombre de classes, de 1 a 256. Avec 256, la classe k contient les pixels
 *               de valeur k. Avec moins, les niveaux sont regroupes par intervalles egaux :
 *               la valeur v va dans la classe v * n_niveaux / 256.
 *   h         : sortie, n_niveaux entiers.
 */
int histogramme(const uint8_t *img, int largeur, int hauteur, int n_niveaux, uint64_t *h);

/* histogramme_rvb : histogramme de chaque canal d'une image couleur (n_niveaux classes chacun). */
int histogramme_rvb(const uint8_t *img_rvb, int largeur, int hauteur, int n_niveaux,
                    uint64_t *h_r, uint64_t *h_v, uint64_t *h_b);

/* histogramme_normalise : hn(k) = H(k) / Nbp, 256 valeurs de somme 1. */
int histogramme_normalise(const uint8_t *img, int largeur, int hauteur, double *hn);

/*
 * histogramme_cumule : C(i) = somme_{j <= i} hn(j), 256 valeurs croissantes.
 * Le cumul est fait sur les effectifs entiers : C(255) vaut exactement 1.
 */
int histogramme_cumule(const uint8_t *img, int largeur, int hauteur, double *c);

/*
 * egalisation : f'(x, y) = C(f(x, y)) * 255.
 * Une image constante devient blanche (C(v) = 1). sortie peut etre le meme tableau que img.
 */
int egalisation(const uint8_t *img, int largeur, int hauteur, uint8_t *sortie);

/*
 * egalisation_locale : chaque pixel est egalise avec l'histogramme de la fenetre
 * taille x taille centree sur lui :
 *   f'(x, y) = 255 * (nombre de pixels de la fenetre <= f(x, y)) / taille^2.
 *   taille : impaire et >= 1 (7 dans la version Python), sinon LOT02_ERR_PARAM.
 *   sortie : doit etre un tableau different de img (LOT02_ERR_PARAM sinon).
 */
int egalisation_locale(const uint8_t *img, int largeur, int hauteur, int taille,
                       uint8_t *sortie);

/*
 * specification_histogramme : transforme l'image pour que son histogramme suive cible.
 *   cible : 256 poids >= 0 et finis, de somme > 0 (effectifs ou probabilites, normalises ici).
 *   Le niveau k devient le plus petit j tel que C_cible(j) >= C_src(k).
 *   sortie peut etre le meme tableau que img.
 */
int specification_histogramme(const uint8_t *img, int largeur, int hauteur,
                              const double *cible, uint8_t *sortie);

/* ---------- stats.c ---------- */

/* luminance : moyenne de tous les pixels, L = (1 / Nbp) * somme f(x, y). */
int luminance(const uint8_t *img, int largeur, int hauteur, double *l);

/* contraste_ecart_type : sqrt((1 / Nbp) * somme (f(x, y) - L)^2), ecart-type de population. */
int contraste_ecart_type(const uint8_t *img, int largeur, int hauteur, double *c);

/*
 * contraste_min_max : contraste de Michelson (max - min) / (max + min), dans [0, 1].
 * Choix documente : la forme normalisee, car max - min se lit deja avec dynamique.
 * Image entierement noire (max + min = 0) : 0.
 */
int contraste_min_max(const uint8_t *img, int largeur, int hauteur, double *c);

/* dynamique : valeurs minimale et maximale des pixels. */
int dynamique(const uint8_t *img, int largeur, int hauteur, uint8_t *min, uint8_t *max);

#endif /* LOT02_HISTOGRAMME_H */
