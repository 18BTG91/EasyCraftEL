# EasyCraftEL

Kort översikt och nedladdning: [SAMMANFATTNING.md](SAMMANFATTNING.md).

Ett fristående elritningsprogram för Windows, skrivet i Rust. Rita väggar
och ledningar med två klick. Placera taklampor, uttag och brytare på rutnätet.
Escape avbryter en påbörjad linje. Ritningar sparas och öppnas som JSON.
Programmet kan köras direkt från `target/debug/ritstudio.exe` efter bygget.
Menydatan bäddas in i exe-filen. Ingen EasyEL-installation behövs för att
köra EasyCraftEL. EasyEL:s FCW-ritningar och symboler kan läsas delvis.
**Arkiv → Exportera FCW (EasyEL)** sparar linjer, väggar, ledningar, linjekedjor,
cirklar, symbolgeometri, texter, symbolernas texter (benämningar,
anslutningsnummer, måttal), fyllda ytor, bilder och klickbara knappar (som
Avsluta) i sina färger som en FCW-fil som öppnas i EasyEL. EasyEL:s egen
ritningsdata (fälttabellen med symboltyper, nästa benämning och ritningshuvudets
fält) läses in, visas under **Anteckningar**, sparas i ritningen och skrivs
tillbaka oförändrad vid export. Bladen följer med åt båda hållen: i
EasyEL är ett blad (`S:` i statusraden) en grupp med namn som `01 Stomme` som
håller bladets objekt, och ritningen öppnas på det blad som var aktivt när den
sparades. Ramen ligger utanför bladen på lagret RAM. Färgerna är EasyEL:s 256
FastCAD-färger, uppmätta på skärmen i EasyEL, så väggar, ram och inredning
behåller sina färger. Bakgrunden följer också med: EasyEL:s
installationsritningar är vita och schemana svarta, och exporten använder
bakgrunden du valt under Inställningar. Den exporterade ritningen öppnas med hela
ritningen i bild.

Gränssnittet följer EasyEL: menyerna och verktygsfälten läses från EasyEL:s
menyfil, och ikonerna kommer från EasyEL. Kommandon kan skrivas på
kommandoraden (`L`, `CIR`, `ZEXT` …), och Enter upprepar det senaste.
Ikonerna för symbolgrupper öppnar fönstret **Grafiskt val**. Där väljer du en
flik och klickar på en symbol. Symbolen placeras sedan med ett klick i
ritningen. En symbolvariant ritas som symbolens grundgeometri plus variantens
egna linjer, i rätt storlek runt insättningspunkten. Fyllda symboler ritas
ifyllda.

På en planritning med väggar låses symbolerna som i EasyEL. Symboler som utgår
från sin insättningspunkt (uttag, strömbrytare, väggmonterade lamputtag) fäster
mot närmaste väggsida och vrids ut i rummet. Centrerade symboler (lampor) fäster
mot rummets mitt. Över en dörr- eller fönsteröppning centreras väggsymbolen i
öppningen. Ett lamputtag blir automatiskt väggmonterat (filens väggvariant) när
du närmar dig en vägg. **Insert** slår av och på låsningen. Pil upp/ned vrider symbolen
45° motsols/medsols. På planritning: håll **Shift** och för musen runt symbolen för att vrida den i
steg om 15°, eller fritt med Ctrl+Shift. Skriv ett mått och tryck Enter så fäster nästa
väggsymbol på det avståndet från närmaste hörn. Ett variantnummer byter fortfarande
variant. I kretsschema (inga väggar) släpper Shift låsningen mot linjer och
symboler, som i EasyEL. Hur långt från väggen symbolerna fäster ställs in under
Ritningsinställningar (Avstånd från vägg); som standard 50 mm ut från väggytan, så att
ledningen fäster i symbolen och inte i väggens linje. På vit bakgrund ritas ledningar,
symboler och texten vid muspekaren svarta, som i EasyEL.

Ritningen är uppdelad i **blad** per våning, till exempel `01 Stomme` eller
`01 Belysning`. Det aktiva bladet visas i statusraden och överst i ritytan.
Objekt på våningens andra blad visas dämpade och kan inte markeras. F6 öppnar
Bladhantering, PageUp/PageDown byter blad och Ctrl+PageUp/PageDown byter
våning. Bladen och vilka symbollager som hör till dem läses från
`assets/lager/Standard.lyr`. Väljer du en symbol som hör hemma på ett annat
blad frågar programmet om du vill byta aktivt blad, som EasyEL gör.

