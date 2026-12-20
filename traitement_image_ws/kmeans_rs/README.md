# Famille 2 : Classification K-means

K-means est un algorithme de classification non supervisee. Il regroupe un
ensemble de points (ici des pixels) en **K classes** telles que chaque point
soit le plus proche possible du centre de sa classe (son **centroide**).

Ce module l'implemente a la main, sans recourir a une bibliotheque qui
cacherait l'algorithme.

## Executer la demo

```bash
# Images de test synthetiques (aucun argument).
cargo run --release -p kmeans_rs

# Une image grise puis une image couleur.
cargo run --release -p kmeans_rs -- images/photo_gris.png images/photo_couleur.jpg
```

Les resultats vont dans `sorties/`.

## Les trois fonctions

### 1. `kmeans(points, k, nb_iterations_max)`

Version generique. Chaque point est un `Vec<f64>` de D composantes.
L'algorithme suit quatre etapes :

1. **Initialisation des centroides.** On choisit K centroides de depart.
   Dans ce module : K points pris a intervalle regulier dans le tableau
   (choix deterministe, facile a reproduire).
2. **Affectation.** Pour chaque point, on cherche le centroide le plus
   proche au sens de la **distance euclidienne** :
   ```
   distance(p, c)^2 = somme_d (p[d] - c[d])^2
   ```
   La racine carree est inutile : on compare les distances **au carre**.
3. **Mise a jour.** Chaque centroide devient la moyenne arithmetique des
   points qui lui ont ete affectes.
4. **Critere d'arret.** On s'arrete quand aucune affectation n'a change
   pendant une iteration, ou apres `nb_iterations_max` iterations.

Retour : `(affectations, centroides)`.

### 2. `segmenter_kmeans_gris(image, k)`

Chaque pixel est un point a **1 dimension** (sa valeur de gris). On lance
`kmeans`, puis on remplace chaque pixel par la valeur de son centroide.
On obtient une image avec seulement `k` niveaux de gris distincts.

### 3. `segmenter_kmeans_couleur(image, k)`

Chaque pixel est un point a **3 dimensions** (R, G, B). On lance `kmeans`,
puis on reconstruit l'image avec les couleurs des centroides. On obtient
un effet de "posterisation" (seulement `k` couleurs utilisees).

## Points importants a retenir

- La **distance euclidienne** suppose que les trois composantes ont le meme
  poids. En couleur RGB c'est acceptable comme introduction.
- Le resultat depend du **choix initial** des centroides. Notre init
  deterministe facilite la reproduction mais peut rater le meilleur
  regroupement. Une initialisation aleatoire (k-means++) serait plus
  robuste mais aussi plus complexe.
- Le critere d'arret "aucune affectation ne change" peut mettre longtemps
  sur de grandes images, d'ou le garde-fou `nb_iterations_max`.
- Une classe peut se vider si aucun point ne lui est affecte. Ici on laisse
  alors son centroide inchange.

## Exemple de resultat attendu

Sur l'image de test synthetique, `segmenter_kmeans_couleur(image, 4)` doit
produire une image ou on distingue clairement les quatre zones (rouge, vert,
bleu, fond gris), chacune peinte avec la couleur moyenne de sa zone.
