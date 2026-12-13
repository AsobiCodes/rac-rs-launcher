RAC-RS Launcher for Linux - first steps
=======================================

You have already unpacked this folder. Now:

1. Double-click "rac-rs-launcher" (the file without an ending, next to this text).
   The launcher window opens. Nothing is installed on your system by this.
2. Use the flags at the top left to pick English or Japanese. This also chooses the source of new downloads. Existing installations keep their update source. Then open Library > New install > Download the game.
   Choose your own disc image (.iso) and press Install. Both current editions accept these discs.
   R&C 1 (0.7.0 or newer)    PAL v1.00, USA v1.00, Japan v1.02
   R&C 2 (0.4.0 or newer)    PAL v1.00, USA v2.00, Japan v1.00
   The game is built on your PC once. It takes 15 to 30 minutes; keep the PC plugged in and awake.
   No programming tools and no sudo are needed.
3. When it says "Ready to play", press Play.
   Next time start "Ratchet & Clank (rac-rs)" from your applications menu. That entry is made by the tick "Add the
   launcher to the applications menu" on the install page (on by default; "Add to applications menu" in the install's
   settings does it later). It puts a copy of the launcher in ~/.local/share/rac-rs-launcher, so you can delete this
   folder afterwards. Without it, keep this folder and start rac-rs-launcher from it.

Low FPS or slow motion after v0.7 in R&C 1 or v0.4 in R&C 2?
If the game runs normally, leave compatibility mode off and use Play. Otherwise, choose Try once to
launch without AVX2 skinning. Only choose Enable mode if the test helps. Turn it off again in Settings.

If double-clicking does nothing, or the file manager says it cannot open the file
-----------------------------------------------------------------------------
- Ubuntu, Fedora, GNOME Files: right-click rac-rs-launcher > Properties > Permissions >
  tick "Allow executing file as program" (or "Execute"), close the window, double-click again.
- KDE, Dolphin (also the Steam Deck in Desktop Mode): right-click > Properties > Permissions >
  tick "Is executable", press OK, double-click again. If Dolphin asks "Execute", choose Execute.
- Any system, with a terminal: open a terminal in this folder (right-click on empty space > Open in Terminal) and type
      chmod +x rac-rs-launcher
      ./rac-rs-launcher

If the window never appears
---------------------------
Start it from a terminal as above: the last lines say what is missing. A missing system library is installed with
your distribution's package manager, for example:
      Ubuntu / Debian:  sudo apt install libxkbcommon-x11-0 libvulkan1
      Fedora:           sudo dnf install libxkbcommon-x11 vulkan-loader
      Arch:             sudo pacman -S libxkbcommon-x11 vulkan-icd-loader
      Steam Deck:       these libraries are part of SteamOS: use Desktop Mode (Steam button > Power > Switch to Desktop)
                        and the latest SteamOS update (Settings > System); do not install packages by hand

R&C 1    https://github.com/AsobiCodes/rac-rs
R&C 2    https://github.com/AsobiCodes/rac-rs2
Launcher page: https://github.com/AsobiCodes/rac-rs-launcher

日本語版の使い方
================

1. 展開したフォルダー内の「rac-rs-launcher」をダブルクリックします。
   左上の日本国旗をクリックすると表示が日本語に切り替わります。選択は次回も保持されます。
   国旗は新規インストール時のダウンロード元にも反映されます。導入済みのゲームの更新元は変わりません。
2. 「ライブラリ」から「新規インストール…」を選び、保存先を指定し「ゲームをダウンロード」を押します。
   お持ちのディスクから作成した.isoファイルを選択し、「インストール」を押します。
   両方の最新版が以下のディスクに対応します。
   ラチェット＆クランク1（0.7.0以降） 欧州 v1.00、北米 v1.00、日本 v1.02
   ラチェット＆クランク2（0.4.0以降） 欧州 v1.00、北米 v2.00、日本 v1.00
   初回は約15～30分かかります。電源を接続し、スリープさせないでください。
3. 「準備完了」と表示されたら「プレイ」を押します。「アプリ一覧にランチャーを追加」を有効にした場合、
   次回からアプリ一覧の「Ratchet & Clank (rac-rs)」で起動できます。無効にした場合はこのフォルダーを残してください。

初代 v0.7 または『2』v0.4 更新後にFPSが低下したり、動作がスローモーションになったりした場合のみ
「今回だけ試す」でAVX2スキニングを無効にして起動してください。改善した場合は「有効にする」を
押してください。「設定」から無効にできます。問題なく動く場合はオフのまま「プレイ」を押してください。

起動しない場合はファイルのプロパティで実行権限を確認してください。このフォルダーで端末を開き、
次のコマンドを順番に実行することもできます。

    chmod +x rac-rs-launcher
    ./rac-rs-launcher

Steam Deckではデスクトップモードに切り替え、SteamOSを最新版に更新してください。

ラチェット＆クランク1    https://github.com/AsobiCodes/rac-rs-jp
ラチェット＆クランク2    https://github.com/AsobiCodes/rac-rs2-jp
ランチャー              https://github.com/AsobiCodes/rac-rs-launcher

Noto Sans JP — SIL Open Font License 1.1 (OFL-NotoSansJP.txt)
