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
- Das Einstellungs-Passwort ist fest im Programm hinterlegt (Klartext erlaubt), siehe SPEC Abschnitt 6.
- Einstellungen werden in Metern eingegeben und intern in Impulsen gespeichert.
- Bedienung nur per Maus, Querformat, das Layout passt sich der Bildschirmgrösse an.

## Hardware-Signale (WAGO 750-354 EtherCAT-Koppler)

| Signal | Klemme | Bedeutung |
|---|---|---|
| DI1 | 750-430 | Seil-Encoder, steigende Flanke = 1 Impuls |
| DI2 | 750-430 | Näherungsschalter Talstation Ausfahrt: Sessel fährt aus, Position auf 0 |
| DI3 | 750-430 | Markiertaste: nächsten aus der Talstation ausfahrenden Sessel markieren |
| DI4 | 750-430 | Näherungsschalter Talstation Einfahrt: Sessel fährt ein, wird ausgeblendet |
| DO1 | 750-501 | Impuls, wenn ein markierter Sessel die Bergstation erreicht (Vorlauf und Länge einstellbar) |
| DO2 | 750-501 | Impuls, wenn ein markierter Sessel die Talstation erreicht (Vorlauf und Länge einstellbar) |

Die DI-Nummern sind so, wie sie auf der 750-430 aufgedruckt sind. WAGO nummeriert abwechselnd:
links DI1, DI3, DI5, DI7, rechts DI2, DI4, DI6, DI8. DI5 bis DI8 sind frei.
Im Programm ist der Index im Prozessabbild nicht gleich der DI-Nummer, siehe `act.rs` (an der Maschine geprüft am 06.12.).

## Arbeitsweise

- Programmiert wird unter Windows, getestet direkt auf dem NixOS-Rechner an der Hardware.
- Bestehende Chairlift-Tests müssen weiter laufen. Neue Logik mit Unit-Tests abdecken.
- Offene Fachfragen (siehe `docs/chairlift-ui/SPEC.md`, Abschnitt 9) mit dem Nutzer klären, statt sie zu raten.
- Änderungen an `vendor/` sparsam halten: Die Kopie von `qitech_lib` muss upstream gemeldet oder gepflegt werden.
