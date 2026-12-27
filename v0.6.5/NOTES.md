A free, unofficial client for Minecraft: Java Edition 26.3 on Android, based on Starling 0.9.3 and Sunrise. Not a Mojang or Microsoft product. The APK contains no Minecraft files: it downloads them from Mojang on the first start.

## Install

Download `doge-client-0.6.5-arm64-v8a.apk` and open it. Needs a 64-bit phone with Android 8 or newer. If you already have Doge Client, install it on top: worlds and settings stay.

## What's new

- **Doge Render, on from the start.** Mobs and particles behind walls aren't drawn, and chests, signs, banners and the like are built once instead of every frame. The picture stays the same.
- **Doge Logic, on from the start.** A heavy single player world shares its work among the phone's cores, and only while that is faster. The rules of the game don't change.
- Each has its own switch on the first page of Sunrise Settings and in the launcher's Video Settings.
- **The Doge UI pack got in the way.** With it on, mob and particle culling stayed off even if you had turned them on. That was our mistake, and it's fixed. The pack also no longer touches the text of settings buttons: Minecraft draws them, and Doge only adds the look.

## Good to know

- In our PC test, with 236 mobs behind a wall and 272 chests, Doge Render cut the CPU time of a frame by about 12% (17.0 to 14.9 ms). We haven't measured it on a phone yet. In a world without mobs and chests expect little change.
- With a resource pack of your own, mob and particle culling stay off, because a pack can make walls see-through.
- Mods downloaded with an earlier version need an update on the Official mods page.
- Microsoft sign-in needs an Azure app approved by Mojang. Ours isn't yet, so for now you play offline.
- Two mods that change the same parts of the game can't run together yet: one of them starts.