Menyraden har samma menyer som EasyEL, även **Egna** och **Övn**.
- **Menyer** byter menyuppsättning, till exempel Vertikalt kretsschema, Larm eller
  Tillfällig el. Menyfilerna ligger i `assets/menyer`.
- **Egna** listar FCW-symbolerna i mappen du väljer under
  Inställning → Mapp för egna symboler. Valet sparas i
  `%APPDATA%\EasyCraftEL\egna.txt`. **Skapa (spara) ny symbol** gör det markerade till en egen
  symbol: ange namn och undermeny (eller skapa en ny) och klicka sedan på
  handtaget, alltså punkten du håller i när symbolen placeras. Symbolen sparas
  som `Namn.json` i mappen och syns direkt i Egna. Tecknen - * : / \ och . i namnet
  blir _. Kryssa i **Symbolen är en logotyp** för att spara en logotyp, eller
  använd **Importera bild som logo** för att göra en bild till logotyp. En logotyp ur
  Egna sätts in i en ruta: välj placering i sidled och höjdled och hur stor del av
  rutan den får ta (%). Klicka sedan i en ruta på ritramen (rutan som linjerna runt
  klickpunkten bildar) eller ange ett fönster. Logotypen hamnar på bladet Logotyp,
  och en gammal logotyp i samma ruta tas bort.
- **Övn** öppnar EasyEL:s övningar med ritram, instruktioner och
  inbäddade bilder att rita av. Knapparna i övningarna fungerar: Nästa >>
  öppnar nästa övning och Video öppnar PK Datas film i webbläsaren. Tips-sidorna
  öppnas från en installerad EasyEL om den finns.

**Ritramar:** Sätt in ritram (INSTNYRAM) visar EasyEL:s ramar; ramar med
ORIGO-markering får standardhuvudet i hörnet. Lägg till en ny ritram
(RAMLAGGTILL) lägger den bredvid och Ta bort ritram (RAMERASE) tar bort dem.
Ramen ligger på ett eget blad som syns på hela våningen men inte markeras av
misstag. Läs in lager (INSTBLADUPD/INSTBLADUPDM) byter lagertabell och därmed blad.

Text ritningshuvud (RITHVD) fyller i UPPDRAG NR, RITAD AV, DATUM, SKALA, NUMMER
med flera i ramens huvud. Maskera område (RAMHIDEBOX) döljer det som ligger
under, även i PDF:en.

**Högerklick på verktygsknappar** öppnar EasyEL:s snabbmenyer (`.cmn`), till
exempel Trimma/Bryt eller linjevarianterna. Linjestilarna heldragen, streckad och
punktstreckad följer med linjen, och pil och dubbelpil (PATHA, PATHDA) ritas med
pilspetsar. Streckning visas både på skärmen och i PDF-utskriften.

**Ritkommandon:**
- **PLås:** Ändpunkt, Mittpunkt, Centrum, Korspunkt och Närmaste punkt låser
  nästa punkt du klickar.
- **Rotera (ROT):** välj punkt att rotera kring och rotera med musen. Klicka en sista gång för att släppa. Skift roterar i steg om 15°, och du kan också skriva vinkeln på kommandoraden.
- **Ändra:** Rotera, Skala, Spegla, Kopiera i spegla X- och Y-led samt Klipp ut,
  Kopiera och Klistra in gäller allt som är markerat. Kopiera och Klipp ut lägger
  också det markerade som bild på Windows urklipp (svart på vitt, högst 2000 punkter),
  så att det kan klistras in i till exempel Word eller ett mejl.
- **Markera flera:** Skift- eller Ctrl-klick lägger till och tar bort objekt,
  ett fönster dras upp på tom yta och Ctrl+A markerar allt på bladet. Drar du
  i ett markerat objekt flyttas hela gruppen.
- **Båge (ARCB):** startpunkt, en punkt på bågen och slutpunkt.
- **Måttsättning (DIMH, DIMV, DIMP):** två punkter och sedan måttlinjens läge.
  Måttet blir vågrätt, lodrätt eller parallellt med punkterna. Vinkel (DIMA):
  spetsen och en punkt på vardera benet. Radie (DIMR) och diameter (DIMD):
  klicka på cirkeln och sedan åt vilket håll måttet ska gå.
- **Mät area (AREA):** klicka i hörnen och högerklicka; statusraden visar area
  i m² och omkrets.
- **Gruppera, Ogruppera och Explodera:** Gruppera gör de markerade objekten till
  ett objekt. Explodera och Ogruppera delar upp symboler och grupper i linjer,
  cirklar och texter.
- **Kopiera spegla valfri riktning (MIRCPY):** markera, välj kommandot och ange
  två punkter på speglingslinjen.
