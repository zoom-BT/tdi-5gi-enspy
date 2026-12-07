/* Tests du lot 03 : filtres d'ordre. */
#include <stdio.h>
#include "ordre.h"

static int total = 0, echecs = 0;
#define VERIFIER(cond, nom) do { total++; \
    if (!(cond)) { echecs++; printf("  ECHEC : %s\n", nom); } \
    else printf("  ok    : %s\n", nom); } while (0)

/* Image 3x3 de l'exemple du cours (page 21), lue ligne par ligne. */
static void exemple_cours(Image *im)
{
    unsigned char v[9] = {30, 10, 20,
                          10, 250, 20,
                          25, 10, 30};
    image_creer(im, 3, 3, 1);
    for (int i = 0; i < 9; i++) im->data[i] = v[i];
}

int main(void)
{
    Image a, r;
    exemple_cours(&a);
    image_creer(&r, 3, 3, 1);

    printf("Exemple du cours (pixel central = 250, bruit)\n");
    VERIFIER(filtre_median(&a, 3, &r) == OK && r.data[4] == 20, "median centre = 20");
    VERIFIER(filtre_min(&a, 3, &r) == OK && r.data[4] == 10, "min centre = 10");
    VERIFIER(filtre_max(&a, 3, &r) == OK && r.data[4] == 250, "max centre = 250");

    printf("Bords (replication)\n");
    /* Coin haut-gauche : voisinage replique = 30 30 10 / 30 30 10 / 10 10 250 */
    VERIFIER(filtre_min(&a, 3, &r) == OK && r.data[0] == 10, "min coin = 10 (pas 0)");
    VERIFIER(filtre_max(&a, 3, &r) == OK && r.data[0] == 250, "max coin = 250");
    VERIFIER(filtre_median(&a, 3, &r) == OK && r.data[0] == 30, "median coin = 30");

    printf("Bruit poivre et sel elimine\n");
    Image u, ur;
    image_creer(&u, 5, 5, 1); image_creer(&ur, 5, 5, 1);
    for (int i = 0; i < 25; i++) u.data[i] = 100;
    u.data[12] = 255;   /* un pixel "sel" au centre */
    u.data[0] = 0;      /* un pixel "poivre" dans le coin */
    VERIFIER(filtre_median(&u, 3, &ur) == OK, "median 5x5 sans erreur");
    int propre = 1;
    for (int i = 0; i < 25; i++) if (ur.data[i] != 100) propre = 0;
    VERIFIER(propre, "tous les pixels redeviennent 100");

    printf("Taille de fenetre 5x5\n");
    VERIFIER(filtre_max(&u, 5, &ur) == OK && ur.data[12] == 255 && ur.data[0] == 255,
             "max 5x5 : le sel (255) envahit tout (le coin le voit grace a la replication)");

    printf("Couleur (3 canaux, canal par canal)\n");
    Image c, cr;
    image_creer(&c, 3, 1, 3); image_creer(&cr, 3, 1, 3);
    /* pixels : (10,200,5) (20,100,6) (30,50,7) */
    unsigned char cv[9] = {10,200,5, 20,100,6, 30,50,7};
    for (int i = 0; i < 9; i++) c.data[i] = cv[i];
    VERIFIER(filtre_max(&c, 3, &cr) == OK
             && cr.data[3] == 30 && cr.data[4] == 200 && cr.data[5] == 7,
             "max du pixel central, par canal = (30,200,7)");

    printf("Erreurs\n");
    VERIFIER(filtre_median(&a, 4, &r) == ERR_PARAM, "taille paire refusee");
    VERIFIER(filtre_median(&a, 0, &r) == ERR_PARAM, "taille 0 refusee");
    VERIFIER(filtre_median(&a, 65537, &r) == ERR_PARAM, "taille trop grande refusee");
    VERIFIER(filtre_median(&a, 3, &u) == ERR_DIMENSIONS, "sortie de mauvaise taille");
    VERIFIER(filtre_median(&a, 3, &a) == ERR_PARAM, "calcul en place refuse");
    VERIFIER(filtre_median(NULL, 3, &r) == ERR_NULL, "pointeur NULL");

    image_liberer(&a); image_liberer(&r); image_liberer(&u); image_liberer(&ur);
    image_liberer(&c); image_liberer(&cr);
    printf("\n%d tests, %d echec(s)\n", total, echecs);
    return echecs ? 1 : 0;
}
