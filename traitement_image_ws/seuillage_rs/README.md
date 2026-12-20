# Famille 1 : Seuillage

Le seuillage transforme une image en niveaux de gris en une image binaire (deux
classes : objet / fond) ou segmentee (plusieurs classes). Chaque pixel est
compare a une valeur appelee **seuil**, puis remplace par une valeur
representative de sa classe (souvent 0 ou 255).

Tous les algorithmes ci-dessous sont implementes avec des boucles simples sur
les pixels. Aucune fonction magique de bibliotheque externe n'effectue le
travail a notre place. La seule aide exterieure est la crate `image` pour
charger et sauvegarder les fichiers PNG/JPG.

## Executer la demo

Depuis le repertoire `traitement_image_ws` :

```bash
# Image de test synthetique (aucun argument).
cargo run --release -p seuillage_rs

# Image reelle en niveaux de gris.
cargo run --release -p seuillage_rs -- images/ma_photo.png
```

Les resultats sont ecrits dans `sorties/`.

## Les sept algorithmes

### 1. `seuillage(image, seuil)`

Le plus simple. Pour chaque pixel `p` :

```
si p >= seuil  --> 255
sinon          --> 0
```

Avantages : rapide, trivial.
Limites   : il faut deja connaitre un bon seuil.

### 2. `multi_seuillage(image, seuils)`

Avec N seuils, on obtient N+1 classes. Chaque pixel est affecte a la classe
dont il franchit tous les seuils. La valeur de sortie est repartie
uniformement entre 0 et 255.

Exemple avec les seuils `[85, 170]` :
- pixels `< 85`           --> 0
- pixels dans `[85, 170[` --> 127
- pixels `>= 170`         --> 255

### 3. `seuil_moyenne(image) -> u8`

Le seuil est la moyenne des niveaux de gris :

```
T = (1 / N) * somme(p_i)
```

ou `p_i` est la valeur du pixel `i` et `N` le nombre total de pixels.

Rapide et sans parametre, mais inefficace quand l'image est tres contrastee
ou bruitee.

### 4. `seuil_milieu_min_max(image) -> u8`

Le seuil est au milieu entre la plus petite et la plus grande valeur :

```
T = (min + max) / 2
```

Convient quand l'histogramme est symetrique. Tres sensible aux valeurs
extremes (un seul pixel aberrant peut deplacer le seuil).

### 5. `seuil_iteratif(image) -> u8`

On ajuste le seuil en repetant :

1. On part de `T = moyenne` de l'image.
2. On separe les pixels en deux classes : `p < T` et `p >= T`.
3. On calcule la moyenne `m0` de la classe basse et `m1` de la classe haute.
4. On remplace `T` par `(m0 + m1) / 2`.
5. On recommence tant que `T` change.

Converge rapidement vers un seuil souvent meilleur que la moyenne globale.

### 6. `seuil_otsu(image) -> u8`

On choisit le seuil qui maximise la **variance inter-classes** :

```
variance_inter(T) = w0(T) * w1(T) * (mu0(T) - mu1(T))^2
```

- `w0, w1` : proportions des deux classes (somme = 1).
- `mu0, mu1` : moyennes des niveaux de gris des deux classes.

On calcule tout cela directement a partir de l'histogramme. Le seuil retenu
est celui qui donne la plus grande variance. Otsu est automatique et donne
de tres bons resultats quand l'histogramme est bi-modal.

### 7. `seuillage_adaptatif(image, taille_fenetre, constante)`

Un seuil different pour chaque pixel : on calcule la moyenne des pixels
dans une fenetre centree sur le pixel courant, puis on compare :

```
seuil_local = moyenne_locale - constante
si pixel > seuil_local --> 255
sinon                  --> 0
```

Utile quand l'image a un eclairage non uniforme (ex. page scannee avec
une ombre). Augmenter `constante` rend le seuil plus severe, le diminuer
le rend plus permissif.

## Differences essentielles

| Methode             | Parametre explicite | Prend en compte le contenu ? | Local ou global |
|---------------------|---------------------|------------------------------|-----------------|
| seuillage           | oui (seuil fixe)    | non                          | global          |
| multi_seuillage     | oui (N seuils)      | non                          | global          |
| seuil_moyenne       | aucun               | moyenne seulement            | global          |
| seuil_milieu_min_max| aucun               | min et max                   | global          |
| seuil_iteratif      | aucun               | moyennes des deux classes    | global          |
| seuil_otsu          | aucun               | histogramme complet          | global          |
| seuillage_adaptatif | taille et biais     | voisinage de chaque pixel    | local           |
