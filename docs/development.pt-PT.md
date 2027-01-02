# Compilar o Palco, e como é feito

[English](development.md) · **Português (Portugal)** · [Español](development.es.md)

A app está explicada no [README](../README.pt-PT.md).

## Importar

Músicas ▸ importar (ou Utilitários ▸ pasta de importação) recebe ficheiros de outras apps de cifras e transforma
cada música numa música nova: ChordPro (`.cho`, `.chordpro`, `.chopro`, `.pro`, com várias músicas por
ficheiro), OnSong (`.onsong`), músicas, alinhamentos e cópias `.osb` do OpenSong, cópias do SongbookPro
(`.sbp`, `.sbpbackup`, com os seus alinhamentos e pastas), ZIPs de ficheiros de músicas e pacotes do Palco.
Um livro de cifras em PDF é lido música a música — título, artista, tom, capo, andamento, secções, letra e os
acordes por cima das sílabas certas — e cada música é acrescentada pela ordem. Os PDFs digitalizados e
as pautas ficam como partitura.

## Línguas

A app abre em inglês. Utilitários (botão da roda dentada) ▸ Idioma muda entre English,
Português (Portugal), Français e Español. Todo o texto da interface está em
`src/i18n/strings.tsv` — uma linha por texto: português (como está escrito no código), inglês,
francês e espanhol, separados por tabulações. Para acrescentar uma língua, junte lá uma coluna e o nome dela a
`LANGUAGES` em `src/i18n.rs`. No código, `tr("…")` traduz um texto e `crate::tf!("…{n}…")`
traduz um modelo de `format!`.

## Licença

MIT — ver `LICENSE`. O Palco é um projeto independente, sem ligação a qualquer outra app de cifras;
lê formatos de ficheiro comuns (ChordPro, texto `.onsong`, músicas OpenSong) para se poderem trazer as bibliotecas.

## Computador (usado para verificações)

    cargo build
    ./target/debug/palco                         # arranque normal
    ./target/debug/palco --screenshot out.png    # desenha ~120 fotogramas, guarda a janela e sai
    PALCO_LANG=fr ./target/debug/palco           # arranca noutra língua (en, pt, fr, es)
    ./target/debug/palco --open songs            # arranca num ecrã (songs, sets, style, playback, tuner, diagrams,
                                                 # tones, trash, history, flow, restore, web, drawing, folder, folderpick, bandset, ...)
                                                 # groups, artist, files, band, midi, cloud, projector,
                                                 # replace, usage, cavaquinho, solfege, profiles,
                                                 # lyricsonly, chordsonly, sectioncolors, tunerguitar, stage, stage2;
                                                 # com --screenshot também: page2, fitpage, sheet, sheethalf
                                                 # (sheet/sheethalf imprimem a música atual em PDF e mostram-na como partitura)

As músicas ficam na pasta de dados do utilizador (`Palco/library.json`); as exportações perguntam onde guardar, a começar em `Documents/Palco`.

## Android

O mesmo crate compila como biblioteca Android (`android_main` em `src/lib.rs`, eframe com
`android-native-activity`). Cada release do GitHub traz um APK pronto (Android 8+; com ARM de 64 bits, ARM de 32 bits e x86_64),
assinado com uma chave de teste: copie-o para o telemóvel e autorize "instalar apps desconhecidas".

Compilar de novo (ferramentas instaladas nesta máquina na pasta do utilizador: SDK/NDK em `~/Android/Sdk`,
Java para assinar em `~/.local/palco-tools/jre`):

    export ANDROID_HOME=~/Android/Sdk ANDROID_NDK_ROOT=~/Android/Sdk/ndk/27.3
    export PATH=~/.local/palco-tools/jre/bin:$PATH
    export CARGO_APK_RELEASE_KEYSTORE=~/.android/debug.keystore CARGO_APK_RELEASE_KEYSTORE_PASSWORD=android
    cargo apk build --lib --release        # -> target/release/apk/palco.apk

No Android o desenho é feito com wgpu (Vulkan / OpenGL ES). Testado num emulador de tablet Android 13 (1280×800):
abre, desenha, não fica por baixo da barra de tarefas e os toques funcionam. Uma falha no arranque fica registada em `adb logcat -s Palco`
e em `last-error.txt` na pasta privada da app.

