# Doge Client: la documentazione completa

*Aggiornata al 26 dicembre 2026, versione 0.5.0 (codice versione 5).*

Questo file racconta tutto il progetto: cosa è, cosa fa, come si usa, come è fatto dentro, come si compila, cosa è stato provato e cosa no. Serve a chi gioca, a chi programma e a qualunque IA che riprenda il lavoro da zero.

**Autore:** Iaroslav Derevenskikh. Codice scritto con l'aiuto di Claude (Anthropic).

## Indice

1. [In breve](#1-in-breve)
2. [Da dove viene e regole da rispettare](#2-da-dove-viene-e-regole-da-rispettare)
3. [Storia delle versioni](#3-storia-delle-versioni)
4. [Installazione e primo avvio](#4-installazione-e-primo-avvio)
5. [Account e accesso Microsoft](#5-account-e-accesso-microsoft)
6. [Pagina iniziale, tema e segreto](#6-pagina-iniziale-tema-e-segreto)
7. [Comandi touch](#7-comandi-touch)
8. [Schematiche](#8-schematiche)
9. [Cheat](#9-cheat)
10. [Privacy (OpSec)](#10-privacy-opsec)
11. [Prestazioni](#11-prestazioni)
12. [Mod Java](#12-mod-java)
13. [Lingua](#13-lingua)
14. [File sul telefono](#14-file-sul-telefono)
15. [Come è fatto il codice](#15-come-è-fatto-il-codice)
16. [Mappa dei file di Doge Client](#16-mappa-dei-file-di-doge-client)
17. [Compilare l'APK](#17-compilare-lapk)
18. [Firma, versioni e GitHub](#18-firma-versioni-e-github)
19. [Provare il gioco](#19-provare-il-gioco)
20. [Cosa è provato e cosa no](#20-cosa-è-provato-e-cosa-no)
21. [Limiti e problemi noti](#21-limiti-e-problemi-noti)
22. [Se qualcosa non va](#22-se-qualcosa-non-va)
23. [Errori già risolti](#23-errori-già-risolti)
24. [Cose da fare](#24-cose-da-fare)
25. [Guida per chi continua il lavoro](#25-guida-per-chi-continua-il-lavoro)
26. [Parole usate](#26-parole-usate)

---

## 1. In breve

Doge Client è un client **gratuito e non ufficiale** per giocare a **Minecraft: Java Edition 26.3 su Android**. Il gioco è riscritto in Rust, quindi non c'è una macchina virtuale Java che gira mentre giochi.

| | |
|---|---|
| Nome dell'app | Doge Client |
| Identificativo Android | `io.github.onlyiaroslav.dogeclient` |
| Versione | 0.6.1 (codice 7) |
| Minecraft | Java Edition 26.3 |
| Android | da 8.0 (API 26), telefoni a 64 bit (`arm64-v8a`) |
| Base | Starling 0.9.3 |
| Licenza | PolyForm Shield 1.0.0 con i Sunrise Additional Terms |

Rispetto a Starling aggiunge:

- schematiche in stile Litematica, scelte dai Download;
- due **mod ufficiali** da scaricare, separate dal gioco: Cheat (16, spenti finché non dici che il server li permette) e OpSec, per la privacy;
- le mod native del catalogo di Sunrise, installate dal launcher;
- Doge Turbo e Core intelligenti per le prestazioni;
- comandi touch nuovi, con stile Doge o Bedrock e pulsanti personali;
- pagina iniziale, impostazioni e tema rifatti;
- lancio dell'osso al doge mentre si scaricano i file;
- conversione sul telefono del contenuto delle mod Java;
- menu di Doge Client in inglese o italiano.

> Doge Client non è un prodotto Mojang o Microsoft. L'APK non contiene file di Minecraft: serve la propria copia legittima.

---

## 2. Da dove viene e regole da rispettare

La catena dei progetti:

**Horizon e Sunrise** (Ludovic Marie) → **Starling** (JuanLuci e Vasysik, versione Android) → **Doge Client**

### Regole della licenza

1. Il client resta **gratuito e senza pubblicità**.
2. Il **codice è pubblico**.
3. I crediti a Starling, Sunrise e Horizon restano visibili.
4. Doge Client ha **un nome, un'icona e un'identità suoi**.
5. Non si usano i servizi degli altri progetti (accesso, aggiornamenti, telemetria, firma) senza permesso.

I testi completi sono in `LICENSE`, `LICENSING.md`, `THIRD_PARTY_NOTICES.md` e `docs/forking.md`.

### Regole sul codice

- **Niente file di Mojang** nel repository: jar, texture, suoni, codice decompilato. La cartella `.local/` non va mai caricata.
- **Niente codice copiato** da mod con licenze incompatibili: OpSec è GPL-3; Android Optimizer è "All Rights Reserved". Le funzioni simili sono scritte da zero partendo da formati e comportamenti documentati.
- **Mai pubblicare** la chiave di firma, le password o il backup che le contiene.
- **Mai scrivere nel codice** l'ID di accesso Microsoft di un altro progetto.

---

## 3. Storia delle versioni

Tutte le versioni portano la data del 26 dicembre 2026.

| Versione | Commit | Cosa è cambiato |
|---|---|---|
| 0.1.0 | `52754612`, `56ec6173` | Fork di Starling 0.9.3, identità propria, Doge Turbo, preset Doge Estremo, mod Java dal telefono |
| 0.2.0 | `dd3f4612` | Tema Doge Gold, gioco dell'osso al posto della pesca, prime schematiche |
| 0.3.0 | `5b64ee04` | 14 cheat con consenso per server, accesso solo Microsoft o offline |
| 0.4.0 | `1c073e9d` | Schematiche dai Download con strati, materiali e misure; pagina iniziale e impostazioni nuove; privacy; comandi a due pollici; totem e mira soft; nuovo menu dei cheat; lingua |
| 0.5.0 | `caae5ad0`, `8955e2fd` | Core intelligenti, stile dei tasti Doge o Bedrock, combinazioni di tasti, errori di accesso chiari, crediti e segreto |
| 0.6.0 | vedi `git log` | Cheat e OpSec fuori dal gioco, nella pagina *Mod ufficiali*; gioco diviso in librerie, quindi le mod native del catalogo si installano; grafica del launcher semplificata |
| 0.6.1 | vedi `git log` | Lettere mancanti dopo un fotogramma non mostrato (schermata d'avvio, accesso, download); il doge al posto della H; Smart Cores in cima a Video Settings, nel launcher e nel gioco; testi con il nome giusto |

Fino alla 0.5.0, da Starling 0.9.3: 279 file toccati, circa 11.500 righe aggiunte e 5.900 tolte. Quasi tutte le righe tolte alla prima versione sono i flussi GitHub di Starling, che a un fork non servono.

---

## 4. Installazione e primo avvio

1. Installa l'APK. Se Android lo chiede, permetti l'installazione da quella app.
2. Apri Doge Client e scegli **Microsoft** oppure **Offline**.
3. L'app scarica i file originali da Mojang e li prepara sul telefono: circa **1,5 GB**, una volta sola.
4. Mentre aspetti puoi lanciare l'osso al doge.
5. Se vuoi una cartella comoda per i file, dai il permesso di accesso alla memoria: nasce la cartella **DogeClient**.

**Aggiornare:** installa il nuovo APK sopra quello vecchio. Mondi e impostazioni restano, perché la firma è la stessa. Se Android dice che l'app è in conflitto, l'APK è firmato con un'altra chiave: **non disinstallare** prima di aver copiato i mondi.

---

## 5. Account e accesso Microsoft

Si apre da **Accounts**, in alto a destra nella pagina iniziale.

- **Microsoft:** l'app mostra un codice, apre il browser e aspetta che tu finisca. La password la vede solo Microsoft.
- **Offline:** un nome locale, da 1 a 16 lettere, numeri o trattini bassi. Vale per giocare da soli e sui server che non verificano l'account.

Per entrare con Microsoft servono:

- Minecraft: **Java Edition** sull'account (la sola Bedrock non basta);
- un profilo **Xbox**: se manca, entra una volta su xbox.com;
- un'app Azure accettata da Microsoft e approvata da Mojang.

### L'app Azure

Ogni client deve presentarsi a Microsoft con un proprio **ID applicazione (client)**. Doge Client non ne ha ancora uno suo approvato.

Come crearla:

1. In Azure apri **Registrazioni app → Nuova registrazione**.
2. Nome: `Doge Client`.
3. Tipi di account: **Solo account personali**.
4. Piattaforma: **Client pubblico/nativo (per dispositivi mobili e desktop)**, con URI `https://login.microsoftonline.com/common/oauth2/nativeclient`.
5. Premi **Registra** e copia l'**ID applicazione (client)**. Non è un segreto.
6. In **Autenticazione → Impostazioni** metti **Consenti flussi client pubblici** su **Sì** e salva.
7. Chiedi l'approvazione a Mojang dal modulo <https://aka.ms/mce-reviewappid>, dicendo con onestà cosa fa il client, cheat compresi.
8. Nel gioco: **Accounts → Add profile → Azure app**, incolla l'ID e premi **Save and sign in**.

Non serve nessun "segreto client".

### Errori di Microsoft

| Codice | Vuol dire | Rimedio |
|---|---|---|
| `AADSTS70002`, `AADSTS7000218` | L'app non è segnata come "mobile" | Punto 6 qui sopra |
| `AADSTS700016` | Microsoft non trova quell'ID per gli account personali | Controlla l'ID e il tipo di account; se l'app è appena nata aspetta qualche minuto |

Dalla 0.5.0 l'errore mostra il codice, l'ID usato e il pulsante **Cambia ID**.

### Build personale e build pubblica

- **Pubblica:** nessun ID dentro. Ognuno mette il proprio.
- **Personale:** compilando con la variabile `DOGE_MSA_CLIENT_ID`, l'ID entra **solo in quell'APK** e mai nel codice. In quella build il pulsante "Azure app" sparisce. Va usata solo con il permesso del proprietario dell'ID e **non si condivide**.

I dati di accesso stanno nella memoria privata dell'app, nella cartella `accounts`. Il codice è in `crates/starling-account`.

---

## 6. Pagina iniziale, tema e segreto

- **Colonna a sinistra:** logo e pulsanti. **Continue** riapre l'ultimo mondo.
- **In alto a destra:** account, accessibilità, lingua dei menu di Doge Client e, se è installata, OpSec.
- **In basso:** il doge dice le frasi di Minecraft in un fumetto.
- **Crediti:** nelle impostazioni del launcher e nella pagina dei crediti del gioco.

**Il segreto:** tocca **7 volte** il doge seduto. Saltella, partono i coriandoli e per 14 secondi appare il messaggio di ringraziamento di Iaroslav.

La grafica è un pacchetto di risorse integrato, **Doge UI**, acceso al primo avvio. Si può spegnere dalla pagina dei pacchetti come tutti gli altri, e i pacchetti del giocatore ci vanno sopra. Senza Doge UI torna la pagina di Minecraft.

I colori principali: notte `#10111A`, oro `#F2B63A`, crema `#FFF1D6`.

---

## 7. Comandi touch

Si regolano da **H → Controls** in gioco, o da **Settings → Controls** nel launcher.

### I tre stili

| Stile | Com'è |
|---|---|
| **Doge Client** | Pulsanti tondi, pensati per due pollici |
| **Bedrock** | I quadrati classici, al posto classico |
| **GoyControl** | Tutto personalizzato, ereditato da Starling |

Passando da Doge a Bedrock e viceversa, un tasto che hai spostato **resta dove l'hai messo**.

### La levetta Doge

- Appare sotto il pollice nel 42% sinistro dello schermo.
- Se il dito va lontano, il cerchio lo segue.
- Al centro c'è una zona di riposo: il pollice fermo non ti muove.
- **Oltre il cerchio** corri.
- **In alto fino al lucchetto**, poi lascia: continui a correre da solo. Si ferma toccando la levetta o aprendo un menu.
- Trascinando il dito su salta, usa, attacca o abbassati giri anche la visuale.
- Un tocco su "abbassati" lo tiene acceso.

### Modificare e creare tasti

Da **Customize Controls**:

1. Trascina un tasto per spostarlo; tira gli angoli per la grandezza.
2. **Add** crea un pulsante tuo.
3. Ogni pulsante preme insieme **fino a 3 cose**: tasti della tastiera, clic del mouse o azioni di gioco. Per esempio `Ctrl` + `Q`.
4. Scegli tra **tieni premuto** e **interruttore**, e se il dito può scorrere da un pulsante all'altro.
5. **Save** salva un preset. Il predefinito è protetto.

Un preset tiene al massimo 64 pulsanti.

---

## 8. Schematiche

Mostra nel mondo una costruzione da copiare, blocco per blocco. **Non piazza niente da sola** e non manda niente al server.

### Come si usa

1. Pausa → **Schematiche** → **Scegli dai Download**.
2. Scegli uno o più file `.litematic`, `.schem` o `.schematic`.
3. **Carica** e poi **Mettila qui**.

In alternativa metti i file nella cartella `DogeClient/schematics`.

### Colori

| Nel mondo | Significa |
|---|---|
| Blocco trasparente | Da mettere |
| Riquadro rosso | Blocco sbagliato |
| Riquadro giallo | Blocco giusto ma girato male |

### Le pagine

- **File:** elenco, caricamento e importazione.
- **Strati:** tutti, uno solo, fino a qui, da qui in su, oppure lo strato dove sei tu. C'è una pianta dall'alto e il pulsante per il prossimo strato da finire.
- **Materiali:** cosa serve, quanto ne hai già addosso, in blocchi, stack e shulker box. Si può contare solo gli strati mostrati.
- **Misure:** larghezza, altezza, lunghezza, area, volume, vuoto, tipi di blocco, angoli, centro, chunk e distanza.

La posizione viene ricordata per ogni mondo e dimensione. I blocchi delle vecchie versioni vengono aggiornati ai nomi attuali; quelli che non esistono vengono esclusi e contati.

---

## 9. Cheat

È una **mod ufficiale**: nel launcher, **Mod ufficiali** → Cheat → **Scarica**, poi **Gioca**. Senza, il gioco non contiene niente di questo capitolo.

Pausa → **Cheat**. Tre schede: Combattimento, Movimento, Vista.

> Vanno usati solo in giocatore singolo, sui server anarchici o su quelli dei tuoi amici che li permettono. Altrove si rischia il ban definitivo dell'account vero. **Non su DonutSMP.**

### Il consenso

- All'inizio è tutto spento.
- In giocatore singolo sono liberi.
- Su un server **non parte niente**, anche se acceso, finché non rispondi "Sì, li permette". La risposta vale per quell'indirizzo.
- **Spegni su questo server** toglie il consenso.

### L'elenco

| Cheat | Cosa fa | Dettagli |
|---|---|---|
| Aura: mostri | Colpisce i mostri vicini | Fino a 3 blocchi |
| Aura: giocatori | Colpisce i giocatori vicini | Fino a 3 blocchi |
| Totem automatico | Un totem sempre nella seconda mano | |
| Totem soft | Mette il totem solo da feriti | Sotto i 5 cuori, dopo 5–11 tick |
| Mira soft | Accompagna la visuale dopo un tuo colpo | 0,9 secondi, entro 5 blocchi, al massimo 32 gradi al secondo |
| No contraccolpo | I colpi non ti spingono | |
| Volo | Vola in sopravvivenza | Doppio tocco su salta, 5 livelli |
| Velocità | Corri di più | 5 livelli |
| No caduta | Le cadute non fanno male | |
| Corsa automatica | Andando avanti corri sempre | |
| Fullbright | Vedi al buio | |
| ESP giocatori | Riquadri attraverso i muri | |
| ESP mob | Arancio se ostili, verde se no | |
| ESP casse | Casse, barili e shulker | Entro 64 blocchi |
| Tracers | Una linea verso ogni giocatore | |
| Trova minerali | Diamante, oro, smeraldo, ferro, detriti | Entro 20 blocchi |

Da sapere:

- Il totem soft **non salva** da un colpo solo che uccide da sopra i 5 cuori.
- La mira soft parte **solo** da un colpo dato da te, mai dall'aura.
- Un anti-cheat può accorgersi di volo, velocità, no caduta e aura.

---

## 10. Privacy (OpSec)

È una **mod ufficiale**: nel launcher, **Mod ufficiali** → OpSec → **Scarica**, poi **Gioca**. Senza, il client si comporta con i server come Sunrise.

Pulsante **Privacy** nella pagina iniziale e in pausa. Tutto acceso all'inizio.

| Protezione | Cosa impedisce |
|---|---|
| Blocca i pacchetti dalla mia rete | Un server usa l'indirizzo di un resource pack per sondare il telefono o il Wi-Fi di casa |
| Nascondi mod e tasti | Un server usa cartelli e incudini per scoprire mod e tasti personalizzati |
| Sembra Minecraft normale | Un server chiede che client usi |
| Pacchetti separati per account | Un server collega due account da un pacchetto già scaricato |
| Avvisami se un server ci prova | Una nota dice cosa è stato bloccato, con l'elenco degli ultimi tentativi |
| Chat firmata | Sempre, solo se serve (predefinito) o mai. Vale dal prossimo ingresso in un server |

Sui server della propria rete di casa le protezioni sull'indirizzo locale non scattano, perché lì è normale.

**Non nasconde** il tuo indirizzo IP al server: per quello serve una VPN.

---

## 11. Prestazioni

Opzioni → impostazioni video.

### Doge Turbo

Quando i fotogrammi rallentano o il telefono scalda, il mondo viene disegnato meno lontano, **senza ricostruire i chunk**. Torna indietro da solo.

| Modo | Distanza minima |
|---|---|
| Off | 100% |
| Fluido | 60% |
| Estremo | 35% |

Mai meno di 3 chunk e mai più di quanto hai impostato. Con il telefono molto caldo limita gli FPS a 45, e a 30 se è critico. Sui telefoni deboli parte su Estremo, sugli altri su Fluido.

### Core intelligenti

I telefoni hanno core di velocità diverse. Con questa opzione:

- disegno e mondo stanno lontani dai **core lenti**;
- chunk e luce lasciano libero il **core più veloce**.

Nessun lavoro è legato a un core solo: sceglie sempre Android tra quelli rimasti. È **spenta di base**, perché il guadagno va misurato sul telefono. Se i core sono tutti uguali l'opzione è grigia.

**Come misurare:** gioca qualche minuto nello stesso posto con l'opzione spenta, poi accesa. La pagina prestazioni elenca gli FPS medi e i più bassi per ogni impostazione usata.

Sempre attiva, invece, la correzione di un difetto: su Android i lavori di sfondo giravano a priorità normale invece che bassa.

### Preset Doge Estremo

Distanza 6 chunk, simulazione 5, niente nuvole, ombre delle entità, pioggia e neve disegnate, particelle minime, Turbo su Estremo. Le texture animate restano, altrimenti acqua, fuoco e portali si fermano.

### Cosa fa Android Optimizer e perché non è incluso

È una mod per NeoForge 1.21.1 che alleggerisce soprattutto Java, che qui non c'è. Riduzione per calore, limite ai chunk caricati e profili per telefono erano già presenti. Restano idee possibili: ridurre il carico quando manca la RAM, casse e cartelli meno lontani, texture a metà.

---

## 12. Mod Java

Apri un `.jar` Fabric, NeoForge, Forge o Quilt con Doge Client: il contenuto viene convertito sul telefono e il gioco dice cosa è passato e cosa no.

| Si converte | Non si converte |
|---|---|
| Blocchi, oggetti, ricette, bottini, tag, texture, generazione del mondo | Tutto ciò che fa il codice Java: mixin, macchinari, mob nuovi, schermate, HUD |

Una mod fatta solo di codice va riscritta in Rust.

### Mod native del catalogo

Launcher → **Mods** → **Install** → **Play**. Una mod nativa è codice Rust compilato per **una sola versione** del gioco: il launcher scarica la libreria già pronta dalla release `mods-<commit>` del repository. Se per una mod non c'è ancora, lo dice.

Due mod che cambiano le stesse parti del gioco (*mixin*) dovrebbero essere compilate insieme. Senza un server che lo faccia, ne parte una sola.

---

## 13. Lingua

I menu di Doge Client e il launcher sono in **inglese** di base, con l'**italiano** a scelta: **Settings → Launcher Settings**, oppure il pulsante in alto a destra nella pagina iniziale. Minecraft tiene la sua lingua, dalle opzioni del gioco.

Dove stanno i testi:

- **Menu nel gioco:** `crates/starling-platform/assets/lang/en_us.json` e `it_it.json`, chiavi `starling.*`. Le mod ufficiali hanno i propri in `official-mods/<mod>/src/lang/`.
- **Launcher:** `crates/sunrise-client/assets/launcher/it_it.txt`, una riga per testo: `English = Italiano`. `{}` sta per ciò che cambia, come un numero o un nome.

Per aggiungere una lingua: un file per ciascuno dei due posti, e una riga in `LANGUAGES` dentro `crates/sunrise-client/src/doge_language.rs`, con il collegamento alla sua tabella.

L'editor dei tasti è ancora in parte in inglese.

---

## 14. File sul telefono

Con il permesso di accesso ai file, la cartella è `DogeClient` nella memoria del telefono. Altrimenti resta quella dell'app, che si apre dall'app File.

| File | Contenuto |
|---|---|
| `saves/` | I mondi |
| `resourcepacks/`, `mods/` | Pacchetti e mod |
| `schematics/` | Le schematiche, e `placement.json` con le posizioni |
| `options.txt` | Le opzioni di Minecraft |
| `sunrise-graphics.txt` | Le opzioni grafiche, con `dogeTurbo` e `dogeSmartCores` |
| `sunrise-touch.json`, `controls/` | Tasti e preset |
| `doge-cheats.json` | Cheat accesi, livelli e server consentiti |
| `doge-privacy.json` | Le scelte di privacy |
| `doge-language.txt` | `en_us` o `it_it` |
| `performance/` | Le misure degli FPS |
| `.doge-ui` | Segna che il pacchetto Doge UI è già stato acceso una volta |

**Copia dei mondi:** a gioco chiuso, copia la cartella intera del mondo da `saves/`.

---

## 15. Come è fatto il codice

Circa 1,2 milioni di righe di Rust in 91 cartelle (*crate*), quasi tutte di Sunrise e Starling. I pezzi che contano per Doge Client:

| Crate | Compito |
|---|---|
| `sunrise-gameplay` | Il server: regole, mondo, salvataggi |
| `sunrise-client-gameplay` | Il client: schermate, input, pacchetti. Qui stanno le schematiche e gli agganci vuoti delle mod ufficiali |
| `sunrise-gameplay-common` | Ciò che serve a entrambi |
| `sunrise-client-render` | Grafica, opzioni, comandi touch, pacchetti |
| `sunrise-client` | Avvio, launcher, pagina iniziale, importazioni. Una parte si compila come `sunrise-client-lib` |
| `sunrise-android` | La libreria che diventa l'APK |
| `sunrise-threads` | Thread, priorità e core |
| `sunrise-game-data` | Lingua e tasti |
| `starling-account` | Account e accesso |
| `starling-platform` | Testi di Starling e Doge Client |

Due regole da ricordare:

- `sunrise-gameplay` e `sunrise-client-gameplay` **non possono usarsi a vicenda**.
- Il codice Android puro (il launcher, il menu H) **non compila sul PC**: si controlla con `build_apk.py --check`.

### Come funzionano le parti nuove

**Schematiche.** `schematic.rs` legge i tre formati in un unico blocco di dati. `starling/schematics.rs` confronta con i chunk che il client già vede e disegna. Nessun pacchetto parte.

**Mod ufficiali.** Il gioco contiene solo `starling/addons.rs`: un elenco di momenti (`tick`, `frame`, `before_move`, `draw`...) che non fanno niente da soli, e `sunrise-game-data/src/privacy.rs`, le domande che un guardiano può rispondere. Il codice di Cheat e OpSec sta in `official-mods/`, diventa due librerie a parte e si registra quando il gioco le apre. L'APK porta solo l'impronta SHA-256 dei file (`assets/official-mods.json`): un file diverso viene rifiutato.

**Cheat.** Quelli visivi disegnano sopra il mondo (`world_shapes`). Quelli di movimento agiscono sul giocatore locale (`tick`, `before_move`). Gli altri mandano solo ciò che manderebbe un clic vero. Ogni cheat passa da `runs(...)`, che controlla il consenso.

**Mira soft.** `hit` registra il colpo, `frame` gira la visuale a ogni fotogramma con `soft_turn`, che si spegne da vicino e oltre i 35 gradi.

**OpSec.** `guard.rs` risponde alla rete, alla lingua e ai pacchetti; `page.rs` è la pagina.

**Core intelligenti.** `cores.rs` legge le velocità da `/sys/devices/system/cpu` (prima `cpu_capacity`, poi la frequenza massima), calcola il piano e usa `sched_setaffinity`. Ogni thread si registra come `Main` o `Helper` e si toglie quando finisce.

**Turbo.** Ogni secondo prende la mediana del lavoro dei fotogrammi: sopra il 105% del tempo disponibile scende, sotto il 70% per 8 secondi risale.

**Pulsanti personali.** Un dito tiene un "accordo" (`chord`): i tasti uniti. Un tasto condiviso da due pulsanti si rilascia solo quando nessuno lo tiene più.

**Traduzione del launcher.** I testi sono in inglese nel codice e vengono tradotti nel punto unico che disegna il testo.

**Tema.** `packaging/doge-ui/make.py` disegna 74 immagini da zero. La presenza dello sprite `doge/logo` accende la pagina iniziale Doge.

---

## 16. Mappa dei file di Doge Client

`…/starling/` sta per `crates/sunrise-client-gameplay/src/game/starling/`.

| Cosa vuoi cambiare | File |
|---|---|
| Cheat | `official-mods/doge_cheats/src/cheats.rs` |
| Agganci delle mod ufficiali | `…/starling/addons.rs`, `crates/sunrise-game-data/src/privacy.rs` |
| Pagina Mod ufficiali | `crates/sunrise-client/src/ha_launcher/official.rs` |
| Scaricamento delle mod | `crates/sunrise-client/src/doge_mods.rs` |
| Schematiche: pagine e disegno | `…/starling/schematics.rs` |
| Schematiche: lettura dei file | `crates/sunrise-client/src/schematic.rs` |
| OpSec | `official-mods/doge_opsec/src/page.rs` e `guard.rs` |
| Aspetto comune delle pagine | `…/starling/panel.rs` |
| Pagina iniziale e segreto | `crates/sunrise-client/src/title/doge.rs` |
| Schermata account | `crates/sunrise-client/src/title/account.rs` |
| Accesso Microsoft | `crates/starling-account/src/lib.rs` |
| Levetta e stile Doge dei tasti | `crates/sunrise-client-render/src/android_controls/doge.rs` |
| Pulsanti personali | `crates/sunrise-client-render/src/android_controls/custom.rs` |
| Menu H ed editor dei tasti | `crates/sunrise-client/src/android_control_ui.rs` |
| Azioni del menu H | `…/starling/mobile_controls/mod.rs` |
| Turbo | `crates/sunrise-client-render/src/turbo.rs` |
| Core intelligenti | `crates/sunrise-threads/src/cores.rs` |
| Preset grafici | `crates/sunrise-client-render/src/graphics_preset.rs` |
| Elenco delle opzioni video | `crates/sunrise-client-render/src/graphics_ui.rs` |
| Pagine del launcher | `crates/sunrise-client/src/ha_launcher/launcher_pages.rs` |
| Tema del launcher | `crates/sunrise-client/src/android_control_theme.rs` |
| Lingua | `crates/sunrise-client/src/doge_language.rs` |
| Disegni di Doge UI | `packaging/doge-ui/make.py` |
| Gioco dell'osso | `…/starling/setup/fetch.rs` |
| Importazione file e mod | `crates/sunrise-client/src/import.rs` |
| Indirizzo degli aggiornamenti | `crates/sunrise-client/src/starling_releases.rs` |
| Versione, nome e firma dell'APK | `packaging/android/build_apk.py` |
| Compilazione su GitHub | `.github/workflows/build.yml` |

Le immagini di Doge UI non si modificano a mano: si cambia `make.py` e si rilancia. Se cambia l'elenco dei file va aggiornata anche la tabella in `packs/doge_ui.rs`.

---

## 17. Compilare l'APK

### Cosa serve

- Rust con `rust-src` e il target `aarch64-linux-android`
- `cargo-ndk`
- Android SDK: platform 36, build-tools 35.0.0, NDK 28.2.13676358
- JDK 25
- Python 3
- molto spazio: decine di GB tra strumenti e file di compilazione

### Comandi

```sh
# Controlla che compili, senza fare l'APK
python3 packaging/android/build_apk.py --check

# L'APK con le mod: gioco diviso in librerie, mod ufficiali, APK (dopo un commit)
packaging/android/split_build.sh /cartella/di/lavoro

# Un APK di prova in un pezzo solo: senza mod native né ufficiali
python3 packaging/android/build_apk.py --profile fast
```

Nel secondo caso il risultato è `target/android/doge-client-<versione>-arm64-v8a.apk`; nel primo sta nella stessa cartella dentro `game/`.

| Profilo | Uso |
|---|---|
| `quick` | Prove veloci, gioco più lento |
| `fast` | Quello degli APK dati finora |
| `doge` | Ottimizzazione tra tutti i pezzi: più lento da compilare, in teoria più veloce in gioco. **Non ancora provato** |

Nell'ambiente usato finora (2 processori) `--check` impiega qualche minuto e l'APK `fast` da 10 a 20.

### Perché ci mette tanto

Una mod Java sono pochi file. Qui si compila un gioco intero per il processore del telefono, e l'ottimizzazione è la parte lenta.

---

## 18. Firma, versioni e GitHub

### Firma

Android accetta un aggiornamento solo se è firmato con **la stessa chiave**. L'impronta SHA-256 del certificato è:

```
3c8b6e429c2ee487568e2ad172f838042098c3124d7495ad3dbb8cba2bf67ecf
```

- La chiave sta nel file di backup `doge-client-codice-backup-*.zip`. **Se si perde, nessuno potrà più aggiornare senza disinstallare.** Tienine due copie private.
- Non caricarla mai su GitHub né darla ad altri.
- È nata come chiave di prova. Prima di una pubblicazione vera conviene passare a una chiave con password propria; chi ha già installato l'app dovrà però reinstallarla.

Variabili per firmare: `SUNRISE_ANDROID_KEYSTORE`, `SUNRISE_ANDROID_KEY_ALIAS`, `SUNRISE_ANDROID_STORE_PASSWORD`, `SUNRISE_ANDROID_KEY_PASSWORD`.

### Nuova versione

In `packaging/android/build_apk.py`: `VERSION_NAME` (quello che si legge) e `VERSION_CODE` (**sempre più alto** del precedente).

### GitHub

Il codice è in `onlyiaroslav/doge-client`. Il progetto di prima, "Doppio Motore", è nel ramo `doppio-motore-vecchio`.

1. Ogni versione ha due release: `v<versione>` con l'APK, e `mods-<commit>` con le librerie delle mod fatte per quell'APK.
2. `store/builds.json` (release `store`) elenca le versioni servite.
3. Aggiungi i segreti `DOGE_KEYSTORE_BASE64` e `DOGE_STORE_PASSWORD` nelle impostazioni del repository. Il flusso usa l'alias `doge`: se la chiave ne ha un altro va corretto.
4. **Actions → Doge Client APK → Run workflow** compila. Un tag `v*` pubblica anche la release.

### Il backup

Contiene una patch da applicare a Starling 0.9.3 (commit `e8f7d152`), la chiave di firma e la patch Turbo pensata per Starling:

```sh
git clone https://github.com/starling-client/starling
cd starling
git checkout e8f7d152
git apply --index doge-client-su-starling-0.9.3.patch
```

---

## 19. Provare il gioco

### Test automatici

```sh
cargo test -p starling-account --lib
cargo test -p sunrise-threads --lib -- cores
cargo test -p sunrise-client-render --lib -- android_controls packs graphics
cargo test -p sunrise-client-lib --lib -- doge title schematic import android_control
cargo test -p sunrise-client-gameplay --lib -- starling
cargo test -p sunrise-game-data --lib -- privacy lang
```

### Gioco vero sul PC

Il gioco parte anche su Linux, senza schermo, e si comanda con `sunrise-ctl`:

```sh
cargo build --profile fast -p sunrise-game -p sunrise-client-lib --bin sunrise-client --bin sunrise-ctl
```

Servono i file preparati dalla propria copia di Minecraft. I comandi sono in `docs/sunrise-ctl-commands.md`. Usa sempre una cartella di prova, mai quella con i mondi veri.

### Sul telefono

1. Installa sopra la versione precedente.
2. Controlla mondi e impostazioni.
3. Prova la funzione nuova, da sola.
4. Se si rompe, manda uno screenshot e il rapporto: **Settings → Diagnostics → Export**.

---

## 20. Cosa è provato e cosa no

### Provato nel gioco vero, su PC

- Schematiche nei tre formati, con lo stesso conteggio dei materiali; strati, pianta, materiali, misure, colori degli errori.
- In giocatore singolo: volo, velocità, no caduta, corsa automatica, no contraccolpo, aura mostri, totem automatico, ESP mob e casse, minerali, fullbright.
- Con due giocatori in LAN: ESP giocatori attraverso i muri, tracers, aura giocatori, totem soft, mira soft, consenso per server.
- Privacy: domanda sul client ignorata, mod e tasti nascosti nei cartelli, avviso mostrato.
- Pagina iniziale, segreto, menu dei cheat, stili Doge e Bedrock dei tasti.

### Provato solo con test automatici

- Blocco dei pacchetti dalla rete locale.
- Core intelligenti: lettura delle velocità, piano e assegnazione.
- Combinazioni di tasti, cambio di stile, messaggi di errore dell'accesso.

### Non ancora provato

- **Accesso Microsoft completo** fino a un server.
- **FPS** sul telefono: Turbo, Core intelligenti, profilo `doge`.
- Comodità dei tasti ed editor sul telefono.
- Scelta dei file dai Download sul telefono.
- Cheat su un server Minecraft ufficiale o con anti-cheat.
- Compilazione su GitHub Actions di questa versione.

---

## 21. Limiti e problemi noti

- Accesso Microsoft non configurato nelle build pubbliche, finché Mojang non approva un'app Azure propria.
- Le mod Java fatte di codice non funzionano.
- Le mod native non ancora compilate per una versione non partono: non c'è un server che le compili a richiesta.
- L'editor dei tasti è in parte in inglese.
- Il nome interno di alcuni pezzi è ancora "sunrise" o "starling": è voluto, per poter prendere gli aggiornamenti di Starling.

---

## 22. Se qualcosa non va

| Problema | Prova |
|---|---|
| "Microsoft refused your Azure app" | La tabella nel [capitolo 5](#5-account-e-accesso-microsoft) |
| L'accesso usa sempre il vecchio ID | Fino alla 0.4.0: Add profile → Azure app e incolla il nuovo. Dalla 0.5.0: **Cambia ID** |
| Android non installa l'APK | Firma diversa: non disinstallare, prima copia i mondi |
| Va a scatti | Preset Doge Estremo, Turbo su Estremo, distanza 6 |
| Scalda molto | Limite a 60 FPS o modalità batteria |
| Il gioco si chiude da solo | Settings → Diagnostics → Export ZIP |
| Grafica nera o strana | Launcher → Video → cambia motore tra Vulkan e OpenGL ES |
| La schematica non si apre | Controlla l'estensione; il messaggio dice il motivo |
| Un cheat acceso non fa niente | Su un server serve il consenso |
| I tasti sono finiti fuori posto | Editor → riporta al predefinito |

---

## 23. Errori già risolti

Utile per non ripeterli.

- **Totem soft che non partiva:** leggeva la vita salvata del mondo, non quella del giocatore.
- **Combinazioni con lo stesso primo tasto:** premendo Ctrl+Q risultava premuto anche il tasto dell'altro pulsante con Ctrl.
- **Priorità su Android:** in Rust `target_os = "linux"` **non comprende** `android`. Una funzione scritta solo per Linux sul telefono non fa niente e non dà errori.
- **Pulsanti in alto sovrapposti** sugli schermi 16:9 e sui tablet.
- **Barra di scorrimento magenta:** i bordi dell'immagine erano larghi quanto l'immagine.
- **"Back" sopra Accounts e "H" sopra il logo** nella pagina iniziale.
- **ID di accesso vecchio** riusato in silenzio dopo un rifiuto.
- **Disco pieno durante la compilazione:** la cartella dei test arriva a oltre 20 GB; si può cancellare.

---

## 24. Cose da fare

**Prima**
- [ ] Provare l'accesso Microsoft sul telefono
- [ ] Provare i tasti e raccogliere cosa non va
- [ ] Misurare Core intelligenti e Turbo

**Poi**
- [ ] App Azure propria e approvazione di Mojang
- [ ] Chiave di firma definitiva
- [ ] APK pubblico senza ID
- [ ] Finire la traduzione dell'editor dei tasti
- [ ] Provare il profilo `doge`

**Idee**
- [ ] Protezione quando manca la RAM
- [ ] Casse e cartelli meno lontani se rallenta
- [ ] Texture a metà risoluzione, come opzione
- [ ] Proporre Turbo a Starling
- [ ] Server per compilare le mod native

---

## 25. Guida per chi continua il lavoro

Vale per persone e IA.

### Prima di toccare qualcosa

1. Leggi `CLAUDE.md`, poi il capitolo 16 per trovare il file giusto.
2. Leggi il codice intorno e segui il suo stile.
3. Controlla dove passa il confine tra PC e Android.

### Regole del progetto

- Cambia solo quello che è stato chiesto.
- Nessuna funzione che possa far bannare o ingannare deve accendersi da sola.
- I testi nuovi vanno in inglese **e** in italiano: un test fallisce se ne manca uno.
- Le descrizioni delle opzioni video devono stare sotto gli 80 caratteri.
- Niente "funziona" senza averlo provato: scrivi cosa hai verificato e cosa no.
- Mai indebolire un test per farlo passare.
- Mai scrivere nel repository chiavi, password o ID di altri.
- Il codice e i commenti sono in inglese; con Iaroslav si parla in italiano.

### Aggiungere un cheat

1. Aggiungi la voce a `Cheat`, ad `ALL`, a `shelf()` e a `key()` in `official-mods/doge_cheats/src/cheats.rs`.
2. Scrivi l'effetto, sempre dietro `self.runs(Cheat::Nuovo)`.
3. Aggiungi `starling.cheats.<nome>` e `starling.cheats.<nome>.about` nei due file di `src/lang/` della mod.
4. Una scheda contiene al massimo 6 cheat.
5. Provalo con due giocatori, anche senza consenso: non deve fare niente.

### Aggiungere un'opzione video

1. Campo, valore iniziale, lettura e scrittura in `graphics.rs`.
2. Voce, etichetta e tocco in `graphics_ui.rs`.
3. Testi nelle due lingue.

### Prima di consegnare un APK

- [ ] `build_apk.py --check` passa
- [ ] Test delle parti toccate passati
- [ ] `python3 tools/check_public_tree.py` passa
- [ ] `VERSION_CODE` aumentato
- [ ] Firma controllata con `apksigner verify --print-certs`
- [ ] Niente codice di prova rimasto
- [ ] Commit e nuovo backup

### Prendere gli aggiornamenti di Starling

Aggiungi Starling come `upstream`, fai la fusione in un ramo a parte e ricontrolla per primi i file che Doge Client modifica di più: `android_control_ui.rs`, `android_controls/layout.rs`, `title.rs`, `launcher_pages.rs`, `graphics_ui.rs`.

---

## 26. Parole usate

| Parola | Significato |
|---|---|
| **APK** | Il file che installa un'app su Android |
| **Fork** | Una versione propria nata dal codice di un altro progetto |
| **Crate** | Un pezzo di programma in Rust |
| **Chunk** | Una colonna di mondo di 16×16 blocchi |
| **Tick** | Un passo del gioco: 20 al secondo |
| **Thread** | Un lavoro che il telefono fa insieme ad altri |
| **ESP** | Vedere entità e casse attraverso i muri |
| **Preset** | Una combinazione di impostazioni salvata |
| **Client ID** | Il nome con cui un'app si presenta a Microsoft; non è una password |
| **Keystore** | Il file con la chiave che firma l'APK |
| **Commit** | Un salvataggio del codice con una descrizione |
| **Patch** | Un file con le sole differenze tra due versioni |

---

*Doge Client è un progetto non ufficiale, gratuito e senza pubblicità. Molto codice, tanto wow.*
