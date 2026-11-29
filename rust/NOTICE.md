# Notices

Cette version est un portage en Rust de BatteryTray (C#, retiré du dépôt mais consultable dans son historique), distribuée sous la même licence GPL-3.0.

- Protocole de batterie Razer : rétro-ingénierie de la communauté (projet OpenRazer).
- Protocole du casque Logitech PRO X 2 : décrit par la communauté (patch du noyau Linux citant HeadsetControl).
- HID++ (souris Logitech) : spécification issue de la communauté (Solaar, libratbag).
- DPI et fréquence d'interrogation : commandes Razer d'après OpenRazer, fonctions HID++ d'après Solaar.

## Pilotes de marques (`src/brands`)

Portés en Rust des pilotes C# de BatteryTray, eux-mêmes **dérivés de BatteryHub** (« Wireless Battery »), par krisgfx9, publié
sous GPL-3.0 : https://github.com/krisgfx9/Wireless-Device-Battery-Monitor

Chaque fichier indique en tête le fichier d'origine et les sources des protocoles (HeadsetControl, rivalcfg, steel-mouse,
OpenRGB, OpenRazer, HaloBattery de HeyOkay sous licence MIT, pilotes Linux, entre autres). Aucun n'a été essayé sur du matériel
avec cette version ; seul le démarrage de l'écoute des annonces Bluetooth a été essayé sur une vraie radio.

## G435, récepteur 046D:0ACB

Porté de https://github.com/deddroid/logitech-g435-battery (protocole d'après les recherches d'endes), sous licence MIT :

```
MIT License

Copyright (c) 2026 deddroid

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

Dépendance : `windows-sys` (MIT ou Apache-2.0).

Aucun lien avec Razer ou Logitech ; les noms de produits appartiennent à leurs propriétaires.