Escrita: o teclado do sistema passa por um pequeno auxiliar em Java (`android/Ime.java`), para que
letras como ç, ã e é funcionem. `android/Web.java` abre páginas que recusam apps (Cifra Club) num
navegador escondido com os anúncios bloqueados. `android/Files.java` abre o seletor de ficheiros do sistema, "guardar como",
a partilha e a impressão; `android/Midi.java` comunica com aparelhos MIDI por USB e Bluetooth. A forma compilada, `android/palco-ime.dex`, está no repositório; depois
de mudar um ficheiro Java execute `android/build-dex.sh` (precisa de Java e do jar do compilador do Eclipse em
`~/.local/palco-tools/ecj`).

O afinador precisa da autorização do microfone (declarada no manifesto; autorize-a nas
definições da app no telemóvel se não for pedida).

O `.github/workflows/android.yml` testa a app num emulador e, numa etiqueta de versão, compila o `.apk` assinado e junta-o à versão.
Para isso o repositório precisa do segredo `ANDROID_KEYSTORE`: o ficheiro da chave em base64 (`base64 -w0 ~/.android/debug.keystore`),
e de `ANDROID_KEYSTORE_PASSWORD` quando a palavra-passe não é `android`. Tem de ser a chave das versões anteriores, ou os telemóveis recusam a atualização.

Atualizações (`src/renew.rs`): a app lê a lista de versões, descarrega o ficheiro do seu sistema e só o usa quando o SHA-256 é
o que o GitHub indica. `palco --update` faz o mesmo sem a janela; os `packaging/*/check-update.*` testam-no em cada sistema.

## Mac

    ./packaging/apple/make-mac.sh                # -> dist/Palco-<versão>-mac.dmg

Corre num Mac com Xcode, Rust e cmake, e faz uma só app para os dois tipos de processador. `cargo build
--no-default-features --features metal` compila só o programa. A app publicada não tem por trás uma conta paga da Apple,
por isso o macOS pede uma confirmação da primeira vez (Definições do Sistema ▸ Privacidade e segurança ▸
"Abrir mesmo assim"; os passos estão dentro do `.dmg`).

## iPhone e iPad

    ./packaging/apple/make-ios.sh                # -> dist/Palco-<versão>-iphone-ipad.ipa
    ./packaging/apple/make-ios.sh sim            # -> dist/sim/Palco.app, para o simulador
    ./packaging/apple/check-sync.sh <programa do Mac>   # uma sincronização a sério entre o Mac e o simulador

