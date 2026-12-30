// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// incott/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_incott_index","incottKeyboardActionCode",c.func(v_incottKeyboardActionCode_1,false,None,&[]));
c.define("m_incott_index","incottMacroKeyLabel",c.func(v_incottMacroKeyLabel_5,false,None,&[]));
c.define("m_incott_index","incottEncodeMacroBuffer",c.func(v_incottEncodeMacroBuffer_11,false,None,&[]));
c.define("m_incott_index","incottEncodeMacroChunkHeader",c.func(v_incottEncodeMacroChunkHeader_20,false,None,&[]));
c.define("m_incott_index","incottMacroChunks",c.func(v_incottMacroChunks_23,false,None,&[]));
c.define("m_incott_index","incottButtonActionLabel",c.func(v_incottButtonActionLabel_28,false,None,&[]));
c.define("m_incott_index","incottButtonActionCode",c.func(v_incottButtonActionCode_35,false,None,&[]));
c.define("m_incott_index","incottMacroSlotForButton",c.func(v_incottMacroSlotForButton_41,false,None,&[]));
c.define("m_incott_index","incottMacroBindingForButton",c.func(v_incottMacroBindingForButton_43,false,None,&[]));
c.define("m_incott_index","incottMacroSlotFromBinding",c.func(v_incottMacroSlotFromBinding_45,false,None,&[]));
c.define("m_incott_index","incottDpiMaxForSensor",c.func(v_incottDpiMaxForSensor_48,false,None,&[]));
c.define("m_incott_index","incottLiftOffStepsForSensor",c.func(v_incottLiftOffStepsForSensor_50,false,None,&[]));
c.define("m_incott_index","lodWireToTenths",c.func(v_lodWireToTenths_52,false,None,&[]));
c.define("m_incott_index","lodTenthsToWire",c.func(v_lodTenthsToWire_54,false,None,&[]));
c.define("m_incott_index","incottPerformanceModeToWire",c.func(v_incottPerformanceModeToWire_56,false,None,&[]));
c.define("m_incott_index","incottPerformanceModeFromWire",c.func(v_incottPerformanceModeFromWire_58,false,None,&[]));
c.define("m_incott_index","payload",c.func(v_payload_60,false,None,&[]));
c.define("m_incott_index","incottValidateDpi",c.func(v_incottValidateDpi_66,false,None,&[]));
c.define("m_incott_index","incottEncodeSetDpi",c.func(v_incottEncodeSetDpi_68,false,None,&[]));
c.define("m_incott_index","incottEncodeQueryDpiAxis",c.func(v_incottEncodeQueryDpiAxis_74,false,None,&[]));
c.define("m_incott_index","incottEncodeSetDpiCycle",c.func(v_incottEncodeSetDpiCycle_77,false,None,&[]));
c.define("m_incott_index","incottEncodeSetPollingRate",c.func(v_incottEncodeSetPollingRate_80,false,None,&[]));
c.define("m_incott_index","incottEncodeSetLiftOff",c.func(v_incottEncodeSetLiftOff_83,false,None,&[]));
c.define("m_incott_index","incottEncodeSetToggle",c.func(v_incottEncodeSetToggle_88,false,None,&[]));
c.define("m_incott_index","incottEncodeSetButtonBinding",c.func(v_incottEncodeSetButtonBinding_91,false,None,&[]));
c.define("m_incott_index","incottEncodeSetPerformanceMode",c.func(v_incottEncodeSetPerformanceMode_94,false,None,&[]));
c.define("m_incott_index","incottEncodeSetDebounce",c.func(v_incottEncodeSetDebounce_96,false,None,&[]));
c.define("m_incott_index","incottEncodeSetSleep",c.func(v_incottEncodeSetSleep_98,false,None,&[]));
c.define("m_incott_index","incottEncodeSetReceiverLed",c.func(v_incottEncodeSetReceiverLed_100,false,None,&[]));
c.define("m_incott_index","incottEncodeQuery",c.func(v_incottEncodeQuery_102,false,None,&[]));
c.define("m_incott_index","incottFrameMatches",c.func(v_incottFrameMatches_106,false,None,&[]));
c.define("m_incott_index","incottDecodeDpiCycle",c.func(v_incottDecodeDpiCycle_112,false,None,&[]));
c.define("m_incott_index","incottDecodeDpiStage",c.func(v_incottDecodeDpiStage_116,false,None,&[]));
c.define("m_incott_index","incottDecodeDpiStageAxis",c.func(v_incottDecodeDpiStageAxis_121,false,None,&[]));
c.define("m_incott_index","incottDecodePollingRate",c.func(v_incottDecodePollingRate_127,false,None,&[]));
c.define("m_incott_index","incottDecodeLiftOff",c.func(v_incottDecodeLiftOff_129,false,None,&[]));
c.define("m_incott_index","incottDecodeLiftOffDirect",c.func(v_incottDecodeLiftOffDirect_133,false,None,&[]));
c.define("m_incott_index","incottDecodeMotionSync",c.func(v_incottDecodeMotionSync_138,false,None,&[]));
c.define("m_incott_index","incottDecodeToggle",c.func(v_incottDecodeToggle_141,false,None,&[]));
c.define("m_incott_index","incottDecodePerformanceMode",c.func(v_incottDecodePerformanceMode_145,false,None,&[]));
c.define("m_incott_index","incottDecodeDebounce",c.func(v_incottDecodeDebounce_148,false,None,&[]));
c.define("m_incott_index","incottDecodeSleep",c.func(v_incottDecodeSleep_151,false,None,&[]));
c.define("m_incott_index","incottEncodeSetFireKey",c.func(v_incottEncodeSetFireKey_154,false,None,&[]));
c.define("m_incott_index","incottDecodeFireKey",c.func(v_incottDecodeFireKey_157,false,None,&[]));
c.define("m_incott_index","incottDecodeReceiverLed",c.func(v_incottDecodeReceiverLed_161,false,None,&[]));
c.define("m_incott_index","incottDecodeBattery",c.func(v_incottDecodeBattery_164,false,None,&[]));
c.define("m_incott_index","incottDecodeInputStatus",c.func(v_incottDecodeInputStatus_167,false,None,&[]));
c.define("m_incott_index","incottDecodeButtonBinding",c.func(v_incottDecodeButtonBinding_172,false,None,&[]));
c.define("m_incott_index","incottDecodeIdentity",c.func(v_incottDecodeIdentity_176,false,None,&[]));
c.define("m_incott_index","incottIsWiredProduct",c.func(v_incottIsWiredProduct_186,false,None,&[]));
c.define("m_incott_index","incottNormalizeProductName",c.func(v_incottNormalizeProductName_188,false,None,&[]));
c.define("m_incott_index","incottLiftOffLabel",c.func(v_incottLiftOffLabel_196,false,None,&[]));
c.define("m_incott_index","incottLiftOffTenths",c.func(v_incottLiftOffTenths_198,false,None,&[]));
c.define("m_incott_index","INCOTT_VENDOR_ID",D(2362.0));
c.define("m_incott_index","INCOTT_PRODUCT_ID",D(21036.0));
c.define("m_incott_index","INCOTT_PRODUCT_ID_WIRED",D(25132.0));
c.define("m_incott_index","INCOTT_PRODUCT_IDS",c.list(&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_PRODUCT_ID")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_PRODUCT_ID_WIRED")?]));
c.define("m_incott_index","INCOTT_USAGE_PAGE",D(65285.0));
c.define("m_incott_index","INCOTT_VENDOR_USAGE_PAGE_MIN",D(65280.0));
c.define("m_incott_index","INCOTT_REPORT_ID",D(9.0));
c.define("m_incott_index","INCOTT_PAYLOAD_LENGTH",D(8.0));
c.define("m_incott_index","INCOTT_RESPONSE_LENGTH",D(64.0));
c.define("m_incott_index","INCOTT_CMD_SET_POLLING",D(1.0));
c.define("m_incott_index","INCOTT_CMD_SET_DPI",D(2.0));
c.define("m_incott_index","INCOTT_CMD_SET_SENSOR",D(4.0));
c.define("m_incott_index","INCOTT_CMD_SET_TIMING",D(5.0));
c.define("m_incott_index","INCOTT_CMD_SET_BUTTON",D(6.0));
c.define("m_incott_index","INCOTT_CMD_MACRO_CHUNK",D(7.0));
c.define("m_incott_index","INCOTT_CMD_SET_RECEIVER_LED",D(8.0));
c.define("m_incott_index","INCOTT_CMD_SET_DPI_STAGE",D(3.0));
c.define("m_incott_index","INCOTT_CMD_QUERY_DPI_STAGE",D(131.0));
c.define("m_incott_index","INCOTT_CMD_QUERY_DPI_STAGE_VALUE",D(130.0));
c.define("m_incott_index","INCOTT_CMD_QUERY_POLLING",D(129.0));
c.define("m_incott_index","INCOTT_CMD_QUERY_SENSOR",D(132.0));
c.define("m_incott_index","INCOTT_CMD_QUERY_TIMING",D(133.0));
c.define("m_incott_index","INCOTT_CMD_QUERY_RECEIVER_LED",D(136.0));
c.define("m_incott_index","INCOTT_CMD_QUERY_STATUS",D(137.0));
c.define("m_incott_index","INCOTT_CMD_QUERY_IDENTITY",D(143.0));
c.define("m_incott_index","INCOTT_CMD_QUERY_BATTERY",D(142.0));
c.define("m_incott_index","INCOTT_SUB_BATTERY",D(1.0));
c.define("m_incott_index","INCOTT_INPUT_REPORT_ID",c.load("m_incott_index",super::m_incott_index::init,"INCOTT_REPORT_ID")?);
c.define("m_incott_index","INCOTT_CMD_QUERY_BUTTON",D(134.0));
c.define("m_incott_index","INCOTT_BUTTON_COUNT",D(6.0));
c.define("m_incott_index","INCOTT_SUB_PROFILE_INDEX",D(9.0));
c.define("m_incott_index","INCOTT_BUTTON_NAMES",c.list(&[S("Left"),S("Right"),S("Middle"),S("Forward"),S("Back"),S("DPI")]));
c.define("m_incott_index","INCOTT_BUTTON_WIRE_INDEX",c.obj(&[(S("Left"),D(0.0)),
(S("Right"),D(1.0)),
(S("Middle"),D(2.0)),
(S("Forward"),D(4.0)),
(S("Back"),D(3.0)),
(S("DPI"),D(5.0))]));
c.define("m_incott_index","MOUSE_AND_MEDIA_ACTIONS",c.literal("[[\"Left click\",15728641],[\"Right click\",15794177],[\"Middle click\",15859713],[\"Forward\",15990785],[\"Back\",15925249],[\"DPI cycle\",196615],[\"DPI +\",65543],[\"DPI -\",131079],[\"Rapid fire\",35188746],[\"Profile switch\",61706],[\"Media player\",25362435],[\"Play/Pause\",13434883],[\"Stop\",11993091],[\"Previous track\",11927555],[\"Next track\",11862019],[\"Volume up\",15269891],[\"Volume down\",15335427],[\"Mute\",14811139],[\"Email\",25821187],[\"Calculator\",26345475],[\"File explorer\",26476547],[\"Browser home\",35848195],[\"Browser refresh\",36110339],[\"Browser forward\",35979267],[\"Browser back\",35913731],[\"Browser search\",35717123],[\"Disabled\",0]]")?);
c.define("m_incott_index","MODIFIER_CTRL",D(1.0));
c.define("m_incott_index","MODIFIER_SHIFT",D(2.0));
c.define("m_incott_index","MODIFIER_ALT",D(4.0));
c.define("m_incott_index","MODIFIER_GUI",D(8.0));
c.define("m_incott_index","KEY_USAGES",c.list(&{let mut v_v_200=Vec::new();v_v_200.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(26.0))]),c.func(v_callback_201,false,Some(this),&[])])?)?);v_v_200.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(9.0))]),c.func(v_callback_204,false,Some(this),&[])])?)?);v_v_200.push(c.list(&[S("0"),D(39.0)]));v_v_200.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(12.0))]),c.func(v_callback_207,false,Some(this),&[])])?)?);v_v_200.push(c.list(&[S("Enter"),D(40.0)]));v_v_200.push(c.list(&[S("Escape"),D(41.0)]));v_v_200.push(c.list(&[S("Backspace"),D(42.0)]));v_v_200.push(c.list(&[S("Tab"),D(43.0)]));v_v_200.push(c.list(&[S("Space"),D(44.0)]));v_v_200.push(c.list(&[S("Insert"),D(73.0)]));v_v_200.push(c.list(&[S("Delete"),D(76.0)]));v_v_200.push(c.list(&[S("Home"),D(74.0)]));v_v_200.push(c.list(&[S("End"),D(77.0)]));v_v_200.push(c.list(&[S("Page Up"),D(75.0)]));v_v_200.push(c.list(&[S("Page Down"),D(78.0)]));v_v_200.push(c.list(&[S("Up"),D(82.0)]));v_v_200.push(c.list(&[S("Down"),D(81.0)]));v_v_200.push(c.list(&[S("Left"),D(80.0)]));v_v_200.push(c.list(&[S("Right"),D(79.0)]));v_v_200.push(c.list(&[S("Caps Lock"),D(57.0)]));v_v_200.push(c.list(&[S("Num Lock"),D(83.0)]));v_v_200.push(c.list(&[S("Scroll Lock"),D(71.0)]));v_v_200.push(c.list(&[S("Print Screen"),D(70.0)]));v_v_200.push(c.list(&[S("Pause"),D(72.0)]));v_v_200.push(c.list(&[S("Context Menu"),D(101.0)]));v_v_200.push(c.list(&[S("Left Ctrl"),D(224.0)]));v_v_200.push(c.list(&[S("Left Shift"),D(225.0)]));v_v_200.push(c.list(&[S("Left Alt"),D(226.0)]));v_v_200.push(c.list(&[S("Left Windows"),D(227.0)]));v_v_200.push(c.list(&[S("Right Ctrl"),D(228.0)]));v_v_200.push(c.list(&[S("Right Shift"),D(229.0)]));v_v_200.push(c.list(&[S("Right Alt"),D(230.0)]));v_v_200.push(c.list(&[S("Right Windows"),D(231.0)]));v_v_200}));
c.define("m_incott_index","KEY_SHORTCUTS",c.list(&[c.list(&[S("Ctrl + A"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_CTRL")?,D(4.0)]),c.list(&[S("Ctrl + C"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_CTRL")?,D(6.0)]),c.list(&[S("Ctrl + V"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_CTRL")?,D(25.0)]),c.list(&[S("Ctrl + X"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_CTRL")?,D(27.0)]),c.list(&[S("Ctrl + Z"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_CTRL")?,D(29.0)]),c.list(&[S("Ctrl + Y"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_CTRL")?,D(28.0)]),c.list(&[S("Ctrl + S"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_CTRL")?,D(22.0)]),c.list(&[S("Ctrl + O"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_CTRL")?,D(18.0)]),c.list(&[S("Ctrl + N"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_CTRL")?,D(17.0)]),c.list(&[S("Ctrl + T"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_CTRL")?,D(23.0)]),c.list(&[S("Ctrl + W"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_CTRL")?,D(26.0)]),c.list(&[S("Ctrl + F"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_CTRL")?,D(9.0)]),c.list(&[S("Ctrl + Shift + Escape"),D((c.int(c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_CTRL")?)|c.int(c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_SHIFT")?))as f64),D(41.0)]),c.list(&[S("Alt + Tab"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_ALT")?,D(43.0)]),c.list(&[S("Alt + F4"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_ALT")?,D(61.0)]),c.list(&[S("Alt + Left"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_ALT")?,D(80.0)]),c.list(&[S("Alt + Right"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_ALT")?,D(79.0)]),c.list(&[S("Win + D"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_GUI")?,D(7.0)]),c.list(&[S("Win + E"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_GUI")?,D(8.0)]),c.list(&[S("Win + L"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_GUI")?,D(15.0)]),c.list(&[S("Win + R"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_GUI")?,D(21.0)]),c.list(&[S("Win + S"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_GUI")?,D(22.0)]),c.list(&[S("Win + Tab"),c.load("m_incott_index",super::m_incott_index::init,"MODIFIER_GUI")?,D(43.0)])]));
c.define("m_incott_index","INCOTT_BUTTON_ACTIONS",c.list(&{let mut v_v_210=Vec::new();v_v_210.extend(c.items(c.load("m_incott_index",super::m_incott_index::init,"MOUSE_AND_MEDIA_ACTIONS")?)?);v_v_210.extend(c.items(c.method(c.load("m_incott_index",super::m_incott_index::init,"KEY_USAGES")?,S("map"),&[c.func(v_callback_211,false,Some(this),&[])])?)?);v_v_210.extend(c.items(c.method(c.load("m_incott_index",super::m_incott_index::init,"KEY_SHORTCUTS")?,S("map"),&[c.func(v_callback_215,false,Some(this),&[])])?)?);v_v_210}));
c.define("m_incott_index","INCOTT_MACRO_LOOP_MODES",c.list(&[S("untilKeyRelease"),S("untilAnyKey"),S("cycle")]));
c.define("m_incott_index","INCOTT_MACRO_MOUSE_KEYS",c.obj(&[(S("left"),D(240.0)),
(S("right"),D(241.0)),
(S("middle"),D(242.0))]));
c.define("m_incott_index","INCOTT_MACRO_BUFFER_BYTES",D(320.0));
c.define("m_incott_index","INCOTT_MACRO_CHUNK_BYTES",D(32.0));
c.define("m_incott_index","INCOTT_MACRO_CHUNK_COUNT",D(c.num(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_BUFFER_BYTES")?)/c.num(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_CHUNK_BYTES")?)));
c.define("m_incott_index","INCOTT_MACRO_BUFFER_COUNT",D(10.0));
c.define("m_incott_index","INCOTT_MACRO_CHUNK_SETTLE_MS",D(80.0));
c.define("m_incott_index","INCOTT_MACRO_MAX_STEPS",D(71.0));
c.define("m_incott_index","INCOTT_BUTTON_MACRO_MARKER",D(9.0));
c.define("m_incott_index","INCOTT_MACRO_ACTION_LABEL",S("Macro"));
c.define("m_incott_index","INCOTT_DPI_STAGE_COUNT_DEFAULT",D(6.0));
c.define("m_incott_index","INCOTT_DPI_STAGE_COUNT",D(6.0));
c.define("m_incott_index","INCOTT_SUB_LOD",D(1.0));
c.define("m_incott_index","INCOTT_SUB_RIPPLE",D(2.0));
c.define("m_incott_index","INCOTT_SUB_ANGLE_SNAP",D(3.0));
c.define("m_incott_index","INCOTT_SUB_MOTION_SYNC",D(4.0));
c.define("m_incott_index","INCOTT_SUB_PERFORMANCE",D(5.0));
c.define("m_incott_index","INCOTT_SUB_DEBOUNCE",D(1.0));
c.define("m_incott_index","INCOTT_SUB_FIRE_KEY",D(2.0));
c.define("m_incott_index","INCOTT_FIRE_KEY_MAX_TIMES",D(3.0));
c.define("m_incott_index","INCOTT_FIRE_KEY_TIMES_HOLD",D(0.0));
c.define("m_incott_index","INCOTT_FIRE_KEY_MAX_INTERVAL_MS",D(255.0));
c.define("m_incott_index","INCOTT_SUB_SLEEP",D(3.0));
c.define("m_incott_index","INCOTT_SUB_NONE",D(0.0));
c.define("m_incott_index","INCOTT_DPI_MIN",D(50.0));
c.define("m_incott_index","INCOTT_DPI_MAX",D(45000.0));
c.define("m_incott_index","INCOTT_DPI_MAX_PAW3395",D(32000.0));
c.define("m_incott_index","INCOTT_DPI_STEP",D(50.0));
c.define("m_incott_index","INCOTT_DPI_DEFAULT_STAGE_PRESETS",c.list(&[D(400.0),D(800.0),D(1600.0),D(2400.0),D(3200.0),D(6400.0)]));
c.define("m_incott_index","INCOTT_POLLING_STEPS_HZ",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_incott_index","INCOTT_POLLING_STEPS_HZ_WIRED",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_incott_index","INCOTT_POLLING_WIRE_TO_HZ",c.obj(&[(S("0"),D(1000.0)),
(S("1"),D(500.0)),
(S("2"),D(250.0)),
(S("3"),D(125.0)),
(S("4"),D(8000.0)),
(S("5"),D(4000.0)),
(S("6"),D(2000.0))]));
c.define("m_incott_index","INCOTT_POLLING_HZ_TO_WIRE",c.obj(&[(S("1000"),D(0.0)),
(S("500"),D(1.0)),
(S("250"),D(2.0)),
(S("125"),D(3.0)),
(S("8000"),D(4.0)),
(S("4000"),D(5.0)),
(S("2000"),D(6.0))]));
c.define("m_incott_index","INCOTT_LOD_STEPS_TENTHS",c.list(&[D(7.0),D(10.0),D(20.0)]));
c.define("m_incott_index","INCOTT_LOD_WIRE_TO_TENTHS",c.obj(&[(S("0"),D(10.0)),
(S("1"),D(20.0)),
(S("2"),D(7.0))]));
c.define("m_incott_index","INCOTT_LOD_TENTHS_TO_WIRE",c.obj(&[(S("10"),D(0.0)),
(S("20"),D(1.0)),
(S("7"),D(2.0))]));
c.define("m_incott_index","INCOTT_LOD_WIRE_TO_TENTHS_PAW3395",c.obj(&[(S("0"),D(10.0)),
(S("1"),D(20.0))]));
c.define("m_incott_index","INCOTT_LOD_TENTHS_TO_WIRE_PAW3395",c.obj(&[(S("10"),D(0.0)),
(S("20"),D(1.0))]));
c.define("m_incott_index","INCOTT_DEBOUNCE_MIN_MS",D(0.0));
c.define("m_incott_index","INCOTT_DEBOUNCE_MAX_MS",D(30.0));
c.define("m_incott_index","INCOTT_SLEEP_MIN_S",D(1.0));
c.define("m_incott_index","INCOTT_SLEEP_MAX_S",D(900.0));
c.define("m_incott_index","INCOTT_PERFORMANCE_MODE_MIN",D(0.0));
c.define("m_incott_index","INCOTT_PERFORMANCE_MODE_MAX",D(2.0));
c.define("m_incott_index","INCOTT_PERFORMANCE_MODE_NAMES",c.list(&[S("HP"),S("Corded"),S("LP")]));
c.define("m_incott_index","INCOTT_PERFORMANCE_MODE_TO_WIRE",c.obj(&[(S("HP"),D(2.0)),
(S("Corded"),D(1.0)),
(S("LP"),D(0.0))]));
c.define("m_incott_index","INCOTT_PERFORMANCE_MODE_FROM_WIRE",c.obj(&[(S("2"),S("HP")),
(S("1"),S("Corded")),
(S("0"),S("LP"))]));
c.define("m_incott_index","INCOTT_SLEEP_OPTIONS",c.list(&[D(10.0),D(30.0),D(60.0),D(120.0),D(300.0),D(600.0),D(900.0)]));
c.define("m_incott_index","INCOTT_RECEIVER_LED_MODES",c.list(&[S("Connect & polling rate"),S("Battery status"),S("Battery warning")]));
c.define("m_incott_index","INCOTT_TOGGLE_SUB",c.obj(&[(S("motionSync"),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_MOTION_SYNC")?),
(S("angleSnapping"),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_ANGLE_SNAP")?),
(S("rippleControl"),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_RIPPLE")?)]));
c.define("m_incott_index","INCOTT_DPI_AXIS",c.obj(&[(S("both"),D(0.0)),
(S("x"),D(1.0)),
(S("y"),D(2.0))]));
c.define("m_incott_index","INCOTT_MODEL_BY_CODE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1.0),S("Ghero")]),c.list(&[D(2.0),S("G23")]),c.list(&[D(3.0),S("G24")]),c.list(&[D(6.0),S("Zero 29")]),c.list(&[D(8.0),S("G23V2")]),c.list(&[D(9.0),S("Zero 39")]),c.list(&[D(14.0),S("G23V2")])])])?);
c.define("m_incott_index","INCOTT_SENSOR_PAW3395",D(13205.0));
c.define("m_incott_index","INCOTT_SENSOR_PAW3950",D(14672.0));
c.define("m_incott_index","INCOTT_IDENTITY_GUARD",D(1.0));
c.define("m_incott_index","INCOTT_IDENTITY_SENSOR_PAW3950",D(241.0));
c.define("m_incott_index","INCOTT_IDENTITY_8K_RECEIVER",D(2.0));
c.define("m_incott_index","INCOTT_INPUT_BATTERY_CHARGING_THRESHOLD",D(100.0));
c.define("m_incott_index","INCOTT_INPUT_BATTERY_CHARGING_OFFSET",D(128.0));
Ok(U)
}
// incottKeyboardActionCode @ 390
fn v_incottKeyboardActionCode_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_keycode_2=Cell::new(U);
let v_modifiers_3=Cell::new(U);
store(&v_keycode_2,arg(args,0));
let v_v_4=arg(args,1);store(&v_modifiers_3,if v_v_4.undef(){D(0.0)}else{v_v_4});
{

return Ok({if c.truth(B(c.eq(v_modifiers_3.get(),D(0.0)))){D(((c.int(D((c.int(D((c.int(D((c.int(v_keycode_2.get())&c.int(D(255.0)))as f64))<<(c.int(D(8.0))&31))as f64))|c.int(D(128.0)))as f64))as u32)>>(c.int(D(0.0))&31))as f64)}else{D(((c.int(D((c.int(D((c.int(D((c.int(v_keycode_2.get())&c.int(D(255.0)))as f64))<<(c.int(D(16.0))&31))as f64))|c.int(D((c.int(D((c.int(v_modifiers_3.get())&c.int(D(255.0)))as f64))<<(c.int(D(8.0))&31))as f64)))as f64))as u32)>>(c.int(D(0.0))&31))as f64)}});
}
Ok(U)
}
// incottMacroKeyLabel @ 442
fn v_incottMacroKeyLabel_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_6=Cell::new(U);
store(&v_key_6,arg(args,0));
{

if c.truth(B(c.eq(v_key_6.get(),c.get(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_MOUSE_KEYS")?,S("left"))?))){return Ok(S("Left click"));}
if c.truth(B(c.eq(v_key_6.get(),c.get(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_MOUSE_KEYS")?,S("right"))?))){return Ok(S("Right click"));}
if c.truth(B(c.eq(v_key_6.get(),c.get(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_MOUSE_KEYS")?,S("middle"))?))){return Ok(S("Middle click"));}
{'v_loop_7: for elem in c.items(c.load("m_incott_index",super::m_incott_index::init,"KEY_USAGES")?)?{c.step()?;let v_label_8=Cell::new(U);
let v_usage_9=Cell::new(U);let v_v_10=elem;store(&v_label_8,c.get(v_v_10,D(0.0))?);store(&v_usage_9,c.get(v_v_10,D(1.0))?);'v_loop_7_next: {{

if c.truth(B(c.eq(v_usage_9.get(),v_key_6.get()))){return Ok(v_label_8.get());}
}}}}
return Ok(Null);
}
Ok(U)
}
// callback @ 515
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_out_13=caps[0];
let v_step_17=Cell::new(U);
let v_index_18=Cell::new(U);
store(&v_step_17,arg(args,0));
store(&v_index_18,arg(args,1));
{
let v_at_19=Cell::new(U);
store(&v_at_19,c.add(D(4.0),D(c.num(v_index_18.get())*c.num(D(4.0)))));
let _={let obj=c.val(v_out_13);let key=v_at_19.get();c.set(obj,key,D((c.int({if c.truth(c.get(v_step_17.get(),S("press"))?){D(0.0)}else{D(128.0)}})|c.int(D(1.0)))as f64))?};
let _={let obj=c.val(v_out_13);let key=c.add(v_at_19.get(),D(1.0));c.set(obj,key,D((c.int(c.get(v_step_17.get(),S("key"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_13);let key=c.add(v_at_19.get(),D(2.0));c.set(obj,key,D((c.int(c.get(v_step_17.get(),S("delayMs"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_13);let key=c.add(v_at_19.get(),D(3.0));c.set(obj,key,D((c.int(D((c.int(c.get(v_step_17.get(),S("delayMs"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// incottEncodeMacroBuffer @ 503
fn v_incottEncodeMacroBuffer_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macro_12=Cell::new(U);
store(&v_macro_12,arg(args,0));
{
let v_out_13=c.slot(U);
let v_size_14=Cell::new(U);
let v_len_15=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_macro_12.get(),S("bufferId"))?])?));if !c.truth(left){B(c.cmp(c.get(v_macro_12.get(),S("bufferId"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_macro_12.get(),S("bufferId"))?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_BUFFER_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Macro buffer id out of range: "),c.get(v_macro_12.get(),S("bufferId"))?,S("")])])?);
}}
if c.truth(B(c.cmp(c.get(c.get(v_macro_12.get(),S("steps"))?,S("length"))?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_MAX_STEPS")?)>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Macro has "),c.get(c.get(v_macro_12.get(),S("steps"))?,S("length"))?,S(" steps; the buffer holds "),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_MAX_STEPS")?,S("")])])?);
}}
c.assign(v_out_13,c.new_(c.global("Uint8Array"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_BUFFER_BYTES")?])?);
let _={let obj=c.val(v_out_13);let key=D(0.0);c.set(obj,key,D((c.int(c.get(v_macro_12.get(),S("bufferId"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_13);let key=D(1.0);c.set(obj,key,c.method(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_LOOP_MODES")?,S("indexOf"),&[c.get(v_macro_12.get(),S("loop"))?])?)?};
let _={let obj=c.val(v_out_13);let key=D(2.0);c.set(obj,key,D((c.int(c.get(v_macro_12.get(),S("cycles"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_13);let key=D(3.0);c.set(obj,key,D((c.int(D((c.int(c.get(v_macro_12.get(),S("cycles"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _=c.method(c.get(v_macro_12.get(),S("steps"))?,S("forEach"),&[c.func(v_callback_16,false,Some(this),&[v_out_13])])?;
let _=c.method(c.val(v_out_13),S("set"),&[c.list(&[D(77.0),D(97.0),D(99.0),D(114.0),D(111.0)]),D(288.0)])?;
let _={let obj=c.val(v_out_13);let key=D(293.0);c.set(obj,key,c.add(D(49.0),c.get(v_macro_12.get(),S("bufferId"))?))?};
store(&v_size_14,c.add(D(c.num(c.add(c.get(c.get(v_macro_12.get(),S("steps"))?,S("length"))?,D(1.0)))*c.num(D(4.0))),D(128.0)));
let _={let obj=c.val(v_out_13);let key=D(304.0);c.set(obj,key,D((c.int(v_size_14.get())&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_13);let key=D(305.0);c.set(obj,key,D((c.int(D((c.int(v_size_14.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_13);let key=D(306.0);c.set(obj,key,D((c.int(D((c.int(v_size_14.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_13);let key=D(307.0);c.set(obj,key,D((c.int(D((c.int(v_size_14.get())>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_13);let key=D(308.0);c.set(obj,key,D(16.0))?};
let _={let obj=c.val(v_out_13);let key=D(310.0);c.set(obj,key,D(232.0))?};
let _={let obj=c.val(v_out_13);let key=D(311.0);c.set(obj,key,D(232.0))?};
let _={let obj=c.val(v_out_13);let key=D(312.0);c.set(obj,key,D((c.int(c.get(v_macro_12.get(),S("uid"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_13);let key=D(313.0);c.set(obj,key,D((c.int(D(((c.int(c.get(v_macro_12.get(),S("uid"))?)as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_13);let key=D(314.0);c.set(obj,key,D((c.int(D(((c.int(c.get(v_macro_12.get(),S("uid"))?)as u32)>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_13);let key=D(315.0);c.set(obj,key,D((c.int(D(((c.int(c.get(v_macro_12.get(),S("uid"))?)as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64))?};
store(&v_len_15,D(c.num(c.get(c.get(v_macro_12.get(),S("steps"))?,S("length"))?)*c.num(D(2.0))));
let _={let obj=c.val(v_out_13);let key=D(316.0);c.set(obj,key,D((c.int(v_len_15.get())&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_13);let key=D(317.0);c.set(obj,key,D((c.int(D((c.int(v_len_15.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_13);let key=D(318.0);c.set(obj,key,c.get(c.get(v_macro_12.get(),S("steps"))?,S("length"))?)?};
return Ok(c.val(v_out_13));
}
Ok(U)
}
// incottEncodeMacroChunkHeader @ 555
fn v_incottEncodeMacroChunkHeader_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_chunkIndex_21=Cell::new(U);
let v_bufferId_22=Cell::new(U);
store(&v_chunkIndex_21,arg(args,0));
store(&v_bufferId_22,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_chunkIndex_21.get()])?));if !c.truth(left){B(c.cmp(v_chunkIndex_21.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_chunkIndex_21.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_CHUNK_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Macro chunk index out of range: "),v_chunkIndex_21.get(),S("")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_bufferId_22.get()])?));if !c.truth(left){B(c.cmp(v_bufferId_22.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_bufferId_22.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_BUFFER_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Macro buffer id out of range: "),v_bufferId_22.get(),S("")])])?);
}}
return Ok(c.call(c.load("m_incott_index",super::m_incott_index::init,"payload")?,U,&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_MACRO_CHUNK")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_CHUNK_COUNT")?,v_chunkIndex_21.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_CHUNK_BYTES")?,v_bufferId_22.get()])?);
}
Ok(U)
}
// callback @ 569
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_buffer_24=caps[0];
let v___26=Cell::new(U);
let v_index_27=Cell::new(U);
store(&v___26,arg(args,0));
store(&v_index_27,arg(args,1));
Ok(c.method(c.val(v_buffer_24),S("slice"),&[D(c.num(v_index_27.get())*c.num(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_CHUNK_BYTES")?)),D(c.num(c.add(v_index_27.get(),D(1.0)))*c.num(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_CHUNK_BYTES")?))])?)
}
// incottMacroChunks @ 565
fn v_incottMacroChunks_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buffer_24=c.slot(U);
c.assign(v_buffer_24,arg(args,0));
{

if c.truth(B(!c.eq(c.get(c.val(v_buffer_24),S("length"))?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_BUFFER_BYTES")?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Macro buffer must be "),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_BUFFER_BYTES")?,S(" bytes, got "),c.get(c.val(v_buffer_24),S("length"))?,S("")])])?);
}}
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_CHUNK_COUNT")?)]),c.func(v_callback_25,false,Some(this),&[v_buffer_24])])?);
}
Ok(U)
}
// incottButtonActionLabel @ 582
fn v_incottButtonActionLabel_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_29=Cell::new(U);
store(&v_code_29,arg(args,0));
{

{'v_loop_30: for elem in c.items(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_BUTTON_ACTIONS")?)?{c.step()?;let v_label_31=Cell::new(U);
let v_value_32=Cell::new(U);let v_v_33=elem;store(&v_label_31,c.get(v_v_33,D(0.0))?);store(&v_value_32,c.get(v_v_33,D(1.0))?);'v_loop_30_next: {{

if c.truth(B(c.eq(v_value_32.get(),v_code_29.get()))){return Ok(v_label_31.get());}
}}}}
if c.truth(B(c.eq(D((c.int(v_code_29.get())&c.int(D(65535.0)))as f64),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_BUTTON_MACRO_MARKER")?))){{
let v_slot_34=Cell::new(U);
store(&v_slot_34,D(((c.int(v_code_29.get())as u32)>>(c.int(D(16.0))&31))as f64));
if c.truth(B(c.cmp(v_slot_34.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_BUFFER_COUNT")?)<0.0)){return Ok(c.concat(&[S("Macro "),c.add(v_slot_34.get(),D(1.0)),S("")]));}
}}
return Ok(Null);
}
Ok(U)
}
// incottButtonActionCode @ 597
fn v_incottButtonActionCode_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_36=Cell::new(U);
store(&v_label_36,arg(args,0));
{

{'v_loop_37: for elem in c.items(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_BUTTON_ACTIONS")?)?{c.step()?;let v_name_38=Cell::new(U);
let v_value_39=Cell::new(U);let v_v_40=elem;store(&v_name_38,c.get(v_v_40,D(0.0))?);store(&v_value_39,c.get(v_v_40,D(1.0))?);'v_loop_37_next: {{

if c.truth(B(c.eq(v_name_38.get(),v_label_36.get()))){return Ok(v_value_39.get());}
}}}}
return Ok(Null);
}
Ok(U)
}
// incottMacroSlotForButton @ 626
fn v_incottMacroSlotForButton_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_42=Cell::new(U);
store(&v_button_42,arg(args,0));
{

return Ok(c.method(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_BUTTON_NAMES")?,S("indexOf"),&[v_button_42.get()])?);
}
Ok(U)
}
// incottMacroBindingForButton @ 630
fn v_incottMacroBindingForButton_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_44=Cell::new(U);
store(&v_button_44,arg(args,0));
{

return Ok(D(((c.int(D((c.int(D((c.int(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottMacroSlotForButton")?,U,&[v_button_44.get()])?)<<(c.int(D(16.0))&31))as f64))|c.int(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_BUTTON_MACRO_MARKER")?))as f64))as u32)>>(c.int(D(0.0))&31))as f64));
}
Ok(U)
}
// incottMacroSlotFromBinding @ 637
fn v_incottMacroSlotFromBinding_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_46=Cell::new(U);
store(&v_code_46,arg(args,0));
{
let v_slot_47=Cell::new(U);
if c.truth(B(!c.eq(D((c.int(v_code_46.get())&c.int(D(65535.0)))as f64),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_BUTTON_MACRO_MARKER")?))){return Ok(Null);}
store(&v_slot_47,D(((c.int(v_code_46.get())as u32)>>(c.int(D(16.0))&31))as f64));
return Ok({if c.truth(B(c.cmp(v_slot_47.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_BUFFER_COUNT")?)<0.0)){v_slot_47.get()}else{Null}});
}
Ok(U)
}
// incottDpiMaxForSensor @ 784
fn v_incottDpiMaxForSensor_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensorId_49=Cell::new(U);
store(&v_sensorId_49,arg(args,0));
{

return Ok({if c.truth(B(c.eq(v_sensorId_49.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SENSOR_PAW3395")?))){c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_MAX_PAW3395")?}else{c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_MAX")?}});
}
Ok(U)
}
// incottLiftOffStepsForSensor @ 865
fn v_incottLiftOffStepsForSensor_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensorId_51=Cell::new(U);
store(&v_sensorId_51,arg(args,0));
{

return Ok({if c.truth(B(c.eq(v_sensorId_51.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SENSOR_PAW3395")?))){c.list(&[D(10.0),D(20.0)])}else{c.load("m_incott_index",super::m_incott_index::init,"INCOTT_LOD_STEPS_TENTHS")?}});
}
Ok(U)
}
// lodWireToTenths @ 868
fn v_lodWireToTenths_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensorId_53=Cell::new(U);
store(&v_sensorId_53,arg(args,0));
{

return Ok({if c.truth(B(c.eq(v_sensorId_53.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SENSOR_PAW3395")?))){c.load("m_incott_index",super::m_incott_index::init,"INCOTT_LOD_WIRE_TO_TENTHS_PAW3395")?}else{c.load("m_incott_index",super::m_incott_index::init,"INCOTT_LOD_WIRE_TO_TENTHS")?}});
}
Ok(U)
}
// lodTenthsToWire @ 871
fn v_lodTenthsToWire_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensorId_55=Cell::new(U);
store(&v_sensorId_55,arg(args,0));
{

return Ok({if c.truth(B(c.eq(v_sensorId_55.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SENSOR_PAW3395")?))){c.load("m_incott_index",super::m_incott_index::init,"INCOTT_LOD_TENTHS_TO_WIRE_PAW3395")?}else{c.load("m_incott_index",super::m_incott_index::init,"INCOTT_LOD_TENTHS_TO_WIRE")?}});
}
Ok(U)
}
// incottPerformanceModeToWire @ 905
fn v_incottPerformanceModeToWire_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_57=Cell::new(U);
store(&v_name_57,arg(args,0));
{

return Ok({let left=c.get(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_PERFORMANCE_MODE_TO_WIRE")?,v_name_57.get())?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// incottPerformanceModeFromWire @ 909
fn v_incottPerformanceModeFromWire_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wire_59=Cell::new(U);
store(&v_wire_59,arg(args,0));
{

return Ok({let left=c.get(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_PERFORMANCE_MODE_FROM_WIRE")?,v_wire_59.get())?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 936
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_out_62=caps[0];
let v_value_64=Cell::new(U);
let v_index_65=Cell::new(U);
store(&v_value_64,arg(args,0));
store(&v_index_65,arg(args,1));
{

let _={let obj=c.val(v_out_62);let key=v_index_65.get();c.set(obj,key,D((c.int(v_value_64.get())&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// payload @ 934
fn v_payload_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_values_61=Cell::new(U);
store(&v_values_61,c.list(args.get(0..).unwrap_or_default()));
{
let v_out_62=c.slot(U);
c.assign(v_out_62,c.new_(c.global("Uint8Array"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_PAYLOAD_LENGTH")?])?);
let _=c.method(v_values_61.get(),S("forEach"),&[c.func(v_callback_63,false,Some(this),&[v_out_62])])?;
return Ok(c.val(v_out_62));
}
Ok(U)
}
// incottValidateDpi @ 948
fn v_incottValidateDpi_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_67=Cell::new(U);
store(&v_dpi_67,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_67.get()])?));if !c.truth(left){B(c.cmp(v_dpi_67.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_67.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_67.get())%c.num(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI out of range: "),v_dpi_67.get(),S("")])])?);
}}
}
Ok(U)
}
// incottEncodeSetDpi @ 986
fn v_incottEncodeSetDpi_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_69=Cell::new(U);
let v_dpi_70=Cell::new(U);
let v_axis_71=Cell::new(U);
store(&v_stage_69,arg(args,0));
store(&v_dpi_70,arg(args,1));
let v_v_72=arg(args,2);store(&v_axis_71,if v_v_72.undef(){S("both")}else{v_v_72});
{
let v_wire_73=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_69.get()])?));if !c.truth(left){B(c.cmp(v_stage_69.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_69.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage out of range: "),v_stage_69.get(),S("")])])?);
}}
let _=c.call(c.load("m_incott_index",super::m_incott_index::init,"incottValidateDpi")?,U,&[v_dpi_70.get()])?;
store(&v_wire_73,D(c.num(D(c.num(v_dpi_70.get())/c.num(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_STEP")?)))-c.num(D(1.0))));
return Ok(c.call(c.load("m_incott_index",super::m_incott_index::init,"payload")?,U,&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_SET_DPI")?,v_stage_69.get(),D((c.int(v_wire_73.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_wire_73.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D(0.0),D(0.0),D(0.0),c.get(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_AXIS")?,v_axis_71.get())?])?);
}
Ok(U)
}
// incottEncodeQueryDpiAxis @ 1004
fn v_incottEncodeQueryDpiAxis_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_75=Cell::new(U);
let v_axis_76=Cell::new(U);
store(&v_stage_75,arg(args,0));
store(&v_axis_76,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_75.get()])?));if !c.truth(left){B(c.cmp(v_stage_75.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_75.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage out of range: "),v_stage_75.get(),S("")])])?);
}}
return Ok(c.call(c.load("m_incott_index",super::m_incott_index::init,"payload")?,U,&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_DPI_STAGE_VALUE")?,v_stage_75.get(),c.get(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_AXIS")?,v_axis_76.get())?])?);
}
Ok(U)
}
// incottEncodeSetDpiCycle @ 1024
fn v_incottEncodeSetDpiCycle_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_78=Cell::new(U);
let v_stage_79=Cell::new(U);
store(&v_count_78,arg(args,0));
store(&v_stage_79,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_count_78.get()])?));if !c.truth(left){B(c.cmp(v_count_78.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_count_78.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_STAGE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage count out of range: "),v_count_78.get(),S("")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_79.get()])?));if !c.truth(left){B(c.cmp(v_stage_79.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_79.get(),v_count_78.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage "),v_stage_79.get(),S(" out of range for a "),v_count_78.get(),S("-stage cycle")])])?);
}}
return Ok(c.call(c.load("m_incott_index",super::m_incott_index::init,"payload")?,U,&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_SET_DPI_STAGE")?,v_count_78.get(),v_stage_79.get()])?);
}
Ok(U)
}
// incottEncodeSetPollingRate @ 1033
fn v_incottEncodeSetPollingRate_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_81=Cell::new(U);
store(&v_hz_81,arg(args,0));
{
let v_wire_82=Cell::new(U);
store(&v_wire_82,c.get(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_POLLING_HZ_TO_WIRE")?,v_hz_81.get())?);
if c.truth(B(c.eq(v_wire_82.get(),U))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported polling rate: "),v_hz_81.get(),S(" Hz")])])?);}
return Ok(c.call(c.load("m_incott_index",super::m_incott_index::init,"payload")?,U,&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_SET_POLLING")?,v_wire_82.get()])?);
}
Ok(U)
}
// incottEncodeSetLiftOff @ 1041
fn v_incottEncodeSetLiftOff_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_tenthsMm_84=Cell::new(U);
let v_sensorId_85=Cell::new(U);
store(&v_tenthsMm_84,arg(args,0));
let v_v_86=arg(args,1);store(&v_sensorId_85,if v_v_86.undef(){Null}else{v_v_86});
{
let v_wire_87=Cell::new(U);
store(&v_wire_87,c.get(c.call(c.load("m_incott_index",super::m_incott_index::init,"lodTenthsToWire")?,U,&[v_sensorId_85.get()])?,v_tenthsMm_84.get())?);
if c.truth(B(c.eq(v_wire_87.get(),U))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported lift-off distance: "),v_tenthsMm_84.get(),S("")])])?);}
return Ok(c.call(c.load("m_incott_index",super::m_incott_index::init,"payload")?,U,&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_SET_SENSOR")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_LOD")?,v_wire_87.get()])?);
}
Ok(U)
}
// incottEncodeSetToggle @ 1047
fn v_incottEncodeSetToggle_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_kind_89=Cell::new(U);
let v_on_90=Cell::new(U);
store(&v_kind_89,arg(args,0));
store(&v_on_90,arg(args,1));
{

return Ok(c.call(c.load("m_incott_index",super::m_incott_index::init,"payload")?,U,&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_SET_SENSOR")?,c.get(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_TOGGLE_SUB")?,v_kind_89.get())?,{if c.truth(v_on_90.get()){D(1.0)}else{D(0.0)}}])?);
}
Ok(U)
}
// incottEncodeSetButtonBinding @ 1061
fn v_incottEncodeSetButtonBinding_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_92=Cell::new(U);
let v_code_93=Cell::new(U);
store(&v_button_92,arg(args,0));
store(&v_code_93,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_button_92.get()])?));if !c.truth(left){B(c.cmp(v_button_92.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_button_92.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_BUTTON_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Button index out of range: "),v_button_92.get(),S("")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_code_93.get()])?));if !c.truth(left){B(c.cmp(v_code_93.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_code_93.get(),D(4294967295.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Button action code out of range: "),v_code_93.get(),S("")])])?);
}}
return Ok(c.call(c.load("m_incott_index",super::m_incott_index::init,"payload")?,U,&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_SET_BUTTON")?,v_button_92.get(),D((c.int(v_code_93.get())&c.int(D(255.0)))as f64),D((c.int(D(((c.int(v_code_93.get())as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D(((c.int(v_code_93.get())as u32)>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D(((c.int(v_code_93.get())as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64)])?);
}
Ok(U)
}
// incottEncodeSetPerformanceMode @ 1078
fn v_incottEncodeSetPerformanceMode_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_95=Cell::new(U);
store(&v_mode_95,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_mode_95.get()])?));if !c.truth(left){B(c.cmp(v_mode_95.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_PERFORMANCE_MODE_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_mode_95.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_PERFORMANCE_MODE_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Performance mode out of range: "),v_mode_95.get(),S("")])])?);
}}
return Ok(c.call(c.load("m_incott_index",super::m_incott_index::init,"payload")?,U,&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_SET_SENSOR")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_PERFORMANCE")?,v_mode_95.get()])?);
}
Ok(U)
}
// incottEncodeSetDebounce @ 1084
fn v_incottEncodeSetDebounce_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_97=Cell::new(U);
store(&v_ms_97,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_ms_97.get()])?));if !c.truth(left){B(c.cmp(v_ms_97.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DEBOUNCE_MIN_MS")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_ms_97.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Debounce out of range: "),v_ms_97.get(),S(" ms")])])?);
}}
return Ok(c.call(c.load("m_incott_index",super::m_incott_index::init,"payload")?,U,&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_SET_TIMING")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_DEBOUNCE")?,v_ms_97.get()])?);
}
Ok(U)
}
// incottEncodeSetSleep @ 1090
fn v_incottEncodeSetSleep_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_99=Cell::new(U);
store(&v_seconds_99,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_seconds_99.get()])?));if !c.truth(left){B(c.cmp(v_seconds_99.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SLEEP_MIN_S")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_seconds_99.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SLEEP_MAX_S")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Sleep timer out of range: "),v_seconds_99.get(),S(" s")])])?);
}}
return Ok(c.call(c.load("m_incott_index",super::m_incott_index::init,"payload")?,U,&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_SET_TIMING")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_SLEEP")?,D((c.int(v_seconds_99.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_seconds_99.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)])?);
}
Ok(U)
}
// incottEncodeSetReceiverLed @ 1096
fn v_incottEncodeSetReceiverLed_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_101=Cell::new(U);
store(&v_mode_101,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_mode_101.get()])?));if !c.truth(left){B(c.cmp(v_mode_101.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_mode_101.get(),c.get(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_RECEIVER_LED_MODES")?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Receiver LED mode out of range: "),v_mode_101.get(),S("")])])?);
}}
return Ok(c.call(c.load("m_incott_index",super::m_incott_index::init,"payload")?,U,&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_SET_RECEIVER_LED")?,v_mode_101.get()])?);
}
Ok(U)
}
// incottEncodeQuery @ 1102
fn v_incottEncodeQuery_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cmd_103=Cell::new(U);
let v_sub_104=Cell::new(U);
store(&v_cmd_103,arg(args,0));
let v_v_105=arg(args,1);store(&v_sub_104,if v_v_105.undef(){c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_NONE")?}else{v_v_105});
{

return Ok(c.call(c.load("m_incott_index",super::m_incott_index::init,"payload")?,U,&[v_cmd_103.get(),v_sub_104.get()])?);
}
Ok(U)
}
// incottFrameMatches @ 1141
fn v_incottFrameMatches_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_107=Cell::new(U);
let v_cmd_108=Cell::new(U);
let v_sub_109=Cell::new(U);
let v_axis_110=Cell::new(U);
store(&v_frame_107,arg(args,0));
store(&v_cmd_108,arg(args,1));
store(&v_sub_109,arg(args,2));
let v_v_111=arg(args,3);store(&v_axis_110,if v_v_111.undef(){Null}else{v_v_111});
{

if c.truth(B(c.cmp(c.get(v_frame_107.get(),S("length"))?,D(3.0))<0.0)){return Ok(B(false));}
if c.truth(B(!c.eq(c.get(v_frame_107.get(),D(0.0))?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_REPORT_ID")?))){return Ok(B(false));}
if c.truth(B(!c.eq(c.get(v_frame_107.get(),D(1.0))?,v_cmd_108.get()))){return Ok(B(false));}
if c.truth({let left=B(!c.eq(v_sub_109.get(),Null));if c.truth(left){B(!c.eq(c.get(v_frame_107.get(),D(2.0))?,v_sub_109.get()))}else{left}}){return Ok(B(false));}
if c.truth({let left=B(!c.eq(v_axis_110.get(),Null));if c.truth(left){B(!c.eq(c.get(v_frame_107.get(),D(8.0))?,v_axis_110.get()))}else{left}}){return Ok(B(false));}
return Ok(B(true));
}
Ok(U)
}
// incottDecodeDpiCycle @ 1176
fn v_incottDecodeDpiCycle_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_113=Cell::new(U);
store(&v_frame_113,arg(args,0));
{
let v_count_114=Cell::new(U);
let v_active_115=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottFrameMatches")?,U,&[v_frame_113.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_DPI_STAGE")?,Null])?))){return Ok(Null);}
store(&v_count_114,c.get(v_frame_113.get(),D(2.0))?);
store(&v_active_115,c.get(v_frame_113.get(),D(3.0))?);
if c.truth({let left=B(c.eq(v_count_114.get(),U));if !c.truth(left){B(c.eq(v_active_115.get(),U))}else{left}}){return Ok(Null);}
if c.truth({let left=B(c.cmp(v_count_114.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_count_114.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_STAGE_COUNT")?)>0.0)}else{left}}){return Ok(Null);}
if c.truth(B(c.cmp(v_active_115.get(),v_count_114.get())>=0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("count"),v_count_114.get()),
(S("active"),v_active_115.get())]));
}
Ok(U)
}
// incottDecodeDpiStage @ 1201
fn v_incottDecodeDpiStage_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_117=Cell::new(U);
let v_stage_118=Cell::new(U);
store(&v_frame_117,arg(args,0));
store(&v_stage_118,arg(args,1));
{
let v_wire_119=Cell::new(U);
let v_dpi_120=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottFrameMatches")?,U,&[v_frame_117.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_DPI_STAGE_VALUE")?,v_stage_118.get()])?))){return Ok(Null);}
if c.truth(B(c.cmp(c.get(v_frame_117.get(),S("length"))?,D(5.0))<0.0)){return Ok(Null);}
store(&v_wire_119,D((c.int(c.get(v_frame_117.get(),D(3.0))?)|c.int(D((c.int(c.get(v_frame_117.get(),D(4.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_dpi_120,D(c.num(c.add(v_wire_119.get(),D(1.0)))*c.num(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_STEP")?)));
return Ok({if c.truth({let left=B(c.cmp(v_dpi_120.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_MIN")?)>=0.0);if c.truth(left){B(c.cmp(v_dpi_120.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_MAX")?)<=0.0)}else{left}}){v_dpi_120.get()}else{Null}});
}
Ok(U)
}
// incottDecodeDpiStageAxis @ 1214
fn v_incottDecodeDpiStageAxis_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_122=Cell::new(U);
let v_stage_123=Cell::new(U);
let v_axis_124=Cell::new(U);
store(&v_frame_122,arg(args,0));
store(&v_stage_123,arg(args,1));
store(&v_axis_124,arg(args,2));
{
let v_wire_125=Cell::new(U);
let v_dpi_126=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottFrameMatches")?,U,&[v_frame_122.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_DPI_STAGE_VALUE")?,v_stage_123.get(),c.get(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_AXIS")?,v_axis_124.get())?])?))){{

return Ok(Null);
}}
if c.truth(B(c.cmp(c.get(v_frame_122.get(),S("length"))?,D(5.0))<0.0)){return Ok(Null);}
store(&v_wire_125,D((c.int(c.get(v_frame_122.get(),D(3.0))?)|c.int(D((c.int(c.get(v_frame_122.get(),D(4.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_dpi_126,D(c.num(c.add(v_wire_125.get(),D(1.0)))*c.num(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_STEP")?)));
return Ok({if c.truth({let left=B(c.cmp(v_dpi_126.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_MIN")?)>=0.0);if c.truth(left){B(c.cmp(v_dpi_126.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_MAX")?)<=0.0)}else{left}}){v_dpi_126.get()}else{Null}});
}
Ok(U)
}
// incottDecodePollingRate @ 1232
fn v_incottDecodePollingRate_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_128=Cell::new(U);
store(&v_frame_128,arg(args,0));
{

if c.truth(B(!c.truth(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottFrameMatches")?,U,&[v_frame_128.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_POLLING")?,Null])?))){return Ok(Null);}
return Ok({let left=c.get(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_POLLING_WIRE_TO_HZ")?,{let left=c.get(v_frame_128.get(),D(2.0))?;if left.nil(){D(-c.num(D(1.0)))}else{left}})?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// incottDecodeLiftOff @ 1246
fn v_incottDecodeLiftOff_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_130=Cell::new(U);
let v_sensorId_131=Cell::new(U);
store(&v_frame_130,arg(args,0));
let v_v_132=arg(args,1);store(&v_sensorId_131,if v_v_132.undef(){Null}else{v_v_132});
{

if c.truth(B(!c.truth(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottFrameMatches")?,U,&[v_frame_130.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_SENSOR")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_NONE")?])?))){return Ok(Null);}
if c.truth(B(c.cmp(c.get(v_frame_130.get(),S("length"))?,D(8.0))<0.0)){return Ok(Null);}
return Ok({let left=c.get(c.call(c.load("m_incott_index",super::m_incott_index::init,"lodWireToTenths")?,U,&[v_sensorId_131.get()])?,D((c.int(c.get(v_frame_130.get(),D(7.0))?)>>(c.int(D(4.0))&31))as f64))?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// incottDecodeLiftOffDirect @ 1263
fn v_incottDecodeLiftOffDirect_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_134=Cell::new(U);
let v_sensorId_135=Cell::new(U);
store(&v_frame_134,arg(args,0));
let v_v_136=arg(args,1);store(&v_sensorId_135,if v_v_136.undef(){Null}else{v_v_136});
{
let v_wire_137=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottFrameMatches")?,U,&[v_frame_134.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_SENSOR")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_LOD")?])?))){return Ok(Null);}
store(&v_wire_137,c.get(v_frame_134.get(),D(3.0))?);
return Ok({if c.truth(B(!c.eq(v_wire_137.get(),U))){{let left=c.get(c.call(c.load("m_incott_index",super::m_incott_index::init,"lodWireToTenths")?,U,&[v_sensorId_135.get()])?,v_wire_137.get())?;if left.nil(){Null}else{left}}}else{Null}});
}
Ok(U)
}
// incottDecodeMotionSync @ 1278
fn v_incottDecodeMotionSync_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_139=Cell::new(U);
store(&v_frame_139,arg(args,0));
{
let v_nibble_140=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottFrameMatches")?,U,&[v_frame_139.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_SENSOR")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_NONE")?])?))){return Ok(Null);}
if c.truth(B(c.cmp(c.get(v_frame_139.get(),S("length"))?,D(8.0))<0.0)){return Ok(Null);}
store(&v_nibble_140,D((c.int(c.get(v_frame_139.get(),D(7.0))?)&c.int(D(15.0)))as f64));
return Ok({if c.truth(B(c.eq(v_nibble_140.get(),D(1.0)))){B(true)}else{{if c.truth(B(c.eq(v_nibble_140.get(),D(0.0)))){B(false)}else{Null}}}});
}
Ok(U)
}
// incottDecodeToggle @ 1286
fn v_incottDecodeToggle_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_142=Cell::new(U);
let v_sub_143=Cell::new(U);
store(&v_frame_142,arg(args,0));
store(&v_sub_143,arg(args,1));
{
let v_value_144=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottFrameMatches")?,U,&[v_frame_142.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_SENSOR")?,{let left=v_sub_143.get();if left.nil(){Null}else{left}}])?))){return Ok(Null);}
store(&v_value_144,c.get(v_frame_142.get(),D(3.0))?);
if c.truth(B(c.eq(v_value_144.get(),D(1.0)))){return Ok(B(true));}
if c.truth(B(c.eq(v_value_144.get(),D(0.0)))){return Ok(B(false));}
return Ok(Null);
}
Ok(U)
}
// incottDecodePerformanceMode @ 1307
fn v_incottDecodePerformanceMode_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_146=Cell::new(U);
store(&v_frame_146,arg(args,0));
{
let v_value_147=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottFrameMatches")?,U,&[v_frame_146.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_SENSOR")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_PERFORMANCE")?])?))){return Ok(Null);}
store(&v_value_147,c.get(v_frame_146.get(),D(3.0))?);
return Ok({if c.truth({let left={let left=B(!c.eq(v_value_147.get(),U));if c.truth(left){B(c.cmp(v_value_147.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_PERFORMANCE_MODE_MIN")?)>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_value_147.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_PERFORMANCE_MODE_MAX")?)<=0.0)}else{left}}){v_value_147.get()}else{Null}});
}
Ok(U)
}
// incottDecodeDebounce @ 1315
fn v_incottDecodeDebounce_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_149=Cell::new(U);
store(&v_frame_149,arg(args,0));
{
let v_value_150=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottFrameMatches")?,U,&[v_frame_149.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_TIMING")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_DEBOUNCE")?])?))){return Ok(Null);}
store(&v_value_150,{let left=c.get(v_frame_149.get(),D(3.0))?;if left.nil(){D(-c.num(D(1.0)))}else{left}});
return Ok({if c.truth({let left=B(c.cmp(v_value_150.get(),D(0.0))>=0.0);if c.truth(left){B(c.cmp(v_value_150.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DEBOUNCE_MAX_MS")?)<=0.0)}else{left}}){v_value_150.get()}else{Null}});
}
Ok(U)
}
// incottDecodeSleep @ 1321
fn v_incottDecodeSleep_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_152=Cell::new(U);
store(&v_frame_152,arg(args,0));
{
let v_value_153=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottFrameMatches")?,U,&[v_frame_152.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_TIMING")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_SLEEP")?])?))){return Ok(Null);}
if c.truth(B(c.cmp(c.get(v_frame_152.get(),S("length"))?,D(5.0))<0.0)){return Ok(Null);}
store(&v_value_153,D((c.int(c.get(v_frame_152.get(),D(3.0))?)|c.int(D((c.int(c.get(v_frame_152.get(),D(4.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
return Ok({if c.truth({let left=B(c.cmp(v_value_153.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SLEEP_MIN_S")?)>=0.0);if c.truth(left){B(c.cmp(v_value_153.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SLEEP_MAX_S")?)<=0.0)}else{left}}){v_value_153.get()}else{Null}});
}
Ok(U)
}
// incottEncodeSetFireKey @ 1336
fn v_incottEncodeSetFireKey_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_times_155=Cell::new(U);
let v_intervalMs_156=Cell::new(U);
store(&v_times_155,arg(args,0));
store(&v_intervalMs_156,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_times_155.get()])?));if !c.truth(left){B(c.cmp(v_times_155.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_times_155.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_FIRE_KEY_MAX_TIMES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Fire key times out of range: "),v_times_155.get(),S("")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_intervalMs_156.get()])?));if !c.truth(left){B(c.cmp(v_intervalMs_156.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_intervalMs_156.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_FIRE_KEY_MAX_INTERVAL_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Fire key interval out of range: "),v_intervalMs_156.get(),S(" ms")])])?);
}}
return Ok(c.call(c.load("m_incott_index",super::m_incott_index::init,"payload")?,U,&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_SET_TIMING")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_FIRE_KEY")?,v_times_155.get(),v_intervalMs_156.get()])?);
}
Ok(U)
}
// incottDecodeFireKey @ 1346
fn v_incottDecodeFireKey_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_158=Cell::new(U);
store(&v_frame_158,arg(args,0));
{
let v_times_159=Cell::new(U);
let v_intervalMs_160=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottFrameMatches")?,U,&[v_frame_158.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_TIMING")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_FIRE_KEY")?])?))){return Ok(Null);}
if c.truth(B(c.cmp(c.get(v_frame_158.get(),S("length"))?,D(5.0))<0.0)){return Ok(Null);}
store(&v_times_159,c.get(v_frame_158.get(),D(3.0))?);
store(&v_intervalMs_160,c.get(v_frame_158.get(),D(4.0))?);
if c.truth(B(c.cmp(v_times_159.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_FIRE_KEY_MAX_TIMES")?)>0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("times"),v_times_159.get()),
(S("intervalMs"),v_intervalMs_160.get())]));
}
Ok(U)
}
// incottDecodeReceiverLed @ 1357
fn v_incottDecodeReceiverLed_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_162=Cell::new(U);
store(&v_frame_162,arg(args,0));
{
let v_value_163=Cell::new(U);
if c.truth({let left=B(!c.eq(c.get(v_frame_162.get(),D(0.0))?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_REPORT_ID")?));if !c.truth(left){B(!c.eq(c.get(v_frame_162.get(),D(1.0))?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_RECEIVER_LED")?))}else{left}}){return Ok(Null);}
store(&v_value_163,{let left=c.get(v_frame_162.get(),D(2.0))?;if left.nil(){D(-c.num(D(1.0)))}else{left}});
return Ok({if c.truth({let left=B(c.cmp(v_value_163.get(),D(0.0))>=0.0);if c.truth(left){B(c.cmp(v_value_163.get(),c.get(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_RECEIVER_LED_MODES")?,S("length"))?)<0.0)}else{left}}){v_value_163.get()}else{Null}});
}
Ok(U)
}
// incottDecodeBattery @ 1378
fn v_incottDecodeBattery_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_165=Cell::new(U);
store(&v_frame_165,arg(args,0));
{
let v_value_166=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottFrameMatches")?,U,&[v_frame_165.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_BATTERY")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_BATTERY")?])?))){return Ok(Null);}
store(&v_value_166,c.get(v_frame_165.get(),D(6.0))?);
return Ok({if c.truth({let left={let left=B(!c.eq(v_value_166.get(),U));if c.truth(left){B(c.cmp(v_value_166.get(),D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_value_166.get(),D(100.0))<=0.0)}else{left}}){v_value_166.get()}else{Null}});
}
Ok(U)
}
// incottDecodeInputStatus @ 1437
fn v_incottDecodeInputStatus_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte0_168=Cell::new(U);
let v_byte1_169=Cell::new(U);
store(&v_byte0_168,arg(args,0));
store(&v_byte1_169,arg(args,1));
{
let v_charging_170=Cell::new(U);
let v_batteryPercent_171=Cell::new(U);
if c.truth({let left={let left=B(c.eq(v_byte0_168.get(),U));if !c.truth(left){B(c.cmp(v_byte0_168.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_byte0_168.get(),D(255.0))>0.0)}else{left}}){return Ok(Null);}
if c.truth({let left={let left=B(c.eq(v_byte1_169.get(),U));if !c.truth(left){B(c.cmp(v_byte1_169.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_byte1_169.get(),D(255.0))>0.0)}else{left}}){return Ok(Null);}
store(&v_charging_170,B(c.cmp(v_byte0_168.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_INPUT_BATTERY_CHARGING_THRESHOLD")?)>0.0));
store(&v_batteryPercent_171,{if c.truth(v_charging_170.get()){D(c.num(v_byte0_168.get())-c.num(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_INPUT_BATTERY_CHARGING_OFFSET")?))}else{v_byte0_168.get()}});
if c.truth({let left=B(c.cmp(v_batteryPercent_171.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(v_batteryPercent_171.get(),D(100.0))>0.0)}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("batteryPercent"),v_batteryPercent_171.get()),
(S("charging"),v_charging_170.get()),
(S("dpiStageIndex"),D((c.int(D((c.int(v_byte1_169.get())>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64)),
(S("pollingIndex"),D((c.int(v_byte1_169.get())&c.int(D(15.0)))as f64))]));
}
Ok(U)
}
// incottDecodeButtonBinding @ 1464
fn v_incottDecodeButtonBinding_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_173=Cell::new(U);
let v_button_174=Cell::new(U);
store(&v_frame_173,arg(args,0));
store(&v_button_174,arg(args,1));
{
let v_code_175=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottFrameMatches")?,U,&[v_frame_173.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_BUTTON")?,v_button_174.get()])?))){return Ok(Null);}
if c.truth(B(c.cmp(c.get(v_frame_173.get(),S("length"))?,D(7.0))<0.0)){return Ok(Null);}
store(&v_code_175,D(((c.int(D((c.int(D((c.int(D((c.int(D((c.int(c.get(v_frame_173.get(),D(6.0))?)<<(c.int(D(24.0))&31))as f64))|c.int(D((c.int(c.get(v_frame_173.get(),D(5.0))?)<<(c.int(D(16.0))&31))as f64)))as f64))|c.int(D((c.int(c.get(v_frame_173.get(),D(4.0))?)<<(c.int(D(8.0))&31))as f64)))as f64))|c.int(c.get(v_frame_173.get(),D(3.0))?))as f64))as u32)>>(c.int(D(0.0))&31))as f64));
return Ok(c.obj(&[(S("button"),v_button_174.get()),
(S("code"),v_code_175.get()),
(S("label"),c.call(c.load("m_incott_index",super::m_incott_index::init,"incottButtonActionLabel")?,U,&[v_code_175.get()])?)]));
}
Ok(U)
}
// callback @ 1521
fn v_callback_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_185=Cell::new(U);
store(&v_byte_185,arg(args,0));
Ok(c.method(c.method(v_byte_185.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// incottDecodeIdentity @ 1517
fn v_incottDecodeIdentity_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_177=Cell::new(U);
store(&v_frame_177,arg(args,0));
{
let v_raw_178=Cell::new(U);
let v_unknown_179=Cell::new(U);
let v_modelCode_180=Cell::new(U);
let v_model_181=Cell::new(U);
let v_sensorId_182=Cell::new(U);
let v_isPro_183=Cell::new(U);
if c.truth({let left=B(!c.eq(c.get(v_frame_177.get(),D(0.0))?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_REPORT_ID")?));if !c.truth(left){B(!c.eq(c.get(v_frame_177.get(),D(1.0))?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_IDENTITY")?))}else{left}}){return Ok(Null);}
store(&v_raw_178,c.method(c.method(c.method(c.global("Array"),S("from"),&[c.method(v_frame_177.get(),S("slice"),&[D(2.0),D(9.0)])?])?,S("map"),&[c.func(v_callback_184,false,Some(this),&[])])?,S("join"),&[S(" ")])?);
store(&v_unknown_179,c.obj(&[(S("raw"),v_raw_178.get()),
(S("model"),Null),
(S("modelCode"),Null),
(S("displayName"),Null),
(S("sensorId"),Null),
(S("isPro"),B(false)),
(S("is8KReceiver"),B(false))]));
if c.truth(B(c.cmp(c.get(v_frame_177.get(),S("length"))?,D(7.0))<0.0)){return Ok(v_unknown_179.get());}
if c.truth(B(!c.eq(c.get(v_frame_177.get(),D(2.0))?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_IDENTITY_GUARD")?))){return Ok(v_unknown_179.get());}
store(&v_modelCode_180,c.get(v_frame_177.get(),D(3.0))?);
store(&v_model_181,{let left=c.method(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MODEL_BY_CODE")?,S("get"),&[v_modelCode_180.get()])?;if left.nil(){Null}else{left}});
store(&v_sensorId_182,{if c.truth({let left=B(c.eq(c.get(v_frame_177.get(),D(5.0))?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_IDENTITY_SENSOR_PAW3950")?));if !c.truth(left){B(c.eq(c.get(v_frame_177.get(),D(6.0))?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_IDENTITY_SENSOR_PAW3950")?))}else{left}}){c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SENSOR_PAW3950")?}else{c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SENSOR_PAW3395")?}});
store(&v_isPro_183,B(c.eq(v_sensorId_182.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SENSOR_PAW3950")?)));
return Ok(c.obj(&[(S("raw"),v_raw_178.get()),
(S("model"),v_model_181.get()),
(S("modelCode"),v_modelCode_180.get()),
(S("displayName"),{if c.truth(B(c.eq(v_model_181.get(),Null))){Null}else{{if c.truth(v_isPro_183.get()){c.concat(&[S(""),v_model_181.get(),S(" Pro")])}else{v_model_181.get()}}}}),
(S("sensorId"),v_sensorId_182.get()),
(S("isPro"),v_isPro_183.get()),
(S("is8KReceiver"),B(c.eq(c.get(v_frame_177.get(),D(4.0))?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_IDENTITY_8K_RECEIVER")?)))]));
}
Ok(U)
}
// incottIsWiredProduct @ 1563
fn v_incottIsWiredProduct_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_187=Cell::new(U);
store(&v_productId_187,arg(args,0));
{

return Ok(B(c.eq(v_productId_187.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_PRODUCT_ID_WIRED")?)));
}
Ok(U)
}
// callback @ 1588
fn v_callback_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_word_195=Cell::new(U);
store(&v_word_195,arg(args,0));
Ok(B(c.cmp(c.get(v_word_195.get(),S("length"))?,D(0.0))>0.0))
}
// incottNormalizeProductName @ 1587
fn v_incottNormalizeProductName_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_189=Cell::new(U);
store(&v_raw_189,arg(args,0));
{
let v_words_190=Cell::new(U);
let v_start_191=Cell::new(U);
let v_endExclusive_192=Cell::new(U);
let v_trimmed_193=Cell::new(U);
store(&v_words_190,c.method(c.method(c.method(v_raw_189.get(),S("trim"),&[])?,S("split"),&[c.pattern("\\s+","")])?,S("filter"),&[c.func(v_callback_194,false,Some(this),&[])])?);
if c.truth(B(c.eq(c.get(v_words_190.get(),S("length"))?,D(0.0)))){return Ok(v_raw_189.get());}
store(&v_start_191,{if c.truth(B(c.eq(c.method(c.get(v_words_190.get(),D(0.0))?,S("toLowerCase"),&[])?,S("incott")))){D(1.0)}else{D(0.0)}});
store(&v_endExclusive_192,{if c.truth({let left=B(c.cmp(c.get(v_words_190.get(),S("length"))?,v_start_191.get())>0.0);if c.truth(left){B(c.eq(c.method(c.get(v_words_190.get(),D(c.num(c.get(v_words_190.get(),S("length"))?)-c.num(D(1.0))))?,S("toLowerCase"),&[])?,S("mouse")))}else{left}}){D(c.num(c.get(v_words_190.get(),S("length"))?)-c.num(D(1.0)))}else{c.get(v_words_190.get(),S("length"))?}});
store(&v_trimmed_193,c.method(c.method(v_words_190.get(),S("slice"),&[v_start_191.get(),c.method(c.global("Math"),S("max"),&[v_start_191.get(),v_endExclusive_192.get()])?])?,S("join"),&[S(" ")])?);
return Ok({if c.truth(B(c.cmp(c.get(v_trimmed_193.get(),S("length"))?,D(0.0))>0.0)){v_trimmed_193.get()}else{v_raw_189.get()}});
}
Ok(U)
}
// incottLiftOffLabel @ 1599
fn v_incottLiftOffLabel_196(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_tenthsMm_197=Cell::new(U);
store(&v_tenthsMm_197,arg(args,0));
{

if c.truth(B(c.eq(v_tenthsMm_197.get(),D(7.0)))){return Ok(S("Low"));}
if c.truth(B(c.eq(v_tenthsMm_197.get(),D(10.0)))){return Ok(S("Medium"));}
if c.truth(B(c.eq(v_tenthsMm_197.get(),D(20.0)))){return Ok(S("High"));}
return Ok(Null);
}
Ok(U)
}
// incottLiftOffTenths @ 1609
fn v_incottLiftOffTenths_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_199=Cell::new(U);
store(&v_level_199,arg(args,0));
{

return Ok({if c.truth(B(c.eq(v_level_199.get(),S("Low")))){D(7.0)}else{{if c.truth(B(c.eq(v_level_199.get(),S("Medium")))){D(10.0)}else{D(20.0)}}}});
}
Ok(U)
}
// callback @ 352
fn v_callback_201(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___202=Cell::new(U);
let v_i_203=Cell::new(U);
store(&v___202,arg(args,0));
store(&v_i_203,arg(args,1));
Ok(c.list(&[c.method(c.global("String"),S("fromCharCode"),&[c.add(D(65.0),v_i_203.get())])?,c.add(D(4.0),v_i_203.get())]))
}
// callback @ 353
fn v_callback_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___205=Cell::new(U);
let v_i_206=Cell::new(U);
store(&v___205,arg(args,0));
store(&v_i_206,arg(args,1));
Ok(c.list(&[c.call(c.global("String"),U,&[c.add(v_i_206.get(),D(1.0))])?,c.add(D(30.0),v_i_206.get())]))
}
// callback @ 355
fn v_callback_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___208=Cell::new(U);
let v_i_209=Cell::new(U);
store(&v___208,arg(args,0));
store(&v_i_209,arg(args,1));
Ok(c.list(&[c.concat(&[S("F"),c.add(v_i_209.get(),D(1.0)),S("")]),c.add(D(58.0),v_i_209.get())]))
}
// callback @ 407
fn v_callback_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_212=Cell::new(U);
let v_usage_213=Cell::new(U);
let v_v_214=arg(args,0);store(&v_label_212,c.get(v_v_214,D(0.0))?);store(&v_usage_213,c.get(v_v_214,D(1.0))?);
Ok(c.list(&[v_label_212.get(),c.call(c.load("m_incott_index",super::m_incott_index::init,"incottKeyboardActionCode")?,U,&[v_usage_213.get()])?]))
}
// callback @ 408
fn v_callback_215(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_216=Cell::new(U);
let v_modifiers_217=Cell::new(U);
let v_usage_218=Cell::new(U);
let v_v_219=arg(args,0);store(&v_label_216,c.get(v_v_219,D(0.0))?);store(&v_modifiers_217,c.get(v_v_219,D(1.0))?);store(&v_usage_218,c.get(v_v_219,D(2.0))?);
Ok(c.list(&[v_label_216.get(),c.call(c.load("m_incott_index",super::m_incott_index::init,"incottKeyboardActionCode")?,U,&[v_usage_218.get(),v_modifiers_217.get()])?]))
}
