/* Tests du lot 03 : bruit et PSNR. */
#include <stdio.h>
#include <math.h>
#include <string.h>
#include "bruit.h"
#include "ordre.h"

static int total = 0, echecs = 0;
#define VERIFIER(cond, nom) do { total++; \
    if (!(cond)) { echecs++; printf("  ECHEC : %s\n", nom); } \
    else printf("  ok    : %s\n", nom); } while (0)

static void remplir(Image *im, unsigned char v)
{
    memset(im->data, v, (size_t)im->largeur * im->hauteur * im->canaux);
}

int main(void)
{
    Image a, r, r2;
    image_creer(&a, 100, 100, 1); image_creer(&r, 100, 100, 1); image_creer(&r2, 100, 100, 1);
    remplir(&a, 128);
    const long N = 10000;

    printf("Poivre et sel\n");
    VERIFIER(bruit_poivre_sel(&a, 0.10, 42, &r) == OK, "appel sans erreur");
    long touches = 0, noirs = 0, blancs = 0, autres = 0;
    for (long i = 0; i < N; i++) {
        if (r.data[i] == 0) { touches++; noirs++; }
        else if (r.data[i] == 255) { touches++; blancs++; }
        else if (r.data[i] != 128) autres++;
    }
    VERIFIER(autres == 0, "pixels soit inchanges (128), soit 0, soit 255");
    VERIFIER(touches > 0.08 * N && touches < 0.12 * N, "environ 10 % de pixels touches");
    VERIFIER(noirs > 0 && blancs > 0, "poivre ET sel presents");
    VERIFIER(bruit_poivre_sel(&a, 0.0, 1, &r) == OK && memcmp(a.data, r.data, N) == 0,
             "proportion 0 : image inchangee");
    bruit_poivre_sel(&a, 1.0, 1, &r);
    long tous = 1;
    for (long i = 0; i < N; i++) if (r.data[i] != 0 && r.data[i] != 255) tous = 0;
    VERIFIER(tous, "proportion 1 : tous les pixels a 0 ou 255");
    bruit_poivre_sel(&a, 0.3, 7, &r); bruit_poivre_sel(&a, 0.3, 7, &r2);
    VERIFIER(memcmp(r.data, r2.data, N) == 0, "meme graine : meme resultat");
    bruit_poivre_sel(&a, 0.3, 8, &r2);
    VERIFIER(memcmp(r.data, r2.data, N) != 0, "graine differente : resultat different");

    printf("Bruit gaussien\n");
    Image g, gr;
    image_creer(&g, 200, 200, 1); image_creer(&gr, 200, 200, 1);
    remplir(&g, 128);
    VERIFIER(bruit_gaussien(&g, 0.0, 10.0, 42, &gr) == OK, "appel sans erreur");
    double s = 0, s2 = 0, n = 200.0 * 200.0;
    for (long i = 0; i < 40000; i++) { s += gr.data[i]; s2 += (double)gr.data[i] * gr.data[i]; }
    double moy = s / n, sigma = sqrt(s2 / n - moy * moy);
    printf("        (mesure : moyenne %.2f, ecart-type %.2f)\n", moy, sigma);
    VERIFIER(fabs(moy - 128.0) < 1.0, "moyenne proche de 128");
    VERIFIER(fabs(sigma - 10.0) < 1.0, "ecart-type proche de 10");
    bruit_gaussien(&g, 5.0, 0.0, 1, &gr);
    VERIFIER(gr.data[0] == 133 && gr.data[39999] == 133, "ecart-type 0, moyenne 5 : 128 -> 133");
    remplir(&g, 255);
    bruit_gaussien(&g, 50.0, 5.0, 1, &gr);
    long ok255 = 1;
    for (long i = 0; i < 40000; i++) if (gr.data[i] != 255) ok255 = 0;
    VERIFIER(ok255, "saturation a 255");

    printf("PSNR\n");
    double p;
    Image b; image_creer(&b, 100, 100, 1);
    VERIFIER(psnr(&a, &a, &p) == OK && isinf(p) && p > 0, "images identiques : infini");
    remplir(&b, 138);                     /* ecart 10 partout : MSE = 100 */
    VERIFIER(psnr(&a, &b, &p) == OK && fabs(p - 28.1308) < 0.01, "ecart 10 : 28.13 dB");
    printf("        (mesure : %.4f dB)\n", p);

    printf("Bruit puis filtre median, mesure par le PSNR\n");
    Image ref, bruitee, filtree; double p1, p2;
    image_creer(&ref, 60, 60, 1); image_creer(&bruitee, 60, 60, 1); image_creer(&filtree, 60, 60, 1);
    for (int y = 0; y < 60; y++) for (int x = 0; x < 60; x++) ref.data[y * 60 + x] = (unsigned char)(x * 4);
    bruit_poivre_sel(&ref, 0.05, 3, &bruitee);
    filtre_median(&bruitee, 3, &filtree);
    psnr(&ref, &bruitee, &p1); psnr(&ref, &filtree, &p2);
    printf("        (PSNR bruitee %.2f dB, apres median %.2f dB)\n", p1, p2);
    VERIFIER(p2 > p1, "le filtre median ameliore le PSNR");

    printf("Erreurs\n");
    VERIFIER(bruit_poivre_sel(&a, 1.5, 1, &r) == ERR_PARAM, "proportion > 1");
    VERIFIER(bruit_poivre_sel(&a, -0.1, 1, &r) == ERR_PARAM, "proportion < 0");
    VERIFIER(bruit_gaussien(&a, 0.0, -1.0, 1, &r) == ERR_PARAM, "ecart-type negatif");
    VERIFIER(bruit_gaussien(&a, 0.0, INFINITY, 1, &r) == ERR_PARAM, "ecart-type infini");
    VERIFIER(bruit_gaussien(&a, 0.0, 1.0, 1, &gr) == ERR_DIMENSIONS, "sortie de mauvaise taille");
    VERIFIER(psnr(&a, &g, &p) == ERR_DIMENSIONS, "psnr tailles differentes");
    VERIFIER(psnr(&a, &b, NULL) == ERR_NULL, "psnr sortie NULL");
    VERIFIER(bruit_poivre_sel(NULL, 0.1, 1, &r) == ERR_NULL, "pointeur NULL");

    image_liberer(&a); image_liberer(&r); image_liberer(&r2); image_liberer(&g);
    image_liberer(&gr); image_liberer(&b); image_liberer(&ref);
    image_liberer(&bruitee); image_liberer(&filtree);
    printf("\n%d tests, %d echec(s)\n", total, echecs);
    return echecs ? 1 : 0;
}