- **Radera del av symbol (ERASESYM):** klicka på en linje eller text i en symbol.
- **Kopiera matris (INSTCOPY):** antal rader och kolumner med avstånd.
- **Numerisk ändra (EDIT):** skriv in koordinater för det markerade objektet.
- **Revidering:** Revideringsmoln (RMOLN) ritas runt ett fönster och
  revideringspilen (RPIL) får revisionsbokstaven. Nytt (RNEW) går till nästa
  bokstav och Radera moln och pilar (RMOLNERASE) tar bort dem.
- **Ändra egenskaper (EGENSKAPER):** byt blad och linjetyp för det markerade och
  text för en markerad text.
- **Symbolförklaring (INSTFORKLARING):** klicka där förklaringen ska börja; varje
  sorts symbol på våningen ritas en gång med sitt namn.
- **Importera bild (IMPORTBMP, INFOGABMP):** PNG, JPEG eller BMP placeras med
  övre vänstra hörnet och bredden. Bilden sparas i ritningen.
- **Väggar:** Yttervägg (RUM) ger fyra väggar mellan två hörn, Trappa (TRAPPA)
  ritar steg var 250:e mm, Fixa hörn (HORN) drar två väggar till sitt hörn och
  Visa skuggade väggar (VAGGSKUGGA) ritar väggarna som grå band. Dörrar och
  fönster (DORR) visar EasyEL:s dörr-, fönster- och öppningssymboler.
- **Esc** avbryter det som är påbörjat; ett Esc till avslutar kommandot.
- **Aktivt snäpp (ISNAP)** låter punktlåset gälla tills du trycker Esc.
- **Skala om symboler (INSTRESCALE)** skalar varje symbol kring sin egen
  insättningspunkt. **Markera väggar/dörrar (INSTFLYTTA)** frågar vilket blad
  objekten ska flyttas till och hur de väljs: Med exempel (ett klick tar alla objekt
  med samma lager och färg) eller Välj objekt. Ctrl+klick avmarkerar och höger
  musknapp flyttar de gråmarkerade objekten.
- **Ledningsmarkering (INSTLMARK):** klicka på ledningen och skriv märkningen.
- **Stamledning (STAMLEDNING) och Ändra stamledning (INSTSTAM):** stamledning ritas som ledning men med tjockare linje. Tab växlar mellan ledning och stamledning medan du ritar. INSTSTAM: klicka på en ledning för att byta mellan ledning och stamledning. PDF-utskriften visar stamledningar tjockare och streckade linjer streckade.
- **Kanalisation (INSTKANAL):** ange bredd och avstånd från vägg. Klicka där kanalen börjar och vid varje sväng, högerklicka för att avsluta. Kanalen ritas med dubbla linjer och lägger sig på angivet avstånd från en vägg i närheten och fäster mot redan ritad kanalisation (i änden eller vid en stegpinne). Insert slår av låsningen.
- **Markering område (OMRADE):** klicka i hörnen och högerklicka. Området fylls genomskinligt på skärmen och ljusgrått i PDF.
- **Radera i skannad bild (ERASEBMP):** döljer en rektangel i bilden med en täckande ruta (bildfilen ändras inte).
- **Fyll i text (TLIST):** klicka på texter en i taget och ändra dem.
- **Inställningar:** Ritningsinställningar (NEWOPT), Inställningar EasyEL, Verktyg och Urklipp (ELOPTIONS, TOOLS, CLIPOPT), Färginställning PDF (PDFOUTOPT) och DWG/DXF-inställningar (ACADOPT) öppnar samma fönster på olika flikar: svart eller vit bakgrund, höjd på nya texter, automatisk säkerhetskopia var N:e minut, PDF i svart eller färg med valfri linjebredd, DXF i mm eller m, varje blad på ett eget lager, färgerna kvar eller allt svart och varje sida i en egen fil (Ritning001.dxf, Ritning002.dxf …). Inställningarna sparas i %APPDATA%\EasyCraftEL\settings.json.
- **Ändra kopplingspunkt (INSTBYTKOPPL, KL):** välj typ (punkt, kopplingsdosa eller ingen), dra sedan en ruta runt punkterna. Tab byter typ, högerklick avslutar.
- **Ändra färg på allt (ELNEWCOLOR):** ger alla objekt på aktivt blad en egen färg, eller tillbaka till ritningsfärgen. Färgen syns i PDF när PDF är inställd på färg.
- **Växla mellan ritramar (RAMVAXLA):** zoomar till nästa ritram från vänster till höger.
- **Designmode (DM):** visar symbolernas namn i ritningen. DM igen stänger av.
- **Övningsmeny (OVNING):** öppnar övningarna som en snabbmeny.
- **Förklaring text med ring (TBALLINSTFORKLARING):** text med ring, följd av en förklarande text till höger.
- **Skannad bild:** Ange skala (SCALEBMP) mäter två punkter på bilden och skalar
  den till det verkliga avståndet.
