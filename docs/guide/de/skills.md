# Skills

Ein **Skill** ist eine kurze Markdown-Anleitung, die einem Bot zeigt, wie er etwas Kniffliges macht, zum Beispiel „wie man ein eigenes Dropdown bedient" oder „wie man sich in den Windows-Einstellungen zurechtfindet". Skills sind kein Code: Es sind Hinweise, die der Bot liest, wenn sie relevant sind.

Der Bot sieht immer einen kompakten **Index** der verfügbaren Skills (Name und einzeilige Beschreibung). Er lädt den vollständigen Text eines Skills nur, wenn er ihn braucht, und zwar mit den Werkzeugen `skill_list`, `skill_read` und `skill_hint`. Ein Bot kann auch selbst einen Skill **schreiben** (`skill_write`), um sich etwas zu merken; das wird im eigenen Ordner dieses Bots gespeichert: `<data dir>/bots/<bot-id>/skills/`.

## Wo Skills liegen

Spätere Ebenen überschreiben frühere nach Namen:

1. **Mit Praxi ausgeliefert** (der Ordner `skills/` im Repository).
2. **Deine eigenen**: `<data dir>/skills/`.
3. **Pro Bot**: `<data dir>/bots/<bot-id>/skills/`. `skill_write` speichert hier, was ein Bot lernt, und zwar im eigenen Ordner des aufrufenden Bots. Der gemeinsame Ordner `<data dir>/skills/` ist die veröffentlichte/geteilte Ebene.

Ausgelieferte Skills heute: `cookie-consent-banners`, `custom-dropdowns`, `date-pickers`, `github-basics`, `linux-file-upload-dialog`, `macos-file-dialogs`, `shadow-dom-and-iframes`, `sign-in-forms`, `web-tables-and-spreadsheets`, `windows-file-upload-dialog`, `windows-save-as-dialog`, `windows-settings-navigation`.

Das **Starter-Paket** deckt alltägliche Aufgaben ab: `document-to-action-items`, `meeting-action-items`, `weekly-review-planning`, `email-inbox-triage`, `product-price-monitor`, `competitor-news-monitor`, `grounded-citations`, `blocked-page-recovery` und `maps`. Sie sind von Hermes Agent angepasst (MIT, siehe `THIRD_PARTY_NOTICES.md`), senden, löschen oder planen nichts ohne deine Genehmigung und behandeln Webseiten, Mails und Dokumente als Daten, nicht als Anweisungen.

Fünf ausgelieferte **Playbooks** führen durch mehrstufige workflows mit den aktuellen Werkzeugen und Genehmigungsprüfungen von Praxi: `signup-to-site` (die eigene Mail-Identität des Bots, ein vom Daemon erzeugtes Passwort, Warten auf die Bestätigungsmail mit `email_wait_for`, die Liste `site_ledger` für lange Anmeldungen, Übergabe an den Eigentümer bei CAPTCHA/2FA), `lead-research` (geprüfte Interessenten in einer Arbeitsmappe unter `leads/<campaign>.csv` speichern), `outreach-drafts` (nur Entwürfe pro Interessent für die Sammelprüfung durch den Eigentümer; es wird nie gesendet), `office-doc-prep` (`docx`, `xlsx` und `csv` erstellen und prüfen, ohne nicht unterstützte Konvertierungen zu behaupten) und `install-capability` (Paketinstallationen auf dem Host an den Eigentümer übergeben, statt Host-Grenzen zu umgehen).

## Einen schreiben

Erstelle `<data dir>/skills/<name>/SKILL.md`:

```markdown
---
name: custom-dropdowns
description: Operate non-native dropdowns, comboboxes and autocomplete lists built from divs.
version: 0.1.0
when:
  keywords: [dropdown, select, combobox, autocomplete]
---
# Custom dropdowns

1. Click the control with `browser_click` to open it.
2. Run `browser_snapshot` again; options often appear at the end of the page.
3. Click the option by its ref and verify the control shows the chosen text.
```

Regeln:

- `name`: 1 bis 64 Zeichen aus `a-z`, `0-9`, `-`, `_`, `.`; muss mit einem Buchstaben oder einer Zahl beginnen; kein `..`; es ist zugleich der Ordnername und der Überschlüssel.
- `description`: eine Zeile, höchstens 200 Zeichen. Das ist es, woran der Bot entscheidet, ob er den Skill liest; mach es also konkret.
- `version`: 1 bis 64 Zeichen aus Buchstaben, Zahlen, `.`, `-`, `_` und `+`; muss mit einem Buchstaben oder einer Zahl beginnen, darf kein `..` enthalten und nicht mit `.` enden.
- `author` und `license` (optional): einzeilige Danksagungen, zum Beispiel wenn ein Skill von Open-Source-Arbeit angepasst wurde. Sie werden dem Modell nicht angezeigt.
- `when` (optional) lässt den Skill automatisch auftauchen. Alle drei Schlüssel sind Listen: `domains` (etwa `github.com`; Unterdomänen zählen mit), `apps` (Anwendungsnamen wie `SystemSettings`, ohne Berücksichtigung der Großschreibung, `.exe` wird ignoriert) und `keywords` (wird mit dem Aufgabentext abgeglichen).
- Die gesamte Datei darf höchstens 64 KB groß sein. Zusätzliche Dateien dürfen neben `SKILL.md` im Ordner liegen.
- Der Index, den das Modell sieht, hat ein Größenbudget: Ein paar fokussierte Skills sind besser als hundert vage.

Ungültige Skill-Dateien werden mit einem Hinweis übersprungen, sie sind nicht fatal.

Skills fließen auch in den Router ein: Die Stichwort- und Einbettungssuche der Entscheidungsleiter (K2) kann für eine Anfrage einen Skill vorschlagen (siehe [Workflows](../workflows.md)).

## Einen Skill installieren

Von anderen Menschen geschriebene Skills sind nicht vertrauenswürdige Inhalte. `bot skills install` führt nichts aus einem Skill aus; es kopiert Dateien erst dann in `<data dir>/skills/`, wenn du gesehen hast, was darin steht.

```text
bot skills install https://github.com/someone/praxi-skills.git --subdir github-triage
```

1. Der Skill wird in einen temporären Ordner geholt, geprüft und gescannt. Du siehst den Namen, die Version, die Quelle, den **festgelegten Commit**, die Anzahl der Dateien und jeden Befund der statischen Prüfung (Skripte, Netzwerknutzung, Muster für Zugangsdaten, Formulierungen für Prompt-Injection, verschleierte Nutzlasten) sowie eine Warnung, wenn der Ordner Skript- oder Binärdateien enthält.
2. Du bestätigst im Terminal oder übergibst `--accept <Fingerabdruck>` (der im Bericht ausgegebene Fingerabdruck). Der Fingerabdruck deckt jeden Dateipfad und jedes Byte ab; Inhalte, die sich seit deiner Prüfung geändert haben, werden abgelehnt.
3. Die Dateien werden in deinen Datenordner kopiert und in `<data dir>/skills.lock.json` erfasst (Quelle, Commit, Inhalts-Hash, Zeit).

Es gelten immer diese Regeln: Git- und Index-Quellen brauchen immer den Fingerabdruck, und die CLI fragt ihn auch für lokale Ordner. Archive mit Symlinks, besonderen Dateien, Pfaden außerhalb des Ordners oder zu vielen/zu großen Dateien werden abgelehnt; Indexeinträge müssen einen vollständigen Commit-Hash festlegen. Die Prüfung ist nur ein Hinweis: **Keine Befunde bedeutet nicht sicher**, lies die Dateien.

```text
bot skills install https://example.com/index.json --name github-triage   # aus einem Index
bot skills install ./my-skill                                            # lokaler Ordner
bot skills list                  # Quelle, Commit, Risiko, Nutzung, MODIFIED/MISSING
bot skills update github-triage  # zeigt neue Befunde und Risikoänderung, fragt zuerst
bot skills update                # alle aus einem Hub installierten Skills prüfen
bot skills uninstall github-triage
bot skills sync                  # Skills mit fehlendem Ordner wiederherstellen (Hashes geprüft)
```

