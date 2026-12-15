# Revue de code — ZeroTag 1.0.4

Revue du 2026-12-15. Aucun fichier de code n'a été modifié : ce document ne consigne que des constats et des
correctifs possibles, avec la ligne exacte (`fichier:ligne`) pour chaque point.

**Portée** : le workspace Rust (`rust/` : `zerotag-core`, `zerotag-ui`, `zerotag-app`), ses exemples,
`packaging/build-rust-deb.sh`, `tools/`, `app-builder.json`, `README.md`, `THIRD_PARTY.md`.

L'application C++ dans `legacy/` n'est pas revue (non maintenue, gardée pour référence). Les limites et décisions déjà
écrites par le propriétaire dans `CLAUDE.md` et `CHANGELOG.md` (iOS abandonné, pas de service au démarrage, rotation
d'UID différée, limitations matérielles, factorisation ZeroStack à venir) ne sont pas répétées ici ; les renvois sont
explicites.

**Méthode** : lecture du source, puis vérification par l'outillage sur la machine de dev (`mise x rust@stable`) :

| Mesure | Résultat |
|---|---|
| `cargo test --release --offline` | **114 tests verts + 1 ignoré** (`online_download`, réseau réel) : app 30, core 60 (+1 ignoré), ui 24 ; doc-tests 0 |
| `cargo clippy --workspace --all-targets --release --offline` | **20 avertissements distincts**, 0 erreur (core lib 9, ui lib 10, +1 vu seulement dans le test ui `manual.rs:184`, voir §6.3) |
| `cargo fmt --all --check` | **414 diffs**, aucun `rustfmt.toml` → le code est mis en forme à la main |
| Volume | 45 fichiers `.rs` dans les 3 crates, **10 292 lignes** (dont `zerotag-app/src/app.rs` 2 393 et `i18n_strings.rs` 388 généré) ; 56 fichiers avec les 11 exemples |
| Versions | `rust/Cargo.toml` et `app-builder.json` disent tous deux **1.0.4** ; `Cargo.lock` commité ; pas de `.github/` |

## Suite donnée (version 1.0.5, 2026-12-15)

Tous les points ont été traités dans la 1.0.5 (voir `CHANGELOG.md`), à ces nuances près :

- §4.1 (`app.rs` : 2 393 lignes) est un constat : le découpage par écran n'est pas fait, il se fera avec un changement
  fonctionnel à part.
- §2.2 : les erreurs que l'utilisateur peut corriger sont typées et traduites (`FailKind`, `UpdateError`,
  `Status::SudoMissing`, `Str::UnknownId`). Le texte d'une erreur système (`io::Error`, dernière ligne de curl ou de
  sudo) reste en anglais derrière une phrase traduite : c'est une décision, pas un oubli.
- §6.2 : rustfmt est adopté (`rust/rustfmt.toml`, `max_width = 120`, `use_small_heuristics = "Max"`) et vérifié en CI.
- Les chiffres du tableau de mesures ci-dessous sont ceux de 1.0.4 ; après : 125 tests, 0 avertissement clippy, 0 diff fmt.

---

## Tableau récapitulatif

| # | Gravité | Point | Où |
|---|---|---|---|
| 1.1 | moyenne | Config : écriture non atomique, et une lecture en erreur réinitialise tout le fichier | `config.rs:103, 142` |
| 1.2 | moyenne | `Library::create` / scan : `exists()` puis `rename` (écrase), `.tmp` à nom fixe | `library.rs:64, 156-159` ; `app.rs:516-520` |
| 1.3 | moyenne | Refus du mot de passe reconnu par 6 sous-chaînes anglaises de `sudo` | `cap_setup.rs:72, 134-142` |
| 1.4 | moyenne | Un panic du thread d'émulation est propagé à l'UI (`finish().expect`) ; mutex `.unwrap()` | `session.rs:56, 94, 104, 109` ; `hw.rs:97-102` |
| 1.5 | basse (latent) | `SessionResult` : `changed` ignoré quand `error` est présent | `app.rs:690-701, 1183-1193` |
| 1.6 | basse | `Keys::load` lit le fichier entier sans borne, puis tolère des octets en trop | `crypto.rs:77-82` |
| 1.7 | basse | `HOME` absent → repli sur `/tmp` pour les données et les captures | `main.rs:41` ; `screenshot.rs:12` |
| 1.8 | basse | Recherche : `fold` mappe `ß`→`y`, `æ`→`a`, ne déplie pas `œ`/`Œ` | `db.rs:51-60` |
| 1.9 | basse | `fb::changed_row_runs` : soustraction non protégée quand la trame est plus courte qu'une ligne | `fb.rs:22, 67` |
| 2.1 | moyenne | `classify_error` : la cause d'un échec NFC est devinée par sous-chaînes anglaises | `screens/emulation.rs:20-30` ; `screens/scan.rs:5, 99-103` |
| 2.2 | basse | Les messages d'erreur du cœur restent en anglais dans une UI à 4 langues | `library.rs`, `online_update.rs`, `app.rs:695`… |
| 2.3 | basse | `looks_like_amiibo_list` ne vérifie que 3 sous-chaînes, sur le fichier entier lu en `String` | `online_update.rs:27-29, 100` |
| 3.1 | basse | `"Inconnu {:08x}{:08x}"` codé en dur en français | `app.rs:356` |
| 3.2 | basse | Docs « fr, en, ja » périmées (zh manquant) ; `LANG_COUNT` mort | `i18n.rs:2, 15` ; `config.rs:11` |
| 3.3 | basse | Validation des placeholders sur le nombre de `%` seulement | `gen_i18n_rs.py:16` ; `i18n.rs:110-111` |
| 4.1 | constat | `app.rs` : 2 393 lignes (23 % du Rust) | `app.rs` |
| 4.2 | moyenne | Index de l'écran Settings codés en dur à 4 endroits | `app.rs:37, 41, 1058, 1101-1103` ; `screens/settings.rs:51` |
| 4.3 | basse | `--screen` sous-documenté, exemples omis, import `Screen` tu par `let _ =` | `main.rs:4, 152` ; `app.rs:1225-1244` ; `README.md:107` |
| 4.4 | basse | Champ de recherche catalogue toujours « focused » ; 8e ligne d'aide sous le pied | `screens/catalogue.rs:48` ; `screens/help.rs:88` |
| 5.1 | moyenne | `EmulationSession` (120 lignes) n'a aucun test direct | `session.rs:1-120` |
| 5.2 | basse | Tests de bord manquants : `fb`, `Keys::load`, `save_setting`, `fold` | voir §5 |
| 6.1 | **haute** | Aucune CI (`.github/` absent) alors que tests verts et clippy quasi propre | racine |
| 6.2 | moyenne | Pas de `rustfmt.toml` : `cargo fmt` réécrirait 414 endroits | racine |
| 6.3 | basse | 20 avertissements clippy triviaux (aucun bug) | détail §6.3 |
| 6.4 | basse | Paquet : `--locked` absent, version dupliquée non contrôlée, commentaire vignettes contradictoire | `build-rust-deb.sh:7-8, 19, 25, 34` ; `README.md:65, 98` |
| 6.5 | basse | Docs : README (`100+ tests`, `--screen`), `THIRD_PARTY.md` omet `libc` | `README.md:97, 107` ; `THIRD_PARTY.md` |

