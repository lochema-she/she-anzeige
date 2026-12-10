# Stellungsanzeiger Sesselbahn – UI-Spezifikation

Vorlage für die neue Oberfläche der Maschine **Chairlift** (Fork von `qitechgmbh/control`).
Grundlage: Project Brief vom 05.12.2026 (M Locher, Stand nach allen Antworten vom 05.12. abends) und Design-Entwurf vom 05.12.2026.

- **`mockup.html`** in diesem Ordner ist die visuelle und funktionale Referenz. Im Browser öffnen, ohne Abhängigkeiten.
  `mockup.html?warn` zeigt zusätzlich den Abweichungshinweis in der Talstation, `mockup.html?test` startet im Testmodus.
  Die JS-Simulation darin ersetzt nur den Server und ist **nicht** zu übernehmen.
- Ziel-Ordner im Repo: `electron/src/machines/chairlift/` (Oberfläche), `machine_implementations/src/chairlift/` (Logik).
- Bestehende Konventionen des Repos (React, Socket.IO-Anbindung, Styling, Komponentenstruktur) haben Vorrang vor
  den Details hier. Farben und Masse sind als Richtwerte gedacht.

---

## 1. Zweck und Nutzer

Der Bildschirm steht beim **Maschinisten in der Talstation**. Er zeigt live, wo sich jeder der 113 Sessel befindet:
auf der Bergfahrt, auf der Talfahrt oder in einer Station. Die Position wird aus den Impulsen des Seil-Encoders
berechnet (29 Impulse/m, einkanalig, keine Richtung), nicht pro Sessel gemessen.

Bedienung **nur per Maus**, kein Touch. Querformat, Layout passt sich der Bildschirmgrösse an.

## 2. Hardware-Signale

| Signal | Klemme | Bedeutung |
|---|---|---|
| DI1 | WAGO 750-430, Klemme 1 | Seil-Encoder, steigende Flanke = 1 Impuls |
| DI2 | WAGO 750-430, Klemme 2 | Induktiver Näherungsschalter Talstation **Ausfahrt**, HI wenn ein Sessel ausfährt |
| DI3 | WAGO 750-430, Klemme 3 | Markiertaste, HI bei Druck |
| DI4 | WAGO 750-430, Klemme 4 | Induktiver Näherungsschalter Talstation **Einfahrt**, HI wenn ein Sessel einfährt |
| DO1 | WAGO 750-517, Klemme 1–2 | Impuls, wenn ein markierter Sessel in die **Bergstation** einfährt (Vorlauf und Länge einstellbar) |
| DO2 | WAGO 750-517, Klemme 5–6 | Impuls, wenn ein markierter Sessel in die **Talstation** einfährt (Vorlauf und Länge einstellbar) |

Die DI-Nummern sind die Klemmen 1 bis 4 der 750-430 (KL1 = DI1 … KL4 = DI4), die Klemmen 5 bis 8 sind frei.
Ausgang 1 wird zwischen Klemme 1 und 2 der 750-517 (Relais) angeklemmt, Ausgang 2 zwischen Klemme 5 und 6 (an der Maschine geprüft am 06.12.2026).
Die 750-517 ist ein 2-Kanal-Relaismodul (Wechsler, potentialfrei) mit 2 Bit im Prozessabbild. Der Koppler 750-354 meldet digitale Klemmen nur nach Art und Bitzahl (Kennung 0x80000022 = 2 digitale Ausgänge), deshalb meldet sich die 750-517 genau wie eine 750-501 und läuft im Programm über denselben Treiber (`Wago750_501`).
Im Programm ist der Index im Prozessabbild nicht gleich der Klemmennummer, siehe `act.rs`.

DI2, DI3 und DI4 sind seit Schritt 1 (Server-Logik) angebunden, DO1 und DO2 seit Schritt 2.

## 3. Layout (Hauptanzeige)

Von oben nach unten:

1. **Kopfzeile**
   - links: Überzeile „Sesselbahn Horneggli · Talstation“, Titel „Stellungsanzeiger“
   - rechts: Karte „Seilgeschwindigkeit“ mit Wert in **m/s** (eine Nachkommastelle), Button „Einstellungen“ (Schloss-Icon)
