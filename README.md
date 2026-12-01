# BatteryTray

Affiche le niveau de batterie de vos périphériques sans fil dans la zone de notification de Windows 11, à côté de l'indicateur
de langue : un anneau de charge autour d'un pictogramme (ou le pourcentage, au choix), un panneau détaillé au clic, des notifications et une autonomie estimée.

Aucun accès à Internet, aucune télémétrie, aucun droit administrateur.

## Installation

Téléchargez [BatteryTray-Rust-Setup.exe](https://github.com/zlib2687-art/BatteryTray/releases/download/v0.31.4-rust/BatteryTray-Rust-Setup.exe)
(environ 1 Mo) et lancez-le. Ni Rust ni .NET à installer. Le fichier n'est pas signé : Windows peut afficher un avertissement
SmartScreen. La somme de contrôle est sur la page de la
[Release](https://github.com/zlib2687-art/BatteryTray/releases/tag/v0.31.4-rust).

**Sans installation** : téléchargez
[BatteryTray-Portable.exe](https://github.com/zlib2687-art/BatteryTray/releases/download/v0.31.4-rust/BatteryTray-Portable.exe),
placez-le dans un dossier où vous pouvez écrire et lancez-le. Réglages et historique restent à côté, dans
`BatteryTray-donnees`. Pas de redémarrage après un plantage ni de placement automatique des icônes, et une seule version
tourne à la fois. Détails : [`rust/`](rust/README.md).

## Ce que vous pouvez faire avec

- **Voir la batterie d'un coup d'œil** : une icône par appareil à côté de l'horloge, en anneau de charge autour d'un
  pictogramme. Les icônes se placent d'office hors du menu « ^ » (réglage de Windows non documenté ; si vous les y rangez,
  elles y restent).
- **Afficher le temps restant sur l'icône**, ou le pourcentage, à la place de l'anneau.
- **Donner une couleur à chaque appareil** pour les reconnaître sans lire.
- **Savoir quand recharger** : autonomie estimée (d'après l'autonomie annoncée quand elle est connue) et, en charge, durée restante avant la charge complète.
- **Suivre la batterie dans le temps** : courbe sur 1, 7 ou 30 jours au choix, niveau et heure au survol, ligne coupée quand
  le PC ou l'appareil était éteint. Elle monte pendant la charge, dans la couleur de votre choix.
- **Être prévenu** avant la panne (« batterie faible ») et à la fin de la charge, avec les seuils de votre choix.
- **Surveiller sa souris en jeu** (Logitech et Razer) : DPI et fréquence d'interrogation en cours, mis à jour quand vous en changez.
- **Ranger ses appareils** : les renommer, les ordonner, choisir leur pictogramme, masquer ceux qui ne vous intéressent pas.
- **Ne plus interroger un appareil** que la lecture dérange (casque qui se coupe, clavier qui s’éteint).
- **Choisir l'apparence** : panneau automatique (couleur de la barre des tâches), sombre, clair ou transparent ; 20 langues
  (traductions rédigées par une IA, à faire relire), dont l'arabe, le persan et l'hébreu de droite à gauche ; icônes en blanc et infobulle désactivable au choix.
- **L'oublier** : démarrage avec Windows et redémarrage automatique après un plantage, sans fenêtre.

## Appareils pris en charge

La prise en charge peut varier selon le modèle et son micrologiciel : les protocoles des marques ne sont pas officiels.

### Souris

| Marque | Modèles |
|--------|---------|
| Logitech | souris HID++ 2.0 (dont G502 LIGHTSPEED, au pourcentage estimé « ~ » d'après la tension) |
| Razer | souris répondant à la requête de batterie Razer (dont DeathAdder V4 Pro) |
| SteelSeries | Aerox 3 / 3 Gen 2 / 5 / 9 Wireless, Prime Wireless, Rival 3 Wireless (Gen 1 et 2), Rival 650, Rival Pro |
| Glorious | Model O, O-, D, D- Wireless, Model O 2, Model D 2 PRO |
| ASUS ROG | Chakram / X, Gladius II et III (dont Aimpoint), Harpe Ace / Mini / Extreme / II, Keris (Wireless, Aimpoint, II Ace, II Origin), Pugio II, Spatha X, Strix Carry, Strix Impact II et III Wireless |
| LAMZU | Maya, Maya M, Maya X / X V2, Atlantis Mini et OG Champion, Thorn / V2, Tachi / Lite, Inca, Orcus, Paro, Mini |
| G-Wolves | HSK (Pro, Plus, Lite, ACE), HTS, HTX, HTR, HT-S2, HTM Plus, HTXU, Fenrir, VUK, Lycan, WARG |
| Pulsar | X2 V3, X2 V3 eS et autres modèles sans fil |
| ATK / VXE | Dragonfly R1, ATK Zero, souris ATK, VXE et VGN « NK » |
| Keychron | M1, M2, M3, M4, M6, M7 (dont versions mini et 4K), Nape Pro |
| Rapoo | VT0, VT1, VT2, VT3, VT7, VT9 et variantes |
| HyperX | Pulsefire Haste 2 Wireless, Core et Mini |
| Corsair | Sabre V2 Pro, Dark Core RGB Pro SE et autres modèles sans fil |
| MCHOSE | A5 Pro / Pro Max, G3 V2 et autres |
| Attack Shark | R3, V3 Pro, V6, X3 Max, X6 / R1, X11 |
| Autres | AJAZZ, Akko (Dash V9, Air 01), ARDOR GAMING Fury V2, Arbiter Studio Akitsu, AULA (X9 / V9, SC580), Chimera V2, Cherry (MX 3.0S, XTRFY), Cooler Master MM712 / MM731, DARKRIM SHADOW, Darmoshark M3, DAREU, Delux (M800 Pro, M900 Pro), Endgame Gear (OP1w, XM2w), ENDORFY Viro, EWEADN S9 Ultra, Fantech Helios Go XD5, Finalmouse (UltralightX, Starlight X), Hitscan Hyperlight, Incott, Inphic IN10, Kysona, Motospeed X6, MSI (Versa 300, Clutch GM31 / GM41), Niceboy MW400, Ninjutso (Sora V2, Ten), NZXT Lift Elite, Press Play ICARUS V2, Raigor, Redragon, Royal Kludge MG6, Sharkoon SGM50W, Sinowealth, Sprime PM1, VAXEE, WLMouse YING, Wraith W1, ZOWIE (EC-CW, U2, DW), ZYGEN NP-01S V2 |

### Casques, écouteurs et micros

| Marque | Modèles |
|--------|---------|
| Logitech | PRO X 2 LIGHTSPEED, G435 et casques HID++. G435 sur l'ancien récepteur (046D:0ACB) : à activer dans les paramètres, chaque lecture coupe le son et le micro environ 1 s ; non essayé sur du matériel |
| SteelSeries | Arctis 1, 7, 7+, 9, Pro, Pro Wireless, Nova 3P, 5, 7, Pro, Elite, GameBuds |
| HyperX | Cloud (II, II Core, III, III S, Core, Alpha, Alpha 2, Flight, Flight S, Stinger Core) Wireless |
| Razer | BlackShark V2 HyperSpeed, V2 Pro (2020 et 2023), V3, V3 X, V3 Pro, Barracuda Pro |
| JBL | Quantum 350, 360, 520, 610, 650, 850, 950 |
| ASTRO | A20, A50 (Gen 3, 4, 5, X) |
| ASUS ROG | Pelta, Delta II, Cetra Open Wireless |
| Sony | INZONE H5, H9 II, Buds |
| Autres | Corsair (casques sans fil), Jabra, Audeze Maxwell / Maxwell 2, Alienware AW920H, AKG N9 Hybrid, ATK N9, Fractal Scape, MCHOSE V9 Pro 2, MOONDROP GM01 Pro, MAONO PD200W, Poly / Plantronics, Turtle Beach Stealth 700 Gen 3, VGN |
| Bluetooth appairés | AirPods, Beats, Fast Pair, Samsung Galaxy Buds, Nothing / CMF Ear |

### Claviers

| Marque | Modèles |
|--------|---------|
| ASUS ROG | Azoth (Extreme, X), Falchion (RX, Low Profile), Strix Scope II 96, Strix Scope RX TKL |
| MCHOSE | G75, G87, G98, GX87, K87, K99, KX75, UT98, X75, Z75 et variantes |
| ATK / VGN / VXE | Z87, V75X, S99, V98 Pro, N75 Pro, VXE75, V87 |
| Autres | AULA, Rongyuan (dont Akko et MonsGeek), SONiX, Royal Kludge, Redragon Horus Pro, NuPhy WH80, Keychron K5 Max, AJAZZ (AK820 Max Plus, AK992), Semico, BEITONG KP20 / KP40D, claviers VIA / PMO Hub (WAVE 75, Aurora 80, PMO P75, PMO 80) |

### Manettes

PlayStation (DualShock 4, DualSense, DualSense Edge), 8BitDo (Ultimate, Ultimate 2 et 2C, Pro 2, Pro 3, SN30 Pro, SF30 Pro),
GameSir (Nova, Cyclone 2, Cyclone Pro), Flydigi (Vader 5 Pro, Apex 5), Steam Controller, Nintendo Switch Pro.

Manettes PlayStation en Bluetooth : rien n'est envoyé à la manette, pour ne pas couper ses commandes en jeu. Le niveau
n'apparaît qu'en USB, ou si un jeu ou Steam a déjà activé les rapports complets.

### Autres sources

- Tout appareil Bluetooth dont Windows connaît le niveau de batterie, ou qui propose le service Batterie Bluetooth LE.
- Les périphériques HID qui déclarent leur batterie.
- Facultatif : votre téléphone via « Mobile connecté » de Microsoft, et les casques gérés par `headsetcontrol.exe` posé à côté de l'application.

Les manettes Xbox sur récepteur sans fil ne sont pas lues.

Limites et compilation : [`rust/`](rust/README.md).

## Ancienne version C#

La version C# (.NET) a été retirée de ce dépôt. Son code reste consultable dans
[l'historique](https://github.com/zlib2687-art/BatteryTray/tree/a34f646), sans suivi ni correctifs.
Si elle est installée sur votre PC, désinstallez-la avant d'installer la version Rust : les deux ne peuvent pas tourner en même temps.

## Publier sans information personnelle

`powershell -ExecutionPolicy Bypass -File verifier-avant-publication.ps1` cherche, dans les fichiers qui seraient publiés, les
informations propres à votre PC et à votre identité Git.

## Licence

GPL-3.0 (fichier `LICENSE`). Voir `NOTICE.md`. Aucune garantie.
