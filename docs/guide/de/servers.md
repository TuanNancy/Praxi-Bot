# Einen Server hinzufügen

Ein **Server** ist ein anderer Rechner, der rund um die Uhr eingeschaltet bleibt, meistens einer, den du online mietest. Deine Bots können dort laufen, sodass sie weiterarbeiten, wenn dein eigener Rechner aus ist.

**Du brauchst keinen.** Deine Bots laufen bereits auf diesem Rechner. Füge einen Server nur hinzu, wenn sie rund um die Uhr arbeiten sollen.

Öffne oben das Menü für den Rechner und wähle **Einen Server hinzufügen**. Der erste Bildschirm erklärt das in zwei Sätzen und bietet drei große Auswahlmöglichkeiten. Du kannst in jedem Schritt zurückgehen oder das Fenster schließen; wenn du es erneut öffnest, geht es dort weiter, wo du aufgehört hast (es merkt sich nur die Seite, niemals eine Adresse, einen Schlüssel oder einen Code).

## Die drei Möglichkeiten

- **Auf diesem Rechner ausführen (für den Anfang empfohlen).** Nichts einzurichten.
- **Ich habe einen Server.** Ein Befehl, keine Schlüsseldateien: siehe unten.
- **Ich brauche einen Server.** Eine Anleitung in klaren Worten mit einer Checkliste für drei Möglichkeiten: der kostenlose Tarif von Oracle Cloud, ein gemieteter Server bei einem beliebigen Anbieter oder ein zweiter Rechner zu Hause. Du machst alles auf der Website des Anbieters oder auf diesem Rechner. Praxi sieht niemals dein Konto, dein Passwort oder deine Karte.

## Ich habe einen Server: ein Befehl

Du brauchst auf deinem eigenen Rechner weder SSH noch eine Schlüsseldatei noch ein Terminal.

1. Öffne die **Konsole oder das Terminal** deines Servers. Cloud-Anbieter haben auf der Seite des Servers eine Schaltfläche namens Console, Web console oder Terminal. Auf einem Rechner zu Hause öffne die App Terminal.
2. Drücke in Praxi auf **Befehl kopieren** und füge ihn dort ein. Der Befehl:
   - stellt sicher, dass die GitHub CLI (2.80 oder neuer) installiert ist, weil sie Signaturen prüft;
   - lädt das Installationsprogramm für **genau die Version herunter, aus der diese App gebaut wurde**;
   - **prüft die signierte Build-Herkunft** (dieselbe Prüfung wie in [Linux-Dauerbetrieb](linux-host.md) und [Release](../release-linux.md)); schlägt die Prüfung fehl, wird nichts installiert;
   - installiert das Dauerbetrieb-Preset mit einer Desktop-Sitzung und
   - gibt **einen Kopplungscode** aus, der mit `bot-pair:` beginnt.
3. Füge den Code in Praxi ein (du kannst alles einfügen, was die Konsole ausgegeben hat; Praxi findet den Code) und drücke **Verbinden**.

Der Befehl enthält kein Passwort, keinen Schlüssel und keinen Token irgendwelcher Art. Eingetragen wird nur die Versionsnummer. Der Kopplungscode ist einmal gültig, 30 Minuten lang gültig und kann nur einen Desktop koppeln; ein falscher Code wird abgelehnt, ein ungenutzter verfällt von selbst. Du kannst den Befehl jederzeit erneut ausführen, um einen neuen Code zu erhalten: Wiederholen ist ungefährlich.

Danach zeigt Praxi vier Live-Prüfungen, jeweils mit einer klaren Lösung, wenn etwas nicht stimmt:

| Prüfung | Bedeutung | Wenn sie nicht grün ist |
| --- | --- | --- |
| Der Server antwortet | Diese App kann mit ihm sprechen | Stelle sicher, dass der Server an und online ist; hole einen neuen Code, falls der alte benutzt wurde |
| Gleiche Praxi-Version | Server und App laufen mit derselben Version | Führe den Befehl auf dem Server erneut aus |
| Ein Bildschirm zum Ansehen | Der Server hat einen Desktop, den du ansehen kannst | Führe den Befehl erneut aus, um ihn hinzuzufügen; Bots funktionieren auch ohne ihn |
| Modelle können gesendet werden | Diese App darf Modell-Schlüssel an den Server senden | Auf dem Server: `bot host admin --all-desktops` |

Nur ein Server, der nicht erreichbar ist, blockiert dich; die anderen drei sind Hinweise.

Wenn du bereits ein Kopplungsticket hast (zum Beispiel von `bot host invite --role desktop` auf dem Server), nutze unten im Fenster **Ich habe stattdessen ein Kopplungsticket**.

### Auf dem Server (für Administratoren)

Der Befehl ist das Skript `crates/host-provision/scripts/bootstrap.sh` mit eingetragenem Release-Tag, ausgeführt über `bash -s`. Es verwendet `bot host invite --role desktop --ttl-secs 1800 --ticket-only`, wodurch nur das Ticket ausgegeben wird. Beide Möglichkeiten funktionieren auch von Hand. Ein Build, der kein offizielles Release ist, zeigt eine Warnung, weil seine Version möglicherweise nicht veröffentlicht ist.

## Ich brauche einen Server

Wähle eine Karte. Jede Anleitung ist eine kurze Checkliste mit einfachen Schritten und endet mit „Mein Server ist bereit“, was zur Seite mit dem einen Befehl oben führt.

### Oracle Cloud kostenloser Tarif, kurz

1. Erstelle ein kostenloses Konto unter oracle.com/cloud/free (eine Karte weist dich als Person aus; der kostenlose Tarif wird nicht berechnet).
2. Wähle in der Konsole Compute und dann Create instance. Nimm Ubuntu 22.04 oder neuer und eine Form, die als Always Free markiert ist.
3. Lass die Netzwerkregeln wie sie sind.
4. Wenn die Instanz Running ist, öffne ihre **Console connection** oder Cloud Shell und füge den Befehl aus Praxi ein.

### Ein gemieteter Server

Jeder Anbieter mit Ubuntu 22.04 oder neuer funktioniert (etwa 2 GB Arbeitsspeicher und 10 GB Festplatte). Erstelle den Server, öffne seine Web-Konsole und füge den Befehl ein.

### Ein zweiter Rechner zu Hause

Installiere Ubuntu 22.04 oder neuer, lasse ihn an und online, öffne die App Terminal und füge den Befehl ein.

## Erweitert: Verbindung über SSH

Wenn du dich bereits mit einer SSH-Schlüsseldatei oder einem Agenten auf deinem Server anmeldest, öffne auf der Seite „Ich habe einen Server" die Option **Erweitert: Verbindung über SSH**. Das ist der ältere Weg und für Neulinge nie nötig.

- **Serveradresse**, zum Beispiel `203.0.113.7`. Schreibe weder `ssh://` noch `user@`.
- **Benutzer**: `ubuntu` auf Ubuntu-Images, `opc` auf Oracle Linux.
- **Schlüsseldatei** oder dein SSH-Agent. Die auf diesem Rechner gefundenen Schlüsseldateien stehen unter **Auf diesem Rechner gefundene Schlüssel**; es wird keiner für dich ausgewählt, und nur der Pfad wird verwendet. Der Schlüssel wird niemals kopiert oder gespeichert. Praxi verwendet keine Passwörter.
- **Erweitert**: der Port (fast immer 22).

Praxi zeigt eine Checkliste (der Server antwortet, die Anmeldung funktioniert, das System wird unterstützt, genug Arbeitsspeicher und Festplatte, Netzwerk und Ports), fragt dich einmal, den Fingerabdruck des Servers zu bestätigen, installiert Praxi falls nötig und koppelt.

Häufige Meldungen:

| Meldung | Was sie bedeutet | Lösung |
| --- | --- | --- |
| Der Server hat deinen Schlüssel nicht akzeptiert | „permission denied (publickey)" | Prüfe den Benutzernamen und wähle den Schlüssel, der zu diesem Server gehört |
| Deine Schlüsseldatei ist für andere lesbar | Die Schlüsseldatei ist zu offen zugänglich | Mac/Linux: `chmod 600 <Schlüsseldatei>`. Windows: Eigenschaften, Sicherheit, nur dein eigener Benutzer bleibt übrig |
| Dieser Schlüssel ist mit einer Passphrase gesperrt | Praxi kann sie nicht eingeben | Entsperre ihn mit `ssh-add` und wähle SSH-Agent |
| Der Server hat nicht rechtzeitig geantwortet | Port 22 ist wahrscheinlich blockiert | Erlaube eingehendes TCP auf Port 22 in der Firewall deines Anbieters |
| Der Server hat die Verbindung abgelehnt | Der SSH-Dienst läuft nicht | `sudo systemctl start ssh` |

## Deine Server

Das Menü für den Rechner, **Deine Server**, listet jeden Server mit seinem Status. **Entfernen** vergisst den Server nur auf diesem Rechner. Der Server selbst, seine Bots und seine Dateien bleiben unberührt und laufen weiter; du kannst ihn später erneut hinzufügen.

## Einen Server aktualisieren

**Deine Server** (und das Menü für den Rechner, solange der Server ausgewählt ist) zeigt die Version jedes Servers neben der dieser App. Wenn der Server älter ist, siehst du **Update verfügbar**; **Erneut prüfen** fragt den Server noch einmal. Wenn ein Terminal oder eine andere Funktion meldet, dass auf dem Server ein älteres Praxi-Bot läuft, wird dort dieselbe Schaltfläche **Server aktualisieren** angeboten.

**Server aktualisieren** sagt zuerst, was passiert: Der Server startet für ein paar Sekunden neu, Bots darauf pausieren und machen weiter, deine Daten und Einstellungen bleiben erhalten, und die vorherige Version bleibt auf dem Server (`/opt/praxi.backup-<Zeit>`, nur die neueste). Danach verbindet es sich mit den Anmeldedaten, die beim Hinzufügen gespeichert wurden (es wird nichts Neues gespeichert), erstellt eine Kopie der Daten und führt dieselbe geprüfte Aktualisierung wie `bot host upgrade` aus: Es wird nur die zu dieser App passende Version installiert, nachdem ihre Signatur geprüft wurde. Schlägt etwas fehl, setzt das Installationsprogramm die vorherige Version zurück und die App sagt dir in klaren Worten, was passiert ist und was du tun sollst. **Details anzeigen** listet jeden Schritt.

Für einen Server, der auf andere Weise hinzugefügt wurde (keine gespeicherte Anmeldung auf diesem Rechner), oder wenn dieser Rechner kein SSH nutzen kann, zeigt die App stattdessen die genauen Befehle zum Einfügen auf dem Server an: das geprüfte Bootstrap aus [Release der Linux-Serverpakete](../release-linux.md) mit `--update --version <Tag>`. Nur der Eigentümer des Rechners kann eine Aktualisierung starten; ein gekoppeltes Telefon oder ein anderer Rechner kann es nicht.

## Derzeitige Grenzen

- Für die Installation muss eine veröffentlichte Version in derselben Fassung wie deine App vorhanden sein; ein Entwicklungsbuild zeigt eine Warnung.
- Der Server braucht ausgehenden Internetzugang zu github.com, systemd und Ubuntu 22.04 oder neuer (oder ein neueres System aus der Oracle-Linux-/Fedora-Familie).
- Die Aktualisierung braucht die gespeicherte SSH-Anmeldung aus dem Assistenten „Server hinzufügen"; eine Aktualisierung ohne Anmeldung gibt es noch nicht. Ohne sie füge den Aktualisierungsbefehl auf dem Server ein (siehe oben).