2. **Streckenpanel**
   - **Meterskala** wie in der alten Anzeige: 0 m (Talstation) bis Seillänge (Bergstation).
     Striche alle 50 m (kurz), 100 m (mittel), Beschriftung alle 250 m.
   - **Streckenbild**, drei Spalten: Talstation (links, ~130 px) · Strecke (flexibel) · Bergstation (rechts, ~130 px)
     - Die Stationen sind Kästen mit einer gestrichelten Umlenkschleife, die die beiden Seillinien verbindet.
     - **Die Anlage dreht gegen den Uhrzeigersinn:**
       - **Bergfahrt = untere Seillinie**, Fahrtrichtung links → rechts (Tal → Berg), Beschriftung „Bergfahrt →“ links unten
       - **Talfahrt = obere Seillinie**, Fahrtrichtung rechts → links (Berg → Tal), Beschriftung „← Talfahrt“ rechts oben
     - Sessel sind kleine Quadrate (10 px, abgerundet) auf der Seillinie, **ohne Nummern**.
     - In der Talstation erscheint bei gedrückter Markiertaste der Hinweis „Nächste Ausfahrt wird markiert“.
     - **Warnhinweis** (nur bei Abweichung, siehe 5.3): im Kasten der Talstation, orange, Text
       **„Abweichung Sesselposition: Korrigiert“**.
   - **Fusszeile**
     - Legende: Sessel · Markiert (Anzahl) · Hinweis „Klick auf einen Sessel: markieren oder Markierung entfernen“
     - Testbereich „TEST“: Buttons „Impulsgeber: Ein/Aus“, „Abfahrt auslösen“ und „Markiertaste“, **nur im Testmodus sichtbar** (siehe 5.7)
   - Im Testmodus steht in der Kopfzeile neben der Überzeile ein oranges Schild „Testmodus“ (Vorschlag).

Entfallen gegenüber der alten Anzeige: Zoom, Stationskästen mit Zählern, Fahrzeugzähler pro Richtung, Windgeschwindigkeit.

**Kann, zuletzt:** Stützen mit Nummern unter dem Streckenbild (Positionen in Metern noch nicht bekannt).

## 4. Gestaltung (Richtwerte)

Dunkle Oberfläche (blendfrei im Stationsraum).

| Token | Wert | Verwendung |
|---|---|---|
| bg | `#0F1419` | Hintergrund |
| panel | `#151B22` | Panels, Karten |
| panel-2 | `#1C232C` | Stationen, Dialog, Buttons |
| border / border-2 | `#26303A` / `#3A4552` | Rahmen |
| rope | `#4A5562` | Seillinien, Umlenkschleife |
| text / text-2 / muted | `#E6EAEE` / `#A7B2BD` / `#8B97A3` | Texte |
| chair | `#C9D3DC` | Sessel |
| mark | `#F59E0B` | markierter Sessel, Fahne, Primärbutton, Hinweise |

Schrift: Inter (Fallback system-ui), Zahlen mit `font-variant-numeric: tabular-nums`.
Markierter Sessel: orange, 12 px, mit kleiner orangener **Fahne** darüber.

## 5. Verhalten

### 5.1 Positionsmodell
Jeder Sessel hat eine eigene Umlaufposition `s` (in Impulsen, Anzeige in Metern), gezählt ab der Ausfahrt der Talstation:

```
0 ............ L_up                → Bergfahrt (sichtbar, unten)
L_up ......... L_up + D_berg       → in Bergstation (unsichtbar, rein rechnerisch)
... + L_down                       → Talfahrt (sichtbar, oben)
danach                             → in Talstation (unsichtbar) bis zur Ausfahrt (DI2), dann wieder 0
```

- Meterskala-Position: Bergfahrt `m = s`; Talfahrt `m = L_down − (s − L_up − D_berg)`.
- Sessel-Nummern 1…113 laufen intern im Kreis und werden nicht angezeigt.
- **Bergstation:** rein rechnerisch. Beim Einfahren verschwindet der Sessel, nach der eingestellten Verweildauer `D_berg`
  (Seilmeter) erscheint er auf der Talfahrt wieder.
