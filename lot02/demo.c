/*
 * Demo du lot 02 : statistiques, egalisation globale et locale, specification.
 *
 *     make demo                    image synthetique peu contrastee
 *     make demo IMAGE=photo.pgm    image PGM 8 bits (P5 ou P2)
 *
 * Les resultats sont ecrits en PGM (P5) dans sorties/.
 */
#include <errno.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/stat.h>

#include "histogramme.h"

/* Lit un entier d'en-tete PGM en sautant les blancs et les commentaires '#'. */
static int lire_entier(FILE *f, int *v)
{
    int c = fgetc(f);
    while (c != EOF) {
        if (c == '#') {
            while (c != EOF && c != '\n') {
                c = fgetc(f);
            }
        } else if (c == ' ' || c == '\t' || c == '\n' || c == '\r') {
            c = fgetc(f);
        } else {
            break;
        }
    }
    if (c == EOF) {
        return 0;
    }
    ungetc(c, f);
    return fscanf(f, "%d", v) == 1;
}

/* Lit un PGM 8 bits (P5 binaire ou P2 texte). Renvoie NULL en cas d'erreur. */
static uint8_t *lire_pgm(const char *chemin, int *largeur, int *hauteur)
{
    FILE *f = fopen(chemin, "rb");
    char magique[3] = {0};
    int maxval;
    uint8_t *img = NULL;
    size_t n;
    size_t i;

    if (f == NULL) {
        perror(chemin);
        return NULL;
    }
    if (fread(magique, 1, 2, f) != 2 || magique[0] != 'P'
        || (magique[1] != '5' && magique[1] != '2')
        || !lire_entier(f, largeur) || !lire_entier(f, hauteur) || !lire_entier(f, &maxval)
        || *largeur <= 0 || *hauteur <= 0 || maxval <= 0 || maxval > 255) {
        fprintf(stderr, "%s : PGM 8 bits (P5 ou P2) attendu\n", chemin);
        fclose(f);
        return NULL;
    }
    n = (size_t)*largeur * (size_t)*hauteur;
    img = malloc(n);
    if (img == NULL) {
        fclose(f);
        return NULL;
    }
    if (magique[1] == '5') {
        fgetc(f); /* un seul blanc apres maxval */
        if (fread(img, 1, n, f) != n) {
            fprintf(stderr, "%s : donnees tronquees\n", chemin);
            free(img);
            img = NULL;
        }
    } else {
        for (i = 0; i < n; i++) {
            int v;
            if (fscanf(f, "%d", &v) != 1 || v < 0 || v > 255) {
                fprintf(stderr, "%s : valeur invalide\n", chemin);
                free(img);
                img = NULL;
                break;
            }
            img[i] = (uint8_t)v;
        }
    }
    fclose(f);
    return img;
}

static int ecrire_pgm(const char *chemin, const uint8_t *img, int largeur, int hauteur)
{
    FILE *f = fopen(chemin, "wb");
    size_t n = (size_t)largeur * (size_t)hauteur;
    int ok;

    if (f == NULL) {
        perror(chemin);
        return 0;
    }
    fprintf(f, "P5\n%d %d\n255\n", largeur, hauteur);
    ok = fwrite(img, 1, n, f) == n;
    fclose(f);
    return ok;
}

static void resume(const char *nom, const uint8_t *img, int largeur, int hauteur)
{
    double l;
    double et;
    double m;
    uint8_t mn;
    uint8_t mx;

    luminance(img, largeur, hauteur, &l);
    contraste_ecart_type(img, largeur, hauteur, &et);
    contraste_min_max(img, largeur, hauteur, &m);
    dynamique(img, largeur, hauteur, &mn, &mx);
    printf("%-22s luminance %7.2f  ecart-type %6.2f  Michelson %.3f  dynamique [%d, %d]\n",
           nom, l, et, m, mn, mx);
}

int main(int argc, char **argv)
{
    const char *noms[4] = {"originale", "egalisation", "egalisation_locale_7", "specification"};
    uint8_t *images[4] = {NULL, NULL, NULL, NULL};
    double cible[LOT02_NIVEAUX];
    char chemin[256];
    int largeur = 256;
    int hauteur = 192;
    size_t n;
    size_t i;
    int k;
    int code = 0;

    if (argc > 1) {
        images[0] = lire_pgm(argv[1], &largeur, &hauteur);
        if (images[0] == NULL) {
            return 1;
        }
        n = (size_t)largeur * (size_t)hauteur;
    } else {
        /* Image synthetique peu contrastee : degrade diagonal tasse dans [80, 139]. */
        n = (size_t)largeur * (size_t)hauteur;
        images[0] = malloc(n);
        if (images[0] == NULL) {
            return 1;
        }
        for (i = 0; i < n; i++) {
            size_t x = i % (size_t)largeur;
            size_t y = i / (size_t)largeur;
            images[0][i] = (uint8_t)(80 + (x + y) * 60 / (size_t)(largeur + hauteur));
        }
    }
    for (k = 1; k < 4; k++) {
        images[k] = malloc(n);
        if (images[k] == NULL) {
            code = 1;
            goto fin;
        }
    }
    /* Cible : histogramme en triangle centre sur 128. */
    for (k = 0; k < LOT02_NIVEAUX; k++) {
        cible[k] = 128.0 - fabs((double)k - 128.0);
    }
    egalisation(images[0], largeur, hauteur, images[1]);
    egalisation_locale(images[0], largeur, hauteur, 7, images[2]);
    specification_histogramme(images[0], largeur, hauteur, cible, images[3]);

    if (mkdir("sorties", 0755) != 0 && errno != EEXIST) {
        perror("sorties");
        code = 1;
        goto fin;
    }
    for (k = 0; k < 4; k++) {
        resume(noms[k], images[k], largeur, hauteur);
        snprintf(chemin, sizeof chemin, "sorties/%s.pgm", noms[k]);
        if (!ecrire_pgm(chemin, images[k], largeur, hauteur)) {
            code = 1;
        }
    }
    printf("Images ecrites dans sorties/\n");

fin:
    for (k = 0; k < 4; k++) {
        free(images[k]);
    }
    return code;
}
