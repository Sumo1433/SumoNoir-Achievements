<div align="center">
  <img src="docs/readme-hero.en.jpg" width="100%" alt="SumoNoir Achievements: three themes, the F11 progress list and a 100% checklist over an evening waterfront">
  <h1>SumoNoir Achievements</h1>
  <p>Unlock notifications, a progress list and the game's 100% checklist, right in the game.</p>
  <p>
    <a href="https://github.com/Sumo1433/SumoNoir-Achievements/releases"><img src="https://img.shields.io/badge/version-3.2.2-b88cf0" alt="Version 3.2.2"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-e8bc62" alt="License: MIT"></a>
    <img src="https://img.shields.io/badge/platform-Windows-648ed6" alt="Platform: Windows">
  </p>
  <p><a href="README.ru.md">Русский</a> · <a href="https://github.com/Sumo1433/SumoNoir-Achievements/releases">Download</a> · <a href="CHANGELOG.md">Changelog</a></p>
  <br>
  <table>
    <tr>
      <td align="center">
        <b>☕ Support the project</b><br>
        <sub>The mod is free and made in my spare time. Your support can significantly speed up development.</sub><br><br>
        <a href="https://ko-fi.com/sumonoir"><img src="https://img.shields.io/badge/Ko--fi-Support%20SumoNoir-ff5e5b?style=for-the-badge&logo=ko-fi&logoColor=white" alt="Support SumoNoir on Ko-fi"></a>
        <a href="https://fluxer.gg/DeSYaLzc"><img src="https://img.shields.io/badge/Fluxer-Join%20the%20server-b88cf0?style=for-the-badge" alt="Join the SumoNoir Fluxer server"></a>
      </td>
    </tr>
  </table>
</div>

A Windows mod by **SumoNoir** for the PC ports of GTA VI that load mods from a `mods` folder. When you earn an achievement, a notification pops up with a sound. Press **F11** (**F3** on a fresh LMB setup) to see what you have, when you got it and how far along the rest are.

