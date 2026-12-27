# Doge Client

[English](README.md)

Un client **non ufficiale e gratuito** per giocare a Minecraft: Java Edition 26.3 su Android, scritto in Rust
e senza macchina virtuale Java. È un fork di [Starling](https://github.com/starling-client/starling) di JuanLuci
e Vasysik, basato su [Sunrise](https://github.com/sunrise-org/sunrise) e
[Horizon](https://github.com/ludovic111/horizon) di Ludovic Marie.

> Non è un prodotto ufficiale Minecraft e non è approvato da, né associato a, Mojang o Microsoft. L'APK non
> contiene file di Minecraft: serve la tua copia legittima di Minecraft: Java Edition.

**Tutta la documentazione:** [docs/DOGE_CLIENT.md](docs/DOGE_CLIENT.md).

## Scaricare

[**Doge Client 0.6.1 per Android (APK, 101 MB)**](https://github.com/onlyiaroslav/doge-client/releases/download/v0.6.1/doge-client-0.6.1-arm64-v8a.apk)

[![Download dell'APK](https://img.shields.io/github/downloads/onlyiaroslav/doge-client/v0.6.1/doge-client-0.6.1-arm64-v8a.apk?label=download%20dell%27APK)](https://github.com/onlyiaroslav/doge-client/releases)

Serve Android 8 o successivo, a 64 bit. Le altre versioni sono in [Releases](https://github.com/onlyiaroslav/doge-client/releases).
I download li conta GitHub: per contarli l'app non invia nulla.

Domande, idee e problemi: [server Discord](https://discord.gg/Zc86ftzMrz).

## Cosa aggiunge a Starling 0.9.3

- **Doge Turbo** (Impostazioni video > Prestazioni): quando i fotogrammi rallentano o il telefono scalda, il
  mondo viene disegnato meno lontano, con nebbia ed entità al seguito, **senza ricostruire i chunk**. Torna
  indietro da solo. Con il telefono molto caldo abbassa anche il limite di FPS. Modalità: Off, Fluido, Estremo.
- **Preset Doge Estremo**: tutte le ottimizzazioni attive, Turbo su Estremo, pioggia e neve non disegnate.
- **Mod Java dal telefono**: apri un `.jar` Fabric, NeoForge, Forge o Quilt con Doge Client e il suo contenuto
  viene convertito sul telefono.
- **Build ottimizzata** (profilo `doge`, thin LTO).
- **Schematiche**: apre file `.litematic` e `.schem` (menu di pausa > Schematiche) e mostra nel mondo i
  blocchi ancora da mettere, trasparenti; rosso il blocco sbagliato, giallo quello girato male. Si sposta, si
  ruota, si taglia a strati e conta i materiali. Non piazza blocchi da sola.
- **Mod ufficiali**: Cheat e OpSec **non fanno parte del gioco**. Sono due mod separate (`official-mods/`), che chi
  vuole scarica dalla pagina *Mod ufficiali* del launcher. I cheat sono tutti spenti all'inizio e su un server non
  partono finché il giocatore non dichiara che quel server li permette.
- **Mod del catalogo**: le mod native di Sunrise e Starling si installano dal launcher, già compilate per questa
  versione quando ci sono.
- **Login**: solo Microsoft (con la tua app Azure, approvata da Mojang) e offline.
- **Tema Doge Gold** nel launcher e nei menu, e il gioco dell'osso mentre si scaricano i file.

## Mod Java: cosa funziona

| Si converte | Non si converte |
|---|---|
| blocchi, oggetti, ricette, loot, tag, texture, generazione del mondo | tutto ciò che fa il codice Java: mixin, macchinari, mob nuovi, schermate, HUD |

Il gioco dice cosa è stato convertito e cosa no. Per una mod fatta solo di codice serve una riscrittura in Rust.

## Limiti attuali

- **Accesso Microsoft non configurato**: un fork non può usare la registrazione di Starling o Sunrise e serve
  una app Azure propria approvata da Mojang (`docs/forking.md`). Si gioca offline e sui server offline.
- **Mod native**: si installano solo quelle già compilate per la versione del gioco che hai; non c'è un server che
  compila le altre a richiesta.

## Come è fatto

L'idea, le scelte e le prove sul telefono sono di Iaroslav Derevenskikh. Gran parte del codice aggiunto a Starling è
scritta da Claude, l'IA di Anthropic, sotto la sua guida.

## Compilare

GitHub: **Actions > Doge Client APK > Run workflow**, poi scarica `doge-client-apk`. In locale servono Rust con
`rust-src`, il target `aarch64-linux-android`, cargo-ndk, Android SDK (platform 36, build-tools 35.0.0, NDK r28c)
e JDK 25:

```sh
python packaging/android/build_apk.py --profile doge
```

## Licenza

[PolyForm Shield con i Sunrise Additional Terms](LICENSE): il fork resta gratuito, senza pubblicità e con il
codice pubblico. Vedi [LICENSING.md](LICENSING.md) e [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). La guida
originale è in [docs/STARLING_README.md](docs/STARLING_README.md).
