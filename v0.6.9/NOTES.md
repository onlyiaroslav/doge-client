A free, unofficial client for Minecraft: Java Edition 26.3 on Android, based on Starling 0.9.3 and Sunrise. Not a Mojang or Microsoft product. The APK contains no Minecraft files: it downloads them from Mojang on the first start.

## Install

Download `doge-client-0.6.9-arm64-v8a.apk` and open it. Needs a 64-bit phone with Android 8 or newer. If you already have Doge Client, install it on top: worlds and settings stay.

## What's new

**If 0.6.8 closed by itself while loading, this version is for you.**

- **Fixed: the game starts again on phones that use OpenGL**, for example those with a PowerVR GE8320 or GE8322, like the Nokia C32. A line we added in 0.6.8 was refused by their graphics driver, so the game closed at every start. That was our mistake. A new automatic test now stops it from happening again.
- **Arc: the rectangular touchpad can turn.** It has a narrow strip along each side: slide onto one to keep turning, or double tap it to face the other way.

The crash was found thanks to a player who sent us his diagnostics file. We have no phone with that graphics chip, so if yours is one of them, please tell us whether it starts.

## Good to know

- **Chests or shulker boxes look stretched?** Some phones with a Mali graphics chip draw them wrong while Doge Render is on. Turn off Doge Render on the first page of Sunrise Settings. The next version fixes it.
- Mods downloaded with an earlier version need an update on the Official mods page.
- Microsoft sign-in needs an Azure app approved by Mojang. Ours isn't yet, so for now you play offline.
- Two mods that change the same parts of the game can't run together yet: one of them starts.
