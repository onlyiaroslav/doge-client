# Doge Client

**Minecraft: Java Edition 26.3 on Android, written in Rust**, with no Java virtual machine while you play. Unofficial and
free, made by Iaroslav Derevenskikh.

![The title screen](docs/title.jpg)

> Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft. The APK contains no
> Minecraft files: you need your own copy of Minecraft: Java Edition.

## Download

[**Get the latest Doge Client (APK)**](https://github.com/onlyiaroslav/doge-client/releases/latest)

Needs a 64-bit phone with Android 8 or newer. The first start downloads about 700 MB of game files from Mojang. Later
versions arrive inside the launcher.

Questions, ideas and bugs: [Discord](https://discord.gg/Zc86ftzMrz).

## What it does

- **Everything in one window.** Tap the doge in the corner for every setting, with a short tutorial in Help
- **Touch controls you can change.** Four styles, an editor, presets, and layouts from PojavLauncher, Zalith and FoldCraft
- **Mods without leaving the launcher.** Community mods and packs, already compiled for this version when they have code
- **Java mods, in part.** Blocks, items, recipes, loot, textures and world generation of a Fabric, NeoForge, Forge or Quilt
  `.jar` are converted. A mod's code (mixins, machines, new mobs, screens) is not
- **Made for phones.** The first start picks the settings your phone can take, and Doge Turbo draws less far when it gets hot
- **Schematics.** Opens `.litematic` and `.schem` files and shows what is left to build. It places nothing

![The settings window](docs/settings.jpg)

## Accounts and privacy

- **Microsoft**: you type your password only on Microsoft's page, and the tokens stay in the app's private storage
- **Offline**: a local name, for single player and servers that don't verify accounts
- The project runs no servers and receives no player data. The launcher reads its news, its one ad and its mods from this
  repository. The game itself has no ads
- Version 1.0 still has one inherited feature that is not ours: after you sign in with Microsoft, the game tells Sunrise's
  cosmetics service that your account is playing. "Show me as a Sunrise player" in the Extras settings turns that off. The next
  version does not contact that service at all

## Licence

**Doge Client's own work: all rights reserved.** [LICENSE.md](LICENSE.md) says what you may and may not do. Its source is not
published.

Doge Client is built on code by others, which keeps its own licence. Its base is
[Starling](https://github.com/starling-client/starling) 0.9.0 by JuanLuci, Vasysik and the Starling contributors, which is
built on Horizon by Ludovic Marie and its contributors, both under the [MIT licence](LICENSE-MIT.txt). That source is in the
[starling-0.9.0](https://github.com/onlyiaroslav/doge-client/tree/starling-0.9.0) branch. The other components are in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## How it is made

The idea, the choices and the phone testing are Iaroslav Derevenskikh's. Most of Doge Client's own code is written by Claude,
Anthropic's AI, under his direction.