- **Skriv ut (ELPRINT, Ctrl+P):** dialogen har Skriv ut i (Svartvitt eller Färg/gråskala), Sidintervall (Alla, Aktuell sida eller Sidor som `1-3,5-12`), Kabelnummer och X-nummer (Normalt, Visa inte eller Översätt med en Tabell `kabelnummer=X-nummer`; utan tabellrad används plintens eget X-nummer) Dela upp på flera papper (tiling, till exempel 2 × 2 med 5 % överlapp, för stora byggnader) och Använd linjetjocklek med en tjocklek i mm per färg som finns i ritningen (0.0 mm är tunnast möjligt). Skriv ut gör en PDF med de valda bladen och öppnar den i PDF-läsaren, där den skrivs ut liggande.
- **Trimma (TRIMX):** klicka på den bit av en linje eller ledning som ska bort.
  Biten tas bort fram till närmaste korsningar.
- **Trimma (TRIM):** klicka på den ände som ska vara kvar och sedan den nya
  ändpunkten. Högerklick kortar linjen till där du först klickade.
- **Trimma till skärning (TRIMINT):** klicka på två linjer. Båda kortas eller
  förlängs till punkten där de möts.
- **Trimma till objekt (TRIMTO):** klicka på en gränslinje och sedan på de linjer
  som ska kortas eller förlängas till den. Högerklick avslutar.
- **Ellipser och bågar:** ELIPC ritar en cirkel sedd snett (vinkel mot skärmen),
  ELIPI tar centrum, lutning och två diametrar, ARCR en fast radie med start-
  och slutvinkel.
- **Måttsättning Linjär (DIML):** måttet blir horisontellt eller vertikalt
  beroende på var du placerar det. Mät avstånd visar också riktningen i grader.
- **Ändra egenskaper (CHANGE):** blad, linjetyp, egen färg och texthöjd för det
  markerade.
- **Bryt (BREAKX):** två punkter på en linje; biten mellan dem tas bort.
- **Tänj (ELSTRETCH):** dra ett fönster och ange baspunkt och ny punkt.
  Ändpunkter i fönstret flyttas och objekt helt i fönstret flyttas hela.

**Arkiv:** Backup (ELASAVE) sparar en daterad kopia i
`%APPDATA%\EasyCraftEL\backup`. Spara detalj (CPART) sparar det markerade som
en detaljfil. Infoga del (PART, PAR) tar en FCW-ritning eller en detaljfil,
frågar skala och rotation och sätter in den där du klickar. Del i matris (PARY)
lägger ut den i kolumner och rader, och del i cirkulär matris (CPARY) i en ring
runt ett centrum du klickar.

**Ny ritning:** guiden (ELNEWWIZARDINST) låter dig välja pappersstorlek,
ritramshuvud (Standard, Skiss, Medium, Larm eller inget) och bladuppsättning.
**Skala** (1:20 till 1:500, normalt 1:50) förstorar pappersramen och rithuvudet så att
de passar en planritning i millimeter, och SKALA i rithuvudet fylls i.
**Byt logo** byter ut EasyEL:s namn i logotyprutan mot 2–3 egna textrader eller
en färdig logotyp ur Egna.
**Skrivarmarginal** (normalt 10 mm) är hur mycket plats som lämnas runt ritningen på
papperet vid utskrift och PDF. Den går också att ändra under Färginställning PDF.
Guiderna för orienteringsritning (SBF) och utrymningsplan listar sina egna
ramar och läser in sina blad. DWG-kommandona öppnar DWG och DXF och sparar DXF,
som CAD-program läser.

**Importera DWG/DXF (DWGIN2, Öppna DWG-fil):** dialogen frågar vilken enhet
ritningen är ritad i (mm, cm, m, tum eller anpassa till ritytan) och om varje fil
ska få ett eget blad. Flera filer kan väljas samtidigt. Linjer, polylinjer (också
med bågar), bågar, cirklar, texter och flerradstexter läses in. Block och
måttsättningar exploderas. Varje DXF-lager hamnar på ett eget blad (lager 0 på
Importritning) och färgen kommer från objektet eller från dess lager. Kontrollera
skalan med Mät avstånd och flytta sedan väggarna till Stomme med Markera
väggar/dörrar. Vid export till DXF följer texterna nu med.

