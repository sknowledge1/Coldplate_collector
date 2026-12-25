# German glossary and style

Every recurring term of the device collector has one German rendering here.
Whoever translates `coldplate-collect.po` into German uses these words and no
others. They come from
[Coldplate's glossary](https://github.com/sknowledge1/Coldplate/blob/main/lang/de/glossary.md),
so the same thing has the same name in both programs. Look there first for
a word that is missing here.

The terms are the ones a German speaker who knows water cooling and control
technology expects. Where one English word means two things, the table says
which German word goes where. The entry's notes (`#.` lines) tell which one
is meant.

## Style

### How the user is addressed

| Text | Address | Example |
|---|---|---|
| Buttons, menu entries, check boxes, list choices, headings and labels | nobody. An action is an infinitive, the object first; a thing is a noun | „Speichern“, „Löschen“, „Profil hinzufügen“, „Beim Anmelden starten“; „Einstellungen“, „Drehzahl“ |
| Sentences that tell the reader to do something | the polite imperative with „Sie“. „Sie“, „Ihr“, „Ihnen“ are always capitalised. Never „du“ | „Drücken Sie +, um eine Aufzeichnung anzulegen.“ „Wählen Sie oben einen Wert, um seine letzten zehn Minuten zu sehen.“ |
| Statements | none where German allows it. Where the English says “you” and the sentence reads badly without it, „Sie“ | „Das Passwort wird einmal an den Dienst geschickt …“ |
| “I” in a check box | dropped | „Start Coldplate when I log in“ → „Coldplate beim Anmelden starten“ |

### Writing

- **Capitals as German writes them.** Nouns are capitalised everywhere. A
  heading, label or button starts with a capital like any sentence.
  Otherwise only nouns and „Sie“ are capitalised: „Profil beim Start
  laden“, not „Profil Beim Start Laden“.
- **A fragment stays a fragment.** Some texts are put after a colon by
  another text: most error reasons, as the notes say. They start with a
  small letter unless the first word is a noun. They end without a full
  stop, as the English does: „der Desktop hat nicht geantwortet“.
- **Punctuation at the end** follows the English: a full stop where it has
  one, none where it has none, „…“ where it has `…`.
- **No English is left**, except names, units and the words this glossary
  keeps on purpose (Firmware, Offset, Report, MQTT topic).
- **Names stay as they are:** Coldplate, OCTO, Aqua Computer, product and
  company names. So do names of programs and desktop parts (GNOME,
  AppIndicator, systemd, Flatpak, Slint, Noto Sans). Likewise file formats
  (CSV, XML, JSON), protocols (USB, MQTT, TLS, STARTTLS) and licence names.
  Compounds with a name take a hyphen: „Coldplate-Dienst“, „USB-ID“,
  „MQTT-Konto“, „E-Mail-Konto“.
- **Units stay as they are**: `rpm`, `°C`, `K`, `%`, `l/h`, `W`, `A`, `V`,
  `s`, `px`, `°`. The one exception: `m` for minutes (in `{3} m`) becomes
  `min`, as `m` is metres in German. The space between a number and its
  unit, `%` included, is kept as in the English („5 %“).
- **The decimal point stays a point**, in sentences too: „2.5 ergibt 2“.
  Coldplate writes and reads numbers with a point in every language.
- **Quotation marks** are „…“, and ‚…‘ inside them. English “…” and "…"
  become „…“. Where the Rust code writes `\"` around a name, the German has
  „…“ in the same place.
- **Places are kept exactly:** `{0}`, `{1}`, `{2}` … , `{}` and `{n}`, each
  as often as in the English. Numbered places (`{0}`, `{1}` …) may be
  reordered; `{}` takes the values in turn and cannot be. In a plural entry
  both forms keep `{n}`.
- **A doubled brace stays doubled** (`{{`, `}}`). Words in braces that the
  user types into a text (`{value}`, `{name}`) stay exactly as in the
  English.
- **Line breaks (`\n`) and leading or trailing spaces are kept**, double
  spaces too (`%  to`, `min {0}   max {1}`): they lay the text out.
- **Length.** German is longer than English. On buttons, column heads,
  block heads and short labels, choose the shorter of two equal words.
  Abbreviate only where a picture of the page shows the text does not fit,
  then with a full stop („Temp.“).
- **Plural entries:** `msgstr[0]` is the form for one, `msgstr[1]` for
  every other count, as in English.
- **Spelling** is today's standard German: „ß“ after a long vowel
  („Größe“), „Durchfluss“, „Schlüssel“.

## The device and its parts

| English | German | When |
|---|---|---|
| device | das Gerät | the OCTO or any other connected hardware |
| flow sensor (kind of device) | der Durchflusssensor | |
| fan | der Lüfter | a fan, and the fan output named after it („Lüfter 3“) |
| pump | die Pumpe | |
| output (the connector a fan or pump is plugged into; “this output”, “signal output”) | der Ausgang | hardware connector. „Signalausgang“ |
| output, Output (a fan's value: how far it is driven, in %) | die Leistung | „Leistung 45 %“, „{0} Leistung“ |
| power (the share a fan is driven at, in %) | die Leistung | „Mindestleistung“, „Maximalleistung“, „Ausgangsleistung“ |
| speed, rotation speed (of a fan) | die Drehzahl | „Drehzahlsignal“, „Endwert der Drehzahlskala“ |
| sensor | der Sensor | |
| software sensor | der Softwaresensor | a sensor of the device fed by the service with a value from the computer |
| flow | der Durchfluss | „Durchfluss in“, „Impulse pro Liter“ |
| pressure (coolant) | der Druck | LEAKSHIELD: „Druck“, „Solldruck“ |
| temperature | die Temperatur | |
| target temperature | die Solltemperatur | the value a target controller holds |
| controller (the control loop that sets a fan's power) | der Regler | „Reglerausgang“, „Reglerquelle“, „Reglergeschwindigkeit“ |
| curve | die Kurve | |
| start boost (“Full power until it turns”) | die Anlaufhilfe | „Volle Leistung bis zum Anlaufen“ |
| offset (correction of a temperature sensor) | der Offset | |
| correction (of the flow sensor) | die Korrektur | |
| alarm; raised | der Alarm; ausgelöst | „Alarm ausgelöst“, „Alarm, wenn …“ |
| limit; lower limit, upper limit | der Grenzwert; unterer Grenzwert, oberer Grenzwert | |
| backup (a file of the device's settings) | die Gerätesicherung | |
| firmware | die Firmware | „Firmware-Aktualisierung“ |
| serial number | die Seriennummer | |
| report (USB: feature report, output report, settings report, names report, status report) | der Report | „Feature-Report“, „Einstellungs-Report“, „Namens-Report“, „Statusreport“: a technical term of USB, kept |
| report (text report of `coldplatectl probe` or the device collector) | der Bericht | |
| strips (LED) | die Streifen | „LED-Streifen“ where it would be unclear |
| brightness | die Helligkeit | |
| flow alarm, coolant alarm, fan alarm; go off | der Durchflussalarm, der Kühlmittelalarm, der Lüfteralarm; ausgelöst werden | „Alarmgrenzwert des Durchflusses“, „Alarmgrenzwert des Kühlmittels“ |

## Data

| English | German | When |
|---|---|---|
| value | der Wert | |

## The window

| English | German | When |
|---|---|---|
| window | das Fenster | |
| page; overview page | die Seite; die Übersichtsseite | „Seite {0}“ |
| desktop (the desktop environment that takes hotkeys and shows icons) | die Arbeitsumgebung | „Die Arbeitsumgebung hat die Tastenkürzel übernommen.“ |
| design (the window light or dark); Follow the system (context design), Light, Dark; what the desktop prefers | das Design; Dem System folgen, Hell, Dunkel; was die Arbeitsumgebung bevorzugt | „bevorzugt die Arbeitsumgebung keines, gilt das helle Design“ |
| settings | die Einstellungen | |
| account; e-mail account; MQTT account | das Konto; das E-Mail-Konto; das MQTT-Konto | page „Konten“ |
| sender address, subject, user name, password, server, port | Absenderadresse, Betreff, Benutzername, Passwort, Server, Port | |
| this computer | dieser Computer | never „PC“ or „Rechner“ |
| processor, graphics cards, drives, network, mainboard | Prozessor, Grafikkarten, Laufwerke, Netzwerk, Mainboard | |
| units; language; help | Einheiten; Sprache; Hilfe | |
| colour, finish (of the icon): copper, black, white | die Farbe, die Ausführung: Kupfer, Schwarz, Weiß | |
| file; picture; folder | die Datei; das Bild; der Ordner | |

## Verbs on buttons

A button is the infinitive with its object in front of it: „Profil
hinzufügen“, „Diese Regel entfernen“.

| English | German | When |
|---|---|---|
| add | hinzufügen | „Hinzufügen“, „Bedingung hinzufügen“ |
| make (a new thing), Press + to make one | anlegen | „Drücken Sie +, um eine anzulegen.“ |
| remove | entfernen | takes something out of a list, a row, a colour, a condition |
| save | speichern | |
| keep (“Keep It”, keep the value) | beibehalten | „Beibehalten“ |
| choose, pick | wählen | „Wert wählen“, „Datei wählen…“ |
| change… | ändern… | |
| set up… | einrichten… | |
| close; done | schließen; fertig | |
| show; hide | anzeigen; ausblenden | |
| start, stop | starten, beenden | |
| test | testen | „Test: {0}“ stays „Test: {0}“ |
| put back (a profile) | zurückschreiben | „Profil {0} zurückschreiben“; „zurückholen“ stays for settings and LED controllers |

## Further terms

Decided while translating; they hold like the tables above.

| English | German | When |
|---|---|---|
| sleep (the computer suspended or hibernating) | der Energiesparzustand | „Bereitschaft“ and „Ruhezustand“ name the two kinds |
| copy, paste; Copy Page | kopieren, einfügen; Seite kopieren | |
| reach (a folder, of the Flatpak) | auf … zugreifen | „Dieses Flatpak darf nicht (mehr) auf {0} zugreifen“ |
| … Anyway (button after a question that named a risk) | Trotzdem … | „Trotzdem ändern“, „Trotzdem wechseln“, „Trotzdem vergessen“, „Trotzdem importieren“ |
| keep a copy; as found; kept in {0}, unchanged | eine Kopie aufbewahren; vorgefunden; liegen unverändert in {0} | „Die bisherigen Einstellungen liegen in {0}“ for „the settings as they were are kept in {0}“ |
| read back differently; differ (bytes) | beim Zurücklesen abweichen; abweichen | „{n} Bytes weichen beim Zurücklesen ab“; „other bytes“ there is „weitere Bytes“ |
| left out (values or reports skipped); left out (on import) | ausgelassen; weggelassen | both as the catalogue already has them |
| reading | der Messwert | „Coldplate hat vom OCTO noch keine Messwerte“ |
| recording, record (coldplatectl record); node (hidraw); fan program | die Aufzeichnung, aufzeichnen; der Knoten; das Lüfterprogramm |  |
| is plugged in, is connected (a device, in coldplatectl and reasons); connected to an aquaero by aquabus | ist angeschlossen; hängt per aquabus an einem aquaero | the window's „No OCTO is connected.“ stays „Es ist kein OCTO verbunden.“ |
| the Windows software | die Windows-Software | never named otherwise |
| Nothing was sent. / Nothing written.; repeat with --force; add --option | Nichts wurde gesendet. / Nichts geschrieben.; wiederholen Sie den Befehl mit --force; fügen Sie --option hinzu | coldplatectl |
| OCTO, QUADRO, D5 NEXT, LEAKSHIELD, aquaero (gender) | das OCTO, der QUADRO, die D5 NEXT, der LEAKSHIELD, der aquaero | a device name in a place ({0}) takes no article: „{0} meldet …“, „der Statusreport von {0}“ |
| device collector | der Gerätesammler | also the standalone one |
