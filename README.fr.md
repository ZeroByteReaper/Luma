<p align="center">
  <img src="docs/images/luma.png" width="74" height="74" alt="">
</p>

<h1 align="center">Luma</h1>

<p align="center">
  <strong>Retrouvez sous Windows 11 un menu Démarrer où vous disposez librement vos vignettes.</strong><br>
  Recherchez vos applications en pinyin et gardez vos outils préférés à portée de main.
</p>

<p align="center">
  <img src="docs/badges/version.svg" alt="version v0.16.1">
  <img src="docs/badges/windows.svg" alt="Windows 11 x64">
  <img src="docs/badges/rust.svg" alt="built with Rust">
  <img src="docs/badges/render.svg" alt="UI Direct2D">
  <img src="docs/badges/size.svg" alt="exe 3.61 MiB">
  <a href="LICENSE"><img src="docs/badges/license.svg" alt="license AGPL-3.0-only"></a>
</p>

<p align="center">
  <a href="README.en.md">English</a> ·
  <a href="README.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <strong>Français</strong> ·
  <a href="README.ko.md">한국어</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/menu-dark.gif">
    <img src="docs/images/menu-light.gif" width="860" alt="Luma se déploie depuis le bouton Démarrer. Un halo suit le pointeur, puis le menu se replie vers le bouton.">
  </picture>
</p>

<p align="center">
  <a href="#premiers-pas">Premiers pas</a> ·
  <a href="#démonstrations">Démonstrations</a> ·
  <a href="#questions-fréquentes">Questions fréquentes</a> ·
  <a href="#compiler-à-partir-des-sources">Compiler à partir des sources</a> ·
  <a href="docs/guide.md">Guide en chinois simplifié</a>
</p>

## Premiers pas