---

## 1. Robustesse et justesse

### 1.1 `save_setting` : écriture non atomique et lecture en erreur qui vide le fichier

`zerotag-core/src/config.rs:142` écrit la configuration d'un seul `fs::write(path, out)` : le fichier est tronqué puis
réécrit. Sur un appareil à batterie (coupure possible à tout moment), une coupure entre les deux laisse un fichier
vide ou tronqué. Plus gênant encore, `config.rs:103` :

```rust
let old = fs::read(path).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
```

Toute erreur de lecture (droits, I/O, fichier temporairement indisponible) est confondue avec « fichier absent » : le
`old` devient vide et la sauvegarde réécrit un fichier ne contenant que `[application]` et la clé modifiée, effaçant
les autres clés et les commentaires pourtant promis (« keeping the rest of the file », `config.rs:97`).

Le reste du projet fait déjà mieux : `LibraryState::save` (`amiibo/state.rs:89-116`) et `write_image`
(`amiibo/library.rs:62-79`) écrivent dans un `.tmp`, synchronisent puis renomment. Correctif : même schéma ici ;
distinguer `ErrorKind::NotFound` (fichier absent, normal au premier enregistrement) des autres erreurs de lecture
(remonter l'erreur plutôt que d'écraser). Un `Object::from_utf8` strict évite aussi de réécrire silencieusement un
fichier non UTF-8 en `U+FFFD`.

### 1.2 `Library::create` et le scan : course `exists()` → `write_image`, `.tmp` à nom fixe

`zerotag-core/src/amiibo/library.rs:156-159` vérifie `path.exists()`, renvoie une erreur si le fichier est là, puis
appelle `write_image` — dont le `fs::rename(&tmp, path)` (`library.rs:75`) **écrase** la destination. Entre le test et
le renommage, un fichier créé par autre chose est perdu sans avertissement. Le scan refait la même chose en plus
large (`app.rs:516-520` : `.find(|p| !p.exists()).expect("an unused name")`). En pratique l'application est seule à
écrire ce dossier, donc le risque est faible, mais le correctif est simple : ouvrir la destination finale avec
`create_new(true)` (ou renommer avec `renameat2(RENAME_NOREPLACE)`), et faire le suffixe `_n` en cas de collision.

Par ailleurs, `write_image` et `LibraryState::save` utilisent tous deux un `.tmp` au nom **fixe**
(`library.rs:64`, `state.rs:104`) : deux sauvegardes simultanées (autosave + arrêt, `config` + un autre processus)
partagent le même temporaire. Un suffixe par processus (ou `tempfile` déjà présent en dev-dependency) suffit.
`write_image` ne fait pas de `sync_all` avant le renommage (contrairement à `state.rs:108`) ; sur la même carte, le
`fsync` coûte peu pour un fichier de 540 octets.

### 1.3 `cap_setup` : refus reconnu par des sous-chaînes anglaises de `sudo`

