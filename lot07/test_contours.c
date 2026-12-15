/*
 * Tests du lot 07 (premiere livraison) : derivee_simple, norme_gradient,
 * direction_gradient, seuiller_gradient.
 * Compilation et execution : voir README.md (commande : make test).
 */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "contours.h"

static const double PI = 3.14159265358979323846;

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

/* Vrai si les n valeurs des deux tableaux sont egales a 1e-9 pres. */
static int egaux(const double *a, const double *b, int n)
{
    int i;
    for (i = 0; i < n; i++) {
        if (fabs(a[i] - b[i]) > 1e-9) {
            return 0;
        }
    }
    return 1;
}

/* ---------- derivee_simple ---------- */

static void test_derivee_marche_horizontale(void)
{
    /* 3 lignes identiques : 0 0 0 255 255 255 (largeur 6, hauteur 3). */
    const double img[18] = {
        0, 0, 0, 255, 255, 255,
        0, 0, 0, 255, 255, 255,
        0, 0, 0, 255, 255, 255
    };
    const double gx_avant[18] = {
        0, 0, 255, 0, 0, 0,
        0, 0, 255, 0, 0, 0,
        0, 0, 255, 0, 0, 0
    };
    const double gx_centree[18] = {
        0, 0, 255, 255, 0, 0,
        0, 0, 255, 255, 0, 0,
        0, 0, 255, 255, 0, 0
    };
    const double zeros[18] = {0};
    double gx[18];
    double gy[18];

    printf("  derivee_simple : marche horizontale\n");

    VERIFIER(derivee_simple(img, 6, 3, DERIVEE_AVANT, gx, gy) == LOT07_OK);
    VERIFIER(egaux(gx, gx_avant, 18));
    VERIFIER(egaux(gy, zeros, 18));

    VERIFIER(derivee_simple(img, 6, 3, DERIVEE_CENTREE, gx, gy) == LOT07_OK);
    VERIFIER(egaux(gx, gx_centree, 18));
    VERIFIER(egaux(gy, zeros, 18));
}

static void test_derivee_marche_verticale(void)
{
    /* Image 3 colonnes x 6 lignes : lignes 0-2 a 0, lignes 3-5 a 255. */
    double img[18];
    double attendu_gy[18];
    const double zeros[18] = {0};
    double gx[18];
    double gy[18];
    int x;
    int y;

    for (y = 0; y < 6; y++) {
        for (x = 0; x < 3; x++) {
            img[y * 3 + x] = (y < 3) ? 0.0 : 255.0;
            attendu_gy[y * 3 + x] = (y == 2) ? 255.0 : 0.0;
        }
    }

    printf("  derivee_simple : marche verticale\n");
    VERIFIER(derivee_simple(img, 3, 6, DERIVEE_AVANT, gx, gy) == LOT07_OK);
    VERIFIER(egaux(gx, zeros, 18));
    VERIFIER(egaux(gy, attendu_gy, 18));
}

static void test_derivee_marche_descendante(void)
{
    /* Passage de clair a fonce : la derivee est negative. */
    const double img[6] = {255, 255, 255, 0, 0, 0};
    const double attendu[6] = {0, 0, -255, 0, 0, 0};
    double gx[6];
    double gy[6];

    printf("  derivee_simple : signe de la derivee\n");
    VERIFIER(derivee_simple(img, 6, 1, DERIVEE_AVANT, gx, gy) == LOT07_OK);
    VERIFIER(egaux(gx, attendu, 6));
}

static void test_derivee_calcul_main(void)
{
    /* Cas calcule a la main, derivee centree, bords repliques :
     *   1 2 3
     *   4 5 6
     *   7 8 9
     * Gx : chaque ligne vaut [1 2 1].  Gy : lignes [3 3 3], [6 6 6], [3 3 3]. */
    const double img[9] = {1, 2, 3, 4, 5, 6, 7, 8, 9};
    const double attendu_gx[9] = {1, 2, 1, 1, 2, 1, 1, 2, 1};
    const double attendu_gy[9] = {3, 3, 3, 6, 6, 6, 3, 3, 3};
    double gx[9];
    double gy[9];

    printf("  derivee_simple : cas calcule a la main (3x3)\n");
    VERIFIER(derivee_simple(img, 3, 3, DERIVEE_CENTREE, gx, gy) == LOT07_OK);
    VERIFIER(egaux(gx, attendu_gx, 9));
    VERIFIER(egaux(gy, attendu_gy, 9));
}

