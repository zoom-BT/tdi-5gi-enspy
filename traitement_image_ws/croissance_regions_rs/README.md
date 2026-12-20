# Famille 3 : Croissance de regions

L'idee est de reconstituer une region (un "objet") a partir d'un pixel de
depart, appele **germe**. On agrandit progressivement la region en ajoutant
les voisins dont la valeur est "proche" de celle du germe. On s'arrete
quand plus aucun voisin n'est acceptable.

## Executer la demo

```bash
cargo run --release -p croissance_regions_rs
cargo run --release -p croissance_regions_rs -- images/ma_photo.png
```

Les resultats vont dans `sorties/`.

## Les trois fonctions

### 1. `croissance_region(image, germe_x, germe_y, seuil_similarite)`

Croissance a partir d'un **seul germe**.

1. On met le germe dans une file FIFO et on l'etiquette comme "region 1".
2. Tant que la file n'est pas vide, on en sort un pixel.
3. On regarde ses 4 voisins (haut, bas, gauche, droite).
4. Un voisin encore non visite rejoint la region si
   `|valeur_voisin - valeur_germe| <= seuil_similarite`.
5. Chaque voisin accepte est etiquete et ajoute a la file.

La matrice d'etiquettes sert aussi de marqueur "deja visite" : on ne
risque donc jamais d'entrer dans une boucle.

Parametre important : `seuil_similarite`.
- Trop petit : de nombreux pixels restent dehors.
- Trop grand : la region deborde sur le fond.

### 2. `croissance_multi_germes(image, germes)`

Croissance depuis **plusieurs germes**. Chaque germe engendre une region
numerotee de 1 a N.

- Un pixel ne peut appartenir qu'a une seule region : le premier germe
  qui l'atteint l'absorbe.
- Chaque germe peut avoir son propre seuil de similarite.

### 3. `germes_automatiques(image, pas, seuil_similarite)`

Choix automatique des germes par **grille reguliere** : un germe tous les
`pas` pixels en x et en y. Chaque germe utilise le meme seuil.

Avantages : extremement simple a comprendre.
Limites :
- Un germe peut tomber au milieu d'un contour.
- Le resultat depend du `pas`.
- Methodes plus elaborees (minima d'histogramme, extrema de contraste)
  donneraient de meilleurs germes mais sont plus techniques.

## Role de la file FIFO

Le parcours en largeur (FIFO) visite d'abord les voisins immediats. Une
pile LIFO (parcours en profondeur) donnerait le meme ensemble de pixels,
mais dans un ordre different.

## Exemple de resultat attendu

Sur l'image de test synthetique :
- `croissance_region(image, 40, 40, 20)` recupere le rectangle sombre.
- `croissance_multi_germes` avec trois germes produit trois regions.
- `germes_automatiques(image, 24, 15)` place 25 germes (grille 5x5) et
  reconstitue plusieurs regions selon les similarites locales.
