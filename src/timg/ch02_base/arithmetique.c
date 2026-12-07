/* Lot 03 - Operations arithmetiques et logiques (voir arithmetique.h). */
#include <math.h>
#include "arithmetique.h"

/* Controle commun aux operations a deux images d'entree. */
static int verifier_binaire(const Image *a, const Image *b, const Image *res)
{
    int r = image_compatibles(a, b);
    if (r != OK) return r;
    return image_compatibles(a, res);
}

/* ET bit a bit : res = a & b. */
int et_logique(const Image *a, const Image *b, Image *res)
{
    int r = verifier_binaire(a, b, res);
    if (r != OK) return r;
    size_t n = image_nb_valeurs(a);
    for (size_t k = 0; k < n; k++) res->data[k] = a->data[k] & b->data[k];
    return OK;
}

/* OU bit a bit : res = a | b. */
int ou_logique(const Image *a, const Image *b, Image *res)
{
    int r = verifier_binaire(a, b, res);
    if (r != OK) return r;
    size_t n = image_nb_valeurs(a);
    for (size_t k = 0; k < n; k++) res->data[k] = a->data[k] | b->data[k];
    return OK;
}

/* OU exclusif bit a bit : res = a ^ b. */
int xor_logique(const Image *a, const Image *b, Image *res)
{
    int r = verifier_binaire(a, b, res);
    if (r != OK) return r;
    size_t n = image_nb_valeurs(a);
    for (size_t k = 0; k < n; k++) res->data[k] = a->data[k] ^ b->data[k];
    return OK;
}

/* NON bit a bit : res = ~a, soit 255 - a pour du 8 bits. */
int non_logique(const Image *a, Image *res)
{
    int r = image_compatibles(a, res);
    if (r != OK) return r;
    size_t n = image_nb_valeurs(a);
    for (size_t k = 0; k < n; k++) res->data[k] = (unsigned char)(255 - a->data[k]);
    return OK;
}

/* Addition saturee : res = min(a + b, 255). */
int addition(const Image *a, const Image *b, Image *res)
{
    int r = verifier_binaire(a, b, res);
    if (r != OK) return r;
    size_t n = image_nb_valeurs(a);
    for (size_t k = 0; k < n; k++) {
        int s = a->data[k] + b->data[k];
        res->data[k] = (unsigned char)(s > 255 ? 255 : s);
    }
    return OK;
}

/* Soustraction saturee : res = max(a - b, 0). */
int soustraction(const Image *a, const Image *b, Image *res)
{
    int r = verifier_binaire(a, b, res);
    if (r != OK) return r;
    size_t n = image_nb_valeurs(a);
    for (size_t k = 0; k < n; k++) {
        int d = a->data[k] - b->data[k];
        res->data[k] = (unsigned char)(d < 0 ? 0 : d);
    }
    return OK;
}

/* Difference absolue : res = |a - b|. */
int difference_absolue(const Image *a, const Image *b, Image *res)
{
    int r = verifier_binaire(a, b, res);
    if (r != OK) return r;
    size_t n = image_nb_valeurs(a);
    for (size_t k = 0; k < n; k++) {
        int d = a->data[k] - b->data[k];
        res->data[k] = (unsigned char)(d < 0 ? -d : d);
    }
    return OK;
}

/* Multiplication par un facteur : res = min(a * facteur, 255).
 * facteur doit etre >= 0, sinon ERR_PARAM. */
int multiplication(const Image *a, double facteur, Image *res)
{
    int r = image_compatibles(a, res);
    if (r != OK) return r;
    if (!isfinite(facteur) || facteur < 0.0) return ERR_PARAM;
    size_t n = image_nb_valeurs(a);
    for (size_t k = 0; k < n; k++) res->data[k] = image_saturer(a->data[k] * facteur);
    return OK;
}

/* Combinaison lineaire : res = saturer(alpha * a + beta * b). */
int combinaison_lineaire(const Image *a, double alpha,
                         const Image *b, double beta, Image *res)
{
    int r = verifier_binaire(a, b, res);
    if (r != OK) return r;
    if (!isfinite(alpha) || !isfinite(beta)) return ERR_PARAM;
    size_t n = image_nb_valeurs(a);
    for (size_t k = 0; k < n; k++)
        res->data[k] = image_saturer(alpha * a->data[k] + beta * b->data[k]);
    return OK;
}
