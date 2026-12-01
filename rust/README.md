# BatteryTray (version Rust)

Niveau de batterie de périphériques sans fil dans la zone de notification de Windows 11, sans moteur à installer.
Réécriture en Rust de BatteryTray : un exécutable d'environ 1 Mo.

## Appareils pris en charge

La liste complète est dans le [README principal](../README.md#appareils-pris-en-charge). Seules des requêtes de lecture sont
envoyées aux appareils (voir `NOTICE.md` pour les sources des protocoles). Pour les AirPods, Beats et Fast Pair,
l'application écoute passivement les annonces Bluetooth ; rien n'est envoyé sur Internet.

## Fonctions

- Une icône par appareil (pictogramme et pourcentage), infobulle
- « Ne plus interroger » (paramètres, page Appareils) : l'application n'ouvre plus du tout le périphérique, utile quand la
  lecture coupe un casque ou dérange un clavier
- Manettes PlayStation en Bluetooth : rien n'est envoyé à la manette, pour ne pas couper ses commandes en jeu ; le niveau
  n'apparaît qu'en USB, ou si un jeu ou Steam a déjà activé les rapports complets
- Au choix : pictogramme de chaque appareil, icônes en blanc, infobulle désactivée
- Logitech G435 sur son ancien récepteur (046D:0ACB) : **désactivé par défaut** (paramètres, page Général), car chaque
  lecture coupe le son et le micro environ 1 s ; une lecture toutes les 30 minutes au plus. Non essayé sur du matériel
- Icône en anneau par défaut ; au choix : pictogramme et pourcentage ou temps restant (anneau désactivé) ; couleur par appareil
- Souris Logitech et Razer : DPI et fréquence d'interrogation en cours (panneau et infobulle), suivis en continu : relecture
  toutes les 0,4 s environ tant que le clavier ou la souris servent, aucune après 15 s d'inactivité
- Thème du panneau : automatique (couleur de la barre des tâches), sombre (noir), clair ou transparent
- Icônes placées d'office à côté de l'horloge, hors du menu « ^ » : l'application écrit ce réglage de Windows (non
  documenté) pour ses seules icônes, et seulement tant que vous n'avez rien choisi. Une icône que vous rangez dans « ^ » y reste.
- Panneau au clic : cartes, autonomie estimée et, en charge, durée restante avant la charge complète
- Historique en courbe sur 1, 7 ou 30 jours, au choix : repères d'heures et de dates, niveau et heure au survol ; la ligne
  est coupée quand rien n'a été lu pendant plus de 15 minutes (PC ou appareil éteint)
- Couleur « en charge » au choix (paramètres, page Affichage)
- Paramètres (double-clic) : actualisation, démarrage avec Windows, taille, couleurs, seuils, notifications, appareils
- Notifications « batterie faible » et « charge terminée »
- Redémarrage automatique après un plantage (tâche planifiée, sans fenêtre), sauf après « Quitter »
- 20 langues (traductions rédigées par une IA, à faire relire), arabe, persan et hébreu de droite à gauche. Aucun accès réseau, aucune télémétrie, aucun droit administrateur.

Quand l'autonomie du modèle est connue (ou saisie dans les paramètres), la durée est le niveau multiplié par cette
autonomie, marquée « (annoncée) ». Elle n'est ajustée qu'après une longue mesure (20 points perdus sur 8 heures lues), et
d'un tiers au plus. Si l'appareil consomme beaucoup plus (souris à 4000 ou 8000 Hz), saisissez son autonomie. Pour les
autres modèles, la durée est mesurée : elle demande au moins 5 points perdus et 2 heures de lecture.

## Limites

- La prise en charge peut varier selon le modèle et son micrologiciel : les protocoles des marques ne sont pas officiels.
- Un appareil qui ne répond pas à une lecture n'a plus de valeur à jour ; le détail gauche / droite / boîtier des écouteurs
  n'est pas affiché.
- L'historique reste sur le PC (`historique.tsv`) et se remplit avec le temps.
- Le suivi du DPI interroge la souris souvent : un effet en jeu n'est pas exclu.
- Mémoire mesurée sur le PC de développement (0.18) : environ 3,4 à 4,5 Mo engagés ; mémoire de travail entre 0,4 et 15 Mo.

## Compiler

```powershell
cargo +stable-x86_64-pc-windows-gnu test --release
cargo +stable-x86_64-pc-windows-gnu build --release
```

Copiez `target\release\battery-tray.exe` sous un nom finissant par `Setup.exe` pour en faire l'installateur.
Il s'installe dans `%LocalAppData%\Programs\BatteryTrayRust` ; données dans `%AppData%\BatteryTrayRust`.

**Version portable** : le même exécutable, sous un nom contenant « Portable » (`BatteryTray-Portable.exe`). Rien n'est
installé : réglages et historique restent dans `BatteryTray-donnees` à côté du fichier (le dossier doit être
inscriptible), le démarrage avec Windows reste décoché tant qu'on ne le coche pas, sans redémarrage après un plantage ni
placement automatique des icônes. Une seule version tourne à la fois : fermer l'autre avant. Pour l'enlever : décocher le
démarrage, quitter, supprimer le fichier et son dossier.

Désinstallation : `BatteryTray.exe --uninstall`, quitter, puis supprimer le dossier. Le programme n'est pas signé.

## Licence

GPL-3.0 (fichier `LICENSE`). Voir `NOTICE.md`.
