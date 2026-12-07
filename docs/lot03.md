# Lot 03 : arithmétique et logique, filtres d'ordre, bruit

Responsable : YOUEGO MONDJO Nelly Kevine (22P362). Branche : `m03/nelly`. Langage : C (C99), sans bibliothèque externe.

## Fichiers

| Module | Fonctions | Tests |
|---|---|---|
| `src/timg/ch02_base/arithmetique.c` | `et_logique`, `ou_logique`, `xor_logique`, `non_logique`, `addition`, `soustraction`, `difference_absolue`, `multiplication`, `combinaison_lineaire` | `tests/ch02_base/test_arithmetique.c` |
| `src/timg/ch03_convolution/ordre.c` | `filtre_median`, `filtre_min`, `filtre_max` | `tests/ch03_convolution/test_ordre.c` |
| `src/timg/ch03_convolution/bruit.c` | `bruit_poivre_sel`, `bruit_gaussien`, `psnr` | `tests/ch03_convolution/test_bruit.c` |
| `src/timg/core/image.c` | structure `Image`, allocation, contrôles communs | (utilisé par tous les tests) |

Les paramètres et valeurs de retour sont décrits dans les fichiers `.h`.

## Compiler et tester

Il faut `gcc` et `make`. Depuis la racine du dépôt :

```bash
make -f lot03.mk test
make -f lot03.mk clean
```

## Conventions

- Image 8 bits, 1 canal (gris) ou 3 canaux (RVB entrelacés), rangée ligne par ligne.
- L'image de sortie est allouée par l'appelant avec `image_creer`.
- Chaque fonction renvoie `OK` (0) ou un code d'erreur négatif.
- Les résultats sont arrondis au plus proche et saturés dans [0, 255].
- Filtres d'ordre : les bords sont traités par réplication.

## Exemple d'utilisation

```c
#include "image.h"
#include "bruit.h"
#include "ordre.h"

Image a, bruitee, filtree;
double qualite;
image_creer(&a, 60, 60, 1);          /* puis remplir a.data */
image_creer(&bruitee, 60, 60, 1);
image_creer(&filtree, 60, 60, 1);
bruit_poivre_sel(&a, 0.05, 3, &bruitee);
filtre_median(&bruitee, 3, &filtree);
psnr(&a, &filtree, &qualite);
image_liberer(&a); image_liberer(&bruitee); image_liberer(&filtree);
```

## Exemples d'entrées/sorties

Avec `a = [200 100 0]` et `b = [100 100 255]` :

| Opération | Résultat |
|---|---|
| `et_logique(a, b)` | `[64 100 0]` |
| `ou_logique(a, b)` | `[236 100 255]` |
| `xor_logique(a, b)` | `[172 0 255]` |
| `non_logique(a)` | `[55 155 255]` |
| `addition(a, b)` | `[255 200 255]` |
| `soustraction(a, b)` | `[100 0 0]` |
| `difference_absolue(a, b)` | `[100 0 255]` |
| `multiplication(a, 1.5)` | `[255 150 0]` |
| `combinaison_lineaire(a, 0.5, b, 0.5)` | `[150 100 128]` |

Filtres 3×3 sur l'exemple du cours (03-Convolution, p. 21), valeur obtenue au centre :

```
30  10  20
10 250  20      médian = 20     min = 10     max = 250
25  10  30
```

Bruit et PSNR :

| Cas | Résultat |
|---|---|
| Image constante 128, bruit gaussien de moyenne 5 et d'écart-type 0 | 133 partout |
| PSNR entre deux images écartées de 10 partout | 28,13 dB |
| PSNR entre deux images identiques | infini |
| Dégradé 60×60 avec 5 % de poivre et sel (graine 3) | 17,75 dB, puis 52,90 dB après médian 3×3 |
