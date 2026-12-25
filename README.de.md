# fs-module-capture

Screenshots von ganzen Bildschirmen oder einzelnen Fenstern in einen Sitzungsordner machen,
ansehen, löschen und alles als eine ZIP-Datei bündeln. Windows und Linux.

Mit Hilfe von Claude (KI) gebaut. Built with help from Claude (AI).

English: [README.md](README.md).

Das ist das module von FreeSynergy für Bildschirm-Inhalte. Der Code wurde unverändert aus dem
repo `fs-capture` hierher verschoben; die Kommandozeile ist die zweite Programmdatei `fs-capture-take` dieses Repositorys (vorher ein eigenes Werkzeug-Repository, jetzt stillgelegt).

Zwei crates:

- `fs-module-capture` - die Bibliothek. Die Bildquelle ist der Trait `CaptureSource`; der
  `xcap`-Adapter (Feature `xcap`, Standard) ist eine Implementierung, `FakeSource` (Feature `testing`, nie Standard, im Release-Build ein Compile-Fehler) liefert feste
  Bilder für Tests. Kein Typ des Backend-crates gehört zur API.
- `fs-capture-take` - die kurzlebige Bildschirm-Programmdatei (Crate `fs-capture-take`, aus dem stillgelegten Werkzeug-Repository hierher verschoben). Nur sie macht Aufnahmen; der Dauerdienst bindet nichts davon ein (`scripts/ci-no-screen-code.sh`).

```
fs-capture-take screens                  # Bildschirme auflisten
fs-capture-take windows                  # Fenster auflisten
fs-capture-take shot --title "Notepad"   # das eine Fenster, dessen Titel den Text enthält (Standardweg)
fs-capture-take shot --window 12         # ein Fenster nach Nummer
fs-capture-take shot --primary --full-screen   # ein GANZER Bildschirm: nur mit dem ausdrücklichen Flag
fs-capture-take list
fs-capture-take delete 2
fs-capture-take zip photos.zip           # überschreibt nie eine vorhandene Datei
```

Mit `--dir <Ordner>` wählst du einen anderen Sitzungsordner.

## Ganzer Bildschirm nur auf Wunsch

Ein ganzer Bildschirm zeigt die Inhalte aller Programme, auch private. Darum werden `shot --primary`
und `shot --screen <id>` ohne `--full-screen` abgelehnt (Exit-Code 1,
`error[E_FULL_SCREEN_NOT_CONFIRMED]`); es wird nichts aufgenommen. Die Regel liegt in der Bibliothek
(`FullScreenConsent`, `ScreenPermit`), also gilt sie für jeden Aufrufer. Sie verhindert Versehen,
nicht Absicht.

## Grenzen und Datenschutz

Minimierte Fenster werden abgelehnt. Unter Wayland werden Fenster und Bildschirme über X11
(XWayland) aufgelistet; native Wayland-Fenster fehlen noch. Eine Fensteraufnahme auf X11 ohne
Compositor kann Pixel anderer Programme enthalten. Kein Netz, keine Telemetrie; Ausgaben landen
nur in dem Ordner, den du nennst.

Der Dienst `fs-capture-service` (für `fs-starter`) liest nur: Er listet die Aufnahmen in
`$XDG_DATA_HOME/freesynergy/modules/capture/` und gibt ihre Bilder heraus. Aufnehmen oder löschen kann er nicht. Damit
Aufnahmen dort erscheinen: `fs-capture-take shot --title <Text> --dir ~/.local/share/freesynergy/modules/capture`.

Einzelheiten, Build-Pakete und die Befehle: siehe [README.md](README.md).

## Lizenz

MIT OR Apache-2.0.