static void test_derivee_cas_limites(void)
{
    double constante[20];
    double zeros[20] = {0};
    double gx[20];
    double gy[20];
    double un_pixel = 7.0;
    double copie[9];
    const double img[9] = {1, 2, 3, 4, 5, 6, 7, 8, 9};
    double sx[9];
    double sy[9];
    int i;

    printf("  derivee_simple : cas limites\n");

    /* Image constante : aucun contour. */
    for (i = 0; i < 20; i++) {
        constante[i] = 42.0;
    }
    VERIFIER(derivee_simple(constante, 5, 4, DERIVEE_AVANT, gx, gy) == LOT07_OK);
    VERIFIER(egaux(gx, zeros, 20) && egaux(gy, zeros, 20));
    VERIFIER(derivee_simple(constante, 5, 4, DERIVEE_CENTREE, gx, gy) == LOT07_OK);
    VERIFIER(egaux(gx, zeros, 20) && egaux(gy, zeros, 20));

    /* Image d'un seul pixel. */
    VERIFIER(derivee_simple(&un_pixel, 1, 1, DERIVEE_CENTREE, gx, gy) == LOT07_OK);
    VERIFIER(gx[0] == 0.0 && gy[0] == 0.0);

    /* L'image d'entree n'est pas modifiee. */
    memcpy(copie, img, sizeof(copie));
    VERIFIER(derivee_simple(img, 3, 3, DERIVEE_CENTREE, sx, sy) == LOT07_OK);
    VERIFIER(memcmp(copie, img, sizeof(copie)) == 0);
}

static void test_derivee_erreurs(void)
{
    double img[4] = {0, 1, 2, 3};
    double gx[4];
    double gy[4];

    printf("  derivee_simple : erreurs\n");
    VERIFIER(derivee_simple(NULL, 2, 2, DERIVEE_AVANT, gx, gy) == LOT07_ERR_NULL);
    VERIFIER(derivee_simple(img, 2, 2, DERIVEE_AVANT, NULL, gy) == LOT07_ERR_NULL);
    VERIFIER(derivee_simple(img, 2, 2, DERIVEE_AVANT, gx, NULL) == LOT07_ERR_NULL);
    VERIFIER(derivee_simple(img, 0, 2, DERIVEE_AVANT, gx, gy) == LOT07_ERR_DIM);
    VERIFIER(derivee_simple(img, 2, -1, DERIVEE_AVANT, gx, gy) == LOT07_ERR_DIM);
    VERIFIER(derivee_simple(img, 2, 2, (ModeDerivee)7, gx, gy) == LOT07_ERR_PARAM);
    VERIFIER(derivee_simple(img, 2, 2, DERIVEE_AVANT, img, gy) == LOT07_ERR_PARAM);
    VERIFIER(derivee_simple(img, 2, 2, DERIVEE_AVANT, gx, gx) == LOT07_ERR_PARAM);
}

/* ---------- norme_gradient ---------- */

static void test_norme(void)
{
    const double gx[4] = {3, -3, 0, 6};
    const double gy[4] = {4, -4, 0, 8};
    const double attendu_euclid[4] = {5, 5, 0, 10};
    const double attendu_l1[4] = {7, 7, 0, 14};
    double norme[4];

    printf("  norme_gradient\n");

    VERIFIER(norme_gradient(gx, gy, 4, 1, NORME_EUCLIDIENNE, norme) == LOT07_OK);
    VERIFIER(egaux(norme, attendu_euclid, 4));

    VERIFIER(norme_gradient(gx, gy, 4, 1, NORME_L1, norme) == LOT07_OK);
    VERIFIER(egaux(norme, attendu_l1, 4));

    /* Erreurs. */
    VERIFIER(norme_gradient(NULL, gy, 4, 1, NORME_L1, norme) == LOT07_ERR_NULL);
    VERIFIER(norme_gradient(gx, NULL, 4, 1, NORME_L1, norme) == LOT07_ERR_NULL);
    VERIFIER(norme_gradient(gx, gy, 4, 1, NORME_L1, NULL) == LOT07_ERR_NULL);
    VERIFIER(norme_gradient(gx, gy, 0, 1, NORME_L1, norme) == LOT07_ERR_DIM);
    VERIFIER(norme_gradient(gx, gy, 4, 0, NORME_L1, norme) == LOT07_ERR_DIM);
    VERIFIER(norme_gradient(gx, gy, 4, 1, (ModeNorme)9, norme) == LOT07_ERR_PARAM);
}

