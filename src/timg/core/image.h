/* Structure Image et outils communs aux modules ecrits en C. */
#ifndef IMAGE_H
#define IMAGE_H

#include <stddef.h>

/* Codes de retour communs : 0 = succes, negatif = erreur */
#define OK              0
#define ERR_NULL       -1   /* pointeur NULL */
#define ERR_DIMENSIONS -2   /* tailles/canaux incompatibles */
#define ERR_PARAM      -3   /* parametre invalide */
#define ERR_MEMOIRE    -4   /* allocation echouee */

/* Image 8 bits, pixels ranges ligne par ligne, canaux entrelaces.
 * Pixel (x, y, c) : data[(y * largeur + x) * canaux + c] */
typedef struct {
    int largeur;
    int hauteur;
    int canaux;           /* 1 = gris, 3 = couleur (R,G,B) */
    unsigned char *data;
} Image;

/* Alloue une image (pixels a 0). Renvoie OK, ERR_NULL, ERR_PARAM ou ERR_MEMOIRE. */
int image_creer(Image *img, int largeur, int hauteur, int canaux);

/* Libere les pixels d'une image creee par image_creer. */
void image_liberer(Image *img);

/* Verifie qu'une image est utilisable. Renvoie OK, ERR_NULL (pas de pixels)
 * ou ERR_PARAM (largeur/hauteur <= 0, canaux different de 1 et 3). */
int image_valide(const Image *img);

/* Verifie que a et b sont valides et de memes largeur, hauteur et canaux.
 * Renvoie OK, ERR_NULL, ERR_PARAM ou ERR_DIMENSIONS. */
int image_compatibles(const Image *a, const Image *b);

/* Nombre de valeurs stockees : largeur * hauteur * canaux. */
size_t image_nb_valeurs(const Image *img);

/* Arrondit v au plus proche et le ramene dans [0,255] (NaN donne 0). */
unsigned char image_saturer(double v);

#endif