- **Talstation:** über Sensoren, **keine Verweildauer**. DI4 (Einfahrt) lässt den Sessel verschwinden, DI2 (Ausfahrt)
  aktiviert ihn wieder bei `s = 0`.
- Rückwärtsfahrt wird als Vorwärts gezählt (nur Notfall, nicht relevant). Keine Speicherung über einen Neustart.

### 5.2 Ausfahrt Talstation (DI2)
- Steigende Flanke an DI2 = ein Sessel verlässt die Talstation.
- Der nächste Sessel im Kreis wird aktiviert und seine Position auf **0** gesetzt (direkt an der Stationsausfahrt).
- Nur dieser Sessel wird gesetzt; die anderen behalten ihre Position. (Das Mockup simuliert alle Sessel mit gleichem
  Abstand und verschiebt deshalb den ganzen Umlauf. Das ist nur eine Vereinfachung der Simulation.)

### 5.3 Einfahrt Talstation und Positionskorrektur (DI4)
- Steigende Flanke an DI4 = ein Sessel fährt in die Talstation ein.
- Der Sessel auf der Talfahrt, der rechnerisch am nächsten bei der Einfahrt ist, wird **gelöscht** (unsichtbar, inaktiv),
  bis er über DI2 wieder ausfährt.
- **Abweichung:** Liegt dieser Sessel weiter als eine Toleranz von der Einfahrt entfernt, oder ist rechnerisch gar kein
  Sessel in der Nähe, wird trotzdem korrigiert und in der Talstation der **Warnhinweis** „Abweichung Sesselposition: Korrigiert“ angezeigt. Er bleibt stehen, bis die nächste
  Einfahrt wieder innerhalb der Toleranz liegt.
- Toleranz: 20 m (580 Impulse), als Konstante im Server (`DEVIATION_TOLERANCE_METERS`). Am 06.12. für den Start bestätigt.

### 5.4 Markieren per Taste (DI3)
- Druck auf die Markiertaste setzt „ausstehend“. Der **nächste Sessel, der aus der Talstation ausfährt**, wird markiert.
- Gilt nur für die Talstation. Solange ausstehend, steht in der Talstation „Nächste Ausfahrt wird markiert“.

### 5.5 Markieren per Mausklick
- Klick auf einen unmarkierten Sessel → Dialog **„Sessel markieren?“** mit Text „Sessel auf der Bergfahrt, bei 734 m.“ und den Buttons **Nein / Ja**.
- Klick auf einen markierten Sessel → Dialog **„Markierung entfernen?“**, **Nein / Ja**.
- Mehrere Sessel können gleichzeitig markiert sein.

### 5.6 Ausgänge (DO1 Bergstation, DO2 Talstation)
- Erreicht ein markierter Sessel den Punkt **Vorlauf** vor der nächsten Station, gibt der Ausgang dieser Station einen
  Impuls aus: **DO1** vor der Bergstation, **DO2** vor der Talstation. Die Impulslänge ist pro Ausgang einstellbar (Vorgabe 1 s).
- Ausgelöst wird an beiden Stationen **rechnerisch** (nicht über DI4), damit der Maschinist Zeit zum Reagieren hat.
- Die Markierung wird gelöscht, wenn der Sessel in die Station einfährt. *(Annahme: bis dahin bleibt er sichtbar markiert.)*
- **Nur im Testmodus** erscheint kurz (ca. 2,5 s) ein Hinweis oben mittig, z. B.
  „Ausgang 1: Impuls 1,0 s · markierter Sessel 35 m vor der Bergstation“. Im Normalbetrieb kein Hinweis.

### 5.7 Testfunktionen (Testmodus)
- Alle Testfunktionen sind nur im **Testmodus** sichtbar. Er wird in den Einstellungen (hinter dem Passwort) eingeschaltet
  und ist nach einem Neustart wieder aus (Vorschlag).