**My other mod:** [Vice Harbor Butcher](https://github.com/Sumo1433/vice-harbor-butcher), a Dexter mod for GTA 6.

## How it grew

| Version | What it was about |
|---|---|
| **1.0** | The idea: Xbox-style unlock notifications and a progress list, with the achievement icons built into the DLL. |
| **2.0 and 2.1** | Playing it safe: no game art or text inside the DLL any more. Names come as a separate pack, icons are an optional download, the mod got a look of its own. 2.1 keeps its data next to the game's saves. |
| **3.0** | The project opens up: three themes with animation, PlayStation controllers, settings in the game, your own keys and buttons, a 100% tab with the game's checklist, and everything in one DLL again: names, descriptions and icons. |
| **3.1** | The 100% tab reads the game itself: every checklist line has its count, and the share at the top is the loaded game's. Tabs switch smoothly. 3.1.1 gets along with ViceHook and Kerosene. |
| **3.2** | A new look closer to the consoles, recently unlocked, play time from the game, a test notification, and achievements in all 12 languages. |

The full list of changes is in [CHANGELOG.md](CHANGELOG.md).

## What's next

- **Design:** a more polished look for the themes, the list and the notifications.
- **Smoother on weaker PCs:** lighter drawing and animation, so the list stays smooth on modest hardware.
- **Playtime:** how long you have played, in the list.
- **More testing:** on more ports, game builds and saves.
- **Better statistics:** more checklist lines and counts read from the game, and clearer numbers while the game is still loading.

## Contents

- **Explore:** [Three themes](#three-themes) · [100% completion](#100-completion)
- **Get started:** [How it works](#how-it-works) · [Where it works](#where-it-works) · [Installation](#installation) · [Controls](#controls)
- **Reference:** [Settings](#settings) · [Data and backups](#data-and-backups) · [Troubleshooting](#troubleshooting) · [Custom packs and translations](#custom-packs-and-translations) · [Building](#building) · [Credits and license](#credits-and-license)

---

<p><sub>01 / IN THE GAME</sub></p>

## Three themes

Each theme has its own notification, list and sound. Switch between them in the Settings tab: a sample notification shows the change at once.

<p align="center">
  <img src="docs/readme-themes.en.jpg" width="760" alt="Three real notifications without downloaded icons: Own, Xbox style and PlayStation style">
</p>

| Theme | Look | Notification |
|---|---|---|
| Own | Night violet, gold, a star medal, two columns | Bottom centre, rises in |
| Xbox style | Graphite, green, G scores, list with a details panel | Bottom centre, unfolds from a circle |
| PlayStation style | Midnight blue, white, one long list, metal trophies | Top right, slides in from the side |

<details>
<summary>Own · list and animation</summary>

![Own theme: the achievement list and the unlock notification](docs/own-showcase.en.png)

</details>

<details>
<summary>Xbox style · list and animation</summary>

![Xbox style: the list with G scores and the notification](docs/xbox-showcase.en.png)

**Animation**

![Xbox style: opening the list, changing tabs, settings and the notification](docs/xbox-motion.en.png)

</details>

<details>
<summary>PlayStation style · list and animation</summary>

![PlayStation style: the long list with trophies and the notification](docs/playstation-showcase.en.png)

**Animation**

![PlayStation style: opening the list, changing tabs, settings and the notification](docs/playstation-motion.en.png)

</details>

The Xbox and PlayStation themes are the mod's own drawings in the spirit of those consoles. They use no platform logos or fonts. Trophy tiers come from the achievement's score: bronze, silver from 20 G, gold from 40 G.

The pictures are real renders of the mod with sample progress. The background is an illustration.

### Screenshots from the game

Taken in larp 1.3.0 with a real save, CptnTrainer in the same `mods` folder.

| Own | 100% tab |
|---|---|
| ![Own theme: the list in the game](docs/game/own-list.jpg) | ![The 100% tab in the game](docs/game/hundred.jpg) |

| Xbox style | PlayStation style |
|---|---|
| ![Xbox style: the list in the game](docs/game/xbox-list.jpg) | ![PlayStation style: the list in the game](docs/game/playstation-list.jpg) |

| Own | Xbox style | PlayStation style |
|---|---|---|
| ![Own theme: a notification in the game](docs/game/own-toast.jpg) | ![Xbox style: a notification in the game](docs/game/xbox-toast.jpg) | ![PlayStation style: a notification in the game](docs/game/playstation-toast.jpg) |

## 100% completion

![The 100% tab: completion from the save and the checklist in three groups](docs/hundred.en.png)

The big number is the real completion share of **the game you have loaded**, read from the running game and marked "Now in the game". The load menu shows the story share instead, so the two can differ. When the game cannot be read, the number comes from the newest save. It is not the share of achievements in the header.

Below it is the game's own checklist in its three groups: Story & Tasks, Exploration & Activities, and Discovery, 35 lines in all. Each group shows its share of the 100%. Done lines get a check mark. The counts come from the game's own stats, so lines with no achievement behind them have a count too.

| You see | It means |
|---|---|
| `41 / 100` | The count and the goal |
| `50+ / 70` | Only when the game's stats cannot be read: at least 50, the achievement that counts it stops at 50 |
| `? / 100` | Only when the game's stats cannot be read: nothing else tells this count |
| `?` instead of the big number | Neither the game nor a save could be read |

Counts come from the achievements' progress, so a few lines are known and the rest show `?`. Locked achievements that count something show it too, like `90 / 250` stunts. The checklist goals and shares are from [GTABase](https://www.gtabase.com/articles/gta-6/gta-6-100-completion-guide-interactive-checklist).

---

<p><sub>02 / SETUP AND CONTROLS</sub></p>

## How it works

<p align="center">
  <picture>
    <source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="docs/readme-flow.en.mobile.dark.svg">
    <source media="(max-width: 600px)" srcset="docs/readme-flow.en.mobile.light.svg">
    <source media="(prefers-color-scheme: dark)" srcset="docs/readme-flow.en.dark.svg">
    <img src="docs/readme-flow.en.light.svg" width="760" alt="Game progress reaches libHttpClient; SumoNoir Achievements reads the messages and shows a notification">
  </picture>
</p>

The mod reads the progress messages the game passes to libHttpClient and sends them on unchanged. It makes no network requests of its own and never changes your saves.

## Where it works

The mod needs a port that loads DLLs from a `mods` folder and runs the game's own libHttpClient.

| Port | Version checked | Mods folder |
|---|---|---|
| larp | 1.3.0, 1.3.1 | `Larp\mods`, or `mods` beside `larp.exe` |
| Vodka | 0.5.5, 0.6.3, 0.8.1 | `mods` beside `vodka.exe` |
| LarpMoreBetter (LMB) | 0.8.0 | `mods` beside `larp-launcher.exe` |
| MiniXS | 2.1.2 | `mods` beside `MiniXS.exe` |
| larp-amd | 4.6.1 | `bin\mods`, beside `larp.exe` |
| victory-bogdy | 2.0.0 | `mods` beside `victory-amd.exe` |
| JustCity | 0.1.5 | `%LOCALAPPDATA%\JustCity\mods` |
| Jaxe | 2026.12.15.1 | `Jaxe\mods` |

On each of these the mod loads and hears the game. Full play, with the list, notifications and settings, was checked on larp 1.3.0 and Vodka 0.6.3, there also with ViceHook and Kerosene.

This list grows as more ports are checked. If yours is missing and it works, or does not, open an [issue](https://github.com/Sumo1433/SumoNoir-Achievements/issues) with your `achievements.log`.

## Installation

1. Download `Achievements.dll` from [Releases](https://github.com/Sumo1433/SumoNoir-Achievements/releases).
2. Put it into your port's `mods` folder (see [Where it works](#where-it-works)). Create the folder if it is not there.
3. Start the game and load a save.

That is all: names, descriptions in all 12 languages of the menu and the icons are inside the DLL.

After a save loads, the game reports the progress you already have. The mod takes it in quietly, without notifications.

<details>
<summary>Updating and removing</summary>

Updating from an older version: replace `Achievements.dll`. The `achievements` folder and `get-icons.bat` from versions 2.x are not needed any more, delete them: a pack folder beside the DLL would take over from the built-in names. Progress and settings are kept.

To remove the mod, delete `Achievements.dll` from `mods`. Your progress and settings stay in the data folder until you delete it.

</details>

**LarpMoreBetter.** Keep the name `Achievements.dll` so LMB recognizes the mod. Leave LMB's `toasts = auto` to avoid duplicate notifications. New configurations use **F3** because LMB takes screenshots with **F11**. Existing bindings stay unchanged. On first launch without its own `progress.txt`, the mod imports progress from `7952987A/achievements.txt` in LMB's data folder. This file has no unlock dates.

**Native ports.** Suspect Native, victory-bogdy 3.3 and newer, Darner Native and Clancy Native keep the achievements themselves. The mod reads them from the port's `progress.txt`, so leave the port's own achievements on. With `input_hold = auto`, input hold is off there. The port may show its own notification as well. Support is written from the ports' source code and has not been checked in the game yet. Tequila Native, CoinTosser and LarpSandwich Native are not supported yet: the mod loads there, but the list stays without new progress.

**For mod authors.** `Achievements.dll` exports `void achievements_toggle_list(void)`: it opens the list, or closes it when it is open. Call it from any thread.

**WorldSmith.** Put both mods in the same folder. With `input_hold = auto`, Achievements detects WorldSmith and leaves input handling to the trainer. If you renamed the trainer or load it separately, set `input_hold = off` in `config.ini` and restart the game. With input hold off, the game can respond to keys used in the achievement list. Set it to `on` to force input hold.

## Controls

With input hold enabled, the game gets no presses while the list is open. The hints at the bottom follow what you used last: keyboard, Xbox or PlayStation controller.

### Keyboard

| Action | Keyboard |
| --- | --- |
| Open or close the list | <kbd>F11</kbd> (<kbd>F3</kbd> on LMB), or your keys |
| Next / previous tab | <kbd>Tab</kbd> / <kbd>Shift+Tab</kbd> |
| Turn the page | <kbd>PgUp</kbd> / <kbd>PgDn</kbd> |
| Pick a setting | ↑ / ↓ |
| Change it | ← / → |
| Do the action, record keys | <kbd>Enter</kbd> |
| Close | <kbd>Esc</kbd> |

<details>
<summary>Xbox and PlayStation buttons</summary>

| Action | Xbox | PlayStation |
| --- | --- | --- |
| Open or close the list | LB + RB + ↓, or your buttons | L1 + R1 + ↓, or your buttons |
| Next / previous tab | RB / LB | R1 / L1 |
| Turn the page | D-pad ← / → | D-pad ← / → |
| Pick a setting | D-pad ↑ / ↓ | D-pad ↑ / ↓ |
| Change it | D-pad ← / → | D-pad ← / → |
| Do the action, record keys | A | Cross |
| Close | B | Circle |

</details>

Xbox controllers work through XInput. DualSense, DualSense Edge and DualShock 4 are read directly, with no Steam or DS4Windows needed. You can plug a controller in while playing.

### Your own keys

In Settings, pick **List key** and press Enter (A, Cross). Then press one key or up to three together, like **Ctrl+Shift+A**, and let go. Esc cancels.

On their own, Esc, Tab, Enter, Backspace, PgUp/PgDn, the arrows, Ctrl/Shift/Alt and F6 to F10 are taken by the list or by the port, so they work only as part of a combination.

### Your own controller buttons

In Settings, pick **Pad buttons** and press Enter (A, Cross). Let go, then hold 2 or 3 buttons together and let go. Esc cancels.

One button alone is not taken: the game uses them all. L3+R3 and LB+RB+View are not taken either, the game and larp use them. The triggers (LT/RT, L2/R2) cannot be used yet.

---

<p><sub>03 / SETTINGS AND REFERENCE</sub></p>

## Settings

![The Settings tab](docs/settings.en.png)

Everything here also lives in `config.ini` in the data folder. A change in the game is written there at once.

<details>
<summary>All config.ini values and defaults</summary>

| `config.ini` key | Values | Default |
|---|---|---|
| `theme` | `own`, `xbox`, `playstation` | `own` |
| `language` | `auto`, `ru`, `uk`, `en`, `de`, `fr`, `es`, `it`, `pl`, `pt-BR`, `tr`, `zh-CN`, `zh-TW` | `auto` |
| `place` | `auto`, `top-left`, `top`, `top-right`, `bottom-left`, `bottom`, `bottom-right` | `auto` |
| `toast_seconds` | 2 to 15 | `5.5` |
| `scale` | `0.6` to `2.0` | `1.0` |
| `sound` | `on`, `off` | `on` |
| `volume` | 0 to 100 | `80` |
| `hidden` | `hide`, `show` | `hide` |
| `input_hold` | `auto`, `on`, `off` | `auto` |
| `key` | One key or up to three joined with `+`, like `Ctrl+Shift+A` | `F11` / LMB `F3` |
| `pad` | 2 or 3 buttons joined with `+`, like `LB+RB+Down`; PlayStation names work too | `LB+RB+Down` |

`language = auto` follows Windows and falls back to English. `place = auto` puts the notification where the theme wants it. `hidden = show` shows the names of hidden achievements before you unlock them.

</details>

## Data and backups

| How the port runs | Data folder |
|---|---|
| With `LARP_DATA_DIR` set (larp's batch files do this) | `achievements` inside it, usually `Larp\data\achievements` |
| Without it | `%LOCALAPPDATA%\larp\achievements` |

The folder holds `progress.txt`, `config.ini`, `achievements.log`, your own `icons\`, and `progress.backup-*.txt` copies.

**Reset progress** needs a second press within 5 seconds. It first saves a copy, and does nothing if the copy cannot be made. **Bring back progress** loads the newest copy. After either one, the progress the game sends next is taken quietly.

On the first start in a new folder, the mod copies progress, settings and your icons over from the older folder. The old files stay where they were.

## Troubleshooting

Open `achievements.log` in the data folder. The first lines say which folder the mod picked and why.

| Problem | What to check |
|---|---|
| No log at all | The DLL must sit right in `mods`. The port must not be started with `LARP_NO_MODS=1` |
| `libHttpClient imports never bound` | The port does not run the game's libHttpClient, so the mod cannot hear the game |
| `is already taken by another mod` | A conflicting mod sits in `mods`. Keep only one |
| Medals instead of pictures | An `achievements` folder from version 2.x sits in `mods` without icons. Delete it |
| `?` on the 100% tab | The mod cannot read that count. It does not mean zero |

## Custom packs and translations

<details>
<summary>Pack files, translations and icon priority</summary>

The pack is plain text, editable in any editor. Fields are separated by a tab.

```text
achievements\
  list.tsv         id <TAB> 1 if hidden, else 0
  names.en.tsv     id <TAB> name <TAB> description
  names.ru.tsv     the same in Russian; other language tags work too
  icons\5.png      the picture for achievement 5: PNG, JPEG or WebP
  pack.ini         name = what the pack is called
```

The pack inside the DLL is this repository's [pack/achievements](pack/achievements). To change names or pictures, put your own pack in `mods\achievements` or in `pack` inside the data folder: a pack folder takes over from the built-in one. A missing translation falls back to English, then Russian. Pictures in the data folder's `icons` win over everything; a missing picture comes from the DLL.

</details>

## Building

<details>
<summary>Build commands and interface previews</summary>

You need Rust on Windows.

```powershell
cargo build --release
cargo test --release
cargo clippy --release --all-targets
```

The DLL ends up in `target\release\achievements.dll`. To render the interface without the game:

```powershell
cargo run --release --example preview -- out pack/achievements en C:/path/to/icons --animate
```

The icons folder is optional. `--animate` also writes the animations. [render-assets.ps1](docs/render-assets.ps1) builds the README pictures from these renders.

</details>

## Credits and license

Made by **SumoNoir** ([Sumo1433](https://github.com/Sumo1433)). Thanks to the port developers, and to [GTABase](https://www.gtabase.com/articles/gta-6/gta-6-100-completion-guide-interactive-checklist) for the checklist data. Where the pack's texts come from: [CREDITS.txt](pack/achievements/CREDITS.txt).

Code, medal, design and sounds: [MIT](LICENSE), © 2026 SumoNoir. If you use this code, keep the copyright line and the license with it. Game names, characters, places, the achievement texts and the achievement icons inside the DLL belong to their owners. This is an unofficial mod, not tied to Rockstar Games, Take-Two, Microsoft or Sony.
