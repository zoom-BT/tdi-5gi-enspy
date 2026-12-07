/* Lot 03 - Operations arithmetiques et logiques (cours 02-Traitement de base, p. 25-30).
 *
 * Conventions communes :
 *   a, b : images d'entree, jamais modifiees, de memes dimensions ;
 *   res  : image de sortie, deja allouee (image_creer) aux memes dimensions ;
 *          res peut etre a ou b (calcul en place autorise).
 * Retour : OK, ERR_NULL (image absente), ERR_DIMENSIONS (tailles ou canaux
 *          differents) ou ERR_PARAM (image ou parametre invalide). */
#ifndef ARITHMETIQUE_H
#define ARITHMETIQUE_H

#include "image.h"

/* ---- Operations logiques, bit a bit ---- */

/* ET : res = a & b. */
int et_logique(const Image *a, const Image *b, Image *res);
/* OU : res = a | b. */
int ou_logique(const Image *a, const Image *b, Image *res);
/* OU exclusif : res = a ^ b. */
int xor_logique(const Image *a, const Image *b, Image *res);
/* NON : res = 255 - a. */
int non_logique(const Image *a, Image *res);

/* ---- Operations arithmetiques, resultat sature dans [0,255] ---- */

/* Addition (p. 27) : res = min(a + b, 255). */
int addition(const Image *a, const Image *b, Image *res);
/* Soustraction (p. 28) : res = max(a - b, 0). */
int soustraction(const Image *a, const Image *b, Image *res);
/* Difference absolue (detection de mouvement) : res = |a - b|. */
int difference_absolue(const Image *a, const Image *b, Image *res);
/* Multiplication par un facteur (p. 29) : res = min(a * facteur, 255).
 * facteur : reel fini >= 0, sinon ERR_PARAM. */
int multiplication(const Image *a, double facteur, Image *res);
/* Combinaison lineaire (p. 30) : res = alpha * a + beta * b, arrondi et sature.
 * alpha, beta : reels finis (negatifs admis), sinon ERR_PARAM.
 * Melange classique : beta = 1 - alpha. */
int combinaison_lineaire(const Image *a, double alpha,
                         const Image *b, double beta, Image *res);

#endif
