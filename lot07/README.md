# Lot 07 - Detection de contours (gradient et laplacien)

Membre : YAMENJEU TCHAWEU Charline Brenda (22P609) - branche `m07/charline`.
Langage : C (C99). Aucun code Python ni NumPy.

## Fonctions livrees (premiere PR)

| Fonction | Role |
|---|---|
| `derivee_simple` | derivee discrete selon x et y (masque `[-1 1]` ou `[-1 0 1]`) |
| `norme_gradient` | norme du gradient (euclidienne ou `|Gx| + |Gy|`) |
| `direction_gradient` | direction du gradient en radians (`atan2`) |
| `seuiller_gradient` | image binaire des contours (norme >= seuil) |

## Compilation et tests

Depuis ce dossier :

    make test     # compile (gcc -std=c99 -Wall -Wextra -pedantic) puis lance les tests
    make clean    # supprime le dossier build/ (ne jamais le committer)

Prerequis : `gcc` et `make` (Ubuntu : `sudo apt install build-essential`).

Sans make :

    mkdir -p build
    gcc -std=c99 -Wall -Wextra -pedantic -O2 contours.c test_contours.c -o build/test_contours -lm
    ./build/test_contours

## Conventions utilisees (a harmoniser avec l'equipe)

- Image : tableau de `double`, ligne par ligne, pixel (x, y) = `img[y * largeur + x]`, origine en haut a gauche.
- x = colonne, y = ligne (vers le bas).
- Bords : replication du pixel de bord.
- Erreurs : code de retour (`LOT07_OK` = 0, valeurs negatives sinon).
- Sortie des contours : `uint8_t`, valeurs 0 ou 1.

## Exemple d'entree / sortie

Entree (3 lignes identiques, largeur 6) : `0 0 0 255 255 255`

- `derivee_simple` (mode avant) : `Gx = 0 0 255 0 0 0`, `Gy = 0`
- `norme_gradient` (euclidienne) : `0 0 255 0 0 0`
- `seuiller_gradient` (seuil 25) : `0 0 1 0 0 0`
