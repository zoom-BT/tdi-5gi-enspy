# Lot 02 : histogrammes et statistiques (Ch2)

Membre 02. Branche : `m02/ch02-histogramme`. Langage : C (C99), sans bibliothèque externe.

Ce lot couvre les fonctions attribuées à M02 dans le README et `docs/repartition.md`
(`ch02_base/histogramme.py` et `ch02_base/stats.py`).

## Fonctions

Toutes sont déclarées dans `histogramme.h`, avec leurs paramètres et leur valeur de retour.

| Fonction | Fichier | Formule / rôle | Cours 02 |
|---|---|---|---|
| `histogramme` | `histogramme.c` | H(k) = nombre de pixels de valeur k (1 à 256 classes) | p.1 |
| `histogramme_rvb` | `histogramme.c` | histogramme de chaque canal R, V, B | p.1 |
| `histogramme_normalise` | `histogramme.c` | hn(k) = H(k) / Nbp | p.20, étape 2 |
| `histogramme_cumule` | `histogramme.c` | C(i) = somme_{j<=i} hn(j), avec C(255) = 1 exactement | p.20, étape 3 |
| `egalisation` | `histogramme.c` | f'(x,y) = C(f(x,y)) * 255 | p.20, étape 4 (exemples p.19, 21, 22) |
| `egalisation_locale` | `histogramme.c` | même formule avec l'histogramme de la fenêtre n x n centrée sur le pixel | p.23 (fenêtre 7x7) |
| `specification_histogramme` | `histogramme.c` | k devient le plus petit j tel que C_cible(j) >= C_src(k) | p.15 (mention seule) |
| `luminance` | `stats.c` | moyenne des pixels | p.3 |
| `contraste_ecart_type` | `stats.c` | écart-type de population des niveaux de gris | p.4 |
| `contraste_min_max` | `stats.c` | contraste de Michelson (max - min) / (max + min) | p.4 |
| `dynamique` | `stats.c` | valeurs min et max | p.2 |

Les pages sont celles du PDF « 02-Traitement de base ». Le numéro imprimé sur chaque diapositive
vaut un de plus (la page 20 du PDF porte le numéro 21). La spécification d'histogramme n'a pas
de formule dans le cours : elle n'y est citée que comme menu CVIPTools. La méthode utilisée est
celle de Gonzalez et Woods, ouvrage cité dans le cours.

## Compilation et tests

Depuis ce dossier :

    make test                    # compile (gcc -std=c99 -Wall -Wextra -pedantic) puis lance les tests
    make demo                    # démo sur une image synthétique peu contrastée
    make demo IMAGE=photo.pgm    # démo sur une image PGM 8 bits (P5 ou P2)
    make clean                   # supprime build/ et sorties/ (ne jamais les committer)

Prérequis : `gcc` et `make` (Ubuntu : `sudo apt install build-essential`).

Sans make :

    mkdir -p build
    gcc -std=c99 -Wall -Wextra -pedantic -O2 histogramme.c stats.c test_histogramme.c -o build/test_histogramme -lm
    ./build/test_histogramme

La démo crée le dossier `sorties/` avec `mkdir` (POSIX) : elle tourne sous Linux et macOS.
La bibliothèque et les tests n'utilisent que du C99 standard.

## Conventions utilisées (les mêmes que le lot 07)

- Image en niveaux de gris : tableau de `uint8_t` rangé ligne par ligne,
  pixel (x, y) = `img[y * largeur + x]`, origine en haut à gauche.
- Image couleur : 3 octets R, V, B entrelacés par pixel.
- Bords (égalisation locale) : réplication du pixel de bord.
- Erreurs : code de retour (`LOT02_OK` = 0, `LOT02_ERR_NULL`, `LOT02_ERR_DIM`, `LOT02_ERR_PARAM`).
- Les sorties sont allouées par l'appelant. L'image d'entrée n'est jamais modifiée.
- Arrondi au plus proche avec égalité vers le pair (`rint`, comme `np.rint` dans
  `to_uint8`), puis saturation dans [0, 255].

## Choix à connaître

- `histogramme` avec moins de 256 classes regroupe les niveaux par intervalles égaux :
  la valeur v va dans la classe `v * n_niveaux / 256`.
- `contraste_min_max` renvoie la forme normalisée de Michelson, dans [0, 1].
  L'écart `max - min` se lit déjà avec `dynamique`. Une image noire donne 0.
- `egalisation_locale` : la fenêtre doit être impaire et la sortie doit être un autre
  tableau que l'entrée. L'histogramme glisse le long de chaque ligne (on retire la colonne
  qui sort, on ajoute celle qui entre) au lieu d'être recalculé pour chaque pixel.
- `egalisation` et `specification_histogramme` peuvent écrire en place (sortie = entrée).
- `specification_histogramme` accepte des effectifs ou des probabilités : la cible est
  normalisée avant le calcul.
- Une image constante égalisée devient blanche, car C(v) = 1.

## Tests

`test_histogramme.c` contient 68 vérifications. Pour chaque fonction :

- un cas calculé à la main sur une petite image ;
- les cas limites : image constante, dimensions nulles ou négatives, pointeurs NULL,
  paramètres invalides ;
- une comparaison à une référence quand c'est possible. L'égalisation locale est comparée
  à une version naïve qui reconstruit l'histogramme de chaque fenêtre, sur plusieurs
  tailles d'image et de fenêtre. La spécification vers son propre histogramme doit
  rendre l'image intacte.

Les tests passent aussi avec `-fsanitize=address,undefined`.

## Exemple d'entrée / sortie

Entrée 2 x 2 : `0 0 1 3`

- `histogramme` : H(0) = 2, H(1) = 1, H(3) = 1
- `histogramme_cumule` : C(0) = 0.5, C(1) = 0.75, C(3) = 1
- `egalisation` : `128 128 191 255`
- `dynamique` : (0, 3)

Sortie de `make demo` sur l'image synthétique (niveaux tassés dans [80, 139]) :

```
originale              luminance  109.37  ecart-type  12.37  Michelson 0.269  dynamique [80, 139]
egalisation            luminance  130.36  ecart-type  73.66  Michelson 1.000  dynamique [0, 255]
egalisation_locale_7   luminance  216.23  ecart-type  37.78  Michelson 0.382  dynamique [114, 255]
specification          luminance  130.18  ecart-type  52.27  Michelson 0.962  dynamique [5, 255]
```