/* ---------- direction_gradient ---------- */

static void test_direction(void)
{
    const double gx[6] = {1, 0, -1, 0, 1, 0};
    const double gy[6] = {0, 1, 0, -1, 1, 0};
    const double attendu[6] = {0.0, PI / 2, PI, -PI / 2, PI / 4, 0.0};
    double theta[6];

    printf("  direction_gradient\n");

    VERIFIER(direction_gradient(gx, gy, 6, 1, theta) == LOT07_OK);
    VERIFIER(egaux(theta, attendu, 6));

    /* Erreurs. */
    VERIFIER(direction_gradient(NULL, gy, 6, 1, theta) == LOT07_ERR_NULL);
    VERIFIER(direction_gradient(gx, NULL, 6, 1, theta) == LOT07_ERR_NULL);
    VERIFIER(direction_gradient(gx, gy, 6, 1, NULL) == LOT07_ERR_NULL);
    VERIFIER(direction_gradient(gx, gy, -2, 1, theta) == LOT07_ERR_DIM);
}

/* ---------- seuiller_gradient ---------- */

static void test_seuillage(void)
{
    const double norme[7] = {0, 10, 24.9, 25, 25.1, 60, 255};
    const uint8_t attendu_25[7] = {0, 0, 0, 1, 1, 1, 1};
    const uint8_t attendu_0[7] = {1, 1, 1, 1, 1, 1, 1};
    const uint8_t attendu_grand[7] = {0, 0, 0, 0, 0, 0, 0};
    uint8_t contours[7];

    printf("  seuiller_gradient\n");

    VERIFIER(seuiller_gradient(norme, 7, 1, 25.0, contours) == LOT07_OK);
    VERIFIER(memcmp(contours, attendu_25, 7) == 0);

    VERIFIER(seuiller_gradient(norme, 7, 1, 0.0, contours) == LOT07_OK);
    VERIFIER(memcmp(contours, attendu_0, 7) == 0);

    VERIFIER(seuiller_gradient(norme, 7, 1, 1000.0, contours) == LOT07_OK);
    VERIFIER(memcmp(contours, attendu_grand, 7) == 0);

    /* Erreurs. */
    VERIFIER(seuiller_gradient(NULL, 7, 1, 25.0, contours) == LOT07_ERR_NULL);
    VERIFIER(seuiller_gradient(norme, 7, 1, 25.0, NULL) == LOT07_ERR_NULL);
    VERIFIER(seuiller_gradient(norme, 0, 1, 25.0, contours) == LOT07_ERR_DIM);
    VERIFIER(seuiller_gradient(norme, 7, 1, -1.0, contours) == LOT07_ERR_PARAM);
    VERIFIER(seuiller_gradient(norme, 7, 1, NAN, contours) == LOT07_ERR_PARAM);
}

/* ---------- chaine complete ---------- */

static void test_chaine_complete(void)
{
    /* Marche verticale : le contour doit etre uniquement dans la colonne 2. */
    const double img[18] = {
        0, 0, 0, 255, 255, 255,
        0, 0, 0, 255, 255, 255,
        0, 0, 0, 255, 255, 255
    };
    const uint8_t attendu[18] = {
        0, 0, 1, 0, 0, 0,
        0, 0, 1, 0, 0, 0,
        0, 0, 1, 0, 0, 0
    };
    double gx[18];
    double gy[18];
    double norme[18];
    uint8_t contours[18];

    printf("  chaine complete : derivee -> norme -> seuil\n");
    VERIFIER(derivee_simple(img, 6, 3, DERIVEE_AVANT, gx, gy) == LOT07_OK);
    VERIFIER(norme_gradient(gx, gy, 6, 3, NORME_EUCLIDIENNE, norme) == LOT07_OK);
    VERIFIER(seuiller_gradient(norme, 6, 3, 25.0, contours) == LOT07_OK);
    VERIFIER(memcmp(contours, attendu, 18) == 0);
}

int main(void)
{
    printf("Tests du lot 07\n");

    test_derivee_marche_horizontale();
    test_derivee_marche_verticale();
    test_derivee_marche_descendante();
    test_derivee_calcul_main();
    test_derivee_cas_limites();
    test_derivee_erreurs();
    test_norme();
    test_direction();
    test_seuillage();
    test_chaine_complete();

    printf("\n%d verifications, %d echec(s)\n", nb_tests, nb_echecs);
    if (nb_echecs == 0) {
        printf("TOUT PASSE\n");
        return 0;
    }
    return 1;
}
