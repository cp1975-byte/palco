# Palco on an iPhone or iPad

[Português](iphone.pt-PT.md) · [Español](iphone.es.md)

There are two ways. Both are free.

| | Web version | App |
| --- | --- | --- |
| To install | 1 minute, on the iPhone alone | about 30 minutes, with a Windows PC or a Mac |
| To renew | never | every 7 days, with the computer |
| Without internet | yes | yes |
| Songs, sheets, setlists, metronome, tracks | yes | yes |
| Sync with computers, band, MIDI, tuner, importing from sites | no | yes |

If in doubt, start with the web version. To take the songs to the app later: **More ▸ Connections ▸ Computer and tablet ▸ Save a copy**, and open that copy in the other Palco.

## Web version

1. On the iPhone, open **https://cp1975-byte.github.io/palco/** in Safari.
2. Tap **Share** (the square with an arrow; on some iPhones it is inside **•••**).
3. Tap **Add to Home Screen**, then **Add**.
4. Open Palco from the new icon.

It needs iOS 16 or newer. The songs stay only on this iPhone: deleting the icon deletes them, so save a copy now and then. Songs added in Safari do not go to the icon.

## App

Apple only lets in apps signed with somebody's Apple ID. Here you sign it with yours, using a free program, AltServer. Your songs are not touched when you renew.

**What you need:** the iPhone and its cable, a computer, your Apple ID, and the file ending in `-iphone-ipad.ipa` from the [Releases page](https://github.com/cp1975-byte/palco/releases), downloaded on the computer.

### 1. Prepare the computer

**Windows**

1. Install **iTunes** and **iCloud** from Apple's site, not from the Microsoft Store: [the links are in AltStore's instructions](https://faq.altstore.io). If you have the Store ones, uninstall them first.
2. Install **AltServer** from [altstore.io](https://altstore.io) and open it. Its icon appears near the clock (perhaps behind the little **^** arrow).
3. Restart the computer and open AltServer again.

**Mac**

1. Install **AltServer** from [altstore.io](https://altstore.io) and open it. Its icon appears in the bar at the top.

### 2. Connect the iPhone

1. Connect it with the cable and unlock it.
2. If it asks whether to trust this computer, tap **Trust** and type the iPhone's code.

### 3. Install Palco

1. **Windows:** hold the **Shift** key (the one with the ⇧ arrow) and click the AltServer icon. **Mac:** hold **Option** (⌥) and click it.
2. Choose **Sideload .ipa…**, then your iPhone.
3. Pick the Palco file.
4. Type your Apple ID and password, and the code Apple sends you, if it asks.
5. Wait for the message that it is installed.

Dragging the file onto the icon does nothing.

### 4. Allow it on the iPhone

1. **Settings ▸ General ▸ VPN & Device Management** ▸ tap your Apple ID ▸ **Trust**.
2. Open Palco. If the iPhone asks for **Developer Mode**: **Settings ▸ Privacy & Security ▸ Developer Mode**, turn it on and restart. (It only shows up after an app was installed this way.)
3. When Palco asks to find devices on the local network, tap **Allow**: the sync needs it.

### Every 7 days

With a free Apple ID the app stops opening after 7 days. Do part 3 again, with the same Apple ID and **without deleting the app**: the songs stay. With a free Apple ID an iPhone takes at most 3 apps of this kind.

### When something fails

| What you see | What to do |
| --- | --- |
| "No connected devices" | Install iTunes and iCloud from Apple's site, restart the computer, unlock the iPhone and tap **Trust**. Try another cable or socket. |
| There is no **Sideload .ipa…** | Hold Shift (Option on a Mac) *before* clicking the icon. |
| AltStore, error 1200 | That is AltStore on the iPhone not finding the computer. You do not need AltStore: install from AltServer, as in part 3. |
| "Untrusted Developer" | Part 4, step 1. |
| The app no longer opens | The 7 days are over: part 3 again. |

[Sideloadly](https://sideloadly.io) does the same as AltServer, if you prefer a normal window: connect the iPhone, drag in the file, type the Apple ID, **Start**.

### Is it safe?

- The iPhone goes on protecting each app from the others: Palco only sees what you give it.
- Developer Mode mostly matters to someone with your unlocked iPhone connected to a computer. You may turn it off, but the app does not open while it is off.
- Your password goes to AltServer, which uses it to talk to Apple. If you would rather not, create a second Apple ID just for this.
- Only install files from this project's Releases page.
