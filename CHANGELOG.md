# Changelog

## v0.2.2

Changes since v0.1.13

- From this version on the launcher is free to use but no longer open source.
- **Ratchet & Clank 3** can be installed: choose your European (PAL) disc image (SCES-52456) and click Install. Needs Windows and a graphics card with Vulkan ray tracing (tested on NVIDIA only; AMD and Intel are untested). About 30 GB are downloaded. The launcher shows the free space it needs.
- Play lights up when the title and the first level are ready and the graphics for the start are compiled. The rest finishes while you play. An install can be stopped and continued.
- At the end the launcher makes the installed files of Ratchet & Clank 3 smaller, without any loss. You can play at any time.
- **Backups of Ratchet & Clank 3** keep your saves and settings, not the game. You can restore them from the Library.
- **All settings of Ratchet & Clank 3** are on one page, also those that are not in the game's own menu.
- On the new **Packs** page for Ratchet & Clank 3, manage the optional models and characters and switch Arsenal Mastery on or off. Use **Check for updates** to check for an Arsenal Mastery update separately. Keep an older quick save before switching the mod off.
- New look, a page with our videos, and French, German, Spanish and Italian beside English and Japanese. Many of these translations were made by machine.
- **Linux:** runs Ratchet & Clank 1 and 2, as before. Ratchet & Clank 3 is for Windows only.

## v0.1.13

Changes since v0.1.12

- The "Low FPS or slow motion after v0.7 / v0.4?" prompt (Try once / Enable mode / Turn off / Dismiss) stays for R&C 1 v0.7.0 and R&C 2 v0.4.0 installs. Its Try once and Enable mode start the game without AVX2 skinning even when the new checkbox is on.
- New Settings checkbox **AVX2 skinning (experimental)** for R&C 1 and R&C 2, in English and Japanese. It is OFF by default. It lets the game use newer AVX2 CPU instructions for character animation. WARNING: on some CPUs this causes extreme slowdown (very low FPS or slow motion). Leave it off unless you have tested it on your PC.
- The launcher now tells the game explicitly: checkbox on starts it with SKINFF_AVX2=1, checkbox off with SKINFF_AVX2=0, so older game versions (R&C 1 v0.7.0, R&C 2 v0.4.0) also run without AVX2 skinning. If you set SKINFF_AVX2 yourself in your environment, the launcher leaves your value alone.
- Your launcher.cfg from v0.1.12 still loads, with your compatibility-mode choice; the new setting starts off.

## v0.1.12

Changes since v0.1.11

- Low FPS or slow motion after v0.7 in R&C 1 or v0.4 in R&C 2? On the Play tab, choose **Try once** to start without AVX2 skinning. If the game runs normally, use **Play** and leave compatibility mode off.
- If the test helps, choose **Enable mode** for future launches of that game version. Use **Turn off** on the Play tab or change **Compatibility mode** in Settings at any time while the game is closed.
- The notice appears only for R&C 1 v0.7.0 and R&C 2 v0.4.0. **Dismiss** hides it. The setting remains available in English and Japanese on Windows and Linux.

## v0.1.11

Changes since v0.1.10

- Switch between English and Japanese with the flags above the game list. The launcher remembers the selection. It includes Noto Sans JP for Japanese text.
- Install Japanese releases of both games. Changing the launcher language leaves the update source of an existing installation intact.
- Recognize Japanese discs for R&C 1 v0.7.0 and R&C 2 v0.4.0 and newer. Earlier releases show only the discs they support.
- Enabling unified Arsenal Mastery disables its legacy version in the same profile and vice versa. Unified Mastery replaces the legacy download offer on current releases.