- „Abfahrt auslösen“ macht dasselbe wie eine Flanke an DI2 (bisheriger Knopf, bleibt nur zum Testen).
- Für DI4 gibt es bewusst **keinen** Testknopf.
- „Markiertaste“ macht dasselbe wie eine Flanke an DI3.
- **Virtueller Impulsgeber** („Impulsgeber: Ein/Aus“): erzeugt im Server Encoder-Impulse wie DI1, mit der in den
  Einstellungen gewählten Geschwindigkeit (Vorgabe 5,0 m/s = 145 Impulse/s). Damit lässt sich die Anzeige ohne
  laufendes Seil testen.
  - Ein- und ausschaltbar über den Knopf im Testbereich. Eingeschaltet ist der Knopf orange und bei der
    Seilgeschwindigkeit steht „· virtuell“.
  - Simuliert **nur** den Encoder. DI2 und DI4 werden nicht simuliert; die Abfahrt gibt man von Hand mit
    „Abfahrt auslösen“.
  - Solange er läuft, werden echte DI1-Impulse ignoriert, damit sich die beiden nicht addieren.
  - Wird der Testmodus ausgeschaltet, geht auch der Impulsgeber aus.
- **Seilmeterzähler** (in der Diagnose unter der Anzeige): zeigt die gefahrenen Seilmeter (eine Nachkommastelle) und
  die Impulse seit dem letzten Druck auf „Zurücksetzen“. Zählt echte DI1-Impulse und den virtuellen Impulsgeber.
  Gedacht zum Einmessen der Einstellungen (Seillänge, Verweildauer, Vorlauf): zurücksetzen, Seil fahren, Wert ablesen.
  Nach einem Neustart steht er auf 0.

### 5.8 Seilgeschwindigkeit
- Aus der Impulsrate berechnet: `v = Impulse pro Sekunde / 29` in m/s, angezeigt mit einer Nachkommastelle.
- Bei Nennbetrieb 5 m/s ≈ 145 Impulse/s. Glätten (z. B. gleitender Mittelwert über ~1 s), damit die Anzeige nicht flackert.

## 6. Einstellungen (zweiter Bildschirm)

- Erreichbar über den Button „Einstellungen“. Zuerst eine **Passwortabfrage** („Passwort erforderlich“, Feld, Button „Entsperren“).
- Danach drei Karten:
  - **Seillänge:** „Tal → Berg (Bergfahrt)“ und „Berg → Tal (Talfahrt)“, in Metern (Vorgabe 2000 m)
  - **Bergstation:** „Verweildauer“ in Seilmetern (Wert offen). Die Talstation hat keine Verweildauer, sie läuft über DI4 und DI2.
  - **Ausgänge:** je für Ausgang 1 (Bergstation) und Ausgang 2 (Talstation) „Vorlauf“ in Metern vor der Einfahrt (Vorgabe 35 m, ca. 7 s bei 5 m/s)
    und „Impulslänge“ in Sekunden (Vorgabe 1,0 s)
  - **Testmodus:** Schalter „Testmodus einschalten“. Blendet Testknöpfe und Ausgangshinweis in der Anzeige ein.
    Dazu Schalter „Markiertaste am Bildschirm anzeigen“: blendet unten in der Anzeige einen Knopf „Markiertaste“ ein,
    der wie DI3 wirkt, auch ohne Testmodus (z. B. solange kein Hardwareknopf angeschlossen ist). Wird gespeichert
    (Vorgabe aus).
    Dazu „Virtueller Impulsgeber: Geschwindigkeit“ in m/s (Vorgabe 5,0), daneben live die Impulse pro Sekunde.
- Neben jedem Meter-Feld steht live der Wert in Impulsen (`Meter × 29`). Intern werden **Impulse** gespeichert.
- Buttons „Abbrechen“ und „Speichern“, Link „Zurück zur Anzeige“.
- **Passwort:** `3778`, fest im Rust-Server (`SETTINGS_PASSWORD` in `settings.rs`), Klartext erlaubt. Geprüft wird im Server;
  nach dem Entsperren bleiben die Einstellungen 15 Minuten frei bzw. bis die Seite verlassen wird.
- **Speicherort:** `chairlift-settings.json` im Zustandsordner des Dienstes (`$STATE_DIRECTORY`, unter NixOS `/var/lib/qitech`).
  Fehlt die Datei, gelten die Vorgabewerte. Der Testmodus wird nicht gespeichert.
  Vorschlag: im Server prüfen, damit es nicht im Frontend-Code steht. Keine Oberfläche zum Ändern.

## 7. Aufteilung Server / Oberfläche (Vorschlag)

