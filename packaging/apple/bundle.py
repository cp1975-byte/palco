#!/usr/bin/env python3
"""Writes what an Apple app needs beside its program: Info.plist, its texts in each
language and the list of files it opens.

    bundle.py mac|ios|sim <version> <Palco.app/Contents or Palco.app> <resources folder>
"""
import os
import plistlib
import sys

kind, version, top, resources = sys.argv[1:5]
ios = kind != "mac"

LANGS = {
    "en": (
        "Palco uses the microphone for the tuner and to record rehearsals.",
        "Palco looks for your computer and the band's devices on the same network, to sync songs and show the same page.",
        "Palco connects Bluetooth MIDI pedals and keyboards.",
    ),
    "pt-PT": (
        "O Palco usa o microfone no afinador e para gravar os ensaios.",
        "O Palco procura o seu computador e os aparelhos da banda na mesma rede, para sincronizar as músicas e mostrar a mesma página.",
        "O Palco liga pedais e teclados MIDI por Bluetooth.",
    ),
    "fr": (
        "Palco utilise le micro pour l'accordeur et pour enregistrer les répétitions.",
        "Palco recherche votre ordinateur et les appareils du groupe sur le même réseau, pour synchroniser les chansons et montrer la même page.",
        "Palco connecte des pédales et des claviers MIDI Bluetooth.",
    ),
    "es": (
        "Palco usa el micrófono para el afinador y para grabar los ensayos.",
        "Palco busca su ordenador y los dispositivos del grupo en la misma red, para sincronizar las canciones y mostrar la misma página.",
        "Palco conecta pedales y teclados MIDI por Bluetooth.",
    ),
}
KEYS = ("NSMicrophoneUsageDescription", "NSLocalNetworkUsageDescription", "NSBluetoothAlwaysUsageDescription")


def texts(lang):
    return dict(zip(KEYS, LANGS[lang]))


def imported(name, ident, endings, conforms):
    return {
        "UTTypeIdentifier": ident,
        "UTTypeDescription": name,
        "UTTypeConformsTo": conforms,
        "UTTypeTagSpecification": {"public.filename-extension": endings},
    }


def opens(name, types, rank):
    return {"CFBundleTypeName": name, "CFBundleTypeRole": "Editor" if rank == "Owner" else "Viewer", "LSHandlerRank": rank, "LSItemContentTypes": types}


info = {
    "CFBundleIdentifier": "org.palco.app",
    "CFBundleName": "Palco",
    "CFBundleDisplayName": "Palco",
    "CFBundleExecutable": "palco",
    "CFBundlePackageType": "APPL",
    "CFBundleInfoDictionaryVersion": "6.0",
    "CFBundleShortVersionString": version,
    "CFBundleVersion": version,
    "CFBundleDevelopmentRegion": "en",
    "CFBundleLocalizations": list(LANGS),
    "ITSAppUsesNonExemptEncryption": False,
    "NSAppTransportSecurity": {"NSAllowsArbitraryLoadsInWebContent": True, "NSAllowsLocalNetworking": True},
    **texts("en"),
    "UTExportedTypeDeclarations": [
        imported("Palco backup", "org.palco.backup", ["palcobackup"], ["public.data"]),
        imported("Palco set", "org.palco.set", ["palco"], ["public.data"]),
    ],
    "UTImportedTypeDeclarations": [
        imported("ChordPro song", "org.chordpro.song", ["cho", "chordpro", "chopro", "crd", "pro"], ["public.text"]),
        imported("OnSong song", "com.onsongapp.song", ["onsong"], ["public.text"]),
        imported("Songbook backup", "org.palco.other-backup", ["sbp", "sbpbackup", "osb", "backup"], ["public.data"]),
    ],
    "CFBundleDocumentTypes": [
        opens("Palco", ["org.palco.backup", "org.palco.set"], "Owner"),
        opens("Songs", ["org.chordpro.song", "com.onsongapp.song", "org.palco.other-backup"], "Default"),
        opens("PDF, text and images", ["com.adobe.pdf", "public.plain-text", "public.zip-archive", "public.jpeg", "public.png"], "Alternate"),
    ],
}

if ios:
    every = ["UIInterfaceOrientationPortrait", "UIInterfaceOrientationLandscapeLeft", "UIInterfaceOrientationLandscapeRight"]
    info |= {
        "CFBundleSupportedPlatforms": ["iPhoneSimulator" if kind == "sim" else "iPhoneOS"],
        "MinimumOSVersion": "15.0",
        "LSRequiresIPhoneOS": True,
        "UIDeviceFamily": [1, 2],
        "UIRequiredDeviceCapabilities": ["arm64", "metal"],
        "UILaunchScreen": {},
        # a mouse or trackpad on an iPad, and the faster screens of some iPhones
        "UIApplicationSupportsIndirectInputEvents": True,
        "CADisableMinimumFrameDurationOnPhone": True,
        "UISupportedInterfaceOrientations": every,
        "UISupportedInterfaceOrientations~ipad": every + ["UIInterfaceOrientationPortraitUpsideDown"],
        "UIStatusBarStyle": "UIStatusBarStyleLightContent",
        # the folder "Palco" in the Files app, with the weekly backup
        "UIFileSharingEnabled": True,
        "LSSupportsOpeningDocumentsInPlace": True,
    }
else:
    info |= {
        "CFBundleIconFile": "palco",
        "LSMinimumSystemVersionByArchitecture": {"arm64": "14.0", "x86_64": "13.4"},
        "NSHighResolutionCapable": True,
        "NSSupportsAutomaticGraphicsSwitching": True,
        "LSApplicationCategoryType": "public.app-category.music",
    }
    info["CFBundleDocumentTypes"].append(opens("Recording", ["public.audio"], "Alternate"))

os.makedirs(resources, exist_ok=True)
with open(os.path.join(top, "Info.plist"), "wb") as f:
    plistlib.dump(info, f)
for lang in LANGS:
    d = os.path.join(resources, f"{lang}.lproj")
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "InfoPlist.strings"), "wb") as f:
        plistlib.dump(texts(lang), f)
