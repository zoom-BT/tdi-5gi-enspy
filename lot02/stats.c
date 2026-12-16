/*
 * Lot 02 - Statistiques globales d'une image en niveaux de gris (C99).
 * Voir histogramme.h pour les conventions.
 */
#include "histogramme.h"

#include <math.h>
#include <stddef.h>

static int verifier(const uint8_t *img, int largeur, int hauteur, const void *sortie)
{
    if (img == NULL || sortie == NULL) {
        return LOT02_ERR_NULL;
    }
    if (largeur <= 0 || hauteur <= 0) {
        return LOT02_ERR_DIM;
    }
    return LOT02_OK;
}

/* Cours 02, p.3 : luminance (brillance) = moyenne de tous les pixels de l'image. */
int luminance(const uint8_t *img, int largeur, int hauteur, double *l)
{
    size_t n;
    size_t i;
    uint64_t somme = 0;
    int ret = verifier(img, largeur, hauteur, l);

    if (ret != LOT02_OK) {
        return ret;
    }
    n = (size_t)largeur * (size_t)hauteur;
    for (i = 0; i < n; i++) {
        somme += img[i];
    }
    *l = (double)somme / (double)n;
    return LOT02_OK;
}

/* Cours 02, p.4 : contraste = ecart-type des niveaux de gris (division par Nbp, comme np.std). */
int contraste_ecart_type(const uint8_t *img, int largeur, int hauteur, double *c)
{
    double moyenne;
    double variance = 0.0;
    size_t n;
    size_t i;
    int ret = verifier(img, largeur, hauteur, c);

    if (ret != LOT02_OK) {
        return ret;
    }
    luminance(img, largeur, hauteur, &moyenne);
    n = (size_t)largeur * (size_t)hauteur;
    for (i = 0; i < n; i++) {
        double d = (double)img[i] - moyenne;
        variance += d * d;
    }
    *c = sqrt(variance / (double)n);
    return LOT02_OK;
}

/*
 * Cours 02, p.4 : contraste = variation entre niveaux de gris min et max.
 * Forme retenue : Michelson (max - min) / (max + min) ; 0 pour une image noire.
 */
int contraste_min_max(const uint8_t *img, int largeur, int hauteur, double *c)
{
    uint8_t min;
    uint8_t max;
    int ret = verifier(img, largeur, hauteur, c);

    if (ret != LOT02_OK) {
        return ret;
    }
    dynamique(img, largeur, hauteur, &min, &max);
    if (min + max == 0) {
        *c = 0.0;
    } else {
        *c = (double)(max - min) / (double)(max + min);
    }
    return LOT02_OK;
}

/* Cours 02, p.2 : dynamique = [valeur_min, valeur_max]. */
int dynamique(const uint8_t *img, int largeur, int hauteur, uint8_t *min, uint8_t *max)
{
    size_t n;
    size_t i;
    uint8_t lo = 255;
    uint8_t hi = 0;

    if (min == NULL) {
        return LOT02_ERR_NULL;
    }
    {
        int ret = verifier(img, largeur, hauteur, max);
        if (ret != LOT02_OK) {
            return ret;
        }
    }
    n = (size_t)largeur * (size_t)hauteur;
    for (i = 0; i < n; i++) {
        if (img[i] < lo) {
            lo = img[i];
        }
        if (img[i] > hi) {
            hi = img[i];
        }
    }
    *min = lo;
    *max = hi;
    return LOT02_OK;
}
