// No console window behind the program in a release build.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use eframe::egui::{self, Color32, Pos2, Stroke, Vec2};
use serde::{Deserialize, Serialize};
mod apparatus;
mod bitmap;
mod cabinet;
mod commands;
mod designations;
mod demo_drawings;
mod dwg;
mod dxf;
mod easyel_files;
mod easyel_menu;
mod fcw;
mod fcw_export;
mod fcw_import;
mod geometry;
mod icon_menu;
mod icons;
mod pdf;
mod sheets;
mod symbol_library;
mod texts;
mod walls;
mod wiring;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Tool {
    Measure,
    Select,
    Wall,
    Wire,
    Lamp,
    Outlet,
    Switch,
    ThreePhaseOutlet,
    PhoneOutlet,
    Junction,
    Resistor,
    Capacitor,
    ImportedSymbol,
    Path,
    Circle,
    Text,
    Rectangle,
    Erase,
    /// An embedded picture (BMP) between `start` (top left) and `end`.
    Image,
    /// Båge (ARCB): three points; makes a path.
    Arc,
    /// Måttsättning (DIMH/DIMV/DIMP): two points and the line's place; makes a path.
    Dimension,
    /// Trimma (TRIMX): click the piece of a line to cut away.
    Trim,
    /// Bryt (BREAKX): two points on a line; the piece between goes.
    Break,
    /// Tänj (ELSTRETCH): a window, then base point and new point.
    Stretch,
    /// Räkna upp (TINC): each clicked text gets its number raised by one.
    Increment,
    /// Redigera text (F9): a line to the nearest text or symbol text; a click changes it.
    EditText,
    /// An invisible clickable area (exercise buttons) running the command in `text`.
    Link,
    /// Mät area (AREA): click the corners, right-click to measure.
    Area,
    /// Kopiera spegla valfri riktning (MIRCPY): two points on the mirror line.
    MirrorLine,
    /// Radera del av symbol (ERASESYM): click a line or text of a symbol.
    ErasePart,
    /// Revideringsmoln (RMOLN): two corners.
    RevisionCloud,
    /// Revideringspil (RPIL): the point the arrow marks.
    RevisionArrow,
    /// Importera bild: top left corner, then the width (the picture keeps its shape).
    PlacePicture,
    /// Symbolförklaring (INSTFORKLARING): where the legend starts.
    Legend,
    /// Yttervägg (RUM): two corners give four walls.
    Room,
    /// Trappa (TRAPPA): two corners.
    Stairs,
    /// Fixa hörn (HORN): a box round the corner.
    Corner,
    /// Dörrar och fönster (DORR): an opening placed in a wall.
    Door,
    /// Text med rektangel / cirkel (TBALLINST).
    TextBall,
    /// Märk symbol (INSTMARKSYM): click the symbol, then write its label.
    MarkSymbol,
    /// Ledningsmarkering (INSTLMARK): click a wire, then write its marking.
    WireMark,
    /// Ange skala för skannad bild (SCALEBMP): two points a known distance apart.
    ScaleImage,
    /// Maskera område (RAMHIDEBOX): two corners.
    MaskBox,
    /// Ändra stamledning (INSTSTAM): click a wire to switch between ledning and stamledning.
    TrunkToggle,
    /// Kanalisation (INSTKANAL): the centre line, ended with a right click.
    Channel,
    /// Markering område (OMRADE): the corners, ended with a right click.
    AreaMark,
    /// Fyll i text (TLIST): click texts one after another and change them.
    FillText,
    /// Ändra kopplingspunkt (INSTBYTKOPPL): a box around the points to change.
    JunctionSwap,
    /// EasyCAD's Rita-menyn (LINE, CIR2, ARCS, ELIPP, SPLINE …): see `Studio::construct`.
    Construct,
    /// Avrunda/klipp hörn (FIL, TFIL, CHAM, TCHAM): click two lines.
    RoundCorner,
    /// Offset (OFFSET1, OFFSET, OFFSETCPY): click the line, then the side.
    Offset,
    /// Dela (SPLIT): click where a line or path is split in two.
    Split,
    /// Infoga nod (INSNODE): click a path where it gets a new corner.
    InsertNode,
    /// Radera nod (DELNODE): click a path's corner.
    DeleteNode,
    /// Trimma till längd (TRIML): click near the end that moves.
    TrimLength,
    /// Ändra origo (ORIGIN): click the new zero point.
    SetOrigin,
    /// Partnummer (NOLL): click a symbol to give it the next part number.
    PartNumber,
    /// Ta bort partnummer (NOLLDEL): click the symbol or the number.
    PartNumberErase,
    /// Märk skåp (MARKSKAP): two corners, then the cabinet's name.
    Cabinet,
    /// SCALEXY, SCLCPY, ROTCPY, CARY: the point they work about.
    BasePoint,
    /// Rita kanal (KANAL): a hatched cable duct between two corners.
    Duct,
    /// Apparatboxar: the boxes follow the pointer until placed.
    PlaceBoxes,
    /// Rita plint (YTTREPLINT): a terminal, Tab switches form, a number sets the conductors.
    Terminal,
    /// Plinttext: terminal numbers written into the cells one after the other.
    TerminalText,
    /// Sy plint: conductors joined over the terminals; a number sets the level.
    SewTerminal,
    /// Skärm: an oval round the conductors.
    Shield,
    /// Rita skena (ESKENA): a thick busbar line.
    Busbar,
}

impl Tool {
    fn is_line(self) -> bool {
        matches!(self, Self::Wall | Self::Wire)
    }

    /// Tools drawn with a start click and an end click.
    fn is_two_point(self) -> bool {
        matches!(
            self,
            Self::Wall | Self::Wire | Self::Rectangle | Self::Circle
        )
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct Mark {
    tool: Tool,
    start: [f32; 2],
    end: [f32; 2],
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    segments: Vec<[[f32; 2]; 2]>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    labels: Vec<SymbolLabel>,
    /// Solid areas of an imported symbol, closed outlines relative to `start`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    fills: Vec<Vec<[f32; 2]>>,
    /// The picture of an `Image` object, as a BMP file.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    bitmap: Vec<u8>,
    /// The sheet ("blad") the object is drawn on, e.g. `01 Belysning`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    sheet: String,
    /// Line style (LSTYLE): empty for solid, `dash` or `center`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    style: String,
    /// Ändra färg på allt (ELNEWCOLOR): a colour of its own instead of the drawing colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    color: Option<[u8; 3]>,
    /// Gör språkberoende (LANGDEP): the text in the other language (LANGUAGE swaps them).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    other_language: String,
    /// Pennbredd (CHANGEPT / CHANGELW) in drawing units; 0 is the thin standard line.
    #[serde(default, skip_serializing_if = "is_zero")]
    pen: f32,
    /// A wall's thickness (mm), drawn as two faces; 0 for an old single-line wall.
    #[serde(default, skip_serializing_if = "is_zero")]
    wall: f32,
    /// A text's rotation in degrees, counter-clockwise as seen on screen.
    #[serde(default, skip_serializing_if = "is_zero")]
    angle: f32,
    /// Länka dokument: a file opened from the object's menu.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    link: String,
    /// The EasyEL layer of an object read from an FCW drawing when it differs from its
    /// sheet, e.g. `01 Väggar` (the wall faces symbols lock to) under `01 Stomme`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    layer: String,
}

/// Installation symbols (those with an EasyEL symbol layer: uttag, brytare, armaturer
/// …) keep their file's size in the drawing's millimetres, as in EasyEL: an outlet is
/// about 245 mm wide on a plan whose walls are 150 mm thick (5 mm on paper at 1:50).
/// Circuit diagram symbols keep the smaller schema size.
fn installation_size(variant: &mut fcw_import::SymbolVariant) {
    if variant.layer.is_none() {
        return;
    }
    let k = 1.0 / fcw_import::SYMBOL_SCALE;
    let scale = |p: &mut [f32; 2]| *p = [p[0] * k, p[1] * k];
    for segment in &mut variant.segments {
        segment.iter_mut().for_each(scale);
    }
    for label in &mut variant.labels {
        scale(&mut label.start);
        scale(&mut label.end);
    }
    for fill in &mut variant.fills {
        fill.iter_mut().for_each(scale);
    }
}

fn is_zero(value: &f32) -> bool {
    *value == 0.0
}

#[derive(Clone, Serialize, Deserialize)]
struct SymbolLabel {
    start: [f32; 2],
    end: [f32; 2],
    text: String,
}

impl Mark {
    fn new(tool: Tool, start: [f32; 2], end: [f32; 2]) -> Self {
        Self {
            tool,
            start,
            end,
            segments: Vec::new(),
            text: String::new(),
            labels: Vec::new(),
            fills: Vec::new(),
            bitmap: Vec::new(),
            sheet: String::new(),
            style: String::new(),
            color: None,
            other_language: String::new(),
            pen: 0.0,
            wall: 0.0,
            angle: 0.0,
            link: String::new(),
            layer: String::new(),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum FileRequest {
    New,
    Open,
    Save,
    SaveAs,
    ExportDxf,
    ExportFcw,
}

struct IconMenuWindow {
    title: String,
    menu: icon_menu::IconMenu,
    tab: usize,
    /// Palettes this one was opened from, for "Tillbaka".
    history: Vec<IconMenuWindow>,
}

#[derive(Default)]
struct Studio {
    /// The start page (EasyEL's Välkommen) instead of the drawing area.
    welcome: bool,
    /// An example opened from the start page (its Avsluta button goes back to it).
    trying_example: bool,
    /// The start page's pictures: each example's objects and their extent, made once.
    welcome_examples: Vec<(&'static str, Vec<Mark>, egui::Rect)>,
    /// The sheet last picked in "Byt aktivt blad", picked first the next time.
    sheet_warning_pick: Option<String>,
    /// The "EasyEL hittades inte" window was closed this run.
    easyel_missing_closed: bool,
    marks: Vec<Mark>,
    tool: Option<Tool>,
    start: Option<[f32; 2]>,
    status: String,
    command: String,
    last_command: String,
    /// A point typed on the command line, taken as a click by the canvas.
    typed_point: Option<[f32; 2]>,
    turn: Option<Turn>,
    /// Anteckningar: the note being written or changed.
    note_chosen: Option<usize>,
    valve_text: Option<ValveText>,
    /// Ny ritning's Skala 1:N for installation frames (None: as drawn, 1:1).
    frame_scale: Option<f32>,
    /// Egna snabbtangenter (`gl;O;offset1` in a script): typed letters and their command.
    aliases: Vec<(String, String)>,
    /// Ecw32.scr has been run at start.
    startup_script: bool,
    own_symbol_dialog: Option<OwnSymbolForm>,
    own_symbol_handle: Option<OwnSymbolForm>,
    logo_dialog: Option<LogoForm>,
    logo_pick: Option<LogoForm>,
    /// The last point given, for `@` and `<` coordinates.
    last_point: Option<[f32; 2]>,
    focus_command: bool,
    selected: Option<usize>,
    /// Further selected objects besides `selected` (Shift-click, window selection).
    also_selected: Vec<usize>,
    /// While dragging a multiple selection: the other objects' original state.
    drag_group: Vec<(usize, Mark)>,
    /// Window selection: where the drag on empty space started (screen).
    band_start: Option<Pos2>,
    undo: Vec<Vec<Mark>>,
    redo: Vec<Vec<Mark>>,
    drag_origin: Option<(Mark, Pos2)>,
    show_grid: bool,
    hide_tools: bool,
    orthogonal: bool,
    free_cursor: bool,
    attach: bool,
    crosshair: bool,
    document_path: Option<std::path::PathBuf>,
    window_title: String,
    demo_menus: Vec<easyel_menu::Menu>,
    /// The active menu set's file text (`ELMENU` switches it).
    menu_source: String,
    /// "Mapp för egna symboler": the folder listed in the Egna menu.
    own_symbol_dir: Option<std::path::PathBuf>,
    toolbars: Vec<easyel_menu::Toolbar>,
    hotkeys: Vec<(egui::Modifiers, egui::Key, String)>,
    icons: icons::Icons,
    icon_menu: Option<IconMenuWindow>,
    file_request: Option<FileRequest>,
    symbol_segments: Vec<[[f32; 2]; 2]>,
    symbol_labels: Vec<SymbolLabel>,
    symbol_fills: Vec<Vec<[f32; 2]>>,
    symbol_layer: Option<u16>,
    /// Active sheet label (`01 Stomme`); empty means the default sheet.
    active_sheet: String,
    layer_table: Option<sheets::LayerTable>,
    sheet_warning: Option<SheetWarning>,
    /// "Varna inte mer just nu" was ticked.
    sheet_warning_muted: bool,
    show_sheet_manager: bool,
    /// Infoga/ta bort blad: the dialog, with the pages typed for Töm flera blad.
    page_ops: Option<String>,
    /// The name question's Befintliga list is open.
    show_used_names: bool,
    /// F9 on a symbol: its texts being changed together.
    group_texts: Option<(usize, Vec<String>)>,
    /// Gå till (F6): the page number typed; the page is made if it is new.
    goto_page: u32,
    dimension_kind: geometry::DimKind,
    /// Name of the symbol being placed (file and variant), stored in its text.
    symbol_name: String,
    /// Placera symboler: the turn given with the arrows (45°) or Shift and the mouse,
    /// the point held while Shift turns, and Insert's free placing (no locking).
    symbol_turn: f32,
    symbol_pivot: Option<Pos2>,
    symbol_unlocked: bool,
    /// Ett inskrivet mått: the next wall symbol goes this far from the corner.
    symbol_distance: Option<f32>,
    /// Lamputtag: the file's wall-mounted variant, taken when the pointer nears a wall.
    symbol_wall_variant: Option<(Vec<[[f32; 2]; 2]>, Vec<SymbolLabel>, Vec<Vec<[f32; 2]>>)>,
    find_dialog: Option<FindDialog>,
    /// Ersätt text's last settings, kept for the next time.
    last_find: Option<FindDialog>,
    /// Räkna upp värden: the dialog, the last settings and the running pick.
    count_up_dialog: Option<CountUpForm>,
    print_dialog: Option<PrintForm>,
    import_dialog: Option<ImportForm>,
    last_import: ImportForm,
    move_sheet_dialog: Option<MoveToSheet>,
    move_pick: Option<MoveToSheet>,
    last_print: PrintForm,
    /// Skapa PDF's file and the name being edited for Byt namn.
    pdf_made: Option<(std::path::PathBuf, String)>,
    last_count_up: CountUpForm,
    text_pick: Option<TextPick>,
    /// What MIRCPY mirrors: the selection when the command started.
    tool_selection: Vec<usize>,
    show_about: bool,
    /// LSTYLE for lines drawn next: empty (solid), `dash` or `center`.
    line_style: String,
    /// PATHA/PATHDA: arrowheads on the path being drawn (0, 1 or 2 ends).
    path_arrows: u8,
    /// A right-click menu and where it opened.
    context_menu: Option<(Vec<easyel_menu::Entry>, Pos2)>,
    /// The click that closed a popup must not also draw on the canvas.
    swallow_click: bool,
    number_dialog: Option<NumberDialog>,
    /// The picture being placed (BMP) and its size in pixels.
    pending_picture: Option<(Vec<u8>, [u32; 2])>,
    show_properties: bool,
    /// ISNAP: the point lock is kept after each pick.
    snap_keep: bool,
    /// Kanalisation (INSTKANAL): width and distance from the wall, in mm.
    channel_size: [f32; 2],
    /// Ledningsmarkering: the dialog while open (and its code list), and the marking drawn.
    wire_mark_dialog: Option<wiring::Marking>,
    code_list_open: bool,
    wire_marking: wiring::Marking,
    /// Data om ledning (LMARK): the dialog while open, and the last data.
    wire_data_dialog: Option<wiring::WireData>,
    wire_data: Option<wiring::WireData>,
    /// Trappa: the dialog while open, and the settings the tool draws with.
    stair_dialog: Option<StairSettings>,
    stairs: StairSettings,
    /// Kanalisation: Stege (0), Plåtränna (1), Fönsterbänk (2) or Vårdrumspanel (3).
    channel_kind: usize,
    /// Lås mot vägg: channels keep their distance from walls (INS toggles it).
    channel_unlocked: bool,
    /// The Kanalisation dialog while it is open.
    channel_dialog: Option<ChannelDialog>,
    settings: Settings,
    /// Ändra kopplingspunkt: the kind put in next (an index into JUNCTION_KINDS).
    junction_kind: usize,
    /// Ändra färg på allt: the colour being chosen.
    color_dialog: Option<[u8; 3]>,
    /// Designmode (DM): symbol names are shown in the drawing.
    design_mode: bool,
    /// Växla mellan ritramar: the frame shown last.
    frame_turn: usize,
    /// Fit the view to this area at the next frame.
    fit_rect: Option<egui::Rect>,
    /// Förklaring text med ring: an explanation text follows the ring text.
    ball_explanation: bool,
    /// What the Construct tool draws, its number (radius, sides …) and arrowheads
    /// (0, 1 or 2; `construct_reverse` puts a single one at the start).
    construct: geometry::construct::Construct,
    construct_value: f32,
    construct_arrows: u8,
    construct_reverse: bool,
    /// Avrunda/klipp hörn: chamfer instead of round, trim the lines, and the size.
    corner_chamfer: bool,
    corner_trim: bool,
    corner_size: f32,
    /// Offset: 0 one line, 1 the whole chain, 2 a copy of the chain; and the distance.
    offset_mode: u8,
    offset_distance: f32,
    /// Trimma till längd: the length.
    trim_length: f32,
    /// Which trim command the Trim tool runs.
    trim_mode: commands::TrimMode,
    /// The numbers SCALEXY, SCLCPY, ROTCPY or CARY wait to use at the base point.
    pending_transform: Option<(NumberKind, Vec<f32>)>,
    /// PART: the part's objects, its reference point at (0, 0), and how to lay it out.
    pending_part: Option<(Vec<Mark>, NumberKind, Vec<f32>)>,
    /// INKOPPLINGSLEDNINGOPT / STYRLINJEOPT: colour of the objects drawn next.
    draw_color: Option<[u8; 3]>,
    /// PTHICK / LWIDTHD: pen width of new objects (0 = thin).
    draw_pen: f32,
    /// Flytta/kopiera till blad: the window is open; true copies.
    to_sheet: Option<bool>,
    /// TEMPLATEM / TEMPLATE: the frame new drawings start with, and whether the
    /// frame window is choosing it.
    template: String,
    pick_template: bool,
    /// SVNAME: the remembered view.
    named_view: Option<(Vec2, f32)>,
    /// The commands run, for SAVEMAC.
    command_log: Vec<String>,
    /// A window with a title and lines of information (EXTENTS, LISTVARS …).
    info: Option<(String, String)>,
    /// TFILE: the text the next Text placement starts with.
    pending_text: Option<String>,
    /// Text (F7): the written text following the pointer until it is placed.
    text_placing: Option<TextPlacing>,
    /// The text dialog waits while a text is picked to copy its look from.
    text_copy_pick: Option<TextDialog>,
    /// The rotation (degrees) and Flera rader of new texts.
    text_angle: f32,
    text_multiline: bool,
    /// The next text from the dialog is placed with the mouse, as EasyEL's F7 does.
    text_placing_next: bool,
    /// Text med rektangel / cirkel: a white background, and the fewest characters the
    /// frame is sized for (so frames come out alike).
    ball_white: bool,
    ball_min_chars: usize,
    /// The letter the symbol being placed is named with (K, F, X …).
    symbol_prefix: Option<&'static str>,
    show_text_rules: bool,
    /// ELBLADHAMTA: the other drawing's objects and which of its pages to copy.
    page_import: Option<(Vec<Mark>, Vec<(u32, bool)>)>,
    /// LARMOR: only the symbols are shown.
    symbols_only: bool,
    /// The sheet an imported picture goes on (Skannad for a scanned drawing).
    picture_sheet: Option<String>,
    /// Punktlåsning waiting for the next point: the kind, the points picked for it and its number.
    point_modifier: Option<(commands::PointModifier, Vec<[f32; 2]>, f32)>,
    /// A click the view or a command (ZCEN, PAN, ID, LIKE …) waits for.
    view_pick: Option<ViewPick>,
    /// Lager: sheets hidden with HIDE / FREEZE.
    hidden_sheets: std::collections::BTreeSet<String>,
    /// FRAMETOG: the frame hidden.
    hide_frame: bool,
    /// BACKBLAD: the sheet shown before the active one.
    previous_sheet: Option<String>,
    /// AGRID / GRIDANG: where the snap grid starts and its angle in degrees.
    grid_origin: [f32; 2],
    grid_angle: f32,
    /// FSTYLE solid: new circles and closed lines are filled.
    fill_solid: bool,
    /// ZWID, ZHGT and ZWIN with corners: the area to fit and whether only its
    /// width (true) or height (false) counts.
    fit_request: Option<(egui::Rect, Option<bool>)>,
    show_dimension_style: bool,
    show_select_by: bool,
    show_layers: bool,
    show_style: bool,
    /// CALC: the expression and its answer.
    calculator: Option<(String, String)>,
    /// STEP: scripts run one command at a time; the commands left.
    script_step: bool,
    script_queue: Vec<String>,
    /// OVERVAKNING: the name the next placed symbol gets.
    pending_designation: Option<String>,
    /// LANGUAGE: the texts' other language is shown.
    other_language: bool,
    /// SKAPDIM: dimensions show 10 times the drawn length (cabinet layouts 1:10).
    dimension_scale: f32,
    /// Måttsättning goes on from the last point: the kind and where the line lies.
    dimension_chain: Option<(geometry::DimKind, [f32; 2])>,
    /// Ändra färg på allt applies to the symbols only (CHANGESC).
    color_symbols: bool,
    /// DELSYM / RENSYM: the window is open (true renames), and the new name.
    symbol_definitions: Option<(bool, String)>,
    /// The open page of the settings window.
    settings_page: Option<commands::SettingsPage>,
    /// When the last automatic backup was made, and what it held.
    last_autosave: Option<std::time::Instant>,
    autosaved: String,
    title_block: Option<Vec<(String, String)>>,
    /// Texten gäller: Alla, Aktuellt or Grupp, per field.
    title_block_scope: Vec<HeadScope>,
    /// Texter på andra blad: the field, the new text, first of a series, the pages.
    title_block_other: Option<(usize, String, bool, String)>,
    /// Sök i filer: the drawings in the chosen folder that contain the text.
    file_hits: Option<(String, Vec<(std::path::PathBuf, usize)>)>,
    /// VAGGSKUGGA: walls drawn thick and grey.
    wall_shading: bool,
    /// Väggtjocklek (mm) for new walls and rooms; 0 means the standard 150.
    wall_thickness: f32,
    /// Which line the wall tool's points give: left face (−1), centre (0) or right face (1).
    wall_side: i8,
    /// Yttervägg: the dragged box is the room's outer face (`false`) or inner face.
    room_inner: bool,
    /// The pointer where the wall and room tools last saw it, for typed lengths.
    wall_cursor: [f32; 2],
    /// Yttervägg: a typed length waiting for its width.
    room_length: Option<f32>,
    /// HOME while drawing walls: the next walls keep this direction (degrees, counter-clockwise).
    wall_angle: Option<f32>,
    /// Dörrar och fönster: the open dialog, or the kind, width and angle being placed.
    door_dialog: Option<DoorSettings>,
    door: DoorSettings,
    /// Markering område: the open Område dialog, and the settings the corners use.
    area_dialog: Option<AreaSettings>,
    area: AreaSettings,
    /// Lysrör: the open dialog, the last settings and the recently used ones.
    tube_dialog: Option<Tube>,
    tube: Option<Tube>,
    tube_recent: Vec<Tube>,
    /// Skåplayout: the open dialog and the last cabinet drawn.
    cabinet_dialog: Option<CabinetForm>,
    /// Normcentral: the dialog while open, and the last one drawn.
    normcentral_dialog: Option<cabinet::Normcentral>,
    normcentral: Option<cabinet::Normcentral>,
    cabinet: Option<cabinet::Cabinet>,
    /// Apparatboxar: the open dialog, then the boxes being placed.
    boxes_dialog: Option<cabinet::Boxes>,
    /// Infoga allmän apparat: the dialog, while open.
    apparatus_dialog: Option<apparatus::Apparatus>,
    /// Skapa kontaktorspegel: the dialog, then the rows waiting for mirrors to replace.
    mirror_dialog: Option<MirrorForm>,
    mirror_pick: Option<Vec<apparatus::MirrorRow>>,
    /// Fyll i text on a list, and what Kopiera put aside for Klistra.
    list_fill: Option<ListFill>,
    list_clipboard: Option<Vec<String>>,
    /// Objects being moved or copied, and the right-button menu over an object
    /// (object, screen position, drawing position).
    carry: Option<Carry>,
    object_menu: Option<(usize, Pos2, Pos2)>,
    boxes: Option<cabinet::Boxes>,
    /// Rita plint: the form (0-3), conductors (0 = 5), Sy plint's level and the plint
    /// whose X-number, cable number and description are being written.
    terminal_mode: usize,
    terminal_count: usize,
    sew_level: u32,
    terminal_fields: Option<(usize, [String; 3])>,
    /// Plinttext: where the next terminal text goes.
    terminal_text_at: Option<[f32; 2]>,
    /// Rita skena: the busbar's width (mm).
    busbar_width: f32,
    /// The opening placed in a wall, waiting for the door's swing: wall, start, end.
    door_place: Option<(usize, Pos2, Pos2)>,
    /// ELNOTES: notes saved with the drawing, and whether the window is open.
    notes: String,
    show_notes: bool,
    /// EasyEL's own records (field table) of the opened FCW drawing; see Document.
    easyel_data: Vec<Vec<u8>>,
    /// Infoga blad med index: page → 'A' (2A, 2B …) or '.' (2.1, 2.2 …).
    indexed_pages: std::collections::BTreeMap<u32, char>,
    /// Välj ritram: open, and whether the frame is added beside the others.
    frame_picker: Option<bool>,
    /// Ny ritning: the open guide.
    new_wizard: Option<NewWizard>,
    /// The title block put at a frame's `#ORIGO`; empty for none.
    frame_head: Option<String>,
    /// Revision letter for clouds and arrows (RNEW steps it): 0 = A.
    revision: u8,
    count_report: Option<CountReport>,
    /// PLås: the point lock for the next picked point.
    snap_mode: Option<geometry::SnapMode>,
    clipboard: Vec<Mark>,
    transform_dialog: Option<TransformDialog>,
    /// ZWIN: waiting for the first (None) or second corner.
    zoom_window: Option<Option<[f32; 2]>>,
    /// ZLAST: the view before the last zoom.
    last_view: Option<(Vec2, f32)>,
    symbol_variants: Vec<fcw_import::SymbolVariant>,
    /// The library file and variant number being placed, for TAB and typed numbers.
    symbol_file: Option<(String, usize)>,
    show_symbol_library: bool,
    symbol_query: String,
    text_dialog: Option<TextDialog>,
    view_offset: Vec2,
    view_log_zoom: f32,
    canvas_size: Vec2,
    cursor: Option<[f32; 2]>,
    fit_view: bool,
    snap_step: Option<f32>,
    path_points: Vec<[f32; 2]>,
}

/// Opens a web address or document with the program Windows has for it.
fn open_externally(target: &str) {
    #[cfg(windows)]
    let _ = std::process::Command::new("explorer").arg(target).spawn();
    #[cfg(not(windows))]
    let _ = std::process::Command::new("xdg-open").arg(target).spawn();
}

/// A `#`-path (`#Symbol\Ovning\tips1-4.html`) for documents the menus open, such
/// as the help and the exercise tips: first next to EasyCraftEL.exe, where the
/// installer puts them, then in an installed EasyEL.
fn easyel_file(reference: &str) -> Option<std::path::PathBuf> {
    let relative = reference.trim().trim_start_matches('#').replace('\\', "/");
    let own = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(std::path::Path::to_path_buf));
    let roots = own.into_iter().chain(["EasyEL", "EasyEL Demo"].into_iter().flat_map(|name| {
        ["ProgramFiles(x86)", "ProgramFiles"]
            .into_iter()
            .filter_map(move |variable| {
                std::env::var_os(variable).map(|base| std::path::Path::new(&base).join(name))
            })
    }));
    roots
        .map(|root| root.join(&relative))
        .find(|path| path.is_file())
}

/// Where the Egna folder is remembered between runs.
fn own_symbol_dir_setting() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    Some(
        std::path::Path::new(&base)
            .join("EasyCraftEL")
            .join("egna.txt"),
    )
}

fn load_own_symbol_dir() -> Option<std::path::PathBuf> {
    let text = std::fs::read_to_string(own_symbol_dir_setting()?).ok()?;
    let folder = std::path::PathBuf::from(text.trim());
    folder.is_dir().then_some(folder)
}

fn save_own_symbol_dir(folder: &std::path::Path) {
    if let Some(setting) = own_symbol_dir_setting() {
        if let Some(parent) = setting.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(setting, folder.display().to_string());
    }
}

#[derive(Clone, Copy, PartialEq)]
enum TransformKind {
    Scale,
}

/// Skala (SCA): the factor.
struct TransformDialog {
    kind: TransformKind,
    value: String,
}

#[derive(Clone, Copy, PartialEq)]
enum NumberKind {
    /// SCALEBMP: the picture, the first picked point and the picked distance.
    ScaleImage(usize, [f32; 2], f32),
    /// INSTRESCALE: one factor for every symbol.
    RescaleSymbols,
    /// INSTCOPY: rows, columns and their spacing.
    Matrix,
    /// PART / PARY / CPARY: scale, rotation and the layout's numbers.
    Part(commands::PartLayout),
    /// EDIT: the coordinates of one object.
    Edit(usize),
    /// INSTKANAL: channel width and distance from the wall.
    Channel,
    /// The number a Rita command needs (radius, sides, distance).
    Construct,
    /// Avrunda/klipp hörn: radius or chamfer length.
    Corner,
    /// Offset: the distance.
    Offset,
    /// Trimma till längd: the length.
    TrimLength,
    /// SCALEXY: x and y factors.
    ScaleXY,
    /// SCLCPY: number of copies and factor; ROTCPY: copies and angle.
    ScaledCopies,
    RotatedCopies,
    /// CARY: number of copies round the full circle (centre picked after).
    CircularArray,
    /// CHTEXT: text height.
    TextHeight,
    /// ELRENAME: the page's new number.
    RenamePage,
    /// %, ANG, BRNG: the percentage or angle of the point modifier.
    PointValue(commands::PointModifier),
    /// SGRID: the snap grid's step.
    GridStep,
    /// HOME while drawing walls: the locked direction.
    WallAngle,
    /// GRIDANG: the snap grid's angle.
    GridAngle,
}

/// What the next click in the drawing does instead of drawing.
#[derive(Clone, Copy, PartialEq, Debug)]
enum ViewPick {
    /// LIKE / KEEP: take the clicked object's colour and line style.
    Like,
    /// ZCEN: the clicked point becomes the view's centre.
    ZoomCentre,
    /// PAN: from one point to another.
    Pan(Option<[f32; 2]>),
    /// ID: the clicked point's coordinates.
    Id,
    /// AGRID: the grid starts at the clicked point.
    AlignGrid,
    /// HIDE / FREEZE: the clicked object's sheet is hidden.
    HideSheet,
    /// SETLAYER: the clicked object's sheet becomes active.
    SetSheet,
    /// OVERVAKNING: the contactor the auxiliary contact belongs to.
    AuxContact,
}

/// A dialog of labelled number fields.
/// Trappa: straight (0), turning from a corner (1) or round (2); inner radius, step
/// length, the round stair's angle, and whether a box (or the first and last step) is given.
#[derive(Clone, Copy, PartialEq, Debug)]
struct StairSettings {
    kind: usize,
    radius: f32,
    tread: f32,
    angle: f32,
    first_and_last: bool,
}

impl Default for StairSettings {
    fn default() -> Self {
        Self { kind: 0, radius: 500.0, tread: 300.0, angle: 90.0, first_and_last: false }
    }
}

/// The lines of a stair from the picked points: a box, or the first step's two ends
/// and where the last step is.
fn stair_lines(settings: &StairSettings, points: &[Pos2]) -> Vec<[Pos2; 2]> {
    let tread = settings.tread.max(10.0);
    if settings.first_and_last {
        let [a, b, c] = points[..] else { return Vec::new() };
        if settings.kind == 2 {
            // Round: the first step's inner end is on the inner circle, the last step sets the sweep.
            let width = a.distance(b);
            let direction = (b - a).normalized();
            let centre = a - direction * settings.radius;
            let start = direction.angle();
            let mut sweep = ((c - centre).angle() - start).rem_euclid(std::f32::consts::TAU);
            if sweep < 1e-3 {
                sweep = std::f32::consts::TAU;
            }
            return geometry::round_stairs(centre, settings.radius, settings.radius + width, start, sweep, tread);
        }
        // Straight: steps from the first step's line to the last one's.
        let along = (b - a).normalized();
        let normal = Vec2::new(-along.y, along.x);
        let depth = (c - a).dot(normal);
        let (p, q) = (a + normal * depth, b + normal * depth);
        let mut lines = vec![[a, b], [b, q], [q, p], [p, a]];
        let steps = (depth.abs() / tread).floor() as usize;
        for step in 1..=steps {
            let shift = normal * depth.signum() * tread * step as f32;
            if (tread * step as f32) < depth.abs() - 1e-3 {
                lines.push([a + shift, b + shift]);
            }
        }
        return lines;
    }
    let [a, b] = points[..] else { return Vec::new() };
    match settings.kind {
        1 => geometry::winder_stairs(a, b, tread),
        2 => {
            // Round in the box: the centre where the angle needs it, as large as fits.
            let rect = egui::Rect::from_two_pos(a, b);
            let sweep = settings.angle.clamp(90.0, 360.0).to_radians();
            let (centre, outer, start) = if settings.angle <= 90.0 {
                let outer = rect.width().min(rect.height());
                let (sx, sy) = ((b.x - a.x).signum(), (b.y - a.y).signum());
                (a, outer, if sx > 0.0 { if sy > 0.0 { 0.0 } else { -std::f32::consts::FRAC_PI_2 } } else if sy > 0.0 { std::f32::consts::FRAC_PI_2 } else { std::f32::consts::PI })
            } else if settings.angle <= 180.0 {
                let outer = (rect.width() / 2.0).min(rect.height());
                (Pos2::new(rect.center().x, rect.max.y), outer, std::f32::consts::PI)
            } else {
                (rect.center(), rect.width().min(rect.height()) / 2.0, 0.0)
            };
            let inner = settings.radius.min(outer * 0.9);
            let sweep = if settings.angle <= 90.0 { std::f32::consts::FRAC_PI_2 } else { sweep };
            geometry::round_stairs(centre, inner, outer, start, sweep, tread)
        }
        _ => geometry::stairs(a, b, tread),
    }
}

/// Kanalisation: type, width (a listed one or Annan) and the wall lock.
#[derive(Clone, PartialEq, Debug)]
struct ChannelDialog {
    kind: usize,
    width: f32,
    lock: bool,
    distance: f32,
}

const CHANNEL_KINDS: [&str; 4] = ["Stege", "Plåtränna", "Fönsterbänk", "Vårdrumspanel"];

/// Dörrar och fönster: what to put in the wall, how wide and how far the door opens.
#[derive(Clone, Copy, PartialEq, Debug)]
struct DoorSettings {
    kind: walls::Opening,
    width: f32,
    angle: f32,
}

impl Default for DoorSettings {
    fn default() -> Self {
        Self { kind: walls::Opening::Door, width: 900.0, angle: 90.0 }
    }
}

/// Område (OMRADE): how a marked area is filled.
#[derive(Clone, Copy, PartialEq, Debug)]
enum AreaFill {
    Solid,
    Hatched,
    /// A wide line round the inside (or outside) of the area.
    Line,
}

/// The Område dialog: fill, colour number and the wide line's settings.
#[derive(Clone, Copy, PartialEq, Debug)]
struct AreaSettings {
    fill: AreaFill,
    color: u16,
    /// Bredd på linje (mm).
    width: f32,
    /// Avstånd från kant (mm).
    gap: f32,
    /// Rita medsols: the corners are clicked clockwise, so the line goes on the right.
    clockwise: bool,
}

impl Default for AreaSettings {
    fn default() -> Self {
        Self { fill: AreaFill::Solid, color: 5, width: 100.0, gap: 0.0, clockwise: true }
    }
}

/// Lysrör (LYSROR): how the fitting is mounted, how many tubes, their length and power.
#[derive(Clone, PartialEq, Debug)]
struct Tube {
    kind: usize,
    count: u32,
    length: f32,
    watt: f32,
    /// Manuell beskrivning instead of the one made from the data.
    manual: Option<String>,
}

impl Default for Tube {
    fn default() -> Self {
        Self { kind: 0, count: 1, length: 1200.0, watt: 36.0, manual: None }
    }
}

/// The Skåplayout dialog: the cabinet, Plac. as typed, the extra duct being written
/// and the one picked in the list.
#[derive(Clone)]
struct CabinetForm {
    cabinet: cabinet::Cabinet,
    place: String,
    extra: cabinet::ExtraDuct,
    picked: Option<usize>,
    /// Numerisk ändra on a drawn cabinet: the object it replaces.
    replaces: Option<usize>,
}

/// A drawn cabinet keeps its settings (as JSON after this tag in its text), so that
/// Numerisk ändra can open the dialog again. A Normcentral does not, as in EasyEL.
const CABINET_TAG: &str = "skåplayout ";

/// Apparatboxar as drawn: each box and its name (on end in narrow boxes), sized to fit.
fn box_marks(boxes: &cabinet::Boxes, at: Pos2) -> Vec<Mark> {
    let mut marks = Vec::new();
    for placed in boxes.place(at) {
        let (min, max) = (placed.min, placed.max);
        if let Some(outline) = drawing_path(&[min.into(), [max.x, min.y], max.into(), [min.x, max.y], min.into()]) {
            marks.push(outline);
        }
        let chars = placed.name.chars().count().max(1) as f32;
        let (w, h) = (max.x - min.x, max.y - min.y);
        let centre = min.lerp(max, 0.5);
        let (along, across) = if placed.upright { (h, w) } else { (w, h) };
        let height = (across * 0.6).min(along * 0.9 / (chars * 0.6)).max(0.1);
        let length = chars * height * 0.6;
        let mut text = if placed.upright {
            // Read from below: the text runs upwards, its letters lean left.
            drawing_text([centre.x + height / 2.0, centre.y + length / 2.0], height, placed.name)
        } else {
            drawing_text([centre.x - length / 2.0, centre.y + height / 2.0], height, placed.name)
        };
        if placed.upright {
            text.angle = 90.0;
        }
        marks.push(text);
    }
    marks
}

/// The Lysrör dialog's types, and the word each puts in the description.
const TUBE_KINDS: [(&str, &str); 4] =
    [("Standard (pendlat)", "pendlat"), ("Takmonterat", "takmonterat"), ("Väggmonterat", "väggmonterat"), ("Infällt", "infällt")];

/// Slå upp: the usual power of a T8 tube of this length (mm).
fn tube_watt(length: f32) -> Option<f32> {
    [(600.0, 18.0), (900.0, 30.0), (1200.0, 36.0), (1500.0, 58.0), (1800.0, 70.0)]
        .into_iter()
        .find(|(size, _)| (length - size).abs() <= 60.0)
        .map(|(_, watt)| watt)
}

impl Tube {
    fn description(&self) -> String {
        match &self.manual {
            Some(text) if !text.trim().is_empty() => text.clone(),
            _ => format!("Lysrör {} {} * {} W", TUBE_KINDS[self.kind.min(3)].1, self.count, self.watt),
        }
    }

    /// The fitting drawn from its left end: one line per tube between end marks, a
    /// box round it when ceiling mounted, a wall line under it when wall mounted, a
    /// double box when recessed.
    fn segments(&self) -> Vec<[[f32; 2]; 2]> {
        let (length, spacing) = (self.length.max(50.0), 80.0);
        let count = self.count.clamp(1, 8);
        let half = (count - 1) as f32 * spacing / 2.0;
        let mut lines: Vec<[[f32; 2]; 2]> =
            (0..count).map(|i| i as f32 * spacing - half).map(|y| [[0.0, y], [length, y]]).collect();
        let tick = half + 50.0;
        lines.push([[0.0, -tick], [0.0, tick]]);
        lines.push([[length, -tick], [length, tick]]);
        let boxed = |lines: &mut Vec<[[f32; 2]; 2]>, grow: f32| {
            let (x0, x1, y0, y1) = (-grow, length + grow, -tick - grow, tick + grow);
            lines.extend([[[x0, y0], [x1, y0]], [[x1, y0], [x1, y1]], [[x1, y1], [x0, y1]], [[x0, y1], [x0, y0]]]);
        };
        match self.kind {
            1 => boxed(&mut lines, 40.0),
            2 => {
                let wall = tick + 60.0;
                lines.push([[-40.0, wall], [length + 40.0, wall]]);
                lines.push([[0.0, tick], [0.0, wall]]);
                lines.push([[length, tick], [length, wall]]);
            }
            3 => {
                boxed(&mut lines, 40.0);
                boxed(&mut lines, 80.0);
            }
            _ => {}
        }
        lines
    }
}

/// Snabbval färger SBF 1021:2, as in EasyEL's Område dialog.
const SBF_AREA_COLORS: [u16; 8] = [158, 78, 190, 109, 238, 10, 28, 142];
/// Spacing of a hatched Markering område (mm).
const AREA_HATCH: f32 = 250.0;

/// Ny ritning: the frame (paper), title block and sheet set chosen in the guide.
#[derive(Clone, PartialEq, Debug)]
struct NewWizard {
    kind: commands::NewWizardKind,
    frame: String,
    head: String,
    layers: String,
    /// Byt logo: up to three rows of text in the logo box instead of EasyEL's own.
    logo_rows: [String; 3],
    /// Byt till färdig logotyp: an own logotype from Egna (its file).
    logo_file: String,
    show_logo: bool,
    /// Skala 1:N: the paper frame and title block made N times larger, as the plan
    /// is drawn in millimetres.
    scale: u32,
    /// Skrivarmarginal in mm: what is left outside the drawing on the paper.
    margin: f32,
}

/// The scales the guide offers for installation drawings.
const PLAN_SCALES: [u32; 6] = [20, 50, 100, 200, 400, 500];

/// The texts of the logo box in EasyEL's title blocks.
const DEFAULT_LOGO_TEXTS: [&str; 2] = ["FastEL / EasyEL", "www.pkdata.se"];

/// EasyCraftEL's logotype, in the title blocks instead of EasyEL's name and web
/// address: a lightning bolt in this colour (seen on white and black paper alike)
/// and the name.
const OWN_LOGO_TEXT: &str = "EasyCraftEL";
const OWN_LOGO_COLOR: [u8; 3] = [240, 170, 0];

fn own_logo() -> Vec<Mark> {
    const BOLT: [[f32; 2]; 7] = [[4.0, 0.0], [0.6, 5.8], [3.0, 5.8], [1.8, 10.0], [5.8, 3.8], [3.4, 3.8], [5.4, 0.0]];
    let mut bolt = Mark::new(Tool::Path, BOLT[0], BOLT[0]);
    let outline: Vec<[f32; 2]> = BOLT.iter().map(|p| [p[0] - BOLT[0][0], p[1] - BOLT[0][1]]).collect();
    // The outline too, in the same colour: the logotype is fitted by it.
    bolt.segments = (0..outline.len()).map(|i| [outline[i], outline[(i + 1) % outline.len()]]).collect();
    bolt.fills = vec![outline];
    bolt.color = Some(OWN_LOGO_COLOR);
    vec![bolt, drawing_text([7.5, 7.5], 5.0, OWN_LOGO_TEXT.into())]
}

/// Whether `mark` is part of EasyCraftEL's logotype.
fn is_own_logo(mark: &Mark) -> bool {
    (mark.tool == Tool::Text && mark.text == OWN_LOGO_TEXT) || (mark.tool == Tool::Path && mark.color == Some(OWN_LOGO_COLOR) && !mark.fills.is_empty())
}

/// EasyCraftEL's logotype in the box of a title block where EasyEL's name
/// ("FastEL / EasyEL") stands, the name and web address taken away.
fn own_logo_in(marks: &mut Vec<Mark>) {
    let anchors: Vec<(String, Pos2)> = marks
        .iter()
        .filter(|mark| mark.tool == Tool::Text && mark.text.trim() == DEFAULT_LOGO_TEXTS[0])
        .map(|mark| (mark.sheet.clone(), mark_bounds(mark).center()))
        .collect();
    for (sheet, anchor) in anchors {
        let segments: Vec<[Pos2; 2]> =
            marks.iter().filter(|mark| mark.sheet == sheet && mark.tool != Tool::Text).flat_map(|mark| geometry::shapes(mark).segments).collect();
        let height = marks
            .iter()
            .find(|mark| mark.sheet == sheet && mark.tool == Tool::Text && mark.text.trim() == DEFAULT_LOGO_TEXTS[0])
            .map_or(5.0, |mark| mark_bounds(mark).height().max(0.1));
        // The box is a few text heights big, whatever the drawing's scale.
        let area = cell_around(&segments, anchor).filter(|area| area.width() < height * 40.0 && area.height() < height * 20.0);
        let in_box = |mark: &Mark| area.map_or(mark_bounds(mark).center().distance(anchor) < height * 4.0, |area| area.contains(mark_bounds(mark).center()));
        marks.retain(|mark| !(mark.sheet == sheet && mark.tool == Tool::Text && DEFAULT_LOGO_TEXTS.contains(&mark.text.trim()) && in_box(mark)));
        let room = area.unwrap_or_else(|| egui::Rect::from_center_size(anchor, Vec2::new(height * 9.0, height * 2.0)));
        let mut logo = fitted_logo(&own_logo(), room, 1, 1, 80.0);
        for mark in &mut logo {
            mark.sheet.clone_from(&sheet);
        }
        marks.extend(logo);
    }
}

impl NewWizard {
    /// The frame folder EasyEL's guide lists for `kind`.
    fn folder(kind: commands::NewWizardKind) -> &'static str {
        match kind {
            commands::NewWizardKind::Installation => "IWizard/Extra/",
            commands::NewWizardKind::Sbf => "SBF/",
            commands::NewWizardKind::Evacuation => "Utrymning/",
        }
    }

    /// Frame files under `folder` with `extension`, in name order.
    fn files(folder: &str, extension: &str) -> Vec<String> {
        let mut names: Vec<String> = symbol_library::frame_files()
            .map(|(name, _)| name)
            .filter(|name| {
                name.to_lowercase().starts_with(&folder.to_lowercase())
                    && !name[folder.len()..].contains('/')
                    && name.to_lowercase().ends_with(extension)
            })
            .map(str::to_string)
            .collect();
        names.sort();
        names
    }

    fn new(kind: commands::NewWizardKind) -> Self {
        let frames = Self::files(Self::folder(kind), ".fct");
        let pick = |names: &[String], wanted: &str| {
            names.iter().find(|name| name.contains(wanted)).or(names.first()).cloned().unwrap_or_default()
        };
        let frame = match kind {
            commands::NewWizardKind::Installation => pick(&frames, "A3"),
            commands::NewWizardKind::Sbf => pick(&frames, "1021.1 - A3"),
            commands::NewWizardKind::Evacuation => pick(&frames, "Utrymningsplan A3"),
        };
        let (head, layers) = match kind {
            commands::NewWizardKind::Installation => {
                ("IWizard/Huvud/Standard$96.FCW".to_string(), "IWizard/Lager/Standard.lyr".to_string())
            }
            commands::NewWizardKind::Sbf => (String::new(), "SBF/SBF.lyr".to_string()),
            commands::NewWizardKind::Evacuation => (String::new(), "Utrymning/Utrymning.lyr".to_string()),
        };
        Self { kind, frame, head, layers, logo_rows: Default::default(), logo_file: String::new(), show_logo: false, scale: if kind == commands::NewWizardKind::Installation { 50 } else { 1 }, margin: 10.0 }
    }
}

/// A frame file's name as the guide shows it: no folder, extension or `$`-number.
fn frame_label(name: &str) -> String {
    let file = name.rsplit('/').next().unwrap_or(name);
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    stem.split('$').next().unwrap_or(stem).to_string()
}

struct NumberDialog {
    kind: NumberKind,
    fields: Vec<(&'static str, String)>,
}

/// The program's settings, kept in %APPDATA%\EasyCraftEL\settings.json.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    /// Vit bakgrund instead of the black drawing area.
    white_background: bool,
    /// Height of new texts.
    text_height: f32,
    /// Säkerhetskopiera automatiskt every so many minutes (0: never).
    autosave_minutes: u32,
    /// PDF in colour instead of black, and its line width in points.
    pdf_color: bool,
    pdf_line_width: f32,
    /// DXF in metres instead of millimetres, and the sheets as layers.
    dxf_metres: bool,
    dxf_sheet_layers: bool,
    /// Export: the objects' own colours kept, or everything black.
    dxf_colors: bool,
    /// Export: each page a file of its own, the page number after the name
    /// (Work001.dxf, Work002.dxf …).
    dxf_per_page: bool,
    /// Skrivarmarginal (guide and PDF): the space left round the drawing, in mm.
    print_margin: f32,
    /// Ritningsinställningar → Avstånd: how far out from the wall face wall symbols
    /// lock (mm), so a wire snaps to the symbol and not to the wall line.
    symbol_wall_offset: f32,
    /// Textregler: how each letter of the schematic symbols gets its name, and
    /// IEC dashes (`-K1`).
    text_rules: Vec<designations::TextRule>,
    designation_dash: bool,
    /// MCOLOR: the colour selected objects are marked with.
    selection_color: [u8; 3],
    /// DSTYLES: what dimensions look like (arrowheads, extension lines, text).
    dimension_style: geometry::DimStyle,
    /// Korsreferensernas utseende: blad, kolumn and rad in the ritram.
    reference_format: ReferenceFormat,
}

/// A page's ritram for references: its outline and the column and row markings
/// written along its top and left edges (centre, text).
#[derive(Clone, Debug)]
struct FrameAxes {
    area: egui::Rect,
    columns: Vec<(f32, String)>,
    rows: Vec<(f32, String)>,
}

impl Default for FrameAxes {
    fn default() -> Self {
        Self { area: egui::Rect::NOTHING, columns: Vec::new(), rows: Vec::new() }
    }
}

/// What a cross reference shows of where the other part is.
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
enum ReferenceFormat {
    #[default]
    Page,
    PageColumn,
    PageRow,
    PageColumnRow,
}

impl ReferenceFormat {
    const ALL: [Self; 4] = [Self::Page, Self::PageColumn, Self::PageRow, Self::PageColumnRow];
    /// Columns 0-9 across the ritram, rows A-F down it.
    const COLUMNS: f32 = 10.0;
    const ROWS: f32 = 6.0;

    fn label(self) -> &'static str {
        match self {
            Self::Page => "Blad (/3)",
            Self::PageColumn => "Blad och kolumn (/3.4)",
            Self::PageRow => "Blad och rad (/3B)",
            Self::PageColumnRow => "Blad, kolumn och rad (/3.4B)",
        }
    }

    /// The reference to `page`, with the column and row of `at` in that page's ritram:
    /// the frame's own markings (1-9 across, A-E down …) when it has them, else
    /// ten columns and six rows.
    fn text(self, page: impl std::fmt::Display, at: Pos2, frame: Option<&FrameAxes>) -> String {
        let Some(frame) = frame.filter(|frame| frame.area.width() > 0.0 && frame.area.height() > 0.0) else {
            return format!("/{page}");
        };
        let area = frame.area;
        let nearest = |marks: &[(f32, String)], value: f32| {
            marks.iter().min_by(|a, b| (a.0 - value).abs().total_cmp(&(b.0 - value).abs())).map(|(_, text)| text.clone())
        };
        let column = nearest(&frame.columns, at.x).unwrap_or_else(|| {
            ((((at.x - area.min.x) / area.width() * Self::COLUMNS).floor()).clamp(0.0, Self::COLUMNS - 1.0) as u32).to_string()
        });
        let row = nearest(&frame.rows, at.y).unwrap_or_else(|| {
            let row = (((at.y - area.min.y) / area.height() * Self::ROWS).floor()).clamp(0.0, Self::ROWS - 1.0) as u8;
            char::from(b'A' + row).to_string()
        });
        match self {
            Self::Page => format!("/{page}"),
            Self::PageColumn => format!("/{page}.{column}"),
            Self::PageRow => format!("/{page}{row}"),
            Self::PageColumnRow => format!("/{page}.{column}{row}"),
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            white_background: false,
            text_height: 16.0,
            autosave_minutes: 0,
            pdf_color: false,
            pdf_line_width: 0.5,
            dxf_metres: false,
            dxf_sheet_layers: true,
            dxf_colors: true,
            dxf_per_page: false,
            print_margin: 10.0,
            symbol_wall_offset: 50.0,
            text_rules: designations::default_rules(),
            designation_dash: false,
            selection_color: [255, 0, 255],
            dimension_style: geometry::DimStyle::default(),
            reference_format: ReferenceFormat::Page,
        }
    }
}

impl Settings {
    fn file() -> Option<std::path::PathBuf> {
        let base = std::env::var_os("APPDATA")?;
        Some(std::path::Path::new(&base).join("EasyCraftEL").join("settings.json"))
    }

    fn load() -> Self {
        Self::file()
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    fn save(&self) -> Result<(), String> {
        if cfg!(test) {
            // Tests never touch the user's settings.
            return Ok(());
        }
        let path = Self::file().ok_or("Hittar ingen mapp för inställningar")?;
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
        }
        let bytes = serde_json::to_vec_pretty(self).map_err(|error| error.to_string())?;
        std::fs::write(path, bytes).map_err(|error| error.to_string())
    }

    fn apply_theme(&self) {
        WHITE_PAPER.store(self.white_background, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Vit bakgrund (NEWOPT): the drawing colours follow it.
static WHITE_PAPER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn white_paper() -> bool {
    WHITE_PAPER.load(std::sync::atomic::Ordering::Relaxed)
}

/// The colour objects on the active sheet are drawn in.
fn ink() -> Color32 {
    if white_paper() { Color32::BLACK } else { DRAWING_GREEN }
}

/// Pointer texts and helper lines: black on white paper as in EasyEL, else yellow.
fn pointer_ink() -> Color32 {
    if white_paper() { Color32::BLACK } else { Color32::YELLOW }
}

fn paper() -> Color32 {
    if white_paper() { Color32::WHITE } else { Color32::BLACK }
}

fn dimmed() -> Color32 {
    if white_paper() { Color32::from_gray(175) } else { DIMMED_SHEET }
}

/// A saved drawing: its objects with the notes (ELNOTES), revision letter and
/// active sheet. Drawings saved before were a bare list of objects.
#[derive(Serialize, Deserialize)]
struct Document {
    marks: Vec<Mark>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    notes: String,
    #[serde(default)]
    revision: u8,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    active_sheet: String,
    /// EasyEL's own records from an opened FCW drawing (its field table), given back
    /// unchanged when the drawing is exported to FCW again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    easyel_data: Vec<Vec<u8>>,
    /// Infoga blad med index: the pages numbered after the page before them.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    indexed_pages: std::collections::BTreeMap<u32, char>,
}

impl Document {
    fn read(bytes: &[u8]) -> serde_json::Result<Self> {
        serde_json::from_slice(bytes).or_else(|error| {
            let marks: Vec<Mark> = serde_json::from_slice(bytes).map_err(|_| error)?;
            Ok(Self { marks, notes: String::new(), revision: 0, active_sheet: String::new(), easyel_data: Vec::new(), indexed_pages: Default::default() })
        })
    }
}

/// Drawing frames live on their own sheet: shown undimmed on every sheet of the
/// floor and not selectable by accident.
const FRAME_SHEET: &str = "Ritram";

/// Text in a revision cloud's or arrow's path, so RMOLNERASE can find them.
/// Line style of a stamledning (STAMLEDNING): a wire drawn thicker.
const TRUNK: &str = "stam";
/// Line style of a Markering område (OMRADE): a filled, see-through area.
const AREA: &str = "area";
/// Kopplingspunkt drawn as a kopplingsdosa (a ring) instead of a dot.
const JUNCTION_BOX: &str = "dosa";
/// The kinds of kopplingspunkt Ändra kopplingspunkt (INSTBYTKOPPL) switches between.
const JUNCTION_KINDS: [(&str, &str); 3] = [("", "Punkt"), (JUNCTION_BOX, "Kopplingsdosa"), ("ingen", "Ingen (tas bort)")];
const REVISION_TAG: &str = "RMOLN";

/// Sök (TFIND) and Sök och ersätt (TREPLACE).
struct FindDialog {
    find: String,
    replace: String,
    replacing: bool,
    scope: TextScope,
    matching: texts::Match,
    ignore_case: bool,
    /// Sök: every hit in the drawing (object, text, where), and the chosen row.
    results: Vec<((usize, Option<usize>), String, String)>,
    chosen: Option<usize>,
}

impl FindDialog {
    fn new(replacing: bool) -> Self {
        Self {
            find: String::new(),
            replace: String::new(),
            replacing,
            scope: TextScope { reach: Reach::Selected, no_contacts: true, ..TextScope::default() },
            matching: texts::Match::Whole,
            ignore_case: true,
            results: Vec::new(),
            chosen: None,
        }
    }
}

/// Omfattning: which texts Räkna upp and Ersätt text work on.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Reach {
    /// Välj enskilda texter: one click each (a rubber band shows the next).
    Pick,
    /// Valda objekt: the selection.
    Selected,
    Sheet,
    Drawing,
}

impl Reach {
    const ALL: [(Self, &'static str); 4] =
        [(Self::Pick, "Välj enskilda texter"), (Self::Selected, "Valda objekt"), (Self::Sheet, "Aktuellt blad"), (Self::Drawing, "Hela ritningen")];
}

/// Omfattning, Ändra (eltexter, CAD-texter, attribut) and Begränsningar.
#[derive(Clone, Copy, PartialEq, Debug)]
struct TextScope {
    reach: Reach,
    /// Eltexter: the texts of symbols.
    el: bool,
    /// CAD-texter: plain text objects.
    cad: bool,
    /// Attribut: texts that belong to other objects (title block fields, dimensions).
    attributes: bool,
    /// Ej kontaktnummer: leave the 13, 14 … of contacts and mirrors alone.
    no_contacts: bool,
    /// Kräv bokstav först.
    letter_first: bool,
}

impl Default for TextScope {
    fn default() -> Self {
        Self { reach: Reach::Pick, el: true, cad: true, attributes: false, no_contacts: false, letter_first: false }
    }
}

/// Importera DWG/DXF: the file's unit and whether each file gets a page of its own.
#[derive(Clone, Copy, PartialEq, Debug)]
struct ImportForm {
    /// Millimetres per drawing unit; 0 fits the drawing into the drawing area.
    unit: f64,
    one_page_each: bool,
}

impl Default for ImportForm {
    fn default() -> Self {
        Self { unit: 1.0, one_page_each: true }
    }
}

const IMPORT_UNITS: [(f64, &str); 5] =
    [(1.0, "Millimeter"), (10.0, "Centimeter"), (1000.0, "Meter"), (25.4, "Tum"), (0.0, "Anpassa till ritytan")];

/// The sheet imported objects on DXF layer 0 come to.
const IMPORT_SHEET: &str = "Importritning";

/// A DXF file's objects on `floor`: each DXF layer a sheet of its own, layer 0 on
/// Importritning.
/// A DXF or DWG file as DXF text: DWG drawings are read and turned into DXF.
fn cad_text(bytes: &[u8]) -> Result<String, &'static str> {
    if bytes.starts_with(b"AC10") {
        dwg::to_dxf(bytes)
    } else {
        Ok(String::from_utf8_lossy(bytes).into_owned())
    }
}

fn import_dxf_on(source: &str, unit: f64, floor: u32) -> Result<(Vec<Mark>, usize), &'static str> {
    let (mut marks, skipped) = dxf::import_with(source, unit)?;
    for mark in &mut marks {
        let layer = mark.sheet.trim();
        let layer = if layer.is_empty() || layer == "0" { IMPORT_SHEET } else { layer };
        mark.sheet = sheets::label(floor, layer);
    }
    Ok((marks, skipped))
}

/// Markera väggar/dörrar (INSTFLYTTA): the sheet the objects are moved to, Med
/// exempel (one click takes every object of the same sheet and colour) or Välj
/// objekt, and what has been picked.
#[derive(Clone, PartialEq, Debug)]
struct MoveToSheet {
    target: String,
    by_example: bool,
    picked: Vec<usize>,
}

/// Skriv ut, Sidintervall: every page, the one shown or those written as `1-3,5-12`.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum PrintRange {
    #[default]
    All,
    Current,
    Pages,
}

/// Skriv ut, Kabelnummer och X-nummer: as drawn, left out, or written as X-numbers.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum CableNumbers {
    #[default]
    Normal,
    Hidden,
    Translated,
}

/// Skriv ut: Svartvitt or Färg/gråskala, the pages, the cable numbers and a line
/// width per colour.
#[derive(Clone, PartialEq, Debug)]
struct PrintForm {
    color: bool,
    range: PrintRange,
    pages: String,
    cables: CableNumbers,
    /// Översätt's Tabell: `kabelnummer=X-nummer` rows.
    table: String,
    show_table: bool,
    /// Använd linjetjocklek: per colour (None: the drawing colour) whether it has a
    /// width of its own and the width in mm.
    widths: Vec<(Option<[u8; 3]>, bool, f32)>,
    /// Dela upp utskrift på flera papper (tiling): columns and rows.
    tiles: [u32; 2],
}

impl Default for PrintForm {
    fn default() -> Self {
        Self {
            color: false,
            range: PrintRange::All,
            pages: "1-3".into(),
            cables: CableNumbers::Normal,
            table: String::new(),
            show_table: false,
            widths: Vec::new(),
            tiles: [1, 1],
        }
    }
}

/// Tiling: the part of `bounds` that paper (`column`, `row`) of `columns` × `rows`
/// shows, reaching 5 % into its neighbours so nothing falls between two papers.
fn tile(bounds: egui::Rect, columns: u32, rows: u32, column: u32, row: u32) -> egui::Rect {
    let size = Vec2::new(bounds.width() / columns as f32, bounds.height() / rows as f32);
    let min = bounds.min + Vec2::new(size.x * column as f32, size.y * row as f32);
    egui::Rect::from_min_size(min, size).expand2(size * 0.05).intersect(bounds)
}

/// A plint's X-nummer and kabelnummer labels, kept in the mark's text so that
/// printing can hide or translate the cable number: `plintfält {"x":3,"cable":4}`.
const TERMINAL_TAG: &str = "plintfält ";

/// Kabelnummer och X-nummer at printing: a plint's cable number shown, left out, or
/// written as an X-number (Tabell's `kabel=X` row, else the plint's own X-nummer).
fn print_cables(mark: &Mark, mode: CableNumbers, table: &str) -> Mark {
    let mut mark = mark.clone();
    if mode == CableNumbers::Normal {
        return mark;
    }
    let Some(fields) = mark.text.strip_prefix(TERMINAL_TAG).and_then(|json| serde_json::from_str::<serde_json::Value>(json).ok())
    else {
        return mark;
    };
    let index = |key: &str| fields.get(key).and_then(serde_json::Value::as_u64).map(|value| value as usize);
    let Some(cable) = index("cable").filter(|&at| at < mark.labels.len()) else {
        return mark;
    };
    if mode == CableNumbers::Hidden {
        mark.labels.remove(cable);
        return mark;
    }
    let number = mark.labels[cable].text.trim().to_string();
    let row = table.lines().find_map(|line| {
        let (from, to) = line.split_once('=')?;
        from.trim().eq_ignore_ascii_case(&number).then(|| to.trim().to_string())
    });
    let own = index("x").and_then(|at| mark.labels.get(at)).map(|label| label.text.clone());
    if let Some(text) = row.or(own) {
        mark.labels[cable].text = text;
    }
    mark
}

/// Räkna upp värden: Åtgärd, the value, the search condition, Omfattning and the
/// group of digits it works on.
#[derive(Clone, PartialEq, Debug)]
struct CountUpForm {
    action: texts::CountAction,
    value: String,
    pattern: String,
    scope: TextScope,
    group: usize,
}

impl Default for CountUpForm {
    fn default() -> Self {
        Self { action: texts::CountAction::Increment, value: "1".into(), pattern: "*".into(), scope: TextScope::default(), group: 0 }
    }
}

/// Välj enskilda texter: what a click on a text does.
#[derive(Clone)]
enum TextPick {
    Count(CountUpForm),
    Replace { find: String, with: String, scope: TextScope, matching: texts::Match, ignore_case: bool },
}

/// A text of the drawing: the object, and which of its labels (None: its own text).
type TextSlot = (usize, Option<usize>);

/// Omfattning in Räkna upp and Ersätt text.
fn scope_reach(ui: &mut egui::Ui, scope: &mut TextScope) {
    ui.group(|ui| {
        ui.strong("Omfattning");
        for (reach, label) in Reach::ALL {
            ui.radio_value(&mut scope.reach, reach, label);
        }
    });
}

/// Ändra and Begränsningar in Räkna upp and Ersätt text.
fn scope_kinds(ui: &mut egui::Ui, scope: &mut TextScope) {
    ui.group(|ui| {
        ui.strong("Ändra");
        ui.checkbox(&mut scope.el, "Eltexter");
        ui.checkbox(&mut scope.cad, "CAD-texter");
        ui.checkbox(&mut scope.attributes, "Attribut");
    });
    ui.group(|ui| {
        ui.strong("Begränsningar");
        ui.checkbox(&mut scope.no_contacts, "Ej kontaktnummer");
        ui.add_enabled(false, egui::Checkbox::new(&mut true, "Kräv autoförslag"));
        ui.checkbox(&mut scope.letter_first, "Kräv bokstav först");
    });
}

/// Räkna, Räkna allt and Materiallista: counted symbols by name.
struct CountReport {
    title: String,
    rows: Vec<(String, usize)>,
}

/// A count as EasyEL's text window shows it: how many, then what.
fn count_text(rows: &[(String, usize)]) -> String {
    if rows.is_empty() {
        return "Inga symboler att räkna.".into();
    }
    let mut text = String::from("Klicka på T-ikonen uppe i vänstra hörnet\nför att spara eller skriva ut den här sidan.\n\n");
    for (name, count) in rows {
        text.push_str(&format!("{count:>5}  {name}\n"));
    }
    text
}

/// What a symbol is called in counts and the material list.
fn count_name(mark: &Mark) -> Option<String> {
    let name = match mark.tool {
        Tool::ImportedSymbol if !mark.text.is_empty() => return Some(mark.text.clone()),
        Tool::ImportedSymbol => "Symbol",
        Tool::Lamp => "Armatur",
        Tool::Outlet => "Uttag",
        Tool::Switch => "Strömbrytare",
        Tool::ThreePhaseOutlet => "Trefasuttag",
        Tool::PhoneOutlet => "Teleuttag",
        Tool::Junction => "Kopplingsdosa",
        Tool::Resistor => "Resistor",
        Tool::Capacitor => "Kondensator",
        _ => return None,
    };
    Some(name.into())
}

/// A symbol in the material list: its name with its märkning (Märk symbol), so
/// marked symbols are listed by their marking.
fn material_name(mark: &Mark) -> Option<String> {
    let name = count_name(mark)?;
    let marking: Vec<&str> = mark.labels.iter().map(|label| label.text.trim()).filter(|text| !text.is_empty()).collect();
    Some(if marking.is_empty() { name } else { format!("{name} ({})", marking.join(", ")) })
}

/// "Byt aktivt blad": the chosen symbol belongs on other sheets than the active one.
struct SheetWarning {
    symbol: String,
    recommended: Vec<String>,
    /// The sheet picked in the list "Rekommenderade blad".
    picked: usize,
}

const DEFAULT_SHEET: &str = "Stomme";

struct TextDialog {
    anchor: [f32; 2],
    existing: Option<usize>,
    value: String,
    frame: TextFrame,
}

/// A written text being placed: SHIFT turns it, CTRL scales it about where it stood.
#[derive(Clone)]
struct TextPlacing {
    mark: Mark,
    /// The point held while turning or scaling, the pointer's distance from it then,
    /// and the height then.
    hold: Option<([f32; 2], f32, f32)>,
}

impl TextPlacing {
    /// Follows the pointer; with SHIFT the text turns towards it (15° steps, free with
    /// CTRL too), with CTRL alone it grows and shrinks with the distance.
    fn follow(&mut self, pointer: [f32; 2], shift: bool, ctrl: bool) {
        let height = (self.mark.end[1] - self.mark.start[1]).abs();
        if !shift && !ctrl {
            self.hold = None;
            self.move_to(pointer);
            return;
        }
        let (anchor, distance, held_height) = *self.hold.get_or_insert_with(|| {
            let start = self.mark.start;
            (start, Pos2::from(pointer).distance(Pos2::from(start)).max(1e-3), height)
        });
        let reach = Pos2::from(pointer) - Pos2::from(anchor);
        if shift {
            if reach.length() > 1e-3 {
                let degrees = (-reach.y).atan2(reach.x).to_degrees().rem_euclid(360.0);
                self.mark.angle = if ctrl { degrees } else { ((degrees / 15.0).round() * 15.0).rem_euclid(360.0) };
            }
        } else {
            self.set_height((held_height * reach.length() / distance).max(1e-3));
        }
    }

    fn move_to(&mut self, at: [f32; 2]) {
        let size = Vec2::from(self.mark.end) - Vec2::from(self.mark.start);
        self.mark.start = at;
        self.mark.end = (Pos2::from(at) + size).into();
    }

    fn set_height(&mut self, height: f32) {
        let mut text = drawing_text(self.mark.start, height, std::mem::take(&mut self.mark.text));
        text.angle = self.mark.angle;
        text.color = self.mark.color;
        self.mark = text;
    }
}

/// Redigera text (F9): the text or symbol text (also an empty one, to fill in) whose
/// insertion point is nearest `point`: object index, label index and the point.
fn nearest_text(marks: &[Mark], point: Pos2, shown: impl Fn(&Mark) -> bool) -> Option<(usize, Option<usize>, Pos2)> {
    let mut best: Option<(f32, (usize, Option<usize>, Pos2))> = None;
    for (index, mark) in marks.iter().enumerate().filter(|(_, mark)| shown(mark)) {
        let mut consider = |label: Option<usize>, at: Pos2| {
            let distance = at.distance_sq(point);
            if best.is_none_or(|(nearest, _)| distance < nearest) {
                best = Some((distance, (index, label, at)));
            }
        };
        if mark.tool == Tool::Text {
            consider(None, Pos2::from(mark.start));
        }
        if matches!(mark.tool, Tool::ImportedSymbol | Tool::Path) && mark.text != REVISION_TAG {
            for (which, label) in mark.labels.iter().enumerate() {
                consider(Some(which), Pos2::from(mark.start) + Vec2::from(label.start));
            }
        }
    }
    best.map(|(_, found)| found)
}

/// Importera skannad bild puts the picture on this sheet, as EasyEL does.
const SCAN_SHEET: &str = "Skannad";
/// Visa endast symboler (LARMOR) draws the symbols this much bigger.
const SYMBOLS_ONLY_SCALE: f32 = 1.6;

/// A symbol drawn bigger about its insertion point (Visa endast symboler).
fn enlarged_symbol(mark: &Mark, factor: f32) -> Mark {
    let mut big = mark.clone();
    let at = Pos2::from(mark.start);
    geometry::transform(&mut big, &|p: Pos2| at + (p - at) * factor, factor);
    big
}

/// Infoga/ta bort blad.
#[derive(Clone, PartialEq, Debug)]
enum PageOperation {
    After,
    Before,
    Delete,
    /// Töm: the pages emptied, the others stay where they are.
    Clear(Vec<u32>),
    /// Infoga blad med index: 'A' gives 2A, 2B …, '.' gives 2.1, 2.2 …
    Indexed(char),
}

/// How page `page` is numbered when some pages are indexed: the plain pages count
/// 1, 2, 3 …; an indexed page takes the number before it with a letter or `.n`.
fn page_name(indexed: &std::collections::BTreeMap<u32, char>, page: u32) -> String {
    if indexed.is_empty() {
        return page.to_string();
    }
    let (mut number, mut index) = (0u32, 0u32);
    for at in 1..=page {
        if indexed.contains_key(&at) {
            index += 1;
        } else {
            number += 1;
            index = 0;
        }
    }
    match indexed.get(&page) {
        None => number.to_string(),
        Some('.') => format!("{number}.{index}"),
        Some(_) => {
            let letter = char::from(b'A' + ((index.max(1) - 1) % 26) as u8);
            format!("{number}{letter}")
        }
    }
}

/// Töm flera blad: `1-3,5,8-12` as page numbers.
fn page_list(text: &str) -> Vec<u32> {
    let mut pages = Vec::new();
    for part in text.split(',') {
        let part = part.trim();
        match part.split_once('-') {
            Some((from, to)) => {
                if let (Ok(from), Ok(to)) = (from.trim().parse::<u32>(), to.trim().parse::<u32>()) {
                    pages.extend(from.min(to)..=from.max(to).min(from.min(to) + 999));
                }
            }
            None => pages.extend(part.parse::<u32>().ok()),
        }
    }
    pages.sort_unstable();
    pages.dedup();
    pages
}

/// Ritningshuvud: which pages a field's text is written on.
#[derive(Clone, Copy, PartialEq, Debug)]
enum HeadScope {
    All,
    Current,
    Group,
}

/// Style of a title block text that belongs to one sheet only, followed by its caption.
const SHEET_HEAD: &str = "rithvd:";

/// Text med rektangel / cirkel: EasyEL's default for the fewest characters a frame fits.
const BALL_MIN_CHARS: usize = 4;

/// The frame round a text with a ring: a circle when the text is no longer than
/// `min_chars`, else a rectangle at least `min_chars` wide; and the white area that
/// covers what is under it (Vit bakgrund).
fn ball_frame(text: &Mark, min_chars: usize) -> (Mark, Mark) {
    let height = (text.end[1] - text.start[1]).abs();
    let chars = text.text.chars().count();
    let width = chars.max(min_chars) as f32 * height * 0.6;
    let pad = height * 0.3;
    // Centred on the text as written; wider frames grow equally both ways.
    let written = egui::Rect::from_two_pos(text.start.into(), text.end.into());
    let bounds = egui::Rect::from_center_size(written.center(), Vec2::new(width.max(written.width()), height));
    let outline: Vec<Pos2> = if chars <= min_chars {
        let radius = bounds.width().max(bounds.height()) / 2.0 + pad;
        (0..48)
            .map(|i| {
                let (sin, cos) = (i as f32 * std::f32::consts::TAU / 48.0).sin_cos();
                bounds.center() + Vec2::new(cos, sin) * radius
            })
            .collect()
    } else {
        let box_ = bounds.expand(pad);
        vec![box_.left_top(), box_.right_top(), box_.right_bottom(), box_.left_bottom()]
    };
    let frame = if chars <= min_chars {
        let radius = outline[0].x - bounds.center().x;
        Mark::new(Tool::Circle, bounds.center().into(), (bounds.center() + Vec2::new(radius, 0.0)).into())
    } else {
        let mut closed: Vec<[f32; 2]> = outline.iter().map(|&p| p.into()).collect();
        closed.push(closed[0]);
        drawing_path(&closed).unwrap_or_else(|| Mark::new(Tool::Path, text.start, text.start))
    };
    let anchor = outline[0];
    let mut cover = Mark::new(Tool::Path, anchor.into(), anchor.into());
    cover.fills = vec![outline.iter().map(|&p| (p - anchor).into()).collect()];
    cover.style = "mask".into();
    (frame, cover)
}

/// Flytta / Kopiera with the objects on the pointer: which, where they were taken
/// hold of (None: asked first), and whether they are copied.
#[derive(Clone, Debug)]
struct Carry {
    indices: Vec<usize>,
    grab: Option<Pos2>,
    copy: bool,
}

/// Fyll i text on a list template: the list object, the row (1 = first under the
/// headers), the column headers and the fields.
#[derive(Clone)]
struct ListFill {
    index: usize,
    row: usize,
    headers: Vec<String>,
    values: Vec<String>,
}

/// Skapa kontaktorspegel: the quick choice, or (Allmän) the rows themselves.
#[derive(Clone, Default)]
struct MirrorForm {
    quick: apparatus::QuickMirror,
    general: Option<Vec<apparatus::MirrorRow>>,
}

/// Matningar and korsreferens linje: symbols that are named as lines, not components.
#[derive(Clone, Copy, PartialEq, Debug)]
enum FeedKind {
    /// Inkommande matning: its phase lines start as 0L1.
    Source,
    /// Matningslinjer continued on a later sheet (3 fas linjer xxL1, manöverlinjer).
    Line,
    /// Korsreferens linje: a wire continued on another sheet.
    Reference,
}

/// The feed kind of a placed symbol, from the symbol's file name.
fn feed_kind(symbol: &str) -> Option<FeedKind> {
    let stem = symbol.split(" · ").next().unwrap_or(symbol).trim().to_lowercase();
    if stem == "hanvsign" {
        Some(FeedKind::Reference)
    } else if stem.ends_with("linj") || stem.ends_with("ltxt") || stem.ends_with("fri") || stem.contains("v_fri") {
        Some(FeedKind::Line)
    } else if ["3fasmat", "3mat", "3effmat", "4effmat", "mat3"].iter().any(|start| stem.starts_with(start)) {
        Some(FeedKind::Source)
    } else {
        None
    }
}

/// What the text dialog's text becomes besides a text.
#[derive(Clone, Copy, PartialEq)]
enum TextFrame {
    Plain,
    /// TBALLINST: a ring round short texts, a rectangle round longer ones.
    Ball,
    /// INSTMARKSYM: a label of the symbol at this index (moves with it).
    SymbolLabel(usize),
    /// F9 on a symbol's text: label `.1` of the symbol at index `.0`.
    Label(usize, usize),
    /// LANGDEP: the other language of the text at this index.
    OtherLanguage(usize),
}

fn drawing_text(anchor: [f32; 2], height: f32, text: String) -> Mark {
    let width = text.chars().count() as f32 * height * 0.6;
    let mut mark = Mark::new(Tool::Text, anchor, [anchor[0] + width, anchor[1] - height]);
    mark.text = text;
    mark
}

/// A copy of `mark` turned `degrees` counter-clockwise (as seen on screen) about
/// `centre`.
fn rotated(mark: &Mark, centre: Pos2, degrees: f32) -> Mark {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let mut mark = mark.clone();
    geometry::transform(
        &mut mark,
        &|p: Pos2| {
            let v = p - centre;
            centre + Vec2::new(v.x * cos + v.y * sin, -v.x * sin + v.y * cos)
        },
        1.0,
    );
    mark
}

/// A symbol's size and form: drawn out from its insertion point upwards (a wall
/// symbol) or centred on it (a room symbol).
fn symbol_shape(segments: &[[[f32; 2]; 2]]) -> (f32, bool, bool) {
    let (mut low, mut high) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    for p in segments.iter().flatten() {
        low = low.min(Vec2::from(*p));
        high = high.max(Vec2::from(*p));
    }
    if segments.is_empty() {
        return (1.0, false, false);
    }
    let size = (high - low).max_elem().max(1.0);
    let one_sided = high.y.abs() < size * 0.02 && low.y < -size * 0.2;
    let centred = (high.y + low.y).abs() < size * 0.05 && (high.x + low.x).abs() < size * 0.05;
    (size, one_sided, centred)
}

/// Egna -> Skapa (spara) ny symbol: what is drawn, relative to its handle, kept
/// as `Namn.json` in the folder for own symbols.
#[derive(Clone, Serialize, Deserialize, Default)]
struct OwnSymbol {
    name: String,
    segments: Vec<[[f32; 2]; 2]>,
    #[serde(default)]
    labels: Vec<SymbolLabel>,
    #[serde(default)]
    fills: Vec<Vec<[f32; 2]>>,
    /// Symbolen är en logotyp: put into a box of the frame instead of placed.
    #[serde(default)]
    logo: bool,
    /// A logotype's own objects (pictures and texts as they are), relative to the handle.
    #[serde(default)]
    marks: Vec<Mark>,
}

/// Skapa (spara) ny symbol: the name, the submenu (empty: straight in Egna) and a
/// new submenu to make.
#[derive(Clone, Default, Debug, PartialEq)]
struct OwnSymbolForm {
    name: String,
    submenu: String,
    new_submenu: String,
    logo: bool,
    /// The objects that make up the symbol, once OK has been clicked.
    indices: Vec<usize>,
}

/// A symbol name as a file name: - * : / \ and . become _.
fn symbol_file_name(name: &str) -> String {
    name.trim().chars().map(|c| if matches!(c, '-' | '*' | ':' | '/' | '\\' | '.') { '_' } else { c }).collect()
}

/// The objects `marks` as one symbol held at `handle`: lines, circles as
/// polygons, texts as the symbol's texts and filled areas.
fn own_symbol(name: &str, marks: &[&Mark], handle: Pos2) -> OwnSymbol {
    let mut symbol = OwnSymbol { name: name.to_string(), ..OwnSymbol::default() };
    let at = |p: Pos2| -> [f32; 2] { (p - handle).into() };
    for mark in marks {
        let shapes = geometry::shapes(mark);
        symbol.segments.extend(shapes.segments.iter().map(|&[a, b]| [at(a), at(b)]));
        for &(centre, radius) in &shapes.circles {
            let point = |step: usize| {
                let angle = std::f32::consts::TAU * step as f32 / 24.0;
                at(centre + Vec2::new(angle.cos(), angle.sin()) * radius)
            };
            symbol.segments.extend((0..24).map(|step| [point(step), point(step + 1)]));
        }
        for (start, height, text) in &shapes.texts {
            let width = text.lines().map(|line| line.chars().count()).max().unwrap_or(0) as f32 * height * 0.6;
            let start = at(*start);
            symbol.labels.push(SymbolLabel { start, end: [start[0] + width, start[1] - height], text: text.clone() });
        }
        symbol.fills.extend(shapes.fills.iter().map(|outline| outline.iter().map(|&p| at(p)).collect()));
    }
    symbol
}

/// The sheet logotypes are put on, one per page.
const LOGO_SHEET: &str = "Logotyp";

/// Sätta in logotyp: where in its box (0 left/top, 1 middle, 2 right/bottom), how
/// much of the box it may take (%), and whether the box is a cell of the frame
/// (clicked) or a window.
#[derive(Clone)]
struct LogoForm {
    symbol: OwnSymbol,
    horizontal: u8,
    vertical: u8,
    size: f32,
    by_window: bool,
    /// The window's first corner, once given.
    corner: Option<Pos2>,
}

/// The cell of the frame around `at`: the nearest lines above, below, left and
/// right of it that pass it.
fn cell_around(segments: &[[Pos2; 2]], at: Pos2) -> Option<egui::Rect> {
    let (mut top, mut bottom, mut left, mut right) = (f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY);
    for &[a, b] in segments {
        if (a.y - b.y).abs() < 0.01 && a.x.min(b.x) <= at.x && at.x <= a.x.max(b.x) {
            if a.y < at.y {
                top = top.max(a.y);
            } else if a.y > at.y {
                bottom = bottom.min(a.y);
            }
        } else if (a.x - b.x).abs() < 0.01 && a.y.min(b.y) <= at.y && at.y <= a.y.max(b.y) {
            if a.x < at.x {
                left = left.max(a.x);
            } else if a.x > at.x {
                right = right.min(a.x);
            }
        }
    }
    [top, bottom, left, right]
        .iter()
        .all(|value| value.is_finite())
        .then(|| egui::Rect::from_min_max(Pos2::new(left, top), Pos2::new(right, bottom)))
}

/// The logotype's objects fitted into `area`: no more than `size` % of it either
/// way, placed by `horizontal` and `vertical`.
fn fitted_logo(marks: &[Mark], area: egui::Rect, horizontal: u8, vertical: u8, size: f32) -> Vec<Mark> {
    let Some(bounds) = marks.iter().map(mark_bounds).reduce(egui::Rect::union) else {
        return Vec::new();
    };
    let room = area.size() * (size / 100.0).clamp(0.01, 1.0);
    let scale = (room.x / bounds.width().max(1e-3)).min(room.y / bounds.height().max(1e-3));
    let fitted = bounds.size() * scale;
    let spare = area.size() - fitted;
    let corner = area.min + Vec2::new(spare.x * f32::from(horizontal.min(2)) / 2.0, spare.y * f32::from(vertical.min(2)) / 2.0);
    marks
        .iter()
        .map(|mark| {
            let mut mark = mark.clone();
            geometry::transform(&mut mark, &|p: Pos2| corner + (p - bounds.min) * scale, scale);
            mark
        })
        .collect()
}

/// Benämning ventil (pneumatik): the component(s) in the circuit diagram the texts
/// come from, Bistabil for a valve with two, and the texts to place.
#[derive(Clone, Default)]
struct ValveText {
    names: [String; 2],
    bistable: bool,
    /// The texts of each name: the name first, then its other texts.
    rows: [Vec<String>; 2],
}

/// Benämning ventil's text height and row pitch, as the circuit diagram's texts.
const VALVE_TEXT: (f32, f32) = (2.5, 3.5);

/// Anteckningar: the notes of a drawing are kept in one text, apart by this line.
const NOTE_SEPARATOR: &str = "\n\u{1e}\n";

/// The drawing's notes, one per entry.
fn split_notes(notes: &str) -> Vec<String> {
    if notes.is_empty() {
        return Vec::new();
    }
    notes.split(NOTE_SEPARATOR).map(str::to_string).collect()
}

/// Ändra -> Rotera: the objects and the point they turn about, once given.
struct Turn {
    indices: Vec<usize>,
    pivot: Option<Pos2>,
}

/// Att ange koordinater: `x,y` from origo, `@dx,dy` from the last point and
/// `<vinkel,sträcka` (degrees counter-clockwise from the X axis) from it, with Y
/// upwards as in EasyEL; each value may be a calculation. In the drawing's
/// coordinates (Y downwards).
fn typed_coordinate(text: &str, last: Option<[f32; 2]>) -> Option<[f32; 2]> {
    let text = text.trim();
    let (relative, polar, rest) = match text.chars().next()? {
        '@' => (true, false, &text[1..]),
        '<' => (true, true, &text[1..]),
        _ => (false, false, text),
    };
    let (a, b) = rest.split_once(',')?;
    let value = |part: &str| calculate(part).ok().map(|value| value as f32).filter(|value| value.is_finite());
    let (a, b) = (value(a)?, value(b)?);
    let (dx, dy) = if polar {
        let angle = a.to_radians();
        (b * angle.cos(), b * angle.sin())
    } else {
        (a, b)
    };
    let base = if relative { last.unwrap_or([0.0, 0.0]) } else { [0.0, 0.0] };
    Some([base[0] + dx, base[1] - dy])
}

/// Dra linjer, Ctrl+Shift-klick: the line hops over the one it crosses at `at` in a
/// half circle, going on in the direction it came from.
fn jump_arc(from: [f32; 2], at: [f32; 2], radius: f32) -> Vec<[f32; 2]> {
    let (from, at) = (Pos2::from(from), Pos2::from(at));
    let along = (at - from).normalized();
    if !along.x.is_finite() || from.distance(at) <= radius {
        return vec![at.into()];
    }
    // Over the crossing line: upwards on a line drawn to the right.
    let side = Vec2::new(along.y, -along.x);
    (0..=8)
        .map(|step| {
            let angle = std::f32::consts::PI * (1.0 - step as f32 / 8.0);
            (at + along * radius * angle.cos() + side * radius * angle.sin()).into()
        })
        .collect()
}

/// The radius of a hop over a crossing line.
const JUMP_RADIUS: f32 = 1.5;

fn drawing_path(points: &[[f32; 2]]) -> Option<Mark> {
    let &anchor = points.first()?;
    let mut mark = Mark::new(Tool::Path, anchor, anchor);
    mark.segments = points
        .windows(2)
        .filter_map(|pair| {
            (pair[0] != pair[1]).then(|| {
                [pair[0], pair[1]].map(|point| [point[0] - anchor[0], point[1] - anchor[1]])
            })
        })
        .collect();
    (!mark.segments.is_empty()).then_some(mark)
}

/// FastCAD's colour numbers as the menus use them (INKOPPLINGSLEDNINGOPT;11;…).
/// EasyEL's 256 FastCAD colours as measured on screen (0 and 17 black, 15 white).
const FASTCAD_PALETTE: [[u8; 3]; 256] = [
    [0, 0, 0], [0, 255, 0], [224, 0, 0], [0, 0, 255],
    [255, 255, 0], [0, 255, 255], [255, 0, 255], [175, 0, 255],
    [255, 103, 0], [104, 136, 255], [248, 152, 88], [168, 72, 0],
    [136, 136, 56], [0, 104, 56], [96, 96, 96], [255, 255, 255],
    [240, 240, 240], [0, 0, 0], [160, 160, 160], [255, 248, 224],
    [0, 128, 128], [232, 118, 64], [103, 128, 150], [80, 158, 101],
    [177, 64, 61], [168, 74, 121], [64, 128, 128], [67, 147, 190],
    [128, 128, 192], [255, 240, 189], [86, 171, 171], [0, 255, 0],
    [37, 22, 11], [55, 33, 16], [73, 44, 21], [91, 55, 26],
    [109, 66, 31], [127, 77, 36], [145, 88, 41], [163, 99, 46],
    [173, 116, 69], [183, 133, 92], [193, 150, 115], [203, 167, 138],
    [213, 184, 161], [223, 201, 184], [233, 218, 207], [243, 235, 230],
    [8, 10, 59], [11, 11, 87], [14, 12, 115], [17, 13, 143],
    [20, 14, 171], [23, 15, 199], [26, 16, 227], [29, 17, 255],
    [54, 43, 255], [79, 69, 255], [104, 95, 255], [129, 121, 255],
    [154, 147, 255], [179, 173, 255], [204, 199, 255], [229, 225, 255],
    [3, 55, 59], [4, 79, 87], [5, 103, 115], [6, 127, 143],
    [7, 151, 171], [8, 175, 199], [9, 199, 227], [10, 223, 255],
    [37, 226, 255], [64, 229, 255], [91, 232, 255], [118, 235, 255],
    [145, 238, 255], [172, 241, 255], [199, 244, 255], [226, 247, 255],
    [6, 46, 23], [8, 68, 34], [10, 90, 45], [12, 112, 56],
    [14, 134, 67], [16, 156, 78], [18, 178, 89], [20, 200, 100],
    [46, 206, 117], [72, 212, 134], [98, 218, 151], [124, 224, 168],
    [150, 230, 185], [176, 236, 202], [202, 242, 219], [228, 248, 236],
    [10, 57, 7], [15, 85, 9], [20, 113, 11], [25, 141, 13],
    [30, 169, 15], [35, 197, 17], [40, 225, 19], [45, 253, 21],
    [68, 253, 47], [91, 253, 73], [114, 253, 99], [137, 253, 125],
    [160, 253, 151], [183, 253, 177], [206, 253, 203], [229, 253, 229],
    [45, 58, 12], [67, 86, 15], [89, 114, 18], [111, 142, 21],
    [133, 170, 24], [155, 198, 27], [177, 226, 30], [199, 254, 33],
    [205, 254, 57], [211, 254, 81], [217, 254, 105], [223, 254, 129],
    [229, 254, 153], [235, 254, 177], [241, 254, 201], [247, 254, 225],
    [59, 55, 9], [87, 80, 12], [115, 105, 15], [143, 130, 18],
    [171, 155, 21], [199, 180, 24], [227, 205, 27], [255, 230, 30],
    [255, 232, 55], [255, 234, 80], [255, 236, 105], [255, 238, 130],
    [255, 240, 155], [255, 242, 180], [255, 244, 205], [255, 246, 230],
    [58, 29, 4], [86, 40, 6], [114, 51, 8], [142, 62, 10],
    [170, 73, 12], [198, 84, 14], [226, 95, 16], [254, 106, 18],
    [254, 122, 44], [254, 138, 70], [254, 154, 96], [254, 170, 122],
    [254, 186, 148], [254, 202, 174], [254, 218, 200], [254, 234, 227],
    [58, 3, 3], [86, 4, 3], [114, 5, 3], [142, 6, 3],
    [170, 7, 3], [198, 8, 3], [226, 9, 3], [254, 10, 3],
    [254, 37, 31], [254, 64, 59], [254, 91, 87], [254, 118, 115],
    [254, 145, 143], [254, 172, 171], [254, 199, 199], [254, 226, 227],
    [58, 7, 29], [86, 7, 41], [114, 7, 53], [142, 7, 65],
    [170, 7, 77], [198, 7, 89], [226, 7, 101], [254, 7, 113],
    [254, 34, 128], [254, 61, 143], [254, 88, 158], [254, 115, 173],
    [254, 142, 188], [254, 169, 203], [254, 196, 218], [254, 223, 233],
    [58, 4, 43], [86, 6, 63], [114, 8, 83], [142, 10, 103],
    [170, 12, 123], [198, 14, 143], [226, 16, 163], [254, 18, 183],
    [254, 44, 191], [254, 70, 199], [254, 96, 207], [254, 122, 215],
    [254, 148, 223], [254, 174, 231], [254, 200, 239], [254, 226, 247],
    [230, 0, 0], [34, 139, 94], [0, 158, 40], [34, 128, 178],
    [230, 212, 51], [213, 210, 213], [222, 208, 159], [153, 153, 153],
    [255, 212, 168], [255, 127, 0], [200, 254, 249], [255, 199, 241],
    [209, 218, 180], [114, 130, 64], [209, 193, 225], [102, 66, 138],
    [239, 166, 103], [166, 87, 17], [127, 159, 255], [255, 241, 199],
    [255, 191, 0], [255, 148, 0], [18, 56, 73], [39, 104, 123],
    [219, 244, 255], [134, 141, 144], [206, 211, 213], [202, 114, 255],
    [212, 141, 255], [222, 168, 255], [232, 195, 255], [255, 222, 242],
    [28, 28, 28], [40, 40, 40], [52, 52, 52], [64, 64, 64],
    [76, 76, 76], [88, 88, 88], [100, 100, 100], [112, 112, 112],
    [127, 127, 127], [142, 142, 142], [157, 157, 157], [172, 172, 172],
    [187, 187, 187], [202, 202, 202], [217, 217, 217], [232, 232, 232],
];

/// The RGB colour of a FastCAD colour number, as EasyEL shows it.
fn fastcad_color(number: u16) -> [u8; 3] {
    FASTCAD_PALETTE.get(usize::from(number)).copied().unwrap_or([128, 128, 128])
}

/// A path through absolute `segments`, anchored at the first point.
fn segments_mark(segments: &[[Pos2; 2]]) -> Option<Mark> {
    let anchor = segments.first()?[0];
    let mut mark = Mark::new(Tool::Path, anchor.into(), anchor.into());
    mark.segments = segments
        .iter()
        .map(|[p, q]| [(*p - anchor).into(), (*q - anchor).into()])
        .collect();
    Some(mark)
}

/// A path's segments in drawing coordinates.
fn absolute_segments(mark: &Mark) -> Vec<[Pos2; 2]> {
    let anchor = Pos2::from(mark.start);
    match mark.tool {
        Tool::Path => mark
            .segments
            .iter()
            .map(|[p, q]| [anchor + Vec2::from(*p), anchor + Vec2::from(*q)])
            .collect(),
        Tool::Wire | Tool::Wall => vec![[anchor, Pos2::from(mark.end)]],
        _ => Vec::new(),
    }
}

/// Segments joined end to start into polylines.
fn chains(segments: &[[Pos2; 2]]) -> Vec<Vec<Pos2>> {
    let mut chains: Vec<Vec<Pos2>> = Vec::new();
    for &[p, q] in segments {
        match chains.last_mut() {
            Some(chain) if chain.last().is_some_and(|last| last.distance(p) < 1e-3) => chain.push(q),
            _ => chains.push(vec![p, q]),
        }
    }
    chains
}

impl Studio {
    /// Kanalisation fäster mot redan ritad kanalisation: the middle of a cross line
    /// as wide as the channel (an end, or a rung of a stege) near `here`.
    fn channel_join(&self, here: Pos2, width: f32) -> Option<Pos2> {
        self.marks
            .iter()
            .filter(|mark| mark.tool == Tool::Path && self.on_active_sheet(mark))
            .flat_map(|mark| {
                let at = Pos2::from(mark.start);
                mark.segments.iter().map(move |[a, b]| (at + Vec2::from(*a), at + Vec2::from(*b)))
            })
            .filter(|(a, b)| (a.distance(*b) - width).abs() < 1.0)
            .map(|(a, b)| a.lerp(b, 0.5))
            .filter(|middle| middle.distance(here) <= width)
            .min_by(|p, q| p.distance(here).total_cmp(&q.distance(here)))
    }
}

/// Kanalisation (INSTKANAL) along the centre line.
fn channel_mark(centre: &[Pos2], width: f32) -> Option<Mark> {
    channel_mark_of(centre, width, 1)
}

/// A channel of `kind` (see `CHANNEL_KINDS`) along `centre`.
fn channel_mark_of(centre: &[Pos2], width: f32, kind: usize) -> Option<Mark> {
    let &anchor = centre.first()?;
    let mut mark = Mark::new(Tool::Path, anchor.into(), anchor.into());
    mark.segments = geometry::channel_kind(centre, width, kind)
        .into_iter()
        .map(|segment| segment.map(|p| (p - anchor).into()))
        .collect();
    (!mark.segments.is_empty()).then_some(mark)
}

/// Markering område (OMRADE): a closed, filled outline.
fn area_mark(corners: &[[f32; 2]]) -> Option<Mark> {
    area_mark_with(corners, &AreaSettings::default()).map(|mut mark| {
        mark.color = None;
        mark
    })
}

/// Markering område with the Område dialog's fill: a coloured area, a hatched one or
/// a wide line round it, `gap` in from the edge (out from it when the corners were
/// clicked the other way round than the dialog says).
fn area_mark_with(corners: &[[f32; 2]], settings: &AreaSettings) -> Option<Mark> {
    if corners.len() < 3 {
        return None;
    }
    let points: Vec<Pos2> = corners.iter().map(|&p| Pos2::from(p)).collect();
    let color = Some(fastcad_color(settings.color));
    match settings.fill {
        AreaFill::Solid => {}
        AreaFill::Hatched => {
            let mut segments: Vec<[Pos2; 2]> = (0..points.len()).map(|i| [points[i], points[(i + 1) % points.len()]]).collect();
            segments.extend(geometry::hatch(&points, AREA_HATCH, 45.0));
            let mut mark = segments_mark(&segments)?;
            mark.color = color;
            return Some(mark);
        }
        AreaFill::Line => {
            let inside = geometry::clockwise(&points) == settings.clockwise;
            let along = settings.gap + settings.width / 2.0;
            // The inside is on the right of a clockwise outline.
            let distance = if geometry::clockwise(&points) == inside { along } else { -along };
            let mut band = geometry::offset_outline(&points, distance);
            band.push(band[0]);
            let closed: Vec<[f32; 2]> = band.iter().map(|&p| p.into()).collect();
            let mut mark = drawing_path(&closed)?;
            mark.pen = settings.width;
            mark.color = color;
            return Some(mark);
        }
    }
    let mut closed = corners.to_vec();
    closed.push(corners[0]);
    let mut mark = drawing_path(&closed)?;
    let anchor = Vec2::from(mark.start);
    mark.fills = vec![corners.iter().map(|&p| (Pos2::from(p) - anchor).into()).collect()];
    mark.style = AREA.into();
    mark.color = color;
    Some(mark)
}

#[cfg(test)]
#[test]
fn duplicate_retains_paths_through_undo_and_redo() {
    let mark = drawing_path(&[[60., 40.], [80., 40.], [80., 80.]]).unwrap();
    let mut studio = Studio {
        marks: vec![mark],
        selected: Some(0),
        ..Studio::default()
    };
    studio.duplicate_selection();
    assert_eq!(studio.marks[1].start, [80., 60.]);
    assert_eq!(studio.marks[1].segments, studio.marks[0].segments);
    studio.undo();
    assert_eq!(studio.marks.len(), 1);
    studio.redo();
    assert_eq!(studio.marks.len(), 2);
    studio.undo();
    studio.checkpoint();
    studio.redo();
    assert_eq!(studio.marks.len(), 1);
}

#[cfg(test)]
#[test]
fn drawn_path_uses_one_anchor_and_retains_open_end() {
    let mark = drawing_path(&[[60., 40.], [80., 40.], [80., 80.]]).unwrap();
    assert_eq!(mark.start, [60., 40.]);
    assert_eq!(
        mark.segments,
        [[[0., 0.], [20., 0.]], [[20., 0.], [20., 40.]]]
    );
    assert!(drawing_path(&[[60., 40.], [60., 40.]]).is_none());
}

/// A circle's or closed path's outline relative to its start, the shape a fill covers.
fn closed_outline(mark: &Mark) -> Option<Vec<[f32; 2]>> {
    match mark.tool {
        Tool::Circle => {
            let radius = Pos2::from(mark.start).distance(Pos2::from(mark.end));
            Some(
                (0..64)
                    .map(|index| {
                        let (sin, cos) = (std::f32::consts::TAU * index as f32 / 64.0).sin_cos();
                        [cos * radius, sin * radius]
                    })
                    .collect(),
            )
        }
        Tool::Path if mark.segments.len() >= 3 && mark.style != AREA && mark.style != "mask" => {
            // Segments joined end to end that come back to where they began.
            let close = |p: [f32; 2], q: [f32; 2]| (p[0] - q[0]).abs() < 1e-3 && (p[1] - q[1]).abs() < 1e-3;
            let mut points = vec![mark.segments[0][0]];
            for pair in mark.segments.windows(2) {
                if !close(pair[0][1], pair[1][0]) {
                    return None;
                }
                points.push(pair[1][0]);
            }
            close(mark.segments[mark.segments.len() - 1][1], points[0]).then_some(points)
        }
        _ => None,
    }
}

/// The faces of every wall with a thickness, by the wall's index in `marks`.
fn wall_outlines(marks: &[Mark]) -> std::collections::HashMap<usize, Vec<[Pos2; 2]>> {
    let (indices, list): (Vec<usize>, Vec<walls::Wall>) = marks
        .iter()
        .enumerate()
        .filter(|(_, mark)| mark.tool == Tool::Wall && mark.wall > 0.0)
        .map(|(index, mark)| (index, walls::Wall { a: mark.start.into(), b: mark.end.into(), thickness: mark.wall }))
        .unzip();
    indices.iter().enumerate().map(|(at, &index)| (index, walls::outline(at, &list))).collect()
}

/// `marks` with each thick wall as the lines that draw it, for export.
fn resolve_walls(marks: &[&Mark]) -> Vec<Mark> {
    let owned: Vec<Mark> = marks.iter().map(|mark| (*mark).clone()).collect();
    let outlines = wall_outlines(&owned);
    owned
        .into_iter()
        .enumerate()
        .map(|(index, mark)| match outlines.get(&index) {
            Some(lines) => {
                let anchor = Pos2::from(mark.start);
                let mut path = Mark::new(Tool::Path, mark.start, mark.start);
                path.segments = lines.iter().map(|[p, q]| [(*p - anchor).into(), (*q - anchor).into()]).collect();
                path.sheet = mark.sheet;
                path.color = mark.color;
                path.pen = mark.pen;
                path
            }
            None => mark,
        })
        .collect()
}

/// A part to insert: an EasyEL/FastCAD drawing or an EasyCraftEL detail.
fn read_part(bytes: &[u8]) -> Result<Vec<Mark>, String> {
    if let Ok(document) = Document::read(bytes) {
        return Ok(document.marks);
    }
    fcw_import::import_drawing(bytes).map(|(marks, _)| marks).map_err(|error| error.to_string())
}

fn mark_bounds(mark: &Mark) -> egui::Rect {
    let start = Pos2::from(mark.start);
    let end = Pos2::from(mark.end);
    let mut bounds = egui::Rect::from_two_pos(start, end);
    match mark.tool {
        Tool::Circle => egui::Rect::from_center_size(start, Vec2::splat(2.0 * start.distance(end))),
        Tool::ImportedSymbol | Tool::Path => {
            for point in mark.segments.iter().flatten() {
                bounds.extend_with(start + Vec2::from(*point));
            }
            for label in &mark.labels {
                bounds.extend_with(start + Vec2::from(label.start));
                bounds.extend_with(start + Vec2::from(label.end));
            }
            bounds
        }
        Tool::Resistor | Tool::Capacitor => {
            for point in original_symbol_segments(mark.tool).iter().flatten() {
                bounds.extend_with(start + *point);
            }
            bounds
        }
        Tool::Lamp
        | Tool::Outlet
        | Tool::Switch
        | Tool::PhoneOutlet
        | Tool::ThreePhaseOutlet
        | Tool::Junction => bounds.expand(12.0),
        _ => bounds,
    }
}

/// The grid point nearest `position` for a grid starting at `origin` and turned `angle` degrees.
fn grid_point(position: Pos2, step: f32, origin: Pos2, angle: f32) -> Pos2 {
    let rotation = egui::emath::Rot2::from_angle(-angle.to_radians());
    let local = rotation.inverse() * (position - origin);
    let snapped = Vec2::new((local.x / step).round() * step, (local.y / step).round() * step);
    origin + rotation * snapped
}

/// FSTYLE solid: the filled area of a new circle or closed line, relative to its start.
fn solid_fill(mark: &Mark) -> Vec<Vec<[f32; 2]>> {
    match mark.tool {
        Tool::Circle => {
            let radius = Pos2::from(mark.start).distance(Pos2::from(mark.end));
            vec![(0..48)
                .map(|index| {
                    let (sin, cos) = (std::f32::consts::TAU * index as f32 / 48.0).sin_cos();
                    [cos * radius, sin * radius]
                })
                .collect()]
        }
        Tool::Path if mark.segments.len() >= 3 => {
            let first = mark.segments[0][0];
            let last = mark.segments[mark.segments.len() - 1][1];
            let joined = mark.segments.windows(2).all(|pair| Pos2::from(pair[0][1]).distance(Pos2::from(pair[1][0])) < 0.01);
            if joined && Pos2::from(first).distance(Pos2::from(last)) < 0.01 {
                vec![mark.segments.iter().map(|segment| segment[0]).collect()]
            } else {
                Vec::new()
            }
        }
        _ => Vec::new(),
    }
}

/// The lines and circles a point modifier can lock to.
struct PointGeometry<'a> {
    segments: &'a [[Pos2; 2]],
    circles: &'a [(Pos2, f32)],
    /// How far from the cursor a line or circle is looked for.
    radius: f32,
    grid: f32,
}

/// The point a punktlåsning gives, or what still has to be clicked first.
fn modified_point(
    modifier: commands::PointModifier,
    picks: &[[f32; 2]],
    value: f32,
    anchor: Option<Pos2>,
    cursor: Pos2,
    geometry: &PointGeometry,
) -> Result<Pos2, &'static str> {
    use commands::PointModifier as M;
    let nearest_segment = |point: Pos2| {
        geometry
            .segments
            .iter()
            .filter(|segment| segment[0] != segment[1])
            .map(|segment| (geometry::closest_on_segment(point, *segment).distance(point), *segment))
            .filter(|(distance, _)| *distance <= geometry.radius)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, segment)| segment)
    };
    let along = |anchor: Pos2, direction: Vec2| anchor + direction * (cursor - anchor).dot(direction);
    Ok(match modifier {
        M::Mid2 => match picks {
            [a, b, ..] => Pos2::from(*a).lerp(Pos2::from(*b), 0.5),
            [_] => return Err("Mitt emellan: klicka den andra punkten"),
            [] => return Err("Mitt emellan: klicka den första punkten"),
        },
        M::Parallel => {
            let Some(first) = picks.first() else {
                return Err("Parallell: klicka linjen att vara parallell med");
            };
            match (nearest_segment(Pos2::from(*first)), anchor) {
                (Some([a, b]), Some(anchor)) => along(anchor, (b - a).normalized()),
                _ => cursor,
            }
        }
        M::Perpendicular => match nearest_segment(cursor) {
            Some([a, b]) => match anchor {
                Some(anchor) => {
                    let direction = (b - a).normalized();
                    a + direction * (anchor - a).dot(direction)
                }
                None => geometry::closest_on_segment(cursor, [a, b]),
            },
            None => cursor,
        },
        M::Tangent => {
            let circle = geometry
                .circles
                .iter()
                .min_by(|a, b| {
                    ((a.0.distance(cursor) - a.1).abs()).total_cmp(&(b.0.distance(cursor) - b.1).abs())
                })
                .copied();
            match (circle, anchor) {
                (Some((centre, radius)), Some(anchor)) if anchor.distance(centre) > radius => {
                    let base = (anchor - centre).angle();
                    let spread = (radius / anchor.distance(centre)).acos();
                    [base + spread, base - spread]
                        .map(|angle| centre + Vec2::angled(angle) * radius)
                        .into_iter()
                        .min_by(|a, b| a.distance(cursor).total_cmp(&b.distance(cursor)))
                        .unwrap_or(cursor)
                }
                (Some((centre, radius)), None) => centre + (cursor - centre).normalized() * radius,
                _ => cursor,
            }
        }
        M::Reference => {
            let Some(reference) = picks.first() else {
                return Err("Referens: klicka referenspunkten");
            };
            grid_point(cursor, geometry.grid, Pos2::from(*reference), 0.0)
        }
        M::Percent => match nearest_segment(cursor) {
            Some([a, b]) => {
                let (from, to) = if a.distance(cursor) <= b.distance(cursor) { (a, b) } else { (b, a) };
                from.lerp(to, value / 100.0)
            }
            None => cursor,
        },
        M::Angle | M::Bearing => match anchor {
            Some(anchor) => {
                let radians = value.to_radians();
                let direction = if modifier == M::Angle {
                    Vec2::new(radians.cos(), -radians.sin())
                } else {
                    Vec2::new(radians.sin(), -radians.cos())
                };
                anchor + direction * (cursor - anchor).dot(direction).max(0.0)
            }
            None => cursor,
        },
        M::SameX | M::SameY => {
            let Some(reference) = picks.first() else {
                return Err("Klicka punkten vars koordinat ska behållas");
            };
            if modifier == M::SameX {
                Pos2::new(reference[0], cursor.y)
            } else {
                Pos2::new(cursor.x, reference[1])
            }
        }
    })
}

/// CALC: + - * / ^, parentheses and sqrt/sin/cos/tan (degrees) with decimal commas.
fn calculate(expression: &str) -> Result<f64, String> {
    struct Parser<'a> {
        chars: std::iter::Peekable<std::str::Chars<'a>>,
    }
    impl Parser<'_> {
        fn skip(&mut self) {
            while self.chars.peek().is_some_and(|c| c.is_whitespace()) {
                self.chars.next();
            }
        }
        fn expression(&mut self) -> Result<f64, String> {
            let mut value = self.term()?;
            loop {
                self.skip();
                match self.chars.peek() {
                    Some('+') => {
                        self.chars.next();
                        value += self.term()?;
                    }
                    Some('-') => {
                        self.chars.next();
                        value -= self.term()?;
                    }
                    _ => return Ok(value),
                }
            }
        }
        fn term(&mut self) -> Result<f64, String> {
            let mut value = self.power()?;
            loop {
                self.skip();
                match self.chars.peek() {
                    Some('*') => {
                        self.chars.next();
                        value *= self.power()?;
                    }
                    Some('/') => {
                        self.chars.next();
                        value /= self.power()?;
                    }
                    _ => return Ok(value),
                }
            }
        }
        fn power(&mut self) -> Result<f64, String> {
            let base = self.factor()?;
            self.skip();
            if self.chars.peek() == Some(&'^') {
                self.chars.next();
                return Ok(base.powf(self.power()?));
            }
            Ok(base)
        }
        fn factor(&mut self) -> Result<f64, String> {
            self.skip();
            match self.chars.peek().copied() {
                Some('-') => {
                    self.chars.next();
                    Ok(-self.factor()?)
                }
                Some('(') => {
                    self.chars.next();
                    let value = self.expression()?;
                    self.skip();
                    if self.chars.next() != Some(')') {
                        return Err("saknar )".into());
                    }
                    Ok(value)
                }
                Some(c) if c.is_ascii_digit() || c == '.' || c == ',' => {
                    let mut number = String::new();
                    while let Some(&c) = self.chars.peek().filter(|c| c.is_ascii_digit() || **c == '.' || **c == ',') {
                        number.push(if c == ',' { '.' } else { c });
                        self.chars.next();
                    }
                    number.parse().map_err(|_| format!("ogiltigt tal {number}"))
                }
                Some(c) if c.is_alphabetic() => {
                    let mut name = String::new();
                    while let Some(&c) = self.chars.peek().filter(|c| c.is_alphabetic()) {
                        name.push(c.to_ascii_lowercase());
                        self.chars.next();
                    }
                    if name == "pi" {
                        return Ok(std::f64::consts::PI);
                    }
                    let argument = self.factor()?;
                    match name.as_str() {
                        "sqrt" | "rot" => Ok(argument.sqrt()),
                        "sin" => Ok(argument.to_radians().sin()),
                        "cos" => Ok(argument.to_radians().cos()),
                        "tan" => Ok(argument.to_radians().tan()),
                        _ => Err(format!("okänd funktion {name}")),
                    }
                }
                _ => Err("tal saknas".into()),
            }
        }
    }
    let mut parser = Parser { chars: expression.chars().peekable() };
    let value = parser.expression()?;
    parser.skip();
    match parser.chars.next() {
        None => Ok(value),
        Some(c) => Err(format!("oväntat tecken {c}")),
    }
}

fn fitted_view(bounds: egui::Rect, viewport: Vec2) -> (f32, Vec2) {
    // Room above for the sheet name EasyEL writes over the frame.
    let available = (viewport - Vec2::new(48.0, 80.0)).max(Vec2::splat(1.0));
    let size = bounds.size().max(Vec2::splat(1.0));
    let zoom = (available.x / size.x)
        .min(available.y / size.y)
        .clamp(f32::MIN_POSITIVE, 7.38);
    (zoom, viewport * 0.5 - bounds.center().to_vec2() * zoom)
}

#[cfg(test)]
#[test]
fn zoom_all_centers_geometry_outside_origin() {
    let viewport = Vec2::new(800.0, 500.0);
    let bounds = egui::Rect::from_min_max(Pos2::new(-200.0, 40.0), Pos2::new(900.0, 300.0));
    let (zoom, offset) = fitted_view(bounds, viewport);
    assert!((bounds.center().to_vec2() * zoom + offset - viewport * 0.5).length() < 0.01);
    assert!((bounds.width() * zoom - 752.0).abs() < 0.01);
}

/// `^O` → Ctrl+O, `F7` → F7, `Ctrl+PageUp`; plain letters are typed aliases, not hotkeys.
fn hotkey(shortcut: &str) -> Option<(egui::Modifiers, egui::Key)> {
    let shortcut = shortcut.trim();
    let (modifiers, name) = if let Some(name) = shortcut.strip_prefix('^') {
        (egui::Modifiers::COMMAND, name)
    } else if let Some(name) = shortcut.strip_prefix("Ctrl+") {
        (egui::Modifiers::COMMAND, name)
    } else {
        (egui::Modifiers::NONE, shortcut)
    };
    let key = egui::Key::from_name(name)?;
    // F6, PageUp …: named keys work alone; single letters are typed aliases.
    let named_key = name.chars().count() > 1;
    (modifiers != egui::Modifiers::NONE || named_key).then_some((modifiers, key))
}

fn shortcut_label(shortcut: &str) -> String {
    match shortcut.strip_prefix('^') {
        Some(key) => format!("Ctrl+{key}"),
        None => shortcut.to_string(),
    }
}

/// Renders the original EasyEL menu entries; unsupported commands are greyed out.
fn menu_entries(
    ui: &mut egui::Ui,
    mut entries: &[easyel_menu::Entry],
    clicked: &mut Option<String>,
) {
    while let Some((entry, rest)) = entries.split_first() {
        entries = rest;
        if entry.submenu {
            let len = rest
                .iter()
                .take_while(|child| child.depth > entry.depth)
                .count();
            ui.menu_button(entry.label.trim(), |ui| {
                menu_entries(ui, &rest[..len], clicked)
            });
            entries = &rest[len..];
        } else if entry.label.trim_start().starts_with('-') {
            ui.separator();
        } else {
            let mut button = egui::Button::new(entry.label.trim());
            if !entry.shortcut.is_empty() {
                button = button.shortcut_text(shortcut_label(&entry.shortcut));
            }
            let supported = commands::parse(&entry.command).is_some();
            if ui
                .add_enabled(supported, button)
                .on_disabled_hover_text("Finns inte i EasyCraftEL ännu")
                .clicked()
            {
                *clicked = Some(entry.command.clone());
                ui.close_menu();
            }
        }
    }
}

/// One column of EasyEL toolbar buttons; a gap in the button numbers is a separator.
fn toolbar_ui(
    ui: &mut egui::Ui,
    toolbar: &easyel_menu::Toolbar,
    icons: &mut icons::Icons,
    tool: Option<Tool>,
    clicked: &mut Option<String>,
) {
    let mut previous: Option<u32> = None;
    for button in &toolbar.buttons {
        if previous.is_some_and(|id| button.id > id + 1) {
            ui.add_space(12.0);
        }
        previous = Some(button.id);
        let actions = commands::parse(&button.command);
        let active = matches!(actions.as_deref().and_then(<[_]>::last), Some(commands::Action::Tool(current)) if Some(*current) == tool);
        let widget = match icons.get(ui.ctx(), &button.icon) {
            Some(texture) => {
                egui::Button::image(egui::Image::new(&texture).fit_to_exact_size(Vec2::splat(24.0)))
                    .selected(active)
            }
            None => egui::Button::new(&button.tooltip).selected(active),
        };
        let response = ui
            .add_enabled(actions.is_some(), widget)
            .on_hover_text(&button.tooltip)
            .on_disabled_hover_text(format!(
                "{} – finns inte i EasyCraftEL ännu",
                button.tooltip
            ));
        if response.clicked() {
            *clicked = Some(button.command.clone());
        } else if response.secondary_clicked() {
            clicked.clone_from(&button.alternate);
        }
    }
}

/// The mark a two-point tool creates between `start` and `end`.
fn two_point_mark(tool: Tool, start: [f32; 2], end: [f32; 2]) -> Option<Mark> {
    if start == end {
        return None;
    }
    match tool {
        Tool::Rectangle => {
            drawing_path(&[start, [end[0], start[1]], end, [start[0], end[1]], start])
        }
        Tool::Wall | Tool::Wire | Tool::Circle => Some(Mark::new(tool, start, end)),
        _ => None,
    }
}

#[cfg(test)]
#[test]
fn rectangle_and_circle_tools_create_editable_geometry() {
    let rectangle = two_point_mark(Tool::Rectangle, [0., 0.], [40., 20.]).unwrap();
    assert!(rectangle.tool == Tool::Path);
    assert_eq!(rectangle.segments.len(), 4);
    assert_eq!(rectangle.segments[3][1], [0., 0.]);
    let circle = two_point_mark(Tool::Circle, [10., 10.], [13., 14.]).unwrap();
    assert!((hit_distance(&circle, Pos2::new(15., 10.))).abs() < 0.01);
    assert!(two_point_mark(Tool::Circle, [1., 1.], [1., 1.]).is_none());
    assert_eq!(hotkey("^O"), Some((egui::Modifiers::COMMAND, egui::Key::O)));
    assert_eq!(hotkey("F7"), Some((egui::Modifiers::NONE, egui::Key::F7)));
    assert_eq!(
        hotkey("PageDown"),
        Some((egui::Modifiers::NONE, egui::Key::PageDown))
    );
    assert_eq!(
        hotkey("Ctrl+PageUp"),
        Some((egui::Modifiers::COMMAND, egui::Key::PageUp))
    );
    assert_eq!(hotkey("LL"), None);
}

fn hit_distance(mark: &Mark, pointer: Pos2) -> f32 {
    if mark.tool == Tool::Link {
        return f32::INFINITY;
    }
    let a = Pos2::from(mark.start);
    if matches!(mark.tool, Tool::Text | Tool::Image) {
        return (egui::Rect::from_two_pos(a, Pos2::from(mark.end)).clamp(pointer) - pointer)
            .length();
    }
    if matches!(mark.tool, Tool::ImportedSymbol | Tool::Path) {
        return mark
            .segments
            .iter()
            .map(|[start, end]| {
                distance_to_segment(pointer, a + Vec2::from(*start), a + Vec2::from(*end))
            })
            .chain(mark.labels.iter().map(|label| {
                let bounds = egui::Rect::from_two_pos(
                    a + Vec2::from(label.start),
                    a + Vec2::from(label.end),
                );
                (bounds.clamp(pointer) - pointer).length()
            }))
            .fold(f32::INFINITY, f32::min);
    }
    if matches!(mark.tool, Tool::Resistor | Tool::Capacitor) {
        return original_symbol_segments(mark.tool)
            .iter()
            .map(|segment| distance_to_segment(pointer, a + segment[0], a + segment[1]))
            .fold(f32::INFINITY, f32::min);
    }
    if mark.tool == Tool::Circle {
        return (a.distance(pointer) - a.distance(Pos2::from(mark.end))).abs();
    }
    if !mark.tool.is_line() {
        return a.distance(pointer);
    }
    distance_to_segment(pointer, a, Pos2::from(mark.end))
}

fn distance_to_segment(pointer: Pos2, a: Pos2, b: Pos2) -> f32 {
    let segment = b - a;
    let fraction = ((pointer - a).dot(segment) / segment.length_sq().max(1.0)).clamp(0.0, 1.0);
    pointer.distance(a + fraction * segment)
}

fn original_symbol_segments(tool: Tool) -> &'static [[Vec2; 2]] {
    static RESISTOR: std::sync::OnceLock<Vec<[Vec2; 2]>> = std::sync::OnceLock::new();
    static CAPACITOR: std::sync::OnceLock<Vec<[Vec2; 2]>> = std::sync::OnceLock::new();
    #[cfg(feature = "inbyggd-easyel")]
    let (cache, data): (_, Option<&[u8]>) = match tool {
        Tool::Resistor => (&RESISTOR, Some(include_bytes!("fcw/resistor.fcw"))),
        Tool::Capacitor => (&CAPACITOR, Some(include_bytes!("fcw/capacitor.fcw"))),
        _ => return &[],
    };
    #[cfg(not(feature = "inbyggd-easyel"))]
    let (cache, data) = match tool {
        Tool::Resistor => (&RESISTOR, easyel_files::file("Symbol/Elektronik/Passiva/Resistor.FCW")),
        Tool::Capacitor => (&CAPACITOR, easyel_files::file("Symbol/Elektronik/Passiva/Kondensator.FCW")),
        _ => return &[],
    };
    cache.get_or_init(|| {
        let Some(payload) = data.and_then(|data| fcw::decode_payload(data).ok()) else { return Vec::new() };
        let Some(start) = fcw::entity_start(&payload) else { return Vec::new() };
        let mut lines = Vec::new();
        for (_, tag, record) in fcw::records_at(&payload, start) {
            if let Some(line) = fcw::line_coordinates(tag, record) {
                lines.push(line);
            } else if let Some(polygon) = fcw::path_coordinates(tag, record) {
                lines.extend(polygon);
            }
        }
        lines
            .into_iter()
            .map(|[x1, y1, x2, y2]| {
                [
                    Vec2::new(4.0 * x1, -4.0 * y1),
                    Vec2::new(4.0 * x2, -4.0 * y2),
                ]
            })
            .collect()
    })
}

#[cfg(test)]
#[test]
fn imported_symbol_keeps_geometry_in_drawing_json() {
    let mut mark = Mark::new(Tool::ImportedSymbol, [40., 60.], [40., 60.]);
    mark.segments = vec![[[0., 0.], [20., 0.]]];
    let restored: Mark = serde_json::from_slice(&serde_json::to_vec(&mark).unwrap()).unwrap();
    assert_eq!(restored.segments, mark.segments);
    assert!(hit_distance(&restored, Pos2::new(58., 60.)) < 0.01);
    let legacy: Mark =
        serde_json::from_str(r#"{"tool":"Wire","start":[0,0],"end":[20,0]}"#).unwrap();
    assert!(legacy.segments.is_empty());
}

#[cfg(test)]
#[test]
fn original_resistor_is_a_single_serializable_object() {
    let mark = Mark::new(Tool::Resistor, [40., 60.], [40., 60.]);
    let restored: Mark = serde_json::from_slice(&serde_json::to_vec(&mark).unwrap()).unwrap();
    assert!(restored.tool == Tool::Resistor);
    assert_eq!(original_symbol_segments(Tool::Resistor).len(), 6);
    assert_eq!(original_symbol_segments(Tool::Capacitor).len(), 4);
    assert!(hit_distance(&restored, Pos2::new(60., 60.)) < 0.01);
}

/// EasyEL's greens (FastCAD 1, 31 and the walls' 83) drawn black on white paper.
const PAPER_GREENS: [[u8; 3]; 2] = [[0, 255, 0], [12, 112, 56]];

/// The colour a mark is drawn in: its own, else `default`; on white paper the
/// drawing greens turn black.
fn shown_color(color: Option<[u8; 3]>, default: Color32) -> Color32 {
    match color {
        Some(rgb) if white_paper() && PAPER_GREENS.contains(&rgb) => Color32::BLACK,
        Some([r, g, b]) => Color32::from_rgb(r, g, b),
        None => default,
    }
}

fn paint(painter: &egui::Painter, origin: Pos2, zoom: f32, mark: &Mark) {
    let color = shown_color(mark.color, ink());
    paint_colored(painter, origin, zoom, mark, color);
}

/// Labels on objects other than imported symbols and paths (which draw their own).
fn paint_extra_labels(painter: &egui::Painter, origin: Pos2, zoom: f32, mark: &Mark, color: Color32) {
    if !mark.labels.is_empty() && !matches!(mark.tool, Tool::ImportedSymbol | Tool::Path) {
        let a = origin + Vec2::from(mark.start) * zoom;
        for label in &mark.labels {
            paint_symbol_label(painter, a, zoom, label, color);
        }
    }
}

/// Arrowheads (PATHA/PATHDA) on the last segment's end, and with `ends == 2` the
/// first segment's start too.
fn add_arrowheads(mark: &mut Mark, ends: u8) {
    let head = |tip: [f32; 2], from: [f32; 2]| {
        let tip_point = Pos2::from(tip);
        let direction = (tip_point - Pos2::from(from)).normalized();
        let side = Vec2::new(-direction.y, direction.x) * 3.0;
        let back = tip_point - direction * 10.0;
        [[tip, (back + side).into()], [tip, (back - side).into()]]
    };
    let mut heads = Vec::new();
    if ends >= 1 {
        if let Some(&[from, tip]) = mark.segments.last() {
            heads.extend(head(tip, from));
        }
    }
    if ends >= 2 {
        if let Some(&[tip, from]) = mark.segments.first() {
            heads.extend(head(tip, from));
        }
    }
    mark.segments.extend(heads);
}

/// Dashed (`dash`) or dash-dotted (`center`) lines in screen coordinates.
fn styled_line(painter: &egui::Painter, points: &[Pos2], stroke: Stroke, style: &str, zoom: f32) {
    let unit = (zoom * 4.0).clamp(2.0, 40.0);
    let (dashes, gaps): (&[f32], &[f32]) = match style {
        "center" => (&[unit * 4.0, unit * 0.5], &[unit, unit]),
        _ => (&[unit * 2.0], &[unit]),
    };
    painter.extend(egui::Shape::dashed_line_with_offset(
        points, stroke, dashes, gaps, 0.0,
    ));
}

fn paint_colored(painter: &egui::Painter, origin: Pos2, zoom: f32, mark: &Mark, color: Color32) {
    if mark.style == "mask" {
        // The background colour, so whatever is under it disappears.
        let a = origin + Vec2::from(mark.start) * zoom;
        for outline in &mark.fills {
            let points: Vec<Pos2> = outline.iter().map(|&p| a + Vec2::from(p) * zoom).collect();
            fill_polygon(painter, &points, paper());
        }
        return;
    }
    paint_extra_labels(painter, origin, zoom, mark, color);
    if mark.style == AREA {
        // Markering område: a see-through coloured area inside its outline.
        let a = origin + Vec2::from(mark.start) * zoom;
        for outline in &mark.fills {
            let points: Vec<Pos2> = outline.iter().map(|&p| a + Vec2::from(p) * zoom).collect();
            fill_polygon(painter, &points, color.gamma_multiply(0.25));
        }
        for [start, end] in &mark.segments {
            painter.line_segment([a + Vec2::from(*start) * zoom, a + Vec2::from(*end) * zoom], Stroke::new(1.0_f32, color));
        }
        return;
    }
    if mark.tool == Tool::Wire && mark.style == TRUNK {
        // Stamledning: the same wire, drawn thicker.
        let a = origin + Vec2::from(mark.start) * zoom;
        let b = origin + Vec2::from(mark.end) * zoom;
        painter.line_segment([a, b], Stroke::new((zoom * 1.2).clamp(2.5, 8.0), color));
        return;
    }
    let pen = (mark.pen * zoom).max(1.0);
    if !mark.style.is_empty() && matches!(mark.tool, Tool::Path | Tool::Wire | Tool::Circle) {
        let to_screen = |p: Pos2| origin + p.to_vec2() * zoom;
        let stroke = Stroke::new(pen, color);
        let shapes = geometry::shapes(mark);
        for [p, q] in &shapes.segments {
            styled_line(
                painter,
                &[to_screen(*p), to_screen(*q)],
                stroke,
                &mark.style,
                zoom,
            );
        }
        for &(centre, radius) in &shapes.circles {
            let ring: Vec<Pos2> = (0..=96)
                .map(|index| {
                    let (sin, cos) = (std::f32::consts::TAU * index as f32 / 96.0).sin_cos();
                    to_screen(centre + Vec2::new(cos, sin) * radius)
                })
                .collect();
            styled_line(painter, &ring, stroke, &mark.style, zoom);
        }
        let mut rest = mark.clone();
        rest.segments.clear();
        rest.style.clear();
        if mark.tool == Tool::Path {
            paint_colored(painter, origin, zoom, &rest, color);
        }
        return;
    }
    let a = origin + Vec2::from(mark.start) * zoom;
    let b = origin + Vec2::from(mark.end) * zoom;
    let at = |x, y| a + Vec2::new(x, y) * zoom;
    let blue = Stroke::new(pen, color);
    match mark.tool {
        Tool::Text => {
            let size = (b.y - a.y).abs().clamp(5.0, 256.0);
            if mark.angle != 0.0 {
                // Turned about the insertion point; egui turns clockwise on screen.
                let galley = painter.layout_no_wrap(mark.text.clone(), egui::FontId::proportional(size), blue.color);
                let rise = if mark.text.contains('\n') { size } else { galley.size().y };
                let turn = egui::emath::Rot2::from_angle(-mark.angle.to_radians());
                let top_left = a + turn * Vec2::new(0.0, -rise);
                painter.add(egui::epaint::TextShape::new(top_left, galley, blue.color).with_angle(-mark.angle.to_radians()));
                return;
            }
            // The first line sits on the insertion point; further lines run downwards.
            let (anchor, align) = if mark.text.contains('\n') {
                (a - Vec2::new(0.0, size), egui::Align2::LEFT_TOP)
            } else {
                (a, egui::Align2::LEFT_BOTTOM)
            };
            painter.text(
                anchor,
                align,
                &mark.text,
                egui::FontId::proportional(size),
                blue.color,
            );
        }
        Tool::ImportedSymbol | Tool::Path => {
            for outline in &mark.fills {
                let points: Vec<Pos2> = outline.iter().map(|&p| a + Vec2::from(p) * zoom).collect();
                fill_polygon(painter, &points, blue.color);
            }
            for [start, end] in &mark.segments {
                painter.line_segment(
                    [a + Vec2::from(*start) * zoom, a + Vec2::from(*end) * zoom],
                    blue,
                );
            }
            for label in &mark.labels {
                paint_symbol_label(painter, a, zoom, label, color);
            }
        }
        Tool::Resistor | Tool::Capacitor => {
            for segment in original_symbol_segments(mark.tool) {
                painter.line_segment([a + segment[0] * zoom, a + segment[1] * zoom], blue);
            }
        }
        Tool::Circle => {
            for outline in &mark.fills {
                let points: Vec<Pos2> = outline.iter().map(|&p| a + Vec2::from(p) * zoom).collect();
                fill_polygon(painter, &points, blue.color);
            }
            painter.circle_stroke(a, a.distance(b), blue);
        }
        Tool::Select | Tool::Measure | Tool::Rectangle | Tool::Erase => {}
        Tool::Wall => {
            painter.line_segment(
                [a, b],
                Stroke::new((3.0 * zoom).clamp(1.0, 8.0), if white_paper() { Color32::BLACK } else { Color32::WHITE }),
            );
        }
        Tool::Wire => {
            painter.line_segment([a, b], blue);
        }
        Tool::Lamp => {
            painter.circle_stroke(a, 9.0 * zoom, blue);
            for y in [-6.0, 6.0] {
                painter.line_segment([at(-6.0, y), at(6.0, -y)], blue);
            }
        }
        Tool::Outlet => {
            painter.circle_stroke(a, 9.0 * zoom, blue);
            for x in [-3.0, 3.0] {
                painter.circle_filled(at(x, 0.0), 1.5 * zoom, blue.color);
            }
        }
        Tool::Switch => {
            painter.circle_stroke(a, 4.0 * zoom, blue);
            painter.line_segment([at(3.0, -3.0), at(11.0, -11.0)], blue);
        }
        Tool::ThreePhaseOutlet => {
            painter.circle_stroke(a, 9.0 * zoom, blue);
            for x in [-4.0, 0.0, 4.0] {
                painter.line_segment([at(x, -3.0), at(x, 3.0)], blue);
            }
        }
        Tool::PhoneOutlet => {
            painter.rect_stroke(
                egui::Rect::from_center_size(a, Vec2::splat(18.0 * zoom)),
                0.0,
                blue,
                egui::StrokeKind::Inside,
            );
            painter.text(
                a,
                egui::Align2::CENTER_CENTER,
                "T",
                egui::FontId::monospace(12.0 * zoom),
                blue.color,
            );
        }
        Tool::Junction if mark.style == JUNCTION_BOX => {
            painter.circle_stroke(a, 5.0 * zoom, blue);
        }
        Tool::Junction => {
            painter.circle_filled(a, 4.0 * zoom, blue.color);
        }
        Tool::Arc
        | Tool::Dimension
        | Tool::Trim
        | Tool::Break
        | Tool::Stretch
        | Tool::Increment
        | Tool::EditText
        | Tool::Link
        | Tool::Area
        | Tool::MirrorLine
        | Tool::ErasePart
        | Tool::RevisionCloud
        | Tool::RevisionArrow
        | Tool::PlacePicture
        | Tool::Legend
        | Tool::Room
        | Tool::Stairs
        | Tool::Corner
        | Tool::Door
        | Tool::TextBall
        | Tool::MarkSymbol
        | Tool::WireMark
        | Tool::ScaleImage
        | Tool::MaskBox
        | Tool::TrunkToggle
        | Tool::Channel
        | Tool::AreaMark
        | Tool::FillText
        | Tool::JunctionSwap
        | Tool::Construct
        | Tool::RoundCorner
        | Tool::Offset
        | Tool::Split
        | Tool::InsertNode
        | Tool::DeleteNode
        | Tool::TrimLength
        | Tool::SetOrigin
        | Tool::PartNumber
        | Tool::PartNumberErase
        | Tool::Cabinet
        | Tool::BasePoint
        | Tool::Duct
        | Tool::PlaceBoxes
        | Tool::Terminal
        | Tool::TerminalText
        | Tool::SewTerminal
        | Tool::Shield
        | Tool::Busbar => {}
        Tool::Image => {
            let rect = egui::Rect::from_two_pos(a, b);
            match bitmap_texture(painter.ctx(), &mark.bitmap) {
                Some(texture) => {
                    // Full colour on the active sheet, greyed on the others.
                    let tint = if color != dimmed() {
                        Color32::WHITE
                    } else {
                        Color32::from_gray(90)
                    };
                    let uv = egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                    painter.image(texture.id(), rect, uv, tint);
                }
                None => {
                    painter.rect_stroke(rect, 0.0, blue, egui::StrokeKind::Inside);
                }
            }
        }
    }
}

/// The GPU texture of an embedded picture, decoded once and kept in egui's memory.
fn bitmap_texture(ctx: &egui::Context, bmp: &[u8]) -> Option<egui::TextureHandle> {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    bmp.hash(&mut hasher);
    let id = egui::Id::new(("bitmap", hasher.finish()));
    if let Some(texture) = ctx.data(|data| data.get_temp::<egui::TextureHandle>(id)) {
        return Some(texture);
    }
    let (width, height, rgba) = bitmap::decode(bmp)?;
    let image = egui::ColorImage::from_rgba_unmultiplied([width, height], &rgba);
    let texture = ctx.load_texture(
        format!("bitmap-{id:?}"),
        image,
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
    Some(texture)
}

fn paint_symbol_label(
    painter: &egui::Painter,
    origin: Pos2,
    zoom: f32,
    label: &SymbolLabel,
    color: Color32,
) {
    painter.text(
        origin + Vec2::from(label.start) * zoom,
        egui::Align2::LEFT_BOTTOM,
        &label.text,
        egui::FontId::proportional(
            ((label.start[1] - label.end[1]).abs() * zoom).clamp(3.0, 256.0),
        ),
        color,
    );
}

/// EasyEL draws on black with the STANDARD layer in bright green.
const DRAWING_GREEN: Color32 = Color32::from_rgb(0, 255, 0);
/// Objects on the floor's other sheets.
const DIMMED_SHEET: Color32 = Color32::from_gray(95);
const STATUS_CREAM: Color32 = Color32::from_rgb(255, 248, 225);

impl Studio {
    /// Shows an opened FCW drawing on its own background, white or black, as EasyEL does.
    /// Also keeps EasyEL's own records of the drawing (its field table).
    fn adopt_fcw_background(&mut self, bytes: &[u8]) {
        let payload = fcw::decode_payload(bytes).ok();
        if let Some(white) = payload.as_deref().and_then(fcw::white_background) {
            self.settings.white_background = white;
            self.settings.apply_theme();
        }
        self.easyel_data = payload.as_deref().map(fcw::info_records).unwrap_or_default();
    }

    fn open_original_example(&mut self, title: &str, bytes: &[u8]) {
        match fcw_import::import_drawing(bytes) {
            Ok((mut marks, skipped)) => {
                own_logo_in(&mut marks);
                self.adopt_fcw_background(bytes);
                self.status = format!(
                    "{title} · FCW-delimport: {} objekt, {skipped} överhoppade poster",
                    marks.len()
                );
                self.marks = marks;
                self.undo.clear();
                self.redo.clear();
                self.document_path = None;
                self.select_tool(Tool::Select);
                self.fit_view = true;
                self.activate_fcw_sheet(bytes);
            }
            Err(error) => self.status = format!("Kunde inte läsa {title}: {error}"),
        }
    }

    fn select_symbol_variant(&mut self, mut variant: fcw_import::SymbolVariant) {
        installation_size(&mut variant);
        self.symbol_file = None;
        self.symbol_wall_variant = None;
        let label = variant.label();
        self.symbol_segments = variant.segments;
        self.symbol_labels = variant.labels;
        self.symbol_fills = variant.fills;
        self.symbol_layer = variant.layer;
        self.symbol_name = variant.name.clone().unwrap_or_default();
        self.select_tool(Tool::ImportedSymbol);
        self.status = format!(
            "FCW-symbol, {label} · {} poster i läst avsnitt hoppades över",
            variant.skipped
        );
    }
    fn open_example(&mut self, installation: bool) {
        let line = Mark::new;
        let symbol = |tool, point| line(tool, point, point);
        self.marks = if installation {
            vec![
                line(Tool::Wall, [60., 60.], [440., 60.]),
                line(Tool::Wall, [440., 60.], [440., 300.]),
                line(Tool::Wall, [440., 300.], [60., 300.]),
                line(Tool::Wall, [60., 300.], [60., 60.]),
                line(Tool::Wire, [100., 240.], [100., 160.]),
                line(Tool::Wire, [100., 160.], [240., 160.]),
                symbol(Tool::Switch, [100., 240.]),
                symbol(Tool::Lamp, [240., 160.]),
                symbol(Tool::Outlet, [400., 280.]),
            ]
        } else {
            vec![
                line(Tool::Wire, [60., 80.], [440., 80.]),
                line(Tool::Wire, [60., 300.], [440., 300.]),
                line(Tool::Wire, [180., 80.], [180., 140.]),
                line(Tool::Wire, [180., 140.], [180., 220.]),
                line(Tool::Wire, [180., 220.], [180., 300.]),
                line(Tool::Wire, [300., 80.], [300., 220.]),
                line(Tool::Wire, [300., 220.], [300., 300.]),
                symbol(Tool::Junction, [180., 80.]),
                symbol(Tool::Junction, [300., 80.]),
                symbol(Tool::Switch, [180., 140.]),
                symbol(Tool::Lamp, [180., 220.]),
                symbol(Tool::Lamp, [300., 220.]),
            ]
        };
        self.undo.clear();
        self.redo.clear();
        self.document_path = None;
        self.select_tool(Tool::Select);
        self.status = "Redigerbart exempel".into();
    }

    fn select_tool(&mut self, tool: Tool) {
        self.tool = Some(tool);
        self.trim_mode = commands::TrimMode::default();
        self.dimension_chain = None;
        self.text_placing = None;
        self.text_placing_next = false;
        self.text_copy_pick = None;
        self.mirror_pick = None;
        self.move_pick = None;
        self.text_pick = None;
        self.carry = None;
        self.turn = None;
        self.logo_pick = None;
        self.terminal_text_at = None;
        self.path_arrows = 0;
        self.ball_explanation = false;
        if self.line_style == TRUNK {
            self.line_style.clear();
        }
        self.start = None;
        self.path_points.clear();
        self.selected = None;
    }

    /// Every selected object, in drawing order.
    fn selection(&self) -> Vec<usize> {
        let mut all: Vec<usize> = self
            .selected
            .into_iter()
            .chain(self.also_selected.iter().copied())
            .filter(|&index| index < self.marks.len())
            .collect();
        all.sort_unstable();
        all.dedup();
        all
    }

    fn set_selection(&mut self, indices: Vec<usize>) {
        let mut indices = indices.into_iter();
        self.selected = indices.next();
        self.also_selected = indices.collect();
    }

    /// The selected objects' common bounds (drawing coordinates).
    fn selection_bounds(&self) -> Option<egui::Rect> {
        self.selection()
            .into_iter()
            .map(|index| mark_bounds(&self.marks[index]))
            .reduce(egui::Rect::union)
    }

    fn remove_selection(&mut self) {
        if self.drag_origin.is_none() {
            let indices = self.selection();
            if !indices.is_empty() {
                self.checkpoint();
                for index in indices.into_iter().rev() {
                    self.marks.remove(index);
                }
            }
            self.set_selection(Vec::new());
        }
    }

    fn checkpoint(&mut self) {
        self.redo.clear();
        const HISTORY_LIMIT: usize = 40;
        if self.undo.len() == HISTORY_LIMIT {
            self.undo.remove(0);
        }
        self.undo.push(self.marks.clone());
    }

    fn undo(&mut self) {
        self.path_points.clear();
        if let Some(previous) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.marks, previous));
            self.start = None;
            self.selected = None;
            self.drag_origin = None;
        }
    }

    fn redo(&mut self) {
        if let Some(next) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.marks, next));
            self.path_points.clear();
            self.start = None;
            self.selected = None;
        }
    }

    #[cfg(test)]
    fn duplicate_selection(&mut self) {
        let indices = self.selection();
        if indices.is_empty() {
            return;
        }
        self.checkpoint();
        let first = self.marks.len();
        for index in indices {
            let mut copy = self.marks[index].clone();
            for coordinate in copy.start.iter_mut().chain(copy.end.iter_mut()) {
                *coordinate += 20.0;
            }
            self.marks.push(copy);
        }
        self.set_selection((first..self.marks.len()).collect());
    }

    fn save(&mut self, save_as: bool) -> Result<(), Box<dyn std::error::Error>> {
        let path = match &self.document_path {
            Some(path) if !save_as => Some(path.clone()),
            _ => rfd::FileDialog::new()
                .set_file_name("ritning.json")
                .add_filter("EasyCraftEL", &["json"])
                .save_file(),
        };
        if let Some(path) = path {
            let document = Document {
                marks: self.marks.clone(),
                notes: self.notes.clone(),
                revision: self.revision,
                active_sheet: self.active_sheet.clone(),
                easyel_data: self.easyel_data.clone(),
                indexed_pages: self.indexed_pages.clone(),
            };
            // BAK-filer: the drawing as it was last saved is kept as name.bak.
            if path.is_file() {
                let _ = std::fs::copy(&path, path.with_extension("bak"));
            }
            std::fs::write(&path, serde_json::to_vec_pretty(&document)?)?;
            self.status = format!("Sparad: {}", path.display());
            self.document_path = Some(path);
        }
        Ok(())
    }

    fn open(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Ritstudio", &["json"])
            .add_filter("DWG/DXF", &["dwg", "dxf"])
            .add_filter("FCW (delimport)", &["fcw"])
            .pick_file()
        {
            self.open_path(path)?;
        }
        Ok(())
    }

    fn open_path(&mut self, path: std::path::PathBuf) -> Result<(), Box<dyn std::error::Error>> {
        let bytes = std::fs::read(&path)?;
        let is_dxf = path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("dxf") || ext.eq_ignore_ascii_case("dwg"));
        let is_fcw = path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("fcw"));
        self.indexed_pages.clear();
        let (marks, skipped) = if is_fcw {
            let opened = fcw_import::import_drawing(&bytes)?;
            self.active_sheet.clear();
            self.adopt_fcw_background(&bytes);
            opened
        } else if is_dxf {
            self.easyel_data.clear();
            import_dxf_on(&cad_text(&bytes)?, self.last_import.unit, 1)?
        } else {
            let document = Document::read(&bytes)?;
            self.notes = document.notes;
            self.revision = document.revision;
            self.active_sheet = document.active_sheet;
            self.easyel_data = document.easyel_data;
            self.indexed_pages = document.indexed_pages;
            (document.marks, 0)
        };
        self.marks = marks;
        self.path_points.clear();
        self.start = None;
        self.selected = None;
        self.drag_origin = None;
        self.frame_scale = None;
        self.undo.clear();
        self.redo.clear();
        if is_fcw {
            self.status = format!(
                "FCW-delimport: {} ritobjekt · {skipped} poster i läst avsnitt hoppades över · originalskala",
                self.marks.len()
            );
            self.document_path = None;
            self.activate_fcw_sheet(&bytes);
        } else if is_dxf {
            self.status = format!(
                "Importerade {} objekt · {} objekt hoppades över",
                self.marks.len(),
                skipped
            );
            self.document_path = None;
        } else {
            self.status = format!("Öppnad: {}", path.display());
            self.document_path = Some(path);
        }
        self.fit_view = true;
        Ok(())
    }
}

impl Studio {
    fn new() -> Self {
        let mut studio = Self {
            tool: Some(Tool::Select),
            own_symbol_dir: load_own_symbol_dir(),
            settings: Settings::load(),
            welcome: true,
            crosshair: true,
            ..Self::default()
        };
        studio.settings.apply_theme();
        studio.apply_menu_set(easyel_menu::installation_source());
        studio
    }

    /// Shows a menu set (`ELMENU`): its menus and toolbars, then Egna and Övn.
    fn apply_menu_set(&mut self, source: String) {
        let mut menus = easyel_menu::load_from(&source);
        if menus.is_empty() {
            return;
        }
        menus.push(self.own_symbols_menu());
        menus.extend(easyel_menu::exercises());
        let toolbars = easyel_menu::toolbars_from(&source);
        if !toolbars.is_empty() {
            self.toolbars = toolbars;
        }
        self.hotkeys = menus
            .iter()
            .flat_map(|menu| &menu.entries)
            .filter(|entry| commands::parse(&entry.command).is_some())
            .filter_map(|entry| {
                hotkey(&entry.shortcut)
                    .map(|(modifiers, key)| (modifiers, key, entry.command.clone()))
            })
            .collect();
        self.demo_menus = menus;
        self.menu_source = source;
    }

    /// "Egna": the user's own FCW symbols, one entry per file in the chosen folder
    /// and one submenu per subfolder.
    fn own_symbols_menu(&self) -> easyel_menu::Menu {
        let entry =
            |label: String, command: String, depth: usize, submenu: bool| easyel_menu::Entry {
                label,
                command,
                depth,
                submenu,
                shortcut: String::new(),
            };
        let mut entries = vec![
            entry(
                "Mapp för egna symboler...".into(),
                "EGNADIR".into(),
                0,
                false,
            ),
            entry("Skapa (spara) ny symbol...".into(), "EGNANY".into(), 0, false),
            entry("-".into(), String::new(), 0, false),
        ];
        let listing = |folder: &std::path::Path| {
            let mut found: Vec<std::path::PathBuf> = std::fs::read_dir(folder)
                .into_iter()
                .flatten()
                .flatten()
                .map(|item| item.path())
                .collect();
            found.sort();
            found
        };
        let is_fcw = |path: &std::path::Path| {
            path.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("fcw"))
        };
        let name = |path: &std::path::Path| {
            path.file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        };
        let insert = |path: &std::path::Path| format!("ELINSERT;{};1;", path.display());
        let is_fcw = |path: &std::path::Path| is_fcw(path) || path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("json"));
        match &self.own_symbol_dir {
            Some(folder) => {
                for path in listing(folder) {
                    if path.is_dir() {
                        let files: Vec<_> = listing(&path)
                            .into_iter()
                            .filter(|file| is_fcw(file))
                            .collect();
                        if !files.is_empty() {
                            entries.push(entry(name(&path), String::new(), 0, true));
                            entries.extend(
                                files
                                    .iter()
                                    .map(|file| entry(name(file), insert(file), 1, false)),
                            );
                        }
                    } else if is_fcw(&path) {
                        entries.push(entry(name(&path), insert(&path), 0, false));
                    }
                }
                if entries.len() == 2 {
                    entries.push(entry(
                        format!("(inga FCW-filer i {})", folder.display()),
                        String::new(),
                        0,
                        false,
                    ));
                }
            }
            None => entries.push(entry("(ingen mapp vald)".into(), String::new(), 0, false)),
        }
        easyel_menu::Menu {
            title: "Egna".into(),
            entries,
        }
    }

    /// Runs an EasyEL command from a menu, toolbar, icon menu, hotkey or the command line.
    fn run_command(&mut self, ctx: &egui::Context, raw: &str) {
        let raw = raw.trim();
        if raw.is_empty() || self.drag_origin.is_some() {
            return;
        }
        if self.turn.is_some() {
            if let Ok(degrees) = raw.replace(',', ".").parse::<f32>() {
                self.finish_turn(degrees);
                return;
            }
        }
        // Att ange koordinater: `x,y`, `@dx,dy` or `<vinkel,sträcka` as a click. A wall's
        // or door's single number (also with a decimal comma) is a length, not a point.
        let lengths = (matches!(self.tool, Some(Tool::Wall | Tool::Room | Tool::Door)) || self.text_placing.is_some())
            && !raw.starts_with(['@', '<']);
        if !lengths && self.tool.is_some_and(|tool| tool != Tool::Select) {
            let last = self.path_points.last().copied().or(self.start).or(self.last_point);
            if let Some(point) = typed_coordinate(raw, last) {
                self.typed_point = Some(point);
                self.status = format!("Punkt {:.2},{:.2}", point[0], -point[1]);
                ctx.request_repaint();
                return;
            }
        }
        if self.tool == Some(Tool::Door) && self.door_place.is_none() {
            if let Ok(value) = raw.replace(',', ".").parse::<f32>() {
                // A typed distance from the nearer wall end, as EasyEL's measure shows.
                let cursor = Pos2::from(self.wall_cursor);
                if let Some((index, a, b, _)) = self.door_spot(cursor, f32::MAX, Some(value)) {
                    self.place_opening(index, a, b);
                }
                return;
            }
        }
        if let Some(placing) = &mut self.text_placing {
            if let Ok(value) = raw.replace(',', ".").parse::<f32>() {
                // A typed text height (in drawing units, like a few hundred mm).
                if value > 0.0 {
                    placing.set_height(value);
                }
                return;
            }
        }
        if self.tool == Some(Tool::ImportedSymbol) && !self.lock_walls().is_empty() {
            // Ett mått: the symbol goes that far from the wall's corner (a variant
            // number still picks the variant).
            let variant = raw.parse::<usize>().ok().zip(self.symbol_file.clone()).is_some_and(|(number, (file, _))| self.symbol_numbers(&file).contains(&number));
            if let (false, Ok(distance)) = (variant, calculate(raw)) {
                self.symbol_distance = Some(distance.max(0.0) as f32);
                self.status = format!("Symbolen placeras {distance} från hörnet · klicka vid väggen");
                return;
            }
        }
        if let (Some(Tool::ImportedSymbol), Some((file, _)), Ok(number)) = (self.tool, self.symbol_file.clone(), raw.parse::<usize>()) {
            // Växla symbol: the variant with this number.
            if self.symbol_numbers(&file).contains(&number) {
                self.insert_symbol(&file, number);
            } else {
                self.status = format!("Symbolen har ingen variant {number}");
            }
            return;
        }
        if matches!(self.tool, Some(Tool::Terminal | Tool::SewTerminal)) {
            if let Ok(value) = raw.parse::<u32>() {
                // Rita plint: how many conductors; Sy plint: which level.
                if self.tool == Some(Tool::Terminal) {
                    self.terminal_count = value.clamp(1, 60) as usize;
                } else {
                    self.sew_level = value.max(1);
                }
                return;
            }
        }
        if matches!(self.tool, Some(Tool::Wall | Tool::Room)) {
            if let Ok(value) = raw.replace(',', ".").parse::<f32>() {
                self.wall_number(value);
                return;
            }
        }
        if let Some((_, command)) = self.aliases.iter().find(|(key, _)| key.eq_ignore_ascii_case(raw)).cloned() {
            if !command.eq_ignore_ascii_case(raw) {
                self.run_command(ctx, &command);
                return;
            }
        }
        let Some(actions) = commands::parse(raw) else {
            self.status = format!("Kommandot {raw} finns inte i EasyCraftEL ännu");
            return;
        };
        self.last_command = raw
            .trim_start_matches(['|', '~'])
            .split([';', ' '])
            .find(|word| {
                !word.is_empty() && !matches!(word.to_uppercase().as_str(), "LSTYLE" | "FSTYLE")
            })
            .unwrap_or(raw)
            .to_uppercase();
        let upper = raw.to_uppercase();
        if !["LOADMAC", "SAVEMAC", "EDITMAC", "CLEARM", "SCRIPT"].iter().any(|word| upper.contains(word)) {
            self.command_log.push(raw.to_string());
        }
        for action in actions {
            self.apply(ctx, action);
        }
    }

    fn apply(&mut self, ctx: &egui::Context, action: commands::Action) {
        use commands::Action;
        match action {
            Action::Tool(Tool::Text) if self.pending_text.is_none() => {
                // EasyEL: write the text first, then place it.
                self.select_tool(Tool::Text);
                self.draw_color = None;
                self.text_placing_next = true;
                self.text_dialog = Some(TextDialog { anchor: [0.0, 0.0], existing: None, value: String::new(), frame: TextFrame::Plain });
            }
            Action::Tool(tool) => {
                self.select_tool(tool);
                self.draw_color = None;
            }
            Action::Channel => {
                let [width, distance] = self.channel_size;
                self.channel_dialog = Some(ChannelDialog {
                    kind: self.channel_kind,
                    width: if width > 0.0 { width } else { 200.0 },
                    lock: !self.channel_unlocked,
                    distance: if distance > 0.0 { distance } else { 100.0 },
                });
            }
            Action::Construct { kind, arrows, reverse } => {
                let again = self.construct == kind && self.construct_value > 0.0;
                self.construct = kind;
                self.construct_arrows = arrows;
                self.construct_reverse = reverse;
                match kind.value() {
                    Some((label, default)) => {
                        let value = if again { self.construct_value } else { default };
                        self.number_dialog = Some(NumberDialog {
                            kind: NumberKind::Construct,
                            fields: vec![(label, format!("{value}"))],
                        });
                    }
                    None => self.select_tool(Tool::Construct),
                }
            }
            Action::RoundCorner { chamfer, trim } => {
                self.corner_chamfer = chamfer;
                self.corner_trim = trim;
                let size = if self.corner_size > 0.0 { self.corner_size } else { 10.0 };
                self.number_dialog = Some(NumberDialog {
                    kind: NumberKind::Corner,
                    fields: vec![(if chamfer { "Avstånd från hörnet:" } else { "Radie:" }, format!("{size}"))],
                });
            }
            Action::Offset(mode) => {
                self.offset_mode = mode;
                let distance = if self.offset_distance > 0.0 { self.offset_distance } else { 10.0 };
                self.number_dialog = Some(NumberDialog {
                    kind: NumberKind::Offset,
                    fields: vec![("Avstånd:", format!("{distance}"))],
                });
            }
            Action::TrimLength => {
                let length = if self.trim_length > 0.0 { self.trim_length } else { 100.0 };
                self.number_dialog = Some(NumberDialog {
                    kind: NumberKind::TrimLength,
                    fields: vec![("Längd:", format!("{length}"))],
                });
            }
            Action::ScaleXY | Action::ScaledCopies | Action::RotatedCopies | Action::CircularArray => {
                if self.require_selection() {
                    let (kind, fields) = match action {
                        Action::ScaleXY => (NumberKind::ScaleXY, vec![("Skala X:", "1".into()), ("Skala Y:", "1".into())]),
                        Action::ScaledCopies => (NumberKind::ScaledCopies, vec![("Antal kopior:", "3".into()), ("Skalfaktor:", "0.8".into())]),
                        Action::RotatedCopies => (NumberKind::RotatedCopies, vec![("Antal kopior:", "3".into()), ("Vinkel (grader):", "30".into())]),
                        _ => (NumberKind::CircularArray, vec![("Antal (hela varvet):", "6".into())]),
                    };
                    self.number_dialog = Some(NumberDialog { kind, fields });
                }
            }
            Action::DrawOrder(step) => {
                if self.require_selection() {
                    self.draw_order(step);
                }
            }
            Action::Connect => self.connect_selection(),
            Action::AddArrowheads => {
                if self.require_selection() {
                    self.checkpoint();
                    let mut count = 0;
                    for index in self.selection() {
                        if self.marks[index].tool == Tool::Path {
                            add_arrowheads(&mut self.marks[index], 1);
                            count += 1;
                        }
                    }
                    self.status = format!("Pilhuvud på {count} linjer");
                }
            }
            Action::ClearColor => {
                if self.require_selection() {
                    self.checkpoint();
                    for index in self.selection() {
                        self.marks[index].color = None;
                    }
                    self.status = "Ritningsfärg".into();
                }
            }
            Action::ToSheet { copy } => {
                if self.require_selection() {
                    self.to_sheet = Some(copy);
                }
            }
            Action::DrawColor(number) => self.draw_color = Some(fastcad_color(number)),
            Action::TextRules => self.show_text_rules = true,
            Action::ResetTextRules => {
                self.settings.text_rules = designations::default_rules();
                let _ = self.settings.save();
                self.status = "Textreglerna är uppdaterade".into();
            }
            Action::UpdateReferences => self.update_references(),
            Action::ExportMarking => self.export_marking(),
            Action::NameTable { prefix } => self.name_table(prefix),
            Action::PartNumberText => {
                self.select_tool(Tool::Text);
                self.pending_text = Some(format!("({})", self.next_part_number()));
                self.status = "Infoga partnummer: ange var numret ska stå".into();
            }
            Action::RevisionSummary => self.revision_summary(),
            Action::TextHeight => {
                self.number_dialog = Some(NumberDialog {
                    kind: NumberKind::TextHeight,
                    fields: vec![("Texthöjd (markerade texter, annars alla):", format!("{}", self.settings.text_height))],
                });
            }
            Action::RenamePage => {
                let (floor, _) = sheets::split(&self.active_sheet());
                self.number_dialog = Some(NumberDialog {
                    kind: NumberKind::RenamePage,
                    fields: vec![("Nytt bladnummer:", format!("{floor}"))],
                });
            }
            Action::RenumberPages => self.renumber_pages(),
            Action::CopyPages => self.pick_pages_to_copy(),
            Action::MoveFrame => self.move_frame(),
            Action::PagesToSheets => self.pages_to_sheets(),
            Action::Language => {
                self.checkpoint();
                let mut count = 0;
                for mark in self.marks.iter_mut().filter(|mark| !mark.other_language.is_empty()) {
                    std::mem::swap(&mut mark.text, &mut mark.other_language);
                    count += 1;
                }
                self.other_language = !self.other_language;
                self.status = format!(
                    "Språk: {} · {count} språkberoende texter",
                    if self.other_language { "det andra språket" } else { "svenska" }
                );
            }
            Action::LanguageDependent => match self.selected.filter(|&index| self.marks[index].tool == Tool::Text) {
                Some(index) => {
                    let mark = &self.marks[index];
                    let other = if mark.other_language.is_empty() { mark.text.clone() } else { mark.other_language.clone() };
                    self.info = None;
                    self.text_dialog = Some(TextDialog {
                        anchor: mark.start,
                        existing: Some(index),
                        value: other,
                        frame: TextFrame::OtherLanguage(index),
                    });
                    self.status = "Skriv texten på det andra språket".into();
                }
                None => {
                    self.select_tool(Tool::Select);
                    self.status = "Markera texten som ska bli språkberoende och välj kommandot igen".into();
                }
            },
            Action::SymbolsOnly => {
                self.symbols_only = !self.symbols_only;
                self.status = if self.symbols_only { "Visar endast symboler".into() } else { "Visar allt".into() };
            }
            Action::Choices(key) => self.choices(ctx, key),
            Action::Apparatus { horizontal } => {
                let mut form = apparatus::Apparatus::new(horizontal);
                // The next free name, as for any symbol.
                let names = self.names();
                let number = designations::next_free(names.iter().map(|(name, ..)| name.as_str()), "B");
                form.name = designations::format("B", number, self.settings.designation_dash);
                self.apparatus_dialog = Some(form);
            }
            Action::ContactMirror { .. } => self.mirror_dialog = Some(MirrorForm::default()),
            Action::CabinetDimension => {
                self.select_tool(Tool::Dimension);
                self.dimension_kind = geometry::DimKind::Parallel;
                self.dimension_scale = 10.0;
                self.status = "Skåpmått: måtten visas i skala 1:10".into();
            }
            Action::PhaseOrder => self.phase_order(),
            Action::SymbolColor { own: true } => {
                self.color_symbols = true;
                self.color_dialog = Some([200, 0, 0]);
            }
            Action::SymbolColor { own: false } => {
                self.checkpoint();
                for mark in self.marks.iter_mut().filter(|mark| count_name(mark).is_some()) {
                    mark.color = None;
                }
                self.status = "Symbolerna har ritningsfärg".into();
            }
            Action::SymbolDefinitions { rename } => self.symbol_definitions = Some((rename, String::new())),
            Action::Model3d => self.export_model(),
            Action::TextToLines => self.texts_to_lines(),
            Action::ImportPdf => self.import_pdf(),
            Action::SetArial => {
                self.status = "Alla texter ritas redan med samma typsnitt i EasyCraftEL".into();
            }
            Action::Template(file) => {
                let name = file.trim_start_matches('#').replace('\\', "/");
                let name = name.strip_prefix("Ritramar/").or_else(|| name.strip_prefix("ritramar/")).unwrap_or(&name);
                if name.eq_ignore_ascii_case("METRIC.FCT") || symbol_library::find_frame_file(name).is_none() {
                    // Utan ritram.
                    self.template.clear();
                } else {
                    self.template = name.to_string();
                }
            }
            Action::ChooseTemplate => {
                self.pick_template = true;
                self.frame_picker = Some(false);
            }
            Action::Flip => {
                if self.redo.is_empty() {
                    self.undo();
                } else {
                    self.redo();
                }
            }
            Action::Background => {
                self.settings.white_background = !self.settings.white_background;
                self.settings.apply_theme();
                let _ = self.settings.save();
            }
            Action::Extents => {
                let bounds = self
                    .marks
                    .iter()
                    .filter(|mark| self.on_active_floor(mark))
                    .map(mark_bounds)
                    .reduce(egui::Rect::union);
                self.info = Some(match bounds {
                    Some(rect) => (
                        "Hur stor är ritningen".into(),
                        format!(
                            "Bredd: {:.0}\nHöjd: {:.0}\nFrån ({:.0}, {:.0}) till ({:.0}, {:.0})\n{} objekt",
                            rect.width(),
                            rect.height(),
                            rect.min.x,
                            -rect.max.y,
                            rect.max.x,
                            -rect.min.y,
                            self.marks.len()
                        ),
                    ),
                    None => ("Hur stor är ritningen".into(), "Ritningen är tom".into()),
                });
            }
            Action::SaveView => {
                self.named_view = Some((self.view_offset, self.view_log_zoom));
                self.status = "Vyn sparad · Zooma till sparad vy går tillbaka".into();
            }
            Action::OtherMenus => {
                let at = ctx.input(|input| input.pointer.latest_pos()).unwrap_or(Pos2::new(200.0, 60.0));
                let entries = symbol_library::menu_files()
                    .filter(|(name, _)| name.to_lowercase().ends_with(".mnu"))
                    .map(|(name, _)| easyel_menu::Entry {
                        label: name.trim_start_matches("Fler/").rsplit_once('.').map_or(name, |(stem, _)| stem).to_string(),
                        command: format!("|ELMENU;#Menyer\\{};", name.replace('/', "\\")),
                        depth: 0,
                        submenu: false,
                        shortcut: String::new(),
                    })
                    .collect();
                self.context_menu = Some((entries, at));
            }
            Action::Protect => self.protect(),
            Action::Neighbour(step) => self.open_neighbour(step),
            Action::Restore => {
                let folder = std::env::var_os("APPDATA").map(|base| std::path::Path::new(&base).join("EasyCraftEL").join("backup"));
                let mut dialog = rfd::FileDialog::new().add_filter("EasyCraftEL", &["json"]);
                if let Some(folder) = folder {
                    dialog = dialog.set_directory(folder);
                }
                if let Some(path) = dialog.pick_file() {
                    if let Err(error) = self.open_path(path) {
                        self.status = format!("Kunde inte öppna: {error}");
                    }
                    // A backup is saved under a new name.
                    self.document_path = None;
                }
            }
            Action::Discard => match self.document_path.clone() {
                Some(path) => {
                    if let Err(error) = self.open_path(path) {
                        self.status = format!("Kunde inte läsa om ritningen: {error}");
                    } else {
                        self.status = "Ändringarna sedan senaste sparning är borttagna".into();
                    }
                }
                None => self.status = "Ritningen är inte sparad än".into(),
            },
            Action::RenameFile => self.rename_file(),
            Action::DeleteFile => self.delete_file(),
            Action::ConvertFiles => self.convert_files(),
            Action::Script => {
                if let Some(path) = rfd::FileDialog::new().add_filter("Skript", &["scr", "txt", "mac"]).pick_file() {
                    self.run_script(ctx, &path);
                }
            }
            Action::Macro(op) => self.macro_command(ctx, op),
            Action::ColorMap(op) => self.color_map(op),
            Action::Charset { to_dos } => {
                if self.require_selection() {
                    self.checkpoint();
                    let mut count = 0;
                    for index in self.selection() {
                        let mark = &mut self.marks[index];
                        if mark.tool == Tool::Text {
                            mark.text = convert_charset(&mark.text, to_dos);
                            count += 1;
                        }
                    }
                    self.status = format!("{count} texter konverterade");
                }
            }
            Action::TextFromFile => {
                if let Some(path) = rfd::FileDialog::new().add_filter("Text", &["txt"]).pick_file() {
                    match std::fs::read(&path) {
                        Ok(bytes) => {
                            let text = String::from_utf8(bytes.clone())
                                .unwrap_or_else(|_| bytes.iter().map(|&byte| byte as char).collect());
                            self.select_tool(Tool::Text);
                            self.pending_text = Some(text.replace("\r\n", "\n").trim_end().to_string());
                            self.status = "Ange var texten ska stå".into();
                        }
                        Err(error) => self.status = format!("Kunde inte läsa filen: {error}"),
                    }
                }
            }
            Action::ExportTexts => self.export_texts(),
            Action::ImportDxf => self.import_dialog = Some(self.last_import),
            Action::TrunkWire => {
                self.select_tool(Tool::Wire);
                self.line_style = TRUNK.into();
            }
            Action::ZoomNamed => match self.named_view {
                Some((offset, zoom)) => {
                    self.remember_view();
                    self.view_offset = offset;
                    self.view_log_zoom = zoom;
                }
                None => {
                    self.remember_view();
                    self.fit_view = true;
                }
            },
            Action::ZoomAll => {
                self.remember_view();
                self.fit_view = true;
            }
            Action::ZoomIn => {
                self.remember_view();
                self.zoom_by(2.0);
            }
            Action::ZoomOut => {
                self.remember_view();
                self.zoom_by(0.5);
            }
            Action::ZoomWindow => {
                self.zoom_window = Some(None);
                self.status = "Zooma fönster: klicka i två hörn".into();
            }
            Action::ZoomLast => match self.last_view.take() {
                Some((offset, zoom)) => {
                    self.last_view = Some((self.view_offset, self.view_log_zoom));
                    self.view_offset = offset;
                    self.view_log_zoom = zoom;
                }
                None => self.status = "Ingen tidigare vy".into(),
            },
            Action::ObjectSnap(mode) => {
                self.snap_mode = Some(mode);
                self.status = format!("Punktlåsning: {} för nästa punkt", mode.label());
            }
            Action::Rotate => {
                if self.require_selection() {
                    let indices = self.selection();
                    self.turn = Some(Turn { indices, pivot: None });
                    self.status = "Välj punkt att rotera kring".into();
                }
            }
            Action::Scale => {
                if self.require_selection() {
                    self.transform_dialog = Some(TransformDialog { kind: TransformKind::Scale, value: "2".into() });
                }
            }
            Action::MirrorCopyX | Action::MirrorCopyY | Action::Mirror => {
                if let Some(bounds) = self.selection_bounds().filter(|_| self.require_selection()) {
                    let map: Box<dyn Fn(Pos2) -> Pos2> = match action {
                        // Copies land next to the original, mirrored about its right/lower edge.
                        Action::MirrorCopyX => {
                            Box::new(move |p: Pos2| Pos2::new(2.0 * bounds.max.x - p.x, p.y))
                        }
                        Action::MirrorCopyY => {
                            Box::new(move |p: Pos2| Pos2::new(p.x, 2.0 * bounds.max.y - p.y))
                        }
                        _ => Box::new(move |p: Pos2| Pos2::new(2.0 * bounds.center().x - p.x, p.y)),
                    };
                    self.checkpoint();
                    let first = self.marks.len();
                    for index in self.selection() {
                        let mut mark = self.marks[index].clone();
                        geometry::transform(&mut mark, &*map, 1.0);
                        if action == Action::Mirror {
                            self.marks[index] = mark;
                        } else {
                            self.marks.push(mark);
                        }
                    }
                    if action != Action::Mirror {
                        self.set_selection((first..self.marks.len()).collect());
                    }
                }
            }
            Action::ClipCopy | Action::ClipCut => {
                if self.require_selection() {
                    self.clipboard = self
                        .selection()
                        .into_iter()
                        .map(|index| self.marks[index].clone())
                        .collect();
                    // Also as a picture for other programs (Word, mail …).
                    let copied: Vec<&Mark> = self.clipboard.iter().collect();
                    if let Some(picture) = raster(&copied, 2000) {
                        ctx.copy_image(picture);
                    }
                    if action == Action::ClipCut {
                        self.remove_selection();
                    }
                    self.status = "Kopierat till urklipp – kan också klistras in som bild i andra program".into();
                }
            }
            Action::Paste => {
                if self.clipboard.is_empty() {
                    self.status = "Urklippet är tomt".into();
                } else {
                    self.checkpoint();
                    self.select_tool(Tool::Select);
                    let first = self.marks.len();
                    for mut mark in self.clipboard.clone() {
                        geometry::transform(&mut mark, &|p| p + Vec2::splat(20.0), 1.0);
                        mark.sheet.clear();
                        self.marks.push(mark);
                    }
                    self.set_selection((first..self.marks.len()).collect());
                }
            }
            Action::Pdf => self.export_pdf(),
            Action::Notes => self.show_notes = true,
            Action::Settings(page) => self.settings_page = Some(page),
            Action::JunctionSwap(kind) => match kind {
                None => {
                    let at = ctx.input(|input| input.pointer.latest_pos()).unwrap_or_default();
                    let entries = JUNCTION_KINDS
                        .iter()
                        .map(|(name, label)| easyel_menu::Entry {
                            label: (*label).to_string(),
                            command: format!("|INSTBYTKOPPL;{};", if name.is_empty() { "punkt" } else { name }),
                            depth: 0,
                            submenu: false,
                            shortcut: String::new(),
                        })
                        .collect();
                    self.context_menu = Some((entries, at));
                }
                Some(kind) => {
                    let wanted = if kind.eq_ignore_ascii_case("punkt") { "" } else { kind.as_str() };
                    self.junction_kind = JUNCTION_KINDS.iter().position(|(name, _)| name.eq_ignore_ascii_case(wanted)).unwrap_or(0);
                    self.select_tool(Tool::JunctionSwap);
                    self.status = format!("Nästa kopplingspunkt: {}", JUNCTION_KINDS[self.junction_kind].1);
                }
            },
            Action::NewColor => {
                self.color_dialog = Some(self.marks.iter().find_map(|mark| mark.color).unwrap_or([255, 0, 0]));
            }
            Action::DesignMode => {
                self.design_mode = !self.design_mode;
                self.status = if self.design_mode {
                    "Designmode på: symbolernas namn visas · DM stänger av".into()
                } else {
                    "Designmode av".into()
                };
            }
            Action::NextFrame => {
                let frames = self.frame_areas();
                if frames.is_empty() {
                    self.status = "Ritningen har ingen ritram".into();
                } else {
                    self.frame_turn = (self.frame_turn + 1) % frames.len();
                    self.remember_view();
                    self.fit_rect = Some(frames[self.frame_turn]);
                    self.status = format!("Ritram {} av {}", self.frame_turn + 1, frames.len());
                }
            }
            Action::ExerciseMenu => match symbol_library::find_menu("ovningar.mnu") {
                Some(bytes) => {
                    let at = ctx.input(|input| input.pointer.latest_pos()).unwrap_or_default();
                    let entries = easyel_menu::context_menu(bytes)
                        .into_iter()
                        .map(|mut entry| {
                            if entry.label.ends_with('>') {
                                // A heading of the exercise menu.
                                entry.label = entry.label.trim_end_matches('>').to_uppercase();
                            }
                            entry
                        })
                        .collect();
                    self.context_menu = Some((entries, at));
                }
                None => self.status = "Övningsmenyn finns inte".into(),
            },
            Action::BallExplanation => {
                self.select_tool(Tool::TextBall);
                self.ball_explanation = true;
            }
            Action::KeepSnap => {
                self.snap_keep = !self.snap_keep;
                self.status = if self.snap_keep {
                    "Aktivt snäpp: punktlåset gäller tills du trycker Esc".into()
                } else {
                    "Aktivt snäpp av".into()
                };
            }
            Action::RescaleSymbols => {
                self.number_dialog = Some(NumberDialog { kind: NumberKind::RescaleSymbols, fields: vec![("Skalfaktor:", "1".into())] });
            }
            Action::SelectWalls => {
                let names = self.sheet_names();
                let target = names.iter().find(|name| *name == DEFAULT_SHEET).or(names.first()).cloned().unwrap_or(DEFAULT_SHEET.into());
                self.move_sheet_dialog = Some(MoveToSheet { target, by_example: true, picked: Vec::new() });
            }
            Action::TitleBlock => {
                let fields = self.title_block_fields();
                if fields.is_empty() {
                    self.status = "Våningen har inget ritningshuvud – sätt in en ritram först".into();
                } else {
                    // A drawing of several pages: fields the same on every page apply to all.
                    let pages = self.frame_pages();
                    self.title_block_scope = fields
                        .iter()
                        .map(|(caption, value, ..)| {
                            let everywhere = pages.len() > 1
                                && pages.iter().all(|page| {
                                    self.title_block_fields_on(*page).iter().any(|(name, other, ..)| name == caption && other == value)
                                });
                            if everywhere { HeadScope::All } else { HeadScope::Current }
                        })
                        .collect();
                    self.title_block = Some(fields.into_iter().map(|(caption, value, _, _)| (caption, value)).collect());
                }
            }
            Action::FindInFiles => {
                let needle = self.find_dialog.as_ref().map(|dialog| dialog.find.clone()).filter(|find| !find.trim().is_empty());
                match needle {
                    None => {
                        self.find_dialog = Some(FindDialog::new(false));
                        self.status = "Skriv vad du söker efter och välj Sök i filer igen".into();
                    }
                    Some(needle) => {
                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                            let hits = Self::find_in_files(&folder, &needle);
                            self.file_hits = Some((needle, hits));
                        }
                    }
                }
            }
            Action::ExportDxf => self.file_request = Some(FileRequest::ExportDxf),
            Action::Backup => self.backup(),
            Action::SaveDetail => {
                let selection = self.selection();
                if selection.is_empty() {
                    self.status = "Markera det som ska sparas som detalj först".into();
                } else if let Some(path) = rfd::FileDialog::new().add_filter("Detalj", &["json"]).set_file_name("detalj.json").save_file() {
                    let corner = self.selection_bounds().map_or(Pos2::ZERO, |bounds| bounds.left_top());
                    let detail: Vec<Mark> = selection
                        .iter()
                        .map(|&index| {
                            let mut mark = self.marks[index].clone();
                            geometry::transform(&mut mark, &|p| p - corner.to_vec2(), 1.0);
                            mark.sheet.clear();
                            mark
                        })
                        .collect();
                    self.status = match serde_json::to_vec_pretty(&detail).map_err(|error| error.to_string()).and_then(|bytes| std::fs::write(&path, bytes).map_err(|error| error.to_string())) {
                        Ok(()) => format!("Detalj sparad: {}", path.display()),
                        Err(error) => format!("Kunde inte spara detaljen: {error}"),
                    };
                }
            }
            Action::InsertDetail(layout) => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_title("Del att infoga")
                    .add_filter("Ritning eller detalj", &["fcw", "json"])
                    .pick_file()
                {
                    match std::fs::read(&path).map_err(|error| error.to_string()).and_then(|bytes| read_part(&bytes)) {
                        Ok(marks) => self.begin_part(marks, layout),
                        Err(error) => self.status = format!("Kunde inte läsa delen: {error}"),
                    }
                }
            }
            Action::WallShading => {
                self.wall_shading = !self.wall_shading;
                self.status = if self.wall_shading { "Skuggade väggar visas" } else { "Väggar visas som linjer" }.into();
            }
            Action::DoorsAndWindows => self.door_dialog = Some(self.door),
            Action::AreaDialog => self.area_dialog = Some(self.area),
            Action::TerminalMode(mode) => self.terminal_mode = mode.min(3),
            Action::Busbar(width) => {
                self.select_tool(Tool::Busbar);
                self.busbar_width = width;
            }
            Action::Notice(text) => self.status = text.into(),
            Action::UnusedContacts => self.info = Some(("Visa lediga kontakter".into(), self.contact_report(None))),
            Action::TubeDialog => self.tube_dialog = Some(self.tube.clone().unwrap_or_default()),
            Action::CabinetLayout { standard: true } => {
                self.normcentral_dialog = Some(self.normcentral.clone().unwrap_or_default());
            }
            Action::CabinetLayout { standard: false } => {
                let cabinet = self.cabinet.clone().unwrap_or_default();
                let place = format!("{:.1},{:.1}", cabinet.at[0], cabinet.at[1]);
                self.cabinet_dialog = Some(CabinetForm {
                    extra: cabinet.extra.first().copied().unwrap_or(cabinet::ExtraDuct { gap: 120.0, height: 40.0, length: 400.0, span: cabinet::Span::Full }),
                    cabinet,
                    place,
                    picked: None,
                    replaces: None,
                });
            }
            Action::BoxesDialog => {
                let scale = self.cabinet.as_ref().map_or(0.1, |cabinet| cabinet.scale);
                self.boxes_dialog = Some(self.boxes.clone().unwrap_or(cabinet::Boxes { scale, ..cabinet::Boxes::default() }));
            }
            Action::ImportPicture | Action::ImportScan => {
                self.picture_sheet = matches!(action, Action::ImportScan).then(|| SCAN_SHEET.to_string());
                let Some(path) = rfd::FileDialog::new()
                    .add_filter("Bilder", &["png", "jpg", "jpeg", "bmp"])
                    .pick_file()
                else {
                    return;
                };
                match std::fs::read(&path).map_err(|error| error.to_string()).and_then(|file| bitmap::import_picture(&file, 1600)) {
                    Ok(picture) => {
                        self.select_tool(Tool::PlacePicture);
                        self.pending_picture = Some(picture);
                    }
                    Err(error) => self.status = format!("Kunde inte läsa bilden: {error}"),
                }
            }
            Action::Properties => {
                if self.require_selection() {
                    self.show_properties = true;
                }
            }
            Action::Legend => self.select_tool(Tool::Legend),
            Action::FramePicker { add } => self.frame_picker = Some(add),
            Action::EraseFrames => {
                let active = self.active_sheet();
                let frame = sheets::label(sheets::split(&active).0, FRAME_SHEET);
                if self.marks.iter().any(|mark| mark.sheet == frame) {
                    self.checkpoint();
                    self.marks.retain(|mark| mark.sheet != frame);
                    self.set_selection(Vec::new());
                    self.status = "Ritramen borttagen".into();
                } else {
                    self.status = "Våningen har ingen ritram".into();
                }
            }
            Action::LoadLayers(file) => match symbol_library::find_frame_file(&file) {
                Some(bytes) => self.load_layer_table(bytes, &file),
                None => self.status = format!("Lagerfilen {file} finns inte"),
            },
            Action::LoadLayersDialog => {
                if let Some(path) = rfd::FileDialog::new().add_filter("Lagerfil", &["lyr"]).pick_file() {
                    match std::fs::read(&path) {
                        Ok(bytes) => self.load_layer_table(&bytes, &path.display().to_string()),
                        Err(error) => self.status = format!("Kunde inte läsa {}: {error}", path.display()),
                    }
                }
            }
            Action::Print => self.open_print(),
            Action::MatrixCopy => {
                if self.require_selection() {
                    let size = self.selection_bounds().map_or(Vec2::splat(100.0), |bounds| bounds.size());
                    self.number_dialog = Some(NumberDialog {
                        kind: NumberKind::Matrix,
                        fields: vec![
                            ("Antal rader:", "2".into()),
                            ("Antal kolumner:", "2".into()),
                            ("Avstånd mellan rader:", format!("{}", (size.y * 1.5).round().max(10.0))),
                            ("Avstånd mellan kolumner:", format!("{}", (size.x * 1.5).round().max(10.0))),
                        ],
                    });
                }
            }
            Action::NumericEdit => {
                let cabinet = self.selection().first().and_then(|&index| {
                    let settings = self.marks[index].text.strip_prefix(CABINET_TAG)?;
                    Some((index, serde_json::from_str::<cabinet::Cabinet>(settings).ok()?))
                });
                if let Some((index, cabinet)) = cabinet {
                    // Ändra skåp: the same dialog as when it was drawn.
                    let place = format!("{:.1},{:.1}", cabinet.at[0], cabinet.at[1]);
                    self.cabinet_dialog = Some(CabinetForm {
                        extra: cabinet.extra.first().copied().unwrap_or(cabinet::ExtraDuct { gap: 120.0, height: 40.0, length: 400.0, span: cabinet::Span::Full }),
                        cabinet,
                        place,
                        picked: None,
                        replaces: Some(index),
                    });
                } else if self.require_selection() {
                    let index = self.selection()[0];
                    let mark = &self.marks[index];
                    let number = |value: f32| format!("{}", (value * 1000.0).round() / 1000.0);
                    let mut fields = vec![("X:", number(mark.start[0])), ("Y:", number(-mark.start[1]))];
                    if matches!(mark.tool, Tool::Wire | Tool::Wall | Tool::Measure) {
                        fields = vec![
                            ("Start X:", number(mark.start[0])),
                            ("Start Y:", number(-mark.start[1])),
                            ("Slut X:", number(mark.end[0])),
                            ("Slut Y:", number(-mark.end[1])),
                        ];
                    } else if mark.tool == Tool::Circle {
                        fields.push(("Radie:", number(Pos2::from(mark.start).distance(Pos2::from(mark.end)))));
                    }
                    self.number_dialog = Some(NumberDialog { kind: NumberKind::Edit(index), fields });
                }
            }
            Action::PurgeSymbols => {
                self.status = "Inga oanvända symboldefinitioner: varje symbol sparas med sin ritning".into();
            }
            Action::NewRevision => {
                self.revision = (self.revision + 1) % 26;
                self.status = format!("Ny revision: {}", char::from(b'A' + self.revision));
            }
            Action::EraseRevisions => {
                let before = self.marks.len();
                let mut after = self.marks.clone();
                after.retain(|mark| !(mark.tool == Tool::Path && mark.text == REVISION_TAG));
                if after.len() == before {
                    self.status = "Inga revideringsmoln eller pilar i ritningen".into();
                } else {
                    self.checkpoint();
                    self.status = format!("{} revideringsmoln och pilar raderade", before - after.len());
                    self.marks = after;
                    self.set_selection(Vec::new());
                }
            }
            Action::LineStyle(style) => {
                self.line_style = if style == "solid" {
                    String::new()
                } else {
                    style
                };
            }
            Action::Arrow { both } => {
                self.select_tool(Tool::Path);
                self.path_arrows = if both { 2 } else { 1 };
            }
            Action::ContextMenu(file) => match symbol_library::find_context_menu(&file) {
                Some(bytes) => {
                    let at = ctx
                        .input(|input| input.pointer.latest_pos())
                        .unwrap_or_default();
                    self.context_menu = Some((easyel_menu::context_menu(bytes), at));
                }
                None => self.status = format!("Menyn {file} finns inte"),
            },
            Action::MirrorAnyLine => {
                if self.require_selection() {
                    let selection = self.selection();
                    self.select_tool(Tool::MirrorLine);
                    self.tool_selection = selection;
                }
            }
            Action::StairDialog => self.stair_dialog = Some(self.stairs),
            Action::WireMarkDialog => self.wire_mark_dialog = Some(self.wire_marking.clone()),
            Action::Trim(mode) => {
                self.select_tool(Tool::Trim);
                self.trim_mode = mode;
            }
            Action::Group => {
                let selection = self.selection();
                if selection.len() < 2 {
                    self.status = "Markera minst två objekt att gruppera".into();
                } else {
                    let (pictures, parts): (Vec<usize>, Vec<usize>) =
                        selection.into_iter().partition(|&index| {
                            matches!(self.marks[index].tool, Tool::Image | Tool::Link)
                        });
                    if let Some(grouped) = geometry::group(
                        &parts
                            .iter()
                            .map(|&index| &self.marks[index])
                            .collect::<Vec<_>>(),
                    ) {
                        self.checkpoint();
                        let mut index = 0;
                        self.marks.retain(|_| {
                            index += 1;
                            !parts.contains(&(index - 1))
                        });
                        self.marks.push(grouped);
                        self.set_selection(vec![self.marks.len() - 1]);
                        self.status = if pictures.is_empty() {
                            format!("{} objekt grupperade", parts.len())
                        } else {
                            format!("{} objekt grupperade (bilder grupperas inte)", parts.len())
                        };
                    }
                }
            }
            Action::Explode => {
                let selection = self.selection();
                if selection.is_empty() {
                    self.status = "Markera symbolen eller gruppen först".into();
                } else {
                    let exploded: Vec<(usize, Vec<Mark>)> = selection
                        .iter()
                        .filter_map(|&index| {
                            geometry::explode(&self.marks[index]).map(|parts| (index, parts))
                        })
                        .collect();
                    if exploded.is_empty() {
                        self.status = "Det markerade går inte att explodera".into();
                    } else {
                        self.checkpoint();
                        let removed: Vec<usize> =
                            exploded.iter().map(|(index, _)| *index).collect();
                        let mut index = 0;
                        self.marks.retain(|_| {
                            index += 1;
                            !removed.contains(&(index - 1))
                        });
                        let first = self.marks.len();
                        self.marks
                            .extend(exploded.into_iter().flat_map(|(_, parts)| parts));
                        self.set_selection((first..self.marks.len()).collect());
                        self.status =
                            format!("Exploderade till {} delar", self.marks.len() - first);
                    }
                }
            }
            Action::About => self.show_about = true,
            Action::OpenUrl(url) => {
                self.status = if url.starts_with("https://") || url.starts_with("http://") {
                    open_externally(&url);
                    format!("Öppnar {url}")
                } else {
                    format!("Ogiltig adress: {url}")
                };
            }
            Action::OpenDoc(file) => match easyel_file(&file) {
                Some(path) => {
                    open_externally(&path.display().to_string());
                    self.status = format!("Öppnar {}", path.display());
                }
                None => {
                    self.status =
                        format!("Dokumentet {file} finns inte (kräver EasyEL-installationen)")
                }
            },
            Action::Find | Action::Replace => {
                let replacing = action == Action::Replace;
                let previous = self.find_dialog.take().or_else(|| self.last_find.take());
                let mut dialog = FindDialog::new(replacing);
                if let Some(previous) = previous {
                    dialog.find = previous.find;
                    dialog.replace = previous.replace;
                    if previous.replacing && replacing {
                        dialog.scope = previous.scope;
                        dialog.matching = previous.matching;
                        dialog.ignore_case = previous.ignore_case;
                    }
                }
                self.find_dialog = Some(dialog);
            }
            Action::CountUp => self.count_up_dialog = Some(self.last_count_up.clone()),
            Action::WireData => self.wire_data_dialog = Some(self.wire_data.clone().unwrap_or_default()),
            Action::Count => {
                let selection = self.selection();
                if selection.is_empty() {
                    self.status = "Markera symbolerna som ska räknas först".into();
                } else {
                    let rows = texts::count(
                        selection
                            .iter()
                            .filter_map(|&index| count_name(&self.marks[index]))
                            .collect::<Vec<_>>()
                            .iter()
                            .map(String::as_str),
                    );
                    self.count_report = Some(CountReport {
                        title: "Räkna".into(),
                        rows,
                    });
                }
            }
            Action::CountAll => {
                let active = self.active_sheet();
                let (floor, _) = sheets::split(&active);
                let names: Vec<String> = self
                    .marks
                    .iter()
                    .filter(|mark| mark.sheet.is_empty() || sheets::split(&mark.sheet).0 == floor)
                    .filter_map(count_name)
                    .collect();
                let rows = texts::count(names.iter().map(String::as_str));
                self.count_report = Some(CountReport {
                    title: format!("Räkna allt · våning {floor:02}"),
                    rows,
                });
            }
            Action::MaterialList => {
                let names: Vec<String> = self.marks.iter().filter_map(material_name).collect();
                let rows = texts::count(names.iter().map(String::as_str));
                self.count_report = Some(CountReport {
                    title: "Använt material".into(),
                    rows,
                });
            }
            Action::Dimension(kind) => {
                self.select_tool(Tool::Dimension);
                self.dimension_kind = kind;
                self.dimension_scale = 1.0;
            }
            Action::Undo => self.undo(),
            Action::Redo => self.redo(),
            Action::Erase if self.selected.is_some() => self.remove_selection(),
            Action::Erase => self.select_tool(Tool::Erase),
            Action::Copy | Action::Move => {
                let copy = action == Action::Copy;
                let selection = self.selection();
                if selection.is_empty() {
                    self.select_tool(Tool::Select);
                    self.status = format!("Markera objekten och välj {} igen", if copy { "Kopiera" } else { "Flytta" });
                } else {
                    // Then where to take hold of them, and where they go.
                    self.carry = Some(Carry { indices: selection, grab: None, copy });
                    self.status = format!("{}: ange varifrån", if copy { "Kopiera" } else { "Flytta" });
                }
            }
            Action::New => self.file_request = Some(FileRequest::New),
            Action::NewWizard(kind) => {
                self.new_wizard = Some(NewWizard { margin: self.settings.print_margin, ..NewWizard::new(kind) })
            }
            Action::Open => self.file_request = Some(FileRequest::Open),
            Action::Save => self.file_request = Some(FileRequest::Save),
            Action::SaveAs => self.file_request = Some(FileRequest::SaveAs),
            Action::Crosshair => self.crosshair = !self.crosshair,
            Action::Snap(step) => {
                self.snap_step = Some(step);
                self.free_cursor = false;
            }
            Action::SymbolSearch => self.show_symbol_library = true,
            Action::Insert { file, variant } => self.insert_symbol(&file, variant),
            Action::IconMenu(file) => self.open_icon_menu(&file),
            Action::EditText => match self
                .selected
                .filter(|&index| self.marks[index].tool == Tool::Text)
            {
                Some(index) => {
                    let mark = &self.marks[index];
                    self.text_dialog = Some(TextDialog {
                        anchor: mark.start,
                        existing: Some(index),
                        value: mark.text.clone(),
                        frame: TextFrame::Plain,
                    });
                }
                None => self.select_tool(Tool::EditText),
            },
            Action::Exit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Action::MenuSet(file) => match symbol_library::find_menu(&file) {
                Some(bytes) => {
                    self.apply_menu_set(easyel_menu::decode(bytes));
                    self.status = format!("Meny: {file}");
                }
                None => self.status = format!("Menyfilen {file} finns inte"),
            },
            // The examples' Avsluta button loads EasyEL's start page, Demo.fcw.
            Action::LoadDrawing(file) if file.rsplit(['\\', '/', '#']).next().is_some_and(|name| name.eq_ignore_ascii_case("demo.fcw")) => {
                self.leave_example(true);
            }
            Action::LoadDrawing(file) => match symbol_library::find(&file) {
                Some(bytes) => {
                    let title = file.rsplit(['\\', '/']).next().unwrap_or(&file).to_string();
                    self.open_original_example(&title, bytes);
                }
                None => self.status = format!("Ritningen {file} finns inte"),
            },
            Action::NewOwnSymbol => {
                if self.own_symbol_dir.is_none() {
                    self.status = "Välj först Mapp för egna symboler i menyn Egna".into();
                } else if self.require_selection() {
                    self.own_symbol_dialog = Some(OwnSymbolForm::default());
                }
            }
            Action::OwnSymbolFolder => {
                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                    save_own_symbol_dir(&folder);
                    self.status = format!("Mapp för egna symboler: {}", folder.display());
                    self.own_symbol_dir = Some(folder);
                    self.apply_menu_set(self.menu_source.clone());
                }
            }
            Action::SheetManager => self.show_sheet_manager = !self.show_sheet_manager,
            Action::NextSheet => self.step_sheet(true),
            Action::PreviousSheet => self.step_sheet(false),
            Action::NextFloor => self.step_floor(true),
            Action::PreviousFloor => self.step_floor(false),
            Action::Point(modifier) => {
                use commands::PointModifier as M;
                let (label, default) = match modifier {
                    M::Percent => ("Procent", 50.0),
                    M::Angle => ("Vinkel (grader)", 45.0),
                    M::Bearing => ("Bäring (grader från norr)", 0.0),
                    _ => {
                        self.point_modifier = Some((modifier, Vec::new(), 0.0));
                        self.status = match modifier {
                            M::Perpendicular => "Vinkelrätt mot: peka på linjen".into(),
                            M::Tangent => "Tangent till: peka på cirkeln".into(),
                            _ => "Punktlåsning: klicka".into(),
                        };
                        return;
                    }
                };
                self.number_dialog = Some(NumberDialog {
                    kind: NumberKind::PointValue(modifier),
                    fields: vec![(label, default.to_string())],
                });
            }
            Action::Like => {
                self.view_pick = Some(ViewPick::Like);
                self.status = "Samma egenskap som: klicka objektet".into();
            }
            Action::Key(key) => self.press_key(key),
            Action::BackSheet => match self.previous_sheet.take() {
                Some(sheet) => self.set_sheet(sheet),
                None => self.status = "Inget tidigare blad".into(),
            },
            Action::InsertPage => self.page_ops = Some(String::new()),
            Action::DimensionStyle => self.show_dimension_style = true,
            Action::SelectBy => self.show_select_by = true,
            Action::Layer(op) => self.layer_command(op),
            Action::Grid(op) => match op {
                commands::GridOp::Step => {
                    self.number_dialog = Some(NumberDialog {
                        kind: NumberKind::GridStep,
                        fields: vec![("Steg", self.snap_step.unwrap_or(20.0).to_string())],
                    });
                }
                commands::GridOp::Align => {
                    self.view_pick = Some(ViewPick::AlignGrid);
                    self.status = "Flytta rutnät: klicka där rutnätet ska börja".into();
                }
                commands::GridOp::Toggle => self.show_grid = !self.show_grid,
                commands::GridOp::Angle => {
                    self.number_dialog = Some(NumberDialog {
                        kind: NumberKind::GridAngle,
                        fields: vec![("Vinkel (grader)", self.grid_angle.to_string())],
                    });
                }
            },
            Action::Info(op) => self.info_command(op),
            Action::ZoomCentre => {
                self.view_pick = Some(ViewPick::ZoomCentre);
                self.status = "Zooma centrum: klicka den nya mittpunkten".into();
            }
            Action::ZoomFit { width } => {
                if let Some(bounds) = self.marks.iter().map(mark_bounds).reduce(egui::Rect::union) {
                    self.remember_view();
                    self.fit_request = Some((bounds, Some(width)));
                }
            }
            Action::ZoomRect([x1, y1, x2, y2]) => {
                // EasyEL's y grows upwards.
                self.remember_view();
                self.fit_request = Some((egui::Rect::from_two_pos(Pos2::new(x1, -y1), Pos2::new(x2, -y2)), None));
            }
            Action::Pan => {
                self.view_pick = Some(ViewPick::Pan(None));
                self.status = "Panorera: klicka punkten att flytta från".into();
            }
            Action::StyleDialog | Action::ColorDialog { .. } => self.show_style = true,
            Action::FillStyle(solid) => self.fill_solid = solid,
            Action::LineWidth => self.show_style = true,
            Action::FrameToggle => {
                self.hide_frame = !self.hide_frame;
                self.status = if self.hide_frame { "Ritram dold".into() } else { "Ritram visas".into() };
            }
            Action::AttachToggle => {
                self.attach = !self.attach;
                self.status = if self.attach { "Automatisk punktlåsning på".into() } else { "Automatisk punktlåsning av".into() };
            }
            Action::Step(on) => {
                self.script_step = on;
                if !on {
                    self.script_queue.clear();
                }
                self.status = if on { "Skript körs stegvis".into() } else { "Skript körs i ett svep".into() };
            }
            Action::RedoAll => {
                let mut count = 0;
                while !self.redo.is_empty() {
                    self.redo();
                    count += 1;
                }
                self.status = format!("{count} steg gjorda om");
            }
            Action::AuxiliaryContact => {
                self.view_pick = Some(ViewPick::AuxContact);
                self.status = "Lägg till hjälpkontakt: klicka kontaktorn".into();
            }
        }
    }

    /// KEY_* buttons: the arrows move the view a quarter, Insert and Tab work as the keys.
    fn press_key(&mut self, key: &str) {
        let step = 120.0;
        match key {
            "up" => self.view_offset.y += step,
            "down" => self.view_offset.y -= step,
            "left" => self.view_offset.x += step,
            "right" => self.view_offset.x -= step,
            // Insert: free cursor on and off (off the grid); Tab: the next sheet.
            "insert" => {
                self.free_cursor = !self.free_cursor;
                self.status = if self.free_cursor { "Fri markör".into() } else { "Markören följer rutnätet".into() };
            }
            _ => self.step_sheet(true),
        }
    }

    /// The object nearest a clicked point on the active floor.
    fn mark_at(&self, point: Pos2, zoom: f32) -> Option<usize> {
        self.marks.iter().rposition(|mark| {
            self.on_active_floor(mark)
                && !self.hidden_sheets.contains(&mark.sheet)
                && hit_distance(mark, point) <= 8.0 / zoom
        })
    }

    fn finish_view_pick(&mut self, pick: ViewPick, world: Pos2, viewport: Vec2, zoom: f32) {
        match pick {
            ViewPick::ZoomCentre => {
                self.remember_view();
                self.view_offset = viewport * 0.5 - world.to_vec2() * zoom;
            }
            ViewPick::Pan(None) => {
                self.view_pick = Some(ViewPick::Pan(Some(world.into())));
                self.status = "Panorera: klicka punkten att flytta till".into();
            }
            ViewPick::Pan(Some(from)) => {
                self.remember_view();
                self.view_offset += (world - Pos2::from(from)) * zoom;
            }
            ViewPick::Id => {
                let text = format!("X {:.3}  Y {:.3}", world.x, -world.y);
                self.status = format!("Punkt: {text}");
                self.info = Some(("Identifiera punkt".into(), text));
            }
            ViewPick::AlignGrid => {
                self.grid_origin = world.into();
                self.status = format!("Rutnätet börjar i X {:.3} Y {:.3}", world.x, -world.y);
            }
            ViewPick::Like | ViewPick::HideSheet | ViewPick::SetSheet | ViewPick::AuxContact => {
                let Some(index) = self.mark_at(world, zoom) else {
                    self.status = "Inget objekt där".into();
                    return;
                };
                let mark = &self.marks[index];
                match pick {
                    ViewPick::Like => {
                        self.draw_color = mark.color;
                        self.draw_pen = mark.pen;
                        self.line_style.clone_from(&mark.style);
                        self.status = "Ritar med objektets färg, pennbredd och linjetyp".into();
                    }
                    ViewPick::HideSheet if mark.sheet == self.active_sheet() => {
                        self.status = "Det aktiva bladet kan inte döljas".into();
                    }
                    ViewPick::HideSheet => {
                        self.status = format!("Bladet {} är dolt", mark.sheet);
                        self.hidden_sheets.insert(mark.sheet.clone());
                    }
                    ViewPick::SetSheet => {
                        let sheet = mark.sheet.clone();
                        self.set_sheet(sheet);
                    }
                    _ => {
                        let name = mark
                            .labels
                            .iter()
                            .map(|label| label.text.trim())
                            .find(|text| designations::split(text).is_some() && !designations::is_reference(text))
                            .map(str::to_string);
                        match name {
                            Some(name) => {
                                self.status = format!("Placera hjälpkontakten till {name}");
                                self.pending_designation = Some(name);
                                self.insert_symbol("#symbol\\vertikal\\givare\\slukon", 1);
                            }
                            None => self.status = "Symbolen har ingen benämning".into(),
                        }
                    }
                }
            }
        }
    }

    /// DSTYLES / ASTYLE: what dimensions look like.
    fn dimension_style_window(&mut self, ctx: &egui::Context) {
        if !self.show_dimension_style {
            return;
        }
        let mut open = true;
        let mut draw = None;
        let mut changed = false;
        egui::Window::new("Måttsättning")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                let style = &mut self.settings.dimension_style;
                egui::Grid::new("dimension_style").num_columns(2).show(ui, |ui| {
                    ui.strong("Pilar");
                    ui.end_row();
                    ui.label("Typ");
                    egui::ComboBox::from_id_salt("arrowhead")
                        .selected_text(geometry::Arrowhead::ALL.iter().find(|(kind, _)| *kind == style.arrow).map_or("", |(_, name)| *name))
                        .show_ui(ui, |ui| {
                            for (kind, name) in geometry::Arrowhead::ALL {
                                changed |= ui.selectable_value(&mut style.arrow, kind, name).changed();
                            }
                        });
                    ui.end_row();
                    for (label, value) in [("Längd", &mut style.arrow_length), ("Höjd", &mut style.arrow_height)] {
                        ui.label(label);
                        changed |= ui.add(egui::DragValue::new(value).range(0.0..=10000.0).speed(1.0)).changed();
                        ui.end_row();
                    }
                    ui.strong("Måttlinjer");
                    ui.end_row();
                    for (label, value) in [("Avstånd till objektet", &mut style.offset), ("Förlängning förbi måttlinjen", &mut style.extend)] {
                        ui.label(label);
                        changed |= ui.add(egui::DragValue::new(value).range(0.0..=10000.0).speed(1.0)).changed();
                        ui.end_row();
                    }
                    ui.strong("Text");
                    ui.end_row();
                    ui.label("Texthöjd");
                    changed |= ui.add(egui::DragValue::new(&mut style.text_height).range(0.1..=10000.0).speed(1.0)).changed();
                    ui.end_row();
                    ui.label("Antal decimaler");
                    changed |= ui.add(egui::DragValue::new(&mut style.decimals).range(0..=6)).changed();
                    ui.end_row();
                    ui.label("Prefix");
                    changed |= ui.text_edit_singleline(&mut style.prefix).changed();
                    ui.end_row();
                    ui.label("Suffix");
                    changed |= ui.text_edit_singleline(&mut style.suffix).changed();
                    ui.end_row();
                    ui.label("");
                    changed |= ui.checkbox(&mut style.centered, "Texten i måttlinjen").changed();
                    ui.end_row();
                    if ui.button("Standard").clicked() {
                        *style = geometry::DimStyle::default();
                        changed = true;
                    }
                    ui.end_row();
                    ui.label("Skala (måttet visar längd × skala)");
                    if self.dimension_scale <= 0.0 {
                        self.dimension_scale = 1.0;
                    }
                    ui.add(egui::DragValue::new(&mut self.dimension_scale).range(0.001..=1000.0).speed(0.1));
                    ui.end_row();
                });
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    use geometry::DimKind;
                    for (kind, label) in [
                        (DimKind::Linear, "Linjärt"),
                        (DimKind::Horizontal, "Horisontellt"),
                        (DimKind::Vertical, "Vertikalt"),
                        (DimKind::Parallel, "Parallellt"),
                        (DimKind::Angle, "Vinkel"),
                        (DimKind::Radius, "Radie"),
                        (DimKind::Diameter, "Diameter"),
                    ] {
                        if ui.button(label).clicked() {
                            draw = Some(kind);
                        }
                    }
                });
            });
        if changed {
            if let Err(error) = self.settings.save() {
                self.status = format!("Kunde inte spara inställningarna: {error}");
            }
        }
        if let Some(kind) = draw {
            let scale = self.dimension_scale;
            self.select_tool(Tool::Dimension);
            self.dimension_kind = kind;
            self.dimension_scale = scale;
            open = false;
        }
        self.show_dimension_style = open;
    }

    /// SELBY: select objects like the selected one, or everything on the sheet.
    fn select_by_window(&mut self, ctx: &egui::Context) {
        if !self.show_select_by {
            return;
        }
        let mut open = true;
        let mut choice = None;
        egui::Window::new("Välj med")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                for (index, label) in [
                    "Allt på aktivt blad",
                    "Samma typ som markerat",
                    "Samma färg som markerat",
                    "Samma linjetyp som markerat",
                    "Samma symbol som markerat",
                    "Vänd markeringen",
                ]
                .into_iter()
                .enumerate()
                {
                    if ui.button(label).clicked() {
                        choice = Some(index);
                    }
                }
            });
        self.show_select_by = open;
        let Some(choice) = choice else {
            return;
        };
        let current = self.selection();
        let model = current.first().map(|&index| self.marks[index].clone());
        if choice != 0 && choice != 5 && model.is_none() {
            self.status = "Markera först ett objekt att jämföra med".into();
            return;
        }
        let chosen: Vec<usize> = (0..self.marks.len())
            .filter(|&index| {
                let mark = &self.marks[index];
                if !self.on_active_sheet(mark) {
                    return false;
                }
                match (choice, &model) {
                    (1, Some(model)) => mark.tool == model.tool,
                    (2, Some(model)) => mark.color == model.color,
                    (3, Some(model)) => mark.style == model.style,
                    (4, Some(model)) => count_name(mark).is_some() && count_name(mark) == count_name(model),
                    (5, _) => !current.contains(&index),
                    _ => true,
                }
            })
            .collect();
        self.status = format!("{} objekt markerade", chosen.len());
        self.select_tool(Tool::Select);
        self.set_selection(chosen);
    }

    /// LAYERDLG: the sheets of the active floor, shown or hidden, and which is active.
    fn layers_window(&mut self, ctx: &egui::Context) {
        if !self.show_layers {
            return;
        }
        let active = self.active_sheet();
        let (floor, _) = sheets::split(&active);
        let names = self.sheet_names();
        let mut open = true;
        let mut activate = None;
        egui::Window::new("Lager")
            .open(&mut open)
            .collapsible(false)
            .default_width(280.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                    for name in &names {
                        let label = sheets::label(floor, name);
                        ui.horizontal(|ui| {
                            let mut shown = !self.hidden_sheets.contains(&label);
                            let is_active = label == active;
                            if ui.add_enabled(!is_active, egui::Checkbox::new(&mut shown, "")).changed() {
                                if shown {
                                    self.hidden_sheets.remove(&label);
                                } else {
                                    self.hidden_sheets.insert(label.clone());
                                }
                            }
                            if ui.selectable_label(is_active, label.as_str()).clicked() {
                                activate = Some(label.clone());
                            }
                        });
                    }
                });
                ui.separator();
                let mut frame = !self.hide_frame;
                if ui.checkbox(&mut frame, "Visa ritram").changed() {
                    self.hide_frame = !frame;
                }
                ui.horizontal(|ui| {
                    if ui.button("Visa alla").clicked() {
                        self.hidden_sheets.clear();
                    }
                    if ui.button("Dölj alla andra").clicked() {
                        for name in &names {
                            let label = sheets::label(floor, name);
                            if label != active {
                                self.hidden_sheets.insert(label);
                            }
                        }
                    }
                });
            });
        if let Some(label) = activate {
            self.set_sheet(label);
        }
        self.show_layers = open;
    }

    /// FSTYLE, LSTYLEDLG, COLOR, MCOLOR: line style, fill and colours.
    fn style_window(&mut self, ctx: &egui::Context) {
        if !self.show_style {
            return;
        }
        let mut open = true;
        let mut save = false;
        egui::Window::new("Stil och färg")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label("Linjetyp");
                ui.horizontal(|ui| {
                    for (style, label) in [("", "Heldragen"), ("dash", "Streckad"), ("center", "Streckprickad")] {
                        if ui.selectable_label(self.line_style == style, label).clicked() {
                            self.line_style = style.to_string();
                        }
                    }
                });
                ui.label("Pennbredd");
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut self.draw_pen).range(0.0..=100.0).speed(0.05));
                    ui.label("(0 = tunn)");
                });
                ui.label("Fyllning");
                ui.horizontal(|ui| {
                    ui.radio_value(&mut self.fill_solid, false, "Ihålig");
                    ui.radio_value(&mut self.fill_solid, true, "Fylld");
                });
                ui.separator();
                ui.horizontal(|ui| {
                    let mut own = self.draw_color.is_some();
                    ui.checkbox(&mut own, "Egen ritfärg");
                    if own {
                        let mut color = self.draw_color.unwrap_or([255, 0, 0]);
                        ui.color_edit_button_srgb(&mut color);
                        self.draw_color = Some(color);
                    } else {
                        self.draw_color = None;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Markeringsfärg");
                    save |= ui.color_edit_button_srgb(&mut self.settings.selection_color).changed();
                });
            });
        if save {
            if let Err(error) = self.settings.save() {
                self.status = format!("Kunde inte spara inställningarna: {error}");
            }
        }
        self.show_style = open;
    }

    /// CALC: a small calculator.
    fn calculator_window(&mut self, ctx: &egui::Context) {
        let Some((expression, answer)) = &mut self.calculator else {
            return;
        };
        let mut open = true;
        egui::Window::new("Kalkylator")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                let response = ui.add(egui::TextEdit::singleline(expression).desired_width(220.0).hint_text("t.ex. 2*(3,5+1)"));
                if ui.button("=").clicked() || (response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter))) {
                    *answer = match calculate(expression) {
                        Ok(value) => format!("{value}"),
                        Err(error) => format!("Fel: {error}"),
                    };
                }
                ui.label(answer.as_str());
            });
        if !open {
            self.calculator = None;
        }
    }

    /// STEP: the script's next command, run when asked.
    fn script_step_window(&mut self, ctx: &egui::Context) {
        let Some(next) = self.script_queue.last().cloned() else {
            return;
        };
        let mut run = false;
        let mut stop = false;
        egui::Window::new("Stegvis körning")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(format!("Nästa: {next}"));
                ui.label(format!("{} kvar", self.script_queue.len()));
                ui.horizontal(|ui| {
                    run = ui.button("Kör").clicked();
                    stop = ui.button("Avbryt").clicked();
                });
            });
        if stop {
            self.script_queue.clear();
        } else if run {
            self.script_queue.pop();
            self.run_command(ctx, &next);
        }
    }

    /// Lager: EasyCraftEL's layers are the sheets of the active floor.
    fn layer_command(&mut self, op: commands::LayerOp) {
        use commands::LayerOp;
        match op {
            LayerOp::Dialog => self.show_layers = true,
            LayerOp::Hide { all: false } => {
                self.view_pick = Some(ViewPick::HideSheet);
                self.status = "Dölj lager: klicka ett objekt på bladet".into();
            }
            LayerOp::Hide { all: true } => {
                let active = self.active_sheet();
                let (floor, _) = sheets::split(&active);
                for name in self.sheet_names() {
                    let label = sheets::label(floor, &name);
                    if label != active {
                        self.hidden_sheets.insert(label);
                    }
                }
                self.status = "Alla andra blad dolda".into();
            }
            LayerOp::Show { all: true } => {
                self.hidden_sheets.clear();
                self.hide_frame = false;
                self.status = "Alla blad visas".into();
            }
            LayerOp::Show { all: false } => self.show_layers = true,
            LayerOp::Set => {
                self.view_pick = Some(ViewPick::SetSheet);
                self.status = "Aktivt lager: klicka ett objekt på bladet".into();
            }
        }
    }

    /// LIST, ID, LENGTH and CALC.
    fn info_command(&mut self, op: commands::InfoOp) {
        use commands::InfoOp;
        match op {
            InfoOp::Id => {
                self.view_pick = Some(ViewPick::Id);
                self.status = "Identifiera: klicka punkten".into();
            }
            InfoOp::Calculator => {
                self.calculator.get_or_insert_with(|| (String::new(), String::new()));
            }
            InfoOp::List | InfoOp::Length => {
                let selection = self.selection();
                if selection.is_empty() {
                    self.select_tool(Tool::Select);
                    self.status = "Markera objekten och välj kommandot igen".into();
                    return;
                }
                let length = |mark: &Mark| -> f32 {
                    let shapes = geometry::shapes(mark);
                    shapes.segments.iter().map(|[a, b]| a.distance(*b)).sum::<f32>()
                        + shapes.circles.iter().map(|(_, radius)| std::f32::consts::TAU * radius).sum::<f32>()
                };
                if op == InfoOp::Length {
                    let total: f32 = selection.iter().map(|&index| length(&self.marks[index])).sum();
                    let text = format!("{} objekt, sammanlagd längd {:.3}", selection.len(), total);
                    self.status.clone_from(&text);
                    self.info = Some(("Längd".into(), text));
                    return;
                }
                let mut body = String::new();
                for &index in &selection {
                    let mark = &self.marks[index];
                    let kind = count_name(mark).unwrap_or_else(|| format!("{:?}", mark.tool));
                    body.push_str(&format!(
                        "{kind}\n  Blad: {}\n  Start X {:.3} Y {:.3}  Slut X {:.3} Y {:.3}\n  Längd {:.3}",
                        if mark.sheet.is_empty() { "–" } else { &mark.sheet },
                        mark.start[0], -mark.start[1], mark.end[0], -mark.end[1],
                        length(mark),
                    ));
                    if let Some([r, g, b]) = mark.color {
                        body.push_str(&format!("\n  Färg {r},{g},{b}"));
                    }
                    if !mark.style.is_empty() {
                        body.push_str(&format!("\n  Linjetyp {}", mark.style));
                    }
                    if !mark.text.is_empty() {
                        body.push_str(&format!("\n  Text {}", mark.text));
                    }
                    if !mark.link.is_empty() {
                        body.push_str(&format!("\n  Länkat dokument {}", mark.link));
                    }
                    for label in &mark.labels {
                        body.push_str(&format!("\n  Text {}", label.text));
                    }
                    body.push('\n');
                }
                self.info = Some(("Lista".into(), body));
            }
        }
    }

    fn remember_view(&mut self) {
        self.last_view = Some((self.view_offset, self.view_log_zoom));
    }

    /// Ändra commands work on the selected object; without one, ask for it.
    fn require_selection(&mut self) -> bool {
        if self.selected.is_some() {
            return true;
        }
        self.select_tool(Tool::Select);
        self.status = "Markera objektet först och välj kommandot igen".into();
        false
    }

    /// The pages a print or PDF takes, in order, each with what is drawn on it
    /// (objects without a sheet are on every page).
    fn print_pages(&self, range: PrintRange, list: &str) -> Vec<(u32, Vec<Mark>)> {
        let active = sheets::split(&self.active_sheet()).0;
        let mut used: Vec<u32> =
            self.marks.iter().filter(|mark| !mark.sheet.is_empty()).map(|mark| sheets::split(&mark.sheet).0).collect();
        used.sort_unstable();
        used.dedup();
        let pages = match range {
            PrintRange::All if !used.is_empty() => used,
            PrintRange::All | PrintRange::Current => vec![active],
            PrintRange::Pages => page_list(list).into_iter().filter(|page| used.contains(page)).collect(),
        };
        pages
            .into_iter()
            .map(|page| {
                let shown: Vec<&Mark> =
                    self.marks.iter().filter(|mark| mark.sheet.is_empty() || sheets::split(&mark.sheet).0 == page).collect();
                (page, resolve_walls(&shown))
            })
            .collect()
    }

    /// Importera DWG/DXF: the files' objects on the active page, or each file on a new
    /// page after the last one.
    fn import_dxf_files(&mut self, form: ImportForm, files: &[(String, String)]) -> String {
        let mut next = self.marks.iter().filter(|mark| !mark.sheet.is_empty()).map(|mark| sheets::split(&mark.sheet).0).max().unwrap_or(0) + 1;
        let active = sheets::split(&self.active_sheet()).0;
        let (mut count, mut skipped, mut failed, mut first) = (0, 0, Vec::new(), None);
        let mut imported = Vec::new();
        for (name, source) in files {
            let floor = if form.one_page_each && !(self.marks.is_empty() && imported.is_empty()) { next } else { active };
            match import_dxf_on(source, form.unit, floor) {
                Ok((marks, missed)) => {
                    count += marks.len();
                    skipped += missed;
                    first.get_or_insert(floor);
                    if form.one_page_each {
                        next = next.max(floor + 1);
                    }
                    imported.extend(marks);
                }
                Err(error) => failed.push(format!("{name}: {error}")),
            }
        }
        if !imported.is_empty() {
            self.checkpoint();
            self.marks.extend(imported);
            if let Some(floor) = first {
                self.set_sheet(sheets::label(floor, IMPORT_SHEET));
            }
            self.remember_view();
            self.fit_view = true;
        }
        let mut status = format!("{count} objekt importerade · {skipped} hoppades över");
        if !failed.is_empty() {
            status.push_str(&format!(" · kunde inte läsa {}", failed.join(", ")));
        }
        status
    }

    fn import_window(&mut self, ctx: &egui::Context) {
        let Some(form) = &mut self.import_dialog else {
            return;
        };
        let mut open = true;
        let (mut ok, mut cancel) = (false, false);
        egui::Window::new("Importera DWG/DXF").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.strong("Ritningen är ritad i");
            for (unit, label) in IMPORT_UNITS {
                ui.radio_value(&mut form.unit, unit, label);
            }
            ui.checkbox(&mut form.one_page_each, "Ett blad per ritning");
            ui.small("Block och måttsättningar exploderas. Varje lager hamnar på ett eget blad.\nDWG läses direkt (R13 till R2018).");
            ui.horizontal(|ui| {
                ok = ui.button("OK").clicked();
                cancel = ui.button("Avbryt").clicked();
            });
        });
        if !(open && !cancel) {
            self.import_dialog = None;
            return;
        }
        if !ok {
            return;
        }
        let form = self.import_dialog.take().unwrap();
        self.last_import = form;
        let Some(paths) = rfd::FileDialog::new().add_filter("DWG/DXF", &["dwg", "dxf"]).pick_files() else {
            return;
        };
        let files: Vec<(String, String)> = paths
            .iter()
            .filter_map(|path| {
                let bytes = std::fs::read(path).ok()?;
                let name = path.file_name()?.to_string_lossy().into_owned();
                // An unreadable DWG is reported by name, as an empty drawing.
                let text = cad_text(&bytes).unwrap_or_else(|error| format!("0\nERROR\n1\n{error}\n"));
                Some((name, text))
            })
            .collect();
        self.status = self.import_dxf_files(form, &files);
    }

    fn move_to_sheet_window(&mut self, ctx: &egui::Context) {
        if self.move_sheet_dialog.is_none() {
            return;
        }
        let names = self.sheet_names();
        let Some(form) = &mut self.move_sheet_dialog else {
            return;
        };
        let mut open = true;
        let (mut ok, mut cancel) = (false, false);
        egui::Window::new("Markera väggar/dörrar").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Flytta till blad");
                egui::ComboBox::from_id_salt("move-to-sheet").selected_text(form.target.as_str()).show_ui(ui, |ui| {
                    for name in &names {
                        ui.selectable_value(&mut form.target, name.clone(), name);
                    }
                });
            });
            ui.radio_value(&mut form.by_example, true, "Med exempel (samma lager och färg)");
            ui.radio_value(&mut form.by_example, false, "Välj objekt");
            ui.horizontal(|ui| {
                ok = ui.button("OK").clicked();
                cancel = ui.button("Avbryt").clicked();
            });
        });
        if !(open && !cancel) {
            self.move_sheet_dialog = None;
            return;
        }
        if ok {
            let form = self.move_sheet_dialog.take().unwrap();
            self.select_tool(Tool::Select);
            self.set_selection(Vec::new());
            self.move_pick = Some(form);
            self.status = "Klicka på objekten · Ctrl+klick avmarkerar · höger musknapp flyttar".into();
        }
    }

    /// Markera väggar/dörrar: a click takes the object (Med exempel: all of its sheet
    /// and colour on the page), Ctrl+click lets it go again.
    fn pick_for_sheet(&mut self, index: usize, release: bool) {
        let Some(pick) = &self.move_pick else {
            return;
        };
        let group: Vec<usize> = if pick.by_example {
            let (sheet, color) = (self.marks[index].sheet.clone(), self.marks[index].color);
            (0..self.marks.len())
                .filter(|&other| {
                    let mark = &self.marks[other];
                    mark.sheet == sheet && mark.color == color && self.on_active_floor(mark)
                })
                .collect()
        } else {
            vec![index]
        };
        let Some(pick) = &mut self.move_pick else {
            return;
        };
        if release {
            pick.picked.retain(|known| !group.contains(known));
        } else {
            for index in group {
                if !pick.picked.contains(&index) {
                    pick.picked.push(index);
                }
            }
        }
        let picked = pick.picked.clone();
        self.status = format!("{} objekt markerade · höger musknapp flyttar till {}", picked.len(), pick.target);
        self.set_selection(picked);
    }

    /// Markera väggar/dörrar, höger musknapp: the picked objects to the sheet, on
    /// their own page.
    fn move_picked_to_sheet(&mut self) {
        let Some(pick) = self.move_pick.take() else {
            return;
        };
        let active = sheets::split(&self.active_sheet()).0;
        if !pick.picked.is_empty() {
            self.checkpoint();
        }
        for &index in &pick.picked {
            if let Some(mark) = self.marks.get_mut(index) {
                let floor = if mark.sheet.is_empty() { active } else { sheets::split(&mark.sheet).0 };
                mark.sheet = sheets::label(floor, &pick.target);
            }
        }
        self.set_selection(Vec::new());
        self.status = format!("{} objekt flyttade till {}", pick.picked.len(), pick.target);
    }

    /// Exportera DXF: the drawing in one file, or each page in a file of its own with
    /// the page number after the name.
    fn export_dxf_files(&self, path: &std::path::Path) -> Result<(Vec<std::path::PathBuf>, usize), String> {
        let scale = if self.settings.dxf_metres { 0.001 } else { 1.0 };
        let (layers, colors) = (self.settings.dxf_sheet_layers, self.settings.dxf_colors);
        if !self.settings.dxf_per_page {
            let (contents, skipped) = dxf::export_with(&resolve_walls(&self.marks.iter().collect::<Vec<_>>()), scale, layers, colors);
            std::fs::write(path, contents).map_err(|error| error.to_string())?;
            return Ok((vec![path.to_path_buf()], skipped));
        }
        let stem = path.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_else(|| "ritning".into());
        let (mut files, mut skipped) = (Vec::new(), 0);
        for (page, marks) in self.print_pages(PrintRange::All, "") {
            let (contents, missed) = dxf::export_with(&marks, scale, layers, colors);
            let file = path.with_file_name(format!("{stem}{page:03}.dxf"));
            std::fs::write(&file, contents).map_err(|error| error.to_string())?;
            files.push(file);
            skipped += missed;
        }
        Ok((files, skipped))
    }

    /// The PDF of the Print dialog's choices.
    fn print_pdf(&self, form: &PrintForm) -> Vec<u8> {
        let pages: Vec<Vec<Mark>> = self
            .print_pages(form.range, &form.pages)
            .into_iter()
            .map(|(_, marks)| marks.iter().map(|mark| print_cables(mark, form.cables, &form.table)).collect())
            .collect();
        let (columns, rows) = (form.tiles[0].clamp(1, 10), form.tiles[1].clamp(1, 10));
        let mut tiled: Vec<Vec<&Mark>> = Vec::new();
        let mut views = Vec::new();
        for marks in &pages {
            let all: Vec<&Mark> = marks.iter().collect();
            let bounds = marks.iter().map(mark_bounds).filter(|bounds| bounds.is_finite()).reduce(egui::Rect::union);
            match bounds.filter(|_| columns * rows > 1) {
                Some(bounds) => {
                    for (column, row) in (0..rows).flat_map(|row| (0..columns).map(move |column| (column, row))) {
                        tiled.push(all.clone());
                        views.push(Some(tile(bounds, columns, rows, column, row)));
                    }
                }
                None => {
                    tiled.push(all);
                    views.push(None);
                }
            }
        }
        let pages = tiled;
        let mut options = pdf::Options::new(form.color, self.settings.pdf_line_width);
        options.views = views;
        options.margin = self.settings.print_margin;
        options.widths = form.widths.iter().filter(|(_, own, _)| *own).map(|&(color, _, mm)| (color, mm)).collect();
        pdf::export_pages(&pages, &options)
    }

    /// Skriv ut (Ctrl+P): the dialog, with a row per colour used in the drawing.
    fn open_print(&mut self) {
        let mut form = self.last_print.clone();
        let mut colors: Vec<Option<[u8; 3]>> = vec![None];
        for mark in &self.marks {
            if !colors.contains(&mark.color) {
                colors.push(mark.color);
            }
        }
        form.widths = colors
            .into_iter()
            .map(|color| form.widths.iter().find(|(known, ..)| *known == color).copied().unwrap_or((color, false, 0.25)))
            .collect();
        self.print_dialog = Some(form);
    }

    fn print_window(&mut self, ctx: &egui::Context) {
        let Some(form) = &mut self.print_dialog else {
            return;
        };
        let mut open = true;
        let (mut print, mut cancel) = (false, false);
        egui::Window::new("Skriv ut").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.label("Tips: kraftigare streck för ritramen får du med en egen linjetjocklek för dess färg.");
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.group(|ui| {
                        ui.strong("Skriv ut i");
                        ui.radio_value(&mut form.color, false, "Svartvitt");
                        ui.radio_value(&mut form.color, true, "Färg / gråskala");
                    });
                    ui.group(|ui| {
                        ui.strong("Sidintervall");
                        ui.radio_value(&mut form.range, PrintRange::All, "Alla");
                        ui.radio_value(&mut form.range, PrintRange::Current, "Aktuell sida");
                        ui.horizontal(|ui| {
                            ui.radio_value(&mut form.range, PrintRange::Pages, "Sidor");
                            if ui.add(egui::TextEdit::singleline(&mut form.pages).desired_width(90.0)).changed() {
                                form.range = PrintRange::Pages;
                            }
                        });
                        ui.small("Till exempel 1-3,5-12");
                    });
                    ui.group(|ui| {
                        ui.strong("Kabelnummer och X-nummer");
                        ui.radio_value(&mut form.cables, CableNumbers::Normal, "Normalt");
                        ui.radio_value(&mut form.cables, CableNumbers::Hidden, "Visa inte");
                        ui.horizontal(|ui| {
                            ui.radio_value(&mut form.cables, CableNumbers::Translated, "Översätt");
                            if ui.button("Tabell").clicked() {
                                form.show_table = !form.show_table;
                            }
                        });
                        if form.show_table {
                            ui.small("En rad per kabel: kabelnummer=X-nummer");
                            ui.add(egui::TextEdit::multiline(&mut form.table).desired_rows(4).desired_width(160.0));
                        }
                    });
                });
                ui.group(|ui| {
                    ui.vertical(|ui| {
                        ui.strong("Dela upp på flera papper");
                        ui.horizontal(|ui| {
                            ui.add(egui::DragValue::new(&mut form.tiles[0]).range(1..=10));
                            ui.label("×");
                            ui.add(egui::DragValue::new(&mut form.tiles[1]).range(1..=10));
                        });
                        ui.small("bredd × höjd, med lite överlapp");
                    });
                });
                ui.group(|ui| {
                    ui.vertical(|ui| {
                        ui.strong("Använd linjetjocklek");
                        egui::Grid::new("print-widths").num_columns(3).show(ui, |ui| {
                            for (color, own, mm) in &mut form.widths {
                                ui.checkbox(own, "");
                                match color {
                                    Some([r, g, b]) => {
                                        let (rect, _) = ui.allocate_exact_size(Vec2::new(28.0, 14.0), egui::Sense::hover());
                                        ui.painter().rect_filled(rect, 0.0, egui::Color32::from_rgb(*r, *g, *b));
                                    }
                                    None => {
                                        ui.label("Ritfärg");
                                    }
                                }
                                ui.add_enabled(*own, egui::DragValue::new(mm).range(0.0..=3.0).speed(0.05).max_decimals(2).suffix(" mm"));
                                ui.end_row();
                            }
                        });
                        ui.small("0.0 mm skriver ut linjen tunnast möjligt");
                    });
                });
            });
            ui.horizontal(|ui| {
                print = ui.button("Skriv ut").clicked();
                cancel = ui.button("Avbryt").clicked();
            });
        });
        if !(open && !cancel) {
            self.print_dialog = None;
            return;
        }
        if !print {
            return;
        }
        let form = self.print_dialog.take().unwrap();
        let file = self.print_pdf(&form);
        self.last_print = form;
        let path = std::env::temp_dir().join(format!("EasyCraftEL-utskrift-{}.pdf", std::process::id()));
        self.status = match std::fs::write(&path, file) {
            Ok(()) => {
                open_externally(&path.display().to_string());
                "Utskriften öppnas i PDF-läsaren – skriv ut därifrån (liggande)".into()
            }
            Err(error) => format!("Kunde inte skapa utskriften: {error}"),
        };
    }

    /// Skapa PDF: every page of the drawing, next to the drawing file and with its
    /// name (asked for when the drawing has not been saved).
    fn export_pdf(&mut self) {
        let path = match &self.document_path {
            Some(document) => document.with_extension("pdf"),
            None => {
                let Some(path) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).set_file_name("ritning.pdf").save_file()
                else {
                    return;
                };
                path
            }
        };
        let form = PrintForm { color: self.settings.pdf_color, ..PrintForm::default() };
        let file = self.print_pdf(&form);
        match std::fs::write(&path, file) {
            Ok(()) => {
                self.status = format!("PDF sparad: {}", path.display());
                self.pdf_made = Some((path.clone(), path.display().to_string()));
            }
            Err(error) => self.status = format!("Kunde inte spara PDF: {error}"),
        }
    }

    /// Skapa PDF's answer: the whole path, Öppna PDF, Öppna mapp and Byt namn.
    fn pdf_made_window(&mut self, ctx: &egui::Context) {
        let Some((path, name)) = &mut self.pdf_made else {
            return;
        };
        let mut open = true;
        let mut status = None;
        egui::Window::new("Skapa PDF").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.label("PDF-filen är skapad:");
            ui.add(egui::TextEdit::singleline(name).desired_width(420.0));
            ui.horizontal(|ui| {
                if ui.button("Öppna PDF").clicked() {
                    open_externally(&path.display().to_string());
                }
                if ui.button("Öppna mapp").clicked() {
                    if let Some(folder) = path.parent() {
                        open_externally(&folder.display().to_string());
                    }
                }
                if ui.button("Byt namn").clicked() {
                    let mut wanted = std::path::PathBuf::from(name.trim());
                    if wanted.extension().is_none() {
                        wanted.set_extension("pdf");
                    }
                    if wanted.parent().is_none_or(|folder| folder.as_os_str().is_empty()) {
                        if let Some(folder) = path.parent() {
                            wanted = folder.join(wanted);
                        }
                    }
                    status = Some(match std::fs::rename(&*path, &wanted) {
                        Ok(()) => {
                            *path = wanted;
                            *name = path.display().to_string();
                            format!("PDF omdöpt: {name}")
                        }
                        Err(error) => format!("Kunde inte byta namn: {error}"),
                    });
                }
            });
        });
        if let Some(status) = status {
            self.status = status;
        }
        if !open {
            self.pdf_made = None;
        }
    }

    /// The right-click menu of a toolbar button, at the pointer.
    fn context_menu_popup(&mut self, ctx: &egui::Context) {
        let Some((entries, at)) = &self.context_menu else {
            return;
        };
        let mut run = None;
        let area = egui::Area::new(egui::Id::new("context-menu"))
            .order(egui::Order::Foreground)
            .fixed_pos(*at)
            .show(ctx, |ui| {
                egui::Frame::menu(ui.style()).show(ui, |ui| {
                    ui.set_min_width(180.0);
                    ui.style_mut().visuals.button_frame = false;
                    ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
                        for entry in entries {
                            if entry.label.is_empty() {
                                ui.separator();
                                continue;
                            }
                            let supported = commands::parse(&entry.command).is_some();
                            let button =
                                egui::Button::new(&entry.label).shortcut_text(&entry.shortcut);
                            if ui.add_enabled(supported, button).clicked() {
                                run = Some(entry.command.clone());
                            }
                        }
                    });
                });
            });
        let clicked_outside = ctx.input(|input| input.pointer.any_pressed())
            && !area.response.rect.contains(
                ctx.input(|input| input.pointer.interact_pos())
                    .unwrap_or_default(),
            )
            && !area.response.hovered();
        if let Some(command) = run {
            self.context_menu = None;
            self.run_command(ctx, &command);
        } else if clicked_outside || ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.context_menu = None;
            self.swallow_click = clicked_outside;
        }
    }

    fn load_layer_table(&mut self, source: &[u8], name: &str) {
        let table = sheets::LayerTable::parse(source);
        if table.sheets.is_empty() {
            self.status = format!("Inga blad i {name}");
            return;
        }
        self.status = format!("Lager inlästa: {}", table.sheets.join(", "));
        self.layer_table = Some(table);
    }

    /// Sätt in ritram: lists EasyEL's frames with their descriptions.
    fn frame_window(&mut self, ctx: &egui::Context) {
        let Some(add) = self.frame_picker else {
            return;
        };
        let mut open = true;
        let mut chosen = None;
        let title = if add { "Lägg till ritram" } else { "Sätt in ritram" };
        egui::Window::new(title).open(&mut open).collapsible(false).default_height(420.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (name, _) in symbol_library::frame_files() {
                    let lower = name.to_lowercase();
                    if !lower.ends_with(".fct") || lower.starts_with("iwizard/huvud") {
                        continue;
                    }
                    let shown = name.trim_end_matches(|c: char| c != '.').trim_end_matches('.');
                    let description = symbol_library::find_frame_file(&format!("{shown}.txt"))
                        .map(|bytes| easyel_menu::decode(bytes).lines().skip(1).collect::<Vec<_>>().join(" "))
                        .unwrap_or_default();
                    let response = ui.selectable_label(false, shown.replace('/', " › "));
                    let response = if description.trim().is_empty() { response } else { response.on_hover_text(description.trim()) };
                    if response.clicked() {
                        chosen = Some(name);
                    }
                }
            });
        });
        if let Some(name) = chosen {
            self.frame_picker = None;
            if std::mem::take(&mut self.pick_template) {
                self.template = name.to_string();
                self.status = format!("Ritmall för nya ritningar: {name}");
            } else {
                self.insert_frame(name, add);
            }
        } else if !open {
            self.frame_picker = None;
            self.pick_template = false;
        }
    }

    /// Ny ritning (ELNEWWIZARDINST / ELNEWWIZARDSBF / ELNEWWIZARDUTRYMNING).
    fn new_wizard_window(&mut self, ctx: &egui::Context) {
        if self.new_wizard.is_none() {
            return;
        }
        let logos = self.own_logos();
        let Some(wizard) = &mut self.new_wizard else {
            return;
        };
        let mut open = true;
        let mut create = false;
        let mut cancel = false;
        let title = match wizard.kind {
            commands::NewWizardKind::Installation => "Ny ritning",
            commands::NewWizardKind::Sbf => "Ny ritning – Orienteringsritning (SBF)",
            commands::NewWizardKind::Evacuation => "Ny ritning – Utrymningsplan",
        };
        egui::Window::new(title).open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            let heading = if wizard.kind == commands::NewWizardKind::Installation { "Pappersstorlek" } else { "Ritram" };
            ui.strong(heading);
            for name in NewWizard::files(NewWizard::folder(wizard.kind), ".fct") {
                let label = frame_label(&name);
                ui.radio_value(&mut wizard.frame, name, label);
            }
            if wizard.kind == commands::NewWizardKind::Installation {
                ui.separator();
                ui.strong("Ritram");
                ui.horizontal_wrapped(|ui| {
                    for name in NewWizard::files("IWizard/Huvud/", ".fcw") {
                        let label = frame_label(&name);
                        let shown = if label.eq_ignore_ascii_case("Inget") { String::new() } else { name };
                        ui.radio_value(&mut wizard.head, shown, label);
                    }
                });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.strong("Skala 1:");
                    egui::ComboBox::from_id_salt("wizard-scale").selected_text(wizard.scale.to_string()).show_ui(ui, |ui| {
                        for scale in PLAN_SCALES {
                            ui.selectable_value(&mut wizard.scale, scale, scale.to_string());
                        }
                    });
                });
                ui.separator();
                ui.strong("Bladuppsättning");
                for name in NewWizard::files("IWizard/Lager/", ".lyr") {
                    let label = frame_label(&name);
                    ui.radio_value(&mut wizard.layers, name, label);
                }
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Skrivarmarginal (mm):");
                ui.add(egui::DragValue::new(&mut wizard.margin).range(0.0..=80.0).speed(0.5));
            })
            .response
            .on_hover_text("Plats som lämnas utanför ritningen på papperet. Öka om skrivaren inte skriver nära kanten eller om du skriver ut i olika skalor.");
            if wizard.kind == commands::NewWizardKind::Installation {
                ui.separator();
                if ui.button("Byt logo").clicked() {
                    wizard.show_logo = !wizard.show_logo;
                }
                if wizard.show_logo {
                    ui.label("Text i logotyp-rutan (2–3 rader, till exempel företagsnamn och kontaktuppgifter):");
                    for row in &mut wizard.logo_rows {
                        ui.text_edit_singleline(row);
                    }
                    ui.horizontal(|ui| {
                        ui.label("Byt till färdig logotyp");
                        let shown = if wizard.logo_file.is_empty() { "(ingen)".to_string() } else { frame_label(&wizard.logo_file.replace('\\', "/")) };
                        egui::ComboBox::from_id_salt("wizard-logo").selected_text(shown).show_ui(ui, |ui| {
                            ui.selectable_value(&mut wizard.logo_file, String::new(), "(ingen)");
                            for path in &logos {
                                let name = path.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default();
                                ui.selectable_value(&mut wizard.logo_file, path.display().to_string(), name);
                            }
                        });
                    });
                }
            }
            ui.separator();
            ui.horizontal(|ui| {
                create = ui.button("OK").clicked();
                cancel = ui.button("Avbryt").clicked();
            });
        });
        if create {
            let wizard = self.new_wizard.take().expect("open guide");
            let replace = self.marks.is_empty()
                || rfd::MessageDialog::new()
                    .set_title("Ny ritning")
                    .set_description("Ersätt ritningen på arbetsytan?")
                    .set_buttons(rfd::MessageButtons::YesNo)
                    .show()
                    == rfd::MessageDialogResult::Yes;
            if replace {
                self.create_from_wizard(&wizard);
            }
        } else if !open || cancel {
            self.new_wizard = None;
        }
    }

    /// A new drawing with the guide's sheets, frame and title block.
    fn create_from_wizard(&mut self, wizard: &NewWizard) {
        self.clear_drawing();
        if let Some(bytes) = symbol_library::find_frame_file(&wizard.layers) {
            self.load_layer_table(bytes, &wizard.layers);
        }
        self.frame_head = Some(wizard.head.clone());
        if (self.settings.print_margin - wizard.margin).abs() > f32::EPSILON {
            self.settings.print_margin = wizard.margin;
            let _ = self.settings.save();
        }
        self.frame_scale = (wizard.scale > 1).then_some(wizard.scale as f32);
        self.insert_frame(&wizard.frame, false);
        if wizard.scale > 1 {
            self.apply_title_block(&[("SKALA".into(), format!("1:{}", wizard.scale))]);
        }
        self.template = wizard.frame.clone();
        self.change_frame_logo(&wizard.logo_rows, &wizard.logo_file);
        self.status = format!("Ny ritning: {}", frame_label(&wizard.frame));
    }

    /// The logotypes among the own symbols (Egna), with their files.
    fn own_logos(&self) -> Vec<std::path::PathBuf> {
        let Some(folder) = &self.own_symbol_dir else {
            return Vec::new();
        };
        let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path()).collect();
        let nested: Vec<std::path::PathBuf> =
            files.iter().filter(|path| path.is_dir()).flat_map(|dir| std::fs::read_dir(dir).into_iter().flatten().flatten().map(|entry| entry.path())).collect();
        files.extend(nested);
        files.retain(|path| {
            path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
                && std::fs::read(path).ok().and_then(|bytes| serde_json::from_slice::<OwnSymbol>(&bytes).ok()).is_some_and(|symbol| symbol.logo)
        });
        files.sort();
        files
    }

    /// Byt logo: the title block's logo box (where EasyEL's own name stands) gets the
    /// rows of text or the logotype instead.
    fn change_frame_logo(&mut self, rows: &[String], logo_file: &str) {
        let rows: Vec<&str> = rows.iter().map(|row| row.trim()).filter(|row| !row.is_empty()).collect();
        let symbol = (!logo_file.is_empty())
            .then(|| std::fs::read(logo_file).ok().and_then(|bytes| serde_json::from_slice::<OwnSymbol>(&bytes).ok()))
            .flatten();
        if rows.is_empty() && symbol.is_none() {
            return;
        }
        let frame = sheets::label(sheets::split(&self.active_sheet()).0, FRAME_SHEET);
        let Some(anchor) = self
            .marks
            .iter()
            .find(|mark| mark.sheet == frame && mark.tool == Tool::Text && (mark.text == DEFAULT_LOGO_TEXTS[0] || mark.text == OWN_LOGO_TEXT))
            .map(|mark| mark_bounds(mark).center())
        else {
            return;
        };
        let segments: Vec<[Pos2; 2]> =
            self.marks.iter().filter(|mark| mark.sheet == frame && mark.tool != Tool::Text).flat_map(|mark| geometry::shapes(mark).segments).collect();
        let Some(area) = cell_around(&segments, anchor) else {
            return;
        };
        self.marks.retain(|mark| {
            !(mark.sheet == frame
                && ((mark.tool == Tool::Text && DEFAULT_LOGO_TEXTS.contains(&mark.text.as_str()))
                    || (is_own_logo(mark) && area.contains(mark_bounds(mark).center()))))
        });
        let marks = match symbol {
            Some(symbol) => symbol.marks,
            None => rows.iter().enumerate().map(|(row, text)| drawing_text([0.0, row as f32 * 7.5], 5.0, (*text).to_string())).collect(),
        };
        let name = if logo_file.is_empty() { "Text".to_string() } else { frame_label(&logo_file.replace('\\', "/")) };
        let form = LogoForm { symbol: OwnSymbol { name, logo: true, marks, ..OwnSymbol::default() }, horizontal: 1, vertical: 1, size: 85.0, by_window: false, corner: None };
        self.place_logo(&form, area);
    }

    /// Ny ritning without a guide: an empty drawing.
    fn clear_drawing(&mut self) {
        self.marks.clear();
        self.path_points.clear();
        self.undo.clear();
        self.redo.clear();
        self.document_path = None;
        self.start = None;
        self.selected = None;
        self.notes.clear();
        self.easyel_data.clear();
        self.indexed_pages.clear();
        self.revision = 0;
        self.frame_scale = None;
    }

    /// Puts a frame on the active floor: in place of the old one, or to its right.
    fn insert_frame(&mut self, name: &str, add: bool) {
        let Some(bytes) = symbol_library::find_frame_file(name) else {
            return;
        };
        let (mut marks, _) = match fcw_import::import_drawing(bytes) {
            Ok(result) => result,
            Err(error) => {
                self.status = format!("Kunde inte läsa ritramen {name}: {error}");
                return;
            }
        };
        // `#ORIGO` (centred text) marks where the title block's lower right corner goes;
        // `#` texts are EasyEL's hidden markers.
        let origo = marks
            .iter()
            .find(|mark| mark.tool == Tool::Text && mark.text.eq_ignore_ascii_case("#ORIGO"))
            .map(|mark| egui::Rect::from_two_pos(mark.start.into(), mark.end.into()).center());
        marks.retain(|mark| !(mark.tool == Tool::Text && mark.text.starts_with('#')));
        if let Some(origo) = origo {
            let head_name = self.frame_head.clone().unwrap_or_else(|| "IWizard/Huvud/Standard$96.FCW".into());
            let head = symbol_library::find_frame_file(&head_name)
                .and_then(|bytes| fcw_import::import_drawing(bytes).ok());
            if let Some((mut head, _)) = head {
                for mark in &mut head {
                    geometry::transform(mark, &|p| p + origo.to_vec2(), 1.0);
                }
                marks.extend(head);
            }
        }
        own_logo_in(&mut marks);
        // Installation: the paper frame at the drawing's scale, the plan being in mm.
        if let Some(scale) = self.frame_scale {
            for mark in &mut marks {
                geometry::transform(mark, &|p: Pos2| Pos2::ZERO + p.to_vec2() * scale, scale);
            }
        }
        let active = self.active_sheet();
        let frame = sheets::label(sheets::split(&active).0, FRAME_SHEET);
        let existing = self
            .marks
            .iter()
            .filter(|mark| mark.sheet == frame)
            .filter_map(|mark| geometry::shapes(mark).bounds())
            .reduce(|a, b| a.union(b));
        self.checkpoint();
        if add {
            let new = marks.iter().filter_map(|mark| geometry::shapes(mark).bounds()).reduce(|a, b| a.union(b));
            if let (Some(existing), Some(new)) = (existing, new) {
                let offset = Vec2::new(existing.max.x + 50.0 - new.min.x, existing.min.y - new.min.y);
                for mark in &mut marks {
                    geometry::transform(mark, &|p| p + offset, 1.0);
                }
            }
        } else {
            self.marks.retain(|mark| mark.sheet != frame);
        }
        for mark in &mut marks {
            mark.sheet.clone_from(&frame);
        }
        self.marks.extend(marks);
        self.set_selection(Vec::new());
        self.remember_view();
        self.fit_view = true;
        self.status = format!("Ritram: {}", name.trim_end_matches(".FCT").trim_end_matches(".fct"));
    }

    fn number_window(&mut self, ctx: &egui::Context) {
        let Some(dialog) = &mut self.number_dialog else {
            return;
        };
        let title = match dialog.kind {
            NumberKind::Matrix => "Kopiera matris",
            NumberKind::Part(commands::PartLayout::Single) => "Infoga del",
            NumberKind::Part(commands::PartLayout::Rows) => "Del i matris",
            NumberKind::Part(commands::PartLayout::Ring) => "Del i cirkulär matris",
            NumberKind::Channel => "Kanalisation",
            NumberKind::Construct => "Rita",
            NumberKind::Corner => "Avrunda/klipp hörn",
            NumberKind::Offset => "Offset",
            NumberKind::TrimLength => "Trimma till längd",
            NumberKind::ScaleXY => "Skala X/Y",
            NumberKind::ScaledCopies => "Skalade kopior",
            NumberKind::RotatedCopies => "Roterade kopior",
            NumberKind::CircularArray => "Cirkulär matris",
            NumberKind::TextHeight => "Typsnitt/storlek text",
            NumberKind::RenamePage => "Döp om blad",
            NumberKind::ScaleImage(..) => "Ange skala för bild",
            NumberKind::RescaleSymbols => "Skala om symboler",
            NumberKind::Edit(_) => "Numerisk ändra",
            NumberKind::PointValue(commands::PointModifier::Percent) => "Procent längs",
            NumberKind::PointValue(commands::PointModifier::Bearing) => "Bäring",
            NumberKind::PointValue(_) => "Vinkel",
            NumberKind::GridStep => "Rutnät",
            NumberKind::GridAngle => "Rutnätets vinkel",
            NumberKind::WallAngle => "Låsning",
        };
        let mut done = None;
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                egui::Grid::new("numbers").num_columns(2).show(ui, |ui| {
                    for (label, value) in &mut dialog.fields {
                        ui.label(*label);
                        ui.add(egui::TextEdit::singleline(value).desired_width(100.0));
                        ui.end_row();
                    }
                });
                ui.horizontal(|ui| {
                    if ui.button("OK").clicked() || ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                        done = Some(true);
                    }
                    if ui.button("Avbryt").clicked() || ui.input(|input| input.key_pressed(egui::Key::Escape)) {
                        done = Some(false);
                    }
                });
            });
        if done != Some(true) {
            if done == Some(false) {
                self.number_dialog = None;
            }
            return;
        }
        let dialog = self.number_dialog.take().unwrap();
        // Låsning with an empty angle turns the lock off.
        if dialog.kind == NumberKind::WallAngle && dialog.fields.iter().all(|(_, value)| value.trim().is_empty()) {
            self.apply_numbers(dialog.kind, &[]);
            return;
        }
        let values: Option<Vec<f32>> = dialog
            .fields
            .iter()
            .map(|(_, value)| value.trim().replace(',', ".").parse::<f32>().ok().filter(|value| value.is_finite()))
            .collect();
        let Some(values) = values else {
            self.status = "Ogiltigt tal i dialogen".into();
            return;
        };
        self.apply_numbers(dialog.kind, &values);
    }

    /// Runs Kopiera matris or Numerisk ändra with the dialog's numbers.
    fn apply_numbers(&mut self, kind: NumberKind, values: &[f32]) {
        match kind {
            NumberKind::Construct => {
                self.construct_value = values[0];
                let (kind, arrows, reverse) = (self.construct, self.construct_arrows, self.construct_reverse);
                self.select_tool(Tool::Construct);
                (self.construct, self.construct_arrows, self.construct_reverse) = (kind, arrows, reverse);
            }
            NumberKind::Corner => {
                self.corner_size = values[0].abs();
                self.select_tool(Tool::RoundCorner);
            }
            NumberKind::Offset => {
                self.offset_distance = values[0].abs();
                self.select_tool(Tool::Offset);
            }
            NumberKind::TrimLength => {
                self.trim_length = values[0].abs();
                self.select_tool(Tool::TrimLength);
            }
            NumberKind::ScaleXY | NumberKind::ScaledCopies | NumberKind::RotatedCopies | NumberKind::CircularArray => {
                self.transform_selection(kind, values);
            }
            NumberKind::TextHeight => self.set_text_height(values[0]),
            NumberKind::PointValue(modifier) => {
                self.point_modifier = Some((modifier, Vec::new(), values[0]));
                self.status = match modifier {
                    commands::PointModifier::Percent => format!("{} % längs: peka på linjen", values[0]),
                    _ => format!("{}°: nästa punkt i den riktningen", values[0]),
                };
            }
            NumberKind::GridStep => {
                if values[0] > 0.0 {
                    self.snap_step = Some(values[0]);
                    self.free_cursor = false;
                    self.status = format!("Rutnät {}", values[0]);
                }
            }
            NumberKind::WallAngle => {
                self.wall_angle = values.first().copied().filter(|value| value.is_finite());
                self.status = match self.wall_angle {
                    Some(angle) => format!("Väggen låst i {angle}°"),
                    None => "Ingen låsning".into(),
                };
            }
            NumberKind::GridAngle => {
                self.grid_angle = values[0];
                self.status = format!("Rutnätets vinkel {}°", values[0]);
            }
            NumberKind::RenamePage => self.rename_page(values[0]),
            NumberKind::Channel => {
                self.channel_size = [values[0].abs().max(1.0), values[1].max(0.0)];
                self.select_tool(Tool::Channel);
            }
            NumberKind::Part(layout) => {
                if let Some((marks, _, _)) = self.pending_part.take() {
                    self.pending_part = Some((marks, NumberKind::Part(layout), values.to_vec()));
                    self.select_tool(Tool::BasePoint);
                    self.status = "Infoga vid:".into();
                }
            }
            NumberKind::Matrix => {
                let (rows, columns) = (values[0].round().max(1.0) as usize, values[1].round().max(1.0) as usize);
                if rows * columns > 2500 {
                    self.status = "För många kopior (högst 2500)".into();
                    return;
                }
                // Rows run downwards on paper: positive spacing is downwards on screen.
                let (row_step, column_step) = (values[2], values[3]);
                self.checkpoint();
                let originals = self.selection();
                let first = self.marks.len();
                for row in 0..rows {
                    for column in 0..columns {
                        if row == 0 && column == 0 {
                            continue;
                        }
                        let offset = Vec2::new(column as f32 * column_step, row as f32 * row_step);
                        for &index in &originals {
                            let mut copy = self.marks[index].clone();
                            geometry::transform(&mut copy, &|p| p + offset, 1.0);
                            self.marks.push(copy);
                        }
                    }
                }
                self.status = format!("{} kopior i {rows} rader och {columns} kolumner", self.marks.len() - first);
            }
            NumberKind::Edit(index) if index < self.marks.len() => {
                self.checkpoint();
                let mark = &mut self.marks[index];
                let start = Pos2::new(values[0], -values[1]);
                match mark.tool {
                    Tool::Wire | Tool::Wall | Tool::Measure => {
                        mark.start = start.into();
                        mark.end = [values[2], -values[3]];
                    }
                    Tool::Circle => {
                        mark.start = start.into();
                        mark.end = [start.x + values[2].abs(), start.y];
                    }
                    _ => {
                        let offset = start - Pos2::from(mark.start);
                        geometry::transform(mark, &|p| p + offset, 1.0);
                    }
                }
            }
            NumberKind::Edit(_) => {}
            NumberKind::ScaleImage(index, anchor, picked) if index < self.marks.len() && picked > 0.0 && values[0] > 0.0 => {
                let factor = values[0] / picked;
                let anchor = Pos2::from(anchor);
                self.checkpoint();
                geometry::transform(&mut self.marks[index], &|p| anchor + (p - anchor) * factor, factor);
                self.status = format!("Bilden skalad {factor:.3} gånger");
            }
            NumberKind::ScaleImage(..) => self.status = "Avståndet måste vara större än noll".into(),
            NumberKind::RescaleSymbols if values[0] > 0.0 => {
                self.checkpoint();
                let mut count = 0;
                for mark in self.marks.iter_mut().filter(|mark| count_name(mark).is_some()) {
                    let anchor = Pos2::from(mark.start);
                    geometry::transform(mark, &|p| anchor + (p - anchor) * values[0], values[0]);
                    count += 1;
                }
                self.status = format!("{count} symboler skalade");
            }
            NumberKind::RescaleSymbols => self.status = "Skalfaktorn måste vara större än noll".into(),
        }
    }

    /// Text ritningshuvud (RITHVD): the captions of the floor's title block, each
    /// with the value written under it.
    fn title_block_fields(&self) -> Vec<(String, String, Option<usize>, [f32; 2])> {
        self.title_block_fields_on(sheets::split(&self.active_sheet()).0)
    }

    /// The title block fields of page `page`'s ritram (installation and kretsschema
    /// captions); a sheet's own texts only count on the active page.
    fn title_block_fields_on(&self, page: u32) -> Vec<(String, String, Option<usize>, [f32; 2])> {
        const CAPTIONS: [&str; 13] = [
            "UPPDRAG NR", "RITAD AV", "HANDLÄGGARE", "DATUM", "ANSVARIG", "SKALA", "NUMMER", "BET",
            "UTGÅVA", "RITN.NR", "KONST.", "GRANSKAD", "NÄSTA BLAD",
        ];
        let active = self.active_sheet();
        let own_sheet = if sheets::split(&active).0 == page { self.title_block_sheet() } else { None };
        let frame = sheets::label(page, FRAME_SHEET);
        let texts: Vec<(usize, &Mark)> =
            self.marks.iter().enumerate().filter(|(_, mark)| mark.sheet == frame && mark.tool == Tool::Text).collect();
        let mut fields = Vec::new();
        for caption in CAPTIONS {
            let Some((_, label)) = texts.iter().find(|(_, mark)| mark.text.trim().eq_ignore_ascii_case(caption)) else {
                continue;
            };
            let height = (label.start[1] - label.end[1]).abs().max(1.0);
            // A value sits under its caption, inside the same cell.
            // The cell ends at the next caption to the right on the same line.
            let width = texts
                .iter()
                .filter(|(_, other)| {
                    CAPTIONS.iter().any(|caption| other.text.trim().eq_ignore_ascii_case(caption))
                        && (other.start[1] - label.start[1]).abs() < height
                        && other.start[0] > label.start[0] + 0.5
                })
                .map(|(_, other)| other.start[0] - label.start[0] - 0.5)
                .fold(25.0_f32, f32::min);
            let below = |mark: &Mark| {
                let (dx, dy) = (mark.start[0] - label.start[0], mark.start[1] - label.start[1]);
                dx >= -1.0 && dx < width && dy > 0.5 && dy < height * 6.0 && !CAPTIONS.contains(&mark.text.trim())
            };
            let value = texts.iter().find(|(_, mark)| below(mark));
            let place = value.map_or([label.start[0] + 1.0, label.start[1] + height * 3.0], |(_, mark)| mark.start);
            match own_sheet.clone() {
                // On another sheet than Stomme: that sheet's own text, in the same place.
                Some(sheet) => {
                    let tag = format!("{SHEET_HEAD}{caption}");
                    let own = self.marks.iter().enumerate().find(|(_, mark)| mark.sheet == sheet && mark.style == tag);
                    fields.push((caption.to_string(), own.map(|(_, mark)| mark.text.clone()).unwrap_or_default(), own.map(|(index, _)| index), place));
                }
                None => fields.push((caption.to_string(), value.map(|(_, mark)| mark.text.clone()).unwrap_or_default(), value.map(|(index, _)| *index), place)),
            }
        }
        fields
    }

    /// Text ritningshuvud fills in the texts of every sheet on Stomme (and the frame),
    /// and only that sheet's on any other sheet.
    fn title_block_sheet(&self) -> Option<String> {
        let active = self.active_sheet();
        let (_, name) = sheets::split(&active);
        (!name.eq_ignore_ascii_case(DEFAULT_SHEET) && !name.eq_ignore_ascii_case(FRAME_SHEET) && !name.is_empty()).then_some(active)
    }

    /// The frame's texts a sheet's own title block texts cover, while that sheet is shown.
    fn covered_head_texts(&self) -> Vec<[f32; 2]> {
        let active = self.active_sheet();
        self.marks.iter().filter(|mark| mark.sheet == active && mark.style.starts_with(SHEET_HEAD)).map(|mark| mark.start).collect()
    }

    /// The pages that have a ritram, in order.
    fn frame_pages(&self) -> Vec<u32> {
        let mut pages: Vec<u32> = self
            .marks
            .iter()
            .filter(|mark| sheets::split(&mark.sheet).1 == FRAME_SHEET)
            .map(|mark| sheets::split(&mark.sheet).0)
            .collect();
        pages.sort_unstable();
        pages.dedup();
        pages
    }

    /// One title block field of `page`'s ritram, written in its frame.
    fn set_frame_head(&mut self, page: u32, caption: &str, wanted: &str) {
        let Some((_, value, existing, place)) = self.title_block_fields_on(page).into_iter().find(|(name, ..)| name == caption) else {
            return;
        };
        if value == wanted {
            return;
        }
        let frame = sheets::label(page, FRAME_SHEET);
        match existing {
            Some(index) if wanted.trim().is_empty() => self.marks[index].text.clear(),
            Some(index) => self.marks[index].text = wanted.to_string(),
            None if wanted.trim().is_empty() => {}
            None => {
                let mut mark = drawing_text(place, 3.5, wanted.to_string());
                mark.sheet = frame;
                self.marks.push(mark);
            }
        }
        self.marks.retain(|mark| !(mark.tool == Tool::Text && mark.text.is_empty()));
    }

    /// Texter på andra blad: the field's text on each page with a ritram, as
    /// "1: X", "10-12: Y" (runs of pages with the same text).
    fn head_runs(&self, caption: &str) -> Vec<String> {
        let mut runs: Vec<(u32, u32, String)> = Vec::new();
        for page in self.frame_pages() {
            let value = self.title_block_fields_on(page).into_iter().find(|(name, ..)| name == caption).map(|(_, value, ..)| value);
            let Some(value) = value.filter(|value| !value.trim().is_empty()) else { continue };
            match runs.last_mut() {
                Some((_, last, text)) if *text == value && *last + 1 == page => *last = page,
                _ => runs.push((page, page, value)),
            }
        }
        runs.into_iter()
            .map(|(first, last, text)| if first == last { format!("{first}: {text}") } else { format!("{first}-{last}: {text}") })
            .collect()
    }

    /// Lägg till: `text` on the pages given as "1,3,5-12" or "10-" (to the last
    /// page); as the first value of a series it counts up page by page.
    fn add_head_text(&mut self, caption: &str, text: &str, pages: &str, series: bool) {
        let have = self.frame_pages();
        let last = have.last().copied().unwrap_or(1);
        let pages: Vec<String> = pages
            .split(',')
            .map(|part| {
                let part = part.trim();
                if part.ends_with('-') { format!("{part}{last}") } else { part.to_string() }
            })
            .collect();
        self.checkpoint();
        let mut value = text.to_string();
        for page in page_list(&pages.join(",")).into_iter().filter(|page| have.contains(page)) {
            self.set_frame_head(page, caption, &value);
            if series {
                value = texts::increment(&value, 1);
            }
        }
    }

    /// OK in Ritningshuvud: each field on this page, on every page (Alla) or on the
    /// pages that had the same text as this one (Grupp).
    fn apply_title_block_scoped(&mut self, values: &[(String, String)], scopes: &[HeadScope]) {
        let page = sheets::split(&self.active_sheet()).0;
        let before = self.title_block_fields();
        let pages = self.frame_pages();
        let mut others = Vec::new();
        for ((caption, wanted), scope) in values.iter().zip(scopes.iter().copied().chain(std::iter::repeat(HeadScope::Current))) {
            let old = before.iter().find(|(name, ..)| name == caption).map(|(_, value, ..)| value.clone()).unwrap_or_default();
            for &other in pages.iter().filter(|other| **other != page) {
                let same = || {
                    self.title_block_fields_on(other).into_iter().find(|(name, ..)| name == caption).map(|(_, value, ..)| value)
                        == Some(old.clone())
                };
                if scope == HeadScope::All || (scope == HeadScope::Group && same()) {
                    others.push((other, caption.clone(), wanted.clone()));
                }
            }
        }
        self.apply_title_block(values);
        for (other, caption, wanted) in others {
            self.set_frame_head(other, &caption, &wanted);
        }
    }

    fn apply_title_block(&mut self, values: &[(String, String)]) {
        let fields = self.title_block_fields();
        let active = self.active_sheet();
        let frame = sheets::label(sheets::split(&active).0, FRAME_SHEET);
        self.checkpoint();
        if let Some(sheet) = self.title_block_sheet() {
            for (caption, value, existing, place) in fields {
                let Some((_, wanted)) = values.iter().find(|(name, _)| *name == caption) else { continue };
                if *wanted == value {
                    continue;
                }
                match existing {
                    Some(index) => self.marks[index].text.clone_from(wanted),
                    None if wanted.trim().is_empty() => {}
                    None => {
                        // As high as the frame's text it covers.
                        let height = self
                            .marks
                            .iter()
                            .find(|mark| mark.sheet == frame && mark.tool == Tool::Text && mark.start == place)
                            .map_or(3.5, |mark| (mark.end[1] - mark.start[1]).abs().max(2.0));
                        let mut mark = drawing_text(place, height, wanted.clone());
                        mark.sheet.clone_from(&sheet);
                        mark.style = format!("{SHEET_HEAD}{caption}");
                        self.marks.push(mark);
                    }
                }
            }
            self.marks.retain(|mark| !(mark.tool == Tool::Text && mark.text.is_empty()));
            return;
        }
        for (caption, value, existing, place) in fields {
            let Some((_, wanted)) = values.iter().find(|(name, _)| *name == caption) else { continue };
            if *wanted == value {
                continue;
            }
            match existing {
                Some(index) if wanted.trim().is_empty() => self.marks[index].text.clear(),
                Some(index) => {
                    let height = (self.marks[index].end[1] - self.marks[index].start[1]).abs().max(2.0);
                    let mut mark = drawing_text(self.marks[index].start, height, wanted.clone());
                    mark.sheet.clone_from(&frame);
                    self.marks[index] = mark;
                }
                None if wanted.trim().is_empty() => {}
                None => {
                    let mut mark = drawing_text(place, 3.5, wanted.clone());
                    mark.sheet.clone_from(&frame);
                    self.marks.push(mark);
                }
            }
        }
        self.marks.retain(|mark| !(mark.tool == Tool::Text && mark.text.is_empty()));
    }

    fn title_block_window(&mut self, ctx: &egui::Context) {
        self.head_pages_window(ctx);
        let sheet = self.title_block_sheet();
        let Some(values) = &mut self.title_block else {
            return;
        };
        let scopes = &mut self.title_block_scope;
        let mut other = None;
        let mut done = None;
        egui::Window::new("Ritningshuvud").collapsible(false).resizable(false).show(ctx, |ui| {
            ui.group(|ui| {
                ui.label("Viktigt");
                ui.label("Fyll i de texter som bara gäller ett blad på respektive blad.\nTexter som gäller hela ritningen fylls i på Stomme\n(som alltid är synligt)");
                if let Some(sheet) = &sheet {
                    ui.small(format!("Du fyller i texter för bladet {sheet}"));
                }
            });
            egui::Grid::new("title-block").num_columns(6).show(ui, |ui| {
                ui.strong("Ange text");
                ui.label("");
                ui.strong("Alla");
                ui.strong("Aktuellt");
                ui.strong("Grupp");
                ui.strong("Andra blad");
                ui.end_row();
                for (field, (caption, value)) in values.iter_mut().enumerate() {
                    if scopes.len() <= field {
                        scopes.resize(field + 1, HeadScope::Current);
                    }
                    ui.label(caption.as_str());
                    ui.add(egui::TextEdit::singleline(value).desired_width(200.0));
                    for scope in [HeadScope::All, HeadScope::Current, HeadScope::Group] {
                        ui.radio_value(&mut scopes[field], scope, "");
                    }
                    if ui.button("Texter på andra blad").clicked() {
                        other = Some(field);
                    }
                    ui.end_row();
                }
            });
            ui.horizontal(|ui| {
                if ui.button("OK").clicked() {
                    done = Some(true);
                }
                if ui.button("Avbryt").clicked() {
                    done = Some(false);
                }
            });
        });
        if let Some(field) = other {
            self.title_block_other = Some((field, String::new(), false, String::new()));
        }
        if let Some(apply) = done {
            self.title_block_other = None;
            let values = self.title_block.take().unwrap();
            let scopes = std::mem::take(&mut self.title_block_scope);
            if apply {
                self.apply_title_block_scoped(&values, &scopes);
            }
        }
    }

    /// Olika texter på olika blad: the field's texts per page, and Lägg till for
    /// a text on a list of pages (empty text removes it).
    fn head_pages_window(&mut self, ctx: &egui::Context) {
        let Some((field, _, _, _)) = &self.title_block_other else {
            return;
        };
        let Some(caption) = self.title_block.as_ref().and_then(|values| values.get(*field)).map(|(caption, _)| caption.clone()) else {
            self.title_block_other = None;
            return;
        };
        let runs = self.head_runs(&caption);
        let Some((_, text, series, pages)) = &mut self.title_block_other else {
            return;
        };
        let (mut add, mut back) = (false, false);
        egui::Window::new(format!("Olika texter på olika blad – {caption}")).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.group(|ui| {
                ui.strong("Information");
                ui.label(
                    "Här kan du ange olika texter för olika blad. För att lägga till eller byta ut en text fyll i \
                     önskad text och vilka sidor den gäller för. För att ta bort en text på vissa sidor, ange en tom text",
                );
            });
            ui.strong("Befintliga texter");
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_size(Vec2::new(240.0, 120.0));
                for run in &runs {
                    ui.label(run);
                }
            });
            ui.strong("Ange ny text");
            ui.label("Text (tom = ta bort):");
            ui.text_edit_singleline(text);
            ui.checkbox(series, "Texten är första värdet i en serie");
            ui.label("Sidor (t.ex. 1,3,5-12):");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(pages).desired_width(140.0));
                add = ui.button("Lägg till").clicked();
            });
            back = ui.button("Tillbaka").clicked();
        });
        if add {
            let (text, series, pages) = (text.clone(), *series, pages.clone());
            self.add_head_text(&caption, &text, &pages, series);
            // The dialog behind shows this page's text as it now is.
            let now = self.title_block_fields().into_iter().find(|(name, ..)| *name == caption).map(|(_, value, ..)| value);
            if let (Some(now), Some(values)) = (now, self.title_block.as_mut()) {
                if let Some(entry) = values.iter_mut().find(|(name, _)| *name == caption) {
                    entry.1 = now;
                }
            }
        }
        if back {
            self.title_block_other = None;
        }
    }

    /// Sök i filer: drawings (`.json`) in `folder` whose texts contain `needle`.
    fn find_in_files(folder: &std::path::Path, needle: &str) -> Vec<(std::path::PathBuf, usize)> {
        let mut hits = Vec::new();
        let Ok(entries) = std::fs::read_dir(folder) else {
            return hits;
        };
        let mut paths: Vec<_> = entries.filter_map(Result::ok).map(|entry| entry.path()).collect();
        paths.sort();
        for path in paths {
            if !path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("json")) {
                continue;
            }
            let Some(document) = std::fs::read(&path).ok().and_then(|bytes| Document::read(&bytes).ok()) else {
                continue;
            };
            let count = document
                .marks
                .iter()
                .flat_map(|mark| std::iter::once(&mark.text).chain(mark.labels.iter().map(|label| &label.text)))
                .filter(|text| texts::contains(text, needle))
                .count();
            if count > 0 {
                hits.push((path, count));
            }
        }
        hits
    }

    fn file_hits_window(&mut self, ctx: &egui::Context) {
        let Some((needle, hits)) = &self.file_hits else {
            return;
        };
        let mut open = true;
        let mut chosen = None;
        egui::Window::new(format!("Sök i filer: «{needle}»")).open(&mut open).collapsible(false).show(ctx, |ui| {
            if hits.is_empty() {
                ui.label("Inga ritningar i mappen innehåller texten.");
            }
            for (path, count) in hits {
                let name = path.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned());
                if ui.button(format!("{name}  ({count} träffar)")).clicked() {
                    chosen = Some(path.clone());
                }
            }
        });
        if let Some(path) = chosen {
            self.file_hits = None;
            if let Err(error) = self.open_path(path) {
                self.status = format!("Kunde inte öppna: {error}");
            }
        } else if !open {
            self.file_hits = None;
        }
    }

    fn ball_min(&self) -> usize {
        if self.ball_min_chars == 0 { BALL_MIN_CHARS } else { self.ball_min_chars }
    }

    /// Keys while placing a text: arrows count its number up or down, HOME opens the
    /// text dialog again, Esc gives up.
    fn text_placing_keys(&mut self, up: bool, down: bool, home: bool, escape: bool) {
        let Some(placing) = &mut self.text_placing else {
            return;
        };
        if up || down {
            let text = texts::increment(&placing.mark.text, if up { 1 } else { -1 });
            placing.mark.text = text;
            let height = (placing.mark.end[1] - placing.mark.start[1]).abs();
            placing.set_height(height);
        }
        if home {
            let placing = self.text_placing.take().unwrap();
            self.text_angle = placing.mark.angle;
            self.settings.text_height = (placing.mark.end[1] - placing.mark.start[1]).abs();
            self.text_placing_next = true;
            self.text_dialog = Some(TextDialog { anchor: placing.mark.start, existing: None, value: placing.mark.text, frame: TextFrame::Plain });
        } else if escape {
            self.text_placing = None;
        }
    }

    /// The text dialog's OK: a new or changed text, a text with a ring, or a symbol label.
    fn commit_text(&mut self, dialog: TextDialog) {
        let height = dialog.existing.map_or(self.settings.text_height, |index| {
            (self.marks[index].end[1] - self.marks[index].start[1]).abs()
        });
        let mut mark = drawing_text(dialog.anchor, height, dialog.value);
        mark.angle = dialog.existing.map_or(self.text_angle, |index| self.marks[index].angle);
        if let (Some(at), Some(Tool::TerminalText), None, TextFrame::Plain) = (self.terminal_text_at, self.tool, dialog.existing, dialog.frame) {
            // Plinttext: on end in its cell, then on to the next cell.
            let mut text = drawing_text([at[0] + 6.0, at[1]], 8.0, mark.text);
            text.angle = 90.0;
            self.checkpoint();
            self.marks.push(text);
            let next = [at[0] + wiring::TERMINAL_CELL, at[1]];
            self.terminal_text_at = Some(next);
            self.text_dialog = Some(TextDialog { anchor: next, existing: None, value: String::new(), frame: TextFrame::Plain });
            return;
        }
        if dialog.existing.is_none() && dialog.frame == TextFrame::Plain && self.text_placing_next {
            // Text (F7): written first, then placed with the mouse.
            self.text_placing_next = false;
            self.text_placing = Some(TextPlacing { mark, hold: None });
            return;
        }
        self.checkpoint();
        match dialog.frame {
            TextFrame::OtherLanguage(index) if index < self.marks.len() => {
                self.marks[index].other_language = mark.text;
                self.status = "Texten är språkberoende · Välj språk växlar".into();
            }
            TextFrame::Label(index, which) if index < self.marks.len() && which < self.marks[index].labels.len() => {
                self.marks[index].labels[which].text = mark.text;
            }
            TextFrame::SymbolLabel(index) if index < self.marks.len() => {
                // The label belongs to the symbol and moves with it.
                let symbol = &mut self.marks[index];
                let start = Pos2::from(mark.start) - Pos2::from(symbol.start);
                let end = Pos2::from(mark.end) - Pos2::from(symbol.start);
                symbol.labels.push(SymbolLabel { start: start.into(), end: end.into(), text: mark.text });
                self.number_contact(index);
            }
            TextFrame::Ball => {
                let (frame, cover) = ball_frame(&mark, self.ball_min());
                let right = mark_bounds(&frame).max.x;
                if self.ball_white {
                    self.marks.push(cover);
                }
                self.marks.push(mark);
                self.marks.push(frame);
                if self.ball_explanation {
                    // Förklaring text med ring: the explanation follows to the right.
                    self.text_dialog = Some(TextDialog {
                        anchor: [right + height * 0.5, dialog.anchor[1]],
                        existing: None,
                        value: String::new(),
                        frame: TextFrame::Plain,
                    });
                }
            }
            _ => {
                if let Some(index) = dialog.existing {
                    let mut mark = mark;
                    // Keep the sheet and colour of the text being changed.
                    mark.sheet.clone_from(&self.marks[index].sheet);
                    mark.color = self.marks[index].color;
                    mark.other_language = std::mem::take(&mut self.marks[index].other_language);
                    self.marks[index] = mark;
                } else {
                    self.marks.push(mark);
                }
            }
        }
    }

    /// Backup (ELASAVE): the drawing as it is now, dated, in %APPDATA%\EasyCraftEL\backup.
    fn backup(&mut self) {
        let Some(base) = std::env::var_os("APPDATA") else {
            self.status = "Hittar ingen mapp för säkerhetskopior".into();
            return;
        };
        let folder = std::path::Path::new(&base).join("EasyCraftEL").join("backup");
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |time| time.as_secs());
        let name = self
            .document_path
            .as_ref()
            .and_then(|path| path.file_stem())
            .map_or_else(|| "namnlos".to_string(), |stem| stem.to_string_lossy().into_owned());
        let path = folder.join(format!("{name}-{stamp}.json"));
        let document = Document {
            marks: self.marks.clone(),
            notes: self.notes.clone(),
            revision: self.revision,
            active_sheet: self.active_sheet.clone(),
            easyel_data: self.easyel_data.clone(),
            indexed_pages: self.indexed_pages.clone(),
        };
        let result = std::fs::create_dir_all(&folder)
            .map_err(|error| error.to_string())
            .and_then(|()| serde_json::to_vec_pretty(&document).map_err(|error| error.to_string()))
            .and_then(|bytes| std::fs::write(&path, bytes).map_err(|error| error.to_string()));
        self.status = match result {
            Ok(()) => format!("Säkerhetskopia: {}", path.display()),
            Err(error) => format!("Kunde inte göra säkerhetskopia: {error}"),
        };
    }

    /// Ändra egenskaper: sheet, line style and (for one text) the text of the selection.
    fn properties_window(&mut self, ctx: &egui::Context) {
        if !self.show_properties {
            return;
        }
        let selection = self.selection();
        if selection.is_empty() {
            self.show_properties = false;
            return;
        }
        let names = self.sheet_names();
        let active = self.active_sheet();
        let floor = sheets::split(&active).0;
        let first = &self.marks[selection[0]];
        let mut sheet = sheets::split(&first.sheet).1.to_string();
        let mut style = first.style.clone();
        let single_text = (selection.len() == 1 && first.tool == Tool::Text).then(|| first.text.clone());
        let mut text = single_text.clone().unwrap_or_default();
        // CHANGEC: own colour or the drawing's; CHANGET: the texts' height.
        let mut own_color = first.color.is_some();
        let mut color = first.color.unwrap_or([255, 255, 255]);
        let first_text = selection.iter().map(|&index| &self.marks[index]).find(|mark| mark.tool == Tool::Text);
        let mut height = first_text.map(|mark| (mark.start[1] - mark.end[1]).abs()).unwrap_or(0.0);
        let has_text = first_text.is_some();
        let mut color_changed = false;
        let mut height_changed = false;
        // CHANGEPT / CHANGELW: pen width; CHANGEFS: filled or hollow.
        let mut pen = first.pen;
        let mut pen_changed = false;
        let fillable = selection.iter().any(|&index| closed_outline(&self.marks[index]).is_some());
        let mut filled = selection.iter().any(|&index| {
            let mark = &self.marks[index];
            closed_outline(mark).is_some() && !mark.fills.is_empty()
        });
        let mut fill_changed = false;
        let mut open = true;
        let mut apply = false;
        egui::Window::new("Ändra egenskaper").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.label(format!("{} objekt markerade", selection.len()));
            egui::Grid::new("properties").num_columns(2).show(ui, |ui| {
                ui.label("Blad:");
                egui::ComboBox::from_id_salt("sheet").selected_text(&sheet).show_ui(ui, |ui| {
                    for name in &names {
                        apply |= ui.selectable_value(&mut sheet, name.clone(), name).changed();
                    }
                });
                ui.end_row();
                ui.label("Linjetyp:");
                ui.horizontal(|ui| {
                    for (value, label) in [("", "Heldragen"), ("dash", "Streckad"), ("center", "Punktstreckad")] {
                        apply |= ui.selectable_value(&mut style, value.to_string(), label).changed();
                    }
                });
                ui.end_row();
                ui.label("Färg:");
                ui.horizontal(|ui| {
                    color_changed |= ui.checkbox(&mut own_color, "Egen färg").changed();
                    if own_color {
                        color_changed |= ui.color_edit_button_srgb(&mut color).changed();
                    }
                });
                ui.end_row();
                if has_text {
                    ui.label("Texthöjd:");
                    height_changed |= ui.add(egui::DragValue::new(&mut height).range(0.1..=1000.0).speed(0.1)).changed();
                    ui.end_row();
                }
                ui.label("Pennbredd:");
                ui.horizontal(|ui| {
                    pen_changed |= ui.add(egui::DragValue::new(&mut pen).range(0.0..=100.0).speed(0.05)).changed();
                    ui.label("(0 = tunn)");
                });
                ui.end_row();
                if fillable {
                    ui.label("Fyllning:");
                    ui.horizontal(|ui| {
                        fill_changed |= ui.selectable_value(&mut filled, false, "Ingen").changed();
                        fill_changed |= ui.selectable_value(&mut filled, true, "Hel").changed();
                    });
                    ui.end_row();
                }
                apply |= color_changed || height_changed || pen_changed || fill_changed;
                if single_text.is_some() {
                    ui.label("Text:");
                    let field = ui.text_edit_singleline(&mut text);
                    apply |= field.changed();
                    ui.end_row();
                }
            });
        });
        self.show_properties = open;
        if !apply {
            return;
        }
        self.checkpoint();
        let label = sheets::label(floor, &sheet);
        for &index in &selection {
            let mark = &mut self.marks[index];
            if sheets::split(&mark.sheet).1 != FRAME_SHEET {
                mark.sheet.clone_from(&label);
            }
            if matches!(mark.tool, Tool::Path | Tool::Wire | Tool::Circle) {
                mark.style.clone_from(&style);
            }
            if single_text.is_some() && mark.tool == Tool::Text {
                mark.text.clone_from(&text);
            }
            if color_changed {
                mark.color = own_color.then_some(color);
            }
            if pen_changed {
                mark.pen = pen.max(0.0);
            }
            if fill_changed {
                if let Some(outline) = closed_outline(mark) {
                    mark.fills = if filled { vec![outline] } else { Vec::new() };
                }
            }
            if height_changed && mark.tool == Tool::Text && height > 0.0 {
                // The text's box keeps its corner and proportions.
                let old = (mark.start[1] - mark.end[1]).abs().max(1e-3);
                let factor = height / old;
                mark.end = [
                    mark.start[0] + (mark.end[0] - mark.start[0]) * factor,
                    mark.start[1] + (mark.end[1] - mark.start[1]) * factor,
                ];
            }
        }
    }

    /// Symbolförklaring: each kind of symbol on the floor once, with its name.
    fn legend_marks(&self, at: Pos2) -> Vec<Mark> {
        let active = self.active_sheet();
        let floor = sheets::split(&active).0;
        let mut seen: Vec<String> = Vec::new();
        let mut legend = Vec::new();
        let mut title = Mark::new(Tool::Text, at.into(), (at + Vec2::new(96.0, -10.0)).into());
        title.text = "Symbolförklaring".into();
        legend.push(title);
        let mut y = at.y + 20.0;
        for mark in self.marks.iter().filter(|mark| sheets::split(&mark.sheet).0 == floor || mark.sheet.is_empty()) {
            let Some(name) = count_name(mark) else { continue };
            if seen.contains(&name) {
                continue;
            }
            seen.push(name.clone());
            let mut symbol = mark.clone();
            let bounds = geometry::shapes(&symbol).bounds().unwrap_or(egui::Rect::from_center_size(Pos2::from(mark.start), Vec2::splat(20.0)));
            let height = bounds.height().max(12.0);
            let target = Pos2::new(at.x + 15.0, y + height / 2.0);
            let offset = target - bounds.center();
            geometry::transform(&mut symbol, &|p| p + offset, 1.0);
            symbol.sheet.clear();
            legend.push(symbol);
            let shown = name.clone();
            let left = at.x + 15.0 + bounds.width().max(20.0) / 2.0 + 15.0;
            let baseline = y + height / 2.0 + 4.0;
            let mut label = Mark::new(Tool::Text, [left, baseline], [left + shown.chars().count() as f32 * 4.8, baseline - 8.0]);
            label.text = shown;
            legend.push(label);
            y += height + 10.0;
        }
        legend
    }

    /// Inställning: Ritningsinställningar, Inställningar EasyEL, PDF and DWG/DXF.
    fn settings_window(&mut self, ctx: &egui::Context) {
        use commands::SettingsPage;
        let Some(mut page) = self.settings_page else {
            return;
        };
        let mut open = true;
        let before = self.settings.clone();
        let settings = &mut self.settings;
        egui::Window::new("Inställningar")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    for (value, label) in [
                        (SettingsPage::Drawing, "Ritning"),
                        (SettingsPage::General, "Allmänt"),
                        (SettingsPage::Pdf, "PDF"),
                        (SettingsPage::Dxf, "DWG/DXF"),
                    ] {
                        ui.selectable_value(&mut page, value, label);
                    }
                });
                ui.separator();
                match page {
                    SettingsPage::Drawing => {
                        ui.horizontal(|ui| {
                            ui.label("Avstånd från vägg för väggsymboler:");
                            ui.add(egui::DragValue::new(&mut settings.symbol_wall_offset).range(0.0..=2000.0).speed(1.0));
                        });
                        ui.horizontal(|ui| {
                            ui.label("Bakgrund:");
                            ui.radio_value(&mut settings.white_background, false, "Svart");
                            ui.radio_value(&mut settings.white_background, true, "Vit");
                        });
                        ui.horizontal(|ui| {
                            ui.label("Höjd på nya texter (mm):");
                            ui.add(egui::DragValue::new(&mut settings.text_height).range(1.0..=200.0).speed(0.5));
                        });
                    }
                    SettingsPage::General => {
                        ui.horizontal(|ui| {
                            ui.label("Säkerhetskopiera automatiskt var");
                            ui.add(egui::DragValue::new(&mut settings.autosave_minutes).range(0..=120));
                            ui.label("minut (0 = aldrig)");
                        });
                        ui.label("Kopiorna hamnar i %APPDATA%\\EasyCraftEL\\backup.");
                    }
                    SettingsPage::Pdf => {
                        ui.horizontal(|ui| {
                            ui.label("Linjer:");
                            ui.radio_value(&mut settings.pdf_color, false, "Svart");
                            ui.radio_value(&mut settings.pdf_color, true, "Färg");
                        });
                        ui.horizontal(|ui| {
                            ui.label("Linjebredd (punkter):");
                            ui.add(egui::DragValue::new(&mut settings.pdf_line_width).range(0.1..=3.0).speed(0.05));
                        });
                        ui.horizontal(|ui| {
                            ui.label("Skrivarmarginal (mm):");
                            ui.add(egui::DragValue::new(&mut settings.print_margin).range(0.0..=80.0).speed(0.5));
                        });
                    }
                    SettingsPage::Dxf => {
                        ui.horizontal(|ui| {
                            ui.label("Enhet:");
                            ui.radio_value(&mut settings.dxf_metres, false, "mm");
                            ui.radio_value(&mut settings.dxf_metres, true, "m");
                        });
                        ui.checkbox(&mut settings.dxf_sheet_layers, "Varje blad på ett eget lager");
                        ui.checkbox(&mut settings.dxf_colors, "Behåll färger (annars blir allt svart)");
                        ui.checkbox(&mut settings.dxf_per_page, "Varje sida i en egen fil (Ritning001.dxf, Ritning002.dxf …)");
                    }
                }
            });
        if self.settings != before {
            self.settings.apply_theme();
            if let Err(error) = self.settings.save() {
                self.status = format!("Kunde inte spara inställningarna: {error}");
            }
        }
        self.settings_page = open.then_some(page);
    }

    /// Ändra färg på allt (ELNEWCOLOR): one colour for every object on the active sheet.
    fn color_window(&mut self, ctx: &egui::Context) {
        let Some(mut color) = self.color_dialog else {
            return;
        };
        let mut open = true;
        let mut cancel = false;
        let mut choice = None;
        egui::Window::new("Ändra färg på allt")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Färg:");
                    ui.color_edit_button_srgb(&mut color);
                });
                ui.horizontal(|ui| {
                    if ui.button("Ändra").clicked() {
                        choice = Some(Some(color));
                    }
                    if ui.button("Ritningsfärg").clicked() {
                        choice = Some(None);
                    }
                    if ui.button("Avbryt").clicked() {
                        cancel = true;
                    }
                });
            });
        self.color_dialog = (open && !cancel).then_some(color);
        if self.color_dialog.is_none() && choice.is_none() {
            self.color_symbols = false;
        }
        if let Some(choice) = choice {
            if std::mem::take(&mut self.color_symbols) {
                self.checkpoint();
                for mark in self.marks.iter_mut().filter(|mark| count_name(mark).is_some()) {
                    mark.color = choice;
                }
                self.status = "Symbolerna fick ny färg".into();
            } else {
                self.recolor_active_sheet(choice);
            }
            self.color_dialog = None;
        }
    }

    fn recolor_active_sheet(&mut self, color: Option<[u8; 3]>) {
        self.checkpoint();
        let indices: Vec<usize> = (0..self.marks.len()).filter(|&index| self.on_active_sheet(&self.marks[index])).collect();
        for &index in &indices {
            self.marks[index].color = color;
        }
        self.status = format!("{} objekt fick ny färg", indices.len());
    }

    /// Ändra kopplingspunkt: every kopplingspunkt inside `area` on the active sheet
    /// becomes the chosen kind; "Ingen" removes them. Returns how many changed.
    fn swap_junctions(&mut self, area: egui::Rect) -> usize {
        let hits: Vec<usize> = (0..self.marks.len())
            .filter(|&index| {
                let mark = &self.marks[index];
                mark.tool == Tool::Junction && self.on_active_sheet(mark) && area.contains(Pos2::from(mark.start))
            })
            .collect();
        if hits.is_empty() {
            return 0;
        }
        self.checkpoint();
        let kind = JUNCTION_KINDS[self.junction_kind].0;
        if kind == "ingen" {
            for &index in hits.iter().rev() {
                self.marks.remove(index);
            }
            self.set_selection(Vec::new());
        } else {
            for &index in &hits {
                self.marks[index].style = kind.to_string();
            }
        }
        hits.len()
    }

    /// The ritramar in the drawing, left to right: overlapping frame objects form one.
    fn frame_areas(&self) -> Vec<egui::Rect> {
        let mut areas: Vec<egui::Rect> = Vec::new();
        for mark in self.marks.iter().filter(|mark| sheets::split(&mark.sheet).1 == FRAME_SHEET) {
            let mut area = mark_bounds(mark);
            if !area.is_finite() {
                continue;
            }
            while let Some(index) = areas.iter().position(|other| other.intersects(area)) {
                area = area.union(areas.remove(index));
            }
            areas.push(area);
        }
        areas.sort_by(|a, b| a.min.x.total_cmp(&b.min.x));
        areas
    }

    /// Automatic backup every `autosave_minutes`, when the drawing has changed.
    fn autosave(&mut self) {
        let minutes = self.settings.autosave_minutes;
        if minutes == 0 {
            self.last_autosave = None;
            return;
        }
        let now = std::time::Instant::now();
        let due = self
            .last_autosave
            .is_none_or(|last| now.duration_since(last).as_secs() >= u64::from(minutes) * 60);
        if self.last_autosave.is_none() {
            self.last_autosave = Some(now);
            return;
        }
        if !due {
            return;
        }
        self.last_autosave = Some(now);
        let current = serde_json::to_string(&self.marks).unwrap_or_default();
        if self.marks.is_empty() || current == self.autosaved {
            return;
        }
        self.autosaved = current;
        self.backup();
    }

    fn notes_window(&mut self, ctx: &egui::Context) {
        let mut open = self.show_notes;
        egui::Window::new("Anteckningar").open(&mut open).default_size([420.0, 260.0]).show(ctx, |ui| {
            ui.label("Sparas i ritningen men syns inte på den.");
            let mut notes = split_notes(&self.notes);
            ui.horizontal(|ui| {
                if ui.button("Ny").clicked() {
                    notes.push(String::new());
                    self.note_chosen = Some(notes.len() - 1);
                }
                let chosen = self.note_chosen.filter(|&at| at < notes.len());
                if ui.add_enabled(chosen.is_some(), egui::Button::new("Ta bort")).clicked() {
                    if let Some(at) = chosen {
                        notes.remove(at);
                        self.note_chosen = None;
                    }
                }
            });
            egui::ScrollArea::vertical().id_salt("notes-list").max_height(120.0).show(ui, |ui| {
                for (at, note) in notes.iter().enumerate() {
                    let title = note.lines().next().filter(|line| !line.trim().is_empty()).unwrap_or("(tom anteckning)");
                    if ui.selectable_label(self.note_chosen == Some(at), title).clicked() {
                        self.note_chosen = Some(at);
                    }
                }
            });
            if let Some(note) = self.note_chosen.and_then(|at| notes.get_mut(at)) {
                ui.label("Ändra:");
                ui.add(egui::TextEdit::multiline(note).desired_rows(8).desired_width(f32::INFINITY));
            }
            self.notes = notes.join(NOTE_SEPARATOR);
            // The field table EasyEL keeps in the drawing: symbol types with their
            // next designation, and the title block fields.
            let fields: Vec<(String, String)> = self.easyel_data.iter().flat_map(|record| fcw::info_fields(record)).collect();
            if !fields.is_empty() {
                ui.separator();
                ui.strong("Ritningsdata från EasyEL");
                ui.label("Följer med tillbaka när ritningen exporteras till FCW.");
                egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                    egui::Grid::new("easyel_fields").striped(true).num_columns(2).show(ui, |ui| {
                        for (name, value) in &fields {
                            if value.is_empty() {
                                ui.strong(name);
                            } else {
                                ui.label(format!("  {name}"));
                            }
                            ui.label(value);
                            ui.end_row();
                        }
                    });
                });
            }
        });
        self.show_notes = open;
    }

    fn about_window(&mut self, ctx: &egui::Context) {
        let mut open = self.show_about;
        egui::Window::new("Om EasyCraftEL")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.heading("EasyCraftEL");
                ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
                ui.label("Elritprogram med EasyEL:s menyer, ikoner och symboler.");
                ui.label(
                    "Menyer, ikoner och symboler: EasyEL, PK Data AB (används med tillstånd).",
                );
            });
        self.show_about = open;
    }

    /// The texts within `scope`, of the kinds it names and past its limits.
    fn text_slots(&self, scope: &TextScope) -> Vec<TextSlot> {
        let selection = self.selection();
        let is_contact_number = |text: &str| {
            let text = text.trim();
            (1..=2).contains(&text.len()) && text.chars().all(|c| c.is_ascii_digit())
        };
        let mut slots = Vec::new();
        for (index, mark) in self.marks.iter().enumerate() {
            let within = match scope.reach {
                Reach::Selected => selection.contains(&index),
                Reach::Pick | Reach::Sheet => self.on_active_sheet(mark),
                Reach::Drawing => true,
            };
            if !within {
                continue;
            }
            if mark.tool == Tool::Text && scope.cad {
                slots.push((index, None));
            }
            let symbol = mark.tool == Tool::ImportedSymbol;
            if (symbol && scope.el) || (!symbol && scope.attributes) {
                for (at, label) in mark.labels.iter().enumerate() {
                    if designations::is_reference(&label.text) || (scope.no_contacts && symbol && is_contact_number(&label.text)) {
                        continue;
                    }
                    slots.push((index, Some(at)));
                }
            }
        }
        slots.retain(|slot| !scope.letter_first || self.slot_text(*slot).trim().starts_with(|c: char| c.is_alphabetic()));
        slots
    }

    fn slot_text(&self, (index, label): TextSlot) -> &str {
        let mark = &self.marks[index];
        label.and_then(|at| mark.labels.get(at)).map_or(mark.text.as_str(), |label| label.text.as_str())
    }

    fn set_slot_text(&mut self, (index, label): TextSlot, text: String) {
        let mark = &mut self.marks[index];
        match label.and_then(|at| mark.labels.get_mut(at)) {
            Some(label) => label.text = text,
            None => mark.text = text,
        }
    }

    /// The text's insertion point in the drawing (where the rubber band goes).
    fn slot_anchor(&self, (index, label): TextSlot) -> Pos2 {
        let mark = &self.marks[index];
        let at = Pos2::from(mark.start);
        label.and_then(|at| mark.labels.get(at)).map_or(at, |label| at + Vec2::from(label.start))
    }

    /// What a pick (or a whole scope) does to one text; true when it changed.
    fn apply_text_pick(&mut self, pick: &TextPick, slot: TextSlot, invert: bool) -> bool {
        let text = self.slot_text(slot).to_string();
        let changed = match pick {
            TextPick::Count(form) => texts::matches_pattern(&text, &form.pattern)
                .then(|| texts::change_group(&text, form.action, &form.value, form.group, invert))
                .flatten(),
            TextPick::Replace { find, with, matching, ignore_case, .. } => {
                texts::replace_matching(&text, find, with, *matching, *ignore_case)
            }
        };
        match changed {
            Some(new) => {
                self.set_slot_text(slot, new);
                true
            }
            None => false,
        }
    }

    /// The texts a pick would change, for the rubber band.
    fn pick_candidates(&self, pick: &TextPick) -> Vec<TextSlot> {
        let scope = match pick {
            TextPick::Count(form) => form.scope,
            TextPick::Replace { scope, .. } => *scope,
        };
        self.text_slots(&scope)
            .into_iter()
            .filter(|&slot| {
                let text = self.slot_text(slot).to_string();
                match pick {
                    TextPick::Count(form) => {
                        texts::matches_pattern(&text, &form.pattern)
                            && texts::change_group(&text, form.action, &form.value, form.group, false).is_some()
                    }
                    TextPick::Replace { find, with, matching, ignore_case, .. } => {
                        texts::replace_matching(&text, find, with, *matching, *ignore_case).is_some()
                    }
                }
            })
            .collect()
    }

    /// OK in Räkna upp or Ersätt text: a pick starts, or every text in scope changes.
    fn start_text_pick(&mut self, pick: TextPick) {
        let scope = match &pick {
            TextPick::Count(form) => form.scope,
            TextPick::Replace { scope, .. } => *scope,
        };
        if scope.reach == Reach::Pick {
            self.select_tool(Tool::Increment);
            self.text_pick = Some(pick);
            return;
        }
        if scope.reach == Reach::Selected && self.selection().is_empty() {
            self.status = "Välj objekten först".into();
            return;
        }
        self.checkpoint();
        let mut changed = 0;
        for slot in self.text_slots(&scope) {
            changed += usize::from(self.apply_text_pick(&pick, slot, false));
        }
        self.status = format!("{changed} texter ändrade");
    }

    /// Flytta and Kopiera: the objects follow the pointer from where they were taken
    /// hold of; a click puts them down, on another page too (PgUp/PgDn or a page
    /// number first). Right button or Esc cancels.
    fn carry_interaction(&mut self, ctx: &egui::Context, response: &egui::Response, painter: &egui::Painter, origin: Pos2, zoom: f32, grid: f32) {
        if response.secondary_clicked() || ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.carry = None;
            self.status = "Avbrutet".into();
            return;
        }
        let Some(pointer) = response.hover_pos() else {
            return;
        };
        let mut at = Pos2::ZERO + (pointer - origin) / zoom;
        if !self.free_cursor && grid > 0.0 {
            at = Pos2::new((at.x / grid).round() * grid, (at.y / grid).round() * grid);
        }
        let Some(carry) = &self.carry else {
            return;
        };
        let Some(grab) = carry.grab else {
            if response.clicked() {
                if let Some(carry) = &mut self.carry {
                    carry.grab = Some(at);
                }
                self.status = "Ange ny placering (PgUp/PgDn byter blad)".into();
            }
            return;
        };
        if !response.clicked() {
            let shift = at - grab;
            for &index in carry.indices.iter().filter(|index| **index < self.marks.len()) {
                let mut ghost = self.marks[index].clone();
                geometry::transform(&mut ghost, &|p| p + shift, 1.0);
                paint_colored(painter, origin, zoom, &ghost, pointer_ink());
            }
            return;
        }
        self.put_down(at);
    }

    /// Sätta in logotyp ur Egna: Placering, Storlek and Ruta.
    fn logo_window(&mut self, ctx: &egui::Context) {
        let Some(form) = &mut self.logo_dialog else {
            return;
        };
        let mut open = true;
        let (mut ok, mut cancel) = (false, false);
        egui::Window::new(format!("Logotyp {}", form.symbol.name)).open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.strong("Placering");
            ui.horizontal(|ui| {
                ui.label("I sidled");
                for (value, label) in [(0, "Vänster"), (1, "Mitten"), (2, "Höger")] {
                    ui.radio_value(&mut form.horizontal, value, label);
                }
            });
            ui.horizontal(|ui| {
                ui.label("I höjdled");
                for (value, label) in [(0, "Överkant"), (1, "Mitten"), (2, "Underkant")] {
                    ui.radio_value(&mut form.vertical, value, label);
                }
            });
            ui.horizontal(|ui| {
                ui.label("Storlek");
                ui.add(egui::DragValue::new(&mut form.size).range(5.0..=100.0).suffix(" %"));
            });
            ui.strong("Ruta");
            ui.radio_value(&mut form.by_window, false, "I en ruta på ritramen");
            ui.radio_value(&mut form.by_window, true, "Ange position med ett fönster");
            ui.small("Gamla logotyper i rutan tas bort.");
            ui.horizontal(|ui| {
                ok = ui.button("OK").clicked();
                cancel = ui.button("Avbryt").clicked();
            });
        });
        if !(open && !cancel) {
            self.logo_dialog = None;
            return;
        }
        if ok {
            let form = self.logo_dialog.take().unwrap();
            self.select_tool(Tool::Select);
            self.status = if form.by_window { "Ange fönstrets första hörn" } else { "Klicka i rutan där logotypen ska stå" }.into();
            self.logo_pick = Some(form);
        }
    }

    /// Sätta in logotyp: a click in a cell of the frame, or the window's two corners.
    fn logo_click(&mut self, at: Pos2) {
        let Some(form) = &mut self.logo_pick else {
            return;
        };
        let area = if form.by_window {
            match form.corner {
                None => {
                    form.corner = Some(at);
                    self.status = "Ange fönstrets andra hörn".into();
                    return;
                }
                Some(corner) => Some(egui::Rect::from_two_pos(corner, at)),
            }
        } else {
            let segments: Vec<[Pos2; 2]> = self
                .marks
                .iter()
                .filter(|mark| self.on_active_floor(mark) && mark.tool != Tool::Text)
                .flat_map(|mark| geometry::shapes(mark).segments)
                .collect();
            cell_around(&segments, at)
        };
        let Some(area) = area.filter(|area| area.width() > 0.0 && area.height() > 0.0) else {
            self.status = "Ingen ruta där – klicka inuti en ruta som är omgiven av linjer".into();
            return;
        };
        let form = self.logo_pick.take().unwrap();
        self.place_logo(&form, area);
    }

    /// The logotype in `area` on the page's Logotyp sheet, old logotypes there removed.
    fn place_logo(&mut self, form: &LogoForm, area: egui::Rect) {
        let sheet = sheets::label(sheets::split(&self.active_sheet()).0, LOGO_SHEET);
        let mut logo = fitted_logo(&form.symbol.marks, area, form.horizontal, form.vertical, form.size);
        if logo.is_empty() {
            self.status = "Logotypen är tom".into();
            return;
        }
        self.checkpoint();
        let room = area.expand(0.5);
        self.marks.retain(|mark| !(mark.sheet == sheet && room.contains_rect(mark_bounds(mark))));
        for mark in &mut logo {
            mark.sheet.clone_from(&sheet);
        }
        self.marks.extend(logo);
        self.status = format!("Logotypen {} insatt", form.symbol.name);
    }

    /// Importera bild som logo: the picture saved as a logotype in Egna.
    fn import_logo_picture(&mut self, name: &str, file: &[u8]) -> Result<std::path::PathBuf, String> {
        let folder = self.own_symbol_dir.clone().ok_or("Välj först Mapp för egna symboler i menyn Egna")?;
        let (bmp, [width, height]) = bitmap::import_picture(file, 800)?;
        let wide = 100.0;
        let mut picture = Mark::new(Tool::Image, [0.0, 0.0], [wide, wide * height as f32 / width.max(1) as f32]);
        picture.bitmap = bmp;
        let symbol = OwnSymbol { name: name.to_string(), logo: true, marks: vec![picture], ..OwnSymbol::default() };
        std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
        let path = folder.join(format!("{}.json", symbol_file_name(name)));
        std::fs::write(&path, serde_json::to_vec_pretty(&symbol).map_err(|error| error.to_string())?).map_err(|error| error.to_string())?;
        self.apply_menu_set(self.menu_source.clone());
        Ok(path)
    }

    /// Benämning ventil: the texts of the component named `name` – its name, then
    /// its other texts (not references or terminal numbers).
    fn valve_texts(&self, name: &str) -> Vec<String> {
        let name = name.trim();
        let Some((_, index, _)) = self.names().into_iter().find(|(known, ..)| known.eq_ignore_ascii_case(name)) else {
            return Vec::new();
        };
        let mut rows = vec![name.to_string()];
        rows.extend(
            self.marks[index]
                .labels
                .iter()
                .map(|label| label.text.trim())
                .filter(|text| {
                    !text.is_empty()
                        && !text.eq_ignore_ascii_case(name)
                        && !designations::is_reference(text)
                        && !text.chars().all(|c| c.is_ascii_digit() || c == '/' || c == '.')
                })
                .map(str::to_string),
        );
        rows
    }

    fn valve_text_window(&mut self, ctx: &egui::Context) {
        if self.valve_text.is_none() {
            return;
        }
        let mut fetch = false;
        let (mut ok, mut cancel) = (false, false);
        let mut open = true;
        if ctx.input(|input| input.key_pressed(egui::Key::Tab)) {
            if let Some(form) = &mut self.valve_text {
                form.bistable = !form.bistable;
            }
        }
        let Some(form) = &mut self.valve_text else {
            return;
        };
        egui::Window::new("Benämning ventil").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.label("Varifrån ska texterna hämtas? Ange komponentens benämning i kretsschemat.");
            ui.checkbox(&mut form.bistable, "Bistabil ventil, dubbla textrader (Tab)");
            let sides = if form.bistable { 2 } else { 1 };
            ui.horizontal(|ui| {
                for side in 0..sides {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label("Benämning");
                            if ui.add(egui::TextEdit::singleline(&mut form.names[side]).desired_width(70.0)).lost_focus() {
                                fetch = true;
                            }
                        });
                        for row in &mut form.rows[side] {
                            ui.add(egui::TextEdit::singleline(row).desired_width(150.0));
                        }
                        if ui.small_button("+ rad").clicked() {
                            form.rows[side].push(String::new());
                        }
                    });
                }
            });
            ui.horizontal(|ui| {
                fetch |= ui.button("Hämta texter").clicked();
                ok = ui.button("OK").clicked();
                cancel = ui.button("Avbryt").clicked();
            });
        });
        if fetch {
            let names = self.valve_text.as_ref().map(|form| form.names.clone()).unwrap_or_default();
            let found = [self.valve_texts(&names[0]), self.valve_texts(&names[1])];
            if let Some(form) = &mut self.valve_text {
                for side in 0..2 {
                    if !found[side].is_empty() {
                        form.rows[side] = found[side].clone();
                    }
                }
                self.status = if found[0].is_empty() && !names[0].trim().is_empty() {
                    format!("{} finns inte i kretsschemat", names[0].trim())
                } else {
                    "Godkänn texterna med OK".into()
                };
            }
        }
        if !(open && !cancel) {
            self.valve_text = None;
            return;
        }
        if ok {
            let form = self.valve_text.take().unwrap();
            self.place_valve_text(&form);
        }
    }

    /// The valve's texts to place: one column, or two for a bistable valve.
    fn place_valve_text(&mut self, form: &ValveText) {
        let (height, pitch) = VALVE_TEXT;
        let sides = if form.bistable { 2 } else { 1 };
        let mut labels = Vec::new();
        for side in 0..sides {
            let rows: Vec<&String> = form.rows[side].iter().filter(|row| !row.trim().is_empty()).collect();
            let rows: Vec<String> = if rows.is_empty() {
                vec![form.names[side].trim().to_string()].into_iter().filter(|name| !name.is_empty()).collect()
            } else {
                rows.into_iter().cloned().collect()
            };
            let x = side as f32 * 25.0;
            for (row, text) in rows.into_iter().enumerate() {
                let y = row as f32 * pitch;
                let width = text.chars().count() as f32 * height * 0.6;
                labels.push(SymbolLabel { start: [x, y], end: [x + width, y - height], text });
            }
        }
        if labels.is_empty() {
            self.status = "Inga texter att placera".into();
            return;
        }
        self.place_generated_symbol(Vec::new(), labels, "Benämning ventil", None);
    }

    /// Skapa (spara) ny symbol: name and submenu, then the handle is clicked.
    fn own_symbol_window(&mut self, ctx: &egui::Context) {
        let Some(form) = &mut self.own_symbol_dialog else {
            return;
        };
        let folder = self.own_symbol_dir.clone();
        let submenus: Vec<String> = folder
            .iter()
            .flat_map(|folder| std::fs::read_dir(folder).into_iter().flatten().flatten())
            .filter(|entry| entry.path().is_dir())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        let mut open = true;
        let (mut ok, mut cancel) = (false, false);
        let mut picture = None;
        egui::Window::new("Skapa (spara) ny symbol").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            egui::Grid::new("own-symbol").num_columns(2).show(ui, |ui| {
                ui.label("Symbolens namn");
                ui.text_edit_singleline(&mut form.name);
                ui.end_row();
                ui.label("Placera i undermeny");
                let shown = if form.submenu.is_empty() { "* ingen undermeny *" } else { form.submenu.as_str() };
                egui::ComboBox::from_id_salt("own-submenu").selected_text(shown).show_ui(ui, |ui| {
                    ui.selectable_value(&mut form.submenu, String::new(), "* ingen undermeny *");
                    for name in &submenus {
                        ui.selectable_value(&mut form.submenu, name.clone(), name);
                    }
                });
                ui.end_row();
                ui.label("Ny undermeny");
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut form.new_submenu);
                    if ui.button("Skapa ny").clicked() && !form.new_submenu.trim().is_empty() {
                        form.submenu = symbol_file_name(&form.new_submenu);
                        form.new_submenu.clear();
                    }
                });
                ui.end_row();
            });
            ui.checkbox(&mut form.logo, "Symbolen är en logotyp");
            if ui.button("Importera bild som logo").clicked() {
                picture = rfd::FileDialog::new().add_filter("Bilder", &["png", "jpg", "jpeg", "bmp"]).pick_file();
            }
            ui.small("Namnet visas i menyn Egna. Finns det redan ersätts den symbolen.");
            ui.horizontal(|ui| {
                ok = ui.add_enabled(!form.name.trim().is_empty(), egui::Button::new("OK")).clicked();
                cancel = ui.button("Avbryt").clicked();
            });
        });
        if let Some(path) = picture {
            let typed = form.name.trim().to_string();
            let name = if typed.is_empty() { path.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default() } else { typed };
            self.own_symbol_dialog = None;
            self.status = match std::fs::read(&path).map_err(|error| error.to_string()).and_then(|file| self.import_logo_picture(&name, &file)) {
                Ok(_) => format!("Logotypen {name} finns nu i menyn Egna"),
                Err(error) => format!("Kunde inte importera bilden: {error}"),
            };
            return;
        }
        if !(open && !cancel) {
            self.own_symbol_dialog = None;
            return;
        }
        if ok {
            let mut form = self.own_symbol_dialog.take().unwrap();
            form.indices = self.selection();
            self.select_tool(Tool::Select);
            self.own_symbol_handle = Some(form);
            self.status = "Ange symbolens handtag – punkten du håller i när den placeras".into();
        }
    }

    /// The symbol written to the folder for own symbols, and the Egna menu read again.
    fn save_own_symbol(&mut self, form: &OwnSymbolForm, handle: Pos2) -> Result<std::path::PathBuf, String> {
        let folder = self.own_symbol_dir.clone().ok_or("Välj först Mapp för egna symboler i menyn Egna")?;
        let folder = if form.submenu.is_empty() { folder } else { folder.join(&form.submenu) };
        std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
        let marks: Vec<&Mark> = form.indices.iter().filter_map(|&index| self.marks.get(index)).collect();
        if marks.is_empty() {
            return Err("Markera det som ska ingå i symbolen".into());
        }
        let mut symbol = own_symbol(form.name.trim(), &marks, handle);
        if form.logo {
            symbol.logo = true;
            symbol.marks = marks
                .iter()
                .map(|&mark| {
                    let mut mark = mark.clone();
                    geometry::transform(&mut mark, &|p: Pos2| Pos2::ZERO + (p - handle), 1.0);
                    mark.sheet.clear();
                    mark
                })
                .collect();
        }
        let path = folder.join(format!("{}.json", symbol_file_name(&form.name)));
        let json = serde_json::to_vec_pretty(&symbol).map_err(|error| error.to_string())?;
        std::fs::write(&path, json).map_err(|error| error.to_string())?;
        self.apply_menu_set(self.menu_source.clone());
        Ok(path)
    }

    /// Ändra -> Rotera: the point to turn about, then the turn shown with the
    /// mouse (Shift: steps of 15°) until the last click.
    fn turn_interaction(&mut self, ctx: &egui::Context, response: &egui::Response, painter: &egui::Painter, origin: Pos2, zoom: f32, grid: f32) {
        if response.secondary_clicked() || ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.turn = None;
            self.status = "Avbrutet".into();
            return;
        }
        let Some(pointer) = response.hover_pos() else {
            return;
        };
        let mut at = Pos2::ZERO + (pointer - origin) / zoom;
        if !self.free_cursor && grid > 0.0 {
            at = Pos2::new((at.x / grid).round() * grid, (at.y / grid).round() * grid);
        }
        let Some(turn) = &self.turn else {
            return;
        };
        let Some(pivot) = turn.pivot else {
            if response.clicked() {
                if let Some(turn) = &mut self.turn {
                    turn.pivot = Some(at);
                }
                self.status = "Rotera dit du vill och klicka (Shift: steg om 15°, eller skriv vinkeln)".into();
            }
            return;
        };
        let steps = ctx.input(|input| input.modifiers.shift);
        let mut degrees = (-(at.y - pivot.y)).atan2(at.x - pivot.x).to_degrees();
        if steps {
            degrees = (degrees / 15.0).round() * 15.0;
        }
        if response.clicked() {
            self.finish_turn(degrees);
            return;
        }
        painter.line_segment([origin + pivot.to_vec2() * zoom, pointer], Stroke::new(1.0_f32, pointer_ink()));
        for &index in turn.indices.iter().filter(|index| **index < self.marks.len()) {
            paint_colored(painter, origin, zoom, &rotated(&self.marks[index], pivot, degrees), pointer_ink());
        }
        self.status = format!("Vinkel {degrees:.1}°");
    }

    /// The turned objects rotated `degrees` counter-clockwise about the point (or
    /// their middle when none was given).
    fn finish_turn(&mut self, degrees: f32) {
        let Some(turn) = self.turn.take() else {
            return;
        };
        let centre = turn.pivot.or_else(|| self.selection_bounds().map(|bounds| bounds.center())).unwrap_or(Pos2::ZERO);
        self.checkpoint();
        let count = self.marks.len();
        for index in turn.indices.into_iter().filter(|index| *index < count) {
            self.marks[index] = rotated(&self.marks[index], centre, degrees);
        }
        self.status = format!("Roterat {degrees:.1}°");
    }

    /// The carried objects put down with the grab point at `at`.
    fn put_down(&mut self, at: Pos2) {
        let Some(carry) = self.carry.take() else {
            return;
        };
        let shift = at - carry.grab.unwrap_or(at);
        let moved = |mark: &Mark| {
            let mut mark = mark.clone();
            geometry::transform(&mut mark, &|p| p + shift, 1.0);
            mark
        };
        self.checkpoint();
        let page = sheets::split(&self.active_sheet()).0;
        let mut placed = Vec::new();
        let count = self.marks.len();
        for index in carry.indices.into_iter().filter(|index| *index < count) {
            let mut mark = moved(&self.marks[index]);
            // Put down on the page now shown, on the same kind of sheet.
            let (from, sheet) = sheets::split(&mark.sheet);
            if from != page && !mark.sheet.is_empty() {
                mark.sheet = sheets::label(page, sheet);
            }
            if carry.copy {
                self.marks.push(mark);
                placed.push(self.marks.len() - 1);
            } else {
                self.marks[index] = mark;
                placed.push(index);
            }
        }
        self.status = format!("{} objekt {}", placed.len(), if carry.copy { "kopierade" } else { "flyttade" });
        self.set_selection(placed);
    }

    /// The part of a symbol nearest `at` (symbol-local): a line or a text.
    fn symbol_part(mark: &Mark, at: Pos2) -> Option<(bool, usize)> {
        let local = at - Pos2::from(mark.start);
        let local = Pos2::ZERO + local;
        let line = mark.segments.iter().enumerate().map(|(index, [a, b])| {
            let (a, b) = (Pos2::from(*a), Pos2::from(*b));
            let along = (b - a).length_sq().max(1e-6);
            let t = ((local - a).dot(b - a) / along).clamp(0.0, 1.0);
            ((a + (b - a) * t).distance(local), (true, index))
        });
        let text = mark.labels.iter().enumerate().map(|(index, label)| {
            let rect = egui::Rect::from_two_pos(Pos2::from(label.start), Pos2::from(label.end));
            (rect.distance_to_pos(local), (false, index))
        });
        line.chain(text).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, part)| part)
    }

    /// The menu on the right button over an object when no command runs.
    fn object_menu_popup(&mut self, ctx: &egui::Context) {
        let Some((index, screen, world)) = self.object_menu else {
            return;
        };
        let Some(mark) = self.marks.get(index) else {
            self.object_menu = None;
            return;
        };
        let symbol = mark.tool == Tool::ImportedSymbol;
        let part = if symbol { Self::symbol_part(mark, world) } else { None };
        let part_label = match part {
            Some((true, _)) => "Radera linjen",
            Some((false, _)) => "Radera texten",
            None => "Radera",
        };
        let mut chosen = None;
        let area = egui::Area::new(egui::Id::new("object-menu")).order(egui::Order::Foreground).fixed_pos(screen).show(ctx, |ui| {
            egui::Frame::menu(ui.style()).show(ui, |ui| {
                ui.set_min_width(180.0);
                if symbol {
                    if ui.button("Radera symbolen").clicked() {
                        chosen = Some(0);
                    }
                    if ui.button("Infoga symbolen på nytt").clicked() {
                        chosen = Some(1);
                    }
                    ui.separator();
                }
                if ui.button("Flytta").clicked() {
                    chosen = Some(2);
                }
                if ui.button("Kopiera").clicked() {
                    chosen = Some(3);
                }
                ui.separator();
                if ui.button(part_label).clicked() {
                    chosen = Some(4);
                }
                ui.separator();
                if ui.button("Länka dokument...").clicked() {
                    chosen = Some(6);
                }
                if !mark.link.is_empty() {
                    if ui.button("Öppna länkat dokument").clicked() {
                        chosen = Some(7);
                    }
                    if ui.button("Ta bort länk").clicked() {
                        chosen = Some(8);
                    }
                }
                ui.separator();
                if ui.button("Egenskaper").clicked() {
                    chosen = Some(5);
                }
            });
        });
        let clicked_outside = ctx.input(|input| input.pointer.any_pressed()) && !area.response.hovered() && !ctx.is_pointer_over_area()
            || ctx.input(|input| input.key_pressed(egui::Key::Escape));
        if chosen.is_none() {
            if clicked_outside {
                self.object_menu = None;
            }
            return;
        }
        self.object_menu = None;
        match chosen {
            Some(0) => {
                self.checkpoint();
                self.marks.remove(index);
                self.set_selection(Vec::new());
            }
            Some(1) => {
                // The symbol as it is, without its name and references, to place again.
                let mark = self.marks[index].clone();
                let labels = mark
                    .labels
                    .into_iter()
                    .filter(|label| !designations::is_reference(&label.text) && designations::split(&label.text).is_none())
                    .collect();
                self.place_generated_symbol(mark.segments, labels, &mark.text, None);
                self.symbol_fills = mark.fills;
            }
            Some(6) => {
                if let Some(path) = rfd::FileDialog::new().set_title("Dokument att länka").pick_file() {
                    self.checkpoint();
                    self.marks[index].link = path.display().to_string();
                    self.status = format!("Länkat till {}", path.display());
                }
            }
            Some(7) => {
                let link = self.marks[index].link.clone();
                if std::path::Path::new(&link).exists() {
                    open_externally(&link);
                } else {
                    self.status = format!("Dokumentet {link} finns inte");
                }
            }
            Some(8) => {
                self.checkpoint();
                self.marks[index].link.clear();
                self.status = "Länken borttagen".into();
            }
            Some(choice @ (2 | 3)) => {
                // Taken hold of where the menu was opened: only where to put it is asked.
                self.set_selection(vec![index]);
                self.carry = Some(Carry { indices: vec![index], grab: Some(world), copy: choice == 3 });
                self.status = "Ange ny placering (PgUp/PgDn byter blad)".into();
            }
            Some(4) => {
                self.checkpoint();
                match part {
                    Some((true, at)) => {
                        self.marks[index].segments.remove(at);
                    }
                    Some((false, at)) => {
                        self.marks[index].labels.remove(at);
                    }
                    None => {
                        self.marks.remove(index);
                        self.set_selection(Vec::new());
                    }
                }
            }
            _ => {
                self.set_selection(vec![index]);
                self.show_properties = true;
            }
        }
    }

    /// Data om ledning: the texts to write and how many wires the mark crosses; OK
    /// places it with a click on the first wire.
    fn wire_data_window(&mut self, ctx: &egui::Context) {
        let Some(data) = &mut self.wire_data_dialog else {
            return;
        };
        let mut open = true;
        let (mut ok, mut cancel) = (false, false);
        let field = |ui: &mut egui::Ui, label: &str, value: &mut Option<String>, default: &str, hint: &str| {
            ui.horizontal(|ui| {
                let mut on = value.is_some();
                if ui.checkbox(&mut on, label).changed() {
                    *value = on.then(|| default.to_string());
                }
                let mut text = value.clone().unwrap_or_else(|| default.to_string());
                if ui.add_enabled(on, egui::TextEdit::singleline(&mut text).desired_width(90.0)).changed() {
                    *value = Some(text);
                }
                if !hint.is_empty() {
                    ui.label(hint);
                }
            });
        };
        egui::Window::new("Data om ledning").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.strong("Allmänt");
                    field(ui, "Ledningsarea", &mut data.area, "2,5", "");
                    ui.strong("För kablar i skåpet");
                    field(ui, "Färg:", &mut data.color, "", "");
                    ui.strong("För yttre kablar");
                    field(ui, "Kabelnummer:", &mut data.cable, "W1", "(om ej via plint)");
                    field(ui, "Antal ledare i kabel:", &mut data.cores, "3", "");
                    field(ui, "Typ:", &mut data.kind, "", "");
                    ui.strong("Allmänt");
                    field(ui, "Anmärkning:", &mut data.note, "", "");
                });
                ui.group(|ui| {
                    ui.vertical(|ui| {
                        ui.strong("Inställningar");
                        ui.label("Antal ledare:");
                        ui.add(egui::DragValue::new(&mut data.conductors).range(1..=24));
                        ui.label("Avstånd mellan ledare:");
                        ui.add(egui::DragValue::new(&mut data.spacing).range(0.5..=100.0).speed(0.1));
                        ui.label("Texthöjd:");
                        ui.add(egui::DragValue::new(&mut data.text_height).range(0.5..=50.0).speed(0.1));
                    });
                });
            });
            ui.horizontal(|ui| {
                cancel = ui.button("Avbryt").clicked();
                ok = ui.button("OK").clicked();
            });
        });
        if !open || cancel {
            self.wire_data_dialog = None;
        } else if ok {
            if let Some(data) = self.wire_data_dialog.take() {
                self.place_wire_data(&data);
                self.wire_data = Some(data);
            }
        }
    }

    /// The wire data as a symbol, its origin on the first wire.
    fn place_wire_data(&mut self, data: &wiring::WireData) {
        let (segments, texts) = wiring::wire_data(data, fcw_import::SYMBOL_SCALE);
        let labels = texts
            .into_iter()
            .map(|(start, height, text)| {
                let width = text.chars().count() as f32 * height * 0.6;
                SymbolLabel { start, end: [start[0] + width, start[1] - height], text }
            })
            .collect();
        self.place_generated_symbol(segments, labels, "Ledningsdata", None);
        self.status = "Klicka på första ledaren".into();
    }

    /// Räkna upp värden (TINC).
    fn count_up_window(&mut self, ctx: &egui::Context) {
        let Some(form) = &mut self.count_up_dialog else {
            return;
        };
        let mut open = true;
        let (mut ok, mut cancel) = (false, false);
        egui::Window::new("Räkna upp värden").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.group(|ui| {
                ui.strong("Åtgärd");
                ui.horizontal(|ui| {
                    for (action, label) in texts::CountAction::ALL {
                        ui.radio_value(&mut form.action, action, label);
                    }
                });
            });
            ui.label(match form.action {
                texts::CountAction::Increment => "Räkna upp eller ned värden med:",
                texts::CountAction::Replace => "Byt ut värden mot:",
                texts::CountAction::Prefix => "Lägg till prefix:",
                texts::CountAction::Suffix => "Lägg till suffix:",
            });
            ui.text_edit_singleline(&mut form.value);
            ui.label("Ändra texter som matchar sökvillkoret:");
            ui.text_edit_singleline(&mut form.pattern);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    scope_reach(ui, &mut form.scope);
                    ui.group(|ui| {
                        ui.strong("Påverka");
                        for group in 0..3 {
                            ui.radio_value(&mut form.group, group, format!("Siffergrupp {}", group + 1));
                        }
                    });
                });
                ui.vertical(|ui| scope_kinds(ui, &mut form.scope));
            });
            ui.horizontal(|ui| {
                cancel = ui.button("Avbryt").clicked();
                ok = ui.button("OK").clicked();
            });
        });
        if !open || cancel {
            self.count_up_dialog = None;
        } else if ok {
            if let Some(form) = self.count_up_dialog.take() {
                self.last_count_up = form.clone();
                self.start_text_pick(TextPick::Count(form));
            }
        }
    }

    /// Sök (the hits in the whole drawing, with blad, kolumn and rad, and Visa) and
    /// Ersätt text (Hitta, Ersätt med, Omfattning, Ändra, Matcha, Begränsningar).
    fn find_window(&mut self, ctx: &egui::Context) {
        let places = if self.find_dialog.as_ref().is_some_and(|dialog| !dialog.replacing) {
            let format = ReferenceFormat::PageColumnRow;
            let saved = self.settings.reference_format;
            self.settings.reference_format = format;
            let places = self.reference_places();
            self.settings.reference_format = saved;
            places
        } else {
            Vec::new()
        };
        let all = TextScope { reach: Reach::Drawing, attributes: true, ..TextScope::default() };
        let slots = if places.is_empty() { Vec::new() } else { self.text_slots(&all) };
        let found: Vec<(TextSlot, String)> = slots.iter().map(|&slot| (slot, self.slot_text(slot).to_string())).collect();
        let Some(dialog) = &mut self.find_dialog else {
            return;
        };
        let title = if dialog.replacing { "Ersätt text" } else { "Sök" };
        let (mut open, mut search, mut ok, mut cancel, mut show) = (true, false, false, false, None);
        egui::Window::new(title).open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            egui::Grid::new("find").num_columns(2).show(ui, |ui| {
                ui.label(if dialog.replacing { "Hitta:" } else { "Sök efter:" });
                let field = ui.text_edit_singleline(&mut dialog.find);
                search = field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
                ui.end_row();
                if dialog.replacing {
                    ui.label("Ersätt med:");
                    ui.text_edit_singleline(&mut dialog.replace);
                    ui.end_row();
                }
            });
            if dialog.replacing {
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        scope_reach(ui, &mut dialog.scope);
                        ui.group(|ui| {
                            ui.strong("Matcha");
                            ui.radio_value(&mut dialog.matching, texts::Match::Whole, "Hela");
                            ui.radio_value(&mut dialog.matching, texts::Match::Part, "Del av");
                            ui.radio_value(&mut dialog.matching, texts::Match::Start, "Början");
                        });
                        ui.group(|ui| {
                            ui.strong("Inställningar");
                            ui.checkbox(&mut dialog.ignore_case, "Strunta i stora/små");
                        });
                    });
                    ui.vertical(|ui| scope_kinds(ui, &mut dialog.scope));
                });
                ui.horizontal(|ui| {
                    cancel = ui.button("Avbryt").clicked();
                    ok = ui.button("OK").clicked();
                });
            } else {
                search |= ui.button("Sök").clicked();
                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    egui::Grid::new("find-results").striped(true).num_columns(2).show(ui, |ui| {
                        ui.strong("Text");
                        ui.strong("Placering");
                        ui.end_row();
                        for (row, (_, text, place)) in dialog.results.iter().enumerate() {
                            if ui.selectable_label(dialog.chosen == Some(row), text).clicked() {
                                dialog.chosen = Some(row);
                            }
                            ui.label(place);
                            ui.end_row();
                        }
                    });
                });
                ui.horizontal(|ui| {
                    if ui.add_enabled(dialog.chosen.is_some(), egui::Button::new("Visa")).clicked() {
                        show = dialog.chosen.and_then(|row| dialog.results.get(row)).map(|((index, _), ..)| *index);
                    }
                    cancel = ui.button("Stäng").clicked();
                });
            }
        });
        if search && !dialog.replacing {
            let needle = dialog.find.clone();
            dialog.results = found
                .into_iter()
                .filter(|(_, text)| texts::contains(text, &needle))
                .map(|(slot, text)| {
                    let place = places.get(slot.0).cloned().unwrap_or_default().trim_start_matches('/').to_string();
                    (slot, text, place)
                })
                .collect();
            dialog.chosen = (!dialog.results.is_empty()).then_some(0);
            self.status = format!("Sök «{needle}»: {} träffar", dialog.results.len());
        }
        if let Some(index) = show {
            let sheet = self.marks[index].sheet.clone();
            self.set_sheet(sheet);
            self.set_selection(vec![index]);
        }
        if !open || cancel {
            self.find_dialog = None;
        } else if ok {
            if let Some(dialog) = self.find_dialog.take() {
                let pick = TextPick::Replace {
                    find: dialog.find.clone(),
                    with: dialog.replace.clone(),
                    scope: dialog.scope,
                    matching: dialog.matching,
                    ignore_case: dialog.ignore_case,
                };
                self.last_find = Some(dialog);
                self.start_text_pick(pick);
            }
        }
    }

    /// Räkna and Materiallista: EasyEL's blue text window ("Använt material"), saved
    /// or printed from the T icon in its top left corner.
    fn count_window(&mut self, ctx: &egui::Context) {
        let Some(report) = &self.count_report else {
            return;
        };
        let mut open = true;
        let (mut save_text, mut save_csv, mut print) = (false, false, false);
        let text = count_text(&report.rows);
        egui::Window::new(report.title.as_str())
            .open(&mut open)
            .collapsible(false)
            .default_width(420.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.menu_button(egui::RichText::new(" T ").strong().monospace(), |ui| {
                        save_text = ui.button("Spara som text…").clicked();
                        save_csv = ui.button("Spara som CSV (Excel)…").clicked();
                        print = ui.button("Skriv ut…").clicked();
                        if ui.button("Kopiera").clicked() {
                            ui.ctx().copy_text(text.clone());
                        }
                        if save_text || save_csv || print {
                            ui.close_menu();
                        }
                    })
                    .response
                    .on_hover_text("Spara eller skriv ut");
                    ui.label(format!("Totalt {} st", report.rows.iter().map(|(_, count)| count).sum::<usize>()));
                });
                egui::Frame::new().fill(Color32::from_rgb(0, 0, 255)).inner_margin(6.0).show(ui, |ui| {
                    ui.set_min_width(400.0);
                    egui::ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
                        ui.label(egui::RichText::new(&text).monospace().color(Color32::WHITE));
                    });
                });
            });
        let base = if report.title == "Använt material" { "materiallista" } else { "rakna" };
        if save_text {
            if let Some(path) = rfd::FileDialog::new().add_filter("Text", &["txt"]).set_file_name(format!("{base}.txt")).save_file() {
                self.status = match std::fs::write(&path, &text) {
                    Ok(()) => format!("Sparad: {}", path.display()),
                    Err(error) => format!("Kunde inte spara: {error}"),
                };
            }
        }
        if save_csv {
            if let Some(path) = rfd::FileDialog::new().add_filter("CSV", &["csv"]).set_file_name(format!("{base}.csv")).save_file() {
                // Excel reads Swedish letters from a CSV with a byte order mark.
                let csv = format!("\u{feff}{}", texts::material_csv(&report.rows));
                self.status = match std::fs::write(&path, csv) {
                    Ok(()) => format!("Materiallista sparad: {}", path.display()),
                    Err(error) => format!("Kunde inte spara: {error}"),
                };
            }
        }
        if print {
            // Through a text file and the system's print command.
            let path = std::env::temp_dir().join(format!("{base}.txt"));
            self.status = match std::fs::write(&path, text.replace('\n', "\r\n")).and_then(|()| {
                std::process::Command::new("notepad").arg("/p").arg(&path).spawn().map(|_| ())
            }) {
                Ok(()) => "Skickad till skrivaren".into(),
                Err(error) => format!("Kunde inte skriva ut: {error}"),
            };
        }
        if !open {
            self.count_report = None;
        }
    }

    fn transform_window(&mut self, ctx: &egui::Context) {
        let Some(dialog) = &mut self.transform_dialog else {
            return;
        };
        let (title, prompt) = match dialog.kind {
            TransformKind::Scale => ("Skala", "Skalfaktor:"),
        };
        let mut done = None;
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(prompt);
                let field = ui.text_edit_singleline(&mut dialog.value);
                field.request_focus();
                ui.horizontal(|ui| {
                    if ui.button("OK").clicked()
                        || ui.input(|input| input.key_pressed(egui::Key::Enter))
                    {
                        done = Some(true);
                    }
                    if ui.button("Avbryt").clicked() {
                        done = Some(false);
                    }
                });
            });
        let Some(apply) = done else {
            return;
        };
        let dialog = self.transform_dialog.take().unwrap();
        let (Some(bounds), true) = (self.selection_bounds(), apply) else {
            return;
        };
        let Ok(value) = dialog.value.trim().replace(',', ".").parse::<f32>() else {
            self.status = format!("Ogiltigt tal: {}", dialog.value);
            return;
        };
        let centre = bounds.center();
        let scale = |p: Pos2| centre + (p - centre) * value;
        let (map, factor): (&dyn Fn(Pos2) -> Pos2, f32) = match dialog.kind {
            TransformKind::Scale if value > 0.0 => (&scale, value),
            TransformKind::Scale => {
                self.status = "Skalfaktorn måste vara större än noll".into();
                return;
            }
        };
        self.checkpoint();
        for index in self.selection() {
            geometry::transform(&mut self.marks[index], map, factor);
        }
    }

    fn zoom_by(&mut self, factor: f32) {
        let previous = self.view_log_zoom.exp();
        self.view_log_zoom = (self.view_log_zoom + factor.ln()).clamp(-87.0, 4.0);
        let centre = self.canvas_size * 0.5;
        self.view_offset =
            centre - (centre - self.view_offset) * (self.view_log_zoom.exp() / previous);
    }

    fn insert_symbol(&mut self, file: &str, variant: usize) {
        // Benämning ventil: the texts come from a component in the circuit diagram.
        let wanted = file.trim().trim_start_matches('#').replace('\\', "/").to_lowercase();
        if wanted.trim_end_matches(".fcw").ends_with("symbol/fluid/text") {
            self.valve_text = Some(ValveText::default());
            self.status = "Benämning ventil: ange varifrån texterna ska hämtas".into();
            return;
        }
        // Own symbols made with Skapa (spara) ny symbol.
        if file.to_lowercase().ends_with(".json") {
            match std::fs::read(file).map_err(|error| error.to_string()).and_then(|bytes| serde_json::from_slice::<OwnSymbol>(&bytes).map_err(|error| error.to_string())) {
                Ok(symbol) if symbol.logo => {
                    self.logo_dialog = Some(LogoForm { symbol, horizontal: 1, vertical: 1, size: 90.0, by_window: false, corner: None });
                }
                Ok(symbol) => {
                    self.place_generated_symbol(symbol.segments, symbol.labels, &symbol.name, None);
                    self.symbol_fills = symbol.fills;
                }
                Err(error) => self.status = format!("Kunde inte läsa symbolen {file}: {error}"),
            }
            return;
        }
        // Library symbols by EasyEL path; own symbols (Egna) straight from disk.
        let bytes: std::borrow::Cow<[u8]> = match symbol_library::find(file) {
            Some(bytes) => bytes.into(),
            None => match std::fs::read(file) {
                Ok(bytes) => bytes.into(),
                Err(_) => {
                    self.status = format!("Symbolen {file} finns inte i biblioteket");
                    return;
                }
            },
        };
        match fcw_import::symbol_variants(&bytes) {
            Ok(mut variants) => {
                let index = variants
                    .iter()
                    .position(|candidate| candidate.number == variant)
                    .or_else(|| variants.iter().position(|candidate| candidate.number == 0))
                    .unwrap_or(0);
                let chosen = variants.swap_remove(index);
                let stem = std::path::Path::new(&file.replace('\\', "/"))
                    .file_stem()
                    .map_or_else(
                        || file.to_string(),
                        |stem| stem.to_string_lossy().into_owned(),
                    );
                let lamp = stem.to_lowercase().starts_with("lamput");
                let name = match &chosen.name {
                    Some(name) if !name.trim().is_empty() => format!("{stem} · {}", name.trim()),
                    _ => stem,
                };
                let number = chosen.number;
                // Lamputtag: a centred symbol whose file also has a wall-mounted variant.
                let wall_variant = (lamp && symbol_shape(&chosen.segments).2)
                    .then(|| variants.iter().find(|other| symbol_shape(&other.segments).1))
                    .flatten()
                    .map(|other| {
                        let mut other = other.clone();
                        installation_size(&mut other);
                        (other.segments, other.labels, other.fills)
                    });
                self.select_symbol_variant(chosen);
                self.symbol_wall_variant = wall_variant;
                self.symbol_file = Some((file.to_string(), number));
                self.symbol_prefix = designations::prefix_for(file);
                self.symbol_name = name;
                self.check_symbol_sheet(file);
            }
            Err(error) => self.status = format!("Kunde inte läsa {file}: {error}"),
        }
    }

    fn active_sheet(&self) -> String {
        if self.active_sheet.is_empty() {
            sheets::label(1, DEFAULT_SHEET)
        } else {
            self.active_sheet.clone()
        }
    }

    fn layer_table(&mut self) -> &sheets::LayerTable {
        self.layer_table
            .get_or_insert_with(sheets::LayerTable::standard)
    }

    /// Objects on the active sheet can be picked, erased and snapped to; the rest
    /// of the floor is shown dimmed and other floors are hidden.
    fn on_active_sheet(&self, mark: &Mark) -> bool {
        mark.sheet.is_empty() || mark.sheet == self.active_sheet()
    }

    /// Sheet names in order: the layer file's, then any others the drawing uses.
    fn sheet_names(&mut self) -> Vec<String> {
        let mut names = self.layer_table().sheets.clone();
        for mark in &self.marks {
            let (_, name) = sheets::split(&mark.sheet);
            if !mark.sheet.is_empty() && name != FRAME_SHEET && !names.iter().any(|known| known == name) {
                names.push(name.to_string());
            }
        }
        names
    }

    /// After opening an EasyEL drawing: the sheet with the most objects becomes
    /// active when the active one is empty.
    /// Activates the sheet EasyEL had shown when the FCW drawing was saved, when it
    /// has objects, and otherwise the sheet with the most objects.
    fn activate_fcw_sheet(&mut self, bytes: &[u8]) {
        let shown = fcw::decode_payload(bytes).ok().and_then(|payload| fcw::active_sheet(&payload));
        match shown {
            Some(sheet) if self.marks.iter().any(|mark| mark.sheet == sheet) => self.active_sheet = sheet,
            _ => self.activate_used_sheet(),
        }
    }

    fn activate_used_sheet(&mut self) {
        let active = self.active_sheet();
        if self.marks.iter().any(|mark| mark.sheet == active) {
            return;
        }
        let mut counts: std::collections::BTreeMap<&str, usize> = Default::default();
        for mark in &self.marks {
            if !mark.sheet.is_empty() && sheets::split(&mark.sheet).1 != FRAME_SHEET {
                *counts.entry(mark.sheet.as_str()).or_default() += 1;
            }
        }
        if let Some((sheet, _)) = counts.into_iter().max_by_key(|(_, count)| *count) {
            self.active_sheet = sheet.to_string();
        }
    }

    fn set_sheet(&mut self, label: String) {
        let active = self.active_sheet();
        if active != label {
            self.previous_sheet = Some(active);
        }
        self.hidden_sheets.remove(&label);
        self.selected = None;
        self.status = format!("Aktivt blad: {label}");
        self.active_sheet = label;
    }

    /// PageUp/PageDown: the next or previous sheet on this floor.
    fn step_sheet(&mut self, forward: bool) {
        let active = self.active_sheet();
        let (floor, name) = sheets::split(&active);
        let names = self.sheet_names();
        let index = names.iter().position(|known| known == name).unwrap_or(0);
        let next = if forward {
            (index + 1) % names.len()
        } else {
            (index + names.len() - 1) % names.len()
        };
        self.set_sheet(sheets::label(floor, &names[next]));
    }

    /// Ctrl+PageUp/PageDown: the same sheet one floor up or down.
    fn step_floor(&mut self, up: bool) {
        let active = self.active_sheet();
        let (floor, name) = sheets::split(&active);
        let floor = if up {
            floor + 1
        } else {
            floor.saturating_sub(1).max(1)
        };
        self.set_sheet(sheets::label(floor, name));
    }

    fn check_symbol_sheet(&mut self, file: &str) {
        let Some(layer) = self.symbol_layer else {
            return;
        };
        let recommended: Vec<String> = self
            .layer_table()
            .sheets_for_layer(layer)
            .into_iter()
            .map(String::from)
            .collect();
        let active = self.active_sheet();
        let (_, name) = sheets::split(&active);
        if self.sheet_warning_muted
            || recommended.is_empty()
            || recommended.iter().any(|sheet| sheet == name)
        {
            return;
        }
        let symbol = file.rsplit(['\\', '/']).next().unwrap_or(file).to_string();
        // The sheet last switched to from this dialog, else one already in use on the
        // floor, else the first in the layer table.
        let floor = sheets::split(&active).0;
        let in_use = |sheet: &String| self.marks.iter().any(|mark| mark.sheet == sheets::label(floor, sheet));
        let picked = recommended
            .iter()
            .position(|sheet| self.sheet_warning_pick.as_ref() == Some(sheet))
            .or_else(|| recommended.iter().position(in_use))
            .unwrap_or(0);
        self.sheet_warning = Some(SheetWarning {
            symbol,
            recommended,
            picked,
        });
    }

    /// Byt blad: to the sheet picked among the recommended ones, remembered for next time.
    fn switch_to_picked_sheet(&mut self) {
        if let Some(warning) = self.sheet_warning.take() {
            let Some(sheet) = warning.recommended.get(warning.picked).or(warning.recommended.first()).cloned() else {
                return;
            };
            let floor = sheets::split(&self.active_sheet()).0;
            self.set_sheet(sheets::label(floor, &sheet));
            self.sheet_warning_pick = Some(sheet);
        }
    }

    /// The build without EasyEL's files: menus, symbols and frames come from an
    /// installed EasyEL. Without one, say so and let the folder be picked.
    fn easyel_missing_window(&mut self, ctx: &egui::Context) {
        if easyel_files::BUILT_IN || easyel_files::folder().is_some() || self.easyel_missing_closed {
            return;
        }
        egui::Window::new("EasyEL hittades inte")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_max_width(460.0);
                ui.label(
                    "EasyCraftEL hämtar menyer, symboler, ritramar och ikoner från EasyEL, \
                     som måste vara installerat på datorn. Den kostnadsfria EasyEL Demo från \
                     PK Data räcker.",
                );
                ui.add_space(6.0);
                ui.label("Installera EasyEL och starta om EasyCraftEL, eller peka ut mappen där EasyEL finns.");
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button("Välj EasyEL-mapp…").clicked() {
                        if let Some(folder) = rfd::FileDialog::new().set_title("Mappen där EasyEL är installerat").pick_folder() {
                            if !easyel_files::is_easyel(&folder) {
                                rfd::MessageDialog::new()
                                    .set_title("EasyCraftEL")
                                    .set_description("Den mappen innehåller ingen EasyEL (Ecw32.mnu saknas).")
                                    .show();
                            } else if let Err(error) = easyel_files::remember(&folder) {
                                self.status = format!("Kunde inte spara mappen: {error}");
                            } else if let Ok(exe) = std::env::current_exe() {
                                // The files are read once at start: start again with them.
                                if std::process::Command::new(exe).spawn().is_ok() {
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                            }
                        }
                    }
                    if ui.button("Fortsätt utan").clicked() {
                        self.easyel_missing_closed = true;
                    }
                });
            });
    }

    fn sheet_warning_window(&mut self, ctx: &egui::Context) {
        if self.sheet_warning.is_none() {
            return;
        }
        let active = self.active_sheet();
        let (floor, _) = sheets::split(&active);
        let Some(warning) = &mut self.sheet_warning else {
            return;
        };
        let mut choice = None;
        egui::Window::new("Byt aktivt blad")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(format!(
                    "Symbolen {} hör hemma på bladet {}.",
                    warning.symbol,
                    warning.recommended.join(" eller ")
                ));
                ui.label(format!("Aktivt blad är {active}."));
                ui.add_space(6.0);
                // EasyEL lists the recommended sheets; the one picked is switched to.
                ui.group(|ui| {
                    ui.label("Rekommenderade blad");
                    for (index, sheet) in warning.recommended.iter().enumerate() {
                        ui.radio_value(&mut warning.picked, index, sheets::label(floor, sheet));
                    }
                });
                ui.add_space(6.0);
                if ui.button("Byt blad (rekommenderas)").clicked() {
                    choice = Some(1);
                }
                if ui.button("Gör undantag").clicked() {
                    choice = Some(2);
                }
                if ui.button("Avbryt").clicked() {
                    choice = Some(3);
                }
                ui.add_space(4.0);
                ui.checkbox(&mut self.sheet_warning_muted, "Varna inte mer just nu");
            });
        match choice {
            Some(1) => self.switch_to_picked_sheet(),
            Some(2) => self.sheet_warning = None,
            Some(3) => {
                self.sheet_warning = None;
                self.select_tool(Tool::Select);
            }
            _ => {}
        }
    }

    /// Bladhantering (F6): pick the active sheet and floor.
    /// The variant numbers in a library symbol file.
    fn symbol_numbers(&self, file: &str) -> Vec<usize> {
        let bytes = symbol_library::find(file).map(std::borrow::Cow::from).or_else(|| std::fs::read(file).ok().map(Into::into));
        let mut numbers: Vec<usize> = bytes
            .and_then(|bytes| fcw_import::symbol_variants(&bytes).ok())
            .map(|variants| variants.iter().map(|variant| variant.number).collect())
            .unwrap_or_default();
        numbers.sort_unstable();
        numbers.dedup();
        numbers
    }

    /// TAB while placing a symbol: the next variant in its file (round again after the last).
    fn next_symbol_variant(&mut self) {
        let Some((file, current)) = self.symbol_file.clone() else { return };
        let numbers = self.symbol_numbers(&file);
        if numbers.len() < 2 {
            self.status = "Symbolen har ingen TAB-växling".into();
            return;
        }
        let next = numbers.iter().copied().find(|&number| number > current).unwrap_or(numbers[0]);
        self.insert_symbol(&file, next);
        self.status = format!("Variant {next} av {}", numbers.len());
    }

    /// Låsning: a symbol's insertion point in line (height or side) with a symbol on
    /// the sheet within `reach`, else on the nearest line within `reach`.
    fn symbol_lock(&self, point: [f32; 2], reach: f32) -> [f32; 2] {
        let here = Pos2::from(point);
        let symbols: Vec<Pos2> = self
            .marks
            .iter()
            .filter(|mark| mark.tool == Tool::ImportedSymbol && self.on_active_sheet(mark))
            .map(|mark| Pos2::from(mark.start))
            .collect();
        let nearest = |along: fn(Pos2) -> f32| {
            symbols
                .iter()
                .map(|&p| along(p))
                .filter(|value| (value - along(here)).abs() <= reach)
                .min_by(|a, b| (a - along(here)).abs().total_cmp(&(b - along(here)).abs()))
        };
        let (row, column) = (nearest(|p| p.y), nearest(|p| p.x));
        if row.is_some() || column.is_some() {
            return [column.unwrap_or(here.x), row.unwrap_or(here.y)];
        }
        let lines = self
            .marks
            .iter()
            .filter(|mark| matches!(mark.tool, Tool::Wire | Tool::Path) && self.on_active_sheet(mark))
            .flat_map(|mark| geometry::shapes(mark).segments);
        lines
            .map(|[a, b]| {
                let d = b - a;
                let t = ((here - a).dot(d) / d.length_sq().max(1e-6)).clamp(0.0, 1.0);
                a + d * t
            })
            .filter(|foot| foot.distance(here) <= reach)
            .min_by(|p, q| p.distance(here).total_cmp(&q.distance(here)))
            .map_or(point, Into::into)
    }

    /// Låsning mot vägg och rum (installation): a symbol drawn out from its
    /// insertion point (uttag, strömbrytare …) goes onto the nearest wall face, turned
    /// out into the room; a symbol centred on it (lampor …) goes to the middle of the
    /// room, on each axis the pointer is near. The point and the turn in degrees.
    fn installation_lock(&self, point: Pos2, reach: f32) -> Option<(Pos2, f32)> {
        self.installation_lock_for(&self.symbol_segments, point, reach)
    }

    /// Låsning for a symbol drawn with `segments`.
    fn installation_lock_for(&self, segments: &[[[f32; 2]; 2]], point: Pos2, reach: f32) -> Option<(Pos2, f32)> {
        let walls: Vec<(Pos2, Pos2, f32)> = self
            .lock_walls()
            .into_iter()
            .map(|wall| (Pos2::from(wall.a), Pos2::from(wall.b), wall.thickness))
            .filter(|(a, b, _)| a.distance(*b) > 1e-3)
            .collect();
        if walls.is_empty() || segments.is_empty() {
            return None;
        }
        let (size, one_sided, centred) = symbol_shape(segments);
        if one_sided {
            return walls
                .iter()
                .filter_map(|&(a, b, thickness)| {
                    let d = b - a;
                    let t = (point - a).dot(d) / d.length_sq();
                    let mut foot = a + d * t.clamp(0.0, 1.0);
                    // Past the wall's end over an opening (dörr, fönster): the glapp to
                    // the next piece of the same wall, and the symbol in its middle.
                    if !(0.0..=1.0).contains(&t) && self.symbol_distance.is_none() {
                        let end = if t < 0.0 { a } else { b };
                        let line = d.normalized();
                        let across = |p: Pos2| (p - a).dot(line.rot90()).abs();
                        let along = |p: Pos2| (p - a).dot(line);
                        let opening = walls
                            .iter()
                            .filter(|(c, e, other)| (other - thickness).abs() < 1.0 && across(*c) < 1.0 && across(*e) < 1.0)
                            .flat_map(|(c, e, _)| [*c, *e])
                            .filter(|f| f.distance(end) > 1.0 && f.distance(end) <= 3000.0)
                            .filter(|f| {
                                let (low, high) = (along(end).min(along(*f)), along(end).max(along(*f)));
                                (low..=high).contains(&along(point))
                            })
                            .min_by(|f, g| f.distance(end).total_cmp(&g.distance(end)));
                        if let Some(other_end) = opening {
                            foot = end.lerp(other_end, 0.5);
                        }
                    }
                    // Straight out from the wall, on the pointer's side.
                    let across = d.normalized().rot90();
                    let side = (point - a).dot(across);
                    let normal = if side < 0.0 { -across } else { across };
                    let face = ((point - foot).length().max(side.abs()) - thickness / 2.0).max(0.0);
                    // Ett mått: measured from the nearer end, past the crossing wall's
                    // half thickness to its face.
                    if let Some(distance) = self.symbol_distance {
                        let (corner, other) = if foot.distance(a) <= foot.distance(b) { (a, b) } else { (b, a) };
                        let along = ((thickness / 2.0 + distance) / d.length()).min(1.0);
                        foot = corner + (other - corner) * along;
                    }
                    let gap = thickness / 2.0 + self.settings.symbol_wall_offset.max(0.0);
                    (face <= reach + size + gap).then_some((face, foot + normal * gap, normal))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, at, normal)| (at, (-normal.x).atan2(-normal.y).to_degrees()));
        }
        if !centred {
            return None;
        }
        // The nearest wall face on each side, among straight walls across the pointer.
        let (mut left, mut right, mut top, mut bottom) = (f32::MIN, f32::MAX, f32::MIN, f32::MAX);
        for &(a, b, thickness) in &walls {
            let half = thickness / 2.0;
            if (a.y - b.y).abs() < 1e-3 && point.x >= a.x.min(b.x) && point.x <= a.x.max(b.x) {
                if a.y < point.y {
                    top = top.max(a.y + half);
                } else {
                    bottom = bottom.min(a.y - half);
                }
            } else if (a.x - b.x).abs() < 1e-3 && point.y >= a.y.min(b.y) && point.y <= a.y.max(b.y) {
                if a.x < point.x {
                    left = left.max(a.x + half);
                } else {
                    right = right.min(a.x - half);
                }
            }
        }
        if left == f32::MIN || right == f32::MAX || top == f32::MIN || bottom == f32::MAX {
            return None;
        }
        let centre = Pos2::new((left + right) / 2.0, (top + bottom) / 2.0);
        let x = if (point.x - centre.x).abs() < (right - left) / 4.0 { centre.x } else { point.x };
        let y = if (point.y - centre.y).abs() < (bottom - top) / 4.0 { centre.y } else { point.y };
        (x != point.x || y != point.y).then_some((Pos2::new(x, y), 0.0))
    }

    /// A cross reference (`/3,/5`) written by a symbol on the active sheet, under `point`.
    fn reference_at(&self, point: Pos2) -> Option<(usize, String)> {
        self.marks.iter().enumerate().rev().filter(|(_, mark)| self.on_active_sheet(mark)).find_map(|(index, mark)| {
            mark.labels.iter().find_map(|label| {
                let at = Pos2::from(mark.start);
                let area = egui::Rect::from_two_pos(at + Vec2::from(label.start), at + Vec2::from(label.end)).expand(1.0);
                (designations::is_reference(&label.text) && area.contains(point)).then(|| (index, label.text.clone()))
            })
        })
    }

    /// Follows a cross reference: to the first page it names, with the component of
    /// the same name there selected.
    fn follow_reference(&mut self, index: usize, text: &str) {
        let Some(page) = text.split(',').find_map(|part| self.page_of_reference(part)) else {
            return;
        };
        let name = self.marks[index]
            .labels
            .iter()
            .find(|label| designations::split(&label.text).is_some() && !designations::is_reference(&label.text))
            .map(|label| label.text.trim().to_uppercase());
        let target = self.marks.iter().position(|mark| {
            !mark.sheet.is_empty()
                && sheets::split(&mark.sheet).0 == page
                && name.as_ref().is_some_and(|name| mark.labels.iter().any(|label| label.text.trim().to_uppercase() == *name))
        });
        match target {
            Some(target) => {
                let sheet = self.marks[target].sheet.clone();
                self.set_sheet(sheet);
                self.set_selection(vec![target]);
                self.status = format!("Blad {}: {}", self.page_name(page), name.unwrap_or_default());
            }
            None => {
                let active = self.active_sheet();
                let sheet = sheets::split(&active).1.to_string();
                self.set_sheet(sheets::label(page, &sheet));
            }
        }
    }

    /// A contact symbol: Some(true) closing (13-14), Some(false) opening (11-12).
    fn contact_kind(mark: &Mark) -> Option<bool> {
        let name = mark.text.to_lowercase();
        (mark.tool == Tool::ImportedSymbol && name.starts_with("slukon")).then(|| !name.trim_end().ends_with('b'))
    }

    /// A contact's name and its contact row (1 for 13-14 and 11-12, 2 for 23-24 …).
    fn contact_of(mark: &Mark) -> Option<(String, Option<u32>)> {
        Self::contact_kind(mark)?;
        let name = mark.labels.iter().find(|label| designations::split(&label.text).is_some() && !designations::is_reference(&label.text))?;
        let row = mark.labels.iter().find_map(|label| {
            let text = label.text.trim();
            (text.len() == 2 && text.chars().all(|c| c.is_ascii_digit())).then(|| text[..1].parse().ok()).flatten()
        });
        Some((name.text.trim().to_uppercase(), row))
    }

    /// The contact rows in use for `name`, leaving out the object at `except`.
    fn contact_rows(&self, name: &str, except: Option<usize>) -> Vec<u32> {
        let mut rows: Vec<u32> = self
            .marks
            .iter()
            .enumerate()
            .filter(|(index, _)| Some(*index) != except)
            .filter_map(|(_, mark)| Self::contact_of(mark))
            .filter(|(other, _)| other == name)
            .filter_map(|(_, row)| row)
            .collect();
        rows.sort_unstable();
        rows
    }

    /// A contact just named gets the next free contact numbers of that name: 13 and 14
    /// for a closing contact, 11 and 12 for an opening one, then 23-24 and so on.
    fn number_contact(&mut self, index: usize) {
        let Some(closing) = Self::contact_kind(&self.marks[index]) else { return };
        let Some((name, None)) = Self::contact_of(&self.marks[index]) else { return };
        let used = self.contact_rows(&name, Some(index));
        // With the coil's kontaktspegel drawn, only its contacts of the right kind.
        // (row, a changeover?)
        let offered: Vec<(u32, bool)> = match self.mirror_contacts(&name) {
            Some(mirror) => mirror
                .into_iter()
                .filter(|(_, closes, opens)| if closing { *closes } else { *opens })
                .map(|(row, closes, opens)| (row, closes && opens))
                .collect(),
            None => (1..=9).map(|row| (row, false)).collect(),
        };
        let Some((row, changeover)) = offered.into_iter().find(|(row, _)| !used.contains(row)) else {
            let kind = if closing { "slutande" } else { "brytande" };
            self.status = format!("{name} har ingen ledig {kind} kontakt");
            return;
        };
        // A changeover's closing side is x1-x4.
        let (top, bottom) = match (closing, changeover) {
            (true, true) => (row * 10 + 1, row * 10 + 4),
            (true, false) => (row * 10 + 3, row * 10 + 4),
            _ => (row * 10 + 1, row * 10 + 2),
        };
        let mark = &mut self.marks[index];
        let bounds = geometry::shapes(mark).bounds().unwrap_or(egui::Rect::from_center_size(Pos2::from(mark.start), Vec2::splat(18.0)));
        let height = (self.settings.text_height * 0.6).max(1.0);
        let left = bounds.min.x - height * 1.4 - 1.0;
        let at = Pos2::from(mark.start);
        for (number, y) in [(top, bounds.min.y + height), (bottom, bounds.max.y)] {
            let start = Pos2::new(left, y) - at;
            mark.labels.push(SymbolLabel { start: start.into(), end: (start + Vec2::new(height * 1.2, -height)).into(), text: number.to_string() });
        }
        self.status = format!("{name}: kontakt {top}-{bottom}");
    }

    /// The name of a feed line or line reference, when it has one.
    fn feed_name(mark: &Mark) -> Option<(FeedKind, String)> {
        let kind = feed_kind(&mark.text)?;
        let name = mark.labels.iter().find(|label| !designations::is_reference(&label.text) && !label.text.trim().is_empty())?;
        Some((kind, name.text.trim().to_uppercase()))
    }

    /// An incoming feed names its lines 0L1 at once; a feed line or a line reference
    /// asks what the (first) line is called, proposing the last name used.
    fn name_feed(&mut self, index: usize, kind: FeedKind) {
        let mark = &self.marks[index];
        let bounds = geometry::shapes(mark)
            .bounds()
            .unwrap_or(egui::Rect::from_center_size(Pos2::from(mark.start), Vec2::splat(18.0)));
        let anchor = [bounds.max.x + 4.0, bounds.min.y + self.settings.text_height];
        if kind == FeedKind::Source {
            let start = Pos2::from(anchor) - Pos2::from(mark.start);
            let end = start + Vec2::new(self.settings.text_height * 1.8, -self.settings.text_height);
            self.marks[index].labels.push(SymbolLabel { start: start.into(), end: end.into(), text: "0L1".into() });
            self.status = "Matning 0L1".into();
            return;
        }
        let proposal = self.marks[..index]
            .iter()
            .rev()
            .filter_map(Self::feed_name)
            .find(|(other, _)| (*other == FeedKind::Reference) == (kind == FeedKind::Reference))
            .map(|(_, name)| name)
            .unwrap_or_else(|| if kind == FeedKind::Reference { String::new() } else { "0L1".into() });
        self.status = if kind == FeedKind::Reference { "Benämning på korsreferensen".into() } else { "Vad ska första linjen heta?".into() };
        self.text_dialog = Some(TextDialog { anchor, existing: None, value: proposal, frame: TextFrame::SymbolLabel(index) });
    }

    /// How a reference to each object reads: its page, and its column and row in that
    /// page's ritram when the reference format asks for them.
    fn reference_places(&self) -> Vec<String> {
        let format = self.settings.reference_format;
        let mut frames: std::collections::HashMap<u32, FrameAxes> = Default::default();
        if format != ReferenceFormat::Page {
            for mark in &self.marks {
                let (page, sheet) = sheets::split(&mark.sheet);
                let bounds = mark_bounds(mark);
                if sheet == FRAME_SHEET && bounds.is_finite() && mark.tool != Tool::Text {
                    let frame = frames.entry(page).or_insert_with(|| FrameAxes { area: bounds, ..FrameAxes::default() });
                    frame.area = frame.area.union(bounds);
                }
            }
            // Short texts by the top edge mark columns, by the left edge rows.
            for mark in self.marks.iter().filter(|mark| mark.tool == Tool::Text) {
                let (page, sheet) = sheets::split(&mark.sheet);
                let text = mark.text.trim();
                let Some(frame) = frames.get_mut(&page).filter(|_| sheet == FRAME_SHEET) else { continue };
                if text.is_empty() || text.chars().count() > 2 || !text.chars().all(char::is_alphanumeric) {
                    continue;
                }
                let bounds = mark_bounds(mark);
                let reach = frame.area.height().min(frame.area.width()) * 0.04;
                if (bounds.center().y - frame.area.min.y).abs() < reach {
                    frame.columns.push((bounds.center().x, text.to_string()));
                } else if (bounds.center().x - frame.area.min.x).abs() < reach {
                    frame.rows.push((bounds.center().y, text.to_string()));
                }
            }
        }
        self.marks
            .iter()
            .map(|mark| {
                let page = sheets::split(&mark.sheet).0;
                // The insertion point, as labels and references would move a centre.
                format.text(self.page_name(page), Pos2::from(mark.start), frames.get(&page))
            })
            .collect()
    }

    /// Matningar refer to the previous and next sheet where the same feed is used;
    /// a korsreferens linje refers to every other sheet with its name.
    fn feed_references(&mut self) -> usize {
        let mut chains: std::collections::BTreeMap<(bool, String), Vec<(u32, usize)>> = Default::default();
        for (index, mark) in self.marks.iter().enumerate() {
            if let Some((kind, name)) = Self::feed_name(mark) {
                chains.entry((kind == FeedKind::Reference, name)).or_default().push((sheets::split(&mark.sheet).0, index));
            }
        }
        let places = self.reference_places();
        let height = self.settings.text_height * 0.7;
        let mut written = 0;
        for ((all, _), mut uses) in chains {
            uses.sort_unstable();
            let pages: Vec<u32> = {
                let mut pages: Vec<u32> = uses.iter().map(|(page, _)| *page).collect();
                pages.dedup();
                pages
            };
            for &(page, index) in &uses {
                let at = pages.iter().position(|other| *other == page).unwrap_or(0);
                // (text, at the left end?)
                // The first use of a page stands for it.
                let place = |page: u32| uses.iter().find(|(other, _)| *other == page).map(|(_, other)| places[*other].clone());
                let texts: Vec<(String, bool)> = if all {
                    let others: Vec<String> = pages.iter().filter(|other| **other != page).filter_map(|other| place(*other)).collect();
                    if others.is_empty() { vec![] } else { vec![(others.join(","), false)] }
                } else {
                    let mut texts = Vec::new();
                    if at > 0 {
                        texts.extend(place(pages[at - 1]).map(|text| (text, true)));
                    }
                    if let Some(next) = pages.get(at + 1) {
                        texts.extend(place(*next).map(|text| (text, false)));
                    }
                    texts
                };
                let mark = &mut self.marks[index];
                let bounds = geometry::shapes(mark)
                    .bounds()
                    .unwrap_or(egui::Rect::from_center_size(Pos2::from(mark.start), Vec2::splat(18.0)));
                for (text, left) in texts {
                    let width = text.chars().count() as f32 * height * 0.6;
                    let x = if left { bounds.min.x } else { bounds.max.x - width };
                    let start = Pos2::new(x, bounds.max.y + height + 2.0) - Pos2::from(mark.start);
                    mark.labels.push(SymbolLabel { start: start.into(), end: (start + Vec2::new(width, -height)).into(), text });
                    written += 1;
                }
            }
        }
        written
    }

    /// A list template's grid in the symbol's own units: the column edges (x) and
    /// row edges (y, top first). None for symbols that are not lists.
    fn list_grid(mark: &Mark) -> Option<(Vec<f32>, Vec<f32>)> {
        if mark.tool != Tool::ImportedSymbol {
            return None;
        }
        let mut xs: Vec<f32> = mark.segments.iter().filter(|[a, b]| (a[0] - b[0]).abs() < 1e-3).map(|[a, _]| a[0]).collect();
        let mut ys: Vec<f32> = mark.segments.iter().filter(|[a, b]| (a[1] - b[1]).abs() < 1e-3).map(|[a, _]| a[1]).collect();
        for values in [&mut xs, &mut ys] {
            values.sort_by(f32::total_cmp);
            values.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
        }
        // A header and at least two rows, at least one column.
        (xs.len() >= 2 && ys.len() >= 4).then_some((xs, ys))
    }

    /// The texts of one row of a list, per column (several texts in a cell are joined).
    fn list_row(mark: &Mark, xs: &[f32], ys: &[f32], row: usize) -> Vec<String> {
        (0..xs.len() - 1)
            .map(|column| {
                let mut cell: Vec<&SymbolLabel> = mark
                    .labels
                    .iter()
                    .filter(|label| Self::list_cell(xs, ys, label) == Some((row, column)))
                    .collect();
                cell.sort_by(|a, b| a.start[0].total_cmp(&b.start[0]));
                cell.iter().map(|label| label.text.trim()).collect::<Vec<_>>().join(" ")
            })
            .collect()
    }

    /// Which (row, column) a text stands in: its baseline inside the row.
    fn list_cell(xs: &[f32], ys: &[f32], label: &SymbolLabel) -> Option<(usize, usize)> {
        let [x, y] = label.start;
        let row = ys.windows(2).position(|edge| y > edge[0] + 1e-4 && y <= edge[1] + 1e-4)?;
        let column = xs.windows(2).position(|edge| x >= edge[0] - 1e-4 && x < edge[1])?;
        Some((row, column))
    }

    /// Writes the dialog's fields into the list's row, in place of what was there.
    fn write_list_row(&mut self, index: usize, row: usize, values: &[String]) {
        let Some((xs, ys)) = self.marks.get(index).and_then(Self::list_grid) else {
            return;
        };
        let height = (ys[row + 1] - ys[row]) * 0.58;
        let mark = &mut self.marks[index];
        mark.labels.retain(|label| Self::list_cell(&xs, &ys, label).is_none_or(|(at, _)| at != row));
        for (column, value) in values.iter().enumerate().take(xs.len() - 1) {
            if value.trim().is_empty() {
                continue;
            }
            let start = [xs[column] + height * 0.4, ys[row + 1] - (ys[row + 1] - ys[row] - height) / 2.0];
            let width = value.chars().count() as f32 * height * 0.6;
            mark.labels.push(SymbolLabel { start, end: [start[0] + width, start[1] - height], text: value.trim().to_string() });
        }
    }

    /// Infoga (down = true) or Ta bort a row: the rows below move one step, and the
    /// texts pushed out of the list are dropped.
    fn shift_list_rows(&mut self, index: usize, row: usize, down: bool) {
        let Some((xs, ys)) = self.marks.get(index).and_then(Self::list_grid) else {
            return;
        };
        let last = ys.len() - 2;
        let pitch = ys[2] - ys[1];
        let mark = &mut self.marks[index];
        mark.labels.retain(|label| match Self::list_cell(&xs, &ys, label) {
            Some((at, _)) if down => at != last,
            Some((at, _)) => at != row,
            None => true,
        });
        for label in &mut mark.labels {
            if let Some((at, _)) = Self::list_cell(&xs, &ys, label) {
                if (down && at >= row) || (!down && at > row) {
                    let step = if down { pitch } else { -pitch };
                    label.start[1] += step;
                    label.end[1] += step;
                }
            }
        }
    }

    /// Fyll i text on a list: the row's texts, one field per column.
    fn open_list_fill(&mut self, index: usize, row: usize) {
        let Some((xs, ys)) = self.marks.get(index).and_then(Self::list_grid) else {
            return;
        };
        let row = row.clamp(1, ys.len() - 2);
        let mark = &self.marks[index];
        let headers = Self::list_row(mark, &xs, &ys, 0);
        let values = Self::list_row(mark, &xs, &ys, row);
        self.list_fill = Some(ListFill { index, row, headers, values });
    }

    /// Texter: the row being filled in, with K (copy from the row above), Upp, Ner,
    /// Nästa, Infoga, Ta bort, Töm, Kopiera, Klistra.
    fn list_fill_window(&mut self, ctx: &egui::Context) {
        let Some(fill) = &mut self.list_fill else {
            return;
        };
        #[derive(PartialEq)]
        enum Step {
            Up,
            Down,
            Insert,
            Delete,
            Ok,
            Cancel,
        }
        let mut step = None;
        let above = self
            .marks
            .get(fill.index)
            .and_then(|mark| Self::list_grid(mark).map(|(xs, ys)| Self::list_row(mark, &xs, &ys, fill.row.saturating_sub(1))));
        let mut open = true;
        egui::Window::new("Texter").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            egui::Grid::new("list-fill").num_columns(3).show(ui, |ui| {
                for (column, value) in fill.values.iter_mut().enumerate() {
                    ui.label(fill.headers.get(column).map_or("", String::as_str));
                    let field = ui.add(egui::TextEdit::singleline(value).desired_width(160.0));
                    if field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) && column + 1 == fill.headers.len() {
                        // After the last field: on to the next row.
                        step = Some(Step::Down);
                    }
                    if ui.button("K").on_hover_text("Kopierar texten från raden ovan").clicked() && fill.row > 1 {
                        if let Some(text) = above.as_ref().and_then(|above| above.get(column)) {
                            value.clone_from(text);
                        }
                    }
                    ui.end_row();
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Upp").clicked() {
                    step = Some(Step::Up);
                }
                if ui.button("Infoga").clicked() {
                    step = Some(Step::Insert);
                }
                if ui.button("Ta bort").clicked() {
                    step = Some(Step::Delete);
                }
                if ui.button("Kopiera").clicked() {
                    self.list_clipboard = Some(fill.values.clone());
                }
                if ui.button("Klistra").clicked() {
                    if let Some(copied) = &self.list_clipboard {
                        for (value, text) in fill.values.iter_mut().zip(copied) {
                            value.clone_from(text);
                        }
                    }
                }
            });
            ui.horizontal(|ui| {
                let down = ui.button("Ner").clicked();
                let next = ui.button("Nästa").clicked();
                if down || next {
                    step = Some(Step::Down);
                }
                if ui.button("Töm").clicked() {
                    fill.values.iter_mut().for_each(String::clear);
                }
                if ui.button("Avbryt").clicked() {
                    step = Some(Step::Cancel);
                }
                if ui.button("OK").clicked() {
                    step = Some(Step::Ok);
                }
            });
        });
        if !open {
            step = Some(Step::Cancel);
        }
        let Some(step) = step else {
            return;
        };
        let fill = self.list_fill.take().unwrap();
        if step == Step::Cancel {
            return;
        }
        self.checkpoint();
        match step {
            Step::Insert => {
                self.shift_list_rows(fill.index, fill.row, true);
                self.open_list_fill(fill.index, fill.row);
            }
            Step::Delete => {
                self.shift_list_rows(fill.index, fill.row, false);
                self.open_list_fill(fill.index, fill.row);
            }
            _ => {
                self.write_list_row(fill.index, fill.row, &fill.values);
                match step {
                    Step::Up => self.open_list_fill(fill.index, fill.row.saturating_sub(1)),
                    Step::Down => self.open_list_fill(fill.index, fill.row + 1),
                    _ => {}
                }
            }
        }
    }

    /// The contact rows in the kontaktspegel of the coil named `name`: (row, has a
    /// closing contact, has an opening one). None when no coil has a mirror.
    fn mirror_contacts(&self, name: &str) -> Option<Vec<(u32, bool, bool)>> {
        let coil = self.marks.iter().find(|mark| {
            mark.tool == Tool::ImportedSymbol
                && Self::contact_kind(mark).is_none()
                && mark.labels.iter().any(|label| label.text.trim().eq_ignore_ascii_case(name))
        })?;
        let mut rows: Vec<(u32, bool, bool)> = Vec::new();
        for label in &coil.labels {
            let text = label.text.trim();
            if text.len() != 2 || !text.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            let (row, function) = (text[..1].parse::<u32>().ok()?, text[1..].parse::<u32>().ok()?);
            let closes = matches!(function, 3 | 4 | 7 | 8);
            let opens = matches!(function, 1 | 2 | 5 | 6);
            match rows.iter_mut().find(|(other, ..)| *other == row) {
                Some(entry) => {
                    entry.1 |= closes;
                    entry.2 |= opens;
                }
                None => rows.push((row, closes, opens)),
            }
        }
        // A changeover (x1, x2, x4) offers either kind.
        rows.sort_unstable();
        (!rows.is_empty()).then_some(rows)
    }

    /// Visa lediga kontakter / Insert: each name's contacts, doubles and the next free.
    fn contact_report(&self, only: Option<&str>) -> String {
        let mut names: Vec<String> = self.marks.iter().filter_map(Self::contact_of).map(|(name, _)| name).collect();
        names.sort();
        names.dedup();
        let mut lines = Vec::new();
        for name in names.iter().filter(|name| only.is_none_or(|only| only.eq_ignore_ascii_case(name))) {
            let rows = self.contact_rows(name, None);
            let mut doubles = rows.clone();
            doubles.dedup();
            let twice: Vec<String> = doubles.iter().filter(|row| rows.iter().filter(|other| other == row).count() > 1).map(|row| format!("rad {row}")).collect();
            let mirror = self.mirror_contacts(name);
            let free = match &mirror {
                Some(mirror) => {
                    let free: Vec<String> = mirror
                        .iter()
                        .filter(|(row, ..)| !rows.contains(row))
                        .map(|(row, closes, opens)| match (closes, opens) {
                            (true, true) => format!("{row}1-{row}2-{row}4"),
                            (true, false) => format!("{row}3-{row}4"),
                            _ => format!("{row}1-{row}2"),
                        })
                        .collect();
                    if free.is_empty() { "ingen".to_string() } else { free.join(", ") }
                }
                None => (1..=9).find(|row| !rows.contains(row)).map_or("ingen".to_string(), |row| format!("rad {row} ({row}3-{row}4 / {row}1-{row}2)")),
            };
            if let Some(mirror) = &mirror {
                let missing: Vec<String> =
                    rows.iter().filter(|row| !mirror.iter().any(|(other, ..)| other == *row)).map(|row| format!("rad {row}")).collect();
                if !missing.is_empty() {
                    lines.push(format!("  Varning: {name} {} finns inte i kontaktspegeln", missing.join(", ")));
                }
            }
            let used: Vec<String> = rows.iter().map(u32::to_string).collect();
            lines.push(format!("{name}: använda rader {} · nästa lediga {free}", if used.is_empty() { "-".into() } else { used.join(", ") }));
            if !twice.is_empty() {
                lines.push(format!("  Varning: {name} {} används flera gånger", twice.join(", ")));
            }
        }
        if lines.is_empty() { "Inga kontakter i ritningen.".into() } else { lines.join("\n") }
    }

    /// Every name given to a symbol, sorted, each once.
    fn names_in_use(&self) -> Vec<String> {
        let mut names: Vec<String> = self.names().into_iter().map(|(name, ..)| name).collect();
        names.sort();
        names.dedup();
        names
    }

    /// The page (floor) numbers that have something on them.
    fn used_pages(&self) -> Vec<u32> {
        let mut pages: Vec<u32> = self.marks.iter().filter(|mark| !mark.sheet.is_empty()).map(|mark| sheets::split(&mark.sheet).0).collect();
        pages.sort_unstable();
        pages.dedup();
        pages
    }

    /// The page as references and the title block number it (2, 2A, 2.1 …).
    fn page_name(&self, page: u32) -> String {
        page_name(&self.indexed_pages, page)
    }

    /// Which page a reference such as "/3", "/2A.4B" or "/2.1" points to: the page
    /// whose number is the longest start of it.
    fn page_of_reference(&self, part: &str) -> Option<u32> {
        let text = part.trim().trim_start_matches('/');
        if self.indexed_pages.is_empty() {
            let digits: String = text.chars().take_while(char::is_ascii_digit).collect();
            return digits.parse::<u32>().ok();
        }
        let last = self.used_pages().last().copied().unwrap_or(1).max(*self.indexed_pages.keys().last().unwrap_or(&1)) + 1;
        (1..=last)
            .map(|page| (page, self.page_name(page)))
            .filter(|(_, name)| {
                text.strip_prefix(name.as_str())
                    .is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_digit()))
            })
            .max_by_key(|(_, name)| name.len())
            .map(|(page, _)| page)
    }

    /// Moves every page from `from` on `by` steps (pages before it stay).
    fn shift_pages(&mut self, from: u32, by: i32) {
        self.indexed_pages = std::mem::take(&mut self.indexed_pages)
            .into_iter()
            .map(|(page, style)| (if page >= from { (page as i32 + by).max(1) as u32 } else { page }, style))
            .collect();
        for mark in self.marks.iter_mut().filter(|mark| !mark.sheet.is_empty()) {
            let (page, name) = sheets::split(&mark.sheet);
            if page >= from {
                mark.sheet = sheets::label((page as i32 + by).max(1) as u32, name);
            }
        }
    }

    /// Infoga/ta bort blad: one of the dialog's operations on the active page.
    fn page_operation(&mut self, operation: PageOperation) {
        let active = self.active_sheet();
        let (page, name) = sheets::split(&active);
        let name = name.to_string();
        self.checkpoint();
        match operation {
            PageOperation::After => {
                self.shift_pages(page + 1, 1);
                self.status = format!("Tomt blad {} inlagt efter blad {page}", page + 1);
            }
            PageOperation::Before => {
                self.shift_pages(page, 1);
                // The active page has moved one step on; the empty one takes its number.
                self.set_sheet(sheets::label(page + 1, &name));
                self.status = format!("Tomt blad {page} inlagt före · Ctrl+PageDown går dit");
            }
            PageOperation::Delete => {
                let shown = self.page_name(page);
                self.marks.retain(|mark| mark.sheet.is_empty() || sheets::split(&mark.sheet).0 != page);
                self.indexed_pages.remove(&page);
                self.shift_pages(page + 1, -1);
                self.status = format!("Blad {shown} borttaget");
            }
            PageOperation::Indexed(style) => {
                // After the page and the indexed pages that already follow it.
                let mut last = page;
                while self.indexed_pages.contains_key(&(last + 1)) {
                    last += 1;
                }
                self.shift_pages(last + 1, 1);
                self.indexed_pages.insert(last + 1, style);
                self.status = format!("Tomt blad {} inlagt · nås med Ctrl+PageUp/PageDown", self.page_name(last + 1));
            }
            PageOperation::Clear(pages) => {
                self.marks.retain(|mark| mark.sheet.is_empty() || !pages.contains(&sheets::split(&mark.sheet).0));
                self.status = format!("{} blad tömda", pages.len());
            }
        }
        // Korsreferenserna följer med.
        let status = std::mem::take(&mut self.status);
        if self.marks.iter().any(|mark| !mark.labels.is_empty()) {
            self.update_references();
            self.undo.pop();
            self.info = None;
        }
        self.status = status;
    }

    fn page_ops_window(&mut self, ctx: &egui::Context) {
        let Some(typed) = &mut self.page_ops else {
            return;
        };
        let mut open = true;
        let mut chosen = None;
        let page = sheets::split(&self.active_sheet).0.max(1);
        egui::Window::new("Infoga/ta bort blad").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.label(format!("Aktuellt blad: {}", page_name(&self.indexed_pages, page)));
            if ui.button("Lägg till efter aktuellt blad").clicked() {
                chosen = Some(PageOperation::After);
            }
            if ui.button("Lägg till blad före aktuellt blad").clicked() {
                chosen = Some(PageOperation::Before);
            }
            ui.horizontal(|ui| {
                ui.label("Infoga blad med index:");
                if ui.button(format!("{page}A, {page}B …")).clicked() {
                    chosen = Some(PageOperation::Indexed('A'));
                }
                if ui.button(format!("{page}.1, {page}.2 …")).clicked() {
                    chosen = Some(PageOperation::Indexed('.'));
                }
            });
            ui.separator();
            if ui.button("Ta bort aktuellt blad").clicked() {
                chosen = Some(PageOperation::Delete);
            }
            if ui.button("Töm aktuellt blad").clicked() {
                chosen = Some(PageOperation::Clear(vec![page]));
            }
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(typed).hint_text("1-3,5,8-12").desired_width(120.0));
                if ui.button("Töm flera blad").clicked() {
                    chosen = Some(PageOperation::Clear(page_list(typed)));
                }
            });
            ui.small("Korsreferenserna uppdateras automatiskt.");
        });
        if let Some(operation) = chosen {
            self.page_ops = None;
            self.page_operation(operation);
        } else if !open {
            self.page_ops = None;
        }
    }

    fn sheet_manager_window(&mut self, ctx: &egui::Context) {
        if !self.show_sheet_manager {
            return;
        }
        let names = self.sheet_names();
        let active = self.active_sheet();
        let (floor, _) = sheets::split(&active);
        let mut floors: Vec<u32> = self
            .marks
            .iter()
            .filter(|mark| !mark.sheet.is_empty())
            .map(|mark| sheets::split(&mark.sheet).0)
            .collect();
        floors.push(floor);
        floors.sort_unstable();
        floors.dedup();
        let mut open = true;
        let mut pick = None;
        egui::Window::new("Bladhantering")
            .open(&mut open)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Våning:");
                    for &number in &floors {
                        if ui
                            .selectable_label(
                                number == floor,
                                if self.indexed_pages.is_empty() { format!("{number:02}") } else { self.page_name(number) },
                            )
                            .clicked()
                        {
                            pick = Some(sheets::label(number, sheets::split(&active).1));
                        }
                    }
                    if ui.button("Ny våning").clicked() {
                        pick = Some(sheets::label(
                            floors.last().copied().unwrap_or(1) + 1,
                            sheets::split(&active).1,
                        ));
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Gå till blad:");
                    if self.goto_page == 0 {
                        self.goto_page = floor;
                    }
                    let field = ui.add(egui::DragValue::new(&mut self.goto_page).range(1..=999));
                    let enter = field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
                    if ui.button("Gå till").clicked() || enter {
                        pick = Some(sheets::label(self.goto_page, sheets::split(&active).1));
                    }
                });
                ui.separator();
                for name in &names {
                    let label = sheets::label(floor, name);
                    let count = self.marks.iter().filter(|mark| mark.sheet == label).count();
                    if ui
                        .selectable_label(label == active, format!("{label}  ({count} objekt)"))
                        .clicked()
                    {
                        pick = Some(label);
                    }
                }
            });
        if let Some(label) = pick {
            self.set_sheet(label);
        }
        self.show_sheet_manager = open;
    }

    fn open_icon_menu(&mut self, file: &str) {
        let Some(bytes) = symbol_library::find(file) else {
            self.status = format!("Ikonmenyn {file} finns inte");
            return;
        };
        let wanted = file.to_lowercase();
        let title = self
            .demo_menus
            .iter()
            .flat_map(|menu| &menu.entries)
            .find(|entry| entry.command.to_lowercase().contains(&wanted))
            .map_or_else(
                || "Symboler".to_string(),
                |entry| entry.label.trim().to_string(),
            );
        match icon_menu::load(bytes) {
            Ok(menu) => {
                let mut history = Vec::new();
                if let Some(mut previous) = self.icon_menu.take() {
                    history = std::mem::take(&mut previous.history);
                    history.push(previous);
                }
                self.icon_menu = Some(IconMenuWindow {
                    title,
                    menu,
                    tab: 0,
                    history,
                });
            }
            Err(error) => self.status = format!("Kunde inte öppna ikonmenyn: {error}"),
        }
    }

    /// The closest object end point within `radius` drawing units, for Attach and measuring.
    fn nearest_endpoint(&self, current: Pos2, radius: f32) -> Option<Pos2> {
        self.marks
            .iter()
            .filter(|mark| self.on_active_sheet(mark))
            .flat_map(|mark| {
                let anchor = Vec2::from(mark.start);
                [mark.start, mark.end].into_iter().chain(
                    mark.segments
                        .iter()
                        .flatten()
                        .map(move |end| (anchor + Vec2::from(*end)).into()),
                )
            })
            .map(Pos2::from)
            .filter(|candidate| candidate.distance(current) <= radius)
            .min_by(|a, b| a.distance_sq(current).total_cmp(&b.distance_sq(current)))
    }

    /// The prompt, with EasyEL's current values in brackets where it shows them.
    fn prompt_text(&self) -> String {
        if self.mirror_pick.is_some() {
            return "Välj kontaktorspegel att ersätta:".into();
        }
        if self.move_pick.is_some() {
            return "Klicka på objekt att flytta till bladet (Ctrl avmarkerar, höger musknapp flyttar):".into();
        }
        match self.tool {
            Some(Tool::Wall) if self.path_points.is_empty() => {
                format!("Väggens startpunkt (Väggtjocklek <{:.0}>)", self.wall_thickness())
            }
            Some(Tool::Room) if self.start.is_none() => {
                format!("Fyrkantigt rum - första hörnet (Väggtjocklek <{:.0}>)", self.wall_thickness())
            }
            Some(Tool::Terminal) => format!("Placera (TAB=Byt symbol; Antal={})", self.terminal_conductors()),
            Some(Tool::ImportedSymbol) if !self.lock_walls().is_empty() => format!(
                "Placera symbol (INS - Låsning {}, pil upp/ned = vrid 45°, SHIFT = rotera)",
                if self.symbol_unlocked { "av" } else { "på" }
            ),
            Some(Tool::SewTerminal) => format!(
                "Sy plint: {} (nivå {}, skriv en siffra för annan nivå)",
                if self.path_points.is_empty() { "klicka på första plinten" } else { "klicka på nästa plint" },
                self.sew_level.max(1)
            ),
            _ => self.prompt().to_string(),
        }
    }

    fn terminal_conductors(&self) -> usize {
        if self.terminal_count == 0 { 5 } else { self.terminal_count }
    }

    /// Rita plint at `at`: the drawing with its terminal numbers.
    fn terminal_mark(&self, at: Pos2) -> Option<Mark> {
        let drawing = wiring::terminal(self.terminal_mode, self.terminal_conductors());
        let lines: Vec<[Pos2; 2]> = drawing.lines.iter().map(|[p, q]| [at + p.to_vec2(), at + q.to_vec2()]).collect();
        let mut mark = segments_mark(&lines)?;
        let anchor = Pos2::from(mark.start);
        mark.labels = drawing
            .numbers
            .iter()
            .enumerate()
            .map(|(index, &p)| {
                let start = at + p.to_vec2() - anchor;
                SymbolLabel { start: start.into(), end: (start + Vec2::new(5.0, -8.0)).into(), text: (index + 1).to_string() }
            })
            .collect();
        Some(mark)
    }

    fn prompt(&self) -> &'static str {
        match self.tool {
            Some(Tool::Select) => "Markera objekt · Dra för att flytta · Delete raderar",
            Some(Tool::Erase) => "Klicka på objektet som ska raderas",
            Some(Tool::Path) => "Ange punkt · Högerklick avslutar · Esc avbryter",
            Some(Tool::Measure) if self.start.is_some() => "Ange mätningens slutpunkt",
            Some(Tool::Measure) => "Ange mätningens startpunkt",
            Some(Tool::Circle) if self.start.is_some() => "Ange en punkt på cirkeln",
            Some(Tool::Circle) => "Ange cirkelns centrum",
            Some(Tool::Rectangle) if self.start.is_some() => "Ange motstående hörn",
            Some(Tool::Rectangle) => "Ange första hörnet",
            Some(Tool::Text) if self.text_placing.is_some() => {
                "Placera text (CTRL = skala, SHIFT = rotera, pilar = räkna upp/ned, HOME = inställningar)"
            }
            Some(Tool::Text) if self.text_copy_pick.is_some() => "Välj texten att kopiera utseendet från",
            Some(Tool::Text) => "Ange textens position",
            Some(Tool::Arc) => match self.path_points.len() {
                0 => "Båge: ange startpunkt",
                1 => "Båge: ange en punkt på bågen",
                _ => "Båge: ange slutpunkt",
            },
            Some(Tool::Dimension)
                if matches!(
                    self.dimension_kind,
                    geometry::DimKind::Radius | geometry::DimKind::Diameter
                ) =>
            {
                match self.path_points.len() {
                    0 => "Mått: klicka på cirkeln",
                    _ => "Mått: ange måttets riktning",
                }
            }
            Some(Tool::Dimension) if self.dimension_kind == geometry::DimKind::Angle => {
                match self.path_points.len() {
                    0 => "Vinkel: ange vinkelns spets",
                    1 => "Vinkel: ange en punkt på första benet",
                    _ => "Vinkel: ange en punkt på andra benet",
                }
            }
            Some(Tool::Dimension) => match self.path_points.len() {
                0 => "Mått: ange första punkten",
                1 => "Mått: ange andra punkten",
                _ => "Mått: ange måttlinjens läge",
            },
            Some(Tool::Trim) => match (self.trim_mode, self.path_points.len()) {
                (commands::TrimMode::Crossings, _) => "Trimma: klicka på den del av linjen som ska bort",
                (commands::TrimMode::ToPoint, 0) => "Objekt att trimma: klicka på den ände som ska vara kvar",
                (commands::TrimMode::ToPoint, _) => "Trimma till punkt · Högerklick: till där du klickade",
                (commands::TrimMode::Intersection, 0) => "Första objektet:",
                (commands::TrimMode::Intersection, _) => "Andra objektet:",
                (commands::TrimMode::Boundary, 0) => "Välj objekt att trimma till:",
                (commands::TrimMode::Boundary, _) => "Välj objekt att trimma · Högerklick avslutar",
            },
            Some(Tool::RevisionCloud) => match self.start {
                None => "Revideringsmoln: ange första hörnet",
                Some(_) => "Revideringsmoln: ange motsatt hörn",
            },
            Some(Tool::RevisionArrow) => "Revideringspil: ange var pilen ska peka",
            Some(Tool::PlacePicture) => match self.start {
                None => "Bild: ange övre vänstra hörnet",
                Some(_) => "Bild: ange bildens bredd",
            },
            Some(Tool::Wall) => "Rita vägg till (TAB - växla sida, HOME - låsning):",
            Some(Tool::Door) if self.door_place.is_some() => "Dörr: ange åt vilket håll den öppnas",
            Some(Tool::Door) => "Dörrar och fönster: klicka vid väggen eller skriv avståndet från väggänden + Enter · Högerklick avslutar",
            Some(Tool::Room) if self.room_length.is_none() => "Ange horisontellt mått (sidled) (TAB - växla sida):",
            Some(Tool::Room) => "Ange vertikalt mått (sidled) (TAB - växla sida):",
            Some(Tool::Stairs) => match self.start {
                None => "Ange första hörnet",
                Some(_) => "Ange motsatt hörn",
            },
            Some(Tool::Corner) => match self.path_points.len() {
                0 => "Fixa hörn: ange första hörnet av en ruta runt väggarnas hörn",
                _ => "Fixa hörn: ange motsatt hörn",
            },
            Some(Tool::TextBall) => "Text med ring: ange textens position",
            Some(Tool::MarkSymbol) => "Märk symbol: klicka på symbolen",
            Some(Tool::WireMark) => "Ledningsmarkering: klicka på ledningen · Högerklick avslutar",
            Some(Tool::TrunkToggle) => "Ändra stamledning: klicka på ledningen",
            Some(Tool::Channel) => "Kanalisation: klicka där den börjar och vid varje sväng, högerklicka för att avsluta",
            Some(Tool::AreaMark) => "Markering område: klicka i hörnen, högerklicka för att avsluta",
            Some(Tool::FillText) => "Fyll i text: klicka på texten som ska fyllas i",
            Some(Tool::Construct) => self.construct.prompt(self.path_points.len()),
            Some(Tool::RoundCorner) => match (self.path_points.len(), self.corner_chamfer) {
                (0, false) => "Avrunda: klicka på första linjen",
                (0, true) => "Klipp hörn: klicka på första linjen",
                _ => "Klicka på andra linjen",
            },
            Some(Tool::Offset) => match self.path_points.len() {
                0 => "Offset: klicka på linjen",
                _ => "Offset: ange vilken sida",
            },
            Some(Tool::Split) => "Dela: klicka där linjen ska delas",
            Some(Tool::InsertNode) => "Infoga nod: klicka på linjen där hörnet ska in",
            Some(Tool::DeleteNode) => "Radera nod: klicka på hörnet",
            Some(Tool::TrimLength) => "Trimma till längd: klicka nära änden som ska flyttas",
            Some(Tool::SetOrigin) => "Ändra origo: ange den nya nollpunkten",
            Some(Tool::PartNumber) => "Partnummer: klicka på symbolen",
            Some(Tool::Cabinet) => match self.path_points.len() {
                0 => "Märk skåp: ange första hörnet",
                _ => "Märk skåp: ange motsatt hörn",
            },
            Some(Tool::PartNumberErase) => "Ta bort partnummer: klicka på symbolen eller numret",
            Some(Tool::BasePoint) => "Ange baspunkt",
            Some(Tool::JunctionSwap) => match self.start {
                None => "Ändra kopplingspunkt: ange ett hörn runt punkterna · Tab byter typ · högerklick avslutar",
                Some(_) => "Ändra kopplingspunkt: ange motsatt hörn",
            },
            Some(Tool::Wire) if self.path_points.is_empty() && self.line_style == TRUNK => {
                "Stamledning: fäst vid en symbol eller ledning · Tab byter till ledning · Shift ritar fritt"
            }
            Some(Tool::Wire) if self.path_points.is_empty() => {
                "Ledning: fäst vid en symbol eller ledning · Tab byter till stamledning · Shift ritar fritt"
            }
            Some(Tool::Wire) => "Ledning: ange var den ska gå · Fäst vid symbol eller ledning avslutar · Högerklick avslutar",
            Some(Tool::ScaleImage) => match self.path_points.len() {
                0 => "Skala bild: ange första punkten med känt avstånd",
                _ => "Skala bild: ange andra punkten",
            },
            Some(Tool::MaskBox) => match self.start {
                None => "Maskera område: ange första hörnet",
                Some(_) => "Maskera område: ange motsatt hörn",
            },
            Some(Tool::Legend) => "Symbolförklaring: ange var förklaringen ska börja",
            Some(Tool::Area) => "Mät area: klicka i hörnen, högerklicka för att mäta",
            Some(Tool::MirrorLine) => match self.path_points.len() {
                0 => "Spegla: ange första punkten på speglingslinjen",
                _ => "Spegla: ange andra punkten",
            },
            Some(Tool::ErasePart) => "Radera del: klicka på linjen eller texten i symbolen",
            Some(Tool::Increment) => "Välj text (CTRL = omvänt, höger musknapp avslutar)",
            Some(Tool::Duct) if self.start.is_some() => "Rita kanal: ange motstående hörn",
            Some(Tool::Duct) => "Rita kanal: ange första hörnet",
            Some(Tool::PlaceBoxes) => "Placera apparaterna:",
            Some(Tool::TerminalText) if self.terminal_text_at.is_some() => "Placera TAB=nästa:",
            Some(Tool::TerminalText) => "Plinttext: klicka i första rutan",
            Some(Tool::Shield) if self.start.is_some() => "Skärm: ange sista ledaren",
            Some(Tool::Shield) => "Skärm: ange första ledaren",
            Some(Tool::Busbar) if self.start.is_some() => "Rita skena: ange slutpunkt",
            Some(Tool::Busbar) => "Rita skena: ange startpunkt",
            Some(Tool::EditText) => "Redigera text: linjen visar närmaste text, klicka för att ändra den",
            Some(Tool::Break) => match self.path_points.len() {
                0 => "Bryt: ange första brytpunkten på linjen",
                _ => "Bryt: ange andra brytpunkten",
            },
            Some(Tool::Stretch) => match self.path_points.len() {
                0 => "Tänj: ange första hörnet på fönstret",
                1 => "Tänj: ange andra hörnet",
                2 => "Tänj: ange baspunkt",
                _ => "Tänj: ange ny punkt",
            },
            Some(tool) if tool.is_two_point() && self.start.is_some() => {
                "Ange slutpunkt · Esc avbryter"
            }
            Some(tool) if tool.is_two_point() => "Ange startpunkt",
            Some(_) => "Ange symbolens position",
            None => "",
        }
    }

    fn handle_file_request(&mut self, request: FileRequest) {
        match request {
            FileRequest::New | FileRequest::Open => {
                let replace = self.marks.is_empty()
                    || rfd::MessageDialog::new()
                        .set_title("Byt ritning")
                        .set_description("Ersätt ritningen på arbetsytan?")
                        .set_buttons(rfd::MessageButtons::YesNo)
                        .show()
                        == rfd::MessageDialogResult::Yes;
                if !replace {
                    return;
                }
                if request == FileRequest::New {
                    self.clear_drawing();
                    self.status = "Ny ritning".into();
                    if !self.template.is_empty() {
                        let template = self.template.clone();
                        self.insert_frame(&template, false);
                    }
                } else if let Err(error) = self.open() {
                    self.status = format!("Kunde inte öppna: {error}");
                }
            }
            FileRequest::Save | FileRequest::SaveAs => {
                if let Err(error) = self.save(request == FileRequest::SaveAs) {
                    self.status = format!("Kunde inte spara: {error}");
                }
            }
            FileRequest::ExportDxf => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name("ritning.dxf")
                    .add_filter("DXF", &["dxf"])
                    .save_file()
                {
                    self.status = match self.export_dxf_files(&path) {
                        Ok((files, skipped)) if files.len() == 1 => {
                            format!("DXF exporterad: {} · {skipped} objekt hoppades över", files[0].display())
                        }
                        Ok((files, skipped)) => format!("{} DXF-filer exporterade · {skipped} objekt hoppades över", files.len()),
                        Err(error) => format!("Kunde inte exportera DXF: {error}"),
                    };
                }
            }
            FileRequest::ExportFcw => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name("ritning.fcw")
                    .add_filter("EasyEL-ritning", &["fcw"])
                    .save_file()
                {
                    self.status =
                        match fcw_export::export(&resolve_walls(&self.marks.iter().collect::<Vec<_>>()), self.settings.white_background, &self.active_sheet(), &self.easyel_data).and_then(|(contents, skipped)| {
                            std::fs::write(&path, contents).map(|()| skipped)
                        }) {
                            Ok(skipped) => format!(
                                "FCW exporterad: {} · {skipped} objekt hoppades över",
                                path.display()
                            ),
                            Err(error) => format!("Kunde inte exportera FCW: {error}"),
                        };
                }
            }
        }
    }

    fn icon_menu_window(&mut self, ctx: &egui::Context, clicked: &mut Option<String>) {
        let Some(window) = &mut self.icon_menu else {
            return;
        };
        let (mut close, mut back) = (false, false);
        let area = ctx.screen_rect().shrink2(Vec2::new(24.0, 18.0));
        let frame = egui::Frame::window(&ctx.style())
            .fill(Color32::from_gray(240))
            .stroke(Stroke::new(1.0_f32, Color32::from_gray(160)))
            .corner_radius(0.0);
        egui::Window::new("Grafiskt val")
            .id(egui::Id::new("icon_menu"))
            .frame(frame)
            .title_bar(false)
            .fixed_rect(area)
            .show(ctx, |ui| {
                ui.style_mut().visuals.override_text_color = Some(Color32::BLACK);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Grafiskt val").size(13.0));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new("✕").frame(false)).clicked() {
                            close = true;
                        }
                        ui.label(egui::RichText::new(&window.title).weak());
                    });
                });
                ui.add_space(6.0);
                // Tab row: one thumbnail per tab, the chosen one in yellow.
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for (index, tab) in window.menu.tabs.iter().enumerate() {
                        let (rect, response) =
                            ui.allocate_exact_size(Vec2::new(98.0, 116.0), egui::Sense::click());
                        let painter = ui.painter_at(rect);
                        let chosen = window.tab == index;
                        let fill = if chosen {
                            Color32::YELLOW
                        } else {
                            Color32::WHITE
                        };
                        painter.rect_filled(rect, 0.0, fill);
                        painter.rect_stroke(
                            rect,
                            0.0,
                            Stroke::new(1.0_f32, Color32::from_gray(150)),
                            egui::StrokeKind::Inside,
                        );
                        let caption = rect.with_min_y(rect.max.y - 16.0);
                        painter.line_segment(
                            [caption.left_top(), caption.right_top()],
                            Stroke::new(1.0_f32, Color32::from_gray(150)),
                        );
                        let icon = window
                            .menu
                            .tab_icons
                            .iter()
                            .find(|item| &item.tab == tab)
                            .or_else(|| {
                                window
                                    .menu
                                    .items
                                    .iter()
                                    .find(|item| &item.tab == tab && !item.placeholder)
                            });
                        if let Some(icon) = icon {
                            paint_thumbnail(
                                &painter,
                                rect.with_max_y(caption.min.y).shrink(8.0),
                                icon,
                                Color32::BLACK,
                            );
                        }
                        painter.text(
                            caption.left_center() + Vec2::new(5.0, 0.0),
                            egui::Align2::LEFT_CENTER,
                            tab,
                            egui::FontId::proportional(11.0),
                            Color32::BLACK,
                        );
                        if response.clicked() {
                            window.tab = index;
                        }
                    }
                });
                ui.add_space(12.0);
                let tab = window
                    .menu
                    .tabs
                    .get(window.tab)
                    .cloned()
                    .unwrap_or_default();
                let items: Vec<&icon_menu::Item> = window
                    .menu
                    .items
                    .iter()
                    .filter(|item| item.tab == tab)
                    .collect();
                let buttons_height = 26.0;
                let grid = ui
                    .available_rect_before_wrap()
                    .with_max_y(ui.max_rect().max.y - buttons_height);
                // EasyEL fills four cells per row in file order; blank blocks keep a cell empty.
                let columns = 4;
                let rows = items.len().div_ceil(columns).max(3);
                let gap = 6.0;
                let width = (grid.width() - gap * 3.0) / columns as f32;
                let height = ((grid.height() - gap * 2.0) / 3.0).max(120.0);
                // EasyEL draws every cell of a tab at one scale around one origin.
                let tab_bounds = items.iter().fold(egui::Rect::NOTHING, |bounds, item| {
                    bounds.union(thumbnail_bounds(item))
                });
                let drawing_size = Vec2::new(width, height - 18.0);
                let side = drawing_size.x.min(drawing_size.y) * 0.78;
                let shared = fit_transform(
                    tab_bounds,
                    egui::Rect::from_center_size(
                        Pos2::ZERO + drawing_size / 2.0,
                        Vec2::splat(side),
                    ),
                );
                egui::ScrollArea::vertical()
                    .max_height(grid.height())
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let (all, _) = ui.allocate_exact_size(
                            Vec2::new(
                                columns as f32 * (width + gap) - gap,
                                rows as f32 * (height + gap) - gap,
                            ),
                            egui::Sense::hover(),
                        );
                        for cell in 0..rows * columns {
                            let (row, column) = (cell / columns, cell % columns);
                            let rect = egui::Rect::from_min_size(
                                all.min
                                    + Vec2::new(
                                        column as f32 * (width + gap),
                                        row as f32 * (height + gap),
                                    ),
                                Vec2::new(width, height),
                            );
                            let item = items.get(cell).copied().filter(|item| !item.placeholder);
                            let response = ui.interact(
                                rect,
                                ui.id().with(("cell", cell)),
                                if item.is_some() {
                                    egui::Sense::click()
                                } else {
                                    egui::Sense::hover()
                                },
                            );
                            let painter = ui.painter_at(rect);
                            let fill = if item.is_some() && response.hovered() {
                                Color32::from_rgb(255, 255, 200)
                            } else {
                                Color32::WHITE
                            };
                            painter.rect_filled(rect, 0.0, fill);
                            painter.rect_stroke(
                                rect,
                                0.0,
                                Stroke::new(1.0_f32, Color32::from_gray(150)),
                                egui::StrokeKind::Inside,
                            );
                            let caption = rect.with_min_y(rect.max.y - 18.0);
                            painter.line_segment(
                                [caption.left_top(), caption.right_top()],
                                Stroke::new(1.0_f32, Color32::BLACK),
                            );
                            let Some(item) = item else { continue };
                            if let Some((scale, offset)) = shared {
                                paint_thumbnail_at(
                                    &painter,
                                    item,
                                    Color32::BLACK,
                                    scale,
                                    offset + rect.min.to_vec2(),
                                );
                            }
                            painter.text(
                                caption.left_center() + Vec2::new(5.0, 1.0),
                                egui::Align2::LEFT_CENTER,
                                &item.label,
                                egui::FontId::proportional(11.0),
                                Color32::BLACK,
                            );
                            if response.clicked() {
                                *clicked = item.command.clone();
                            }
                        }
                    });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Stäng").clicked() {
                        close = true;
                    }
                    if ui
                        .add_enabled(!window.history.is_empty(), egui::Button::new("Tillbaka"))
                        .clicked()
                    {
                        back = true;
                    }
                });
            });
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            close = true;
        }
        if back {
            if let Some(previous) = window.history.pop() {
                let history = std::mem::take(&mut window.history);
                *window = previous;
                window.history = history;
            }
        }
        if close
            || clicked.as_deref().is_some_and(|command| {
                matches!(
                    commands::parse(command).as_deref(),
                    Some([commands::Action::Insert { .. }])
                )
            })
        {
            self.icon_menu = None;
        }
    }
}

/// Screen-space (y down) bounds of an icon-menu thumbnail.
fn thumbnail_bounds(item: &icon_menu::Item) -> egui::Rect {
    let mut bounds = egui::Rect::NOTHING;
    for &[x1, y1, x2, y2] in &item.segments {
        bounds.extend_with(Pos2::new(x1, -y1));
        bounds.extend_with(Pos2::new(x2, -y2));
    }
    for ([x, y], height, text, centered) in &item.texts {
        let width = height * 0.6 * text.chars().count() as f32;
        let left = if *centered { x - width / 2.0 } else { *x };
        bounds.extend_with(Pos2::new(left, -y));
        bounds.extend_with(Pos2::new(left + width, -y - height));
    }
    bounds
}

/// Scale and offset that fit `bounds` (y down) into `area`.
fn fit_transform(bounds: egui::Rect, area: egui::Rect) -> Option<(f32, Vec2)> {
    if !(bounds.width() > 0.0 || bounds.height() > 0.0) {
        return None;
    }
    let scale =
        (area.width() / bounds.width().max(1e-3)).min(area.height() / bounds.height().max(1e-3));
    Some((
        scale,
        area.center().to_vec2() - bounds.center().to_vec2() * scale,
    ))
}

/// Draws an icon-menu thumbnail (FCW coordinates, y up) fitted into `area`.
fn paint_thumbnail(
    painter: &egui::Painter,
    area: egui::Rect,
    item: &icon_menu::Item,
    color: Color32,
) {
    if let Some((scale, offset)) = fit_transform(thumbnail_bounds(item), area) {
        paint_thumbnail_at(painter, item, color, scale, offset);
    }
}

/// Fills a simple (possibly concave) polygon by ear clipping.
fn fill_polygon(painter: &egui::Painter, points: &[Pos2], color: Color32) {
    let Some(triangles) = triangulate(points) else {
        painter.add(egui::Shape::convex_polygon(
            points.to_vec(),
            color,
            Stroke::NONE,
        ));
        return;
    };
    let mut mesh = egui::Mesh::default();
    for &point in points {
        mesh.colored_vertex(point, color);
    }
    for [a, b, c] in triangles {
        mesh.add_triangle(a, b, c);
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// Ear-clipping triangulation of a simple polygon; `None` if it gets stuck.
fn triangulate(points: &[Pos2]) -> Option<Vec<[u32; 3]>> {
    let cross = |o: Pos2, a: Pos2, b: Pos2| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    let mut area = 0.0;
    for index in 0..points.len() {
        let (p, q) = (points[index], points[(index + 1) % points.len()]);
        area += p.x * q.y - q.x * p.y;
    }
    let sign = if area >= 0.0 { 1.0 } else { -1.0 };
    let mut left: Vec<usize> = (0..points.len()).collect();
    let mut triangles = Vec::new();
    while left.len() > 3 {
        let count = left.len();
        let ear = (0..count).find(|&i| {
            let (ia, ib, ic) = (
                left[(i + count - 1) % count],
                left[i],
                left[(i + 1) % count],
            );
            let (a, b, c) = (points[ia], points[ib], points[ic]);
            if cross(a, b, c) * sign <= 0.0 {
                return false;
            }
            !left.iter().any(|&j| {
                j != ia && j != ib && j != ic && {
                    let p = points[j];
                    cross(a, b, p) * sign >= 0.0
                        && cross(b, c, p) * sign >= 0.0
                        && cross(c, a, p) * sign >= 0.0
                }
            })
        })?;
        let (ia, ib, ic) = (
            left[(ear + count - 1) % count],
            left[ear],
            left[(ear + 1) % count],
        );
        triangles.push([ia as u32, ib as u32, ic as u32]);
        left.remove(ear);
    }
    if left.len() == 3 {
        triangles.push([left[0] as u32, left[1] as u32, left[2] as u32]);
    }
    Some(triangles)
}

#[cfg(test)]
#[test]
fn concave_outline_triangulates_into_all_its_area() {
    let l_shape =
        [(0., 0.), (2., 0.), (2., 1.), (1., 1.), (1., 2.), (0., 2.)].map(|(x, y)| Pos2::new(x, y));
    let triangles = triangulate(&l_shape).unwrap();
    assert_eq!(triangles.len(), 4);
    let area: f32 = triangles
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| l_shape[i as usize]);
            ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)).abs() / 2.0
        })
        .sum();
    assert!((area - 3.0).abs() < 1e-4);
}

/// Draws an icon-menu thumbnail with a given scale and screen offset.
fn paint_thumbnail_at(
    painter: &egui::Painter,
    item: &icon_menu::Item,
    color: Color32,
    scale: f32,
    offset: Vec2,
) {
    let at = |x: f32, y: f32| Pos2::new(x, -y) * scale + offset;
    let stroke = Stroke::new(1.0_f32, color);
    for outline in &item.fills {
        let points: Vec<Pos2> = outline.iter().map(|&[x, y]| at(x, y)).collect();
        fill_polygon(painter, &points, color);
    }
    for &[x1, y1, x2, y2] in &item.segments {
        painter.line_segment([at(x1, y1), at(x2, y2)], stroke);
    }
    for ([x, y], height, text, centered) in &item.texts {
        let align = if *centered {
            egui::Align2::CENTER_BOTTOM
        } else {
            egui::Align2::LEFT_BOTTOM
        };
        painter.text(
            at(*x, *y),
            align,
            text,
            egui::FontId::proportional((height * scale * 1.15).clamp(4.0, 120.0)),
            color,
        );
    }
}

impl eframe::App for Studio {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if !self.startup_script {
            self.startup_script = true;
            // Ecw32.scr next to the program or in %APPDATA%\EasyCraftEL runs at start.
            let places = [
                std::env::current_exe().ok().and_then(|exe| Some(exe.parent()?.join("Ecw32.scr"))),
                std::env::var_os("APPDATA").map(|base| std::path::Path::new(&base).join("EasyCraftEL").join("Ecw32.scr")),
            ];
            if let Some(path) = places.into_iter().flatten().find(|path| path.is_file()) {
                self.run_script(ctx, &path);
            }
        }
        let mut clicked: Option<String> = None;
        let typing = ctx.wants_keyboard_input();
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            // The first Esc drops what is half done; with nothing pending it ends the
            // command, as in EasyEL, and the pointer selects again.
            let pending = self.start.is_some()
                || !self.path_points.is_empty()
                || self.snap_mode.is_some()
                || self.zoom_window.is_some()
                || self.band_start.is_some()
                || self.drag_origin.is_some();
            if !pending && self.tool != Some(Tool::Select) {
                self.select_tool(Tool::Select);
                self.pending_picture = None;
            }
            self.snap_mode = None;
            self.zoom_window = None;
            self.start = None;
            self.path_points.clear();
            if let (Some(index), Some((original, _))) = (self.selected, self.drag_origin.take()) {
                self.marks[index] = original;
                for (index, original) in std::mem::take(&mut self.drag_group) {
                    self.marks[index] = original;
                }
            }
            self.band_start = None;
            self.selected = None;
            self.command.clear();
        }
        if self.selected.is_none() {
            self.also_selected.clear();
        }
        // Ctrl+A: everything on the active sheet.
        if !typing
            && self.text_dialog.is_none()
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::A))
        {
            self.select_tool(Tool::Select);
            let all = (0..self.marks.len())
                .filter(|&index| self.on_active_sheet(&self.marks[index]))
                .collect();
            self.set_selection(all);
        }
        if self.text_dialog.is_none() && self.drag_origin.is_none() {
            if !typing && ctx.input(|input| input.key_pressed(egui::Key::Delete)) {
                self.remove_selection();
            }
            if self.text_placing.is_some() && self.command.trim().is_empty() {
                let (up, down, home, escape) = ctx.input_mut(|input| {
                    (
                        input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
                        input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
                        input.consume_key(egui::Modifiers::NONE, egui::Key::Home),
                        input.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
                    )
                });
                self.text_placing_keys(up, down, home, escape);
            }
            // Tab while drawing wires switches between ledning and stamledning.
            if self.tool == Some(Tool::Wall)
                && self.command.trim().is_empty()
                && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Home))
            {
                self.number_dialog = Some(NumberDialog {
                    kind: NumberKind::WallAngle,
                    fields: vec![("Vinkel (tomt = ingen låsning):", self.wall_angle.map(|a| format!("{a}")).unwrap_or_default())],
                });
            }
            // Tab while drawing walls: which face the points give; rooms: inner or outer face.
            if matches!(self.tool, Some(Tool::Wall | Tool::Room))
                && self.command.trim().is_empty()
                && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Tab))
            {
                if self.tool == Some(Tool::Wall) {
                    self.wall_side = match self.wall_side { -1 => 0, 0 => 1, _ => -1 };
                    self.status = ["Vänster sida", "Mitten", "Höger sida"][(self.wall_side + 1) as usize].into();
                } else {
                    self.room_inner = !self.room_inner;
                    self.status = if self.room_inner { "Innermått" } else { "Yttermått" }.into();
                }
            }
            if self.tool == Some(Tool::ImportedSymbol)
                && self.command.trim().is_empty()
                && self.symbol_file.is_some()
                && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Tab))
            {
                self.next_symbol_variant();
            }
            if self.tool == Some(Tool::ImportedSymbol) && self.command.trim().is_empty() && self.text_placing.is_none() {
                let (up, down) = ctx.input_mut(|input| {
                    (
                        input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
                        input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
                    )
                });
                // Pil upp: 45° motsols, pil ned: 45° medsols.
                if up || down {
                    self.symbol_turn = (self.symbol_turn + if up { 45.0 } else { -45.0 }).rem_euclid(360.0);
                    self.status = format!("Vriden {:.0}°", self.symbol_turn);
                }
            }
            if self.tool == Some(Tool::ImportedSymbol)
                && !self.symbol_name.to_lowercase().starts_with("slukon")
                && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Insert))
            {
                self.symbol_unlocked = !self.symbol_unlocked;
                self.status = if self.symbol_unlocked { "Låsning av" } else { "Låsning på" }.into();
            }
            if self.tool == Some(Tool::ImportedSymbol)
                && self.symbol_name.to_lowercase().starts_with("slukon")
                && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Insert))
            {
                // Insert: the contacts already used.
                self.info = Some(("Använda kontakter".into(), self.contact_report(None)));
            }
            if self.tool == Some(Tool::Terminal)
                && self.command.trim().is_empty()
                && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Tab))
            {
                self.terminal_mode = (self.terminal_mode + 1) % wiring::TERMINAL_MODES.len();
                self.status = wiring::TERMINAL_MODES[self.terminal_mode].into();
            }
            if self.tool == Some(Tool::Wire)
                && self.command.trim().is_empty()
                && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Tab))
            {
                self.line_style = if self.line_style == TRUNK { String::new() } else { TRUNK.into() };
            }
            for (modifiers, key, command) in self.hotkeys.clone() {
                if (!typing || modifiers != egui::Modifiers::NONE)
                    && ctx.input_mut(|input| input.consume_key(modifiers, key))
                {
                    clicked = Some(command);
                }
            }
            if !typing {
                // Typing while the drawing has focus goes to the command line, as in EasyEL.
                let typed: String = ctx.input(|input| {
                    input
                        .events
                        .iter()
                        .filter_map(|event| match event {
                            egui::Event::Text(text) => Some(text.as_str()),
                            _ => None,
                        })
                        .collect()
                });
                if !typed.trim().is_empty() {
                    self.command.push_str(&typed);
                    self.focus_command = true;
                } else if ctx.input(|input| input.key_pressed(egui::Key::Enter)) {
                    clicked = Some(self.last_command.clone());
                }
            }
        }
        let title = format!(
            "EasyCraftEL – {}",
            self.document_path
                .as_deref()
                .map_or_else(|| "Namnlös".into(), |path| path.display().to_string())
        );
        if title != self.window_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.window_title = title;
        }

        let menus = std::mem::take(&mut self.demo_menus);
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            ui.add_enabled_ui(self.drag_origin.is_none(), |ui| {
                egui::menu::bar(ui, |ui| {
                    for menu in &menus {
                        ui.menu_button(&menu.title, |ui| {
                            menu_entries(ui, &menu.entries, &mut clicked);
                            match menu.title.as_str() {
                                title if title.starts_with("Arkiv") => {
                                    ui.separator();
                                    ui.menu_button("Exempelritningar", |ui| {
                                        for &(title, bytes) in demo_drawings::drawings() {
                                            if ui.button(title).clicked() {
                                                self.open_original_example(title, bytes);
                                                ui.close_menu();
                                            }
                                        }
                                        ui.separator();
                                        for (title, installation) in [
                                            ("Enkel installation", true),
                                            ("Enkelt kretsschema", false),
                                        ] {
                                            if ui.button(title).clicked() {
                                                self.open_example(installation);
                                                ui.close_menu();
                                            }
                                        }
                                    });
                                    let has_marks = !self.marks.is_empty();
                                    for (label, request) in [
                                        ("Exportera FCW (EasyEL)…", FileRequest::ExportFcw),
                                        ("Exportera DXF…", FileRequest::ExportDxf),
                                    ] {
                                        if ui
                                            .add_enabled(has_marks, egui::Button::new(label))
                                            .clicked()
                                        {
                                            self.file_request = Some(request);
                                            ui.close_menu();
                                        }
                                    }
                                }
                                "Symboler" => {
                                    ui.separator();
                                    if ui.button("Läs in FCW-symbol…").clicked() {
                                        ui.close_menu();
                                        if let Some(path) = rfd::FileDialog::new()
                                            .add_filter("FCW", &["fcw"])
                                            .pick_file()
                                        {
                                            match std::fs::read(path).and_then(|bytes| {
                                                fcw_import::symbol_variants(&bytes)
                                            }) {
                                                Ok(mut variants) if variants.len() == 1 => {
                                                    self.select_symbol_variant(variants.remove(0))
                                                }
                                                Ok(variants) => self.symbol_variants = variants,
                                                Err(error) => {
                                                    self.status =
                                                        format!("Kunde inte läsa symbol: {error}")
                                                }
                                            }
                                        }
                                    }
                                }
                                _ => {}
                            }
                        });
                    }
                });
            });
        });

        self.demo_menus = menus;
        egui::TopBottomPanel::top("drawing_status")
            .frame(
                egui::Frame::new()
                    .fill(STATUS_CREAM)
                    .inner_margin(egui::Margin::symmetric(6, 3)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let coordinates = self
                        .cursor
                        .map_or_else(String::new, |[x, y]| format!("@T: {x:.5},{:.5}", -y));
                    ui.label(egui::RichText::new(coordinates).color(Color32::BLACK));
                    if !self.status.is_empty() {
                        ui.separator();
                        ui.label(
                            egui::RichText::new(&self.status).color(Color32::from_rgb(60, 60, 60)),
                        );
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let fill = if self.fill_solid { "FS: Solid" } else { "FS: Hollow" };
                        let line = match self.line_style.as_str() {
                            "dash" => "LS: Dash".to_string(),
                            "center" => "LS: Center".to_string(),
                            "" => "LS: Solid".to_string(),
                            other => format!("LS: {other}"),
                        };
                        let mut open_style = false;
                        for field in [fill.to_string(), line, "L: STANDARD".into(), "W: 0.00000".into(), "P:0.000 mm".into()] {
                            // Fill and line style open their dialog, as in EasyEL.
                            let clickable = field.starts_with("FS") || field.starts_with("LS");
                            let label = egui::Label::new(egui::RichText::new(field).color(Color32::BLACK))
                                .sense(if clickable { egui::Sense::click() } else { egui::Sense::hover() });
                            open_style |= ui.add(label).clicked();
                            ui.separator();
                        }
                        let (swatch, swatch_response) =
                            ui.allocate_exact_size(Vec2::new(14.0, 14.0), egui::Sense::click());
                        let swatch_color = self.draw_color.map_or(DRAWING_GREEN, |[r, g, b]| Color32::from_rgb(r, g, b));
                        ui.painter().rect_filled(swatch, 0.0, swatch_color);
                        if open_style || swatch_response.clicked() {
                            self.show_style = true;
                        }
                        ui.separator();
                        ui.label(
                            egui::RichText::new(format!("S: {}", self.active_sheet()))
                                .color(Color32::BLACK),
                        );
                    });
                });
            });

        let prompt = self.prompt_text();
        egui::TopBottomPanel::bottom("command_line").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("Command [{}]:", self.last_command));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_enabled(false, egui::Button::new("Locked"))
                        .on_disabled_hover_text("Låsta lager finns inte i EasyCraftEL ännu");
                    ui.toggle_value(&mut self.attach, "Attach")
                        .on_hover_text("Punktlåsning mot ändpunkter");
                    let mut snap = !self.free_cursor;
                    ui.toggle_value(&mut snap, "Snap")
                        .on_hover_text("Stegavstånd");
                    self.free_cursor = !snap;
                    ui.toggle_value(&mut self.orthogonal, "Ortho")
                        .on_hover_text("Vinkelräta linjer");
                    ui.toggle_value(&mut self.show_grid, "Grid")
                        .on_hover_text("Rutmönster");
                    let id = egui::Id::new("command_entry");
                    let entry = ui.add_enabled(
                        self.drag_origin.is_none(),
                        egui::TextEdit::singleline(&mut self.command)
                            .id(id)
                            .desired_width(ui.available_width())
                            .hint_text(prompt.as_str()),
                    );
                    if std::mem::take(&mut self.focus_command) {
                        entry.request_focus();
                        if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), id) {
                            let end = egui::text::CCursor::new(self.command.chars().count());
                            state
                                .cursor
                                .set_char_range(Some(egui::text::CCursorRange::one(end)));
                            state.store(ui.ctx(), id);
                        }
                    }
                    if entry.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                        let command = std::mem::take(&mut self.command);
                        clicked = Some(if command.trim().is_empty() {
                            self.last_command.clone()
                        } else {
                            command
                        });
                    }
                });
            });
        });

        if !self.hide_tools {
            egui::SidePanel::left("left_toolbar")
                .exact_width(40.0)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.add_enabled_ui(self.drag_origin.is_none(), |ui| {
                        ui.vertical_centered(|ui| {
                            if let Some(toolbar) =
                                self.toolbars.iter().find(|toolbar| toolbar.id == 399)
                            {
                                toolbar_ui(ui, toolbar, &mut self.icons, self.tool, &mut clicked);
                            }
                        });
                    });
                });
            egui::SidePanel::right("right_toolbar")
                .exact_width(40.0)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.add_enabled_ui(self.drag_origin.is_none(), |ui| {
                        ui.vertical_centered(|ui| {
                            if let Some(toolbar) =
                                self.toolbars.iter().find(|toolbar| toolbar.id == 99)
                            {
                                toolbar_ui(ui, toolbar, &mut self.icons, self.tool, &mut clicked);
                            }
                        });
                    });
                });
        }

        self.icon_menu_window(ctx, &mut clicked);
        self.sheet_warning_window(ctx);
        self.easyel_missing_window(ctx);
        self.transform_window(ctx);
        self.sheet_manager_window(ctx);
        self.page_ops_window(ctx);
        self.find_window(ctx);
        self.about_window(ctx);
        self.title_block_window(ctx);
        self.file_hits_window(ctx);
        self.properties_window(ctx);
        self.notes_window(ctx);
        self.settings_window(ctx);
        self.color_window(ctx);
        self.to_sheet_window(ctx);
        self.info_window(ctx);
        self.text_rules_window(ctx);
        self.page_import_window(ctx);
        self.symbol_definitions_window(ctx);
        self.autosave();
        self.frame_window(ctx);
        self.new_wizard_window(ctx);
        self.door_window(ctx);
        self.area_window(ctx);
        self.tube_window(ctx);
        self.cabinet_window(ctx);
        self.terminal_fields_window(ctx);
        self.group_texts_window(ctx);
        self.boxes_window(ctx);
        self.apparatus_window(ctx);
        self.mirror_window(ctx);
        self.normcentral_window(ctx);
        self.list_fill_window(ctx);
        self.count_up_window(ctx);
        self.print_window(ctx);
        self.valve_text_window(ctx);
        self.own_symbol_window(ctx);
        self.logo_window(ctx);
        self.import_window(ctx);
        self.move_to_sheet_window(ctx);
        self.pdf_made_window(ctx);
        self.wire_data_window(ctx);
        self.object_menu_popup(ctx);
        self.channel_window(ctx);
        self.stair_window(ctx);
        self.wire_mark_window(ctx);
        self.number_window(ctx);
        self.dimension_style_window(ctx);
        self.select_by_window(ctx);
        self.layers_window(ctx);
        self.style_window(ctx);
        self.calculator_window(ctx);
        self.script_step_window(ctx);
        self.context_menu_popup(ctx);
        self.count_window(ctx);

        let mut library_selection = None;
        egui::Window::new("Symboler i textform")
            .open(&mut self.show_symbol_library)
            .show(ctx, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.symbol_query)
                        .hint_text("Sök symbol eller kategori"),
                );
                let query = self.symbol_query.trim().to_lowercase();
                let matches: Vec<_> = symbol_library::entries()
                    .filter(|(name, _)| name.to_lowercase().contains(&query))
                    .collect();
                ui.label(format!("{} symbolfiler", matches.len()));
                egui::ScrollArea::vertical().max_height(380.0).show_rows(
                    ui,
                    ui.spacing().interact_size.y,
                    matches.len(),
                    |ui, rows| {
                        for (name, bytes) in &matches[rows] {
                            if ui.button(*name).clicked() {
                                library_selection = Some(*bytes);
                            }
                        }
                    },
                );
            });
        if let Some(bytes) = library_selection {
            self.show_symbol_library = false;
            match fcw_import::symbol_variants(bytes) {
                Ok(mut variants) if variants.len() == 1 => {
                    self.select_symbol_variant(variants.remove(0));
                }
                Ok(variants) => self.symbol_variants = variants,
                Err(error) => self.status = format!("Kunde inte läsa symbol: {error}"),
            }
        }
        if !self.symbol_variants.is_empty() {
            let mut open = true;
            let mut selected = None;
            egui::Window::new("Välj symbolvariant")
                .open(&mut open)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(380.0)
                        .show(ui, |ui| {
                            for (index, variant) in self.symbol_variants.iter().enumerate() {
                                ui.horizontal(|ui| {
                                    let (preview, painter) = ui.allocate_painter(
                                        Vec2::new(54.0, 54.0),
                                        egui::Sense::hover(),
                                    );
                                    painter.rect_filled(preview.rect, 2.0, Color32::BLACK);
                                    let origin = preview.rect.min + Vec2::splat(7.0);
                                    for [start, end] in &variant.segments {
                                        painter.line_segment(
                                            [
                                                origin + Vec2::from(*start),
                                                origin + Vec2::from(*end),
                                            ],
                                            Stroke::new(1.0_f32, DRAWING_GREEN),
                                        );
                                    }
                                    for label in &variant.labels {
                                        paint_symbol_label(
                                            &painter,
                                            origin,
                                            1.0,
                                            label,
                                            DRAWING_GREEN,
                                        );
                                    }
                                    if ui.button(variant.label()).clicked() {
                                        selected = Some(index);
                                    }
                                });
                            }
                        });
                });
            if let Some(index) = selected {
                let variant = self.symbol_variants.remove(index);
                self.symbol_variants.clear();
                self.select_symbol_variant(variant);
            } else if !open {
                self.symbol_variants.clear();
            }
        }

        // Held until the button that closed a popup has been released.
        if self.swallow_click && !ctx.input(|input| input.pointer.any_down() || input.pointer.any_released()) {
            self.swallow_click = false;
        }
        let text_modal = self.swallow_click
            || self.context_menu.is_some()
            || self.text_dialog.is_some()
            || self.sheet_warning.is_some()
            || self.transform_dialog.is_some()
            || self.number_dialog.is_some();
        let used_names = if matches!(self.text_dialog.as_ref().map(|dialog| dialog.frame), Some(TextFrame::SymbolLabel(_) | TextFrame::Label(..))) {
            self.names_in_use()
        } else {
            Vec::new()
        };
        if let Some(dialog) = &mut self.text_dialog {
            let mut apply = false;
            let mut cancel = false;
            let mut copy = false;
            let plain = dialog.frame == TextFrame::Plain && dialog.existing.is_none();
            let multiline = &mut self.text_multiline;
            let (height, angle) = (&mut self.settings.text_height, &mut self.text_angle);
            let (white, min_chars) = (&mut self.ball_white, &mut self.ball_min_chars);
            // A symbol's name: the arrows count, Befintliga lists the names in use.
            let naming = matches!(dialog.frame, TextFrame::SymbolLabel(_) | TextFrame::Label(..));
            let used = used_names;
            let show_used = &mut self.show_used_names;
            let modal = egui::Modal::new(egui::Id::new("drawing_text")).show(ctx, |ui| {
                ui.heading(if naming { "Benämning" } else { "Text" });
                if naming {
                    let (up, down) = ui.input_mut(|input| {
                        (
                            input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
                            input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
                        )
                    });
                    if up || down {
                        dialog.value = texts::increment_first(&dialog.value, if up { 1 } else { -1 });
                    }
                }
                let many = *multiline || dialog.value.contains('\n');
                let edit = if many {
                    ui.add(egui::TextEdit::multiline(&mut dialog.value).desired_rows(4).hint_text("Skriv ritningstext"))
                } else {
                    ui.add(egui::TextEdit::singleline(&mut dialog.value).char_limit(240).hint_text("Skriv ritningstext"))
                };
                edit.request_focus();
                // Enter accepts, whether or not the field still has focus this frame
                // (Ctrl+Enter with several lines).
                let enter = (edit.has_focus() || edit.lost_focus())
                    && ui.input(|input| input.key_pressed(egui::Key::Enter) && (!many || input.modifiers.command));
                if naming {
                    ui.small("Pil upp/ned räknar upp/ned · Enter godkänner");
                    ui.toggle_value(show_used, "Befintliga");
                    if *show_used {
                        // The names that start like what is written.
                        let letters: String = dialog.value.chars().take_while(|c| !c.is_ascii_digit()).collect::<String>().to_uppercase();
                        egui::ScrollArea::vertical().max_height(160.0).show(ui, |ui| {
                            for name in used.iter().filter(|name| name.to_uppercase().starts_with(&letters)) {
                                if ui.selectable_label(false, name).clicked() {
                                    dialog.value.clone_from(name);
                                }
                            }
                        });
                    }
                } else {
                    ui.checkbox(multiline, "Flera rader");
                }
                if dialog.frame == TextFrame::Ball {
                    ui.checkbox(white, "Vit bakgrund");
                    ui.horizontal(|ui| {
                        ui.label("Anpassa för minst");
                        if *min_chars == 0 {
                            *min_chars = BALL_MIN_CHARS;
                        }
                        ui.add(egui::DragValue::new(min_chars).range(1..=20));
                        ui.label("tecken");
                    });
                }
                if dialog.existing.is_none() {
                    ui.collapsing("Egenskaper", |ui| {
                        egui::Grid::new("text_properties").num_columns(2).show(ui, |ui| {
                            ui.label("Texthöjd");
                            ui.add(egui::DragValue::new(height).range(0.1..=10000.0).speed(1.0));
                            ui.end_row();
                            ui.label("Vinkel");
                            ui.add(egui::DragValue::new(angle).range(0.0..=359.9).speed(1.0).suffix("°"));
                            ui.end_row();
                        });
                    });
                }
                ui.horizontal(|ui| {
                    apply = ui
                        .add_enabled(!dialog.value.trim().is_empty(), egui::Button::new("OK"))
                        .clicked()
                        || (enter && !dialog.value.trim().is_empty());
                    if ui.button("Avbryt").clicked() {
                        cancel = true;
                    }
                    if plain {
                        copy = ui.button("Kopiera från befintlig text").clicked();
                    }
                });
            });
            if apply {
                let mut dialog = self.text_dialog.take().unwrap();
                if !self.text_multiline {
                    dialog.value = dialog.value.trim_end_matches('\n').to_string();
                }
                self.commit_text(dialog);
            } else if copy {
                self.text_copy_pick = self.text_dialog.take();
            } else if cancel || modal.should_close() {
                self.text_dialog = None;
                self.text_placing_next = false;
            }
        }

        // Anything chosen in the menus, or a drawing opened, leaves the start page.
        if clicked.is_some() || self.file_request.is_some() || !self.marks.is_empty() {
            self.welcome = false;
        }
        if self.welcome {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(WELCOME_BLUE))
                .show(ctx, |ui| self.welcome_page(ui));
        } else {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(paper()))
                .show(ctx, |ui| self.canvas(ui, text_modal));
        }

        if let Some(command) = clicked {
            self.run_command(ctx, &command);
        }
        if self.drag_origin.is_none() {
            if let Some(request) = self.file_request.take() {
                self.handle_file_request(request);
            }
        }
    }
}

/// EasyEL's key hints in the drawing area's top right corner: a dark key, what it does.
fn key_hints(painter: &egui::Painter, hints: &[(&str, &str)]) {
    let area = painter.clip_rect();
    let font = egui::FontId::proportional(13.0);
    let row = 18.0;
    let size = Vec2::new(150.0, 8.0 + row * hints.len() as f32);
    let rect = egui::Rect::from_min_size(Pos2::new(area.right() - size.x - 30.0, area.top() + 30.0), size);
    painter.rect_filled(rect, 0.0, Color32::WHITE);
    painter.rect_stroke(rect, 0.0, Stroke::new(1.0_f32, Color32::BLACK), egui::StrokeKind::Inside);
    for (index, (key, text)) in hints.iter().enumerate() {
        let middle = rect.top() + 4.0 + row * (index as f32 + 0.5);
        let badge = egui::Rect::from_center_size(Pos2::new(rect.left() + 24.0, middle), Vec2::new(40.0, row - 4.0));
        painter.rect_filled(badge, 4.0, Color32::from_gray(30));
        painter.text(badge.center(), egui::Align2::CENTER_CENTER, *key, egui::FontId::proportional(11.0), Color32::WHITE);
        painter.text(Pos2::new(badge.right() + 6.0, middle), egui::Align2::LEFT_CENTER, *text, font.clone(), Color32::BLACK);
    }
}

/// The start page's background, EasyEL's dark blue.
const WELCOME_BLUE: Color32 = Color32::from_rgb(21, 58, 79);

/// The examples on the start page, in EasyEL's order, with its names for them.
/// Each example's script (`Installation.scr` and the others) turns the crosshair on
/// and shows its menu set: the last column.
const WELCOME_TILES: [(&str, &str, &str); 6] = [
    ("Installationsel", "Installationsel", "#MENYER\\INSTA.MNU"),
    ("Kretsschema", "Kretsschema", "#MENYER\\VERTIK.MNU"),
    ("Larm", "Larm, SR/OR", "#MENYER\\LARM.MNU"),
    ("Enlinjeschema", "Enlinjeschema", "#MENYER\\ENLINJE.MNU"),
    ("Planritning", "Planritning", "#MENYER\\INSTA.MNU"),
    ("Utrymningsplan", "Utrymningsplan", "#MENYER\\UTRYMNING.MNU"),
];

impl Studio {
    /// Prova själv: opens one of the examples, and Avsluta comes back here.
    fn try_example(&mut self, title: &str) {
        if let Some(&(name, bytes)) = demo_drawings::drawings().iter().find(|(name, _)| *name == title) {
            self.open_original_example(name, bytes);
            self.welcome = false;
            self.trying_example = true;
            self.crosshair = true;
            if let Some((.., menu)) = WELCOME_TILES.iter().find(|(tile, ..)| *tile == title) {
                if let Some(source) = symbol_library::find_menu(menu) {
                    self.apply_menu_set(easyel_menu::decode(source));
                }
            }
        }
    }

    /// Avsluta: leaves the example (asking first if it was changed) for the start page.
    fn leave_example(&mut self, ask: bool) {
        let changed = !self.undo.is_empty();
        if changed && ask {
            let leave = rfd::MessageDialog::new()
                .set_title("Avsluta")
                .set_description("Avsluta exemplet? Ändringarna sparas inte.")
                .set_buttons(rfd::MessageButtons::YesNo)
                .show()
                == rfd::MessageDialogResult::Yes;
            if !leave {
                return;
            }
        }
        self.marks.clear();
        self.undo.clear();
        self.redo.clear();
        self.document_path = None;
        self.select_tool(Tool::Select);
        self.trying_example = false;
        self.welcome = true;
        self.status.clear();
    }

    /// Välkommen: the examples to try as pictures, and a new or saved drawing.
    fn welcome_page(&mut self, ui: &mut egui::Ui) {
        if self.welcome_examples.is_empty() {
            for &(name, bytes) in demo_drawings::drawings() {
                // The sheet the example opens on, with its frame: lines only.
                let mut example = Studio::default();
                example.open_original_example(name, bytes);
                let active = example.active_sheet();
                let frame = sheets::label(sheets::split(&active).0, FRAME_SHEET);
                let marks: Vec<Mark> = example
                    .marks
                    .iter()
                    .filter(|mark| example.on_active_sheet(mark) || mark.sheet == frame)
                    .filter(|mark| mark.style != "mask" && mark.style != AREA && mark.tool != Tool::Image)
                    .map(|mark| Mark { fills: Vec::new(), ..mark.clone() })
                    .collect();
                // Fitted to the drawing itself, so the plan fills the picture; an
                // empty template (nothing but its Avsluta button) shows its frame.
                let buttons: Vec<egui::Rect> = example
                    .marks
                    .iter()
                    .filter(|mark| mark.tool == Tool::Link)
                    .map(|mark| egui::Rect::from_two_pos(mark.start.into(), mark.end.into()))
                    .collect();
                let button = |mark: &Mark| {
                    let r = mark_bounds(mark);
                    buttons.iter().any(|b| b.expand(b.size().max_elem() * 0.2).contains_rect(r))
                };
                let bounds_of = |frame_too: bool| {
                    marks
                        .iter()
                        .filter(|mark| frame_too || (mark.sheet != frame && !button(mark)))
                        .map(mark_bounds)
                        .filter(|r| r.is_finite() && r.area() > 0.0)
                        .reduce(egui::Rect::union)
                };
                let bounds = bounds_of(false).or_else(|| bounds_of(true)).map(|r| r.expand(r.size().max_elem() * 0.03));
                self.welcome_examples.push((name, marks, bounds.unwrap_or(egui::Rect::NOTHING)));
            }
        }
        let area = ui.max_rect();
        // As large as the window allows: three rows of examples under the heading,
        // two columns of them and one of Kom igång beside.
        let gap = 16.0;
        let high = ((area.height() - 190.0 - 2.0 * gap) / 3.0).max(118.0);
        let wide = ((area.width() - 120.0 - 2.0 * gap - 60.0) / 3.0).max(200.0);
        let tile = Vec2::new(wide.min(high * 1.6), high.min(wide / 1.6).max(118.0));
        let width = 3.0 * tile.x + 2.0 * gap + 60.0;
        let left = area.center().x - width / 2.0;
        let top = (area.center().y - (100.0 + 3.0 * tile.y + 2.0 * gap) / 2.0).max(area.top() + 16.0);
        let painter = ui.painter().clone();
        painter.text(
            Pos2::new(left, top),
            egui::Align2::LEFT_TOP,
            "Välkommen till EasyCraftEL",
            egui::FontId::proportional(32.0),
            Color32::WHITE,
        );
        let heading = |text: &str, at: Pos2| {
            painter.text(at, egui::Align2::LEFT_BOTTOM, text, egui::FontId::proportional(22.0), Color32::WHITE);
        };
        let first_row = top + 100.0;
        heading("Prova själv", Pos2::new(left, first_row - 4.0));
        let mut chosen = None;
        let available: Vec<_> = WELCOME_TILES
            .iter()
            .filter(|(name, ..)| demo_drawings::drawings().iter().any(|(title, _)| title == name))
            .collect();
        if available.is_empty() {
            painter.text(
                Pos2::new(left, first_row + 8.0),
                egui::Align2::LEFT_TOP,
                "Exempelritningarna hämtas från EasyEL, som inte hittades på datorn.",
                egui::FontId::proportional(16.0),
                Color32::WHITE,
            );
        }
        for (index, (name, label, _)) in available.into_iter().enumerate() {
            let at = Pos2::new(left + (index % 2) as f32 * (tile.x + gap), first_row + (index / 2) as f32 * (tile.y + gap));
            let rect = egui::Rect::from_min_size(at, tile);
            let response = ui.interact(rect, egui::Id::new(("prova-själv", index)), egui::Sense::click());
            let fill = if response.hovered() { Color32::from_rgb(225, 238, 248) } else { Color32::WHITE };
            painter.rect_filled(rect, 0.0, fill);
            painter.rect_stroke(rect, 0.0, Stroke::new(1.0_f32, Color32::from_gray(160)), egui::StrokeKind::Inside);
            let picture = egui::Rect::from_min_max(rect.min + Vec2::splat(6.0), rect.max - Vec2::new(6.0, 26.0));
            if let Some((_, marks, bounds)) = self.welcome_examples.iter().find(|(title, ..)| title == name) {
                if bounds.is_finite() && bounds.width() > 0.0 && bounds.height() > 0.0 {
                    let zoom = (picture.width() / bounds.width()).min(picture.height() / bounds.height());
                    let origin = picture.center() - bounds.center().to_vec2() * zoom;
                    let clipped = painter.with_clip_rect(picture);
                    for mark in marks {
                        paint_colored(&clipped, origin, zoom, mark, Color32::BLACK);
                    }
                }
            }
            painter.text(rect.left_bottom() + Vec2::new(8.0, -5.0), egui::Align2::LEFT_BOTTOM, *label, egui::FontId::proportional(16.0), Color32::BLACK);
            if response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                chosen = Some(*name);
            }
        }
        let right = left + 2.0 * (tile.x + gap) + 60.0;
        heading("Kom igång", Pos2::new(right, first_row - 4.0));
        let mut request = None;
        for (index, (label, note, wanted)) in [
            ("Ny ritning", "Börja på en tom ritning", FileRequest::New),
            ("Öppna ritning…", "FCW, DWG och DXF", FileRequest::Open),
        ]
        .into_iter()
        .enumerate()
        {
            let rect = egui::Rect::from_min_size(Pos2::new(right, first_row + index as f32 * (tile.y + gap)), tile);
            let response = ui.interact(rect, egui::Id::new(("kom-igång", index)), egui::Sense::click());
            let fill = if response.hovered() { Color32::from_rgb(225, 238, 248) } else { Color32::from_rgb(205, 212, 218) };
            painter.rect_filled(rect, 0.0, fill);
            painter.text(rect.center() - Vec2::new(0.0, 10.0), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(20.0), Color32::BLACK);
            painter.text(rect.center() + Vec2::new(0.0, 18.0), egui::Align2::CENTER_CENTER, note, egui::FontId::proportional(13.0), Color32::from_gray(60));
            if response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                request = Some(wanted);
            }
        }
        if let Some(name) = chosen {
            self.try_example(name);
        }
        if let Some(request) = request {
            self.welcome = false;
            self.file_request = Some(request);
        }
    }

    fn canvas(&mut self, ui: &mut egui::Ui, text_modal: bool) {
        let ctx = ui.ctx().clone();
        // New, imported and older saved objects land on the active sheet.
        let active = self.active_sheet();
        for mark in self.marks.iter_mut().filter(|mark| mark.sheet.is_empty()) {
            mark.sheet.clone_from(&active);
            if mark.color.is_none() {
                mark.color = self.draw_color;
            }
            if mark.pen == 0.0 && !matches!(mark.tool, Tool::Text | Tool::Image) {
                mark.pen = self.draw_pen;
            }
            if self.fill_solid && mark.fills.is_empty() {
                mark.fills = solid_fill(mark);
            }
        }
        let sense = if self.tool == Some(Tool::Select) {
            egui::Sense::click_and_drag()
        } else {
            egui::Sense::click()
        };
        let (response, painter) = ui.allocate_painter(ui.available_size(), sense);
        let rect = response.rect;
        self.canvas_size = rect.size();
        if let Some(area) = self.fit_rect.take() {
            let (zoom, offset) = fitted_view(area, rect.size());
            self.view_log_zoom = zoom.ln();
            self.view_offset = offset;
        }
        if self.fit_view && self.drag_origin.is_none() {
            self.fit_view = false;
            let bounds = self.marks.iter().map(mark_bounds).reduce(egui::Rect::union);
            if let Some(bounds) = bounds.filter(|bounds| bounds.is_finite()) {
                let (zoom, offset) = fitted_view(bounds, rect.size());
                self.view_log_zoom = zoom.ln();
                self.view_offset = offset;
            }
        }
        if let Some((area, only)) = self.fit_request.take() {
            if area.is_finite() && area.area() >= 0.0 {
                let size = area.size().max(Vec2::splat(1.0));
                let area = match only {
                    // The other direction as tall/wide as the view allows.
                    Some(true) => egui::Rect::from_center_size(area.center(), Vec2::new(size.x, 1.0)),
                    Some(false) => egui::Rect::from_center_size(area.center(), Vec2::new(1.0, size.y)),
                    None => area,
                };
                let (zoom, offset) = fitted_view(area, rect.size());
                self.view_log_zoom = zoom.ln();
                self.view_offset = offset;
            }
        }
        if !text_modal && self.drag_origin.is_none() {
            if let Some(pointer) = response.hover_pos() {
                ctx.input(|input| {
                    if input.pointer.button_down(egui::PointerButton::Middle) {
                        self.view_offset += input.pointer.delta();
                    } else if input.raw_scroll_delta.y != 0.0 {
                        let previous = self.view_log_zoom.exp();
                        self.view_log_zoom = (self.view_log_zoom
                            + input.raw_scroll_delta.y * 0.002)
                            .clamp(-87.0, 4.0);
                        let cursor = pointer - rect.min;
                        self.view_offset = cursor
                            - (cursor - self.view_offset) * (self.view_log_zoom.exp() / previous);
                    }
                });
            }
        }
        let zoom = self.view_log_zoom.exp();
        let origin = rect.min + self.view_offset;
        let grid = self.snap_step.unwrap_or(20.0);
        self.cursor = response.hover_pos().map(|pointer| {
            let position = (pointer - origin) / zoom;
            [position.x, position.y]
        });
        if self.show_grid {
            let mut step = grid * zoom;
            while step < 10.0 {
                step *= 2.0;
            }
            let dot = Color32::from_gray(110);
            let start = rect.min
                + Vec2::new(
                    self.view_offset.x.rem_euclid(step),
                    self.view_offset.y.rem_euclid(step),
                );
            for column in 0..=(rect.width() / step) as usize {
                for row in 0..=(rect.height() / step) as usize {
                    let at = start + Vec2::new(column as f32, row as f32) * step;
                    painter.rect_filled(egui::Rect::from_min_size(at, Vec2::splat(1.0)), 0.0, dot);
                }
            }
        }
        if self.crosshair {
            if let Some(position) = response.hover_pos() {
                let stroke = Stroke::new(1.0_f32, if white_paper() { Color32::BLACK } else { Color32::from_gray(160) });
                painter.vline(position.x, rect.y_range(), stroke);
                painter.hline(rect.x_range(), position.y, stroke);
            }
        }
        let active = self.active_sheet();
        let (floor, _) = sheets::split(&active);
        // The floor's frame, then its other sheets dimmed, then the active sheet on top.
        let frame = sheets::label(floor, FRAME_SHEET);
        // VAGGSKUGGA: walls as grey bands about 150 mm thick under everything else.
        let outlines = wall_outlines(&self.marks);
        if self.wall_shading {
            for mark in self.marks.iter().filter(|mark| mark.tool == Tool::Wall && sheets::split(&mark.sheet).0 == floor) {
                let thickness = if mark.wall > 0.0 { mark.wall } else { 150.0 };
                let band = Stroke::new((thickness * zoom).max(2.0), Color32::from_gray(110));
                let ends = [origin + Vec2::from(mark.start) * zoom, origin + Vec2::from(mark.end) * zoom];
                painter.line_segment(ends, band);
                // Square ends fill the corners where walls meet.
                for end in ends {
                    painter.rect_filled(egui::Rect::from_center_size(end, Vec2::splat(band.width)), 0.0, band.color);
                }
            }
        }
        let covered = self.covered_head_texts();
        for mark in self.marks.iter().filter(|mark| mark.sheet == frame && !self.hide_frame) {
            if mark.tool == Tool::Text && covered.contains(&mark.start) {
                continue;
            }
            paint(&painter, origin, zoom, mark);
        }
        // LARMOR: Visa endast symboler leaves the wires out.
        let shown = |mark: &&Mark| !(self.symbols_only && matches!(mark.tool, Tool::Wire | Tool::Junction));
        let wall_lines = |index: usize, color: Color32| -> bool {
            let Some(lines) = outlines.get(&index) else { return false };
            let pen = (self.marks[index].pen * zoom).max(1.0);
            for [p, q] in lines {
                painter.line_segment([origin + p.to_vec2() * zoom, origin + q.to_vec2() * zoom], Stroke::new(pen, color));
            }
            true
        };
        let ink = if white_paper() { Color32::BLACK } else { Color32::WHITE };
        for (index, mark) in self.marks.iter().enumerate().filter(|(_, mark)| shown(mark)).filter(|(_, mark)| {
            !self.on_active_sheet(mark)
                && mark.sheet != frame
                && sheets::split(&mark.sheet).0 == floor
                && !self.hidden_sheets.contains(&mark.sheet)
                && !mark.style.starts_with(SHEET_HEAD)
        }) {
            if self.symbols_only && count_name(mark).is_some() {
                paint_colored(&painter, origin, zoom, &enlarged_symbol(mark, SYMBOLS_ONLY_SCALE), dimmed());
            } else if !wall_lines(index, dimmed()) {
                paint_colored(&painter, origin, zoom, mark, dimmed());
            }
        }
        for (index, mark) in self.marks.iter().enumerate().filter(|(_, mark)| shown(mark) && self.on_active_sheet(mark)) {
            let color = shown_color(mark.color, ink);
            if self.symbols_only && count_name(mark).is_some() {
                paint(&painter, origin, zoom, &enlarged_symbol(mark, SYMBOLS_ONLY_SCALE));
            } else if !wall_lines(index, color) {
                paint(&painter, origin, zoom, mark);
            }
        }
        if let Some(fill) = &self.list_fill {
            // Fyll i text: the row being filled in, in yellow.
            if let Some((xs, ys)) = self.marks.get(fill.index).and_then(Self::list_grid) {
                let at = Pos2::from(self.marks[fill.index].start).to_vec2();
                let row = egui::Rect::from_min_max(
                    origin + (at + Vec2::new(xs[0], ys[fill.row])) * zoom,
                    origin + (at + Vec2::new(xs[xs.len() - 1], ys[fill.row + 1])) * zoom,
                );
                painter.rect_filled(row, 0.0, Color32::from_rgba_unmultiplied(255, 255, 0, 90));
            }
        }
        if let Some(form) = &self.cabinet_dialog {
            // Skåplayout: the cabinet in grey while the dialog is up.
            let grey = Stroke::new(1.0_f32, Color32::GRAY);
            for [p, q] in form.cabinet.lines() {
                painter.line_segment([origin + p.to_vec2() * zoom, origin + q.to_vec2() * zoom], grey);
            }
        }
        if self.design_mode {
            for mark in self.marks.iter().filter(|mark| self.on_active_sheet(mark)) {
                if let (Some(name), Some(bounds)) = (count_name(mark), geometry::shapes(mark).bounds()) {
                    painter.text(
                        origin + bounds.left_top().to_vec2() * zoom,
                        egui::Align2::LEFT_BOTTOM,
                        name,
                        egui::FontId::monospace(11.0),
                        Color32::from_rgb(255, 200, 0),
                    );
                }
            }
        }
        // EasyEL names the sheet over the frame's top left corner, with the sheets shown
        // under it in brackets: "01 Stomme (01 Inredning)".
        let caption_floor = sheets::split(&active).0;
        let caption_frame = sheets::label(caption_floor, FRAME_SHEET);
        let under: std::collections::BTreeSet<&str> = self
            .marks
            .iter()
            .map(|mark| mark.sheet.as_str())
            .filter(|sheet| {
                !sheet.is_empty()
                    && *sheet != active
                    && *sheet != caption_frame
                    && sheets::split(sheet).0 == caption_floor
                    && !self.hidden_sheets.contains(*sheet)
            })
            .collect();
        let caption = if under.is_empty() {
            active.clone()
        } else {
            format!("{active} ({})", under.into_iter().collect::<Vec<_>>().join(", "))
        };
        let frame_corner = self
            .marks
            .iter()
            .filter(|mark| mark.sheet == caption_frame && !self.hide_frame)
            .map(mark_bounds)
            .filter(|bounds| bounds.is_finite())
            .reduce(egui::Rect::union)
            .map(|bounds| origin + bounds.min.to_vec2() * zoom - Vec2::new(0.0, 3.0));
        let corner = frame_corner
            .map(|corner| {
                // Kept in view (never a panic on a tiny window: max before min).
                let low = rect.min + Vec2::new(12.0, 30.0);
                corner.min(rect.max - Vec2::new(200.0, 10.0)).max(low)
            })
            .unwrap_or(rect.min + Vec2::new(12.0, 30.0));
        painter.text(corner, egui::Align2::LEFT_BOTTOM, caption, egui::FontId::proportional(18.0), Color32::from_rgb(40, 70, 255));
        // EasyEL's row of pages over the frame: filled ones are in use.
        let used = self.used_pages();
        if used.len() > 1 {
            let current = sheets::split(&active).0;
            let last = used.last().copied().unwrap_or(1).max(current);
            for page in 1..=last.min(200) {
                let cell = egui::Rect::from_min_size(
                    rect.min + Vec2::new(12.0 + (page - 1) as f32 * 9.0, 36.0),
                    Vec2::new(7.0, 10.0),
                );
                let ink = if page == current { Color32::from_rgb(255, 200, 0) } else { Color32::from_rgb(70, 110, 255) };
                if used.contains(&page) {
                    painter.rect_filled(cell, 0.0, ink);
                } else {
                    painter.rect_stroke(cell, 0.0, Stroke::new(1.0_f32, ink), egui::StrokeKind::Inside);
                }
            }
        }
        if text_modal {
            return;
        }
        if let Some(corner) = self.zoom_window {
            if let Some(pointer) = response.hover_pos() {
                let point = (pointer - origin) / zoom;
                if let Some(corner) = corner {
                    painter.rect_stroke(
                        egui::Rect::from_two_pos(origin + Vec2::from(corner) * zoom, pointer),
                        0.0,
                        Stroke::new(1.0_f32, pointer_ink()),
                        egui::StrokeKind::Middle,
                    );
                }
                if response.clicked() {
                    match corner {
                        None => self.zoom_window = Some(Some([point.x, point.y])),
                        Some(corner) => {
                            let window =
                                egui::Rect::from_two_pos(Pos2::from(corner), Pos2::ZERO + point);
                            if window.area() > 0.0 {
                                self.remember_view();
                                let (fit, offset) = fitted_view(window, rect.size());
                                self.view_log_zoom = fit.ln();
                                self.view_offset = offset;
                            }
                            self.zoom_window = None;
                        }
                    }
                }
            }
            return;
        }
        if let Some(pick) = self.view_pick {
            if let Some(pointer) = response.hover_pos() {
                let world = Pos2::ZERO + (pointer - origin) / zoom;
                if let ViewPick::Pan(Some(from)) = pick {
                    painter.line_segment(
                        [origin + Vec2::from(from) * zoom, pointer],
                        Stroke::new(1.0_f32, pointer_ink()),
                    );
                }
                if response.clicked() {
                    self.view_pick = None;
                    self.finish_view_pick(pick, world, rect.size(), zoom);
                } else if response.secondary_clicked() {
                    self.view_pick = None;
                    self.status = "Avbrutet".into();
                }
            }
            return;
        }
        if self.carry.is_some() {
            self.carry_interaction(&ctx, &response, &painter, origin, zoom, grid);
            return;
        }
        if self.turn.is_some() {
            self.turn_interaction(&ctx, &response, &painter, origin, zoom, grid);
            return;
        }
        if self.logo_pick.is_some() {
            if response.secondary_clicked() || ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
                self.logo_pick = None;
                self.status = "Avbrutet".into();
            } else if let (true, Some(pointer)) = (response.clicked(), response.interact_pointer_pos()) {
                self.logo_click(Pos2::ZERO + (pointer - origin) / zoom);
            }
            return;
        }
        if self.own_symbol_handle.is_some() {
            if response.secondary_clicked() || ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
                self.own_symbol_handle = None;
                self.status = "Avbrutet".into();
            } else if let (true, Some(pointer)) = (response.clicked(), response.interact_pointer_pos()) {
                let mut handle = Pos2::ZERO + (pointer - origin) / zoom;
                if !self.free_cursor && grid > 0.0 {
                    handle = Pos2::new((handle.x / grid).round() * grid, (handle.y / grid).round() * grid);
                }
                let form = self.own_symbol_handle.take().unwrap();
                self.status = match self.save_own_symbol(&form, handle) {
                    Ok(path) => format!("Symbolen {} finns nu i menyn Egna ({})", form.name.trim(), path.display()),
                    Err(error) => error,
                };
            }
            return;
        }
        if self.tool == Some(Tool::Select) && self.mirror_pick.is_none() && self.move_pick.is_none() {
            self.select_interaction(&ctx, &response, &painter, origin, zoom, grid);
            return;
        }
        // A point typed on the command line is a click there.
        let typed = self.typed_point.take();
        let mut response = response;
        if typed.is_some() {
            response.flags.insert(egui::response::Flags::FAKE_PRIMARY_CLICKED);
        }
        let pointer = typed.map(|point| origin + Vec2::from(point) * zoom).or(response.hover_pos());
        let (Some(tool), Some(pointer)) = (self.tool, pointer) else {
            return;
        };
        let position = (pointer - origin) / zoom;
        if tool == Tool::Erase {
            if response.clicked() {
                let relative = Pos2::ZERO + position;
                if let Some(index) = self.marks.iter().rposition(|mark| {
                    self.on_active_sheet(mark) && hit_distance(mark, relative) <= 8.0 / zoom
                }) {
                    self.checkpoint();
                    self.marks.remove(index);
                    self.set_selection(Vec::new());
                }
            }
            return;
        }
        let mut point = if let Some(point) = typed {
            point
        } else if self.free_cursor {
            [position.x, position.y]
        } else {
            grid_point(Pos2::ZERO + position, grid, Pos2::from(self.grid_origin), self.grid_angle).into()
        };
        if response.clicked() {
            self.last_point = Some(point);
        }
        if typed.is_none() && (self.attach || tool == Tool::Measure) {
            if let Some(end) = self.nearest_endpoint(Pos2::ZERO + position, 10.0 / zoom) {
                point = [end.x, end.y];
                painter.rect_stroke(
                    egui::Rect::from_center_size(origin + end.to_vec2() * zoom, Vec2::splat(9.0)),
                    0.0,
                    Stroke::new(1.0_f32, pointer_ink()),
                    egui::StrokeKind::Middle,
                );
            }
        }
        if tool == Tool::Measure {
            if let Some(start) = self.start {
                painter.line_segment(
                    [
                        origin + Vec2::from(start) * zoom,
                        origin + Vec2::from(point) * zoom,
                    ],
                    Stroke::new(1.0_f32, pointer_ink()),
                );
            }
            if response.clicked() {
                if let Some(start) = self.start.take() {
                    let [dx, dy] = [point[0] - start[0], start[1] - point[1]];
                    // BEARING: counter-clockwise from three o'clock.
                    let bearing = dy.atan2(dx).to_degrees().rem_euclid(360.0);
                    self.status = format!(
                        "Avstånd: {:.3} · ΔX {:.3} · ΔY {:.3} · Vinkel {:.2}°",
                        dx.hypot(dy),
                        dx,
                        dy,
                        bearing
                    );
                } else {
                    self.start = Some(point);
                }
            }
            return;
        }
        let mut locked = false;
        if let Some(mode) = self.snap_mode {
            let found = geometry::object_snap(
                self.marks.iter().filter(|mark| self.on_active_sheet(mark)),
                mode,
                Pos2::ZERO + position,
                15.0 / zoom,
            );
            if let Some(found) = found {
                point = [found.x, found.y];
                locked = true;
                painter.circle_stroke(
                    origin + found.to_vec2() * zoom,
                    6.0,
                    Stroke::new(1.5_f32, pointer_ink()),
                );
            }
            if response.clicked() && !self.snap_keep {
                self.snap_mode = None;
            }
        }
        if let Some((modifier, picks, value)) = self.point_modifier.clone() {
            let anchor = if tool == Tool::Path {
                self.path_points.last().copied()
            } else {
                self.start
            }
            .map(Pos2::from);
            let mut segments = Vec::new();
            let mut circles = Vec::new();
            for mark in self.marks.iter().filter(|mark| self.on_active_sheet(mark)) {
                let shapes = geometry::shapes(mark);
                segments.extend(shapes.segments);
                circles.extend(shapes.circles.into_iter().filter(|(_, radius)| *radius > 0.0));
            }
            let geometry = PointGeometry { segments: &segments, circles: &circles, radius: 15.0 / zoom, grid };
            match modified_point(modifier, &picks, value, anchor, Pos2::from(point), &geometry) {
                Err(prompt) => {
                    self.status = prompt.into();
                    let at = origin + Vec2::from(point) * zoom;
                    painter.circle_stroke(at, 4.0, Stroke::new(1.5_f32, pointer_ink()));
                    for picked in &picks {
                        painter.circle_filled(origin + Vec2::from(*picked) * zoom, 3.0, pointer_ink());
                    }
                    if response.clicked() {
                        if let Some((_, picks, _)) = &mut self.point_modifier {
                            picks.push(point);
                        }
                    }
                    if response.secondary_clicked() {
                        self.point_modifier = None;
                        self.status = "Punktlåsning avbruten".into();
                    }
                    return;
                }
                Ok(found) => {
                    point = [found.x, found.y];
                    locked = true;
                    painter.circle_stroke(
                        origin + found.to_vec2() * zoom,
                        6.0,
                        Stroke::new(1.5_f32, pointer_ink()),
                    );
                    if response.clicked() {
                        self.point_modifier = None;
                    }
                }
            }
        }
        if !locked
            && typed.is_none()
            && (tool.is_two_point() || tool == Tool::Path)
            && (self.orthogonal || ctx.input(|input| input.modifiers.shift))
        {
            let anchor = if tool == Tool::Path {
                self.path_points.last().copied()
            } else {
                self.start
            };
            if let Some(start) = anchor.filter(|_| tool != Tool::Circle) {
                if (point[0] - start[0]).abs() >= (point[1] - start[1]).abs() {
                    point[1] = start[1];
                } else {
                    point[0] = start[0];
                }
            }
        }
        if tool == Tool::Stairs && self.stairs.first_and_last {
            // Första och sista trappsteget: the first step's two ends, then the last step.
            if response.clicked() && self.path_points.last() != Some(&point) {
                self.path_points.push(point);
            }
            let mut points: Vec<Pos2> = self.path_points.iter().map(|&p| Pos2::from(p)).collect();
            if points.len() == 3 {
                let lines = stair_lines(&self.stairs, &points);
                let anchor = points[0];
                let mut path = Mark::new(Tool::Path, anchor.into(), anchor.into());
                path.segments = lines.iter().map(|[p, q]| [(*p - anchor).into(), (*q - anchor).into()]).collect();
                self.checkpoint();
                self.marks.push(path);
                self.path_points.clear();
                return;
            }
            points.push(Pos2::from(point));
            let to_screen = |p: Pos2| origin + p.to_vec2() * zoom;
            let lines = if points.len() == 3 { stair_lines(&self.stairs, &points) } else { vec![[points[0], points[points.len() - 1]]] };
            for [p, q] in lines {
                painter.line_segment([to_screen(p), to_screen(q)], Stroke::new(1.0_f32, pointer_ink()));
            }
            return;
        }
        if matches!(tool, Tool::Room | Tool::Stairs) {
            match self.start {
                Some(start) if start != point => {
                    let (a, b) = (Pos2::from(start), Pos2::from(point));
                    self.wall_cursor = point;
                    let made: Vec<Mark> = if tool == Tool::Room {
                        self.room_walls(a, b)
                    } else {
                        let mut path = Mark::new(Tool::Path, start, start);
                        path.segments = stair_lines(&self.stairs, &[a, b]).iter().map(|[p, q]| [(*p - a).into(), (*q - a).into()]).collect();
                        vec![path]
                    };
                    if response.clicked() {
                        self.checkpoint();
                        self.marks.extend(made);
                        self.start = None;
                    } else {
                        for mark in &made {
                            paint(&painter, origin, zoom, mark);
                        }
                    }
                }
                Some(_) => {}
                None if response.clicked() => self.start = Some(point),
                None => {}
            }
            return;
        }
        if tool == Tool::Corner {
            // Fixa hörn: a box round the corner; the walls crossing it are joined.
            let Some(&first) = self.path_points.first() else {
                if response.clicked() {
                    self.path_points.push(point);
                }
                return;
            };
            let window = egui::Rect::from_two_pos(first.into(), point.into());
            painter.rect_stroke(
                egui::Rect::from_two_pos(origin + window.min.to_vec2() * zoom, origin + window.max.to_vec2() * zoom),
                0.0,
                Stroke::new(1.0_f32, pointer_ink()),
                egui::StrokeKind::Middle,
            );
            if !response.clicked() {
                return;
            }
            self.path_points.clear();
            let crossing: Vec<usize> = (0..self.marks.len())
                .filter(|&index| {
                    let mark = &self.marks[index];
                    matches!(mark.tool, Tool::Wall | Tool::Wire)
                        && self.on_active_sheet(mark)
                        && geometry::segment_meets_rect([mark.start.into(), mark.end.into()], window)
                })
                .collect();
            let [first, second] = crossing[..] else {
                self.status = format!("Rutan ska korsa två väggar (den korsar {})", crossing.len());
                return;
            };
            let line = |mark: &Mark| [Pos2::from(mark.start), Pos2::from(mark.end)];
            match geometry::corner(line(&self.marks[first]), line(&self.marks[second])) {
                Some(([a1, b1], [a2, b2])) => {
                    self.checkpoint();
                    (self.marks[first].start, self.marks[first].end) = (a1.into(), b1.into());
                    (self.marks[second].start, self.marks[second].end) = (a2.into(), b2.into());
                    self.status = "Hörnet fixat".into();
                }
                None => self.status = "Väggarna är parallella".into(),
            }
            return;
        }
        if tool == Tool::MaskBox {
            match self.start {
                Some(start) if start != point => {
                    let rect = egui::Rect::from_two_pos(start.into(), point.into());
                    let mut mask = Mark::new(Tool::Path, rect.left_top().into(), rect.left_top().into());
                    mask.fills = vec![vec![[0.0, 0.0], [rect.width(), 0.0], [rect.width(), rect.height()], [0.0, rect.height()]]];
                    mask.style = "mask".into();
                    if response.clicked() {
                        self.checkpoint();
                        self.marks.push(mask);
                        self.start = None;
                    } else {
                        painter.rect_stroke(
                            egui::Rect::from_two_pos(origin + rect.min.to_vec2() * zoom, origin + rect.max.to_vec2() * zoom),
                            0.0,
                            Stroke::new(1.0_f32, pointer_ink()),
                            egui::StrokeKind::Middle,
                        );
                    }
                }
                Some(_) => {}
                None if response.clicked() => self.start = Some(point),
                None => {}
            }
            return;
        }
        if tool == Tool::ScaleImage {
            if response.clicked() && self.path_points.last() != Some(&point) {
                self.path_points.push(point);
            }
            if let Some(&first) = self.path_points.first() {
                painter.line_segment(
                    [origin + Vec2::from(first) * zoom, origin + Vec2::from(point) * zoom],
                    Stroke::new(1.0_f32, pointer_ink()),
                );
            }
            if self.path_points.len() == 2 {
                let (a, b) = (self.path_points[0], self.path_points[1]);
                self.path_points.clear();
                let picture = self.selection().into_iter().find(|&index| self.marks[index].tool == Tool::Image).or_else(|| {
                    self.marks.iter().rposition(|mark| mark.tool == Tool::Image && self.on_active_sheet(mark))
                });
                let Some(index) = picture else {
                    self.status = "Ingen bild att skala".into();
                    return;
                };
                let picked = Pos2::from(a).distance(Pos2::from(b));
                self.number_dialog = Some(NumberDialog {
                    kind: NumberKind::ScaleImage(index, a, picked),
                    fields: vec![("Verkligt avstånd (mm):", format!("{}", picked.round()))],
                });
                self.select_tool(Tool::Select);
            }
            return;
        }
        if self.move_pick.is_some() {
            if response.secondary_clicked() {
                self.move_picked_to_sheet();
            } else if response.clicked() {
                let pick = Pos2::from(point);
                let hit = self.marks.iter().rposition(|mark| self.on_active_floor(mark) && hit_distance(mark, pick) <= 8.0 / zoom);
                match hit {
                    Some(index) => self.pick_for_sheet(index, ctx.input(|input| input.modifiers.ctrl)),
                    None => self.status = "Inget objekt där".into(),
                }
            }
            return;
        }
        if let Some(rows) = self.mirror_pick.clone() {
            if response.secondary_clicked() {
                self.mirror_pick = None;
                self.status = "Klart".into();
            } else if response.clicked() {
                let pick = Pos2::from(point);
                let symbol = self.marks.iter().rposition(|mark| {
                    mark.tool == Tool::ImportedSymbol && self.on_active_sheet(mark) && hit_distance(mark, pick) <= 8.0 / zoom
                });
                match symbol {
                    Some(index) => {
                        self.checkpoint();
                        self.status = if self.replace_mirror(index, &rows) {
                            "Kontaktorspegeln ersatt · välj nästa eller höger musknapp".into()
                        } else {
                            "Symbolen har ingen kontaktorspegel".into()
                        };
                    }
                    None => self.status = "Ingen symbol där".into(),
                }
            }
            return;
        }
        if tool == Tool::TrunkToggle {
            if !response.clicked() {
                return;
            }
            let pick = Pos2::from(point);
            let wire = self.marks.iter().enumerate().rev().find(|(_, mark)| {
                mark.tool == Tool::Wire && self.on_active_sheet(mark) && hit_distance(mark, pick) <= 8.0 / zoom
            });
            match wire.map(|(index, _)| index) {
                Some(index) => {
                    self.checkpoint();
                    let mark = &mut self.marks[index];
                    if mark.style == TRUNK {
                        mark.style.clear();
                        self.status = "Ändrad till ledning".into();
                    } else {
                        mark.style = TRUNK.into();
                        self.status = "Ändrad till stamledning".into();
                    }
                }
                None => self.status = "Ingen ledning där".into(),
            }
            return;
        }
        if tool == Tool::Text && self.text_copy_pick.is_some() {
            if response.clicked() {
                let pick = Pos2::from(point);
                let found = self.marks.iter().rev().find(|mark| {
                    mark.tool == Tool::Text && self.on_active_sheet(mark) && hit_distance(mark, pick) <= 8.0 / zoom
                });
                match found {
                    Some(text) => {
                        // Kopiera från befintlig text: its height and rotation.
                        self.settings.text_height = (text.end[1] - text.start[1]).abs();
                        self.text_angle = text.angle;
                        self.text_dialog = self.text_copy_pick.take();
                    }
                    None => self.status = "Ingen text där".into(),
                }
            }
            return;
        }
        if tool == Tool::Text && self.text_placing.is_some() {
            let (shift, ctrl) = ctx.input(|input| (input.modifiers.shift, input.modifiers.command));
            let placing = self.text_placing.as_mut().unwrap();
            placing.follow(point, shift, ctrl);
            if response.clicked() {
                let mark = self.text_placing.take().unwrap().mark;
                self.text_angle = mark.angle;
                self.settings.text_height = (mark.end[1] - mark.start[1]).abs();
                self.checkpoint();
                self.marks.push(mark);
            } else if response.secondary_clicked() {
                self.text_placing = None;
            } else {
                paint(&painter, origin, zoom, &placing.mark);
            }
            return;
        }
        if tool == Tool::WireMark {
            self.wire_mark_tool(&painter, origin, zoom, &response, point);
            return;
        }
        if matches!(tool, Tool::TextBall | Tool::MarkSymbol) {
            if !response.clicked() {
                return;
            }
            let pick = Pos2::from(point);
            let (anchor, frame) = if tool == Tool::TextBall {
                (point, TextFrame::Ball)
            } else {
                let symbol = self.marks.iter().enumerate().rev().find(|(_, mark)| {
                    count_name(mark).is_some() && self.on_active_sheet(mark) && hit_distance(mark, pick) <= 8.0 / zoom
                });
                let Some((index, mark)) = symbol else {
                    self.status = "Ingen symbol där".into();
                    return;
                };
                let bounds = geometry::shapes(mark).bounds().unwrap_or(egui::Rect::from_center_size(Pos2::from(mark.start), Vec2::splat(18.0)));
                ([bounds.max.x + 4.0, bounds.center().y + 5.0], TextFrame::SymbolLabel(index))
            };
            self.text_dialog = Some(TextDialog { anchor, existing: None, value: String::new(), frame });
            return;
        }
        if tool == Tool::Legend {
            let legend = self.legend_marks(Pos2::from(point));
            if legend.len() <= 1 {
                if response.clicked() {
                    self.status = "Inga symboler på våningen att förklara".into();
                }
                return;
            }
            if response.clicked() {
                self.checkpoint();
                self.marks.extend(legend);
                self.select_tool(Tool::Select);
            } else {
                for mark in &legend {
                    paint(&painter, origin, zoom, mark);
                }
            }
            return;
        }
        if tool == Tool::PlacePicture {
            let Some((bmp, [width, height])) = self.pending_picture.clone() else {
                return;
            };
            match self.start {
                Some(start) => {
                    let wide = (point[0] - start[0]).abs().max(1.0);
                    let end = [start[0] + wide, start[1] + wide * height as f32 / width as f32];
                    let mut picture = Mark::new(Tool::Image, start, end);
                    picture.bitmap = bmp;
                    if response.clicked() {
                        if let Some(name) = self.picture_sheet.take() {
                            // Importera skannad bild: on the floor's own Skannad sheet.
                            picture.sheet = sheets::label(sheets::split(&self.active_sheet()).0, &name);
                        }
                        self.checkpoint();
                        self.marks.push(picture);
                        self.pending_picture = None;
                        self.start = None;
                        self.select_tool(Tool::Select);
                    } else {
                        paint(&painter, origin, zoom, &picture);
                    }
                }
                None if response.clicked() => self.start = Some(point),
                None => {}
            }
            return;
        }
        if tool == Tool::RevisionArrow {
            let letter = char::from(b'A' + self.revision).to_string();
            let tip = Pos2::from(point);
            let mut arrow = Mark::new(Tool::Path, point, point);
            arrow.segments = geometry::revision_arrow(tip, 24.0)
                .iter()
                .map(|[p, q]| [(*p - tip).into(), (*q - tip).into()])
                .collect();
            arrow.labels = vec![SymbolLabel { start: [-3.6, 20.0], end: [3.6, 8.0], text: letter }];
            arrow.text = REVISION_TAG.into();
            if response.clicked() {
                self.checkpoint();
                self.marks.push(arrow);
            } else {
                paint(&painter, origin, zoom, &arrow);
            }
            return;
        }
        if tool == Tool::RevisionCloud {
            match self.start {
                Some(start) => {
                    let (a, b) = (Pos2::from(start), Pos2::from(point));
                    let mut cloud = Mark::new(Tool::Path, start, start);
                    cloud.segments = geometry::revision_cloud(a, b, 30.0)
                        .iter()
                        .map(|[p, q]| [(*p - a).into(), (*q - a).into()])
                        .collect();
                    cloud.text = REVISION_TAG.into();
                    if response.clicked() && a.distance(b) > 1.0 {
                        self.checkpoint();
                        self.marks.push(cloud);
                        self.start = None;
                    } else {
                        paint(&painter, origin, zoom, &cloud);
                    }
                }
                None if response.clicked() => self.start = Some(point),
                None => {}
            }
            return;
        }
        if tool == Tool::ErasePart {
            if response.clicked() {
                let active = self.active_sheet();
                let editable = |mark: &Mark| mark.sheet.is_empty() || mark.sheet == active;
                let mut after = self.marks.clone();
                if geometry::erase_part(&mut after, &editable, Pos2::from(point), 8.0 / zoom) {
                    self.checkpoint();
                    self.marks = after;
                    self.set_selection(Vec::new());
                } else {
                    self.status = "Ingen symbollinje där".into();
                }
            }
            return;
        }
        if tool == Tool::Channel {
            let [width, distance] = self.channel_size;
            let width = if width > 0.0 { width } else { 60.0 };
            let mut here = Pos2::from(point);
            if ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Insert)) {
                self.channel_unlocked = !self.channel_unlocked;
                self.status = if self.channel_unlocked { "Låsning mot vägg av" } else { "Låsning mot vägg på" }.into();
            }
            let joined = if self.channel_unlocked { None } else { self.channel_join(here, width) };
            if let Some(end) = joined {
                here = end;
            } else if !self.channel_unlocked {
                // Channels keep the chosen distance from a wall's face nearby.
                let wall = self
                    .marks
                    .iter()
                    .filter(|mark| mark.tool == Tool::Wall && self.on_active_floor(mark))
                    .map(|mark| (hit_distance(mark, here) - mark.wall / 2.0, mark))
                    .filter(|(gap, _)| *gap <= distance + width)
                    .min_by(|x, y| x.0.total_cmp(&y.0));
                if let Some((_, wall)) = wall {
                    let line = [Pos2::from(wall.start), Pos2::from(wall.end)];
                    here = geometry::off_wall(here, line, wall.wall / 2.0 + distance + width / 2.0);
                }
            }
            if response.clicked() && self.path_points.last() != Some(&here.into()) {
                self.path_points.push(here.into());
            }
            let mut centre: Vec<Pos2> = self.path_points.iter().map(|p| Pos2::from(*p)).collect();
            if response.secondary_clicked() {
                self.path_points.clear();
                if let Some(mark) = channel_mark_of(&centre, width, self.channel_kind) {
                    self.checkpoint();
                    self.marks.push(mark);
                }
                return;
            }
            centre.push(here);
            if let Some(mark) = channel_mark_of(&centre, width, self.channel_kind) {
                paint(&painter, origin, zoom, &mark);
            }
            return;
        }
        if tool == Tool::AreaMark {
            if response.clicked() && self.path_points.last() != Some(&point) {
                self.path_points.push(point);
            }
            let mut outline = self.path_points.clone();
            if response.secondary_clicked() {
                self.path_points.clear();
                match area_mark_with(&outline, &self.area) {
                    Some(mark) => {
                        self.checkpoint();
                        self.marks.push(mark);
                    }
                    None => self.status = "Markering område: minst tre hörn behövs".into(),
                }
                return;
            }
            outline.push(point);
            if let Some(mark) = area_mark_with(&outline, &self.area).or_else(|| drawing_path(&outline)) {
                paint(&painter, origin, zoom, &mark);
            }
            return;
        }
        if tool == Tool::JunctionSwap {
            if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Tab)) {
                self.junction_kind = (self.junction_kind + 1) % JUNCTION_KINDS.len();
                self.status = format!("Nästa kopplingspunkt: {}", JUNCTION_KINDS[self.junction_kind].1);
            }
            if response.secondary_clicked() {
                self.select_tool(Tool::Select);
                return;
            }
            match self.start {
                Some(start) if response.clicked() => {
                    self.start = None;
                    let area = egui::Rect::from_two_pos(start.into(), point.into());
                    let changed = self.swap_junctions(area);
                    self.status = format!("{changed} kopplingspunkter ändrade till {}", JUNCTION_KINDS[self.junction_kind].1);
                }
                Some(start) => {
                    let area = egui::Rect::from_two_pos(start.into(), point.into());
                    painter.rect_stroke(
                        egui::Rect::from_min_max(origin + area.min.to_vec2() * zoom, origin + area.max.to_vec2() * zoom),
                        0.0,
                        Stroke::new(1.0_f32, pointer_ink()),
                        egui::StrokeKind::Middle,
                    );
                }
                None if response.clicked() => self.start = Some(point),
                None => {}
            }
            return;
        }
        if tool == Tool::FillText {
            if !response.clicked() {
                return;
            }
            let pick = Pos2::from(point);
            // A list template: the clicked row in the Texter dialog.
            let list = self.marks.iter().enumerate().rev().find_map(|(index, mark)| {
                if !self.on_active_sheet(mark) {
                    return None;
                }
                let (xs, ys) = Self::list_grid(mark)?;
                let local = pick - Pos2::from(mark.start);
                let inside = local.x >= xs[0] && local.x <= xs[xs.len() - 1] && local.y >= ys[0] && local.y <= ys[ys.len() - 1];
                inside.then(|| (index, ys.windows(2).position(|edge| local.y <= edge[1]).unwrap_or(1)))
            });
            if let Some((index, row)) = list {
                self.open_list_fill(index, row);
                return;
            }
            let text = self.marks.iter().enumerate().rev().find(|(_, mark)| {
                mark.tool == Tool::Text && self.on_active_sheet(mark) && hit_distance(mark, pick) <= 8.0 / zoom
            });
            match text {
                Some((index, mark)) => {
                    self.text_dialog = Some(TextDialog {
                        anchor: mark.start,
                        existing: Some(index),
                        value: mark.text.clone(),
                        frame: TextFrame::Plain,
                    });
                }
                None => self.status = "Ingen text där".into(),
            }
            return;
        }
        if tool == Tool::Area {
            if response.clicked() && self.path_points.last() != Some(&point) {
                self.path_points.push(point);
            }
            let mut outline: Vec<Pos2> = self.path_points.iter().map(|p| Pos2::from(*p)).collect();
            if response.secondary_clicked() {
                if outline.len() >= 3 {
                    let (area, perimeter) = geometry::area(&outline);
                    self.status = format!(
                        "Area: {:.3} m² · Omkrets: {:.3} m",
                        area / 1_000_000.0,
                        perimeter / 1000.0
                    );
                } else {
                    self.status = "Mät area: minst tre hörn behövs".into();
                }
                self.path_points.clear();
                return;
            }
            outline.push(Pos2::from(point));
            if outline.len() >= 2 {
                let screen: Vec<Pos2> = outline
                    .iter()
                    .map(|p| origin + p.to_vec2() * zoom)
                    .collect();
                painter.add(egui::Shape::closed_line(
                    screen,
                    Stroke::new(1.0_f32, pointer_ink()),
                ));
            }
            return;
        }
        if tool == Tool::MirrorLine {
            if response.clicked() && self.path_points.last() != Some(&point) {
                self.path_points.push(point);
            }
            let to_screen = |p: [f32; 2]| origin + Vec2::from(p) * zoom;
            if let Some(&first) = self.path_points.first() {
                painter.line_segment(
                    [to_screen(first), to_screen(point)],
                    Stroke::new(1.0_f32, pointer_ink()),
                );
            }
            if self.path_points.len() == 2 {
                let (a, b) = (
                    Pos2::from(self.path_points[0]),
                    Pos2::from(self.path_points[1]),
                );
                self.path_points.clear();
                let originals: Vec<usize> = self
                    .tool_selection
                    .iter()
                    .copied()
                    .filter(|&index| index < self.marks.len())
                    .collect();
                if originals.is_empty() {
                    self.status = "Markera det som ska speglas först".into();
                    return;
                }
                self.checkpoint();
                let first = self.marks.len();
                for index in originals {
                    let mut mark = self.marks[index].clone();
                    geometry::transform(&mut mark, &|p| geometry::mirror_in_line(p, a, b), 1.0);
                    self.marks.push(mark);
                }
                self.select_tool(Tool::Select);
                self.set_selection((first..self.marks.len()).collect());
            }
            return;
        }
        if tool == Tool::EditText {
            // The pointer's little box on a symbol: all its texts at once.
            let pick = Pos2::from(point);
            let group = self.marks.iter().rposition(|mark| {
                mark.tool == Tool::ImportedSymbol && !mark.labels.is_empty() && self.on_active_sheet(mark) && hit_distance(mark, pick) <= 4.0 / zoom
            });
            if let Some(index) = group {
                let mark = &self.marks[index];
                let at = Pos2::from(mark.start);
                for label in mark.labels.iter().filter(|label| !designations::is_reference(&label.text)) {
                    let area = egui::Rect::from_two_pos(at + Vec2::from(label.start), at + Vec2::from(label.end));
                    painter.rect_filled(egui::Rect::from_min_max(origin + area.min.to_vec2() * zoom, origin + area.max.to_vec2() * zoom), 0.0, Color32::from_rgba_unmultiplied(255, 255, 0, 70));
                }
                if response.clicked() {
                    let values = mark.labels.iter().map(|label| label.text.clone()).collect();
                    self.group_texts = Some((index, values));
                }
                return;
            }
            let Some((index, label, at)) = nearest_text(&self.marks, Pos2::from(point), |mark| self.on_active_sheet(mark)) else {
                return;
            };
            // EasyEL's line from the pointer to the text's insertion point.
            let screen = |p: Pos2| origin + p.to_vec2() * zoom;
            painter.line_segment([screen(Pos2::from(point)), screen(at)], Stroke::new(1.0_f32, pointer_ink()));
            painter.circle_stroke(screen(at), 4.0, Stroke::new(1.0_f32, pointer_ink()));
            if response.clicked() {
                let mark = &self.marks[index];
                let (value, frame) = match label {
                    Some(which) => (mark.labels[which].text.clone(), TextFrame::Label(index, which)),
                    None => (mark.text.clone(), TextFrame::Plain),
                };
                self.text_dialog = Some(TextDialog { anchor: at.into(), existing: label.is_none().then_some(index), value, frame });
            } else if response.secondary_clicked() {
                self.select_tool(Tool::Select);
            }
            return;
        }
        if tool == Tool::Increment {
            // Räkna upp / Ersätt text, Välj enskilda texter: a rubber band to the nearest
            // text that the click would change; Ctrl inverts, right button ends.
            if response.secondary_clicked() {
                self.select_tool(Tool::Select);
                return;
            }
            let pick = self.text_pick.clone().unwrap_or_else(|| {
                let mut form = self.last_count_up.clone();
                form.scope.reach = Reach::Pick;
                TextPick::Count(form)
            });
            let cursor = Pos2::from(point);
            let nearest = self
                .pick_candidates(&pick)
                .into_iter()
                .map(|slot| (slot, self.slot_anchor(slot)))
                .min_by(|(_, a), (_, b)| a.distance(cursor).total_cmp(&b.distance(cursor)));
            if let Some((_, anchor)) = nearest {
                painter.line_segment(
                    [origin + cursor.to_vec2() * zoom, origin + anchor.to_vec2() * zoom],
                    Stroke::new(1.0_f32, pointer_ink()),
                );
            }
            if response.clicked() {
                match nearest {
                    Some((slot, _)) => {
                        let invert = ctx.input(|input| input.modifiers.command);
                        self.checkpoint();
                        self.apply_text_pick(&pick, slot, invert);
                        self.status = format!("Ändrad till {}", self.slot_text(slot));
                    }
                    None => self.status = "Ingen text uppfyller villkoren".into(),
                }
            }
            return;
        }
        if tool == Tool::Trim && self.trim_mode != commands::TrimMode::Crossings {
            let secondary = response.secondary_clicked();
            if response.clicked() || secondary {
                let reach = 8.0 / zoom;
                let point = Pos2::from(point);
                if secondary && self.trim_mode == commands::TrimMode::Boundary {
                    self.select_tool(Tool::Select);
                } else if secondary && self.path_points.is_empty() {
                    self.select_tool(Tool::Select);
                } else {
                    let first = self.path_points.first().copied().map(Pos2::from);
                    match self.trim_step(first, point, secondary, reach) {
                        Ok(true) => {}
                        Ok(false) => self.path_points.push(point.into()),
                        Err(message) => {
                            self.status = message.into();
                            self.path_points.clear();
                        }
                    }
                }
            }
            return;
        }
        if tool == Tool::Trim {
            if response.clicked() {
                let active = self.active_sheet();
                let editable = |mark: &Mark| mark.sheet.is_empty() || mark.sheet == active;
                let before = self.marks.clone();
                if geometry::trim(&mut self.marks, &editable, Pos2::from(point), 8.0 / zoom) {
                    let after = std::mem::replace(&mut self.marks, before);
                    self.checkpoint();
                    self.marks = after;
                    self.set_selection(Vec::new());
                } else {
                    self.status = "Ingen linje med korsning där".into();
                }
            }
            return;
        }
        if matches!(tool, Tool::Break | Tool::Stretch) {
            if response.clicked() && self.path_points.last() != Some(&point) {
                self.path_points.push(point);
            }
            let to_screen = |p: [f32; 2]| origin + Vec2::from(p) * zoom;
            let corner = |index: usize| self.path_points.get(index).copied().unwrap_or(point);
            if tool == Tool::Stretch && !self.path_points.is_empty() {
                let screen = egui::Rect::from_two_pos(to_screen(corner(0)), to_screen(corner(1)));
                painter.rect_stroke(
                    screen,
                    0.0,
                    Stroke::new(1.0_f32, pointer_ink()),
                    egui::StrokeKind::Middle,
                );
                if self.path_points.len() >= 3 {
                    painter.line_segment(
                        [to_screen(corner(2)), to_screen(point)],
                        Stroke::new(1.0_f32, pointer_ink()),
                    );
                }
            }
            let needed = if tool == Tool::Break { 2 } else { 4 };
            if self.path_points.len() == needed {
                let points: Vec<Pos2> = self.path_points.drain(..).map(Pos2::from).collect();
                let active = self.active_sheet();
                let editable = |mark: &Mark| mark.sheet.is_empty() || mark.sheet == active;
                let mut after = self.marks.clone();
                let changed = if tool == Tool::Break {
                    geometry::break_between(&mut after, &editable, points[0], points[1], 8.0 / zoom)
                } else {
                    let window = egui::Rect::from_two_pos(points[0], points[1]);
                    geometry::stretch(&mut after, &editable, window, points[3] - points[2]) > 0
                };
                if changed {
                    self.checkpoint();
                    self.marks = after;
                    self.set_selection(Vec::new());
                } else {
                    self.status = if tool == Tool::Break {
                        "Båda punkterna måste ligga på samma linje".into()
                    } else {
                        "Inga ändpunkter i fönstret".into()
                    };
                }
            }
            return;
        }
        if tool == Tool::Duct {
            // Rita kanal: two corners of a hatched duct.
            let duct = |a: [f32; 2], b: [f32; 2]| {
                let mut lines = Vec::new();
                let (x0, x1, y0, y1) = (a[0].min(b[0]), a[0].max(b[0]), a[1].min(b[1]), a[1].max(b[1]));
                let spacing = ((x1 - x0).min(y1 - y0) / 2.5).max(1e-3);
                cabinet::duct(&mut lines, [x0, y0, x1, y1], spacing);
                segments_mark(&lines)
            };
            match self.start {
                Some(start) if response.clicked() => {
                    if let Some(mark) = duct(start, point) {
                        self.checkpoint();
                        self.marks.push(mark);
                    }
                    self.start = None;
                }
                Some(start) => {
                    if let Some(mark) = duct(start, point) {
                        paint(&painter, origin, zoom, &mark);
                    }
                }
                None if response.clicked() => self.start = Some(point),
                None => {}
            }
            if response.secondary_clicked() {
                self.start = None;
            }
            return;
        }
        if tool == Tool::Terminal {
            let Some(mark) = self.terminal_mark(Pos2::from(point)) else {
                return;
            };
            if response.clicked() {
                self.checkpoint();
                self.marks.push(mark);
                if self.terminal_mode == 0 {
                    // The plint asks for its X-number, cable number and description.
                    self.terminal_fields = Some((self.marks.len() - 1, Default::default()));
                }
            } else if response.secondary_clicked() {
                self.select_tool(Tool::Select);
            } else {
                paint(&painter, origin, zoom, &mark);
            }
            return;
        }
        if tool == Tool::TerminalText {
            if response.clicked() && self.text_dialog.is_none() {
                self.terminal_text_at = Some(point);
                self.text_dialog = Some(TextDialog { anchor: point, existing: None, value: String::new(), frame: TextFrame::Plain });
            } else if response.secondary_clicked() {
                self.terminal_text_at = None;
            }
            return;
        }
        if tool == Tool::SewTerminal {
            if response.secondary_clicked() {
                self.path_points.clear();
                return;
            }
            let here = Pos2::from(point);
            match self.path_points.last().copied() {
                Some(first) => {
                    let lines = wiring::sew(Pos2::from(first), here, self.sew_level);
                    if let Some(mark) = segments_mark(&lines) {
                        if response.clicked() {
                            self.checkpoint();
                            self.marks.push(mark);
                            // Goes on from this terminal.
                            self.path_points = vec![point];
                        } else {
                            paint(&painter, origin, zoom, &mark);
                        }
                    }
                }
                None if response.clicked() => self.path_points.push(point),
                None => {}
            }
            return;
        }
        if matches!(tool, Tool::Shield | Tool::Busbar) {
            let make = |a: [f32; 2], b: [f32; 2]| -> Option<Mark> {
                if tool == Tool::Shield {
                    let mut mark = segments_mark(&wiring::shield(Pos2::from(a), Pos2::from(b)))?;
                    mark.style = "dash".into();
                    Some(mark)
                } else {
                    let mut mark = drawing_path(&[a, b])?;
                    // ESKENA's width in mm, about four drawing units to the mm.
                    mark.pen = self.busbar_width * 4.0;
                    Some(mark)
                }
            };
            match self.start {
                Some(start) => {
                    if let Some(mark) = make(start, point) {
                        if response.clicked() {
                            self.checkpoint();
                            self.marks.push(mark);
                            self.start = None;
                        } else {
                            paint(&painter, origin, zoom, &mark);
                        }
                    }
                }
                None if response.clicked() => self.start = Some(point),
                None => {}
            }
            if response.secondary_clicked() {
                self.start = None;
            }
            return;
        }
        if tool == Tool::PlaceBoxes {
            let Some(boxes) = self.boxes.clone() else {
                return;
            };
            let marks = box_marks(&boxes, Pos2::from(point));
            if response.clicked() {
                self.checkpoint();
                self.marks.extend(marks);
                self.select_tool(Tool::Select);
            } else if response.secondary_clicked() {
                self.select_tool(Tool::Select);
            } else {
                for mark in &marks {
                    paint(&painter, origin, zoom, mark);
                }
            }
            return;
        }
        if matches!(
            tool,
            Tool::Construct
                | Tool::RoundCorner
                | Tool::Offset
                | Tool::Split
                | Tool::InsertNode
                | Tool::DeleteNode
                | Tool::TrimLength
                | Tool::SetOrigin
                | Tool::BasePoint
                | Tool::PartNumber
                | Tool::PartNumberErase
                | Tool::Cabinet
        ) {
            let preview = self.cad_tool(tool, response.clicked(), response.secondary_clicked(), zoom, point);
            for mark in &preview {
                paint(&painter, origin, zoom, mark);
            }
            return;
        }
        if matches!(tool, Tool::Arc | Tool::Dimension) {
            if tool == Tool::Dimension && response.secondary_clicked() {
                // Right click ends a chain of dimensions.
                self.path_points.clear();
                self.dimension_chain = None;
                return;
            }
            if response.clicked() && self.path_points.last() != Some(&point) {
                self.path_points.push(point);
            }
            let mut points: Vec<Pos2> = self.path_points.iter().map(|p| Pos2::from(*p)).collect();
            let chain = if tool == Tool::Dimension { self.dimension_chain } else { None };
            let needed = match chain {
                Some(_) => 2,
                None if tool == Tool::Dimension => self.dimension_kind.points(),
                None => 3,
            };
            let done = points.len() == needed;
            if !done {
                points.push(Pos2::from(point));
            }
            if let (Some((_, place)), 2) = (chain, points.len()) {
                // Continuing: the next point is measured on the same line.
                points.push(Pos2::from(place));
            }
            let mark = match (tool, points.as_slice()) {
                (Tool::Arc, [a, b, c]) => {
                    let segments = geometry::arc_through(*a, *b, *c);
                    let mut mark = Mark::new(Tool::Path, (*a).into(), (*a).into());
                    mark.segments = segments
                        .iter()
                        .map(|[p, q]| [(*p - *a).into(), (*q - *a).into()])
                        .collect();
                    Some(mark)
                }
                (Tool::Dimension, [a, b]) if needed == 2 => {
                    let active = self.active_sheet();
                    let editable = |mark: &Mark| mark.sheet.is_empty() || mark.sheet == active;
                    match geometry::nearest_circle(&self.marks, &editable, *a, 8.0 / zoom) {
                        Some((centre, radius)) => {
                            let diameter = self.dimension_kind == geometry::DimKind::Diameter;
                            geometry::radial_dimension(centre, radius, *b, diameter, self.settings.dimension_style.text_height)
                        }
                        None => {
                            if done {
                                self.path_points.clear();
                                self.status = "Ingen cirkel där".into();
                            }
                            None
                        }
                    }
                }
                (_, [a, b]) => drawing_path(&[(*a).into(), (*b).into()]),
                (Tool::Dimension, [a, b, c]) => {
                    let kind = self.dimension_chain.map_or(self.dimension_kind, |(kind, _)| kind);
                    geometry::dimension(kind, *a, *b, *c, &self.settings.dimension_style).map(|mut mark| {
                        if self.dimension_scale > 0.0 && self.dimension_scale != 1.0 {
                            // SKAPDIM: the cabinet is drawn 1:10.
                            for label in &mut mark.labels {
                                if let Ok(value) = label.text.parse::<f32>() {
                                    label.text = format!("{}", (value * self.dimension_scale).round());
                                }
                            }
                        }
                        mark
                    })
                }
                _ => None,
            };
            if let Some(mut mark) = mark {
                if tool == Tool::Arc {
                    mark.style.clone_from(&self.line_style);
                }
                if done {
                    self.checkpoint();
                    self.marks.push(mark);
                    self.path_points.clear();
                    if let (Tool::Dimension, [a, b, place]) = (tool, points.as_slice()) {
                        use geometry::DimKind;
                        let kind = match self.dimension_chain.map_or(self.dimension_kind, |(kind, _)| kind) {
                            DimKind::Linear => Some(geometry::linear_kind(*a, *b, *place)),
                            kind @ (DimKind::Horizontal | DimKind::Vertical | DimKind::Parallel) => Some(kind),
                            _ => None,
                        };
                        // EasyEL goes on from the last point until a right click.
                        if let Some(kind) = kind {
                            self.path_points.push((*b).into());
                            self.dimension_chain = Some((kind, (*place).into()));
                        }
                    }
                } else {
                    paint(&painter, origin, zoom, &mark);
                }
            }
            return;
        }
        if tool == Tool::Path {
            if response.secondary_clicked() {
                if let Some(mut mark) = drawing_path(&self.path_points) {
                    mark.style.clone_from(&self.line_style);
                    add_arrowheads(&mut mark, self.path_arrows);
                    self.checkpoint();
                    self.marks.push(mark);
                }
                self.path_points.clear();
            } else if response.clicked() && self.path_points.last() != Some(&point) {
                let (ctrl, shift) = ctx.input(|input| (input.modifiers.command, input.modifiers.shift));
                match self.path_points.last().copied() {
                    // Hoppa över: a half circle over the crossing line.
                    Some(last) if ctrl && shift => self.path_points.extend(jump_arc(last, point, JUMP_RADIUS)),
                    // Förbindningspunkt: a dot where the line goes on.
                    _ if ctrl => {
                        self.checkpoint();
                        self.marks.push(Mark::new(Tool::Junction, point, point));
                        self.path_points.push(point);
                    }
                    _ => self.path_points.push(point),
                }
            }
            let mut preview = self.path_points.clone();
            if !preview.is_empty() {
                preview.push(point);
            }
            if let Some(mut mark) = drawing_path(&preview) {
                mark.style.clone_from(&self.line_style);
                add_arrowheads(&mut mark, self.path_arrows);
                paint(&painter, origin, zoom, &mark);
            }
            return;
        }
        if tool == Tool::Wall {
            self.wall_tool(&painter, origin, zoom, &response, point);
            return;
        }
        if tool == Tool::Door {
            self.door_tool(&painter, origin, zoom, &response, point);
            return;
        }
        if tool == Tool::Wire {
            let free = ui.input(|input| input.modifiers.shift);
            self.wire_tool(&painter, origin, zoom, &response, point, free);
            return;
        }
        if tool.is_two_point() {
            if let Some(start) = self.start {
                if let Some(mut mark) = two_point_mark(tool, start, point) {
                    mark.style.clone_from(&self.line_style);
                    if response.clicked() {
                        self.checkpoint();
                        self.marks.push(mark);
                        self.start = None;
                    } else {
                        paint(&painter, origin, zoom, &mark);
                    }
                }
            } else if response.clicked() {
                self.start = Some(point);
            }
            return;
        }
        // Placera symboler: onto a wall or the middle of a room, lined up with symbols
        // already placed or onto the nearest line; Insert lets go of the locking.
        // Shift holds the symbol and turns it towards the pointer (15° steps, free
        // with Ctrl as well).
        let mut turn = 0.0;
        let mut use_wall_variant = false;
        let point = if tool == Tool::ImportedSymbol {
            let (shift, command) = ctx.input(|input| (input.modifiers.shift, input.modifiers.command));
            // Kretsschema (no walls): Shift lets go of the locking, as in EasyEL; on a
            // plan Shift turns the symbol and Insert lets go.
            let plan = !self.lock_walls().is_empty();
            let free = self.symbol_unlocked || (shift && !plan);
            let shift = shift && plan;
            // Lamputtag near a wall: its wall-mounted variant, onto the wall.
            let wall_mounted = if free {
                None
            } else {
                self.symbol_wall_variant.as_ref().and_then(|(segments, ..)| {
                    let (size, ..) = symbol_shape(segments);
                    self.installation_lock_for(segments, Pos2::from(point), 12.0 / zoom)
                        .filter(|(at, _)| at.distance(Pos2::from(point)) <= size * 1.5)
                })
            };
            use_wall_variant = wall_mounted.is_some();
            let (locked, wall_turn) = if free {
                (point, 0.0)
            } else if let Some((at, angle)) = wall_mounted {
                (at.into(), angle)
            } else if let Some((at, angle)) = self.installation_lock(Pos2::from(point), 12.0 / zoom) {
                (at.into(), angle)
            } else {
                (self.symbol_lock(point, 10.0 / zoom), 0.0)
            };
            if shift {
                let pivot = *self.symbol_pivot.get_or_insert(Pos2::from(locked));
                let toward = Pos2::from(point) - pivot;
                if toward.length() * zoom > 4.0 {
                    let angle = (-toward.y).atan2(toward.x).to_degrees();
                    self.symbol_turn = if command { angle } else { (angle / 15.0).round() * 15.0 }.rem_euclid(360.0);
                }
                turn = self.symbol_turn;
                pivot.into()
            } else {
                self.symbol_pivot = None;
                turn = wall_turn + self.symbol_turn;
                locked
            }
        } else {
            point
        };
        if response.clicked() {
            if tool == Tool::Text {
                self.text_dialog = Some(TextDialog {
                    anchor: point,
                    existing: None,
                    value: self.pending_text.take().unwrap_or_default(),
                    frame: TextFrame::Plain,
                });
            } else {
                self.checkpoint();
                let mut mark = Mark::new(tool, point, point);
                if tool == Tool::ImportedSymbol {
                    mark.segments.clone_from(&self.symbol_segments);
                    mark.labels.clone_from(&self.symbol_labels);
                    mark.fills.clone_from(&self.symbol_fills);
                    if let Some((segments, labels, fills)) = self.symbol_wall_variant.as_ref().filter(|_| use_wall_variant) {
                        (mark.segments, mark.labels, mark.fills) = (segments.clone(), labels.clone(), fills.clone());
                    }
                    mark.text.clone_from(&self.symbol_name);
                    if turn != 0.0 {
                        mark = rotated(&mark, Pos2::from(point), turn);
                    }
                    self.symbol_distance = None;
                }
                self.marks.push(mark);
                if tool == Tool::ImportedSymbol {
                    self.name_symbol(self.marks.len() - 1);
                }
            }
        } else if tool == Tool::ImportedSymbol {
            let mut ghost = Mark::new(tool, point, point);
            ghost.segments.clone_from(&self.symbol_segments);
            ghost.labels.clone_from(&self.symbol_labels);
            ghost.fills.clone_from(&self.symbol_fills);
            if let Some((segments, labels, fills)) = self.symbol_wall_variant.as_ref().filter(|_| use_wall_variant) {
                (ghost.segments, ghost.labels, ghost.fills) = (segments.clone(), labels.clone(), fills.clone());
            }
            if turn != 0.0 {
                ghost = rotated(&ghost, Pos2::from(point), turn);
            }
            paint(&painter, origin, zoom, &ghost);
            if !self.lock_walls().is_empty() {
                let lock = if self.symbol_unlocked { "slå på låsning" } else { "slå av låsning" };
                key_hints(&painter, &[("SHIFT", "rotera symbolen"), ("INS", lock)]);
            }
        }
    }

    fn select_interaction(
        &mut self,
        ctx: &egui::Context,
        response: &egui::Response,
        painter: &egui::Painter,
        origin: Pos2,
        zoom: f32,
        grid: f32,
    ) {
        let primary_drag = response.drag_started_by(egui::PointerButton::Primary);
        let adding = ctx.input(|input| input.modifiers.shift || input.modifiers.command);
        // The right button over an object, no command running: the object menu.
        if response.secondary_clicked() {
            if let Some(pointer) = response.interact_pointer_pos() {
                let world = Pos2::ZERO + (pointer - origin) / zoom;
                let hit = self.marks.iter().rposition(|mark| {
                    mark.tool != Tool::Link && self.on_active_sheet(mark) && hit_distance(mark, world) <= 8.0 / zoom
                });
                if let Some(index) = hit {
                    self.set_selection(vec![index]);
                    self.object_menu = Some((index, pointer, world));
                    return;
                }
            }
        }
        // Exercise buttons ("Nästa >>", "Video") run their command when clicked.
        if let Some(pointer) = response.hover_pos() {
            let relative = Pos2::ZERO + (pointer - origin) / zoom;
            let link = self.marks.iter().rev().find(|mark| {
                mark.tool == Tool::Link
                    && self.on_active_sheet(mark)
                    && egui::Rect::from_two_pos(mark.start.into(), mark.end.into())
                        .contains(relative)
            });
            if let Some(command) = link.map(|mark| mark.text.clone()) {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                if response.clicked() && !adding {
                    self.run_command(ctx, &format!("|{command}"));
                    return;
                }
            }
            // Aktiva korsreferenser: the pointer becomes a hand; a click goes there.
            if let Some((index, text)) = self.reference_at(relative) {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                if response.clicked() && !adding {
                    self.follow_reference(index, &text);
                    return;
                }
            }
        }
        if response.clicked() || primary_drag {
            let pointer = if primary_drag {
                ctx.input(|input| input.pointer.press_origin())
            } else {
                response.interact_pointer_pos()
            };
            let hit = pointer.and_then(|pointer| {
                let relative = Pos2::ZERO + (pointer - origin) / zoom;
                self.marks.iter().rposition(|mark| {
                    self.on_active_sheet(mark) && hit_distance(mark, relative) <= 8.0 / zoom
                })
            });
            let mut selection = self.selection();
            match hit {
                // Shift/Ctrl-click toggles an object in or out of the selection.
                Some(index) if adding && !primary_drag => {
                    if let Some(at) = selection.iter().position(|&known| known == index) {
                        selection.remove(at);
                    } else {
                        selection.insert(0, index);
                    }
                    self.set_selection(selection);
                }
                Some(index) => {
                    if !selection.contains(&index) {
                        selection = if adding {
                            [vec![index], selection].concat()
                        } else {
                            vec![index]
                        };
                    }
                    // The grabbed object leads; the rest follow it.
                    selection.retain(|&known| known != index);
                    selection.insert(0, index);
                    self.set_selection(selection);
                    if primary_drag {
                        self.drag_origin =
                            pointer.map(|position| (self.marks[index].clone(), position));
                        self.drag_group = self
                            .also_selected
                            .iter()
                            .map(|&other| (other, self.marks[other].clone()))
                            .collect();
                    }
                }
                None => {
                    if !adding {
                        self.set_selection(Vec::new());
                    }
                    if primary_drag {
                        self.band_start = pointer;
                    }
                }
            }
        }
        if let (Some(index), Some((original, start)), Some(pointer)) = (
            self.selected,
            &self.drag_origin,
            response.interact_pointer_pos(),
        ) {
            if response.dragged() || response.drag_stopped() {
                let delta = (pointer - *start) / zoom;
                let [x, y] = if self.free_cursor {
                    [delta.x, delta.y]
                } else {
                    [
                        (delta.x / grid).round() * grid,
                        (delta.y / grid).round() * grid,
                    ]
                };
                let shift = |mark: &mut Mark, original: &Mark| {
                    mark.start = [original.start[0] + x, original.start[1] + y];
                    mark.end = [original.end[0] + x, original.end[1] + y];
                };
                shift(&mut self.marks[index], original);
                for (other, original) in &self.drag_group {
                    shift(&mut self.marks[*other], original);
                }
            }
        }
        if response.drag_stopped() {
            if let (Some(index), Some((original, _))) = (self.selected, self.drag_origin.take()) {
                let group = std::mem::take(&mut self.drag_group);
                if self.marks[index].start != original.start {
                    let mut moved =
                        vec![(index, std::mem::replace(&mut self.marks[index], original))];
                    for (other, original) in group {
                        moved.push((other, std::mem::replace(&mut self.marks[other], original)));
                    }
                    self.checkpoint();
                    for (other, mark) in moved {
                        self.marks[other] = mark;
                    }
                }
            }
        }
        if let (Some(band), Some(pointer)) = (
            self.band_start,
            response.interact_pointer_pos().or(response.hover_pos()),
        ) {
            let screen = egui::Rect::from_two_pos(band, pointer);
            painter.rect_stroke(
                screen,
                0.0,
                Stroke::new(1.0_f32, pointer_ink()),
                egui::StrokeKind::Middle,
            );
            if response.drag_stopped() {
                self.band_start = None;
                let world = egui::Rect::from_min_max(
                    Pos2::ZERO + (screen.min - origin) / zoom,
                    Pos2::ZERO + (screen.max - origin) / zoom,
                );
                // Window selection: objects lying wholly inside the box.
                let mut selection = if adding { self.selection() } else { Vec::new() };
                selection.extend(
                    (0..self.marks.len())
                        .filter(|&index| {
                            self.on_active_sheet(&self.marks[index])
                                && world.contains_rect(mark_bounds(&self.marks[index]))
                        })
                        .filter(|index| !selection.contains(index))
                        .collect::<Vec<_>>(),
                );
                self.status = format!("{} objekt markerade", selection.len());
                self.set_selection(selection);
            }
        }
        for index in self.selection() {
            let world = mark_bounds(&self.marks[index]);
            let bounds = egui::Rect::from_min_max(
                origin + world.min.to_vec2() * zoom,
                origin + world.max.to_vec2() * zoom,
            )
            .expand(4.0);
            painter.rect_stroke(
                bounds,
                0.0,
                Stroke::new(1.0_f32, {
                    let [r, g, b] = self.settings.selection_color;
                    Color32::from_rgb(r, g, b)
                }),
                egui::StrokeKind::Outside,
            );
        }
    }
}

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "EasyCraftEL",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1280.0, 800.0])
                .with_maximized(true)
                .with_icon(
                    eframe::icon_data::from_png_bytes(include_bytes!("../../assets/app-icon.png"))
                        .unwrap_or_default(),
                ),
            ..Default::default()
        },
        Box::new(|context| {
            context.egui_ctx.set_visuals(egui::Visuals::light());
            let mut studio = Studio::new();
            // A drawing given on the command line (or opened from Explorer) opens at once.
            if let Some(path) = std::env::args_os().nth(1) {
                studio.welcome = false;
                if let Err(error) = studio.open_path(path.into()) {
                    studio.status = format!("Kunde inte öppna ritningen: {error}");
                }
            }
            Ok(Box::new(studio))
        }),
    )
}

#[cfg(test)]
#[test]
fn outlet_on_frame_sheet_asks_to_switch_to_lighting() {
    let mut studio = Studio::default();
    assert_eq!(studio.active_sheet(), "01 Stomme");
    studio.insert_symbol("#Symbol\\Byggel\\Uttag\\UttagN.FCW", 3);
    let warning = studio
        .sheet_warning
        .as_ref()
        .expect("outlet is not a Stomme symbol");
    assert_eq!(warning.recommended, ["Belysning", "Kraft"]);
    // Kraft picked in the list "Rekommenderade blad" is switched to, and picked first
    // the next time.
    studio.sheet_warning.as_mut().unwrap().picked = 1;
    studio.switch_to_picked_sheet();
    assert_eq!(studio.active_sheet(), "01 Kraft");
    studio.set_sheet(sheets::label(1, "Stomme"));
    studio.insert_symbol("#Symbol\\Byggel\\Uttag\\UttagN.FCW", 3);
    assert_eq!(studio.sheet_warning.as_ref().unwrap().picked, 1);
    studio.set_sheet(sheets::label(1, "Belysning"));
    studio.sheet_warning = None;
    studio.insert_symbol("#Symbol\\Byggel\\Uttag\\UttagN.FCW", 3);
    assert!(
        studio.sheet_warning.is_none(),
        "Belysning is a right sheet for outlets"
    );

    let mut wall = Mark::new(Tool::Wall, [0., 0.], [10., 0.]);
    wall.sheet = sheets::label(1, "Stomme");
    assert!(!studio.on_active_sheet(&wall));
    studio.step_sheet(true);
    assert_eq!(studio.active_sheet(), "01 Kraft");
    studio.step_floor(true);
    assert_eq!(studio.active_sheet(), "02 Kraft");
    for command in ["~bytblad;", "~nxeblad;", "~ltblad;"] {
        assert!(commands::parse(command).is_some(), "{command}");
    }
}

#[cfg(test)]
#[test]
fn exercises_open_and_menu_sets_switch() {
    let ctx = egui::Context::default();
    let mut studio = Studio::new();
    assert!(studio.demo_menus.iter().any(|menu| menu.title == "Egna"));
    assert!(studio.demo_menus.iter().any(|menu| menu.title == "Övn"));
    studio.run_command(&ctx, "|LOADM;#SYMBOL\\OVNING\\CAD\\HUSET\\HUS1.FCW;");
    assert!(!studio.marks.is_empty(), "{}", studio.status);
    studio.run_command(&ctx, "|ELMENU;#MENYER\\VERTIK.MNU;");
    assert!(studio.status.starts_with("Meny:"), "{}", studio.status);
    assert!(studio.demo_menus.iter().any(|menu| menu.title == "Övn"));
}

#[cfg(test)]
#[test]
fn multiple_selection_copies_rotates_and_erases_together() {
    let ctx = egui::Context::default();
    let mut studio = Studio {
        marks: vec![
            Mark::new(Tool::Wire, [0., 0.], [100., 0.]),
            Mark::new(Tool::Wire, [0., 50.], [100., 50.]),
            Mark::new(Tool::Wire, [500., 500.], [600., 500.]),
        ],
        ..Studio::default()
    };
    studio.set_selection(vec![0, 1]);
    assert_eq!(
        studio.selection_bounds(),
        Some(egui::Rect::from_min_max(
            Pos2::new(0., 0.),
            Pos2::new(100., 50.)
        ))
    );
    studio.duplicate_selection();
    assert_eq!(studio.marks.len(), 5);
    assert_eq!(studio.selection(), [3, 4]);
    studio.run_command(&ctx, "|ELERASE;");
    assert_eq!(studio.marks.len(), 3);
    studio.set_selection(vec![0, 1]);
    studio.run_command(&ctx, "|SPEGLAY;");
    assert_eq!(studio.marks.len(), 5, "both mirrored");
    assert_eq!(
        studio.marks[3].start,
        [0., 100.],
        "mirrored about the lower edge y = 50"
    );
}

#[test]
fn counting_symbols_and_replacing_texts() {
    let ctx = egui::Context::default();
    let mut text = Mark::new(Tool::Text, [0., 0.], [0., 10.]);
    text.text = "Kök 1".into();
    let mut imported = Mark::new(Tool::ImportedSymbol, [50., 50.], [50., 50.]);
    imported.text = "UttagN".into();
    let mut studio = Studio {
        marks: vec![
            text,
            Mark::new(Tool::Outlet, [10., 10.], [10., 10.]),
            Mark::new(Tool::Outlet, [20., 10.], [20., 10.]),
            imported,
        ],
        ..Studio::default()
    };
    studio.run_command(&ctx, "|COUNTA;");
    let rows = &studio.count_report.as_ref().unwrap().rows;
    assert_eq!(rows, &[("Uttag".to_string(), 2), ("UttagN".to_string(), 1)]);
    assert!(count_text(rows).ends_with("    2  Uttag\n    1  UttagN\n"));
    studio.run_command(&ctx, "|INSTMCOUNT;");
    assert_eq!(studio.count_report.as_ref().unwrap().title, "Använt material");
    // Märk symbol: a marked symbol is listed with its marking.
    studio.marks[2].labels.push(SymbolLabel { start: [0., 0.], end: [5., -3.], text: "L1".into() });
    studio.run_command(&ctx, "|INSTMCOUNT;");
    assert!(studio.count_report.as_ref().unwrap().rows.contains(&("Uttag (L1)".to_string(), 1)));
    studio.marks[2].labels.clear();
    studio.set_selection(vec![1]);
    studio.run_command(&ctx, "|COUNT;");
    assert_eq!(
        studio.count_report.as_ref().unwrap().rows,
        [("Uttag".to_string(), 1)]
    );
    studio.run_command(&ctx, "|TREPLACE;");
    assert!(
        studio
            .find_dialog
            .as_ref()
            .is_some_and(|dialog| dialog.replacing)
    );
    assert_eq!(
        texts::replace(&studio.marks[0].text, "kök", "Hall").as_deref(),
        Some("Hall 1")
    );
    // Ledningsmarkering in kretsschema: Data om ledning.
    studio.run_command(&ctx, "|lmark;");
    let data = studio.wire_data_dialog.take().expect("Data om ledning");
    studio.place_wire_data(&data);
    assert_eq!(studio.symbol_labels[0].text, "2,5");
    assert_eq!(studio.symbol_segments.len(), 1 + 4);
    studio.run_command(&ctx, "|TINC;");
    let form = studio.count_up_dialog.take().expect("Räkna upp värden");
    studio.start_text_pick(TextPick::Count(form));
    assert_eq!(studio.tool, Some(Tool::Increment));
}

#[test]
fn toolbar_right_click_menus_and_line_styles() {
    let ctx = egui::Context::default();
    let bytes =
        symbol_library::find_context_menu("#ikoner\\cmenu\\LineInsta.cmn").expect("packed .cmn");
    let entries = easyel_menu::context_menu(bytes);
    let dashed = entries
        .iter()
        .find(|entry| entry.label == "Streckad linje")
        .unwrap();
    assert_eq!(dashed.command, "|lstyle dash;PLINE;");
    assert!(
        entries.iter().any(|entry| entry.label.is_empty()),
        "separators"
    );
    let mut studio = Studio::default();
    studio.run_command(&ctx, "|CMENU;#ikoner\\cmenu\\trim.cmn;");
    assert!(
        studio
            .context_menu
            .as_ref()
            .is_some_and(|(entries, _)| entries.iter().any(|entry| entry.command == "|BREAKX;"))
    );
    studio.run_command(&ctx, &dashed.command);
    assert_eq!(
        (studio.tool, studio.line_style.as_str()),
        (Some(Tool::Path), "dash")
    );
    studio.run_command(&ctx, "|lstyle solid;PATHDA;");
    assert_eq!((studio.line_style.as_str(), studio.path_arrows), ("", 2));
    let mut arrow = drawing_path(&[[0., 0.], [100., 0.]]).unwrap();
    add_arrowheads(&mut arrow, 2);
    assert_eq!(arrow.segments.len(), 5);
}

#[test]
fn new_drawing_guides_build_frame_head_and_sheets() {
    use commands::NewWizardKind;
    for kind in [NewWizardKind::Installation, NewWizardKind::Sbf, NewWizardKind::Evacuation] {
        let wizard = NewWizard::new(kind);
        assert!(!NewWizard::files(NewWizard::folder(kind), ".fct").is_empty(), "{kind:?}");
        let mut studio = Studio { marks: vec![Mark::new(Tool::Wire, [0., 0.], [1., 1.])], ..Studio::default() };
        studio.create_from_wizard(&wizard);
        assert!(studio.marks.len() > 3, "{kind:?}: {}", studio.marks.len());
        assert!(studio.marks.iter().all(|mark| !mark.sheet.is_empty()), "{kind:?}");
        assert!(studio.layer_table.as_ref().is_some_and(|table| !table.sheets.is_empty()), "{kind:?}");
    }
    // The title block follows the choice: no head gives fewer objects than Standard.
    let mut with_head = Studio::default();
    with_head.create_from_wizard(&NewWizard::new(NewWizardKind::Installation));
    let mut without = Studio::default();
    let wizard = NewWizard { head: String::new(), ..NewWizard::new(NewWizardKind::Installation) };
    without.create_from_wizard(&wizard);
    assert!(without.marks.len() < with_head.marks.len());
    assert_eq!(frame_label("IWizard/Huvud/Standard$96.FCW"), "Standard");
    assert_eq!(commands::parse("|ELNEWWIZARDSBF;"), Some(vec![commands::Action::NewWizard(NewWizardKind::Sbf)]));
}

#[test]
fn wire_markings_follow_the_wire() {
    let ctx = egui::Context::default();
    let mut studio = Studio { marks: vec![Mark::new(Tool::Wire, [0., 0.], [0., 2000.])], ..Studio::default() };
    studio.run_command(&ctx, "|INSTLMARK;");
    assert_eq!(studio.wire_mark_dialog, Some(wiring::Marking::default()));
    studio.wire_mark_dialog = None;
    let (foot, along) = studio.wire_at(Pos2::new(20., 1000.), 50.0).unwrap();
    assert_eq!(foot, Pos2::new(0., 1000.));
    let mark = studio.wire_marking_mark(foot, along).unwrap();
    assert_eq!(mark.segments.len(), 4 + 8);
    // A code gets its text.
    studio.wire_marking = wiring::Marking { mode: 1, code: "E1".into(), ..wiring::Marking::default() };
    assert_eq!(studio.wire_marking_mark(foot, along).unwrap().labels[0].text, "E1");
}

#[test]
fn stairs_follow_easyel_dialog() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    studio.run_command(&ctx, "|trappa;");
    assert_eq!(studio.stair_dialog, Some(StairSettings::default()));
    let p = Pos2::new;
    // Straight in a box: 3000 long with 300 steps gives 9 step lines inside the outline.
    let straight = stair_lines(&StairSettings::default(), &[p(0., 0.), p(3000., 1000.)]);
    assert_eq!(straight.len(), 4 + 9);
    // First and last step: the same stair from its first step's ends and the last step.
    let given = StairSettings { first_and_last: true, ..StairSettings::default() };
    let from_steps = stair_lines(&given, &[p(0., 0.), p(0., 1000.), p(3000., 500.)]);
    assert_eq!(from_steps.len(), 4 + 9);
    // Turning from a corner and round stairs.
    assert!(stair_lines(&StairSettings { kind: 1, ..StairSettings::default() }, &[p(0., 0.), p(2000., 2000.)]).len() > 10);
    let round = stair_lines(&StairSettings { kind: 2, angle: 180.0, ..StairSettings::default() }, &[p(0., 0.), p(4000., 2000.)]);
    assert!(round.iter().flatten().all(|q| q.x >= -0.1 && q.x <= 4000.1 && q.y <= 2000.1));
}

#[test]
fn doors_and_windows_go_into_walls() {
    let ctx = egui::Context::default();
    let mut wall = Mark::new(Tool::Wall, [0., 0.], [5000., 0.]);
    wall.wall = 150.0;
    let mut studio = Studio { marks: vec![wall], ..Studio::default() };
    studio.apply(&ctx, commands::Action::DoorsAndWindows);
    assert!(studio.door_dialog.is_some());
    // A door 1000 from the left end, typed; then its swing.
    studio.door_dialog = None;
    studio.select_tool(Tool::Door);
    studio.wall_cursor = [800., 40.];
    studio.run_command(&ctx, "1000");
    let (index, a, b) = studio.door_place.unwrap();
    assert_eq!((index, a, b), (0, Pos2::new(1000., 0.), Pos2::new(1900., 0.)));
    studio.put_opening(index, a, b, 1.0, true);
    // Two wall pieces and the door's leaf and arc.
    let pieces: Vec<_> = studio.marks.iter().filter(|mark| mark.tool == Tool::Wall).map(|mark| (mark.start, mark.end)).collect();
    assert_eq!(pieces, vec![([0., 0.], [1000., 0.]), ([1900., 0.], [5000., 0.])]);
    assert!(studio.marks.iter().any(|mark| mark.tool == Tool::Path && mark.segments.len() == 17));
    // A window goes straight in where the pointer is.
    studio.door = DoorSettings { kind: walls::Opening::Window, width: 1200.0, angle: 90.0 };
    let (index, a, b, _) = studio.door_spot(Pos2::new(3500., 30.), 100.0, None).unwrap();
    studio.place_opening(index, a, b);
    assert!(studio.door_place.is_none());
    assert_eq!(studio.marks.iter().filter(|mark| mark.tool == Tool::Wall).count(), 3);
}

#[test]
fn walls_have_thickness_typed_lengths_and_rooms() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    studio.select_tool(Tool::Wall);
    studio.run_command(&ctx, "200");
    assert_eq!(studio.wall_thickness, 200.0);
    studio.path_points = vec![[0., 0.]];
    studio.wall_cursor = [10., 0.];
    studio.run_command(&ctx, "3000");
    assert_eq!((studio.marks[0].start, studio.marks[0].end, studio.marks[0].wall), ([0., 0.], [3000., 0.], 200.0));
    studio.wall_cursor = [3000., 50.];
    studio.run_command(&ctx, "2000");
    assert_eq!(studio.marks[1].end, [3000., 2000.]);
    // The two walls join: no cap where they meet, so three lines each.
    let outlines = wall_outlines(&studio.marks);
    assert_eq!((outlines[&0].len(), outlines[&1].len()), (3, 3));
    // Exports get the faces.
    let resolved = resolve_walls(&studio.marks.iter().collect::<Vec<_>>());
    assert!(resolved.iter().all(|mark| mark.tool == Tool::Path && mark.segments.len() == 3));
    // Yttervägg: length then width typed after the first corner.
    let mut studio = Studio::default();
    studio.select_tool(Tool::Room);
    studio.start = Some([0., 0.]);
    studio.wall_cursor = [10., 10.];
    studio.run_command(&ctx, "4000");
    studio.run_command(&ctx, "3000");
    assert_eq!(studio.marks.len(), 4);
    assert!(studio.marks.iter().all(|mark| mark.wall == 200.0));
}

#[test]
fn wires_find_symbols_walls_and_become_wire_pieces() {
    let mut studio = Studio::default();
    let walls_sheet = studio.active_sheet();
    studio.active_sheet = sheets::label(sheets::split(&walls_sheet).0, "Belysning");
    let sheet = studio.active_sheet();
    let mut outlet = Mark::new(Tool::Outlet, [100., 100.], [100., 100.]);
    outlet.sheet.clone_from(&sheet);
    let mut wall = Mark::new(Tool::Wire, [0., 0.], [1000., 0.]);
    wall.sheet.clone_from(&walls_sheet);
    let mut wire = Mark::new(Tool::Wire, [0., 300.], [400., 300.]);
    wire.sheet.clone_from(&sheet);
    studio.marks = vec![outlet, wall, wire];
    let (symbols, wires, walls) = studio.wiring_targets();
    assert_eq!((symbols.len(), wires.len(), walls.len()), (1, 1, 1));
    assert_eq!(symbols[0].name, "Uttag");
    studio.path_points = vec![[0., 300.], [0., 100.], [90., 100.]];
    studio.finish_wire();
    assert_eq!(studio.marks.len(), 5);
    assert!(studio.marks[3..].iter().all(|mark| mark.tool == Tool::Wire));
}

#[test]
fn pen_width_and_fill_follow_the_object() {
    let mut square = Mark::new(Tool::Path, [0., 0.], [0., 0.]);
    square.segments = vec![[[0., 0.], [10., 0.]], [[10., 0.], [10., 10.]], [[10., 10.], [0., 10.]], [[0., 10.], [0., 0.]]];
    assert_eq!(closed_outline(&square).map(|outline| outline.len()), Some(4));
    let mut open = square.clone();
    open.segments.pop();
    assert!(closed_outline(&open).is_none());
    assert_eq!(closed_outline(&Mark::new(Tool::Circle, [0., 0.], [5., 0.])).map(|o| o.len()), Some(64));
    // A wide pen is written to the PDF and kept in the saved drawing.
    let mut wire = Mark::new(Tool::Wire, [0., 0.], [100., 0.]);
    wire.pen = 2.0;
    let pdf = String::from_utf8_lossy(&pdf::export([wire.clone()].iter())).into_owned();
    assert!(pdf.lines().any(|line| line.ends_with(" w") && line.split(' ').next().and_then(|n| n.parse::<f32>().ok()).is_some_and(|n| n > 0.5)), "{pdf}");
    let json = serde_json::to_string(&wire).unwrap();
    assert!(json.contains("\"pen\":2"));
    assert!(!serde_json::to_string(&Mark::new(Tool::Wire, [0., 0.], [1., 0.])).unwrap().contains("pen"));
}

#[test]
fn trim_to_point_intersection_and_boundary() {
    use commands::TrimMode;
    let lines = || {
        vec![Mark::new(Tool::Wire, [0., 0.], [10., 0.]), Mark::new(Tool::Wire, [20., -5.], [20., 5.])]
    };
    // TRIMINT: the horizontal line is extended to the vertical one's line.
    let mut studio = Studio { marks: lines(), trim_mode: TrimMode::Intersection, ..Studio::default() };
    assert_eq!(studio.trim_step(None, Pos2::new(5., 0.), false, 1.0), Ok(false));
    assert_eq!(studio.trim_step(Some(Pos2::new(5., 0.)), Pos2::new(20., 4.), false, 1.0), Ok(true));
    assert_eq!((studio.marks[0].start, studio.marks[0].end), ([0., 0.], [20., 0.]));
    assert_eq!((studio.marks[1].start, studio.marks[1].end), ([20., 0.], [20., 5.]));
    // TRIMTO: the boundary stays; the clicked line stops at it.
    let mut studio = Studio { marks: lines(), trim_mode: TrimMode::Boundary, ..Studio::default() };
    studio.marks[0].end = [30., 0.];
    assert_eq!(studio.trim_step(Some(Pos2::new(20., 3.)), Pos2::new(25., 0.), false, 1.0), Ok(true));
    assert_eq!((studio.marks[0].start, studio.marks[0].end), ([20., 0.], [30., 0.]));
    assert_eq!(studio.marks[1].start, [20., -5.]);
    // TRIM: keep the left end, new end where the second click projects.
    let mut studio = Studio { marks: lines(), trim_mode: TrimMode::ToPoint, ..Studio::default() };
    assert_eq!(studio.trim_step(Some(Pos2::new(1., 0.)), Pos2::new(6., 3.), false, 1.0), Ok(true));
    assert_eq!(studio.marks[0].end, [6., 0.]);
    assert_eq!(commands::parse("TRIMINT"), Some(vec![commands::Action::Trim(TrimMode::Intersection)]));
}

#[test]
fn parts_insert_scaled_rotated_in_rows_and_rings() {
    let line = || Mark::new(Tool::Wire, [100., 50.], [110., 50.]);
    // PART: the lower left corner lands on the picked point, scaled 2 and turned 90 degrees.
    let mut studio = Studio::default();
    studio.begin_part(vec![line()], commands::PartLayout::Single);
    assert!(studio.number_dialog.is_some());
    studio.number_dialog = None;
    studio.apply_numbers(NumberKind::Part(commands::PartLayout::Single), &[2.0, 90.0]);
    assert_eq!(studio.tool, Some(Tool::BasePoint));
    let (marks, _, values) = studio.pending_part.take().unwrap();
    studio.place_part(marks, commands::PartLayout::Single, &values, Pos2::new(0., 0.));
    let placed = &studio.marks[0];
    assert!(placed.start[0].abs() < 1e-3 && placed.start[1].abs() < 1e-3);
    assert!(placed.end[0].abs() < 1e-3 && (placed.end[1] + 20.0).abs() < 1e-3, "{:?}", placed.end);
    // PARY: 3 columns and 2 rows; rows go upwards on paper.
    let mut studio = Studio::default();
    studio.begin_part(vec![line()], commands::PartLayout::Rows);
    let (marks, _, _) = studio.pending_part.take().unwrap();
    studio.place_part(marks, commands::PartLayout::Rows, &[1.0, 0.0, 3.0, 2.0, 30.0, 40.0], Pos2::ZERO);
    assert_eq!(studio.marks.len(), 6);
    assert_eq!(studio.marks[5].start, [60., -40.]);
    // CPARY: placed once, then the ring waits for its centre.
    let mut studio = Studio::default();
    studio.begin_part(vec![line()], commands::PartLayout::Ring);
    let (marks, _, _) = studio.pending_part.take().unwrap();
    studio.place_part(marks, commands::PartLayout::Ring, &[1.0, 0.0, 4.0], Pos2::new(50., 0.));
    assert_eq!(studio.tool, Some(Tool::BasePoint));
    let (kind, _) = studio.pending_transform.take().unwrap();
    studio.transform_about(kind, &[4.0], Pos2::ZERO);
    assert_eq!(studio.marks.len(), 4);
}

#[test]
fn matrix_copy_numeric_edit_and_revisions() {
    let ctx = egui::Context::default();
    let mut studio = Studio { marks: vec![Mark::new(Tool::Wire, [0., 0.], [10., 0.])], ..Studio::default() };
    studio.set_selection(vec![0]);
    studio.apply_numbers(NumberKind::Matrix, &[2.0, 3.0, 50.0, 20.0]);
    assert_eq!(studio.marks.len(), 6);
    assert_eq!(studio.marks[5].start, [40., 50.]);
    studio.apply_numbers(NumberKind::Edit(0), &[5.0, 5.0, 25.0, 5.0]);
    assert_eq!((studio.marks[0].start, studio.marks[0].end), ([5., -5.], [25., -5.]));
    let mut cloud = Mark::new(Tool::Path, [0., 0.], [0., 0.]);
    cloud.segments = geometry::revision_cloud(Pos2::ZERO, Pos2::new(90., 60.), 30.0)
        .iter()
        .map(|[p, q]| [(*p).into(), (*q).into()])
        .collect();
    cloud.text = REVISION_TAG.into();
    studio.marks.push(cloud);
    studio.run_command(&ctx, "|RNEW;");
    assert_eq!(studio.revision, 1);
    studio.run_command(&ctx, "|RMOLNERASE;");
    assert_eq!(studio.marks.len(), 6);
}

#[test]
fn frames_go_on_their_own_sheet_and_layers_load() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    let name = symbol_library::frame_files()
        .map(|(name, _)| name)
        .find(|name| name.eq_ignore_ascii_case("Stående A3.FCT"))
        .expect("packed frame");
    studio.insert_frame(name, false);
    let frame = sheets::label(1, FRAME_SHEET);
    let count = studio.marks.iter().filter(|mark| mark.sheet == frame).count();
    assert!(count > 10, "{count} frame objects");
    assert!(!studio.sheet_names().iter().any(|sheet| sheet == FRAME_SHEET));
    studio.insert_frame(name, true);
    assert_eq!(studio.marks.len(), 2 * count, "added beside the first");
    studio.insert_frame(name, false);
    assert_eq!(studio.marks.len(), count, "replaced");
    studio.run_command(&ctx, "|RAMERASE;");
    assert!(studio.marks.is_empty());
    studio.run_command(&ctx, "|instbladupdm;#Ritramar\\IWizard\\Lager\\Larm.lyr;");
    assert!(studio.status.starts_with("Lager inlästa"), "{}", studio.status);
}


#[test]
fn documents_keep_notes_and_old_files_still_open() {
    let old = br#"[{"tool":"Wire","start":[0,0],"end":[20,0]}]"#;
    let document = Document::read(old).unwrap();
    assert_eq!((document.marks.len(), document.notes.as_str()), (1, ""));
    let saved = serde_json::to_vec(&Document {
        marks: document.marks,
        notes: "Kontrollera jordfelsbrytare".into(),
        revision: 2,
        active_sheet: "01 Belysning".into(),
        easyel_data: Vec::new(),
        indexed_pages: Default::default(),
    })
    .unwrap();
    let reopened = Document::read(&saved).unwrap();
    assert_eq!(reopened.notes, "Kontrollera jordfelsbrytare");
    assert_eq!((reopened.revision, reopened.active_sheet.as_str()), (2, "01 Belysning"));
}

#[test]
fn legend_shows_each_symbol_once_with_its_name() {
    let mut imported = Mark::new(Tool::ImportedSymbol, [100., 100.], [100., 100.]);
    imported.text = "UttagN · Dubbeluttag".into();
    imported.segments = vec![[[-5., 0.], [5., 0.]]];
    let studio = Studio {
        marks: vec![
            Mark::new(Tool::Outlet, [0., 0.], [0., 0.]),
            Mark::new(Tool::Outlet, [50., 0.], [50., 0.]),
            imported,
        ],
        ..Studio::default()
    };
    let legend = studio.legend_marks(Pos2::new(500., 500.));
    let texts: Vec<&str> = legend.iter().filter(|mark| mark.tool == Tool::Text).map(|mark| mark.text.as_str()).collect();
    assert_eq!(texts, ["Symbolförklaring", "Uttag", "UttagN · Dubbeluttag"]);
    assert_eq!(legend.len(), 5);
}

#[test]
fn walls_rooms_and_doors_menu() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    studio.run_command(&ctx, "|RUM;");
    assert_eq!(studio.tool, Some(Tool::Room));
    studio.run_command(&ctx, "|dorr;");
    assert!(studio.door_dialog.is_some());
    assert_eq!(
        commands::parse("|DORRM;#Symbol\\Byggel\\Bygg\\Haltagning$450.fcw;"),
        Some(vec![commands::Action::Insert { file: "#Symbol\\Byggel\\Bygg\\Haltagning$450.fcw".into(), variant: 1 }])
    );
}

#[test]
fn text_with_ring_and_symbol_labels() {
    let ctx = egui::Context::default();
    let mut studio = Studio { marks: vec![Mark::new(Tool::Outlet, [100., 100.], [100., 100.])], ..Studio::default() };
    studio.run_command(&ctx, "|TBALLINST;");
    assert_eq!(studio.tool, Some(Tool::TextBall));
    studio.text_dialog = Some(TextDialog { anchor: [0., 0.], existing: None, value: "K1".into(), frame: TextFrame::Ball });
    let dialog = studio.text_dialog.take().unwrap();
    studio.commit_text(dialog);
    assert_eq!(studio.marks.len(), 3, "text and its ring");
    assert!(studio.marks[2].tool == Tool::Circle);
    studio.commit_text(TextDialog { anchor: [115., 105.], existing: None, value: "U1".into(), frame: TextFrame::SymbolLabel(0) });
    assert_eq!(studio.marks[0].labels[0].text, "U1");
    assert_eq!(studio.marks[0].labels[0].start, [15., 5.], "relative to the symbol");
    assert_eq!(commands::parse("|INSTMARKSYM;"), Some(vec![commands::Action::Tool(Tool::MarkSymbol)]));
    assert_eq!(commands::parse("|ELASAVE;"), Some(vec![commands::Action::Backup]));
}

#[test]
fn title_block_rescale_masks_and_file_search() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    let frame = symbol_library::frame_files()
        .map(|(name, _)| name)
        .find(|name| name.eq_ignore_ascii_case("IWizard/Extra/A3 (med vikmarkeringar).FCT"))
        .unwrap();
    studio.insert_frame(frame, false);
    let fields = studio.title_block_fields();
    let scale = fields.iter().find(|(caption, ..)| caption == "SKALA").unwrap();
    assert_eq!(scale.1, "1:1", "the head's own value under SKALA");
    studio.apply_title_block(&[("SKALA".into(), "1:50".into()), ("RITAD AV".into(), "AB".into())]);
    let fields = studio.title_block_fields();
    assert_eq!(fields.iter().find(|(caption, ..)| caption == "SKALA").unwrap().1, "1:50");
    assert_eq!(fields.iter().find(|(caption, ..)| caption == "RITAD AV").unwrap().1, "AB");
    // On another sheet the texts are that sheet's own, over the common ones.
    let common = studio.marks.len();
    let kraft = sheets::label(sheets::split(&studio.active_sheet()).0, "Kraft");
    studio.active_sheet = kraft.clone();
    assert!(studio.title_block_fields().iter().all(|(_, value, ..)| value.is_empty()));
    studio.apply_title_block(&[("RITAD AV".into(), "CD".into())]);
    assert_eq!(studio.marks.len(), common + 1);
    let own = studio.marks.last().unwrap();
    assert_eq!((own.sheet.as_str(), own.text.as_str(), own.style.as_str()), (kraft.as_str(), "CD", "rithvd:RITAD AV"));
    assert_eq!(studio.covered_head_texts(), vec![own.start]);
    assert_eq!(studio.title_block_fields().iter().find(|(caption, ..)| caption == "RITAD AV").unwrap().1, "CD");

    let mut outlet = Mark::new(Tool::ImportedSymbol, [10., 10.], [10., 10.]);
    outlet.segments = vec![[[0., 0.], [4., 0.]]];
    outlet.text = "UttagN".into();
    let mut studio = Studio { marks: vec![outlet], ..Studio::default() };
    studio.apply_numbers(NumberKind::RescaleSymbols, &[2.0]);
    assert_eq!(studio.marks[0].segments[0][1], [8., 0.]);
    assert_eq!(studio.marks[0].start, [10., 10.]);

    let mut mask = Mark::new(Tool::Path, [0., 0.], [0., 0.]);
    mask.fills = vec![vec![[0., 0.], [5., 0.], [5., 5.]]];
    mask.style = "mask".into();
    let shapes = geometry::shapes(&mask);
    assert_eq!((shapes.fills.len(), shapes.masks.len()), (0, 1));
    assert!(String::from_utf8_lossy(&pdf::export([&mask].into_iter())).contains("1 g f 0 0 0 rg"));

    let folder = std::env::temp_dir().join(format!("easycraftel-find-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut text = Mark::new(Tool::Text, [0., 0.], [10., -5.]);
    text.text = "Kök".into();
    std::fs::write(folder.join("a.json"), serde_json::to_vec(&vec![text]).unwrap()).unwrap();
    std::fs::write(folder.join("b.json"), b"[]").unwrap();
    let hits = Studio::find_in_files(&folder, "kök");
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(hits.len(), 1);
    assert!(hits[0].0.ends_with("a.json"));
    studio.run_command(&ctx, "|ISNAP;");
    assert!(studio.snap_keep);
}

#[test]
fn trunk_wires_are_thick_and_switch_back() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    studio.run_command(&ctx, "STAMLEDNING");
    assert_eq!((studio.tool, studio.line_style.as_str()), (Some(Tool::Wire), TRUNK));
    studio.run_command(&ctx, "LEDNING");
    assert_eq!((studio.tool, studio.line_style.as_str()), (Some(Tool::Wire), ""));
    studio.run_command(&ctx, "INSTSTAM");
    assert_eq!(studio.tool, Some(Tool::TrunkToggle));
    let mut trunk = Mark::new(Tool::Wire, [0., 0.], [100., 0.]);
    trunk.style = TRUNK.into();
    let pdf = String::from_utf8_lossy(&pdf::export([trunk].iter())).into_owned();
    assert!(pdf.contains("1.50 w") && pdf.contains("0.50 w [] 0 d"));
    let mut dashed = Mark::new(Tool::Wire, [0., 0.], [100., 0.]);
    dashed.style = "dash".into();
    assert!(String::from_utf8_lossy(&pdf::export([dashed].iter())).contains("[3 1.5] 0 d"));
}

#[test]
fn channels_areas_and_list_texts() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    studio.run_command(&ctx, "|instkanal;");
    assert_eq!(studio.channel_dialog.as_ref().map(|dialog| dialog.width), Some(200.0));
    studio.channel_dialog = None;
    let ladder = channel_mark_of(&[Pos2::new(0., 0.), Pos2::new(1000., 0.)], 200.0, 0).unwrap();
    assert!(ladder.segments.len() > 6, "{}", ladder.segments.len());
    studio.apply_numbers(NumberKind::Channel, &[80.0, 50.0]);
    assert_eq!((studio.tool, studio.channel_size), (Some(Tool::Channel), [80.0, 50.0]));
    let channel = channel_mark(&[Pos2::new(0., 0.), Pos2::new(200., 0.)], 80.0).unwrap();
    assert_eq!(channel.segments.len(), 4);
    // A new channel starts at the end of one already drawn.
    studio.marks.push(channel.clone());
    assert_eq!(studio.channel_join(Pos2::new(230., 20.), 80.0), Some(Pos2::new(200., 0.)));
    assert_eq!(studio.channel_join(Pos2::new(100., 300.), 80.0), None);
    studio.marks.clear();
    let area = area_mark(&[[0., 0.], [100., 0.], [100., 50.]]).unwrap();
    assert_eq!((area.segments.len(), area.fills[0].len(), area.style.as_str()), (3, 3, AREA));
    assert!(String::from_utf8_lossy(&pdf::export([area].iter())).contains("0.85 g"));
    assert!(area_mark(&[[0., 0.], [1., 1.]]).is_none());
    studio.run_command(&ctx, "|OMRADE;");
    assert_eq!(studio.area_dialog, Some(AreaSettings::default()));
    studio.area_dialog = None;
    let corners = [[0., 0.], [1000., 0.], [1000., 1000.], [0., 1000.]];
    let colored = area_mark_with(&corners, &AreaSettings { color: 158, ..AreaSettings::default() }).unwrap();
    assert_eq!((colored.style.as_str(), colored.color), (AREA, Some(fastcad_color(158))));
    let hatched = area_mark_with(&corners, &AreaSettings { fill: AreaFill::Hatched, ..AreaSettings::default() }).unwrap();
    assert!(hatched.segments.len() > 8 && hatched.fills.is_empty());
    let line = AreaSettings { fill: AreaFill::Line, width: 100.0, gap: 20.0, ..AreaSettings::default() };
    let band = area_mark_with(&corners, &line).unwrap();
    let corner = Vec2::from(band.start);
    assert!((corner - Vec2::new(70.0, 70.0)).length() < 0.1, "{corner:?}");
    assert_eq!(band.pen, 100.0);
    // Clicked the other way round: the line goes outside.
    let outside = area_mark_with(&corners, &AreaSettings { clockwise: false, ..line }).unwrap();
    assert!((Vec2::from(outside.start) - Vec2::new(-70.0, -70.0)).length() < 0.1);
    for (command, tool) in [("|ERASEBMP;", Tool::MaskBox), ("|TLIST;", Tool::FillText)] {
        studio.run_command(&ctx, command);
        assert_eq!(studio.tool, Some(tool));
    }
}

#[test]
fn lists_are_filled_in_row_by_row() {
    let mut studio = Studio::default();
    studio.insert_symbol("#Symbol\\Listor\\Gruppfrt\\Gruppförteckning 2", 1);
    let mut list = Mark::new(Tool::ImportedSymbol, [100., 100.], [100., 100.]);
    list.segments.clone_from(&studio.symbol_segments);
    list.labels.clone_from(&studio.symbol_labels);
    studio.marks.push(list);
    studio.open_list_fill(0, 1);
    let fill = studio.list_fill.clone().unwrap();
    assert_eq!(fill.headers, ["Grupp", "Gruppen omfattar", "Säkring", "Area", "Överlast"]);
    assert_eq!(fill.values, vec![String::new(); 5]);
    let row = |values: &[&str]| values.iter().map(|value| value.to_string()).collect::<Vec<_>>();
    studio.write_list_row(0, 1, &row(&["F11", "MANÖVER", "10A", "1,5", ""]));
    studio.write_list_row(0, 2, &row(&["F12", "MANÖVER", "10A", "1,5", ""]));
    studio.write_list_row(0, 3, &row(&["QF1", "MOTOR BANA 1", "6A", "1,5", ""]));
    let (xs, ys) = Studio::list_grid(&studio.marks[0]).unwrap();
    let read = |studio: &Studio, row: usize| Studio::list_row(&studio.marks[0], &xs, &ys, row);
    assert_eq!(read(&studio, 2), row(&["F12", "MANÖVER", "10A", "1,5", ""]));
    // Writing again replaces the row's texts.
    studio.write_list_row(0, 2, &row(&["F12", "MANÖVER", "6A", "1,5", ""]));
    assert_eq!(read(&studio, 2)[2], "6A");
    // Infoga moves the rows below down; Ta bort moves them back up.
    studio.shift_list_rows(0, 2, true);
    assert_eq!(read(&studio, 2), vec![String::new(); 5]);
    assert_eq!(read(&studio, 3)[0], "F12");
    assert_eq!(read(&studio, 4)[0], "QF1");
    studio.shift_list_rows(0, 2, false);
    assert_eq!(read(&studio, 2)[0], "F12");
    assert_eq!(read(&studio, 3)[0], "QF1");
    assert_eq!(read(&studio, 0)[0], "Grupp", "the headers stay");
}

#[test]
fn settings_pages_and_export_options() {
    use commands::SettingsPage;
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    for (command, page) in [
        ("|newopt;", SettingsPage::Drawing),
        ("|ELOPTIONS;", SettingsPage::General),
        ("|TOOLS;", SettingsPage::General),
        ("|CLIPOPT;", SettingsPage::General),
        ("|PDFOUTOPT;", SettingsPage::Pdf),
        ("|ACADOPT;", SettingsPage::Dxf),
    ] {
        studio.run_command(&ctx, command);
        assert_eq!(studio.settings_page, Some(page), "{command}");
    }
    let mut wire = Mark::new(Tool::Wire, [1000., 0.], [2000., 0.]);
    wire.sheet = "Plan 1 Kraft".into();
    let (dxf, _) = dxf::export_with(std::slice::from_ref(&wire), 0.001, true, false);
    assert!(dxf.contains("8\nPlan_1_Kraft\n10\n1\n"), "{dxf}");
    assert!(dxf::export(&[wire.clone()]).0.contains("8\n0\n10\n1000\n"));
    let pdf = pdf::export_with([wire].iter(), pdf::Options::new(true, 0.8));
    let pdf = String::from_utf8_lossy(&pdf);
    assert!(pdf.contains("0 0.45 0 RG") && pdf.contains("0.80 w"));
    let text = Studio { settings: Settings { text_height: 5.0, ..Settings::default() }, ..Studio::default() };
    assert_eq!(text.settings.text_height, 5.0);
    let back: Settings = serde_json::from_str(r#"{"white_background":true}"#).unwrap();
    assert!(back.white_background && back.dxf_sheet_layers && back.text_height == 16.0);
}

#[test]
fn settings_window_draws_every_page() {
    use commands::SettingsPage;
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    for page in [SettingsPage::Drawing, SettingsPage::General, SettingsPage::Pdf, SettingsPage::Dxf] {
        studio.settings_page = Some(page);
        let _ = ctx.run(egui::RawInput::default(), |ctx| studio.settings_window(ctx));
        assert_eq!(studio.settings_page, Some(page));
    }
}

#[test]
fn junctions_colours_frames_and_design_mode() {
    let ctx = egui::Context::default();
    let mut studio = Studio {
        marks: vec![
            Mark::new(Tool::Junction, [10., 10.], [10., 10.]),
            Mark::new(Tool::Junction, [20., 10.], [20., 10.]),
            Mark::new(Tool::Junction, [500., 10.], [500., 10.]),
        ],
        ..Studio::default()
    };
    studio.run_command(&ctx, "|INSTBYTKOPPL;");
    let menu = &studio.context_menu.as_ref().unwrap().0;
    assert_eq!(menu.len(), JUNCTION_KINDS.len());
    let command = menu[1].command.clone();
    studio.context_menu = None;
    studio.run_command(&ctx, &command);
    assert_eq!((studio.tool, studio.junction_kind), (Some(Tool::JunctionSwap), 1));
    assert_eq!(studio.swap_junctions(egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(100., 100.))), 2);
    assert_eq!(studio.marks[0].style, JUNCTION_BOX);
    assert_eq!(geometry::shapes(&studio.marks[0]).circles.len(), 1);
    studio.junction_kind = 2;
    studio.swap_junctions(egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(100., 100.)));
    assert_eq!(studio.marks.len(), 1);

    studio.run_command(&ctx, "|elnewcolor;;");
    assert!(studio.color_dialog.is_some());
    studio.recolor_active_sheet(Some([255, 0, 0]));
    assert_eq!(studio.marks[0].color, Some([255, 0, 0]));
    let pdf = pdf::export_with(studio.marks.iter(), pdf::Options::new(true, 0.5));
    let _ = pdf;
    let mut line = Mark::new(Tool::Wire, [0., 0.], [10., 0.]);
    line.color = Some([255, 0, 0]);
    let pdf = String::from_utf8_lossy(&pdf::export_with([line.clone()].iter(), pdf::Options::new(true, 0.5))).into_owned();
    assert!(pdf.contains("1.000 0.000 0.000 RG"));
    let black = String::from_utf8_lossy(&pdf::export_with([line].iter(), pdf::Options::default())).into_owned();
    assert!(!black.contains("1.000 0.000 0.000 RG"));

    let frame = sheets::label(1, FRAME_SHEET);
    let mut left = Mark::new(Tool::Wire, [0., 0.], [400., 0.]);
    left.sheet.clone_from(&frame);
    let mut left2 = Mark::new(Tool::Wire, [0., 0.], [0., 300.]);
    left2.sheet.clone_from(&frame);
    let mut right = Mark::new(Tool::Wire, [1000., 0.], [1400., 0.]);
    right.sheet = frame;
    studio.marks = vec![right, left, left2];
    let areas = studio.frame_areas();
    assert_eq!(areas.len(), 2);
    assert!(areas[0].min.x < areas[1].min.x);
    studio.run_command(&ctx, "|RAMVAXLA;");
    assert_eq!(studio.fit_rect, Some(areas[1]));
    studio.run_command(&ctx, "|RAMVAXLA;");
    assert_eq!(studio.fit_rect, Some(areas[0]));

    studio.run_command(&ctx, "DM");
    assert!(studio.design_mode);
    studio.run_command(&ctx, "|OVNING;");
    assert!(studio.context_menu.as_ref().is_some_and(|(entries, _)| entries.iter().any(|entry| entry.command.contains("hus1.fcw"))));
    studio.context_menu = None;
    studio.run_command(&ctx, "|TBALLINSTFORKLARING;");
    assert_eq!((studio.tool, studio.ball_explanation), (Some(Tool::TextBall), true));
    studio.commit_text(TextDialog { anchor: [0., 0.], existing: None, value: "1".into(), frame: TextFrame::Ball });
    assert!(studio.text_dialog.as_ref().is_some_and(|dialog| dialog.anchor[0] > 0.0));
}

/// EasyCAD's Rita and Ändra commands that work on picked points.
impl Studio {
    /// A click (or right click, or none) at `point`; returns what to show meanwhile.
    fn cad_tool(&mut self, tool: Tool, clicked: bool, right_clicked: bool, zoom: f32, point: [f32; 2]) -> Vec<Mark> {
        let here = Pos2::from(point);
        let reach = 8.0 / zoom;
        let active = self.active_sheet();
        let editable = |mark: &Mark| mark.sheet.is_empty() || mark.sheet == active;
        match tool {
            Tool::Construct => {
                if clicked && self.path_points.last() != Some(&point) {
                    self.path_points.push(point);
                }
                let kind = self.construct;
                let mut points: Vec<Pos2> = self.path_points.iter().map(|p| Pos2::from(*p)).collect();
                let finish = match kind.points() {
                    Some(needed) => points.len() >= needed,
                    None => right_clicked,
                };
                if !finish {
                    points.push(here);
                }
                let marks = {
                    let all = &self.marks;
                    let circle = |p: Pos2| geometry::nearest_circle(all, &editable, p, reach);
                    let segment =
                        |p: Pos2| geometry::pick_segment(all, &editable, p, reach).map(|picked| picked.2);
                    let picks = geometry::construct::Picks { circle: &circle, segment: &segment };
                    self.construct_marks(&points, &picks)
                };
                if finish {
                    self.path_points.clear();
                    if marks.is_empty() {
                        self.status = "Det gick inte att rita med de punkterna".into();
                    } else {
                        self.checkpoint();
                        self.marks.extend(marks);
                    }
                } else {
                    return marks;
                }
            }
            Tool::RoundCorner | Tool::Offset if !clicked => {}
            Tool::RoundCorner => {
                let Some(picked) = geometry::pick_segment(&self.marks, &editable, here, reach) else {
                    self.status = "Ingen linje där".into();
                    return Vec::new();
                };
                let Some(&first) = self.path_points.first() else {
                    self.path_points.push(point);
                    return Vec::new();
                };
                self.path_points.clear();
                let Some(earlier) = geometry::pick_segment(&self.marks, &editable, first.into(), reach) else {
                    return Vec::new();
                };
                let Some((a, b, rounding)) =
                    geometry::construct::round_corner(earlier.2, picked.2, self.corner_size, self.corner_chamfer)
                else {
                    self.status = "Linjerna möts inte".into();
                    return Vec::new();
                };
                self.checkpoint();
                if self.corner_trim {
                    geometry::replace_segment(&mut self.marks, earlier, a);
                    geometry::replace_segment(&mut self.marks, picked, b);
                }
                if let Some(mut mark) = segments_mark(&rounding) {
                    mark.style.clone_from(&self.line_style);
                    self.marks.push(mark);
                }
            }
            Tool::Offset => {
                let Some(&first) = self.path_points.first() else {
                    if geometry::pick_segment(&self.marks, &editable, here, reach).is_some() {
                        self.path_points.push(point);
                    } else {
                        self.status = "Ingen linje där".into();
                    }
                    return Vec::new();
                };
                self.path_points.clear();
                if let Some(picked) = geometry::pick_segment(&self.marks, &editable, first.into(), reach) {
                    self.offset(picked, here);
                }
            }
            Tool::Split | Tool::InsertNode | Tool::TrimLength if !clicked => {}
            Tool::Split | Tool::InsertNode | Tool::TrimLength => {
                let Some(picked) = geometry::pick_segment(&self.marks, &editable, here, reach) else {
                    self.status = "Ingen linje där".into();
                    return Vec::new();
                };
                let (index, at, [a, b]) = picked;
                let on = geometry::closest_on_segment(here, [a, b]);
                match tool {
                    Tool::TrimLength => {
                        let (fixed, moving) = if here.distance(a) < here.distance(b) { (b, a) } else { (a, b) };
                        let new = fixed + (moving - fixed).normalized() * self.trim_length;
                        self.checkpoint();
                        let segment = if moving == a { [new, b] } else { [a, new] };
                        geometry::replace_segment(&mut self.marks, picked, segment);
                    }
                    Tool::InsertNode => {
                        let Some(at) = at else {
                            self.status = "Infoga nod fungerar på linjer ritade med Path/Linje".into();
                            return Vec::new();
                        };
                        self.checkpoint();
                        let mark = &mut self.marks[index];
                        let anchor = Pos2::from(mark.start);
                        let middle: [f32; 2] = (on - anchor).into();
                        let [p, q] = mark.segments[at];
                        mark.segments.splice(at..=at, [[p, middle], [middle, q]]);
                    }
                    _ => {
                        self.checkpoint();
                        let mut second = self.marks[index].clone();
                        let mark = &mut self.marks[index];
                        match at {
                            None => {
                                mark.end = on.into();
                                second.start = on.into();
                            }
                            Some(at) => {
                                let anchor = Pos2::from(mark.start);
                                let middle: [f32; 2] = (on - anchor).into();
                                let rest = mark.segments.split_off(at + 1);
                                mark.segments[at][1] = middle;
                                second.segments = std::iter::once([middle, (b - anchor).into()]).chain(rest).collect();
                            }
                        }
                        self.marks.push(second);
                        self.status = "Delad i två".into();
                    }
                }
            }
            Tool::DeleteNode if clicked => self.delete_node(here, reach),
            Tool::Cabinet => {
                if clicked {
                    self.path_points.push(point);
                }
                let mut corners = self.path_points.clone();
                if corners.is_empty() {
                    return Vec::new();
                }
                corners.push(point);
                let rect = egui::Rect::from_two_pos(corners[0].into(), corners[1].into());
                let outline = [rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom(), rect.left_top()];
                let mut mark = drawing_path(&outline.map(Into::into)).unwrap_or_else(|| Mark::new(Tool::Path, point, point));
                mark.style = "center".into();
                if self.path_points.len() < 2 {
                    return vec![mark];
                }
                self.path_points.clear();
                self.checkpoint();
                self.marks.push(mark);
                // The name ("+A1") at the upper left corner.
                let names: Vec<String> = self.marks.iter().filter(|mark| mark.tool == Tool::Text).map(|mark| mark.text.clone()).collect();
                let number = designations::next_free(names.iter().filter_map(|name| name.strip_prefix('+')), "A");
                self.text_dialog = Some(TextDialog {
                    anchor: [rect.min.x + 4.0, rect.min.y + self.settings.text_height + 4.0],
                    existing: None,
                    value: format!("+A{number}"),
                    frame: TextFrame::Plain,
                });
            }
            Tool::PartNumber | Tool::PartNumberErase if clicked => self.part_number_click(tool, here, reach),
            Tool::SetOrigin if clicked => {
                self.checkpoint();
                let shift = here.to_vec2();
                for mark in &mut self.marks {
                    geometry::transform(mark, &|p| p - shift, 1.0);
                }
                self.view_offset += shift * zoom;
                self.status = "Nytt origo".into();
                self.select_tool(Tool::Select);
            }
            Tool::BasePoint if clicked && self.pending_part.is_some() => {
                if let Some((marks, NumberKind::Part(layout), values)) = self.pending_part.take() {
                    self.place_part(marks, layout, &values, here);
                }
            }
            Tool::BasePoint if clicked => {
                if let Some((kind, values)) = self.pending_transform.take() {
                    self.transform_about(kind, &values, here);
                }
                self.select_tool(Tool::Select);
            }
            _ => {}
        }
        Vec::new()
    }

    /// What the Construct tool makes of `points`: circles as circles, everything else as a path.
    fn construct_marks(&self, points: &[Pos2], picks: &geometry::construct::Picks) -> Vec<Mark> {
        use geometry::construct::{self, Construct};
        let kind = self.construct;
        let Some(mut segments) = construct::build(kind, points, self.construct_value, picks) else {
            return Vec::new();
        };
        let circle_kind = matches!(
            kind,
            Construct::CircleTwoPoints
                | Construct::CircleThreePoints
                | Construct::CircleRadius
                | Construct::CircleDiameter
                | Construct::CircleTangentTwo
                | Construct::CircleTangentThree
                | Construct::Donut
        );
        if circle_kind {
            // The rings' points: each ring is 64 segments round.
            return segments
                .chunks(64)
                .filter_map(|ring| {
                    let (centre, radius) =
                        construct::circumcircle(ring[0][0], ring[ring.len() / 3][0], ring[2 * ring.len() / 3][0])?;
                    let mut mark = Mark::new(Tool::Circle, centre.into(), [centre.x + radius, centre.y]);
                    mark.style.clone_from(&self.line_style);
                    Some(mark)
                })
                .collect();
        }
        if self.construct_reverse {
            segments.reverse();
            for segment in &mut segments {
                segment.reverse();
            }
        }
        let Some(mut mark) = segments_mark(&segments) else {
            return Vec::new();
        };
        add_arrowheads(&mut mark, self.construct_arrows);
        mark.style.clone_from(&self.line_style);
        vec![mark]
    }

    /// Offset: moves the picked line (or its whole chain) `offset_distance` towards
    /// `side`, or adds the moved chain as a copy.
    fn offset(&mut self, picked: geometry::Picked, side: Pos2) {
        let (index, at, [a, b]) = picked;
        let along = b - a;
        let normal = Vec2::new(along.y, -along.x).normalized();
        let distance = if normal.dot(side - a) >= 0.0 { self.offset_distance } else { -self.offset_distance };
        self.checkpoint();
        if self.offset_mode == 0 || at.is_none() {
            let moved = [a + normal * distance, b + normal * distance];
            if self.offset_mode == 2 {
                self.marks.push(self.marks[index].clone());
                let last = self.marks.len() - 1;
                geometry::replace_segment(&mut self.marks, (last, at, [a, b]), moved);
            } else {
                geometry::replace_segment(&mut self.marks, picked, moved);
            }
            return;
        }
        let mark = &self.marks[index];
        let segments = absolute_segments(mark);
        // The chain's direction is that of the picked segment.
        let moved: Vec<[Pos2; 2]> = chains(&segments)
            .iter()
            .flat_map(|chain| {
                let offset = geometry::offset_polyline(chain, distance);
                offset.windows(2).map(|pair| [pair[0], pair[1]]).collect::<Vec<_>>()
            })
            .collect();
        let Some(mut new) = segments_mark(&moved) else {
            return;
        };
        new.sheet.clone_from(&mark.sheet);
        new.style.clone_from(&mark.style);
        new.color = mark.color;
        if self.offset_mode == 2 {
            self.marks.push(new);
        } else {
            self.marks[index] = new;
        }
    }

    /// Radera nod: the corner nearest `here` goes; its two lines become one.
    fn delete_node(&mut self, here: Pos2, reach: f32) {
        let found = self.marks.iter().enumerate().rev().find_map(|(index, mark)| {
            if mark.tool != Tool::Path || !self.on_active_sheet(mark) {
                return None;
            }
            absolute_segments(mark)
                .iter()
                .flatten()
                .find(|p| p.distance(here) <= reach)
                .map(|&vertex| (index, vertex))
        });
        let Some((index, vertex)) = found else {
            self.status = "Ingen nod där".into();
            return;
        };
        self.checkpoint();
        let mark = &mut self.marks[index];
        let anchor = Pos2::from(mark.start);
        let at = |p: [f32; 2]| (anchor + Vec2::from(p)).distance(vertex) < 1e-3;
        let ending = mark.segments.iter().position(|s| at(s[1]));
        let starting = mark.segments.iter().position(|s| at(s[0]));
        match (ending, starting) {
            (Some(i), Some(j)) if i != j => {
                mark.segments[i][1] = mark.segments[j][1];
                mark.segments.remove(j);
            }
            (Some(i), _) | (_, Some(i)) => {
                mark.segments.remove(i);
            }
            _ => {}
        }
        if mark.segments.is_empty() {
            self.marks.remove(index);
        }
        self.status = "Noden raderad".into();
    }

    /// FRONT/ABOVE/BELOW/BACK: later objects are drawn on top.
    fn draw_order(&mut self, step: i8) {
        let selection = self.selection();
        self.checkpoint();
        let picked: Vec<Mark> = selection.iter().map(|&index| self.marks[index].clone()).collect();
        let first = selection[0];
        let last = *selection.last().unwrap();
        for &index in selection.iter().rev() {
            self.marks.remove(index);
        }
        let place = match step {
            2 => self.marks.len(),
            -2 => 0,
            1 => (last + 2 - selection.len()).min(self.marks.len()),
            _ => first.saturating_sub(1),
        };
        let count = picked.len();
        self.marks.splice(place..place, picked);
        self.set_selection((place..place + count).collect());
        self.status = match step {
            2 => "Överst",
            1 => "Ett steg upp",
            -1 => "Ett steg ner",
            _ => "Underst",
        }
        .into();
    }

    /// CONNECT: the selected lines and paths become one path.
    fn connect_selection(&mut self) {
        let selection: Vec<usize> = self
            .selection()
            .into_iter()
            .filter(|&index| matches!(self.marks[index].tool, Tool::Path | Tool::Wire | Tool::Wall))
            .collect();
        if selection.len() < 2 {
            self.status = "Markera minst två linjer att sammanfoga".into();
            return;
        }
        let segments: Vec<[Pos2; 2]> =
            selection.iter().flat_map(|&index| absolute_segments(&self.marks[index])).collect();
        let Some(mut joined) = segments_mark(&segments) else {
            return;
        };
        let first = &self.marks[selection[0]];
        joined.sheet.clone_from(&first.sheet);
        joined.style.clone_from(&first.style);
        joined.color = first.color;
        self.checkpoint();
        for &index in selection.iter().rev() {
            self.marks.remove(index);
        }
        self.marks.push(joined);
        self.set_selection(vec![self.marks.len() - 1]);
        self.status = format!("{} objekt sammanfogade", selection.len());
    }

    /// SCALEXY, SCLCPY, ROTCPY, CARY: the numbers are kept until the base point is picked.
    /// Ledningsmarkering: conductors with N/PE, a code from the list, or a flag; size.
    fn wire_mark_window(&mut self, ctx: &egui::Context) {
        let Some(marking) = &mut self.wire_mark_dialog else {
            self.code_list_open = false;
            return;
        };
        let mut open = true;
        let (mut ok, mut cancel) = (false, false);
        let mut show_list = false;
        egui::Window::new("Ledningsmarkering").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.radio_value(&mut marking.mode, 0, "Ledningsmarkering");
                    ui.add_enabled_ui(marking.mode == 0, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Antal ledare:");
                            ui.add(egui::DragValue::new(&mut marking.conductors).range(1..=12));
                        });
                        ui.checkbox(&mut marking.show_n_pe, "Visa N och PE");
                        ui.add_enabled_ui(marking.show_n_pe, |ui| {
                            ui.horizontal(|ui| {
                                ui.radio_value(&mut marking.n_pe, 0, "N");
                                ui.radio_value(&mut marking.n_pe, 1, "PEN");
                            });
                            ui.horizontal(|ui| {
                                ui.radio_value(&mut marking.n_pe, 2, "PE");
                                ui.radio_value(&mut marking.n_pe, 3, "N + PE");
                            });
                        });
                    });
                    ui.radio_value(&mut marking.mode, 1, "Kodmarkering");
                    ui.add_enabled_ui(marking.mode == 1, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Kod:");
                            ui.add(egui::TextEdit::singleline(&mut marking.code).desired_width(60.0));
                            show_list = ui.button("Visa lista").clicked();
                        });
                    });
                    ui.radio_value(&mut marking.mode, 2, "Flagga");
                    ui.add_enabled_ui(marking.mode == 2, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Text:");
                            ui.text_edit_singleline(&mut marking.flag);
                        });
                    });
                });
                ui.vertical(|ui| {
                    ui.label("Förhandsvisning");
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(160.0, 90.0), egui::Sense::hover());
                    let painter = ui.painter();
                    painter.rect_filled(rect, 0.0, Color32::WHITE);
                    let pen = Stroke::new(1.0_f32, Color32::BLACK);
                    let preview = wiring::Marking { size: 60.0, ..marking.clone() };
                    let centre = rect.center();
                    let (lines, text) = wiring::marking_lines(&preview, Pos2::ZERO, Vec2::X);
                    let gap = if preview.mode == 1 { wiring::code_gap(&preview) } else { 0.0 };
                    painter.line_segment([Pos2::new(rect.min.x + 8.0, centre.y), Pos2::new(centre.x - gap, centre.y)], pen);
                    painter.line_segment([Pos2::new(centre.x + gap, centre.y), Pos2::new(rect.max.x - 8.0, centre.y)], pen);
                    for [p, q] in lines {
                        painter.line_segment([centre + p.to_vec2(), centre + q.to_vec2()], pen);
                    }
                    if let Some((at, text)) = text {
                        painter.text(centre + at.to_vec2(), egui::Align2::LEFT_BOTTOM, text, egui::FontId::proportional(14.0), Color32::BLACK);
                    }
                    ui.label("Storlek/texthöjd");
                    ui.add(egui::DragValue::new(&mut marking.size).range(10.0..=5000.0).speed(5.0));
                    ui.horizontal(|ui| {
                        cancel = ui.button("Avbryt").clicked();
                        ok = ui.button("OK").clicked();
                    });
                });
            });
        });
        if show_list {
            self.code_list_open = true;
        }
        if self.code_list_open {
            let mut keep = true;
            let mut picked = None;
            egui::Window::new("Ledningar och kablar").open(&mut keep).collapsible(false).show(ctx, |ui| {
                ui.label("Tabell över ledningar och kablar");
                egui::Grid::new("codes").num_columns(3).striped(true).show(ui, |ui| {
                    ui.strong("Ny");
                    ui.strong("Gammal");
                    ui.strong("Beskrivning");
                    ui.end_row();
                    for (new, old, description) in wiring::CODES {
                        if ui.selectable_label(false, new).clicked() {
                            picked = Some(new);
                        }
                        ui.label(old);
                        ui.label(description);
                        ui.end_row();
                    }
                });
            });
            if let Some(code) = picked {
                if let Some(marking) = &mut self.wire_mark_dialog {
                    marking.code = code.to_string();
                }
                keep = false;
            }
            self.code_list_open = keep;
        }
        if ok {
            self.wire_marking = self.wire_mark_dialog.take().expect("open dialog");
            self.select_tool(Tool::WireMark);
        } else if cancel || !open {
            self.wire_mark_dialog = None;
        }
    }

    /// The wire piece nearest `point` (within `reach`): where on it and its direction.
    fn wire_at(&self, point: Pos2, reach: f32) -> Option<(Pos2, Vec2)> {
        self.marks
            .iter()
            .filter(|mark| matches!(mark.tool, Tool::Wire | Tool::Path) && self.on_active_sheet(mark))
            .flat_map(|mark| geometry::shapes(mark).segments)
            .map(|segment| (geometry::closest_on_segment(point, segment), segment))
            .map(|(foot, segment)| (foot.distance(point), foot, segment))
            .filter(|(distance, _, _)| *distance <= reach)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, foot, [a, b])| (foot, b - a))
    }

    /// The marking for a wire at `foot` going `along`, as one object.
    fn wire_marking_mark(&self, foot: Pos2, along: Vec2) -> Option<Mark> {
        let (lines, text) = wiring::marking_lines(&self.wire_marking, foot, along);
        if lines.is_empty() && text.is_none() {
            return None;
        }
        let mut mark = Mark::new(Tool::Path, foot.into(), foot.into());
        mark.segments = lines.iter().map(|[p, q]| [(*p - foot).into(), (*q - foot).into()]).collect();
        if let Some((at, text)) = text {
            let size = self.wire_marking.size;
            let start = at - foot;
            mark.labels.push(SymbolLabel {
                start: start.into(),
                end: (start + Vec2::new(text.chars().count() as f32 * size * 0.6, -size)).into(),
                text,
            });
        }
        Some(mark)
    }

    /// Ledningsmarkering: each click on a wire marks it there; codes break the wire.
    fn wire_mark_tool(&mut self, painter: &egui::Painter, origin: Pos2, zoom: f32, response: &egui::Response, point: [f32; 2]) {
        if response.secondary_clicked() {
            self.select_tool(Tool::Select);
            return;
        }
        let Some((foot, along)) = self.wire_at(Pos2::from(point), 12.0 / zoom) else {
            if response.clicked() {
                self.status = "Ingen ledning där".into();
            }
            return;
        };
        let Some(mark) = self.wire_marking_mark(foot, along) else { return };
        if !response.clicked() {
            paint_colored(painter, origin, zoom, &mark, pointer_ink());
            return;
        }
        self.checkpoint();
        if self.wire_marking.mode == 1 {
            let gap = (along.normalized()) * wiring::code_gap(&self.wire_marking);
            let active = self.active_sheet();
            let editable = |mark: &Mark| mark.sheet.is_empty() || mark.sheet == active;
            let mut after = self.marks.clone();
            if geometry::break_between(&mut after, &editable, foot - gap, foot + gap, 1.0) {
                self.marks = after;
            }
        }
        self.marks.push(mark);
    }

    /// Trappa: EasyEL's dialog with type, inner radius, step length, method and angle.
    fn stair_window(&mut self, ctx: &egui::Context) {
        let Some(settings) = &mut self.stair_dialog else {
            return;
        };
        let mut open = true;
        let (mut ok, mut cancel) = (false, false);
        egui::Window::new("Trappa").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.strong("Typ");
                    ui.horizontal(|ui| {
                        for (kind, label) in [(0, "Rak"), (1, "Svängd"), (2, "Cirkulär")] {
                            let (rect, response) = ui.allocate_exact_size(Vec2::new(44.0, 44.0), egui::Sense::click());
                            let painter = ui.painter();
                            painter.rect_filled(rect, 0.0, if settings.kind == kind { Color32::YELLOW } else { Color32::WHITE });
                            let preview = StairSettings { kind, radius: 6.0, tread: 6.0, angle: 90.0, first_and_last: false };
                            let (a, b) = (Pos2::new(-16.0, -16.0), Pos2::new(16.0, 16.0));
                            let (a, b) = if kind == 2 { (Pos2::new(-16.0, 16.0), Pos2::new(16.0, -16.0)) } else { (a, b) };
                            for [p, q] in stair_lines(&preview, &[a, b]) {
                                painter.line_segment([rect.center() + p.to_vec2(), rect.center() + q.to_vec2()], Stroke::new(1.0_f32, Color32::BLACK));
                            }
                            if response.on_hover_text(label).clicked() {
                                settings.kind = kind;
                            }
                        }
                    });
                    ui.strong("Metod");
                    ui.radio_value(&mut settings.first_and_last, true, "Första och sista trappsteget");
                    ui.radio_value(&mut settings.first_and_last, false, "Ange utrymmet som trappan ska få plats i");
                });
                ui.vertical(|ui| {
                    ui.strong("Inre radie");
                    ui.add_enabled(settings.kind == 2, egui::DragValue::new(&mut settings.radius).range(0.0..=10000.0).speed(10.0).prefix("Radie: "));
                    ui.strong("Trappsteg");
                    ui.add(egui::DragValue::new(&mut settings.tread).range(50.0..=2000.0).speed(5.0).prefix("Längd: "));
                    ui.strong("Vinkel");
                    ui.add_enabled_ui(settings.kind == 2, |ui| {
                        for angle in [90.0, 180.0, 270.0, 360.0] {
                            ui.radio_value(&mut settings.angle, angle, format!("{angle:.0}°"));
                        }
                    });
                });
            });
            ui.horizontal(|ui| {
                cancel = ui.button("Avbryt").clicked();
                ok = ui.button("OK").clicked();
            });
        });
        if ok {
            self.stairs = *settings;
            self.stair_dialog = None;
            self.select_tool(Tool::Stairs);
        } else if cancel || !open {
            self.stair_dialog = None;
        }
    }

    /// Kanalisation: EasyEL's dialog with type, width, preview and the wall lock.
    fn channel_window(&mut self, ctx: &egui::Context) {
        let Some(dialog) = &mut self.channel_dialog else {
            return;
        };
        let mut open = true;
        let (mut ok, mut cancel) = (false, false);
        egui::Window::new("Kanalisation").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.strong("Typ");
                    for (index, label) in CHANNEL_KINDS.iter().enumerate() {
                        ui.radio_value(&mut dialog.kind, index, *label);
                    }
                    ui.strong("Bredd");
                    for width in [100.0, 200.0, 300.0, 400.0, 600.0] {
                        ui.radio_value(&mut dialog.width, width, format!("{width:.0} mm"));
                    }
                    ui.horizontal(|ui| {
                        ui.label("Annan:");
                        ui.add(egui::DragValue::new(&mut dialog.width).range(10.0..=5000.0).speed(5.0));
                    });
                });
                ui.vertical(|ui| {
                    ui.strong("Förhandsvisning:");
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(170.0, 70.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 0.0, Color32::WHITE);
                    let scale = 18.0 / dialog.width.max(1.0);
                    let centre = [Pos2::new(-70.0 / scale, 0.0), Pos2::new(70.0 / scale, 0.0)];
                    for [p, q] in geometry::channel_kind(&centre, dialog.width, dialog.kind) {
                        let at = |p: Pos2| rect.center() + p.to_vec2() * scale;
                        ui.painter().line_segment([at(p), at(q)], Stroke::new(1.0_f32, Color32::BLACK));
                    }
                    ui.checkbox(&mut dialog.lock, "Lås mot vägg");
                    ui.horizontal(|ui| {
                        ui.label("Avstånd:");
                        ui.add(egui::DragValue::new(&mut dialog.distance).range(0.0..=5000.0).speed(5.0));
                    });
                    ui.label("Tips: Knappen INS slår på och av låsning mot vägg under ritandet.");
                });
            });
            ui.horizontal(|ui| {
                cancel = ui.button("Avbryt").clicked();
                ok = ui.button("OK").clicked();
            });
        });
        if ok {
            let dialog = self.channel_dialog.take().expect("open dialog");
            self.channel_kind = dialog.kind;
            self.channel_unlocked = !dialog.lock;
            self.channel_size = [dialog.width.max(1.0), dialog.distance.max(0.0)];
            self.select_tool(Tool::Channel);
        } else if cancel || !open {
            self.channel_dialog = None;
        }
    }

    /// Skåplayout: the cabinet, mounting plate, ducts, terminals and extra ducts; the
    /// cabinet shows grey in the drawing while the dialog is up.
    fn cabinet_window(&mut self, ctx: &egui::Context) {
        let Some(form) = &mut self.cabinet_dialog else {
            return;
        };
        let mut open = true;
        let (mut draw, mut cancel) = (false, false);
        let number = |ui: &mut egui::Ui, value: &mut f32| {
            ui.add(egui::DragValue::new(value).range(0.0..=100000.0).speed(1.0));
        };
        egui::Window::new("Skåplayout").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            let cabinet = &mut form.cabinet;
            ui.horizontal(|ui| {
                ui.group(|ui| {
                    egui::Grid::new("cabinet").num_columns(2).show(ui, |ui| {
                        ui.strong("Skåpet");
                        ui.end_row();
                        ui.label("Höjd");
                        number(ui, &mut cabinet.height);
                        ui.end_row();
                        ui.label("Bredd");
                        number(ui, &mut cabinet.width);
                        ui.end_row();
                        ui.label("Plac.");
                        if ui.text_edit_singleline(&mut form.place).changed() {
                            let parts: Vec<f32> = form.place.split(',').filter_map(|part| part.trim().parse().ok()).collect();
                            if let [x, y] = parts[..] {
                                cabinet.at = [x, y];
                            }
                        }
                        ui.end_row();
                    });
                });
                ui.group(|ui| {
                    ui.vertical(|ui| {
                        ui.checkbox(&mut cabinet.front, "Rita Front");
                        ui.label("Monteringsplåt mindre än skåp");
                        egui::Grid::new("plate").show(ui, |ui| {
                            ui.label("Höjd");
                            number(ui, &mut cabinet.plate[0]);
                            ui.end_row();
                            ui.label("Bredd");
                            number(ui, &mut cabinet.plate[1]);
                            ui.end_row();
                        });
                    });
                });
            });
            ui.horizontal(|ui| {
                ui.group(|ui| {
                    egui::Grid::new("ducts").num_columns(3).show(ui, |ui| {
                        ui.strong("Kabelkanaler");
                        ui.label("");
                        ui.strong("Indrag från kant");
                        ui.end_row();
                        for (index, side) in ["Övre", "Vänster", "Höger", "Nedre"].into_iter().enumerate() {
                            ui.label(side);
                            number(ui, &mut cabinet.ducts[index]);
                            number(ui, &mut cabinet.insets[index]);
                            ui.end_row();
                        }
                    });
                });
                ui.group(|ui| {
                    ui.vertical(|ui| {
                        ui.strong("Allmänna plintar");
                        for (terminals, label) in cabinet::Terminals::ALL {
                            ui.radio_value(&mut cabinet.terminals, terminals, label);
                        }
                        ui.horizontal(|ui| {
                            ui.label("Plats:");
                            number(ui, &mut cabinet.room);
                        });
                    });
                });
            });
            ui.group(|ui| {
                ui.strong("Extra kabelkanaler");
                ui.horizontal(|ui| {
                    egui::Grid::new("extra").show(ui, |ui| {
                        ui.label("Mellanrum");
                        ui.label("Höjd");
                        ui.label("Längd");
                        ui.end_row();
                        number(ui, &mut form.extra.gap);
                        number(ui, &mut form.extra.height);
                        ui.add_enabled_ui(form.extra.span != cabinet::Span::Full, |ui| number(ui, &mut form.extra.length));
                        ui.end_row();
                    });
                    ui.vertical(|ui| {
                        ui.radio_value(&mut form.extra.span, cabinet::Span::Full, "Hel kanal");
                        ui.radio_value(&mut form.extra.span, cabinet::Span::Left, "Vänster");
                        ui.radio_value(&mut form.extra.span, cabinet::Span::Right, "Höger");
                    });
                });
                ui.horizontal(|ui| {
                    egui::ScrollArea::vertical().max_height(90.0).min_scrolled_width(260.0).show(ui, |ui| {
                        for (index, extra) in cabinet.extra.iter().enumerate() {
                            if ui.selectable_label(form.picked == Some(index), extra.describe(index)).clicked() {
                                form.picked = Some(index);
                                form.extra = *extra;
                            }
                        }
                    });
                    ui.vertical(|ui| {
                        if ui.button("Lägg till").clicked() {
                            cabinet.extra.push(form.extra);
                        }
                        if let Some(index) = form.picked.filter(|&index| index < cabinet.extra.len()) {
                            if ui.button("Ändra").clicked() {
                                cabinet.extra[index] = form.extra;
                            }
                            if ui.button("Ta bort").clicked() {
                                cabinet.extra.remove(index);
                                form.picked = None;
                            }
                        }
                    });
                });
            });
            ui.horizontal(|ui| {
                ui.label("Skala");
                ui.add(egui::DragValue::new(&mut cabinet.scale).range(0.001..=100.0).speed(0.01));
                cancel = ui.button("Avbryt").clicked();
                draw = ui.button("OK").clicked();
            });
        });
        if draw {
            if let Some(form) = self.cabinet_dialog.take() {
                self.commit_cabinet(form);
            }
        } else if cancel || !open {
            self.cabinet_dialog = None;
        }
    }

    /// Normcentral (SKAPNORM): rows of modules, outer size, rail spacing, scale and
    /// doors; OK places it like a symbol.
    fn normcentral_window(&mut self, ctx: &egui::Context) {
        let Some(board) = &mut self.normcentral_dialog else {
            return;
        };
        let mut open = true;
        let (mut ok, mut cancel) = (false, false);
        egui::Window::new("Normcentral").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.group(|ui| {
                        ui.strong("Antal moduler");
                        ui.text_edit_singleline(&mut board.modules);
                        ui.label("Ange antal moduler. Formatet är:\nrader * moduler + rader * moduler osv");
                        ui.label("Exempel:  6    2*18    3*18+3*18");
                        if board.rails().is_none() {
                            ui.colored_label(Color32::RED, "Antal moduler går inte att läsa");
                        }
                    });
                    ui.horizontal_top(|ui| {
                        ui.group(|ui| {
                            ui.strong("Yttermått");
                            ui.radio_value(&mut board.approximate, true, "Ungefärliga");
                            ui.radio_value(&mut board.approximate, false, "Fast mått:");
                            ui.add_enabled_ui(!board.approximate, |ui| {
                                ui.horizontal(|ui| {
                                    ui.add(egui::DragValue::new(&mut board.size[0]).range(50.0..=3000.0));
                                    ui.label("×");
                                    ui.add(egui::DragValue::new(&mut board.size[1]).range(50.0..=3000.0));
                                });
                                ui.checkbox(&mut board.arrows, "Skapa måttpilar");
                            });
                        });
                        ui.group(|ui| {
                            ui.strong("Placering");
                            ui.horizontal(|ui| {
                                ui.label("C-C för DIN-skenor:");
                                ui.add(egui::DragValue::new(&mut board.rail_pitch).range(50.0..=500.0));
                            });
                            for (label, value, default) in
                                [("Ange avstånd från topp:", &mut board.top, 130.0), ("Ange avstånd från sida:", &mut board.side, 50.0)]
                            {
                                ui.horizontal(|ui| {
                                    let mut on = value.is_some();
                                    if ui.checkbox(&mut on, label).changed() {
                                        *value = on.then_some(default);
                                    }
                                    let mut number = value.unwrap_or(default);
                                    if ui.add_enabled(on, egui::DragValue::new(&mut number).range(0.0..=2000.0)).changed() {
                                        *value = Some(number);
                                    }
                                });
                            }
                        });
                    });
                    ui.horizontal_top(|ui| {
                        ui.group(|ui| {
                            ui.strong("Skala");
                            ui.horizontal(|ui| {
                                ui.label("1:");
                                ui.add(egui::DragValue::new(&mut board.scale).range(1.0..=100.0));
                                ui.label("Normalt är 1:10");
                            });
                        });
                        ui.group(|ui| {
                            ui.strong("Dörr");
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut board.door_left, "Vänster sida");
                                ui.checkbox(&mut board.door_right, "Höger sida");
                            });
                        });
                    });
                });
                ui.vertical(|ui| {
                    ui.strong("Utseende");
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(170.0, 150.0), egui::Sense::hover());
                    let painter = ui.painter_at(rect);
                    painter.rect_filled(rect, 0.0, Color32::WHITE);
                    let preview = cabinet::Normcentral { scale: 1.0, at: [0.0, 0.0], ..board.clone() };
                    let [w, h] = preview.outer();
                    let scale = ((rect.width() - 30.0) / w).min((rect.height() - 20.0) / h);
                    let to = |p: [f32; 2]| rect.center() + (Vec2::from(p) - Vec2::new(w, h) / 2.0) * scale;
                    for [a, b] in preview.lines() {
                        painter.line_segment([to(a), to(b)], Stroke::new(1.0_f32, Color32::BLACK));
                    }
                });
            });
            ui.horizontal(|ui| {
                cancel = ui.button("Avbryt").clicked();
                ok = ui.add_enabled(board.rails().is_some(), egui::Button::new("OK")).clicked();
            });
        });
        if !open || cancel {
            self.normcentral_dialog = None;
        } else if ok {
            if let Some(board) = self.normcentral_dialog.take() {
                self.place_normcentral(&board);
                self.normcentral = Some(board);
            }
        }
    }

    /// The board as a symbol to place, with its måttpilar when the size is fixed.
    fn place_normcentral(&mut self, board: &cabinet::Normcentral) {
        let board_here = cabinet::Normcentral { at: [0.0, 0.0], ..board.clone() };
        let mut segments = board_here.lines();
        let mut labels = Vec::new();
        let style = geometry::DimStyle::sized(25.0 / board.scale.max(0.001));
        for [a, b, place] in board_here.dimensions() {
            let Some(mut mark) = geometry::dimension(geometry::DimKind::Linear, a.into(), b.into(), place.into(), &style) else {
                continue;
            };
            // The board is drawn 1:scale: the texts give the real size.
            for label in &mut mark.labels {
                if let Ok(value) = label.text.parse::<f32>() {
                    label.text = format!("{}", (value * board.scale).round());
                }
            }
            let shapes = geometry::shapes(&mark);
            segments.extend(shapes.segments.iter().map(|[a, b]| [[a.x, a.y], [b.x, b.y]]));
            for (at, height, text) in &shapes.texts {
                let width = text.chars().count() as f32 * height * 0.6;
                labels.push(SymbolLabel { start: [at.x, at.y], end: [at.x + width, at.y - height], text: text.clone() });
            }
        }
        self.place_generated_symbol(segments, labels, "Normcentral", None);
    }

    /// The cabinet drawn as one object, or in place of the one being changed.
    fn commit_cabinet(&mut self, form: CabinetForm) {
        if let Some(mut mark) = segments_mark(&form.cabinet.lines()) {
            self.checkpoint();
            mark.text = format!("{CABINET_TAG}{}", serde_json::to_string(&form.cabinet).unwrap_or_default());
            match form.replaces.filter(|index| *index < self.marks.len()) {
                Some(index) => {
                    mark.sheet.clone_from(&self.marks[index].sheet);
                    self.marks[index] = mark;
                }
                None => self.marks.push(mark),
            }
        }
        self.cabinet = Some(form.cabinet);
    }

    /// Redigera text on a symbol: every text of it (cross references are kept as
    /// they are and written again by Uppdatera korsreferenser).
    fn group_texts_window(&mut self, ctx: &egui::Context) {
        let Some((index, values)) = &mut self.group_texts else {
            return;
        };
        let index = *index;
        let mut done = None;
        let title = self.marks.get(index).map_or_else(String::new, |mark| mark.text.clone());
        egui::Window::new(format!("Texter i {title}")).collapsible(false).resizable(false).show(ctx, |ui| {
            egui::Grid::new("group-texts").num_columns(2).show(ui, |ui| {
                for (number, value) in values.iter_mut().enumerate() {
                    if designations::is_reference(value) {
                        continue;
                    }
                    ui.label(format!("Text {}", number + 1));
                    ui.text_edit_singleline(value);
                    ui.end_row();
                }
            });
            ui.horizontal(|ui| {
                if ui.button("OK").clicked() {
                    done = Some(true);
                }
                if ui.button("Avbryt").clicked() {
                    done = Some(false);
                }
            });
        });
        let Some(apply) = done else { return };
        let (_, values) = self.group_texts.take().unwrap();
        if apply && index < self.marks.len() {
            self.checkpoint();
            for (label, value) in self.marks[index].labels.iter_mut().zip(values) {
                label.text = value;
            }
        }
    }

    /// Rita plint: X-nummer, kabelnummer and beskrivande text of the plint just placed.
    fn terminal_fields_window(&mut self, ctx: &egui::Context) {
        let Some((index, values)) = &mut self.terminal_fields else {
            return;
        };
        let index = *index;
        let mut done = None;
        egui::Window::new("Plint").collapsible(false).resizable(false).show(ctx, |ui| {
            egui::Grid::new("terminal-fields").num_columns(2).show(ui, |ui| {
                for (label, value) in ["X-nummer", "Kabelnummer", "Beskrivande text"].into_iter().zip(values.iter_mut()) {
                    ui.label(label);
                    ui.text_edit_singleline(value);
                    ui.end_row();
                }
            });
            ui.horizontal(|ui| {
                if ui.button("OK").clicked() {
                    done = Some(true);
                }
                if ui.button("Avbryt").clicked() {
                    done = Some(false);
                }
            });
        });
        let Some(apply) = done else { return };
        let (_, values) = self.terminal_fields.take().unwrap();
        if !apply || index >= self.marks.len() {
            return;
        }
        let Some(places) = wiring::terminal(0, self.terminal_conductors()).fields else { return };
        let mark = &mut self.marks[index];
        let mut fields = serde_json::Map::new();
        for (field, (value, place)) in values.into_iter().zip(places).enumerate() {
            if value.trim().is_empty() {
                continue;
            }
            if let Some(key) = ["x", "cable"].get(field) {
                fields.insert((*key).into(), mark.labels.len().into());
            }
            // The drawing starts at the block's top left corner, which is the mark's start.
            let start = place.to_vec2();
            let width = value.chars().count() as f32 * 8.0 * 0.6;
            mark.labels.push(SymbolLabel { start: start.into(), end: (start + Vec2::new(width, -8.0)).into(), text: value });
        }
        if !fields.is_empty() {
            mark.text = format!("{TERMINAL_TAG}{}", serde_json::Value::Object(fields));
        }
    }

    /// Apparatboxar: size, gap, how many and the first name, then placed with the mouse.
    /// Skapa kontaktorspegel: Snabbval (main contacts and groups 1x-8x) or Allmän
    /// (every row's numbers free), then the mirrors to replace are picked.
    fn mirror_window(&mut self, ctx: &egui::Context) {
        let Some(form) = &mut self.mirror_dialog else {
            return;
        };
        use apparatus::{CONTACT_KINDS, ContactKind, MirrorRow};
        let mut open = true;
        let (mut ok, mut cancel) = (false, false);
        let title = if form.general.is_some() { "Skapa kontaktorspegel (allmän)" } else { "Skapa kontaktorspegel (snabbval)" };
        egui::Window::new(title).open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| match &mut form.general {
                    None => {
                        ui.checkbox(&mut form.quick.main, "Huvudkontakter");
                        ui.add_enabled_ui(form.quick.main, |ui| {
                            ui.radio_value(&mut form.quick.four_main, false, "3 st");
                            ui.radio_value(&mut form.quick.four_main, true, "4 st");
                        });
                        egui::Grid::new("quick-mirror").striped(true).show(ui, |ui| {
                            ui.label("");
                            for (_, label) in CONTACT_KINDS {
                                ui.label(label);
                            }
                            ui.end_row();
                            for (group, chosen) in form.quick.groups.iter_mut().enumerate() {
                                ui.label(format!("{}x", group + 1));
                                // Delayed contacts only in the first three groups.
                                for (kind, _) in CONTACT_KINDS.iter().take(if group < 3 { 6 } else { 4 }) {
                                    ui.radio_value(chosen, *kind, "");
                                }
                                ui.end_row();
                            }
                        });
                    }
                    Some(rows) => {
                        egui::Grid::new("general-mirror").striped(true).show(ui, |ui| {
                            for label in ["Ingen", "Huvud", "Slutande", "Brytande", "Växlande", "Gemensam", "Brytande", "Slutande"] {
                                ui.label(label);
                            }
                            ui.end_row();
                            for row in rows.iter_mut() {
                                ui.radio_value(&mut row.kind, ContactKind::None, "");
                                for kind in [ContactKind::Main, ContactKind::Closing, ContactKind::Opening, ContactKind::Changeover] {
                                    ui.radio_value(&mut row.kind, kind, "");
                                }
                                let opens = matches!(row.kind, ContactKind::Opening | ContactKind::Changeover | ContactKind::DelayOff);
                                let closes = !matches!(row.kind, ContactKind::Opening | ContactKind::DelayOff);
                                let used = row.kind != ContactKind::None;
                                ui.add_enabled(used, egui::TextEdit::singleline(&mut row.common).desired_width(40.0));
                                ui.add_enabled(used && opens, egui::TextEdit::singleline(&mut row.opening).desired_width(40.0));
                                ui.add_enabled(used && closes, egui::TextEdit::singleline(&mut row.closing).desired_width(40.0));
                                ui.end_row();
                            }
                        });
                    }
                });
                if form.general.is_none() {
                    ui.vertical(|ui| {
                        ui.set_max_width(150.0);
                        ui.strong("Tips");
                        ui.label(
                            "Markera de kontaktblock som finns tillgängliga. För fler möjligheter klicka på knappen Allmän.\n\n\
                             Huvudkontakter innebär tre slutande kontakter med nummer 1-2, 3-4, 5-6 eller fyra slutande \
                             kontakter med nummer 1-2, 3-4, 5-6, 7-8.\n\n\
                             Om gruppen 2x är slutande fås kontaktnumren 23-24 och för brytande 21-22. Motsvarande för \
                             grupp 3x är 33-34 samt 31-32, osv.",
                        );
                    });
                }
                ui.vertical(|ui| {
                    ui.strong("Förhandsvisning");
                    let rows = form.general.clone().unwrap_or_else(|| form.quick.rows());
                    let (segments, texts) = apparatus::mirror(&rows);
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(180.0, 200.0), egui::Sense::hover());
                    let painter = ui.painter_at(rect);
                    painter.rect_filled(rect, 0.0, Color32::WHITE);
                    let scale = 28.0_f32.min(180.0 / (rows.len().max(1) as f32 * apparatus::MIRROR_PITCH + 1.0));
                    let to = |p: [f32; 2]| Pos2::new(rect.center().x + p[0] * scale, rect.min.y + 18.0 + p[1] * scale);
                    for [a, b] in &segments {
                        painter.line_segment([to(*a), to(*b)], Stroke::new(1.0_f32, Color32::BLACK));
                    }
                    for text in &texts {
                        let font = egui::FontId::proportional(text.height * scale);
                        painter.text(to(text.at), egui::Align2::LEFT_BOTTOM, &text.text, font, Color32::BLACK);
                    }
                    ui.add_space(6.0);
                    let switch = if form.general.is_some() { "Snabbval" } else { "Allmän" };
                    if ui.button(switch).clicked() {
                        form.general = match form.general.take() {
                            Some(_) => None,
                            // Allmän starts from the quick choice, padded to twelve rows.
                            None => {
                                let mut rows = form.quick.rows();
                                rows.resize(12, MirrorRow { kind: ContactKind::None, common: String::new(), opening: String::new(), closing: String::new() });
                                Some(rows)
                            }
                        };
                    }
                    ui.horizontal(|ui| {
                        cancel = ui.button("Avbryt").clicked();
                        ok = ui.button("OK").clicked();
                    });
                });
            });
        });
        if !open || cancel {
            self.mirror_dialog = None;
        } else if ok {
            if let Some(form) = self.mirror_dialog.take() {
                let rows = form.general.unwrap_or_else(|| form.quick.rows());
                self.select_tool(Tool::Select);
                self.mirror_pick = Some(rows);
                self.status = "Välj kontaktorspegel att ersätta:".into();
            }
        }
    }

    /// Ersätt kontaktspegel: the numbered contacts under a contactor give way to the
    /// new rows, at the same place and size. False when the symbol has no mirror.
    fn replace_mirror(&mut self, index: usize, rows: &[apparatus::MirrorRow]) -> bool {
        let is_number = |text: &str| {
            let text = text.trim();
            (1..=2).contains(&text.len()) && text.chars().all(|c| c.is_ascii_digit())
        };
        let mark = &self.marks[index];
        let numbers: Vec<&SymbolLabel> = mark.labels.iter().filter(|label| is_number(&label.text)).collect();
        if numbers.is_empty() {
            return false;
        }
        let top = numbers.iter().map(|label| label.start[1]).fold(f32::MAX, f32::min);
        let left = numbers.iter().map(|label| label.start[0]).fold(f32::MAX, f32::min);
        let right = numbers.iter().map(|label| label.start[0]).fold(f32::MIN, f32::max);
        let height = numbers.iter().map(|label| (label.start[1] - label.end[1]).abs()).fold(0.0, f32::max);
        let mut lines: Vec<f32> = numbers.iter().map(|label| label.start[1]).collect();
        lines.sort_by(f32::total_cmp);
        lines.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
        // The old mirror's size: its row pitch, else its text height.
        let scale = match lines.windows(2).map(|pair| pair[1] - pair[0]).fold(f32::MAX, f32::min) {
            pitch if pitch < f32::MAX => pitch / apparatus::MIRROR_PITCH,
            _ if height > 0.0 => height / (2.5 / 6.0),
            _ => 1.0,
        };
        let centre = (left + right) / 2.0;
        let cut = top - 0.3 * apparatus::MIRROR_PITCH * scale;
        let (segments, texts) = apparatus::mirror(rows);
        let mark = &mut self.marks[index];
        mark.segments.retain(|[a, b]| a[1].min(b[1]) < cut);
        mark.fills.retain(|fill| fill.iter().any(|point| point[1] < cut));
        mark.labels.retain(|label| !is_number(&label.text));
        let at = |p: [f32; 2]| [centre + p[0] * scale, top + p[1] * scale];
        mark.segments.extend(segments.iter().map(|[a, b]| [at(*a), at(*b)]));
        mark.labels.extend(texts.iter().map(|text| {
            let start = at(text.at);
            let width = text.text.chars().count() as f32 * text.height * 0.6 * scale;
            SymbolLabel { start, end: [start[0] + width, start[1] - text.height * scale], text: text.text.clone() }
        }));
        true
    }

    /// Infoga allmän apparat: connections on four sides, their look, the name and
    /// where it stands, describing texts, options and spacing, with a preview.
    fn apparatus_window(&mut self, ctx: &egui::Context) {
        let Some(form) = &mut self.apparatus_dialog else {
            return;
        };
        let mut open = true;
        let (mut place, mut single, mut cancel) = (false, false, false);
        egui::Window::new("Infoga allmän apparat").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.group(|ui| {
                        ui.strong("Antal anslutningar");
                        let field = |ui: &mut egui::Ui, count: &mut u32| {
                            ui.add(egui::DragValue::new(count).range(0..=40));
                        };
                        ui.horizontal(|ui| {
                            ui.add_space(40.0);
                            field(ui, &mut form.counts[0]);
                        });
                        ui.horizontal(|ui| {
                            field(ui, &mut form.counts[1]);
                            ui.label("  ▭  ");
                            field(ui, &mut form.counts[2]);
                        });
                        ui.horizontal(|ui| {
                            ui.add_space(40.0);
                            field(ui, &mut form.counts[3]);
                        });
                        ui.label("Textvinkel:");
                        for (angle, label) in apparatus::TextAngle::ALL {
                            ui.radio_value(&mut form.text_angle, angle, label);
                        }
                    });
                    ui.group(|ui| {
                        ui.strong("Typ av anslutning");
                        ui.horizontal(|ui| {
                            for (index, label) in apparatus::CONNECTIONS.iter().enumerate() {
                                ui.radio_value(&mut form.connection, index, *label);
                            }
                        });
                    });
                    ui.group(|ui| {
                        ui.checkbox(&mut form.describe, "Beskrivande texter");
                        ui.add_enabled_ui(form.describe, |ui| {
                            for text in &mut form.texts {
                                ui.text_edit_singleline(text);
                            }
                        });
                    });
                });
                ui.vertical(|ui| {
                    ui.group(|ui| {
                        ui.strong("Benämning");
                        ui.horizontal(|ui| {
                            ui.label("Namn:");
                            ui.add(egui::TextEdit::singleline(&mut form.name).desired_width(80.0));
                        });
                        ui.label("Placering:");
                        use apparatus::Side;
                        ui.horizontal(|ui| {
                            ui.add_space(26.0);
                            ui.radio_value(&mut form.name_at, Side::Top, "");
                        });
                        ui.horizontal(|ui| {
                            ui.radio_value(&mut form.name_at, Side::Left, "");
                            ui.radio_value(&mut form.name_at, Side::Centre, "");
                            ui.radio_value(&mut form.name_at, Side::Right, "");
                        });
                        ui.horizontal(|ui| {
                            ui.add_space(26.0);
                            ui.radio_value(&mut form.name_at, Side::Bottom, "");
                        });
                    });
                    ui.group(|ui| {
                        ui.strong("Tillval");
                        ui.checkbox(&mut form.numbered, "Numrera anslutningar");
                        ui.checkbox(&mut form.physical, "Fysisk apparat");
                        ui.add_enabled_ui(form.physical, |ui| {
                            ui.horizontal(|ui| {
                                ui.radio_value(&mut form.inner, true, "Inre");
                                ui.radio_value(&mut form.inner, false, "Yttre");
                            });
                        });
                        ui.checkbox(&mut form.mirror, "Kontaktspegel");
                    });
                    ui.group(|ui| {
                        ui.strong("Mellanrum");
                        ui.label("Avstånd mellan anslutningar:");
                        egui::ComboBox::from_id_salt("apparatus-spacing")
                            .selected_text(apparatus::SPACINGS[form.spacing].0)
                            .show_ui(ui, |ui| {
                                for (index, (label, _)) in apparatus::SPACINGS.iter().enumerate() {
                                    ui.selectable_value(&mut form.spacing, index, *label);
                                }
                            });
                    });
                });
                ui.vertical(|ui| {
                    ui.strong("Förhandsvisning");
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(240.0, 220.0), egui::Sense::hover());
                    let painter = ui.painter_at(rect);
                    painter.rect_filled(rect, 0.0, egui::Color32::WHITE);
                    let drawing = apparatus::draw(form);
                    let mut bounds = egui::Rect::NOTHING;
                    for [a, b] in &drawing.segments {
                        bounds.extend_with(Pos2::from(*a));
                        bounds.extend_with(Pos2::from(*b));
                    }
                    for text in drawing.texts.iter().chain(&drawing.name) {
                        bounds.extend_with(Pos2::from(text.at));
                        bounds.extend_with(Pos2::new(
                            text.at[0] + text.text.chars().count() as f32 * text.height * 0.6,
                            text.at[1] - text.height,
                        ));
                    }
                    let scale = ((rect.width() - 20.0) / bounds.width()).min((rect.height() - 20.0) / bounds.height()).min(3.0);
                    let to = |p: [f32; 2]| rect.center() + (Pos2::from(p) - bounds.center()) * scale;
                    let ink = egui::Stroke::new(1.0_f32, egui::Color32::BLACK);
                    for [a, b] in &drawing.segments {
                        painter.line_segment([to(*a), to(*b)], ink);
                    }
                    for fill in &drawing.fills {
                        painter.add(egui::Shape::convex_polygon(
                            fill.iter().map(|p| to(*p)).collect(),
                            egui::Color32::BLACK,
                            egui::Stroke::NONE,
                        ));
                    }
                    let texts = drawing.texts.iter().map(|text| (text, egui::Color32::BLACK));
                    let name = drawing.name.iter().map(|text| (text, egui::Color32::DARK_GREEN));
                    for (text, color) in texts.chain(name) {
                        let font = egui::FontId::proportional((text.height * scale).max(6.0));
                        painter.text(to(text.at), egui::Align2::LEFT_BOTTOM, &text.text, font, color);
                    }
                    ui.add_space(8.0);
                    single = ui.button("Komplettera med en anslutning").clicked();
                    ui.horizontal(|ui| {
                        cancel = ui.button("Avbryt").clicked();
                        place = ui.button("OK").clicked();
                    });
                });
            });
        });
        if !open || cancel {
            self.apparatus_dialog = None;
        } else if place || single {
            if let Some(form) = self.apparatus_dialog.take() {
                self.place_apparatus(&form, single);
            }
        }
    }

    /// The apparatus (or, with `single`, one connection of its look) as a symbol to place.
    fn place_apparatus(&mut self, form: &apparatus::Apparatus, single: bool) {
        let drawing = if single {
            let mut drawing = apparatus::Drawing::default();
            apparatus::connection(&mut drawing, form.connection, [0.0, 0.0], [0.0, -1.0]);
            drawing
        } else {
            apparatus::draw(form)
        };
        let label = |text: &apparatus::Text| {
            let width = text.text.chars().count() as f32 * text.height * 0.6;
            SymbolLabel { start: text.at, end: [text.at[0] + width, text.at[1] - text.height], text: text.text.clone() }
        };
        let mut labels: Vec<SymbolLabel> = drawing.texts.iter().map(label).collect();
        labels.extend(drawing.name.iter().map(label));
        let name = match (single, form.physical, form.inner) {
            (true, ..) => "Anslutning",
            (false, true, true) => "Allmän apparat (inre)",
            (false, true, false) => "Allmän apparat (yttre)",
            _ => "Allmän apparat",
        };
        self.place_generated_symbol(drawing.segments, labels, name, None);
        self.symbol_fills = drawing.fills;
    }

    fn boxes_window(&mut self, ctx: &egui::Context) {
        let Some(boxes) = &mut self.boxes_dialog else {
            return;
        };
        let mut open = true;
        let (mut place, mut cancel) = (false, false);
        egui::Window::new("Apparatboxar").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.group(|ui| {
                    egui::Grid::new("box-size").num_columns(2).show(ui, |ui| {
                        ui.strong("Storlek");
                        ui.end_row();
                        ui.label("Höjd (mm)");
                        ui.add(egui::DragValue::new(&mut boxes.height).range(1.0..=10000.0));
                        ui.end_row();
                        ui.label("Bredd (mm)");
                        ui.add(egui::DragValue::new(&mut boxes.width).range(1.0..=10000.0));
                        ui.end_row();
                        ui.label("Mellanrum:");
                        ui.add(egui::DragValue::new(&mut boxes.gap).range(0.0..=10000.0));
                        ui.end_row();
                    });
                });
                ui.group(|ui| {
                    egui::Grid::new("box-names").num_columns(2).show(ui, |ui| {
                        ui.strong("Antal och namn");
                        ui.end_row();
                        ui.label("Antal");
                        ui.add(egui::DragValue::new(&mut boxes.count).range(1..=100));
                        ui.end_row();
                        ui.label("Första benämning");
                        ui.text_edit_singleline(&mut boxes.first);
                        ui.end_row();
                    });
                    ui.checkbox(&mut boxes.combine, "Kombinera till en box");
                });
            });
            ui.group(|ui| {
                ui.label("Info");
                ui.label("Texthöjden kommer att anpassas efter storleken på boxen.");
            });
            ui.horizontal(|ui| {
                cancel = ui.button("Avbryt").clicked();
                place = ui.button("OK").clicked();
            });
        });
        if place {
            self.boxes = self.boxes_dialog.take();
            self.select_tool(Tool::PlaceBoxes);
        } else if cancel || !open {
            self.boxes_dialog = None;
        }
    }

    /// Lysrör: type, number of tubes, length and power, a preview and the last used.
    fn tube_window(&mut self, ctx: &egui::Context) {
        let Some(tube) = &mut self.tube_dialog else {
            return;
        };
        let mut open = true;
        let (mut place, mut cancel) = (false, false);
        let recent = &self.tube_recent;
        egui::Window::new("Lysrör").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.group(|ui| {
                            ui.vertical(|ui| {
                                ui.label("Typ");
                                for (index, (label, _)) in TUBE_KINDS.iter().enumerate() {
                                    ui.radio_value(&mut tube.kind, index, *label);
                                }
                            });
                        });
                        ui.group(|ui| {
                            ui.vertical(|ui| {
                                ui.label("Förhandsvisning");
                                let (rect, _) = ui.allocate_exact_size(Vec2::new(170.0, 90.0), egui::Sense::hover());
                                ui.painter().rect_filled(rect, 0.0, Color32::WHITE);
                                let lines = tube.segments();
                                let bounds = lines.iter().flatten().fold(egui::Rect::NOTHING, |r, &p| r.union(egui::Rect::from_min_max(p.into(), p.into())));
                                let scale = (rect.width() * 0.8 / bounds.width().max(1.0)).min(rect.height() * 0.8 / bounds.height().max(1.0));
                                let at = |p: [f32; 2]| rect.center() + (Pos2::from(p) - bounds.center()) * scale;
                                for [p, q] in lines {
                                    ui.painter().line_segment([at(p), at(q)], Stroke::new(1.0_f32, Color32::BLACK));
                                }
                            });
                        });
                    });
                    ui.group(|ui| {
                        ui.label("Data");
                        ui.horizontal(|ui| {
                            egui::Grid::new("tube-data").show(ui, |ui| {
                                ui.label("Antal:");
                                ui.label("Längd:");
                                ui.label("Effekt:");
                                ui.end_row();
                                ui.add(egui::DragValue::new(&mut tube.count).range(1..=8));
                                ui.add(egui::DragValue::new(&mut tube.length).range(100.0..=5000.0).speed(10.0));
                                ui.add(egui::DragValue::new(&mut tube.watt).range(1.0..=500.0));
                                if ui.button("Slå upp").on_hover_text("Effekten för ett T8-rör av den längden").clicked() {
                                    if let Some(watt) = tube_watt(tube.length) {
                                        tube.watt = watt;
                                    }
                                }
                                ui.end_row();
                            });
                        });
                    });
                    ui.group(|ui| {
                        let mut manual = tube.manual.is_some();
                        if ui.checkbox(&mut manual, "Manuell beskrivning").changed() {
                            tube.manual = manual.then(|| tube.description());
                        }
                        match &mut tube.manual {
                            Some(text) => {
                                ui.text_edit_singleline(text);
                            }
                            None => {
                                ui.add_enabled(false, egui::Label::new(tube.description()));
                            }
                        }
                    });
                });
                ui.group(|ui| {
                    ui.vertical(|ui| {
                        ui.label("Senast använda");
                        egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                            for used in recent.iter().rev() {
                                let label = format!("{} ({} mm)", used.description(), used.length);
                                if ui.selectable_label(*used == *tube, label).clicked() {
                                    *tube = used.clone();
                                }
                            }
                        });
                    });
                });
            });
            ui.horizontal(|ui| {
                cancel = ui.button("Avbryt").clicked();
                place = ui.button("OK").clicked();
            });
        });
        if place {
            let tube = self.tube_dialog.take().unwrap();
            self.tube_recent.retain(|used| *used != tube);
            self.tube_recent.push(tube.clone());
            let name = tube.description();
            self.place_generated_symbol(tube.segments(), Vec::new(), &name, None);
            self.tube = Some(tube);
        } else if cancel || !open {
            self.tube_dialog = None;
        }
    }

    /// Område (OMRADE): fill, colour (with SBF 1021:2's quick choices) and the wide
    /// line's width, distance from the edge and drawing direction.
    fn area_window(&mut self, ctx: &egui::Context) {
        let Some(settings) = &mut self.area_dialog else {
            return;
        };
        let mut open = true;
        let (mut place, mut cancel) = (false, false);
        let swatch = |ui: &mut egui::Ui, number: u16, size: Vec2| {
            let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
            let [r, g, b] = fastcad_color(number);
            let fill = Color32::from_rgb(r, g, b);
            ui.painter().rect_filled(rect, 2.0, fill);
            ui.painter().rect_stroke(rect, 2.0, Stroke::new(1.0_f32, Color32::DARK_GRAY), egui::StrokeKind::Inside);
            let ink = if u32::from(r) + u32::from(g) + u32::from(b) > 380 { Color32::BLACK } else { Color32::WHITE };
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, number.to_string(), egui::FontId::proportional(13.0), ink);
            response
        };
        egui::Window::new("Område").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.group(|ui| {
                    ui.vertical(|ui| {
                        ui.label("Typ av fyllning");
                        ui.horizontal(|ui| {
                            for (fill, label) in [(AreaFill::Solid, "Fylld"), (AreaFill::Hatched, "Skrafferad"), (AreaFill::Line, "Linje")] {
                                ui.vertical(|ui| {
                                    let (rect, _) = ui.allocate_exact_size(Vec2::new(30.0, 22.0), egui::Sense::hover());
                                    let red = Stroke::new(1.5_f32, Color32::RED);
                                    let shape = [rect.left_top(), rect.center_top() + Vec2::new(0.0, 0.0), rect.center(), rect.right_center(), rect.right_bottom(), rect.left_bottom()];
                                    match fill {
                                        AreaFill::Solid => ui.painter().add(egui::Shape::convex_polygon(vec![rect.left_top(), rect.center_top(), rect.center_bottom(), rect.left_bottom()], Color32::RED, Stroke::NONE)),
                                        _ => ui.painter().add(egui::Shape::closed_line(shape.to_vec(), red)),
                                    };
                                    if fill == AreaFill::Solid {
                                        ui.painter().rect_filled(egui::Rect::from_min_max(rect.center(), rect.right_bottom()), 0.0, Color32::RED);
                                    }
                                    if fill == AreaFill::Hatched {
                                        for step in 1..6 {
                                            let x = rect.left() + step as f32 * 6.0;
                                            ui.painter().line_segment([Pos2::new(x - 6.0, rect.bottom()), Pos2::new(x, rect.top())], Stroke::new(1.0_f32, Color32::RED));
                                        }
                                    }
                                    ui.radio_value(&mut settings.fill, fill, "").on_hover_text(label);
                                });
                            }
                        });
                    });
                });
                ui.group(|ui| {
                    ui.vertical(|ui| {
                        ui.label("Färg");
                        let response = swatch(ui, settings.color, Vec2::new(70.0, 40.0));
                        let mut number = i32::from(settings.color);
                        if ui.add(egui::DragValue::new(&mut number).range(0..=255)).changed() || response.clicked() {
                            settings.color = number.clamp(0, 255) as u16;
                        }
                    });
                });
            });
            ui.group(|ui| {
                ui.label("Snabbval färger SBF 1021:2");
                egui::Grid::new("area-colors").show(ui, |ui| {
                    for (index, number) in SBF_AREA_COLORS.into_iter().enumerate() {
                        if swatch(ui, number, Vec2::new(44.0, 36.0)).clicked() {
                            settings.color = number;
                        }
                        if index % 4 == 3 {
                            ui.end_row();
                        }
                    }
                });
            });
            ui.group(|ui| {
                ui.add_enabled_ui(settings.fill == AreaFill::Line, |ui| {
                    ui.label("Inställningar");
                    egui::Grid::new("area-line").num_columns(2).show(ui, |ui| {
                        ui.label("Bredd på linje:");
                        ui.radio_value(&mut settings.clockwise, true, "Rita medsols");
                        ui.end_row();
                        ui.add(egui::DragValue::new(&mut settings.width).range(1.0..=10000.0).speed(5.0));
                        ui.radio_value(&mut settings.clockwise, false, "Rita motsols");
                        ui.end_row();
                        ui.label("Avstånd från kant:");
                        ui.end_row();
                        ui.add(egui::DragValue::new(&mut settings.gap).range(-10000.0..=10000.0).speed(5.0));
                        ui.end_row();
                    });
                });
            });
            ui.horizontal(|ui| {
                cancel = ui.button("Avbryt").clicked();
                place = ui.button("OK").clicked();
            });
        });
        if place {
            self.area = *settings;
            self.area_dialog = None;
            self.select_tool(Tool::AreaMark);
        } else if cancel || !open {
            self.area_dialog = None;
        }
    }

    /// Dörrar och fönster: the kind, its width and the door's opening angle.
    fn door_window(&mut self, ctx: &egui::Context) {
        let Some(settings) = &mut self.door_dialog else {
            return;
        };
        let mut open = true;
        let (mut place, mut cancel) = (false, false);
        egui::Window::new("Dörrar och fönster").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.label("Typ:");
            ui.horizontal_wrapped(|ui| {
                for (kind, label, width) in walls::Opening::ALL {
                    let chosen = settings.kind == kind;
                    let response = ui
                        .vertical(|ui| {
                            let (rect, response) = ui.allocate_exact_size(Vec2::new(100.0, 80.0), egui::Sense::click());
                            let painter = ui.painter();
                            painter.rect_filled(rect, 0.0, if chosen { Color32::YELLOW } else { Color32::WHITE });
                            painter.rect_stroke(rect, 0.0, Stroke::new(1.0_f32, Color32::BLACK), egui::StrokeKind::Inside);
                            // A short wall with this opening in it, as EasyEL's picture.
                            let (a, b) = (Pos2::new(-30.0, 25.0), Pos2::new(30.0, 25.0));
                            let at = |p: Pos2| rect.center() + p.to_vec2();
                            let pen = Stroke::new(1.0_f32, Color32::BLACK);
                            for [p, q] in [[Pos2::new(-48.0, 22.0), Pos2::new(-30.0, 22.0)], [Pos2::new(-48.0, 28.0), Pos2::new(-30.0, 28.0)], [Pos2::new(-30.0, 22.0), Pos2::new(-30.0, 28.0)], [Pos2::new(30.0, 22.0), Pos2::new(48.0, 22.0)], [Pos2::new(30.0, 28.0), Pos2::new(48.0, 28.0)], [Pos2::new(30.0, 22.0), Pos2::new(30.0, 28.0)]] {
                                painter.line_segment([at(p), at(q)], pen);
                            }
                            let mut lines = walls::opening_lines(kind, a, b, 6.0, -1.0, true, 90.0);
                            if kind == walls::Opening::GarageDoor {
                                lines.extend(walls::garage_outline(a, b, 1.0).into_iter().map(|[p, q]| [Pos2::new(p.x, p.y.max(-38.0)), Pos2::new(q.x, q.y.max(-38.0))]));
                            }
                            for [p, q] in lines {
                                painter.line_segment([at(p), at(q)], pen);
                            }
                            ui.label(label);
                            response
                        })
                        .inner;
                    if response.clicked() && !chosen {
                        settings.kind = kind;
                        settings.width = width;
                    }
                }
            });
            egui::Grid::new("door").num_columns(2).show(ui, |ui| {
                ui.label("Bredd (mm):");
                ui.add(egui::DragValue::new(&mut settings.width).range(100.0..=10000.0).speed(10.0));
                ui.end_row();
                if matches!(settings.kind, walls::Opening::Door | walls::Opening::DoubleDoor) {
                    ui.label("Öppningsvinkel:");
                    ui.add(egui::DragValue::new(&mut settings.angle).range(1.0..=180.0).speed(1.0).suffix("°"));
                    ui.end_row();
                }
            });
            ui.horizontal(|ui| {
                place = ui.button("OK").clicked();
                cancel = ui.button("Avbryt").clicked();
            });
        });
        if place {
            self.door = *settings;
            self.door_dialog = None;
            self.select_tool(Tool::Door);
        } else if cancel || !open {
            self.door_dialog = None;
        }
    }

    /// Where an opening of the current width lands on the wall nearest `cursor`, as
    /// (wall index, start, end, distance from the nearer wall end), `along` from that end
    /// when a distance is typed.
    fn door_spot(&self, cursor: Pos2, reach: f32, along: Option<f32>) -> Option<(usize, Pos2, Pos2, f32)> {
        let width = self.door.width;
        let (index, mark) = self
            .marks
            .iter()
            .enumerate()
            .filter(|(_, mark)| mark.tool == Tool::Wall && mark.wall > 0.0 && self.on_active_floor(mark))
            .map(|(index, mark)| (index, mark, hit_distance(mark, cursor) - mark.wall / 2.0))
            .filter(|(_, _, distance)| *distance <= reach)
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(index, mark, _)| (index, mark))?;
        let (a, b) = (Pos2::from(mark.start), Pos2::from(mark.end));
        let length = a.distance(b);
        if length < width {
            return None;
        }
        let unit = (b - a) / length;
        let t = (cursor - a).dot(unit);
        let from_a = t < length / 2.0;
        // Distances count from the face of a wall joined at that end, as EasyEL measures.
        let (face_a, face_b) = (self.joined_half(a, index), self.joined_half(b, index));
        let face = if from_a { face_a } else { face_b };
        let room = length - face_a - face_b - width;
        if room < 0.0 {
            return None;
        }
        let edge = match along {
            Some(distance) => distance,
            None => (if from_a { t } else { length - t } - face - width / 2.0).max(0.0),
        }
        .clamp(0.0, room);
        let start = if from_a { face_a + edge } else { length - face_b - edge - width };
        Some((index, a + unit * start, a + unit * (start + width), edge))
    }

    /// Half the thickness of another wall that `end` of wall `index` joins, or 0.
    fn joined_half(&self, end: Pos2, index: usize) -> f32 {
        self.marks
            .iter()
            .enumerate()
            .filter(|(other, mark)| *other != index && mark.tool == Tool::Wall && mark.wall > 0.0)
            .find(|(_, mark)| hit_distance(mark, end) <= mark.wall / 2.0)
            .map_or(0.0, |(_, mark)| mark.wall / 2.0)
    }

    fn door_tool(&mut self, painter: &egui::Painter, origin: Pos2, zoom: f32, response: &egui::Response, point: [f32; 2]) {
        let cursor = Pos2::from(point);
        self.wall_cursor = point;
        let to_screen = |p: Pos2| origin + p.to_vec2() * zoom;
        let yellow = Stroke::new(1.0_f32, pointer_ink());
        if response.secondary_clicked() {
            if self.door_place.take().is_none() {
                self.select_tool(Tool::Select);
            }
            return;
        }
        // Second step for doors: the pointer's side and end give the swing.
        if let Some((index, a, b)) = self.door_place {
            let Some(wall) = self.marks.get(index) else {
                self.door_place = None;
                return;
            };
            let thickness = wall.wall;
            let along = (b - a).normalized();
            let normal = Vec2::new(-along.y, along.x);
            let side = if (cursor - a).dot(normal) >= 0.0 { 1.0 } else { -1.0 };
            let hinge_at_a = cursor.distance(a) <= cursor.distance(b);
            let mut lines = walls::opening_lines(self.door.kind, a, b, thickness, side, hinge_at_a, self.door.angle);
            if self.door.kind == walls::Opening::GarageDoor {
                lines.extend(walls::garage_outline(a, b, side));
            }
            for [p, q] in &lines {
                painter.line_segment([to_screen(*p), to_screen(*q)], yellow);
            }
            if response.clicked() {
                self.put_opening(index, a, b, side, hinge_at_a);
                self.door_place = None;
            }
            return;
        }
        let Some((index, a, b, edge)) = self.door_spot(cursor, 30.0 / zoom, None) else {
            return;
        };
        let wall = &self.marks[index];
        let thickness = wall.wall;
        let along = (b - a).normalized();
        let normal = Vec2::new(-along.y, along.x) * thickness / 2.0;
        // The rubber band to the wall, and the opening crossed out as in EasyEL.
        let foot = geometry::closest_on_segment(cursor, [Pos2::from(wall.start), Pos2::from(wall.end)]);
        painter.line_segment([to_screen(cursor), to_screen(foot)], yellow);
        for [p, q] in [[a + normal, b - normal], [a - normal, b + normal], [a + normal, a - normal], [b + normal, b - normal]] {
            painter.line_segment([to_screen(p), to_screen(q)], yellow);
        }
        // Måttlinjen: from the opening to the face of the nearer wall end, outside the wall.
        let (wall_a, wall_b) = (Pos2::from(wall.start), Pos2::from(wall.end));
        let (near, edge_point) = if a.distance(wall_a) + b.distance(wall_a) <= a.distance(wall_b) + b.distance(wall_b) {
            (wall_a, a)
        } else {
            (wall_b, b)
        };
        let face = near + (edge_point - near).normalized() * self.joined_half(near, index);
        let out = if (cursor - foot).dot(normal) >= 0.0 { normal } else { -normal } * 3.0;
        let (p, q) = (to_screen(face + out), to_screen(edge_point + out));
        painter.line_segment([p, q], yellow);
        for end in [p, q] {
            painter.line_segment([end - Vec2::new(5.0, -5.0), end + Vec2::new(5.0, -5.0)], yellow);
        }
        painter.text(
            p.lerp(q, 0.5) + Vec2::new(6.0, 6.0),
            egui::Align2::LEFT_TOP,
            format!("{edge:.0}"),
            egui::FontId::proportional(13.0),
            pointer_ink(),
        );
        if response.clicked() {
            self.place_opening(index, a, b);
        }
    }

    /// The opening is placed: doors wait for their swing, the rest go in at once.
    fn place_opening(&mut self, index: usize, a: Pos2, b: Pos2) {
        if matches!(self.door.kind, walls::Opening::Door | walls::Opening::DoubleDoor | walls::Opening::GarageDoor) {
            self.door_place = Some((index, a, b));
            self.status = "Ange åt vilket håll dörren öppnas".into();
        } else {
            self.put_opening(index, a, b, 1.0, true);
        }
    }

    /// Cuts the opening out of wall `index` and draws what goes in it.
    fn put_opening(&mut self, index: usize, a: Pos2, b: Pos2, side: f32, hinge_at_a: bool) {
        let Some(mark) = self.marks.get(index).cloned() else {
            return;
        };
        let wall = walls::Wall { a: mark.start.into(), b: mark.end.into(), thickness: mark.wall };
        let length = wall.a.distance(wall.b).max(1e-3);
        let fraction = |p: Pos2| (p - wall.a).length() / length;
        let lines = walls::opening_lines(self.door.kind, a, b, wall.thickness, side, hinge_at_a, self.door.angle);
        self.door_place = None;
        self.checkpoint();
        self.marks.remove(index);
        for piece in walls::split(wall, fraction(a), fraction(b)) {
            let mut part = mark.clone();
            part.start = piece.a.into();
            part.end = piece.b.into();
            self.marks.push(part);
        }
        if !lines.is_empty() {
            let mut door = Mark::new(Tool::Path, a.into(), a.into());
            door.segments = lines.iter().map(|[p, q]| [(*p - a).into(), (*q - a).into()]).collect();
            door.sheet.clone_from(&mark.sheet);
            self.marks.push(door);
        }
        if self.door.kind == walls::Opening::GarageDoor {
            let mut open = Mark::new(Tool::Path, a.into(), a.into());
            open.segments = walls::garage_outline(a, b, side).iter().map(|[p, q]| [(*p - a).into(), (*q - a).into()]).collect();
            open.style = "dash".into();
            open.sheet.clone_from(&mark.sheet);
            self.marks.push(open);
        }
        let label = walls::Opening::ALL.iter().find(|(kind, _, _)| *kind == self.door.kind).map_or("Öppning", |(_, label, _)| label);
        self.status = format!("{label} {:.0} mm insatt", self.door.width);
    }

    fn wall_thickness(&self) -> f32 {
        if self.wall_thickness > 0.0 { self.wall_thickness } else { 200.0 }
    }

    /// The thick walls on the active floor, for attaching new walls to.
    fn floor_walls(&self) -> Vec<walls::Wall> {
        self.marks
            .iter()
            .filter(|mark| mark.tool == Tool::Wall && self.on_active_floor(mark))
            .map(|mark| walls::Wall {
                a: mark.start.into(),
                b: mark.end.into(),
                thickness: if mark.wall > 0.0 { mark.wall } else { 150.0 },
            })
            .collect()
    }

    /// The walls symbols lock to: walls drawn here, and the wall faces of an opened
    /// EasyEL drawing (its `Väggar` layer) as walls without thickness.
    fn lock_walls(&self) -> Vec<walls::Wall> {
        let mut found = self.floor_walls();
        found.extend(
            self.marks
                .iter()
                .filter(|mark| sheets::split(&mark.layer).1.eq_ignore_ascii_case("Väggar") && self.on_active_floor(mark))
                .flat_map(|mark| geometry::shapes(mark).segments)
                .map(|[a, b]| walls::Wall { a, b, thickness: 0.0 }),
        );
        found
    }

    /// Yttervägg: four walls with the box from `a` to `b` as their inner or outer face.
    fn room_walls(&self, a: Pos2, b: Pos2) -> Vec<Mark> {
        let rect = egui::Rect::from_two_pos(a, b);
        let thickness = self.wall_thickness();
        walls::room(rect.min, rect.max, thickness, self.room_inner)
            .into_iter()
            .map(|[p, q]| {
                let mut wall = Mark::new(Tool::Wall, p.into(), q.into());
                wall.wall = thickness;
                wall
            })
            .collect()
    }

    /// A wall from `a` to `b` (points on the chosen face), as a mark.
    fn wall_between(&self, a: Pos2, b: Pos2) -> Mark {
        let thickness = self.wall_thickness();
        let [p, q] = walls::centre_line(a, b, thickness, self.wall_side);
        let mut wall = Mark::new(Tool::Wall, p.into(), q.into());
        wall.wall = thickness;
        wall
    }

    /// Rita vägg as in EasyEL: click from point to point, attaching to walls near the
    /// pointer; a measure shows the length. Right click ends.
    fn wall_tool(&mut self, painter: &egui::Painter, origin: Pos2, zoom: f32, response: &egui::Response, point: [f32; 2]) {
        let existing = self.floor_walls();
        let attached = walls::attach(&existing, Pos2::from(point), 10.0 / zoom);
        let mut here = attached.unwrap_or(Pos2::from(point));
        if let (Some(degrees), Some(&last)) = (self.wall_angle, self.path_points.last()) {
            // Låsning: the wall runs in the locked direction, as far as the pointer reaches.
            let last = Pos2::from(last);
            let direction = Vec2::angled(-degrees.to_radians());
            here = last + direction * (Pos2::from(point) - last).dot(direction).max(0.0);
        }
        self.wall_cursor = here.into();
        let to_screen = |p: Pos2| origin + p.to_vec2() * zoom;
        if let Some(at) = attached {
            painter.circle_stroke(to_screen(at), 6.0, Stroke::new(1.5_f32, pointer_ink()));
        }
        if let Some(&last) = self.path_points.last() {
            let last = Pos2::from(last);
            let ghost = self.wall_between(last, here);
            let mut preview = existing.clone();
            preview.push(walls::Wall { a: ghost.start.into(), b: ghost.end.into(), thickness: ghost.wall });
            for [p, q] in walls::outline(preview.len() - 1, &preview) {
                painter.line_segment([to_screen(p), to_screen(q)], Stroke::new(1.0_f32, pointer_ink()));
            }
            // Måttlinjen: the length being drawn, at the pointer.
            painter.text(
                to_screen(here) + Vec2::new(14.0, 14.0),
                egui::Align2::LEFT_TOP,
                format!("{:.0}", last.distance(here)),
                egui::FontId::proportional(13.0),
                pointer_ink(),
            );
        }
        if response.secondary_clicked() {
            self.path_points.clear();
            return;
        }
        if !response.clicked() {
            return;
        }
        if let Some(&last) = self.path_points.last() {
            let last = Pos2::from(last);
            if last.distance(here) < 1e-3 {
                return;
            }
            let wall = self.wall_between(last, here);
            self.checkpoint();
            self.marks.push(wall);
            // Ending on another wall finishes this run, as in EasyEL.
            if attached.is_some() {
                self.path_points.clear();
                return;
            }
        }
        self.path_points.push(here.into());
    }

    /// A number typed while drawing walls: the thickness before the first point,
    /// then a wall that long towards the pointer. Rooms take length, then width.
    fn wall_number(&mut self, value: f32) {
        if value <= 0.0 {
            return;
        }
        match self.tool {
            Some(Tool::Wall) => match self.path_points.last().copied() {
                None => {
                    self.wall_thickness = value;
                    self.status = format!("Väggtjocklek {value} mm");
                }
                Some(last) => {
                    let last = Pos2::from(last);
                    let direction = match self.wall_angle {
                        Some(degrees) => Vec2::angled(-degrees.to_radians()),
                        None => (Pos2::from(self.wall_cursor) - last).normalized(),
                    };
                    let direction = if direction.x.is_finite() { direction } else { Vec2::X };
                    let end = last + direction * value;
                    let wall = self.wall_between(last, end);
                    self.checkpoint();
                    self.marks.push(wall);
                    self.path_points.push(end.into());
                }
            },
            Some(Tool::Room) => match (self.start, self.room_length.take()) {
                (None, _) => {
                    self.wall_thickness = value;
                    self.status = format!("Väggtjocklek {value} mm");
                }
                (Some(_), None) => {
                    self.room_length = Some(value);
                    self.status = format!("Längd {value} · ange bredden");
                }
                (Some(start), Some(length)) => {
                    let a = Pos2::from(start);
                    let towards = Pos2::from(self.wall_cursor) - a;
                    let sign = |v: f32| if v < 0.0 { -1.0 } else { 1.0 };
                    let b = a + Vec2::new(length * sign(towards.x), value * sign(towards.y));
                    let made = self.room_walls(a, b);
                    self.checkpoint();
                    self.marks.extend(made);
                    self.start = None;
                }
            },
            _ => {}
        }
    }

    /// What a wire can attach to and follow on the active sheet: symbols, wires and walls.
    fn wiring_targets(&self) -> (Vec<wiring::Symbol>, Vec<[Pos2; 2]>, Vec<[Pos2; 2]>) {
        let mut symbols = Vec::new();
        let mut wires = Vec::new();
        let mut walls = Vec::new();
        for mark in self.marks.iter().filter(|mark| self.on_active_floor(mark)) {
            let sheet = sheets::split(&mark.sheet).1.to_lowercase();
            if sheet == FRAME_SHEET.to_lowercase() {
                continue;
            }
            let shapes = geometry::shapes(mark);
            if let Some(name) = count_name(mark) {
                if let Some(bounds) = shapes.bounds() {
                    let points = wiring::connection_points(Pos2::from(mark.start), &shapes.segments);
                    symbols.push(wiring::Symbol { bounds, name, points });
                }
            } else if mark.tool == Tool::Wall || sheet.contains("stomme") || sheet.contains("vägg") {
                walls.extend(shapes.segments.iter().copied());
            } else if mark.tool == Tool::Wire && self.on_active_sheet(mark) {
                wires.extend(shapes.segments.iter().copied());
            }
        }
        (symbols, wires, walls)
    }

    /// Rita ledning as in EasyEL: start on a symbol or wire, run in right angles
    /// (along walls when near one), and end when attaching again. Shift draws freely.
    fn wire_tool(
        &mut self,
        painter: &egui::Painter,
        origin: Pos2,
        zoom: f32,
        response: &egui::Response,
        point: [f32; 2],
        free: bool,
    ) {
        const WALL_OFFSET: f32 = 100.0;
        let cursor = Pos2::from(point);
        let (symbols, wires, walls) = self.wiring_targets();
        let reach = if free { 12.0 } else { 40.0 } / zoom;
        // Ctrl: the symbols' other connection points.
        let more = response.ctx.input(|input| input.modifiers.command);
        let target = if more { wiring::attach_point(&symbols, cursor, reach) } else { None }
            .or_else(|| wiring::attach(&symbols, &wires, cursor, reach));
        let started = !self.path_points.is_empty();
        // Where the next piece goes: the attach point, along a wall or the pointer.
        let along_wall = if free || target.is_some() || !started {
            None
        } else {
            wiring::follow_wall(&walls, cursor, 300.0_f32.max(reach), WALL_OFFSET)
        };
        let destination = target.as_ref().map_or(along_wall.unwrap_or(cursor), wiring::Attach::point);
        let enter = match &target {
            Some(wiring::Attach::Symbol { horizontal, .. }) => Some(*horizontal),
            _ => None,
        };
        let next: Vec<Pos2> = match self.path_points.last() {
            Some(&last) if free => vec![destination].into_iter().filter(|p| *p != Pos2::from(last)).collect(),
            Some(&last) => wiring::route(Pos2::from(last), destination, enter),
            None => Vec::new(),
        };
        let to_screen = |p: Pos2| origin + p.to_vec2() * zoom;
        let color = ink();
        let width = if self.line_style == TRUNK { (zoom * 1.2).clamp(2.5, 8.0) } else { 1.0 };
        // The wire so far and how the next piece would lie.
        let mut previous: Option<Pos2> = None;
        for p in self.path_points.iter().map(|&p| Pos2::from(p)).chain(next.iter().copied()) {
            if let Some(q) = previous {
                painter.line_segment([to_screen(q), to_screen(p)], Stroke::new(width, color));
            }
            previous = Some(p);
        }
        // EasyEL's pointer text and a line to what a click attaches to.
        let note = match (&target, along_wall) {
            (Some(target), _) => {
                painter.line_segment([to_screen(cursor), to_screen(target.point())], Stroke::new(1.0_f32, pointer_ink()));
                Some(target.label())
            }
            (None, Some(_)) => Some("Följer vägg".to_string()),
            (None, None) if !started && !free => Some("Peka på en symbol eller ledning".to_string()),
            _ => None,
        };
        if let Some(note) = note {
            painter.text(
                to_screen(cursor) + Vec2::new(14.0, 14.0),
                egui::Align2::LEFT_TOP,
                note,
                egui::FontId::proportional(13.0),
                pointer_ink(),
            );
        }
        if response.secondary_clicked() {
            self.finish_wire();
            return;
        }
        if !response.clicked() {
            return;
        }
        if !started {
            match (&target, free) {
                (Some(target), _) => self.path_points.push(target.point().into()),
                (None, true) => self.path_points.push(point),
                (None, false) => self.status = "Fäst ledningen vid en symbol eller en ledning (Shift ritar fritt)".into(),
            }
            return;
        }
        self.path_points.extend(next.iter().map(|&p| <[f32; 2]>::from(p)));
        if target.is_some() {
            self.finish_wire();
        }
    }

    /// The drawn wire's pieces become wires on the active sheet.
    fn finish_wire(&mut self) {
        let points: Vec<[f32; 2]> = std::mem::take(&mut self.path_points);
        if points.len() < 2 {
            return;
        }
        self.checkpoint();
        for pair in points.windows(2) {
            if pair[0] != pair[1] {
                let mut mark = Mark::new(Tool::Wire, pair[0], pair[1]);
                mark.style.clone_from(&self.line_style);
                self.marks.push(mark);
            }
        }
        self.status = format!("Ledning med {} delar", points.len() - 1);
    }

    /// One click of TRIM, TRIMINT or TRIMTO after `first`; `Ok(true)` when it changed the drawing.
    fn trim_step(&mut self, first: Option<Pos2>, point: Pos2, secondary: bool, reach: f32) -> Result<bool, &'static str> {
        use commands::TrimMode;
        let active = self.active_sheet();
        let editable = |mark: &Mark| mark.sheet.is_empty() || mark.sheet == active;
        let Some(first) = first else {
            return match geometry::pick_segment(&self.marks, &editable, point, reach) {
                Some(_) => Ok(false),
                None => Err("Ingen linje där"),
            };
        };
        let picked = geometry::pick_segment(&self.marks, &editable, first, reach).ok_or("Ingen linje där")?;
        let (new_first, other) = match self.trim_mode {
            TrimMode::ToPoint => {
                let to = if secondary { first } else { point };
                let [a, b] = picked.2;
                let end = geometry::closest_on_line(to, [a, b]);
                let new = if a.distance(first) < b.distance(first) { [a, end] } else { [end, b] };
                (Some(new), None)
            }
            TrimMode::Intersection | TrimMode::Boundary => {
                let second = geometry::pick_segment(&self.marks, &editable, point, reach).ok_or("Ingen linje där")?;
                let meet = geometry::line_crossing(picked.2, second.2).ok_or("Linjerna är parallella")?;
                if self.trim_mode == TrimMode::Intersection {
                    (Some(geometry::cut_to(picked.2, first, meet)), Some((second, geometry::cut_to(second.2, point, meet))))
                } else {
                    (None, Some((second, geometry::cut_to(second.2, point, meet))))
                }
            }
            TrimMode::Crossings => return Ok(false),
        };
        self.checkpoint();
        if let Some(new) = new_first {
            geometry::replace_segment(&mut self.marks, picked, new);
        }
        if let Some((second, new)) = other {
            geometry::replace_segment(&mut self.marks, second, new);
        }
        // TRIMTO keeps its boundary and goes on; the others start over.
        if self.trim_mode != TrimMode::Boundary {
            self.path_points.clear();
        }
        Ok(true)
    }

    /// PART: ask for scale, rotation and the layout, then where it goes.
    fn begin_part(&mut self, marks: Vec<Mark>, layout: commands::PartLayout) {
        if marks.is_empty() {
            self.status = "Delen är tom".into();
            return;
        }
        // The part's lower left corner is its insertion point.
        let bounds = marks.iter().map(mark_bounds).reduce(egui::Rect::union).unwrap_or(egui::Rect::NOTHING);
        let reference = Pos2::new(bounds.min.x, bounds.max.y).to_vec2();
        let mut marks = marks;
        for mark in &mut marks {
            geometry::transform(mark, &|p| p - reference, 1.0);
            mark.sheet.clear();
        }
        let mut fields = vec![("Skalfaktor:", "1".to_string()), ("Rotation (grader):", "0".to_string())];
        match layout {
            commands::PartLayout::Single => {}
            commands::PartLayout::Rows => {
                let size = bounds.size();
                fields.extend([
                    ("Antal kolumner:", "2".to_string()),
                    ("Antal rader:", "2".to_string()),
                    ("Avstånd mellan kolumner:", format!("{}", (size.x * 1.5).round().max(10.0))),
                    ("Avstånd mellan rader:", format!("{}", (size.y * 1.5).round().max(10.0))),
                ]);
            }
            commands::PartLayout::Ring => fields.push(("Antal (hela varvet):", "6".to_string())),
        }
        self.pending_part = Some((marks, NumberKind::Part(layout), Vec::new()));
        self.number_dialog = Some(NumberDialog { kind: NumberKind::Part(layout), fields });
    }

    /// Puts the pending part at `at`, scaled and rotated, laid out as asked.
    fn place_part(&mut self, marks: Vec<Mark>, layout: commands::PartLayout, values: &[f32], at: Pos2) {
        let value = |index: usize, default: f32| values.get(index).copied().filter(|v| v.is_finite()).unwrap_or(default);
        let scale = value(0, 1.0);
        let scale = if scale.abs() < 1e-6 { 1.0 } else { scale };
        // Counter-clockwise on paper, with y growing downwards on screen.
        let (sin, cos) = (-value(1, 0.0).to_radians()).sin_cos();
        let place = |offset: Vec2| -> Vec<Mark> {
            marks
                .iter()
                .cloned()
                .map(|mut mark| {
                    geometry::transform(
                        &mut mark,
                        &|p| {
                            let d = p.to_vec2() * scale;
                            at + offset + Vec2::new(d.x * cos - d.y * sin, d.x * sin + d.y * cos)
                        },
                        scale.abs(),
                    );
                    mark
                })
                .collect()
        };
        let offsets: Vec<Vec2> = match layout {
            commands::PartLayout::Rows => {
                let columns = value(2, 1.0).round().clamp(1.0, 100.0) as usize;
                let rows = value(3, 1.0).round().clamp(1.0, 100.0) as usize;
                let (dx, dy) = (value(4, 0.0), value(5, 0.0));
                // Rows go upwards on paper, as in EasyCAD.
                (0..rows)
                    .flat_map(|row| (0..columns).map(move |column| Vec2::new(column as f32 * dx, -(row as f32) * dy)))
                    .collect()
            }
            _ => vec![Vec2::ZERO],
        };
        self.checkpoint();
        let first = self.marks.len();
        for offset in offsets {
            self.marks.extend(place(offset));
        }
        let placed: Vec<usize> = (first..self.marks.len()).collect();
        self.status = format!("Infogade {} objekt", placed.len());
        if layout == commands::PartLayout::Ring {
            let count = value(2, 6.0);
            self.set_selection(placed);
            self.transform_selection(NumberKind::CircularArray, &[count]);
            self.status = "Ange centrum för den cirkulära matrisen".into();
        } else {
            self.set_selection(placed);
            self.select_tool(Tool::Select);
        }
    }

    fn transform_selection(&mut self, kind: NumberKind, values: &[f32]) {
        let selection = self.selection();
        self.pending_transform = Some((kind, values.to_vec()));
        self.select_tool(Tool::BasePoint);
        self.tool_selection = selection;
    }

    fn transform_about(&mut self, kind: NumberKind, values: &[f32], base: Pos2) {
        let selection: Vec<usize> =
            self.tool_selection.iter().copied().filter(|&index| index < self.marks.len()).collect();
        if selection.is_empty() {
            return;
        }
        self.checkpoint();
        let originals: Vec<Mark> = selection.iter().map(|&index| self.marks[index].clone()).collect();
        let rotate = |mark: &mut Mark, degrees: f32| {
            // Counter-clockwise on paper, with y growing downwards on screen.
            let (sin, cos) = (-degrees.to_radians()).sin_cos();
            geometry::transform(
                mark,
                &|p| {
                    let d = p - base;
                    base + Vec2::new(d.x * cos - d.y * sin, d.x * sin + d.y * cos)
                },
                1.0,
            );
        };
        match kind {
            NumberKind::ScaleXY => {
                let (x, y) = (values[0], values[1]);
                for &index in &selection {
                    geometry::transform(
                        &mut self.marks[index],
                        &|p| base + Vec2::new((p.x - base.x) * x, (p.y - base.y) * y),
                        (x.abs() * y.abs()).sqrt(),
                    );
                }
                self.status = format!("Skalad {x} × {y}");
            }
            NumberKind::ScaledCopies => {
                let count = values[0].round().clamp(1.0, 500.0) as i32;
                for step in 1..=count {
                    let factor = values[1].powi(step);
                    for original in &originals {
                        let mut copy = original.clone();
                        geometry::transform(&mut copy, &|p| base + (p - base) * factor, factor);
                        self.marks.push(copy);
                    }
                }
                self.status = format!("{count} skalade kopior");
            }
            _ => {
                let (count, angle) = if kind == NumberKind::CircularArray {
                    let count = values[0].round().clamp(2.0, 500.0);
                    (count as i32 - 1, 360.0 / count)
                } else {
                    (values[0].round().clamp(1.0, 500.0) as i32, values[1])
                };
                for step in 1..=count {
                    for original in &originals {
                        let mut copy = original.clone();
                        rotate(&mut copy, angle * step as f32);
                        self.marks.push(copy);
                    }
                }
                self.status = format!("{count} roterade kopior");
            }
        }
    }

    /// Flytta/kopiera till blad (MOVESHT, COPYSHT): the sheets to pick from.
    fn to_sheet_window(&mut self, ctx: &egui::Context) {
        let Some(copy) = self.to_sheet else {
            return;
        };
        let names = self.sheet_names();
        let floor = sheets::split(&self.active_sheet()).0;
        let mut open = true;
        let mut chosen = None;
        egui::Window::new(if copy { "Kopiera till blad" } else { "Flytta till blad" })
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                for name in &names {
                    if ui.button(name).clicked() {
                        chosen = Some(name.clone());
                    }
                }
            });
        self.to_sheet = open.then_some(copy);
        let Some(name) = chosen else {
            return;
        };
        self.to_sheet = None;
        let label = sheets::label(floor, &name);
        self.checkpoint();
        let selection = self.selection();
        for &index in &selection {
            if copy {
                let mut duplicate = self.marks[index].clone();
                duplicate.sheet.clone_from(&label);
                self.marks.push(duplicate);
            } else {
                self.marks[index].sheet.clone_from(&label);
            }
        }
        self.status = format!("{} objekt {} till {name}", selection.len(), if copy { "kopierade" } else { "flyttade" });
    }
}

#[test]
fn easycad_draw_commands_make_lines_circles_and_curves() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    let click = |studio: &mut Studio, x: f32, y: f32| {
        let tool = studio.tool.unwrap();
        studio.cad_tool(tool, true, false, 1.0, [x, y])
    };
    studio.run_command(&ctx, "|LINE;");
    assert_eq!((studio.tool, studio.construct), (Some(Tool::Construct), geometry::construct::Construct::Line));
    click(&mut studio, 0., 0.);
    click(&mut studio, 100., 0.);
    assert_eq!(studio.marks.len(), 1);
    assert_eq!(studio.marks[0].segments, vec![[[0., 0.], [100., 0.]]]);
    // CIR2 makes a real circle that CIRTAN-commands and dimensions can find.
    studio.run_command(&ctx, "|CIR2;");
    click(&mut studio, 200., 0.);
    click(&mut studio, 220., 0.);
    let circle = studio.marks.last().unwrap();
    assert_eq!(circle.tool, Tool::Circle);
    assert!((Pos2::from(circle.start).distance(Pos2::new(210., 0.))) < 0.01);
    assert!((Pos2::from(circle.start).distance(Pos2::from(circle.end)) - 10.0).abs() < 0.01);
    // CIRR asks for the radius first.
    studio.run_command(&ctx, "|CIRR;");
    assert!(matches!(studio.number_dialog.as_ref().map(|d| d.kind), Some(NumberKind::Construct)));
    studio.number_dialog = None;
    studio.apply_numbers(NumberKind::Construct, &[25.0]);
    click(&mut studio, 0., 300.);
    let circle = studio.marks.last().unwrap();
    assert!((Pos2::from(circle.start).distance(Pos2::from(circle.end)) - 25.0).abs() < 0.01);
    // A spline is ended with a right click; LINEA puts an arrowhead on the line.
    studio.run_command(&ctx, "|SPLINE;");
    for (x, y) in [(0., 500.), (50., 550.), (100., 500.)] {
        click(&mut studio, x, y);
    }
    let preview = studio.cad_tool(Tool::Construct, false, false, 1.0, [150., 550.]);
    assert_eq!(preview.len(), 1);
    let before = studio.marks.len();
    studio.cad_tool(Tool::Construct, false, true, 1.0, [150., 550.]);
    assert_eq!(studio.marks.len(), before + 1);
    studio.run_command(&ctx, "|LINEA;");
    click(&mut studio, 0., 700.);
    click(&mut studio, 100., 700.);
    assert_eq!(studio.marks.last().unwrap().segments.len(), 3);
    for command in ["|ELIPP;", "|ARCS;", "|ARC3;", "|ARCW;", "|DONUT;", "|CIR3;", "|POINT;", "|POLY;", "|BEZ;", "|PSPOLY;", "|CARCD;", "|ELIPA;", "|TANGENT;", "|CIRTAN3;", "|LNPRP;"] {
        studio.run_command(&ctx, command);
        assert_eq!(studio.tool, Some(Tool::Construct), "{command}");
    }
    for command in ["|DBLN;", "|RPOLY;", "|CIRD;", "|CIRTAN2;", "|LNPRPL;"] {
        studio.number_dialog = None;
        studio.run_command(&ctx, command);
        assert!(studio.number_dialog.is_some(), "{command}");
    }
}

#[test]
fn easycad_edit_commands_round_offset_split_and_order() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    let corner = drawing_path(&[[0., 0.], [100., 0.], [100., 100.]]).unwrap();
    studio.marks.push(corner);
    // Avrunda med trim: both lines shortened, the rounding added.
    studio.run_command(&ctx, "|TFIL;");
    studio.number_dialog = None;
    studio.apply_numbers(NumberKind::Corner, &[10.0]);
    assert_eq!(studio.tool, Some(Tool::RoundCorner));
    studio.cad_tool(Tool::RoundCorner, true, false, 1.0, [50., 0.]);
    studio.cad_tool(Tool::RoundCorner, true, false, 1.0, [100., 50.]);
    assert_eq!(studio.marks.len(), 2);
    assert_eq!(studio.marks[0].segments[0], [[0., 0.], [90., 0.]]);
    // Offset copy of the whole chain 5 to the side clicked.
    studio.run_command(&ctx, "|OFFSETCPY;");
    studio.number_dialog = None;
    studio.apply_numbers(NumberKind::Offset, &[5.0]);
    studio.cad_tool(Tool::Offset, true, false, 1.0, [50., 0.]);
    studio.cad_tool(Tool::Offset, true, false, 1.0, [50., -20.]);
    assert_eq!(studio.marks.len(), 3);
    let copy = absolute_segments(&studio.marks[2]);
    assert!(copy[0][0].distance(Pos2::new(0., -5.)) < 0.01, "{copy:?}");
    // Dela, infoga och radera nod.
    let mut studio = Studio::default();
    studio.marks.push(drawing_path(&[[0., 0.], [100., 0.], [100., 100.]]).unwrap());
    studio.run_command(&ctx, "|SPLIT;");
    studio.cad_tool(Tool::Split, true, false, 1.0, [40., 0.]);
    assert_eq!(studio.marks.len(), 2);
    assert_eq!(absolute_segments(&studio.marks[0]), vec![[Pos2::new(0., 0.), Pos2::new(40., 0.)]]);
    assert_eq!(absolute_segments(&studio.marks[1]).len(), 2);
    studio.run_command(&ctx, "|INSNODE;");
    studio.cad_tool(Tool::InsertNode, true, false, 1.0, [100., 50.]);
    assert_eq!(studio.marks[1].segments.len(), 3);
    studio.run_command(&ctx, "|DELNODE;");
    studio.cad_tool(Tool::DeleteNode, true, false, 1.0, [100., 50.]);
    studio.cad_tool(Tool::DeleteNode, true, false, 1.0, [100., 0.]);
    assert_eq!(absolute_segments(&studio.marks[1]), vec![[Pos2::new(40., 0.), Pos2::new(100., 100.)]]);
    // Trimma till längd: the end clicked near moves.
    studio.run_command(&ctx, "|TRIML;");
    studio.number_dialog = None;
    studio.apply_numbers(NumberKind::TrimLength, &[10.0]);
    studio.cad_tool(Tool::TrimLength, true, false, 1.0, [38., 0.]);
    assert_eq!(absolute_segments(&studio.marks[0]), vec![[Pos2::new(0., 0.), Pos2::new(10., 0.)]]);
    // Ritordning och sammanfoga.
    studio.set_selection(vec![0]);
    studio.run_command(&ctx, "|FRONT;");
    assert_eq!(studio.selection(), vec![1]);
    studio.run_command(&ctx, "|BACK;");
    assert_eq!(studio.selection(), vec![0]);
    studio.set_selection(vec![0, 1]);
    studio.run_command(&ctx, "|CONNECT;");
    assert_eq!(studio.marks.len(), 1);
    // Cirkulär matris om en baspunkt.
    studio.set_selection(vec![0]);
    studio.run_command(&ctx, "|CARY;");
    studio.number_dialog = None;
    studio.apply_numbers(NumberKind::CircularArray, &[4.0]);
    assert_eq!(studio.tool, Some(Tool::BasePoint));
    studio.cad_tool(Tool::BasePoint, true, false, 1.0, [0., 0.]);
    assert_eq!(studio.marks.len(), 4);
    // Kopplingsledning i färg.
    studio.run_command(&ctx, "lstyle solid;INKOPPLINGSLEDNINGOPT;11;11;INKOPPLINGSLEDNING;");
    assert_eq!((studio.tool, studio.draw_color), (Some(Tool::Wire), Some([168, 72, 0])));
    studio.run_command(&ctx, "|ORIGIN;");
    studio.cad_tool(Tool::SetOrigin, true, false, 1.0, [10., 10.]);
    assert_eq!(studio.tool, Some(Tool::Select));
}

/// Code page 437 (DOS) and Windows-1252 differ in the Swedish letters.
fn convert_charset(text: &str, to_dos: bool) -> String {
    const PAIRS: [(char, char); 7] = [
        ('å', '\u{86}'),
        ('ä', '\u{84}'),
        ('ö', '\u{94}'),
        ('Å', '\u{8F}'),
        ('Ä', '\u{8E}'),
        ('Ö', '\u{99}'),
        ('é', '\u{82}'),
    ];
    text.chars()
        .map(|c| {
            PAIRS
                .iter()
                .find(|(windows, dos)| if to_dos { *windows == c } else { *dos == c })
                .map_or(c, |(windows, dos)| if to_dos { *dos } else { *windows })
        })
        .collect()
}

/// Arkiv, makro and colour commands.
impl Studio {
    fn on_active_floor(&self, mark: &Mark) -> bool {
        let active = self.active_sheet();
        mark.sheet.is_empty() || sheets::split(&mark.sheet).0 == sheets::split(&active).0
    }

    fn info_window(&mut self, ctx: &egui::Context) {
        let Some((title, body)) = &self.info else {
            return;
        };
        let mut open = true;
        egui::Window::new(title.as_str())
            .id(egui::Id::new("info"))
            .open(&mut open)
            .collapsible(false)
            .default_width(360.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
                    ui.label(body.as_str());
                });
            });
        if !open {
            self.info = None;
        }
    }

    /// Skydda ritningen: the saved file read-only, or writable again.
    fn protect(&mut self) {
        let Some(path) = self.document_path.clone() else {
            self.status = "Spara ritningen först".into();
            return;
        };
        let result = std::fs::metadata(&path).and_then(|metadata| {
            let mut permissions = metadata.permissions();
            let protect = !permissions.readonly();
            #[allow(clippy::permissions_set_readonly_false)]
            permissions.set_readonly(protect);
            std::fs::set_permissions(&path, permissions).map(|()| protect)
        });
        self.status = match result {
            Ok(true) => "Ritningen är skyddad (skrivskyddad fil)".into(),
            Ok(false) => "Ritningen är inte längre skyddad".into(),
            Err(error) => format!("Kunde inte ändra skyddet: {error}"),
        };
    }

    /// The drawing files (EasyCraftEL, FCW, DXF) in the current drawing's folder.
    fn folder_drawings(&self) -> Vec<std::path::PathBuf> {
        let Some(folder) = self.document_path.as_ref().and_then(|path| path.parent()) else {
            return Vec::new();
        };
        let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension().is_some_and(|ext| {
                    ["json", "fcw", "dxf"].iter().any(|known| ext.eq_ignore_ascii_case(known))
                })
            })
            .collect();
        files.sort_by_key(|path| path.file_name().map(|name| name.to_string_lossy().to_lowercase()));
        files
    }

    /// OPENBP / OPENBC / OPENBN.
    fn open_neighbour(&mut self, step: i8) {
        let Some(current) = self.document_path.clone() else {
            self.status = "Ritningen är inte sparad än".into();
            return;
        };
        let files = self.folder_drawings();
        let at = files.iter().position(|path| *path == current).unwrap_or(0);
        let wanted = match step {
            0 => Some(at),
            -1 => at.checked_sub(1),
            _ => (at + 1 < files.len()).then_some(at + 1),
        };
        let Some(path) = wanted.and_then(|index| files.get(index)).cloned() else {
            self.status = "Ingen fler ritning i mappen".into();
            return;
        };
        if let Err(error) = self.open_path(path) {
            self.status = format!("Kunde inte öppna: {error}");
        }
    }

    fn rename_file(&mut self) {
        let Some(from) = rfd::FileDialog::new().set_title("Döp om ritning").pick_file() else {
            return;
        };
        let Some(to) = rfd::FileDialog::new()
            .set_title("Nytt namn")
            .set_directory(from.parent().unwrap_or(std::path::Path::new(".")))
            .set_file_name(from.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default())
            .save_file()
        else {
            return;
        };
        match std::fs::rename(&from, &to) {
            Ok(()) => {
                if self.document_path.as_ref() == Some(&from) {
                    self.document_path = Some(to.clone());
                }
                self.status = format!("Omdöpt till {}", to.display());
            }
            Err(error) => self.status = format!("Kunde inte döpa om: {error}"),
        }
    }

    fn delete_file(&mut self) {
        let Some(path) = rfd::FileDialog::new().set_title("Radera ritning").pick_file() else {
            return;
        };
        let sure = rfd::MessageDialog::new()
            .set_title("Radera")
            .set_description(format!("Radera {}?", path.display()))
            .set_buttons(rfd::MessageButtons::YesNo)
            .show()
            == rfd::MessageDialogResult::Yes;
        if !sure {
            return;
        }
        match std::fs::remove_file(&path) {
            Ok(()) => {
                if self.document_path.as_ref() == Some(&path) {
                    self.document_path = None;
                }
                self.status = format!("{} raderad", path.display());
            }
            Err(error) => self.status = format!("Kunde inte radera: {error}"),
        }
    }

    /// Konvertera filer: each FCW and DXF file in a folder saved beside it as JSON.
    fn convert_files(&mut self) {
        let Some(folder) = rfd::FileDialog::new().set_title("Mapp med FCW- och DXF-filer").pick_folder() else {
            return;
        };
        let (mut done, mut failed) = (0, 0);
        for path in std::fs::read_dir(&folder).into_iter().flatten().flatten().map(|entry| entry.path()) {
            let extension = path.extension().map(|ext| ext.to_string_lossy().to_lowercase()).unwrap_or_default();
            let Ok(bytes) = std::fs::read(&path) else { continue };
            let marks = match extension.as_str() {
                "fcw" => fcw_import::import_drawing(&bytes).map(|(marks, _)| marks).map_err(|error| error.to_string()),
                "dxf" | "dwg" => cad_text(&bytes).and_then(|text| import_dxf_on(&text, 1.0, 1)).map(|(marks, _)| marks).map_err(|error| error.to_string()),
                _ => continue,
            };
            let written = marks.and_then(|marks| {
                let document = Document { marks, notes: String::new(), revision: 0, active_sheet: String::new(), easyel_data: Vec::new(), indexed_pages: Default::default() };
                let json = serde_json::to_vec_pretty(&document).map_err(|error| error.to_string())?;
                std::fs::write(path.with_extension("json"), json).map_err(|error| error.to_string())
            });
            if written.is_ok() { done += 1 } else { failed += 1 }
        }
        self.status = format!("{done} filer konverterade · {failed} gick inte");
    }

    /// Skript: each line is run as a command.
    fn run_script(&mut self, ctx: &egui::Context, path: &std::path::Path) {
        let Ok(text) = std::fs::read_to_string(path) else {
            self.status = format!("Kunde inte läsa {}", path.display());
            return;
        };
        if self.script_step {
            // STEP: one command at a time from the step window.
            self.script_queue = text
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty() && !line.starts_with("//"))
                .map(String::from)
                .rev()
                .collect();
            self.status = format!("{} kommandon att köra stegvis", self.script_queue.len());
            return;
        }
        let mut count = 0;
        for line in text.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with("//")) {
            if self.read_aliases(line) {
                continue;
            }
            self.run_command(ctx, line);
            count += 1;
        }
        self.status = format!("{count} kommandon körda från {}", path.display());
    }

    /// `gl;O;offset1`: the letters O run offset1 from now on (several on one line).
    /// False when the line is no such definition.
    fn read_aliases(&mut self, line: &str) -> bool {
        let parts: Vec<&str> = line.split(';').map(str::trim).filter(|part| !part.is_empty()).collect();
        if !parts.first().is_some_and(|first| first.eq_ignore_ascii_case("gl")) {
            return false;
        }
        for group in parts.chunks(3) {
            if let [gl, key, command] = group {
                if gl.eq_ignore_ascii_case("gl") {
                    let key = key.to_uppercase();
                    self.aliases.retain(|(known, _)| *known != key);
                    self.aliases.push((key, (*command).to_string()));
                }
            }
        }
        true
    }

    fn macro_file() -> Option<std::path::PathBuf> {
        let base = std::env::var_os("APPDATA")?;
        Some(std::path::Path::new(&base).join("EasyCraftEL").join("makro.mac"))
    }

    /// Makro: the commands of this session saved, run again, edited or cleared.
    fn macro_command(&mut self, ctx: &egui::Context, op: commands::MacroOp) {
        use commands::MacroOp;
        match op {
            MacroOp::Save => {
                let Some(path) = rfd::FileDialog::new()
                    .add_filter("Makro", &["mac"])
                    .set_file_name("makro.mac")
                    .save_file()
                    .or_else(Self::macro_file)
                else {
                    return;
                };
                if let Some(folder) = path.parent() {
                    let _ = std::fs::create_dir_all(folder);
                }
                self.status = match std::fs::write(&path, self.command_log.join("\n")) {
                    Ok(()) => format!("{} kommandon sparade i {}", self.command_log.len(), path.display()),
                    Err(error) => format!("Kunde inte spara makrot: {error}"),
                };
            }
            MacroOp::Load => {
                if let Some(path) = rfd::FileDialog::new().add_filter("Makro", &["mac", "scr", "txt"]).pick_file() {
                    self.run_script(ctx, &path);
                }
            }
            MacroOp::Edit => {
                if let Some(path) = rfd::FileDialog::new().add_filter("Makro", &["mac", "scr", "txt"]).pick_file() {
                    #[cfg(windows)]
                    let _ = std::process::Command::new("notepad").arg(&path).spawn();
                    #[cfg(not(windows))]
                    open_externally(&path.display().to_string());
                }
            }
            MacroOp::Clear => {
                self.command_log.clear();
                self.status = "Makrot är tömt".into();
            }
            MacroOp::List => {
                let settings = serde_json::to_string_pretty(&self.settings).unwrap_or_default();
                let body = format!(
                    "Aktivt blad: {}\nLinjetyp: {}\nTextvärde: {}\nSteg: {:?}\nKommandon i makrot: {}\n\nInställningar:\n{settings}",
                    self.active_sheet(),
                    if self.line_style.is_empty() { "heldragen" } else { &self.line_style },
                    self.settings.text_height,
                    self.snap_step,
                    self.command_log.len()
                );
                self.info = Some(("Variabler".into(), body));
            }
        }
    }

    /// Färginställningar: the colour settings saved or loaded; DWGCMAP drops the
    /// objects' own colours on the active sheet.
    fn color_map(&mut self, op: u8) {
        match op {
            0 => {
                let Some(path) = rfd::FileDialog::new().add_filter("Färger", &["json"]).pick_file() else { return };
                match std::fs::read(&path).ok().and_then(|bytes| serde_json::from_slice::<Settings>(&bytes).ok()) {
                    Some(loaded) => {
                        self.settings.white_background = loaded.white_background;
                        self.settings.pdf_color = loaded.pdf_color;
                        self.settings.apply_theme();
                        let _ = self.settings.save();
                        self.status = "Färginställningar inlästa".into();
                    }
                    None => self.status = "Filen är inte en färginställning".into(),
                }
            }
            1 => {
                let Some(path) = rfd::FileDialog::new().add_filter("Färger", &["json"]).set_file_name("farger.json").save_file()
                else {
                    return;
                };
                let json = serde_json::to_vec_pretty(&self.settings).unwrap_or_default();
                self.status = match std::fs::write(&path, json) {
                    Ok(()) => format!("Färginställningar sparade i {}", path.display()),
                    Err(error) => format!("Kunde inte spara: {error}"),
                };
            }
            _ => self.recolor_active_sheet(None),
        }
    }

    /// Exportera texter: every text on the active floor, one per line.
    fn export_texts(&mut self) {
        let texts: Vec<String> = self
            .marks
            .iter()
            .filter(|mark| self.on_active_floor(mark))
            .flat_map(|mark| {
                let own = (mark.tool == Tool::Text).then(|| mark.text.clone());
                own.into_iter().chain(mark.labels.iter().map(|label| label.text.clone()))
            })
            .filter(|text| !text.trim().is_empty() && !text.starts_with('#'))
            .collect();
        let Some(path) = rfd::FileDialog::new().add_filter("Text", &["txt"]).set_file_name("texter.txt").save_file() else {
            return;
        };
        self.status = match std::fs::write(&path, texts.join("\r\n")) {
            Ok(()) => format!("{} texter exporterade", texts.len()),
            Err(error) => format!("Kunde inte spara: {error}"),
        };
    }
}

#[test]
fn file_view_macro_and_text_commands() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    assert_eq!(
        commands::parse("TEMPLATEM;#Ritramar\\Fler\\Liggande A4.FCT;NEW;"),
        Some(vec![
            commands::Action::Template("#Ritramar\\Fler\\Liggande A4.FCT".into()),
            commands::Action::New
        ])
    );
    studio.apply(&ctx, commands::Action::Template("#Ritramar\\Fler\\Liggande A4.FCT".into()));
    assert_eq!(studio.template, "Fler\\Liggande A4.FCT".replace('\\', "/"));
    studio.apply(&ctx, commands::Action::Template("#Ritramar\\METRIC.FCT".into()));
    assert!(studio.template.is_empty());
    // FLIP undoes, then redoes.
    studio.checkpoint();
    studio.marks.push(Mark::new(Tool::Wire, [0., 0.], [10., 0.]));
    studio.run_command(&ctx, "|FLIP;");
    assert!(studio.marks.is_empty());
    studio.run_command(&ctx, "|FLIP;");
    assert_eq!(studio.marks.len(), 1);
    studio.run_command(&ctx, "|EXTENTS;");
    assert!(studio.info.as_ref().is_some_and(|(_, body)| body.contains("Bredd: 10")));
    // A saved view comes back with ZNAME, while ZNAME;Hela zooms out.
    studio.view_offset = Vec2::new(5.0, 6.0);
    studio.run_command(&ctx, "|SVNAME;;");
    studio.view_offset = Vec2::ZERO;
    studio.run_command(&ctx, "~ZNAME;^D;");
    assert_eq!(studio.view_offset, Vec2::new(5.0, 6.0));
    assert_eq!(commands::parse("~ZNAME;Hela;"), Some(vec![commands::Action::ZoomAll]));
    studio.run_command(&ctx, "|othermenus;");
    let (entries, _) = studio.context_menu.take().unwrap();
    assert!(entries.iter().any(|entry| entry.label == "KNX" && entry.command.contains("Fler\\KNX.mnu")));
    assert!(entries.iter().all(|entry| commands::parse(&entry.command).is_some()));
    // The commands run are the macro; CLEARM empties it.
    assert!(studio.command_log.iter().any(|command| command == "|FLIP;"));
    studio.run_command(&ctx, "|CLEARM;");
    assert!(studio.command_log.is_empty());
    assert_eq!(convert_charset("Rör Åby", true), "R\u{94}r \u{8F}by");
    assert_eq!(convert_charset(&convert_charset("Rör Åby", true), false), "Rör Åby");
    for command in ["|PRINT;", "|NOTES;", "|pdfinfo;", "|UNITS;", "|XPCFG;", "|PASTE;", "|dwgoutd;", "|TED;", "|TEXEDIT;", "|lmark;", "|SBFNYRAM;", "fstyle hollow;tball;", "|ELNEWMAPP;;ELNEW;", "|BKGND;", "|DISCARD;", "|OPENBC;"] {
        assert!(commands::parse(command).is_some(), "{command}");
    }
}

/// Kretsschema: names (benämningar), cross references, part numbers and pages.
impl Studio {
    /// Every name given to a symbol, with the symbol's index and page.
    fn names(&self) -> Vec<(String, usize, u32)> {
        let mut names = Vec::new();
        for (index, mark) in self.marks.iter().enumerate() {
            if mark.tool != Tool::ImportedSymbol || feed_kind(&mark.text).is_some() {
                continue;
            }
            let page = sheets::split(&mark.sheet).0;
            for label in &mark.labels {
                if designations::split(&label.text).is_some() && !designations::is_reference(&label.text) {
                    names.push((label.text.trim().to_string(), index, page));
                }
            }
        }
        names
    }

    /// A symbol just placed gets its name by the text rules: at once, or in a
    /// dialog (with the next free name proposed).
    fn name_symbol(&mut self, index: usize) {
        if let Some(name) = self.pending_designation.take() {
            // OVERVAKNING: the auxiliary contact gets its contactor's name.
            let mark = &self.marks[index];
            let bounds = geometry::shapes(mark)
                .bounds()
                .unwrap_or(egui::Rect::from_center_size(Pos2::from(mark.start), Vec2::splat(18.0)));
            let start = Pos2::new(bounds.max.x + 4.0, bounds.center().y + 5.0) - Pos2::from(mark.start);
            let width = name.chars().count() as f32 * self.settings.text_height * 0.6;
            let end = start + Vec2::new(width, -self.settings.text_height);
            self.marks[index].labels.push(SymbolLabel { start: start.into(), end: end.into(), text: name.clone() });
            self.status = format!("Hjälpkontakt till {name}");
            self.number_contact(index);
            return;
        }
        if let Some(kind) = feed_kind(&self.marks[index].text) {
            self.name_feed(index, kind);
            return;
        }
        let Some(prefix) = self.symbol_prefix else {
            return;
        };
        let mode = self
            .settings
            .text_rules
            .iter()
            .find(|rule| rule.prefix == prefix)
            .map_or(designations::Mode::AskWithProposal, |rule| rule.mode);
        if mode == designations::Mode::None {
            return;
        }
        let names = self.names();
        let number = designations::next_free(names.iter().map(|(name, ..)| name.as_str()), prefix);
        let name = designations::format(prefix, number, self.settings.designation_dash);
        let mark = &self.marks[index];
        let bounds = geometry::shapes(mark)
            .bounds()
            .unwrap_or(egui::Rect::from_center_size(Pos2::from(mark.start), Vec2::splat(18.0)));
        let anchor = [bounds.max.x + 4.0, bounds.center().y + 5.0];
        if mode == designations::Mode::Automatic {
            let width = name.chars().count() as f32 * self.settings.text_height * 0.6;
            let start = Pos2::from(anchor) - Pos2::from(mark.start);
            let end = start + Vec2::new(width, -self.settings.text_height);
            self.marks[index].labels.push(SymbolLabel { start: start.into(), end: end.into(), text: name.clone() });
            self.status = format!("Benämning {name}");
            self.number_contact(index);
        } else {
            let value = if mode == designations::Mode::AskWithProposal { name } else { String::new() };
            self.text_dialog = Some(TextDialog { anchor, existing: None, value, frame: TextFrame::SymbolLabel(index) });
        }
    }

    /// Textregler (TEXTREGLER, ELBET).
    fn text_rules_window(&mut self, ctx: &egui::Context) {
        if !self.show_text_rules {
            return;
        }
        let mut open = true;
        let mut changed = false;
        let settings = &mut self.settings;
        egui::Window::new("Textregler").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.label("Hur symbolerna i kretsschema får sin benämning när de sätts in:");
            egui::Grid::new("text_rules").num_columns(3).striped(true).show(ui, |ui| {
                for (prefix, what) in designations::PREFIXES {
                    if !settings.text_rules.iter().any(|rule| rule.prefix == prefix) {
                        settings.text_rules.push(designations::TextRule {
                            prefix: prefix.into(),
                            mode: designations::Mode::AskWithProposal,
                        });
                    }
                    let rule = settings.text_rules.iter_mut().find(|rule| rule.prefix == prefix).unwrap();
                    ui.strong(prefix);
                    ui.label(what);
                    egui::ComboBox::from_id_salt(("rule", prefix)).selected_text(rule.mode.label()).show_ui(ui, |ui| {
                        for mode in designations::Mode::ALL {
                            changed |= ui.selectable_value(&mut rule.mode, mode, mode.label()).changed();
                        }
                    });
                    ui.end_row();
                }
            });
            changed |= ui.checkbox(&mut settings.designation_dash, "IEC-logik: benämningar med minus (-K1)").changed();
            ui.horizontal(|ui| {
                ui.label("Korsreferenser visar:");
                egui::ComboBox::from_id_salt("reference_format").selected_text(settings.reference_format.label()).show_ui(ui, |ui| {
                    for format in ReferenceFormat::ALL {
                        changed |= ui.selectable_value(&mut settings.reference_format, format, format.label()).changed();
                    }
                });
            });
            if ui.button("Standardregler").clicked() {
                settings.text_rules = designations::default_rules();
                changed = true;
            }
        });
        self.show_text_rules = open;
        if changed {
            let _ = self.settings.save();
        }
    }

    /// Uppdatera alla korsreferenser: under each named symbol, the other pages its
    /// name is used on (`/2,/5`); warns about a name used twice on one page.
    fn update_references(&mut self) {
        let names = self.names();
        let mut pages: std::collections::BTreeMap<String, Vec<(usize, u32)>> = Default::default();
        for (name, index, page) in &names {
            pages.entry(name.to_uppercase()).or_default().push((*index, *page));
        }
        self.checkpoint();
        let places = self.reference_places();
        let height = self.settings.text_height * 0.7;
        let mut written = 0;
        let mut warnings = Vec::new();
        for mark in &mut self.marks {
            mark.labels.retain(|label| !designations::is_reference(&label.text));
        }
        for (name, uses) in &pages {
            let mut seen = Vec::new();
            for (_, page) in uses {
                if seen.contains(page) && uses.iter().filter(|(_, other)| other == page).count() > 2 {
                    warnings.push(format!("{name} används många gånger på blad {page}"));
                }
                seen.push(*page);
            }
            for &(index, page) in uses {
                let mut others: Vec<(u32, String)> = uses
                    .iter()
                    .filter(|(_, other)| *other != page)
                    .map(|&(other_index, other)| (other, places[other_index].clone()))
                    .collect();
                others.sort();
                others.dedup();
                if others.is_empty() {
                    continue;
                }
                let text = others.into_iter().map(|(_, place)| place).collect::<Vec<_>>().join(",");
                let mark = &mut self.marks[index];
                let bounds = geometry::shapes(mark)
                    .bounds()
                    .unwrap_or(egui::Rect::from_center_size(Pos2::from(mark.start), Vec2::splat(18.0)));
                let width = text.chars().count() as f32 * height * 0.6;
                let start = Pos2::new(bounds.center().x - width / 2.0, bounds.max.y + height + 2.0) - Pos2::from(mark.start);
                mark.labels.push(SymbolLabel {
                    start: start.into(),
                    end: (start + Vec2::new(width, -height)).into(),
                    text,
                });
                written += 1;
            }
        }
        written += self.feed_references();
        // Contacts with the same number under one name.
        warnings.extend(self.contact_report(None).lines().filter_map(|line| line.trim().strip_prefix("Varning: ").map(str::to_string)));
        warnings.sort();
        warnings.dedup();
        self.info = Some((
            "Uppdatera alla korsreferenser".into(),
            format!(
                "{written} korsreferenser skrivna för {} benämningar.\n{}",
                pages.len(),
                if warnings.is_empty() { "Inga varningar.".to_string() } else { warnings.join("\n") }
            ),
        ));
    }

    /// Exportera märkning (LISTOR): name, symbol and page on each line.
    fn export_marking(&mut self) {
        let mut names = self.names();
        names.sort_by(|a, b| a.0.cmp(&b.0));
        let mut lines = vec!["Benämning;Symbol;Blad".to_string()];
        for (name, index, page) in &names {
            lines.push(format!("{name};{};{page}", self.marks[*index].text));
        }
        let Some(path) = rfd::FileDialog::new().add_filter("Text", &["txt", "csv"]).set_file_name("markning.txt").save_file()
        else {
            return;
        };
        self.status = match std::fs::write(&path, lines.join("\r\n")) {
            Ok(()) => format!("{} benämningar exporterade", names.len()),
            Err(error) => format!("Kunde inte spara: {error}"),
        };
    }

    /// X nummer (XNUMTBL) or every name with its pages (KUNUSED).
    fn name_table(&mut self, prefix: Option<char>) {
        let mut table: std::collections::BTreeMap<String, Vec<u32>> = Default::default();
        for (name, _, page) in self.names() {
            let wanted = prefix.is_none_or(|letter| {
                designations::split(&name).is_some_and(|(used, _)| used.eq_ignore_ascii_case(&letter.to_string()))
            });
            if wanted {
                table.entry(name).or_default().push(page);
            }
        }
        let body = if table.is_empty() {
            "Inga benämningar i ritningen.".to_string()
        } else {
            table
                .iter()
                .map(|(name, pages)| {
                    let pages: Vec<String> = pages.iter().map(u32::to_string).collect();
                    format!("{name}\t{} st\tblad {}", pages.len(), pages.join(", "))
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        let title = if prefix == Some('X') { "X nummer" } else { "Benämningar och kontakter" };
        self.info = Some((title.into(), body));
    }

    fn next_part_number(&self) -> u32 {
        self.marks
            .iter()
            .flat_map(|mark| {
                let own = (mark.tool == Tool::Text).then_some(mark.text.as_str());
                own.into_iter().chain(mark.labels.iter().map(|label| label.text.as_str()))
            })
            .filter_map(designations::part_number)
            .max()
            .unwrap_or(0)
            + 1
    }

    /// Partnummer: the next number beside the clicked symbol, or removed again.
    fn part_number_click(&mut self, tool: Tool, here: Pos2, reach: f32) {
        let symbol = self.marks.iter().enumerate().rev().find(|(_, mark)| {
            count_name(mark).is_some() && self.on_active_sheet(mark) && hit_distance(mark, here) <= reach.max(6.0)
        });
        if tool == Tool::PartNumberErase {
            let text = self.marks.iter().rposition(|mark| {
                mark.tool == Tool::Text
                    && designations::part_number(&mark.text).is_some()
                    && self.on_active_sheet(mark)
                    && hit_distance(mark, here) <= reach.max(6.0)
            });
            if let Some(index) = text {
                self.checkpoint();
                self.marks.remove(index);
                self.status = "Partnumret borttaget".into();
            } else if let Some((index, _)) = symbol {
                self.checkpoint();
                self.marks[index].labels.retain(|label| designations::part_number(&label.text).is_none());
                self.status = "Partnumret borttaget".into();
            } else {
                self.status = "Inget partnummer där".into();
            }
            return;
        }
        let Some((index, mark)) = symbol else {
            self.status = "Ingen symbol där".into();
            return;
        };
        let text = format!("({})", self.next_part_number());
        let bounds = geometry::shapes(mark)
            .bounds()
            .unwrap_or(egui::Rect::from_center_size(Pos2::from(mark.start), Vec2::splat(18.0)));
        let height = self.settings.text_height * 0.7;
        let width = text.chars().count() as f32 * height * 0.6;
        let start = Pos2::new(bounds.min.x - width - 3.0, bounds.min.y + height) - Pos2::from(mark.start);
        self.checkpoint();
        self.marks[index].labels.push(SymbolLabel { start: start.into(), end: (start + Vec2::new(width, -height)).into(), text: text.clone() });
        self.status = format!("Partnummer {text}");
    }

    /// Sammanställ revideringsmoln (RMOLNINFO).
    fn revision_summary(&mut self) {
        let mut lines: Vec<String> = Vec::new();
        for mark in self.marks.iter().filter(|mark| mark.tool == Tool::Path && mark.text == REVISION_TAG) {
            let (page, sheet) = sheets::split(&mark.sheet);
            let letter = mark.labels.first().map_or("moln", |label| label.text.as_str());
            let kind = if mark.labels.is_empty() { "Revideringsmoln" } else { "Revideringspil" };
            lines.push(format!("Blad {page} {sheet}: {kind} {letter}"));
        }
        lines.sort();
        self.info = Some((
            "Sammanställ revideringsmoln".into(),
            if lines.is_empty() {
                "Inga revideringsmoln i ritningen.".into()
            } else {
                format!("Senaste revision: {}\n\n{}", char::from(b'A' + self.revision), lines.join("\n"))
            },
        ));
    }

    /// Typsnitt/storlek text (CHTEXT).
    fn set_text_height(&mut self, height: f32) {
        if height <= 0.0 {
            self.status = "Höjden måste vara större än noll".into();
            return;
        }
        let selection = self.selection();
        let indices: Vec<usize> = if selection.is_empty() {
            (0..self.marks.len()).filter(|&index| self.on_active_floor(&self.marks[index])).collect()
        } else {
            selection
        };
        self.checkpoint();
        let mut count = 0;
        for index in indices {
            let mark = &mut self.marks[index];
            if mark.tool == Tool::Text {
                let lines = mark.text.lines().map(|line| line.chars().count()).max().unwrap_or(0) as f32;
                mark.end = [mark.start[0] + lines * height * 0.6, mark.start[1] - height];
                count += 1;
            }
        }
        if self.selection().is_empty() {
            self.settings.text_height = height;
            let _ = self.settings.save();
        }
        self.status = format!("{count} texter fick höjden {height}");
    }

    /// Döp om blad: the active page gets another number.
    fn rename_page(&mut self, number: f32) {
        let new = number.round();
        if !(1.0..=999.0).contains(&new) {
            self.status = "Bladnumret ska vara mellan 1 och 999".into();
            return;
        }
        let new = new as u32;
        let active = self.active_sheet();
        let (old, name) = sheets::split(&active);
        if self.marks.iter().any(|mark| !mark.sheet.is_empty() && sheets::split(&mark.sheet).0 == new) && new != old {
            self.status = format!("Blad {new} används redan");
            return;
        }
        self.checkpoint();
        for mark in &mut self.marks {
            let (page, sheet) = sheets::split(&mark.sheet);
            if page == old && !mark.sheet.is_empty() {
                mark.sheet = sheets::label(new, sheet);
            }
        }
        self.set_sheet(sheets::label(new, name));
    }

    /// Omnumrera alla blad: the pages in use become 1, 2, 3 … in their order.
    fn renumber_pages(&mut self) {
        let mut pages: Vec<u32> = self.marks.iter().filter(|mark| !mark.sheet.is_empty()).map(|mark| sheets::split(&mark.sheet).0).collect();
        pages.sort_unstable();
        pages.dedup();
        self.checkpoint();
        for mark in self.marks.iter_mut().filter(|mark| !mark.sheet.is_empty()) {
            let (page, sheet) = sheets::split(&mark.sheet);
            let new = pages.iter().position(|&known| known == page).unwrap_or(0) as u32 + 1;
            mark.sheet = sheets::label(new, sheet);
        }
        let active = self.active_sheet();
        let (page, name) = sheets::split(&active);
        let new = pages.iter().position(|&known| known == page).map_or(1, |at| at as u32 + 1);
        self.set_sheet(sheets::label(new, name));
        self.status = format!("{} blad omnumrerade", pages.len());
    }

    /// Kopiera blad från annan ritning: read it and list its pages.
    fn pick_pages_to_copy(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Ritningar", &["json", "fcw", "dxf", "dwg"])
            .pick_file()
        else {
            return;
        };
        let marks = std::fs::read(&path).map_err(|error| error.to_string()).and_then(|bytes| {
            let extension = path.extension().map(|ext| ext.to_string_lossy().to_lowercase()).unwrap_or_default();
            match extension.as_str() {
                "fcw" => fcw_import::import_drawing(&bytes).map(|(marks, _)| marks).map_err(|error| error.to_string()),
                "dxf" | "dwg" => cad_text(&bytes).and_then(|text| import_dxf_on(&text, 1.0, 1)).map(|(marks, _)| marks).map_err(|error| error.to_string()),
                _ => Document::read(&bytes).map(|document| document.marks).map_err(|error| error.to_string()),
            }
        });
        match marks {
            Ok(marks) => {
                let mut pages: Vec<u32> = marks.iter().map(|mark| sheets::split(&mark.sheet).0).collect();
                pages.sort_unstable();
                pages.dedup();
                self.page_import = Some((marks, pages.into_iter().map(|page| (page, true)).collect()));
            }
            Err(error) => self.status = format!("Kunde inte läsa ritningen: {error}"),
        }
    }

    fn page_import_window(&mut self, ctx: &egui::Context) {
        let Some((_, pages)) = &mut self.page_import else {
            return;
        };
        let mut open = true;
        let mut copy = false;
        egui::Window::new("Kopiera blad från annan ritning").open(&mut open).collapsible(false).show(ctx, |ui| {
            for (page, wanted) in pages.iter_mut() {
                ui.checkbox(wanted, format!("Blad {page}"));
            }
            copy = ui.button("Kopiera").clicked();
        });
        if !open {
            self.page_import = None;
        }
        if copy {
            if let Some((marks, pages)) = self.page_import.take() {
                let chosen: Vec<u32> = pages.into_iter().filter(|(_, wanted)| *wanted).map(|(page, _)| page).collect();
                self.copy_pages(marks, &chosen);
            }
        }
    }

    /// The first chosen page goes onto the active page, the others after the last page.
    fn copy_pages(&mut self, marks: Vec<Mark>, chosen: &[u32]) {
        if chosen.is_empty() {
            return;
        }
        let (active, _) = sheets::split(&self.active_sheet());
        let last = self.marks.iter().filter(|mark| !mark.sheet.is_empty()).map(|mark| sheets::split(&mark.sheet).0).max().unwrap_or(active);
        self.checkpoint();
        let mut count = 0;
        for mark in marks {
            let (page, sheet) = sheets::split(&mark.sheet);
            let Some(at) = chosen.iter().position(|&wanted| wanted == page) else { continue };
            let target = if at == 0 { active } else { last.max(active) + at as u32 };
            let mut copy = mark.clone();
            copy.sheet = sheets::label(target, if mark.sheet.is_empty() { "Blad" } else { sheet });
            self.marks.push(copy);
            count += 1;
        }
        self.status = format!("{} blad kopierade · {count} objekt", chosen.len());
    }

    /// Flytta ram från varje blad: the selected frame goes onto this page's frame
    /// sheet, and the same objects on the other pages are removed.
    fn move_frame(&mut self) {
        let selection = self.selection();
        if selection.is_empty() {
            self.select_tool(Tool::Select);
            self.status = "Markera ramen på ett blad och välj kommandot igen".into();
            return;
        }
        let (page, _) = sheets::split(&self.active_sheet());
        let frame = sheets::label(page, FRAME_SHEET);
        let originals: Vec<Mark> = selection.iter().map(|&index| self.marks[index].clone()).collect();
        let same = |a: &Mark, b: &Mark| {
            a.tool == b.tool && a.start == b.start && a.end == b.end && a.segments == b.segments && a.text == b.text
        };
        self.checkpoint();
        for &index in &selection {
            self.marks[index].sheet.clone_from(&frame);
        }
        let before = self.marks.len();
        let mut index = 0;
        self.marks.retain(|mark| {
            let keep = selection.contains(&index) || !originals.iter().any(|original| same(original, mark));
            index += 1;
            keep
        });
        self.set_selection(Vec::new());
        self.status = format!("Ramen ligger på {frame} · {} kopior borttagna", before - self.marks.len());
    }

    /// Konvertera ett rutnät av sidor: each frame beside the first moves onto a
    /// page of its own, in the first frame's place.
    fn pages_to_sheets(&mut self) {
        let frames = self.frame_areas();
        if frames.len() < 2 {
            self.status = "Hittar inte flera ritramar på bladet".into();
            return;
        }
        let (page, _) = sheets::split(&self.active_sheet());
        let last = self.marks.iter().filter(|mark| !mark.sheet.is_empty()).map(|mark| sheets::split(&mark.sheet).0).max().unwrap_or(page);
        let first = frames[0];
        self.checkpoint();
        for (at, area) in frames.iter().enumerate().skip(1) {
            let target = last + at as u32;
            let shift = first.min - area.min;
            for mark in self.marks.iter_mut() {
                let (mark_page, sheet) = sheets::split(&mark.sheet);
                if mark_page != page || !area.contains_rect(mark_bounds(mark)) {
                    continue;
                }
                let sheet = sheet.to_string();
                geometry::transform(mark, &|p| p + shift, 1.0);
                mark.sheet = sheets::label(target, &sheet);
            }
        }
        self.status = format!("{} sidor flyttade till egna blad", frames.len() - 1);
    }
}

#[test]
fn contacts_get_the_next_free_numbers_of_their_name() {
    let mut studio = Studio::default();
    let contact = |studio: &mut Studio, kind: &str| {
        let mut mark = Mark::new(Tool::ImportedSymbol, [0., 0.], [0., 0.]);
        mark.segments = vec![[[0., 0.], [0., 40.]]];
        mark.text = format!("slukon · {kind}");
        studio.marks.push(mark);
        let index = studio.marks.len() - 1;
        studio.pending_designation = Some("K1".into());
        studio.name_symbol(index);
        studio.marks[index].labels.iter().skip(1).map(|label| label.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(contact(&mut studio, "A"), ["13", "14"]);
    assert_eq!(contact(&mut studio, "B"), ["21", "22"]);
    assert_eq!(contact(&mut studio, "A"), ["33", "34"]);
    // A hand-made double is reported, and the next free row is offered.
    let mut double = studio.marks[0].clone();
    double.labels.truncate(1);
    double.labels.push(SymbolLabel { start: [0., 0.], end: [5., -5.], text: "23".into() });
    studio.marks.push(double);
    let report = studio.contact_report(None);
    assert!(report.contains("K1: använda rader 1, 2, 2, 3 · nästa lediga rad 4"), "{report}");
    assert!(report.contains("Varning: K1 rad 2"), "{report}");
    assert_eq!(commands::parse("|kunused;"), Some(vec![commands::Action::UnusedContacts]));
    // A coil K1 whose kontaktspegel has 13-14, 21-22 and 31-32-34: only those are offered.
    let mut studio = Studio::default();
    let mut coil = Mark::new(Tool::ImportedSymbol, [0., 0.], [0., 0.]);
    for text in ["K1", "13", "14", "21", "22", "31", "32", "34"] {
        coil.labels.push(SymbolLabel { start: [0., 0.], end: [1., -1.], text: text.into() });
    }
    studio.marks.push(coil);
    assert_eq!(contact(&mut studio, "A"), ["13", "14"]);
    assert_eq!(contact(&mut studio, "A"), ["31", "34"], "the changeover's closing side");
    assert_eq!(contact(&mut studio, "A"), Vec::<String>::new(), "no closing contact left");
    assert!(studio.status.contains("ingen ledig slutande"), "{}", studio.status);
    assert_eq!(contact(&mut studio, "B"), ["21", "22"]);
    let report = studio.contact_report(Some("K1"));
    assert!(report.contains("nästa lediga ingen"), "{report}");
}

#[test]
fn schematic_names_references_part_numbers_and_pages() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    studio.insert_symbol("#Symbol\\Vertikal\\Misc\\plint", 1);
    assert_eq!(studio.symbol_prefix, Some("X"));
    // Automatic: X1, X2; asking proposes the next free one.
    studio.settings.text_rules = designations::default_rules();
    studio.settings.text_rules.iter_mut().for_each(|rule| rule.mode = designations::Mode::Automatic);
    let symbol = |studio: &mut Studio, page: u32| {
        let mut mark = Mark::new(Tool::ImportedSymbol, [100. * page as f32, 0.], [100. * page as f32, 0.]);
        mark.segments = vec![[[0., 0.], [10., 10.]]];
        mark.text = "plint · A".into();
        mark.sheet = sheets::label(page, "Blad");
        studio.marks.push(mark);
        let index = studio.marks.len() - 1;
        studio.name_symbol(index);
        index
    };
    let first = symbol(&mut studio, 1);
    let second = symbol(&mut studio, 2);
    assert_eq!(studio.marks[first].labels[0].text, "X1");
    assert_eq!(studio.marks[second].labels[0].text, "X2");
    studio.settings.text_rules.iter_mut().for_each(|rule| rule.mode = designations::Mode::AskWithProposal);
    let third = symbol(&mut studio, 3);
    let dialog = studio.text_dialog.take().unwrap();
    assert_eq!(dialog.value, "X3");
    assert!(matches!(dialog.frame, TextFrame::SymbolLabel(index) if index == third));
    // The same name on pages 1 and 3 gets cross references both ways.
    studio.marks[third].labels.push(SymbolLabel { start: [12., 0.], end: [30., -10.], text: "X1".into() });
    studio.run_command(&ctx, "|elupdrefall;");
    assert!(studio.marks[first].labels.iter().any(|label| label.text == "/3"));
    assert!(studio.marks[third].labels.iter().any(|label| label.text == "/1"));
    studio.run_command(&ctx, "|elupdrefall;");
    assert_eq!(studio.marks[first].labels.iter().filter(|label| label.text == "/3").count(), 1);
    studio.run_command(&ctx, "|xnumtbl;");
    assert!(studio.info.as_ref().unwrap().1.contains("X1\t2 st\tblad 1, 3"));
    // Partnummer.
    studio.active_sheet = sheets::label(1, "Blad");
    studio.run_command(&ctx, "|noll;");
    studio.cad_tool(Tool::PartNumber, true, false, 1.0, [105., 5.]);
    assert!(studio.marks[first].labels.iter().any(|label| label.text == "(1)"));
    studio.run_command(&ctx, "|nollins;");
    assert_eq!(studio.pending_text.as_deref(), Some("(2)"));
    studio.run_command(&ctx, "|nolldel;");
    studio.cad_tool(Tool::PartNumberErase, true, false, 1.0, [105., 5.]);
    assert!(studio.marks[first].labels.iter().all(|label| label.text != "(1)"));
    // Pages: renumbered 1, 2, 3 → after a move, and renamed.
    studio.marks[third].sheet = sheets::label(7, "Blad");
    studio.run_command(&ctx, "|pagereorder;");
    assert_eq!(sheets::split(&studio.marks[third].sheet).0, 3);
    studio.apply_numbers(NumberKind::RenamePage, &[9.0]);
    assert_eq!(sheets::split(&studio.marks[first].sheet).0, 9);
    // Språk: LANGDEP stores the other language, LANGUAGE swaps.
    let mut text = drawing_text([0., 0.], 10.0, "Motor".into());
    text.other_language = "Engine".into();
    studio.marks.push(text);
    studio.run_command(&ctx, "|LANGUAGE;");
    assert_eq!(studio.marks.last().unwrap().text, "Engine");
    studio.run_command(&ctx, "|LANGUAGE;");
    assert_eq!(studio.marks.last().unwrap().text, "Motor");
    studio.run_command(&ctx, "|RMOLNINFO;");
    assert!(studio.info.as_ref().unwrap().1.contains("Inga revideringsmoln"));
    studio.set_selection(Vec::new());
    studio.apply_numbers(NumberKind::TextHeight, &[5.0]);
    assert_eq!(studio.settings.text_height, 5.0);
    assert_eq!(commands::parse("|;"), Some(Vec::new()));
    assert_eq!(commands::parse("loadbetm;#Ritramar\\normal.BET;"), Some(vec![commands::Action::ResetTextRules]));
}

/// Symbols, PLC, KNX and phase order.
impl Studio {
    /// A symbol made here (Allmän apparat, Kontaktspegel) placed like a library symbol.
    fn place_generated_symbol(
        &mut self,
        segments: Vec<[[f32; 2]; 2]>,
        labels: Vec<SymbolLabel>,
        name: &str,
        prefix: Option<&'static str>,
    ) {
        self.symbol_segments = segments;
        self.symbol_labels = labels;
        self.symbol_fills.clear();
        self.symbol_layer = None;
        self.symbol_file = None;
        self.symbol_name = name.to_string();
        self.select_tool(Tool::ImportedSymbol);
        self.symbol_prefix = prefix;
        self.status = format!("{name}: ange var den ska stå");
    }

    /// SAKRINGAR, PLCMODUL and KNX: the symbol menus to choose from.
    fn choices(&mut self, ctx: &egui::Context, key: &str) {
        let menus: &[(&str, &str)] = match key {
            "sakringar" => &[
                ("1-fas enskilda", "vertikal\\1FasEnskilda"),
                ("3-fas enskilda", "vertikal\\3FasEnskilda"),
                ("Matningar", "vertikal\\Matning"),
                ("1-fas matningar (horisontellt)", "horison\\1Fas"),
                ("3-fas matningar (horisontellt)", "horison\\3Fas"),
                ("3-fas med plint (horisontellt)", "horison\\3FasPlint"),
            ],
            "plc" => &[
                ("PLC ingångar", "vertikal\\plcin1"),
                ("PLC ingångar 1 (horisontellt)", "horison\\plcin1"),
                ("PLC ingångar 2 (horisontellt)", "horison\\plcin2"),
                ("PLC ingångar 3 (horisontellt)", "horison\\plcin3"),
                ("PLC utgångar (horisontellt)", "horison\\plcut"),
                ("PLC enskilda (horisontellt)", "horison\\plcensk"),
            ],
            "knx" => &[
                ("KNX aktorer (utgångar)", "KNX\\outputs"),
                ("KNX ingångar", "KNX\\inputs"),
                ("KNX givare", "KNX\\Givare"),
                ("KNX knappar", "KNX\\Knappar"),
                ("KNX tidur", "KNX\\Tidur"),
                ("KNX buss", "KNX\\knxbuss"),
            ],
            // Teleregistrering: structure codes start with =, document codes with &.
            "strukturkod" | "dokumentkod" => {
                self.select_tool(Tool::Text);
                let (sign, what) = if key == "strukturkod" { ("=", "Strukturkod") } else { ("&", "Dokumentkod") };
                self.pending_text = Some(sign.into());
                self.status = format!("{what}: ange var koden ska stå");
                return;
            }
            _ => &[],
        };
        let at = ctx.input(|input| input.pointer.latest_pos()).unwrap_or(Pos2::new(200.0, 60.0));
        let entries = menus
            .iter()
            .map(|(label, file)| easyel_menu::Entry {
                label: (*label).to_string(),
                command: format!("|imenu #ikoner\\{file}.fcw;"),
                depth: 0,
                submenu: false,
                shortcut: String::new(),
            })
            .collect();
        self.context_menu = Some((entries, at));
    }

    /// Ändra fasföljd: the selected wires' ends on a phase line move to the next one.
    fn phase_order(&mut self) {
        if !self.require_selection() {
            return;
        }
        let selection = self.selection();
        // Horizontal wires that are not selected are the phase lines.
        let mut lines: Vec<(f32, f32, f32)> = self
            .marks
            .iter()
            .enumerate()
            .filter(|(index, mark)| {
                mark.tool == Tool::Wire && !selection.contains(index) && (mark.start[1] - mark.end[1]).abs() < 0.5 && self.on_active_floor(mark)
            })
            .map(|(_, mark)| (mark.start[1], mark.start[0].min(mark.end[0]), mark.start[0].max(mark.end[0])))
            .collect();
        lines.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.checkpoint();
        let mut moved = 0;
        for index in selection {
            let mark = &mut self.marks[index];
            if mark.tool != Tool::Wire {
                continue;
            }
            for end in [&mut mark.start, &mut mark.end] {
                let x = end[0];
                let crossing: Vec<f32> = lines.iter().filter(|(_, left, right)| (*left..=*right).contains(&x)).map(|line| line.0).collect();
                if let Some(at) = crossing.iter().position(|y| (y - end[1]).abs() < 0.5) {
                    end[1] = crossing[(at + 1) % crossing.len()];
                    moved += 1;
                }
            }
        }
        self.status = if moved == 0 { "Ingen markerad ledning går till en faslinje".into() } else { format!("{moved} anslutningar flyttade till nästa fas") };
    }

    /// DELSYM / RENSYM: the symbols in the drawing, removed or renamed by name.
    fn symbol_definitions_window(&mut self, ctx: &egui::Context) {
        let Some((rename, new_name)) = &mut self.symbol_definitions else {
            return;
        };
        let rename = *rename;
        let mut counts: std::collections::BTreeMap<String, usize> = Default::default();
        for mark in &self.marks {
            if let Some(name) = count_name(mark) {
                *counts.entry(name).or_default() += 1;
            }
        }
        let mut open = true;
        let mut chosen = None;
        egui::Window::new(if rename { "Byt namn på symbolreferenser" } else { "Radera symboldefinition" })
            .open(&mut open)
            .collapsible(false)
            .default_height(380.0)
            .show(ctx, |ui| {
                if rename {
                    ui.horizontal(|ui| {
                        ui.label("Nytt namn:");
                        ui.text_edit_singleline(new_name);
                    });
                }
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (name, count) in &counts {
                        if ui.button(format!("{name} ({count} st)")).clicked() {
                            chosen = Some(name.clone());
                        }
                    }
                });
            });
        let new_name = new_name.trim().to_string();
        if !open {
            self.symbol_definitions = None;
        }
        let Some(name) = chosen else {
            return;
        };
        self.checkpoint();
        if rename {
            if new_name.is_empty() {
                self.status = "Skriv det nya namnet först".into();
                return;
            }
            let mut count = 0;
            for mark in self.marks.iter_mut().filter(|mark| mark.tool == Tool::ImportedSymbol && mark.text == name) {
                mark.text.clone_from(&new_name);
                count += 1;
            }
            self.status = format!("{count} symboler heter nu {new_name}");
        } else {
            let before = self.marks.len();
            self.marks.retain(|mark| count_name(mark).as_deref() != Some(name.as_str()));
            self.set_selection(Vec::new());
            self.status = format!("{} {name} raderade", before - self.marks.len());
        }
        self.symbol_definitions = None;
    }
}

/// Kopiera till urklipp for other programs: `marks` drawn as a picture, black (or
/// their own colour) on white, at most `max_side` pixels on the longer side.
fn raster(marks: &[&Mark], max_side: usize) -> Option<egui::ColorImage> {
    let mut lines: Vec<([Pos2; 2], [u8; 3], f32)> = Vec::new();
    for mark in marks {
        let shapes = geometry::shapes(mark);
        let ink = mark.color.filter(|color| color.iter().map(|&c| u32::from(c)).sum::<u32>() < 600).unwrap_or([0, 0, 0]);
        lines.extend(shapes.segments.iter().map(|&line| (line, ink, mark.pen)));
        for &(centre, radius) in &shapes.circles {
            let point = |step: usize| centre + Vec2::angled(std::f32::consts::TAU * step as f32 / 48.0) * radius;
            lines.extend((0..48).map(|step| ([point(step), point(step + 1)], ink, mark.pen)));
        }
        for (start, height, text) in &shapes.texts {
            lines.extend(text_outline(text, *start, *height).into_iter().map(|line| (line, ink, 0.0)));
        }
    }
    let mut bounds = egui::Rect::NOTHING;
    for ([a, b], ..) in &lines {
        bounds.extend_with(*a);
        bounds.extend_with(*b);
    }
    if !bounds.is_positive() && !(bounds.width() > 0.0 || bounds.height() > 0.0) {
        return None;
    }
    let longest = bounds.width().max(bounds.height()).max(1e-3);
    let scale = (max_side as f32 - 20.0) / longest;
    let size = [(bounds.width() * scale) as usize + 20, (bounds.height() * scale) as usize + 20];
    let mut image = egui::ColorImage::new(size, Color32::WHITE);
    let to_pixel = |p: Pos2| ((p.x - bounds.min.x) * scale + 10.0, (p.y - bounds.min.y) * scale + 10.0);
    for ([a, b], [r, g, bl], pen) in lines {
        let ((x1, y1), (x2, y2)) = (to_pixel(a), to_pixel(b));
        let steps = (x2 - x1).abs().max((y2 - y1).abs()).ceil().max(1.0) as usize;
        let half = ((pen * scale).max(1.0) / 2.0).ceil() as isize - 1;
        let color = Color32::from_rgb(r, g, bl);
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let (x, y) = ((x1 + (x2 - x1) * t).round() as isize, (y1 + (y2 - y1) * t).round() as isize);
            for dx in -half..=half.max(0) {
                for dy in -half..=half.max(0) {
                    let (px, py) = (x + dx, y + dy);
                    if px >= 0 && py >= 0 && (px as usize) < size[0] && (py as usize) < size[1] {
                        image.pixels[py as usize * size[0] + px as usize] = color;
                    }
                }
            }
        }
    }
    Some(image)
}

/// The outlines of `text` in the program's font: baseline start `at`, letters
/// `height` tall, y downwards.
fn text_outline(text: &str, at: Pos2, height: f32) -> Vec<[Pos2; 2]> {
    use ab_glyph::{Font, OutlineCurve};
    let definitions = egui::FontDefinitions::default();
    let Some(data) = definitions
        .font_data
        .get("Ubuntu-Light")
        .or_else(|| definitions.font_data.values().next())
    else {
        return Vec::new();
    };
    let Ok(font) = ab_glyph::FontRef::try_from_slice(&data.font) else {
        return Vec::new();
    };
    let scale = height / font.ascent_unscaled().max(1.0);
    let mut segments = Vec::new();
    for (row, line) in text.lines().enumerate() {
        let mut x = at.x;
        let baseline = at.y + row as f32 * height * 1.2;
        for c in line.chars() {
            let id = font.glyph_id(c);
            let place = |point: ab_glyph::Point| Pos2::new(x + point.x * scale, baseline - point.y * scale);
            if let Some(outline) = font.outline(id) {
                for curve in outline.curves {
                    let points: Vec<Pos2> = match curve {
                        OutlineCurve::Line(a, b) => vec![place(a), place(b)],
                        OutlineCurve::Quad(a, b, c) => (0..=4)
                            .map(|step| {
                                let t = step as f32 / 4.0;
                                let s = 1.0 - t;
                                let p = ab_glyph::point(
                                    s * s * a.x + 2.0 * s * t * b.x + t * t * c.x,
                                    s * s * a.y + 2.0 * s * t * b.y + t * t * c.y,
                                );
                                place(p)
                            })
                            .collect(),
                        OutlineCurve::Cubic(a, b, c, d) => (0..=6)
                            .map(|step| {
                                let t = step as f32 / 6.0;
                                let s = 1.0 - t;
                                let p = ab_glyph::point(
                                    s * s * s * a.x + 3.0 * s * s * t * b.x + 3.0 * s * t * t * c.x + t * t * t * d.x,
                                    s * s * s * a.y + 3.0 * s * s * t * b.y + 3.0 * s * t * t * c.y + t * t * t * d.y,
                                );
                                place(p)
                            })
                            .collect(),
                    };
                    segments.extend(points.windows(2).map(|pair| [pair[0], pair[1]]));
                }
            }
            x += font.h_advance_unscaled(id) * scale;
        }
    }
    segments
}

/// Text till spline, 3D-modell och PDF-import.
impl Studio {
    /// TEXPLODE: the selected texts become lines.
    fn texts_to_lines(&mut self) {
        if !self.require_selection() {
            return;
        }
        let texts: Vec<usize> = self.selection().into_iter().filter(|&index| self.marks[index].tool == Tool::Text).collect();
        if texts.is_empty() {
            self.status = "Markera texter att göra om till linjer".into();
            return;
        }
        self.checkpoint();
        for &index in texts.iter().rev() {
            let mark = &self.marks[index];
            let height = (mark.end[1] - mark.start[1]).abs().max(1.0);
            let segments = text_outline(&mark.text, Pos2::from(mark.start), height);
            if let Some(mut lines) = segments_mark(&segments) {
                lines.sheet.clone_from(&mark.sheet);
                lines.color = mark.color;
                self.marks[index] = lines;
            }
        }
        self.set_selection(Vec::new());
        self.status = format!("{} texter gjorda till linjer", texts.len());
    }

    /// Visa planritning i 3D (SKETCHUP): the walls of the active floor raised
    /// 2.5 m as an OBJ model, opened in the 3D viewer.
    fn export_model(&mut self) {
        let walls: Vec<&Mark> = self.marks.iter().filter(|mark| mark.tool == Tool::Wall && self.on_active_floor(mark)).collect();
        if walls.is_empty() {
            self.status = "Inga väggar på planet".into();
            return;
        }
        let (height, thickness) = (2500.0, 150.0);
        let mut obj = String::from("# EasyCraftEL: väggar\n");
        let mut vertex = 1;
        for wall in walls {
            let (a, b) = (Pos2::from(wall.start), Pos2::from(wall.end));
            let along = (b - a).normalized();
            let side = Vec2::new(-along.y, along.x) * thickness / 2.0;
            let base = [a + side, b + side, b - side, a - side];
            for z in [0.0, height] {
                for corner in base {
                    // OBJ: y up; the drawing's y (downwards) becomes z.
                    obj.push_str(&format!("v {:.1} {z:.1} {:.1}\n", corner.x, corner.y));
                }
            }
            let v = |offset: usize| vertex + offset;
            for face in [[0, 1, 2, 3], [4, 7, 6, 5], [0, 4, 5, 1], [1, 5, 6, 2], [2, 6, 7, 3], [3, 7, 4, 0]] {
                obj.push_str(&format!("f {} {} {} {}\n", v(face[0]), v(face[1]), v(face[2]), v(face[3])));
            }
            vertex += 8;
        }
        let path = std::env::temp_dir().join("EasyCraftEL-modell.obj");
        match std::fs::write(&path, obj) {
            Ok(()) => {
                open_externally(&path.display().to_string());
                self.status = format!("3D-modell: {}", path.display());
            }
            Err(error) => self.status = format!("Kunde inte skriva modellen: {error}"),
        }
    }

    /// Importera PDF: its lines added to the drawing.
    fn import_pdf(&mut self) {
        let Some(path) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).pick_file() else {
            return;
        };
        match std::fs::read(&path).map_err(|error| error.to_string()).and_then(|bytes| pdf::import(&bytes)) {
            Ok(segments) if !segments.is_empty() => {
                if let Some(mark) = segments_mark(&segments) {
                    self.checkpoint();
                    self.marks.push(mark);
                    self.remember_view();
                    self.fit_view = true;
                    self.status = format!("{} linjer importerade från PDF", segments.len());
                }
            }
            Ok(_) => self.status = "PDF:en innehåller inga linjer EasyCraftEL kan läsa".into(),
            Err(error) => self.status = format!("Kunde inte importera: {error}"),
        }
    }
}

#[test]
fn apparatus_mirror_cabinet_phase_and_text_lines() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    studio.run_command(&ctx, "Apparat;");
    let mut form = studio.apparatus_dialog.take().unwrap();
    assert_eq!((form.counts, form.name.as_str()), ([3, 0, 0, 3], "B1"));
    form.counts = [3, 0, 0, 2];
    form.mirror = false;
    form.describe = false;
    studio.place_apparatus(&form, false);
    assert_eq!(studio.tool, Some(Tool::ImportedSymbol));
    assert_eq!(studio.symbol_segments.len(), 4 + 5);
    assert_eq!(studio.symbol_fills.len(), 5, "connection dots");
    let texts: Vec<&str> = studio.symbol_labels.iter().map(|l| l.text.as_str()).collect();
    assert_eq!(texts, ["1", "2", "3", "4", "5", "B1"]);
    // Komplettera med en anslutning: one lead of the chosen look.
    studio.place_apparatus(&form, true);
    assert_eq!((studio.symbol_segments.len(), studio.symbol_name.as_str()), (1, "Anslutning"));
    // Ersätt kontaktspegel on a library contactor (13-14 … 41-42 under A1/A2).
    studio.run_command(&ctx, "KSPEGEL;");
    let mut form = studio.mirror_dialog.take().unwrap();
    form.quick.main = false;
    form.quick.groups[2] = apparatus::ContactKind::Changeover;
    studio.insert_symbol("#symbol\\vertikal\\rela\\r132331", 3);
    let mut contactor = Mark::new(Tool::ImportedSymbol, [0., 0.], [0., 0.]);
    contactor.segments.clone_from(&studio.symbol_segments);
    contactor.labels.clone_from(&studio.symbol_labels);
    studio.marks.push(contactor);
    let index = studio.marks.len() - 1;
    let coil_segments = studio.marks[index].segments.iter().filter(|[a, b]| a[1].max(b[1]) < 6.0).count();
    assert!(studio.replace_mirror(index, &form.quick.rows()));
    let mark = &studio.marks[index];
    let numbers: Vec<&str> = mark.labels.iter().map(|l| l.text.as_str()).collect();
    assert_eq!(numbers, ["A1", "A2", "13", "14", "21", "22", "31", "32", "34"]);
    let [x, y] = mark.labels[2].start;
    assert!((x + 0.733).abs() < 1e-3 && (y - 6.75).abs() < 1e-3, "the new mirror stands where the old one did");
    assert_eq!(mark.segments.iter().filter(|[a, b]| a[1].max(b[1]) < 6.0).count(), coil_segments, "the coil is kept");
    // A symbol without contact numbers has no mirror to replace.
    let mut coil = Mark::new(Tool::ImportedSymbol, [0., 0.], [0., 0.]);
    coil.labels.push(SymbolLabel { start: [0., 0.], end: [1., -1.], text: "A1".into() });
    studio.marks.push(coil);
    assert!(!studio.replace_mirror(studio.marks.len() - 1, &form.quick.rows()));
    // Märk skåp: two corners, then the name +A1.
    studio.run_command(&ctx, "markskap;");
    studio.cad_tool(Tool::Cabinet, true, false, 1.0, [0., 0.]);
    studio.cad_tool(Tool::Cabinet, true, false, 1.0, [200., 100.]);
    assert_eq!(studio.marks.last().unwrap().style, "center");
    assert_eq!(studio.text_dialog.take().unwrap().value, "+A1");
    // Fasföljd: the group's top end moves from L1 to L2.
    let mut studio = Studio::default();
    for y in [0., 10., 20.] {
        studio.marks.push(Mark::new(Tool::Wire, [0., y], [500., y]));
    }
    studio.marks.push(Mark::new(Tool::Wire, [100., 0.], [100., 80.]));
    studio.set_selection(vec![3]);
    studio.run_command(&ctx, "FASFOLJD;");
    assert_eq!(studio.marks[3].start, [100., 10.]);
    studio.run_command(&ctx, "FASFOLJD;");
    studio.run_command(&ctx, "FASFOLJD;");
    assert_eq!(studio.marks[3].start, [100., 0.]);
    // Täckningsområde: a hatched triangle from the tip, its outer edge through the second point.
    studio.run_command(&ctx, "larmtarea;");
    studio.cad_tool(Tool::Construct, true, false, 1.0, [0., 0.]);
    studio.cad_tool(Tool::Construct, true, false, 1.0, [100., 0.]);
    studio.cad_tool(Tool::Construct, true, false, 1.0, [100., 50.]);
    let sector = absolute_segments(studio.marks.last().unwrap());
    assert_eq!(sector[0][0], Pos2::ZERO);
    assert!((sector[1][0] - Pos2::new(100., -50.)).length() < 0.1 && (sector[1][1] - Pos2::new(100., 50.)).length() < 0.1, "{:?}", sector[1]);
    assert_eq!(sector[2][1], Pos2::ZERO);
    assert!(sector.len() > 12, "hatched: {}", sector.len());
    // Text till spline.
    let lines = text_outline("EL", Pos2::new(0., 100.), 10.0);
    assert!(lines.len() > 6);
    assert!(lines.iter().flatten().all(|p| p.y <= 100.5 && p.y >= 89.0 && p.x >= -0.5 && p.x < 20.0), "{lines:?}");
    studio.marks.push(drawing_text([0., 100.], 10.0, "EL".into()));
    let index = studio.marks.len() - 1;
    studio.set_selection(vec![index]);
    studio.run_command(&ctx, "TEXPLODE;");
    assert_eq!(studio.marks[index].tool, Tool::Path);
    // RENSYM and DELSYM work by symbol name.
    for command in ["sakringar;", "plcmodul;", "knx;", "knx2;"] {
        studio.run_command(&ctx, command);
        let (entries, _) = studio.context_menu.take().unwrap();
        for entry in entries {
            let actions = commands::parse(&entry.command).unwrap();
            assert!(matches!(&actions[0], commands::Action::IconMenu(file) if symbol_library::find(file).is_some()), "{}", entry.command);
        }
    }
    studio.run_command(&ctx, "INSTKLASSNY;");
    assert_eq!(studio.pending_text.as_deref(), Some("="));
}

#[test]
fn point_modifiers_grid_layers_and_information() {
    use commands::PointModifier as M;
    let segments = [[Pos2::new(0., 0.), Pos2::new(100., 0.)]];
    let circles = [(Pos2::new(0., 0.), 10.0)];
    let geometry = PointGeometry { segments: &segments, circles: &circles, radius: 5.0, grid: 10.0 };
    let cursor = Pos2::new(40., 3.);
    assert!(modified_point(M::Mid2, &[[0., 0.]], 0.0, None, cursor, &geometry).is_err());
    assert_eq!(modified_point(M::Mid2, &[[0., 0.], [20., 10.]], 0.0, None, cursor, &geometry), Ok(Pos2::new(10., 5.)));
    // Vinkelrätt from (30, -50) lands on the line straight below it.
    assert_eq!(modified_point(M::Perpendicular, &[], 0.0, Some(Pos2::new(30., -50.)), cursor, &geometry), Ok(Pos2::new(30., 0.)));
    // 25 % from the end nearest the cursor.
    assert_eq!(modified_point(M::Percent, &[], 25.0, None, Pos2::new(90., 1.), &geometry), Ok(Pos2::new(75., 0.)));
    // Parallel to the x axis from (0, -20): y stays -20.
    let parallel = modified_point(M::Parallel, &[[50., 0.]], 0.0, Some(Pos2::new(0., -20.)), Pos2::new(33., -27.), &geometry).unwrap();
    assert!((parallel - Pos2::new(33., -20.)).length() < 1e-4);
    // 90° from (0, 0) goes straight up (negative y on screen).
    let up = modified_point(M::Angle, &[], 90.0, Some(Pos2::ZERO), Pos2::new(5., -30.), &geometry).unwrap();
    assert!((up - Pos2::new(0., -30.)).length() < 1e-4);
    let east = modified_point(M::Bearing, &[], 90.0, Some(Pos2::ZERO), Pos2::new(30., 7.), &geometry).unwrap();
    assert!((east - Pos2::new(30., 0.)).length() < 1e-4);
    // The tangent from (20, 0) touches the circle at 60° either side.
    let tangent = modified_point(M::Tangent, &[], 0.0, Some(Pos2::new(20., 0.)), Pos2::new(5., -9.), &geometry).unwrap();
    assert!((tangent - Pos2::new(5., -8.660254)).length() < 1e-3);
    assert_eq!(modified_point(M::SameX, &[[7., 7.]], 0.0, None, cursor, &geometry), Ok(Pos2::new(7., 3.)));
    assert_eq!(modified_point(M::Reference, &[[3., 3.]], 0.0, None, Pos2::new(14., 1.), &geometry), Ok(Pos2::new(13., 3.)));
    // Rutnät moved and turned.
    assert_eq!(grid_point(Pos2::new(12., 9.), 10.0, Pos2::new(5., 5.), 0.0), Pos2::new(15., 5.));
    let turned = grid_point(Pos2::new(7.2, 7.0), 10.0, Pos2::ZERO, 45.0);
    assert!((turned.to_vec2().length() - 10.0).abs() < 1e-3);
    // Kalkylator.
    assert_eq!(calculate("2*(3,5+1)"), Ok(9.0));
    assert_eq!(calculate("2^3^2 - sqrt 16"), Ok(508.0));
    assert!(calculate("2+").is_err());

    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    studio.run_command(&ctx, "MID2;^D;^D;");
    assert!(matches!(studio.point_modifier, Some((M::Mid2, _, _))));
    studio.run_command(&ctx, "%;^D;");
    assert!(matches!(studio.number_dialog.as_ref().map(|d| d.kind), Some(NumberKind::PointValue(M::Percent))));
    studio.number_dialog = None;
    studio.run_command(&ctx, "~steg2;");
    assert_eq!(studio.snap_step, Some(5.0));
    studio.run_command(&ctx, "FSTYLE solid;");
    assert!(studio.fill_solid);
    let mut circle = Mark::new(Tool::Circle, [0., 0.], [10., 0.]);
    circle.fills = solid_fill(&circle);
    assert_eq!(circle.fills[0].len(), 48);
    assert_eq!(commands::parse("~REDRAW;"), Some(vec![]));
    assert_eq!(
        commands::parse("~zwin -1,-17.5;401,275;"),
        Some(vec![commands::Action::ZoomRect([-1.0, -17.5, 401.0, 275.0])])
    );
    // Lager: hide the clicked object's sheet, then show all again.
    let other = sheets::label(1, "Kraft");
    let mut mark = Mark::new(Tool::Wire, [0., 0.], [100., 0.]);
    mark.sheet = other.clone();
    studio.marks.push(mark);
    studio.run_command(&ctx, "HIDE;");
    let pick = studio.view_pick.take().unwrap();
    studio.finish_view_pick(pick, Pos2::new(50., 1.), Vec2::splat(500.), 1.0);
    assert!(studio.hidden_sheets.contains(&other));
    studio.run_command(&ctx, "SHOWA;");
    assert!(studio.hidden_sheets.is_empty());
    // SETLAYER, then BACKBLAD back.
    let first = studio.active_sheet();
    studio.run_command(&ctx, "SETLAYER;");
    let pick = studio.view_pick.take().unwrap();
    studio.finish_view_pick(pick, Pos2::new(50., 1.), Vec2::splat(500.), 1.0);
    assert_eq!(studio.active_sheet(), other);
    studio.run_command(&ctx, "~backblad;");
    assert_eq!(studio.active_sheet(), first);
    // ZCEN puts the clicked point in the middle.
    studio.run_command(&ctx, "~ZCEN;^D;");
    let pick = studio.view_pick.take().unwrap();
    studio.finish_view_pick(pick, Pos2::new(10., 20.), Vec2::new(400., 300.), 2.0);
    assert_eq!(studio.view_offset, Vec2::new(180., 110.));
    // Längd of the selected wire.
    studio.set_selection(vec![0]);
    studio.run_command(&ctx, "LENGTH;");
    assert!(studio.info.as_ref().unwrap().1.contains("100.000"));
    // Redo all.
    studio.checkpoint();
    studio.marks.clear();
    studio.undo();
    studio.run_command(&ctx, "~REDOA;");
    assert!(studio.marks.is_empty());
    // Samma egenskap som: colour and style from the clicked object.
    studio.undo();
    studio.marks[0].color = Some([1, 2, 3]);
    studio.marks[0].style = "dash".into();
    studio.set_sheet(other.clone());
    studio.run_command(&ctx, "LIKE;^D;");
    let pick = studio.view_pick.take().unwrap();
    studio.finish_view_pick(pick, Pos2::new(50., 1.), Vec2::splat(500.), 1.0);
    assert_eq!((studio.draw_color, studio.line_style.as_str()), (Some([1, 2, 3]), "dash"));
}

#[test]
fn easyel_drawings_open_with_their_sheets() {
    let bytes = std::fs::read(r"C:\Program Files (x86)\EasyEL Demo\Installation.fcw");
    let Ok(bytes) = bytes else {
        return;
    };
    let mut studio = Studio::default();
    studio.open_original_example("Installation", &bytes);
    let sheets: std::collections::BTreeSet<&str> = studio.marks.iter().map(|mark| mark.sheet.as_str()).collect();
    // EasyEL's sheet groups: walls, doors and windows on 01 Stomme, furniture on
    // 01 Inredning; 01 Stomme was shown when the drawing was saved.
    assert!(sheets.contains("01 Stomme") && sheets.contains("01 Inredning"), "{sheets:?}");
    assert!(sheets.contains("01 Ritram"), "{sheets:?}");
    assert_eq!(studio.active_sheet(), "01 Stomme");
    // Saved again, EasyEL gets the same sheets as layers.
    let (file, _) = fcw_export::export(&studio.marks, true, &studio.active_sheet(), &studio.easyel_data).unwrap();
    let payload = fcw::decode_payload(&file).unwrap();
    let names: Vec<String> = fcw::layer_names(&payload).into_iter().map(|(_, name)| name).collect();
    assert!(names.iter().any(|name| name == "01 Stomme") && names.iter().any(|name| name == "RAM"), "{names:?}");
    assert_eq!(fcw::active_sheet(&payload).as_deref(), Some("01 Stomme"));
    // EasyEL's field table goes back unchanged, and survives EasyCraftEL's own file.
    let original = fcw::info_records(&fcw::decode_payload(&bytes).unwrap());
    assert_eq!(original.len(), 4);
    assert_eq!(fcw::info_records(&payload), original);
    let saved = serde_json::to_vec(&Document {
        marks: Vec::new(),
        notes: String::new(),
        revision: 0,
        active_sheet: String::new(),
        easyel_data: studio.easyel_data.clone(),
        indexed_pages: Default::default(),
    })
    .unwrap();
    assert_eq!(Document::read(&saved).unwrap().easyel_data, original);
    if let Some(directory) = std::env::var_os("EASYCRAFTEL_FCW_EXPORT_DIR") {
        std::fs::write(std::path::Path::new(&directory).join("Installation-ecel.fcw"), &file).unwrap();
    }
}

#[cfg(test)]
#[test]
fn texts_are_written_then_placed_turned_and_scaled() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    studio.settings.text_height = 200.0;
    studio.run_command(&ctx, "|tex;");
    assert_eq!(studio.tool, Some(Tool::Text));
    let dialog = studio.text_dialog.take().expect("the text dialog opens first");
    studio.commit_text(TextDialog { value: "Rum 1".into(), ..dialog });
    assert!(studio.marks.is_empty(), "not placed yet");
    let placing = studio.text_placing.as_mut().unwrap();
    placing.follow([1000., 1000.], false, false);
    assert_eq!(placing.mark.start, [1000., 1000.]);
    // SHIFT: turned towards the pointer in 15° steps (up and to the right = 45°).
    placing.follow([1500., 520.], true, false);
    assert_eq!(placing.mark.angle, 45.0);
    assert_eq!(placing.mark.start, [1000., 1000.]);
    // CTRL: twice as far, twice as high.
    placing.follow([1000., 1000.], false, false);
    placing.follow([1100., 1000.], false, true);
    placing.follow([1200., 1000.], false, true);
    assert!(((placing.mark.end[1] - placing.mark.start[1]).abs() - 400.0).abs() < 0.1);
    studio.run_command(&ctx, "300");
    let placing = studio.text_placing.as_ref().unwrap();
    assert_eq!((placing.mark.end[1] - placing.mark.start[1]).abs(), 300.0);
    assert_eq!(placing.mark.angle, 45.0);
    studio.text_placing_keys(true, false, false, false);
    assert_eq!(studio.text_placing.as_ref().unwrap().mark.text, "Rum 2");
    // HOME: back to the dialog with the text, then placing again.
    studio.text_placing_keys(false, false, true, false);
    let dialog = studio.text_dialog.take().unwrap();
    assert_eq!(dialog.value, "Rum 2");
    studio.commit_text(dialog);
    assert_eq!(studio.text_placing.as_ref().unwrap().mark.angle, 45.0);
    // Turned texts keep their angle through FCW and PDF.
    let mut turned = studio.text_placing.take().unwrap().mark;
    turned.angle = 90.0;
    let pdf = String::from_utf8_lossy(&pdf::export([turned.clone()].iter())).into_owned();
    assert!(pdf.contains(" Tm "), "rotated text matrix");
    let mut rotated = turned.clone();
    geometry::transform(&mut rotated, &|p: Pos2| Pos2::new(p.y, -p.x), 1.0);
    assert!((rotated.angle - 180.0).abs() < 0.01, "{}", rotated.angle);
    // Text med ring: a circle up to the fewest characters, a rectangle after, with a white cover.
    let short = drawing_text([0., 0.], 200.0, "K1".into());
    assert_eq!(ball_frame(&short, 4).0.tool, Tool::Circle);
    let long = drawing_text([0., 0.], 200.0, "Text med rektangel".into());
    let (frame, cover) = ball_frame(&long, 4);
    assert_eq!((frame.tool, cover.style.as_str()), (Tool::Path, "mask"));
    let narrow = drawing_text([0., 0.], 200.0, "Ab12".into());
    let wide = ball_frame(&drawing_text([0., 0.], 200.0, "Ab123".into()), 8).0;
    assert_eq!(ball_frame(&narrow, 8).0.tool, Tool::Circle);
    assert_eq!(wide.tool, Tool::Circle);
    assert!(mark_bounds(&ball_frame(&drawing_text([0., 0.], 200.0, "Abcdefghi".into()), 12).0).width() > 12.0 * 120.0);
}

#[cfg(test)]
#[test]
fn f9_edits_the_nearest_text_or_symbol_text() {
    let ctx = egui::Context::default();
    let mut outlet = Mark::new(Tool::ImportedSymbol, [100., 100.], [100., 100.]);
    outlet.segments = vec![[[0., 0.], [10., 0.]]];
    outlet.labels = vec![SymbolLabel { start: [12., 0.], end: [12., -5.], text: String::new() }];
    let mut studio = Studio { marks: vec![drawing_text([0., 0.], 10.0, "Kök".into()), outlet], ..Studio::default() };
    studio.run_command(&ctx, "|ELTEDIT;");
    assert_eq!(studio.tool, Some(Tool::EditText));
    assert_eq!(nearest_text(&studio.marks, Pos2::new(5., 2.), |_| true), Some((0, None, Pos2::ZERO)));
    // The empty text beside the outlet, to fill in.
    let (index, label, _) = nearest_text(&studio.marks, Pos2::new(110., 100.), |_| true).unwrap();
    assert_eq!((index, label), (1, Some(0)));
    studio.commit_text(TextDialog { anchor: [112., 100.], existing: None, value: "B1".into(), frame: TextFrame::Label(1, 0) });
    assert_eq!(studio.marks[1].labels[0].text, "B1");
    assert_eq!(studio.marks.len(), 2);
}

#[cfg(test)]
#[test]
fn or_drawings_enlarge_symbols_and_scans_get_their_sheet() {
    assert!(matches!(commands::parse("|IMPORTBMP;").unwrap()[..], [commands::Action::ImportScan]));
    assert!(matches!(commands::parse("|INFOGABMP;").unwrap()[..], [commands::Action::ImportPicture]));
    let mut outlet = Mark::new(Tool::ImportedSymbol, [100., 100.], [100., 100.]);
    outlet.segments = vec![[[0., 0.], [10., 0.]]];
    let big = enlarged_symbol(&outlet, SYMBOLS_ONLY_SCALE);
    assert_eq!(big.start, [100., 100.]);
    assert!((big.segments[0][1][0] - 16.0).abs() < 1e-4);
}

#[cfg(test)]
#[test]
fn fluorescent_tubes_from_the_lighting_menu() {
    let menu = icon_menu::load(symbol_library::find("#ikoner\\installation\\Mi_belysning.fcw").unwrap()).unwrap();
    let item = menu.items.iter().find(|item| item.tab == "Lysrör" && item.label == "Lysrör").expect("the Lysrör icon");
    assert_eq!(item.command.as_deref(), Some("|lysror;"));
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    studio.run_command(&ctx, "|lysror;");
    let tube = studio.tube_dialog.clone().unwrap();
    assert_eq!(tube.description(), "Lysrör pendlat 1 * 36 W");
    let two = Tube { count: 2, length: 1500.0, watt: tube_watt(1500.0).unwrap(), kind: 1, manual: None };
    assert_eq!(two.description(), "Lysrör takmonterat 2 * 58 W");
    // Two tubes, two end marks and a box.
    assert_eq!(two.segments().len(), 2 + 2 + 4);
    assert!(two.segments().iter().any(|[a, b]| a[0] == 0.0 && b[0] == 1500.0));
    assert_eq!(Tube { manual: Some("Armatur A".into()), ..Tube::default() }.description(), "Armatur A");
}

#[cfg(test)]
#[test]
fn cabinet_layout_ducts_and_apparatus_boxes() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    studio.run_command(&ctx, "|skap;");
    let form = studio.cabinet_dialog.as_ref().unwrap();
    assert_eq!(form.place, "50.0,240.0");
    // Drawn, then changed with Numerisk ändra (Ändra skåp).
    let form = studio.cabinet_dialog.take().unwrap();
    studio.commit_cabinet(form);
    let drawn = studio.marks.len() - 1;
    studio.set_selection(vec![drawn]);
    studio.run_command(&ctx, "edit;");
    let mut form = studio.cabinet_dialog.take().expect("the cabinet dialog again");
    assert_eq!((form.replaces, form.cabinet.height), (Some(drawn), 800.0));
    form.cabinet.height = 1000.0;
    studio.commit_cabinet(form);
    assert_eq!(studio.marks.len(), drawn + 1, "changed in place");
    assert!(studio.marks[drawn].text.contains("\"height\":1000"));
    // Normcentral: 3*13 modules on a fixed 300 × 550 board with måttpilar, placed like a symbol.
    studio.run_command(&ctx, "|skapnorm;");
    let mut board = studio.normcentral_dialog.take().expect("the Normcentral dialog");
    assert_eq!((board.modules.as_str(), board.rail_pitch, board.scale), ("3*13", 125.0, 10.0));
    board.approximate = false;
    studio.place_normcentral(&board);
    assert_eq!((studio.tool, studio.symbol_name.as_str()), (Some(Tool::ImportedSymbol), "Normcentral"));
    let texts: Vec<&str> = studio.symbol_labels.iter().map(|label| label.text.as_str()).collect();
    assert_eq!(texts, ["300", "550"], "the real size on the 1:10 board");
    assert!(studio.symbol_segments.len() > 4 + 12);
    studio.run_command(&ctx, "|kanal;");
    assert_eq!(studio.tool, Some(Tool::Duct));
    studio.run_command(&ctx, "|apparatboxdlg;");
    let boxes = studio.boxes_dialog.clone().unwrap();
    let marks = box_marks(&boxes, Pos2::new(0., 0.));
    assert_eq!(marks.len(), 8);
    let texts: Vec<&Mark> = marks.iter().filter(|mark| mark.tool == Tool::Text).collect();
    assert_eq!(texts[0].text, "K1");
    assert_eq!(texts[0].angle, 90.0);
    // The name fits inside its box.
    assert!((texts[0].end[1] - texts[0].start[1]).abs() <= 3.5 * 0.6 + 1e-4);
    let combined = box_marks(&cabinet::Boxes { combine: true, ..boxes }, Pos2::new(0., 0.));
    assert_eq!(combined[1].text, "K1-4");
    assert_eq!(combined[1].angle, 0.0);
}

#[cfg(test)]
#[test]
fn external_terminals_busbars_and_misspelt_menus() {
    use commands::Action;
    assert_eq!(commands::parse("|yttreplintmode;2;yttreplint;"), Some(vec![Action::TerminalMode(2), Action::Tool(Tool::Terminal)]));
    assert_eq!(commands::parse("|eskena;.7;"), Some(vec![Action::Busbar(0.7)]));
    assert_eq!(commands::parse("|eskena;"), Some(vec![Action::Busbar(1.0)]));
    assert_eq!(commands::parse("|imanu;ikoner\\vertikal\\YTTRE.fcw"), Some(vec![Action::IconMenu("#ikoner\\vertikal\\YTTRE.fcw".into())]));
    assert_eq!(commands::parse("IMENU:#ikoner\\Larm\\Larmdon"), Some(vec![Action::IconMenu("#ikoner\\Larm\\Larmdon.fcw".into())]));
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    studio.run_command(&ctx, "|yttreplintmode;0;yttreplint;");
    assert_eq!(studio.prompt_text(), "Placera (TAB=Byt symbol; Antal=5)");
    studio.run_command(&ctx, "4");
    assert_eq!(studio.prompt_text(), "Placera (TAB=Byt symbol; Antal=4)");
    let plint = studio.terminal_mark(Pos2::new(100., 100.)).unwrap();
    assert_eq!(plint.start, [100., 100.]);
    assert_eq!(plint.labels.iter().map(|label| label.text.as_str()).collect::<Vec<_>>(), ["1", "2", "3", "4"]);
    studio.marks.push(plint);
    studio.terminal_fields = Some((0, ["X1".into(), "W1".into(), "MOTOR BANA 1".into()]));
    // OK in the dialog is simulated by applying what it does.
    let (index, values) = studio.terminal_fields.take().unwrap();
    let places = wiring::terminal(0, 4).fields.unwrap();
    for (value, place) in values.into_iter().zip(places) {
        studio.marks[index].labels.push(SymbolLabel { start: place.into(), end: (place + Vec2::new(5., -8.)).into(), text: value });
    }
    assert!(studio.marks[0].labels.iter().any(|label| label.text == "W1"));
    // Plinttext: on end, then the next cell.
    studio.run_command(&ctx, "|plinttext;");
    studio.terminal_text_at = Some([0., 80.]);
    studio.commit_text(TextDialog { anchor: [0., 80.], existing: None, value: "U1".into(), frame: TextFrame::Plain });
    let text = studio.marks.last().unwrap();
    assert_eq!((text.text.as_str(), text.angle), ("U1", 90.0));
    assert_eq!(studio.text_dialog.as_ref().unwrap().anchor, [20., 80.]);
    studio.run_command(&ctx, "|syplint;");
    studio.run_command(&ctx, "2");
    assert_eq!(studio.sew_level, 2);
    studio.run_command(&ctx, "|enlinjexls;");
    assert!(studio.status.contains("FastEL"));
}

#[cfg(test)]
#[test]
fn pages_are_inserted_deleted_and_emptied() {
    assert_eq!(page_list("1-3,5,8-9"), vec![1, 2, 3, 5, 8, 9]);
    let on = |page: u32, text: &str| {
        let mut mark = drawing_text([0., 0.], 3.0, text.into());
        mark.sheet = sheets::label(page, "Kretsschema");
        mark
    };
    let ctx = egui::Context::default();
    let mut studio = Studio { marks: vec![on(1, "a"), on(2, "b"), on(3, "c")], active_sheet: sheets::label(2, "Kretsschema"), ..Studio::default() };
    studio.run_command(&ctx, "~insblad;");
    assert!(studio.page_ops.is_some());
    let pages = |studio: &Studio| studio.marks.iter().map(|mark| (mark.text.clone(), sheets::split(&mark.sheet).0)).collect::<Vec<_>>();
    studio.page_operation(PageOperation::After);
    assert_eq!(pages(&studio), [("a".into(), 1), ("b".into(), 2), ("c".into(), 4)]);
    studio.page_operation(PageOperation::Before);
    assert_eq!(pages(&studio), [("a".into(), 1), ("b".into(), 3), ("c".into(), 5)]);
    assert_eq!(sheets::split(&studio.active_sheet()).0, 3);
    studio.page_operation(PageOperation::Delete);
    assert_eq!(pages(&studio), [("a".into(), 1), ("c".into(), 4)]);
    studio.page_operation(PageOperation::Clear(page_list("1,4")));
    assert!(studio.marks.is_empty());
    studio.undo();
    assert_eq!(studio.marks.len(), 2);
}

#[cfg(test)]
#[test]
fn cross_references_take_you_to_the_component() {
    let symbol = |page: u32, name: &str| {
        let mut mark = Mark::new(Tool::ImportedSymbol, [100., 100.], [100., 100.]);
        mark.segments = vec![[[0., 0.], [10., 0.]]];
        mark.labels = vec![SymbolLabel { start: [12., 0.], end: [24., -8.], text: name.into() }];
        mark.sheet = sheets::label(page, "Kretsschema");
        mark
    };
    let mut studio = Studio { marks: vec![symbol(1, "K1"), symbol(4, "K1")], active_sheet: sheets::label(1, "Kretsschema"), ..Studio::default() };
    studio.update_references();
    let reference = studio.marks[0].labels.iter().find(|label| designations::is_reference(&label.text)).unwrap().clone();
    assert_eq!(reference.text, "/4");
    let inside = Pos2::from(studio.marks[0].start) + (Vec2::from(reference.start) + Vec2::from(reference.end)) / 2.0;
    let (index, text) = studio.reference_at(inside).unwrap();
    studio.follow_reference(index, &text);
    assert_eq!(studio.active_sheet(), sheets::label(4, "Kretsschema"));
    assert_eq!(studio.selection(), vec![1]);
}

#[cfg(test)]
#[test]
fn symbols_lock_in_line_and_switch_variants() {
    let ctx = egui::Context::default();
    let mut placed = Mark::new(Tool::ImportedSymbol, [100., 200.], [100., 200.]);
    placed.segments = vec![[[0., 0.], [10., 0.]]];
    let mut studio = Studio { marks: vec![placed, Mark::new(Tool::Wire, [0., 500.], [400., 500.])], ..Studio::default() };
    // In line with the symbol already there; onto the wire; free when far away.
    assert_eq!(studio.symbol_lock([300., 204.], 10.0), [300., 200.]);
    assert_eq!(studio.symbol_lock([250., 507.], 10.0), [250., 500.]);
    assert_eq!(studio.symbol_lock([250., 350.], 10.0), [250., 350.]);
    studio.run_command(&ctx, "|elinsert #Symbol\\Byggel\\Lampor\\Lampa.FCW;1;");
    assert_eq!(studio.tool, Some(Tool::ImportedSymbol));
    let (file, first) = studio.symbol_file.clone().unwrap();
    let numbers = studio.symbol_numbers(&file);
    assert!(numbers.len() > 1, "{numbers:?}");
    studio.next_symbol_variant();
    let (_, second) = studio.symbol_file.clone().unwrap();
    assert_ne!(first, second);
    studio.run_command(&ctx, &numbers[0].to_string());
    assert_eq!(studio.symbol_file.clone().unwrap().1, numbers[0]);
}

#[cfg(test)]
#[test]
fn name_question_counts_the_first_number() {
    assert_eq!(texts::increment_first("W", 1), "W1");
    assert_eq!(texts::increment_first("-K1:13", 1), "-K2:13");
    assert_eq!(texts::increment_first("K10", -1), "K9");
    assert_eq!(texts::increment_first("X01", 1), "X02");
}


#[test]
fn feeds_refer_to_the_previous_and_next_sheet() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    let place = |studio: &mut Studio, symbol: &str, page: u32| {
        let mut mark = Mark::new(Tool::ImportedSymbol, [0., 0.], [0., 0.]);
        mark.segments = vec![[[0., 0.], [100., 0.]]];
        mark.text = symbol.into();
        mark.sheet = sheets::label(page, "Blad");
        studio.marks.push(mark);
        let index = studio.marks.len() - 1;
        studio.name_symbol(index);
        if let Some(dialog) = studio.text_dialog.take() {
            assert!(matches!(dialog.frame, TextFrame::SymbolLabel(at) if at == index));
            let text = if symbol.starts_with("hanvsign") { "A7".to_string() } else { dialog.value };
            studio.marks[index].labels.push(SymbolLabel { start: [0., 0.], end: [10., -5.], text });
        }
        index
    };
    let source = place(&mut studio, "3fasmat5", 1);
    let middle = place(&mut studio, "3FASLINJ", 2);
    let last = place(&mut studio, "3faslinj", 4);
    let here = place(&mut studio, "hanvsign · A", 2);
    let there = place(&mut studio, "hanvsign · B", 3);
    assert_eq!(studio.marks[middle].labels[0].text, "0L1", "the last feed name is proposed");
    // Feeds are lines, not components: no ordinary name references.
    assert!(studio.names().is_empty());
    studio.run_command(&ctx, "|elupdrefall;");
    let refs = |studio: &Studio, index: usize| -> Vec<String> {
        studio.marks[index].labels.iter().filter(|label| designations::is_reference(&label.text)).map(|label| label.text.clone()).collect()
    };
    assert_eq!(refs(&studio, source), ["/2"]);
    assert_eq!(refs(&studio, middle), ["/1", "/4"]);
    assert_eq!(refs(&studio, last), ["/2"]);
    assert_eq!(refs(&studio, here), ["/3"]);
    assert_eq!(refs(&studio, there), ["/2"]);
    // Running it again does not double them.
    studio.run_command(&ctx, "|elupdrefall;");
    assert_eq!(refs(&studio, middle), ["/1", "/4"]);
    // With column and row, page 4's ritram (1000 wide, 600 high) places the line.
    let mut frame = Mark::new(Tool::Rectangle, [-500., -300.], [500., 300.]);
    frame.sheet = sheets::label(4, FRAME_SHEET);
    studio.marks.push(frame);
    studio.settings.reference_format = ReferenceFormat::PageColumnRow;
    studio.run_command(&ctx, "|elupdrefall;");
    assert_eq!(refs(&studio, middle), ["/1", "/4.5D"]);
    let plain = FrameAxes { area: egui::Rect::from_min_size(Pos2::ZERO, Vec2::splat(100.)), ..FrameAxes::default() };
    assert_eq!(ReferenceFormat::PageColumn.text(3, Pos2::new(5., 5.), Some(&plain)), "/3.0");
    assert_eq!(ReferenceFormat::PageRow.text(3, Pos2::new(5., 99.), Some(&plain)), "/3F");
    // A kretsschema ritram with columns 1-9 and rows A-E written on it.
    let mut studio = Studio::default();
    studio.insert_frame("Kretsschema - 1-9 A-E.FCT", false);
    let mut coil = Mark::new(Tool::ImportedSymbol, [110., -144.], [110., -144.]);
    coil.sheet = studio.active_sheet();
    studio.marks.push(coil);
    studio.settings.reference_format = ReferenceFormat::PageColumnRow;
    let page = sheets::split(&studio.active_sheet()).0;
    assert_eq!(studio.reference_places().last().unwrap(), &format!("/{page}.3C"));
}

#[test]
fn count_up_replace_and_find_texts_in_scope() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    let text = |studio: &mut Studio, value: &str, page: u32| {
        let mut mark = Mark::new(Tool::Text, [10., 10.], [10., 0.]);
        mark.text = value.into();
        mark.sheet = sheets::label(page, "Blad");
        studio.marks.push(mark);
    };
    text(&mut studio, "F12", 1);
    text(&mut studio, "K1:13", 1);
    text(&mut studio, "F7", 2);
    let mut coil = Mark::new(Tool::ImportedSymbol, [50., 50.], [50., 50.]);
    coil.sheet = sheets::label(1, "Blad");
    for value in ["F3", "13"] {
        coil.labels.push(SymbolLabel { start: [0., 0.], end: [1., -1.], text: value.into() });
    }
    studio.marks.push(coil);
    // Räkna upp the whole drawing by 10, only texts starting with F, not contact numbers.
    let form = CountUpForm {
        value: "10".into(),
        pattern: "F*".into(),
        scope: TextScope { reach: Reach::Drawing, no_contacts: true, ..TextScope::default() },
        ..CountUpForm::default()
    };
    studio.start_text_pick(TextPick::Count(form.clone()));
    let all: Vec<String> = studio.marks.iter().map(|mark| mark.text.clone()).collect();
    assert_eq!(&all[..3], ["F22", "K1:13", "F17"]);
    assert_eq!(studio.marks[3].labels[0].text, "F13");
    assert_eq!(studio.marks[3].labels[1].text, "13", "contact numbers are left alone");
    // Siffergrupp 2 on the active sheet.
    let second = CountUpForm { pattern: "*".into(), group: 1, value: "1".into(), scope: TextScope { reach: Reach::Sheet, ..TextScope::default() }, ..form };
    studio.set_sheet(sheets::label(1, "Blad"));
    studio.start_text_pick(TextPick::Count(second.clone()));
    assert_eq!(studio.marks[1].text, "K1:14");
    assert_eq!(studio.marks[2].text, "F17", "page 2 is not the active sheet");
    // Välj enskilda texter: the pick waits for clicks, inverted with Ctrl.
    let pick = TextPick::Count(CountUpForm { scope: TextScope { reach: Reach::Pick, ..TextScope::default() }, ..second });
    studio.start_text_pick(pick.clone());
    assert_eq!(studio.tool, Some(Tool::Increment));
    assert!(studio.pick_candidates(&pick).contains(&(1, None)));
    studio.apply_text_pick(&pick, (1, None), true);
    assert_eq!(studio.marks[1].text, "K1:13");
    // Ersätt text, whole texts, ignoring case, in the selection.
    studio.run_command(&ctx, "|TREPLACE;");
    let dialog = studio.find_dialog.take().unwrap();
    assert_eq!((dialog.scope.reach, dialog.matching, dialog.ignore_case), (Reach::Selected, texts::Match::Whole, true));
    studio.set_selection(vec![0, 2]);
    studio.start_text_pick(TextPick::Replace {
        find: "f22".into(),
        with: "Q1".into(),
        scope: dialog.scope,
        matching: dialog.matching,
        ignore_case: dialog.ignore_case,
    });
    assert_eq!((studio.marks[0].text.as_str(), studio.marks[2].text.as_str()), ("Q1", "F17"));
    // Sök lists hits in the whole drawing with their page.
    studio.run_command(&ctx, "|TFIND;");
    assert!(!studio.find_dialog.as_ref().unwrap().replacing);
    let all = TextScope { reach: Reach::Drawing, attributes: true, ..TextScope::default() };
    let hits: Vec<TextSlot> = studio.text_slots(&all).into_iter().filter(|slot| texts::contains(studio.slot_text(*slot), "f1")).collect();
    assert_eq!(hits, [(2, None), (3, Some(0))]);
}

#[test]
fn kretsschema_title_block_on_all_pages_groups_and_series() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    for page in 1..=4 {
        studio.set_sheet(sheets::label(page, DEFAULT_SHEET));
        studio.insert_frame("Kretsschema - 1-9 A-E.FCT", false);
    }
    assert_eq!(studio.frame_pages(), [1, 2, 3, 4]);
    let captions: Vec<String> = studio.title_block_fields().into_iter().map(|(caption, ..)| caption).collect();
    for caption in ["DATUM", "UTGÅVA", "RITN.NR", "KONST.", "GRANSKAD"] {
        assert!(captions.iter().any(|known| known == caption), "{caption} in {captions:?}");
    }
    // RITN.NR for every page, UTGÅVA only on page 4.
    studio.run_command(&ctx, "|rithvd;");
    let mut values = studio.title_block.take().unwrap();
    let mut scopes = std::mem::take(&mut studio.title_block_scope);
    for ((caption, value), scope) in values.iter_mut().zip(scopes.iter_mut()) {
        match caption.as_str() {
            "RITN.NR" => {
                *value = "08-115".into();
                *scope = HeadScope::All;
            }
            "UTGÅVA" => {
                *value = "A".into();
                *scope = HeadScope::Current;
            }
            _ => assert_eq!(*scope, HeadScope::All, "the same on every page: Alla"),
        }
    }
    studio.apply_title_block_scoped(&values, &scopes);
    let value = |studio: &Studio, page: u32, caption: &str| {
        studio.title_block_fields_on(page).into_iter().find(|(name, ..)| name == caption).map(|(_, value, ..)| value).unwrap()
    };
    assert!((1..=4).all(|page| value(&studio, page, "RITN.NR") == "08-115"));
    assert_eq!((value(&studio, 4, "UTGÅVA").as_str(), value(&studio, 1, "UTGÅVA").as_str()), ("A", ""));
    // Texter på andra blad: a series from page 2 to the end.
    studio.add_head_text("KONST.", "K1", "2-", true);
    assert_eq!(studio.head_runs("KONST."), ["2: K1", "3: K2", "4: K3"]);
    studio.add_head_text("KONST.", "", "3", false);
    assert_eq!(studio.head_runs("KONST."), ["2: K1", "4: K3"]);
    // Grupp: the pages that had the same text as this one.
    studio.add_head_text("GRANSKAD", "AB", "1-2", false);
    studio.set_sheet(sheets::label(1, DEFAULT_SHEET));
    let values = vec![("GRANSKAD".to_string(), "CD".to_string())];
    studio.apply_title_block_scoped(&values, &[HeadScope::Group]);
    assert_eq!(studio.head_runs("GRANSKAD"), ["1-2: CD"]);
}

#[test]
fn objects_are_moved_and_copied_from_where_they_are_taken() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    let mut line = Mark::new(Tool::Wire, [0., 0.], [100., 0.]);
    line.sheet = sheets::label(1, DEFAULT_SHEET);
    studio.marks.push(line);
    studio.set_sheet(sheets::label(1, DEFAULT_SHEET));
    studio.run_command(&ctx, "|copy;");
    assert!(studio.carry.is_none(), "nothing selected yet");
    studio.set_selection(vec![0]);
    studio.run_command(&ctx, "|copy;");
    let carry = studio.carry.as_mut().expect("carrying");
    assert!(carry.copy && carry.grab.is_none());
    carry.grab = Some(Pos2::new(50., 0.));
    // Put down on page 2: the copy goes there, the original stays.
    studio.set_sheet(sheets::label(2, DEFAULT_SHEET));
    studio.put_down(Pos2::new(50., 40.));
    assert_eq!(studio.marks.len(), 2);
    assert_eq!((studio.marks[1].start, studio.marks[1].end), ([0., 40.], [100., 40.]));
    assert_eq!(sheets::split(&studio.marks[1].sheet).0, 2);
    assert_eq!(sheets::split(&studio.marks[0].sheet).0, 1);
    // Flytta moves the object itself.
    studio.set_selection(vec![0]);
    studio.run_command(&ctx, "|move;");
    studio.carry.as_mut().unwrap().grab = Some(Pos2::new(0., 0.));
    studio.put_down(Pos2::new(10., 10.));
    assert_eq!((studio.marks.len(), studio.marks[0].start), (2, [10., 10.]));
    // The object menu's part of a symbol: the nearest line or text.
    let mut symbol = Mark::new(Tool::ImportedSymbol, [100., 100.], [100., 100.]);
    symbol.segments = vec![[[0., 0.], [20., 0.]], [[0., 10.], [20., 10.]]];
    symbol.labels.push(SymbolLabel { start: [30., 5.], end: [40., 0.], text: "K1".into() });
    assert_eq!(Studio::symbol_part(&symbol, Pos2::new(110., 109.)), Some((true, 1)));
    assert_eq!(Studio::symbol_part(&symbol, Pos2::new(135., 103.)), Some((false, 0)));
}

#[test]
fn print_pages_cable_numbers_and_widths() {
    let mut studio = Studio::default();
    for page in [1, 3, 4] {
        let mut line = Mark::new(Tool::Path, [0.0, 0.0], [10.0, 0.0]);
        line.sheet = sheets::label(page, DEFAULT_SHEET);
        studio.marks.push(line);
    }
    studio.set_sheet(sheets::label(3, DEFAULT_SHEET));
    assert_eq!(studio.print_pages(PrintRange::All, "").iter().map(|(page, _)| *page).collect::<Vec<_>>(), [1, 3, 4]);
    assert_eq!(studio.print_pages(PrintRange::Current, "").iter().map(|(page, _)| *page).collect::<Vec<_>>(), [3]);
    assert_eq!(studio.print_pages(PrintRange::Pages, "1-3,9").iter().map(|(page, _)| *page).collect::<Vec<_>>(), [1, 3]);
    let form = PrintForm { range: PrintRange::Pages, pages: "3-4".into(), ..PrintForm::default() };
    assert!(String::from_utf8_lossy(&studio.print_pdf(&form)).contains("/Count 2"));

    // A plint with X-nummer X1 and kabelnummer W12.
    let mut plint = Mark::new(Tool::Path, [0.0, 0.0], [0.0, 0.0]);
    for text in ["1", "X1", "W12"] {
        plint.labels.push(SymbolLabel { start: [0.0, 0.0], end: [5.0, -8.0], text: text.into() });
    }
    plint.text = format!("{TERMINAL_TAG}{{\"x\":1,\"cable\":2}}");
    let texts = |mark: Mark| mark.labels.into_iter().map(|label| label.text).collect::<Vec<_>>();
    assert_eq!(texts(print_cables(&plint, CableNumbers::Normal, "")), ["1", "X1", "W12"]);
    assert_eq!(texts(print_cables(&plint, CableNumbers::Hidden, "")), ["1", "X1"]);
    assert_eq!(texts(print_cables(&plint, CableNumbers::Translated, "")), ["1", "X1", "X1"]);
    assert_eq!(texts(print_cables(&plint, CableNumbers::Translated, "W11=X9\nw12 = X7")), ["1", "X1", "X7"]);

    // A red frame printed thicker than the rest.
    studio.marks[1].color = Some([255, 0, 0]);
    studio.open_print();
    let mut form = studio.print_dialog.take().unwrap();
    assert_eq!(form.widths.iter().map(|(color, ..)| *color).collect::<Vec<_>>(), [None, Some([255, 0, 0])]);
    form.widths[1] = (Some([255, 0, 0]), true, 0.7);
    form.color = true;
    let pdf = String::from_utf8_lossy(&studio.print_pdf(&form)).into_owned();
    assert!(pdf.contains(&format!("{:.2} w", 0.7 * 72.0 / 25.4)), "{pdf}");
}

#[test]
fn dxf_files_are_imported_onto_pages_and_moved_to_sheets_by_example() {
    let ctx = egui::Context::default();
    let wall = |x: f32| format!("0\nLINE\n8\nA-WALL\n62\n2\n10\n{x}\n20\n0\n11\n{x}\n21\n3000\n");
    let file = |body: String| format!("0\nSECTION\n2\nENTITIES\n{body}0\nTEXT\n8\n0\n10\n0\n20\n0\n40\n200\n1\nRum\n0\nENDSEC\n0\nEOF\n");
    let mut studio = Studio::default();
    let form = ImportForm { unit: 1.0, one_page_each: true };
    let files = [("a.dxf".to_string(), file(wall(0.0) + &wall(4000.0))), ("b.dxf".to_string(), file(wall(0.0)))];
    let status = studio.import_dxf_files(form, &files);
    assert!(status.starts_with("5 objekt importerade"), "{status}");
    let sheets: Vec<&str> = studio.marks.iter().map(|mark| mark.sheet.as_str()).collect();
    assert_eq!(sheets, ["01 A-WALL", "01 A-WALL", "01 Importritning", "02 A-WALL", "02 Importritning"]);
    assert_eq!(studio.active_sheet(), "01 Importritning");

    // Markera väggar/dörrar, Med exempel: one wall takes the other of the same layer and colour.
    studio.run_command(&ctx, "|instflytta;");
    let mut form = studio.move_sheet_dialog.take().expect("Markera väggar/dörrar");
    assert_eq!(form.target, DEFAULT_SHEET);
    studio.select_tool(Tool::Select);
    form.picked.clear();
    studio.move_pick = Some(form);
    studio.pick_for_sheet(0, false);
    assert_eq!(studio.move_pick.as_ref().unwrap().picked, [0, 1]);
    studio.pick_for_sheet(1, true);
    assert!(studio.move_pick.as_ref().unwrap().picked.is_empty());
    studio.move_pick.as_mut().unwrap().by_example = false;
    studio.pick_for_sheet(1, false);
    studio.move_picked_to_sheet();
    assert_eq!(studio.marks[1].sheet, sheets::label(1, DEFAULT_SHEET));
    assert_eq!(studio.marks[0].sheet, "01 A-WALL");
    assert!(studio.move_pick.is_none());
}

#[test]
fn dxf_export_one_file_per_page() {
    let mut studio = Studio::default();
    for page in [1, 2] {
        let mut wall = Mark::new(Tool::Path, [0.0, 0.0], [0.0, 0.0]);
        wall.segments.push([[0.0, 0.0], [100.0 * page as f32, 0.0]]);
        wall.sheet = sheets::label(page, DEFAULT_SHEET);
        wall.color = Some([0, 0, 255]);
        studio.marks.push(wall);
    }
    let folder = std::env::temp_dir().join(format!("easycraftel-dxf-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    studio.settings.dxf_per_page = true;
    let (files, _) = studio.export_dxf_files(&folder.join("Work.dxf")).unwrap();
    let names: Vec<String> = files.iter().map(|file| file.file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(names, ["Work001.dxf", "Work002.dxf"]);
    let second = std::fs::read_to_string(&files[1]).unwrap();
    assert!(second.contains("11\n200\n") && !second.contains("11\n100\n") && second.contains("62\n5\n"), "{second}");
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn lines_hop_over_crossings() {
    let arc = jump_arc([0.0, 0.0], [10.0, 0.0], JUMP_RADIUS);
    assert_eq!(arc.len(), 9);
    assert!((arc[0][0] - 8.5).abs() < 1e-4 && arc[0][1].abs() < 1e-4);
    assert!((arc[4][0] - 10.0).abs() < 1e-4 && (arc[4][1] + 1.5).abs() < 1e-4, "{arc:?}");
    assert!((arc[8][0] - 11.5).abs() < 1e-4);
    assert_eq!(jump_arc([0.0, 0.0], [1.0, 0.0], JUMP_RADIUS), [[1.0, 0.0]]);
}

#[test]
fn coordinates_are_typed_absolute_relative_polar_and_calculated() {
    assert_eq!(typed_coordinate("3.05,1.12", None), Some([3.05, -1.12]));
    assert_eq!(typed_coordinate("@14,(4+3)/3", Some([10.0, -10.0])).map(|[x, y]| [x, (y * 1000.0).round() / 1000.0]), Some([24.0, -12.333]));
    let [x, y] = typed_coordinate("<90,5", Some([1.0, 1.0])).unwrap();
    assert!((x - 1.0).abs() < 1e-5 && (y + 4.0).abs() < 1e-5);
    assert_eq!(typed_coordinate("12", None), None);
    assert_eq!(typed_coordinate("|linje;", None), None);

    // On the command line, while drawing a line.
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    studio.select_tool(Tool::Path);
    studio.run_command(&ctx, "10,20");
    assert_eq!(studio.typed_point, Some([10.0, -20.0]));
}

#[test]
fn objects_are_rotated_about_a_point() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    let mut line = Mark::new(Tool::Path, [10.0, 0.0], [10.0, 0.0]);
    line.segments.push([[0.0, 0.0], [10.0, 0.0]]);
    studio.marks.push(line);
    studio.set_selection(vec![0]);
    studio.run_command(&ctx, "|rotate;");
    studio.turn.as_mut().expect("Rotera").pivot = Some(Pos2::ZERO);
    // A quarter turn counter-clockwise: the line now goes upwards on screen.
    studio.run_command(&ctx, "90");
    assert!(studio.turn.is_none());
    let ends = absolute_segments(&studio.marks[0]);
    assert!(ends[0][0].distance(Pos2::new(0.0, -10.0)) < 1e-4 && ends[0][1].distance(Pos2::new(0.0, -20.0)) < 1e-4, "{ends:?}");
}

#[test]
fn own_symbols_are_saved_with_a_handle_and_placed_again() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    let mut line = Mark::new(Tool::Path, [10.0, 10.0], [10.0, 10.0]);
    line.segments.push([[0.0, 0.0], [20.0, 0.0]]);
    let circle = Mark::new(Tool::Circle, [30.0, 10.0], [32.0, 10.0]);
    let mut text = Mark::new(Tool::Text, [10.0, 20.0], [22.0, 15.0]);
    text.text = "Q1".into();
    studio.marks.extend([line, circle, text]);
    let folder = std::env::temp_dir().join(format!("easycraftel-egna-{}", std::process::id()));
    studio.own_symbol_dir = Some(folder.clone());
    studio.set_selection(vec![0, 1, 2]);
    studio.run_command(&ctx, "|egnany;");
    let mut form = studio.own_symbol_dialog.take().expect("Skapa ny symbol");
    form.name = "Brytare 1-pol.".into();
    form.submenu = "Brytare".into();
    form.indices = studio.selection();
    let path = studio.save_own_symbol(&form, Pos2::new(10.0, 10.0)).unwrap();
    assert!(path.ends_with("Brytare/Brytare 1_pol_.json"), "{path:?}");
    let symbol: OwnSymbol = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(symbol.segments[0], [[0.0, 0.0], [20.0, 0.0]]);
    assert_eq!(symbol.segments.len(), 1 + 24);
    assert_eq!((symbol.labels[0].text.as_str(), symbol.labels[0].start), ("Q1", [0.0, 10.0]));
    // In the Egna menu, and placed like any symbol.
    let menu = studio.own_symbols_menu();
    let entry = menu.entries.iter().find(|entry| entry.label == "Brytare 1_pol_").expect("in Egna");
    assert_eq!(entry.depth, 1);
    studio.insert_symbol(&path.display().to_string(), 1);
    assert_eq!(studio.tool, Some(Tool::ImportedSymbol));
    assert_eq!(studio.symbol_segments.len(), 25);
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn logotypes_fill_a_cell_of_the_frame() {
    // A title block cell 100 wide and 40 high, split by a line at x = 100.
    let cell = |x: f32| [[Pos2::new(x, 0.0), Pos2::new(x, 40.0)]];
    let mut segments = vec![[Pos2::new(0.0, 0.0), Pos2::new(200.0, 0.0)], [Pos2::new(0.0, 40.0), Pos2::new(200.0, 40.0)]];
    segments.extend(cell(0.0));
    segments.extend(cell(100.0));
    segments.extend(cell(200.0));
    assert_eq!(cell_around(&segments, Pos2::new(150.0, 20.0)), Some(egui::Rect::from_min_max(Pos2::new(100.0, 0.0), Pos2::new(200.0, 40.0))));
    assert_eq!(cell_around(&segments, Pos2::new(250.0, 20.0)), None);

    let folder = std::env::temp_dir().join(format!("easycraftel-logo-{}", std::process::id()));
    let mut studio = Studio::default();
    studio.own_symbol_dir = Some(folder.clone());
    // A picture 2:1 as a logotype; 50 % of the cell, in its middle.
    let mut png = Vec::new();
    image::RgbImage::from_pixel(20, 10, image::Rgb([200, 0, 0])).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
    let path = studio.import_logo_picture("Firma", &png).unwrap();
    studio.insert_symbol(&path.display().to_string(), 1);
    let mut form = studio.logo_dialog.take().expect("logotypdialogen");
    form.size = 50.0;
    for x in [0.0, 100.0, 200.0] {
        let mut line = Mark::new(Tool::Path, [x, 0.0], [x, 0.0]);
        line.segments.push([[0.0, 0.0], [0.0, 40.0]]);
        studio.marks.push(line);
    }
    let mut rule = Mark::new(Tool::Path, [0.0, 0.0], [0.0, 0.0]);
    rule.segments = vec![[[0.0, 0.0], [200.0, 0.0]], [[0.0, 40.0], [200.0, 40.0]]];
    studio.marks.push(rule);
    studio.logo_pick = Some(form.clone());
    studio.logo_click(Pos2::new(150.0, 20.0));
    let logo = studio.marks.last().unwrap();
    assert_eq!(logo.tool, Tool::Image);
    assert!(logo.sheet.ends_with(LOGO_SHEET));
    let placed = mark_bounds(logo);
    assert!((placed.width() - 40.0).abs() < 0.01 && (placed.center().x - 150.0).abs() < 0.01 && (placed.center().y - 20.0).abs() < 0.01, "{placed:?}");
    // Again: the old logotype in the cell goes.
    let count = studio.marks.len();
    studio.logo_pick = Some(form);
    studio.logo_click(Pos2::new(150.0, 20.0));
    assert_eq!(studio.marks.len(), count);
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn own_hotkeys_from_a_script() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    assert!(studio.read_aliases("gl;LJ;|linje;gl;O;offset1"));
    assert!(!studio.read_aliases("|linje;"));
    assert_eq!(studio.aliases, [("LJ".to_string(), "|linje".to_string()), ("O".to_string(), "offset1".to_string())]);
    studio.run_command(&ctx, "lj");
    assert_eq!(studio.tool, Some(Tool::Path));
}

#[test]
fn frames_and_examples_carry_the_easycraftel_logo() {
    let easyel = |marks: &[Mark]| marks.iter().any(|mark| DEFAULT_LOGO_TEXTS.iter().any(|text| mark.text.contains(text)));
    let own = |marks: &[Mark]| marks.iter().filter(|mark| is_own_logo(mark)).count();
    let mut studio = Studio::default();
    studio.insert_frame("Kretsschema - 1-9 A-E.FCT", false);
    assert!(!easyel(&studio.marks));
    assert_eq!(own(&studio.marks), 2);
    // The logotype sits in the title block's logo box, inside the frame.
    let frame = studio.marks.iter().filter(|mark| !is_own_logo(mark)).map(mark_bounds).reduce(egui::Rect::union).unwrap();
    assert!(studio.marks.iter().filter(|mark| is_own_logo(mark)).all(|mark| frame.contains_rect(mark_bounds(mark))));
    for &(title, bytes) in demo_drawings::drawings() {
        let mut example = Studio::default();
        example.open_original_example(title, bytes);
        assert!(!easyel(&example.marks), "{title}");
    }
}

#[test]
fn new_drawing_guide_changes_the_logo() {
    let mut studio = Studio::default();
    let mut wizard = NewWizard::new(commands::NewWizardKind::Installation);
    wizard.logo_rows = ["Elfirman AB".into(), "Storgatan 1".into(), String::new()];
    studio.create_from_wizard(&wizard);
    assert!(!studio.marks.iter().any(|mark| DEFAULT_LOGO_TEXTS.contains(&mark.text.as_str())));
    let logo: Vec<&Mark> = studio.marks.iter().filter(|mark| mark.sheet.ends_with(LOGO_SHEET)).collect();
    assert_eq!(logo.iter().map(|mark| mark.text.as_str()).collect::<Vec<_>>(), ["Elfirman AB", "Storgatan 1"]);
    // An A3 frame at 1:50 is 21 × 14.85 m, and the title block says so.
    let bounds = studio.marks.iter().filter(|mark| mark.sheet.ends_with(FRAME_SHEET)).map(mark_bounds).reduce(egui::Rect::union).unwrap();
    assert!((bounds.width() - 420.0 * 50.0).abs() < 1.0, "{bounds:?}");
    assert_eq!(studio.title_block_fields().iter().find(|(caption, ..)| caption == "SKALA").unwrap().1, "1:50");
}

#[test]
fn valve_names_copy_the_texts_of_their_component() {
    let ctx = egui::Context::default();
    let mut studio = Studio::default();
    let mut coil = Mark::new(Tool::ImportedSymbol, [0.0, 0.0], [0.0, 0.0]);
    coil.segments = vec![[[0.0, 0.0], [5.0, 0.0]]];
    for text in ["-Y1", "Cylinder ut", "/3.4", "A1"] {
        coil.labels.push(SymbolLabel { start: [0.0, 0.0], end: [5.0, -2.5], text: text.into() });
    }
    studio.marks.push(coil);
    studio.run_command(&ctx, "|elinsert #Symbol\\Fluid\\Text");
    let mut form = studio.valve_text.take().expect("Benämning ventil");
    assert_eq!(studio.valve_texts("-y1"), ["-y1", "Cylinder ut", "A1"]);
    form.names[0] = "-Y1".into();
    form.rows[0] = studio.valve_texts("-Y1");
    form.bistable = true;
    form.names[1] = "-Y2".into();
    studio.place_valve_text(&form);
    assert_eq!(studio.tool, Some(Tool::ImportedSymbol));
    let texts: Vec<(&str, [f32; 2])> = studio.symbol_labels.iter().map(|label| (label.text.as_str(), label.start)).collect();
    assert_eq!(texts, [("-Y1", [0.0, 0.0]), ("Cylinder ut", [0.0, 3.5]), ("A1", [0.0, 7.0]), ("-Y2", [25.0, 0.0])]);
}

#[test]
fn copies_are_pictures_for_other_programs() {
    let mut line = Mark::new(Tool::Path, [0.0, 0.0], [0.0, 0.0]);
    line.segments.push([[0.0, 0.0], [100.0, 50.0]]);
    let mut text = Mark::new(Tool::Text, [0.0, 60.0], [20.0, 55.0]);
    text.text = "K1".into();
    let picture = raster(&[&line, &text], 400).unwrap();
    assert_eq!(picture.size[0], 400);
    let dark = picture.pixels.iter().filter(|pixel| **pixel != Color32::WHITE).count();
    assert!(dark > 300, "{dark}");
    assert!(raster(&[], 400).is_none());
}

#[test]
fn notes_are_kept_one_by_one() {
    let notes = ["Kund: Andersson\nRing före", "Mätning 2026-12-01"].join(NOTE_SEPARATOR);
    assert_eq!(split_notes(&notes), ["Kund: Andersson\nRing före", "Mätning 2026-12-01"]);
    assert!(split_notes("").is_empty());
    assert_eq!(split_notes("Gammal anteckning"), ["Gammal anteckning"]);
}

#[test]
fn pages_are_inserted_with_an_index() {
    let mut studio = Studio::default();
    for page in 1..=3 {
        let mut mark = Mark::new(Tool::Text, [10.0, 10.0], [20.0, 10.0]);
        mark.text = format!("sida {page}");
        mark.sheet = sheets::label(page, "Blad");
        studio.marks.push(mark);
    }
    studio.set_sheet(sheets::label(2, "Blad"));
    studio.page_operation(PageOperation::Indexed('A'));
    studio.page_operation(PageOperation::Indexed('A'));
    let names: Vec<String> = (1..=5).map(|page| studio.page_name(page)).collect();
    assert_eq!(names, ["1", "2", "2A", "2B", "3"]);
    // The old page 3 moved on but keeps its number, also in references.
    let third = studio.marks.iter().position(|mark| mark.text == "sida 3").unwrap();
    assert_eq!(sheets::split(&studio.marks[third].sheet).0, 5);
    studio.settings.reference_format = ReferenceFormat::Page;
    assert_eq!(studio.reference_places()[third], "/3");
    assert_eq!(studio.page_of_reference("/2B"), Some(4));
    assert_eq!(studio.page_of_reference("/3"), Some(5));
    // Removing 2A makes 2B the new 2A.
    studio.set_sheet(sheets::label(3, "Blad"));
    studio.page_operation(PageOperation::Delete);
    assert_eq!((1..=4).map(|page| studio.page_name(page)).collect::<Vec<_>>(), ["1", "2", "2A", "3"]);
    // Dotted indexes after page 1, and an ordinary page after them counts on.
    studio.set_sheet(sheets::label(1, "Blad"));
    studio.page_operation(PageOperation::Indexed('.'));
    assert_eq!((1..=5).map(|page| studio.page_name(page)).collect::<Vec<_>>(), ["1", "1.1", "2", "2A", "3"]);
    assert_eq!(studio.page_of_reference("/1.1"), Some(2));
    // Saved and opened again.
    let saved = serde_json::to_vec(&Document {
        marks: Vec::new(),
        notes: String::new(),
        revision: 0,
        active_sheet: String::new(),
        easyel_data: Vec::new(),
        indexed_pages: studio.indexed_pages.clone(),
    })
    .unwrap();
    assert_eq!(Document::read(&saved).unwrap().indexed_pages.len(), 2);
}

#[test]
fn installation_symbols_lock_to_walls_and_rooms() {
    let mut studio = Studio::default();
    // Right on the face; the default stand-off is tested on its own.
    studio.settings.symbol_wall_offset = 0.0;
    // A room 4000 x 3000 with 150 walls round it.
    for (a, b) in [([0., 0.], [4000., 0.]), ([4000., 0.], [4000., 3000.]), ([4000., 3000.], [0., 3000.]), ([0., 3000.], [0., 0.])] {
        let mut wall = Mark::new(Tool::Wall, a, b);
        wall.wall = 150.0;
        studio.marks.push(wall);
    }
    // An outlet is drawn out from its point (y from -20 to 0): it goes onto the
    // inside face of the right wall, turned to point into the room (to the left).
    studio.symbol_segments = vec![[[-20., 0.], [20., 0.]], [[0., 0.], [0., -20.]]];
    let (at, turn) = studio.installation_lock(Pos2::new(3900., 1500.), 50.0).unwrap();
    assert!((at.x - 3925.0).abs() < 1e-3 && (at.y - 1500.0).abs() < 1e-3, "{at:?}");
    assert!((turn - 90.0).abs() < 1e-3, "{turn}");
    // Turned 90° the outlet's body (up) points left, away from the wall.
    let mut outlet = Mark::new(Tool::ImportedSymbol, at.into(), at.into());
    outlet.segments.clone_from(&studio.symbol_segments);
    let turned = rotated(&outlet, at, turn);
    let tip = geometry::shapes(&turned).bounds().unwrap();
    assert!(tip.min.x < at.x - 15.0 && tip.max.x <= at.x + 1e-3, "{tip:?}");
    // The bottom wall: the outlet stands upright, its back on the face.
    let (at, turn) = studio.installation_lock(Pos2::new(1000., 2950.), 50.0).unwrap();
    assert!((at.y - 2925.0).abs() < 1e-3 && turn.abs() < 1e-3, "{at:?} {turn}");
    // A lamp is centred on its point: the middle of the room when near it.
    studio.symbol_segments = vec![[[-20., -20.], [20., 20.]], [[-20., 20.], [20., -20.]]];
    assert_eq!(studio.installation_lock(Pos2::new(1900., 1400.), 50.0), Some((Pos2::new(2000., 1500.), 0.0)));
    assert_eq!(studio.installation_lock(Pos2::new(300., 1400.), 50.0), Some((Pos2::new(300., 1500.), 0.0)));
    // Ett mått: 500 from the nearer corner, past the half wall (75).
    studio.symbol_segments = vec![[[-20., 0.], [20., 0.]], [[0., 0.], [0., -20.]]];
    studio.symbol_distance = Some(500.0);
    let (at, _) = studio.installation_lock(Pos2::new(3900., 2500.), 50.0).unwrap();
    assert!((at.x - 3925.0).abs() < 1e-3 && (at.y - 2425.0).abs() < 1e-3, "{at:?}");
    studio.select_tool(Tool::ImportedSymbol);
    studio.run_command(&egui::Context::default(), "1200");
    assert_eq!(studio.symbol_distance, Some(1200.0));
    // No walls: no locking.
    // Avstånd: the symbol stands off the wall face.
    studio.settings.symbol_wall_offset = 30.0;
    let (at, _) = studio.installation_lock(Pos2::new(3900., 2500.), 50.0).unwrap();
    assert!((at.x - 3895.0).abs() < 1e-3, "{at:?}");
    studio.marks.clear();
    assert_eq!(studio.installation_lock(Pos2::new(1900., 1400.), 50.0), None);
}

#[test]
fn wall_symbols_centre_over_openings_and_lamp_outlets_go_onto_walls() {
    let mut studio = Studio::default();
    // Right on the face; the default stand-off is tested on its own.
    studio.settings.symbol_wall_offset = 0.0;
    // A wall with a 900 opening from x 1000 to 1900.
    for (a, b) in [([0., 0.], [1000., 0.]), ([1900., 0.], [4000., 0.])] {
        let mut wall = Mark::new(Tool::Wall, a, b);
        wall.wall = 150.0;
        studio.marks.push(wall);
    }
    studio.symbol_segments = vec![[[-20., 0.], [20., 0.]], [[0., 0.], [0., -20.]]];
    // Over the opening the symbol goes to its middle, on the face nearer the pointer.
    let (at, turn) = studio.installation_lock(Pos2::new(1300., 90.), 50.0).unwrap();
    assert!((at.x - 1450.0).abs() < 1e-3 && (at.y - 75.0).abs() < 1e-3, "{at:?}");
    assert!((turn.rem_euclid(360.0) - 180.0).abs() < 1e-3, "{turn}");
    // Beside the opening it stays where the pointer is.
    let (at, _) = studio.installation_lock(Pos2::new(600., 90.), 50.0).unwrap();
    assert!((at.x - 600.0).abs() < 1e-3);
    // Lamputtag: the file's wall variant is kept beside the centred one.
    let file = symbol_library::entries().find(|(name, _)| name.eq_ignore_ascii_case("Byggel/Lampor/Lamput.FCW")).map(|(name, _)| format!("#Symbol/{name}"));
    let file = file.expect("Lamput.FCW in the library");
    studio.insert_symbol(&file, 1);
    assert!(studio.symbol_file.is_some(), "{}", studio.status);
    let (_, _, centred) = symbol_shape(&studio.symbol_segments);
    assert!(centred);
    let (segments, ..) = studio.symbol_wall_variant.clone().expect("wall variant");
    assert!(symbol_shape(&segments).1);
}

#[test]
fn a_big_drawing_is_printed_on_several_papers() {
    let bounds = egui::Rect::from_min_max(Pos2::new(0., 0.), Pos2::new(400., 200.));
    assert_eq!(tile(bounds, 2, 1, 0, 0), egui::Rect::from_min_max(Pos2::new(0., 0.), Pos2::new(210., 200.)));
    assert_eq!(tile(bounds, 2, 1, 1, 0), egui::Rect::from_min_max(Pos2::new(190., 0.), Pos2::new(400., 200.)));
    let mut studio = Studio::default();
    let mut wire = Mark::new(Tool::Wire, [0., 0.], [400., 200.]);
    wire.sheet = sheets::label(1, "Blad");
    studio.marks.push(wire);
    let form = PrintForm { tiles: [2, 2], ..PrintForm::default() };
    let text = String::from_utf8_lossy(&studio.print_pdf(&form)).into_owned();
    assert!(text.contains("/Count 4"), "{text}");
}

#[test]
fn dwg_drawings_are_opened_onto_sheets() {
    let file = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/src/bin/dwg/testdata/big_r2018.dwg")).unwrap();
    let (marks, _) = import_dxf_on(&cad_text(&file).unwrap(), 1.0, 2).unwrap();
    assert!(marks.len() > 3000, "{}", marks.len());
    // The layers became sheets on page 2; the block's attribute is a text.
    assert!(marks.iter().any(|mark| mark.sheet == sheets::label(2, "Belysning")));
    assert!(marks.iter().any(|mark| mark.tool == Tool::Text && mark.text == "L1"));
    assert!(marks.iter().any(|mark| mark.tool == Tool::Text && mark.text.contains("Kök")));
    // A DXF file still goes through as text.
    assert_eq!(cad_text(b"0\nEOF\n").unwrap(), "0\nEOF\n");
}

#[cfg(test)]
#[test]
fn the_start_page_opens_examples_and_avsluta_comes_back() {
    let mut studio = Studio { welcome: true, ..Studio::default() };
    for (name, _, menu) in WELCOME_TILES {
        assert!(demo_drawings::drawings().iter().any(|(title, _)| *title == name), "{name}");
        assert!(symbol_library::find_menu(menu).is_some(), "{menu}");
    }
    studio.try_example("Installationsel");
    assert!(!studio.welcome && studio.trying_example && !studio.marks.is_empty());
    // The drawing's own Avsluta button: a link that loads Demo.fcw.
    let ctx = egui::Context::default();
    let avsluta = studio.marks.iter().find(|mark| mark.tool == Tool::Link).map(|mark| mark.text.clone()).unwrap();
    assert!(avsluta.to_lowercase().contains("demo.fcw"), "{avsluta}");
    studio.run_command(&ctx, &format!("|{avsluta}"));
    assert!(studio.welcome && !studio.trying_example && studio.marks.is_empty());
    // Its caption sits on a filled button.
    studio.try_example("Installationsel");
    assert!(studio.marks.iter().any(|mark| mark.text == "Avsluta"));
    assert!(studio.marks.iter().any(|mark| mark.tool == Tool::Path && !mark.fills.is_empty()));
}

#[cfg(test)]
#[test]
fn outlets_in_an_easyel_drawing_are_full_size_and_lock_to_its_walls() {
    let mut studio = Studio::default();
    studio.try_example("Installationsel");
    studio.set_sheet(sheets::label(1, "Belysning"));
    studio.insert_symbol("#Symbol\\Byggel\\Uttag\\UttagN.FCW", 1);
    // As in EasyEL: about 250 mm wide on a plan with 150 mm walls.
    let width = studio.symbol_segments.iter().flatten().map(|p| p[0]).fold(f32::MIN, f32::max)
        - studio.symbol_segments.iter().flatten().map(|p| p[0]).fold(f32::MAX, f32::min);
    assert!((200.0..400.0).contains(&width), "{width}");
    // The drawing's walls are lines on its "01 Väggar" layer.
    let faces = studio.lock_walls();
    assert!(faces.len() > 50, "{}", faces.len());
    let face = faces.iter().max_by(|p, q| p.a.distance(p.b).total_cmp(&q.a.distance(q.b))).unwrap();
    let along = (face.b - face.a).normalized();
    let middle = face.a.lerp(face.b, 0.5);
    let pointer = middle + along.rot90() * 120.0;
    let (at, turn) = studio.installation_lock(pointer, 200.0).expect("locks to the wall");
    // A little way out from the face, turned square to it.
    let off = (at - face.a).dot(along.rot90()).abs();
    assert!((studio.settings.symbol_wall_offset - 1.0..=studio.settings.symbol_wall_offset + 1.0).contains(&off), "{off}");
    let square = (turn - along.y.atan2(along.x).to_degrees()).rem_euclid(90.0);
    assert!(square < 1.0 || square > 89.0, "{turn}");
}
