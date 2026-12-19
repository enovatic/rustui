# RustUI

register: product
platform: web

## Produit
Bibliothèque Leptos : composants portés depuis les composants MIT de ReUI et shadcn/ui, et tableaux de bord originaux prêts à copier. Le site `crates/rustui-site` la présente et la documente, en anglais et en français. Il est construit uniquement avec elle.

## Utilisateurs
Développeurs Rust qui écrivent une interface Leptos. Ils arrivent avec une question précise : ce composant existe-t-il, à quoi ressemble-t-il dans mon style, quel code copier ? (hypothèse tirée du brief)

## Ce que le site doit permettre
1. Essayer les tableaux de bord complets et copier leur fichier Rust.
2. Voir tous les composants, vivants, avec leurs variantes.
3. Comparer les 8 styles et les thèmes clair et sombre sur n'importe quelle page.
4. Copier le code Rust d'un exemple et l'appel d'un composant.
5. Installer la bibliothèque et brancher le serveur MCP.

## Principes
- Les composants occupent la page ; le cadre du site s'efface.
- Le site change de style avec ses exemples : il est la démonstration.
- Aucun chiffre inventé : les nombres viennent du registre généré.
- Interface en anglais (racine) et en français (`/fr/`), chaque page ayant son équivalent. Identifiants en anglais.
- Couleurs tirées des pigments de fer : bleu de Prusse pour le cadre, ocre jaune pour l'action principale. Archivo pour le texte, JetBrains Mono pour le code.

## À éviter
Reproduire l'apparence de reui.io, ses blocks Pro ou ses textes. Dégradés, verre dépoli, halos, emojis, cartes identiques en série, slogans creux.

## Accessibilité
WCAG AA, clavier complet, lecture possible sans JavaScript.
