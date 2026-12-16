/*
 * Lot 02 - Histogrammes et transformations d'histogramme (C99).
 * Voir histogramme.h pour les conventions.
 */
#include "histogramme.h"

#include <math.h>
#include <stddef.h>

/* ---------- Fonctions internes ---------- */

static int dimensions_valides(int largeur, int hauteur)
{
    return largeur > 0 && hauteur > 0;
}

/* Arrondi au plus proche, egalite vers le pair (rint), puis saturation dans [0, 255]. */
static uint8_t vers_u8(double v)
{
    v = rint(v);
    if (v < 0.0) {
        return 0;
    }
    if (v > 255.0) {
        return 255;
    }
    return (uint8_t)v;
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

static size_t nb_pixels(int largeur, int hauteur)
{
    return (size_t)largeur * (size_t)hauteur;
}

/* Applique une table de correspondance de 256 entrees ; sortie peut valoir img. */
static void appliquer_lut(const uint8_t *img, size_t n, const uint8_t *lut, uint8_t *sortie)
{
    size_t i;
    for (i = 0; i < n; i++) {
        sortie[i] = lut[img[i]];
    }
}

/* ---------- histogramme ---------- */

/* Cours 02, p.1 : H(k) = nombre de pixels de l'image ayant la valeur k. */
int histogramme(const uint8_t *img, int largeur, int hauteur, int n_niveaux, uint64_t *h)
{
    size_t i;
    size_t n;
    int k;

    if (img == NULL || h == NULL) {
        return LOT02_ERR_NULL;
    }
    if (!dimensions_valides(largeur, hauteur)) {
        return LOT02_ERR_DIM;
    }
    if (n_niveaux < 1 || n_niveaux > LOT02_NIVEAUX) {
        return LOT02_ERR_PARAM;
    }
    for (k = 0; k < n_niveaux; k++) {
        h[k] = 0;
    }
    n = nb_pixels(largeur, hauteur);
    for (i = 0; i < n; i++) {
        h[img[i] * n_niveaux / LOT02_NIVEAUX]++;
    }
    return LOT02_OK;
}

int histogramme_rvb(const uint8_t *img_rvb, int largeur, int hauteur, int n_niveaux,
                    uint64_t *h_r, uint64_t *h_v, uint64_t *h_b)
{
    uint64_t *canaux[3];
    size_t i;
    size_t n;
    int c;
    int k;

    if (img_rvb == NULL || h_r == NULL || h_v == NULL || h_b == NULL) {
        return LOT02_ERR_NULL;
    }
    if (!dimensions_valides(largeur, hauteur)) {
        return LOT02_ERR_DIM;
    }
    if (n_niveaux < 1 || n_niveaux > LOT02_NIVEAUX) {
        return LOT02_ERR_PARAM;
    }
    canaux[0] = h_r;
    canaux[1] = h_v;
    canaux[2] = h_b;
    for (c = 0; c < 3; c++) {
        for (k = 0; k < n_niveaux; k++) {
            canaux[c][k] = 0;
        }
    }
    n = nb_pixels(largeur, hauteur);
    for (i = 0; i < n; i++) {
        for (c = 0; c < 3; c++) {
            canaux[c][img_rvb[3 * i + (size_t)c] * n_niveaux / LOT02_NIVEAUX]++;
        }
    }
    return LOT02_OK;
}

/* ---------- histogramme normalise et cumule ---------- */

/* Cours 02, p.20, etape 2 : hn(k) = H(k) / Nbp. */
int histogramme_normalise(const uint8_t *img, int largeur, int hauteur, double *hn)
{
    uint64_t h[LOT02_NIVEAUX];
    double nbp;
    int k;
    int ret;

    if (hn == NULL) {
        return LOT02_ERR_NULL;
    }
    ret = histogramme(img, largeur, hauteur, LOT02_NIVEAUX, h);
    if (ret != LOT02_OK) {
        return ret;
    }
    nbp = (double)nb_pixels(largeur, hauteur);
    for (k = 0; k < LOT02_NIVEAUX; k++) {
        hn[k] = (double)h[k] / nbp;
    }
    return LOT02_OK;
}

/* Cours 02, p.20, etape 3 : C(i) = somme_{j <= i} hn(j), calcule sur les effectifs entiers. */
int histogramme_cumule(const uint8_t *img, int largeur, int hauteur, double *c)
{
    uint64_t h[LOT02_NIVEAUX];
    uint64_t cumul = 0;
    double nbp;
    int k;
    int ret;

    if (c == NULL) {
        return LOT02_ERR_NULL;
    }
    ret = histogramme(img, largeur, hauteur, LOT02_NIVEAUX, h);
    if (ret != LOT02_OK) {
        return ret;
    }
    nbp = (double)nb_pixels(largeur, hauteur);
    for (k = 0; k < LOT02_NIVEAUX; k++) {
        cumul += h[k];
        c[k] = (double)cumul / nbp;
    }
    return LOT02_OK;
}

/* ---------- egalisation globale ---------- */

/* Cours 02, p.20, etape 4 : f'(x, y) = C(f(x, y)) * 255. */
int egalisation(const uint8_t *img, int largeur, int hauteur, uint8_t *sortie)
{
    double c[LOT02_NIVEAUX];
    uint8_t lut[LOT02_NIVEAUX];
    int k;
    int ret;

    if (sortie == NULL) {
        return LOT02_ERR_NULL;
    }
    ret = histogramme_cumule(img, largeur, hauteur, c);
    if (ret != LOT02_OK) {
        return ret;
    }
    for (k = 0; k < LOT02_NIVEAUX; k++) {
        lut[k] = vers_u8(c[k] * 255.0);
    }
    appliquer_lut(img, nb_pixels(largeur, hauteur), lut, sortie);
    return LOT02_OK;
}

/* ---------- egalisation locale ---------- */

/*
 * Cours 02, p.23 : egalisation locale sur une fenetre (7x7 dans le cours) autour de chaque pixel.
 * Pour chaque ligne, l'histogramme de la fenetre glisse de gauche a droite :
 * on retire la colonne qui sort et on ajoute celle qui entre (O(taille) par pixel
 * au lieu de O(taille^2)). Les coordonnees hors image sont ramenees au bord.
 */
int egalisation_locale(const uint8_t *img, int largeur, int hauteur, int taille,
                       uint8_t *sortie)
{
    uint32_t hist[LOT02_NIVEAUX];
    double surface;
    int r;
    int x;
    int y;
    int dx;
    int dy;
    int k;

    if (img == NULL || sortie == NULL) {
        return LOT02_ERR_NULL;
    }
    if (!dimensions_valides(largeur, hauteur)) {
        return LOT02_ERR_DIM;
    }
    if (taille < 1 || taille % 2 == 0 || img == sortie) {
        return LOT02_ERR_PARAM;
    }
    r = taille / 2;
    surface = (double)taille * (double)taille;

#define PX(xx, yy) img[(size_t)borne((yy), hauteur - 1) * (size_t)largeur \
                       + (size_t)borne((xx), largeur - 1)]

    for (y = 0; y < hauteur; y++) {
        /* Histogramme de la fenetre centree en (0, y). */
        for (k = 0; k < LOT02_NIVEAUX; k++) {
            hist[k] = 0;
        }
        for (dy = -r; dy <= r; dy++) {
            for (dx = -r; dx <= r; dx++) {
                hist[PX(dx, y + dy)]++;
            }
        }
        for (x = 0; x < largeur; x++) {
            int v = PX(x, y);
            uint32_t rang = 0;

            for (k = 0; k <= v; k++) {
                rang += hist[k];
            }
            sortie[(size_t)y * (size_t)largeur + (size_t)x] =
                vers_u8(255.0 * (double)rang / surface);
            /* Glissement vers la fenetre centree en (x + 1, y). */
            for (dy = -r; dy <= r; dy++) {
                hist[PX(x - r, y + dy)]--;
                hist[PX(x + r + 1, y + dy)]++;
            }
        }
    }
#undef PX
    return LOT02_OK;
}