`zerotag-core/src/cap_setup.rs:134-142` décide qu'un mot de passe est refusé si la sortie contient l'une de 6 chaînes
(`"incorrect password"`, `"Sorry"`, `"is not in the sudoers"`…), après avoir forcé `LC_ALL=C` (`cap_setup.rs:72`).
C'est délibéré et documenté, mais c'est un couplage fragile : une version de `sudo` qui reformule un message (ou un
`sudo` remplacé par un wrapper local) fait basculer l'écran en échec générique. Le résultat affiché reste la dernière
ligne brute, donc l'utilisateur voit quand même le message ; l'impact est surtout un mauvais texte d'aide. À défaut
de code de sortie distinct (sudo n'en donne pas), garder la liste en un seul endroit avec un commentaire pointant la
version de sudo testée, et couvrir au moins un cas par les tests existants (les 4 tests avec faux `sh` couvrent déjà
le chemin).

Notons aussi `cap_setup.rs:120` : `Disconnected` sort de la boucle de lecture aussitôt, puis `child.wait()`
(`cap_setup.rs:129`) n'a pas de délai. Si un processus enfant ferme ses tuyaux sans se terminer, l'attente est
infinie (le délai de 20 s ne s'applique qu'à la boucle de lecture). Remplacer par un `try_wait` dans la boucle
existante.

### 1.4 Un panic du thread d'émulation remonte dans l'UI ; mutex sans tolérance à l'empoisonnement

`zerotag-core/src/nfc/session.rs:109` :

```rust
self.worker.take().expect("finish consumes the session").join().expect("emulation thread panicked")
```

`stop_emulation` de l'app passe par `EmulationSession::finish` (`zerotag-app/src/hw.rs:97-102`) sans
`catch_unwind` : si le thread d'émulation panique (par exemple sur une trame ou un état inattendu), le thread
principal panique à son tour à l'arrêt, au lieu d'afficher un bandeau et de conserver l'image courante. Le `Drop` de
la session ignore déjà le résultat du `join` (`session.rs:117-120`), donc le chemin panique n'est pas cohérent.

Même famille : le snapshot est protégé par un `Mutex` déverrouillé avec `.unwrap()` (`session.rs:56, 94, 104`) ; un
empoisonnement (panic pendant la mise à jour) tue le prochain appelant. Correctif : soit `catch_unwind` dans le
thread pour transformer un panic en `SessionResult { error: Some(...) }`, soit au minimum remplacer le `.expect` de
`finish` par un `Err("emulation thread panicked")` remonté en bandeau, et utiliser `lock().unwrap_or_else(|e|
e.into_inner())` pour le snapshot (la donnée reste cohérente, c'est un `[u8; 540]`).

### 1.5 `SessionResult` : `changed` ignoré quand `error` est présent — latent aujourd'hui

`SessionResult` documente trois champs indépendants (`session.rs:17-24`) ; rien n'interdit `error: Some(_)` et
`changed: true` ensemble. Or l'app code l'inverse :

- `app.rs:690-701` (`stop_emulation`) : `if let Some(e) = result.error { … } else if result.changed { … }` — en cas
  d'erreur, l'image modifiée n'est pas écrite.
- `app.rs:1183-1193` (`tick`, worker terminé seul) : ne lit que `result.error` et jette le reste.

Aujourd'hui le faux positif n'est pas atteignable : `Chip::emulate_ntag215` (`nfc/emulation.rs:575-632`) ne renvoie
d'erreur qu'avant la boucle (`init_nfc_a`, `load_identity`), donc quand `changed` est faux. C'est exactement le genre
d'invariant qui sautera si un chemin d'erreur est ajouté au milieu de la boucle (par exemple une erreur SPI pendant
une écriture). Deux garde-fous simples : traiter `changed` **indépendamment** de `error` dans l'app (afficher
l'erreur *et* sauvegarder), et ajouter un test avec `SessionResult { error: Some("x"), changed: true, .. }` qui
vérifie que le fichier reçoit l'image. C'est aussi le test manquant du correctif 1.0.4 (« save the emulated tag when
closing under the help »).

### 1.6 `Keys::load` lit le fichier de clés entier sans borne

`zerotag-core/src/amiibo/crypto.rs:77-82` fait `std::fs::read(path)` (tout le fichier en mémoire) avant de ne garder
que `buf[..buf.len().min(160)]`. Un fichier pointé par erreur (image de plusieurs centaines de Mo) alloue autant sur
un appareil à 352 Mo de RAM ; et `from_bytes` n'accepte que 160 octets exacts, donc des octets en trop sont ignorés
silencieusement au lieu d'être signalés. Lire au plus `KEYS_FILE_SIZE + 1` octets (ou vérifier la taille via
`metadata()` puis `read_exact`), et refuser explicitement un fichier plus grand que 160 octets. Le `zeroize` de `buf`
(`crypto.rs:80`) est bien présent.

### 1.7 Repli sur `/tmp` quand `HOME` est absent

`zerotag-app/src/main.rs:41` : `HOME` absent → `home = "/tmp"`. Tous les chemins en dérivent (`Paths::for_home` :
`/tmp/amiibo`, `/tmp/.zerotag/key_retail.bin`, config dans `/tmp`), et `screenshot.rs:12` replie de son côté sur
`/tmp/Screenshots`. Sur `/tmp` partagé et inscriptible, un autre compte local peut pré-créer ces chemins (ou les
répertoires) ; les données persistantes n'ont rien à y faire. Sur l'appareil `HOME` est toujours fourni par le
lanceur, donc c'est un cas de bord, mais un `getpwuid_r` (ou `XDG_*` puis `$HOME` puis erreur claire) est plus
honnête qu'écrire silencieusement dans `/tmp`.

### 1.8 Recherche : `fold` mappe `ß` sur `y`, `æ` sur `a`, et ne déplie pas `œ`/`Œ`

`zerotag-core/src/amiibo/db.rs:51-60` :

```rust
const MAP: &[u8; 32] = b"aaaaaaaceeeeiiiidnooooo/ouuuuypy"; // U+00E0..U+00FF
```

La table couvre `U+00E0..U+00FF` par index `cp - 0xE0`, et pour les majuscules par `cp + 0x20 - 0xE0`. Or l'index 31
(`U+00DF`, `ß`) vaut `'y'` : « Straße » se replie en « straye » et ne correspond ni à « strasse » ni à la forme
attendue. `æ` (`U+00E6`, index 6) tombe sur `'a'` alors que la forme développée est « ae » ; `œ`/`Œ` (`U+0153`/`U+0152`)
sont hors plage et restent inchangés ; `ð`→`d`, `þ`→`p` sont au mieux discutables. Les noms du catalogue sont surtout
anglais, donc l'impact pratique est limité au titre `Pokémon` (déjà couvert par `é`) et à une saisie allemande/française
inhabituelle, mais la fonction est pure et facile à tester exhaustivement. Utiliser une correspondance par `char`
(ou la table `unicode-normalization` déjà disponible ? sinon une petite `match`) avec `ß`→`ss`, `æ`→`ae`, `œ`→`oe`,
et étendre le test `db.rs:255-262` à ces cas.

### 1.9 `fb::changed_row_runs` : soustraction non protégée

`zerotag-app/src/fb.rs:22` : `if previous.len() != current.len() || row_bytes == 0 { return vec![(0, current.len() /
row_bytes.max(1) - 1)]; }`. Le garde `row_bytes == 0` empêche la division par zéro, mais si `current.len() <
row_bytes` (trame vide ou incomplète), la soustraction `- 1` déborde (`usize`) en debug et renvoie une plage absurde
en release. `fb.rs:67` a le même schéma sans le garde `row_bytes == 0` (`data.len() / row - 1`). En pratique
`to_rgb565` retourne toujours 320×170×2 octets et `present` sort par erreur avant, mais la fonction est publique et
testée (`fb.rs:86-100`) : écrire `current.len().saturating_sub(1) / ...` ou traiter `current.is_empty()` explicitement,
et ajouter un cas au test.

### 1.10 Divers (bas)

- `app.rs:613` : `let _ = std::fs::write(&path, [0u8; 540]);` avant suppression — si l'écrasement échoue (fichier
  en lecture seule, système de fichiers plein), le backup est quand même supprimé (`remove_file`) sans que rien ne
  le signale. Acceptable en « best effort », mais au moins ne pas présenter l'échec comme sûr ; un `sync_all` si on
  veut vraiment garantir le zéro.
