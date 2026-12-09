# fs-module-capture

Screenshots von ganzen Bildschirmen oder einzelnen Fenstern in einen Sitzungsordner machen,
ansehen, löschen und alles als eine ZIP-Datei bündeln. Windows und Linux.

Mit Hilfe von Claude (KI) gebaut. Built with help from Claude (AI).

English: [README.md](README.md).

Das ist das module von FreeSynergy für Bildschirm-Inhalte. Der Code wurde unverändert aus dem
repo `fs-capture` hierher verschoben; die Kommandozeile liegt jetzt in `fs-tool-capture`.

Zwei crates:

- `fs-module-capture` - die Bibliothek. Die Bildquelle ist der Trait `CaptureSource`; der
  `xcap`-Adapter (Feature `xcap`, Standard) ist eine Implementierung, `FakeSource` liefert feste
  Bilder für Tests. Kein Typ des Backend-crates gehört zur API.
- Die Kommandozeile ist in das Repository `fs-tool-capture` umgezogen (Programm `fs-tool-capture`).

```
fs-tool-capture screens                  # Bildschirme auflisten
fs-tool-capture windows                  # Fenster auflisten
fs-tool-capture shot --title "Notepad"   # das eine Fenster, dessen Titel den Text enthält (Standardweg)
fs-tool-capture shot --window 12         # ein Fenster nach Nummer
fs-tool-capture shot --primary --full-screen   # ein GANZER Bildschirm: nur mit dem ausdrücklichen Flag
fs-tool-capture list
fs-tool-capture delete 2
fs-tool-capture zip photos.zip           # überschreibt nie eine vorhandene Datei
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
Aufnahmen dort erscheinen: `fs-tool-capture shot --title <Text> --dir ~/.local/share/freesynergy/modules/capture`.

Einzelheiten, Build-Pakete und die Befehle: siehe [README.md](README.md).

## Lizenz

MIT OR Apache-2.0.
