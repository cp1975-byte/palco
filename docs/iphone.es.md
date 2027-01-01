# Palco en un iPhone o iPad

[English](iphone.md) · [Português](iphone.pt-PT.md)

Hay dos maneras. Las dos son gratis.

| | Versión web | App |
| --- | --- | --- |
| Instalar | 1 minuto, solo con el iPhone | unos 30 minutos, con un PC Windows o un Mac |
| Renovar | nunca | cada 7 días, con el ordenador |
| Sin internet | sí | sí |
| Canciones, partituras, repertorios, metrónomo, pistas | sí | sí |
| Sincronizar con ordenadores, banda, MIDI, afinador, importar de sitios web | no | sí |

En caso de duda, empiece por la versión web. Para llevar después las canciones a la app: **Más ▸ Conexiones ▸ Ordenador y tableta ▸ Guardar una copia**, y abra esa copia en el otro Palco.

## Versión web

1. En el iPhone, abra **https://cp1975-byte.github.io/palco/** en Safari.
2. Toque **Compartir** (el cuadrado con una flecha; en algunos iPhone está dentro de **•••**).
3. Toque **Añadir a pantalla de inicio** y luego **Añadir**.
4. Abra Palco desde el icono nuevo.

Necesita iOS 16 o posterior. Las canciones se quedan solo en este iPhone: borrar el icono las borra, así que guarde una copia de vez en cuando. Las canciones añadidas en Safari no pasan al icono.

## App

Apple solo deja entrar apps firmadas con el Apple ID de alguien. Aquí la firma con el suyo, mediante un programa gratuito, AltServer. Al renovar, sus canciones se quedan como estaban.

**Qué hace falta:** el iPhone y su cable, un ordenador, su Apple ID, y el archivo que acaba en `-iphone-ipad.ipa` de la [página Releases](https://github.com/cp1975-byte/palco/releases), descargado en el ordenador.

### 1. Preparar el ordenador

**Windows**

1. Instale **iTunes** e **iCloud** desde el sitio de Apple, no desde Microsoft Store: [los enlaces están en las instrucciones de AltStore](https://faq.altstore.io). Si tiene los de la Store, desinstálelos primero.
2. Instale **AltServer** desde [altstore.io](https://altstore.io) y ábralo. El icono aparece junto al reloj (quizá detrás de la flechita **^**).
3. Reinicie el ordenador y vuelva a abrir AltServer.

**Mac**

1. Instale **AltServer** desde [altstore.io](https://altstore.io) y ábralo. El icono aparece en la barra de arriba.

### 2. Conectar el iPhone

1. Conéctelo con el cable y desbloquéelo.
2. Si pregunta si confía en este ordenador, toque **Confiar** y escriba el código del iPhone.

### 3. Instalar Palco

1. **Windows:** mantenga pulsada la tecla **Mayús** (Shift, la de la flecha ⇧) y haga clic en el icono de AltServer. **Mac:** mantenga pulsada **Opción** (⌥) y haga clic en él.
2. Elija **Sideload .ipa…** y luego su iPhone.
3. Elija el archivo de Palco.
4. Escriba su Apple ID y la contraseña, y el código que envíe Apple, si lo pide.
5. Espere el mensaje de que está instalado.

Arrastrar el archivo encima del icono no hace nada.

### 4. Autorizar en el iPhone

1. **Ajustes ▸ General ▸ VPN y gestión de dispositivos** ▸ toque su Apple ID ▸ **Confiar**.
2. Abra Palco. Si el iPhone pide el **Modo de desarrollador**: **Ajustes ▸ Privacidad y seguridad ▸ Modo de desarrollador**, actívelo y reinicie. (Solo aparece después de instalar una app de esta manera.)
3. Cuando Palco pida encontrar dispositivos en la red local, toque **Permitir**: la sincronización lo necesita.

### Cada 7 días

Con un Apple ID gratuito, la app deja de abrirse a los 7 días. Repita la parte 3, con el mismo Apple ID y **sin borrar la app**: las canciones se quedan. Con un Apple ID gratuito, un iPhone acepta como máximo 3 apps de este tipo.

### Cuando algo falla

| Lo que aparece | Qué hacer |
| --- | --- |
| "No connected devices" | Instale iTunes e iCloud desde el sitio de Apple, reinicie el ordenador, desbloquee el iPhone y toque **Confiar**. Pruebe otro cable u otro puerto. |
| No hay **Sideload .ipa…** | Pulse Mayús (Opción en el Mac) *antes* de hacer clic en el icono. |
| AltStore, error 1200 | Es AltStore en el iPhone, que no encuentra el ordenador. No necesita AltStore: instale desde AltServer, como en la parte 3. |
| "Desarrollador no fiable" | Parte 4, paso 1. |
| La app ya no se abre | Han pasado los 7 días: repita la parte 3. |

[Sideloadly](https://sideloadly.io) hace lo mismo que AltServer, si prefiere una ventana normal: conecte el iPhone, arrastre el archivo, escriba el Apple ID, **Start**.

### ¿Es seguro?

- El iPhone sigue protegiendo cada app de las demás: Palco solo ve lo que usted le da.
- El Modo de desarrollador importa sobre todo si alguien tiene su iPhone desbloqueado y conectado a un ordenador. Puede desactivarlo, pero la app no se abre mientras esté desactivado.
- La contraseña va a AltServer, que la usa para hablar con Apple. Si lo prefiere, cree un segundo Apple ID solo para esto.
- Instale solo archivos de la página Releases de este proyecto.
