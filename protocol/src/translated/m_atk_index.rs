// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// atk/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_atk_index","atkEncodeDpiAxis",c.func(v_atkEncodeDpiAxis_1,false,None,&[]));
c.define("m_atk_index","atkDecodeDpiAxis",c.func(v_atkDecodeDpiAxis_7,false,None,&[]));
c.define("m_atk_index","atkPackDpiStage",c.func(v_atkPackDpiStage_12,false,None,&[]));
c.define("m_atk_index","atkUnpackDpiStage",c.func(v_atkUnpackDpiStage_19,false,None,&[]));
c.define("m_atk_index","atkEncodeDpiAxisStep50",c.func(v_atkEncodeDpiAxisStep50_22,false,None,&[]));
c.define("m_atk_index","atkDecodeDpiAxisStep50",c.func(v_atkDecodeDpiAxisStep50_26,false,None,&[]));
c.define("m_atk_index","atkEncodeDpiAxisStepped",c.func(v_atkEncodeDpiAxisStepped_31,false,None,&[]));
c.define("m_atk_index","atkDecodeDpiAxisStepped",c.func(v_atkDecodeDpiAxisStepped_36,false,None,&[]));
c.define("m_atk_index","atkEncodeDpiAxisPaw3395Se",c.func(v_atkEncodeDpiAxisPaw3395Se_42,false,None,&[]));
c.define("m_atk_index","atkDecodeDpiAxisPaw3395Se",c.func(v_atkDecodeDpiAxisPaw3395Se_47,false,None,&[]));
c.define("m_atk_index","atkEncodeDpiAxisPaw3955Master",c.func(v_atkEncodeDpiAxisPaw3955Master_52,false,None,&[]));
c.define("m_atk_index","atkDecodeDpiAxisPaw3955Master",c.func(v_atkDecodeDpiAxisPaw3955Master_55,false,None,&[]));
c.define("m_atk_index","atkPackDpiStagePaw3955Master",c.func(v_atkPackDpiStagePaw3955Master_60,false,None,&[]));
c.define("m_atk_index","atkUnpackDpiStagePaw3955Master",c.func(v_atkUnpackDpiStagePaw3955Master_71,false,None,&[]));
c.define("m_atk_index","atkDpiStageLength",c.func(v_atkDpiStageLength_75,false,None,&[]));
c.define("m_atk_index","atkSteppedValueValid",c.func(v_atkSteppedValueValid_77,false,None,&[]));
c.define("m_atk_index","atkPackDpiStageForSensor",c.func(v_atkPackDpiStageForSensor_81,false,None,&[]));
c.define("m_atk_index","atkUnpackDpiStageForSensor",c.func(v_atkUnpackDpiStageForSensor_99,false,None,&[]));
c.define("m_atk_index","atkDpiOptionsForSensor",c.func(v_atkDpiOptionsForSensor_107,false,None,&[]));
c.define("m_atk_index","atkDecodeLiftOff",c.func(v_atkDecodeLiftOff_134,false,None,&[]));
c.define("m_atk_index","atkEncodeLiftOff",c.func(v_atkEncodeLiftOff_136,false,None,&[]));
c.define("m_atk_index","atkPackVxeR1LiveSetting",c.func(v_atkPackVxeR1LiveSetting_138,false,None,&[]));
c.define("m_atk_index","atkPackVxeR1PollingSetting",c.func(v_atkPackVxeR1PollingSetting_141,false,None,&[]));
c.define("m_atk_index","atkDecodeVxeR1PollingCode",c.func(v_atkDecodeVxeR1PollingCode_147,false,None,&[]));
c.define("m_atk_index","atkDecodeCurrentProfile",c.func(v_atkDecodeCurrentProfile_153,false,None,&[]));
c.define("m_atk_index","atkBuildSetCurrentProfile",c.func(v_atkBuildSetCurrentProfile_156,false,None,&[]));
c.define("m_atk_index","atkBuildReceiverPairRequest",c.func(v_atkBuildReceiverPairRequest_163,false,None,&[]));
c.define("m_atk_index","atkPackAtkR1MacroTable",c.func(v_atkPackAtkR1MacroTable_173,false,None,&[]));
c.define("m_atk_index","packAtkR1MacroDelay",c.func(v_packAtkR1MacroDelay_197,false,None,&[]));
c.define("m_atk_index","atkUnpackAtkR1MacroActions",c.func(v_atkUnpackAtkR1MacroActions_199,false,None,&[]));
c.define("m_atk_index","atkPackAtkR1MacroStep",c.func(v_atkPackAtkR1MacroStep_222,false,None,&[]));
c.define("m_atk_index","packAtkR1Uint16",c.func(v_packAtkR1Uint16_233,false,None,&[]));
c.define("m_atk_index","atkBuildAtkR1MacroKey",c.func(v_atkBuildAtkR1MacroKey_235,false,None,&[]));
c.define("m_atk_index","atkButtonAction",c.func(v_atkButtonAction_246,false,None,&[]));
c.define("m_atk_index","atkButtonActionId",c.func(v_atkButtonActionId_250,false,None,&[]));
c.define("m_atk_index","atkPackButtonAssignment",c.func(v_atkPackButtonAssignment_257,false,None,&[]));
c.define("m_atk_index","hexByte",c.func(v_hexByte_261,false,None,&[]));
c.define("m_atk_index","atkDescribeButtonAction",c.func(v_atkDescribeButtonAction_263,false,None,&[]));
c.define("m_atk_index","atkDecodeButtonAssignment",c.func(v_atkDecodeButtonAssignment_268,false,None,&[]));
c.define("m_atk_index","atkDecodeReceiverStatus",c.func(v_atkDecodeReceiverStatus_276,false,None,&[]));
c.define("m_atk_index","atkDecodePairingStatus",c.func(v_atkDecodePairingStatus_278,false,None,&[]));
c.define("m_atk_index","firmwareField",c.func(v_firmwareField_280,false,None,&[]));
c.define("m_atk_index","asciiField",c.func(v_asciiField_284,false,None,&[]));
c.define("m_atk_index","firmwareEndpoint",c.func(v_firmwareEndpoint_289,false,None,&[]));
c.define("m_atk_index","atkCompxPayloadCrc",c.func(v_atkCompxPayloadCrc_292,false,None,&[]));
c.define("m_atk_index","commandField",c.func(v_commandField_299,false,None,&[]));
c.define("m_atk_index","atkParseCompxFirmware",c.func(v_atkParseCompxFirmware_302,false,None,&[]));
c.define("m_atk_index","atkPackSensorMode",c.func(v_atkPackSensorMode_310,false,None,&[]));
c.define("m_atk_index","atkDecodeSensorMode",c.func(v_atkDecodeSensorMode_313,false,None,&[]));
c.define("m_atk_index","atkPackAntiMistouch",c.func(v_atkPackAntiMistouch_316,false,None,&[]));
c.define("m_atk_index","atkDecodeAntiMistouch",c.func(v_atkDecodeAntiMistouch_319,false,None,&[]));
c.define("m_atk_index","atkBuildDongleLight",c.func(v_atkBuildDongleLight_322,false,None,&[]));
c.define("m_atk_index","atkDecodeDongleLightMode",c.func(v_atkDecodeDongleLightMode_329,false,None,&[]));
c.define("m_atk_index","CHECKSUM_TOTAL",D(85.0));
c.define("m_atk_index","ATK_SENSORS",c.literal("{\"PAW3950Ultra\":{\"family\":\"ultra\",\"minDpi\":10,\"maxDpi\":42000},\"PAW3950\":{\"family\":\"step50\",\"minDpi\":50,\"maxDpi\":36000},\"PAW3950DM\":{\"family\":\"step50\",\"minDpi\":50,\"maxDpi\":36000},\"PAW3395Ultra\":{\"family\":\"step50\",\"minDpi\":100,\"maxDpi\":30000},\"PAW3395\":{\"family\":\"step50\",\"minDpi\":100,\"maxDpi\":30000},\"PAW3395SE\":{\"family\":\"paw3395se\",\"minDpi\":200,\"maxDpi\":18000},\"PAW3315\":{\"family\":\"stepped\",\"minDpi\":200,\"maxDpi\":16000,\"xStep\":100,\"yStep\":100},\"PAW3311\":{\"family\":\"stepped\",\"minDpi\":200,\"maxDpi\":15000,\"xStep\":100,\"yStep\":100},\"PAW3320\":{\"family\":\"stepped\",\"minDpi\":200,\"maxDpi\":4000,\"xStep\":39,\"yStep\":38},\"CORE26K\":{\"family\":\"step50\",\"minDpi\":50,\"maxDpi\":26000},\"PAW3955Master\":{\"family\":\"paw3955master\",\"minDpi\":50,\"maxDpi\":40000}}")?);
c.define("m_atk_index","PAW3395SE_INVALID_CODES",c.new_(c.global("Set"),&[c.list(&[D(7.0),D(13.0),D(20.0),D(26.0),D(33.0),D(40.0),D(46.0),D(53.0),D(60.0),D(66.0),D(73.0),D(80.0),D(86.0),D(93.0),D(100.0),D(106.0),D(113.0),D(120.0),D(126.0),D(133.0),D(140.0),D(146.0),D(153.0),D(160.0),D(166.0),D(173.0),D(180.0),D(186.0),D(193.0),D(200.0),D(206.0),D(213.0),D(220.0),D(226.0),D(233.0)])])?);
c.define("m_atk_index","PAW3395SE_CODES",c.method(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(235.0))]),c.func(v_callback_334,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_332,false,Some(this),&[])])?);
c.define("m_atk_index","ATK_LIFT_OFF_MIN_CODE",D(1.0));
c.define("m_atk_index","ATK_LIFT_OFF_MAX_CODE",D(11.0));
c.define("m_atk_index","ATK_VXE_R1_SETTINGS_REGISTER",D(112.0));
c.define("m_atk_index","ATK_VXE_R1_ANGLE_SELECTOR",D(1.0));
c.define("m_atk_index","ATK_VXE_R1_DEBOUNCE_SELECTOR",D(2.0));
c.define("m_atk_index","ATK_VXE_R1_LOD_SELECTOR",D(3.0));
c.define("m_atk_index","ATK_VXE_R1_POLLING_SELECTOR",D(11.0));
c.define("m_atk_index","ATK_VXE_R1_POLLING_RATES",c.list(&[D(250.0),D(500.0),D(1000.0)]));
c.define("m_atk_index","VXE_POLLING_CODES",c.list(&[c.list(&[D(3.0),D(250.0)]),c.list(&[D(2.0),D(500.0)]),c.list(&[D(1.0),D(1000.0)])]));
c.define("m_atk_index","ATK_COMPX_COMMAND",c.literal("{\"getWirelessMouseOnline\":3,\"setWirelessDonglePair\":5,\"getWirelessDonglePairResult\":6,\"setMacroKey\":6,\"restoreFactory\":9,\"enterUsbUpgradeMode\":13,\"getCurrentConfig\":14,\"setCurrentConfig\":15,\"dongleExitPair\":19,\"getDongleVersion\":29,\"reportMouseUpgradeError\":90,\"reportMouseUpgradeStatus\":91}")?);
c.define("m_atk_index","ATK_R1_PROFILE_COUNT",D(4.0));
c.define("m_atk_index","ATK_R1_BUTTONS",c.literal("[{\"id\":\"left\",\"label\":\"Left button\",\"address\":96},{\"id\":\"right\",\"label\":\"Right button\",\"address\":100},{\"id\":\"middle\",\"label\":\"Middle button\",\"address\":104},{\"id\":\"back\",\"label\":\"Back button\",\"address\":108},{\"id\":\"forward\",\"label\":\"Forward button\",\"address\":112},{\"id\":\"bottom\",\"label\":\"Bottom button\",\"address\":116}]")?);
c.define("m_atk_index","ATK_R1_SHORTCUT_BASE",D(256.0));
c.define("m_atk_index","ATK_R1_SHORTCUT_SLOT_LENGTH",D(32.0));
c.define("m_atk_index","ATK_R1_MACRO_BASE",D(768.0));
c.define("m_atk_index","ATK_R1_MACRO_SLOT_LENGTH",D(384.0));
c.define("m_atk_index","ATK_R1_MACRO_SLOT_COUNT",D(12.0));
c.define("m_atk_index","ATK_R1_MACRO_MAX_ACTIONS",D(70.0));
c.define("m_atk_index","ATK_R1_MACRO_KEY_INDEX",c.obj(&[(S("left"),D(0.0)),
(S("right"),D(1.0)),
(S("middle"),D(2.0)),
(S("back"),D(3.0)),
(S("forward"),D(4.0)),
(S("bottom"),D(5.0))]));
c.define("m_atk_index","ATK_R1_MACRO_START_TYPES",c.obj(&[(S("stopImmediately"),D(254.0)),
(S("repeatUntilAnyKeyPress"),D(255.0)),
(S("repeatUntilTriggerPress"),D(253.0)),
(S("loopCount"),D(0.0))]));
c.define("m_atk_index","ATK_R1_MACRO_KEY_STATE",c.obj(&[(S("down"),D(128.0)),
(S("up"),D(64.0)),
(S("scroll"),D(0.0))]));
c.define("m_atk_index","ATK_R1_MACRO_KEY_TYPE",c.obj(&[(S("generalKey"),D(1.0)),
(S("mouseKey"),D(4.0)),
(S("scroll"),D(6.0))]));
c.define("m_atk_index","ATK_R1_MACRO_MOUSE_BUTTON",c.obj(&[(S("left"),D(1.0)),
(S("right"),D(2.0)),
(S("middle"),D(4.0)),
(S("back"),D(8.0)),
(S("forward"),D(16.0))]));
c.define("m_atk_index","ATK_R1_MACRO_MOUSE_BUTTONS",c.new_(c.global("Set"),&[c.method(c.global("Object"),S("values"),&[c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_MOUSE_BUTTON")?])?])?);
c.define("m_atk_index","ATK_R1_BUTTON_ACTIONS",c.literal("[{\"id\":\"disabled\",\"label\":\"Disabled\",\"keyClass\":0,\"value1\":0,\"value2\":0},{\"id\":\"left-click\",\"label\":\"Left click\",\"keyClass\":1,\"value1\":1,\"value2\":0},{\"id\":\"right-click\",\"label\":\"Right click\",\"keyClass\":1,\"value1\":2,\"value2\":0},{\"id\":\"middle-click\",\"label\":\"Middle click\",\"keyClass\":1,\"value1\":4,\"value2\":0},{\"id\":\"back\",\"label\":\"Back\",\"keyClass\":1,\"value1\":8,\"value2\":0},{\"id\":\"forward\",\"label\":\"Forward\",\"keyClass\":1,\"value1\":16,\"value2\":0},{\"id\":\"dpi-cycle\",\"label\":\"DPI cycle\",\"keyClass\":2,\"value1\":1,\"value2\":0},{\"id\":\"dpi-up\",\"label\":\"DPI up\",\"keyClass\":2,\"value1\":2,\"value2\":0},{\"id\":\"dpi-down\",\"label\":\"DPI down\",\"keyClass\":2,\"value1\":3,\"value2\":0},{\"id\":\"scroll-left\",\"label\":\"Horizontal scroll left\",\"keyClass\":3,\"value1\":1,\"value2\":0},{\"id\":\"scroll-right\",\"label\":\"Horizontal scroll right\",\"keyClass\":3,\"value1\":2,\"value2\":0},{\"id\":\"wheel-up\",\"label\":\"Wheel up\",\"keyClass\":11,\"value1\":1,\"value2\":0},{\"id\":\"wheel-down\",\"label\":\"Wheel down\",\"keyClass\":11,\"value1\":2,\"value2\":0}]")?);
c.define("m_atk_index","ATK_BUTTON_CLASS",c.obj(&[(S("disabled"),D(0.0)),
(S("mouse"),D(1.0)),
(S("dpi"),D(2.0)),
(S("horizontalScroll"),D(3.0)),
(S("firepower"),D(4.0)),
(S("shortcut"),D(5.0)),
(S("macro"),D(6.0)),
(S("reportRate"),D(7.0)),
(S("lighting"),D(8.0)),
(S("profile"),D(9.0)),
(S("dpiLock"),D(10.0)),
(S("wheel"),D(11.0))]));
c.define("m_atk_index","BUTTON_CLASS_LABELS",c.obj(&[(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_BUTTON_CLASS")?,S("disabled"))?,S("Disabled")),
(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_BUTTON_CLASS")?,S("mouse"))?,S("Mouse button")),
(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_BUTTON_CLASS")?,S("dpi"))?,S("DPI control")),
(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_BUTTON_CLASS")?,S("horizontalScroll"))?,S("Horizontal scroll")),
(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_BUTTON_CLASS")?,S("firepower"))?,S("Fire key")),
(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_BUTTON_CLASS")?,S("shortcut"))?,S("Shortcut")),
(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_BUTTON_CLASS")?,S("macro"))?,S("Macro")),
(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_BUTTON_CLASS")?,S("reportRate"))?,S("Polling rate")),
(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_BUTTON_CLASS")?,S("lighting"))?,S("Lighting control")),
(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_BUTTON_CLASS")?,S("profile"))?,S("Profile control")),
(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_BUTTON_CLASS")?,S("dpiLock"))?,S("DPI lock")),
(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_BUTTON_CLASS")?,S("wheel"))?,S("Wheel"))]));
c.define("m_atk_index","MOUSE_ACTION_LABELS",c.obj(&[(S("0"),S("Disabled")),
(S("1"),S("Left click")),
(S("2"),S("Right click")),
(S("4"),S("Middle click")),
(S("8"),S("Back")),
(S("16"),S("Forward"))]));
c.define("m_atk_index","DPI_ACTION_LABELS",c.obj(&[(S("1"),S("DPI cycle")),
(S("2"),S("DPI up")),
(S("3"),S("DPI down"))]));
c.define("m_atk_index","ATK_COMPX_FIRMWARE_PAYLOAD_OFFSET",D(8192.0));
c.define("m_atk_index","ATK_COMPX_FIRMWARE_HEADER_LENGTH",D(720.0));
c.define("m_atk_index","ATK_FIRMWARE_FIELD_LENGTH",D(64.0));
c.define("m_atk_index","ATK_FIRMWARE_FIELD_BASE",D(23.0));
c.define("m_atk_index","ATK_SENSOR_PERFORMANCE_REGISTER",D(181.0));
c.define("m_atk_index","ATK_SENSOR_PERFORMANCE_MARKER",c.list(&[D(6.0),D(79.0)]));
c.define("m_atk_index","ATK_ANTI_MISTOUCH_OFFSET",D(6.0));
c.define("m_atk_index","ATK_ANTI_MISTOUCH_STEP_MS",D(10.0));
c.define("m_atk_index","ATK_ANTI_MISTOUCH_MAX_MS",D(c.num(D(255.0))*c.num(c.load("m_atk_index",super::m_atk_index::init,"ATK_ANTI_MISTOUCH_STEP_MS")?)));
c.define("m_atk_index","ATK_A9_ANTI_MISTOUCH_MAX_MS",D(1000.0));
c.define("m_atk_index","ATK_DONGLE_LIGHT_COMMAND",D(20.0));
c.define("m_atk_index","ATK_GET_DONGLE_LIGHT_COMMAND",D(21.0));
Ok(U)
}
// atkEncodeDpiAxis @ 42
fn v_atkEncodeDpiAxis_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_2=Cell::new(U);
store(&v_dpi_2,arg(args,0));
{
let v_value_3=Cell::new(U);
let v_doubled_4=Cell::new(U);
let v_code_5=Cell::new(U);
store(&v_value_3,v_dpi_2.get());
store(&v_doubled_4,D(0.0));
if c.truth(B(c.cmp(v_value_3.get(),D(30000.0))>0.0)){{

let _={store(&v_doubled_4,D(1.0))};
let _={store(&v_value_3,c.method(c.global("Math"),S("round"),&[D(c.num(v_value_3.get())/c.num(D(2.0)))])?)};
}}
if c.truth(B(c.cmp(v_value_3.get(),D(10000.0))<=0.0)){{
let v_code_6=Cell::new(U);
store(&v_code_6,D(c.num(c.method(c.global("Math"),S("floor"),&[D(c.num(v_value_3.get())/c.num(D(10.0)))])?)-c.num(D(1.0))));
return Ok(c.obj(&[(S("byte"),D((c.int(v_code_6.get())&c.int(D(255.0)))as f64)),
(S("nibble"),D((c.int(D((c.int(D((c.int(v_code_6.get())>>(c.int(D(8.0))&31))as f64))<<(c.int(D(2.0))&31))as f64))|c.int(v_doubled_4.get()))as f64))]));
}}
store(&v_code_5,c.method(c.global("Math"),S("floor"),&[D(c.num(D(c.num(v_value_3.get())-c.num(D(10050.0))))/c.num(D(50.0)))])?);
return Ok(c.obj(&[(S("byte"),D((c.int(v_code_5.get())&c.int(D(255.0)))as f64)),
(S("nibble"),D((c.int(D((c.int(D((c.int(D((c.int(v_code_5.get())>>(c.int(D(8.0))&31))as f64))<<(c.int(D(2.0))&31))as f64))|c.int(D(2.0)))as f64))|c.int(v_doubled_4.get()))as f64))]));
}
Ok(U)
}
// atkDecodeDpiAxis @ 56
fn v_atkDecodeDpiAxis_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_8=Cell::new(U);
let v_nibble_9=Cell::new(U);
store(&v_byte_8,arg(args,0));
store(&v_nibble_9,arg(args,1));
{
let v_code_10=Cell::new(U);
let v_base_11=Cell::new(U);
store(&v_code_10,D((c.int(D((c.int(D((c.int(D((c.int(v_nibble_9.get())>>(c.int(D(2.0))&31))as f64))&c.int(D(3.0)))as f64))<<(c.int(D(8.0))&31))as f64))|c.int(D((c.int(v_byte_8.get())&c.int(D(255.0)))as f64)))as f64));
store(&v_base_11,{if c.truth(B(!c.eq(D((c.int(v_nibble_9.get())&c.int(D(2.0)))as f64),D(0.0)))){c.add(D(10050.0),D(c.num(v_code_10.get())*c.num(D(50.0))))}else{D(c.num(c.add(v_code_10.get(),D(1.0)))*c.num(D(10.0)))}});
return Ok({if c.truth(B(!c.eq(D((c.int(v_nibble_9.get())&c.int(D(1.0)))as f64),D(0.0)))){D(c.num(v_base_11.get())*c.num(D(2.0)))}else{v_base_11.get()}});
}
Ok(U)
}
// atkPackDpiStage @ 62
fn v_atkPackDpiStage_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_13=Cell::new(U);
let v_y_14=Cell::new(U);
store(&v_x_13,arg(args,0));
store(&v_y_14,arg(args,1));
{
let v_encodedX_15=Cell::new(U);
let v_encodedY_16=Cell::new(U);
let v_mode_17=Cell::new(U);
let v_sum_18=Cell::new(U);
store(&v_encodedX_15,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkEncodeDpiAxis")?,U,&[v_x_13.get()])?);
store(&v_encodedY_16,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkEncodeDpiAxis")?,U,&[v_y_14.get()])?);
store(&v_mode_17,D((c.int(D((c.int(D((c.int(c.get(v_encodedY_16.get(),S("nibble"))?)&c.int(D(15.0)))as f64))<<(c.int(D(4.0))&31))as f64))|c.int(D((c.int(c.get(v_encodedX_15.get(),S("nibble"))?)&c.int(D(15.0)))as f64)))as f64));
store(&v_sum_18,D((c.int(c.add(c.add(c.get(v_encodedX_15.get(),S("byte"))?,c.get(v_encodedY_16.get(),S("byte"))?),v_mode_17.get()))&c.int(D(255.0)))as f64));
return Ok(c.list(&[c.get(v_encodedX_15.get(),S("byte"))?,c.get(v_encodedY_16.get(),S("byte"))?,v_mode_17.get(),D((c.int(D(c.num(c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?)-c.num(v_sum_18.get())))&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// atkUnpackDpiStage @ 69
fn v_atkUnpackDpiStage_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_20=Cell::new(U);
store(&v_data_20,arg(args,0));
{
let v_sum_21=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_data_20.get(),S("length"))?,D(4.0))<0.0)){return Ok(Null);}
store(&v_sum_21,D((c.int(c.add(c.add(c.add(c.get(v_data_20.get(),D(0.0))?,c.get(v_data_20.get(),D(1.0))?),c.get(v_data_20.get(),D(2.0))?),c.get(v_data_20.get(),D(3.0))?))&c.int(D(255.0)))as f64));
if c.truth(B(!c.eq(v_sum_21.get(),c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?))){return Ok(Null);}
return Ok(c.obj(&[(S("x"),c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeDpiAxis")?,U,&[c.get(v_data_20.get(),D(0.0))?,D((c.int(c.get(v_data_20.get(),D(2.0))?)&c.int(D(15.0)))as f64)])?),
(S("y"),c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeDpiAxis")?,U,&[c.get(v_data_20.get(),D(1.0))?,D((c.int(D((c.int(c.get(v_data_20.get(),D(2.0))?)>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64)])?)]));
}
Ok(U)
}
// atkEncodeDpiAxisStep50 @ 80
fn v_atkEncodeDpiAxisStep50_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_23=Cell::new(U);
store(&v_dpi_23,arg(args,0));
{
let v_doubled_24=Cell::new(U);
let v_count_25=Cell::new(U);
store(&v_doubled_24,B(c.cmp(v_dpi_23.get(),D(30000.0))>0.0));
store(&v_count_25,D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_dpi_23.get())/c.num({if c.truth(v_doubled_24.get()){D(100.0)}else{D(50.0)}}))])?)-c.num(D(1.0))));
return Ok(c.obj(&[(S("byte"),D((c.int(v_count_25.get())&c.int(D(255.0)))as f64)),
(S("nibble"),D((c.int(D((c.int(D((c.int(D((c.int(v_count_25.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(3.0)))as f64))<<(c.int(D(2.0))&31))as f64))|c.int({if c.truth(v_doubled_24.get()){D(1.0)}else{D(0.0)}}))as f64))]));
}
Ok(U)
}
// atkDecodeDpiAxisStep50 @ 85
fn v_atkDecodeDpiAxisStep50_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_27=Cell::new(U);
let v_nibble_28=Cell::new(U);
store(&v_byte_27,arg(args,0));
store(&v_nibble_28,arg(args,1));
{
let v_count_29=Cell::new(U);
let v_dpi_30=Cell::new(U);
store(&v_count_29,D((c.int(D((c.int(v_byte_27.get())&c.int(D(255.0)))as f64))|c.int(D((c.int(D((c.int(D((c.int(v_nibble_28.get())>>(c.int(D(2.0))&31))as f64))&c.int(D(3.0)))as f64))<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_dpi_30,D(c.num(c.add(v_count_29.get(),D(1.0)))*c.num(D(50.0))));
return Ok({if c.truth(B(!c.eq(D((c.int(v_nibble_28.get())&c.int(D(1.0)))as f64),D(0.0)))){D(c.num(v_dpi_30.get())*c.num(D(2.0)))}else{v_dpi_30.get()}});
}
Ok(U)
}
// atkEncodeDpiAxisStepped @ 95
fn v_atkEncodeDpiAxisStepped_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_32=Cell::new(U);
let v_min_33=Cell::new(U);
let v_step_34=Cell::new(U);
store(&v_dpi_32,arg(args,0));
store(&v_min_33,arg(args,1));
store(&v_step_34,arg(args,2));
{
let v_count_35=Cell::new(U);
store(&v_count_35,c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(v_dpi_32.get())-c.num(v_min_33.get())))/c.num(v_step_34.get()))])?);
return Ok(c.obj(&[(S("byte"),D((c.int(v_count_35.get())&c.int(D(255.0)))as f64)),
(S("nibble"),D((c.int(D((c.int(D((c.int(v_count_35.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(3.0)))as f64))<<(c.int(D(2.0))&31))as f64))]));
}
Ok(U)
}
// atkDecodeDpiAxisStepped @ 99
fn v_atkDecodeDpiAxisStepped_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_37=Cell::new(U);
let v_nibble_38=Cell::new(U);
let v_min_39=Cell::new(U);
let v_step_40=Cell::new(U);
store(&v_byte_37,arg(args,0));
store(&v_nibble_38,arg(args,1));
store(&v_min_39,arg(args,2));
store(&v_step_40,arg(args,3));
{
let v_count_41=Cell::new(U);
store(&v_count_41,D((c.int(D((c.int(v_byte_37.get())&c.int(D(255.0)))as f64))|c.int(D((c.int(D((c.int(D((c.int(v_nibble_38.get())>>(c.int(D(2.0))&31))as f64))&c.int(D(3.0)))as f64))<<(c.int(D(8.0))&31))as f64)))as f64));
return Ok(c.add(v_min_39.get(),D(c.num(v_count_41.get())*c.num(v_step_40.get()))));
}
Ok(U)
}
// atkEncodeDpiAxisPaw3395Se @ 103
fn v_atkEncodeDpiAxisPaw3395Se_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_43=Cell::new(U);
store(&v_dpi_43,arg(args,0));
{
let v_doubled_44=Cell::new(U);
let v_baseDpi_45=Cell::new(U);
let v_code_46=Cell::new(U);
store(&v_doubled_44,B(c.cmp(v_dpi_43.get(),D(10000.0))>0.0));
store(&v_baseDpi_45,{if c.truth(v_doubled_44.get()){D(c.num(v_dpi_43.get())/c.num(D(2.0)))}else{v_dpi_43.get()}});
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_baseDpi_45.get()])?));if !c.truth(left){B(c.cmp(v_baseDpi_45.get(),D(50.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_baseDpi_45.get(),D(10000.0))>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_baseDpi_45.get())%c.num(D(50.0))),D(0.0)))}else{left}}){return Ok(Null);}
store(&v_code_46,c.get(c.load("m_atk_index",super::m_atk_index::init,"PAW3395SE_CODES")?,D(c.num(D(c.num(v_baseDpi_45.get())/c.num(D(50.0))))-c.num(D(1.0))))?);
return Ok({if c.truth(B(c.eq(v_code_46.get(),U))){Null}else{c.obj(&[(S("byte"),v_code_46.get()),
(S("nibble"),{if c.truth(v_doubled_44.get()){D(2.0)}else{D(0.0)}})])}});
}
Ok(U)
}
// atkDecodeDpiAxisPaw3395Se @ 111
fn v_atkDecodeDpiAxisPaw3395Se_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_48=Cell::new(U);
let v_nibble_49=Cell::new(U);
store(&v_byte_48,arg(args,0));
store(&v_nibble_49,arg(args,1));
{
let v_index_50=Cell::new(U);
let v_baseDpi_51=Cell::new(U);
if c.truth(B(!c.eq(D((c.int(v_nibble_49.get())&c.int(D((!c.int(D(2.0)))as f64)))as f64),D(0.0)))){return Ok(Null);}
store(&v_index_50,c.method(c.load("m_atk_index",super::m_atk_index::init,"PAW3395SE_CODES")?,S("indexOf"),&[D((c.int(v_byte_48.get())&c.int(D(255.0)))as f64)])?);
if c.truth(B(c.cmp(v_index_50.get(),D(0.0))<0.0)){return Ok(Null);}
store(&v_baseDpi_51,D(c.num(c.add(v_index_50.get(),D(1.0)))*c.num(D(50.0))));
if c.truth(B(!c.eq(D((c.int(v_nibble_49.get())&c.int(D(2.0)))as f64),D(0.0)))){return Ok({if c.truth(B(c.cmp(v_baseDpi_51.get(),D(5000.0))>0.0)){D(c.num(v_baseDpi_51.get())*c.num(D(2.0)))}else{Null}});}
return Ok(v_baseDpi_51.get());
}
Ok(U)
}
// atkEncodeDpiAxisPaw3955Master @ 122
fn v_atkEncodeDpiAxisPaw3955Master_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_53=Cell::new(U);
store(&v_dpi_53,arg(args,0));
{
let v_base_54=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_53.get()])?));if !c.truth(left){B(c.cmp(v_dpi_53.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_53.get(),D(40000.0))>0.0)}else{left}}){return Ok(Null);}
store(&v_base_54,D(c.num(v_dpi_53.get())-c.num(D(1.0))));
return Ok(c.obj(&[(S("lo"),D((c.int(v_base_54.get())&c.int(D(255.0)))as f64)),
(S("hi"),D((c.int(D((c.int(v_base_54.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))]));
}
Ok(U)
}
// atkDecodeDpiAxisPaw3955Master @ 128
fn v_atkDecodeDpiAxisPaw3955Master_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lo_56=Cell::new(U);
let v_hi_57=Cell::new(U);
let v_doubled_58=Cell::new(U);
store(&v_lo_56,arg(args,0));
store(&v_hi_57,arg(args,1));
store(&v_doubled_58,arg(args,2));
{
let v_dpi_59=Cell::new(U);
store(&v_dpi_59,c.add(D((c.int(v_lo_56.get())|c.int(D((c.int(v_hi_57.get())<<(c.int(D(8.0))&31))as f64)))as f64),D(1.0)));
return Ok({if c.truth(v_doubled_58.get()){D(c.num(v_dpi_59.get())*c.num(D(2.0)))}else{v_dpi_59.get()}});
}
Ok(U)
}
// callback @ 138
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_total_68=Cell::new(U);
let v_byte_69=Cell::new(U);
store(&v_total_68,arg(args,0));
store(&v_byte_69,arg(args,1));
Ok(c.add(v_total_68.get(),v_byte_69.get()))
}
// atkPackDpiStagePaw3955Master @ 132
fn v_atkPackDpiStagePaw3955Master_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_61=Cell::new(U);
let v_y_62=Cell::new(U);
store(&v_x_61,arg(args,0));
store(&v_y_62,arg(args,1));
{
let v_encodedX_63=Cell::new(U);
let v_encodedY_64=Cell::new(U);
let v_row_65=Cell::new(U);
let v_sum_66=Cell::new(U);
store(&v_encodedX_63,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkEncodeDpiAxisPaw3955Master")?,U,&[v_x_61.get()])?);
store(&v_encodedY_64,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkEncodeDpiAxisPaw3955Master")?,U,&[v_y_62.get()])?);
if c.truth({let left=B(!c.truth(v_encodedX_63.get()));if !c.truth(left){B(!c.truth(v_encodedY_64.get()))}else{left}}){return Ok(Null);}
store(&v_row_65,c.list(&[c.get(v_encodedX_63.get(),S("lo"))?,c.get(v_encodedX_63.get(),S("hi"))?,c.get(v_encodedY_64.get(),S("lo"))?,c.get(v_encodedY_64.get(),S("hi"))?,D(0.0)]));
store(&v_sum_66,D((c.int(c.method(v_row_65.get(),S("reduce"),&[c.func(v_callback_67,false,Some(this),&[]),D(0.0)])?)&c.int(D(255.0)))as f64));
return Ok(c.list(&{let mut v_v_70=Vec::new();v_v_70.extend(c.items(v_row_65.get())?);v_v_70.push(D((c.int(D(c.num(c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?)-c.num(v_sum_66.get())))&c.int(D(255.0)))as f64));v_v_70}));
}
Ok(U)
}
// atkUnpackDpiStagePaw3955Master @ 141
fn v_atkUnpackDpiStagePaw3955Master_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_72=Cell::new(U);
store(&v_data_72,arg(args,0));
{
let v_sum_73=Cell::new(U);
let v_flags_74=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_data_72.get(),S("length"))?,D(6.0))<0.0)){return Ok(Null);}
store(&v_sum_73,D((c.int(c.add(c.add(c.add(c.add(c.add(c.get(v_data_72.get(),D(0.0))?,c.get(v_data_72.get(),D(1.0))?),c.get(v_data_72.get(),D(2.0))?),c.get(v_data_72.get(),D(3.0))?),c.get(v_data_72.get(),D(4.0))?),c.get(v_data_72.get(),D(5.0))?))&c.int(D(255.0)))as f64));
if c.truth(B(!c.eq(v_sum_73.get(),c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?))){return Ok(Null);}
store(&v_flags_74,c.get(v_data_72.get(),D(4.0))?);
return Ok(c.obj(&[(S("x"),c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeDpiAxisPaw3955Master")?,U,&[c.get(v_data_72.get(),D(0.0))?,c.get(v_data_72.get(),D(1.0))?,B(!c.eq(D((c.int(v_flags_74.get())&c.int(D(1.0)))as f64),D(0.0)))])?),
(S("y"),c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeDpiAxisPaw3955Master")?,U,&[c.get(v_data_72.get(),D(2.0))?,c.get(v_data_72.get(),D(3.0))?,B(!c.eq(D((c.int(v_flags_74.get())&c.int(D(16.0)))as f64),D(0.0)))])?)]));
}
Ok(U)
}
// atkDpiStageLength @ 154
fn v_atkDpiStageLength_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_76=Cell::new(U);
store(&v_sensor_76,arg(args,0));
{

return Ok({if c.truth({let left=v_sensor_76.get();if c.truth(left){B(c.eq(c.get(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_SENSORS")?,v_sensor_76.get())?,S("family"))?,S("paw3955master")))}else{left}}){D(6.0)}else{D(4.0)}});
}
Ok(U)
}
// atkSteppedValueValid @ 158
fn v_atkSteppedValueValid_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_78=Cell::new(U);
let v_profile_79=Cell::new(U);
let v_step_80=Cell::new(U);
store(&v_value_78,arg(args,0));
store(&v_profile_79,arg(args,1));
store(&v_step_80,arg(args,2));
{

return Ok({let left={let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_value_78.get()])?;if c.truth(left){B(c.cmp(v_value_78.get(),c.get(v_profile_79.get(),S("minDpi"))?)>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_value_78.get(),c.get(v_profile_79.get(),S("maxDpi"))?)<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(D(c.num(v_value_78.get())-c.num(c.get(v_profile_79.get(),S("minDpi"))?)))%c.num(v_step_80.get())),D(0.0)))}else{left}});
}
Ok(U)
}
// atkPackDpiStageForSensor @ 164
fn v_atkPackDpiStageForSensor_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_82=Cell::new(U);
let v_x_83=Cell::new(U);
let v_y_84=Cell::new(U);
store(&v_sensor_82,arg(args,0));
store(&v_x_83,arg(args,1));
store(&v_y_84,arg(args,2));
{
let v_family_85=Cell::new(U);
let v_encode_86=Cell::new(U);
let v_encodedX_87=Cell::new(U);
let v_encodedY_88=Cell::new(U);
let v_mode_89=Cell::new(U);
let v_sum_90=Cell::new(U);
if c.truth(v_sensor_82.get()){{
let v_profile_91=Cell::new(U);
store(&v_profile_91,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_SENSORS")?,v_sensor_82.get())?);
if c.truth(B(c.eq(c.get(v_profile_91.get(),S("family"))?,S("stepped")))){{
let v_yStep_92=Cell::new(U);
store(&v_yStep_92,{let left={let left=c.get(v_profile_91.get(),S("yStep"))?;if left.nil(){c.get(v_profile_91.get(),S("xStep"))?}else{left}};if left.nil(){D(1.0)}else{left}});
if c.truth({let left=B(!c.truth(c.call(c.load("m_atk_index",super::m_atk_index::init,"atkSteppedValueValid")?,U,&[v_x_83.get(),v_profile_91.get(),{let left=c.get(v_profile_91.get(),S("xStep"))?;if left.nil(){D(1.0)}else{left}}])?));if !c.truth(left){B(!c.truth(c.call(c.load("m_atk_index",super::m_atk_index::init,"atkSteppedValueValid")?,U,&[v_y_84.get(),v_profile_91.get(),v_yStep_92.get()])?))}else{left}}){return Ok(Null);}
}}else{{
let v_options_93=Cell::new(U);
store(&v_options_93,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDpiOptionsForSensor")?,U,&[v_sensor_82.get()])?);
if c.truth({let left=B(!c.truth(c.method(v_options_93.get(),S("includes"),&[v_x_83.get()])?));if !c.truth(left){B(!c.truth(c.method(v_options_93.get(),S("includes"),&[v_y_84.get()])?))}else{left}}){return Ok(Null);}
}}
}}
store(&v_family_85,{if c.truth(v_sensor_82.get()){c.get(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_SENSORS")?,v_sensor_82.get())?,S("family"))?}else{S("ultra")}});
if c.truth(B(c.eq(v_family_85.get(),S("paw3955master")))){return Ok(c.call(c.load("m_atk_index",super::m_atk_index::init,"atkPackDpiStagePaw3955Master")?,U,&[v_x_83.get(),v_y_84.get()])?);}
if c.truth({let left=B(c.eq(v_family_85.get(),S("stepped")));if c.truth(left){v_sensor_82.get()}else{left}}){{
let v_profile_94=Cell::new(U);
let v_encodedX_95=Cell::new(U);
let v_encodedY_96=Cell::new(U);
let v_mode_97=Cell::new(U);
let v_sum_98=Cell::new(U);
store(&v_profile_94,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_SENSORS")?,v_sensor_82.get())?);
store(&v_encodedX_95,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkEncodeDpiAxisStepped")?,U,&[v_x_83.get(),c.get(v_profile_94.get(),S("minDpi"))?,{let left=c.get(v_profile_94.get(),S("xStep"))?;if left.nil(){D(1.0)}else{left}}])?);
store(&v_encodedY_96,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkEncodeDpiAxisStepped")?,U,&[v_y_84.get(),c.get(v_profile_94.get(),S("minDpi"))?,{let left={let left=c.get(v_profile_94.get(),S("yStep"))?;if left.nil(){c.get(v_profile_94.get(),S("xStep"))?}else{left}};if left.nil(){D(1.0)}else{left}}])?);
store(&v_mode_97,D((c.int(D((c.int(D((c.int(c.get(v_encodedY_96.get(),S("nibble"))?)&c.int(D(15.0)))as f64))<<(c.int(D(4.0))&31))as f64))|c.int(D((c.int(c.get(v_encodedX_95.get(),S("nibble"))?)&c.int(D(15.0)))as f64)))as f64));
store(&v_sum_98,D((c.int(c.add(c.add(c.get(v_encodedX_95.get(),S("byte"))?,c.get(v_encodedY_96.get(),S("byte"))?),v_mode_97.get()))&c.int(D(255.0)))as f64));
return Ok(c.list(&[c.get(v_encodedX_95.get(),S("byte"))?,c.get(v_encodedY_96.get(),S("byte"))?,v_mode_97.get(),D((c.int(D(c.num(c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?)-c.num(v_sum_98.get())))&c.int(D(255.0)))as f64)]));
}}
store(&v_encode_86,{if c.truth(B(c.eq(v_family_85.get(),S("paw3395se")))){c.load("m_atk_index",super::m_atk_index::init,"atkEncodeDpiAxisPaw3395Se")?}else{{if c.truth(B(c.eq(v_family_85.get(),S("step50")))){c.load("m_atk_index",super::m_atk_index::init,"atkEncodeDpiAxisStep50")?}else{c.load("m_atk_index",super::m_atk_index::init,"atkEncodeDpiAxis")?}}}});
store(&v_encodedX_87,c.call(v_encode_86.get(),U,&[v_x_83.get()])?);
store(&v_encodedY_88,c.call(v_encode_86.get(),U,&[v_y_84.get()])?);
if c.truth({let left=B(!c.truth(v_encodedX_87.get()));if !c.truth(left){B(!c.truth(v_encodedY_88.get()))}else{left}}){return Ok(Null);}
store(&v_mode_89,D((c.int(D((c.int(D((c.int(c.get(v_encodedY_88.get(),S("nibble"))?)&c.int(D(15.0)))as f64))<<(c.int(D(4.0))&31))as f64))|c.int(D((c.int(c.get(v_encodedX_87.get(),S("nibble"))?)&c.int(D(15.0)))as f64)))as f64));
store(&v_sum_90,D((c.int(c.add(c.add(c.get(v_encodedX_87.get(),S("byte"))?,c.get(v_encodedY_88.get(),S("byte"))?),v_mode_89.get()))&c.int(D(255.0)))as f64));
return Ok(c.list(&[c.get(v_encodedX_87.get(),S("byte"))?,c.get(v_encodedY_88.get(),S("byte"))?,v_mode_89.get(),D((c.int(D(c.num(c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?)-c.num(v_sum_90.get())))&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// atkUnpackDpiStageForSensor @ 203
fn v_atkUnpackDpiStageForSensor_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_100=Cell::new(U);
let v_data_101=Cell::new(U);
store(&v_sensor_100,arg(args,0));
store(&v_data_101,arg(args,1));
{
let v_family_102=Cell::new(U);
let v_decode_103=Cell::new(U);
let v_x_104=Cell::new(U);
let v_y_105=Cell::new(U);
store(&v_family_102,{if c.truth(v_sensor_100.get()){c.get(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_SENSORS")?,v_sensor_100.get())?,S("family"))?}else{S("ultra")}});
if c.truth(B(c.eq(v_family_102.get(),S("paw3955master")))){return Ok(c.call(c.load("m_atk_index",super::m_atk_index::init,"atkUnpackDpiStagePaw3955Master")?,U,&[v_data_101.get()])?);}
if c.truth({let left=B(c.cmp(c.get(v_data_101.get(),S("length"))?,D(4.0))<0.0);if !c.truth(left){B(!c.eq(D(c.num(c.add(c.add(c.add(c.get(v_data_101.get(),D(0.0))?,c.get(v_data_101.get(),D(1.0))?),c.get(v_data_101.get(),D(2.0))?),c.get(v_data_101.get(),D(3.0))?))%c.num(D(256.0))),c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?))}else{left}}){return Ok(Null);}
if c.truth({let left=B(c.eq(v_family_102.get(),S("stepped")));if c.truth(left){v_sensor_100.get()}else{left}}){{
let v_profile_106=Cell::new(U);
store(&v_profile_106,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_SENSORS")?,v_sensor_100.get())?);
return Ok(c.obj(&[(S("x"),c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeDpiAxisStepped")?,U,&[c.get(v_data_101.get(),D(0.0))?,D((c.int(c.get(v_data_101.get(),D(2.0))?)&c.int(D(15.0)))as f64),c.get(v_profile_106.get(),S("minDpi"))?,{let left=c.get(v_profile_106.get(),S("xStep"))?;if left.nil(){D(1.0)}else{left}}])?),
(S("y"),c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeDpiAxisStepped")?,U,&[c.get(v_data_101.get(),D(1.0))?,D((c.int(D((c.int(c.get(v_data_101.get(),D(2.0))?)>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64),c.get(v_profile_106.get(),S("minDpi"))?,{let left={let left=c.get(v_profile_106.get(),S("yStep"))?;if left.nil(){c.get(v_profile_106.get(),S("xStep"))?}else{left}};if left.nil(){D(1.0)}else{left}}])?)]));
}}
store(&v_decode_103,{if c.truth(B(c.eq(v_family_102.get(),S("paw3395se")))){c.load("m_atk_index",super::m_atk_index::init,"atkDecodeDpiAxisPaw3395Se")?}else{{if c.truth(B(c.eq(v_family_102.get(),S("step50")))){c.load("m_atk_index",super::m_atk_index::init,"atkDecodeDpiAxisStep50")?}else{c.load("m_atk_index",super::m_atk_index::init,"atkDecodeDpiAxis")?}}}});
store(&v_x_104,c.call(v_decode_103.get(),U,&[c.get(v_data_101.get(),D(0.0))?,D((c.int(c.get(v_data_101.get(),D(2.0))?)&c.int(D(15.0)))as f64)])?);
store(&v_y_105,c.call(v_decode_103.get(),U,&[c.get(v_data_101.get(),D(1.0))?,D((c.int(D((c.int(c.get(v_data_101.get(),D(2.0))?)>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64)])?);
return Ok({if c.truth({let left=B(c.eq(v_x_104.get(),Null));if !c.truth(left){B(c.eq(v_y_105.get(),Null))}else{left}}){Null}else{c.obj(&[(S("x"),v_x_104.get()),
(S("y"),v_y_105.get())])}});
}
Ok(U)
}
// atkDpiOptionsForSensor @ 225
fn v_atkDpiOptionsForSensor_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_108=Cell::new(U);
store(&v_sensor_108,arg(args,0));
{
let v_profile_109=Cell::new(U);
let v_options_110=Cell::new(U);
store(&v_profile_109,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_SENSORS")?,v_sensor_108.get())?);
if c.truth(B(c.eq(c.get(v_profile_109.get(),S("family"))?,S("ultra")))){{
let v_options_111=Cell::new(U);
store(&v_options_111,c.list(&[]));
{let v_dpi_113=Cell::new(U);store(&v_dpi_113,c.get(v_profile_109.get(),S("minDpi"))?);'v_loop_112: while c.truth(B(c.cmp(v_dpi_113.get(),D(10000.0))<=0.0)){c.step()?;'v_loop_112_next: {let _=c.method(v_options_111.get(),S("push"),&[v_dpi_113.get()])?;}let _={let old=v_dpi_113.get();let new=c.add(old,D(10.0));store(&v_dpi_113,new);new};}}
{let v_dpi_115=Cell::new(U);store(&v_dpi_115,D(10050.0));'v_loop_114: while c.truth(B(c.cmp(v_dpi_115.get(),D(30000.0))<=0.0)){c.step()?;'v_loop_114_next: {let _=c.method(v_options_111.get(),S("push"),&[v_dpi_115.get()])?;}let _={let old=v_dpi_115.get();let new=c.add(old,D(50.0));store(&v_dpi_115,new);new};}}
{let v_dpi_117=Cell::new(U);store(&v_dpi_117,D(30100.0));'v_loop_116: while c.truth(B(c.cmp(v_dpi_117.get(),c.get(v_profile_109.get(),S("maxDpi"))?)<=0.0)){c.step()?;'v_loop_116_next: {let _=c.method(v_options_111.get(),S("push"),&[v_dpi_117.get()])?;}let _={let old=v_dpi_117.get();let new=c.add(old,D(100.0));store(&v_dpi_117,new);new};}}
return Ok(v_options_111.get());
}}
if c.truth(B(c.eq(c.get(v_profile_109.get(),S("family"))?,S("paw3395se")))){{
let v_options_118=Cell::new(U);
store(&v_options_118,c.list(&[]));
{let v_dpi_120=Cell::new(U);store(&v_dpi_120,c.get(v_profile_109.get(),S("minDpi"))?);'v_loop_119: while c.truth(B(c.cmp(v_dpi_120.get(),D(10000.0))<=0.0)){c.step()?;'v_loop_119_next: {let _=c.method(v_options_118.get(),S("push"),&[v_dpi_120.get()])?;}let _={let old=v_dpi_120.get();let new=c.add(old,D(50.0));store(&v_dpi_120,new);new};}}
{let v_dpi_122=Cell::new(U);store(&v_dpi_122,D(10100.0));'v_loop_121: while c.truth(B(c.cmp(v_dpi_122.get(),c.get(v_profile_109.get(),S("maxDpi"))?)<=0.0)){c.step()?;'v_loop_121_next: {let _=c.method(v_options_118.get(),S("push"),&[v_dpi_122.get()])?;}let _={let old=v_dpi_122.get();let new=c.add(old,D(100.0));store(&v_dpi_122,new);new};}}
return Ok(v_options_118.get());
}}
if c.truth(B(c.eq(c.get(v_profile_109.get(),S("family"))?,S("paw3955master")))){{
let v_options_123=Cell::new(U);
store(&v_options_123,c.list(&[]));
{let v_dpi_125=Cell::new(U);store(&v_dpi_125,c.get(v_profile_109.get(),S("minDpi"))?);'v_loop_124: while c.truth(B(c.cmp(v_dpi_125.get(),c.get(v_profile_109.get(),S("maxDpi"))?)<=0.0)){c.step()?;'v_loop_124_next: {let _=c.method(v_options_123.get(),S("push"),&[v_dpi_125.get()])?;}let _={let old=v_dpi_125.get();let new=c.add(old,D(10.0));store(&v_dpi_125,new);new};}}
if c.truth(B(!c.eq(c.get(v_options_123.get(),D(c.num(c.get(v_options_123.get(),S("length"))?)-c.num(D(1.0))))?,c.get(v_profile_109.get(),S("maxDpi"))?))){let _=c.method(v_options_123.get(),S("push"),&[c.get(v_profile_109.get(),S("maxDpi"))?])?;}
return Ok(v_options_123.get());
}}
if c.truth(B(c.eq(c.get(v_profile_109.get(),S("family"))?,S("stepped")))){{
let v_step_126=Cell::new(U);
let v_options_127=Cell::new(U);
store(&v_step_126,{let left=c.get(v_profile_109.get(),S("xStep"))?;if left.nil(){D(1.0)}else{left}});
store(&v_options_127,c.list(&[]));
{let v_dpi_129=Cell::new(U);store(&v_dpi_129,c.get(v_profile_109.get(),S("minDpi"))?);'v_loop_128: while c.truth(B(c.cmp(v_dpi_129.get(),c.get(v_profile_109.get(),S("maxDpi"))?)<=0.0)){c.step()?;'v_loop_128_next: {let _=c.method(v_options_127.get(),S("push"),&[v_dpi_129.get()])?;}let _={let old=v_dpi_129.get();let new=c.add(old,v_step_126.get());store(&v_dpi_129,new);new};}}
return Ok(v_options_127.get());
}}
store(&v_options_110,c.list(&[]));
{let v_dpi_131=Cell::new(U);store(&v_dpi_131,c.get(v_profile_109.get(),S("minDpi"))?);'v_loop_130: while c.truth(B(c.cmp(v_dpi_131.get(),c.method(c.global("Math"),S("min"),&[c.get(v_profile_109.get(),S("maxDpi"))?,D(30000.0)])?)<=0.0)){c.step()?;'v_loop_130_next: {let _=c.method(v_options_110.get(),S("push"),&[v_dpi_131.get()])?;}let _={let old=v_dpi_131.get();let new=c.add(old,D(50.0));store(&v_dpi_131,new);new};}}
{let v_dpi_133=Cell::new(U);store(&v_dpi_133,D(30100.0));'v_loop_132: while c.truth(B(c.cmp(v_dpi_133.get(),c.get(v_profile_109.get(),S("maxDpi"))?)<=0.0)){c.step()?;'v_loop_132_next: {let _=c.method(v_options_110.get(),S("push"),&[v_dpi_133.get()])?;}let _={let old=v_dpi_133.get();let new=c.add(old,D(100.0));store(&v_dpi_133,new);new};}}
return Ok(v_options_110.get());
}
Ok(U)
}
// atkDecodeLiftOff @ 268
fn v_atkDecodeLiftOff_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_135=Cell::new(U);
store(&v_code_135,arg(args,0));
{

return Ok({if c.truth(v_code_135.get()){D(c.num(c.add(v_code_135.get(),D(6.0)))/c.num(D(10.0)))}else{Null}});
}
Ok(U)
}
// atkEncodeLiftOff @ 273
fn v_atkEncodeLiftOff_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_millimetres_137=Cell::new(U);
store(&v_millimetres_137,arg(args,0));
{

return Ok(D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_millimetres_137.get())*c.num(D(10.0)))])?)-c.num(D(6.0))));
}
Ok(U)
}
// atkPackVxeR1LiveSetting @ 300
fn v_atkPackVxeR1LiveSetting_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_selector_139=Cell::new(U);
let v_value_140=Cell::new(U);
store(&v_selector_139,arg(args,0));
store(&v_value_140,arg(args,1));
{

return Ok(c.list(&[v_selector_139.get(),v_value_140.get(),D(0.0),D((c.int(D(c.num(c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?)-c.num(v_value_140.get())))&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// callback @ 305
fn v_callback_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_142=caps[0];
let v_hertz_145=Cell::new(U);
let v_v_146=arg(args,0);store(&v_hertz_145,c.get(v_v_146,D(1.0))?);
Ok(B(c.eq(v_hertz_145.get(),c.val(v_pollingRateHz_142))))
}
// atkPackVxeR1PollingSetting @ 304
fn v_atkPackVxeR1PollingSetting_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_142=c.slot(U);
c.assign(v_pollingRateHz_142,arg(args,0));
{
let v_rate_143=Cell::new(U);
store(&v_rate_143,c.method(c.load("m_atk_index",super::m_atk_index::init,"VXE_POLLING_CODES")?,S("find"),&[c.func(v_callback_144,false,Some(this),&[v_pollingRateHz_142])])?);
if c.truth(B(!c.truth(v_rate_143.get()))){return Ok(Null);}
return Ok(c.call(c.load("m_atk_index",super::m_atk_index::init,"atkPackVxeR1LiveSetting")?,U,&[c.load("m_atk_index",super::m_atk_index::init,"ATK_VXE_R1_POLLING_SELECTOR")?,c.get(v_rate_143.get(),D(0.0))?])?);
}
Ok(U)
}
// callback @ 312
fn v_callback_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_148=caps[0];
let v_value_151=Cell::new(U);
let v_v_152=arg(args,0);store(&v_value_151,c.get(v_v_152,D(0.0))?);
Ok(B(c.eq(D((c.int(v_value_151.get())&c.int(D(255.0)))as f64),D((c.int(c.val(v_code_148))&c.int(D(255.0)))as f64))))
}
// atkDecodeVxeR1PollingCode @ 311
fn v_atkDecodeVxeR1PollingCode_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_148=c.slot(U);
c.assign(v_code_148,arg(args,0));
{

return Ok({let left='v_opt_149: {c.get({let optional=c.method(c.load("m_atk_index",super::m_atk_index::init,"VXE_POLLING_CODES")?,S("find"),&[c.func(v_callback_150,false,Some(this),&[v_code_148])])?;if optional.nil(){break 'v_opt_149 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// atkDecodeCurrentProfile @ 332
fn v_atkDecodeCurrentProfile_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_154=Cell::new(U);
store(&v_data_154,arg(args,0));
{
let v_profile_155=Cell::new(U);
store(&v_profile_155,c.get(v_data_154.get(),D(0.0))?);
return Ok({if c.truth({let left=B(!c.eq(v_profile_155.get(),U));if c.truth(left){B(c.cmp(v_profile_155.get(),c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_PROFILE_COUNT")?)<0.0)}else{left}}){v_profile_155.get()}else{Null}});
}
Ok(U)
}
// callback @ 345
fn v_callback_160(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_total_161=Cell::new(U);
let v_byte_162=Cell::new(U);
store(&v_total_161,arg(args,0));
store(&v_byte_162,arg(args,1));
Ok(c.add(v_total_161.get(),v_byte_162.get()))
}
// atkBuildSetCurrentProfile @ 337
fn v_atkBuildSetCurrentProfile_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_157=Cell::new(U);
store(&v_profile_157,arg(args,0));
{
let v_payload_158=Cell::new(U);
let v_sum_159=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_157.get()])?));if !c.truth(left){B(c.cmp(v_profile_157.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_157.get(),c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_PROFILE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("ATK profile must be between 0 and "),D(c.num(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_PROFILE_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
store(&v_payload_158,c.new_(c.global("Uint8Array"),&[D(16.0)])?);
let _={let obj=v_payload_158.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_COMPX_COMMAND")?,S("setCurrentConfig"))?)?};
let _={let obj=v_payload_158.get();let key=D(4.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_payload_158.get();let key=D(5.0);c.set(obj,key,v_profile_157.get())?};
store(&v_sum_159,c.add(D(8.0),c.method(c.method(v_payload_158.get(),S("subarray"),&[D(0.0),D(15.0)])?,S("reduce"),&[c.func(v_callback_160,false,Some(this),&[]),D(0.0)])?));
let _={let obj=v_payload_158.get();let key=D(15.0);c.set(obj,key,D((c.int(D(c.num(c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?)-c.num(D((c.int(v_sum_159.get())&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64))?};
return Ok(v_payload_158.get());
}
Ok(U)
}
// callback @ 351
fn v_callback_168(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_169=Cell::new(U);
store(&v_value_169,arg(args,0));
Ok({let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_value_169.get()])?;if c.truth(left){B(c.cmp(v_value_169.get(),D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_value_169.get(),D(255.0))<=0.0)}else{left}})
}
// callback @ 359
fn v_callback_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_total_171=Cell::new(U);
let v_byte_172=Cell::new(U);
store(&v_total_171,arg(args,0));
store(&v_byte_172,arg(args,1));
Ok(c.add(v_total_171.get(),v_byte_172.get()))
}
// atkBuildReceiverPairRequest @ 350
fn v_atkBuildReceiverPairRequest_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cid_164=Cell::new(U);
let v_mid_165=Cell::new(U);
store(&v_cid_164,arg(args,0));
store(&v_mid_165,arg(args,1));
{
let v_payload_166=Cell::new(U);
let v_sum_167=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.list(&[v_cid_164.get(),v_mid_165.get()]),S("every"),&[c.func(v_callback_168,false,Some(this),&[])])?))){{

return Err(c.new_(c.global("Error"),&[S("ATK receiver pairing CID and MID must be bytes.")])?);
}}
store(&v_payload_166,c.new_(c.global("Uint8Array"),&[D(16.0)])?);
let _={let obj=v_payload_166.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_COMPX_COMMAND")?,S("setWirelessDonglePair"))?)?};
let _={let obj=v_payload_166.get();let key=D(4.0);c.set(obj,key,D(2.0))?};
let _={let obj=v_payload_166.get();let key=D(5.0);c.set(obj,key,v_cid_164.get())?};
let _={let obj=v_payload_166.get();let key=D(6.0);c.set(obj,key,v_mid_165.get())?};
store(&v_sum_167,c.add(D(8.0),c.method(c.method(v_payload_166.get(),S("subarray"),&[D(0.0),D(15.0)])?,S("reduce"),&[c.func(v_callback_170,false,Some(this),&[]),D(0.0)])?));
let _={let obj=v_payload_166.get();let key=D(15.0);c.set(obj,key,D((c.int(D(c.num(c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?)-c.num(D((c.int(v_sum_167.get())&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64))?};
return Ok(v_payload_166.get());
}
Ok(U)
}
// callback @ 432
fn v_callback_183(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_184=Cell::new(U);
store(&v_value_184,arg(args,0));
Ok({let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_value_184.get()])?;if c.truth(left){B(c.cmp(v_value_184.get(),D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_value_184.get(),D(65535.0))<=0.0)}else{left}})
}
// callback @ 465
fn v_callback_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_total_192=Cell::new(U);
let v_byte_193=Cell::new(U);
store(&v_total_192,arg(args,0));
store(&v_byte_193,arg(args,1));
Ok(c.add(v_total_192.get(),v_byte_193.get()))
}
// callback @ 468
fn v_callback_195(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(2.0))
}
// callback @ 469
fn v_callback_196(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(255.0))
}
// atkPackAtkR1MacroTable @ 426
fn v_atkPackAtkR1MacroTable_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_steps_174=Cell::new(U);
store(&v_steps_174,arg(args,0));
{
let v_records_175=Cell::new(U);
let v_actionCount_176=Cell::new(U);
let v_payload_177=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_steps_174.get(),S("length"))?,c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_MAX_ACTIONS")?)>0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("An R1 macro holds at most "),c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_MAX_ACTIONS")?,S(" steps.")])])?);
}}
store(&v_records_175,c.list(&[]));
{'v_loop_178: for elem in c.items(c.method(v_steps_174.get(),S("entries"),&[])?)?{c.step()?;let v_index_179=Cell::new(U);
let v_step_180=Cell::new(U);let v_v_181=elem;store(&v_index_179,c.get(v_v_181,D(0.0))?);store(&v_step_180,c.get(v_v_181,D(1.0))?);'v_loop_178_next: {{
let v_holdTime_182=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.list(&[c.get(v_step_180.get(),S("keyCode"))?,c.get(v_step_180.get(),S("holdTime"))?]),S("every"),&[c.func(v_callback_183,false,Some(this),&[])])?))){{

return Err(c.new_(c.global("Error"),&[S("R1 macro values must be 16-bit integers.")])?);
}}
store(&v_holdTime_182,{if c.truth(B(c.eq(v_index_179.get(),D(c.num(c.get(v_steps_174.get(),S("length"))?)-c.num(D(1.0)))))){c.get(v_step_180.get(),S("holdTime"))?}else{c.method(c.global("Math"),S("max"),&[D(20.0),c.get(v_step_180.get(),S("holdTime"))?])?}});
if c.truth({let left=B(c.eq(c.get(v_step_180.get(),S("kind"))?,S("wheel-up")));if !c.truth(left){B(c.eq(c.get(v_step_180.get(),S("kind"))?,S("wheel-down")))}else{left}}){{
let v_direction_185=Cell::new(U);
let v_delay_186=Cell::new(U);
store(&v_direction_185,{if c.truth(B(c.eq(c.get(v_step_180.get(),S("kind"))?,S("wheel-down")))){D(255.0)}else{D(1.0)}});
store(&v_delay_186,c.call(c.load("m_atk_index",super::m_atk_index::init,"packAtkR1MacroDelay")?,U,&[v_holdTime_182.get()])?);
let _=c.method(v_records_175.get(),S("push"),&{let mut v_v_187=Vec::new();v_v_187.push(D((c.int(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_KEY_STATE")?,S("scroll"))?)|c.int(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_KEY_TYPE")?,S("scroll"))?))as f64));v_v_187.push(v_direction_185.get());v_v_187.push(D(0.0));v_v_187.extend(c.items(v_delay_186.get())?);v_v_187.push(D((c.int(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_KEY_STATE")?,S("scroll"))?)|c.int(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_KEY_TYPE")?,S("scroll"))?))as f64));v_v_187.push(D(0.0));v_v_187.push(D(0.0));v_v_187.extend(c.items(v_delay_186.get())?);v_v_187})?;
break 'v_loop_178_next;
}}
if c.truth({let left=B(c.eq(c.get(v_step_180.get(),S("kind"))?,S("mouse-down")));if !c.truth(left){B(c.eq(c.get(v_step_180.get(),S("kind"))?,S("mouse-up")))}else{left}}){{

if c.truth(B(!c.truth(c.method(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_MOUSE_BUTTONS")?,S("has"),&[c.get(v_step_180.get(),S("keyCode"))?])?))){{

return Err(c.new_(c.global("Error"),&[S("R1 mouse macro values must be left, right, middle, back, or forward.")])?);
}}
let _=c.method(v_records_175.get(),S("push"),&{let mut v_v_188=Vec::new();v_v_188.push(D((c.int({if c.truth(B(c.eq(c.get(v_step_180.get(),S("kind"))?,S("mouse-up")))){c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_KEY_STATE")?,S("up"))?}else{c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_KEY_STATE")?,S("down"))?}})|c.int(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_KEY_TYPE")?,S("mouseKey"))?))as f64));v_v_188.push(c.get(v_step_180.get(),S("keyCode"))?);v_v_188.push(D(0.0));v_v_188.extend(c.items(c.call(c.load("m_atk_index",super::m_atk_index::init,"packAtkR1MacroDelay")?,U,&[v_holdTime_182.get()])?)?);v_v_188})?;
break 'v_loop_178_next;
}}
if c.truth({let left=B(c.cmp(c.get(v_step_180.get(),S("keyCode"))?,D(0.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_step_180.get(),S("keyCode"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("R1 keyboard macro values must be bytes with a 16-bit hold time.")])?);
}}
let _=c.method(v_records_175.get(),S("push"),&{let mut v_v_189=Vec::new();v_v_189.push(D((c.int({if c.truth(B(c.eq(c.get(v_step_180.get(),S("kind"))?,S("key-up")))){c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_KEY_STATE")?,S("up"))?}else{c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_KEY_STATE")?,S("down"))?}})|c.int(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_KEY_TYPE")?,S("generalKey"))?))as f64));v_v_189.push(c.get(v_step_180.get(),S("keyCode"))?);v_v_189.push(D(0.0));v_v_189.extend(c.items(c.call(c.load("m_atk_index",super::m_atk_index::init,"packAtkR1MacroDelay")?,U,&[v_holdTime_182.get()])?)?);v_v_189})?;
}}}}
store(&v_actionCount_176,D(c.num(c.get(v_records_175.get(),S("length"))?)/c.num(D(5.0))));
if c.truth(B(c.cmp(v_actionCount_176.get(),c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_MAX_ACTIONS")?)>0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("An R1 macro holds at most "),c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_MAX_ACTIONS")?,S(" actions.")])])?);
}}
store(&v_payload_177,c.list(&{let mut v_v_190=Vec::new();v_v_190.push(v_actionCount_176.get());v_v_190.extend(c.items(v_records_175.get())?);v_v_190}));
let _=c.method(v_payload_177.get(),S("push"),&[D((c.int(D(c.num(D(85.0))-c.num(c.method(v_payload_177.get(),S("reduce"),&[c.func(v_callback_191,false,Some(this),&[]),D(0.0)])?)))&c.int(D(255.0)))as f64)])?;
return Ok(c.list(&{let mut v_v_194=Vec::new();v_v_194.push(D(8.0));v_v_194.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(8.0))]),c.func(v_callback_195,false,Some(this),&[])])?)?);v_v_194.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(22.0))]),c.func(v_callback_196,false,Some(this),&[])])?)?);v_v_194.extend(c.items(v_payload_177.get())?);v_v_194}));
}
Ok(U)
}
// packAtkR1MacroDelay @ 478
fn v_packAtkR1MacroDelay_197(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_198=Cell::new(U);
store(&v_value_198,arg(args,0));
{

return Ok(c.list(&[D((c.int(D((c.int(v_value_198.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_value_198.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// callback @ 576
fn v_callback_220(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_221=Cell::new(U);
store(&v_byte_221,arg(args,0));
Ok(c.method(c.method(v_byte_221.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// atkUnpackAtkR1MacroActions @ 490
fn v_atkUnpackAtkR1MacroActions_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_actionCount_200=Cell::new(U);
let v_records_201=Cell::new(U);
store(&v_actionCount_200,arg(args,0));
store(&v_records_201,arg(args,1));
{
let v_bytes_202=Cell::new(U);
let v_steps_203=Cell::new(U);
let v_wheelPressPending_204=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_actionCount_200.get()])?));if !c.truth(left){B(c.cmp(v_actionCount_200.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_actionCount_200.get(),c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_MAX_ACTIONS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("An R1 macro holds 0-"),c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_MAX_ACTIONS")?,S(" actions.")])])?);
}}
store(&v_bytes_202,c.method(c.global("Array"),S("from"),&[v_records_201.get()])?);
if c.truth(B(c.cmp(c.get(v_bytes_202.get(),S("length"))?,D(c.num(v_actionCount_200.get())*c.num(D(5.0))))<0.0)){{

return Err(c.new_(c.global("Error"),&[S("The R1 macro action table is truncated.")])?);
}}
store(&v_steps_203,c.list(&[]));
store(&v_wheelPressPending_204,B(false));
{let v_index_206=Cell::new(U);store(&v_index_206,D(0.0));'v_loop_205: while c.truth(B(c.cmp(v_index_206.get(),v_actionCount_200.get())<0.0)){c.step()?;'v_loop_205_next: {{
let v_offset_207=Cell::new(U);
let v_status_208=Cell::new(U);
let v_value_209=Cell::new(U);
let v_value2_210=Cell::new(U);
let v_delay_211=Cell::new(U);
let v_keyType_212=Cell::new(U);
let v_isDown_213=Cell::new(U);
let v_isUp_214=Cell::new(U);
let v_isWheelRelease_215=Cell::new(U);
let v_raw_216=Cell::new(U);
store(&v_offset_207,D(c.num(v_index_206.get())*c.num(D(5.0))));
store(&v_status_208,c.get(v_bytes_202.get(),v_offset_207.get())?);
store(&v_value_209,c.get(v_bytes_202.get(),c.add(v_offset_207.get(),D(1.0)))?);
store(&v_value2_210,c.get(v_bytes_202.get(),c.add(v_offset_207.get(),D(2.0)))?);
store(&v_delay_211,D((c.int(D((c.int(c.get(v_bytes_202.get(),c.add(v_offset_207.get(),D(3.0)))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_bytes_202.get(),c.add(v_offset_207.get(),D(4.0)))?))as f64));
store(&v_keyType_212,D((c.int(v_status_208.get())&c.int(D(7.0)))as f64));
store(&v_isDown_213,B(!c.eq(D((c.int(v_status_208.get())&c.int(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_KEY_STATE")?,S("down"))?))as f64),D(0.0))));
store(&v_isUp_214,B(!c.eq(D((c.int(v_status_208.get())&c.int(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_KEY_STATE")?,S("up"))?))as f64),D(0.0))));
store(&v_isWheelRelease_215,{let left={let left={let left={let left=B(c.eq(v_keyType_212.get(),c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_KEY_TYPE")?,S("scroll"))?));if c.truth(left){B(!c.truth(v_isDown_213.get()))}else{left}};if c.truth(left){B(!c.truth(v_isUp_214.get()))}else{left}};if c.truth(left){B(c.eq(v_value2_210.get(),D(0.0)))}else{left}};if c.truth(left){B(c.eq(v_value_209.get(),D(0.0)))}else{left}});
if c.truth({let left=v_wheelPressPending_204.get();if c.truth(left){B(!c.truth(v_isWheelRelease_215.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("This R1 macro contains a wheel press that is not followed by its release.")])?);
}}
if c.truth(B(c.eq(v_keyType_212.get(),c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_KEY_TYPE")?,S("generalKey"))?))){{

if c.truth({let left=B(c.eq(v_isDown_213.get(),v_isUp_214.get()));if !c.truth(left){B(!c.eq(v_value2_210.get(),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("This R1 macro contains a keyboard action with no press or release state.")])?);
}}
let _=c.method(v_steps_203.get(),S("push"),&[c.obj(&[(S("kind"),{if c.truth(v_isDown_213.get()){S("key-down")}else{S("key-up")}}),
(S("keyCode"),v_value_209.get()),
(S("holdTime"),v_delay_211.get())])])?;
break 'v_loop_205_next;
}}
if c.truth(B(c.eq(v_keyType_212.get(),c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_KEY_TYPE")?,S("mouseKey"))?))){{

if c.truth({let left={let left=B(c.eq(v_isDown_213.get(),v_isUp_214.get()));if !c.truth(left){B(!c.eq(v_value2_210.get(),D(0.0)))}else{left}};if !c.truth(left){B(!c.truth(c.method(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_MOUSE_BUTTONS")?,S("has"),&[v_value_209.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("This R1 macro contains a mouse action with no press or release state.")])?);
}}
let _=c.method(v_steps_203.get(),S("push"),&[c.obj(&[(S("kind"),{if c.truth(v_isDown_213.get()){S("mouse-down")}else{S("mouse-up")}}),
(S("keyCode"),v_value_209.get()),
(S("holdTime"),v_delay_211.get())])])?;
break 'v_loop_205_next;
}}
if c.truth({let left={let left={let left=B(c.eq(v_keyType_212.get(),c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_KEY_TYPE")?,S("scroll"))?));if c.truth(left){B(!c.truth(v_isDown_213.get()))}else{left}};if c.truth(left){B(!c.truth(v_isUp_214.get()))}else{left}};if c.truth(left){B(c.eq(v_value2_210.get(),D(0.0)))}else{left}}){{

if c.truth(v_isWheelRelease_215.get()){{
let v_previous_217=Cell::new(U);
store(&v_previous_217,c.method(v_steps_203.get(),S("at"),&[D(-c.num(D(1.0)))])?);
if c.truth({let left=B(!c.truth(v_wheelPressPending_204.get()));if !c.truth(left){{let left=B(!c.eq('v_opt_218: {c.get({let optional=v_previous_217.get();if optional.nil(){break 'v_opt_218 U;}optional},S("kind"))?},S("wheel-up")));if c.truth(left){B(!c.eq('v_opt_219: {c.get({let optional=v_previous_217.get();if optional.nil(){break 'v_opt_219 U;}optional},S("kind"))?},S("wheel-down")))}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("This R1 macro contains an unmatched wheel release action.")])?);
}}
if c.truth(B(!c.eq(c.get(v_previous_217.get(),S("holdTime"))?,v_delay_211.get()))){{

return Err(c.new_(c.global("Error"),&[S("This R1 macro contains a wheel pair with mismatched delays.")])?);
}}
let _={store(&v_wheelPressPending_204,B(false))};
break 'v_loop_205_next;
}}
if c.truth({let left=B(!c.eq(v_value_209.get(),D(1.0)));if c.truth(left){B(!c.eq(v_value_209.get(),D(255.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This R1 macro contains an unsupported wheel direction 0x"),c.method(c.method(v_value_209.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(".")])])?);
}}
let _=c.method(v_steps_203.get(),S("push"),&[c.obj(&[(S("kind"),{if c.truth(B(c.eq(v_value_209.get(),D(1.0)))){S("wheel-up")}else{S("wheel-down")}}),
(S("keyCode"),D(0.0)),
(S("holdTime"),v_delay_211.get())])])?;
let _={store(&v_wheelPressPending_204,B(true))};
break 'v_loop_205_next;
}}
store(&v_raw_216,c.method(c.method(c.list(&[v_status_208.get(),v_value_209.get(),v_value2_210.get(),c.get(v_bytes_202.get(),c.add(v_offset_207.get(),D(3.0)))?,c.get(v_bytes_202.get(),c.add(v_offset_207.get(),D(4.0)))?]),S("map"),&[c.func(v_callback_220,false,Some(this),&[])])?,S("join"),&[S(" ")])?);
return Err(c.new_(c.global("Error"),&[c.concat(&[S("This R1 macro contains vendor action type "),v_keyType_212.get(),S(" (record "),v_raw_216.get(),S("), which the editor cannot safely edit.")])])?);
}}let _={let old=v_index_206.get();let new=c.add(old,D(1.0));store(&v_index_206,new);new};}}
if c.truth(v_wheelPressPending_204.get()){{

return Err(c.new_(c.global("Error"),&[S("This R1 macro ends with a wheel press that has no matching release.")])?);
}}
return Ok(v_steps_203.get());
}
Ok(U)
}
// callback @ 593
fn v_callback_229(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_230=Cell::new(U);
store(&v_value_230,arg(args,0));
Ok({let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_value_230.get()])?;if c.truth(left){B(c.cmp(v_value_230.get(),D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_value_230.get(),D(255.0))<=0.0)}else{left}})
}
// atkPackAtkR1MacroStep @ 590
fn v_atkPackAtkR1MacroStep_222(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_input_223=Cell::new(U);
let v_position_224=Cell::new(U);
let v_macroId_225=Cell::new(U);
let v_startType_226=Cell::new(U);
let v_runCount_227=Cell::new(U);
store(&v_input_223,arg(args,0));
store(&v_position_224,arg(args,1));
store(&v_macroId_225,arg(args,2));
store(&v_startType_226,arg(args,3));
store(&v_runCount_227,arg(args,4));
{
let v_step_228=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_position_224.get()])?));if !c.truth(left){B(c.cmp(v_position_224.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_position_224.get(),D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Macro step position is invalid.")])?);}
if c.truth(B(!c.truth(c.method(c.list(&[v_macroId_225.get(),v_startType_226.get(),v_runCount_227.get()]),S("every"),&[c.func(v_callback_229,false,Some(this),&[])])?))){{

return Err(c.new_(c.global("Error"),&[S("ATK macro identifiers must be bytes.")])?);
}}
if c.truth({let left=B(c.eq(v_startType_226.get(),c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_START_TYPES")?,S("loopCount"))?));if c.truth(left){B(!c.eq(v_runCount_227.get(),D(1.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("This SetMacroKey frame has no repeat-count field; only a single pass can be sent.")])?);
}}
store(&v_step_228,c.list(&[]));
if c.truth({let left=B(c.eq(c.get(v_input_223.get(),S("kind"))?,S("wheel-up")));if !c.truth(left){B(c.eq(c.get(v_input_223.get(),S("kind"))?,S("wheel-down")))}else{left}}){{

let _=c.method(v_step_228.get(),S("push"),&{let mut v_v_231=Vec::new();v_v_231.push(v_position_224.get());v_v_231.push(D(2.0));v_v_231.push(D(0.0));v_v_231.push({if c.truth(B(c.eq(c.get(v_input_223.get(),S("kind"))?,S("wheel-down")))){D(255.0)}else{D(1.0)}});v_v_231.push(D(0.0));v_v_231.extend(c.items(c.call(c.load("m_atk_index",super::m_atk_index::init,"packAtkR1Uint16")?,U,&[c.get(v_input_223.get(),S("holdTime"))?])?)?);v_v_231.push(v_macroId_225.get());v_v_231.push(v_startType_226.get());v_v_231})?;
return Ok(v_step_228.get());
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_input_223.get(),S("keyCode"))?])?));if !c.truth(left){B(c.cmp(c.get(v_input_223.get(),S("keyCode"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_input_223.get(),S("keyCode"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("ATK macro keycode must be a byte.")])?);
}}
if c.truth({let left={let left=B(c.eq(c.get(v_input_223.get(),S("kind"))?,S("mouse-down")));if !c.truth(left){B(c.eq(c.get(v_input_223.get(),S("kind"))?,S("mouse-up")))}else{left}};if c.truth(left){B(!c.truth(c.method(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_MOUSE_BUTTONS")?,S("has"),&[c.get(v_input_223.get(),S("keyCode"))?])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("ATK mouse macro keycode must be left, right, middle, back, or forward.")])?);
}}
let _=c.method(v_step_228.get(),S("push"),&{let mut v_v_232=Vec::new();v_v_232.push(v_position_224.get());v_v_232.push(D(0.0));v_v_232.push({if c.truth({let left=B(c.eq(c.get(v_input_223.get(),S("kind"))?,S("key-up")));if !c.truth(left){B(c.eq(c.get(v_input_223.get(),S("kind"))?,S("mouse-up")))}else{left}}){D(1.0)}else{D(0.0)}});v_v_232.push(c.get(v_input_223.get(),S("keyCode"))?);v_v_232.push(D(0.0));v_v_232.extend(c.items(c.call(c.load("m_atk_index",super::m_atk_index::init,"packAtkR1Uint16")?,U,&[c.get(v_input_223.get(),S("holdTime"))?])?)?);v_v_232.push(v_macroId_225.get());v_v_232.push(v_startType_226.get());v_v_232})?;
return Ok(v_step_228.get());
}
Ok(U)
}
// packAtkR1Uint16 @ 615
fn v_packAtkR1Uint16_233(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_234=Cell::new(U);
store(&v_value_234,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_234.get()])?));if !c.truth(left){B(c.cmp(v_value_234.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_234.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("ATK macro hold time must be a 16-bit integer.")])?);
}}
return Ok(c.list(&[D((c.int(v_value_234.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_234.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// callback @ 644
fn v_callback_243(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_total_244=Cell::new(U);
let v_byte_245=Cell::new(U);
store(&v_total_244,arg(args,0));
store(&v_byte_245,arg(args,1));
Ok(D((c.int(c.add(v_total_244.get(),v_byte_245.get()))&c.int(D(255.0)))as f64))
}
// atkBuildAtkR1MacroKey @ 622
fn v_atkBuildAtkR1MacroKey_235(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_keyIndex_236=Cell::new(U);
let v_step_237=Cell::new(U);
store(&v_keyIndex_236,arg(args,0));
store(&v_step_237,arg(args,1));
{
let v_payload_238=Cell::new(U);
let v_sum_239=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_keyIndex_236.get()])?));if !c.truth(left){B(c.cmp(v_keyIndex_236.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_keyIndex_236.get(),D(5.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("ATK macro button index is invalid.")])?);
}}
if c.truth(B(!c.eq(c.get(v_step_237.get(),S("length"))?,D(9.0)))){return Err(c.new_(c.global("Error"),&[S("ATK macro step must contain nine bytes.")])?);}
store(&v_payload_238,c.new_(c.global("Uint8Array"),&[D(16.0)])?);
let _={let obj=v_payload_238.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_COMPX_COMMAND")?,S("setMacroKey"))?)?};
let _={let obj=v_payload_238.get();let key=D(4.0);c.set(obj,key,D(11.0))?};
let _={let obj=v_payload_238.get();let key=D(5.0);c.set(obj,key,v_keyIndex_236.get())?};
{let v_offset_241=Cell::new(U);store(&v_offset_241,D(0.0));'v_loop_240: while c.truth(B(c.cmp(v_offset_241.get(),D(9.0))<0.0)){c.step()?;'v_loop_240_next: {{
let v_byte_242=Cell::new(U);
store(&v_byte_242,c.get(v_step_237.get(),v_offset_241.get())?);
if c.truth({let left={let left={let left=B(!c.eq(S(c.typeof_(v_byte_242.get())),S("number")));if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_byte_242.get()])?))}else{left}};if !c.truth(left){B(c.cmp(v_byte_242.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_byte_242.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("ATK macro step bytes must be whole numbers in 0-255.")])?);
}}
let _={let obj=v_payload_238.get();let key=c.add(v_offset_241.get(),D(6.0));c.set(obj,key,v_byte_242.get())?};
}}let _={let old=v_offset_241.get();let new=c.add(old,D(1.0));store(&v_offset_241,new);new};}}
store(&v_sum_239,c.add(D(8.0),c.method(c.method(c.global("Array"),S("from"),&[c.method(v_payload_238.get(),S("subarray"),&[D(0.0),D(15.0)])?])?,S("reduce"),&[c.func(v_callback_243,false,Some(this),&[]),D(0.0)])?));
let _={let obj=v_payload_238.get();let key=D(15.0);c.set(obj,key,D((c.int(D(c.num(c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?)-c.num(D((c.int(v_sum_239.get())&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64))?};
return Ok(v_payload_238.get());
}
Ok(U)
}
// callback @ 668
fn v_callback_248(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_id_247=caps[0];
let v_action_249=Cell::new(U);
store(&v_action_249,arg(args,0));
Ok(B(c.eq(c.get(v_action_249.get(),S("id"))?,c.val(v_id_247))))
}
// atkButtonAction @ 667
fn v_atkButtonAction_246(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_247=c.slot(U);
c.assign(v_id_247,arg(args,0));
{

return Ok({let left=c.method(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_248,false,Some(this),&[v_id_247])])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 672
fn v_callback_255(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_keyClass_251=caps[0];
let v_value1_252=caps[1];
let v_value2_253=caps[2];
let v_action_256=Cell::new(U);
store(&v_action_256,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_action_256.get(),S("keyClass"))?,c.val(v_keyClass_251)));if c.truth(left){B(c.eq(c.get(v_action_256.get(),S("value1"))?,c.val(v_value1_252)))}else{left}};if c.truth(left){B(c.eq(c.get(v_action_256.get(),S("value2"))?,c.val(v_value2_253)))}else{left}})
}
// atkButtonActionId @ 671
fn v_atkButtonActionId_250(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_keyClass_251=c.slot(U);
let v_value1_252=c.slot(U);
let v_value2_253=c.slot(U);
c.assign(v_keyClass_251,arg(args,0));
c.assign(v_value1_252,arg(args,1));
c.assign(v_value2_253,arg(args,2));
{

return Ok({let left='v_opt_254: {c.get({let optional=c.method(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_255,false,Some(this),&[v_keyClass_251,v_value1_252,v_value2_253])])?;if optional.nil(){break 'v_opt_254 U;}optional},S("id"))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 676
fn v_callback_259(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_260=Cell::new(U);
store(&v_value_260,arg(args,0));
Ok({let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_value_260.get()])?;if c.truth(left){B(c.cmp(v_value_260.get(),D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_value_260.get(),D(255.0))<=0.0)}else{left}})
}
// atkPackButtonAssignment @ 675
fn v_atkPackButtonAssignment_257(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_258=Cell::new(U);
store(&v_action_258,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.list(&[c.get(v_action_258.get(),S("keyClass"))?,c.get(v_action_258.get(),S("value1"))?,c.get(v_action_258.get(),S("value2"))?]),S("every"),&[c.func(v_callback_259,false,Some(this),&[])])?))){{

return Err(c.new_(c.global("Error"),&[S("ATK button assignments must use byte values.")])?);
}}
return Ok(c.list(&[c.get(v_action_258.get(),S("keyClass"))?,c.get(v_action_258.get(),S("value1"))?,c.get(v_action_258.get(),S("value2"))?,D((c.int(D(c.num(D(c.num(D(c.num(c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?)-c.num(c.get(v_action_258.get(),S("keyClass"))?)))-c.num(c.get(v_action_258.get(),S("value1"))?)))-c.num(c.get(v_action_258.get(),S("value2"))?)))&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// hexByte @ 727
fn v_hexByte_261(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_262=Cell::new(U);
store(&v_value_262,arg(args,0));
{

return Ok(c.method(c.method(v_value_262.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?);
}
Ok(U)
}
// atkDescribeButtonAction @ 731
fn v_atkDescribeButtonAction_263(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_keyClass_264=Cell::new(U);
let v_value1_265=Cell::new(U);
let v_value2_266=Cell::new(U);
store(&v_keyClass_264,arg(args,0));
store(&v_value1_265,arg(args,1));
store(&v_value2_266,arg(args,2));
{
let v_kind_267=Cell::new(U);
if c.truth(B(c.eq(v_keyClass_264.get(),c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_BUTTON_CLASS")?,S("disabled"))?))){return Ok(S("Disabled"));}
if c.truth(B(c.eq(v_keyClass_264.get(),c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_BUTTON_CLASS")?,S("mouse"))?))){return Ok({let left=c.get(c.load("m_atk_index",super::m_atk_index::init,"MOUSE_ACTION_LABELS")?,v_value1_265.get())?;if left.nil(){c.concat(&[S("Mouse button 0x"),c.call(c.load("m_atk_index",super::m_atk_index::init,"hexByte")?,U,&[v_value1_265.get()])?,S("")])}else{left}});}
if c.truth(B(c.eq(v_keyClass_264.get(),c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_BUTTON_CLASS")?,S("dpi"))?))){return Ok({let left=c.get(c.load("m_atk_index",super::m_atk_index::init,"DPI_ACTION_LABELS")?,v_value1_265.get())?;if left.nil(){c.concat(&[S("DPI control 0x"),c.call(c.load("m_atk_index",super::m_atk_index::init,"hexByte")?,U,&[v_value1_265.get()])?,S("")])}else{left}});}
if c.truth(B(c.eq(v_keyClass_264.get(),c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_BUTTON_CLASS")?,S("horizontalScroll"))?))){{

return Ok({if c.truth(B(c.eq(v_value1_265.get(),D(1.0)))){S("Horizontal scroll left")}else{{if c.truth(B(c.eq(v_value1_265.get(),D(2.0)))){S("Horizontal scroll right")}else{c.concat(&[S("Horizontal scroll 0x"),c.call(c.load("m_atk_index",super::m_atk_index::init,"hexByte")?,U,&[v_value1_265.get()])?,S("")])}}}});
}}
if c.truth(B(c.eq(v_keyClass_264.get(),c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_BUTTON_CLASS")?,S("wheel"))?))){{

return Ok({if c.truth(B(c.eq(v_value1_265.get(),D(1.0)))){S("Wheel up")}else{{if c.truth(B(c.eq(v_value1_265.get(),D(2.0)))){S("Wheel down")}else{c.concat(&[S("Wheel 0x"),c.call(c.load("m_atk_index",super::m_atk_index::init,"hexByte")?,U,&[v_value1_265.get()])?,S("")])}}}});
}}
store(&v_kind_267,{let left=c.get(c.load("m_atk_index",super::m_atk_index::init,"BUTTON_CLASS_LABELS")?,v_keyClass_264.get())?;if left.nil(){c.concat(&[S("Unknown class 0x"),c.call(c.load("m_atk_index",super::m_atk_index::init,"hexByte")?,U,&[v_keyClass_264.get()])?,S("")])}else{left}});
return Ok(c.concat(&[S(""),v_kind_267.get(),S(" (0x"),c.call(c.load("m_atk_index",super::m_atk_index::init,"hexByte")?,U,&[v_value1_265.get()])?,S(", 0x"),c.call(c.load("m_atk_index",super::m_atk_index::init,"hexByte")?,U,&[v_value2_266.get()])?,S(")")]));
}
Ok(U)
}
// atkDecodeButtonAssignment @ 747
fn v_atkDecodeButtonAssignment_268(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_269=Cell::new(U);
store(&v_data_269,arg(args,0));
{
let v_keyClass_270=Cell::new(U);
let v_value1_271=Cell::new(U);
let v_value2_272=Cell::new(U);
let v_checksum_273=Cell::new(U);
let v_raw_274=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_data_269.get(),S("length"))?,D(4.0))<0.0)){return Ok(Null);}
let v_v_275=v_data_269.get();store(&v_keyClass_270,c.get(v_v_275,D(0.0))?);store(&v_value1_271,c.get(v_v_275,D(1.0))?);store(&v_value2_272,c.get(v_v_275,D(2.0))?);store(&v_checksum_273,c.get(v_v_275,D(3.0))?);
store(&v_raw_274,c.method(c.method(c.list(&[v_keyClass_270.get(),v_value1_271.get(),v_value2_272.get(),v_checksum_273.get()]),S("map"),&[c.load("m_atk_index",super::m_atk_index::init,"hexByte")?])?,S("join"),&[S(" ")])?);
return Ok(c.obj(&[(S("keyClass"),v_keyClass_270.get()),
(S("value1"),v_value1_271.get()),
(S("value2"),v_value2_272.get()),
(S("checksum"),v_checksum_273.get()),
(S("checksumValid"),B(c.eq(D(c.num(c.add(c.add(c.add(v_keyClass_270.get(),v_value1_271.get()),v_value2_272.get()),v_checksum_273.get()))%c.num(D(256.0))),c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?))),
(S("label"),c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDescribeButtonAction")?,U,&[v_keyClass_270.get(),v_value1_271.get(),v_value2_272.get()])?),
(S("raw"),v_raw_274.get())]));
}
Ok(U)
}
// atkDecodeReceiverStatus @ 762
fn v_atkDecodeReceiverStatus_276(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_277=Cell::new(U);
store(&v_data_277,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_data_277.get(),S("length"))?,D(4.0))<0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("online"),B(c.eq(c.get(v_data_277.get(),D(0.0))?,D(1.0)))),
(S("status"),c.get(v_data_277.get(),D(0.0))?),
(S("rfId"),c.method(c.method(c.method(c.list(&[c.get(v_data_277.get(),D(3.0))?,c.get(v_data_277.get(),D(2.0))?,c.get(v_data_277.get(),D(1.0))?]),S("map"),&[c.load("m_atk_index",super::m_atk_index::init,"hexByte")?])?,S("join"),&[S("")])?,S("toUpperCase"),&[])?)]));
}
Ok(U)
}
// atkDecodePairingStatus @ 771
fn v_atkDecodePairingStatus_278(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_279=Cell::new(U);
store(&v_data_279,arg(args,0));
{

return Ok({if c.truth(B(c.cmp(c.get(v_data_279.get(),S("length"))?,D(2.0))<0.0)){Null}else{c.obj(&[(S("status"),c.get(v_data_279.get(),D(0.0))?),
(S("secondsRemaining"),c.get(v_data_279.get(),D(1.0))?)])}});
}
Ok(U)
}
// firmwareField @ 779
fn v_firmwareField_280(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_281=Cell::new(U);
let v_index_282=Cell::new(U);
store(&v_data_281,arg(args,0));
store(&v_index_282,arg(args,1));
{
let v_start_283=Cell::new(U);
store(&v_start_283,c.add(c.load("m_atk_index",super::m_atk_index::init,"ATK_FIRMWARE_FIELD_BASE")?,D(c.num(v_index_282.get())*c.num(c.load("m_atk_index",super::m_atk_index::init,"ATK_FIRMWARE_FIELD_LENGTH")?))));
return Ok(c.method(v_data_281.get(),S("subarray"),&[v_start_283.get(),c.add(v_start_283.get(),c.load("m_atk_index",super::m_atk_index::init,"ATK_FIRMWARE_FIELD_LENGTH")?)])?);
}
Ok(U)
}
// asciiField @ 783
fn v_asciiField_284(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_285=Cell::new(U);
let v_index_286=Cell::new(U);
store(&v_data_285,arg(args,0));
store(&v_index_286,arg(args,1));
{
let v_field_287=Cell::new(U);
let v_end_288=Cell::new(U);
store(&v_field_287,c.call(c.load("m_atk_index",super::m_atk_index::init,"firmwareField")?,U,&[v_data_285.get(),v_index_286.get()])?);
store(&v_end_288,c.method(v_field_287.get(),S("indexOf"),&[D(0.0)])?);
return Ok(c.method(c.new_(c.global("TextDecoder"),&[S("ascii")])?,S("decode"),&[{if c.truth(B(c.cmp(v_end_288.get(),D(0.0))<0.0)){v_field_287.get()}else{c.method(v_field_287.get(),S("subarray"),&[D(0.0),v_end_288.get()])?}}])?);
}
Ok(U)
}
// firmwareEndpoint @ 788
fn v_firmwareEndpoint_289(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_path_290=Cell::new(U);
store(&v_path_290,arg(args,0));
{
let v_match_291=Cell::new(U);
store(&v_match_291,c.method(c.pattern("(?:^|&)vid_([0-9a-f]+)&pid_([0-9a-f]+)(?:&|$)","i"),S("exec"),&[v_path_290.get()])?);
if c.truth(B(!c.truth(v_match_291.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid COMPX firmware endpoint: "),{let left=v_path_290.get();if !c.truth(left){S("empty")}else{left}},S(".")])])?);}
return Ok(c.obj(&[(S("vendorId"),c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_291.get(),D(1.0))?,D(16.0)])?),
(S("productId"),c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_291.get(),D(2.0))?,D(16.0)])?),
(S("path"),v_path_290.get())]));
}
Ok(U)
}
// atkCompxPayloadCrc @ 795
fn v_atkCompxPayloadCrc_292(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_293=Cell::new(U);
store(&v_data_293,arg(args,0));
{
let v_crc_294=Cell::new(U);
store(&v_crc_294,D(4294967295.0));
{'v_loop_295: for elem in c.items(v_data_293.get())?{c.step()?;let v_byte_296=Cell::new(U);store(&v_byte_296,elem);'v_loop_295_next: {{

let _={let old=v_crc_294.get();let new=D((c.int(old)^c.int(v_byte_296.get()))as f64);store(&v_crc_294,new);new};
{let v_bit_298=Cell::new(U);store(&v_bit_298,D(0.0));'v_loop_297: while c.truth(B(c.cmp(v_bit_298.get(),D(8.0))<0.0)){c.step()?;'v_loop_297_next: {let _={store(&v_crc_294,D((c.int(D(((c.int(v_crc_294.get())as u32)>>(c.int(D(1.0))&31))as f64))^c.int({if c.truth(B(c.eq(D((c.int(v_crc_294.get())&c.int(D(1.0)))as f64),D(0.0)))){D(0.0)}else{D(3988292384.0)}}))as f64))};}let _={let old=v_bit_298.get();let new=c.add(old,D(1.0));store(&v_bit_298,new);new};}}
}}}}
return Ok(D(((c.int(v_crc_294.get())as u32)>>(c.int(D(0.0))&31))as f64));
}
Ok(U)
}
// commandField @ 804
fn v_commandField_299(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_300=Cell::new(U);
let v_index_301=Cell::new(U);
store(&v_data_300,arg(args,0));
store(&v_index_301,arg(args,1));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.call(c.load("m_atk_index",super::m_atk_index::init,"firmwareField")?,U,&[v_data_300.get(),v_index_301.get()])?])?);
}
Ok(U)
}
// atkParseCompxFirmware @ 808
fn v_atkParseCompxFirmware_302(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_303=Cell::new(U);
store(&v_data_303,arg(args,0));
{
let v_view_304=Cell::new(U);
let v_headerLength_305=Cell::new(U);
let v_firmwareLength_306=Cell::new(U);
let v_prepareCommand_307=Cell::new(U);
let v_payloadCrc_308=Cell::new(U);
let v_payload_309=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_data_303.get(),S("length"))?,c.load("m_atk_index",super::m_atk_index::init,"ATK_COMPX_FIRMWARE_PAYLOAD_OFFSET")?)<0.0)){return Err(c.new_(c.global("Error"),&[S("COMPX firmware package is shorter than its header area.")])?);}
store(&v_view_304,c.new_(c.global("DataView"),&[c.get(v_data_303.get(),S("buffer"))?,c.get(v_data_303.get(),S("byteOffset"))?,c.get(v_data_303.get(),S("byteLength"))?])?);
store(&v_headerLength_305,c.method(v_view_304.get(),S("getUint32"),&[D(4.0),B(true)])?);
store(&v_firmwareLength_306,c.method(v_view_304.get(),S("getUint32"),&[D(8.0),B(true)])?);
if c.truth(B(!c.eq(v_headerLength_305.get(),c.load("m_atk_index",super::m_atk_index::init,"ATK_COMPX_FIRMWARE_HEADER_LENGTH")?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported COMPX header length "),v_headerLength_305.get(),S(".")])])?);}
if c.truth({let left=B(c.cmp(v_firmwareLength_306.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.add(c.load("m_atk_index",super::m_atk_index::init,"ATK_COMPX_FIRMWARE_PAYLOAD_OFFSET")?,v_firmwareLength_306.get()),c.get(v_data_303.get(),S("length"))?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("COMPX firmware payload length exceeds the package.")])?);
}}
store(&v_prepareCommand_307,c.call(c.load("m_atk_index",super::m_atk_index::init,"commandField")?,U,&[v_data_303.get(),D(7.0)])?);
store(&v_payloadCrc_308,c.method(c.new_(c.global("DataView"),&[c.get(v_prepareCommand_307.get(),S("buffer"))?,c.get(v_prepareCommand_307.get(),S("byteOffset"))?,c.get(v_prepareCommand_307.get(),S("byteLength"))?])?,S("getUint32"),&[D(19.0),B(false)])?);
store(&v_payload_309,c.method(v_data_303.get(),S("subarray"),&[c.load("m_atk_index",super::m_atk_index::init,"ATK_COMPX_FIRMWARE_PAYLOAD_OFFSET")?,c.add(c.load("m_atk_index",super::m_atk_index::init,"ATK_COMPX_FIRMWARE_PAYLOAD_OFFSET")?,v_firmwareLength_306.get())])?);
return Ok(c.obj(&[(S("headerCrc"),c.method(v_view_304.get(),S("getUint32"),&[D(0.0),B(true)])?),
(S("headerLength"),v_headerLength_305.get()),
(S("firmwareLength"),v_firmwareLength_306.get()),
(S("nextFileAddress"),c.method(v_view_304.get(),S("getUint32"),&[D(12.0),B(true)])?),
(S("version"),c.method(c.method(v_view_304.get(),S("getUint32"),&[D(16.0),B(true)])?,S("toString"),&[D(16.0)])?),
(S("deviceType"),c.method(v_view_304.get(),S("getUint8"),&[D(20.0)])?),
(S("cid"),c.method(v_view_304.get(),S("getUint8"),&[D(21.0)])?),
(S("mid"),c.method(v_view_304.get(),S("getUint8"),&[D(22.0)])?),
(S("fileId"),c.call(c.load("m_atk_index",super::m_atk_index::init,"asciiField")?,U,&[v_data_303.get(),D(0.0)])?),
(S("icName"),c.call(c.load("m_atk_index",super::m_atk_index::init,"asciiField")?,U,&[v_data_303.get(),D(1.0)])?),
(S("bootInput"),c.call(c.load("m_atk_index",super::m_atk_index::init,"firmwareEndpoint")?,U,&[c.call(c.load("m_atk_index",super::m_atk_index::init,"asciiField")?,U,&[v_data_303.get(),D(2.0)])?])?),
(S("bootOutput"),c.call(c.load("m_atk_index",super::m_atk_index::init,"firmwareEndpoint")?,U,&[c.call(c.load("m_atk_index",super::m_atk_index::init,"asciiField")?,U,&[v_data_303.get(),D(3.0)])?])?),
(S("normalInput"),c.call(c.load("m_atk_index",super::m_atk_index::init,"firmwareEndpoint")?,U,&[c.call(c.load("m_atk_index",super::m_atk_index::init,"asciiField")?,U,&[v_data_303.get(),D(4.0)])?])?),
(S("normalOutput"),c.call(c.load("m_atk_index",super::m_atk_index::init,"firmwareEndpoint")?,U,&[c.call(c.load("m_atk_index",super::m_atk_index::init,"asciiField")?,U,&[v_data_303.get(),D(5.0)])?])?),
(S("resetCommand"),c.call(c.load("m_atk_index",super::m_atk_index::init,"commandField")?,U,&[v_data_303.get(),D(6.0)])?),
(S("prepareCommand"),v_prepareCommand_307.get()),
(S("downloadCommand"),c.call(c.load("m_atk_index",super::m_atk_index::init,"commandField")?,U,&[v_data_303.get(),D(8.0)])?),
(S("sensorName"),c.call(c.load("m_atk_index",super::m_atk_index::init,"asciiField")?,U,&[v_data_303.get(),D(9.0)])?),
(S("productName"),c.call(c.load("m_atk_index",super::m_atk_index::init,"asciiField")?,U,&[v_data_303.get(),D(10.0)])?),
(S("payloadCrc"),v_payloadCrc_308.get()),
(S("payloadCrcValid"),B(c.eq(c.call(c.load("m_atk_index",super::m_atk_index::init,"atkCompxPayloadCrc")?,U,&[v_payload_309.get()])?,v_payloadCrc_308.get())))]));
}
Ok(U)
}
// atkPackSensorMode @ 865
fn v_atkPackSensorMode_310(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_311=Cell::new(U);
store(&v_mode_311,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_mode_311.get()])?));if !c.truth(left){B(c.cmp(v_mode_311.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_mode_311.get(),D(2.0))>0.0)}else{left}}){return Ok(Null);}
return Ok(c.list(&{let mut v_v_312=Vec::new();v_v_312.push(D(0.0));v_v_312.push(c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?);v_v_312.extend(c.items(c.load("m_atk_index",super::m_atk_index::init,"ATK_SENSOR_PERFORMANCE_MARKER")?)?);v_v_312.push(v_mode_311.get());v_v_312.push(D((c.int(D(c.num(c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?)-c.num(v_mode_311.get())))&c.int(D(255.0)))as f64));v_v_312}));
}
Ok(U)
}
// atkDecodeSensorMode @ 871
fn v_atkDecodeSensorMode_313(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_314=Cell::new(U);
store(&v_data_314,arg(args,0));
{
let v_mode_315=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_data_314.get(),S("length"))?,D(6.0))<0.0)){return Ok(Null);}
if c.truth(B(!c.eq(D((c.int(c.add(c.get(v_data_314.get(),D(2.0))?,c.get(v_data_314.get(),D(3.0))?))&c.int(D(255.0)))as f64),c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?))){return Ok(Null);}
store(&v_mode_315,c.get(v_data_314.get(),D(4.0))?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_mode_315.get()])?));if !c.truth(left){B(c.cmp(v_mode_315.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_mode_315.get(),D(2.0))>0.0)}else{left}}){return Ok(Null);}
if c.truth(B(!c.eq(D((c.int(c.add(v_mode_315.get(),c.get(v_data_314.get(),D(5.0))?))&c.int(D(255.0)))as f64),c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?))){return Ok(Null);}
return Ok(v_mode_315.get());
}
Ok(U)
}
// atkPackAntiMistouch @ 894
fn v_atkPackAntiMistouch_316(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_317=Cell::new(U);
store(&v_milliseconds_317,arg(args,0));
{
let v_units_318=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_milliseconds_317.get()])?));if !c.truth(left){B(c.cmp(v_milliseconds_317.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_milliseconds_317.get(),c.load("m_atk_index",super::m_atk_index::init,"ATK_ANTI_MISTOUCH_MAX_MS")?)>0.0)}else{left}}){return Ok(Null);}
if c.truth({let left=B(!c.eq(v_milliseconds_317.get(),D(0.0)));if c.truth(left){B(!c.eq(D(c.num(v_milliseconds_317.get())%c.num(c.load("m_atk_index",super::m_atk_index::init,"ATK_ANTI_MISTOUCH_STEP_MS")?)),D(0.0)))}else{left}}){return Ok(Null);}
store(&v_units_318,D(c.num(v_milliseconds_317.get())/c.num(c.load("m_atk_index",super::m_atk_index::init,"ATK_ANTI_MISTOUCH_STEP_MS")?)));
return Ok(c.list(&[v_units_318.get(),D((c.int(D(c.num(c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?)-c.num(v_units_318.get())))&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// atkDecodeAntiMistouch @ 903
fn v_atkDecodeAntiMistouch_319(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_320=Cell::new(U);
let v_checksum_321=Cell::new(U);
store(&v_value_320,arg(args,0));
store(&v_checksum_321,arg(args,1));
{

if c.truth(B(!c.eq(D((c.int(c.add(v_value_320.get(),v_checksum_321.get()))&c.int(D(255.0)))as f64),c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?))){return Ok(Null);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_320.get()])?));if !c.truth(left){B(c.cmp(v_value_320.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_320.get(),D(255.0))>0.0)}else{left}}){return Ok(Null);}
return Ok(D(c.num(v_value_320.get())*c.num(c.load("m_atk_index",super::m_atk_index::init,"ATK_ANTI_MISTOUCH_STEP_MS")?)));
}
Ok(U)
}
// callback @ 921
fn v_callback_326(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_total_327=Cell::new(U);
let v_byte_328=Cell::new(U);
store(&v_total_327,arg(args,0));
store(&v_byte_328,arg(args,1));
Ok(c.add(v_total_327.get(),v_byte_328.get()))
}
// atkBuildDongleLight @ 914
fn v_atkBuildDongleLight_322(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_323=Cell::new(U);
store(&v_mode_323,arg(args,0));
{
let v_payload_324=Cell::new(U);
let v_sum_325=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_mode_323.get()])?));if !c.truth(left){B(c.cmp(v_mode_323.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_mode_323.get(),D(3.0))>0.0)}else{left}}){return Ok(Null);}
store(&v_payload_324,c.new_(c.global("Uint8Array"),&[D(16.0)])?);
let _={let obj=v_payload_324.get();let key=D(0.0);c.set(obj,key,c.load("m_atk_index",super::m_atk_index::init,"ATK_DONGLE_LIGHT_COMMAND")?)?};
let _={let obj=v_payload_324.get();let key=D(4.0);c.set(obj,key,D(10.0))?};
let _={let obj=v_payload_324.get();let key=D(5.0);c.set(obj,key,v_mode_323.get())?};
store(&v_sum_325,c.add(D(8.0),c.method(c.method(v_payload_324.get(),S("subarray"),&[D(0.0),D(15.0)])?,S("reduce"),&[c.func(v_callback_326,false,Some(this),&[]),D(0.0)])?));
let _={let obj=v_payload_324.get();let key=D(15.0);c.set(obj,key,D((c.int(D(c.num(c.load("m_atk_index",super::m_atk_index::init,"CHECKSUM_TOTAL")?)-c.num(D((c.int(v_sum_325.get())&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64))?};
return Ok(v_payload_324.get());
}
Ok(U)
}
// atkDecodeDongleLightMode @ 926
fn v_atkDecodeDongleLightMode_329(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_330=Cell::new(U);
store(&v_data_330,arg(args,0));
{
let v_mode_331=Cell::new(U);
store(&v_mode_331,c.get(v_data_330.get(),D(0.0))?);
return Ok({if c.truth({let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_mode_331.get()])?;if c.truth(left){B(c.cmp(v_mode_331.get(),D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_mode_331.get(),D(3.0))<=0.0)}else{left}}){v_mode_331.get()}else{Null}});
}
Ok(U)
}
// callback @ 37
fn v_callback_332(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_333=Cell::new(U);
store(&v_code_333,arg(args,0));
Ok(B(!c.truth(c.method(c.load("m_atk_index",super::m_atk_index::init,"PAW3395SE_INVALID_CODES")?,S("has"),&[v_code_333.get()])?)))
}
// callback @ 36
fn v_callback_334(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___335=Cell::new(U);
let v_index_336=Cell::new(U);
store(&v___335,arg(args,0));
store(&v_index_336,arg(args,1));
Ok(c.add(v_index_336.get(),D(1.0)))
}
