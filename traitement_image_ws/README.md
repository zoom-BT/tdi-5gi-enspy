# Traitement d'images - implementations pedagogiques

Workspace Rust (edition 2024) regroupant trois familles d'algorithmes de
traitement d'image, implementes avec pour objectif premier la **clarte**
du code, pas la performance.

Chaque crate contient :
- `src/lib.rs` : les fonctions, avec de nombreux commentaires en francais.
- `src/main.rs` : une demo qui charge une image et sauvegarde les resultats
  dans `sorties/`.
- `README.md` : explication des algorithmes.

## Arborescence

```
traitement_image_ws/
|-- Cargo.toml                (workspace)
|-- img_common/               (utilitaires partages : charger/sauver/histogramme)
|   |-- Cargo.toml
|   `-- src/lib.rs
|-- seuillage_rs/             (famille 1 : seuillage)
|   |-- Cargo.toml
|   |-- README.md
|   `-- src/
|       |-- lib.rs
|       `-- main.rs
|-- kmeans_rs/                (famille 2 : K-means)
|   |-- Cargo.toml
|   |-- README.md
|   `-- src/
|       |-- lib.rs
|       `-- main.rs
|-- croissance_regions_rs/    (famille 3 : croissance de regions)
|   |-- Cargo.toml
|   |-- README.md
|   `-- src/
|       |-- lib.rs
|       `-- main.rs
|-- images/                   (vos images d'entree)
`-- sorties/                  (resultats des demos)
```

## Fonctions implementees

### Seuillage (crate `seuillage_rs`)
- `seuillage(image, seuil)`
- `multi_seuillage(image, seuils)`
- `seuil_moyenne(image) -> u8`
- `seuil_milieu_min_max(image) -> u8`
- `seuil_iteratif(image) -> u8`
- `seuil_otsu(image) -> u8`
- `seuillage_adaptatif(image, taille_fenetre, constante)`

### K-means (crate `kmeans_rs`)
- `kmeans(points, k, nb_iterations_max) -> (affectations, centroides)`
- `segmenter_kmeans_gris(image, k)`
- `segmenter_kmeans_couleur(image, k)`

### Croissance de regions (crate `croissance_regions_rs`)
- `croissance_region(image, gx, gy, seuil_similarite)`
- `croissance_multi_germes(image, germes)`
- `germes_automatiques(image, pas, seuil_similarite)`
- `carte_vers_image(carte)` *(visualisation)*

### Utilitaires (crate `img_common`)
- `charger_gris`, `charger_couleur`
- `sauver_gris`, `sauver_couleur`
- `histogramme`, `sauver_histogramme`
- `comparer_gris`, `comparer_couleur`
- `image_test_gris`, `image_test_couleur`

## Commandes

Depuis le dossier `traitement_image_ws` :

```bash
# Compiler tout le workspace.
cargo build --workspace

# Lancer les trois demos sans image (images synthetiques).
cargo run --release -p seuillage_rs
cargo run --release -p kmeans_rs
cargo run --release -p croissance_regions_rs

# Lancer avec vos propres images.
cargo run --release -p seuillage_rs           -- images/photo.png
cargo run --release -p kmeans_rs              -- images/photo_gris.png images/photo_couleur.jpg
cargo run --release -p croissance_regions_rs  -- images/photo.png
```

Les images produites sont ecrites dans `sorties/` (chaque fichier contient
l'originale et le resultat cote a cote pour faciliter la comparaison).

## Tests

```bash
cargo test --workspace
```

Resultats observes pendant le developpement :
- `img_common` : 2 tests OK.
- `seuillage_rs` : 6 tests OK.
- `kmeans_rs` : 3 tests OK.
- `croissance_regions_rs` : 3 tests OK.

## Criteres de simplicite respectes

- Pas de bibliotheque qui "fait le travail a notre place" : seules les
  fonctions de chargement/sauvegarde de la crate `image` sont utilisees.
- Boucles `for`, conditions `if`, variables parlantes, fonctions courtes.
- Commentaires en francais a chaque etape importante.
- Pas de parallelisme, pas de generiques inutiles, pas de traits complexes.
