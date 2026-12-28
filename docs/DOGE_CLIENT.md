# Doge Client: how it works

For players, for programmers, and for whoever continues the work. Version 0.8.0.

**Author:** Iaroslav Derevenskikh. Most of the code is written with Claude, Anthropic's AI, under his direction.

1. [In short](#1-in-short)
2. [Where it comes from, and its rules](#2-where-it-comes-from-and-its-rules)
3. [Versions](#3-versions)
4. [Installing](#4-installing)
5. [Accounts and Microsoft sign-in](#5-accounts-and-microsoft-sign-in)
6. [Title screen and theme](#6-title-screen-and-theme)
7. [Touch controls](#7-touch-controls)
8. [Schematics](#8-schematics)
9. [Official mods](#9-official-mods)
10. [Performance](#10-performance)
11. [Java mods and native mods](#11-java-mods-and-native-mods)
12. [Languages](#12-languages)
13. [Files on the phone](#13-files-on-the-phone)
14. [How the code is made](#14-how-the-code-is-made)
15. [Which file to change](#15-which-file-to-change)
16. [Building the APK](#16-building-the-apk)
17. [Signing and releasing](#17-signing-and-releasing)
18. [Testing](#18-testing)
19. [What is tested and what is not](#19-what-is-tested-and-what-is-not)
20. [When something goes wrong](#20-when-something-goes-wrong)
21. [Mistakes already solved](#21-mistakes-already-solved)
22. [Continuing the work](#22-continuing-the-work)

## 1. In short

Doge Client is a **free, unofficial** client to play **Minecraft: Java Edition 26.3 on Android**. The game is written in
Rust, so no Java virtual machine runs while you play.

| | |
|---|---|
| Android identifier | `io.github.onlyiaroslav.dogeclient` |
| Version | 0.8.0 (code 18) |
| Minecraft | Java Edition 26.3 |
| Android | 8.0 (API 26) or later, 64-bit phones (`arm64-v8a`) |
| Made from | Starling 0.9.3 |
| Licence | PolyForm Shield 1.0.0 with the Sunrise Additional Terms |

What it adds to Starling:

- schematics, picked from your Downloads;
- Free Look, and official mods downloaded from the launcher;
- native mods of Sunrise's catalogue, installed from the launcher;
- Doge Render, Doge Logic, Doge Turbo and Smart Cores;
- new touch controls, in Doge, Arc or Bedrock style, and buttons of your own;
- a new title screen, launcher and theme;
- a bone to throw to the doge while the files download;
- Java mods' content converted on the phone;
- its menus in English or Italian.

> Not a Mojang or Microsoft product. The APK holds no Minecraft files: you need a copy of your own.

## 2. Where it comes from, and its rules

**Horizon and Sunrise** (Ludovic Marie) → **Starling** (JuanLuci and Vasysik, the Android version) → **Doge Client**

What the licence asks:

1. The client stays free and without advertising.
2. The code is public.
3. The credits to Starling, Sunrise and Horizon stay visible.
4. Doge Client has a name, an icon and an identity of its own.
5. It uses no service of the other projects (sign-in, updates, telemetry, signing) without permission.

The full texts: `LICENSE`, `LICENSING.md`, `THIRD_PARTY_NOTICES.md`, `docs/forking.md`.

What the code asks:

- **No Mojang files** in the repository: jars, textures, sounds, decompiled code. `.local/` is never uploaded.
- **No code copied** from mods with incompatible licences. Similar functions are written from scratch.
- **Never publish** the signing key or passwords, and never write another project's Microsoft client ID in the code.

## 3. Versions

| Version | What changed |
|---|---|
| 0.1.0 | Fork of Starling 0.9.3, its own identity, Doge Turbo, the Doge Extreme preset, Java mods from the phone |
| 0.2.0 | Doge Gold theme, the bone game, the first schematics |
| 0.3.0 | Sign-in with Microsoft, or offline |
| 0.4.0 | Schematics from Downloads with layers, materials and measures; new title screen and settings; two-thumb controls; languages |
| 0.5.0 | Smart Cores, Doge or Bedrock buttons, key combinations, clear sign-in errors, credits |
| 0.6.0 | The *Official mods* page; the game split into libraries, so native mods install; a simpler launcher |
| 0.6.1 | Letters no longer missing after a frame that is not shown; Smart Cores first in Video Settings; the right names in the texts |
| 0.6.2 | Free Look; official mods in a repository of their own, with new parts for their pages |
| 0.6.3 | Settings no longer stuck while a mod runs; sliders that answer a tap; the Arc touch style; hotbar slots before the stick; schematics seen twice as far, with the next block to place |
| 0.6.4 | Game rules and other buttons before a world opens answer while a mod runs; Arc: the wheel is one touchpad, the stick slides onto Jump and Sprint, place and break from Aim, a still screen beside the wheel, and its own settings |
| 0.6.5 | Doge Render and Doge Logic, on from the start; the Doge UI pack only draws: it no longer relabels settings or turns mob and particle culling off |
| 0.6.6 | Arc: reaching for Jump no longer runs, and its controls take about a tenth of the CPU time to draw |
| 0.6.7 | Arc: a new touchpad (a quarter turn from the middle to an edge, smoothing, flicks, turning round, finer on blocks), a rectangular one to choose, a larger stick, Jump and Sprint higher, buttons that learn the thumbs; card pages for the official mods |
| 0.6.8 | Less work for the GPU in every world: the depth is no longer kept and cleared whole for an effect no pack has; *Skip Behind the Hand* to try |
| 0.6.9 | The game starts again on phones that use OpenGL ES, which 0.6.8 closed at every start; Arc's rectangular touchpad has its turns, one along each side |
| 0.7.0 | A new launcher: one button installs and plays, everything to add is in one place, and plain words in the settings; updates from inside the app; a new logo; chests and shulker boxes right on Mali phones; the world behind the hand is no longer drawn; lighter settings and a quicker touch from the first start |
| 0.7.1 | The graphics settings that run best, given once to whoever updates (`FastStart.java`; the old files stay beside); *Skip Behind the Hand* off again; the app is no longer marked debuggable, which had kept the update card of 0.7.0 from showing. The game's libraries are those of 0.7.0, so its mods stay valid |
| 0.8.0 | The launcher stands in the doge's world, in 3D, and turns to another part of it with every page; four places at the left, the add-ons as tabs, *Picture* (Fast, Balanced, Sharp) beside Play; the same world behind the title screen. *Light Far Chunks*: half of the render distance is real chunks (6 to 16), the rest a light copy, up to 1024. *Whole Screen Resolution*: below 100% the screen's own chip enlarges the picture. The world opens once the land around the player is there, and the first menu's drawing is made before it. Chests draw the quick way again on every phone but those with a Mali |

## 4. Installing

1. Install the APK. If Android asks, allow that app to install others.
2. Open Doge Client, type a name and press **Install and play**. *Use a Microsoft account* signs in first instead.
3. It downloads the original files from Mojang and prepares them on the phone: about **700 MB**, once.
4. Allow access to files if you want them in a folder easy to reach, `DogeClient`.

**Updating:** the launcher and the title screen show a card when there is a new version: **Update** downloads it, checks its
SHA-256 and opens Android's installer. *Settings > Launcher > Updates* looks for one at once. Installing the new APK by hand
over the old one is the same. Worlds and settings stay. If Android reports a conflict, the APK is
signed with another key: copy your worlds **before** uninstalling.

## 5. Accounts and Microsoft sign-in

Open **Accounts**, at the top right of the title screen.

- **Microsoft:** the app shows a code and opens the browser. Only Microsoft sees your password.
- **Offline:** a local name, 1 to 16 letters, digits or underscores. For single player and servers that do not check accounts.

A Microsoft sign-in needs Minecraft: Java Edition on the account, an Xbox profile (sign in once at xbox.com if you have
none), and an Azure app approved by Mojang. Doge Client's own is not approved yet.

To use an Azure app of your own:

1. In Azure: **App registrations → New registration**, account type **Personal accounts only**.
2. Platform **Public client/native**, with `https://login.microsoftonline.com/common/oauth2/nativeclient`.
3. Copy the **Application (client) ID**. It is not a secret, and no client secret is needed.
4. **Authentication → Settings**: turn on **Allow public client flows**.
5. Ask Mojang's approval at <https://aka.ms/mce-reviewappid>, honest about what the client does and which mods it offers.
6. In the app: **Accounts → Add profile → Azure app**, paste the ID, **Save and sign in**.

| Microsoft's error | Meaning | What to do |
|---|---|---|
| `AADSTS70002`, `AADSTS7000218` | The app does not allow public client flows | Step 4 |
| `AADSTS700016` | No such ID for personal accounts | Check the ID and the account type; a new app takes some minutes |

A build with `DOGE_MSA_CLIENT_ID` set carries that ID. Do it only with an ID that is yours, or with its owner's permission
and without sharing the APK. The account's data stays in the app's private storage. The code: `crates/starling-account`.

## 6. Title screen and theme

- **Left:** the logo and the buttons. **Continue** opens your last world.
- **Top right:** account, accessibility, the language of Doge Client's menus, and the buttons of official mods that have one.
- **Bottom:** the doge says Minecraft's splash texts. Tapping it many times does something.

The look is a built-in resource pack, **Doge UI**, on at first. It can be turned off with the other packs, and yours go over
it. Main colours: night `#10111A`, gold `#F2B63A`, cream `#FFF1D6`.

## 7. Touch controls

**H → Controls** in the game, or **Settings → Controls** in the launcher.

| Style | |
|---|---|
| **Doge Client** | Round buttons, made for two thumbs |
| **Arc** | Sprint and Jump in an arc over the stick; a wheel to aim and turn round the attack button; a small menu |
| **Bedrock** | The classic squares, in the classic place |
| **GoyControl** | Fully customised, from Starling |

A button you moved stays where you put it when you change style.

The Doge stick appears under your thumb in the left 42% of the screen and follows it. Past the circle you run; up to the
lock, you keep running by yourself. Dragging from jump, use, attack or sneak also turns the view. A tap on sneak holds it.
Over the hotbar a finger always picks a slot.

In **Arc**, hold **Turn** to keep turning, and drag on **Aim** to look around; a finger slides from one to the other and
back. Tap **Aim** to place, use or hit, and hold it still to break (or to eat and to draw a bow). Push the stick up onto
**Jump** or **Sprint** without lifting your thumb. Only **Sprint** runs then, not a push past the ring. Beside the wheel the screen does not turn the camera. All of this is in
the **H** menu under **Controls**, at the bottom, while Arc is on: slide to jump and sprint, place and break on the wheel,
look from the whole screen, aim speed, turn speed, size and opacity, and what follows.

At 100% of **Aim Speed** a brisk swipe from the middle of **Aim** to an edge turns 90 degrees, and a slow one turns less, to
aim. **Smoothness** spreads a turn over a few frames. With **Flick**, lifting a fast finger lets the view turn on a little.
With **Turn Around**, a double tap on **Turn** faces the other way. **Finer on Blocks** slows a slow finger further while a
block is in reach, never on mobs or players. **Straight Touchpad** is a rectangle in place of the wheel, with a narrow **Turn** along each side. **Learn My Thumbs**
notices a button you keep missing on the same side and lets it answer there too; switched off, it forgets.

The round button attacks and digs. **+** opens use, sneak, drop and inventory, and the tab at the top opens pause, chat and
the rest. Moving the stick, the attack button or the inventory button in **Customize Controls** moves its whole group. In
menus, and on narrow screens, the round buttons come back.

In **Customize Controls**, drag a button to move it and its corners to resize it. **Add** makes your own, which presses up to
3 things together (keys, mouse buttons or game actions, such as `Ctrl` + `Q`), held or as a switch. **Save** keeps a preset
of up to 64 buttons.

## 8. Schematics

A building shown in the world to copy, block by block. It **places nothing** and sends nothing to the server.

1. Pause → **Schematics** → **Choose from Downloads**.
2. Pick `.litematic`, `.schem` or `.schematic` files. `DogeClient/schematics` works too.
3. **Load**, then **Place it here**.

The card at the top left names the **next block**, the nearest one still to place, how far it is and how many are left around
you; that block has a gold box. A tap on the card takes it in your hand, if it is in your hotbar. *Layers* turns the card off.

A see-through block is to be placed, up to 40 blocks away, a red box is a wrong block, a yellow box a right block turned the wrong way.

- **Layers:** all, one, up to here, from here, or where you stand, with a plan from above. With one layer shown, the next comes by itself once
  it is done.
- **Materials:** what you need and what you carry, in blocks, stacks and shulker boxes.
- **Measures:** sizes, volume, corners, centre, chunks, distance.

The place is kept for each world and dimension. Old versions' blocks take today's names; those that no longer exist are
left out and counted.

## 9. Official mods

Mods made by Doge Client's developers.

**Free Look** is in the game and on at first. Hold **Alt** and the camera goes behind you and turns around you, while you
keep facing and walking the same way; let go and your view comes back. On touch, make a button for it: **Customize
Controls → Add → Free Look (Alt)**, held or as a switch. Nothing is sent to the server, but some servers don't allow it:
its switch is on the *Official mods* page.

The others are **not part of the game** and not in the APK.

1. In the launcher, open **Official mods**.
2. **Download** the one you want.
3. **Play**: it is on. **Remove** takes it away.

Each has its explanation on the page and its button in the pause menu. After an update of the app they may need to be
downloaded again: the page says so.

## 10. Performance

**Doge Turbo.** When frames slow down or the phone heats up, the world is drawn less far, without building chunks again, and
comes back by itself. *Smooth* goes down to 60% of your distance, *Extreme* to 35%, never below 3 chunks. On a very hot
phone it also limits FPS to 45, then 30.

**Doge Render** and **Doge Logic.** On from the start, each with a switch (first page of Sunrise Settings, or the launcher's
Video Settings). Doge Render doesn't draw mobs and particles behind walls and builds chests, signs, banners and the like once
instead of each frame; the picture stays the same. Another resource pack than Doge UI turns the first half off, since it can
make walls see-through. On a phone the models kept ready are drawn with the mobs, not from buffers of their own: a Mali-G57
drew those stretched. Doge Logic shares a heavy single player tick among the cores, and only while that is faster. How many
chunks reach the screen in a frame is limited by itself, at most 2 ms of work. In a PC test, 236 mobs behind a wall and 272
chests, Doge Render took a frame's CPU time from 17.0 to 14.9 ms (medians of 5); not measured on a phone yet.

**Smart Cores.** Phones have cores of different speeds. Drawing and the world stay off the slow ones, and chunks and light
leave the fastest one free. No thread is tied to one core. It is on from a first start on phones that have them;
its gain depends on the phone, so play the same place with it off, then on, and compare in the performance page. On a phone with equal cores it is greyed out.

**FPS counter.** Options → Sunrise Settings → Advanced → Performance Overlay: *FPS*, or *FPS and Graph*.

**Doge Extreme preset.** 6 chunks, simulation 5, no clouds, entity shadows or drawn rain, few particles, Turbo on Extreme.

## 11. Java mods and native mods

Open a Fabric, NeoForge, Forge or Quilt `.jar` with Doge Client: blocks, items, recipes, loot, tags, textures and world
generation are converted on the phone, and the game says what came through. What Java code does (mixins, machines, new mobs,
screens) cannot be converted: it has to be written again in Rust.

A native mod is Rust code built for **one build** of the game. **Mods → Install → Play** downloads its library from the
release `mods-<commit>`; if there is none yet, the launcher says so. Of two mods that change the same parts of the game,
only one starts.

## 12. Languages

Doge Client's menus and launcher are in **English**. Italian can be chosen in **Settings → Launcher Settings** or at the top
right of the title screen. Minecraft keeps its own language, in the game's options.

- In the game: `crates/starling-platform/assets/lang/`, keys `starling.*`.
- In the launcher: `crates/sunrise-client/assets/launcher/<code>.txt`, a line for each text, `English = translation`.

A new language is a file in each place and a line in `LANGUAGES` (`crates/sunrise-client/src/doge_language.rs`).

## 13. Files on the phone

In `DogeClient`, or in the app's own folder without the permission.

| File | |
|---|---|
| `saves/` | Worlds. To back one up, close the game and copy its whole folder |
| `resourcepacks/`, `mods/` | Packs and mods |
| `schematics/` | Schematics, and `placement.json` with where they are |
| `options.txt` | Minecraft's options |
| `sunrise-graphics.txt` | Graphics, with `dogeTurbo`, `dogeSmartCores` and `dogeFreeLook` |
| `sunrise-touch.json`, `controls/` | Buttons and presets |
| `doge-language.txt` | `en_us` or `it_it` |
| `performance/` | FPS measures |

## 14. How the code is made

About 1.2 million lines of Rust in some 90 crates, almost all Sunrise's and Starling's.

| Crate | |
|---|---|
| `sunrise-gameplay` | The server: rules, world, saves |
| `sunrise-client-gameplay` | The client: screens, input, packets, schematics |
| `sunrise-gameplay-common` | What both need |
| `sunrise-client-render` | Graphics, options, touch controls, packs |
| `sunrise-client` | Start, launcher, title screen, imports |
| `sunrise-android` | The library that becomes the APK |
| `sunrise-threads` | Threads, priorities, cores |
| `starling-account` | Accounts and sign-in |
| `starling-platform` | Starling's and Doge Client's texts |

`sunrise-gameplay` and `sunrise-client-gameplay` may not use each other. Android-only code does not build on a computer:
check it with `build_apk.py --check`.

- **Schematics.** `schematic.rs` reads the three formats into one; `starling/schematics.rs` compares it with the chunks the
  client already sees.
- **Official mods.** The game holds only `starling/addons.rs`, a list of moments (`tick`, `frame`, `draw`...) that do nothing
  by themselves, and `sunrise-game-data/src/privacy.rs`. The mods are libraries of their own that register when opened. The
  APK carries the SHA-256 of their files (`assets/official-mods.json`) and refuses any other.
- **Smart Cores.** `cores.rs` reads speeds from `/sys/devices/system/cpu` and uses `sched_setaffinity`.
- **Turbo.** Each second it takes the median frame time: over 105% of the budget it goes down, under 70% for 8 seconds up.
- **Theme.** `packaging/doge-ui/make.py` draws every image from scratch, and `world.py` with `world.cpp` the world behind
  the launcher and the title screen: a voxel land path traced into the six faces of a cube.

## 15. Which file to change

`…/starling/` is `crates/sunrise-client-gameplay/src/game/starling/`.

| What | File |
|---|---|
| Moments for official mods | `…/starling/addons.rs`, `crates/sunrise-game-data/src/privacy.rs` |
| Official mods page, downloads | `crates/sunrise-client/src/ha_launcher/official.rs`, `crates/sunrise-client/src/doge_mods.rs` |
| Schematics | `…/starling/schematics.rs`, `crates/sunrise-client/src/schematic.rs` |
| The pages' common look | `…/starling/panel.rs` |
| Title screen, account screen | `crates/sunrise-client/src/title/doge.rs`, `account.rs` |
| Stick, buttons, your own buttons | `crates/sunrise-client-render/src/android_controls/` |
| H menu and button editor | `crates/sunrise-client/src/android_control_ui.rs` |
| Turbo, graphics presets, video options | `turbo.rs`, `graphics_preset.rs`, `graphics_ui.rs` in `crates/sunrise-client-render/src/` |
| Smart Cores | `crates/sunrise-threads/src/cores.rs` |
| Free Look | `…/starling/free_look.rs` |
| What is behind the launcher, its left plate and tabs | `crates/sunrise-client/src/ha_launcher/scene.rs` |
| Launcher pages and theme | `crates/sunrise-client/src/ha_launcher/launcher_pages.rs`, `android_control_theme.rs` |
| Bone game | `…/starling/setup/fetch.rs` |
| Importing files and mods | `crates/sunrise-client/src/import.rs` |
| Version, name, signing | `packaging/android/build_apk.py` |

## 16. Building the APK

You need Rust with `rust-src` and `aarch64-linux-android`, `cargo-ndk`, the Android SDK (platform 36, build-tools 35.0.0, NDK
28.2.13676358), JDK 25, Python 3 and tens of GB of disk.

```sh
# Does it build? No APK
python3 packaging/android/build_apk.py --check

# The APK players get, which opens native mods. Commit first; official mods' source at official-mods/
packaging/android/split_build.sh /a/work/folder

# A test APK in one piece, without mods
python3 packaging/android/build_apk.py --profile fast
```

The APK is `target/android/doge-client-<version>-arm64-v8a.apk`, for the second command in the work folder's `game/`.

## 17. Signing and releasing

Android takes an update only when signed with **the same key**. The certificate's SHA-256:

```
3c8b6e429c2ee487568e2ad172f838042098c3124d7495ad3dbb8cba2bf67ecf
```

The key is not in this repository. It is given with `SUNRISE_ANDROID_KEYSTORE`, `SUNRISE_ANDROID_KEY_ALIAS`,
`SUNRISE_ANDROID_STORE_PASSWORD` and `SUNRISE_ANDROID_KEY_PASSWORD`.

For a new version raise `VERSION_NAME` and `VERSION_CODE` in `packaging/android/build_apk.py`. Each has two releases,
`v<version>` with the APK and `mods-<commit>` with the native mods built for it; `builds.json` in the release `store` lists
the builds served. **Actions → Publish a version** makes them from the branch `release-files`.

## 18. Testing

```sh
cargo test -p starling-account --lib
cargo test -p sunrise-threads --lib -- cores
cargo test -p sunrise-client-render --lib -- android_controls packs graphics
cargo test -p sunrise-client-lib --lib -- doge title schematic import android_control
cargo test -p sunrise-client-gameplay --lib -- starling
```

The real game also runs on Linux without a screen, driven by `sunrise-ctl` (`docs/sunrise-ctl-commands.md`), with files
prepared from your own copy of Minecraft. Use a test folder, never one with real worlds.

On the phone: install over the last version, check worlds and settings, then try the new thing alone. If it breaks, send a
screenshot and **Settings → Diagnostics → Export**.

## 19. What is tested and what is not

- **In the real game on a computer:** schematics in the three formats, the title screen, both button styles, letters after
  frames that are not shown.
- **With automatic tests only:** Smart Cores, key combinations, sign-in errors.
- **On a phone:** starting, the title screen, worlds' menu, sign-in up to Mojang's approval.
- **Not yet:** a full Microsoft sign-in up to a server, and what Turbo and Smart Cores gain on a phone.

## 20. When something goes wrong

| Problem | Try |
|---|---|
| "Microsoft refused your Azure app" | The table in [chapter 5](#5-accounts-and-microsoft-sign-in) |
| Android does not install the APK | Another signature: copy your worlds before uninstalling |
| It stutters | Doge Extreme preset, Turbo on Extreme, 6 chunks |
| It heats up | Limit to 60 FPS, or battery mode |
| The game closes | Settings → Diagnostics → Export ZIP |
| Black or strange graphics | Launcher → Video → change between Vulkan and OpenGL ES |
| Buttons in the wrong place | Editor → back to default |

## 21. Mistakes already solved

- **Missing letters:** a frame that was not shown lost the letters first drawn in it. They are now uploaded all the same, and
  the cache starts over with a new window.
- **Priorities on Android:** in Rust `target_os = "linux"` does **not** include `android`. Code for Linux alone does nothing
  on a phone, without an error.
- **Combinations with the same first key:** Ctrl+Q also pressed the key of another button with Ctrl.
- **An old client ID** used again in silence after a refusal.
- **A full disk while building:** the tests' folder passes 20 GB, and can be deleted.

## 22. Continuing the work

1. Read `CLAUDE.md`, then chapter 15 for the right file, and the code around it.
2. Change only what was asked, in the style that is there.
3. New texts go in English **and** Italian: a test fails when one is missing.
4. Say what you checked and what you did not. Never weaken a test to make it pass.
5. Nothing that could get a player banned turns on by itself.
6. Before an APK: `--check`, the tests of what changed, `python3 tools/check_public_tree.py`, a higher `VERSION_CODE`, and
   `apksigner verify --print-certs`.

To take Starling's updates, add it as `upstream` and merge in a branch of its own. Look first at the files Doge Client
changes most: `android_control_ui.rs`, `android_controls/layout.rs`, `title.rs`, `launcher_pages.rs`, `graphics_ui.rs`.
