# Changelog

## 3.2.2 (December 2026)

- Native ports (#9, #10): Suspect Native, victory-bogdy 3.3 and newer, Darner Native and Clancy Native. These run the game as a PC program and keep its achievements themselves, so the mod now reads them from the port's `progress.txt` and installs no hooks there. What you already have is taken over with its dates.
- Tequila Native, CoinTosser and LarpSandwich Native: no achievements to read there yet, so the mod stays out of the way and says so in its log.
- On native ports `input_hold = auto` means off: the game can respond to keys used in the list.
- For other mods (#7): the DLL exports `achievements_toggle_list`, which opens or closes the list.

## 3.2.1 (December 2026)

- LarpMoreBetter 0.8.0 (#5). New configurations use F3 so F11 stays available for screenshots. On first use, the mod imports existing progress from LMB's `achievements.txt` without showing unlock notifications.
- WorldSmith (#6). With both mods in the same folder, Achievements leaves keyboard and controller input to the trainer. For other setups, set `input_hold = off` in `config.ini` and restart the game.
- Bogdy. The list stays centered when the port stretches the game window.
- Wait for SDL3 gamepad initialization to prevent a startup crash. Short taps on a single list key are less likely to be missed.
- Imported achievements without a date no longer show January 1970.

## 3.2.0 (December 2026)

- New look: Xbox and PlayStation themes much closer to the consoles, ten compact rows a page with a details panel; the own theme keeps its two columns with an English title.
- Recently unlocked: the last five achievements on the All tab; the Unlocked tab goes from newest to oldest.
- Play time from the game itself: total in the header, Jason, Lucia and together on the 100% tab.
- Settings: Test notification shows a sample unlock with its sound.
- A soft glow on unlock; the notification no longer blinks over the open list.
- Achievements and the 100% tab in all 12 languages of the menu: Ukrainian, Spanish, Italian, Polish, Brazilian Portuguese, Turkish and Traditional Chinese join English, Russian, German, French and Simplified Chinese.
- Jaxe: the mod finds the game's saves through `JAXE_DATA_DIR` ([#4](https://github.com/Sumo1433/SumoNoir-Achievements/pull/4), thank you @Nitro112!).

## 3.1.1 (December 2026)

- The list key and the pad work while another mod shows a full-screen overlay, such as ViceHook with Kerosene's crosshair on: the mod no longer takes the overlay for the game window ([#3](https://github.com/Sumo1433/SumoNoir-Achievements/issues/3), found and traced to the cause by @giosci1994, thank you!).
- While the list is open, other mods' overlays are put away, so a crosshair no longer shows over the list; they come back when it closes.
- On Vodka the game no longer gets the pad while the list is open. Vodka reads every pad, Xbox ones too, through SDL3, which the mod now holds as well.

## 3.1.0 (December 2026)

- 100% tab: every line of the checklist now comes from the game's own stats while it runs, so the lines with no achievement show their count too (underwater discoveries, animals, standard weapons and the rest), and counts go on past an achievement's goal up to the checklist's.
- 100% tab: the share at the top is the loaded game's real total, marked "Now in the game". Before it came from the newest save file, which is not the loaded one after loading an older save.
- Optional tasks are out of 101, as the game counts them.
- Switching tabs and pages in the list is smooth: a moving frame is ready several times faster, and the move starts once the new tab shows.

## 3.0.0 (December 2026)

- The mod is called SumoNoir Achievements.
- Everything in one DLL: names and descriptions in five languages and the 54 icons are built in. A pack folder or own pictures beside it still take over.
- Three themes, each with its own notification, list and sound: Own, Xbox style and PlayStation style. Opening, tabs and notifications are animated.
- Settings tab in the game: theme, language, notification place, time, size, sound, volume, hidden achievements, the list key and the controller buttons; reset with a backup and bringing progress back.
- The list key can be one key or up to three held together; the controller combination can be 2 or 3 buttons.
- PlayStation controllers (DualSense, DualSense Edge, DualShock 4) are read directly; the hints follow the last device used.
- While the list is open the game gets no presses, and the closing press does not reach it either. This holds with CptnTrainer installed too.
- 100% tab: the game's completion from its newest save and the game's own checklist in three groups.
- Locked achievements that count something show the count, like 41 / 100.
- Works on more ports: larp, Vodka, MiniXS, larp-amd, victory-bogdy and JustCity.
- Version and author in the DLL's Properties > Details.

## 2.1.0 (December 2026)

- Data goes where larp keeps the saves: `<LARP_DATA_DIR>\achievements` (usually `Larp\data\achievements`) when `LARP_DATA_DIR` is set, read the way larp reads it; `%LOCALAPPDATA%\larp\achievements` otherwise.
- Progress, settings and own icons move over once from the 2.0 folder (or the 1.0 one); the old files stay.
- The log names the data folder and why it was picked.

## 2.0.0 (December 2026)

- The libHttpClient import slots are found by name, in the mapped image or the game's file: any game build works, no exe hash.
- Works only straight with libHttpClient: when another mod already holds the calls, the mod stays off and logs why.
- Language: `config.ini`, else Windows' language (as the game does), else English; 12 languages.
- Hidden achievements stay secret until unlocked (`hidden = hide/show`).
- New look: own palette and emblem, soft shadows, completion ring, unlock dates, filters (Tab / LB+RB+up).
- Gamerscore removed.
- No game texts or art in the DLL: the real names, descriptions and icons moved to a separate content pack; without it the mod shows its own plain names (Russian, Ukrainian, English) and the list says where the pack goes.
- The release archive carries the names in Russian, English, German, French and Chinese (`pack/achievements`); `get-icons.bat` downloads the icons from a separate repository on request.
- The list footer shows gamepad buttons after a gamepad press and keys after a key press.
- The list opens with F11 (larp took F7 for its first-person view in 1.2.5); `key` in `config.ini` changes it.
- Data moved to `%LOCALAPPDATA%\larp\achievements` (1.0 progress and own icons are moved over); `config.ini` for language, hidden, sound, scale, toast time.
- Drawing is pure Rust (text through GDI), so the toast and list render the same in tests and previews.

## 1.0.0 (December 7, 2026)

- First release: Xbox-style toasts and a progress list for larp, read from the game's own `progressUpdate` reports through libHttpClient.
