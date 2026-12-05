# Stellungsanzeiger Sesselbahn – UI-Spezifikation

Vorlage für die neue Oberfläche der Maschine **Chairlift** (Fork von `qitechgmbh/control`).
Grundlage: Project Brief vom 05.12.2026 (M Locher) und Design-Entwurf vom 05.12.2026.

- **`mockup.html`** in diesem Ordner ist die visuelle und funktionale Referenz. Im Browser öffnen, ohne Abhängigkeiten.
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
| DI1 | WAGO 750-430 | Seil-Encoder, steigende Flanke = 1 Impuls |
| DI2 | WAGO 750-430 | Induktiver Näherungsschalter Talstation, HI wenn ein Sessel ausfährt |
| DI3 | WAGO 750-430 | Markiertaste, HI bei Druck |
| DO1 | WAGO 750-501 | Impuls 1 s, wenn ein markierter Sessel in die nächste Station einfährt |

DI2, DI3 und DO1 sind im Code **noch nicht angebunden** (Stand 05.12.).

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
   - **Fusszeile**
     - Legende: Sessel · Markiert (Anzahl) · Hinweis „Klick auf einen Sessel: markieren oder Markierung entfernen“
     - Testbereich „TEST“: Buttons „Abfahrt auslösen“ und „Markiertaste“ (nur für Tests, siehe 5.6)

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
Jeder Sessel hat eine Umlaufposition `s` (in Impulsen, Anzeige in Metern), gezählt ab der Ausfahrt der Talstation:

```
0 ............ L_up                → Bergfahrt (sichtbar, unten)
L_up ......... L_up + D_berg       → in Bergstation (unsichtbar)
... + L_down                       → Talfahrt (sichtbar, oben)
... + D_tal                        → in Talstation (unsichtbar), dann wieder 0
```

- Meterskala-Position: Bergfahrt `m = s`; Talfahrt `m = L_down − (s − L_up − D_berg)`.
- Sessel-Nummern 1…113 laufen intern im Kreis und werden nicht angezeigt.
- **Stationsverhalten (Umbau nötig):** Heute bleibt ein Sessel in der Station sichtbar und wird nur umgefärbt.
  Neu: beim Einfahren verschwinden, nach der eingestellten Verweildauer (Seilmeter) auf der anderen Seite wieder erscheinen.
- Rückwärtsfahrt wird als Vorwärts gezählt (nur Notfall, nicht relevant). Keine Speicherung über einen Neustart.

### 5.2 Abfahrt und Positionskorrektur (DI2)
- Steigende Flanke an DI2 = ein Sessel verlässt die Talstation.
- Der **nächste Sessel** im Kreis wird aktiviert bzw. seine Position auf **0** gesetzt (direkt an der Stationsausfahrt).
- Das fängt verlorene Impulse pro Runde ab.
- **Offen, vor der Umsetzung klären:** Werden bei der Korrektur nur der ausfahrende Sessel oder alle Sessel verschoben?
  (Das Mockup verschiebt den ganzen Umlauf, sodass der ausfahrende Sessel genau bei 0 steht.)

### 5.3 Markieren per Taste (DI3)
- Druck auf die Markiertaste setzt „ausstehend“. Der **nächste Sessel, der aus der Talstation ausfährt**, wird markiert.
- Solange ausstehend, steht in der Talstation „Nächste Ausfahrt wird markiert“.

### 5.4 Markieren per Mausklick
- Klick auf einen unmarkierten Sessel → Dialog **„Sessel markieren?“** mit Text „Sessel auf der Bergfahrt, bei 734 m.“ und den Buttons **Nein / Ja**.
- Klick auf einen markierten Sessel → Dialog **„Markierung entfernen?“**, **Nein / Ja**.
- Mehrere Sessel können gleichzeitig markiert sein.

### 5.5 Ausgang 1 (DO1)
- Fährt ein markierter Sessel in die **nächste Station** ein (Berg oder Tal), gibt DO1 einen **Impuls von 1 s** aus und die Markierung wird gelöscht.
- In der Oberfläche erscheint kurz (ca. 2,5 s) ein Hinweis oben mittig:
  „Ausgang 1: Impuls 1 s · markierter Sessel in Bergstation eingefahren“.
- Welcher Verbraucher an DO1 hängt, ist offen.

### 5.6 Testfunktionen
- „Abfahrt auslösen“ macht dasselbe wie eine Flanke an DI2 (bisheriger Knopf, bleibt nur zum Testen).
- „Markiertaste“ macht dasselbe wie eine Flanke an DI3.

