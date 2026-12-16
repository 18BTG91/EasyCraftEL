//! Translates EasyEL command strings (`|lstyle solid;PLINE;`, `~ZIN;2;`,
//! `ELINSERT;#Symbol\…;3;`, typed aliases such as `LL`) into EasyCraftEL actions.
use super::Tool;
use super::icon_menu::{self, Command};
use crate::geometry::SnapMode;
use crate::geometry::construct::Construct;

/// Makro: EasyCraftEL's macros are the commands typed or picked in menus.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MacroOp {
    Load,
    Edit,
    Save,
    Clear,
    List,
}

/// Punktlåsning that changes the next point a drawing command gets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PointModifier {
    /// MID2: midway between two picked points.
    Mid2,
    /// PRL: on a line from the last point parallel to a picked line.
    Parallel,
    /// PRP: the foot of the perpendicular from the last point to a line.
    Perpendicular,
    /// TAN: where a line from the last point touches a circle.
    Tangent,
    /// REF: the grid counted from a picked reference point.
    Reference,
    /// %: a given percentage along a line.
    Percent,
    /// ANG / DEG: in a given direction (degrees, counter-clockwise from east) from the last point.
    Angle,
    /// BRNG: in a given bearing (degrees clockwise from north) from the last point.
    Bearing,
    /// SAMEX / SAMEY: the X or Y of a picked point.
    SameX,
    SameY,
}

/// Lager: EasyCraftEL's layers are the sheets of a floor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LayerOp {
    /// LAYERDLG, LISTLYR: the layer list.
    Dialog,
    /// HIDE / FREEZE: hide the clicked object's sheet; HIDEA / FREEZEA: every other sheet.
    Hide { all: bool },
    /// SHOW / THAW: show a hidden sheet again; SHOWA / THAWA: all of them.
    Show { all: bool },
    /// SETLAYER: the clicked object's sheet becomes the active one.
    Set,
}

/// Which Ny ritning guide: installation, fire alarm (SBF) or evacuation plan.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NewWizardKind {
    Installation,
    Sbf,
    Evacuation,
}

/// The trim commands.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TrimMode {
    /// TRIMX: the clicked piece between crossings goes.
    #[default]
    Crossings,
    /// TRIM: pick the end to keep, then the new end point.
    ToPoint,
    /// TRIMINT: two lines trimmed or extended to where they meet.
    Intersection,
    /// TRIMTO: pick a boundary, then the lines to trim or extend to it.
    Boundary,
}

/// How Infoga del lays out its copies.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PartLayout {
    Single,
    Rows,
    Ring,
}

/// Rutnät (SGRID, AGRID, EGRID, GRIDANG).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GridOp {
    Step,
    Align,
    Toggle,
    Angle,
}

/// Information about the drawing (LIST, ID, LENGTH, CALC).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InfoOp {
    List,
    Id,
    Length,
    Calculator,
}

/// The page of the settings window a menu command opens.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum SettingsPage {
    /// Ritningsinställningar (NEWOPT).
    Drawing,
    /// Inställningar EasyEL (ELOPTIONS), Verktyg (TOOLS), Urklipp (CLIPOPT).
    General,
    /// Färginställning PDF (PDFOUTOPT).
    Pdf,
    /// DWG/DXF-inställningar (ACADOPT).
    Dxf,
}

