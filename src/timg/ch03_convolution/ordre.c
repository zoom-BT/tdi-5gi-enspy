/* Lot 03 - Filtres d'ordre (median, min, max).
 * Chaque pixel est remplace par une statistique de son voisinage
 * taille x taille. Les voisins hors image sont remplaces par le pixel le
 * plus proche du bord (replication). Chaque canal est filtre separement. */
#include <limits.h>
#include <stdlib.h>
#include "ordre.h"

typedef enum { MODE_MIN, MODE_MAX, MODE_MEDIAN } Mode;

/* Ramene une coordonnee dans [0, n-1] (replication du bord). */
static int borner(int v, int n)
{
    if (v < 0) return 0;
    if (v >= n) return n - 1;
    return v;
}

/* Tri par insertion d'un petit tableau (ecrit a la main, sans qsort). */
static void trier(unsigned char *t, int n)
{
    for (int i = 1; i < n; i++) {
        unsigned char cle = t[i];
        int j = i - 1;
        while (j >= 0 && t[j] > cle) { t[j + 1] = t[j]; j--; }
        t[j + 1] = cle;
    }
}

/* Position dans data du canal c du pixel (x, y). */
static size_t position(const Image *i, int x, int y, int c)
{
    return ((size_t)y * (size_t)i->largeur + (size_t)x) * (size_t)i->canaux + (size_t)c;
}

/* Parcours commun aux trois filtres ; mode choisit la statistique. */
static int filtre_ordre(const Image *a, int taille, Image *res, Mode mode)
{
    int ret = image_compatibles(a, res);
    if (ret != OK) return ret;
    if (taille < 1 || taille % 2 == 0) return ERR_PARAM;
    if (taille > INT_MAX / taille) return ERR_PARAM;   /* taille * taille deborderait */
    if (res->data == a->data) return ERR_PARAM;   /* le calcul en place fausserait les voisins */

    int n = taille * taille, r = taille / 2;
    unsigned char *voisins = (unsigned char *)malloc((size_t)n);
    if (voisins == NULL) return ERR_MEMOIRE;

    for (int y = 0; y < a->hauteur; y++)
        for (int x = 0; x < a->largeur; x++)
            for (int c = 0; c < a->canaux; c++) {
                int k = 0;
                for (int dy = -r; dy <= r; dy++)
                    for (int dx = -r; dx <= r; dx++) {
                        int yy = borner(y + dy, a->hauteur);
                        int xx = borner(x + dx, a->largeur);
                        voisins[k++] = a->data[position(a, xx, yy, c)];
                    }
                unsigned char v;
                if (mode == MODE_MEDIAN) {
                    trier(voisins, n);
                    v = voisins[n / 2];          /* n impair : valeur du milieu */
                } else {
                    v = voisins[0];
                    for (int i = 1; i < n; i++) {
                        if (mode == MODE_MIN && voisins[i] < v) v = voisins[i];
                        if (mode == MODE_MAX && voisins[i] > v) v = voisins[i];
                    }
                }
                res->data[position(a, x, y, c)] = v;
            }
    free(voisins);
    return OK;
}

/* Mediane du voisinage taille x taille. */
int filtre_median(const Image *a, int taille, Image *res) { return filtre_ordre(a, taille, res, MODE_MEDIAN); }
/* Minimum du voisinage (erosion en niveaux de gris). */
int filtre_min(const Image *a, int taille, Image *res)    { return filtre_ordre(a, taille, res, MODE_MIN); }
/* Maximum du voisinage (dilatation en niveaux de gris). */
int filtre_max(const Image *a, int taille, Image *res)    { return filtre_ordre(a, taille, res, MODE_MAX); }
