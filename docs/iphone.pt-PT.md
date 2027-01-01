# Palco no iPhone ou iPad

[English](iphone.md) · [Español](iphone.es.md)

Há duas maneiras. As duas são grátis.

| | Versão web | App |
| --- | --- | --- |
| Instalar | 1 minuto, só com o iPhone | cerca de 30 minutos, com um PC Windows ou um Mac |
| Renovar | nunca | a cada 7 dias, com o computador |
| Sem internet | sim | sim |
| Músicas, partituras, alinhamentos, metrónomo, faixas | sim | sim |
| Sincronizar com computadores, banda, MIDI, afinador, importar de sites | não | sim |

Na dúvida, comece pela versão web. Para levar depois as músicas para a app: **Mais ▸ Ligações ▸ Computador e tablet ▸ Guardar uma cópia**, e abra essa cópia no outro Palco.

## Versão web

1. No iPhone, abra **https://cp1975-byte.github.io/palco/** no Safari.
2. Toque em **Partilhar** (o quadrado com uma seta; em alguns iPhones está dentro de **•••**).
3. Toque em **Adicionar ao ecrã principal** e depois em **Adicionar**.
4. Abra o Palco pelo ícone novo.

Precisa do iOS 16 ou mais recente. As músicas ficam só neste iPhone: apagar o ícone apaga-as, por isso guarde uma cópia de vez em quando. As músicas juntadas no Safari não passam para o ícone.

## App

A Apple só deixa entrar apps assinadas com o Apple ID de alguém. Aqui assina-a com o seu, através de um programa grátis, o AltServer. Ao renovar, as suas músicas ficam como estavam.

**O que é preciso:** o iPhone e o cabo, um computador, o seu Apple ID, e o ficheiro que acaba em `-iphone-ipad.ipa` da [página Releases](https://github.com/cp1975-byte/palco/releases), descarregado no computador.

### 1. Preparar o computador

**Windows**

1. Instale o **iTunes** e o **iCloud** a partir do site da Apple, não da Microsoft Store: [as ligações estão nas instruções do AltStore](https://faq.altstore.io). Se tiver os da Store, desinstale-os primeiro.
2. Instale o **AltServer** a partir de [altstore.io](https://altstore.io) e abra-o. O ícone aparece ao pé do relógio (talvez atrás da setinha **^**).
3. Reinicie o computador e volte a abrir o AltServer.

**Mac**

1. Instale o **AltServer** a partir de [altstore.io](https://altstore.io) e abra-o. O ícone aparece na barra de cima.

### 2. Ligar o iPhone

1. Ligue-o com o cabo e desbloqueie-o.
2. Se perguntar se confia neste computador, toque em **Confiar** e escreva o código do iPhone.

### 3. Instalar o Palco

1. **Windows:** mantenha premida a tecla **Shift** (a que tem a seta ⇧) e clique no ícone do AltServer. **Mac:** mantenha premida a **Option** (⌥) e clique nele.
2. Escolha **Sideload .ipa…** e depois o seu iPhone.
3. Escolha o ficheiro do Palco.
4. Escreva o seu Apple ID e a palavra-passe, e o código que a Apple enviar, se o pedir.
5. Espere pela mensagem a dizer que está instalado.

Arrastar o ficheiro para cima do ícone não faz nada.

### 4. Autorizar no iPhone

1. **Definições ▸ Geral ▸ VPN e gestão de dispositivos** ▸ toque no seu Apple ID ▸ **Confiar**.
2. Abra o Palco. Se o iPhone pedir o **Modo de programador**: **Definições ▸ Privacidade e segurança ▸ Modo de programador**, ative-o e reinicie. (Só aparece depois de instalar uma app desta maneira.)
3. Quando o Palco pedir para encontrar aparelhos na rede local, toque em **Permitir**: a sincronização precisa disso.

### A cada 7 dias

Com um Apple ID gratuito, a app deixa de abrir ao fim de 7 dias. Repita a parte 3, com o mesmo Apple ID e **sem apagar a app**: as músicas ficam. Com um Apple ID gratuito, um iPhone aceita no máximo 3 apps deste género.

### Quando algo falha

| O que aparece | O que fazer |
| --- | --- |
| "No connected devices" | Instale o iTunes e o iCloud do site da Apple, reinicie o computador, desbloqueie o iPhone e toque em **Confiar**. Experimente outro cabo ou outra entrada. |
| Não há **Sideload .ipa…** | Prima Shift (Option no Mac) *antes* de clicar no ícone. |
| AltStore, erro 1200 | É o AltStore do iPhone que não encontra o computador. Não precisa do AltStore: instale pelo AltServer, como na parte 3. |
| "Programador não fidedigno" | Parte 4, passo 1. |
| A app deixou de abrir | Passaram os 7 dias: repita a parte 3. |

O [Sideloadly](https://sideloadly.io) faz o mesmo que o AltServer, se preferir uma janela normal: ligue o iPhone, arraste o ficheiro para lá, escreva o Apple ID, **Start**.

### É seguro?

- O iPhone continua a proteger cada app das outras: o Palco só vê o que lhe der.
- O Modo de programador importa sobretudo se alguém tiver o seu iPhone desbloqueado e ligado a um computador. Pode desligá-lo, mas a app não abre enquanto estiver desligado.
- A palavra-passe vai para o AltServer, que a usa para falar com a Apple. Se preferir, crie um segundo Apple ID só para isto.
- Instale apenas ficheiros da página Releases deste projeto.
