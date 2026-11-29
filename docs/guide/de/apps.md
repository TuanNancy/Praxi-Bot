# Apps verbinden (Dialog „Apps")

Öffne **Apps** in der linken Leiste oder über die Befehlspalette (`Ctrl/Cmd+K`). Die Hauptansicht verbindet Apps über Composio. **MCP-Server** öffnet die Einstellungen für direkte, lokale und eigene MCP-Verbindungen.

![Das Fenster „Apps": Suche, Composio, Home Assistant und der App-Katalog](../images/en/apps/apps-main.webp)

## Composio einmal verbinden

Composio ist ein Eintrag in der App-Liste mit eigenem Logo. Bevor du dich anmeldest, steht es als erster Eintrag unter **Entdecken**: Wähle **Anmelden**, um dich im Systembrowser anzumelden, oder **Schlüssel verwenden**, um einen API-Schlüssel des Projekts einzufügen. Der Daemon prüft den Schlüssel und speichert ihn in seinem geheimen Speicher. Nach der Anmeldung wandert Composio zu **Deine Apps**, und wenn Composio den Namen der Organisation oder des Projekts liefert, zeigt sein Eintrag **Verbunden als** gefolgt von diesem Namen.

## Eine App verbinden und verwalten

1. Finde eine App unter **Entdecken**. **Beliebt** kommt zuerst (Gmail, Google Calendar, Google Drive, Outlook, Slack, WhatsApp, Telegram, Notion, GitHub und ein paar mehr), danach die anderen Apps nach Kategorie. Nutze die Suche, die Kategorie-Filter und **Mehr anzeigen**, um den Katalog zu durchstöbern.
2. Öffne die Seite der App, um ihre Aktionen zu sehen, und wähle **Verbinden**.
3. Schließe die Autorisierung in deinem Browser ab. Praxi prüft die Autorisierung mit Composio, bis sie gelingt oder abläuft.

Das funktioniert auch, wenn die Bots auf einem gekoppelten Host laufen. Der Browser öffnet sich auf dem Desktop, den du gerade benutzt, Composio erhält die Antwort, und der Host fragt Composio über HTTPS ab. Der Browser muss den Host nie erreichen.

Öffne die App erneut unter **Deine Apps**, um sie zu testen, zu trennen oder den Bot-Zugriff zu ändern. Praxi zeigt den Kontonamen an, wenn Composio einen Alias liefert oder ein schreibgeschützter Test ihn ermittelt. **Verbindung testen** prüft die gebundene Autorisierung. Gmail, Google Drive, Google Calendar und GitHub haben außerdem schreibgeschützte Tests, die dem Eigentümer einen Namen oder bis zu drei Beispiele zeigen können. Bot-Zugriff und Genehmigungsregeln gelten für die Werkzeuge, die Praxi über seine bestehende Composio-Integration bereitstellt. Eingaben und Ergebnisse der Werkzeuge laufen durch Composio.

### Was vor der Ausführung nachfragt

Jede Aktion auf der Seite einer App hat eine Klasse daneben. Praxi bestimmt die Klasse danach, was Composio über die Aktion sagt (Anfragemethode, Tags und Wörter im Namen), niemals danach, was ein Bot sagt. Eine Aktion ist nur dann **Schreibgeschützt**, wenn Composio sagt, dass es eine `GET`- oder `HEAD`-Anfrage ist, oder sie als schreibgeschützt markiert. Wenn Praxi es nicht feststellen kann (ein `POST` oder keine Anfragemethode), gilt die Aktion als **Ändert etwas**, auch wenn ihr Name mit `list` oder `get` beginnt.

| Klasse | Was sie tut | Wird gefragt? |
| --- | --- | --- |
| **Schreibgeschützt** | Sieht Dinge nach (list, get, search, fetch). | Keine Karte auf einer Stufe, die Lesen erlaubt. |
| **Ändert etwas** | Erstellt, sendet oder aktualisiert etwas. Das ist auch der Standard bei unklarem Namen. | Folgt der Zugriffsstufe des Bots: fragt bei „Fragen" und „Ausgewogen", läuft bei „Voll". |
| **Löscht** | Löscht, entfernt oder widerruft etwas. | Folgt der Zugriffsstufe des Bots, wie die Zeile oben. |
| **Bewegt Geld** | Bezahlt, berechnet, kauft, abonniert, überweist, erstattet, stellt Rechnungen, bestellt, ändert die Abrechnung oder verbessert einen Tarif. | Immer fragt, auf jeder Stufe, auch bei „Voll". „Immer erlauben" gilt dafür nicht. |

Bei „Voll" laufen Schreib- und Löschvorgänge ohne Karte, in denselben Läufen, die die Stufe „Voll" überall sonst abdeckt (siehe „Vollzugriff: fragt nur vor dem Ausgeben von Geld" in [Chat und Genehmigungen](../chatting-and-approvals.md)). Vor „Voll" wird ein Bot, der nicht vertrauenswürdige Inhalte gelesen hat (eine Webseite, eine Mail), zusätzlich vor einer Schreib-, Lösch- oder Zahlungsoperation gefragt, die Daten nach außen senden würde; das gilt nicht für Lesevorgänge. Namen mit einem Wort für Gebühr oder Zahlung, die über ein `GET` nur etwas nachsehen, etwa `list charges`, bleiben **Schreibgeschützt**. Namen, die teilen, einladen, weiterleiten, antworten, posten oder Rollen, Berechtigungen und Mitglieder ändern (`get invite link`), gelten als **Ändert etwas**; nur ein einfaches `list` oder `search` über ein `GET` (`list members`) bleibt **Schreibgeschützt**. Ein Name, der eine Abfrage mit einem Zahlungsverb mischt, etwa `get and pay`, gilt als **Bewegt Geld**.

Nutze **Abmelden** beim Composio-Eintrag unter **Deine Apps**, um den Zugriff auf alle Composio-Apps auszusetzen. Praxi behält deine App-Einstellungen, einschließlich des Bot-Zugriffs.

## Home Assistant

Die Karte **Home Assistant** in der Hauptansicht richtet dein Smart Home ein, ohne eine Datei zu bearbeiten: Adresse, langlebiges Zugriffstoken, **Speichern und testen**, welche Bots es nutzen dürfen und welche Dienste ohne Karte laufen dürfen. Siehe [Home Assistant](home-assistant.md). (Der **Home Assistant**-MCP-Server im Katalog unten ist eine andere, optionale Verbindung.)

## REST-APIs

Wähle in der oberen Leiste **REST-APIs**, um jeden Webdienst zu verbinden, der ein OpenAPI-Dokument veröffentlicht, und seine Operationen pro Bot einzuschalten. Siehe [Eine REST-API verbinden](../rest-apis.md).

## MCP-Server

Wähle in der oberen Leiste **MCP-Server** für direkte und selbst verwaltete Verbindungen:

- **Entfernte MCP-Server:** Installiere einen direkten OAuth-Server wie Atlassian, Linear, Notion oder Stripe und schließe die Anmeldung in deinem Browser ab. Verwalte bestehende entfernte Server hier.
- **Google mit eigener Einrichtung:** Eine geführte Einrichtung verbindet Googles eigene MCP-Server (Gmail, Drive, Calendar) mit einem Client, den du selbst erstellst. Siehe [Google Workspace](../google-workspace.md). Die Apps Gmail, Drive und Calendar in der Hauptliste nutzen Composio und brauchen keine Einrichtung.
- **Eigenen MCP-Server hinzufügen:** Gib die **Serveradresse (HTTP)** an; der Name wird daraus vorgeschlagen. Wähle unter **Anmeldung** die Option **Keine**, **Zugriffsschlüssel** (ein Header, standardmäßig `Authorization`; der Schlüssel kommt in den geheimen Speicher, niemals nach `mcp.toml`) oder **Mit dem Browser anmelden**. **Stattdessen einen lokalen Befehl ausführen (stdio)** klappt den Befehl und seine `NAME=value`-Einstellungen auf; Werte, deren Name KEY, SECRET, PASSWORD oder Ähnliches enthält, kommen ebenfalls in den geheimen Speicher. Wähle, welche Bots ihn nutzen dürfen und ob du seine Labels „schreibgeschützt" vertraust (das **?** erklärt es). **Server hinzufügen** speichert ihn ausgeschaltet, mit dem Status **Aus** und **Einschalten** in der Liste; **Verbindung testen** speichert ihn, schaltet ihn ein, listet seine Werkzeuge auf, ohne eines auszuführen, und schaltet ihn bei Misserfolg wieder aus. Fehler werden während der Eingabe unter dem Feld genannt (ein Passwort in der Adresse, ein bereits benutzter Name, eine Zeile, die nicht `NAME=value` ist). Das zugrunde liegende Format `mcp.toml` und die Sicherheitsflaggen stehen in [MCP-Server](../mcp-servers.md).
- **Lokale Entwicklerserver:** Lokale stdio-Server aus dem eingebauten Katalog, die keinen API-Schlüssel brauchen (etwa **Filesystem**, **Playwright**, **Fetch**, **Context7**, **SQLite** und **Google Drive**), zusammen mit allen lokalen Servern, die du bereits hinzugefügt hast. Server, die einen Ordner brauchen (wie **Filesystem**), fragen direkt nach dem einen **Ordner, den der Bot lesen und beschreiben darf** — Praxi verweigert die eigenen Daten- und Zugangsdatenordner.
- **Dienste mit Zugriffstoken:** Katalog-Server, die sich mit einem persönlichen API-Schlüssel oder Token anmelden (etwa **GitHub**, **Brave Search**, **Sentry**, **Todoist**, **Obsidian**, **Home Assistant**, **Exa**, **Tavily**, **Firecrawl**, **PostgreSQL**, **Slack** und lokales **Notion**). Ein Klick auf **Verbinden** öffnet Passwortfelder unter der Zeile, mit einem Link **API-Schlüssel holen**, wo verfügbar. Geheimnisse werden im Betriebssystemschlüsselbund gespeichert und nie wieder angezeigt.

![Die Ansicht der MCP-Server, beginnend mit dem Formular für einen eigenen MCP-Server](../images/en/apps/apps-advanced.webp)

## Status von MCP-Servern

Eine neue direkte OAuth-Verbindung bleibt im Status **Anmeldung läuft**, bis die Autorisierung abgeschlossen ist. Wenn du abbrichst oder nach fünf Minuten eine Zeitüberschreitung eintritt, entfernt Praxi den unfertigen Servereintrag.

Statusabzeichen bei MCP-Servern bedeuten:

| Abzeichen | Bedeutung |
| --- | --- |
| **Verbunden** | Die Sitzung des Servers steht, seine Werkzeuge sind für erlaubte Bots verfügbar. |
| **Verbindung wird hergestellt** | Der Daemon startet den Server oder baut die Sitzung auf. |
| **Anmeldung nötig** | Der entfernte HTTP-Server braucht eine OAuth-Anmeldung, bevor Werkzeuge laufen. |
| **Getrennt** | Der Server ist gerade nicht verbunden; nutze **Verbinden** unter **Verwalten**. |
| **Fehler** | Der letzte Start- oder Verbindungsversuch ist fehlgeschlagen; Details stehen unter der Zeile. |
| **In Quarantäne** | Der Server ist wiederholt fehlgeschlagen und wurde pausiert, bis du ihn behebst und **Verbinden** drückst. |

## Verbindungen verwalten und sich abmelden

Fahre bei **MCP-Servern** über eine verbundene Serverzeile oder fokussiere sie und klicke auf **Verwalten**. Zeilen, die Aufmerksamkeit brauchen (etwa `Error`, `Sign-in required`, `Sign-in expired` oder `Quarantined`), behalten **Verwalten** immer sichtbar.

### Direkte OAuth- und MCP-Server

Was jede App zum Verbinden braucht (eine einfache Anmeldung, ein selbst erstellter Client oder ein Schlüssel), steht in [Was du zum Verbinden jeder App brauchst](../app-catalog.md).

Innerhalb von **Verwalten** kannst du:

- Unter **Wer darf diese App nutzen?** festlegen, **welche Bots die App nutzen dürfen**, und auf **Speichern** klicken.
- Unter **Vertraust du diesem Server, seine Werkzeuge ehrlich zu beschreiben?** entscheiden, **ob der Server seine eigenen Werkzeuge labeln darf**. Bei **Nein** (dem Standard) fragt jede Aktion zuerst; bei **Ja** laufen nur die Werkzeuge ohne Nachfrage, die der Server als schreibgeschützt markiert. Wie diese Labels verwendet werden, steht in [MCP-Server](../mcp-servers.md); was passiert, wenn sich ein Werkzeug nach deiner Genehmigung ändert, in [Apps verbinden](connect-your-apps.md#wenn-sich-eine-app-ändert).
- Unter **Werkzeuge, die Bots nutzen dürfen** einzelne Werkzeuge ein- oder ausschalten (das schreibt `tool_exclude` in `mcp.toml`). Werkzeuge, die Daten ändern oder senden/löschen, sind mit **ändert Daten** oder **kann löschen oder senden** labelt. Wenn du in `mcp.toml` eine eigene `tool_allow`-Liste eingerichtet hast, weist Praxi darauf hin, dass die Werkzeuge durch diese Positivliste begrenzt sind.
- **Abmelden** (bei angemeldeten HTTP-OAuth-Servern): löscht die gespeicherten OAuth-Tokens aus dem geheimen Speicher des Daemons, während der Server konfiguriert bleibt, und bittet den Autorisierungsserver ebenfalls um das Beenden der Anmeldung, sofern er das anbietet (nach besten Kräften; ein ausgefallener Server verhindert die Abmeldung nicht). Der Server wechselt zu **Anmeldung nötig**, bis du erneut **Anmelden** klickst.
- **Verbinden** (bei `Error`, `Disconnected` oder `Quarantined`): lässt den Daemon den Server sofort neu starten oder die Verbindung wiederherstellen.
- **Trennen**: fragt zur Bestätigung (**Diesen Server trennen?**), meldet dann wie oben ab und entfernt die Serverkonfiguration aus `mcp.toml`; es bleibt keine gespeicherte Anmeldung zurück.
- **Verbindung testen**: startet den Server und listet seine Werkzeuge auf, ohne eines davon auszuführen (siehe [Verbindung testen](connection-test.md)).

![Das Verwalten-Panel einer verbundenen App: Bot-Zugriff, die Vertrauensfrage, Werkzeuge und „Verbindung testen"](../images/en/apps/apps-manage.webp)

## Zugriff pro Bot

Jede Composio-App und jeder MCP-Server kann mit allen Bots geteilt oder auf bestimmte Bots beschränkt werden. Bei Composio öffne die App-Seite, wähle, wer sie nutzen darf, und klicke auf **Speichern**. Für MCP-Server gelten die folgenden Bedienelemente. Verbundene Zeilen zeigen bis zu vier Bot-Avatare (plus `+n`, wenn mehr Bots Zugriff haben) neben **Alle Bots**, **Keine Bots** oder **Bots: …**.

Du kannst den Zugriff an zwei Stellen ändern:

1. **Über Apps:** öffne **Verwalten** in der Serverzeile, wähle **Alle Bots** oder **Nur diese Bots**, hake die Bots an, die ihn sehen sollen, und klicke auf **Speichern**.
2. **Über die Einstellungen eines Bots:** öffne das Profil des Bots (oder den Dialog für einen neuen Bot), scrolle zu **Apps** und schalte jeden verbundenen Server ein oder aus. Wenn du eine App abhakst, die für alle Bots offen war, wird sie auf deine anderen Bots beschränkt.

Ein paar wichtige Regeln:

- Wenn du **Nur diese Bots** wählst und keinen anhakst (**Keine Bots**, gespeichert als `bots = []`), hat **kein Bot** Zugriff, niemals alle.
- Bots ohne Zuweisung sehen die Werkzeuge des Servers nicht und können sie nicht aufrufen.
- Wenn der Bot-Zugriff des Servers anderswo geändert wurde, während dein Panel offen war, weigert sich Praxi, ihn still zu überschreiben, und aktualisiert die Ansicht auf den aktuellen Stand.
- Eine App zu verbinden und einem Bot Zugriff zu geben, **umgeht Genehmigungen nicht**: Destruktive und schreibende Werkzeuge fragen weiterhin nach Erlaubnis (siehe [Sicherheitsmodell](../security.md) und [MCP-Server](../mcp-servers.md)).

## Eine hängende oder fehlgeschlagene Verbindung beheben

### Die OAuth-Anmeldung bleibt bei „Warten auf die Anmeldung im Browser …" hängen

- **Abbrechen und erneut versuchen:** klicke oben im Dialog in der Anmeldungskarte auf **Abbrechen**. Eine Anmeldung, die niemand abschließt, läuft nach **5 Minuten** ab und wird automatisch aufgeräumt; eine brandneue App, die nie angemeldet wurde, wird wieder entfernt.
- **Praxi läuft auf einem Server (oder einem gekoppelten Host):** Die Anmeldeseite öffnet sich trotzdem im Browser des Rechners, an dem du sitzt. Die Desktop-App fängt die Antwort auf einem temporären lokalen Port ab und leitet sie über die gekoppelte, verschlüsselte Verbindung an den Server weiter; es gibt nichts zu kopieren. Dafür braucht es die Desktop-App, und dieser Rechner muss als Administrator des Servers bestätigt sein (siehe [Entfernten Host betreiben](../remote-host.md)). Wenn die App die Antwort nicht abfangen kann (etwa weil du Praxi in einem einfachen Browser-Tab nutzt), sagt es die Karte und zeigt ein Feld: Nach der Anmeldung landet der Browser auf einer Seite, die sich nicht öffnet und deren Adresse mit `http://127.0.0.1:` beginnt. Kopiere die vollständige Adresse, füge sie in das Feld ein und drücke **Anmeldung abschließen**.
- **Das Browserfenster hat sich nicht geöffnet:** Die Karte sagt das und bietet **Seite erneut öffnen** und **Link kopieren** an; die Anmeldung wartet weiter.
- **GitLab meldet einen Namespace-Fehler:** GitLab verlangt, dass der MCP-Server auf deiner übergeordneten Gruppe aktiviert ist (`group[mcp_server_enabled]` in den allgemeinen Einstellungen der Gruppe).

### Die Composio-Anmeldung hängt oder der Katalog aktualisiert sich nicht

- **Hängt bei „Anmeldung läuft":** Der Vorgang läuft nach **10 Minuten** in eine Zeitüberschreitung. Öffne die App-Seite, wähle **Abbrechen** und dann **Verbinden**, um neu zu starten.
- **„Die App-Liste konnte nicht aktualisiert werden: gespeicherte wird angezeigt":** Du bist offline, Composio drosselt Anfragen oder deine Composio-Anmeldung ist abgelaufen. Klicke auf **Erneut versuchen**, sobald du wieder online bist. Wenn die Anmeldung abgelaufen ist, verbinde Composio erneut über seinen Eintrag in der Liste.

### „Die Seite für eine App konnte nicht vorbereitet werden"

Im Verbindungsfenster steht der Grund, und **Details** zeigt den genauen Text:

- **Nur die Praxi-Desktop-App auf diesem Rechner kann Apps verbinden:** Die Bestätigung als Eigentümer fehlt. Öffne Praxi auf diesem Rechner und verbinde dort.
- **Composio bietet diese App nicht an:** Wähle eine andere App aus der Liste.
- **Praxi hat die Verbindung abgelehnt** (etwa weil das Konto nicht mehr dem zuvor gespeicherten entspricht): **Trenne** die App und verbinde sie dann erneut.
- **Composio ist beschäftigt / nicht erreichbar:** Warte eine Minute, prüfe die Verbindung des Rechners, auf dem die Bots laufen, und versuche es dann erneut.
- **Composio akzeptiert die Anmeldung nicht mehr:** Gehe zurück zur Kontokarte, verbinde Composio erneut und versuche es dann von der App-Seite aus.

### Ein lokaler MCP-Server zeigt „Fehler" oder „In Quarantäne"

Fehlgeschlagene MCP-Server zeigen direkt unter der Zeile einen konkreten Hinweis sowie einen Umschalter **Details anzeigen** mit der Meldung **Fehler** und **Was der Server ausgegeben hat** (`stderr`):

![Ein lokaler Server, der nicht startet: der Hinweis „uv installieren" und die aufgeklappten Details](../images/en/apps/apps-error.webp)

- **Fehlende Laufzeit (`Node.js`, `uv`, `pipx`, `docker`):** Bei **Node.js** und **uv** zeigt Praxi direkt einen Hinweis **Installieren** an (oder du installierst sie von ihren offiziellen Seiten und startest Praxi-Bot neu); drücke dann **Verbinden**.
- **Fehlender Ordner (`Filesystem`):** Gib den vollständigen Pfad zu dem einen Ordner ein, den der Bot lesen und beschreiben darf, und klicke auf **Speichern und verbinden**.
- **Der Server ist beim Start gestoppt:** Klicke auf **Details anzeigen**, um `stderr` zu lesen (etwa Docker installiert, aber der Docker-Daemon läuft nicht), behebe die Ursache und klicke auf **Verbinden**.
- **Zeitüberschreitung:** Der erste Start kann länger dauern, während `npx` oder `uvx` Pakete herunterladen. Warte einen Moment und drücke **Verbinden**.
- **Fehlendes oder ungültiges Geheimnis / ungültige Einstellungen:** Prüfe deine Serverkonfiguration oder füge den Server mit einem neuen Token erneut hinzu, dann drücke **Verbinden**.
- **In Quarantäne:** Der Daemon hat den Server nach wiederholten Fehlern pausiert. Behebe die in **Details anzeigen** gezeigte Ursache und drücke dann **Verbinden**, um die Quarantäne aufzuheben.