## v0.1.10
- New **Menu style** row for the games that have it (RAC-RS 0.6.0 and newer, RAC-RS 2 0.3.0 and newer): Modern 2.0 (the new default), Modern 1.0 (the look of the older versions), Original or Classic. A second row, **Weapon grid** (Honeycomb or Cards), sets how the weapons page is laid out. Older game versions do not show these rows. A folder with no game in it yet counts as a new version, and an installed folder without a VERSION file counts as 0.1.0.
- New **Snow & sand** rows for both games (game versions with the feature): the main row, and the finer ones: snow depth, how fast trenches and melted spots fill back, melt speed, craters, crater size and lifetime, tracks from walking enemies, puffs, how far and how much a blast throws, clouds, reach, and the sand crater collision. The Graphics presets set Snow & sand together with the other Graphics rows.
- New for RAC-RS 2: **Strafe aiming** (Raised, Shoulder or Off) and a **Clouds look** row (one look for every planet, or fitted to each planet's sky). The rows for the HUD shape and for reticle aiming that arrived with the game version 0.2.0 are unchanged.
- The Mods tab shows the two mods that come with each game, **Arsenal Mastery** and **Arsenal Mastery 2016**, with their settings; texture packs and the Achievements tab work as in v0.1.9.
- Small fixes found in review: the help texts of the new rows, and the version check that hides a row an installed game does not have.
- The Linux package is built the same way as for v0.1.9 (the Windows and the Linux download). It has not been tried on a real Steam Deck.

## v0.1.9
- Ratchet & Clank 2 now accepts a second disc: the USA version 2.00 (SCUS-97268, "Ratchet & Clank: Going Commando"). In "New install" and "Disc image" for an R&C 2 game of version 0.2.0 or newer you can pick either the PAL / Europe or the USA image; the launcher tells them apart by size and checks the copy, and the messages name both discs. An R&C 2 install older than 0.2.0 still knows the PAL disc only and says so if you pick the USA image (update the game to 0.2.0 or newer first). When a disc is refused, the message now lists exactly the discs that game version accepts.
- Ratchet & Clank 2 gets its Mods tab. For an R&C 2 install of game version 0.2.0 or newer the tab now works the way it does for R&C 1: it lists the texture packs and script mods in the install's `mods` folder, switches them on and off, and has an "Add" button that takes a folder or a .zip. A folder with PCSX2-style texture files and no mod.json is listed as a texture pack, named after its folder. The packs of the other game are never copied into this install: a pack for R&C 1 on an R&C 2 page says so and points you to the R&C 1 page. A row that cannot be switched on says why (for example "made for another game") before it shows any region note. A mods folder entry the game cannot list (a name with a `#` or spaces at the ends) is named on the page, with the advice to rename it. Older R&C 2 games (0.1.x) show a card saying the tab needs game version 0.2.0. The tab is no longer greyed out on R&C 2. On the Play page the Mods line counts only what the next start really loads (switched on, and made for this game): "2 of 3 used".
- Ratchet & Clank 2 gets its Achievements tab. It shows the game's own list of 47 achievements with their own icons, the totals, the filter and the progress bars, like the R&C 1 tab. A game older than 0.2.0, or one that has not written its achievements file yet, gets a short explanation instead of an empty list.
- Settings for R&C 2: two new rows, "HUD shape" (Square pixels or the PS2 look) and "Reticle aiming" (on or off), which are the game's new options of version 0.2.0. A hand-edited settings file is read the way the game reads it.
- Linux setup: when the build stops because the system lets a program open only 1,024 files at once (Arch, Fedora, SteamOS), the launcher now says so and tells you the one command to run (`ulimit -n 65536`, then start the launcher from that terminal). Before, this showed up as "ALSA is missing" or "libudev is missing", which was wrong. A really missing ALSA or libudev still gets its own hint.
- Mods: a mod folder named like "SCUS-97268 RC2 v.8" (with spaces inside) keeps its on/off switch after the master switch is used. A mod.json that has no "game" line counts for any game, as in the game. Fix: a pack with its own mod.json and a root script manifest (omni-mod.json) is judged by its manifest only when the manifest is a real script mod; a data-only manifest, a manifest inside a PCSX2 folder or a nested manifest no longer lets a pack of the other game slip through. A serial folder written with a backslash is found too.
- "Report a problem" on the Play page now has two links, RAC-RS 1 and RAC-RS 2, one for each game's own issue page (before, it always opened Ratchet & Clank 1's page, also from an R&C 2 install). The SteamOS hint for missing libraries names both pages too.
- R&C 1 installs: nothing changes except the shared Mods-page fixes and the two report links above.
- Everything from v0.1.8 stays.

## v0.1.8
- Fix: clicking a game that is not installed yet (for example Ratchet & Clank 2) opened the whole Library: it listed the installs of the other game and "New install" offered the other game too. Now it opens a page for that game only, with "New install" ready for it. The Library entry at the bottom still shows all installs and the game choice.
- Everything from v0.1.7 stays.

