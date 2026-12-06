# she-anzeige – Stellungsanzeiger Sesselbahn

Fork von `qitechgmbh/control` (QiTech Control: Rust-Backend mit EtherCAT, React/Electron-Frontend, eigenes NixOS).
Die Sesselbahn ist darin eine eigene Maschine namens **Chairlift**.

## Worum es geht

Der Stellungsanzeiger zeigt dem Maschinisten in der Talstation live, wo jeder der 113 Sessel ist.
Die Positionen werden aus den Impulsen eines Seil-Encoders berechnet (29 Impulse/m, einkanalig, keine Richtung),
nicht pro Sessel gemessen.

## Wichtige Orte

| Bereich | Pfad |
|---|---|
| Maschinenlogik (Rust) | `machine_implementations/src/chairlift/` |
| Oberfläche (React/Electron) | `electron/src/machines/chairlift/` |
| WAGO-Treiber (gepatchte Kopie von `qitech_lib`) | `vendor/` |
| NixOS-System | `nixos/`, `nixos-install.sh` |
| **UI-Spezifikation und Mockup** | `docs/chairlift-ui/SPEC.md`, `docs/chairlift-ui/mockup.html` |

Bei Arbeiten an der Chairlift-Oberfläche oder -Logik zuerst `docs/chairlift-ui/SPEC.md` lesen.

## Feste Regeln

- **Umlauf gegen den Uhrzeigersinn:** Talstation links, Bergstation rechts.
  **Bergfahrt ist die untere Linie** (links → rechts), **Talfahrt die obere** (rechts → links).
- Sessel werden ohne Nummern angezeigt. Intern laufen die Nummern 1 bis 113 im Kreis.
- Ein Sessel in einer Station ist unsichtbar. **Bergstation:** rein rechnerisch, er erscheint nach der eingestellten
  Verweildauer (Seilmeter) auf der Talfahrt. **Talstation:** über Sensoren, DI4 (Einfahrt) blendet ihn aus,
  DI2 (Ausfahrt) aktiviert ihn wieder bei 0. Keine Verweildauer in der Talstation.
- Abweichung bei DI4: korrigieren und in der Talstation „Abweichung Sesselposition: Korrigiert“ anzeigen.
- Testknöpfe und Ausgangshinweise nur im **Testmodus**, der in den Einstellungen (hinter Passwort) eingeschaltet wird.
  Dazu gehört ein ein- und ausschaltbarer **virtueller Impulsgeber** (ersetzt DI1, simuliert DI2/DI4 nicht).
- Das Einstellungs-Passwort ist `3778`, fest im Programm hinterlegt (Klartext erlaubt), siehe SPEC Abschnitt 6.
- Einstellungen werden in Metern eingegeben und intern in Impulsen gespeichert.
- Bedienung nur per Maus, Querformat, das Layout passt sich der Bildschirmgrösse an.

## Hardware-Signale (WAGO 750-354 EtherCAT-Koppler)

| Signal | Klemme | Bedeutung |
|---|---|---|
| DI1 | 750-430, Klemme 1 | Seil-Encoder, steigende Flanke = 1 Impuls |
| DI2 | 750-430, Klemme 2 | Näherungsschalter Talstation Ausfahrt: Sessel fährt aus, Position auf 0 |
| DI3 | 750-430, Klemme 3 | Markiertaste: nächsten aus der Talstation ausfahrenden Sessel markieren |
| DI4 | 750-430, Klemme 4 | Näherungsschalter Talstation Einfahrt: Sessel fährt ein, wird ausgeblendet |
| DO1 | 750-517, Klemme 1–2 | Impuls, wenn ein markierter Sessel die Bergstation erreicht (Vorlauf und Länge einstellbar) |
| DO2 | 750-517, Klemme 5–6 | Impuls, wenn ein markierter Sessel die Talstation erreicht (Vorlauf und Länge einstellbar) |

Die DI-Nummern sind die Klemmen 1 bis 4 der 750-430 (KL1 = DI1 … KL4 = DI4), die Klemmen 5 bis 8 sind frei.
Ausgang 1 wird zwischen Klemme 1 und 2 der 750-517 (Relais) angeklemmt, Ausgang 2 zwischen Klemme 5 und 6.
Die 750-517 ist ein 2-Kanal-Relaismodul (Wechsler, potentialfrei) mit 2 Bit im Prozessabbild. Der Koppler 750-354 meldet digitale Klemmen nur nach Art und Bitzahl (Kennung 0x80000022 = 2 digitale Ausgänge), deshalb meldet sich die 750-517 genau wie eine 750-501 und läuft im Programm über denselben Treiber (`Wago750_501`).
Im Programm ist der Index im Prozessabbild nicht gleich der Klemmennummer, siehe `act.rs`.

## Arbeitsweise

- Programmiert wird unter Windows, getestet direkt auf dem NixOS-Rechner an der Hardware.
- Bestehende Chairlift-Tests müssen weiter laufen. Neue Logik mit Unit-Tests abdecken.
- Offene Fachfragen (siehe `docs/chairlift-ui/SPEC.md`, Abschnitt 9) mit dem Nutzer klären, statt sie zu raten.
- Änderungen an `vendor/` sparsam halten: Die Kopie von `qitech_lib` muss upstream gemeldet oder gepflegt werden.