Die Logik gehört in den **Rust-Server**, weil DI2, DI3, DI4, DO1 und DO2 Hardware-Signale sind und die Anzeige nur ein Client ist:

- Server: Impulse zählen, Positionen und Abschnitte berechnen, Markierungen und „ausstehend“ halten, DO1/DO2 schalten,
  Ein- und Ausfahrt Talstation, Abweichungswarnung, Geschwindigkeit, Einstellungen speichern.
- Oberfläche: stellt den Zustand dar und sendet Befehle.

Zustand vom Server (Socket.IO, ca. 30/s wie bisher), Beispiel:

```json
{
  "speed_mps": 5.0,
  "test_mode": false, "virtual_encoder": false,
  "rope_up_pulses": 58000, "rope_down_pulses": 58000,
  "dwell_berg_pulses": 0,
  "output_berg": { "lead_pulses": 1015, "pulse_ms": 1000 },
  "output_tal":  { "lead_pulses": 1015, "pulse_ms": 1000 },
  "mark_pending": false,
  "deviation_warning": null,
  "chairs": [ { "id": 18, "section": "up", "meter": 620.4, "marked": true } ],
  "last_output_event": { "output": 1, "at": "2026-12-05T10:00:00Z" }
}
```

`deviation_warning` ist `null` oder z. B. `{ "meters": 34.5, "at": "…" }` (`meters` ist `null`, wenn kein Sessel in der Nähe war).

Befehle von der Oberfläche:
`set_marked { id, marked }`, `trigger_departure` (Test DI2), `trigger_mark_key` (Test DI3),
`set_settings { … , password }`, `set_test_mode { enabled, password }`, `set_virtual_encoder { enabled }` (Geschwindigkeit über `set_settings`).

Feldnamen und Transport an die bestehende Chairlift-API anpassen.

## 8. Akzeptanzkriterien

- [ ] Alle aktiven Sessel erscheinen auf dem Streckenbild, Bergfahrt **unten** (→), Talfahrt **oben** (←), ohne Nummern.
- [ ] Bergstation: Sessel verschwindet beim Einfahren und erscheint nach der eingestellten Verweildauer auf der Talfahrt.
- [ ] Talstation: DI4 lässt den nächsten Sessel verschwinden, DI2 aktiviert den nächsten Sessel bei 0.
- [ ] Abweichung über der Toleranz bei DI4 korrigiert und zeigt den Warnhinweis „Abweichung Sesselposition: Korrigiert“ in der Talstation bis zur nächsten korrekten Einfahrt.
- [ ] DI3 markiert den nächsten aus der Talstation ausfahrenden Sessel und zeigt bis dahin den Hinweis in der Talstation.
- [ ] Mausklick mit Bestätigungsdialog markiert bzw. entfernt die Markierung, mehrere Markierungen möglich.
- [ ] Ein markierter Sessel löst den Vorlauf vor der Bergstation DO1, vor der Talstation DO2 aus, mit der eingestellten
      Impulslänge; die Markierung verschwindet beim Einfahren.
- [ ] Meterskala 0 bis Seillänge, Geschwindigkeit in m/s oben rechts.
- [ ] Einstellungen nur nach Passwort; Seillänge, Verweildauer Berg, Vorlauf und Impulslänge pro Ausgang; Meter werden als Impulse gespeichert.
- [ ] Testknöpfe und Ausgangshinweis erscheinen nur im Testmodus, der nur in den Einstellungen eingeschaltet werden kann.
- [ ] Der virtuelle Impulsgeber lässt sich im Testmodus ein- und ausschalten, bewegt die Sessel mit der eingestellten
      Geschwindigkeit und simuliert DI2/DI4 nicht.
- [ ] Layout passt sich an Querformat-Bildschirme an, alles per Maus bedienbar.
- [ ] Bestehende 20 Chairlift-Tests laufen weiter, neue Logik (Stationen, Sensoren, Markieren, Ausgänge, Warnung) ist mit Unit-Tests abgedeckt.

## 9. Offene Punkte

- Verweildauer Bergstation (Seilmeter)
- Verbraucher an DO1 und DO2
- Stützen-Positionen (für die Kann-Anforderung)
- Encoder-Erfassung bei voller Fahrt (5 m/s) ist noch nicht gemessen
