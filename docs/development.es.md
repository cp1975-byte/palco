# Compilar Palco, y cómo está hecho

[English](development.md) · [Português (Portugal)](development.pt-PT.md) · **Español**

La app se explica en el [README](../README.es.md).

## Importar

Canciones ▸ importar (o Utilidades ▸ carpeta de importación) recibe archivos de otras apps de cancioneros y convierte
cada canción en una canción nueva: ChordPro (`.cho`, `.chordpro`, `.chopro`, `.pro`, con varias canciones por
archivo), OnSong (`.onsong`), canciones, repertorios y copias `.osb` de OpenSong, copias de SongbookPro
(`.sbp`, `.sbpbackup`, con sus repertorios y carpetas), ZIP de archivos de canciones y paquetes de Palco.
Un cancionero en PDF se lee canción por canción — título, artista, tono, cejilla, tempo, secciones, letra y los
acordes encima de las sílabas correctas — y cada canción se añade en orden. Los PDF escaneados y
la notación musical quedan como partitura.

## Idiomas

La app se abre en inglés. Utilidades (botón del engranaje) ▸ Idioma cambia entre English,
Português (Portugal), Français y Español. Todo el texto de la interfaz está en
`src/i18n/strings.tsv` — una línea por texto: portugués (como está escrito en el código), inglés,
francés y español, separados por tabulaciones. Para añadir un idioma, agregue allí una columna y su nombre a
`LANGUAGES` en `src/i18n.rs`. En el código, `tr("…")` traduce un texto y `crate::tf!("…{n}…")`
traduce una plantilla de `format!`.

## Licencia

MIT — véase `LICENSE`. Palco es un proyecto independiente, sin relación con ninguna otra app de cancioneros;
lee formatos de archivo comunes (ChordPro, texto `.onsong`, canciones OpenSong) para poder traer las bibliotecas.

## Ordenador (usado para comprobaciones)

    cargo build
    ./target/debug/palco                         # arranque normal
    ./target/debug/palco --screenshot out.png    # dibuja ~120 fotogramas, guarda la ventana y sale
    PALCO_LANG=fr ./target/debug/palco           # arranca en otro idioma (en, pt, fr, es)
    ./target/debug/palco --open songs            # arranca en una pantalla (songs, sets, style, playback, tuner, diagrams,
                                                 # tones, trash, history, flow, restore, web, drawing, folder, folderpick, bandset, ...)
                                                 # groups, artist, files, band, midi, cloud, projector,
                                                 # replace, usage, cavaquinho, solfege, profiles,
                                                 # lyricsonly, chordsonly, sectioncolors, tunerguitar, stage, stage2;
                                                 # con --screenshot también: page2, fitpage, sheet, sheethalf
                                                 # (sheet/sheethalf imprimen la canción actual en PDF y la muestran como partitura)

Las canciones se guardan en la carpeta de datos del usuario (`Palco/library.json`); las exportaciones preguntan dónde guardar, empezando en `Documents/Palco`.

## Android

El mismo crate se compila como biblioteca de Android (`android_main` en `src/lib.rs`, eframe con
`android-native-activity`). Cada release de GitHub incluye un APK listo (Android 8+; con ARM de 64 bits, ARM de 32 bits y x86_64),
firmado con una clave de prueba: cópielo al teléfono y permita «instalar apps desconocidas».

Volver a compilar (herramientas instaladas en esta máquina en la carpeta del usuario: SDK/NDK en `~/Android/Sdk`,
Java para firmar en `~/.local/palco-tools/jre`):

    export ANDROID_HOME=~/Android/Sdk ANDROID_NDK_ROOT=~/Android/Sdk/ndk/27.3
    export PATH=~/.local/palco-tools/jre/bin:$PATH
    export CARGO_APK_RELEASE_KEYSTORE=~/.android/debug.keystore CARGO_APK_RELEASE_KEYSTORE_PASSWORD=android
    cargo apk build --lib --release        # -> target/release/apk/palco.apk

En Android se dibuja con wgpu (Vulkan / OpenGL ES). Probado en un emulador de tableta Android 13 (1280×800):
se abre, dibuja, no queda debajo de la barra de tareas y los toques funcionan. Un fallo al arrancar queda registrado en `adb logcat -s Palco`
y en `last-error.txt` en la carpeta privada de la app.