**Startsidan** visas som EasyEL:s Välkommen-sida: "Prova själv" med de sex
exempelritningarna som bilder (Installationsel, Kretsschema, Larm SR/OR,
Enlinjeschema, Planritning och Utrymningsplan) samt Ny ritning och Öppna ritning. Ett
exempel öppnas som i EasyEL: på sin egen bakgrund (vit för installationsritningar),
med hårkorset på och exemplets menyuppsättning (INSTA, VERTIK, LARM, ENLINJE eller
UTRYMNING). Ritningens Avsluta-knapp går tillbaka till startsidan. Bladnamnet står
över ritramen med bladen som visas under det inom parentes, t.ex. "01 Stomme
(01 Inredning)". Medan en symbol placeras på en planritning visar en ruta uppe till
höger SHIFT (rotera symbolen) och INS (slå av/på låsningen). En ritning kan också
öppnas direkt från kommandoraden: `ritstudio.exe ritning.fcw`.

Installationssymboler (uttag, brytare, armaturer …, de med ett symbollager i EasyEL)
får symbolfilens storlek i ritningens millimeter, som i EasyEL: ett uttag blir cirka
250 mm brett på en plan med 150 mm väggar. I en öppnad EasyEL-ritning låses de mot
väggarna på lagret "01 Väggar" (även när det bara är linjer), vända ut i rummet.

**DWG läses direkt**, utan något annat program, både med Öppna, Importera
DWG/DXF och Konvertera. Alla versioner från R13 till R2018 läses: R13, R14 och R2000
(AC1012–AC1015), R2004 (AC1018), R2007 (AC1021, AutoCAD 2007–2009), R2010, R2013 och
R2018 (AC1024, AC1027, AC1032). Lager med färger, block med attribut, linjer, cirklar,
bågar (även speglade), texter, flerradstexter, polylinjer och måttsättningar tas med.

**Anteckningar (ELNOTES)** är en lista: Ny skapar en anteckning, klick på en
anteckning visar den för ändring och Ta bort tar bort den. Anteckningarna sparas i ritningen tillsammans med revisionsbokstaven
och det aktiva bladet. Äldre sparade ritningar går fortfarande att öppna.

**Hjälp:** Om visar programinformation, Hjälp öppnar EasyEL:s hjälpfil om
EasyEL finns installerat och länkarna till PK Data öppnas i webbläsaren.

**Text och räkning:**
- **Räkna upp (TINC):** klicka på texter eller symboler; sista talet i texten
  ökar med ett. Högerklick räknar ned.
- **Text med rektangel / cirkel (TBALLINST):** korta texter får en ring och
  längre en rektangel. Märk symbol (INSTMARKSYM) sätter en text på symbolen som
  följer med när den flyttas.
- **Sök i filer (TFINDFILES):** skriv texten i Sök och välj en mapp; ritningarna
  som innehåller texten listas och öppnas med ett klick.
- **Sök (TFIND) och Sök och ersätt (TREPLACE):** Sök markerar alla träffar på
  bladet. Ersätt alla byter text i texter och symboltexter i hela ritningen och
  kan ångras.
- **Räkna, Räkna allt och Materiallista:** Räkna (COUNT) räknar det markerade,
  Räkna allt (COUNTA) våningen och Materiallista (INSTMCOUNT) hela ritningen (märkta symboler med sin märkning, till exempel Uttag (L1)),
  per symbol. Listan kan sparas som CSV för Excel.
- **Zooma:** Zooma fönster och Zooma senaste fungerar.
- **Skapa PDF:** Arkiv → Skapa PDF sparar alla blad i en PDF i samma mapp och med samma namn som ritningsfilen (en osparad ritning frågar efter namn). Fönstret visar hela sökvägen och har Öppna PDF, Öppna mapp och Byt namn.

**Rita (EasyCAD):** Linje, dubbellinje, vinkelrätt, tangent, polygon,
regelbunden polygon, Bezier, spline (öppen och sluten), cirklar (2 och 3
punkter, radie, diameter, tangent till 2 eller 3), ring, bågar (centrum, 3
punkter, kedjade), tårtbit, ellips, elliptisk båge och punkt. Högerklick
avslutar kommandon med valfritt antal punkter. Avrunda/klipp hörn, offset,
dela, infoga/ta bort nod, trimma till längd, ritordning, skala X/Y, skalade,
roterade och cirkulära kopior, koppla ihop linjer och pilspetsar.