### 5.7 Seilgeschwindigkeit
- Aus der Impulsrate berechnet: `v = Impulse pro Sekunde / 29` in m/s, angezeigt mit einer Nachkommastelle.
- Bei Nennbetrieb 5 m/s ≈ 145 Impulse/s. Glätten (z. B. gleitender Mittelwert über ~1 s), damit die Anzeige nicht flackert.

## 6. Einstellungen (zweiter Bildschirm)

- Erreichbar über den Button „Einstellungen“. Zuerst eine **Passwortabfrage** („Passwort erforderlich“, Feld, Button „Entsperren“).
- Danach zwei Karten:
  - **Seillänge:** „Tal → Berg (Bergfahrt)“ und „Berg → Tal (Talfahrt)“, in Metern (Vorgabe 2000 m)
  - **Verweildauer in der Station:** „Talstation“ und „Bergstation“, in Seilmetern (**Wert offen**)
- Neben jedem Feld steht live der Wert in Impulsen (`Meter × 29`). Intern werden **Impulse** gespeichert.
- Buttons „Abbrechen“ und „Speichern“, Link „Zurück zur Anzeige“.
- **Offen:** Wo und wie das Passwort gespeichert und geprüft wird (Vorschlag: Hash auf dem Server, nicht im Frontend).

## 7. Aufteilung Server / Oberfläche (Vorschlag)

Die Logik gehört in den **Rust-Server**, weil DI2, DI3 und DO1 Hardware-Signale sind und die Anzeige nur ein Client ist:

- Server: Impulse zählen, Positionen und Abschnitte berechnen, Markierungen und „ausstehend“ halten, DO1 schalten,
  Positionskorrektur, Geschwindigkeit, Einstellungen speichern.
- Oberfläche: stellt den Zustand dar und sendet Befehle.

Zustand vom Server (Socket.IO, ca. 30/s wie bisher), Beispiel:

```json
{
  "speed_mps": 5.0,
  "rope_up_pulses": 58000, "rope_down_pulses": 58000,
  "dwell_tal_pulses": 0, "dwell_berg_pulses": 0,
  "mark_pending": false,
  "chairs": [ { "id": 18, "section": "up", "meter": 620.4, "marked": true } ],
  "last_output_event": { "station": "berg", "at": "2026-12-05T10:00:00Z" }
}
```

Befehle von der Oberfläche:
`set_marked { id, marked }`, `trigger_departure` (Test), `trigger_mark_key` (Test), `set_settings { … , password }`.

Feldnamen und Transport an die bestehende Chairlift-API anpassen.

## 8. Akzeptanzkriterien

- [ ] Alle aktiven Sessel erscheinen auf dem Streckenbild, Bergfahrt **unten** (→), Talfahrt **oben** (←), ohne Nummern.
- [ ] Sessel in einer Station sind unsichtbar und erscheinen nach der eingestellten Verweildauer auf der anderen Seite.
- [ ] DI2 aktiviert bzw. korrigiert den ausfahrenden Sessel auf 0.
- [ ] DI3 markiert den nächsten ausfahrenden Sessel und zeigt bis dahin den Hinweis in der Talstation.
- [ ] Mausklick mit Bestätigungsdialog markiert bzw. entfernt die Markierung, mehrere Markierungen möglich.
- [ ] Ein markierter Sessel löst beim Einfahren in die nächste Station 1 s DO1 aus, die Markierung verschwindet.
- [ ] Meterskala 0 bis Seillänge, Geschwindigkeit in m/s oben rechts.
- [ ] Einstellungen nur nach Passwort, Eingabe in Metern, Speicherung in Impulsen.
- [ ] Layout passt sich an Querformat-Bildschirme an, alles per Maus bedienbar.
- [ ] Bestehende 20 Chairlift-Tests laufen weiter, neue Logik (Stationen, Markieren, DO1, Korrektur) ist mit Unit-Tests abgedeckt.

## 9. Offene Punkte

- Verweildauer Tal- und Bergstation (Seilmeter)
- Verbraucher an DO1
- Positionskorrektur: nur ausfahrender Sessel oder ganzer Umlauf?
- Passwort: Speicherort und Prüfung
- Stützen-Positionen (für die Kann-Anforderung)
- Encoder-Erfassung bei voller Fahrt (5 m/s) ist noch nicht gemessen
