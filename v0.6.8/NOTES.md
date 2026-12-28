A free, unofficial client for Minecraft: Java Edition 26.3 on Android, based on Starling 0.9.3 and Sunrise. Not a Mojang or Microsoft product. The APK contains no Minecraft files: it downloads them from Mojang on the first start.

## Install

Download `doge-client-0.6.8-arm64-v8a.apk` and open it. Needs a 64-bit phone with Android 8 or newer. If you already have Doge Client, install it on top: worlds and settings stay.

## What's new

A player noticed that FPS go up when the hand isn't on the screen (F5 or F1). He was right, and it led us to work the GPU was doing for nothing:

- **Fixed:** in every world, the game got the picture's depth ready for a screen effect that only a few resource packs have. So on every frame it kept the depth of the whole screen in memory, and in first person it also cleared all of it just to draw your hand. Now it does that only if a pack really has the effect.
- **New, to try: Skip Behind the Hand (Experimental).** It leaves out the part of the world your hand covers. Same picture. It's off, because on our PC it made no difference; phones may be different. Sunrise Settings, first page, Doge Boost.

We compared the picture pixel by pixel on a PC with an empty hand and with 19 different items, and nothing changed. We can't measure a phone's GPU ourselves, so we'd like your numbers: FPS in 0.6.7 and in 0.6.8, same place, same settings.

## Good to know

- Mods downloaded with an earlier version need an update on the Official mods page.
- Microsoft sign-in needs an Azure app approved by Mojang. Ours isn't yet, so for now you play offline.
- Two mods that change the same parts of the game can't run together yet: one of them starts.