**Punktlåsning:** Mitt emellan två punkter (MID2), Parallell till (PRL),
Vinkelrätt mot (PRP), Tangent (TAN), Referens (REF), Procent längs (%),
Vinkel (ANG/DEG), Bäring (BRNG), Behåll X/Y (SAMEX/SAMEY) och Samma egenskap
som (LIKE/KEEP). Högerklick avbryter.

**Rutnät och vy:** Rutnätssteg (STEG1–STEG1020, SGRID), Flytta rutnät
(AGRID), Rutnätsvinkel (GRIDANG), Rutnät på/av (EGRID), Zooma centrum (ZCEN),
Zooma bredd/höjd (ZWID/ZHGT), Zooma fönster med koordinater, Panorera (PAN)
och knapparna KEY_* (pilar panorerar, PgUp/PgDn zoomar, Home visar allt, End
senaste vy, Ins fri markör, Tab nästa blad).

**Lager:** lagren är våningens blad. Dölj/visa (HIDE/SHOW, FREEZE/THAW, även
för alla), Aktivt lager (SETLAYER), Lagerdialog (LAYERDLG) med synlighet och
aktivt blad, Ritram på/av (FRAMETOG) och Senaste blad (BACKBLAD).

**Stil och information:** Stil och färg (FSTYLE, LSTYLEDLG, COLOR, MCOLOR)
med linjetyp, fyllning (fyllda cirklar och slutna linjer), ritfärg och
markeringsfärg; statusradens FS/LS öppnar samma fönster. Måttsättning
(DSTYLES/ASTYLE) med pilar, måttlinjer, text och skala. Välj med (SELBY): allt, samma typ,
färg, linjetyp eller symbol, eller vänd markeringen. Lista (LIST), Identifiera
punkt (ID), Längd (LENGTH), Avstånd (DISTANCE) och Kalkylator (CALC). Gör om
allt (REDOA). Skript kan köras stegvis (STEP/NOSTEP). **Egna snabbtangenter:** raden `gl;O;offset1` i ett
skript gör att O följt av mellanslag eller Enter kör offset1. Skriptet `Ecw32.scr`
läses in automatiskt vid start, antingen bredvid programmet eller i
`%APPDATA%\EasyCraftEL`.

**Schema:** Textregler med benämning automatiskt, med förslag eller fråga per
bokstav (K, F, Q, S …), uppdatera korsreferenser, märkningsexport,
namntabell, artikelnummer, revisionssammanställning, texthöjd, döp om och
numrera om blad, Infoga/ta bort blad (före, efter, med index som 2A, 2B eller
2.1, 2.2 där bladen efter behåller sina nummer, ta bort och töm), kopiera blad från annan ritning, flytta ritram, blad till
ark, språkberoende texter, visa endast symboler, allmän apparat, ersätt
kontaktspegel, märk skåp, skåpmått 1:10, ändra fasföljd och Lägg till
hjälpkontakt (OVERVAKNING), som får kontaktorns benämning.

**Arkiv och övrigt:** mallar för ny ritning, skydda ritning, föregående/nästa
ritning i mappen, byt namn och ta bort fil, konvertera filer, skript och
makron, färgtabell, teckenkonvertering, text från fil, exportera texter,
importera DXF och PDF (linjerna i PDF:en blir ritlinjer), text till linjer och
3D-modell (OBJ). När en ritning sparas blir den förra versionen kvar som
ritning.bak. Arkiv-menyn visar menyns bokstav, till exempel Arkiv(I) för
installationsmenyn.

**Att ange koordinater:** medan ett ritkommando väntar på en punkt kan du skriva
`x,y` (från origo), `@dx,dy` (från senaste punkten) eller `<vinkel,sträcka`
(vinkeln moturs från X-axeln) på kommandoraden. Y går uppåt som i EasyEL. Använd
punkt som decimaltecken. Varje värde får vara ett uttryck, till exempel `@14,(4+3)/3`.
För väggar, dörrar och texthöjd är ett ensamt tal fortfarande en längd.

**Dra linjer:** Ctrl+Skift-klick på en korsande linje gör en båge över den, och
Ctrl-klick sätter en förbindningspunkt där linjen fortsätter.

