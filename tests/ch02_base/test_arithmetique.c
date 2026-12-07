/* Tests du lot 03 : operations arithmetiques et logiques. */
#include <stdio.h>
#include <math.h>
#include "arithmetique.h"

static int total = 0, echecs = 0;

#define VERIFIER(cond, nom) do { total++; \
    if (!(cond)) { echecs++; printf("  ECHEC : %s\n", nom); } \
    else printf("  ok    : %s\n", nom); } while (0)

/* Cree une image grise 3x1 a partir de 3 valeurs. */
static Image gris3(unsigned char x, unsigned char y, unsigned char z)
{
    Image im; image_creer(&im, 3, 1, 1);
    im.data[0] = x; im.data[1] = y; im.data[2] = z;
    return im;
}

static int egal(const Image *im, unsigned char x, unsigned char y, unsigned char z)
{
    return im->data[0] == x && im->data[1] == y && im->data[2] == z;
}

int main(void)
{
    Image a = gris3(200, 100, 0), b = gris3(100, 100, 255), r;
    image_creer(&r, 3, 1, 1);

    printf("Logiques\n");
    VERIFIER(et_logique(&a, &b, &r) == OK && egal(&r, 64, 100, 0), "et_logique");
    VERIFIER(ou_logique(&a, &b, &r) == OK && egal(&r, 236, 100, 255), "ou_logique");
    VERIFIER(xor_logique(&a, &b, &r) == OK && egal(&r, 172, 0, 255), "xor_logique");
    VERIFIER(non_logique(&a, &r) == OK && egal(&r, 55, 155, 255), "non_logique");

    printf("Arithmetiques\n");
    VERIFIER(addition(&a, &b, &r) == OK && egal(&r, 255, 200, 255), "addition (saturation a 255)");
    VERIFIER(soustraction(&a, &b, &r) == OK && egal(&r, 100, 0, 0), "soustraction (saturation a 0)");
    VERIFIER(difference_absolue(&a, &b, &r) == OK && egal(&r, 100, 0, 255), "difference_absolue");
    VERIFIER(multiplication(&a, 1.5, &r) == OK && egal(&r, 255, 150, 0), "multiplication x1.5");
    VERIFIER(combinaison_lineaire(&a, 0.5, &b, 0.5, &r) == OK && egal(&r, 150, 100, 128),
             "combinaison_lineaire 0.5/0.5 (0.5*255 arrondi a 128)");

    printf("Erreurs\n");
    Image petite; image_creer(&petite, 2, 1, 1);
    Image vide = {0, 0, 0, NULL};
    VERIFIER(addition(&a, &petite, &r) == ERR_DIMENSIONS, "addition tailles differentes");
    VERIFIER(addition(&a, &b, &petite) == ERR_DIMENSIONS, "sortie de mauvaise taille");
    VERIFIER(addition(NULL, &b, &r) == ERR_NULL, "pointeur NULL");
    VERIFIER(addition(&vide, &b, &r) == ERR_NULL, "image sans pixels");
    VERIFIER(multiplication(&a, -1.0, &r) == ERR_PARAM, "facteur negatif");
    VERIFIER(multiplication(&a, INFINITY, &r) == ERR_PARAM, "facteur infini");
    VERIFIER(combinaison_lineaire(&a, INFINITY, &b, 1.0, &r) == ERR_PARAM, "alpha infini");
    VERIFIER(combinaison_lineaire(&a, 1.0, &b, NAN, &r) == ERR_PARAM, "beta NaN");

    printf("Couleur (3 canaux)\n");
    Image c1, c2, cr;
    image_creer(&c1, 1, 1, 3); image_creer(&c2, 1, 1, 3); image_creer(&cr, 1, 1, 3);
    c1.data[0] = 10; c1.data[1] = 20; c1.data[2] = 250;
    c2.data[0] = 5;  c2.data[1] = 30; c2.data[2] = 10;
    VERIFIER(addition(&c1, &c2, &cr) == OK
             && cr.data[0] == 15 && cr.data[1] == 50 && cr.data[2] == 255,
             "addition couleur canal par canal");
    VERIFIER(addition(&c1, &a, &cr) == ERR_DIMENSIONS, "gris + couleur refuse");

    image_liberer(&a); image_liberer(&b); image_liberer(&r); image_liberer(&petite);
    image_liberer(&c1); image_liberer(&c2); image_liberer(&cr);

    printf("\n%d tests, %d echec(s)\n", total, echecs);
    return echecs ? 1 : 0;
}
