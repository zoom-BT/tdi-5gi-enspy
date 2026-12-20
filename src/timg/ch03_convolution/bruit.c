/* Lot 03 - Bruit (poivre et sel, gaussien) et PSNR.
 * Le generateur pseudo-aleatoire est ecrit ici (splitmix64) : aucune
 * bibliotheque aleatoire externe, aucun etat global. */
#include <math.h>
#include <stdint.h>
#include "bruit.h"

#define DEUX_PUISSANCE_53 9007199254740992.0
#define PI 3.14159265358979323846

typedef struct {
    uint64_t etat;
    double   reserve;     /* 2e valeur gaussienne produite par Box-Muller */
    int      a_reserve;
} Gen;

static void gen_init(Gen *g, unsigned int graine)
{
    g->etat = (uint64_t)graine;
    g->a_reserve = 0;
    g->reserve = 0.0;
}

/* splitmix64 : entier de 64 bits pseudo-aleatoire. */
static uint64_t gen_suivant(Gen *g)
{
    uint64_t z = (g->etat += 0x9E3779B97F4A7C15ULL);
    z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ULL;
    z = (z ^ (z >> 27)) * 0x94D049BB133111EBULL;
    return z ^ (z >> 31);
}

/* Reel uniforme dans ]0,1[ (jamais 0, car on prend ln de cette valeur). */
static double gen_uniforme(Gen *g)
{
    return ((double)(gen_suivant(g) >> 11) + 0.5) / DEUX_PUISSANCE_53;
}

/* Reel de loi normale N(0,1) par la methode de Box-Muller. */
static double gen_normal(Gen *g)
{
    if (g->a_reserve) { g->a_reserve = 0; return g->reserve; }
    double u1 = gen_uniforme(g), u2 = gen_uniforme(g);
    double r = sqrt(-2.0 * log(u1));
    g->reserve = r * sin(2.0 * PI * u2);
    g->a_reserve = 1;
    return r * cos(2.0 * PI * u2);
}

/* Poivre et sel : chaque pixel (tous canaux ensemble) est touche avec la
 * probabilite `proportion`, puis devient 0 ou 255 (50 % / 50 %). */
int bruit_poivre_sel(const Image *a, double proportion, unsigned int graine, Image *res)
{
    int r = image_compatibles(a, res);
    if (r != OK) return r;
    if (!(proportion >= 0.0 && proportion <= 1.0)) return ERR_PARAM;

    Gen g; gen_init(&g, graine);
    size_t canaux = (size_t)a->canaux;
    size_t nb_pixels = image_nb_valeurs(a) / canaux;
    for (size_t p = 0; p < nb_pixels; p++) {
        int touche = gen_uniforme(&g) < proportion;
        unsigned char valeur = (gen_uniforme(&g) < 0.5) ? 0 : 255;
        for (size_t c = 0; c < canaux; c++) {
            size_t k = p * canaux + c;
            res->data[k] = touche ? valeur : a->data[k];
        }
    }
    return OK;
}

/* Bruit gaussien : res = saturer(a + moyenne + ecart_type * N(0,1)),
 * un tirage independant pour chaque valeur (pixel et canal). */
int bruit_gaussien(const Image *a, double moyenne, double ecart_type,
                   unsigned int graine, Image *res)
{
    int r = image_compatibles(a, res);
    if (r != OK) return r;
    if (!isfinite(moyenne) || !isfinite(ecart_type) || ecart_type < 0.0) return ERR_PARAM;

    Gen g; gen_init(&g, graine);
    size_t n = image_nb_valeurs(a);
    for (size_t k = 0; k < n; k++)
        res->data[k] = image_saturer(a->data[k] + moyenne + ecart_type * gen_normal(&g));
    return OK;
}

/* PSNR = 10 * log10(255^2 / MSE), MSE = moyenne des carres des ecarts. */
int psnr(const Image *ref, const Image *test, double *resultat)
{
    if (resultat == NULL) return ERR_NULL;
    int r = image_compatibles(ref, test);
    if (r != OK) return r;

    size_t n = image_nb_valeurs(ref);
    double somme = 0.0;
    for (size_t k = 0; k < n; k++) {
        double d = (double)ref->data[k] - (double)test->data[k];
        somme += d * d;
    }
    double mse = somme / (double)n;
    *resultat = (mse == 0.0) ? INFINITY : 10.0 * log10(255.0 * 255.0 / mse);
    return OK;
}
