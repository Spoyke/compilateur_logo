# TP2 - Compilateur et Interpréteur Logo

Projet issu du TP de Logiciel embarqué et sécurisé permettant de compiler du code en Logo. Réalisé par **Simon REMY** et **Talha FAYYAZ**. 

## Fonctionnalités

- Interprétation d'un sous-ensemble du langage Logo
- Génération d'un fichier SVG à partir des commandes
- Gestion du stylo (levé / baissé)
- Boucles avec `repeat`

## Commandes du langage implémentées
```
<program> ::= <command> <program> | ""
<command> ::= <order> <number> | <state> | "repeat" <number> <command>
<order>   ::= "forward" | "backward" | "left" | "right"
<state>   ::= "penup" | "pendown"
<number>  ::= [0-9]+
```

### Exemples de commandes
```
forward 100           # Avance de 100 unités
backward 50           # Recule de 50 unités
right 90              # Tourne à droite de 90°
left 45               # Tourne à gauche de 45°
penup                 # Lève le stylo (ne dessine pas)
pendown               # Baisse le stylo (dessine)
repeat 4 forward 100  # Répète "forward 100" 4 fois
```

Pour déssiner un carré, on peut donc faire : 

```
forward 100 right 90
forward 100 right 90
forward 100 right 90
forward 100 right 90 
```

La commande repeat ne permettant ici que de répéter une seule commande, il n'est pas possible de déssiner un carré avec.

## Utilisation

Pour exécuter le code il faut se placer dans le dossier du projet et exécuter la commande : 
```
cargo run --bin compilateur_logo
``` 
> Exécute le projet principale 

Ou 
```
cargo run --bin test_svg
```
> Exécute un code générant avec un carré dans un fichier svg 

NB : Pour modifier le code Logo compilé, il faut modifier le contenu de la variable `input` dans le fichier main.rs.

NB : Le dessin possède une taille de 400 x 400.

NB : Le début du dessin commence en (0, 0) soit au coin supérieure gauche. 

## Fonctions 
| Elément            | Rôle               |
|--------------------|--------------------|
| lexer_rule         | Définit les éléments du langage |
| grammar | Définit la grammaire du langage |
| eval | Traduit les commandes en français et les affiches sur le terminal |
| Logo::draw | Convertit les commandes en contenu svg |
| Logo::compile | Encapsule les données de `Logo::draw` avec les balises de début et de fin d'un fichier svg | 