**Väggar och installation:** Väggar med tjocklek (två ytor, hopfogade hörn,
TAB byter sida, HOME låser vinkeln, inskrivna längder), Yttervägg (fyrkantigt
rum, inner- eller yttermått), Fixa hörn, Dörrar och fönster (dörr, dubbeldörr,
fönster, garagedörr, öppning) som klipper upp väggen, Trappa (rak, med vilplan,
spiral och svängd), Kanalisation (kabelstege, kanal, fönsterbänk, plåtränna,
vårdrumspanel, låsning mot vägg), Rita ledning som fäster vid symboler, följer
väggar och går i räta vinklar (Ctrl når fler anslutningspunkter: uttagens sidor,
lampkryssets armar), Ledningsmarkering med kodlistan för ledningar
och kablar, Markering område (fylld, skrafferad eller bred linje, SBF
1021:2-färger), Täckningsområde (skrafferad sektor), Mät områdesyta, Lysrör
(typ, antal, längd, effekt, senast använda), Visa endast symboler (förstorade
symboler för OR-ritningar), skannad bild på bladet Skannad.

**Texter och mått:** Text (F7) skrivs först och placeras sedan: SHIFT roterar
i 15°-steg (CTRL+SHIFT fritt), CTRL skalar, ett inskrivet tal är texthöjden,
pilarna räknar upp och ned, HOME öppnar dialogen igen. Flera rader, Kopiera
från befintlig text och Egenskaper (höjd, vinkel). Roterade texter visas,
skrivs till PDF och FCW och läses från FCW. Redigera text (F9) visar närmaste
text eller symboltext med en linje, även tomma texter som ska fyllas i. Text
med rektangel/cirkel med vit bakgrund och minsta antal tecken. Ritningshuvud
där texter på Stomme gäller alla blad och texter på ett blad bara det bladet.
Materiallista i EasyEL:s textfönster (Använt material) som kan sparas som text
eller CSV, skrivas ut och kopieras. Måttsättning (DIML, DIMH, DIMV, DIMP …)
med EasyEL:s standardstil: snedstreck, pil eller punkt, avstånd till objektet,
förlängning, texthöjd, decimaler, prefix och suffix; måtten fortsätter från
förra punkten tills högerklick. Räkna upp värden: räkna upp, byt ut, prefix
eller suffix; sökvillkor med `*` och `?`; siffergrupp 1–3. Omfattningen är
enskilda texter (ett gummiband visar texten som ändras, CTRL gör det omvänt,
höger musknapp avslutar), valda objekt, aktuellt blad eller hela ritningen.
Den kan begränsas till eltexter, CAD-texter eller attribut, utan
kontaktnummer och med krav på bokstav först. Ersätt text har samma
omfattning plus matchning (hela, del av, början) och Strunta i stora/små. Sök
listar träffarna i hela ritningen med blad, kolumn och rad, och Visa går till
den valda texten. Fyll i text på en listmall öppnar EasyEL:s Texter-dialog
för den klickade raden (raden gulmarkeras), med ett fält per kolumn, K
(kopiera från raden ovan), Upp, Ner, Nästa, Infoga, Ta bort, Töm, Kopiera och
Klistra.

**Skåp och yttre förbindning:** Skåplayout (skåp, front,
monteringsplåt, kabelkanaler med indrag, allmänna plintar, extra kanaler,
skala; skåpet visas grått medan dialogen är uppe; Numerisk ändra på ett ritat
skåp öppnar dialogen igen), Normcentral (moduler som "3*13+2*18",
ungefärliga eller fasta yttermått med måttpilar, C-C för DIN-skenor, avstånd
från topp och sida, skala, dörr; placeras som en symbol), Rita kanal, Apparatboxar
(antal, första benämning, kombinera till en box). Rita plint i fyra
TAB-växlade former med valfritt antal ledare och X-nummer, kabelnummer och
beskrivning, Plinttext (nästa ruta efter varje text), Sy plint i nivåer och
Skärm. Rita skena (enlinje).

**Flytta, kopiera och objektmenyn:** Flytta (MOVE) och Kopiera (COPY,
ELCOPY) tar de valda objekten i en punkt; de följer sedan markören och läggs
ned med ett klick, även på ett annat blad (PgUp/PgDn). Höger musknapp eller
Esc avbryter. Höger musknapp på ett objekt när inget kommando körs öppnar
objektmenyn: Radera symbolen, Infoga symbolen på nytt, Flytta, Kopiera (bara
frågan om var objektet ska ligga), Radera linjen eller texten i symbolen,
Länka dokument (en fil som sedan öppnas med Öppna länkat dokument, eller tas bort
med Ta bort länk) och Egenskaper. Lista visar det länkade dokumentet.

**Ritningsguide och CAD:** Ny ritning med guide (installation, SBF,
utrymningsplan), Trimma (korsningar, till punkt, skärning, gräns), bågar och
ellipser på EasyCAD:s alla sätt, Pennbredd och fyllning per objekt (linjebredden
följer med vid FCW-export och läses från EasyEL:s FCW-filer), Detaljer
(PART, PARY, CPARY).

