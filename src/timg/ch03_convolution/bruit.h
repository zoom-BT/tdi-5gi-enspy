/* Lot 03 - Bruit et mesure de qualite (cours 03-Convolution, p. 23-24).
 *
 * Parametres communs aux deux bruits :
 *   a      : image d'entree ;
 *   graine : fixe la suite pseudo-aleatoire (meme graine = meme resultat) ;
 *   res    : image de sortie deja allouee, memes dimensions que a.
 * Retour : OK, ERR_NULL, ERR_DIMENSIONS ou ERR_PARAM. */
#ifndef BRUIT_H
#define BRUIT_H

#include "image.h"

/* Bruit poivre et sel : chaque pixel (tous canaux ensemble) est remplace, avec
 * la probabilite `proportion` (dans [0,1]), par 0 ou 255 a chances egales. */
int bruit_poivre_sel(const Image *a, double proportion, unsigned int graine, Image *res);

/* Bruit gaussien additif : res = a + N(moyenne, ecart_type), arrondi et sature.
 * moyenne : reel fini (0 en general) ; ecart_type : reel fini >= 0. */
int bruit_gaussien(const Image *a, double moyenne, double ecart_type,
                   unsigned int graine, Image *res);

/* PSNR en dB entre deux images : 10 * log10(255^2 / MSE), ou MSE est la moyenne
 * des carres des ecarts. Ecrit dans *resultat ; INFINITY si images identiques. */
int psnr(const Image *ref, const Image *test, double *resultat);

#endif
