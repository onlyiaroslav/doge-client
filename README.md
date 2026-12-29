# Doge Client

A free, **unofficial** client for playing Minecraft: Java Edition 26.3 on Android, written in Rust, with no Java
virtual machine while you play. It is a fork of [Starling](https://github.com/starling-client/starling) by JuanLuci and
Vasysik, built on [Sunrise](https://github.com/sunrise-org/sunrise) and
[Horizon](https://github.com/ludovic111/horizon) by Ludovic Marie.

> Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft. The APK contains no
> Minecraft files: you need your own copy of Minecraft: Java Edition.

## Download

[**Doge Client 1.0 for Android (APK, 102 MB)**](https://github.com/onlyiaroslav/doge-client/releases/download/v1.0/doge-client-1.0-arm64-v8a.apk)

Doge Client 1.0 is on its own base, and its own work is all rights reserved: see the
[release](https://github.com/onlyiaroslav/doge-client/releases/tag/v1.0). The source and the text below are 0.8.0's.

[![APK downloads](https://img.shields.io/github/downloads/onlyiaroslav/doge-client/v1.0/doge-client-1.0-arm64-v8a.apk?label=APK%20downloads)](https://github.com/onlyiaroslav/doge-client/releases)

Needs a 64-bit phone with Android 8 or newer. The first start downloads about 700 MB of game files from Mojang. Other
versions are in [Releases](https://github.com/onlyiaroslav/doge-client/releases). GitHub counts the downloads: the app
sends nothing for that.

Questions, ideas and bugs: [Discord](https://discord.gg/Zc86ftzMrz).

## What it adds to Starling 0.9.3

- **Doge Turbo**: when frames slow down or the phone gets hot, the world is drawn less far, without rebuilding chunks.
  It goes back by itself.
- **Smart Cores**: keeps the game on the phone's fast cores.
- **Free Look**: hold Alt, or a touch button for it, to look around yourself without turning.
- **Schematics**: opens `.litematic` and `.schem` files and shows in the world what is left to build. It places nothing.
- **Java mods on the phone**: blocks, items, recipes, loot, tags, textures and world generation of a Fabric, NeoForge,
  Forge or Quilt `.jar` are converted. A mod's code (mixins, machines, new mobs, screens) is not.
- **Catalog mods**: native mods from the Sunrise registry, already compiled for this version when they can be.
- **Official mods**: mods made by Doge Client's own developers. They are not part of the game: who wants them downloads
  them from the launcher's *Official mods* page.
- Its own look, touch controls, and a small game of fetch while files download.

## Accounts

- **Microsoft**: device code sign-in. The password is typed only on Microsoft's page, and the tokens stay in the app's
  private storage on the phone. The project runs no servers and receives no player data. A public build has no Azure app
  ID yet, because Mojang has to approve ours first.
- **Offline**: a local name for single player and for servers that don't verify accounts.

## How it is made

The idea, the choices and the phone testing are Iaroslav Derevenskikh's. Most of the code added to Starling is written by
Claude, Anthropic's AI, under his direction.

Full documentation: [docs/DOGE_CLIENT.md](docs/DOGE_CLIENT.md). To build the APK as it is released:
`packaging/android/split_build.sh WORK`.

## Licence

[PolyForm Shield with the Sunrise Additional Terms](LICENSE): the fork stays free, without ads, with its source public.
See [LICENSING.md](LICENSING.md) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Starling's own guide is in
[docs/STARLING_README.md](docs/STARLING_README.md).
