# Pigeon (Horizon)

**English** · [Русский](README.ru.md)  
[Download Pigeon (Horizon) for Horizon 26.3](https://github.com/dotaisdeath/Pigeon-Horizon/releases/download/v0.4.0/Pigeon-Horizon.hmod) · [Release notes](https://github.com/dotaisdeath/Pigeon-Horizon/releases/tag/v0.4.0)

Give a pigeon some wheat seeds and it sings for 19.6 seconds. When the song ends, the bird follows you. Stop near a fence and it may hop onto a post.

This is a native Rust mod for Horizon. It includes English and Russian item and entity names.

## Install

Tested with Horizon Launcher 0.2.110 and Horizon 26.3 Nightly `nightly-2026-11-22-f1bb66f` on Windows. The mod uses API 0.2 and pins the Horizon revision in [its manifest](pigeon_horizon/horizon-mod.toml).

1. Choose a Horizon instance and close the game. Use a fresh world for v0.4.0. The internal ID changed to `pigeon_horizon`, and older birds and eggs do not migrate automatically.
2. In the launcher's GitHub mod installer, paste `https://github.com/dotaisdeath/Pigeon-Horizon`. For manual installation, download the **.hmod** above and save it as `horizon-native-mods/pigeon_horizon.hmod` inside the instance. Use one installation method.
3. Enable the mod and build the native mods for that instance. Only approve native code you trust. Start the game and check **Mods → Pigeon (Horizon)**. The launcher may display the internal ID for a manually copied file.

If the mod appears in the launcher but is missing in the game, check the folder name and rebuild. The launcher looks for native packages in `horizon-native-mods`. For diagnostics, see `logs/latest.log` in the instance. To uninstall, close the game, back up your world, remove the package and rebuild the instance.

## Find a pigeon

- Look for flocks of two to four in plains, sunflower plains and meadows. In Creative, search for **Pigeon Spawn Egg**.
- Hold seeds to attract a bird. Right-click it to feed it. The first player to feed it becomes its owner. Other players can still trigger the song.
- Leave two air blocks above a nearby fence post. Stand still for a few seconds. Walk away to call the bird down.

With commands enabled, try these in a new world.

```mcfunction
/summon pigeon_horizon:pigeon
/give @s minecraft:wheat_seeds 16
/give @s pigeon_horizon:pigeon_spawn_egg
```

For multiplayer, use the same build on the host and all clients. A player arriving mid-song sees the current gesture. Audio starts when the bird is fed. Local multiplayer was tested on an earlier build. Dedicated servers and internet play are unverified.

## Work with the source

The release contains the Rust source, 178 processed animation frames and one audio track. Git keeps the code and small assets. To restore the frames and sound to a clone, download the v0.4.0 package beside this README and run the following from the repository root with Python 3.11 or newer. The script checks the archive and preserves edited files.

```powershell
python tools/restore_media.py Pigeon-Horizon.hmod
```

Use Horizon's native build tools on the `pigeon_horizon` folder. The launcher supplies the pinned SDK. You can run the companion logic tests independently with Rust 2024.

```powershell
rustc --edition 2024 --test pigeon_horizon/src/flock.rs -o pigeon-tests.exe
.\pigeon-tests.exe
```

The [mask generator](tools/cutout.rs) and [asset pipeline](tools/resources.py) document how the animation was made. Regenerating it from scratch requires the original local clips, FFmpeg, Pillow and Rust. The clips are excluded from the repository.

## Credits

Built for Horizon with OpenAI Codex (GPT-6). The balcony footage comes from [Memeye](https://www.youtube.com/watch?v=Oc3qPLJ12-Y&t=10s). The sound and motion reference come from [Orea Meme's CapCut template](https://www.capcut.com/template-detail/pigeon-singing-meme/7693774056939703573). The mod is independent of the Java mod. No third-party media rights are granted here.

**SHA-256 · v0.4.0**  
`d4c07881d813cb8243868f6d26ccc124c99430bbfc9939b4d7daec201ec930b0`
