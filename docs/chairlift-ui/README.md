# chairlift-ui – Vorlage für Claude Code

Diesen Ordner z. B. nach `docs/chairlift-ui/` ins Repo legen.

| Datei | Inhalt |
|---|---|
| `SPEC.md` | Vollständige Spezifikation: Layout, Farben, Verhalten, Server/UI-Aufteilung, Akzeptanzkriterien, offene Punkte |
| `mockup.html` | Klickbares Referenz-Mockup (im Browser öffnen). Die Simulation ersetzt nur den Server. |

## Beispiel-Prompt für Claude Code

```
Lies docs/chairlift-ui/SPEC.md und öffne docs/chairlift-ui/mockup.html als visuelle Referenz.
Baue die Chairlift-Oberfläche in electron/src/machines/chairlift/ entsprechend um und passe die
Logik in machine_implementations/src/chairlift/ an (Stationsverhalten, DI2, DI3, DI4, DO1, DO2, Markieren, Warnhinweis).
Halte dich an die bestehenden Konventionen im Repo. Kläre die offenen Punkte aus Abschnitt 9
mit mir, bevor du sie umsetzt. Erstelle zuerst einen Plan.
```

Optional in `CLAUDE.md` ergänzen:

```
## Chairlift UI
Spezifikation und Mockup für die Stellungsanzeige: docs/chairlift-ui/SPEC.md, docs/chairlift-ui/mockup.html.
Bergfahrt ist unten (links → rechts), Talfahrt oben (rechts → links): Umlauf gegen den Uhrzeigersinn.
```