Escritura: el teclado del sistema pasa por un pequeño auxiliar en Java (`android/Ime.java`) para que
letras como ç, ã y é funcionen. `android/Web.java` abre páginas que rechazan apps (Cifra Club) en un
navegador oculto con los anuncios bloqueados. `android/Files.java` abre el selector de archivos del sistema, «guardar como»,
el menú de compartir y la impresión; `android/Midi.java` se comunica con dispositivos MIDI por USB y Bluetooth. Su forma compilada, `android/palco-ime.dex`, está en el repositorio; después
de cambiar un archivo Java ejecute `android/build-dex.sh` (necesita Java y el jar del compilador de Eclipse en
`~/.local/palco-tools/ecj`).

El afinador necesita el permiso del micrófono (declarado en el manifiesto; concédalo en los
ajustes de la app en el teléfono si no se le pide).

`.github/workflows/android.yml` prueba la app en un emulador y, con una etiqueta de versión, compila el `.apk` firmado y lo añade a la versión.
Para eso el repositorio necesita el secreto `ANDROID_KEYSTORE`: el archivo de la clave en base64 (`base64 -w0 ~/.android/debug.keystore`),
y `ANDROID_KEYSTORE_PASSWORD` cuando la contraseña no es `android`. Tiene que ser la clave de las versiones anteriores, o los móviles rechazan la actualización.

Actualizaciones (`src/renew.rs`): la app lee la lista de versiones, descarga el archivo de su sistema y solo lo usa cuando su SHA-256 es
el que indica GitHub. `palco --update` hace lo mismo sin la ventana; los `packaging/*/check-update.*` lo prueban en cada sistema.

## Mac

    ./packaging/apple/make-mac.sh                # -> dist/Palco-<versión>-mac.dmg

Se ejecuta en un Mac con Xcode, Rust y cmake, y hace una sola app para los dos tipos de procesador. `cargo build
--no-default-features --features metal` compila solo el programa. La app publicada no tiene detrás una cuenta de pago de Apple,
así que macOS pide una confirmación la primera vez (Ajustes del Sistema ▸ Privacidad y seguridad ▸
"Abrir igualmente"; los pasos están dentro del `.dmg`).

## iPhone y iPad

    ./packaging/apple/make-ios.sh                # -> dist/Palco-<versión>-iphone-ipad.ipa
    ./packaging/apple/make-ios.sh sim            # -> dist/sim/Palco.app, para el simulador
    ./packaging/apple/check-sync.sh <programa del Mac>   # una sincronización real entre el Mac y el simulador

