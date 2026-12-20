/*
 * Tests du lot 02 : histogrammes et statistiques.
 * Compilation et execution : voir README.md (commande : make test).
 */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "histogramme.h"

static int nb_tests = 0;
static int nb_echecs = 0;

#define VERIFIER(cond)                                                      \
    do {                                                                    \
        nb_tests++;                                                         \
        if (!(cond)) {                                                      \
            nb_echecs++;                                                    \
            printf("    ECHEC (ligne %d) : %s\n", __LINE__, #cond);         \
        }                                                                   \
    } while (0)

static int proche(double a, double b)
{
    return fabs(a - b) < 1e-9;
}

/* ---------- Images de test (equivalents des fixtures de tests/conftest.py) ---------- */

/* 8x8 en damier 0/255. */
static void damier(uint8_t *img)
{
    int i;
    for (i = 0; i < 64; i++) {
        img[i] = ((i / 8 + i % 8) % 2) ? 255 : 0;
    }
}

/* 16x16, degrade horizontal 0, 16, ..., 240. */
static void rampe(uint8_t *img)
{
    int i;
    for (i = 0; i < 256; i++) {
        img[i] = (uint8_t)((i % 16) * 16);
    }
}

/* Image pseudo-aleatoire reproductible (generateur congruentiel lineaire). */
static void aleatoire(uint8_t *img, int n, uint64_t graine)
{
    int i;
    for (i = 0; i < n; i++) {
        graine = graine * 6364136223846793005ULL + 1442695040888963407ULL;
        img[i] = (uint8_t)(graine >> 56);
    }
}

/* ---------- histogramme ---------- */

static void test_histogramme(void)
{
    const uint8_t img[6] = {0, 0, 1, 3, 3, 3};
    const uint8_t groupes[5] = {0, 63, 64, 200, 255};
    uint8_t r[256];
    uint8_t d[64];
    uint64_t h[256];
    uint64_t somme = 0;
    int k;
    int ok = 1;

    VERIFIER(histogramme(img, 3, 2, 256, h) == LOT02_OK);
    VERIFIER(h[0] == 2 && h[1] == 1 && h[2] == 0 && h[3] == 3);
    for (k = 0; k < 256; k++) {
        somme += h[k];
    }
    VERIFIER(somme == 6);

    /* Rampe : 16 pixels pour chaque multiple de 16 (equivalent de np.bincount). */
    rampe(r);
    histogramme(r, 16, 16, 256, h);
    for (k = 0; k < 256; k++) {
        ok &= h[k] == (k % 16 == 0 ? 16u : 0u);
    }
    VERIFIER(ok);
    damier(d);
    histogramme(d, 8, 8, 256, h);
    VERIFIER(h[0] == 32 && h[255] == 32);

    /* 4 classes : [0,63], [64,127], [128,191], [192,255]. */
    VERIFIER(histogramme(groupes, 5, 1, 4, h) == LOT02_OK);
    VERIFIER(h[0] == 2 && h[1] == 1 && h[2] == 0 && h[3] == 2);

    /* Erreurs. */
    VERIFIER(histogramme(img, 3, 2, 0, h) == LOT02_ERR_PARAM);
    VERIFIER(histogramme(img, 3, 2, 257, h) == LOT02_ERR_PARAM);
    VERIFIER(histogramme(img, 0, 2, 256, h) == LOT02_ERR_DIM);
    VERIFIER(histogramme(NULL, 3, 2, 256, h) == LOT02_ERR_NULL);
}

static void test_histogramme_rvb(void)
{
    const uint8_t img[6] = {10, 20, 30, 10, 99, 30};
    uint64_t hr[256];
    uint64_t hv[256];
    uint64_t hb[256];

    VERIFIER(histogramme_rvb(img, 2, 1, 256, hr, hv, hb) == LOT02_OK);
    VERIFIER(hr[10] == 2 && hv[20] == 1 && hv[99] == 1 && hb[30] == 2);
    VERIFIER(histogramme_rvb(img, 2, 1, 256, hr, NULL, hb) == LOT02_ERR_NULL);
}

/* ---------- normalise et cumule ---------- */

static void test_normalise_et_cumule(void)
{
    const uint8_t img[4] = {0, 0, 1, 3};
    uint8_t a[50 * 50];
    double hn[256];
    double c[256];
    double somme = 0.0;
    int k;
    int croissant = 1;

    VERIFIER(histogramme_normalise(img, 2, 2, hn) == LOT02_OK);
    VERIFIER(hn[0] == 0.5 && hn[1] == 0.25 && hn[3] == 0.25);
    aleatoire(a, 37 * 23, 1);
    histogramme_normalise(a, 37, 23, hn);
    for (k = 0; k < 256; k++) {
        somme += hn[k];
    }
    VERIFIER(proche(somme, 1.0));

    VERIFIER(histogramme_cumule(img, 2, 2, c) == LOT02_OK);
    VERIFIER(c[0] == 0.5 && c[1] == 0.75 && c[2] == 0.75 && c[3] == 1.0 && c[255] == 1.0);
    aleatoire(a, 50 * 50, 2);
    histogramme_cumule(a, 50, 50, c);
    for (k = 1; k < 256; k++) {
        croissant &= c[k - 1] <= c[k];
    }
    VERIFIER(croissant && c[255] == 1.0);

    VERIFIER(histogramme_normalise(img, 2, 0, hn) == LOT02_ERR_DIM);
    VERIFIER(histogramme_cumule(img, 2, 2, NULL) == LOT02_ERR_NULL);
}

/* ---------- egalisation globale ---------- */

static void test_egalisation(void)
{
    const uint8_t img[4] = {0, 0, 1, 3};
    const uint8_t attendu[4] = {128, 128, 191, 255};
    uint8_t s[256];
    uint8_t r[256];
    uint8_t a[200];
    uint8_t copie[200];
    int i;
    int j;
    int ok = 1;

    /* C(0) = 0.5 -> 127.5 -> 128 ; C(1) = 0.75 -> 191.25 -> 191 ; C(3) = 1 -> 255. */
    VERIFIER(egalisation(img, 2, 2, s) == LOT02_OK);
    VERIFIER(memcmp(s, attendu, 4) == 0);

    /* 16 niveaux equiprobables : la i-eme valeur devient round(255 * (i + 1) / 16). */
    rampe(r);
    egalisation(r, 16, 16, s);
    for (i = 0; i < 16; i++) {
        ok &= s[i] == (uint8_t)rint(255.0 * (i + 1) / 16.0);
    }
    VERIFIER(ok);

    /* Image constante -> blanche. */
    memset(r, 42, 9);
    egalisation(r, 3, 3, s);
    ok = 1;
    for (i = 0; i < 9; i++) {
        ok &= s[i] == 255;
    }
    VERIFIER(ok);

    /* Entree intacte et ordre des niveaux conserve. */
    aleatoire(a, 200, 3);
    memcpy(copie, a, 200);
    egalisation(a, 20, 10, s);
    VERIFIER(memcmp(a, copie, 200) == 0);
    ok = 1;
    for (i = 0; i < 200; i++) {
        for (j = 0; j < 200; j++) {
            if (a[i] < a[j]) {
                ok &= s[i] <= s[j];
            }
        }
    }
    VERIFIER(ok);

    /* En place autorise. */
    VERIFIER(egalisation(copie, 20, 10, copie) == LOT02_OK);
    VERIFIER(memcmp(copie, s, 200) == 0);
    VERIFIER(egalisation(img, 2, 2, NULL) == LOT02_ERR_NULL);
}

/* ---------- egalisation locale ---------- */

static int bornee(int v, int max)
{
    return v < 0 ? 0 : (v > max ? max : v);
}

/* Reference naive : on reconstruit l'histogramme de chaque fenetre. */
static void egalisation_locale_naive(const uint8_t *img, int l, int h, int n, uint8_t *s)
{
    int r = n / 2;
    int x;
    int y;
    int dx;
    int dy;

    for (y = 0; y < h; y++) {
        for (x = 0; x < l; x++) {
            uint8_t v = img[y * l + x];
            int rang = 0;
            for (dy = -r; dy <= r; dy++) {
                for (dx = -r; dx <= r; dx++) {
                    if (img[bornee(y + dy, h - 1) * l + bornee(x + dx, l - 1)] <= v) {
                        rang++;
                    }
                }
            }
            s[y * l + x] = (uint8_t)rint(255.0 * rang / (double)(n * n));
        }
    }
}

static void test_egalisation_locale(void)
{
    const uint8_t img[9] = {0, 1, 2, 3, 4, 5, 6, 7, 8};
    const int cas[4][4] = {{17, 9, 3, 4}, {8, 13, 7, 5}, {5, 5, 11, 6}, {1, 6, 3, 7}};
    uint8_t a[256];
    uint8_t s[256];
    uint8_t ref[256];
    int c;
    int i;
    int ok;

    VERIFIER(egalisation_locale(img, 3, 3, 3, s) == LOT02_OK);
    /* Centre : 5 pixels <= 4 sur 9 -> 141.67 -> 142. */
    VERIFIER(s[4] == 142);
    /* Coin (0,0), bords repliques : fenetre {0,0,0,0,1,1,3,3,4}, 4 pixels <= 0 -> 113. */
    VERIFIER(s[0] == 113);

    for (c = 0; c < 4; c++) {
        int l = cas[c][0];
        int h = cas[c][1];
        aleatoire(a, l * h, (uint64_t)cas[c][3]);
        egalisation_locale(a, l, h, cas[c][2], s);
        egalisation_locale_naive(a, l, h, cas[c][2], ref);
        VERIFIER(memcmp(s, ref, (size_t)(l * h)) == 0);
    }

    /* Image constante et fenetre 1x1 -> blanc. */
    memset(a, 90, 24);
    egalisation_locale(a, 6, 4, 7, s);
    ok = 1;
    for (i = 0; i < 24; i++) {
        ok &= s[i] == 255;
    }
    VERIFIER(ok);
    rampe(a);
    egalisation_locale(a, 16, 16, 1, s);
    ok = 1;
    for (i = 0; i < 256; i++) {
        ok &= s[i] == 255;
    }
    VERIFIER(ok);

    VERIFIER(egalisation_locale(img, 3, 3, 0, s) == LOT02_ERR_PARAM);
    VERIFIER(egalisation_locale(img, 3, 3, 4, s) == LOT02_ERR_PARAM);
    VERIFIER(egalisation_locale(a, 16, 16, 3, a) == LOT02_ERR_PARAM);
    VERIFIER(egalisation_locale(img, -1, 3, 3, s) == LOT02_ERR_DIM);
}

/* ---------- specification ---------- */

static void test_specification(void)
{
    const uint8_t img[4] = {0, 0, 255, 255};
    const uint8_t attendu[4] = {100, 100, 200, 200};
    double cible[256] = {0};
    double uniforme[256];
    uint64_t h[256];
    uint8_t a[64 * 64];
    uint8_t e[64 * 64];
    uint8_t s[64 * 64];
    int k;
    int ok = 1;

    cible[100] = 1.0;
    cible[200] = 1.0;
    VERIFIER(specification_histogramme(img, 2, 2, cible, s) == LOT02_OK);
    VERIFIER(memcmp(s, attendu, 4) == 0);

    /* Vers son propre histogramme : l'image ne change pas. */
    aleatoire(a, 30 * 20, 8);
    histogramme(a, 30, 20, 256, h);
    for (k = 0; k < 256; k++) {
        cible[k] = (double)h[k];
    }
    specification_histogramme(a, 30, 20, cible, s);
    VERIFIER(memcmp(s, a, 30 * 20) == 0);

    /* Vers un histogramme uniforme : ~1/16 des pixels dans chaque bloc de 16 niveaux. */
    for (k = 0; k < 256; k++) {
        uniforme[k] = 1.0;
    }
    aleatoire(a, 64 * 64, 9);
    egalisation(a, 64, 64, e);
    specification_histogramme(e, 64, 64, uniforme, s);
    histogramme(s, 64, 64, 16, h);
    for (k = 0; k < 16; k++) {
        ok &= fabs((double)h[k] - 256.0) < 64.0;
    }
    VERIFIER(ok);

    /* Cibles invalides. */
    for (k = 0; k < 256; k++) {
        cible[k] = 0.0;
    }
    VERIFIER(specification_histogramme(img, 2, 2, cible, s) == LOT02_ERR_PARAM);
    uniforme[3] = -1.0;
    VERIFIER(specification_histogramme(img, 2, 2, uniforme, s) == LOT02_ERR_PARAM);
    uniforme[3] = NAN;
    VERIFIER(specification_histogramme(img, 2, 2, uniforme, s) == LOT02_ERR_PARAM);
    uniforme[3] = INFINITY;
    VERIFIER(specification_histogramme(img, 2, 2, uniforme, s) == LOT02_ERR_PARAM);
    VERIFIER(specification_histogramme(img, 2, 2, NULL, s) == LOT02_ERR_NULL);
}

/* ---------- statistiques ---------- */

static void test_stats(void)
{
    const uint8_t img[4] = {0, 50, 100, 250};
    const uint8_t peu_contraste[3] = {100, 150, 120};
    const uint8_t noir[9] = {0};
    uint8_t d[64];
    uint8_t r[256];
    uint8_t mn;
    uint8_t mx;
    double v;

    damier(d);
    rampe(r);

    VERIFIER(luminance(img, 4, 1, &v) == LOT02_OK && proche(v, 100.0));
    VERIFIER(luminance(d, 8, 8, &v) == LOT02_OK && proche(v, 127.5));
    VERIFIER(luminance(r, 16, 16, &v) == LOT02_OK && proche(v, 120.0));

    /* Ecarts -100, -50, 0, 150 : variance 35000 / 4 = 8750. */
    VERIFIER(contraste_ecart_type(img, 4, 1, &v) == LOT02_OK && proche(v, sqrt(8750.0)));
    VERIFIER(contraste_ecart_type(d, 8, 8, &v) == LOT02_OK && proche(v, 127.5));
    VERIFIER(contraste_ecart_type(noir, 3, 3, &v) == LOT02_OK && v == 0.0);

    VERIFIER(contraste_min_max(peu_contraste, 3, 1, &v) == LOT02_OK && proche(v, 0.2));
    VERIFIER(contraste_min_max(d, 8, 8, &v) == LOT02_OK && proche(v, 1.0));
    VERIFIER(contraste_min_max(noir, 3, 3, &v) == LOT02_OK && v == 0.0);

    VERIFIER(dynamique(img, 4, 1, &mn, &mx) == LOT02_OK && mn == 0 && mx == 250);
    VERIFIER(dynamique(r, 16, 16, &mn, &mx) == LOT02_OK && mn == 0 && mx == 240);

    VERIFIER(luminance(img, 0, 1, &v) == LOT02_ERR_DIM);
    VERIFIER(contraste_ecart_type(NULL, 4, 1, &v) == LOT02_ERR_NULL);
    VERIFIER(contraste_min_max(img, 4, -2, &v) == LOT02_ERR_DIM);
    VERIFIER(dynamique(img, 4, 1, NULL, &mx) == LOT02_ERR_NULL);
}

int main(void)
{
    printf("histogramme\n");
    test_histogramme();
    printf("histogramme_rvb\n");
    test_histogramme_rvb();
    printf("histogramme_normalise, histogramme_cumule\n");
    test_normalise_et_cumule();
    printf("egalisation\n");
    test_egalisation();
    printf("egalisation_locale\n");
    test_egalisation_locale();
    printf("specification_histogramme\n");
    test_specification();
    printf("luminance, contraste_ecart_type, contraste_min_max, dynamique\n");
    test_stats();

    printf("\n%d verifications, %d echec(s)\n", nb_tests, nb_echecs);
    return nb_echecs == 0 ? 0 : 1;
}
