// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// ksnake/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_ksnake_index","isNoirM2NexDevice",c.func(v_isNoirM2NexDevice_1,false,None,&[]));
c.define("m_ksnake_index","isAjazzAj139V2McDevice",c.func(v_isAjazzAj139V2McDevice_4,false,None,&[]));
c.define("m_ksnake_index","ksnakeIsValidDpi",c.func(v_ksnakeIsValidDpi_7,false,None,&[]));
c.define("m_ksnake_index","ksnakeDecodeLightMode",c.func(v_ksnakeDecodeLightMode_9,false,None,&[]));
c.define("m_ksnake_index","ksnakeEncodeLightMode",c.func(v_ksnakeEncodeLightMode_11,false,None,&[]));
c.define("m_ksnake_index","ksnakeEncodePollingRate",c.func(v_ksnakeEncodePollingRate_14,false,None,&[]));
c.define("m_ksnake_index","ksnakeDecodePollingRate",c.func(v_ksnakeDecodePollingRate_17,false,None,&[]));
c.define("m_ksnake_index","ksnakeDecodeLiftOff",c.func(v_ksnakeDecodeLiftOff_19,false,None,&[]));
c.define("m_ksnake_index","ksnakeEncodeLiftOff",c.func(v_ksnakeEncodeLiftOff_21,false,None,&[]));
c.define("m_ksnake_index","le16",c.func(v_le16_23,false,None,&[]));
c.define("m_ksnake_index","ksnakeGetVersionRequest",c.func(v_ksnakeGetVersionRequest_26,false,None,&[]));
c.define("m_ksnake_index","ksnakeDecodeVersion",c.func(v_ksnakeDecodeVersion_28,false,None,&[]));
c.define("m_ksnake_index","ksnakeGetBatteryRequest",c.func(v_ksnakeGetBatteryRequest_36,false,None,&[]));
c.define("m_ksnake_index","ksnakeEncodeSetLightMode",c.func(v_ksnakeEncodeSetLightMode_41,false,None,&[]));
c.define("m_ksnake_index","ksnakeDecodeBattery",c.func(v_ksnakeDecodeBattery_44,false,None,&[]));
c.define("m_ksnake_index","ksnakeGetConfigRequest",c.func(v_ksnakeGetConfigRequest_46,false,None,&[]));
c.define("m_ksnake_index","ksnakeDecodeConfig",c.func(v_ksnakeDecodeConfig_51,false,None,&[]));
c.define("m_ksnake_index","ksnakeEncodeSetConfig",c.func(v_ksnakeEncodeSetConfig_57,false,None,&[]));
c.define("m_ksnake_index","ksnakeIsKnownKeyType",c.func(v_ksnakeIsKnownKeyType_68,false,None,&[]));
c.define("m_ksnake_index","ksnakeBindingLabel",c.func(v_ksnakeBindingLabel_70,false,None,&[]));
c.define("m_ksnake_index","ksnakeFindButtonAction",c.func(v_ksnakeFindButtonAction_75,false,None,&[]));
c.define("m_ksnake_index","assertMacroOffset",c.func(v_assertMacroOffset_80,false,None,&[]));
c.define("m_ksnake_index","assertMacroChunk",c.func(v_assertMacroChunk_82,false,None,&[]));
c.define("m_ksnake_index","writeLe16",c.func(v_writeLe16_85,false,None,&[]));
c.define("m_ksnake_index","ksnakeGetMacroChunkRequest",c.func(v_ksnakeGetMacroChunkRequest_89,false,None,&[]));
c.define("m_ksnake_index","ksnakeDecodeMacroChunk",c.func(v_ksnakeDecodeMacroChunk_93,false,None,&[]));
c.define("m_ksnake_index","ksnakeEncodeMacroChunk",c.func(v_ksnakeEncodeMacroChunk_96,false,None,&[]));
c.define("m_ksnake_index","ksnakeEncodeMacroCommit",c.func(v_ksnakeEncodeMacroCommit_100,false,None,&[]));
c.define("m_ksnake_index","ksnakeResetMacroRequest",c.func(v_ksnakeResetMacroRequest_102,false,None,&[]));
c.define("m_ksnake_index","macroStepFlags",c.func(v_macroStepFlags_104,false,None,&[]));
c.define("m_ksnake_index","ksnakeEncodeMacroData",c.func(v_ksnakeEncodeMacroData_108,false,None,&[]));
c.define("m_ksnake_index","ksnakeDecodeMacroData",c.func(v_ksnakeDecodeMacroData_121,false,None,&[]));
c.define("m_ksnake_index","ksnakeKeysLookPlausible",c.func(v_ksnakeKeysLookPlausible_136,false,None,&[]));
c.define("m_ksnake_index","ksnakeGetKeysRequest",c.func(v_ksnakeGetKeysRequest_140,false,None,&[]));
c.define("m_ksnake_index","ksnakeDecodeKeys",c.func(v_ksnakeDecodeKeys_142,false,None,&[]));
c.define("m_ksnake_index","ksnakeEncodeSetKeys",c.func(v_ksnakeEncodeSetKeys_147,false,None,&[]));
c.define("m_ksnake_index","KSNAKE_USB_VENDOR_ID",D(43172.0));
c.define("m_ksnake_index","KSNAKE_DONGLE_VENDOR_ID",D(43173.0));
c.define("m_ksnake_index","KSNAKE_PRODUCT_ID",D(8789.0));
c.define("m_ksnake_index","KSNAKE_USAGE_PAGE",D(65281.0));
c.define("m_ksnake_index","KSNAKE_USAGE",D(16.0));
c.define("m_ksnake_index","NOIR_M2_NEX_BRAND",S("Noir Gear"));
c.define("m_ksnake_index","NOIR_M2_NEX_MODEL",S("M2-NEX"));
c.define("m_ksnake_index","AJAZZ_AJ139_V2_MC_BRAND",S("AJAZZ"));
c.define("m_ksnake_index","AJAZZ_AJ139_V2_MC_MODEL",S("AJ139 V2 MC"));
c.define("m_ksnake_index","KSNAKE_REPORT_ID",D(0.0));
c.define("m_ksnake_index","KSNAKE_MAGIC",D(85.0));
c.define("m_ksnake_index","KSNAKE_REPORT_SIZE",D(64.0));
c.define("m_ksnake_index","KSNAKE_DPI_MIN",D(200.0));
c.define("m_ksnake_index","KSNAKE_DPI_MAX",D(12000.0));
c.define("m_ksnake_index","KSNAKE_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_PRODUCT_ID")?,c.obj(&[(S("model"),S("X11")),
(S("wireless"),B(true)),
(S("verified"),B(false))])])])])?);
c.define("m_ksnake_index","CMD",c.obj(&[(S("GET_VERSION"),D(3.0)),
(S("GET_KEYS"),D(8.0)),
(S("SET_KEYS"),D(9.0)),
(S("GET_CONFIG"),D(14.0)),
(S("SET_CONFIG"),D(15.0)),
(S("SET_LIGHT"),D(33.0)),
(S("GET_BATTERY"),D(48.0))]));
c.define("m_ksnake_index","KSNAKE_MACRO_REPORT_ID",D(6.0));
c.define("m_ksnake_index","KSNAKE_MACRO_SLOT_COUNT",D(32.0));
c.define("m_ksnake_index","KSNAKE_MACRO_BYTES",D(4096.0));
c.define("m_ksnake_index","KSNAKE_MACRO_CHUNK_BYTES",D(56.0));
c.define("m_ksnake_index","KSNAKE_MACRO_POINTER_BYTES",D(c.num(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_SLOT_COUNT")?)*c.num(D(2.0))));
c.define("m_ksnake_index","KSNAKE_MACRO_HEADER_BYTES",c.add(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_POINTER_BYTES")?,D(4.0)));
c.define("m_ksnake_index","GET_CONFIG_TAIL",c.list(&[D(165.0),D(11.0),D(47.0),D(1.0),D(1.0),D(0.0),D(0.0),D(0.0)]));
c.define("m_ksnake_index","SET_CONFIG_HEAD",c.list(&[D(174.0),D(10.0),D(47.0),D(1.0),D(1.0),D(0.0),D(0.0)]));
c.define("m_ksnake_index","GET_BATTERY_TAIL",c.list(&[D(165.0),D(11.0),D(46.0),D(1.0),D(1.0),D(0.0),D(0.0),D(0.0)]));
c.define("m_ksnake_index","KSNAKE_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_ksnake_index","KSNAKE_SLEEP_OPTIONS",c.list(&[D(60.0),D(180.0),D(300.0),D(600.0),D(1200.0),D(1800.0),D(3600.0)]));
c.define("m_ksnake_index","KSNAKE_LIGHT_MODE_LABELS",c.list(&[S("Off"),S("Wave"),S("Neon"),S("Cycling Flash"),S("YOYO Ball"),S("Single Flash"),S("Breathing Loop")]));
c.define("m_ksnake_index","KSNAKE_DEFAULT_CONFIG",c.literal("{\"lightMode\":2,\"reportRate\":3,\"dpiIndex\":2,\"dpiCount\":6,\"stages\":[800,1200,1600,3200,5000,12000],\"scrollFlag\":0,\"lodValue\":1,\"sensorFlag\":53,\"keyRespond\":2,\"sleepLight\":10,\"highspeedMode\":0,\"wakeupFlag\":1,\"moveLightFlag\":1}")?);
c.define("m_ksnake_index","KSNAKE_BUTTON_NAMES",c.list(&[S("Left"),S("Right"),S("Middle"),S("Forward"),S("Backward"),S("Scroll up"),S("Scroll down")]));
c.define("m_ksnake_index","KSNAKE_BUTTON_WIRE_INDICES",c.list(&[D(0.0),D(1.0),D(2.0),D(4.0),D(3.0),D(6.0),D(7.0)]));
c.define("m_ksnake_index","KSNAKE_FIXED_DPI_BINDING",c.obj(&[(S("type"),D(33.0)),
(S("code1"),D(85.0)),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))]));
c.define("m_ksnake_index","KSNAKE_KEY_TYPE",c.obj(&[(S("keyboard"),D(16.0)),
(S("mouse"),D(32.0)),
(S("special"),D(33.0)),
(S("media"),D(48.0)),
(S("macro"),D(112.0)),
(S("control"),D(240.0))]));
c.define("m_ksnake_index","KSNAKE_BUTTON_ACTIONS",c.list(&{let mut v_v_169=Vec::new();v_v_169.push(c.obj(&[(S("label"),S("Escape")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(41.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Tab")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(43.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Caps Lock")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(57.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Enter")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(40.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Space")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(44.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Backspace")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(42.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Insert")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(73.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Delete")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(76.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Home")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(74.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("End")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(77.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Page Up")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(75.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Page Down")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(78.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Left Arrow")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(80.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Right Arrow")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(79.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Up Arrow")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(82.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Down Arrow")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(81.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("F1")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(58.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("F2")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(59.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("F3")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(60.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("F4")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(61.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("F5")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(62.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("F6")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(63.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("F7")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(64.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("F8")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(65.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("F9")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(66.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("F10")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(67.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("F11")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(68.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("F12")),
(S("type"),D(16.0)),
(S("code1"),D(0.0)),
(S("code2"),D(69.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Left click")),
(S("type"),D(32.0)),
(S("code1"),D(1.0)),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Right click")),
(S("type"),D(32.0)),
(S("code1"),D(2.0)),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Middle click")),
(S("type"),D(32.0)),
(S("code1"),D(4.0)),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Backward")),
(S("type"),D(32.0)),
(S("code1"),D(8.0)),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Forward")),
(S("type"),D(32.0)),
(S("code1"),D(16.0)),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Disabled")),
(S("type"),D(32.0)),
(S("code1"),D(0.0)),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("DPI loop")),
(S("type"),D(33.0)),
(S("code1"),D(85.0)),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("DPI +")),
(S("type"),D(240.0)),
(S("code1"),D(1.0)),
(S("code2"),D(1.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("DPI -")),
(S("type"),D(240.0)),
(S("code1"),D(1.0)),
(S("code2"),D(2.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Report Rate +")),
(S("type"),D(240.0)),
(S("code1"),D(2.0)),
(S("code2"),D(1.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Scroll up")),
(S("type"),D(33.0)),
(S("code1"),D(56.0)),
(S("code2"),D(1.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Scroll down")),
(S("type"),D(33.0)),
(S("code1"),D(56.0)),
(S("code2"),D(255.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Volume +")),
(S("type"),D(48.0)),
(S("code1"),D(233.0)),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Volume −")),
(S("type"),D(48.0)),
(S("code1"),D(234.0)),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Mute")),
(S("type"),D(48.0)),
(S("code1"),D(226.0)),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Play/Pause")),
(S("type"),D(48.0)),
(S("code1"),D(205.0)),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Stop")),
(S("type"),D(48.0)),
(S("code1"),D(183.0)),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Prev track")),
(S("type"),D(48.0)),
(S("code1"),D(182.0)),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Next track")),
(S("type"),D(48.0)),
(S("code1"),D(181.0)),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Multimedia")),
(S("type"),D(48.0)),
(S("code1"),D(131.0)),
(S("code2"),D(1.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Homepage")),
(S("type"),D(48.0)),
(S("code1"),D(35.0)),
(S("code2"),D(2.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Web refresh")),
(S("type"),D(48.0)),
(S("code1"),D(39.0)),
(S("code2"),D(2.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Web stop")),
(S("type"),D(48.0)),
(S("code1"),D(38.0)),
(S("code2"),D(2.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Web forward")),
(S("type"),D(48.0)),
(S("code1"),D(37.0)),
(S("code2"),D(2.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Web backward")),
(S("type"),D(48.0)),
(S("code1"),D(36.0)),
(S("code2"),D(2.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Web favorites")),
(S("type"),D(48.0)),
(S("code1"),D(42.0)),
(S("code2"),D(2.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Web search")),
(S("type"),D(48.0)),
(S("code1"),D(33.0)),
(S("code2"),D(2.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Calculator")),
(S("type"),D(48.0)),
(S("code1"),D(146.0)),
(S("code2"),D(1.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("My Computer")),
(S("type"),D(48.0)),
(S("code1"),D(148.0)),
(S("code2"),D(1.0)),
(S("code3"),D(0.0))]));v_v_169.push(c.obj(&[(S("label"),S("Mail")),
(S("type"),D(48.0)),
(S("code1"),D(138.0)),
(S("code2"),D(1.0)),
(S("code3"),D(0.0))]));v_v_169.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_SLOT_COUNT")?)]),c.func(v_callback_170,false,Some(this),&[])])?)?);v_v_169}));
Ok(U)
}
// isNoirM2NexDevice @ 29
fn v_isNoirM2NexDevice_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{
let v_compactName_3=Cell::new(U);
store(&v_compactName_3,c.method(c.method(c.method({let left=c.get(v_device_2.get(),S("productName"))?;if left.nil(){S("")}else{left}},S("trim"),&[])?,S("toLowerCase"),&[])?,S("replace"),&[c.pattern("[\\s_-]+","g"),S("")])?);
return Ok(B(c.eq(v_compactName_3.get(),S("m2nex"))));
}
Ok(U)
}
// isAjazzAj139V2McDevice @ 40
fn v_isAjazzAj139V2McDevice_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_5=Cell::new(U);
store(&v_device_5,arg(args,0));
{
let v_compactName_6=Cell::new(U);
store(&v_compactName_6,c.method(c.method(c.method({let left=c.get(v_device_5.get(),S("productName"))?;if left.nil(){S("")}else{left}},S("trim"),&[])?,S("toLowerCase"),&[])?,S("replace"),&[c.pattern("[\\s_-]+","g"),S("")])?);
return Ok({let left=B(c.eq(v_compactName_6.get(),S("ajazzaj139v2mc")));if !c.truth(left){B(c.eq(v_compactName_6.get(),S("aj139v2mc")))}else{left}});
}
Ok(U)
}
// ksnakeIsValidDpi @ 52
fn v_ksnakeIsValidDpi_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_8=Cell::new(U);
store(&v_dpi_8,arg(args,0));
{

return Ok({let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_dpi_8.get()])?;if c.truth(left){B(c.cmp(v_dpi_8.get(),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_DPI_MIN")?)>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_dpi_8.get(),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_DPI_MAX")?)<=0.0)}else{left}});
}
Ok(U)
}
// ksnakeDecodeLightMode @ 98
fn v_ksnakeDecodeLightMode_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_10=Cell::new(U);
store(&v_value_10,arg(args,0));
{

return Ok({if c.truth({let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_value_10.get()])?;if c.truth(left){B(c.cmp(v_value_10.get(),D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_value_10.get(),c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_LIGHT_MODE_LABELS")?,S("length"))?)<0.0)}else{left}}){c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_LIGHT_MODE_LABELS")?,v_value_10.get())?}else{Null}});
}
Ok(U)
}
// ksnakeEncodeLightMode @ 103
fn v_ksnakeEncodeLightMode_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_12=Cell::new(U);
store(&v_mode_12,arg(args,0));
{
let v_value_13=Cell::new(U);
store(&v_value_13,c.method(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_LIGHT_MODE_LABELS")?,S("indexOf"),&[v_mode_12.get()])?);
return Ok({if c.truth(B(c.cmp(v_value_13.get(),D(0.0))<0.0)){Null}else{v_value_13.get()}});
}
Ok(U)
}
// ksnakeEncodePollingRate @ 107
fn v_ksnakeEncodePollingRate_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_15=Cell::new(U);
store(&v_hz_15,arg(args,0));
{
let v_index_16=Cell::new(U);
store(&v_index_16,c.method(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_POLLING_RATES")?,S("indexOf"),&[v_hz_15.get()])?);
return Ok({if c.truth(B(c.eq(v_index_16.get(),D(-c.num(D(1.0)))))){Null}else{v_index_16.get()}});
}
Ok(U)
}
// ksnakeDecodePollingRate @ 111
fn v_ksnakeDecodePollingRate_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_18=Cell::new(U);
store(&v_index_18,arg(args,0));
{

return Ok({if c.truth({let left=B(c.cmp(v_index_18.get(),D(0.0))>=0.0);if c.truth(left){B(c.cmp(v_index_18.get(),c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_POLLING_RATES")?,S("length"))?)<0.0)}else{left}}){c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_POLLING_RATES")?,v_index_18.get())?}else{Null}});
}
Ok(U)
}
// ksnakeDecodeLiftOff @ 119
fn v_ksnakeDecodeLiftOff_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_20=Cell::new(U);
store(&v_value_20,arg(args,0));
{

if c.truth(B(c.eq(v_value_20.get(),D(1.0)))){return Ok(S("Low"));}
if c.truth(B(c.eq(v_value_20.get(),D(2.0)))){return Ok(S("High"));}
return Ok(Null);
}
Ok(U)
}
// ksnakeEncodeLiftOff @ 126
fn v_ksnakeEncodeLiftOff_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_22=Cell::new(U);
store(&v_level_22,arg(args,0));
{

if c.truth(B(c.eq(v_level_22.get(),S("Low")))){return Ok(D(1.0));}
if c.truth(B(c.eq(v_level_22.get(),S("High")))){return Ok(D(2.0));}
return Ok(Null);
}
Ok(U)
}
// le16 @ 149
fn v_le16_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lo_24=Cell::new(U);
let v_hi_25=Cell::new(U);
store(&v_lo_24,arg(args,0));
store(&v_hi_25,arg(args,1));
{

return Ok(D((c.int(D((c.int(D((c.int(v_hi_25.get())&c.int(D(255.0)))as f64))<<(c.int(D(8.0))&31))as f64))|c.int(D((c.int(v_lo_24.get())&c.int(D(255.0)))as f64)))as f64));
}
Ok(U)
}
// ksnakeGetVersionRequest @ 153
fn v_ksnakeGetVersionRequest_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buf_27=Cell::new(U);
store(&v_buf_27,c.new_(c.global("Uint8Array"),&[c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_REPORT_SIZE")?])?);
let _={let obj=v_buf_27.get();let key=D(0.0);c.set(obj,key,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MAGIC")?)?};
let _={let obj=v_buf_27.get();let key=D(1.0);c.set(obj,key,c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"CMD")?,S("GET_VERSION"))?)?};
return Ok(v_buf_27.get());
}
Ok(U)
}
// callback @ 163
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_35=Cell::new(U);
store(&v_b_35,arg(args,0));
Ok({if c.truth({let left=B(c.cmp(v_b_35.get(),D(48.0))>=0.0);if c.truth(left){B(c.cmp(v_b_35.get(),D(57.0))<=0.0)}else{left}}){c.method(c.global("String"),S("fromCharCode"),&[v_b_35.get()])?}else{Null}})
}
// ksnakeDecodeVersion @ 160
fn v_ksnakeDecodeVersion_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_29=Cell::new(U);
store(&v_reply_29,arg(args,0));
{
let v_digit_30=Cell::new(U);
let v_major_31=Cell::new(U);
let v_minor_32=Cell::new(U);
let v_patch_33=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_reply_29.get(),S("length"))?,D(26.0))<0.0)){return Ok(Null);}
store(&v_digit_30,c.func(v_callback_34,false,Some(this),&[]));
store(&v_major_31,c.call(v_digit_30.get(),U,&[c.get(v_reply_29.get(),D(23.0))?])?);
store(&v_minor_32,c.call(v_digit_30.get(),U,&[c.get(v_reply_29.get(),D(24.0))?])?);
store(&v_patch_33,c.call(v_digit_30.get(),U,&[c.get(v_reply_29.get(),D(25.0))?])?);
if c.truth({let left={let left=B(c.eq(v_major_31.get(),Null));if !c.truth(left){B(c.eq(v_minor_32.get(),Null))}else{left}};if !c.truth(left){B(c.eq(v_patch_33.get(),Null))}else{left}}){return Ok(Null);}
return Ok(c.concat(&[S(""),v_major_31.get(),S("."),v_minor_32.get(),S("."),v_patch_33.get(),S("")]));
}
Ok(U)
}
// callback @ 175
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_buf_37=caps[0];
let v_b_39=Cell::new(U);
let v_i_40=Cell::new(U);
store(&v_b_39,arg(args,0));
store(&v_i_40,arg(args,1));
{

let _={let obj=c.val(v_buf_37);let key=c.add(D(2.0),v_i_40.get());c.set(obj,key,v_b_39.get())?};
}
Ok(U)
}
// ksnakeGetBatteryRequest @ 171
fn v_ksnakeGetBatteryRequest_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buf_37=c.slot(U);
c.assign(v_buf_37,c.new_(c.global("Uint8Array"),&[c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_REPORT_SIZE")?])?);
let _={let obj=c.val(v_buf_37);let key=D(0.0);c.set(obj,key,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MAGIC")?)?};
let _={let obj=c.val(v_buf_37);let key=D(1.0);c.set(obj,key,c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"CMD")?,S("GET_BATTERY"))?)?};
let _=c.method(c.load("m_ksnake_index",super::m_ksnake_index::init,"GET_BATTERY_TAIL")?,S("forEach"),&[c.func(v_callback_38,false,Some(this),&[v_buf_37])])?;
return Ok(c.val(v_buf_37));
}
Ok(U)
}
// ksnakeEncodeSetLightMode @ 181
fn v_ksnakeEncodeSetLightMode_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_42=Cell::new(U);
store(&v_mode_42,arg(args,0));
{
let v_buf_43=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_mode_42.get()])?));if !c.truth(left){B(c.cmp(v_mode_42.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_mode_42.get(),c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_LIGHT_MODE_LABELS")?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Lighting mode must be between 0 and "),D(c.num(c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_LIGHT_MODE_LABELS")?,S("length"))?)-c.num(D(1.0))),S(".")])])?);
}}
store(&v_buf_43,c.new_(c.global("Uint8Array"),&[c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_REPORT_SIZE")?])?);
let _=c.method(v_buf_43.get(),S("set"),&[c.list(&[c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MAGIC")?,c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"CMD")?,S("SET_LIGHT"))?,D(0.0),D(0.0),D(3.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),v_mode_42.get()]),D(0.0)])?;
return Ok(v_buf_43.get());
}
Ok(U)
}
// ksnakeDecodeBattery @ 191
fn v_ksnakeDecodeBattery_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_45=Cell::new(U);
store(&v_reply_45,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_reply_45.get(),S("length"))?,D(10.0))<0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("percent"),D((c.int(c.get(v_reply_45.get(),D(8.0))?)&c.int(D(255.0)))as f64)),
(S("charging"),D((c.int(c.get(v_reply_45.get(),D(9.0))?)&c.int(D(255.0)))as f64))]));
}
Ok(U)
}
// callback @ 200
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_buf_47=caps[0];
let v_b_49=Cell::new(U);
let v_i_50=Cell::new(U);
store(&v_b_49,arg(args,0));
store(&v_i_50,arg(args,1));
{

let _={let obj=c.val(v_buf_47);let key=c.add(D(2.0),v_i_50.get());c.set(obj,key,v_b_49.get())?};
}
Ok(U)
}
// ksnakeGetConfigRequest @ 196
fn v_ksnakeGetConfigRequest_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buf_47=c.slot(U);
c.assign(v_buf_47,c.new_(c.global("Uint8Array"),&[c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_REPORT_SIZE")?])?);
let _={let obj=c.val(v_buf_47);let key=D(0.0);c.set(obj,key,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MAGIC")?)?};
let _={let obj=c.val(v_buf_47);let key=D(1.0);c.set(obj,key,c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"CMD")?,S("GET_CONFIG"))?)?};
let _=c.method(c.load("m_ksnake_index",super::m_ksnake_index::init,"GET_CONFIG_TAIL")?,S("forEach"),&[c.func(v_callback_48,false,Some(this),&[v_buf_47])])?;
return Ok(c.val(v_buf_47));
}
Ok(U)
}
// ksnakeDecodeConfig @ 206
fn v_ksnakeDecodeConfig_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_52=Cell::new(U);
store(&v_reply_52,arg(args,0));
{
let v_blank_53=Cell::new(U);
let v_erased_54=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_reply_52.get(),S("length"))?,D(56.0))<0.0)){return Ok(Null);}
store(&v_blank_53,{let left={let left=B(c.eq(c.get(v_reply_52.get(),D(13.0))?,D(0.0)));if c.truth(left){B(c.eq(c.get(v_reply_52.get(),D(14.0))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_52.get(),D(15.0))?,D(0.0)))}else{left}});
store(&v_erased_54,{let left={let left=B(c.eq(c.get(v_reply_52.get(),D(13.0))?,D(255.0)));if c.truth(left){B(c.eq(c.get(v_reply_52.get(),D(14.0))?,D(255.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_52.get(),D(15.0))?,D(255.0)))}else{left}});
if c.truth({let left=v_blank_53.get();if !c.truth(left){v_erased_54.get()}else{left}}){{

return Ok({let v_obj_55=c.obj(&[]);c.copy(v_obj_55,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_DEFAULT_CONFIG")?)?;
c.set(v_obj_55,S("stages"),c.list(&{let mut v_v_56=Vec::new();v_v_56.extend(c.items(c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_DEFAULT_CONFIG")?,S("stages"))?)?);v_v_56}))?;v_obj_55});
}}
return Ok(c.obj(&[(S("lightMode"),c.get(v_reply_52.get(),D(9.0))?),
(S("reportRate"),D(c.num(c.get(v_reply_52.get(),D(10.0))?)-c.num(D(1.0)))),
(S("dpiIndex"),D(c.num(c.get(v_reply_52.get(),D(12.0))?)-c.num(D(1.0)))),
(S("dpiCount"),c.get(v_reply_52.get(),D(11.0))?),
(S("stages"),c.list(&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"le16")?,U,&[c.get(v_reply_52.get(),D(13.0))?,c.get(v_reply_52.get(),D(14.0))?])?,c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"le16")?,U,&[c.get(v_reply_52.get(),D(15.0))?,c.get(v_reply_52.get(),D(16.0))?])?,c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"le16")?,U,&[c.get(v_reply_52.get(),D(17.0))?,c.get(v_reply_52.get(),D(18.0))?])?,c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"le16")?,U,&[c.get(v_reply_52.get(),D(19.0))?,c.get(v_reply_52.get(),D(20.0))?])?,c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"le16")?,U,&[c.get(v_reply_52.get(),D(21.0))?,c.get(v_reply_52.get(),D(22.0))?])?,c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"le16")?,U,&[c.get(v_reply_52.get(),D(23.0))?,c.get(v_reply_52.get(),D(24.0))?])?])),
(S("scrollFlag"),c.get(v_reply_52.get(),D(48.0))?),
(S("lodValue"),c.get(v_reply_52.get(),D(49.0))?),
(S("sensorFlag"),c.get(v_reply_52.get(),D(50.0))?),
(S("keyRespond"),c.get(v_reply_52.get(),D(51.0))?),
(S("sleepLight"),c.get(v_reply_52.get(),D(52.0))?),
(S("highspeedMode"),c.get(v_reply_52.get(),D(53.0))?),
(S("wakeupFlag"),D((c.int(D((c.int(c.get(v_reply_52.get(),D(55.0))?)>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64)),
(S("moveLightFlag"),D((c.int(c.get(v_reply_52.get(),D(55.0))?)&c.int(D(15.0)))as f64))]));
}
Ok(U)
}
// callback @ 245
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_buf_59=caps[0];
let v_b_62=Cell::new(U);
let v_i_63=Cell::new(U);
store(&v_b_62,arg(args,0));
store(&v_i_63,arg(args,1));
{

let _={let obj=c.val(v_buf_59);let key=c.add(D(2.0),v_i_63.get());c.set(obj,key,v_b_62.get())?};
}
Ok(U)
}
// ksnakeEncodeSetConfig @ 241
fn v_ksnakeEncodeSetConfig_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_58=Cell::new(U);
store(&v_config_58,arg(args,0));
{
let v_buf_59=c.slot(U);
let v_stages_60=Cell::new(U);
c.assign(v_buf_59,c.new_(c.global("Uint8Array"),&[c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_REPORT_SIZE")?])?);
let _={let obj=c.val(v_buf_59);let key=D(0.0);c.set(obj,key,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MAGIC")?)?};
let _={let obj=c.val(v_buf_59);let key=D(1.0);c.set(obj,key,c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"CMD")?,S("SET_CONFIG"))?)?};
let _=c.method(c.load("m_ksnake_index",super::m_ksnake_index::init,"SET_CONFIG_HEAD")?,S("forEach"),&[c.func(v_callback_61,false,Some(this),&[v_buf_59])])?;
let _={let obj=c.val(v_buf_59);let key=D(9.0);c.set(obj,key,D((c.int(c.get(v_config_58.get(),S("lightMode"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_buf_59);let key=D(10.0);c.set(obj,key,D((c.int(c.add(c.get(v_config_58.get(),S("reportRate"))?,D(1.0)))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_buf_59);let key=D(11.0);c.set(obj,key,D((c.int(c.get(v_config_58.get(),S("dpiCount"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_buf_59);let key=D(12.0);c.set(obj,key,D((c.int(c.add(c.get(v_config_58.get(),S("dpiIndex"))?,D(1.0)))&c.int(D(255.0)))as f64))?};
store(&v_stages_60,c.list(&{let mut v_v_64=Vec::new();v_v_64.extend(c.items(c.get(v_config_58.get(),S("stages"))?)?);v_v_64}));
{'v_loop_65: while c.truth(B(c.cmp(c.get(v_stages_60.get(),S("length"))?,D(6.0))<0.0)){c.step()?;'v_loop_65_next: {let _=c.method(v_stages_60.get(),S("push"),&[D(0.0)])?;}}}
{let v_i_67=Cell::new(U);store(&v_i_67,D(0.0));'v_loop_66: while c.truth(B(c.cmp(v_i_67.get(),D(6.0))<0.0)){c.step()?;'v_loop_66_next: {{

let _={let obj=c.val(v_buf_59);let key=c.add(D(13.0),D(c.num(v_i_67.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(c.get(v_stages_60.get(),v_i_67.get())?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_buf_59);let key=c.add(D(14.0),D(c.num(v_i_67.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(D((c.int(c.get(v_stages_60.get(),v_i_67.get())?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}}let _={let old=v_i_67.get();let new=c.add(old,D(1.0));store(&v_i_67,new);old};}}
let _={let obj=c.val(v_buf_59);let key=D(48.0);c.set(obj,key,D((c.int(c.get(v_config_58.get(),S("scrollFlag"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_buf_59);let key=D(49.0);c.set(obj,key,D((c.int(c.get(v_config_58.get(),S("lodValue"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_buf_59);let key=D(50.0);c.set(obj,key,D((c.int(c.get(v_config_58.get(),S("sensorFlag"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_buf_59);let key=D(51.0);c.set(obj,key,D((c.int(c.get(v_config_58.get(),S("keyRespond"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_buf_59);let key=D(52.0);c.set(obj,key,D((c.int(c.get(v_config_58.get(),S("sleepLight"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_buf_59);let key=D(53.0);c.set(obj,key,D((c.int(c.get(v_config_58.get(),S("highspeedMode"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_buf_59);let key=D(54.0);c.set(obj,key,D((c.int(D((c.int(D((c.int(c.get(v_config_58.get(),S("wakeupFlag"))?)<<(c.int(D(4.0))&31))as f64))|c.int(D((c.int(c.get(v_config_58.get(),S("moveLightFlag"))?)&c.int(D(15.0)))as f64)))as f64))&c.int(D(255.0)))as f64))?};
return Ok(c.val(v_buf_59));
}
Ok(U)
}
// ksnakeIsKnownKeyType @ 286
fn v_ksnakeIsKnownKeyType_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_type_69=Cell::new(U);
store(&v_type_69,arg(args,0));
{

return Ok({let left={let left={let left={let left={let left=B(c.eq(v_type_69.get(),c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_KEY_TYPE")?,S("keyboard"))?));if !c.truth(left){B(c.eq(v_type_69.get(),c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_KEY_TYPE")?,S("mouse"))?))}else{left}};if !c.truth(left){B(c.eq(v_type_69.get(),c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_KEY_TYPE")?,S("special"))?))}else{left}};if !c.truth(left){B(c.eq(v_type_69.get(),c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_KEY_TYPE")?,S("media"))?))}else{left}};if !c.truth(left){B(c.eq(v_type_69.get(),c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_KEY_TYPE")?,S("macro"))?))}else{left}};if !c.truth(left){B(c.eq(v_type_69.get(),c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_KEY_TYPE")?,S("control"))?))}else{left}});
}
Ok(U)
}
// callback @ 373
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_binding_71=caps[0];
let v_action_74=Cell::new(U);
store(&v_action_74,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_action_74.get(),S("type"))?,c.get(c.val(v_binding_71),S("type"))?));if c.truth(left){B(c.eq(c.get(v_action_74.get(),S("code1"))?,c.get(c.val(v_binding_71),S("code1"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_action_74.get(),S("code2"))?,c.get(c.val(v_binding_71),S("code2"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_action_74.get(),S("code3"))?,c.get(c.val(v_binding_71),S("code3"))?))}else{left}})
}
// ksnakeBindingLabel @ 366
fn v_ksnakeBindingLabel_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_binding_71=c.slot(U);
c.assign(v_binding_71,arg(args,0));
{

if c.truth({let left={let left={let left=B(c.eq(c.get(c.val(v_binding_71),S("type"))?,c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_KEY_TYPE")?,S("macro"))?));if c.truth(left){c.method(c.global("Number"),S("isInteger"),&[c.get(c.val(v_binding_71),S("code1"))?])?}else{left}};if c.truth(left){B(c.cmp(c.get(c.val(v_binding_71),S("code1"))?,D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(c.val(v_binding_71),S("code1"))?,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_SLOT_COUNT")?)<0.0)}else{left}}){{

return Ok(c.concat(&[S("Macro "),c.add(c.get(c.val(v_binding_71),S("code1"))?,D(1.0)),S("")]));
}}
return Ok({let left='v_opt_72: {c.get({let optional=c.method(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_73,false,Some(this),&[v_binding_71])])?;if optional.nil(){break 'v_opt_72 U;}optional},S("label"))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 380
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_76=caps[0];
let v_entry_79=Cell::new(U);
store(&v_entry_79,arg(args,0));
Ok(B(c.eq(c.get(v_entry_79.get(),S("label"))?,c.val(v_label_76))))
}
// ksnakeFindButtonAction @ 379
fn v_ksnakeFindButtonAction_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_76=c.slot(U);
c.assign(v_label_76,arg(args,0));
{
let v_action_77=Cell::new(U);
store(&v_action_77,c.method(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_78,false,Some(this),&[v_label_76])])?);
return Ok({if c.truth(v_action_77.get()){c.obj(&[(S("type"),c.get(v_action_77.get(),S("type"))?),
(S("code1"),c.get(v_action_77.get(),S("code1"))?),
(S("code2"),c.get(v_action_77.get(),S("code2"))?),
(S("code3"),c.get(v_action_77.get(),S("code3"))?)])}else{Null}});
}
Ok(U)
}
// assertMacroOffset @ 383
fn v_assertMacroOffset_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_offset_81=Cell::new(U);
store(&v_offset_81,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_offset_81.get()])?));if !c.truth(left){B(c.cmp(v_offset_81.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_offset_81.get(),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_BYTES")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Macro offset must be between 0 and "),D(c.num(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_BYTES")?)-c.num(D(1.0))),S(" (got "),v_offset_81.get(),S(").")])])?);
}}
}
Ok(U)
}
// assertMacroChunk @ 388
fn v_assertMacroChunk_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_offset_83=Cell::new(U);
let v_length_84=Cell::new(U);
store(&v_offset_83,arg(args,0));
store(&v_length_84,arg(args,1));
{

let _=c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"assertMacroOffset")?,U,&[v_offset_83.get()])?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_length_84.get()])?));if !c.truth(left){B(c.cmp(v_length_84.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_length_84.get(),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_CHUNK_BYTES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Macro chunks must contain 1-"),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_CHUNK_BYTES")?,S(" bytes (got "),v_length_84.get(),S(").")])])?);
}}
if c.truth(B(c.cmp(c.add(v_offset_83.get(),v_length_84.get()),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_BYTES")?)>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Macro chunk ends beyond "),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_BYTES")?,S(" bytes.")])])?);
}}
}
Ok(U)
}
// writeLe16 @ 397
fn v_writeLe16_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_target_86=Cell::new(U);
let v_offset_87=Cell::new(U);
let v_value_88=Cell::new(U);
store(&v_target_86,arg(args,0));
store(&v_offset_87,arg(args,1));
store(&v_value_88,arg(args,2));
{

let _={let obj=v_target_86.get();let key=v_offset_87.get();c.set(obj,key,D((c.int(v_value_88.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_target_86.get();let key=c.add(v_offset_87.get(),D(1.0));c.set(obj,key,D((c.int(D((c.int(v_value_88.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// ksnakeGetMacroChunkRequest @ 402
fn v_ksnakeGetMacroChunkRequest_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_offset_90=Cell::new(U);
let v_length_91=Cell::new(U);
store(&v_offset_90,arg(args,0));
store(&v_length_91,arg(args,1));
{
let v_body_92=Cell::new(U);
let _=c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"assertMacroChunk")?,U,&[v_offset_90.get(),v_length_91.get()])?;
store(&v_body_92,c.new_(c.global("Uint8Array"),&[c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_REPORT_SIZE")?])?);
let _={let obj=v_body_92.get();let key=D(0.0);c.set(obj,key,D(12.0))?};
let _={let obj=v_body_92.get();let key=D(1.0);c.set(obj,key,v_length_91.get())?};
let _=c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"writeLe16")?,U,&[v_body_92.get(),D(2.0),v_offset_90.get()])?;
return Ok(c.obj(&[(S("reportId"),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_REPORT_ID")?),
(S("body"),v_body_92.get())]));
}
Ok(U)
}
// ksnakeDecodeMacroChunk @ 411
fn v_ksnakeDecodeMacroChunk_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_94=Cell::new(U);
let v_length_95=Cell::new(U);
store(&v_reply_94,arg(args,0));
store(&v_length_95,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_length_95.get()])?));if !c.truth(left){B(c.cmp(v_length_95.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_length_95.get(),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_CHUNK_BYTES")?)>0.0)}else{left}}){return Ok(Null);}
if c.truth(B(c.cmp(c.get(v_reply_94.get(),S("length"))?,c.add(D(8.0),v_length_95.get()))<0.0)){return Ok(Null);}
return Ok(c.method(v_reply_94.get(),S("slice"),&[D(8.0),c.add(D(8.0),v_length_95.get())])?);
}
Ok(U)
}
// ksnakeEncodeMacroChunk @ 419
fn v_ksnakeEncodeMacroChunk_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_offset_97=Cell::new(U);
let v_data_98=Cell::new(U);
store(&v_offset_97,arg(args,0));
store(&v_data_98,arg(args,1));
{
let v_body_99=Cell::new(U);
let _=c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"assertMacroChunk")?,U,&[v_offset_97.get(),c.get(v_data_98.get(),S("length"))?])?;
store(&v_body_99,c.new_(c.global("Uint8Array"),&[c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_REPORT_SIZE")?])?);
let _=c.method(v_body_99.get(),S("set"),&[c.list(&[c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MAGIC")?,D(13.0),D(0.0),D(0.0),c.get(v_data_98.get(),S("length"))?]),D(0.0)])?;
let _=c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"writeLe16")?,U,&[v_body_99.get(),D(5.0),v_offset_97.get()])?;
let _={let obj=v_body_99.get();let key=D(7.0);c.set(obj,key,D(0.0))?};
let _=c.method(v_body_99.get(),S("set"),&[v_data_98.get(),D(8.0)])?;
return Ok(v_body_99.get());
}
Ok(U)
}
// ksnakeEncodeMacroCommit @ 429
fn v_ksnakeEncodeMacroCommit_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_body_101=Cell::new(U);
store(&v_body_101,c.new_(c.global("Uint8Array"),&[c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_REPORT_SIZE")?])?);
let _=c.method(v_body_101.get(),S("set"),&[c.list(&[c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MAGIC")?,D(16.0),D(165.0),D(34.0),D(0.0),D(0.0),D(0.0),D(0.0),D(5.0)]),D(0.0)])?;
return Ok(v_body_101.get());
}
Ok(U)
}
// ksnakeResetMacroRequest @ 435
fn v_ksnakeResetMacroRequest_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_body_103=Cell::new(U);
store(&v_body_103,c.new_(c.global("Uint8Array"),&[c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_REPORT_SIZE")?])?);
let _=c.method(v_body_103.get(),S("set"),&[c.list(&[D(15.0),D(4.0)]),D(0.0)])?;
return Ok(c.obj(&[(S("reportId"),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_REPORT_ID")?),
(S("body"),v_body_103.get())]));
}
Ok(U)
}
// macroStepFlags @ 440
fn v_macroStepFlags_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_step_105=Cell::new(U);
let v_last_106=Cell::new(U);
store(&v_step_105,arg(args,0));
store(&v_last_106,arg(args,1));
{
let v_flags_107=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.list(&[D(1.0),D(2.0),D(3.0)]),S("includes"),&[c.get(v_step_105.get(),S("type"))?])?))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported macro step type "),c.get(v_step_105.get(),S("type"))?,S(".")])])?);}
if c.truth(B(!c.truth(c.method(c.list(&[D(1.0),D(2.0)]),S("includes"),&[c.get(v_step_105.get(),S("action"))?])?))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported macro action "),c.get(v_step_105.get(),S("action"))?,S(".")])])?);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_step_105.get(),S("delayMs"))?])?));if !c.truth(left){B(c.cmp(c.get(v_step_105.get(),S("delayMs"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_step_105.get(),S("delayMs"))?,D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Macro delay must be an integer between 0 and 65535 ms (got "),c.get(v_step_105.get(),S("delayMs"))?,S(").")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_step_105.get(),S("code"))?])?));if !c.truth(left){B(c.cmp(c.get(v_step_105.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_step_105.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Macro code must be an integer between 0 and 255 (got "),c.get(v_step_105.get(),S("code"))?,S(").")])])?);
}}
store(&v_flags_107,{if c.truth(B(c.eq(c.get(v_step_105.get(),S("action"))?,D(1.0)))){D(64.0)}else{D(0.0)}});
let _={let old=v_flags_107.get();let new=D((c.int(old)|c.int(c.get(v_step_105.get(),S("type"))?))as f64);store(&v_flags_107,new);new};
if c.truth(v_last_106.get()){let _={let old=v_flags_107.get();let new=D((c.int(old)|c.int(D(128.0)))as f64);store(&v_flags_107,new);new};}
return Ok(v_flags_107.get());
}
Ok(U)
}
// callback @ 484
fn v_callback_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cursor_111=caps[0];
let v_data_110=caps[1];
let v_profile_115=caps[2];
let v_step_118=Cell::new(U);
let v_index_119=Cell::new(U);
store(&v_step_118,arg(args,0));
store(&v_index_119,arg(args,1));
{
let v_record_120=Cell::new(U);
store(&v_record_120,c.add(c.val(v_cursor_111),D(c.num(v_index_119.get())*c.num(D(4.0)))));
let _=c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"writeLe16")?,U,&[c.val(v_data_110),v_record_120.get(),{if c.truth(B(c.eq(c.get(v_step_118.get(),S("delayMs"))?,D(0.0)))){D(2.0)}else{c.get(v_step_118.get(),S("delayMs"))?}}])?;
let _={let obj=c.val(v_data_110);let key=c.add(v_record_120.get(),D(2.0));c.set(obj,key,c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"macroStepFlags")?,U,&[v_step_118.get(),B(c.eq(v_index_119.get(),D(c.num(c.get(c.get(c.val(v_profile_115),S("steps"))?,S("length"))?)-c.num(D(1.0)))))])?)?};
let _={let obj=c.val(v_data_110);let key=c.add(v_record_120.get(),D(3.0));c.set(obj,key,c.get(v_step_118.get(),S("code"))?)?};
}
Ok(U)
}
// callback @ 477
fn v_callback_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cursor_111=caps[0];
let v_data_110=caps[1];
let v_profile_115=c.slot(U);
let v_slot_116=Cell::new(U);
c.assign(v_profile_115,arg(args,0));
store(&v_slot_116,arg(args,1));
{

if c.truth(B(c.eq(c.get(c.get(c.val(v_profile_115),S("steps"))?,S("length"))?,D(0.0)))){return Ok(U);}
if c.truth(B(c.cmp(c.get(c.get(c.val(v_profile_115),S("steps"))?,S("length"))?,c.method(c.global("Math"),S("floor"),&[D(c.num(D(c.num(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_BYTES")?)-c.num(c.val(v_cursor_111))))/c.num(D(4.0)))])?)>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Macro "),c.add(v_slot_116.get(),D(1.0)),S(" is too long for the device memory.")])])?);
}}
let _=c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"writeLe16")?,U,&[c.val(v_data_110),D(c.num(v_slot_116.get())*c.num(D(2.0))),c.val(v_cursor_111)])?;
let _=c.method(c.get(c.val(v_profile_115),S("steps"))?,S("forEach"),&[c.func(v_callback_117,false,Some(this),&[v_cursor_111,v_data_110,v_profile_115])])?;
let _={let old=c.val(v_cursor_111);let new=c.add(old,D(c.num(c.get(c.get(c.val(v_profile_115),S("steps"))?,S("length"))?)*c.num(D(4.0))));c.assign(v_cursor_111,new);new};
}
Ok(U)
}
// ksnakeEncodeMacroData @ 464
fn v_ksnakeEncodeMacroData_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profiles_109=Cell::new(U);
store(&v_profiles_109,arg(args,0));
{
let v_data_110=c.slot(U);
let v_cursor_111=c.slot(U);
if c.truth(B(c.cmp(c.get(v_profiles_109.get(),S("length"))?,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_SLOT_COUNT")?)>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("The mouse has only "),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_SLOT_COUNT")?,S(" macro slots.")])])?);
}}
c.assign(v_data_110,c.new_(c.global("Uint8Array"),&[c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_BYTES")?])?);
c.assign(v_cursor_111,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_HEADER_BYTES")?);
{let v_slot_113=Cell::new(U);store(&v_slot_113,D(0.0));'v_loop_112: while c.truth(B(c.cmp(v_slot_113.get(),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_SLOT_COUNT")?)<0.0)){c.step()?;'v_loop_112_next: {{

let _=c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"writeLe16")?,U,&[c.val(v_data_110),D(c.num(v_slot_113.get())*c.num(D(2.0))),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_POINTER_BYTES")?])?;
}}let _={let old=v_slot_113.get();let new=c.add(old,D(1.0));store(&v_slot_113,new);old};}}
let _=c.method(c.val(v_data_110),S("set"),&[c.list(&[D(0.0),D(0.0),D(128.0),D(0.0)]),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_POINTER_BYTES")?])?;
let _=c.method(v_profiles_109.get(),S("forEach"),&[c.func(v_callback_114,false,Some(this),&[v_cursor_111,v_data_110])])?;
return Ok(c.method(c.val(v_data_110),S("slice"),&[D(0.0),c.val(v_cursor_111)])?);
}
Ok(U)
}
// callback @ 500
fn v_callback_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.obj(&[(S("steps"),c.list(&[]))]))
}
// ksnakeDecodeMacroData @ 497
fn v_ksnakeDecodeMacroData_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_122=Cell::new(U);
store(&v_data_122,arg(args,0));
{
let v_profiles_123=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_data_122.get(),S("length"))?,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_HEADER_BYTES")?)<0.0);if !c.truth(left){B(c.cmp(c.get(v_data_122.get(),S("length"))?,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_BYTES")?)>0.0)}else{left}}){return Ok(Null);}
store(&v_profiles_123,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_SLOT_COUNT")?)]),c.func(v_callback_124,false,Some(this),&[])])?);
{let v_slot_126=Cell::new(U);store(&v_slot_126,D(0.0));'v_loop_125: while c.truth(B(c.cmp(v_slot_126.get(),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_SLOT_COUNT")?)<0.0)){c.step()?;'v_loop_125_next: {{
let v_start_127=Cell::new(U);
let v_steps_128=Cell::new(U);
let v_cursor_129=Cell::new(U);
let v_terminated_130=Cell::new(U);
store(&v_start_127,c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"le16")?,U,&[c.get(v_data_122.get(),D(c.num(v_slot_126.get())*c.num(D(2.0))))?,c.get(v_data_122.get(),c.add(D(c.num(v_slot_126.get())*c.num(D(2.0))),D(1.0)))?])?);
if c.truth({let left=B(c.eq(v_start_127.get(),D(0.0)));if !c.truth(left){B(c.eq(v_start_127.get(),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_POINTER_BYTES")?))}else{left}}){break 'v_loop_125_next;}
if c.truth({let left=B(c.cmp(v_start_127.get(),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_HEADER_BYTES")?)<0.0);if !c.truth(left){B(c.cmp(c.add(v_start_127.get(),D(4.0)),c.get(v_data_122.get(),S("length"))?)>0.0)}else{left}}){return Ok(Null);}
store(&v_steps_128,c.list(&[]));
store(&v_cursor_129,v_start_127.get());
store(&v_terminated_130,B(false));
{'v_loop_131: while c.truth(B(c.cmp(c.add(v_cursor_129.get(),D(4.0)),c.get(v_data_122.get(),S("length"))?)<=0.0)){c.step()?;'v_loop_131_next: {{
let v_flags_132=Cell::new(U);
let v_wireType_133=Cell::new(U);
let v_type_134=Cell::new(U);
let v_action_135=Cell::new(U);
store(&v_flags_132,c.get(v_data_122.get(),c.add(v_cursor_129.get(),D(2.0)))?);
store(&v_wireType_133,D((c.int(v_flags_132.get())&c.int(D(7.0)))as f64));
store(&v_type_134,{if c.truth(B(c.eq(v_wireType_133.get(),D(1.0)))){D(1.0)}else{{if c.truth(B(c.eq(v_wireType_133.get(),D(2.0)))){D(2.0)}else{{if c.truth(B(c.eq(v_wireType_133.get(),D(3.0)))){D(3.0)}else{Null}}}}}});
if c.truth(B(c.eq(v_type_134.get(),Null))){return Ok(Null);}
store(&v_action_135,{if c.truth(B(!c.eq(D((c.int(v_flags_132.get())&c.int(D(64.0)))as f64),D(0.0)))){D(1.0)}else{D(2.0)}});
let _=c.method(v_steps_128.get(),S("push"),&[c.obj(&[(S("type"),v_type_134.get()),
(S("action"),v_action_135.get()),
(S("delayMs"),c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"le16")?,U,&[c.get(v_data_122.get(),v_cursor_129.get())?,c.get(v_data_122.get(),c.add(v_cursor_129.get(),D(1.0)))?])?),
(S("code"),c.get(v_data_122.get(),c.add(v_cursor_129.get(),D(3.0)))?)])])?;
let _={let old=v_cursor_129.get();let new=c.add(old,D(4.0));store(&v_cursor_129,new);new};
if c.truth(B(!c.eq(D((c.int(v_flags_132.get())&c.int(D(128.0)))as f64),D(0.0)))){{

let _={store(&v_terminated_130,B(true))};
break 'v_loop_131;
}}
}}}}
if c.truth(B(!c.truth(v_terminated_130.get()))){return Ok(Null);}
let _={let obj=v_profiles_123.get();let key=v_slot_126.get();c.set(obj,key,c.obj(&[(S("steps"),v_steps_128.get())]))?};
}}let _={let old=v_slot_126.get();let new=c.add(old,D(1.0));store(&v_slot_126,new);old};}}
return Ok(v_profiles_123.get());
}
Ok(U)
}
// callback @ 546
fn v_callback_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_139=Cell::new(U);
store(&v_key_139,arg(args,0));
Ok({let left=B(!c.eq(c.get(v_key_139.get(),S("type"))?,D(0.0)));if c.truth(left){B(!c.eq(c.get(v_key_139.get(),S("type"))?,D(255.0)))}else{left}})
}
// ksnakeKeysLookPlausible @ 545
fn v_ksnakeKeysLookPlausible_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_keys_137=Cell::new(U);
store(&v_keys_137,arg(args,0));
{

return Ok({let left=B(c.eq(c.get(v_keys_137.get(),S("length"))?,D(8.0)));if c.truth(left){c.method(v_keys_137.get(),S("every"),&[c.func(v_callback_138,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// ksnakeGetKeysRequest @ 549
fn v_ksnakeGetKeysRequest_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buf_141=Cell::new(U);
store(&v_buf_141,c.new_(c.global("Uint8Array"),&[c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_REPORT_SIZE")?])?);
let _={let obj=v_buf_141.get();let key=D(0.0);c.set(obj,key,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MAGIC")?)?};
let _={let obj=v_buf_141.get();let key=D(1.0);c.set(obj,key,c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"CMD")?,S("GET_KEYS"))?)?};
let _={let obj=v_buf_141.get();let key=D(2.0);c.set(obj,key,D(165.0))?};
let _={let obj=v_buf_141.get();let key=D(3.0);c.set(obj,key,D(11.0))?};
let _={let obj=v_buf_141.get();let key=D(4.0);c.set(obj,key,D(32.0))?};
return Ok(v_buf_141.get());
}
Ok(U)
}
// ksnakeDecodeKeys @ 564
fn v_ksnakeDecodeKeys_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_143=Cell::new(U);
store(&v_reply_143,arg(args,0));
{
let v_bindings_144=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_reply_143.get(),S("length"))?,D(40.0))<0.0)){return Ok(Null);}
store(&v_bindings_144,c.list(&[]));
{let v_i_146=Cell::new(U);store(&v_i_146,D(0.0));'v_loop_145: while c.truth(B(c.cmp(v_i_146.get(),D(8.0))<0.0)){c.step()?;'v_loop_145_next: {{

let _=c.method(v_bindings_144.get(),S("push"),&[c.obj(&[(S("type"),c.get(v_reply_143.get(),c.add(D(8.0),D(c.num(v_i_146.get())*c.num(D(4.0)))))?),
(S("code1"),c.get(v_reply_143.get(),c.add(D(9.0),D(c.num(v_i_146.get())*c.num(D(4.0)))))?),
(S("code2"),c.get(v_reply_143.get(),c.add(D(10.0),D(c.num(v_i_146.get())*c.num(D(4.0)))))?),
(S("code3"),c.get(v_reply_143.get(),c.add(D(11.0),D(c.num(v_i_146.get())*c.num(D(4.0)))))?)])])?;
}}let _={let old=v_i_146.get();let new=c.add(old,D(1.0));store(&v_i_146,new);old};}}
return Ok(v_bindings_144.get());
}
Ok(U)
}
// callback @ 594
fn v_callback_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_152=Cell::new(U);
store(&v_key_152,arg(args,0));
Ok({let v_obj_153=c.obj(&[]);c.copy(v_obj_153,v_key_152.get())?;v_obj_153})
}
// callback @ 597
fn v_callback_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.obj(&[(S("type"),D(32.0)),
(S("code1"),D(0.0)),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))]))
}
// callback @ 599
fn v_callback_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_slots_150=caps[0];
let v_key_158=Cell::new(U);
let v_index_159=Cell::new(U);
store(&v_key_158,arg(args,0));
store(&v_index_159,arg(args,1));
{

let _={let obj=c.val(v_slots_150);let key=c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_BUTTON_WIRE_INDICES")?,v_index_159.get())?;c.set(obj,key,{let v_obj_160=c.obj(&[]);c.copy(v_obj_160,v_key_158.get())?;v_obj_160})?};
}
Ok(U)
}
// callback @ 606
fn v_callback_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_162=Cell::new(U);
store(&v_key_162,arg(args,0));
Ok({let v_obj_163=c.obj(&[]);c.copy(v_obj_163,v_key_162.get())?;v_obj_163})
}
// callback @ 613
fn v_callback_166(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_buf_149=caps[0];
let v_key_167=Cell::new(U);
let v_n_168=Cell::new(U);
store(&v_key_167,arg(args,0));
store(&v_n_168,arg(args,1));
{

let _={let obj=c.val(v_buf_149);let key=c.add(D(8.0),D(c.num(v_n_168.get())*c.num(D(4.0))));c.set(obj,key,D((c.int(c.get(v_key_167.get(),S("type"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_buf_149);let key=c.add(D(9.0),D(c.num(v_n_168.get())*c.num(D(4.0))));c.set(obj,key,D((c.int(c.get(v_key_167.get(),S("code1"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_buf_149);let key=c.add(D(10.0),D(c.num(v_n_168.get())*c.num(D(4.0))));c.set(obj,key,D((c.int(c.get(v_key_167.get(),S("code2"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_buf_149);let key=c.add(D(11.0),D(c.num(v_n_168.get())*c.num(D(4.0))));c.set(obj,key,D((c.int(c.get(v_key_167.get(),S("code3"))?)&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// ksnakeEncodeSetKeys @ 585
fn v_ksnakeEncodeSetKeys_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_keys_148=Cell::new(U);
store(&v_keys_148,arg(args,0));
{
let v_buf_149=c.slot(U);
let v_slots_150=c.slot(U);
c.assign(v_buf_149,c.new_(c.global("Uint8Array"),&[c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_REPORT_SIZE")?])?);
let _={let obj=c.val(v_buf_149);let key=D(0.0);c.set(obj,key,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MAGIC")?)?};
let _={let obj=c.val(v_buf_149);let key=D(1.0);c.set(obj,key,c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"CMD")?,S("SET_KEYS"))?)?};
let _={let obj=c.val(v_buf_149);let key=D(2.0);c.set(obj,key,D(165.0))?};
let _={let obj=c.val(v_buf_149);let key=D(3.0);c.set(obj,key,D(34.0))?};
let _={let obj=c.val(v_buf_149);let key=D(4.0);c.set(obj,key,D(32.0))?};
c.assign(v_slots_150,U);
if c.truth(B(c.cmp(c.get(v_keys_148.get(),S("length"))?,D(8.0))>=0.0)){{

let _={c.assign(v_slots_150,c.method(c.method(c.list(&{let mut v_v_154=Vec::new();v_v_154.extend(c.items(v_keys_148.get())?);v_v_154}),S("slice"),&[D(0.0),D(8.0)])?,S("map"),&[c.func(v_callback_151,false,Some(this),&[])])?)};
}}else{if c.truth(B(c.eq(c.get(v_keys_148.get(),S("length"))?,D(7.0)))){{

let _={c.assign(v_slots_150,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(8.0))]),c.func(v_callback_155,false,Some(this),&[])])?)};
let _={let obj=c.val(v_slots_150);let key=D(5.0);c.set(obj,key,{let v_obj_156=c.obj(&[]);c.copy(v_obj_156,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_FIXED_DPI_BINDING")?)?;v_obj_156})?};
let _=c.method(v_keys_148.get(),S("forEach"),&[c.func(v_callback_157,false,Some(this),&[v_slots_150])])?;
}}else{{

let _={c.assign(v_slots_150,c.method(c.method(c.list(&{let mut v_v_164=Vec::new();v_v_164.extend(c.items(v_keys_148.get())?);v_v_164}),S("slice"),&[D(0.0),D(6.0)])?,S("map"),&[c.func(v_callback_161,false,Some(this),&[])])?)};
{'v_loop_165: while c.truth(B(c.cmp(c.get(c.val(v_slots_150),S("length"))?,D(6.0))<0.0)){c.step()?;'v_loop_165_next: {let _=c.method(c.val(v_slots_150),S("push"),&[c.obj(&[(S("type"),D(32.0)),
(S("code1"),D(0.0)),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))])])?;}}}
let _=c.method(c.val(v_slots_150),S("push"),&[c.obj(&[(S("type"),D(33.0)),
(S("code1"),D(56.0)),
(S("code2"),D(1.0)),
(S("code3"),D(0.0))]),c.obj(&[(S("type"),D(33.0)),
(S("code1"),D(56.0)),
(S("code2"),D(255.0)),
(S("code3"),D(0.0))])])?;
}}}
let _=c.method(c.val(v_slots_150),S("forEach"),&[c.func(v_callback_166,false,Some(this),&[v_buf_149])])?;
return Ok(c.val(v_buf_149));
}
Ok(U)
}
// callback @ 357
fn v_callback_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___171=Cell::new(U);
let v_slot_172=Cell::new(U);
store(&v___171,arg(args,0));
store(&v_slot_172,arg(args,1));
Ok(c.obj(&[(S("label"),c.concat(&[S("Macro "),c.add(v_slot_172.get(),D(1.0)),S("")])),
(S("type"),c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_KEY_TYPE")?,S("macro"))?),
(S("code1"),v_slot_172.get()),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))]))
}