Apple solo deja entrar apps firmadas con el Apple ID de alguien, y el `.ipa` no lleva firma. Instálelo con
[AltStore](https://altstore.io) o [Sideloadly](https://sideloadly.io), desde un PC con Windows o un Mac, con su propio Apple ID:
con uno gratuito hay que renovarlo cada 7 días. Todos los pasos están en [iphone.es.md](iphone.es.md). TestFlight y la App Store exigen una cuenta de desarrollador de Apple de pago.

Se dibuja con wgpu (Metal). Lo que solo el sistema sabe hacer está en `apple/PalcoApple.m` (compartido con el Mac), llamado desde
`src/apple.rs`. En un iPhone una app no puede usar anuncios para toda la red sin permiso de Apple; por eso los dispositivos se encuentran
preguntando a cada dirección de la red (UDP 48733, `ask_around` en `src/app/connect.rs`).
`.github/workflows/apple.yml` compila las dos en los Mac de GitHub, abre la app en los simuladores y sincroniza un Mac con un iPhone.

## Versión web

    ./packaging/web/make-web.sh                  # -> dist/web, para poner en cualquier sitio https
    python3 -m http.server -d dist/web 8000      # probarla: http://localhost:8000

Necesita Rust con el destino `wasm32-unknown-unknown`, clang, python3 con Pillow y `wasm-bindgen-cli`. Es el mismo programa
en una página (WebGL): `src/web.rs` y `web/palco.js` hablan con el navegador, `src/os.rs` hace las veces de los archivos, y la
biblioteca se queda en el navegador de ese dispositivo (IndexedDB); no se envía nada a ninguna parte. `.github/workflows/web.yml` la compila,
la usa en WebKit y Chrome, la abre en Safari en un iPhone simulado y, en cada versión, la pone en la rama `gh-pages`.

## Ordenador: Estudio IA y sincronización

El Estudio IA funciona solo en el ordenador. En el primer uso descarga tres modelos en
`~/.local/share/Palco/modelos` (unos 650 MB): MDX-Net «Voc_FT» (separación de la voz, ejecutado con ONNX Runtime),
Whisper large-v3-turbo (letra, ejecutado con whisper.cpp) y el modelo de acordes BTC de ChordMini
([ChordMini](https://github.com/ptnghia-j/ChordMini), MIT, convertido a ONNX y guardado en las releases
de este proyecto; su entrada, un espectro constant-Q como el de librosa, se calcula en Rust). A partir de ahí todo funciona sin internet.
Los enlaces se descargan con [yt-dlp](https://github.com/yt-dlp/yt-dlp) y, para YouTube, [Deno](https://deno.com) (ambos descargados en el primer uso). Las pistas de Spotify llegan con [spotDL](https://github.com/spotDL/spotify-downloader), que toma el audio de la pista correspondiente de YouTube Music, y [FFmpeg](https://ffmpeg.org) (unos 170 MB en el primer uso). Use solo
grabaciones que tenga derecho a usar.

    ./target/release/palco --analyse song.mp3 [carpeta de modelos] [idioma]   # cifrado sin abrir la ventana

Sincronización entre dispositivos: el ordenador escucha en el puerto TCP 48732 y se anuncia en el UDP 48730
(el mismo puerto de anuncio que la conexión con la banda); también responde en el UDP 48733 a quien pregunte por ordenadores. La tableta envía su biblioteca; el ordenador la combina con
lo que ambos tenían en la última sincronización (a tres bandas) y los dos se quedan con el resultado.

Tarjeta gráfica: la compilación normal (`gpu` viene activado) ejecuta Whisper en la tarjeta gráfica mediante Vulkan y la separación
de la voz mediante el proveedor WebGPU de ONNX Runtime (Dawn, BSD-3-Clause; `libwebgpu_dawn.so` /
`webgpu_dawn.dll` debe estar junto al programa). Ambos recurren al procesador si hace falta; `PALCO_GPU=off`
lo fuerza, `PALCO_TIMES=1` muestra cuánto tarda cada etapa. Para compilar se necesitan el Vulkan SDK (`VULKAN_SDK`) y
libclang (`LIBCLANG_PATH`) para los enlaces con whisper.cpp; `cargo build --no-default-features`
compila sin ello. El `glslc` de los SDK recientes rechaza uno de los shaders de whisper.cpp al optimizar; compile
ese shader sin `-O`, quite el `OpExecutionMode … RoundingModeRTE` repetido y ejecute `spirv-opt -O`.

Paquete de Linux: `packaging/linux/make-package.sh` → `dist/palco-<versión>-linux-x86_64.tar.gz`
(programa, biblioteca de la tarjeta gráfica, icono, entrada en el menú e `install.sh` para la carpeta del propio usuario). El script compila
whisper.cpp para cualquier PC con AVX2 (`GGML_NATIVE=OFF`) en su propia carpeta de compilación.
`packaging/linux/make-packages.sh` crea todos los paquetes de Linux (.deb, .rpm, .AppImage, Arch, .tar.gz).
Windows: `.github/workflows/build.yml` compila `palco.exe` en las máquinas Windows de GitHub y crea el instalador
con Inno Setup (`packaging/windows/palco.iss`); también ejecuta las pruebas en cada push.

## Sonido en Linux

La versión para ordenador necesita el paquete de desarrollo de ALSA para compilar (`sudo apt install libasound2-dev pkg-config`
en Debian/Ubuntu).

Comprobación real de la importación de internet (necesita red): `cargo test --lib live_ -- --ignored --nocapture`.

## Créditos

- Estudio IA, descargado en el primer uso (no forma parte de este repositorio): [whisper.cpp](https://github.com/ggerganov/whisper.cpp) (MIT) con los pesos de Whisper de OpenAI (MIT); [ONNX Runtime](https://github.com/microsoft/onnxruntime) (MIT) con [Dawn](https://dawn.googlesource.com/dawn) para la tarjeta gráfica (BSD-3-Clause, incluido en la versión para ordenador); el modelo de voz MDX-Net de [Ultimate Vocal Remover](https://github.com/Anjok07/ultimatevocalremovergui) (MIT); [yt-dlp](https://github.com/yt-dlp/yt-dlp) (Unlicense); [Deno](https://github.com/denoland/deno) (MIT); [spotDL](https://github.com/spotDL/spotify-downloader) (MIT); [FFmpeg](https://ffmpeg.org) (GPL/LGPL, usado como programa separado).
- Las copias de otras apps se leen con [SQLite](https://sqlite.org) (dominio público) mediante [rusqlite](https://github.com/rusqlite/rusqlite) (MIT).
- Tipo de letra [Inter](https://github.com/rsms/inter), de The Inter Project Authors, bajo la SIL Open Font License 1.1 (`assets/fonts/Inter-LICENSE.txt`).
