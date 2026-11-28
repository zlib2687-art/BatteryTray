# BatteryTray (version Rust)

Niveau de batterie de périphériques sans fil dans la zone de notification de Windows 11, sans moteur à installer.
Réécriture en Rust de BatteryTray : un exécutable d'environ 1 Mo.

## Appareils pris en charge

La liste complète est dans le [README principal](../README.md#appareils-pris-en-charge). Seules des requêtes de lecture sont
envoyées aux appareils (voir `NOTICE.md` pour les sources des protocoles). Pour les AirPods, Beats et Fast Pair,
l'application écoute passivement les annonces Bluetooth ; rien n'est envoyé sur Internet.

## Fonctions

- Une icône par appareil (pictogramme et pourcentage), infobulle
- Icône en anneau par défaut ; au choix : pictogramme et pourcentage ou temps restant (anneau désactivé) ; couleur par appareil
- Souris Logitech et Razer : DPI et fréquence d'interrogation en cours (panneau et infobulle), suivis en continu : relecture
  toutes les 0,4 s environ tant que le clavier ou la souris servent, aucune après 15 s d'inactivité
- Thème du panneau : automatique (couleur de la barre des tâches), sombre (noir), clair ou transparent
- Icônes placées d'office à côté de l'horloge, hors du menu « ^ » : l'application écrit ce réglage de Windows (non
  documenté) pour ses seules icônes, et seulement tant que vous n'avez rien choisi. Une icône que vous rangez dans « ^ » y reste.
- Panneau au clic : cartes, autonomie et temps de charge estimés, graphique depuis la dernière charge
- Paramètres (double-clic) : actualisation, démarrage avec Windows, taille, couleurs, seuils, notifications, appareils
- Notifications « batterie faible » et « charge terminée »
- Redémarrage automatique après un plantage (tâche planifiée, sans fenêtre), sauf après « Quitter »
- 20 langues (traductions rédigées par une IA, à faire relire), arabe, persan et hébreu de droite à gauche. Aucun accès réseau, aucune télémétrie, aucun droit administrateur.

Une durée « (annoncée) » vient d'une valeur de départ connue pour le modèle, pas d'une mesure.

## Limites

- La prise en charge peut varier selon le modèle et son micrologiciel : les protocoles des marques ne sont pas officiels.
- Un appareil qui ne répond pas à une lecture n'a plus de valeur à jour ; le détail gauche / droite / boîtier des écouteurs
  n'est pas affiché. Pas d'historique sur 30 jours.
- Le suivi du DPI interroge la souris souvent : un effet en jeu n'est pas exclu.
- Mémoire mesurée sur le PC de développement (0.18) : environ 3,4 à 4,5 Mo engagés ; mémoire de travail entre 0,4 et 15 Mo.

## Compiler

```powershell
cargo +stable-x86_64-pc-windows-gnu test --release
cargo +stable-x86_64-pc-windows-gnu build --release
```

Copiez `target\release\battery-tray.exe` sous un nom finissant par `Setup.exe` pour en faire l'installateur.
Il s'installe dans `%LocalAppData%\Programs\BatteryTrayRust` ; données dans `%AppData%\BatteryTrayRust`.
Désinstallation : `BatteryTray.exe --uninstall`, quitter, puis supprimer le dossier. Le programme n'est pas signé.

## Licence

GPL-3.0 (fichier `LICENSE`). Voir `NOTICE.md`.