- `app.rs:510` (`be32`, `try_into().unwrap()`) et `app.rs:520` (`.expect("an unused name")`) : panics
  inatteignables sur des invariants ; la revue du ZeroCart formule la même remarque. Peu utile de les changer seuls,
  mais ils comptent si l'objectif est « zéro panic sur le chemin UI ».
- `nfc/chip.rs:457-465` : le commentaire de `dump_ntag215` dit lire « pages 0..=131 » en 540 octets, or 132 pages
  font 528 octets et les pages 132-134 restent à zéro ; le scan, lui, lit bien les 135 pages (`scan.rs:33-42`).
  `dump_ntag215` n'est utilisé que par l'exemple `st25r_probe` : c'est un outil de diagnostic, mais le commentaire
  et la borne (jusqu'à 128 seulement, sans le dernier bloc `NTAG_PAGES - 4`) sont un piège pour une réutilisation
  future.
- `nfc/emulation.rs:526` (`n <= 2`) : une trame plus courte que le CRC est bien ignorée et le FIFO purgé ; le
  commentaire gagnerait à dire pourquoi 2 (CRC_A) — pas un défaut, juste une ligne à rendre explicite.
- `nfc/input.rs:216` : `INPUT_EVENT_SIZE = 24` suppose le layout 64 bits d'`input_event` ; c'est vrai sur la cible
  aarch64, le commentaire le dit, un `const _: () = assert!(size_of...)` n'apporterait rien de plus sans `libc` dans
  `zerotag-core`. Constat.

---

## 2. Interfaces entre crates

### 2.1 `classify_error` : la cause d'un échec NFC est devinée par sous-chaînes anglaises — **priorité 1**

`zerotag-ui/src/screens/emulation.rs:20-30` :

```rust
let perms = ["Permission", "denied", "open", "GPIO"].iter().any(|k| error.contains(k));
let overlay = ["spidev", "No such file"].iter().any(|k| error.contains(k));
```

et `screens/scan.rs:5, 99-103` réutilise `classify_error` pour choisir l'aide affichée sous un échec de scan. Les
messages testés viennent de plusieurs couches (`std::io::Error` formaté dans `nfc/hw.rs`, `open_cap`,
`cap_setup.rs`, `scan.rs`). Renommer un message ou en ajouter un suffit à afficher la mauvaise aide ; deux cas
concrets montrent la fragilité de la liste : `"spidev"` est dans `overlay`, donc une erreur de permissions ou de
disque sur `/dev/spidev0.2` (`cannot open /dev/spidev0.2: Permission denied`) est classée `Overlay` (« chargez
l'overlay ») alors que l'overlay est chargé ; et `"open"` est dans `perms`, donc n'importe quel
« cannot open … » (même une erreur d'espace disque sur un autre chemin) devient un problème de permissions. Ça
marche aujourd'hui parce que les messages amont sont stables, mais c'est un couplage par texte entre trois crates.

Le reste du code montre la bonne façon : `scan.rs:31` définit un `enum ReadIssue` typé, `cap_setup.rs:18-22` un
`enum Status`, `ScanPhase` est un état. Proposer que le cœur (ou `zerotag-core::nfc`) expose un `StartError` / un
`Error` enrichi (`Busy`, `OverlayMissing`, `PermissionDenied`, `Io(String)`) construit au moment où l'erreur système
est connue (`nfc/hw.rs`, `open_cap`), et que l'UI fasse un `match` exhaustif dessus. Tant que ce n'est pas fait, au
minimum retirer « open » de `perms` et ajouter un test par cas.

### 2.2 Les messages d'erreur du cœur sont en anglais et affichés bruts dans une UI à 4 langues

Plusieurs chaînes destinées à l'utilisateur sont construites en anglais dans le cœur puis affichées telles quelles :
`library.rs:51,60,63,69,157,160` (`"cannot open …"`, `"{path} already exists"`), `online_update.rs:61,74,76,81,92`
(`"curl is not installed (sudo apt install curl)"`, `"timeout"`), `cap_setup.rs:82,131,143` (`"sudo not found"`),
`scan.rs:161-162` (l'erreur d'ouverture du Cap recopiée telle quelle dans `ScanSnapshot.error`, puis affichée par
`screens/scan.rs:101`), `app.rs:695` (`BannerSaveFailed` avec `&e`), `app.rs:514` (`"no image"` dans `scan_failed`),
et les résultats de `SessionResult.error`. En français, japonais ou chinois, un
bandeau « Enregistrement impossible : cannot replace … » mélange deux langues.

Deux options : soit les erreurs du cœur deviennent des types (voir 2.1) et l'UI choisit la phrase `Str::*`, soit on
assume que les messages techniques restent en anglais — auquel cas c'est une décision à écrire noir sur blanc. La
revue recommande la première pour les 4-5 cas qui s'affichent vraiment à l'écran (sauvegarde, mise en ligne,
cap-setup, scan, démarrage d'émulation) ; `online_update` a déjà `Str::UpdateFailed`, `cap_setup` a ses libellés, il
ne manque que le détail.

### 2.3 `online_update::looks_like_amiibo_list` trop faible, et lecture du fichier entier pour trois sous-chaînes

`zerotag-core/src/online_update.rs:27-29` :

```rust
fn looks_like_amiibo_list(text: &str) -> bool {
    text.trim_start().starts_with('{') && text.contains("\"amiibo\"") && text.contains("\"head\"")
}
```

Le commentaire de `download_amiibo_list` (`online_update.rs:31-34`) promet « checked to be a JSON object containing an
"amiibo" array », ce qui est bien plus que ce test : un message d'erreur JSON contenant `"head"` quelque part, ou un
fichier tronqué au milieu, passe. Comme `serde_json` est déjà une dépendance de `zerotag-core` (utilisée par `db.rs`),
valider réellement `serde_json::from_str::<Value>` et la présence du tableau `"amiibo"` ferait ce que la doc dit ; et
`online_update.rs:100` lit jusqu'à 8 Mo (`curl --max-filesize 8000000`) en `String` uniquement pour cela. Une lecture
de la réponse ou une validation par le parseur du `Database::merge` (qui rejette déjà un fichier illisible) suffit.
Impact limité : un mauvais fichier est écrit à la place de l'ancien seulement si les 3 sous-chaînes passent, et le
merge suivant le rejette ; c'est un contrôle de cohérence, pas une faille.

---

## 3. Internationalisation

### 3.1 `"Inconnu"` codé en dur dans le cœur de l'app

`zerotag-app/src/app.rs:356` :

```rust
item.entry.as_ref().map_or_else(|| format!("Inconnu {:08x}{:08x}", item.head, item.tail), |e| e.name.clone())
```

Un item sans entrée au catalogue affiche « Inconnu … » en français dans les 4 langues. Or la table possède déjà
`Str::UnknownCharacter` (« Personnage hors catalogue »), utilisé par `screens/scan.rs:92` et `screens/detail.rs:61`.
Si le format head/tail est voulu pour la bibliothèque, ajouter une chaîne `Str::UnknownId` dans
`tools/i18n_strings.tsv` et passer par `format(self.lang, …)` ; sinon réutiliser `UnknownCharacter`.

### 3.2 Documentation à 3 langues, `LANG_COUNT` mort

`zerotag-ui/src/i18n.rs:2` annonce « Translations (French, English, Japanese) » et `config.rs:11` documente
`language` par `/// fr, en, ja` ; le chinois simplifié (`Lang::Zh`) a été ajouté depuis et n'y figure pas. Par
ailleurs `i18n.rs:15` déclare `pub const LANG_COUNT: usize = 4;` qui n'est référencé nulle part (vérifié par grep).
Mettre à jour les deux commentaires (ou retirer le détail des langues pour ne pas qu'il vieillisse) et supprimer ou
utiliser `LANG_COUNT` (par exemple dans un test `assert_eq!(TABLE[…]…)`).

### 3.3 Placeholders validés par simple compte de `%`

`tools/gen_i18n_rs.py:16` et le test `zerotag-ui/src/i18n.rs:110-111` vérifient seulement que chaque traduction
contient autant de caractères `%` que la première :

```python
if len({t.count("%") for t in texts}) != 1:
```

Un `%s` traduit en `%d` (sans conséquence avec `Display`, mais trompeur), un `%zu` cassé en `%zu` + `% s`, ou un `%`
isolé dans une phrase, passent la validation. `format` (`i18n.rs:78-88`) ne reconnaît que `%s`, `%d`, `%zu`, `%u`,
`%%`, et laisse un `%x` inconnu tel quel sans consommer d'argument. Proposer dans le générateur une extraction des
jetons par expression régulière `%(?:zu|s|d|u|%)` et une comparaison de la **liste ordonnée** des jetons entre les 4
langues. Les 188 chaînes actuelles sont dans `tools/i18n_strings.tsv` (4 colonnes + nom) et le générateur échoue déjà
sur une traduction vide ou un doublon, ce qui est un bon socle.

---

## 4. Structure de l'application

### 4.1 `app.rs` : 2 393 lignes, 23 % du Rust

`zerotag-app/src/app.rs` concentre l'état de l'application, le routage clavier écran par écran (`key_settings`,
`key_library`…), la construction des vues (`settings_rows`, `render`…), le rendu (via `zerotag-ui`), les workers
(online update, scan, émulation) et 25 tests. C'est lisible et bien testé (mock `Hardware`), donc ce n'est pas un
défaut à corriger en urgence ; c'est un constat de taille et un point de vigilance : si le fichier grandit, découper
par écran (un module par `key_*`/`*_view`) est mécanique grâce aux tests existants. À ne pas faire en même temps
qu'un changement fonctionnel.

### 4.2 L'écran Settings code en dur le nombre de lignes visibles à quatre endroits

- `zerotag-app/src/app.rs:37` `const ROWS: usize = 4;` et `:41` `const SETTINGS_ROWS: usize = 10;`
- `app.rs:1058` `Key::Left if self.settings_sel <= 3` (les 4 premières lignes sont des toggles),
- `app.rs:1101-1103` `if self.settings_sel >= self.settings_top + 4 { self.settings_top = self.settings_sel - 3; }`,
- `zerotag-ui/src/screens/settings.rs:51` `for slot in 0..4usize {`.

Ajouter une ligne dans `settings_rows()` (`app.rs:1594` et suivantes) demande de se souvenir de ces 4 endroits, et
changer la hauteur d'une rangée dans l'UI laisse le défilement de l'app désynchronisé (la constante n'est même pas
partagée avec la vue). Correctif simple : `pub const VISIBLE_ROWS: usize` dans `settings.rs` (ou dans `SettingsView`
comme champ `visible_rows`) et `const TOGGLE_ROWS: usize = 4` dans `app.rs`, en dérivant les `+ 4`/`- 3` de
`VISIBLE_ROWS` ; coter le `<= 3` par `settings_sel < TOGGLE_ROWS`. Sans être un bug aujourd'hui, c'est la zone la
plus fragile de l'UI à la lecture.

### 4.3 `--screen` sous-documenté, exemples omis, import `Screen` tu par `let _ =`

- `main.rs:4` documente `--png` et `--screen library|catalogue|settings`, alors que `debug_screen`
  (`app.rs:1225-1244`) accepte `library`, `catalogue`, `settings`, `detail`, `capsetup`, `scan`, `help`, `manual` et
  que `main.rs` accepte aussi `--fb`, `--assets`, `--emulate`, `--seconds`, `--sandbox` ;
- `README.md:107-108` en liste 7 (`library|catalogue|settings|detail|help|manual|scan`) : il manque `capsetup` ;
- `README.md:106-107` présente « les outils de test » comme les 5 exemples de commande, alors que
  `rust/zerotag-core/examples/` en compte 7 (`audio_demo`, `bench_rotate` en plus) et `rust/zerotag-ui/examples/` 4
  (`face_check`, `font_bench`, `render_catalogue`, `render_screens`), tous construits par `cargo build --examples` ;
- `main.rs:152` `let _ = Screen::Library; // the quit screen is the launcher's` : un `use app::{App, Paths, Screen}`
  gardé uniquement pour un `let _ =` est un frottement ; importer `Screen` seulement si nécessaire ou le retirer ;
- aucun `--help` : une aide imprimée depuis la liste des drapeaux (même courte, en anglais) évite de lire `main.rs`
  pour connaître `--seconds`.

### 4.4 Comportements d'affichage

- `zerotag-ui/src/screens/catalogue.rs:48` passe `focused = true` en dur à `search_field`, alors que
  `screens/library.rs:79` passe `!v.query.is_empty()` : la bordure du champ est toujours en `ACCENT` dans le
  catalogue, n'importe quelle requête ou même vide. Aligner sur le même critère (ou assumer un focus permanent).
- `screens/help.rs:88` : la 8e ligne d'aide de la bibliothèque passe sous le pied de page ; le commentaire assume
  (« as in the original »), c'est donc un choix, mais avec 8 entrées il serait plus propre de faire défiler (les
  autres contextes en ont 4 à 7 et tiennent).
- `screens/settings.rs:26-30` : `impl Default for Status` retourne `Status::Ok`, alors que `SettingsRow` dérive
  `Default` avec `status: None`. Le `Default` de `Status` n'est jamais appelé explicitement ; clippy signale qu'il
  peut être dérivé (`#[derive(Default)]` avec `#[default] Ok`). À noter parce qu'un futur `status: Some(Status::default())`
  pourrait sembler « sans erreur » par défaut.

---

## 5. Tests

Le socle est bon : 114 tests sur hôte sans matériel, `Hardware` mocké côté app, `Bus` mocké côté NFC, faux tag pour
`scan.rs`, `db` sur le catalogue livré, tous les écrans rendus dans les 4 langues, i18n généré vérifié. Les points
ci-dessous sont des compléments, pas des reproches.

### 5.1 `EmulationSession` : 120 lignes, zéro test direct

`zerotag-core/src/nfc/session.rs:1-120` (thread worker, `finish`, `poll_autosave(quiet)`, flag `changed`, arrêt/drop)
n'a aucun `#[test]`. Ce n'est pas grave pour le state machine (couvert par `nfc/emulation.rs` et `chip.rs` sur
`MockBus`), mais la session est **générique sur `B: Bus`** et donc testable sur hôte avec le `mock::MockBus` déjà
présent. Or c'est cette couche qui décide `changed`, le délai d'autosave et le `join` bloquant. Les tests de l'app
utilisent un `Hardware` mocké (`app.rs:1666`, `Mock`), donc ne passent jamais par `EmulationSession`. Ajouter :
`start` + `request_stop` + `finish` retourne changé/inchangé selon ce que le faux bus a écrit ; `poll_autosave(quiet)`
attend le silence ; un worker qui panique (ou une erreur de `Bus`) ne tue pas l'appelant (voir 1.4). C'est le test
qui manque le plus, et il couvrirait 1.5 et 1.4 en même temps.

### 5.2 Tests de bord manquants

- `fb::changed_row_runs` n'a qu'un test (`fb.rs:86-100`) et ne couvre pas `current.len() < row_bytes` ni `row_bytes == 0`
  (le débordement de `fb.rs:22`) ;
- `config::save_setting` : pas de test sur fichier illisible / commentaire préservé / échec d'écriture (voir 1.1) ;
- `crypto::Keys::load` : aucun test direct (les tests de `image.rs` passent par des clés en mémoire) ; un test
  « fichier de 161 octets » et « fichier d'un octet » fixerait le comportement de 1.6 ;
- `db::fold` : le test ne couvre que `é`/`Pokémon` (`db.rs:255-262`) ; ajouter `ß`, `æ`, `œ`, `ÿ`, majuscules ;
- `cap_setup` : les 4 tests avec faux `sh` ne couvrent pas le délai d'attente ni `Disconnected` (`cap_setup.rs:120`).

### 5.3 Points déjà bien couverts (à ne pas casser)

`online_download` est `#[ignore]` pour ne pas dépendre du réseau en test normal — bon choix ; le test de l'annulation
d'une mise en ligne (`app.rs:2317`) et ceux de `can_flush` (`app.rs:2083-2091`) sont exactement au bon niveau. Les
exemples `render_*` ne sont pas des tests mais restent utiles pour la revue visuelle.

---

## 6. Outillage, CI, paquets, documentation

### 6.1 Aucune CI — **priorité 1**

Il n'y a pas de `.github/` : 114 tests verts, 20 avertissements clippy et 414 diffs fmt sont vérifiés à la main.
Pour un projet publié sur le store et mis à jour à chaque version, un workflow minimal sur `ubuntu-latest` (les tests
sont tous hôtes, aucun aarch64 requis) rapporterait immédiatement :

```yaml
on: [push, pull_request]
jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - run: cd rust && cargo test --release
      - run: cd rust && cargo clippy --workspace --all-targets -- -D warnings
```

Le `cargo clippy -D warnings` ne passe qu'après le nettoyage de 6.3 (une petite passe) ; `cargo fmt --check` est à
ajouter seulement après la décision de 6.2. Le build croisé aarch64 n'est pas nécessaire dans la CI (cible dédiée),
mais peut rester un job manuel/optionnel pour éviter de casser `packaging/build-rust-deb.sh`.

### 6.2 Pas de `rustfmt.toml` : `cargo fmt` réécrirait 414 endroits

`cargo fmt --all --check` produit 414 diffs sur 45 fichiers, les plus touchés étant `zerotag-app/src/app.rs` (106),
`nfc/emulation.rs` (22), `ui/src/widgets.rs` (20), `nfc/chip.rs` (16), `amiibo/library.rs` (16), `amiibo/db.rs` (14),
`app/src/gh0st.rs` (13), `ui/src/font.rs` (12). Le style actuel est compact et cohérent (lignes denses, une-ligne
`match`, structs sur une ligne), visiblement tenu à la main. Il faut choisir explicitement :

1. adopter rustfmt : un commit `cargo fmt --all` unique (le diff est purement mécanique, les tests restent verts), puis
   `cargo fmt --check` en CI ;
2. garder le style manuel : ne pas mettre `fmt` en CI et l'écrire dans `CLAUDE.md` pour qu'un futur contributeur (ou
   agent) ne lance pas un `cargo fmt` massif par inadvertance.

Sans décision, un outil lancé un jour produira un diff de 414 hunks difficile à relire.

### 6.3 20 avertissements clippy, tous triviaux

Aucun n'est un bug ; ils se corrigent en une passe d'une heure. Détail (core lib 9, ui lib 10, +1 vu seulement dans
le test ui) :

- `too_many_arguments` (5) : `ui/src/widgets.rs:24, 37, 47` (8 à 9 args), `ui/src/canvas.rs:56`, `ui/src/font.rs:151`
  — des structs d'options ou `#[allow]` justifié sur ces helpers de dessin ;
- `type_complexity` (4) : `nfc/emulation.rs:79, 86, 88` (les `Box<dyn FnMut…>` des `EmulationOptions`), `ui/src/thumbs.rs:20`
  — `type` alias ou `#[allow]` ;
- `chunks_exact` à taille constante (3) : `input.rs:270`, `thumbs.rs:52, 53` — passer à `as_chunks` (stable récent) ;
- `manual_div_ceil` (2) : `nfc/chip.rs:225`, `nfc/emulation.rs:217` — `div_ceil` ;
- un chacun : `audio.rs:122` (boucle sur `round` indexant `LEAD`, `needless_range_loop`), `audio.rs:201` (boucle
  d'écriture PCM vers `aplay` sans hint de spin ; voir ci-dessous), `chip.rs:419` (`field_reassign_with_default`),
  `ui/src/screens/settings.rs:26` (`derivable_impls`), `ui/src/thumbs.rs:82` (`manual_checked_ops`),
  `ui/src/screens/manual.rs:184` (`identity_op`, dans un test seulement : `(2i32 * 97) % 304` = `194 % 304`).

Le `while !MUSIC_STOP.load(...) && stdin.write_all(...).is_ok() {}` d'`audio.rs:201` mérite un coup d'œil à part :
clippy demande un hint de spin parce que la condition peut rester vraie sans bloquer (si `write_all` retourne `Ok`
immédiatement sur un pipe non plein) ; un `yield_now()` ou une petite pause n'est pas nécessaire dans le cas normal
(le `write_all` bloque sur le tampon `aplay`), mais un `std::thread::yield_now()` en fin de tour est inoffensif et
fait taire l'avertissement.

### 6.4 Paquet Debian : `--locked`, version dupliquée, commentaire sur les vignettes

- `packaging/build-rust-deb.sh:34` lance `cargo build --release …` sans `--locked` : une résolution de dépendances
  inattendue (nouveau `Cargo.lock` ou mise à jour d'une crate) peut entrer dans un paquet publié. `Cargo.lock` est
  commité, donc `--locked` est sûr et souhaitable.
- La version est lue dans `rust/Cargo.toml:25` (`sed`) et dupliquée dans `app-builder.json:4` (1.0.4 aujourd'hui,
  alignés) : le script pourrait vérifier l'égalité et échouer sinon, comme le fait le `sed` pour le Cargo.toml seul.
- `--revision` (`:19`) ne valide pas son argument (un `--revision ""` passerait, un `--revision --with-images`
  consommerait l'option suivante) : ajouter `[ -n "$REVISION" ]` et un motif `[A-Za-z0-9.~+-]*`.
- Contradiction sur les vignettes : l'en-tête `build-rust-deb.sh:7-8` dit « only packaged with `--with-images`, for a
  private build; the public package never contains them », tandis que `README.md:65-67` dit « the `.deb` includes a
  small picture of each amiibo » et `README.md:98` dit que le script par défaut produit « no thumbnails ». Le
  `CLAUDE.md` racine indique pourtant que le paquet publié sur le store est construit avec `--with-images` (« WITH
  images for the store, the user wants them in »). Il faut harmoniser les trois textes : soit le paquet public
  contient les vignettes (et `build-rust-deb.sh:7-8` est périmé), soit il ne les contient pas (et `README.md:65` doit
  préciser « the release built with `--with-images` »). `THIRD_PARTY.md:10` dit déjà « see the AmiiboAPI project » pour
  la licence des images, ce qui est cohérent avec leur redistribution.
- Constats positifs : pas de script de maintenance (règle du store), statique, `Depends: fonts-noto-cjk` + `Recommends:
  curl, alsa-utils, sudo` (les trois optionnels dégradent proprement, vérifié par le code), `conffiles` pour
  `/etc/zerotag.conf`, vignettes jamais dans le dépôt (`assets/amiibo/images` est git-ignoré / non livré par défaut).

### 6.5 Documentation

- `README.md:97` dit `# 100+ tests` : c'est vrai mais sous-vendu (114 verts, 1 ignoré) ; `100+` reste honnête.
- `README.md:107-108` : la liste `--screen` omet `capsetup` (voir 4.3).
- `THIRD_PARTY.md` : aucune ligne pour `libc`, pourtant dépendance directe de `zerotag-app` (`zerotag-app/Cargo.toml`,
  utilisée par `gh0st.rs`) — licence MIT OR Apache-2.0, à ajouter comme les autres. `tempfile` (dev-dependency) n'a
  pas besoin d'y figurer.
- `config.rs:11` / `i18n.rs:2` (voir 3.2) ; `main.rs:4` (voir 4.3).
- `CHANGELOG.md` est à jour jusqu'à 1.0.4 et clair ; `Cargo.lock` est commité ; `app-builder.json` et le workspace
  portent la même version. `legacy/` n'est plus documenté comme alternatif actif dans le README (section dédiée
  correcte).

---

## 7. Ce qui est déjà bon (à ne pas casser)

- **Séparation et testabilité** : 3 crates sans dépendance circulaire, `zerotag-core` sans UI, `Hardware` trait côté
  app, `Bus` trait côté NFC, state machine Type 2 pure (`handle_type2`), `MockBus` et faux tag dans les tests :
  114 tests verts sur hôte sans matériel. C'est ce qui rend les correctifs de cette revue peu risqués.
- **Erreurs typées là où c'est fait** : `ReadIssue` (`scan.rs:31`), `cap_setup::Status`, `ScanPhase`, `SessionResult`
  documenté — le modèle à généraliser (2.1) existe déjà dans le code.
- **Sécurité des secrets** : `zeroize` sur les clés dérivées (`crypto.rs:90-96`), sur le tampon de lecture des clés
  (`crypto.rs:80`) et sur le mot de passe (`cap_setup.rs`, effacé avant et après), fichiers en `0600`, dossier d'état
  créé en `0700` (`state.rs:94`), aucune clé embarquée, mot de passe passé sur le `stdin` de `sudo` sans shell,
  `curl` lancé par arguments sans shell avec `--proto =https`, suppression des backups précédée d'un écrasement zéro
  (best effort, voir 1.10). Les `unsafe` sont localisés (`gh0st.rs` pour les syscalls, `font.rs:43` pour le mmap) et
  portent des commentaires `SAFETY`.
- **Écritures atomiques déjà en place** pour l'état de bibliothèque (`state.rs:88-116`, avec `sync_all`) et les images
  (`library.rs:62-79`) : généraliser ce motif à `config.rs` (1.1) et un `.tmp` unique (1.2).
- **i18n** : source unique `tools/i18n_strings.tsv` (188 chaînes × 4 langues, chinois inclus), générateur qui refuse
  les doublons et les chaînes vides, table générée commitée pour ne pas exiger Python à la compilation, tests de
  rendu dans toutes les langues.
- **NFC / affichage** : les leçons durement acquises sont dans le code — `changed_row_runs` + `can_flush` pour ne pas
  tenir le bus SPI pendant une session de lecture, rotation d'UID différée, autosave sur silence, compteurs sans
  verrou, arrêt propre par `request_stop`. Voir `CLAUDE.md` pour les mesures sur l'appareil et les limites connues
  (pas de régression à introduire ici).
- **Packaging et versions** : paquet sans script de maintenance, statique, `conffiles`, Recommends cohérents, pas de
  vignettes dans le dépôt, versions 1.0.4 alignées, `Cargo.lock` commité, `CHANGELOG.md` clair.
- **Style** : commentaires rares et utiles, en-têtes de module explicatifs, noms cohérents, code compact facile à
  relire ; les 20 avertissements clippy sont cosmétiques.

## 8. Ordre suggéré

1. **CI** (§6.1), puis passe de nettoyage clippy (§6.3) pour que `clippy -D warnings` soit vert ; trancher le style
   fmt (§6.2, commit unique ou règle écrite).
2. **Test `EmulationSession`** avec `MockBus` et **contrat `error` + `changed`** (§5.1, §1.5, §1.4) — c'est la zone
   qui a déjà eu un bug de sauvegarde en 1.0.4 et la seule sans test direct.
3. **`save_setting` atomique** et distinction fichier absent / illisible (§1.1) ; repli `HOME` hors `/tmp` (§1.7).
4. **Erreur typée au démarrage NFC** (§2.1), puis messages affichés : anglais du cœur (§2.2/§3.1) et `"Inconnu"`
   (§3.2).
5. **Créations sans écrasement + `.tmp` unique** (§1.2), `Keys::load` borné (§1.6).
6. **Petites corrections ciblées** : `fold` (§1.8), `fb.rs` (§1.9), divers §1.10, `catalogue.rs:48`, `help.rs`,
   `settings.rs` (§4.4), index Settings partagés (§4.2).
7. **Documentation et paquet** : `--locked` + contrôle de version + texte vignettes (§6.4), `--screen`/exemples/aide
   (§4.3), `THIRD_PARTY.md` (`libc`) et commentaires 3 langues (§6.5, §3.2), validation des placeholders (§3.3).
