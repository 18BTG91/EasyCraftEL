# EasyCraftEL – sammanfattning

EasyCraftEL är ett elritningsprogram för Windows, skrivet i Rust med egui. Det är
byggt som en kopia av EasyEL Demo från PK Data. Menyer, verktygsfält, ikoner,
symbolbibliotek, ritramar och exempelritningar kommer från EasyEL, och programmet
läser och skriver EasyEL:s egna FCW-ritningar. EasyCraftEL är inte en produkt från
PK Data.

Programmet är fristående. Allt det behöver är inbyggt i exe-filen, så EasyEL
behöver inte vara installerat.

## Ladda ner

Installationsfilen finns under **Releases**:
`EasyCraftEL-0.1.0-setup.exe`. Installationen

- kräver inte administratörsrättigheter, men kan också göras för alla användare,
- skapar en genväg i Start-menyn, och på skrivbordet om du vill,
- lägger till EasyCraftEL under "Öppna med" för .fcw, .dwg och .dxf utan att byta
  standardprogram,
- kan avinstalleras som vanligt via Windows.

Installationsfilen är inte digitalt signerad. Windows SmartScreen kan därför varna
första gången. Klicka på "Mer information" och sedan "Kör ändå".

## Vad programmet kan

- **Startsida** med EasyEL:s exempelritningar: installation, kretsschema, larm,
  enlinjeschema, planritning och utrymningsplan.
- **EasyEL:s gränssnitt**: menyerna och verktygsfälten läses från EasyEL:s
  menyfiler. Kommandon kan skrivas på kommandoraden (`L`, `CIR`, `ZEXT` …), och
  Enter upprepar det senaste.
- **Installationsritning**: väggar, dörrar och fönster. Uttag, brytare och
  armaturer låser mot väggen med ett litet avstånd så att ledningen snäpper rätt.
  Dessutom ledningar, stamledningar, kanalisation, ledningsmarkering och
  symbolförklaring.
- **Scheman**: kretsschema, enlinjeschema, styr- och PLC-symboler, kontakter
  med korsreferenser, plintar och listor.
- **Symbolbibliotek** med EasyEL:s symboler, valda i fönstret *Grafiskt val*, och
  egna symboler.
- **Redigering**: flytta, kopiera, spegla, rotera, skala, trimma, bryt, gruppera,
  lager, måttsättning, text, sök och ersätt, räkning och materiallista.
- **Filer**:
  - öppnar och sparar EasyEL:s FCW, med blad, färger, ritningsdata och ramar,
  - läser DWG direkt med en egen läsare (R14 till 2018),
  - läser och skriver DXF,
  - importerar bilder,
  - skriver ut och skapar PDF.
- **Utseende** som i EasyEL: vit bakgrund för installationsritningar och svart för
  scheman, och EasyEL:s 256 färger. På vitt papper ritas grönt som svart.

Alla funktioner beskrivs utförligt i [README.md](README.md).

## Bygga från källkoden

Du behöver Rust (stable). Rust-filerna ligger i `src/bin`, och EasyEL:s
menyer, symboler, ikoner och ritramar i `assets`.

```powershell
cargo run --release --bin ritstudio
```

Installationsfilen byggs med `powershell -File installer\bygg.ps1`. Det kräver
Inno Setup 6 (`winget install JRSoftware.InnoSetup`). Skriptet hämtar hjälpfilen
och övningstipsen från en mapp `EasyEL Demo` i projektmappen. Den mappen finns
inte på GitHub.

Testerna körs med `cargo test --bin ritstudio`. Några av dem jämför med EasyEL
Demo och kräver att mappen finns.