A Apple só deixa entrar apps assinadas com o Apple ID de alguém, e o `.ipa` não traz assinatura. Instale-o com o
[AltStore](https://altstore.io) ou o [Sideloadly](https://sideloadly.io), a partir de um PC com Windows ou de um Mac, com o seu Apple ID:
com um gratuito, é preciso renovar a cada 7 dias. Todos os passos estão em [iphone.pt-PT.md](iphone.pt-PT.md). O TestFlight e a App Store exigem uma conta paga de programador da Apple.

O desenho é feito com wgpu (Metal). O que só o sistema sabe fazer está em `apple/PalcoApple.m` (partilhado com o Mac), chamado a partir de
`src/apple.rs`. Num iPhone uma app não pode usar anúncios para toda a rede sem autorização da Apple; por isso os aparelhos são encontrados
perguntando a cada endereço da rede (UDP 48733, `ask_around` em `src/app/connect.rs`).
O `.github/workflows/apple.yml` compila as duas nos Macs do GitHub, abre a app nos simuladores e sincroniza um Mac com um iPhone.

## Versão web

    ./packaging/web/make-web.sh                  # -> dist/web, para pôr em qualquer site https
    python3 -m http.server -d dist/web 8000      # experimentar: http://localhost:8000

Precisa do Rust com o alvo `wasm32-unknown-unknown`, clang, python3 com Pillow e `wasm-bindgen-cli`. É o mesmo programa
numa página (WebGL): `src/web.rs` e `web/palco.js` falam com o browser, `src/os.rs` faz as vezes dos ficheiros, e a
biblioteca fica no browser desse aparelho (IndexedDB); nada é enviado para lado nenhum. O `.github/workflows/web.yml` compila-a,
usa-a no WebKit e no Chrome, abre-a no Safari de um iPhone simulado e, em cada versão, põe-na no ramo `gh-pages`.

## Computador: Estúdio IA e sincronização

O Estúdio IA só funciona no computador. Na primeira utilização descarrega três modelos para
`~/.local/share/Palco/modelos` (cerca de 650 MB): MDX-Net "Voc_FT" (separação da voz, executado com ONNX Runtime),
Whisper large-v3-turbo (letra, executado com whisper.cpp) e o modelo de acordes BTC do ChordMini
([ChordMini](https://github.com/ptnghia-j/ChordMini), MIT, convertido para ONNX e guardado nas releases
deste projeto; a sua entrada, um espectro constant-Q como o do librosa, é calculada em Rust). A partir daí tudo funciona sem internet.
Os links são descarregados com [yt-dlp](https://github.com/yt-dlp/yt-dlp) e, para o YouTube, [Deno](https://deno.com) (ambos descarregados na primeira utilização). As faixas do Spotify vêm pelo [spotDL](https://github.com/spotDL/spotify-downloader), que vai buscar o áudio da faixa correspondente ao YouTube Music, e pelo [FFmpeg](https://ffmpeg.org) (cerca de 170 MB na primeira utilização). Use só
gravações que tem o direito de usar.

    ./target/release/palco --analyse song.mp3 [pasta dos modelos] [língua]   # cifra sem abrir a janela

Sincronização entre aparelhos: o computador escuta na porta TCP 48732 e anuncia-se na UDP 48730
(a mesma porta de anúncio da ligação à banda); também responde na UDP 48733 a quem perguntar por computadores. O tablet envia a sua biblioteca; o computador junta-a com
o que ambos tinham na última sincronização (a três vias) e os dois ficam com o resultado.

Placa gráfica: a compilação normal (`gpu` vem ligado) executa o Whisper na placa gráfica através do Vulkan e a separação
da voz através do WebGPU do ONNX Runtime (Dawn, BSD-3-Clause; `libwebgpu_dawn.so` /
`webgpu_dawn.dll` tem de estar ao lado do programa). Ambos recorrem ao processador se for preciso; `PALCO_GPU=off`
força-o, `PALCO_TIMES=1` mostra quanto demora cada etapa. Para compilar são precisos o Vulkan SDK (`VULKAN_SDK`) e a
libclang (`LIBCLANG_PATH`) para as ligações ao whisper.cpp; `cargo build --no-default-features`
compila sem isso. O `glslc` dos SDKs recentes recusa um dos shaders do whisper.cpp ao otimizar; compile
esse shader sem `-O`, retire o `OpExecutionMode … RoundingModeRTE` repetido e execute `spirv-opt -O`.

Pacote Linux: `packaging/linux/make-package.sh` → `dist/palco-<versão>-linux-x86_64.tar.gz`
(programa, biblioteca da placa gráfica, ícone, entrada no menu e `install.sh` para a pasta do próprio utilizador). O script compila o
whisper.cpp para qualquer PC com AVX2 (`GGML_NATIVE=OFF`) numa pasta de compilação própria.
`packaging/linux/make-packages.sh` cria todos os pacotes Linux (.deb, .rpm, .AppImage, Arch, .tar.gz).
Windows: `.github/workflows/build.yml` compila o `palco.exe` nas máquinas Windows do GitHub e cria o instalador
com o Inno Setup (`packaging/windows/palco.iss`); também executa os testes a cada push.

## Som no Linux

A versão para computador precisa do pacote de desenvolvimento do ALSA para compilar (`sudo apt install libasound2-dev pkg-config`
em Debian/Ubuntu).

Verificação real da importação da internet (precisa de rede): `cargo test --lib live_ -- --ignored --nocapture`.

## Créditos

- Estúdio IA, descarregado na primeira utilização (não faz parte deste repositório): [whisper.cpp](https://github.com/ggerganov/whisper.cpp) (MIT) com os pesos do Whisper da OpenAI (MIT); [ONNX Runtime](https://github.com/microsoft/onnxruntime) (MIT) com [Dawn](https://dawn.googlesource.com/dawn) para a placa gráfica (BSD-3-Clause, incluído na versão para computador); o modelo de voz MDX-Net do [Ultimate Vocal Remover](https://github.com/Anjok07/ultimatevocalremovergui) (MIT); [yt-dlp](https://github.com/yt-dlp/yt-dlp) (Unlicense); [Deno](https://github.com/denoland/deno) (MIT); [spotDL](https://github.com/spotDL/spotify-downloader) (MIT); [FFmpeg](https://ffmpeg.org) (GPL/LGPL, usado como programa separado).
- As cópias de outras apps são lidas com [SQLite](https://sqlite.org) (domínio público) através de [rusqlite](https://github.com/rusqlite/rusqlite) (MIT).
- Tipo de letra [Inter](https://github.com/rsms/inter), de The Inter Project Authors, sob a SIL Open Font License 1.1 (`assets/fonts/Inter-LICENSE.txt`).
