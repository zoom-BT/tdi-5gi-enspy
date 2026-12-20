/* Structure Image et outils communs aux modules ecrits en C (voir image.h). */
#include <stdlib.h>
#include "image.h"

int image_creer(Image *img, int largeur, int hauteur, int canaux)
{
    if (img == NULL) return ERR_NULL;
    img->largeur = 0; img->hauteur = 0; img->canaux = 0; img->data = NULL;
    if (largeur <= 0 || hauteur <= 0 || (canaux != 1 && canaux != 3))
        return ERR_PARAM;
    img->data = (unsigned char *)calloc((size_t)largeur * (size_t)hauteur, (size_t)canaux);
    if (img->data == NULL) return ERR_MEMOIRE;
    img->largeur = largeur; img->hauteur = hauteur; img->canaux = canaux;
    return OK;
}

void image_liberer(Image *img)
{
    if (img == NULL) return;
    free(img->data);
    img->data = NULL;
    img->largeur = img->hauteur = img->canaux = 0;
}

int image_valide(const Image *img)
{
    if (img == NULL || img->data == NULL) return ERR_NULL;
    if (img->largeur <= 0 || img->hauteur <= 0 || (img->canaux != 1 && img->canaux != 3))
        return ERR_PARAM;
    return OK;
}

int image_compatibles(const Image *a, const Image *b)
{
    int r;
    if ((r = image_valide(a)) != OK) return r;
    if ((r = image_valide(b)) != OK) return r;
    if (a->largeur != b->largeur || a->hauteur != b->hauteur || a->canaux != b->canaux)
        return ERR_DIMENSIONS;
    return OK;
}

size_t image_nb_valeurs(const Image *img)
{
    return (size_t)img->largeur * (size_t)img->hauteur * (size_t)img->canaux;
}

unsigned char image_saturer(double v)
{
    if (!(v > 0.0)) return 0;   /* couvre aussi NaN */
    if (v >= 255.0) return 255;
    return (unsigned char)(v + 0.5);
}