**Benämning ventil (pneumatik):** skriv benämningen på komponenten i
kretsschemat, så hämtas dess texter (benämning, beskrivning och övriga texter, men
inte referenser och anslutningsnummer). Godkänn eller ändra texterna och placera dem.
Tab eller kryssrutan Bistabil ger dubbla textrader för en bistabil ventil.

**Kontakter och korsreferenser:** En kontakt som får sin spoles benämning
numreras med nästa lediga kontakt: slutande x3–x4, brytande x1–x2 och den
slutande sidan av en växlande x1–x4. Om spolen har en kontaktspegel föreslås
bara kontakter som finns i den. Insert visar de använda kontakterna, och Visa
lediga kontakter (KUNUSED) visar dem per benämning. Dubbla kontakter och
kontakter som saknas i spegeln ger varningar, även i Uppdatera alla
korsreferenser. Ersätt kontaktspegel öppnar Skapa kontaktorspegel
(Snabbval: huvudkontakter och grupperna 1x–8x; Allmän: fria nummer per rad).
Därefter klickar du på de kontaktorer vars spegel ska bytas, och höger
musknapp avslutar. Matningslinjer och inkommande matningar (0L1) får
referenser till föregående och nästa blad i kedjan. Korsreferens linje
refererar till alla blad med samma benämning. Referenserna kan visa blad,
blad och kolumn, blad och rad eller alla tre (Textregler). Kolumn och rad
läses från ritramens egna markeringar (1–9 och A–E, A–K och 1–9 …); en ram
utan markeringar delas i kolumnerna 0–9 och raderna A–F. Text ritningshuvud
i kretsschema har UTGÅVA, RITN.NR, DATUM, KONST., GRANSKAD och NÄSTA BLAD med
Alla, Aktuellt eller Grupp per fält, samt Texter på andra blad: texterna per
bladintervall och Lägg till för sidor som "1,3,5-12" eller "10-", även som
en uppräknad serie. Ledningsmarkering i kretsschema är Data om ledning
(ledningsarea, färg, kabelnummer, antal ledare i kabel, typ och anmärkning,
över valfritt antal ledare). Infoga allmän apparat har anslutningar på
fyra sidor, fem anslutningstyper, textvinkel, benämning med placering,
beskrivande texter, numrering, fysisk apparat (inre/yttre), kontaktspegel,
mellanrum och förhandsvisning, samt Komplettera med en anslutning.

Gissat utseende där EasyEL:s hjälp saknar bild: fönsterbänk, plåtränna och
vårdrumspanel, svängd och spiraltrappa, lysrörets tak-, vägg- och infällda
form, plintformerna 1–3 samt skärmen. Gissat är också numreringen av
fördröjda kontakter (tillslag x7–x8, frånslag x5–x6), kolumn/rad-indelningen
av ritramen och att anslutningsnumren står vågrätt i alla textvinklar.

Alla kommandon i EasyEL:s menyer, verktygsfält och ikonmenyer känns igen. Ett
test går igenom varje menyrad och varje ruta i ikonmenyerna och rapporterar de
som saknas; i dag är det inga. Inläsning av enlinjeschema från Excel kräver
FastEL även i original-EasyEL och ger bara ett meddelande.

Ikoner, menyer, symboler, ikonmenyer, snabbmenyer och ritramar i `assets/` kommer från EasyEL (PK Data).
De används med tillstånd och ska inte spridas vidare utan det tillståndet.

## Starta

Installera en aktuell stabil Rust-toolchain och kör:

```powershell
cargo run
```

Den tidigare webbprototypen kan startas med `cargo run --bin easycraftel`.

## Installationsfil för Windows

```powershell
powershell -File installer\bygg.ps1
```

ger `installer\ut\EasyCraftEL-<version>-setup.exe` (Inno Setup 6 behövs:
`winget install JRSoftware.InnoSetup`). Installationen läggs per användare utan
administratör (eller för alla), med genväg i Start-menyn, valfri skrivbordsgenväg,
EasyCraftEL i "Öppna med" för .fcw/.dwg/.dxf och avinstallation.

Installationen är fristående: EasyEL Demos menyer, symboler, ritramar, lagerfil,
ikoner och exempelritningar är inbyggda i programmet, och hjälpen (FastELH.chm) och
övningstipsen följer med som filer bredvid EasyCraftEL.exe. Mottagaren behöver inte
ha EasyEL installerat.

Med `cargo build --no-default-features` byggs i stället en version utan PK Datas
filer, som läser dem från en installerad EasyEL (se `src/bin/easyel_files`).
