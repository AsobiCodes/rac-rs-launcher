# RAC-RS Launcher

A small desktop app (Rust, egui) that installs, updates, configures and starts the PC ports of Ratchet & Clank 1, 2 and 3.
Bring your own disc: each game is built on your PC from your own disc image; no game code, sound, music or films are shipped here.

The games (changelog, bug reports): [RAC-RS](https://github.com/AsobiCodes/rac-rs), [RAC-RS 2](https://github.com/AsobiCodes/rac-rs2), [RAC-RS 3](https://github.com/AsobiCodes/rac-rs3)
Project site: https://asobicodes.dev

## Ratchet & Clank 3

Windows only, European (PAL) disc SCES-52456 only, and a graphics card with Vulkan ray tracing (tested on NVIDIA only).
Choose Ratchet & Clank 3, choose your disc image, click **Install**. The launcher downloads the game and its packs (about 30 GB) and shows how much free space is needed.
The packs are locked and open only with your own disc. Models and characters are optional and can be removed on the Packs page.
The same page lets you switch Arsenal Mastery on or off and check for mod updates. The mod starts switched off. Updating it separately requires game version 0.6.2 or later.
At the end the installed files are made smaller, without any loss. You can play at any time.

## Low FPS or slow motion after v0.7 or v0.4?

If R&C 1 v0.7.0 or R&C 2 v0.4.0 runs normally, choose **Dismiss** on the Play tab and use **Play** as usual. Leave compatibility mode off.

1. If the slowdown started after updating, choose **Try once** on the Play tab. Compare the same area and save with a normal launch.
2. If the test helps, close the game and choose **Enable mode**. Press **Play** to launch with that choice. **Turn off** restores normal launches.
3. If you dismissed the notice, you can still change **Settings → Compatibility mode**. The launcher remembers the choice for all profiles of this game version. Other games and later versions keep their normal behavior.

This optional test sets `SKINFF_AVX2=0` for the game process the launcher starts. It requires no reinstall or rebuild. Direct launches through Play.cmd, play.sh or the game executable are unchanged. R&C 1 v0.7.1 and R&C 2 v0.4.1 start without AVX2 skinning by default, so the notice does not appear for them.

### v0.7、v0.4更新後のFPS低下やスローモーション

初代 v0.7.0 または『2』v0.4.0 の動作に問題がない場合は、互換モードをオフのままにしてください。案内の「閉じる」を押し、いつもどおり「プレイ」で起動できます。

更新後に動作が遅くなった場合は「今回だけ試す」を押し、同じセーブデータ、同じ場所で比較してください。改善した場合のみ、ゲームを終了して「有効にする」を押し、次回から「プレイ」で起動してください。「無効にする」で通常の起動に戻せます。案内を閉じた後も「設定」の「互換モード」で変更できます。

この設定は対象バージョンの全プロファイルに適用されます。ランチャーから起動したゲームにだけ `SKINFF_AVX2=0` を指定します。再インストールや再ビルドは不要です。初代 v0.7.1 と『2』v0.4.1 は初期設定でAVX2スキニングを使わないため、この案内は表示されません。

## AVX2 skinning (experimental)

Settings has an **AVX2 skinning (experimental)** checkbox for R&C 1 and R&C 2. It is off by default. **WARNING: on some CPUs it causes extreme slowdown (very low FPS or slow motion). Leave it off unless you have tested it on your PC.**

The launcher starts the game with `SKINFF_AVX2=1` when the box is ticked and `SKINFF_AVX2=0` when it is not, so older game versions (R&C 1 v0.7.0, R&C 2 v0.4.0) also run without it. A `SKINFF_AVX2` you set in your own environment is left alone. Direct launches through Play.cmd, play.sh or the game executable are unchanged.

### AVX2スキニング（実験的）

設定の「AVX2スキニング（実験的）」で初代・『2』向けに切り替えられます。初期状態はオフです。警告：一部のCPUでは極端な速度低下（FPSが非常に低くなる、またはスローモーション）が起こります。ご自身のPCで試して問題がない場合以外はオフのままにしてください。

ランチャーはオンのとき `SKINFF_AVX2=1`、オフのとき `SKINFF_AVX2=0` をゲームに渡します。環境変数 `SKINFF_AVX2` を自分で設定している場合はその値を優先します。

## Language / 言語

The launcher speaks English, French, German, Spanish, Italian and Japanese. Many of the translations were made by machine. The launcher remembers the choice. For a new installation, Japanese selects the Japanese release of [RAC-RS](https://github.com/AsobiCodes/rac-rs-jp) or [RAC-RS 2](https://github.com/AsobiCodes/rac-rs2-jp). Existing installations continue to receive updates from their original repository. The game's own language and your disc region are separate.

表示言語は切り替えられ、選択は次回も保持されます。日本語で新規インストールすると日本語版を取得します。導入済みのゲームの更新元やゲーム内の言語設定は変わりません。ディスクの地域も別に判定します。

| Game / ゲーム | PAL / 欧州 | USA / 北米 | Japan / 日本 |
|---|---|---|---|
| R&C 1 | SCES-50916 v1.00 | SCUS-97199 v1.00 | SCPS-15037 v1.02 (RAC-RS 0.7.0+) |
| R&C 2 | SCES-51607 v1.00 | SCUS-97268 v2.00 (RAC-RS 2 0.2.0+) | SCPS-15056 v1.00 (RAC-RS 2 0.4.0+) |
| R&C 3 | SCES-52456 | - | - |

## Download
Windows: get `rac-rs-launcher-windows-x64.exe` from the [Releases](../../releases) page (the release shows its SHA-256) and double-click it.
Linux (x86-64): it runs Ratchet & Clank 1 and 2; Ratchet & Clank 3 is for Windows only. Get `rac-rs-launcher-linux-x64.tar.gz` from the same page. Open it with your file manager (double-click, or right-click > Extract Here), open the new `rac-rs-launcher` folder and double-click the program `rac-rs-launcher` in it. The archive keeps the "run" permission that a plain download loses, so nothing else has to be set up; `README-first-steps.txt` in the folder repeats these steps and lists what to do if a file manager still refuses to run it (tick "Allow executing file as program" in the file's Permissions, or `chmod +x rac-rs-launcher` in a terminal). The install page asks for your disc image and builds the game with the game's own `setup.sh`; no programming tools and no sudo are needed. The first install puts a copy of the launcher in `~/.local/share/rac-rs-launcher` and an entry "Ratchet & Clank (rac-rs)" in your applications menu, so you can delete the download afterwards. Before Play the launcher checks the system libraries the game opens and, if one is missing, shows the exact install line for your distribution. Needs game version 0.4.1 or newer. The bare program `rac-rs-launcher-linux-x64` is on the release page too: older launchers update themselves from it; you do not need it. Linux support is new, so please report what you find.
The launcher checks for a new launcher and a new game version and asks before it installs either. It updates itself only from this repo.

## Install a game
1. Library, "New install": pick a folder and a game version (default: the newest; older ones from 0.2.1 are installed side by side and stay on that version).
2. The launcher downloads the release from GitHub (checksum checked), then asks for your disc image (.iso, see the table above) and builds the game (about 15 minutes, once).
3. Play.

## Updating and backups
When a new game version is out, the Play page offers it. "Back up your current version first" is ticked by default: the old version is copied next to your install (`<install> (backup vX)`) and listed in the Library as a "Backup". It plays at once, keeps its own saves and settings and is never updated. Big texture packs are shared with the backup by hard links, not copied again (same drive only); if the drive cannot do that the pack is left out. Not enough free space greys the tick out and the update runs without a backup. Delete a backup in the Library ("Delete backup", asks twice, Recycle Bin; Trash on Linux). If an update fails, the error screen offers "Play the backup".
Ratchet & Clank 3 is different: its backup holds your saves and settings only, not the game, so it cannot be started. "Restore these saves and settings" in the Library puts them back.

## Profiles, mods, texture packs
Each install has profiles (the game's options and the active mods). Mods and texture packs are "bring your own pack": add a folder or .zip, or import from your PCSX2 texture folder.
Script mods (for example Arsenal Mastery) are folders with an `omni-mod.json` in them. The format is the one of the game's mod loader OmniLoader, which follows the MIT-licensed mod SDK of [OpenRAC](https://github.com/OpenRAC/OpenRAC); a folder with OpenRAC's `openrac-mod.json` instead is listed too (credit in THIRD_PARTY.md). Put the folder into the install's `mods` folder ("Open mods folder" on the Mods page) and it appears under "Script mods": a switch turns it on or off, and "Mod settings" opens its settings (the mod's own choices, switches, sliders, text fields and key bindings, preset buttons, "Reset to defaults"). The "Load mods" master switch holds all script mods back without losing the per-mod choices. Where the files go: on/off and order are in the profile's `active.txt` (the launcher copies it to `mods\active.txt` when you press Play; a script mod is listed there by the `id` in its omni-mod.json, which may differ from the folder name; a script mod with no line is off); the settings are in `mods\settings.json` (keyed by that id, shared by all profiles of the install). Changes apply the next time the game starts. Needs game version 0.4.0 or newer (older versions grey out the "Load mods" switch with the reason).
Saves: "Open saves folder" opens the install's saves folder (copy `card.bin` between installs, game closed).

## Reporting a problem
"Open log folder" (Game page, sidebar, or Settings > Advanced) opens the folder with `log.txt` selected: attach it to an issue on [AsobiCodes/rac-rs](https://github.com/AsobiCodes/rac-rs/issues). If you already restarted the game, attach `log.prev.txt` too.

## License
Free to use, not open source from version 0.2.2 on: see LICENSE. Versions up to 0.1.13 were GPL-3.0-or-later. The libraries built into the exe and their licences are listed in THIRD_PARTY.md.