/* ---------- specification d'histogramme ---------- */

/*
 * Specification : k -> plus petit j tel que C_cible(j) >= C_src(k).
 * Pas de formule dans le cours (simple mention p.15) : methode de Gonzalez et Woods.
 */
int specification_histogramme(const uint8_t *img, int largeur, int hauteur,
                              const double *cible, uint8_t *sortie)
{
    /* Tolerance pour comparer deux cumuls calcules differemment. */
    const double eps = 1e-12;
    double c_src[LOT02_NIVEAUX];
    double c_cible[LOT02_NIVEAUX];
    uint8_t lut[LOT02_NIVEAUX];
    double total = 0.0;
    double cumul = 0.0;
    int j = 0;
    int k;
    int ret;

    if (cible == NULL || sortie == NULL) {
        return LOT02_ERR_NULL;
    }
    for (k = 0; k < LOT02_NIVEAUX; k++) {
        /* !(x >= 0) rejette aussi NaN. */
        if (!(cible[k] >= 0.0) || isinf(cible[k])) {
            return LOT02_ERR_PARAM;
        }
        total += cible[k];
    }
    if (!(total > 0.0)) {
        return LOT02_ERR_PARAM;
    }
    ret = histogramme_cumule(img, largeur, hauteur, c_src);
    if (ret != LOT02_OK) {
        return ret;
    }
    for (k = 0; k < LOT02_NIVEAUX; k++) {
        cumul += cible[k];
        c_cible[k] = cumul / total;
    }
    c_cible[LOT02_NIVEAUX - 1] = 1.0; /* evite qu'un arrondi laisse le cumul sous 1 */

    for (k = 0; k < LOT02_NIVEAUX; k++) {
        /* C_src est croissant : la recherche de j reprend la ou elle s'est arretee. */
        while (c_cible[j] + eps < c_src[k]) {
            j++;
        }
        lut[k] = (uint8_t)j;
    }
    appliquer_lut(img, nb_pixels(largeur, hauteur), lut, sortie);
    return LOT02_OK;
}