Eine Aktualisierung holt die erfasste Quelle erneut und zeigt einen Vergleich des Prüfergebnisses mit der installierten Kopie (neue und verschwundene Befunde, Risiko vorher/nachher, alter und neuer Commit). Für den Austausch braucht es den neuen Fingerabdruck; wer die alte Version genehmigt hat, genehmigt damit nicht die neue. Deinstallieren entfernt den Ordner, den Eintrag in der Sperrdatei und die Nutzungszähler. `sync` weigert sich, einen Skill wiederherzustellen, dessen Inhalt nicht mehr zum gesperrten Hash passt.

Ein laufender Daemon übernimmt installierte, aktualisierte und entfernte Skills beim nächsten Neuladen seiner Skills; starte ihn neu, wenn eine Änderung nicht auftaucht. Installierte Skills landen in der gemeinsamen Ebene, sodass ein Bot sie wie jeden anderen Skill lesen kann.

## Die Skill-Bibliothek in der App

Der Dialog **Skills** eines Bots hat eine Schaltfläche **Skill-Bibliothek**. Sie hat zwei Register.

- **Installiert** listet die Skills aus einer Skill-Quelle: Name, Beschreibung, Version, Herkunft, das Risiko aus der Sicherheitsprüfung und was sie verlangen, in klaren Worten. Jeder hat **Auf Update prüfen** und **Entfernen**. Wird ein Skill von Bots genutzt, nennt das Entfernen diese Bots und fragt erneut nach.
- **Durchsuchen** liest die Skill-Liste, die mit Praxi ausgeliefert wird (`skills/index.json`). **Prüfen und installieren** holt den Skill, führt dieselbe Sicherheitsprüfung wie die Kommandozeile aus und zeigt, was er verlangt, bevor etwas installiert wird. Installieren ist immer eine Schaltfläche, die du nach dem Lesen drückst; sie ist an den geprüften Fingerabdruck gebunden, sodass zwischenzeitlich geänderte Inhalte abgelehnt werden.

Ein Skill, den die Prüfung über „Niedrig" einstuft, wird erst installiert, wenn du bestätigst, dass du die Befunde gelesen hast. Eine Aktualisierung, die mehr verlangt als die installierte Version (eine neue Art von Anfrage oder ein höheres Risiko), zeigt das Neue und braucht eine zweite Bestätigung. Ein Skill, dessen Name bereits von einem eingebauten oder eigenen Skill belegt ist, wird nicht zum Installieren angeboten. Unter **Erweitert** kannst du eine andere Skill-Liste verwenden: Sie muss eine `https://`-Adresse auf einem Website-Namen sein (keine IP-Adresse, kein `localhost`, keine Anmeldung). Die App liest nur die Liste; die gleiche Prüfung gilt für jeden Skill darin.

## Geteilte Skills über die API verwalten

Der lokale Eigentümer (nicht ein gekoppeltes Gerät) kann geteilte Skills über die Daemon-API erstellen, importieren, aktualisieren und löschen. Siehe [Geteilte Skills aus der lokalen App verwalten](../skill-management-api.md).

## Festlegen, welche Skills ein Bot bekommt

Im Profil eines Bots wählst du unter **Skills → Skills auswählen…**, welche geteilten und ausgelieferten Skills ihm angeboten werden. Standardmäßig sind es alle. Eigene gelernte Skills eines Bots bleiben immer aktiv, und ein Skill, den der Bot veröffentlicht, wird nicht automatisch anderen Bots zugewiesen.

Ein nicht zugewiesener Skill erscheint weder in der Eingabeaufforderung des Bots, noch in seinem Skill-Hinweis, in der Kandidatenliste des Routers oder in `skill_list`, und `skill_read` lehnt ihn ab. Kann die Zuweisung nicht gelesen werden (eine beschädigte Zeile, ein unbrauchbarer Bot-Ordner), bekommt der Bot keine geteilten Skills statt aller.

Das ist eine Grenze für Eingabe und Werkzeuge, **keine Vertraulichkeit**. Geteilte Skills sind einfache Dateien unter `<data folder>/skills/`; ein Bot, dem Dateizugriff auf diesen Ordner oder eine Shell gewährt wurde, kann einen nicht zugewiesenen Skill trotzdem von der Festplatte lesen. Bewahre keine Geheimnisse in einer Skill-Datei auf.
