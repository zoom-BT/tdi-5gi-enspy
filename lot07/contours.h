/*
 * Lot 07 - Detection de contours : gradient et laplacien.
 * Membre : YAMENJEU TCHAWEU Charline Brenda (22P609) - branche m07/charline.
 *
 * Premiere livraison : derivee_simple, norme_gradient, direction_gradient,
 * seuiller_gradient.
 *
 * Conventions (a harmoniser avec l'equipe, cf. "Fixer ensemble avant de coder") :
 *  - image en niveaux de gris : tableau de double, ligne par ligne,
 *    pixel (x, y) = img[y * largeur + x], origine en haut a gauche ;
 *  - x = colonne (vers la droite), y = ligne (vers le bas) ;
 *  - bords : replication du pixel de bord ;
 *  - gestion des erreurs : code de retour (LOT07_OK = 0, negatif sinon) ;
 *  - les images d'entree ne sont jamais modifiees.
 */
#ifndef LOT07_CONTOURS_H
#define LOT07_CONTOURS_H

#include <stdint.h>

/* Codes de retour. */
#define LOT07_OK          0
#define LOT07_ERR_NULL  (-1)   /* pointeur NULL */
#define LOT07_ERR_DIM   (-2)   /* largeur ou hauteur <= 0 */
#define LOT07_ERR_PARAM (-3)   /* parametre invalide (mode, seuil, tampons qui se chevauchent) */

/* Choix du masque de derivee (Cours Contours, diapo 11). */
typedef enum {
    DERIVEE_AVANT   = 0,  /* masque [-1 1]    : I(x+1) - I(x)   */
    DERIVEE_CENTREE = 1   /* masque [-1 0 1]  : I(x+1) - I(x-1) */
} ModeDerivee;

/* Choix de la norme du gradient (Cours Contours, diapo 16). */
typedef enum {
    NORME_EUCLIDIENNE = 0,  /* sqrt(Gx^2 + Gy^2) */
    NORME_L1          = 1   /* |Gx| + |Gy|       */
} ModeNorme;

/*
 * derivee_simple : derivee discrete de l'image selon x et selon y.
 *   img   : image d'entree (largeur * hauteur valeurs)
 *   gx    : sortie, derivee selon x (meme taille que img)
 *   gy    : sortie, derivee selon y (meme taille que img)
 * Retour : LOT07_OK ou un code d'erreur. gx et gy sont signes (valeurs negatives possibles).
 */
int derivee_simple(const double *img, int largeur, int hauteur,
                   ModeDerivee mode, double *gx, double *gy);

/*
 * norme_gradient : intensite du gradient en chaque pixel.
 *   norme : sortie (meme taille que gx et gy). Peut etre le meme tableau que gx ou gy.
 */
int norme_gradient(const double *gx, const double *gy, int largeur, int hauteur,
                   ModeNorme mode, double *norme);

/*
 * direction_gradient : direction du gradient en chaque pixel, en radians,
 * dans l'intervalle [-pi, pi] (atan2(Gy, Gx)). Vaut 0 si Gx = Gy = 0.
 */
int direction_gradient(const double *gx, const double *gy, int largeur, int hauteur,
                       double *theta);

/*
 * seuiller_gradient : image binaire des contours.
 *   contours[i] = 1 si norme[i] >= seuil, 0 sinon.
 *   seuil doit etre >= 0 (et non NaN).
 */
int seuiller_gradient(const double *norme, int largeur, int hauteur,
                      double seuil, uint8_t *contours);

#endif /* LOT07_CONTOURS_H */