## v0.1.7
- New: Ratchet & Clank 2 (RAC-RS 2). Library > New install now has a "Game" choice: Ratchet & Clank or Ratchet & Clank 2. R&C 2 downloads from its own project page, goes into its own folder (Ratchet & Clank 2), and is set up from your PAL / Europe disc (SCES-51607), the same way as R&C 1. Until R&C 2 is released the launcher says "Ratchet & Clank 2 has not been released yet" instead of an error.
- R&C 2 installs get their own pages: Play and Settings; the Mods and Achievements tabs are shown greyed out (R&C 2 has neither yet). The Settings page lists only the options R&C 2 really has, with R&C 2's own defaults and help texts (no Buy all ammo switch: R&C 2's vendor always has it); Resolution, the Graphics Preset and the key bindings are set in the game. Automatic update checks work for R&C 2 the same way as for R&C 1, against R&C 2's own project page (never R&C 1's); an R&C 1 update is never offered to or applied on an R&C 2 folder, or the other way round. While R&C 2 has no release yet, the check says nothing.
- Several games, one toolchain: when you set up a second game and another install of yours already has its build tools (Rust and Python, about 220 MB), the launcher tells the setup to reuse them instead of downloading them again. Only done for a setup that knows how (R&C 2); the current R&C 1 setup keeps downloading its own.
- Disc check: a disc of the other game now says so (for example "This is the disc image of Ratchet & Clank, but this install is Ratchet & Clank 2") and every message names the discs that game accepts. The set-up page, the file picker and the install title use the name of the game being installed.
- Everything from v0.1.6 stays.

