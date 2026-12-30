// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// xiaomi/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_xiaomi_index","xiaomiEffectToWire",c.func(v_xiaomiEffectToWire_1,false,None,&[]));
c.define("m_xiaomi_index","xiaomiEffectFromWire",c.func(v_xiaomiEffectFromWire_3,false,None,&[]));
c.define("m_xiaomi_index","xiaomiPollingRateToWire",c.func(v_xiaomiPollingRateToWire_5,false,None,&[]));
c.define("m_xiaomi_index","xiaomiPollingRateFromWire",c.func(v_xiaomiPollingRateFromWire_8,false,None,&[]));
c.define("m_xiaomi_index","xiaomiDpiToWire",c.func(v_xiaomiDpiToWire_11,false,None,&[]));
c.define("m_xiaomi_index","xiaomiDpiFromWire",c.func(v_xiaomiDpiFromWire_13,false,None,&[]));
c.define("m_xiaomi_index","xiaomiBindingLabel",c.func(v_xiaomiBindingLabel_15,false,None,&[]));
c.define("m_xiaomi_index","xiaomiMacroPackets",c.func(v_xiaomiMacroPackets_26,false,None,&[]));
c.define("m_xiaomi_index","request",c.func(v_request_31,false,None,&[]));
c.define("m_xiaomi_index","macroRequest",c.func(v_macroRequest_34,false,None,&[]));
c.define("m_xiaomi_index","requirePrefix",c.func(v_requirePrefix_37,false,None,&[]));
c.define("m_xiaomi_index","lightingZone",c.func(v_lightingZone_45,false,None,&[]));
c.define("m_xiaomi_index","xiaomiHexColorToRgb",c.func(v_xiaomiHexColorToRgb_47,false,None,&[]));
c.define("m_xiaomi_index","xiaomiRgbToHexColor",c.func(v_xiaomiRgbToHexColor_51,false,None,&[]));
c.define("m_xiaomi_index","xiaomiReadLightingRequest",c.func(v_xiaomiReadLightingRequest_56,false,None,&[]));
c.define("m_xiaomi_index","xiaomiReadBatteryRequest",c.func(v_xiaomiReadBatteryRequest_58,false,None,&[]));
c.define("m_xiaomi_index","xiaomiReadPollingRequest",c.func(v_xiaomiReadPollingRequest_59,false,None,&[]));
c.define("m_xiaomi_index","xiaomiReadDpiRequest",c.func(v_xiaomiReadDpiRequest_60,false,None,&[]));
c.define("m_xiaomi_index","xiaomiReadBindingRequest",c.func(v_xiaomiReadBindingRequest_61,false,None,&[]));
c.define("m_xiaomi_index","xiaomiWriteLightingRequest",c.func(v_xiaomiWriteLightingRequest_63,false,None,&[]));
c.define("m_xiaomi_index","xiaomiWritePollingRequest",c.func(v_xiaomiWritePollingRequest_69,false,None,&[]));
c.define("m_xiaomi_index","xiaomiWriteDpiRequest",c.func(v_xiaomiWriteDpiRequest_71,false,None,&[]));
c.define("m_xiaomi_index","xiaomiWriteBindingRequest",c.func(v_xiaomiWriteBindingRequest_78,false,None,&[]));
c.define("m_xiaomi_index","xiaomiDecodeLighting",c.func(v_xiaomiDecodeLighting_83,false,None,&[]));
c.define("m_xiaomi_index","xiaomiDecodeBattery",c.func(v_xiaomiDecodeBattery_85,false,None,&[]));
c.define("m_xiaomi_index","xiaomiDecodePolling",c.func(v_xiaomiDecodePolling_87,false,None,&[]));
c.define("m_xiaomi_index","xiaomiDecodeDpi",c.func(v_xiaomiDecodeDpi_89,false,None,&[]));
c.define("m_xiaomi_index","xiaomiDecodeBinding",c.func(v_xiaomiDecodeBinding_96,false,None,&[]));
c.define("m_xiaomi_index","xiaomiReadMacroRequest",c.func(v_xiaomiReadMacroRequest_101,false,None,&[]));
c.define("m_xiaomi_index","xiaomiWriteMacroRequest",c.func(v_xiaomiWriteMacroRequest_104,false,None,&[]));
c.define("m_xiaomi_index","xiaomiDecodeMacroChunk",c.func(v_xiaomiDecodeMacroChunk_112,false,None,&[]));
c.define("m_xiaomi_index","XIAOMI_VENDOR_ID",D(10007.0));
c.define("m_xiaomi_index","XIAOMI_HEADER",D(77.0));
c.define("m_xiaomi_index","XIAOMI_PACKET_SIZE",D(32.0));
c.define("m_xiaomi_index","XIAOMI_REPORT_ID",c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_HEADER")?);
c.define("m_xiaomi_index","XIAOMI_REPORT_DATA_SIZE",D(c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_PACKET_SIZE")?)-c.num(D(1.0))));
c.define("m_xiaomi_index","XIAOMI_DEVICES",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(20489.0),c.obj(&[(S("name"),S("Mi Gaming Mouse")),
(S("wireless"),B(false)),
(S("verified"),B(true))])]),c.list(&[D(20491.0),c.obj(&[(S("name"),S("Mi Gaming Mouse")),
(S("wireless"),B(true)),
(S("verified"),B(false))])])])])?);
c.define("m_xiaomi_index","XIAOMI_PRODUCT_IDS",c.new_(c.global("Set"),&[c.method(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_DEVICES")?,S("keys"),&[])?])?);
c.define("m_xiaomi_index","XIAOMI_LIGHTING_DEVICES",c.obj(&[(S("TAIL"),D(0.0)),
(S("WHEEL"),D(1.0))]));
c.define("m_xiaomi_index","XIAOMI_EFFECTS",c.list(&[D(0.0),D(1.0),D(2.0),D(3.0),D(5.0),D(6.0)]));
c.define("m_xiaomi_index","XIAOMI_EFFECTS_BY_DEVICE",c.obj(&[(S("TAIL"),c.list(&[D(0.0),D(1.0),D(2.0),D(3.0),D(5.0),D(6.0)])),
(S("WHEEL"),c.list(&[D(0.0),D(1.0)]))]));
c.define("m_xiaomi_index","XIAOMI_SPEEDS",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0),D(6.0),D(7.0),D(8.0)]));
c.define("m_xiaomi_index","XIAOMI_POLLING_RATES",c.list(&[D(1000.0),D(500.0),D(250.0),D(125.0)]));
c.define("m_xiaomi_index","XIAOMI_DPI_STEP",D(50.0));
c.define("m_xiaomi_index","XIAOMI_DPI_LEVELS",D(5.0));
c.define("m_xiaomi_index","XIAOMI_DPI_MIN",D(50.0));
c.define("m_xiaomi_index","XIAOMI_DPI_MAX",D(7200.0));
c.define("m_xiaomi_index","XIAOMI_BUTTONS",c.obj(&[(S("LEFT"),D(0.0)),
(S("RIGHT"),D(1.0)),
(S("SCROLL"),D(2.0)),
(S("M5"),D(3.0)),
(S("M4"),D(4.0)),
(S("RISE_DPI"),D(5.0)),
(S("LOWER_DPI"),D(6.0)),
(S("AIMING"),D(7.0))]));
c.define("m_xiaomi_index","XIAOMI_KEY_COMBOS",c.literal("{\"LEFT_CLICK\":1,\"RIGHT_CLICK\":2,\"MIDDLE_CLICK\":3,\"MOVE_BACK\":4,\"MOVE_FORWARD\":5,\"RISE_DPI\":6,\"LOWER_DPI\":7,\"TURN_DPI\":8,\"ALT_F4\":257,\"WIN_D\":258,\"CTRL_TAB\":259,\"CTRL_SHIFT_TAB\":260,\"CTRL_X\":261,\"CTRL_V\":262,\"CTRL_Z\":263,\"CTRL_Y\":264,\"CTRL_C\":265,\"VOLUME_UP\":266,\"VOLUME_DOWN\":267,\"SILENT_MODE\":268,\"CUSTOM_KEY_COMBO\":256,\"MACROS_NO_DELAY\":512,\"MACROS_WITH_DELAY\":513}")?);
c.define("m_xiaomi_index","XIAOMI_KEY_MODIFIERS",c.obj(&[(S("LEFT_CTRL"),D(1.0)),
(S("LEFT_SHIFT"),D(2.0)),
(S("LEFT_ALT"),D(4.0)),
(S("LEFT_WIN"),D(8.0)),
(S("RIGHT_CTRL"),D(16.0)),
(S("RIGHT_SHIFT"),D(32.0)),
(S("RIGHT_ALT"),D(64.0)),
(S("RIGHT_WIN"),D(128.0))]));
c.define("m_xiaomi_index","XIAOMI_KEY_CODES",c.literal("{\"CTRL_BREAK\":3,\"A\":4,\"B\":5,\"C\":6,\"D\":7,\"E\":8,\"F\":9,\"G\":10,\"H\":11,\"I\":12,\"J\":13,\"K\":14,\"L\":15,\"M\":16,\"N\":17,\"O\":18,\"P\":19,\"Q\":20,\"R\":21,\"S\":22,\"T\":23,\"U\":24,\"V\":25,\"W\":26,\"X\":27,\"Y\":28,\"Z\":29,\"ONE\":30,\"TWO\":31,\"THREE\":32,\"FOUR\":33,\"FIVE\":34,\"SIX\":35,\"SEVEN\":36,\"EIGHT\":37,\"NINE\":38,\"ZERO\":39,\"ENTER\":40,\"ESCAPE\":41,\"BACKSPACE\":42,\"TAB\":43,\"SPACE\":44,\"SUB\":45,\"EQUAL\":46,\"SQR_BRKT_OPEN\":47,\"SQR_BRKT_CLOSE\":48,\"BACKSLASH\":49,\"SEMICOLON\":51,\"APOSTROPHE\":52,\"BACKTICK\":53,\"COMMA\":54,\"DOT\":55,\"SLASH\":56,\"CAPS_LOCK\":57,\"F1\":58,\"F2\":59,\"F3\":60,\"F4\":61,\"F5\":62,\"F6\":63,\"F7\":64,\"F8\":65,\"F9\":66,\"F10\":67,\"F11\":68,\"F12\":69,\"PRINT_SCREEN\":70,\"SCROLL_LOCK\":71,\"PAUSE\":72,\"INSERT\":73,\"HOME\":74,\"PAGE_UP\":75,\"DELETE\":76,\"END\":77,\"PAGE_DOWN\":78,\"RIGHT_ARROW\":79,\"LEFT_ARROW\":80,\"DOWN_ARROW\":81,\"UP_ARROW\":82,\"NUM_LOCK\":83,\"NUMPAD_DIV\":84,\"NUMPAD_MULT\":85,\"NUMPAD_SUB\":86,\"NUMPAD_ADD\":87,\"NUMPAD_ENTER\":88,\"NUMPAD_1\":89,\"NUMPAD_2\":90,\"NUMPAD_3\":91,\"NUMPAD_4\":92,\"NUMPAD_5\":93,\"NUMPAD_6\":94,\"NUMPAD_7\":95,\"NUMPAD_8\":96,\"NUMPAD_9\":97,\"NUMPAD_0\":98,\"NUMPAD_DOT\":99,\"LESS\":100,\"APPS_MENU\":101,\"LEFT_CTRL\":224,\"LEFT_SHIFT\":225,\"LEFT_ALT\":226,\"LEFT_WIN\":227,\"RIGHT_CTRL\":228,\"RIGHT_SHIFT\":229,\"RIGHT_ALT\":230,\"RIGHT_WIN\":231}")?);
c.define("m_xiaomi_index","XIAOMI_BUTTON_NAMES",c.list(&[S("Left"),S("Right"),S("Scroll"),S("M5"),S("M4"),S("Rise DPI"),S("Lower DPI"),S("Aiming")]));
c.define("m_xiaomi_index","XIAOMI_BUTTON_ACTIONS",c.list(&[c.obj(&[(S("label"),S("Left-click")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("LEFT_CLICK"))?)]),c.obj(&[(S("label"),S("Right-click")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("RIGHT_CLICK"))?)]),c.obj(&[(S("label"),S("Middle-click")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("MIDDLE_CLICK"))?)]),c.obj(&[(S("label"),S("Move back")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("MOVE_BACK"))?)]),c.obj(&[(S("label"),S("Move forward")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("MOVE_FORWARD"))?)]),c.obj(&[(S("label"),S("Rise DPI")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("RISE_DPI"))?)]),c.obj(&[(S("label"),S("Lower DPI")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("LOWER_DPI"))?)]),c.obj(&[(S("label"),S("Turn DPI")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("TURN_DPI"))?)]),c.obj(&[(S("label"),S("Alt+F4")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("ALT_F4"))?)]),c.obj(&[(S("label"),S("Win+D")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("WIN_D"))?)]),c.obj(&[(S("label"),S("Ctrl+Tab")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("CTRL_TAB"))?)]),c.obj(&[(S("label"),S("Ctrl+Shift+Tab")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("CTRL_SHIFT_TAB"))?)]),c.obj(&[(S("label"),S("Ctrl+X")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("CTRL_X"))?)]),c.obj(&[(S("label"),S("Ctrl+V")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("CTRL_V"))?)]),c.obj(&[(S("label"),S("Ctrl+Z")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("CTRL_Z"))?)]),c.obj(&[(S("label"),S("Ctrl+Y")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("CTRL_Y"))?)]),c.obj(&[(S("label"),S("Ctrl+C")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("CTRL_C"))?)]),c.obj(&[(S("label"),S("Volume up")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("VOLUME_UP"))?)]),c.obj(&[(S("label"),S("Volume down")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("VOLUME_DOWN"))?)]),c.obj(&[(S("label"),S("Silent mode")),
(S("combo"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("SILENT_MODE"))?)])]));
c.define("m_xiaomi_index","XIAOMI_MODIFIER_NAMES",c.list(&[c.obj(&[(S("bit"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_MODIFIERS")?,S("LEFT_CTRL"))?),
(S("name"),S("Ctrl"))]),c.obj(&[(S("bit"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_MODIFIERS")?,S("LEFT_SHIFT"))?),
(S("name"),S("Shift"))]),c.obj(&[(S("bit"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_MODIFIERS")?,S("LEFT_ALT"))?),
(S("name"),S("Alt"))]),c.obj(&[(S("bit"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_MODIFIERS")?,S("LEFT_WIN"))?),
(S("name"),S("Win"))]),c.obj(&[(S("bit"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_MODIFIERS")?,S("RIGHT_CTRL"))?),
(S("name"),S("R-Ctrl"))]),c.obj(&[(S("bit"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_MODIFIERS")?,S("RIGHT_SHIFT"))?),
(S("name"),S("R-Shift"))]),c.obj(&[(S("bit"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_MODIFIERS")?,S("RIGHT_ALT"))?),
(S("name"),S("R-Alt"))]),c.obj(&[(S("bit"),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_MODIFIERS")?,S("RIGHT_WIN"))?),
(S("name"),S("R-Win"))])]));
c.define("m_xiaomi_index","XIAOMI_KEY_CODE_NAMES",c.method(c.global("Object"),S("fromEntries"),&[c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_CODES")?])?,S("map"),&[c.func(v_callback_120,false,Some(this),&[])])?])?);
c.define("m_xiaomi_index","XIAOMI_MACRO_REPORT_ID",D(87.0));
c.define("m_xiaomi_index","XIAOMI_MACRO_PACKET_SIZE",D(64.0));
c.define("m_xiaomi_index","XIAOMI_MACRO_REPORT_DATA_SIZE",D(c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_PACKET_SIZE")?)-c.num(D(1.0))));
c.define("m_xiaomi_index","XIAOMI_MACRO_HEADER_LENGTH",D(8.0));
c.define("m_xiaomi_index","XIAOMI_MACRO_EVENT_SIZE",D(4.0));
c.define("m_xiaomi_index","XIAOMI_MACRO_MAX_EVENT_BYTES",D(c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_PACKET_SIZE")?)-c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_HEADER_LENGTH")?)));
c.define("m_xiaomi_index","XIAOMI_MACRO_MAX_EVENTS_PER_PACKET",D(c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_MAX_EVENT_BYTES")?)/c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_EVENT_SIZE")?)));
Ok(U)
}
// xiaomiEffectToWire @ 58
fn v_xiaomiEffectToWire_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_2=Cell::new(U);
store(&v_effect_2,arg(args,0));
{

return Ok(c.add(v_effect_2.get(),{if c.truth(B(c.cmp(v_effect_2.get(),D(3.0))>0.0)){D(1.0)}else{D(0.0)}}));
}
Ok(U)
}
// xiaomiEffectFromWire @ 61
fn v_xiaomiEffectFromWire_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wire_4=Cell::new(U);
store(&v_wire_4,arg(args,0));
{

return Ok(D(c.num(v_wire_4.get())-c.num({if c.truth(B(c.cmp(v_wire_4.get(),D(3.0))>0.0)){D(1.0)}else{D(0.0)}})));
}
Ok(U)
}
// xiaomiPollingRateToWire @ 72
fn v_xiaomiPollingRateToWire_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_6=Cell::new(U);
store(&v_hz_6,arg(args,0));
{
let v_index_7=Cell::new(U);
store(&v_index_7,c.method(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_POLLING_RATES")?,S("indexOf"),&[v_hz_6.get()])?);
if c.truth(B(c.cmp(v_index_7.get(),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Xiaomi polling rate "),v_hz_6.get(),S(" Hz is not supported.")])])?);}
return Ok(D((c.int(D(1.0))<<(c.int(v_index_7.get())&31))as f64));
}
Ok(U)
}
// xiaomiPollingRateFromWire @ 78
fn v_xiaomiPollingRateFromWire_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_9=Cell::new(U);
store(&v_byte_9,arg(args,0));
{
let v_index_10=Cell::new(U);
store(&v_index_10,c.method(c.global("Math"),S("log2"),&[v_byte_9.get()])?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_index_10.get()])?));if !c.truth(left){B(c.cmp(v_index_10.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_index_10.get(),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_POLLING_RATES")?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown Xiaomi polling value 0x"),c.method(c.method(v_byte_9.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(".")])])?);
}}
return Ok(c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_POLLING_RATES")?,v_index_10.get())?);
}
Ok(U)
}
// xiaomiDpiToWire @ 92
fn v_xiaomiDpiToWire_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_12=Cell::new(U);
store(&v_dpi_12,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_12.get()])?));if !c.truth(left){B(c.cmp(v_dpi_12.get(),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_12.get(),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_12.get())%c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Xiaomi DPI "),v_dpi_12.get(),S(" must be "),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_DPI_MIN")?,S("-"),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_DPI_MAX")?,S(" in steps of "),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_DPI_STEP")?,S(".")])])?);
}}
return Ok(D(c.num(v_dpi_12.get())/c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_DPI_STEP")?)));
}
Ok(U)
}
// xiaomiDpiFromWire @ 98
fn v_xiaomiDpiFromWire_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_14=Cell::new(U);
store(&v_byte_14,arg(args,0));
{

return Ok(D(c.num(v_byte_14.get())*c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_DPI_STEP")?)));
}
Ok(U)
}
// callback @ 320
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_binding_16=caps[0];
let v_action_19=Cell::new(U);
store(&v_action_19,arg(args,0));
Ok(B(c.eq(c.get(v_action_19.get(),S("combo"))?,c.get(c.val(v_binding_16),S("mode"))?)))
}
// xiaomiBindingLabel @ 319
fn v_xiaomiBindingLabel_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_binding_16=c.slot(U);
c.assign(v_binding_16,arg(args,0));
{
let v_preset_17=Cell::new(U);
store(&v_preset_17,c.method(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_18,false,Some(this),&[v_binding_16])])?);
if c.truth(v_preset_17.get()){return Ok(c.get(v_preset_17.get(),S("label"))?);}
if c.truth(B(c.eq(c.get(c.val(v_binding_16),S("mode"))?,c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("CUSTOM_KEY_COMBO"))?))){{
let v_parts_20=Cell::new(U);
let v_key_21=Cell::new(U);
store(&v_parts_20,c.list(&[]));
{'v_loop_22: for elem in c.items(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MODIFIER_NAMES")?)?{c.step()?;let v_bit_23=Cell::new(U);
let v_name_24=Cell::new(U);let v_v_25=elem;store(&v_bit_23,c.get(v_v_25,S("bit"))?);store(&v_name_24,c.get(v_v_25,S("name"))?);'v_loop_22_next: {{

if c.truth(D((c.int({let left=c.get(c.val(v_binding_16),S("modifiers"))?;if left.nil(){D(0.0)}else{left}})&c.int(v_bit_23.get()))as f64)){let _=c.method(v_parts_20.get(),S("push"),&[v_name_24.get()])?;}
}}}}
store(&v_key_21,c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_CODE_NAMES")?,{let left=c.get(c.val(v_binding_16),S("key"))?;if left.nil(){D(0.0)}else{left}})?);
let _=c.method(v_parts_20.get(),S("push"),&[{let left=v_key_21.get();if left.nil(){c.concat(&[S("0x"),c.method({let left=c.get(c.val(v_binding_16),S("key"))?;if left.nil(){D(0.0)}else{left}},S("toString"),&[D(16.0)])?,S("")])}else{left}}])?;
return Ok(c.concat(&[S("Custom ("),c.method(v_parts_20.get(),S("join"),&[S("+")])?,S(")")]));
}}
if c.truth({let left=B(c.eq(c.get(c.val(v_binding_16),S("mode"))?,c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("MACROS_NO_DELAY"))?));if !c.truth(left){B(c.eq(c.get(c.val(v_binding_16),S("mode"))?,c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("MACROS_WITH_DELAY"))?))}else{left}}){{

return Ok(c.concat(&[S("Macro ("),c.method(c.global("Math"),S("round"),&[D(c.num({let left=c.get(c.val(v_binding_16),S("macroSize"))?;if left.nil(){D(0.0)}else{left}})/c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_EVENT_SIZE")?))])?,S(" events)")]));
}}
return Ok(U);
}
Ok(U)
}
// xiaomiMacroPackets @ 363
fn v_xiaomiMacroPackets_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_events_27=Cell::new(U);
store(&v_events_27,arg(args,0));
{
let v_packets_28=Cell::new(U);
store(&v_packets_28,c.list(&[]));
{let v_i_30=Cell::new(U);store(&v_i_30,D(0.0));'v_loop_29: while c.truth(B(c.cmp(v_i_30.get(),c.get(v_events_27.get(),S("length"))?)<0.0)){c.step()?;'v_loop_29_next: {{

let _=c.method(v_packets_28.get(),S("push"),&[c.method(v_events_27.get(),S("slice"),&[v_i_30.get(),c.add(v_i_30.get(),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_MAX_EVENTS_PER_PACKET")?)])?])?;
}}let _={let old=v_i_30.get();let new=c.add(old,c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_MAX_EVENTS_PER_PACKET")?);store(&v_i_30,new);new};}}
return Ok(v_packets_28.get());
}
Ok(U)
}
// request @ 373
fn v_request_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_32=Cell::new(U);
store(&v_bytes_32,c.list(args.get(0..).unwrap_or_default()));
{
let v_data_33=Cell::new(U);
store(&v_data_33,c.new_(c.global("Uint8Array"),&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_PACKET_SIZE")?])?);
let _=c.method(v_data_33.get(),S("set"),&[v_bytes_32.get()])?;
return Ok(v_data_33.get());
}
Ok(U)
}
// macroRequest @ 378
fn v_macroRequest_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_35=Cell::new(U);
store(&v_bytes_35,c.list(args.get(0..).unwrap_or_default()));
{
let v_data_36=Cell::new(U);
store(&v_data_36,c.new_(c.global("Uint8Array"),&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_PACKET_SIZE")?])?);
let _=c.method(v_data_36.get(),S("set"),&[v_bytes_35.get()])?;
return Ok(v_data_36.get());
}
Ok(U)
}
// callback @ 387
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_38=caps[0];
let v_name_40=caps[1];
let v_byte_43=Cell::new(U);
let v_i_44=Cell::new(U);
store(&v_byte_43,arg(args,0));
store(&v_i_44,arg(args,1));
{

if c.truth(B(!c.eq(c.get(c.val(v_data_38),v_i_44.get())?,v_byte_43.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.val(v_name_40),S(" reply has unexpected byte "),v_i_44.get(),S(": 0x"),c.method(c.method(c.get(c.val(v_data_38),v_i_44.get())?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(".")])])?);
}}
}
Ok(U)
}
// requirePrefix @ 383
fn v_requirePrefix_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_38=c.slot(U);
let v_expected_39=Cell::new(U);
let v_name_40=c.slot(U);
let v_minLength_41=Cell::new(U);
c.assign(v_data_38,arg(args,0));
store(&v_expected_39,arg(args,1));
c.assign(v_name_40,arg(args,2));
store(&v_minLength_41,arg(args,3));
{

if c.truth(B(c.cmp(c.get(c.val(v_data_38),S("length"))?,v_minLength_41.get())<0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.val(v_name_40),S(" reply is too short.")])])?);
}}
let _=c.method(v_expected_39.get(),S("forEach"),&[c.func(v_callback_42,false,Some(this),&[v_data_38,v_name_40])])?;
}
Ok(U)
}
// lightingZone @ 393
fn v_lightingZone_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_46=Cell::new(U);
store(&v_device_46,arg(args,0));
{

if c.truth(B(c.eq(v_device_46.get(),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_LIGHTING_DEVICES")?,S("TAIL"))?))){return Ok(S("TAIL"));}
if c.truth(B(c.eq(v_device_46.get(),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_LIGHTING_DEVICES")?,S("WHEEL"))?))){return Ok(S("WHEEL"));}
return Err(c.new_(c.global("RangeError"),&[S("Xiaomi lighting device must be 0 (tail) or 1 (wheel).")])?);
}
Ok(U)
}
// xiaomiHexColorToRgb @ 400
fn v_xiaomiHexColorToRgb_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_48=Cell::new(U);
store(&v_color_48,arg(args,0));
{
let v_match_49=Cell::new(U);
let v_value_50=Cell::new(U);
store(&v_match_49,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[c.method(v_color_48.get(),S("trim"),&[])?])?);
if c.truth(B(!c.truth(v_match_49.get()))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Xiaomi color must be \"#rrggbb\", got \""),v_color_48.get(),S("\".")])])?);}
store(&v_value_50,c.call(c.global("parseInt"),U,&[c.get(v_match_49.get(),D(1.0))?,D(16.0)])?);
return Ok(c.list(&[D((c.int(D((c.int(v_value_50.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_50.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_value_50.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// callback @ 408
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_n_55=Cell::new(U);
store(&v_n_55,arg(args,0));
Ok(c.method(c.method(v_n_55.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// xiaomiRgbToHexColor @ 407
fn v_xiaomiRgbToHexColor_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rgb_52=Cell::new(U);
store(&v_rgb_52,arg(args,0));
{
let v_hex_53=Cell::new(U);
store(&v_hex_53,c.func(v_callback_54,false,Some(this),&[]));
return Ok(c.concat(&[S("#"),c.call(v_hex_53.get(),U,&[c.get(v_rgb_52.get(),D(0.0))?])?,S(""),c.call(v_hex_53.get(),U,&[c.get(v_rgb_52.get(),D(1.0))?])?,S(""),c.call(v_hex_53.get(),U,&[c.get(v_rgb_52.get(),D(2.0))?])?,S("")]));
}
Ok(U)
}
// xiaomiReadLightingRequest @ 414
fn v_xiaomiReadLightingRequest_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_57=Cell::new(U);
store(&v_device_57,arg(args,0));
{

let _=c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"lightingZone")?,U,&[v_device_57.get()])?;
return Ok(c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"request")?,U,&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_HEADER")?,D(160.0),v_device_57.get()])?);
}
Ok(U)
}
// xiaomiReadBatteryRequest @ 418
fn v_xiaomiReadBatteryRequest_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"request")?,U,&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_HEADER")?,D(144.0)])?);
}
Ok(U)
}
// xiaomiReadPollingRequest @ 421
fn v_xiaomiReadPollingRequest_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"request")?,U,&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_HEADER")?,D(196.0)])?);
}
Ok(U)
}
// xiaomiReadDpiRequest @ 424
fn v_xiaomiReadDpiRequest_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"request")?,U,&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_HEADER")?,D(194.0)])?);
}
Ok(U)
}
// xiaomiReadBindingRequest @ 427
fn v_xiaomiReadBindingRequest_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_62=Cell::new(U);
store(&v_button_62,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_button_62.get()])?));if !c.truth(left){B(c.cmp(v_button_62.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_button_62.get(),D(7.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Xiaomi button must be 0-7.")])?);
}}
return Ok(c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"request")?,U,&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_HEADER")?,D(176.0),v_button_62.get()])?);
}
Ok(U)
}
// xiaomiWriteLightingRequest @ 436
fn v_xiaomiWriteLightingRequest_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_64=Cell::new(U);
let v_effect_65=Cell::new(U);
let v_speed_66=Cell::new(U);
let v_rgb_67=Cell::new(U);
store(&v_device_64,arg(args,0));
store(&v_effect_65,arg(args,1));
store(&v_speed_66,arg(args,2));
store(&v_rgb_67,arg(args,3));
{
let v_zone_68=Cell::new(U);
store(&v_zone_68,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"lightingZone")?,U,&[v_device_64.get()])?);
if c.truth(B(!c.truth(c.method(c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_EFFECTS_BY_DEVICE")?,v_zone_68.get())?,S("includes"),&[v_effect_65.get()])?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Xiaomi effect "),v_effect_65.get(),S(" is not supported for the "),c.method(v_zone_68.get(),S("toLowerCase"),&[])?,S(" zone.")])])?);
}}
if c.truth(B(!c.truth(c.method(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_SPEEDS")?,S("includes"),&[v_speed_66.get()])?))){{

return Err(c.new_(c.global("RangeError"),&[S("Xiaomi lighting speed must be 1-8.")])?);
}}
return Ok(c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"request")?,U,&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_HEADER")?,D(161.0),v_device_64.get(),c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiEffectToWire")?,U,&[v_effect_65.get()])?,v_speed_66.get(),D(8.0),D(8.0),c.get(v_rgb_67.get(),D(0.0))?,c.get(v_rgb_67.get(),D(1.0))?,c.get(v_rgb_67.get(),D(2.0))?])?);
}
Ok(U)
}
// xiaomiWritePollingRequest @ 446
fn v_xiaomiWritePollingRequest_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_70=Cell::new(U);
store(&v_hz_70,arg(args,0));
{

return Ok(c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"request")?,U,&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_HEADER")?,D(195.0),c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiPollingRateToWire")?,U,&[v_hz_70.get()])?])?);
}
Ok(U)
}
// xiaomiWriteDpiRequest @ 449
fn v_xiaomiWriteDpiRequest_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_levels_72=Cell::new(U);
let v_active_73=Cell::new(U);
store(&v_levels_72,arg(args,0));
store(&v_active_73,arg(args,1));
{
let v_bytes_74=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_levels_72.get(),S("length"))?,c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_DPI_LEVELS")?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Xiaomi DPI needs exactly "),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_DPI_LEVELS")?,S(" levels.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_active_73.get()])?));if !c.truth(left){B(c.cmp(v_active_73.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_active_73.get(),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_DPI_LEVELS")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Xiaomi active DPI level must be 0-"),D(c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_DPI_LEVELS")?)-c.num(D(1.0))),S(".")])])?);
}}
store(&v_bytes_74,c.list(&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_HEADER")?,D(193.0)]));
{'v_loop_75: for elem in c.items(v_levels_72.get())?{c.step()?;let v_level_76=Cell::new(U);store(&v_level_76,elem);'v_loop_75_next: {let _=c.method(v_bytes_74.get(),S("push"),&[c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiDpiToWire")?,U,&[v_level_76.get()])?])?;}}}
let _=c.method(v_bytes_74.get(),S("push"),&[v_active_73.get(),D(0.0),D(5.0)])?;
return Ok(c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"request")?,U,&{let mut v_v_77=Vec::new();v_v_77.extend(c.items(v_bytes_74.get())?);v_v_77})?);
}
Ok(U)
}
// xiaomiWriteBindingRequest @ 462
fn v_xiaomiWriteBindingRequest_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_79=Cell::new(U);
let v_combo_80=Cell::new(U);
let v_modifiers_81=Cell::new(U);
let v_key_82=Cell::new(U);
store(&v_button_79,arg(args,0));
store(&v_combo_80,arg(args,1));
store(&v_modifiers_81,arg(args,2));
store(&v_key_82,arg(args,3));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_button_79.get()])?));if !c.truth(left){B(c.cmp(v_button_79.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_button_79.get(),D(7.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Xiaomi button must be 0-7.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_combo_80.get()])?));if !c.truth(left){B(c.cmp(v_combo_80.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_combo_80.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Xiaomi binding combo must fit in 16 bits.")])?);
}}
return Ok(c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"request")?,U,&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_HEADER")?,D(177.0),v_button_79.get(),D((c.int(v_combo_80.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_combo_80.get())&c.int(D(255.0)))as f64),v_modifiers_81.get(),v_key_82.get()])?);
}
Ok(U)
}
// xiaomiDecodeLighting @ 471
fn v_xiaomiDecodeLighting_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_84=Cell::new(U);
store(&v_data_84,arg(args,0));
{

let _=c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"requirePrefix")?,U,&[v_data_84.get(),c.list(&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_HEADER")?,D(160.0)]),S("Xiaomi lighting"),D(11.0)])?;
return Ok(c.obj(&[(S("effect"),c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiEffectFromWire")?,U,&[c.get(v_data_84.get(),D(4.0))?])?),
(S("speed"),c.get(v_data_84.get(),D(5.0))?),
(S("color"),c.list(&[c.get(v_data_84.get(),D(8.0))?,c.get(v_data_84.get(),D(9.0))?,c.get(v_data_84.get(),D(10.0))?]))]));
}
Ok(U)
}
// xiaomiDecodeBattery @ 479
fn v_xiaomiDecodeBattery_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_86=Cell::new(U);
store(&v_data_86,arg(args,0));
{

let _=c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"requirePrefix")?,U,&[v_data_86.get(),c.list(&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_HEADER")?,D(144.0)]),S("Xiaomi battery"),D(4.0)])?;
return Ok(c.get(v_data_86.get(),D(3.0))?);
}
Ok(U)
}
// xiaomiDecodePolling @ 483
fn v_xiaomiDecodePolling_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_88=Cell::new(U);
store(&v_data_88,arg(args,0));
{

let _=c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"requirePrefix")?,U,&[v_data_88.get(),c.list(&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_HEADER")?,D(196.0)]),S("Xiaomi polling"),D(4.0)])?;
return Ok(c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiPollingRateFromWire")?,U,&[c.get(v_data_88.get(),D(3.0))?])?);
}
Ok(U)
}
// callback @ 489
fn v_callback_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_90=caps[0];
let v___94=Cell::new(U);
let v_i_95=Cell::new(U);
store(&v___94,arg(args,0));
store(&v_i_95,arg(args,1));
Ok(c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiDpiFromWire")?,U,&[c.get(c.val(v_data_90),c.add(D(3.0),v_i_95.get()))?])?)
}
// xiaomiDecodeDpi @ 487
fn v_xiaomiDecodeDpi_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_90=c.slot(U);
c.assign(v_data_90,arg(args,0));
{
let v_levels_91=Cell::new(U);
let v_active_92=Cell::new(U);
let _=c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"requirePrefix")?,U,&[c.val(v_data_90),c.list(&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_HEADER")?,D(194.0)]),S("Xiaomi DPI"),D(9.0)])?;
store(&v_levels_91,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_DPI_LEVELS")?)]),c.func(v_callback_93,false,Some(this),&[v_data_90])])?);
store(&v_active_92,c.get(c.val(v_data_90),D(8.0))?);
if c.truth(B(c.cmp(v_active_92.get(),D(c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_DPI_LEVELS")?)-c.num(D(1.0))))>0.0)){let _={store(&v_active_92,D(c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_DPI_LEVELS")?)-c.num(D(1.0))))};}
return Ok(c.obj(&[(S("levels"),v_levels_91.get()),
(S("active"),v_active_92.get())]));
}
Ok(U)
}
// xiaomiDecodeBinding @ 495
fn v_xiaomiDecodeBinding_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_97=Cell::new(U);
store(&v_data_97,arg(args,0));
{
let v_mode_98=Cell::new(U);
let v_result_99=Cell::new(U);
let _=c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"requirePrefix")?,U,&[v_data_97.get(),c.list(&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_HEADER")?,D(176.0)]),S("Xiaomi binding"),D(8.0)])?;
store(&v_mode_98,D((c.int(D((c.int(c.get(v_data_97.get(),D(4.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_data_97.get(),D(5.0))?))as f64));
store(&v_result_99,c.obj(&[(S("mode"),v_mode_98.get())]));
if c.truth({let left=B(c.eq(v_mode_98.get(),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("MACROS_NO_DELAY"))?));if !c.truth(left){B(c.eq(v_mode_98.get(),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("MACROS_WITH_DELAY"))?))}else{left}}){{
let v_size_100=Cell::new(U);
store(&v_size_100,D((c.int(D((c.int(c.get(v_data_97.get(),D(6.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_data_97.get(),D(7.0))?))as f64));
let _={let obj=v_result_99.get();let key=S("macroSize");c.set(obj,key,{if c.truth(B(c.cmp(v_size_100.get(),D(32768.0))>=0.0)){D(c.num(v_size_100.get())-c.num(D(65536.0)))}else{v_size_100.get()}})?};
}}else{if c.truth(B(c.eq(v_mode_98.get(),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("CUSTOM_KEY_COMBO"))?))){{

let _={let obj=v_result_99.get();let key=S("modifiers");c.set(obj,key,c.get(v_data_97.get(),D(6.0))?)?};
let _={let obj=v_result_99.get();let key=S("key");c.set(obj,key,c.get(v_data_97.get(),D(7.0))?)?};
}}}
return Ok(v_result_99.get());
}
Ok(U)
}
// xiaomiReadMacroRequest @ 521
fn v_xiaomiReadMacroRequest_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_offset_102=Cell::new(U);
let v_chunkSize_103=Cell::new(U);
store(&v_offset_102,arg(args,0));
store(&v_chunkSize_103,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_offset_102.get()])?));if !c.truth(left){B(c.cmp(v_offset_102.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_offset_102.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Xiaomi macro offset must be a 16-bit integer")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_chunkSize_103.get()])?));if !c.truth(left){B(c.cmp(v_chunkSize_103.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_chunkSize_103.get(),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_MAX_EVENT_BYTES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Xiaomi macro chunk size must be 0.."),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_MAX_EVENT_BYTES")?,S("")])])?);
}}
return Ok(c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"macroRequest")?,U,&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_REPORT_ID")?,D(240.0),D(13.0),v_chunkSize_103.get(),D(0.0),D(0.0),D((c.int(D((c.int(v_offset_102.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_offset_102.get())&c.int(D(255.0)))as f64)])?);
}
Ok(U)
}
// callback @ 544
fn v_callback_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_107=caps[0];
let v_event_109=Cell::new(U);
let v_i_110=Cell::new(U);
store(&v_event_109,arg(args,0));
store(&v_i_110,arg(args,1));
{
let v_pos_111=Cell::new(U);
store(&v_pos_111,c.add(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_HEADER_LENGTH")?,D(c.num(v_i_110.get())*c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_EVENT_SIZE")?))));
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_event_109.get(),S("key"))?])?));if !c.truth(left){B(c.cmp(c.get(v_event_109.get(),S("key"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_event_109.get(),S("key"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Xiaomi macro key must be a byte")])?);
}}
if c.truth({let left=B(!c.eq(c.get(v_event_109.get(),S("state"))?,D(0.0)));if c.truth(left){B(!c.eq(c.get(v_event_109.get(),S("state"))?,D(1.0)))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Xiaomi macro state must be 0 (pressed) or 1 (released)")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_event_109.get(),S("delayMs"))?])?));if !c.truth(left){B(c.cmp(c.get(v_event_109.get(),S("delayMs"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_event_109.get(),S("delayMs"))?,D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Xiaomi macro delay must be a 16-bit integer")])?);
}}
let _={let obj=c.val(v_data_107);let key=v_pos_111.get();c.set(obj,key,c.get(v_event_109.get(),S("key"))?)?};
let _={let obj=c.val(v_data_107);let key=c.add(v_pos_111.get(),D(1.0));c.set(obj,key,c.get(v_event_109.get(),S("state"))?)?};
let _={let obj=c.val(v_data_107);let key=c.add(v_pos_111.get(),D(2.0));c.set(obj,key,D((c.int(D((c.int(c.get(v_event_109.get(),S("delayMs"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_data_107);let key=c.add(v_pos_111.get(),D(3.0));c.set(obj,key,D((c.int(c.get(v_event_109.get(),S("delayMs"))?)&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// xiaomiWriteMacroRequest @ 536
fn v_xiaomiWriteMacroRequest_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_offset_105=Cell::new(U);
let v_events_106=Cell::new(U);
store(&v_offset_105,arg(args,0));
store(&v_events_106,arg(args,1));
{
let v_data_107=c.slot(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_offset_105.get()])?));if !c.truth(left){B(c.cmp(v_offset_105.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_offset_105.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Xiaomi macro offset must be a 16-bit integer")])?);
}}
if c.truth(B(c.cmp(c.get(v_events_106.get(),S("length"))?,c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_MAX_EVENTS_PER_PACKET")?)>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("A Xiaomi macro packet holds at most "),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_MAX_EVENTS_PER_PACKET")?,S(" events")])])?);
}}
c.assign(v_data_107,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"macroRequest")?,U,&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_REPORT_ID")?,D(241.0),D(13.0),D(c.num(c.get(v_events_106.get(),S("length"))?)*c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_EVENT_SIZE")?)),D(0.0),D(0.0),D((c.int(D((c.int(v_offset_105.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_offset_105.get())&c.int(D(255.0)))as f64)])?);
let _=c.method(v_events_106.get(),S("forEach"),&[c.func(v_callback_108,false,Some(this),&[v_data_107])])?;
return Ok(c.val(v_data_107));
}
Ok(U)
}
// xiaomiDecodeMacroChunk @ 567
fn v_xiaomiDecodeMacroChunk_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_113=Cell::new(U);
store(&v_data_113,arg(args,0));
{
let v_packetSize_114=Cell::new(U);
let v_count_115=Cell::new(U);
let v_events_116=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_data_113.get(),S("length"))?,c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_PACKET_SIZE")?)<0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Xiaomi macro reply must be "),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_PACKET_SIZE")?,S(" bytes, got "),c.get(v_data_113.get(),S("length"))?,S("")])])?);
}}
if c.truth({let left={let left=B(!c.eq(c.get(v_data_113.get(),D(0.0))?,c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_REPORT_ID")?));if !c.truth(left){B(!c.eq(c.get(v_data_113.get(),D(1.0))?,D(240.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_data_113.get(),D(2.0))?,D(13.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Xiaomi macro reply has an unexpected header")])?);
}}
store(&v_packetSize_114,c.get(v_data_113.get(),D(3.0))?);
if c.truth(B(c.cmp(v_packetSize_114.get(),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_EVENT_SIZE")?)<0.0)){{

return Ok(c.obj(&[(S("packetSize"),v_packetSize_114.get()),
(S("events"),c.list(&[]))]));
}}
store(&v_count_115,c.method(c.global("Math"),S("min"),&[D(c.num(v_packetSize_114.get())/c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_EVENT_SIZE")?)),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_MAX_EVENTS_PER_PACKET")?])?);
store(&v_events_116,c.list(&[]));
{let v_i_118=Cell::new(U);store(&v_i_118,D(0.0));'v_loop_117: while c.truth(B(c.cmp(v_i_118.get(),v_count_115.get())<0.0)){c.step()?;'v_loop_117_next: {{
let v_pos_119=Cell::new(U);
store(&v_pos_119,c.add(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_HEADER_LENGTH")?,D(c.num(v_i_118.get())*c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_EVENT_SIZE")?))));
let _=c.method(v_events_116.get(),S("push"),&[c.obj(&[(S("key"),c.get(v_data_113.get(),v_pos_119.get())?),
(S("state"),{if c.truth(B(c.eq(c.get(v_data_113.get(),c.add(v_pos_119.get(),D(1.0)))?,D(1.0)))){D(1.0)}else{D(0.0)}}),
(S("delayMs"),D((c.int(D((c.int(c.get(v_data_113.get(),c.add(v_pos_119.get(),D(2.0)))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_data_113.get(),c.add(v_pos_119.get(),D(3.0)))?))as f64))])])?;
}}let _={let old=v_i_118.get();let new=c.add(old,D(1.0));store(&v_i_118,new);old};}}
return Ok(c.obj(&[(S("packetSize"),v_packetSize_114.get()),
(S("events"),v_events_116.get())]));
}
Ok(U)
}
// callback @ 313
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_121=Cell::new(U);
let v_code_122=Cell::new(U);
let v_v_123=arg(args,0);store(&v_name_121,c.get(v_v_123,D(0.0))?);store(&v_code_122,c.get(v_v_123,D(1.0))?);
Ok(c.list(&[v_code_122.get(),c.method(v_name_121.get(),S("replace"),&[c.pattern("_","g"),S(" ")])?]))
}
