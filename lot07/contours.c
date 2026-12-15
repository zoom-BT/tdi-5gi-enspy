/*
 * Lot 07 - Detection de contours : gradient et laplacien (C99).
 * Voir contours.h pour les conventions.
 */
#include "contours.h"

#include <math.h>
#include <stddef.h>

/* ---------- Fonctions internes ---------- */

static int dimensions_valides(int largeur, int hauteur)
{
    return largeur > 0 && hauteur > 0;
}

/* Ramene v dans [0, max] : gestion des bords par replication. */
static int borne(int v, int max)
{
    if (v < 0) {
        return 0;
    }
    if (v > max) {
        return max;
    }
    return v;
}

/* Lit I(x, y) ; les coordonnees hors image sont ramenees au bord le plus proche. */
static double pixel(const double *img, int largeur, int hauteur, int x, int y)
{
    x = borne(x, largeur - 1);
    y = borne(y, hauteur - 1);
    return img[(size_t)y * (size_t)largeur + (size_t)x];
}

/* ---------- derivee_simple ---------- */

/*
 * Cours Contours, diapo 11 : DeltaI / Deltax = (I(x + dx) - I(x)) / dx, avec dx = 1.
 *   DERIVEE_AVANT   : Gx = I(x+1, y) - I(x, y),     Gy = I(x, y+1) - I(x, y)
 *   DERIVEE_CENTREE : Gx = I(x+1, y) - I(x-1, y),   Gy = I(x, y+1) - I(x, y-1)
 */
int derivee_simple(const double *img, int largeur, int hauteur,
                   ModeDerivee mode, double *gx, double *gy)
{
    int x;
    int y;

    if (img == NULL || gx == NULL || gy == NULL) {
        return LOT07_ERR_NULL;
    }
    if (!dimensions_valides(largeur, hauteur)) {
        return LOT07_ERR_DIM;
    }
    if (mode != DERIVEE_AVANT && mode != DERIVEE_CENTREE) {
        return LOT07_ERR_PARAM;
    }
    /* Les sorties ne doivent pas ecraser l'entree ni se chevaucher. */
    if (gx == gy || gx == img || gy == img) {
        return LOT07_ERR_PARAM;
    }

    for (y = 0; y < hauteur; y++) {
        for (x = 0; x < largeur; x++) {
            size_t i = (size_t)y * (size_t)largeur + (size_t)x;

            if (mode == DERIVEE_AVANT) {
                double centre = pixel(img, largeur, hauteur, x, y);
                gx[i] = pixel(img, largeur, hauteur, x + 1, y) - centre;
                gy[i] = pixel(img, largeur, hauteur, x, y + 1) - centre;
            } else {
                gx[i] = pixel(img, largeur, hauteur, x + 1, y)
                      - pixel(img, largeur, hauteur, x - 1, y);
                gy[i] = pixel(img, largeur, hauteur, x, y + 1)
                      - pixel(img, largeur, hauteur, x, y - 1);
            }
        }
    }
    return LOT07_OK;
}

/* ---------- norme_gradient ---------- */

/* Cours Contours, diapo 16 : |G| = sqrt(Gx^2 + Gy^2), approximee par |Gx| + |Gy|. */
int norme_gradient(const double *gx, const double *gy, int largeur, int hauteur,
                   ModeNorme mode, double *norme)
{
    size_t i;
    size_t n;

    if (gx == NULL || gy == NULL || norme == NULL) {
        return LOT07_ERR_NULL;
    }
    if (!dimensions_valides(largeur, hauteur)) {
        return LOT07_ERR_DIM;
    }
    if (mode != NORME_EUCLIDIENNE && mode != NORME_L1) {
        return LOT07_ERR_PARAM;
    }

    n = (size_t)largeur * (size_t)hauteur;
    for (i = 0; i < n; i++) {
        if (mode == NORME_EUCLIDIENNE) {
            norme[i] = sqrt(gx[i] * gx[i] + gy[i] * gy[i]);
        } else {
            norme[i] = fabs(gx[i]) + fabs(gy[i]);
        }
    }
    return LOT07_OK;
}

/* ---------- direction_gradient ---------- */

/*
 * Cours Contours, diapo 16 : theta = arctan(Gy / Gx).
 * atan2 est utilise a la place de arctan(Gy / Gx) : il evite la division par 0
 * quand Gx = 0 et donne l'angle dans le bon quadrant.
 */
int direction_gradient(const double *gx, const double *gy, int largeur, int hauteur,
                       double *theta)
{
    size_t i;
    size_t n;

    if (gx == NULL || gy == NULL || theta == NULL) {
        return LOT07_ERR_NULL;
    }
    if (!dimensions_valides(largeur, hauteur)) {
        return LOT07_ERR_DIM;
    }

    n = (size_t)largeur * (size_t)hauteur;
    for (i = 0; i < n; i++) {
        if (gx[i] == 0.0 && gy[i] == 0.0) {
            theta[i] = 0.0;   /* pas de direction definie : valeur conventionnelle */
        } else {
            theta[i] = atan2(gy[i], gx[i]);
        }
    }
    return LOT07_OK;
}

/* ---------- seuiller_gradient ---------- */

/* Cours Contours, diapo 19 ; seuillage de base : Cours Segmentation, diapo 10. */
int seuiller_gradient(const double *norme, int largeur, int hauteur,
                      double seuil, uint8_t *contours)
{
    size_t i;
    size_t n;

    if (norme == NULL || contours == NULL) {
        return LOT07_ERR_NULL;
    }
    if (!dimensions_valides(largeur, hauteur)) {
        return LOT07_ERR_DIM;
    }
    if (!(seuil >= 0.0)) {   /* refuse aussi NaN */
        return LOT07_ERR_PARAM;
    }

    n = (size_t)largeur * (size_t)hauteur;
    for (i = 0; i < n; i++) {
        contours[i] = (norme[i] >= seuil) ? 1 : 0;
    }
    return LOT07_OK;
}
