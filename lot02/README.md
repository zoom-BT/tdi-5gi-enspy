# Lot 02 : histogrammes et statistiques (Ch2)

Membre 02. Branche : `m02/ch02-histogramme`. Langage : Rust (édition 2021, Rust >= 1.87),
bibliothèque standard uniquement, aucune dépendance externe.

Ce lot couvre les fonctions attribuées à M02 dans le README et `docs/repartition.md`
(`ch02_base/histogramme.py` et `ch02_base/stats.py`).

## Fonctions

| Fonction | Formule / rôle |
|---|---|
| `histogramme(img, n_niveaux)` | H(k) = nombre de pixels de valeur k (1 à 256 classes) |
| `histogramme_rvb(img, n_niveaux)` | histogramme de chaque canal R, V, B |
| `histogramme_normalise(img)` | hn(k) = H(k) / Nbp |
| `histogramme_cumule(img)` | C(i) = somme_{j<=i} hn(j), avec C(255) = 1 exactement |
| `egalisation(img)` | f'(x,y) = C(f(x,y)) * 255 |
| `egalisation_locale(img, n)` | même formule avec l'histogramme de la fenêtre n x n centrée sur le pixel |
| `specification_histogramme(img, cible)` | k devient le plus petit j tel que C_cible(j) >= C_src(k) |
| `luminance(img)` | moyenne des pixels |
| `contraste_ecart_type(img)` | écart-type de population des niveaux de gris |
| `contraste_min_max(img)` | contraste de Michelson (max - min) / (max + min) |
| `dynamique(img)` | `(min, max)` |

## Choix à connaître

- `histogramme` avec moins de 256 classes regroupe les niveaux par intervalles égaux :
  la valeur v va dans la classe `v * n_niveaux / 256`.
- `contraste_min_max` renvoie la forme normalisée de Michelson, dans [0, 1].
  L'écart `max - min` se lit déjà dans `dynamique`. Une image noire donne 0.
- `egalisation_locale` : la fenêtre doit être impaire. Aux bords, le pixel de bord est
  répliqué, comme dans le lot 07. L'histogramme glisse le long de chaque ligne au lieu
  d'être recalculé pour chaque pixel.
- `specification_histogramme` accepte des effectifs ou des probabilités : la cible est
  normalisée avant le calcul.
- Les arrondis suivent `to_uint8` de `core/utils.py` : au plus proche avec égalité vers
  le pair (`np.rint`), puis saturation dans [0, 255].
- Une image constante égalisée devient blanche, car C(v) = 1.
- Les fonctions qui divisent par Nbp (normalisé, cumulé, statistiques) renvoient
  `Erreur::ImageVide` pour une image vide. Les transformations renvoient l'image vide
  telle quelle.
- Rien ne panique : les paramètres invalides donnent `Err(Erreur::ParametreInvalide(..))`.

## Compiler, tester, lancer la démo

Prérequis : `rustup` (<https://rustup.rs>). Depuis ce dossier :

    cargo test                                   # 25 tests
    cargo clippy --all-targets -- -D warnings
    cargo run --release --example demo           # image synthétique peu contrastée
    cargo run --release --example demo -- a.pgm  # image PGM 8 bits (P5 ou P2)

La démo écrit `sorties/*.pgm`. Ce dossier est ignoré par git, comme `target/`.

## Tests

`tests/histogramme.rs` et `tests/stats.rs` contiennent, pour chaque fonction :

- un cas calculé à la main sur une petite image ;
- les cas limites : image vide, image constante, paramètres invalides ;
- une comparaison à une référence quand c'est possible. L'égalisation locale est comparée
  à une version naïve qui reconstruit l'histogramme de chaque fenêtre, sur plusieurs
  tailles d'image et de fenêtre. La spécification vers son propre histogramme doit
  rendre l'image intacte.

## Exemple

```rust
use lot02::*;

let img = ImageGris::nouvelle(2, 2, vec![0, 0, 1, 3])?;
histogramme(&img, 256)?;          // H(0) = 2, H(1) = 1, H(3) = 1
histogramme_cumule(&img)?;        // C(0) = 0.5, C(1) = 0.75, C(3) = 1
egalisation(&img)?.pixels();      // [128, 128, 191, 255]
dynamique(&img)?;                 // (0, 3)
```

Sortie de la démo sur l'image synthétique (niveaux tassés dans [80, 139]) :

```
originale              luminance  109.37  écart-type  12.37  Michelson 0.269  dynamique [80, 139]
egalisation            luminance  130.36  écart-type  73.66  Michelson 1.000  dynamique [0, 255]
egalisation_locale_7   luminance  216.23  écart-type  37.78  Michelson 0.382  dynamique [114, 255]
specification          luminance  130.18  écart-type  52.27  Michelson 0.962  dynamique [5, 255]
```