**[Télécharger Luma.exe · Windows 11 x64](https://github.com/ZeroByteReaper/Luma/releases/download/v0.16.1/Luma.exe)**

Double-cliquez sur `Luma.exe` pour lancer Luma. L’icône est intégrée au fichier EXE. Aucune installation ni aucun fichier supplémentaire ne sont nécessaires. Vous pouvez aussi [compiler Luma à partir des sources](#compiler-à-partir-des-sources).

Luma prend en charge les 10 langues indiquées ci-dessus. L’option par défaut **Utiliser la langue du système** reprend la langue d’affichage de Windows ou utilise l’anglais si cette langue n’est pas disponible. Pour en changer, cliquez sur le globe en haut du guide. Le choix s’applique immédiatement et s’enregistre indépendamment des options de démarrage. Le mode aperçu ne l’enregistre pas.

Au premier lancement, choisissez comment ouvrir Luma dans **Démarrage**, puis cliquez sur **Commencer**. Pour un premier essai, gardez le menu Démarrer de Windows. Tapez le nom d’une application et appuyez sur <kbd>Entrée</kbd> pour l’ouvrir.

| Option de démarrage | Afficher ou masquer Luma | Clic sur le bouton Démarrer |
| --- | --- | --- |
| Garder le menu Démarrer de Windows (par défaut à la première installation) | <kbd>Ctrl</kbd> + <kbd>Win</kbd> | Ouvre le menu de Windows |
| Remplacer le menu Démarrer | <kbd>Win</kbd> ou <kbd>Ctrl</kbd> + <kbd>Échap</kbd> | Affiche ou masque Luma |

**Une fois le menu remplacé, la touche <kbd>Win</kbd> suffit.** Dans ce mode, <kbd>Ctrl</kbd> + <kbd>Win</kbd> n’ouvre plus Luma. Pour changer de langue ou de mode d’ouverture, cliquez sur la roue dentée en haut à droite et choisissez **Langue, démarrage et guide**. L’option **Quitter Luma** rétablit immédiatement le menu de Windows.

## Pourquoi choisir Luma

- **Chaque vignette garde sa place.** Regroupez le terminal et l’éditeur, donnez une vignette large à l’horloge et réservez un emplacement à votre prochain outil. Vous retrouverez cette disposition à chaque ouverture.
- **Tapez le nom de l’application.** Pour ouvrir la calculatrice, tapez `Calculatrice` ou `calc`, puis appuyez sur Entrée. Retrouvez les nouveautés dans **Ajouts récents** ou cliquez sur **A–Z** pour aller directement à une lettre.
- **Un seul champ pour les applications et les fichiers.** Entrée ouvre l’application sélectionnée. Avec <kbd>Ctrl</kbd> + <kbd>Entrée</kbd>, vous transmettez un nom de fichier à [Arke](https://github.com/Koimsurai/Arke). Luma réutilise l’index de fichiers d’Arke.
- **Le menu se déploie depuis le bouton Démarrer de l’écran actif et s’y replie.** Vous pouvez désactiver l’effet Génie dans **Effets visuels**. Luma ignore cet effet si les animations de Windows sont désactivées.
- **Luma libère les ressources graphiques une fois le menu masqué.** L’interface est dessinée en Rust avec Direct2D et DirectWrite, sans WebView2. Vous pouvez désactiver séparément l’effet de verre, le halo autour du pointeur et le déplacement élastique des vignettes.
- **Vos dossiers sont accessibles depuis la barre du bas.** Ouvrez le Bureau, les Téléchargements, les Documents ou les Images en un clic. Le menu d’alimentation permet de verrouiller le PC, de le mettre en veille prolongée, de l’arrêter ou de le redémarrer.

## Démonstrations

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/search.gif" width="100%" alt="La saisie de jsq trouve la Calculatrice, puis Ctrl + Entrée lance la recherche de 报告.pdf"><br>
      <strong>Recherche en pinyin et par nom de fichier</strong><br>
      Les initiales en pinyin suffisent pour filtrer les applications. Cliquez sur « Rechercher via Arke » pour consulter les résultats d’une recherche de fichiers dans Arke.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/tiles.gif" width="100%" alt="La vignette Paramètres glisse sur le côté au déplacement de la vignette de l’Explorateur de fichiers"><br>
      <strong>Les vignettes font de la place</strong><br>
      Faites glisser une application de la liste de gauche vers un groupe. Un clic droit propose quatre tailles. Relâchez pour enregistrer ou appuyez sur Échap pour annuler.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/glass.gif" width="100%" alt="Le paysage de montagne change quand les curseurs de transparence et de flou se déplacent"><br>
      <strong>Adaptez l’effet de verre à votre bureau</strong><br>
      Deux curseurs règlent séparément la transparence et le flou de l’arrière-plan. Le menu suit le thème clair ou sombre de Windows.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/keys.gif" width="100%" alt="Ctrl et Win sont enfoncées ensemble, puis Win seule une fois le menu remplacé"><br>
      <strong>Choisissez votre raccourci</strong><br>
      Essayez Ctrl + Win avant de décider si le bouton Démarrer doit ouvrir Luma. Le lancement à l’ouverture de session se règle séparément.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="middle">
      <img src="docs/images/genie.gif" width="100%" alt="Luma se déploie depuis le bouton Démarrer et s’y replie en suivant une courbe">
    </td>
    <td width="50%" valign="middle">
      <strong>Effet Génie</strong><br>
      Que le bouton Démarrer soit à gauche ou au centre, le menu se déploie à partir de ce bouton. Quand vous lancez une application ou fermez le menu, il s’y replie en suivant une courbe. Déplacez le curseur de 0,5× à 2,0× pour voir aussitôt le résultat. La vitesse par défaut est de 0,6×.<br><br>
      <strong>Aperçu et vitesse</strong> · Découvrir Luma → Effet Génie<br>
      <strong>Activer ou désactiver</strong> · Roue dentée → Effets visuels → Effet Génie
    </td>
  </tr>
</table>

Ces animations proviennent de la visite guidée de Luma. Pour les revoir, cliquez sur la roue dentée, puis sur **Langue, démarrage et guide → Découvrir Luma**.

### Rechercher des fichiers avec Arke

1. Installez le [gestionnaire de fichiers Arke](https://github.com/Koimsurai/Arke) et ouvrez les paramètres de recherche. Ces instructions correspondent à Arke 0.15.1.
2. Activez la recherche sur tout le PC et sélectionnez au moins un disque local fixe à inclure dans la recherche.
3. Dans Luma, saisissez un nom de fichier ou un mot-clé, par exemple `rapport.pdf`, puis appuyez sur <kbd>Ctrl</kbd> + <kbd>Entrée</kbd>.

Luma ne transmet votre requête à [l’interface en ligne de commande d’Arke](https://github.com/Koimsurai/Arke/blob/v0.15.1/docs/integration.md) que lorsque vous lancez une recherche de fichiers. Arke gère l’index des fichiers et affiche les résultats. La recherche d’applications fonctionne aussi sans Arke.

## Questions fréquentes

<details>
<summary><strong>Comment revenir à ma langue si je ne comprends plus le menu ?</strong></summary>

Ouvrez PowerShell dans le dossier de Luma et exécutez `.\Luma.exe --guide`. Cliquez sur le globe à côté de Luma, en haut à gauche, puis choisissez **Français**. La première option réactive **Utiliser la langue du système**.

Windows fournit les noms des applications. Luma traduit les noms par défaut des groupes de tuiles et conserve ceux que vous avez choisis.

<img src="docs/images/language-menu.png" width="720" alt="Liste des langues à côté de Luma, avec la langue du système en premier">

</details>

<details>
<summary><strong>Comment rechercher les mises à jour de Luma ou désactiver la vérification automatique ?</strong></summary>

Ouvrez le menu de la roue dentée et lancez la vérification en bas, à côté du numéro de version. Un point rouge sur la roue signale une nouvelle version stable. Après avoir lu les nouveautés, vous pouvez demander un rappel dans 24 heures ou ignorer cette version jusqu’à la suivante. Une vérification manuelle retrouve la version ignorée.

La vérification automatique est activée par défaut. Luma consulte [GitHub Releases](https://github.com/ZeroByteReaper/Luma/releases) en arrière-plan 30 secondes après le démarrage, puis toutes les 24 heures. En cas d’échec, aucune alerte ne s’affiche. Pour désactiver cette option, ouvrez **Démarrage** dans le guide, désactivez la vérification automatique et cliquez sur **Commencer** pour enregistrer.

La page de la version sur GitHub s’ouvre uniquement quand vous cliquez sur le bouton. Luma ne télécharge ni n’installe automatiquement les mises à jour. La vérification ne transmet ni fichiers locaux, ni liste d’applications, ni recherches. Les modes aperçu et diagnostic ne contactent pas GitHub. L’état des mises à jour est enregistré dans `updates-v1.json`.

</details>

<details>
<summary><strong>Comment rétablir le menu Démarrer de Windows ou quitter Luma ?</strong></summary>

Dans **Langue, démarrage et guide**, sélectionnez **Garder le menu Démarrer de Windows**, puis cliquez sur **Commencer**. Pour empêcher Luma de se lancer à la prochaine ouverture de session, désactivez **Démarrer avec Windows** et enregistrez ce choix avant de sélectionner **Quitter Luma** dans le menu de la roue dentée.

Si le raccourci ne répond plus, relancez `Luma.exe` pour ouvrir le menu ou exécutez `.\Luma.exe --quit` depuis le dossier du programme pour quitter Luma.

</details>

<details>
<summary><strong>Pourquoi l’application que je viens d’installer n’apparaît-elle pas ?</strong></summary>

Luma suit les modifications des raccourcis du menu Démarrer et des paquets d’applications Windows. La liste se met à jour dès que Windows a enregistré l’application. Vous pouvez aussi cliquer sur la roue dentée et choisir **Actualiser la liste des applications**. Certains logiciels portables sans entrée dans le menu Démarrer peuvent être absents.

</details>

<details>
<summary><strong>Pourquoi le bouton « Rechercher via Arke » est-il absent ?</strong></summary>

Vérifiez dans Arke que la recherche sur tout le PC est activée et qu’au moins un disque est sélectionné. Videz le champ de recherche de Luma, puis ressaisissez votre requête. Luma vérifie les informations d’installation et les dossiers par défaut d’Arke. Une version portable placée ailleurs peut passer inaperçue.

</details>

<details>
<summary><strong>Pourquoi Luma reste-t-il dans le Gestionnaire des tâches une fois le menu masqué ?</strong></summary>

Luma reste à l’écoute du raccourci en arrière-plan et garde en mémoire l’index des applications et les icônes d’origine. Après 3 secondes avec le menu masqué, Luma libère les grandes images bitmap. Au bout de 15 secondes, il libère aussi le cache de mise en page du texte et les calques de l’effet de verre. Une réouverture rapide permet de réutiliser ces ressources.

</details>

<details>
<summary><strong>Où sont enregistrés mes réglages et la disposition des vignettes ?</strong></summary>

Saisissez `%LOCALAPPDATA%\LumaStart` dans la barre d’adresse de l’Explorateur de fichiers. Copiez `layout-v2.json` pour sauvegarder la disposition des vignettes. Des fichiers distincts du même dossier conservent la langue, les réglages d’apparence, le mode d’ouverture et les ajouts récents. Windows gère le démarrage automatique pour votre compte.

</details>

## Compiler à partir des sources

Sous Windows 11 x64, installez la version stable de Rust avec la chaîne d’outils MSVC et les outils de compilation Visual Studio C++ Build Tools avec le SDK Windows. Exécutez les commandes suivantes dans PowerShell à la racine du projet.

```powershell
cargo test --release --locked
cargo build --release --locked
.\target\release\Luma.exe --guide
```

## Documentation et retours

<a href="docs/images/menu-light.png">Thème clair</a> · <a href="docs/images/menu-dark.png">Thème sombre</a>

[Guide en chinois simplifié](docs/guide.md) · [Compatibilité et diagnostic en chinois simplifié](docs/guide.md#兼容性与诊断) · [Licences des composants tiers](THIRD-PARTY.txt)

[Contribuer](CONTRIBUTING.md) · [Code de conduite](CODE_OF_CONDUCT.md) · [Signaler une faille de sécurité](SECURITY.md)

Pour signaler un problème, précisez les versions de Luma et de Windows, votre mode d’ouverture et les étapes pour reproduire le problème. En cas de défaut d’affichage, indiquez aussi le facteur de mise à l’échelle et les effets visuels activés. Vérifiez que vos captures d’écran et journaux de diagnostic ne contiennent aucune donnée personnelle avant de les partager.

## Star history

[![Luma Star History](https://api.star-history.com/svg?repos=ZeroByteReaper/Luma&type=Date)](https://www.star-history.com/#ZeroByteReaper/Luma&Date)

## Licence

Luma est distribué sous la [licence publique générale GNU Affero, version 3 uniquement](LICENSE) (`AGPL-3.0-only`).