## v0.1.6
- Settings: a new "DLSS preset" row in Screen and HUD for game version 0.5.1 or newer: Auto, M, L, K or J, the NVIDIA DLSS model the game asks for. Auto is the game's own choice (K, the fastest, and L at Ultra performance). It only does something while the Upscaler is DLSS; with FSR or Off it is dimmed with a note. Game 0.5.1 has no row for it in its own menu, so the launcher is where you set it. Older games grey it out and nothing is written to their settings file.
- Settings: a new "Edge smoothing (MSAA)" row for game version 0.5.1 or newer: Auto (the game's default: no MSAA while DLSS or FSR is on, which is faster) or Always 4x. It is dimmed while the Upscaler is Off, because the game then always uses 4x. Set only in the launcher.
- Settings: the game keeps the basic options in its own menu, and the launcher is where you get more control. The page now says so. Underwater look says that from game version 0.5.1 it is set only in the launcher (the game's menu dropped the row), and Waves says that the game's own Water row sets it for you, while the launcher lets you set it on its own (for example Water High without waves).

## v0.1.5
- New: an Achievements tab next to Play, Settings and Mods. It reads the game's achievements file and shows the totals, a filter (all, unlocked, locked), and every achievement with its trophy icon, the date it was unlocked and a progress bar for the ones that count something. Until the game has written the file, the tab says so.
- Settings: new rows for the picture options that came with game version 0.5.0: Fur (Ratchet's fur shader), Fur style (Soft or Fluffy), Metal (shiny metal reflections), Fire (realistic flames and burning buildings) and Smoke (volumetric smoke). They only show for a game that is version 0.5.0 or newer; older games do not get them, and nothing is written to their settings file.
- Settings: every option of the game's own Options menu that lives in its settings file is now on the Settings page too. New rows: Aspect ratio, Render scale, Upscaler (Off, FSR or DLSS), Upscale quality, FPS limit, HUD position and HUD scale (in a new "Screen and HUD" group); Underwater look, Metal reflections, Culling and Supporter drawings; Lock-on strength; Wrench throw, Quick Select pauses the game, Auto-equip gadgets, Start skips cutscenes and Menu style; and a new Controls group with Stick dead zone, Quick Select with the mouse and Button glyphs. Strafe aiming gets the fourth choice Steady. Each row writes the same line the game's menu writes, and rows that another row switches off (Upscale quality while the Upscaler is Off, Metal reflections while Metal is Off) are dimmed with a note. Every row is greyed for a game too old to know it (0.4.1, 0.4.2 or 0.5.0). Key and button binding stays in the game's Options > Controls (the launcher keeps those lines as they are), and camera reversing too (the game keeps it in its save, not in the settings file).
- Presets: the graphics presets (Low, Medium, High) now set Fur, Fire and Smoke the way the game does. A preset leaves your Fur style alone. Changing one picture row by hand no longer switches Fur, Fire or Smoke off by accident.
- Everything from v0.1.4 stays: Linux and Steam Deck fit, the Mod loader card and the Strafe aiming row (now with four choices).

## v0.1.4
- Steam Deck (Gaming Mode) and small screens: the launcher now fits a 1280x800 screen at any scale factor; before, the page was cut off and the Play button was out of view (issue #1). In a small window Play stays visible above the update notice, and the update notice no longer runs past the edge of a narrow window. Desktop windows look the same as before. Not yet tried on a real Steam Deck.

## v0.1.3
- Linux: the download is now `rac-rs-launcher-linux-x64.tar.gz` (a folder with the launcher, a first-steps text and the icon). It keeps the run permission, so after extracting, a double-click starts the launcher; no `chmod` and no "Allow executing as program". The bare `rac-rs-launcher-linux-x64` stays on the release page for the self-update of v0.1.2.
- Linux: the applications-menu entry now starts a copy of the launcher in `~/.local/share/rac-rs-launcher` instead of the file in Downloads, so deleting or moving the download no longer breaks it. A newer launcher is never replaced by an older download; the download itself is never deleted.
- Linux: Play checks the system libraries the game opens (graphics loader, sound, controllers, window and keyboard libraries). A missing one is named with the exact install line for your distribution (apt, dnf, pacman; on SteamOS it says to start the launcher in Desktop Mode and install the latest SteamOS update) instead of a game that silently does not start.
- Linux: the game is started with its run log on, so "Open log folder" always finds `player/log.txt`.
- Linux: the install page estimates the build time from your CPU threads and free memory (for example "about 20 to 30 minutes on this PC (8 CPU threads)") and reminds you to keep the PC plugged in. Windows keeps "about 15 minutes".
- Linux: while the launcher installs, repairs or updates the game it holds a sleep inhibitor (`systemd-inhibit`, or `gnome-session-inhibit` without systemd), so the PC does not go to sleep half way through the build; it lets go when the job ends or is cancelled, and by itself a few seconds after the launcher is gone. A PC without either helper still asks you to keep it awake. Not yet tried on a real desktop or a Steam Deck.
- Linux: "Add to Steam" (for the Steam Deck). Settings > Advanced > Steam puts the game itself (not the launcher) into your Steam library as a non-Steam game, so it starts from Gaming Mode with the controller; the same button takes it out again. The install page has a tick for it too. Steam must be closed first; the old list is saved as shortcuts.vdf.bak. Needs game version 0.4.2 or newer. Not yet tried on a real Steam Deck.
- Linux: Mods > Import from PCSX2 now also looks in PCSX2's Linux texture folders, the Flatpak one included.
- Mod loader updates: the Mods page has a "Mod loader" card that shows which OmniLoader (the library that runs script mods like Arsenal Mastery) is next to the game, looks once per launcher start for a newer one on github.com/AsobiCodes/omniloader (none is published there yet), and installs it with one click ("Update loader"). The loader is only offered when it speaks an interface the installed game supports, the download is checked against its SHA-256 (the release file and GitHub's own checksum must agree), nothing is changed while the game runs, and the old loader is kept next to it as a `.prev` file. "Go back to the previous loader" swaps it back, and "Use the game's own loader" puts back the one that came with the game. A failed check or download changes nothing. Works on Windows (omniloader.dll) and Linux (libomniloader.so). Only offered for game version 0.4.2 or newer (it asks the game which interface it supports; if the game cannot answer, no update is offered); setting up the game again never replaces a newer loader. Downloads are limited in size and must come from the loader's own GitHub page, a stalled connection no longer freezes the buttons, and Play waits while the loader is being changed.
- Settings: the Strafe aiming row has three choices, Raised / Shoulder / Off (game version 0.4.2 or newer for Shoulder; older games grey it out). Raised is the default and the camera of today; Shoulder aims over Ratchet's shoulder; Off turns strafing off. Behind it are the game's two keys, `strafe=on|off` and `aimcam=shoulder`; "Reset to defaults" clears both.
- Windows: the Mods page gets the "Mod loader" card (see above); nothing else changes.

## v0.1.2
- New: Linux (x86-64). Install the game with one click: the launcher downloads the game release, asks for your own disc image (.iso, PAL or USA v1.00) and builds it with the game's own setup.sh. No programming tools and no sudo are needed. Needs game version 0.4.1 or newer on Linux. Linux support is new, so please report what you find.
- The Linux launcher updates itself like the Windows one, keeps several game versions side by side, makes the same backup before an update, and adds an entry for the game to the application menu. Where the system has no file dialog (zenity or kdialog) you type the path to the disc instead of using Browse. The setup page has a tick to use the system's own Rust tools instead of the ones the game downloads.
- Linux: when the game's setup stops, the launcher shows the real reason from setup.sh (a missing system library with the install line for your distribution, a drive that cannot run programs, no internet, and so on) instead of a general internet hint. Cancel stops the whole setup, including the programs it started.
- A backup made on Linux keeps working: the backup's disc path is made absolute, so the backup plays with its own saves and settings straight away.
- Script mods (like Arsenal Mastery) can be updated from the mod's own GitHub page: a mod that names its repository in its omni-mod.json shows "Check for updates" and, when a newer release exists, an Update button. The old version is kept in a `mod_backups` folder next to your mods, your mod settings and on/off choice stay as they were, and a download that fails its checksum changes nothing. "Get Arsenal Mastery" on the Mods page installs the mod (switched off) when you do not have it yet. The new version is used the next time the game starts. Needs game version 0.4.0.
- Fixed: two backups or updates running at the same moment could remove each other's test file and fail; the mod list is now always shown in the same order on every system.
- Windows: no other change you will notice besides the version number.

## v0.1.1
- Updating now offers to back up your current version first. The tick "Back up your current version first" is on by default (the choice is remembered): the old version is copied next to your install, shows up as its own entry in the Library (marked "Backup"), plays at once with its own saves and settings, and never updates. Delete it in the Library when you do not need it ("Delete backup", asks twice, goes to the Recycle Bin, or the Trash on Linux).
- Texture packs are not copied again: when the drive allows it they are shared with the backup (hard links), so a 6 GB pack costs no extra space. On a drive that cannot share files the pack is left out and the backup plays with the original textures.
- If the drive has not enough room, the tick is greyed out with the reason and the update runs without a backup. A backup can be cancelled while it is made: it is removed and the update is not started. If the backup fails, the update is not started and nothing is changed.
- If an update fails after the backup was made, the error screen offers "Play the backup (vX)".
- Script mods (like Arsenal Mastery) show on the Mods page under "Script mods", next to "Texture packs": a switch to turn each on or off, priority arrows, and "Mod settings" with the mod's own settings (switches, choices, sliders and number fields, text fields, key bindings that listen for the next key or mouse button, an "Advanced" group), preset buttons and "Reset to defaults". Values are saved to `mods\settings.json` (kept per install, other mods' and unknown entries are never lost); on/off goes to the profile's `active.txt` by the mod's `id`. A mod whose omni-mod.json has a problem is listed with the reason and cannot be switched on. The "Load mods" switch governs script mods. Needs game version 0.4.0 (older versions grey the switch with the reason). Changes apply the next time the game starts.
- Mod rows put their buttons under the text when the window is narrow, so a long description never runs under them.
- Settings: a new "Mouse speed" row under "Camera speed" (needs game version 0.4.0). From game version 0.4.0 on, Camera speed sets the right stick only and the mouse has its own speed (50 = the mouse speed you had with the default camera speed).
- Settings: a new "Skip intro (go straight to the title screen)" row under Gameplay (On / Off, default Off). It writes `intro=skip` or `intro=play` into the profile's `pc_options.txt`; other lines of the file are kept. Needs game version 0.4.0 (older versions grey it with the reason).
- A small "Support the project" link (a heart) at the bottom of the left column opens the project's Ko-fi page in your browser when you click it. Nothing opens by itself.

## v0.1.0
First release.
- Install the PC port of Ratchet & Clank from your own disc: the launcher downloads the game release from AsobiCodes/rac-rs (SHA-256 checked), asks for your disc image (.iso, PAL or USA v1.00) and builds the game once (about 15 minutes).
- Library of installs: several game versions side by side (from 0.2.1), each keeps its version. Profiles per install, each with its own settings and mods.
- Settings page: the game's options, plus "Graphics quality" presets Low / Medium / High / Custom. High is the game's own default picture; Low and Medium turn the costly options down (draw distance, frame smoothing, HUD sharpness, shadows, water, particles and so on). A preset never touches camera, controls, language, window mode or the graphics system; change any option afterwards and the selector shows Custom.
- Mods page ("bring your own pack"): add a texture pack as a folder or .zip, by drag and drop, or import it from your PCSX2 texture folder. Big packs (6 GB and more) are read and copied in the background with a progress bar and Cancel. Per-pack switches and priority order, plus two master switches, "Load texture packs" and "Load mods", that turn a whole kind off without losing the per-pack choices.
- A pack made for the other disc region is marked: most world textures still match; menus, HUD and text may stay original.
- Options and features an older game version does not have are greyed out (texture packs and the graphics-system choice need game version 0.3.5).
- "Open saves folder" and "Open log folder" (with "Report a problem"): the log folder opens with `log.txt` selected, the file to attach to a bug report.
- Updates: the launcher checks for a new launcher and a new game version and asks before it installs either.
- Windows first; Linux groundwork only (it compiles, there is no Linux install yet).