#[derive(Debug, PartialEq)]
pub enum Action {
    ObjectSnap(crate::geometry::SnapMode),
    Rotate,
    Scale,
    MirrorCopyX,
    MirrorCopyY,
    Mirror,
    ClipCopy,
    ClipCut,
    Paste,
    ZoomWindow,
    ZoomLast,
    Pdf,
    Dimension(crate::geometry::DimKind),
    Find,
    Replace,
    MirrorAnyLine,
    /// ISNAP: the point lock stays on until Esc.
    KeepSnap,
    /// INSTRESCALE: every symbol scaled about its own insertion point.
    RescaleSymbols,
    /// Rita stamledning (STAMLEDNING): the wire tool drawing thick wires.
    TrunkWire,
    Settings(SettingsPage),
    /// Ändra kopplingspunkt (INSTBYTKOPPL): without a kind, asks for one.
    JunctionSwap(Option<String>),
    /// Ändra färg på allt (ELNEWCOLOR).
    NewColor,
    /// Designmode (DM) on or off.
    DesignMode,
    /// Växla mellan ritramar (RAMVAXLA).
    NextFrame,
    /// Övningsmeny (OVNING).
    ExerciseMenu,
    /// Förklaring text med ring (TBALLINSTFORKLARING).
    BallExplanation,
    /// Kanalisation (INSTKANAL): asks for width and wall distance, then draws.
    Channel,
    /// EasyCAD's Rita-menyn: what to draw and how many arrowheads (ARCAS: at the start).
    Construct {
        kind: Construct,
        arrows: u8,
        reverse: bool,
    },
    /// Avrunda (FIL/TFIL) or klipp (CHAM/TCHAM) hörn, with or without trimming.
    RoundCorner {
        chamfer: bool,
        trim: bool,
    },
    /// OFFSET1 (0), OFFSET (1), OFFSETCPY (2).
    Offset(u8),
    /// TRIML: asks for the length.
    TrimLength,
    /// FRONT (2), ABOVE (1), BELOW (-1), BACK (-2): drawing order of the selection.
    DrawOrder(i8),
    /// SCALEXY, SCLCPY, ROTCPY, CARY: asks for the numbers.
    ScaleXY,
    ScaledCopies,
    RotatedCopies,
    CircularArray,
    /// CONNECT: the selected lines and paths joined into one path.
    Connect,
    /// AHEAD: arrowheads on the selected paths.
    AddArrowheads,
    /// CHGCBB: the selection back to the drawing colour.
    ClearColor,
    /// MOVESHT (false) and COPYSHT / LAYERCPY (true): the selection to another sheet.
    ToSheet {
        copy: bool,
    },
    /// INKOPPLINGSLEDNINGOPT / STYRLINJEOPT: the colour (FastCAD number) of what is drawn next.
    DrawColor(u16),
    /// TEMPLATEM;#Ritramar\…\Liggande A4.FCT; – the frame a new drawing starts with.
    Template(String),
    /// TEMPLATE: choose that frame.
    ChooseTemplate,
    /// FLIP: undoes the last change, or redoes it after an undo.
    Flip,
    /// BKGND: white or black drawing area.
    Background,
    /// EXTENTS: how large the drawing is.
    Extents,
    /// SVNAME: remember the view (ZNAME returns to it).
    SaveView,
    /// OTHERMENUS / MENU: the other menu sets.
    OtherMenus,
    /// PROTECT: the drawing file read-only, or writable again.
    Protect,
    /// OPENBP (-1), OPENBC (0), OPENBN (1): the drawing before, this one again, or the next in its folder.
    Neighbour(i8),
    /// RESTORE: open a backup.
    Restore,
    /// DISCARD: back to the saved drawing.
    Discard,
    /// RENAME / DELETE: a drawing file.
    RenameFile,
    DeleteFile,
    /// CONVF: every FCW and DXF file in a folder saved as an EasyCraftEL drawing.
    ConvertFiles,
    /// SCRIPT: commands from a text file, one per line.
    Script,
    /// LOADMAC, EDITMAC, SAVEMAC, CLEARM, LISTVARS / SAVEVARS.
    Macro(MacroOp),
    /// LOADCMAP (0), SAVECMAP (1), DWGCMAP (2): the colour settings.
    ColorMap(u8),
    /// WINTODOS (true) / DOSTOWIN (false): the selected texts between the DOS and Windows character sets.
    Charset { to_dos: bool },
    /// TFILE: a text file placed as text.
    TextFromFile,
    /// TEXPORT: every text in the drawing to a text file.
    ExportTexts,
    /// DWGIN2: a DXF drawing added to this one.
    ImportDxf,
    /// ZNAME: the view saved with SVNAME.
    ZoomNamed,
    /// TEXTREGLER / ELBET: how symbols are named; LOADBETM: back to the standard rules.
    TextRules,
    ResetTextRules,
    /// ELUPDREFALL: the cross references written again.
    UpdateReferences,
    /// LISTOR: names, symbols and pages to a file.
    ExportMarking,
    /// XNUMTBL: the terminal (X) names; KUNUSED: every name and where it is used.
    NameTable { prefix: Option<char> },
    /// NOLLINS: a part number placed as text.
    PartNumberText,
    /// RMOLNINFO: the revision clouds and arrows, page by page.
    RevisionSummary,
    /// CHTEXT: the height of the selected texts, or of all.
    TextHeight,
    /// ELRENAME: the page moved to another number; PAGEREORDER: pages numbered 1, 2, 3 …
    RenamePage,
    RenumberPages,
    /// ELBLADHAMTA: pages from another drawing.
    CopyPages,
    /// MOVERAM: the selected frame onto this page's frame sheet, copies elsewhere removed.
    MoveFrame,
    /// DWGPAGESTOSHEETS: each frame of a grid of pages onto a page of its own.
    PagesToSheets,
    /// LANGUAGE: switches the texts that have another language; LANGDEP gives one.
    Language,
    LanguageDependent,
    /// LARMOR: only the symbols shown (and shown again).
    SymbolsOnly,
    /// SETARIAL: every text in the drawing font.
    SetArial,
    /// SAKRINGAR, PLCMODUL, KNX: a menu of the symbol menus to choose from.
    Choices(&'static str),
    /// APPARAT (vertical connections) / APPARATH (horizontal): Allmän apparat.
    Apparatus { horizontal: bool },
    /// KSPEGEL / KSPEGELH: a contact mirror built from chosen contacts.
    ContactMirror { horizontal: bool },
    /// SKAPDIM / SKAPDIMB: a dimension of a cabinet layout drawn 1:10.
    CabinetDimension,
    /// FASFOLJD: the selected group moved to the next phase line.
    PhaseOrder,
    /// CHANGESC (Some colour asked) / CHANGESCBB (drawing colour): every symbol.
    SymbolColor { own: bool },
    /// DELSYM / RENSYM: every reference of a symbol removed or renamed.
    SymbolDefinitions { rename: bool },
    /// SKETCHUP: the walls as a 3D model.
    Model3d,
    /// TEXPLODE / TEXPLODEMP: texts turned into lines.
    TextToLines,
    /// PDFIN: a PDF's lines brought into the drawing.
    ImportPdf,
    /// INSTFLYTTA: Markera väggar/dörrar, objects moved to a sheet picked by example.
    SelectWalls,
    /// RITHVD: the title block's fields.
    TitleBlock,
    /// TFINDFILES: a text searched for in the drawings of a folder.
    FindInFiles,
    /// INSTDWGOUT: EasyCraftEL writes DXF, which CAD programs read like DWG.
    ExportDxf,
    /// ELASAVE: a dated copy in the backup folder.
    Backup,
    /// CPART: the selection saved as a detail file.
    SaveDetail,
    /// PAR: a saved detail inserted into the drawing.
    /// PART / PARY / CPARY: a drawing inserted as a part, once, in rows and columns or in a ring.
    InsertDetail(PartLayout),
    /// DORR: the doors and windows to choose from.
    DoorsAndWindows,
    /// VAGGSKUGGA: walls drawn thick and grey, or as lines.
    WallShading,
    /// IMPORTBMP / INFOGABMP: place a picture (PNG, JPEG or BMP).
    ImportPicture,
    /// Importera skannad bild (IMPORTBMP): a picture on the floor's Skannad sheet.
    ImportScan,
    /// EGENSKAPER: sheet, line style and text of the selection.
    Properties,
    /// INSTFORKLARING: a legend of the symbols used.
    Legend,
    /// ELNOTES: notes kept in the drawing.
    Notes,
    /// INSTNYRAM (replace the frame) and RAMLAGGTILL (add one beside it).
    FramePicker { add: bool },
    /// RAMERASE: removes the floor's frames.
    EraseFrames,
    /// INSTBLADUPDM;#Ritramar\IWizard\Lager\Standard.lyr; – sheets from a layer file.
    LoadLayers(String),
    /// INSTBLADUPD: pick the layer file.
    LoadLayersDialog,
    /// ELPRINT: print via a PDF opened in the PDF reader.
    Print,
    /// INSTCOPY: copy the selection in rows and columns.
    MatrixCopy,
    /// EDIT: change the selected object's coordinates by number.
    NumericEdit,
    /// PURGESYM: unused symbol definitions (EasyCraftEL keeps none).
    PurgeSymbols,
    /// RNEW: next revision letter.
    NewRevision,
    /// RMOLNERASE: removes revision clouds and arrows.
    EraseRevisions,
    /// CMENU;#ikoner\cmenu\trim.cmn; – a toolbar button's right-click menu.
    ContextMenu(String),
    /// LSTYLE solid/dash/center – the style of lines drawn next.
    LineStyle(String),
    /// PATHA (one arrowhead) and PATHDA (both ends).
    Arrow {
        both: bool,
    },
    Group,
    /// Ny ritning: EasyEL's guide (frame, title block, sheets) for each kind of drawing.
    NewWizard(NewWizardKind),
    /// Ledningsmarkering (INSTLMARK, LMARK): EasyEL's dialog, then the markings.
    WireMarkDialog,
    /// Trappa (TRAPPA): EasyEL's stair dialog.
    /// Skåplayout (SKAP; SKAPNORM with the usual sizes to pick from).
    CabinetLayout { standard: bool },
    /// Apparatboxar (APPARATBOXDLG): boxes for apparatus in a cabinet.
    BoxesDialog,
    /// YTTREPLINTMODE;n: which of Rita plint's four forms comes first.
    TerminalMode(usize),
    /// Rita skena (ESKENA;bredd): a busbar line this wide (mm).
    Busbar(f32),
    /// A command only the full FastEL has: say so.
    Notice(&'static str),
    /// Flytta (MOVE): the selection follows the pointer from a point taken hold of.
    Move,
    /// Räkna upp värden (TINC): the dialog, then texts are picked or changed at once.
    CountUp,
    /// Data om ledning (LMARK in kretsschema): area, colour, cable and note at the wires.
    WireData,
    /// Visa lediga kontakter (KUNUSED): each name's contacts in use and the next free.
    UnusedContacts,
    /// Lysrör (LYSROR): the fluorescent tube dialog, then where it goes.
    TubeDialog,
    /// Markering område (OMRADE): the Område dialog, then the corners.
    AreaDialog,
    StairDialog,
    /// TRIMX / TRIM / TRIMINT / TRIMTO.
    Trim(TrimMode),
    Explode,
    About,
    /// OPENURL;https://…; – exercise videos.
    OpenUrl(String),
    /// OPENDOC;#Symbol\…\tips.html; – exercise tips from an installed EasyEL.
    OpenDoc(String),
    Count,
    CountAll,
    MaterialList,
    Tool(Tool),
    ZoomAll,
    ZoomIn,
    ZoomOut,
    Undo,
    Redo,
    Erase,
    Copy,
    New,
    Open,
    Save,
    SaveAs,
    Crosshair,
    Snap(f32),
    SymbolSearch,
    Insert {
        file: String,
        variant: usize,
    },
    IconMenu(String),
    MenuSet(String),
    LoadDrawing(String),
    OwnSymbolFolder,
    /// EGNANY: Skapa (spara) ny symbol of what is selected.
    NewOwnSymbol,
    EditText,
    Exit,
    SheetManager,
    NextSheet,
    PreviousSheet,
    NextFloor,
    PreviousFloor,
    /// Punktlåsning for the next point.
    Point(PointModifier),
    /// LIKE / KEEP: the clicked object's colour and line style for what is drawn next.
    Like,
    /// KEY_*: a toolbar button that works as a key.
    Key(&'static str),
    /// BACKBLAD: the page shown before this one.
    BackSheet,
    /// INSBLAD: Infoga/ta bort blad.
    InsertPage,
    /// DSTYLES, ASTYLE: dimension and arrowhead style.
    DimensionStyle,
    /// SELBY: how objects are selected.
    SelectBy,
    Layer(LayerOp),
    Grid(GridOp),
    Info(InfoOp),
    /// ZCEN: the clicked point becomes the centre of the view.
    ZoomCentre,
    /// ZWID / ZHGT: the drawing's width or height fills the view.
    ZoomFit { width: bool },
    /// PAN, DYNPAN: move the view from one point to another.
    Pan,
    /// ZWIN with two corners given in the command.
    ZoomRect([f32; 4]),
    /// FSTYLE, FSTYLEDLG, LSTYLEDLG: line and fill style.
    StyleDialog,
    /// FILLSTYLE solid / hollow for new closed shapes.
    FillStyle(bool),
    /// COLOR, COLORDLG: the drawing colour; MCOLOR: the selection colour.
    ColorDialog { selection: bool },
    /// LWIDTHD, PTHICK: line width.
    LineWidth,
    /// FRAMETOG: the frame sheet shown or hidden.
    FrameToggle,
    /// ATCHMODE, ATCHT: automatic point snapping on or off.
    AttachToggle,
    /// STEP / NOSTEP: run scripts one command at a time.
    Step(bool),
    /// REDOA: redo everything undone.
    RedoAll,
    /// OVERVAKNING: Lägg till hjälpkontakt to a picked contactor.
    AuxiliaryContact,
}

/// Words that only set drawing styles or repaint; they need no action here.
const NEUTRAL: [&str; 4] = ["LSTYLE", "REDRAW", "FORGETNAME", "^D"];

fn construct(kind: Construct, arrows: u8) -> Action {
    Action::Construct { kind, arrows, reverse: false }
}

fn word_action(word: &str) -> Option<Action> {
    Some(match word {
        "PLINE" | "L" | "LINJE" => Action::Tool(Tool::Path),
        "LEDNING" | "LL" => Action::Tool(Tool::Wire),
        "VAGG" | "VÄGG" => Action::Tool(Tool::Wall),
        "BOX" => Action::Tool(Tool::Rectangle),
        "CIR" => Action::Tool(Tool::Circle),
        "TEX" | "TEXT" => Action::Tool(Tool::Text),
        "DIST" | "DISTX" => Action::Tool(Tool::Measure),
        "DIML" => Action::Dimension(crate::geometry::DimKind::Linear),
        "ELMOVE" | "M" | "MARKERA" => Action::Tool(Tool::Select),
        "ELERASE" | "E" => Action::Erase,
        "ELCOPY" | "K" => Action::Copy,
        "ZEXT" | "ZNAME" => Action::ZoomAll,
        "ZIN" => Action::ZoomIn,
        "ZOUT" => Action::ZoomOut,
        "UNDO" | "ÅNGRA" => Action::Undo,
        "REDO" => Action::Redo,
        "ELNEWWIZARDINST" | "NY" => Action::NewWizard(NewWizardKind::Installation),
        "ELNEWWIZARDSBF" => Action::NewWizard(NewWizardKind::Sbf),
        "ELNEWWIZARDUTRYMNING" => Action::NewWizard(NewWizardKind::Evacuation),
        "OPEN" | "ÖPPNA" => Action::Open,
        "SAVE" | "SPARA" => Action::Save,
        "SAVEAS" => Action::SaveAs,
        "XHTOG" => Action::Crosshair,
        "IMENUTEXT" => Action::SymbolSearch,
        "ELTEDIT" => Action::EditText,
        "EXIT" => Action::Exit,
        "BYTBLAD" => Action::SheetManager,
        "EPT" => Action::ObjectSnap(SnapMode::End),
        "MID" => Action::ObjectSnap(SnapMode::Mid),
        "CEN" => Action::ObjectSnap(SnapMode::Centre),
        "INT" => Action::ObjectSnap(SnapMode::Intersection),
        "ON" => Action::ObjectSnap(SnapMode::Nearest),
        "ROT" => Action::Rotate,
        "SCA" => Action::Scale,
        "SPEGLA" => Action::MirrorCopyX,
        "SPEGLAY" => Action::MirrorCopyY,
        "MIRROR" => Action::Mirror,
        "CLIPCOPY" => Action::ClipCopy,
        "CLIPCUT" => Action::ClipCut,
        "ELPASTE" => Action::Paste,
        "ZWIN" => Action::ZoomWindow,
        "ZLAST" => Action::ZoomLast,
        "PDFOUT" => Action::Pdf,
        "ARCB" => Action::Tool(Tool::Arc),
        "TRIMX" => Action::Trim(TrimMode::Crossings),
        "TRIMINT" => Action::Trim(TrimMode::Intersection),
        "TRIMTO" => Action::Trim(TrimMode::Boundary),
        "BREAKX" | "BREAK" => Action::Tool(Tool::Break),
        "TINC" => Action::CountUp,
        "ISNAP" => Action::KeepSnap,
        "INSTRESCALE" => Action::RescaleSymbols,
        "INSTFLYTTA" => Action::SelectWalls,
        "INSTLMARK" => Action::WireMarkDialog,
        "STAMLEDNING" => Action::TrunkWire,
        "INSTSTAM" => Action::Tool(Tool::TrunkToggle),
        "INSTKANAL" => Action::Channel,
        "INSTBYTKOPPL" | "KL" => Action::JunctionSwap(None),
        "ELNEWCOLOR" => Action::NewColor,
        "DM" => Action::DesignMode,
        "RAMVAXLA" => Action::NextFrame,
        "OVNING" => Action::ExerciseMenu,
        "TBALLINSTFORKLARING" => Action::BallExplanation,
        "NEWOPT" => Action::Settings(SettingsPage::Drawing),
        "ELOPTIONS" | "TOOLS" | "CLIPOPT" => Action::Settings(SettingsPage::General),
        "PDFOUTOPT" => Action::Settings(SettingsPage::Pdf),
        "ACADOPT" => Action::Settings(SettingsPage::Dxf),
        "OMRADE" => Action::AreaDialog,
        "LYSROR" => Action::TubeDialog,
        "YTTREPLINT" => Action::Tool(Tool::Terminal),
        "SYPLINT" => Action::Tool(Tool::SewTerminal),
        "PLINTTEXT" => Action::Tool(Tool::TerminalText),
        "SKARM" => Action::Tool(Tool::Shield),
        "ENLINJEXLS" => Action::Notice("Inläsning av enlinjeschema från Excel- eller textfil kräver FastEL"),
        "SKAP" => Action::CabinetLayout { standard: false },
        "SKAPNORM" => Action::CabinetLayout { standard: true },
        "KANAL" => Action::Tool(Tool::Duct),
        "APPARATBOXDLG" => Action::BoxesDialog,
        // EasyCAD: Rita.
        "LINE" => construct(Construct::Line, 0),
        "LINEA" => construct(Construct::Line, 1),
        "LINEDA" => construct(Construct::Line, 2),
        "DBLN" => construct(Construct::DoubleLine, 0),
        "LNPRP" => construct(Construct::Perpendicular, 0),
        "LNPRPL" => construct(Construct::PerpendicularLength, 0),
        "TANGENT" => construct(Construct::Tangent, 0),
        "PATH" => Action::Tool(Tool::Path),
        "POLY" => construct(Construct::Polygon, 0),
        "RPOLY" => construct(Construct::RegularPolygon, 0),
        "BEZ" => construct(Construct::Bezier, 0),
        "SPLINE" => construct(Construct::Spline { closed: false }, 0),
        "SPLINEA" => construct(Construct::Spline { closed: false }, 1),
        "SPLINEDA" => construct(Construct::Spline { closed: false }, 2),
        "SPOLY" => construct(Construct::Spline { closed: true }, 0),
        "PSPLINE" => construct(Construct::ParabolicSpline { closed: false }, 0),
        "PSPOLY" => construct(Construct::ParabolicSpline { closed: true }, 0),
        "CIRP" => Action::Tool(Tool::Circle),
        "CIRD" => construct(Construct::CircleDiameter, 0),
        "CIRR" => construct(Construct::CircleRadius, 0),
        "CIR2" => construct(Construct::CircleTwoPoints, 0),
        "CIR3" => construct(Construct::CircleThreePoints, 0),
        "CIRTAN2" => construct(Construct::CircleTangentTwo, 0),
        "CIRTAN3" => construct(Construct::CircleTangentThree, 0),
        "DONUT" => construct(Construct::Donut, 0),
        "ARCS" => construct(Construct::ArcCentre, 0),
        "ARCR" => construct(Construct::ArcRadius, 0),
        "ARC3" => construct(Construct::ArcThreePoints, 0),
        "ARCA" => construct(Construct::ArcThreePoints, 1),
        "ARCAS" => Action::Construct { kind: Construct::ArcThreePoints, arrows: 1, reverse: true },
        "ARCDA" => construct(Construct::ArcThreePoints, 2),
        "CARCD" => construct(Construct::ChainedArcs, 0),
        "ARCW" => construct(Construct::Wedge, 0),
        "ELIPP" => construct(Construct::Ellipse, 0),
        "ELIPC" => construct(Construct::EllipseAngled, 0),
        "ELIPI" => construct(Construct::EllipseInclined, 0),
        "ELIPA" => construct(Construct::EllipticalArc, 0),
        "POINT" => construct(Construct::Point, 0),
        "FIL" | "FILLET" => Action::RoundCorner { chamfer: false, trim: false },
        "TFIL" => Action::RoundCorner { chamfer: false, trim: true },
        "CHAM" | "CHAMFER" => Action::RoundCorner { chamfer: true, trim: false },
        "TCHAM" => Action::RoundCorner { chamfer: true, trim: true },
        "OFFSET1" => Action::Offset(0),
        "OFFSET" | "OFFSETCH" => Action::Offset(1),
        "OFFSETCPY" => Action::Offset(2),
        "MPOLY2" => Action::Group,
        // EasyCAD: Ändra.
        "ERASE" => Action::Erase,
        "DRAG" => Action::Tool(Tool::Select),
        "MOVE" | "MOV" => Action::Move,
        "COPY" | "COP" => Action::Copy,
        "SCALE" => Action::Scale,
        "ROTATE" => Action::Rotate,
        "SCALEXY" => Action::ScaleXY,
        "SCLCPY" => Action::ScaledCopies,
        "ROTCPY" => Action::RotatedCopies,
        "CARY" => Action::CircularArray,
        "REPEAT" => Action::MatrixCopy,
        "CONNECT" => Action::Connect,
        "TRIM" => Action::Trim(TrimMode::ToPoint),
        "TRIML" => Action::TrimLength,
        "SPLIT" => Action::Tool(Tool::Split),
        "INSNODE" => Action::Tool(Tool::InsertNode),
        "DELNODE" => Action::Tool(Tool::DeleteNode),
        "FRONT" => Action::DrawOrder(2),
        "ABOVE" => Action::DrawOrder(1),
        "BELOW" => Action::DrawOrder(-1),
        "BACK" => Action::DrawOrder(-2),
        "EXPLODE" => Action::Explode,
        "CHANGE" | "CHANGEC" | "CHANGEC2" | "CHANGEPT" | "CHANGEL" | "CHANGELS" | "CHANGEFS"
        | "CHANGELW" | "CHANGED" | "CHANGET" => Action::Properties,
        "CHGCBB" => Action::ClearColor,
        "CHANGETX" => Action::EditText,
        "AHEAD" => Action::AddArrowheads,
        "SHEET" => Action::SheetManager,
        "MOVESHT" => Action::ToSheet { copy: false },
        "COPYSHT" | "LAYERCPY" => Action::ToSheet { copy: true },
        "PART" | "PARTM" => Action::InsertDetail(PartLayout::Single),
        "PARY" => Action::InsertDetail(PartLayout::Rows),
        "CPARY" => Action::InsertDetail(PartLayout::Ring),
        "PICT" => Action::ImportPicture,
        "DEFSYM" => Action::SaveDetail,
        "ATTRIB" => Action::Tool(Tool::MarkSymbol),
        "EXTRACT" => Action::MaterialList,
        "LISTSYM" => Action::CountAll,
        "CHANGESS" => Action::RescaleSymbols,
        "ORIGIN" => Action::Tool(Tool::SetOrigin),
        // Arkiv, Visa and Inställning.
        "NEW" | "ELNEWMAPP" | "ELNEW" => Action::New,
        "TEMPLATE" => Action::ChooseTemplate,
        "PRINT" | "PRINTSU" => Action::Print,
        "NOTES" => Action::Notes,
        "PDFINFO" => Action::Settings(SettingsPage::Pdf),
        "UNITS" | "TSPEC" | "KEEPTHA" => Action::Settings(SettingsPage::Drawing),
        "XPCFG" | "GUIDE" => Action::About,
        "PASTE" => Action::Paste,
        "SEARCH" => Action::FindInFiles,
        "DWGOUTD" => Action::ExportDxf,
        "DWGIN2" => Action::ImportDxf,
        "FLIP" => Action::Flip,
        "BKGND" => Action::Background,
        "EXTENTS" => Action::Extents,
        "SVNAME" => Action::SaveView,
        "OTHERMENUS" | "MENU" => Action::OtherMenus,
        "PROTECT" => Action::Protect,
        "BOOKMARK" => Action::Open,
        "OPENBP" => Action::Neighbour(-1),
        "OPENBC" => Action::Neighbour(0),
        "OPENBN" => Action::Neighbour(1),
        "RESTORE" => Action::Restore,
        "DISCARD" => Action::Discard,
        "RENAME" => Action::RenameFile,
        "DELETE" => Action::DeleteFile,
        "CONVF" => Action::ConvertFiles,
        "SCRIPT" => Action::Script,
        "LOADMAC" => Action::Macro(MacroOp::Load),
        "EDITMAC" => Action::Macro(MacroOp::Edit),
        "SAVEMAC" => Action::Macro(MacroOp::Save),
        "CLEARM" => Action::Macro(MacroOp::Clear),
        "LISTVARS" | "SAVEVARS" => Action::Macro(MacroOp::List),
        "LOADCMAP" => Action::ColorMap(0),
        "SAVECMAP" => Action::ColorMap(1),
        "DWGCMAP" => Action::ColorMap(2),
        "WINTODOS" => Action::Charset { to_dos: true },
        "DOSTOWIN" => Action::Charset { to_dos: false },
        // Text.
        "TFILE" => Action::TextFromFile,
        "TEXPORT" => Action::ExportTexts,
        "TED" => Action::Tool(Tool::FillText),
        "TEXEDIT" => Action::EditText,
        "TEXCOPY" => Action::Copy,
        "TEXTSBF" => Action::Tool(Tool::Text),
        "TBALL" | "TBALLSBF" => Action::Tool(Tool::TextBall),
        "LMARK" => Action::WireData,
        "SBFNYRAM" | "UTRYMNINGNYRAM" => Action::FramePicker { add: false },
        // Kretsschema.
        "TEXTREGLER" | "ELBET" => Action::TextRules,
        "LOADBETM" => Action::ResetTextRules,
        "ELUPDREFALL" => Action::UpdateReferences,
        "LISTOR" => Action::ExportMarking,
        "XNUMTBL" => Action::NameTable { prefix: Some('X') },
        "KUNUSED" => Action::UnusedContacts,
        "NOLL" => Action::Tool(Tool::PartNumber),
        "NOLLDEL" => Action::Tool(Tool::PartNumberErase),
        "NOLLINS" => Action::PartNumberText,
        "RMOLNINFO" => Action::RevisionSummary,
        "CHTEXT" => Action::TextHeight,
        "ELRENAME" => Action::RenamePage,
        "PAGEREORDER" => Action::RenumberPages,
        "ELBLADHAMTA" => Action::CopyPages,
        "MOVERAM" => Action::MoveFrame,
        "DWGPAGESTOSHEETS" => Action::PagesToSheets,
        "LANGUAGE" => Action::Language,
        "LANGDEP" => Action::LanguageDependent,
        "LARMOR" => Action::SymbolsOnly,
        "SETARIAL" => Action::SetArial,
        "NUMBER" => Action::Tool(Tool::Increment),
        "PLINESEKTION" => Action::Tool(Tool::TextBall),
        "SBFUPGRADECOLORS" => Action::ColorMap(2),
        "SAKRINGAR" => Action::Choices("sakringar"),
        "PLCMODUL" => Action::Choices("plc"),
        "KNX" | "KNX2" => Action::Choices("knx"),
        "APPARAT" => Action::Apparatus { horizontal: false },
        "APPARATH" => Action::Apparatus { horizontal: true },
        "KSPEGEL" => Action::ContactMirror { horizontal: false },
        "KSPEGELH" => Action::ContactMirror { horizontal: true },
        "MARKSKAP" => Action::Tool(Tool::Cabinet),
        "LARMTAREA" => construct(Construct::Sector, 0),
        "TEBELMASTOPT" | "TEBELMAST" => construct(Construct::CircleRadius, 0),
        "SKAPDIM" | "SKAPDIMB" => Action::CabinetDimension,
        "FASFOLJD" => Action::PhaseOrder,
        "INSTKLASSNY" => Action::Choices("strukturkod"),
        "TELEDOKTYP" => Action::Choices("dokumentkod"),
        "CHANGESC" => Action::SymbolColor { own: true },
        "CHANGESCBB" => Action::SymbolColor { own: false },
        "DELSYM" => Action::SymbolDefinitions { rename: false },
        "RENSYM" => Action::SymbolDefinitions { rename: true },
        "SKETCHUP" => Action::Model3d,
        "TEXPLODE" | "TEXPLODEMP" => Action::TextToLines,
        "PDFIN" => Action::ImportPdf,
        "INKOPPLINGSLEDNING" => Action::Tool(Tool::Wire),
        "STYRLINJE" => Action::Tool(Tool::Path),
        "ERASEBMP" => Action::Tool(Tool::MaskBox),
        "TLIST" => Action::Tool(Tool::FillText),
        "RITHVD" => Action::TitleBlock,
        "TFINDFILES" => Action::FindInFiles,
        "SCALEBMP" => Action::Tool(Tool::ScaleImage),
        "RAMHIDEBOX" => Action::Tool(Tool::MaskBox),
        "INSTDWGOUT" => Action::ExportDxf,
        "INSTOPENDWG2" => Action::ImportDxf,
        "ELASAVE" => Action::Backup,
        "ASAVE" => Action::Settings(SettingsPage::General),
        "CPART" => Action::SaveDetail,
        "PAR" => Action::InsertDetail(PartLayout::Single),
        "TBALLINST" => Action::Tool(Tool::TextBall),
        "INSTMARKSYM" => Action::Tool(Tool::MarkSymbol),
        "RUM" => Action::Tool(Tool::Room),
        "TRAPPA" => Action::StairDialog,
        "HORN" => Action::Tool(Tool::Corner),
        "DORR" => Action::DoorsAndWindows,
        "VAGGSKUGGA" => Action::WallShading,
        "OMRADEYTA" => Action::Tool(Tool::Area),
        "IMPORTBMP" => Action::ImportScan,
        "INFOGABMP" => Action::ImportPicture,
        "EGENSKAPER" => Action::Properties,
        "DYNEDIT" => Action::Tool(Tool::Select),
        "INSTFORKLARING" => Action::Legend,
        "ELINSERTD" | "INSSYMD" => Action::SymbolSearch,
        "ELNOTES" => Action::Notes,
        "INSTNYRAM" => Action::FramePicker { add: false },
        "RAMLAGGTILL" => Action::FramePicker { add: true },
        "RAMERASE" => Action::EraseFrames,
        "INSTBLADUPD" => Action::LoadLayersDialog,
        "ELPRINT" | "ELPRINTW" => Action::Print,
        "INSTCOPY" => Action::MatrixCopy,
        "EDIT" => Action::NumericEdit,
        "PURGESYM" => Action::PurgeSymbols,
        "RMOLN" => Action::Tool(Tool::RevisionCloud),
        "RPIL" => Action::Tool(Tool::RevisionArrow),
        "RMOLNTEXT" => Action::Tool(Tool::Text),
        "RNEW" => Action::NewRevision,
        "RMOLNERASE" => Action::EraseRevisions,
        "VIDEO" => Action::OpenUrl("https://pkdata.se/video/ovningar".into()),
        "PATHA" => Action::Arrow { both: false },
        "PATHDA" => Action::Arrow { both: true },
        "LEDNINGARC" => Action::Tool(Tool::Arc),
        "DIMA" => Action::Dimension(crate::geometry::DimKind::Angle),
        "DIMR" => Action::Dimension(crate::geometry::DimKind::Radius),
        "DIMD" => Action::Dimension(crate::geometry::DimKind::Diameter),
        "AREA" => Action::Tool(Tool::Area),
        "MIRCPY" => Action::MirrorAnyLine,
        "ERASESYM" => Action::Tool(Tool::ErasePart),
        "GROUP" => Action::Group,
        "UNGROUP" | "EXPL" => Action::Explode,
        "OM" | "VER" => Action::About,
        "HELP" => Action::OpenDoc("#ECAD32.chm".into()),
        "PKDATA" | "WEBINFO" | "MANUAL" | "LIVESUPPORT" => {
            Action::OpenUrl("https://pkdata.se/".into())
        }
        "TFIND" => Action::Find,
        "TREPLACE" => Action::Replace,
        "COUNT" => Action::Count,
        "COUNTA" => Action::CountAll,
        "INSTMCOUNT" => Action::MaterialList,
        "ELSTRETCH" | "STRETCH" => Action::Tool(Tool::Stretch),
        "DIMH" => Action::Dimension(crate::geometry::DimKind::Horizontal),
        "DIMV" => Action::Dimension(crate::geometry::DimKind::Vertical),
        "DIMP" => Action::Dimension(crate::geometry::DimKind::Parallel),
        "EGNADIR" => Action::OwnSymbolFolder,
        "EGNANY" => Action::NewOwnSymbol,
        "NXEBLAD" => Action::NextSheet,
        "LTEBLAD" => Action::PreviousSheet,
        "NXBLAD" => Action::NextFloor,
        "LTBLAD" => Action::PreviousFloor,
        "STEG1" => Action::Snap(10.0),
        "STEG2" => Action::Snap(5.0),
        "STEG4" => Action::Snap(2.5),
        "STEG8" => Action::Snap(1.25),
        "STEG10" => Action::Snap(1.0),
        "STEG15" => Action::Snap(1.5),
        "STEG20" => Action::Snap(0.5),
        "MID2" => Action::Point(PointModifier::Mid2),
        "PRL" => Action::Point(PointModifier::Parallel),
        "PRP" => Action::Point(PointModifier::Perpendicular),
        "TAN" => Action::Point(PointModifier::Tangent),
        "REF" => Action::Point(PointModifier::Reference),
        "%" => Action::Point(PointModifier::Percent),
        "ANG" | "DEG" => Action::Point(PointModifier::Angle),
        "BRNG" => Action::Point(PointModifier::Bearing),
        "SAMEX" => Action::Point(PointModifier::SameX),
        "SAMEY" => Action::Point(PointModifier::SameY),
        "LIKE" | "KEEP" => Action::Like,
        "KEY_UP" => Action::Key("up"),
        "KEY_DOWN" => Action::Key("down"),
        "KEY_LEFT" => Action::Key("left"),
        "KEY_RIGHT" => Action::Key("right"),
        "KEY_PGUP" => Action::ZoomIn,
        "KEY_PGDN" => Action::ZoomOut,
        "KEY_HOME" => Action::ZoomAll,
        "KEY_END" => Action::ZoomLast,
        "KEY_INS" => Action::Key("insert"),
        "KEY_TAB" => Action::Key("tab"),
        "BACKBLAD" => Action::BackSheet,
        "INSBLAD" => Action::InsertPage,
        "DSTYLES" | "ASTYLE" => Action::DimensionStyle,
        "SELBY" => Action::SelectBy,
        "LAYERDLG" | "LISTLYR" => Action::Layer(LayerOp::Dialog),
        "HIDE" | "FREEZE" => Action::Layer(LayerOp::Hide { all: false }),
        "HIDEA" | "FREEZEA" => Action::Layer(LayerOp::Hide { all: true }),
        "SHOW" | "THAW" => Action::Layer(LayerOp::Show { all: false }),
        "SHOWA" | "THAWA" => Action::Layer(LayerOp::Show { all: true }),
        "SETLAYER" => Action::Layer(LayerOp::Set),
        "SGRID" => Action::Grid(GridOp::Step),
        "AGRID" => Action::Grid(GridOp::Align),
        "EGRID" => Action::Grid(GridOp::Toggle),
        "GRIDANG" => Action::Grid(GridOp::Angle),
        "LIST" => Action::Info(InfoOp::List),
        "ID" => Action::Info(InfoOp::Id),
        "LENGTH" => Action::Info(InfoOp::Length),
        "CALC" => Action::Info(InfoOp::Calculator),
        "DISTANCE" | "DIST2" | "BEARING" => Action::Tool(Tool::Measure),
        "ZCEN" => Action::ZoomCentre,
        "ZTEXT" => Action::Find,
        "ZWID" => Action::ZoomFit { width: true },
        "ZHGT" => Action::ZoomFit { width: false },
        "PAN" | "DYNPAN" => Action::Pan,
        "FSTYLE" | "FSTYLEDLG" | "LSTYLEDLG" => Action::StyleDialog,
        "COLOR" | "COLORDLG" => Action::ColorDialog { selection: false },
        "MCOLOR" => Action::ColorDialog { selection: true },
        "LWIDTHD" | "PTHICK" => Action::LineWidth,
        "FRAMETOG" => Action::FrameToggle,
        "ATCHMODE" | "ATCHT" => Action::AttachToggle,
        "OPTIONS" => Action::Settings(SettingsPage::General),
        "STEP" => Action::Step(true),
        "NOSTEP" => Action::Step(false),
        "HELPCON" | "QHELP" | "HELPHELP" => Action::OpenDoc("#ECAD32.chm".into()),
        "REDOA" => Action::RedoAll,
        "OVERVAKNING" => Action::AuxiliaryContact,
        "STEG1001" => Action::Snap(1000.0),
        "STEG1002" => Action::Snap(500.0),
        "STEG1004" => Action::Snap(250.0),
        "STEG1008" => Action::Snap(125.0),
        "STEG1010" => Action::Snap(100.0),
        "STEG1020" => Action::Snap(50.0),
        _ => return None,
    })
}

/// The actions a command runs, or `None` when part of it is not supported yet.
pub fn parse(command: &str) -> Option<Vec<Action>> {
    let command = command.trim().trim_start_matches(['|', '~']);
    match icon_menu::parse_command(command) {
        Some(Command::Insert { file, variant }) => {
            return Some(vec![Action::Insert { file, variant }]);
        }
        Some(Command::IconMenu(file)) => return Some(vec![Action::IconMenu(file)]),
        Some(Command::MenuSet(file)) => return Some(vec![Action::MenuSet(file)]),
        Some(Command::Load(file)) => return Some(vec![Action::LoadDrawing(file)]),
        None => {}
    }
    for (word, make) in [
        ("OPENURL", Action::OpenUrl as fn(String) -> Action),
        ("OPENDOC", Action::OpenDoc),
        ("CMENU", Action::ContextMenu),
        ("INSTBLADUPDM", Action::LoadLayers),
        ("DORRM", |file| Action::Insert { file, variant: 1 }),
        ("INSTBYTKOPPL", |kind| Action::JunctionSwap(Some(kind))),
        ("TEMPLATEM", Action::Template),
        ("ELNEWMAPP", Action::Template),
        ("LOADBETM", |_| Action::ResetTextRules),
    ] {
        let upper = command.to_uppercase();
        if upper.starts_with(word)
            && matches!(command.as_bytes().get(word.len()), Some(b';' | b' '))
        {
            let after = &command[word.len() + 1..];
            let (argument, rest) = after.split_once(';').unwrap_or((after, ""));
            // A toolbar's `{…}` alternative ends at its brace.
            let rest = rest.split('}').next().unwrap_or_default();
            let argument = argument.trim().to_string();
            if !argument.is_empty() {
                // TEMPLATEM;#Ritramar\METRIC.FCT;NEW; – what follows runs after it.
                let mut actions = vec![make(argument)];
                if !rest.trim().trim_matches(';').is_empty() {
                    actions.extend(parse(rest)?);
                }
                return Some(actions);
            }
            // Without an argument the command is read as an ordinary one.
            break;
        }
    }
    let mut actions = Vec::new();
    let mut draw_color = None;
    // `~REDRAW;` alone only repaints.
    let mut neutral_only = true;
    let mut tokens = command
        .split(';')
        .map(str::trim)
        .filter(|token| !token.is_empty());
    while let Some(token) = tokens.next() {
        let word = token
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_start_matches(['|', '~', '{', '}'])
            .to_uppercase();
        if word.is_empty() {
            continue;
        }
        // `}|imenu #ikoner\…;` after a toolbar's alternative: a whole command of its own.
        if let Some(command) = icon_menu::parse_command(token.trim_start_matches(['|', '~', '{', '}'])) {
            actions.push(match command {
                Command::Insert { file, variant } => Action::Insert { file, variant },
                Command::IconMenu(file) => Action::IconMenu(file),
                Command::MenuSet(file) => Action::MenuSet(file),
                Command::Load(file) => Action::LoadDrawing(file),
            });
            continue;
        }
        if word == "LSTYLE" {
            let style = token
                .split_whitespace()
                .nth(1)
                .unwrap_or("solid")
                .to_lowercase();
            actions.push(Action::LineStyle(style));
            continue;
        }
        if word == "FSTYLE" {
            // fstyle solid / hollow sets the fill; without one it opens the dialog.
            match token.split_whitespace().nth(1).map(str::to_lowercase).as_deref() {
                Some("solid") => actions.push(Action::FillStyle(true)),
                Some(_) => actions.push(Action::FillStyle(false)),
                None => actions.push(Action::StyleDialog),
            }
            continue;
        }
        if NEUTRAL.contains(&word.as_str()) || word.parse::<f32>().is_ok() {
            continue;
        }
        neutral_only = false;
        if word == "ZWIN" {
            // ~zwin -1,-17.5;401,275; zooms to the two corners it gives.
            let corner = |text: Option<&str>| -> Option<[f32; 2]> {
                let (x, y) = text?.trim().split_once(',')?;
                Some([x.trim().parse().ok()?, y.trim().parse().ok()?])
            };
            if let Some(first) = corner(token.split_whitespace().nth(1)) {
                if let Some(second) = corner(tokens.next()) {
                    actions.push(Action::ZoomRect([first[0], first[1], second[0], second[1]]));
                    continue;
                }
            }
        }
        // INKOPPLINGSLEDNINGOPT;11;11; and STYRLINJEOPT;84;250;SOLID;: the colour
        // first, then numbers and a style EasyCraftEL does not use.
        let arguments = match word.as_str() {
            "INKOPPLINGSLEDNINGOPT" => 2,
            "STYRLINJEOPT" => 3,
            _ => 0,
        };
        if arguments > 0 {
            let color = tokens.next().and_then(|token| token.parse().ok()).unwrap_or(0);
            for _ in 1..arguments {
                tokens.next();
            }
            draw_color = Some(Action::DrawColor(color));
            continue;
        }
        // YTTREPLINTMODE;2; ESKENA;.7; IMANU;ikoner\…; – a word and its value.
        if word == "YTTREPLINTMODE" {
            let mode = tokens.next().and_then(|token| token.parse().ok()).unwrap_or(0);
            actions.push(Action::TerminalMode(mode));
            continue;
        }
        if word == "ESKENA" {
            let width = tokens.clone().next().and_then(|token| token.parse::<f32>().ok());
            if width.is_some() {
                tokens.next();
            }
            actions.push(Action::Busbar(width.unwrap_or(1.0)));
            continue;
        }
        if word == "IMANU" || word.starts_with("IMENU:") {
            // EasyEL's own misspellings of IMENU in two icon menus.
            let file = match token.split_once(':') {
                Some((_, file)) if word.starts_with("IMENU:") => file.trim().to_string(),
                _ => tokens.next().unwrap_or_default().trim().to_string(),
            };
            let file = if file.starts_with('#') { file } else { format!("#{file}") };
            let file = if file.to_lowercase().ends_with(".fcw") { file } else { format!("{file}.fcw") };
            actions.push(Action::IconMenu(file));
            continue;
        }
        let mut action = word_action(&word)?;
        if word == "ZNAME" {
            // "Hela" zooms out to everything; otherwise the view saved with SVNAME.
            if !tokens.next().is_some_and(|name| name.eq_ignore_ascii_case("Hela")) {
                action = Action::ZoomNamed;
            }
        }
        actions.push(action);
    }
    // The colour after the tool, which starts with the drawing colour.
    actions.extend(draw_color);
    // `|;` (a menu line without a command) does nothing, as in EasyEL.
    let empty = command.trim_matches(|c: char| c == ';' || c.is_whitespace()).is_empty();
    (!actions.is_empty() || empty || neutral_only).then_some(actions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_menu_toolbar_and_typed_commands() {
        assert_eq!(
            parse("|lstyle solid;PLINE;"),
            Some(vec![
                Action::LineStyle("solid".into()),
                Action::Tool(Tool::Path)
            ])
        );
        assert_eq!(parse("~ZIN;2;"), Some(vec![Action::ZoomIn]));
        assert_eq!(parse("~zname;Hela;"), Some(vec![Action::ZoomAll]));
        assert_eq!(parse("ll"), Some(vec![Action::Tool(Tool::Wire)]));
        assert_eq!(
            parse("|lstyle solid;fstyle hollow;BOX;"),
            Some(vec![
                Action::LineStyle("solid".into()),
                Action::FillStyle(false),
                Action::Tool(Tool::Rectangle)
            ])
        );
        assert_eq!(
            parse("ELINSERT #SYMBOL\\BYGGEL\\MISC\\UPPNED;2;"),
            Some(vec![Action::Insert {
                file: "#SYMBOL\\BYGGEL\\MISC\\UPPNED".into(),
                variant: 2
            }])
        );
        assert_eq!(
            parse("CEN;^D;"),
            Some(vec![Action::ObjectSnap(SnapMode::Centre)])
        );
        assert_eq!(
            parse("INT;^D;^D;"),
            Some(vec![Action::ObjectSnap(SnapMode::Intersection)])
        );
        assert_eq!(parse("|SPEGLA;"), Some(vec![Action::MirrorCopyX]));
        assert_eq!(parse("TRIMX;"), Some(vec![Action::Trim(TrimMode::Crossings)]));
        assert_eq!(
            parse("OPENURL;https://pkdata.se/video/ovningar?section=cad1&number=01;"),
            Some(vec![Action::OpenUrl(
                "https://pkdata.se/video/ovningar?section=cad1&number=01".into()
            )])
        );
    }

    #[test]
    fn every_original_symbol_insert_in_the_menus_resolves() {
        let mut inserts = 0;
        for menu in crate::easyel_menu::load() {
            for entry in menu.entries {
                if let Some(actions) = parse(&entry.command) {
                    for action in actions {
                        if let Action::Insert { file, .. } | Action::IconMenu(file) = action {
                            assert!(crate::symbol_library::find(&file).is_some(), "{file}");
                            inserts += 1;
                        }
                    }
                }
            }
        }
        assert!(inserts > 20);
    }
}

/// Audit: `cargo test zz_unsupported -- --ignored --nocapture` lists menu commands without support.
#[test]
#[ignore]
fn zz_unsupported_menu_commands() {
    // Every menu set in assets/menyer (and its Fler folder), not just installation.
    let mut source = crate::easyel_menu::installation_source();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join("menyer");
    let mut folders = vec![root];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("mnu")) {
                if let Ok(bytes) = std::fs::read(&path) {
                    source.push('\n');
                    source.push_str(&crate::easyel_menu::decode(&bytes));
                }
            }
        }
    }
    let mut missing: std::collections::BTreeMap<String, usize> = Default::default();
    let mut commands: Vec<String> = Vec::new();
    for line in source.lines() {
        let line = line.trim();
        // Toolbar buttons `#n,Ikon:[Tips]{alternativ}kommando`; menu lines
        // `Etikett:kommando` with or without the bar.
        if line.starts_with('#') && line.contains(":[") {
            let Some((_, rest)) = line.split_once(']') else { continue };
            match rest.strip_prefix('{').and_then(|rest| rest.split_once('}')) {
                Some((alternative, main)) => {
                    commands.push(alternative.to_string());
                    commands.push(main.to_string());
                }
                None => commands.push(rest.to_string()),
            }
        } else if let Some((_, command)) = line.split_once(':') {
            if !command.trim().is_empty() {
                commands.push(command.to_string());
            }
        }
    }
    // And every icon menu (Grafiskt val) cell.
    let mut folders = vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join("ikoner")];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("fcw")) {
                if let Some(menu) = std::fs::read(&path).ok().and_then(|bytes| crate::icon_menu::load(&bytes).ok()) {
                    commands.extend(menu.items.into_iter().chain(menu.tab_icons).filter_map(|item| item.command));
                }
            }
        }
    }
    for command in &commands {
        let command = command.as_str();
        if parse(command).is_none() {
            let word = command
                .split(';')
                .map(|token| {
                    token
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .trim_start_matches(['|', '~', '{'])
                        .to_uppercase()
                })
                .find(|word| {
                    !word.is_empty()
                        && !NEUTRAL.contains(&word.as_str())
                        && word.parse::<f32>().is_err()
                        && word_action(word).is_none()
                })
                .unwrap_or_else(|| command.trim().to_string());
            *missing.entry(word).or_default() += 1;
        }
    }
    let mut list: Vec<_> = missing.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1));
    for (word, count) in list {
        println!("MISSING {count} {word}");
    }
}

