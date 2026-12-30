// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// wallhack/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_wallhack_index","wallhackPollingRankToHz",c.func(v_wallhackPollingRankToHz_1,false,None,&[]));
c.define("m_wallhack_index","wallhackPollingHzToRank",c.func(v_wallhackPollingHzToRank_3,false,None,&[]));
c.define("m_wallhack_index","wallhackPollingHzToNearestRank",c.func(v_wallhackPollingHzToNearestRank_9,false,None,&[]));
c.define("m_wallhack_index","wallhackBuildPollRateWrite",c.func(v_wallhackBuildPollRateWrite_18,false,None,&[]));
c.define("m_wallhack_index","wallhackLodFromCode",c.func(v_wallhackLodFromCode_21,false,None,&[]));
c.define("m_wallhack_index","wallhackLodToCode",c.func(v_wallhackLodToCode_24,false,None,&[]));
c.define("m_wallhack_index","wallhackRawToSensorAngle",c.func(v_wallhackRawToSensorAngle_26,false,None,&[]));
c.define("m_wallhack_index","wallhackSensorAngleToRaw",c.func(v_wallhackSensorAngleToRaw_29,false,None,&[]));
c.define("m_wallhack_index","wallhackScanningModeFromByte",c.func(v_wallhackScanningModeFromByte_31,false,None,&[]));
c.define("m_wallhack_index","wallhackScanningModeToByte",c.func(v_wallhackScanningModeToByte_33,false,None,&[]));
c.define("m_wallhack_index","wallhackMouseName",c.func(v_wallhackMouseName_35,false,None,&[]));
c.define("m_wallhack_index","wallhackKeyboardName",c.func(v_wallhackKeyboardName_37,false,None,&[]));
c.define("m_wallhack_index","wallhackReport",c.func(v_wallhackReport_39,false,None,&[]));
c.define("m_wallhack_index","wallhackBuildSimple",c.func(v_wallhackBuildSimple_43,false,None,&[]));
c.define("m_wallhack_index","wallhackBuildFunctionArea",c.func(v_wallhackBuildFunctionArea_48,false,None,&[]));
c.define("m_wallhack_index","wallhackBuildRead",c.func(v_wallhackBuildRead_57,false,None,&[]));
c.define("m_wallhack_index","wallhackBuildWrite",c.func(v_wallhackBuildWrite_61,false,None,&[]));
c.define("m_wallhack_index","wallhackDpiBytes",c.func(v_wallhackDpiBytes_64,false,None,&[]));
c.define("m_wallhack_index","wallhackBuildSetDpiStage",c.func(v_wallhackBuildSetDpiStage_66,false,None,&[]));
c.define("m_wallhack_index","wallhackIsReplyFor",c.func(v_wallhackIsReplyFor_71,false,None,&[]));
c.define("m_wallhack_index","wallhackResponseAddress",c.func(v_wallhackResponseAddress_74,false,None,&[]));
c.define("m_wallhack_index","wallhackReadByte",c.func(v_wallhackReadByte_76,false,None,&[]));
c.define("m_wallhack_index","wallhackReadDpi",c.func(v_wallhackReadDpi_78,false,None,&[]));
c.define("m_wallhack_index","wallhackDecodeVersions",c.func(v_wallhackDecodeVersions_80,false,None,&[]));
c.define("m_wallhack_index","wallhackBuildBatteryRead",c.func(v_wallhackBuildBatteryRead_86,false,None,&[]));
c.define("m_wallhack_index","wallhackDecodeBattery",c.func(v_wallhackDecodeBattery_87,false,None,&[]));
c.define("m_wallhack_index","wallhackValidateCurve",c.func(v_wallhackValidateCurve_91,false,None,&[]));
c.define("m_wallhack_index","wallhackBuildCurveRead",c.func(v_wallhackBuildCurveRead_99,false,None,&[]));
c.define("m_wallhack_index","wallhackBuildCustomCurveWrite",c.func(v_wallhackBuildCustomCurveWrite_101,false,None,&[]));
c.define("m_wallhack_index","wallhackDecodePresetCurve",c.func(v_wallhackDecodePresetCurve_110,false,None,&[]));
c.define("m_wallhack_index","wallhackDecodeCustomCurve",c.func(v_wallhackDecodeCustomCurve_115,false,None,&[]));
c.define("m_wallhack_index","wallhackCurveStatusText",c.func(v_wallhackCurveStatusText_122,false,None,&[]));
c.define("m_wallhack_index","wallhackCurveModeFromIndex",c.func(v_wallhackCurveModeFromIndex_126,false,None,&[]));
c.define("m_wallhack_index","wallhackLookupKey",c.func(v_wallhackLookupKey_129,false,None,&[]));
c.define("m_wallhack_index","wallhackEncodeBinding",c.func(v_wallhackEncodeBinding_136,false,None,&[]));
c.define("m_wallhack_index","wallhackDecodeTriplet",c.func(v_wallhackDecodeTriplet_141,false,None,&[]));
c.define("m_wallhack_index","wallhackTripletsEqual",c.func(v_wallhackTripletsEqual_153,false,None,&[]));
c.define("m_wallhack_index","wallhackBindingLabel",c.func(v_wallhackBindingLabel_156,false,None,&[]));
c.define("m_wallhack_index","wallhackBindingFromLabel",c.func(v_wallhackBindingFromLabel_162,false,None,&[]));
c.define("m_wallhack_index","wallhackBuildGetKeys",c.func(v_wallhackBuildGetKeys_173,false,None,&[]));
c.define("m_wallhack_index","wallhackBuildGetDefaultKeys",c.func(v_wallhackBuildGetDefaultKeys_176,false,None,&[]));
c.define("m_wallhack_index","wallhackBuildSetKeys",c.func(v_wallhackBuildSetKeys_179,false,None,&[]));
c.define("m_wallhack_index","wallhackDecodeKeysReply",c.func(v_wallhackDecodeKeysReply_189,false,None,&[]));
c.define("m_wallhack_index","wallhackModifierBit",c.func(v_wallhackModifierBit_196,false,None,&[]));
c.define("m_wallhack_index","wallhackBitToModifier",c.func(v_wallhackBitToModifier_198,false,None,&[]));
c.define("m_wallhack_index","wallhackEncodeMacro",c.func(v_wallhackEncodeMacro_200,false,None,&[]));
c.define("m_wallhack_index","wallhackDecodeMacro",c.func(v_wallhackDecodeMacro_212,false,None,&[]));
c.define("m_wallhack_index","wallhackBuildGetMacro",c.func(v_wallhackBuildGetMacro_225,false,None,&[]));
c.define("m_wallhack_index","wallhackBuildSetMacro",c.func(v_wallhackBuildSetMacro_228,false,None,&[]));
c.define("m_wallhack_index","wallhackMacroReplyBytes",c.func(v_wallhackMacroReplyBytes_232,false,None,&[]));
c.define("m_wallhack_index","wallhackMacroIndexAddress",c.func(v_wallhackMacroIndexAddress_234,false,None,&[]));
c.define("m_wallhack_index","wallhackMacroWriteBlocks",c.func(v_wallhackMacroWriteBlocks_236,false,None,&[]));
c.define("m_wallhack_index","WALLHACK_VENDOR_ID",D(14457.0));
c.define("m_wallhack_index","WALLHACK_KEYBOARD_ALT_VENDOR_ID",D(7338.0));
c.define("m_wallhack_index","WALLHACK_MOUSE_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[D(4368.0)])])?);
c.define("m_wallhack_index","WALLHACK_KEYBOARD_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[D(2054.0)])])?);
c.define("m_wallhack_index","WALLHACK_MOUSE_USAGE_PAGE",D(65308.0));
c.define("m_wallhack_index","WALLHACK_MOUSE_USAGE",D(146.0));
c.define("m_wallhack_index","WALLHACK_KEYBOARD_USAGE_PAGE",D(65440.0));
c.define("m_wallhack_index","WALLHACK_KEYBOARD_USAGE",D(1.0));
c.define("m_wallhack_index","WALLHACK_REPORT_ID",D(4.0));
c.define("m_wallhack_index","WALLHACK_REPORT_LENGTH",D(63.0));
c.define("m_wallhack_index","WALLHACK_COMMAND",c.literal("{\"checkConn\":160,\"fastBegin\":161,\"fastEnd\":162,\"getBasicInfo\":163,\"readFunctionArea\":164,\"writeFunctionArea\":165,\"getDefaultKeys\":166,\"getKeys\":167,\"setKeys\":168,\"getLighting\":169,\"setLighting\":170,\"factoryReset\":171,\"getMacro\":172,\"setMacro\":173,\"pair\":174,\"clearPairing\":175,\"testColor\":176,\"readMouseChipId\":184,\"readDongleChipId\":185,\"battery\":186,\"readVersion\":188}")?);
c.define("m_wallhack_index","WALLHACK_FLASH",c.literal("{\"profileIndex\":0,\"ledMode\":1,\"ledLight\":2,\"reportEsb\":10,\"reportUsb\":11,\"dpiRank\":12,\"dpi8Block\":77,\"reportUser\":104,\"sleepTime\":105,\"deepSleepTime\":107,\"keyDebounceTime\":109,\"silentHeight\":110,\"angleSnapEnable\":111,\"rippleControlEnable\":112,\"motionSyncEnable\":113,\"turnOffAutomaticSleep\":114,\"angleTuneValue\":115,\"gameMode\":116,\"dynamicDpiEnable\":117,\"dynamicDpiMode\":118,\"dynamicDpiCoordinateReportEnable\":119}")?);
c.define("m_wallhack_index","WALLHACK_POLLING_BY_RANK",c.obj(&[(S("0"),D(125.0)),
(S("1"),D(250.0)),
(S("2"),D(500.0)),
(S("3"),D(1000.0)),
(S("4"),D(1500.0)),
(S("5"),D(2000.0)),
(S("6"),D(2500.0)),
(S("7"),D(3000.0)),
(S("8"),D(3500.0)),
(S("9"),D(4000.0)),
(S("10"),D(4500.0)),
(S("11"),D(5000.0)),
(S("12"),D(5500.0)),
(S("13"),D(6000.0)),
(S("14"),D(6500.0)),
(S("15"),D(7000.0)),
(S("16"),D(7500.0)),
(S("17"),D(8000.0))]));
c.define("m_wallhack_index","WALLHACK_DPI_MIN",D(100.0));
c.define("m_wallhack_index","WALLHACK_DPI_MAX",D(30000.0));
c.define("m_wallhack_index","WALLHACK_REPORT_USER_BASE",D(104.0));
c.define("m_wallhack_index","WALLHACK_REPORT_USER_LENGTH",D(16.0));
c.define("m_wallhack_index","WALLHACK_POLLING_RATES",c.method(c.global("Object"),S("values"),&[c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_POLLING_BY_RANK")?])?);
c.define("m_wallhack_index","WALLHACK_LOD_MM_BY_CODE",c.obj(&[(S("0"),D(0.7)),
(S("1"),D(1.0)),
(S("2"),D(2.0))]));
c.define("m_wallhack_index","WALLHACK_SENSOR_ANGLE_CENTER",D(30.0));
c.define("m_wallhack_index","WALLHACK_SENSOR_ANGLE_MIN",D(-c.num(D(30.0))));
c.define("m_wallhack_index","WALLHACK_SENSOR_ANGLE_MAX",D(30.0));
c.define("m_wallhack_index","WALLHACK_MIN_FIRMWARE",c.literal("{\"customSleepTimer\":{\"mouse\":51,\"dongle\":36,\"nxp5516\":48},\"sensorScanning\":{\"mouse\":52,\"dongle\":36,\"nxp5516\":48},\"buttonMapping\":{\"mouse\":53,\"dongle\":37,\"nxp5516\":52},\"sensorRotation\":{\"mouse\":53,\"dongle\":37,\"nxp5516\":52},\"keyboardBindings\":{\"mouse\":57,\"dongle\":40,\"nxp5516\":53},\"macros\":{\"mouse\":57,\"dongle\":40,\"nxp5516\":53},\"dynamicSensitivity\":{\"mouse\":57,\"dongle\":40,\"nxp5516\":53}}")?);
c.define("m_wallhack_index","WALLHACK_DEBOUNCE_ADDRESS",D(109.0));
c.define("m_wallhack_index","WALLHACK_DEBOUNCE_MIN_MS",D(0.0));
c.define("m_wallhack_index","WALLHACK_DEBOUNCE_MAX_MS",D(20.0));
c.define("m_wallhack_index","WALLHACK_CURVE_POINT_COUNT",D(5.0));
c.define("m_wallhack_index","WALLHACK_CURVE_SPEED_MAX",D(280.0));
c.define("m_wallhack_index","WALLHACK_CURVE_GAIN_MIN",D(0.1));
c.define("m_wallhack_index","WALLHACK_CURVE_GAIN_MAX",D(6.0));
c.define("m_wallhack_index","WALLHACK_CURVE_GAIN_STEP",D(0.01));
c.define("m_wallhack_index","WALLHACK_CURVE_ADDRESS",c.obj(&[(S("classic"),D(640.0)),
(S("natural"),D(650.0)),
(S("jump"),D(660.0)),
(S("custom"),D(670.0))]));
c.define("m_wallhack_index","WALLHACK_CURVE_MODE_INDEX",c.obj(&[(S("classic"),D(0.0)),
(S("natural"),D(1.0)),
(S("jump"),D(2.0)),
(S("custom"),D(3.0))]));
c.define("m_wallhack_index","WALLHACK_CURVE_PRESETS",c.literal("{\"classic\":[{\"speed\":0,\"gain\":1},{\"speed\":20,\"gain\":1.1},{\"speed\":40,\"gain\":1.2},{\"speed\":70,\"gain\":1.35},{\"speed\":100,\"gain\":1.5}],\"natural\":[{\"speed\":0,\"gain\":1},{\"speed\":11,\"gain\":1.45},{\"speed\":20,\"gain\":1.5},{\"speed\":35,\"gain\":1.5},{\"speed\":100,\"gain\":1.5}],\"jump\":[{\"speed\":0,\"gain\":1},{\"speed\":9,\"gain\":1},{\"speed\":21,\"gain\":1.5},{\"speed\":24,\"gain\":1.5},{\"speed\":100,\"gain\":1.5}],\"custom\":[{\"speed\":0,\"gain\":1},{\"speed\":70,\"gain\":1},{\"speed\":140,\"gain\":1},{\"speed\":210,\"gain\":1},{\"speed\":280,\"gain\":1}]}")?);
c.define("m_wallhack_index","WALLHACK_KEY_SLOTS",D(8.0));
c.define("m_wallhack_index","WALLHACK_TRIPLET_SIZE",D(3.0));
c.define("m_wallhack_index","WALLHACK_BUTTON_ORDER",c.list(&[S("left"),S("right"),S("middle"),S("back"),S("forward")]));
c.define("m_wallhack_index","WALLHACK_BUTTON_BITS",c.obj(&[(S("left"),D(1.0)),
(S("right"),D(2.0)),
(S("middle"),D(4.0)),
(S("back"),D(8.0)),
(S("forward"),D(16.0))]));
c.define("m_wallhack_index","WALLHACK_DPI_OPS",c.obj(&[(S("increment"),D(1.0)),
(S("decrement"),D(2.0)),
(S("loop"),D(3.0))]));
c.define("m_wallhack_index","WALLHACK_SYSTEM_ACTIONS",c.obj(&[(S("power"),D(1.0)),
(S("sleep"),D(2.0)),
(S("wake"),D(4.0))]));
c.define("m_wallhack_index","WALLHACK_MEDIA_ACTIONS",c.obj(&[(S("nextTrack"),D(181.0)),
(S("previousTrack"),D(182.0)),
(S("stop"),D(183.0)),
(S("playPause"),D(205.0)),
(S("mute"),D(226.0)),
(S("volumeUp"),D(233.0)),
(S("volumeDown"),D(234.0))]));
c.define("m_wallhack_index","WALLHACK_MACRO_STOP_MODES",c.obj(&[(S("once"),D(0.0)),
(S("finishCycleOnRelease"),D(1.0)),
(S("toggle"),D(2.0)),
(S("stopOnRelease"),D(3.0))]));
c.define("m_wallhack_index","WALLHACK_MOUSE_BUTTON_BY_INDEX",c.list(&[S("left"),S("middle"),S("right"),S("back"),S("forward")]));
c.define("m_wallhack_index","WALLHACK_BUTTON_OPTIONS",c.literal("[\"Left Click\",\"Right Click\",\"Middle Click\",\"Back\",\"Forward\",\"DPI +\",\"DPI -\",\"DPI Cycle\",\"Power\",\"Sleep\",\"Wake\",\"Next Track\",\"Previous Track\",\"Stop\",\"Play / Pause\",\"Mute\",\"Volume +\",\"Volume -\",\"Macro 1\",\"Macro 2\",\"Macro 3\",\"Macro 4\",\"Rapid Fire 100ms x5\",\"Disabled\"]")?);
c.define("m_wallhack_index","WALLHACK_MACRO_MODE_LABELS",c.obj(&[(S("once"),S("Once")),
(S("finishCycleOnRelease"),S("Finish Cycle on Release")),
(S("toggle"),S("Toggle")),
(S("stopOnRelease"),S("Stop on Release"))]));
c.define("m_wallhack_index","WALLHACK_MACRO_SLOTS",D(4.0));
c.define("m_wallhack_index","WALLHACK_MACRO_MAX_STEPS",D(30.0));
c.define("m_wallhack_index","WALLHACK_MACRO_INDEX_BASE",D(16.0));
c.define("m_wallhack_index","WALLHACK_MACRO_CONTENT_BASE",D(32.0));
c.define("m_wallhack_index","WALLHACK_MACRO_SLOT_BYTES",D(128.0));
c.define("m_wallhack_index","WALLHACK_MACRO_WRITE_BLOCK",D(24.0));
c.define("m_wallhack_index","WALLHACK_MACRO_CODE",c.obj(&[(S("msButton"),D(1.0)),
(S("wheel"),D(3.0)),
(S("x"),D(4.0)),
(S("y"),D(5.0)),
(S("kbModifier"),D(9.0)),
(S("kbOrdinary"),D(10.0))]));
c.define("m_wallhack_index","WALLHACK_MODIFIER_BASE",D(224.0));
Ok(U)
}
// wallhackPollingRankToHz @ 104
fn v_wallhackPollingRankToHz_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rank_2=Cell::new(U);
store(&v_rank_2,arg(args,0));
{

return Ok({let left=c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_POLLING_BY_RANK")?,v_rank_2.get())?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// wallhackPollingHzToRank @ 107
fn v_wallhackPollingHzToRank_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_4=Cell::new(U);
store(&v_hz_4,arg(args,0));
{

{'v_loop_5: for elem in c.items(c.method(c.global("Object"),S("entries"),&[c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_POLLING_BY_RANK")?])?)?{c.step()?;let v_rank_6=Cell::new(U);
let v_value_7=Cell::new(U);let v_v_8=elem;store(&v_rank_6,c.get(v_v_8,D(0.0))?);store(&v_value_7,c.get(v_v_8,D(1.0))?);'v_loop_5_next: {{

if c.truth(B(c.eq(v_value_7.get(),v_hz_4.get()))){return Ok(c.call(c.global("Number"),U,&[v_rank_6.get()])?);}
}}}}
return Ok(Null);
}
Ok(U)
}
// wallhackPollingHzToNearestRank @ 115
fn v_wallhackPollingHzToNearestRank_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_10=Cell::new(U);
store(&v_hz_10,arg(args,0));
{
let v_best_11=Cell::new(U);
let v_bestDelta_12=Cell::new(U);
store(&v_best_11,D(0.0));
store(&v_bestDelta_12,D(f64::INFINITY));
{'v_loop_13: for elem in c.items(c.method(c.global("Object"),S("entries"),&[c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_POLLING_BY_RANK")?])?)?{c.step()?;let v_rank_14=Cell::new(U);
let v_value_15=Cell::new(U);let v_v_16=elem;store(&v_rank_14,c.get(v_v_16,D(0.0))?);store(&v_value_15,c.get(v_v_16,D(1.0))?);'v_loop_13_next: {{
let v_delta_17=Cell::new(U);
if c.truth(B(c.eq(v_value_15.get(),v_hz_10.get()))){return Ok(c.call(c.global("Number"),U,&[v_rank_14.get()])?);}
store(&v_delta_17,c.method(c.global("Math"),S("abs"),&[D(c.num(v_hz_10.get())-c.num(v_value_15.get()))])?);
if c.truth(B(c.cmp(v_delta_17.get(),v_bestDelta_12.get())<0.0)){{

let _={store(&v_bestDelta_12,v_delta_17.get())};
let _={store(&v_best_11,c.call(c.global("Number"),U,&[v_rank_14.get()])?)};
}}
}}}}
return Ok(v_best_11.get());
}
Ok(U)
}
// wallhackBuildPollRateWrite @ 130
fn v_wallhackBuildPollRateWrite_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_19=Cell::new(U);
store(&v_hz_19,arg(args,0));
{
let v_rank_20=Cell::new(U);
store(&v_rank_20,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackPollingHzToRank")?,U,&[v_hz_19.get()])?);
if c.truth(B(c.eq(v_rank_20.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported poll rate: "),v_hz_19.get(),S(" Hz. Supported values: "),c.method(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_POLLING_RATES")?,S("join"),&[S(", ")])?,S("")])])?);}
return Ok(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildWrite")?,U,&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("reportUser"))?,c.list(&[v_rank_20.get()])])?);
}
Ok(U)
}
// wallhackLodFromCode @ 140
fn v_wallhackLodFromCode_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_22=Cell::new(U);
store(&v_code_22,arg(args,0));
{

'v_switch_23:{let disc=v_code_22.get();let start=if c.eq(disc,D(0.0)){0}else if c.eq(disc,D(1.0)){1}else if c.eq(disc,D(2.0)){2}else {3};if start<=0 {return Ok(S("Low"));}
if start<=1 {return Ok(S("Medium"));}
if start<=2 {return Ok(S("High"));}
if start<=3 {return Ok(Null);}}
}
Ok(U)
}
// wallhackLodToCode @ 148
fn v_wallhackLodToCode_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lod_25=Cell::new(U);
store(&v_lod_25,arg(args,0));
{

return Ok({if c.truth(B(c.eq(v_lod_25.get(),S("Low")))){D(0.0)}else{{if c.truth(B(c.eq(v_lod_25.get(),S("Medium")))){D(1.0)}else{D(2.0)}}}});
}
Ok(U)
}
// wallhackRawToSensorAngle @ 159
fn v_wallhackRawToSensorAngle_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_27=Cell::new(U);
store(&v_raw_27,arg(args,0));
{
let v_degrees_28=Cell::new(U);
store(&v_degrees_28,D(c.num(v_raw_27.get())-c.num(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_SENSOR_ANGLE_CENTER")?)));
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_raw_27.get()])?));if !c.truth(left){B(c.cmp(v_degrees_28.get(),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_SENSOR_ANGLE_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_degrees_28.get(),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_SENSOR_ANGLE_MAX")?)>0.0)}else{left}}){{

return Ok(Null);
}}
return Ok(v_degrees_28.get());
}
Ok(U)
}
// wallhackSensorAngleToRaw @ 167
fn v_wallhackSensorAngleToRaw_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_30=Cell::new(U);
store(&v_degrees_30,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_degrees_30.get()])?));if !c.truth(left){B(c.cmp(v_degrees_30.get(),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_SENSOR_ANGLE_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_degrees_30.get(),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_SENSOR_ANGLE_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("WALLHACK sensor angle must be a whole number of degrees in -30..+30, got "),v_degrees_30.get(),S(".")])])?);
}}
return Ok(c.add(v_degrees_30.get(),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_SENSOR_ANGLE_CENTER")?));
}
Ok(U)
}
// wallhackScanningModeFromByte @ 173
fn v_wallhackScanningModeFromByte_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_32=Cell::new(U);
store(&v_value_32,arg(args,0));
{

if c.truth(B(c.eq(v_value_32.get(),D(0.0)))){return Ok(S("HIGH"));}
if c.truth(B(c.eq(v_value_32.get(),D(1.0)))){return Ok(S("ACCEL"));}
return Ok(Null);
}
Ok(U)
}
// wallhackScanningModeToByte @ 180
fn v_wallhackScanningModeToByte_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_34=Cell::new(U);
store(&v_mode_34,arg(args,0));
{

return Ok({if c.truth(B(c.eq(v_mode_34.get(),S("ACCEL")))){D(1.0)}else{D(0.0)}});
}
Ok(U)
}
// wallhackMouseName @ 198
fn v_wallhackMouseName_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__productId_36=Cell::new(U);
store(&v__productId_36,arg(args,0));
{

return Ok(S("WALLHACK M-001"));
}
Ok(U)
}
// wallhackKeyboardName @ 201
fn v_wallhackKeyboardName_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__productId_38=Cell::new(U);
store(&v__productId_38,arg(args,0));
{

return Ok(S("WALLHACK K-001"));
}
Ok(U)
}
// wallhackReport @ 205
fn v_wallhackReport_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_40=Cell::new(U);
store(&v_bytes_40,arg(args,0));
{
let v_frame_41=Cell::new(U);
store(&v_frame_41,c.new_(c.global("Uint8Array"),&[c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_REPORT_LENGTH")?])?);
let _=c.method(v_frame_41.get(),S("set"),&[c.method(c.list(&{let mut v_v_42=Vec::new();v_v_42.extend(c.items(v_bytes_40.get())?);v_v_42}),S("slice"),&[D(0.0),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_REPORT_LENGTH")?])?,D(0.0)])?;
return Ok(v_frame_41.get());
}
Ok(U)
}
// wallhackBuildSimple @ 214
fn v_wallhackBuildSimple_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_44=Cell::new(U);
let v_args_45=Cell::new(U);
store(&v_command_44,arg(args,0));
let v_v_46=arg(args,1);store(&v_args_45,if v_v_46.undef(){c.list(&[])}else{v_v_46});
{

return Ok(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackReport")?,U,&[c.list(&{let mut v_v_47=Vec::new();v_v_47.push(D(0.0));v_v_47.push(D(0.0));v_v_47.push(v_command_44.get());v_v_47.extend(c.items(v_args_45.get())?);v_v_47})])?);
}
Ok(U)
}
// wallhackBuildFunctionArea @ 223
fn v_wallhackBuildFunctionArea_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_write_49=Cell::new(U);
let v_address_50=Cell::new(U);
let v_n_51=Cell::new(U);
let v_payload_52=Cell::new(U);
store(&v_write_49,arg(args,0));
store(&v_address_50,arg(args,1));
store(&v_n_51,arg(args,2));
let v_v_53=arg(args,3);store(&v_payload_52,if v_v_53.undef(){c.list(&[])}else{v_v_53});
{
let v_command_54=Cell::new(U);
let v_header_55=Cell::new(U);
store(&v_command_54,{if c.truth(v_write_49.get()){c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("writeFunctionArea"))?}else{c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("readFunctionArea"))?}});
store(&v_header_55,c.list(&[D(0.0),D(0.0),v_command_54.get(),D((c.int(v_n_51.get())&c.int(D(255.0)))as f64),D((c.int(v_address_50.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_address_50.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D(0.0)]));
return Ok(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackReport")?,U,&[c.list(&{let mut v_v_56=Vec::new();v_v_56.extend(c.items(v_header_55.get())?);v_v_56.extend(c.items(v_payload_52.get())?);v_v_56})])?);
}
Ok(U)
}
// wallhackBuildRead @ 229
fn v_wallhackBuildRead_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_58=Cell::new(U);
let v_count_59=Cell::new(U);
store(&v_address_58,arg(args,0));
let v_v_60=arg(args,1);store(&v_count_59,if v_v_60.undef(){D(1.0)}else{v_v_60});
{

return Ok(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildFunctionArea")?,U,&[B(false),v_address_58.get(),v_count_59.get()])?);
}
Ok(U)
}
// wallhackBuildWrite @ 233
fn v_wallhackBuildWrite_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_62=Cell::new(U);
let v_payload_63=Cell::new(U);
store(&v_address_62,arg(args,0));
store(&v_payload_63,arg(args,1));
{

return Ok(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildFunctionArea")?,U,&[B(true),v_address_62.get(),c.get(v_payload_63.get(),S("length"))?,v_payload_63.get()])?);
}
Ok(U)
}
// wallhackDpiBytes @ 237
fn v_wallhackDpiBytes_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_65=Cell::new(U);
store(&v_dpi_65,arg(args,0));
{

return Ok(c.list(&[D((c.int(v_dpi_65.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_dpi_65.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// wallhackBuildSetDpiStage @ 245
fn v_wallhackBuildSetDpiStage_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_67=Cell::new(U);
store(&v_dpi_67,arg(args,0));
{
let v_lo_68=Cell::new(U);
let v_hi_69=Cell::new(U);
let v_v_70=c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackDpiBytes")?,U,&[v_dpi_67.get()])?;store(&v_lo_68,c.get(v_v_70,D(0.0))?);store(&v_hi_69,c.get(v_v_70,D(1.0))?);
return Ok(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildWrite")?,U,&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("dpi8Block"))?,c.list(&[D(1.0),D(0.0),v_lo_68.get(),v_hi_69.get(),D(144.0),D(1.0),D(255.0),D(255.0),D(0.0)])])?);
}
Ok(U)
}
// wallhackIsReplyFor @ 253
fn v_wallhackIsReplyFor_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_72=Cell::new(U);
let v_command_73=Cell::new(U);
store(&v_response_72,arg(args,0));
store(&v_command_73,arg(args,1));
{

return Ok({let left=B(c.cmp(c.get(v_response_72.get(),S("length"))?,D(2.0))>0.0);if c.truth(left){B(c.eq(c.get(v_response_72.get(),D(2.0))?,v_command_73.get()))}else{left}});
}
Ok(U)
}
// wallhackResponseAddress @ 257
fn v_wallhackResponseAddress_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_75=Cell::new(U);
store(&v_response_75,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_response_75.get(),S("length"))?,D(6.0))<0.0)){return Ok(Null);}
return Ok(D((c.int(D((c.int(c.get(v_response_75.get(),D(4.0))?)|c.int(D((c.int(c.get(v_response_75.get(),D(5.0))?)<<(c.int(D(8.0))&31))as f64)))as f64))&c.int(D(65535.0)))as f64));
}
Ok(U)
}
// wallhackReadByte @ 266
fn v_wallhackReadByte_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_77=Cell::new(U);
store(&v_response_77,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_response_77.get(),S("length"))?,D(8.0))<0.0)){return Ok(Null);}
return Ok(c.get(v_response_77.get(),D(7.0))?);
}
Ok(U)
}
// wallhackReadDpi @ 275
fn v_wallhackReadDpi_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_79=Cell::new(U);
store(&v_response_79,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_response_79.get(),S("length"))?,D(11.0))<0.0)){return Ok(Null);}
return Ok(D((c.int(D((c.int(c.get(v_response_79.get(),D(9.0))?)|c.int(D((c.int(c.get(v_response_79.get(),D(10.0))?)<<(c.int(D(8.0))&31))as f64)))as f64))&c.int(D(65535.0)))as f64));
}
Ok(U)
}
// callback @ 287
fn v_callback_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hi_84=Cell::new(U);
let v_lo_85=Cell::new(U);
store(&v_hi_84,arg(args,0));
store(&v_lo_85,arg(args,1));
Ok(c.concat(&[S(""),v_hi_84.get(),S("."),v_lo_85.get(),S("")]))
}
// wallhackDecodeVersions @ 284
fn v_wallhackDecodeVersions_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_81=Cell::new(U);
store(&v_response_81,arg(args,0));
{
let v_render_82=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_response_81.get(),S("length"))?,D(13.0))<0.0)){return Ok(Null);}
store(&v_render_82,c.func(v_callback_83,false,Some(this),&[]));
return Ok(c.obj(&[(S("mouse"),c.call(v_render_82.get(),U,&[c.get(v_response_81.get(),D(7.0))?,c.get(v_response_81.get(),D(8.0))?])?),
(S("dongle"),c.call(v_render_82.get(),U,&[c.get(v_response_81.get(),D(9.0))?,c.get(v_response_81.get(),D(10.0))?])?),
(S("nxp"),c.call(v_render_82.get(),U,&[c.get(v_response_81.get(),D(11.0))?,c.get(v_response_81.get(),D(12.0))?])?)]));
}
Ok(U)
}
// wallhackBuildBatteryRead @ 301
fn v_wallhackBuildBatteryRead_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildSimple")?,U,&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("battery"))?])?);
}
Ok(U)
}
// wallhackDecodeBattery @ 322
fn v_wallhackDecodeBattery_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_88=Cell::new(U);
store(&v_response_88,arg(args,0));
{
let v_raw_89=Cell::new(U);
let v_percent_90=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_response_88.get(),S("length"))?,D(9.0))<0.0)){return Ok(Null);}
store(&v_raw_89,c.get(v_response_88.get(),D(7.0))?);
store(&v_percent_90,{if c.truth({let left=B(c.cmp(v_raw_89.get(),D(0.0))>=0.0);if c.truth(left){B(c.cmp(v_raw_89.get(),D(100.0))<=0.0)}else{left}}){v_raw_89.get()}else{Null}});
return Ok(c.obj(&[(S("percent"),v_percent_90.get()),
(S("charging"),B(c.eq(c.get(v_response_88.get(),D(8.0))?,D(1.0))))]));
}
Ok(U)
}
// wallhackValidateCurve @ 377
fn v_wallhackValidateCurve_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_points_92=Cell::new(U);
store(&v_points_92,arg(args,0));
{
let v_previous_93=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_points_92.get(),S("length"))?,c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_CURVE_POINT_COUNT")?))){{

return Ok(c.concat(&[S("a curve has exactly "),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_CURVE_POINT_COUNT")?,S(" points")]));
}}
store(&v_previous_93,D(-c.num(D(1.0))));
{'v_loop_94: for elem in c.items(c.method(v_points_92.get(),S("entries"),&[])?)?{c.step()?;let v_index_95=Cell::new(U);
let v_point_96=Cell::new(U);let v_v_97=elem;store(&v_index_95,c.get(v_v_97,D(0.0))?);store(&v_point_96,c.get(v_v_97,D(1.0))?);'v_loop_94_next: {{
let v_hundredths_98=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_point_96.get(),S("speed"))?])?));if !c.truth(left){B(c.cmp(c.get(v_point_96.get(),S("speed"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_point_96.get(),S("speed"))?,c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_CURVE_SPEED_MAX")?)>0.0)}else{left}}){{

return Ok(c.concat(&[S("point "),v_index_95.get(),S(" speed must be a whole number in 0.."),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_CURVE_SPEED_MAX")?,S("")]));
}}
if c.truth(B(c.cmp(c.get(v_point_96.get(),S("speed"))?,v_previous_93.get())<=0.0)){return Ok(S("speeds must be strictly increasing"));}
let _={store(&v_previous_93,c.get(v_point_96.get(),S("speed"))?)};
store(&v_hundredths_98,c.method(c.global("Math"),S("round"),&[D(c.num(c.get(v_point_96.get(),S("gain"))?)*c.num(D(100.0)))])?);
if c.truth({let left={let left={let left=c.method(c.global("Number"),S("isNaN"),&[c.get(v_point_96.get(),S("gain"))?])?;if !c.truth(left){B(c.cmp(c.method(c.global("Math"),S("abs"),&[D(c.num(D(c.num(c.get(v_point_96.get(),S("gain"))?)*c.num(D(100.0))))-c.num(v_hundredths_98.get()))])?,D(0.000001))>0.0)}else{left}};if !c.truth(left){B(c.cmp(v_hundredths_98.get(),D(c.num(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_CURVE_GAIN_MIN")?)*c.num(D(100.0))))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_hundredths_98.get(),D(c.num(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_CURVE_GAIN_MAX")?)*c.num(D(100.0))))>0.0)}else{left}}){{

return Ok(c.concat(&[S("point "),v_index_95.get(),S(" gain must be a multiple of 0.01 in 0.10..6.00")]));
}}
}}}}
return Ok(Null);
}
Ok(U)
}
// wallhackBuildCurveRead @ 400
fn v_wallhackBuildCurveRead_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_100=Cell::new(U);
store(&v_mode_100,arg(args,0));
{

return Ok(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildRead")?,U,&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_CURVE_ADDRESS")?,v_mode_100.get())?,{if c.truth(B(c.eq(v_mode_100.get(),S("custom")))){D(20.0)}else{D(10.0)}}])?);
}
Ok(U)
}
// callback @ 409
fn v_callback_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_104=caps[0];
let v_point_106=Cell::new(U);
let v_index_107=Cell::new(U);
store(&v_point_106,arg(args,0));
store(&v_index_107,arg(args,1));
{
let v_hundredths_108=Cell::new(U);
let _={let obj=c.val(v_payload_104);let key=D(c.num(v_index_107.get())*c.num(D(4.0)));c.set(obj,key,D((c.int(c.get(v_point_106.get(),S("speed"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_payload_104);let key=c.add(D(c.num(v_index_107.get())*c.num(D(4.0))),D(1.0));c.set(obj,key,D((c.int(D((c.int(c.get(v_point_106.get(),S("speed"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
store(&v_hundredths_108,c.method(c.global("Math"),S("round"),&[D(c.num(c.get(v_point_106.get(),S("gain"))?)*c.num(D(100.0)))])?);
let _={let obj=c.val(v_payload_104);let key=c.add(D(c.num(v_index_107.get())*c.num(D(4.0))),D(2.0));c.set(obj,key,D((c.int(v_hundredths_108.get())&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_payload_104);let key=c.add(D(c.num(v_index_107.get())*c.num(D(4.0))),D(3.0));c.set(obj,key,D((c.int(D((c.int(v_hundredths_108.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// wallhackBuildCustomCurveWrite @ 404
fn v_wallhackBuildCustomCurveWrite_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_points_102=Cell::new(U);
store(&v_points_102,arg(args,0));
{
let v_error_103=Cell::new(U);
let v_payload_104=c.slot(U);
store(&v_error_103,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackValidateCurve")?,U,&[v_points_102.get()])?);
if c.truth(v_error_103.get()){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid dynamic sensitivity curve: "),v_error_103.get(),S(".")])])?);}
c.assign(v_payload_104,c.new_(c.global("Uint8Array"),&[D(20.0)])?);
let _=c.method(v_points_102.get(),S("forEach"),&[c.func(v_callback_105,false,Some(this),&[v_payload_104])])?;
return Ok(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildWrite")?,U,&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_CURVE_ADDRESS")?,S("custom"))?,c.list(&{let mut v_v_109=Vec::new();v_v_109.extend(c.items(c.val(v_payload_104))?);v_v_109})])?);
}
Ok(U)
}
// wallhackDecodePresetCurve @ 422
fn v_wallhackDecodePresetCurve_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_111=Cell::new(U);
store(&v_payload_111,arg(args,0));
{
let v_points_112=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_111.get(),S("length"))?,D(10.0))<0.0)){return Ok(Null);}
store(&v_points_112,c.list(&[]));
{let v_index_114=Cell::new(U);store(&v_index_114,D(0.0));'v_loop_113: while c.truth(B(c.cmp(v_index_114.get(),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_CURVE_POINT_COUNT")?)<0.0)){c.step()?;'v_loop_113_next: {{

let _=c.method(v_points_112.get(),S("push"),&[c.obj(&[(S("speed"),c.get(v_payload_111.get(),D(c.num(v_index_114.get())*c.num(D(2.0))))?),
(S("gain"),D(c.num(c.get(v_payload_111.get(),c.add(D(c.num(v_index_114.get())*c.num(D(2.0))),D(1.0)))?)/c.num(D(100.0))))])])?;
}}let _={let old=v_index_114.get();let new=c.add(old,D(1.0));store(&v_index_114,new);old};}}
return Ok({if c.truth(B(c.eq(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackValidateCurve")?,U,&[v_points_112.get()])?,Null))){v_points_112.get()}else{Null}});
}
Ok(U)
}
// wallhackDecodeCustomCurve @ 435
fn v_wallhackDecodeCustomCurve_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_116=Cell::new(U);
store(&v_payload_116,arg(args,0));
{
let v_points_117=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(20.0))<0.0)){return Ok(Null);}
store(&v_points_117,c.list(&[]));
{let v_index_119=Cell::new(U);store(&v_index_119,D(0.0));'v_loop_118: while c.truth(B(c.cmp(v_index_119.get(),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_CURVE_POINT_COUNT")?)<0.0)){c.step()?;'v_loop_118_next: {{
let v_speed_120=Cell::new(U);
let v_hundredths_121=Cell::new(U);
store(&v_speed_120,D((c.int(D((c.int(c.get(v_payload_116.get(),D(c.num(v_index_119.get())*c.num(D(4.0))))?)|c.int(D((c.int(c.get(v_payload_116.get(),c.add(D(c.num(v_index_119.get())*c.num(D(4.0))),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64))&c.int(D(65535.0)))as f64));
store(&v_hundredths_121,D((c.int(D((c.int(c.get(v_payload_116.get(),c.add(D(c.num(v_index_119.get())*c.num(D(4.0))),D(2.0)))?)|c.int(D((c.int(c.get(v_payload_116.get(),c.add(D(c.num(v_index_119.get())*c.num(D(4.0))),D(3.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64))&c.int(D(65535.0)))as f64));
let _=c.method(v_points_117.get(),S("push"),&[c.obj(&[(S("speed"),v_speed_120.get()),
(S("gain"),D(c.num(v_hundredths_121.get())/c.num(D(100.0))))])])?;
}}let _={let old=v_index_119.get();let new=c.add(old,D(1.0));store(&v_index_119,new);old};}}
return Ok({if c.truth(B(c.eq(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackValidateCurve")?,U,&[v_points_117.get()])?,Null))){v_points_117.get()}else{Null}});
}
Ok(U)
}
// wallhackCurveStatusText @ 447
fn v_wallhackCurveStatusText_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_123=Cell::new(U);
store(&v_response_123,arg(args,0));
{
let v_status_124=Cell::new(U);
store(&v_status_124,{if c.truth(B(c.cmp(c.get(v_response_123.get(),S("length"))?,D(6.0))>0.0)){c.get(v_response_123.get(),D(6.0))?}else{D(0.0)}});
'v_switch_125:{let disc=v_status_124.get();let start=if c.eq(disc,D(0.0)){0}else if c.eq(disc,D(1.0)){1}else if c.eq(disc,D(2.0)){2}else if c.eq(disc,D(3.0)){3}else {4};if start<=0 {return Ok(S("ok"));}
if start<=1 {return Ok(S("address or length rejected by the mouse"));}
if start<=2 {return Ok(S("the mouse rejected the curve as invalid (speed ≤ 280, gain 0.10–6.00, speeds strictly increasing)"));}
if start<=3 {return Ok(S("that curve table is read-only"));}
if start<=4 {return Ok(c.concat(&[S("unknown status 0x"),c.method(c.method(v_status_124.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));}}
}
Ok(U)
}
// wallhackCurveModeFromIndex @ 457
fn v_wallhackCurveModeFromIndex_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_127=Cell::new(U);
store(&v_index_127,arg(args,0));
{

'v_switch_128:{let disc=v_index_127.get();let start=if c.eq(disc,D(0.0)){0}else if c.eq(disc,D(1.0)){1}else if c.eq(disc,D(2.0)){2}else if c.eq(disc,D(3.0)){3}else {4};if start<=0 {return Ok(S("classic"));}
if start<=1 {return Ok(S("natural"));}
if start<=2 {return Ok(S("jump"));}
if start<=3 {return Ok(S("custom"));}
if start<=4 {return Ok(Null);}}
}
Ok(U)
}
// wallhackLookupKey @ 500
fn v_wallhackLookupKey_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_table_130=Cell::new(U);
let v_code_131=Cell::new(U);
store(&v_table_130,arg(args,0));
store(&v_code_131,arg(args,1));
{

{'v_loop_132: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_table_130.get()])?)?{c.step()?;let v_name_133=Cell::new(U);
let v_value_134=Cell::new(U);let v_v_135=elem;store(&v_name_133,c.get(v_v_135,D(0.0))?);store(&v_value_134,c.get(v_v_135,D(1.0))?);'v_loop_132_next: {{

if c.truth(B(c.eq(v_value_134.get(),v_code_131.get()))){return Ok(v_name_133.get());}
}}}}
return Ok(Null);
}
Ok(U)
}
// wallhackEncodeBinding @ 508
fn v_wallhackEncodeBinding_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_binding_137=Cell::new(U);
store(&v_binding_137,arg(args,0));
{

'v_switch_138:{let disc=c.get(v_binding_137.get(),S("kind"))?;let start=if c.eq(disc,S("disabled")){0}else if c.eq(disc,S("mouseButton")){1}else if c.eq(disc,S("key")){2}else if c.eq(disc,S("dpi")){3}else if c.eq(disc,S("system")){4}else if c.eq(disc,S("media")){5}else if c.eq(disc,S("rapidFire")){6}else if c.eq(disc,S("macro")){7}else if c.eq(disc,S("unknown")){8}else {9};if start<=0 {return Ok(c.obj(&[(S("keyType"),D(0.0)),
(S("codeL"),D(0.0)),
(S("codeH"),D(0.0))]));}
if start<=1 {{
let v_bits_139=Cell::new(U);
store(&v_bits_139,c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_BUTTON_BITS")?,c.get(v_binding_137.get(),S("button"))?)?);
if c.truth(B(c.eq(v_bits_139.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown WALLHACK mouse button \""),c.get(v_binding_137.get(),S("button"))?,S("\".")])])?);}
return Ok(c.obj(&[(S("keyType"),D(16.0)),
(S("codeL"),v_bits_139.get()),
(S("codeH"),D(0.0))]));
}}
if start<=2 {return Ok(c.obj(&[(S("keyType"),D(32.0)),
(S("codeL"),c.get(v_binding_137.get(),S("modifiers"))?),
(S("codeH"),c.get(v_binding_137.get(),S("hidUsage"))?)]));}
if start<=3 {return Ok(c.obj(&[(S("keyType"),D(19.0)),
(S("codeL"),c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_DPI_OPS")?,c.get(v_binding_137.get(),S("op"))?)?),
(S("codeH"),D(0.0))]));}
if start<=4 {return Ok(c.obj(&[(S("keyType"),D(64.0)),
(S("codeL"),c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_SYSTEM_ACTIONS")?,c.get(v_binding_137.get(),S("action"))?)?),
(S("codeH"),D(0.0))]));}
if start<=5 {return Ok(c.obj(&[(S("keyType"),D(48.0)),
(S("codeL"),c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MEDIA_ACTIONS")?,c.get(v_binding_137.get(),S("action"))?)?),
(S("codeH"),D(0.0))]));}
if start<=6 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_binding_137.get(),S("intervalMs"))?])?));if !c.truth(left){B(c.cmp(c.get(v_binding_137.get(),S("intervalMs"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_binding_137.get(),S("intervalMs"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Rapid-fire interval must be a whole ms from 0 to 255.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_binding_137.get(),S("clickCount"))?])?));if !c.truth(left){B(c.cmp(c.get(v_binding_137.get(),S("clickCount"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_binding_137.get(),S("clickCount"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Rapid-fire click count must be from 1 to 255.")])?);
}}
return Ok(c.obj(&[(S("keyType"),D(20.0)),
(S("codeL"),c.get(v_binding_137.get(),S("intervalMs"))?),
(S("codeH"),c.get(v_binding_137.get(),S("clickCount"))?)]));
}}
if start<=7 {return Ok(c.obj(&[(S("keyType"),D(112.0)),
(S("codeL"),c.get(v_binding_137.get(),S("macroNumber"))?),
(S("codeH"),c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_STOP_MODES")?,c.get(c.get(v_binding_137.get(),S("stop"))?,S("mode"))?)?)]));}
if start<=8 {return Ok({let v_obj_140=c.obj(&[]);c.copy(v_obj_140,c.get(v_binding_137.get(),S("triplet"))?)?;v_obj_140});}}
}
Ok(U)
}
// wallhackDecodeTriplet @ 535
fn v_wallhackDecodeTriplet_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_triplet_142=Cell::new(U);
store(&v_triplet_142,arg(args,0));
{
let v_unknown_143=Cell::new(U);
store(&v_unknown_143,c.obj(&[(S("kind"),S("unknown")),
(S("triplet"),{let v_obj_144=c.obj(&[]);c.copy(v_obj_144,v_triplet_142.get())?;v_obj_144})]));
if c.truth({let left={let left=B(c.eq(c.get(v_triplet_142.get(),S("keyType"))?,D(0.0)));if c.truth(left){B(c.eq(c.get(v_triplet_142.get(),S("codeL"))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_triplet_142.get(),S("codeH"))?,D(0.0)))}else{left}}){return Ok(c.obj(&[(S("kind"),S("disabled"))]));}
'v_switch_145:{let disc=c.get(v_triplet_142.get(),S("keyType"))?;let start=if c.eq(disc,D(16.0)){0}else if c.eq(disc,D(1.0)){1}else if c.eq(disc,D(32.0)){2}else if c.eq(disc,D(7.0)){3}else if c.eq(disc,D(19.0)){4}else if c.eq(disc,D(4.0)){5}else if c.eq(disc,D(64.0)){6}else if c.eq(disc,D(48.0)){7}else if c.eq(disc,D(20.0)){8}else if c.eq(disc,D(112.0)){9}else if c.eq(disc,D(11.0)){10}else {11};if start<=0 {{
let v_name_146=Cell::new(U);
store(&v_name_146,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackLookupKey")?,U,&[c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_BUTTON_BITS")?,c.get(v_triplet_142.get(),S("codeL"))?])?);
return Ok({if c.truth(v_name_146.get()){c.obj(&[(S("kind"),S("mouseButton")),
(S("button"),v_name_146.get())])}else{v_unknown_143.get()}});
}}
if start<=1 {{
let v_name_147=Cell::new(U);
store(&v_name_147,c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MOUSE_BUTTON_BY_INDEX")?,D(c.num(c.get(v_triplet_142.get(),S("codeL"))?)-c.num(D(1.0))))?);
return Ok({if c.truth(v_name_147.get()){c.obj(&[(S("kind"),S("mouseButton")),
(S("button"),v_name_147.get())])}else{v_unknown_143.get()}});
}}
if start<=2 {}
if start<=3 {return Ok(c.obj(&[(S("kind"),S("key")),
(S("modifiers"),c.get(v_triplet_142.get(),S("codeL"))?),
(S("hidUsage"),c.get(v_triplet_142.get(),S("codeH"))?)]));}
if start<=4 {}
if start<=5 {{
let v_op_148=Cell::new(U);
store(&v_op_148,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackLookupKey")?,U,&[c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_DPI_OPS")?,c.get(v_triplet_142.get(),S("codeL"))?])?);
return Ok({if c.truth(v_op_148.get()){c.obj(&[(S("kind"),S("dpi")),
(S("op"),v_op_148.get())])}else{v_unknown_143.get()}});
}}
if start<=6 {{
let v_action_149=Cell::new(U);
store(&v_action_149,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackLookupKey")?,U,&[c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_SYSTEM_ACTIONS")?,c.get(v_triplet_142.get(),S("codeL"))?])?);
return Ok({if c.truth(v_action_149.get()){c.obj(&[(S("kind"),S("system")),
(S("action"),v_action_149.get())])}else{v_unknown_143.get()}});
}}
if start<=7 {{
let v_action_150=Cell::new(U);
store(&v_action_150,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackLookupKey")?,U,&[c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MEDIA_ACTIONS")?,c.get(v_triplet_142.get(),S("codeL"))?])?);
return Ok({if c.truth(v_action_150.get()){c.obj(&[(S("kind"),S("media")),
(S("action"),v_action_150.get())])}else{v_unknown_143.get()}});
}}
if start<=8 {return Ok({if c.truth(B(c.cmp(c.get(v_triplet_142.get(),S("codeH"))?,D(0.0))>0.0)){c.obj(&[(S("kind"),S("rapidFire")),
(S("intervalMs"),c.get(v_triplet_142.get(),S("codeL"))?),
(S("clickCount"),c.get(v_triplet_142.get(),S("codeH"))?)])}else{v_unknown_143.get()}});}
if start<=9 {{
let v_mode_151=Cell::new(U);
store(&v_mode_151,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackLookupKey")?,U,&[c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_STOP_MODES")?,c.get(v_triplet_142.get(),S("codeH"))?])?);
return Ok({if c.truth(v_mode_151.get()){c.obj(&[(S("kind"),S("macro")),
(S("macroNumber"),c.get(v_triplet_142.get(),S("codeL"))?),
(S("stop"),c.obj(&[(S("mode"),v_mode_151.get())]))])}else{v_unknown_143.get()}});
}}
if start<=10 {{
let v_stop_152=Cell::new(U);
store(&v_stop_152,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackLookupKey")?,U,&[c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_STOP_MODES")?,c.get(v_triplet_142.get(),S("codeH"))?])?);
return Ok({if c.truth(v_stop_152.get()){c.obj(&[(S("kind"),S("macro")),
(S("macroNumber"),c.get(v_triplet_142.get(),S("codeL"))?),
(S("stop"),c.obj(&[(S("mode"),v_stop_152.get())]))])}else{v_unknown_143.get()}});
}}
if start<=11 {return Ok(v_unknown_143.get());}}
}
Ok(U)
}
// wallhackTripletsEqual @ 592
fn v_wallhackTripletsEqual_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_154=Cell::new(U);
let v_b_155=Cell::new(U);
store(&v_a_154,arg(args,0));
store(&v_b_155,arg(args,1));
{

return Ok({let left={let left=B(c.eq(c.get(v_a_154.get(),S("keyType"))?,c.get(v_b_155.get(),S("keyType"))?));if c.truth(left){B(c.eq(c.get(v_a_154.get(),S("codeL"))?,c.get(v_b_155.get(),S("codeL"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_a_154.get(),S("codeH"))?,c.get(v_b_155.get(),S("codeH"))?))}else{left}});
}
Ok(U)
}
// wallhackBindingLabel @ 633
fn v_wallhackBindingLabel_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_binding_157=Cell::new(U);
store(&v_binding_157,arg(args,0));
{

'v_switch_158:{let disc=c.get(v_binding_157.get(),S("kind"))?;let start=if c.eq(disc,S("disabled")){0}else if c.eq(disc,S("mouseButton")){1}else if c.eq(disc,S("key")){2}else if c.eq(disc,S("dpi")){3}else if c.eq(disc,S("system")){4}else if c.eq(disc,S("media")){5}else if c.eq(disc,S("rapidFire")){6}else if c.eq(disc,S("macro")){7}else if c.eq(disc,S("unknown")){8}else {9};if start<=0 {return Ok(S("Disabled"));}
if start<=1 {{

'v_switch_159:{let disc=c.get(v_binding_157.get(),S("button"))?;let start=if c.eq(disc,S("left")){0}else if c.eq(disc,S("right")){1}else if c.eq(disc,S("middle")){2}else if c.eq(disc,S("back")){3}else if c.eq(disc,S("forward")){4}else {5};if start<=0 {return Ok(S("Left Click"));}
if start<=1 {return Ok(S("Right Click"));}
if start<=2 {return Ok(S("Middle Click"));}
if start<=3 {return Ok(S("Back"));}
if start<=4 {return Ok(S("Forward"));}
if start<=5 {return Ok(c.concat(&[S("Unknown (16,"),{let left=c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_BUTTON_BITS")?,c.get(v_binding_157.get(),S("button"))?)?;if left.nil(){D(0.0)}else{left}},S(",0)")]));}}
}}
if start<=2 {return Ok({if c.truth(B(c.eq(c.get(v_binding_157.get(),S("modifiers"))?,D(0.0)))){c.concat(&[S("Key "),c.get(v_binding_157.get(),S("hidUsage"))?,S("")])}else{c.concat(&[S("Key "),c.get(v_binding_157.get(),S("hidUsage"))?,S(" +"),c.get(v_binding_157.get(),S("modifiers"))?,S("")])}});}
if start<=3 {return Ok({if c.truth(B(c.eq(c.get(v_binding_157.get(),S("op"))?,S("increment")))){S("DPI +")}else{{if c.truth(B(c.eq(c.get(v_binding_157.get(),S("op"))?,S("decrement")))){S("DPI -")}else{S("DPI Cycle")}}}});}
if start<=4 {return Ok({if c.truth(B(c.eq(c.get(v_binding_157.get(),S("action"))?,S("power")))){S("Power")}else{{if c.truth(B(c.eq(c.get(v_binding_157.get(),S("action"))?,S("sleep")))){S("Sleep")}else{S("Wake")}}}});}
if start<=5 {{

'v_switch_160:{let disc=c.get(v_binding_157.get(),S("action"))?;let start=if c.eq(disc,S("nextTrack")){0}else if c.eq(disc,S("previousTrack")){1}else if c.eq(disc,S("stop")){2}else if c.eq(disc,S("playPause")){3}else if c.eq(disc,S("mute")){4}else if c.eq(disc,S("volumeUp")){5}else if c.eq(disc,S("volumeDown")){6}else {7};if start<=0 {return Ok(S("Next Track"));}
if start<=1 {return Ok(S("Previous Track"));}
if start<=2 {return Ok(S("Stop"));}
if start<=3 {return Ok(S("Play / Pause"));}
if start<=4 {return Ok(S("Mute"));}
if start<=5 {return Ok(S("Volume +"));}
if start<=6 {return Ok(S("Volume -"));}}
break 'v_switch_158;
}}
if start<=6 {return Ok(c.concat(&[S("Rapid Fire "),c.get(v_binding_157.get(),S("intervalMs"))?,S("ms x"),c.get(v_binding_157.get(),S("clickCount"))?,S("")]));}
if start<=7 {{
let v_mode_161=Cell::new(U);
store(&v_mode_161,c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_MODE_LABELS")?,c.get(c.get(v_binding_157.get(),S("stop"))?,S("mode"))?)?);
return Ok({if c.truth(B(c.eq(c.get(c.get(v_binding_157.get(),S("stop"))?,S("mode"))?,S("once")))){c.concat(&[S("Macro "),c.add(c.get(v_binding_157.get(),S("macroNumber"))?,D(1.0)),S("")])}else{c.concat(&[S("Macro "),c.add(c.get(v_binding_157.get(),S("macroNumber"))?,D(1.0)),S(" "),v_mode_161.get(),S("")])}});
}}
if start<=8 {return Ok(c.concat(&[S("Unknown ("),c.get(c.get(v_binding_157.get(),S("triplet"))?,S("keyType"))?,S(","),c.get(c.get(v_binding_157.get(),S("triplet"))?,S("codeL"))?,S(","),c.get(c.get(v_binding_157.get(),S("triplet"))?,S("codeH"))?,S(")")]));}}
}
Ok(U)
}
// callback @ 709
fn v_callback_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_modeLabel_167=caps[0];
let v_name_171=Cell::new(U);
let v_v_172=arg(args,0);store(&v_name_171,c.get(v_v_172,D(1.0))?);
Ok(B(c.eq(v_name_171.get(),c.val(v_modeLabel_167))))
}
// wallhackBindingFromLabel @ 670
fn v_wallhackBindingFromLabel_162(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_163=Cell::new(U);
store(&v_label_163,arg(args,0));
{
let v_match_164=Cell::new(U);
'v_switch_165:{let disc=v_label_163.get();let start=if c.eq(disc,S("Disabled")){0}else if c.eq(disc,S("Left Click")){1}else if c.eq(disc,S("Right Click")){2}else if c.eq(disc,S("Middle Click")){3}else if c.eq(disc,S("Back")){4}else if c.eq(disc,S("Forward")){5}else if c.eq(disc,S("DPI +")){6}else if c.eq(disc,S("DPI -")){7}else if c.eq(disc,S("DPI Cycle")){8}else if c.eq(disc,S("Power")){9}else if c.eq(disc,S("Sleep")){10}else if c.eq(disc,S("Wake")){11}else if c.eq(disc,S("Next Track")){12}else if c.eq(disc,S("Previous Track")){13}else if c.eq(disc,S("Stop")){14}else if c.eq(disc,S("Play / Pause")){15}else if c.eq(disc,S("Mute")){16}else if c.eq(disc,S("Volume +")){17}else if c.eq(disc,S("Volume -")){18}else {19};if start<=0 {return Ok(c.obj(&[(S("kind"),S("disabled"))]));}
if start<=1 {return Ok(c.obj(&[(S("kind"),S("mouseButton")),
(S("button"),S("left"))]));}
if start<=2 {return Ok(c.obj(&[(S("kind"),S("mouseButton")),
(S("button"),S("right"))]));}
if start<=3 {return Ok(c.obj(&[(S("kind"),S("mouseButton")),
(S("button"),S("middle"))]));}
if start<=4 {return Ok(c.obj(&[(S("kind"),S("mouseButton")),
(S("button"),S("back"))]));}
if start<=5 {return Ok(c.obj(&[(S("kind"),S("mouseButton")),
(S("button"),S("forward"))]));}
if start<=6 {return Ok(c.obj(&[(S("kind"),S("dpi")),
(S("op"),S("increment"))]));}
if start<=7 {return Ok(c.obj(&[(S("kind"),S("dpi")),
(S("op"),S("decrement"))]));}
if start<=8 {return Ok(c.obj(&[(S("kind"),S("dpi")),
(S("op"),S("loop"))]));}
if start<=9 {return Ok(c.obj(&[(S("kind"),S("system")),
(S("action"),S("power"))]));}
if start<=10 {return Ok(c.obj(&[(S("kind"),S("system")),
(S("action"),S("sleep"))]));}
if start<=11 {return Ok(c.obj(&[(S("kind"),S("system")),
(S("action"),S("wake"))]));}
if start<=12 {return Ok(c.obj(&[(S("kind"),S("media")),
(S("action"),S("nextTrack"))]));}
if start<=13 {return Ok(c.obj(&[(S("kind"),S("media")),
(S("action"),S("previousTrack"))]));}
if start<=14 {return Ok(c.obj(&[(S("kind"),S("media")),
(S("action"),S("stop"))]));}
if start<=15 {return Ok(c.obj(&[(S("kind"),S("media")),
(S("action"),S("playPause"))]));}
if start<=16 {return Ok(c.obj(&[(S("kind"),S("media")),
(S("action"),S("mute"))]));}
if start<=17 {return Ok(c.obj(&[(S("kind"),S("media")),
(S("action"),S("volumeUp"))]));}
if start<=18 {return Ok(c.obj(&[(S("kind"),S("media")),
(S("action"),S("volumeDown"))]));}}
store(&v_match_164,c.method(c.pattern("^Rapid Fire (\\d+)ms x(\\d+)$",""),S("exec"),&[v_label_163.get()])?);
if c.truth(v_match_164.get()){{

return Ok(c.obj(&[(S("kind"),S("rapidFire")),
(S("intervalMs"),c.call(c.global("Number"),U,&[c.get(v_match_164.get(),D(1.0))?])?),
(S("clickCount"),c.call(c.global("Number"),U,&[c.get(v_match_164.get(),D(2.0))?])?)]));
}}
let _={store(&v_match_164,c.method(c.pattern("^Macro (\\d)(?: (.+))?$",""),S("exec"),&[v_label_163.get()])?)};
if c.truth(v_match_164.get()){{
let v_macroNumber_166=Cell::new(U);
let v_modeLabel_167=c.slot(U);
let v_modeName_168=Cell::new(U);
store(&v_macroNumber_166,D(c.num(c.call(c.global("Number"),U,&[c.get(v_match_164.get(),D(1.0))?])?)-c.num(D(1.0))));
c.assign(v_modeLabel_167,c.get(v_match_164.get(),D(2.0))?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_macroNumber_166.get()])?));if !c.truth(left){B(c.cmp(v_macroNumber_166.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_macroNumber_166.get(),D(3.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button action \""),v_label_163.get(),S("\".")])])?);
}}
store(&v_modeName_168,{if c.truth(B(c.eq(c.val(v_modeLabel_167),U))){S("once")}else{{let left='v_opt_169: {c.get({let optional=c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_MODE_LABELS")?])?,S("find"),&[c.func(v_callback_170,false,Some(this),&[v_modeLabel_167])])?;if optional.nil(){break 'v_opt_169 U;}optional},D(0.0))?};if left.nil(){Null}else{left}}}});
if c.truth(B(c.eq(v_modeName_168.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button action \""),v_label_163.get(),S("\".")])])?);}
return Ok(c.obj(&[(S("kind"),S("macro")),
(S("macroNumber"),v_macroNumber_166.get()),
(S("stop"),c.obj(&[(S("mode"),v_modeName_168.get())]))]));
}}
let _={store(&v_match_164,c.method(c.pattern("^Key (\\d+)(?: \\+(\\d+))?$",""),S("exec"),&[v_label_163.get()])?)};
if c.truth(v_match_164.get()){return Ok(c.obj(&[(S("kind"),S("key")),
(S("modifiers"),c.call(c.global("Number"),U,&[{let left=c.get(v_match_164.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}}])?),
(S("hidUsage"),c.call(c.global("Number"),U,&[c.get(v_match_164.get(),D(1.0))?])?)]));}
let _={store(&v_match_164,c.method(c.pattern("^Unknown \\((\\d+),(\\d+),(\\d+)\\)$",""),S("exec"),&[v_label_163.get()])?)};
if c.truth(v_match_164.get()){{

return Ok(c.obj(&[(S("kind"),S("unknown")),
(S("triplet"),c.obj(&[(S("keyType"),c.call(c.global("Number"),U,&[c.get(v_match_164.get(),D(1.0))?])?),
(S("codeL"),c.call(c.global("Number"),U,&[c.get(v_match_164.get(),D(2.0))?])?),
(S("codeH"),c.call(c.global("Number"),U,&[c.get(v_match_164.get(),D(3.0))?])?)]))]));
}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button action \""),v_label_163.get(),S("\".")])])?);
}
Ok(U)
}
// wallhackBuildGetKeys @ 731
fn v_wallhackBuildGetKeys_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slots_174=Cell::new(U);
let v_v_175=arg(args,0);store(&v_slots_174,if v_v_175.undef(){c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_KEY_SLOTS")?}else{v_v_175});
{

return Ok(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackReport")?,U,&[c.list(&[D(0.0),D(0.0),c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("getKeys"))?,D(c.num(v_slots_174.get())*c.num(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_TRIPLET_SIZE")?)),D(0.0),D(0.0),D(0.0)])])?);
}
Ok(U)
}
// wallhackBuildGetDefaultKeys @ 735
fn v_wallhackBuildGetDefaultKeys_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slots_177=Cell::new(U);
let v_v_178=arg(args,0);store(&v_slots_177,if v_v_178.undef(){c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_KEY_SLOTS")?}else{v_v_178});
{

return Ok(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackReport")?,U,&[c.list(&[D(0.0),D(0.0),c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("getDefaultKeys"))?,D(c.num(v_slots_177.get())*c.num(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_TRIPLET_SIZE")?)),D(0.0),D(0.0),D(0.0)])])?);
}
Ok(U)
}
// callback @ 744
fn v_callback_185(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_body_183=caps[0];
let v_triplet_186=Cell::new(U);
let v_index_187=Cell::new(U);
store(&v_triplet_186,arg(args,0));
store(&v_index_187,arg(args,1));
{

let _=c.method(c.val(v_body_183),S("set"),&[c.list(&[c.get(v_triplet_186.get(),S("keyType"))?,c.get(v_triplet_186.get(),S("codeL"))?,c.get(v_triplet_186.get(),S("codeH"))?]),D(c.num(v_index_187.get())*c.num(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_TRIPLET_SIZE")?))])?;
}
Ok(U)
}
// wallhackBuildSetKeys @ 742
fn v_wallhackBuildSetKeys_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_triplets_180=Cell::new(U);
let v_start_181=Cell::new(U);
store(&v_triplets_180,arg(args,0));
let v_v_182=arg(args,1);store(&v_start_181,if v_v_182.undef(){D(0.0)}else{v_v_182});
{
let v_body_183=c.slot(U);
let v_header_184=Cell::new(U);
c.assign(v_body_183,c.new_(c.global("Uint8Array"),&[D(c.num(c.get(v_triplets_180.get(),S("length"))?)*c.num(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_TRIPLET_SIZE")?))])?);
let _=c.method(v_triplets_180.get(),S("forEach"),&[c.func(v_callback_185,false,Some(this),&[v_body_183])])?;
store(&v_header_184,c.list(&[D(0.0),D(0.0),c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("setKeys"))?,c.get(c.val(v_body_183),S("length"))?,D((c.int(v_start_181.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_start_181.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D(0.0)]));
return Ok(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackReport")?,U,&[c.list(&{let mut v_v_188=Vec::new();v_v_188.extend(c.items(v_header_184.get())?);v_v_188.extend(c.items(c.val(v_body_183))?);v_v_188})])?);
}
Ok(U)
}
// wallhackDecodeKeysReply @ 754
fn v_wallhackDecodeKeysReply_189(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_190=Cell::new(U);
store(&v_response_190,arg(args,0));
{
let v_length_191=Cell::new(U);
let v_payload_192=Cell::new(U);
let v_triplets_193=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_response_190.get(),S("length"))?,D(8.0))<0.0)){return Ok(Null);}
store(&v_length_191,c.get(v_response_190.get(),D(3.0))?);
store(&v_payload_192,c.method(v_response_190.get(),S("subarray"),&[D(7.0),c.add(D(7.0),c.method(c.global("Math"),S("min"),&[v_length_191.get(),D(c.num(c.get(v_response_190.get(),S("length"))?)-c.num(D(7.0)))])?)])?);
store(&v_triplets_193,c.list(&[]));
{let v_offset_195=Cell::new(U);store(&v_offset_195,D(0.0));'v_loop_194: while c.truth(B(c.cmp(c.add(v_offset_195.get(),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_TRIPLET_SIZE")?),c.get(v_payload_192.get(),S("length"))?)<=0.0)){c.step()?;'v_loop_194_next: {{

let _=c.method(v_triplets_193.get(),S("push"),&[c.obj(&[(S("keyType"),c.get(v_payload_192.get(),v_offset_195.get())?),
(S("codeL"),c.get(v_payload_192.get(),c.add(v_offset_195.get(),D(1.0)))?),
(S("codeH"),c.get(v_payload_192.get(),c.add(v_offset_195.get(),D(2.0)))?)])])?;
}}let _={let old=v_offset_195.get();let new=c.add(old,c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_TRIPLET_SIZE")?);store(&v_offset_195,new);new};}}
return Ok(v_triplets_193.get());
}
Ok(U)
}
// wallhackModifierBit @ 783
fn v_wallhackModifierBit_196(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hidUsage_197=Cell::new(U);
store(&v_hidUsage_197,arg(args,0));
{

return Ok({if c.truth({let left=B(c.cmp(v_hidUsage_197.get(),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MODIFIER_BASE")?)>=0.0);if c.truth(left){B(c.cmp(v_hidUsage_197.get(),c.add(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MODIFIER_BASE")?,D(7.0)))<=0.0)}else{left}}){D((c.int(D(1.0))<<(c.int(D(c.num(v_hidUsage_197.get())-c.num(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MODIFIER_BASE")?)))&31))as f64)}else{Null}});
}
Ok(U)
}
// wallhackBitToModifier @ 788
fn v_wallhackBitToModifier_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bit_199=Cell::new(U);
store(&v_bit_199,arg(args,0));
{

if c.truth({let left=B(c.eq(v_bit_199.get(),D(0.0)));if !c.truth(left){B(!c.eq(D((c.int(v_bit_199.get())&c.int(D(c.num(v_bit_199.get())-c.num(D(1.0)))))as f64),D(0.0)))}else{left}}){return Ok(Null);}
return Ok(c.add(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MODIFIER_BASE")?,c.method(c.global("Math"),S("log2"),&[v_bit_199.get()])?));
}
Ok(U)
}
// callback @ 801
fn v_callback_203(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_record_202=caps[0];
let v_step_204=Cell::new(U);
let v_index_205=Cell::new(U);
store(&v_step_204,arg(args,0));
store(&v_index_205,arg(args,1));
{
let v_base_206=Cell::new(U);
let v_event_207=Cell::new(U);
store(&v_base_206,c.add(D(4.0),D(c.num(v_index_205.get())*c.num(D(4.0)))));
let _={let obj=c.val(v_record_202);let key=v_base_206.get();c.set(obj,key,D((c.int(c.get(v_step_204.get(),S("delayMs"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_record_202);let key=c.add(v_base_206.get(),D(1.0));c.set(obj,key,D((c.int(D((c.int(c.get(v_step_204.get(),S("delayMs"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let v_v_208=v_step_204.get();store(&v_event_207,c.get(v_v_208,S("event"))?);
'v_switch_209:{let disc=c.get(v_event_207.get(),S("type"))?;let start=if c.eq(disc,S("keyDown")){0}else if c.eq(disc,S("keyUp")){1}else if c.eq(disc,S("buttonDown")){2}else if c.eq(disc,S("buttonUp")){3}else if c.eq(disc,S("wheel")){4}else if c.eq(disc,S("wheelReset")){5}else if c.eq(disc,S("move")){6}else {7};if start<=0 {}
if start<=1 {{
let v_bit_210=Cell::new(U);
store(&v_bit_210,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackModifierBit")?,U,&[c.get(v_event_207.get(),S("hidUsage"))?])?);
let _={let obj=c.val(v_record_202);let key=c.add(v_base_206.get(),D(2.0));c.set(obj,key,D((c.int({if c.truth(B(c.eq(v_bit_210.get(),Null))){c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_CODE")?,S("kbOrdinary"))?}else{c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_CODE")?,S("kbModifier"))?}})|c.int({if c.truth(B(c.eq(c.get(v_event_207.get(),S("type"))?,S("keyDown")))){D(128.0)}else{D(0.0)}}))as f64))?};
let _={let obj=c.val(v_record_202);let key=c.add(v_base_206.get(),D(3.0));c.set(obj,key,{let left=v_bit_210.get();if left.nil(){c.get(v_event_207.get(),S("hidUsage"))?}else{left}})?};
break 'v_switch_209;
}}
if start<=2 {}
if start<=3 {{
let v_bits_211=Cell::new(U);
store(&v_bits_211,c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_BUTTON_BITS")?,c.get(v_event_207.get(),S("button"))?)?);
if c.truth(B(c.eq(v_bits_211.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown WALLHACK mouse button \""),c.get(v_event_207.get(),S("button"))?,S("\".")])])?);}
let _={let obj=c.val(v_record_202);let key=c.add(v_base_206.get(),D(2.0));c.set(obj,key,D((c.int(c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_CODE")?,S("msButton"))?)|c.int({if c.truth(B(c.eq(c.get(v_event_207.get(),S("type"))?,S("buttonDown")))){D(128.0)}else{D(0.0)}}))as f64))?};
let _={let obj=c.val(v_record_202);let key=c.add(v_base_206.get(),D(3.0));c.set(obj,key,v_bits_211.get())?};
break 'v_switch_209;
}}
if start<=4 {}
if start<=5 {let _={let obj=c.val(v_record_202);let key=c.add(v_base_206.get(),D(2.0));c.set(obj,key,D((c.int(c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_CODE")?,S("wheel"))?)|c.int({if c.truth(B(c.eq(c.get(v_event_207.get(),S("type"))?,S("wheel")))){D(128.0)}else{D(0.0)}}))as f64))?};
let _={let obj=c.val(v_record_202);let key=c.add(v_base_206.get(),D(3.0));c.set(obj,key,{if c.truth(B(c.eq(c.get(v_event_207.get(),S("type"))?,S("wheelReset")))){D(255.0)}else{{if c.truth(B(c.eq(c.get(v_event_207.get(),S("direction"))?,S("up")))){D(1.0)}else{D(255.0)}}}})?};
break 'v_switch_209;}
if start<=6 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_event_207.get(),S("delta"))?])?));if !c.truth(left){B(c.eq(c.get(v_event_207.get(),S("delta"))?,D(0.0)))}else{left}};if !c.truth(left){B(c.cmp(c.method(c.global("Math"),S("abs"),&[c.get(v_event_207.get(),S("delta"))?])?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Macro movement must be a non-zero integer from -255 to 255.")])?);
}}
let _={let obj=c.val(v_record_202);let key=c.add(v_base_206.get(),D(2.0));c.set(obj,key,D((c.int(c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_CODE")?,c.get(v_event_207.get(),S("axis"))?)?)|c.int({if c.truth(B(c.cmp(c.get(v_event_207.get(),S("delta"))?,D(0.0))<0.0)){D(128.0)}else{D(0.0)}}))as f64))?};
let _={let obj=c.val(v_record_202);let key=c.add(v_base_206.get(),D(3.0));c.set(obj,key,c.method(c.global("Math"),S("abs"),&[c.get(v_event_207.get(),S("delta"))?])?)?};
break 'v_switch_209;
}}}
}
Ok(U)
}
// wallhackEncodeMacro @ 794
fn v_wallhackEncodeMacro_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_steps_201=Cell::new(U);
store(&v_steps_201,arg(args,0));
{
let v_record_202=c.slot(U);
if c.truth(B(c.cmp(c.get(v_steps_201.get(),S("length"))?,c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_MAX_STEPS")?)>0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Macro has "),c.get(v_steps_201.get(),S("length"))?,S(" steps; the slot holds "),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_MAX_STEPS")?,S(".")])])?);
}}
c.assign(v_record_202,c.new_(c.global("Uint8Array"),&[c.add(D(4.0),D(c.num(c.get(v_steps_201.get(),S("length"))?)*c.num(D(4.0))))])?);
let _={let obj=c.val(v_record_202);let key=D(0.0);c.set(obj,key,D((c.int(c.get(v_steps_201.get(),S("length"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_record_202);let key=D(1.0);c.set(obj,key,D((c.int(D((c.int(c.get(v_steps_201.get(),S("length"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _=c.method(v_steps_201.get(),S("forEach"),&[c.func(v_callback_203,false,Some(this),&[v_record_202])])?;
return Ok(c.val(v_record_202));
}
Ok(U)
}
// wallhackDecodeMacro @ 842
fn v_wallhackDecodeMacro_212(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_record_213=Cell::new(U);
store(&v_record_213,arg(args,0));
{
let v_count_214=Cell::new(U);
let v_steps_215=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_record_213.get(),S("length"))?,D(4.0))<0.0)){return Ok(Null);}
store(&v_count_214,D((c.int(D((c.int(c.get(v_record_213.get(),D(0.0))?)|c.int(D((c.int(c.get(v_record_213.get(),D(1.0))?)<<(c.int(D(8.0))&31))as f64)))as f64))&c.int(D(65535.0)))as f64));
store(&v_steps_215,c.list(&[]));
{let v_index_217=Cell::new(U);store(&v_index_217,D(0.0));'v_loop_216: while c.truth(B(c.cmp(v_index_217.get(),v_count_214.get())<0.0)){c.step()?;'v_loop_216_next: {{
let v_base_218=Cell::new(U);
let v_delayMs_219=Cell::new(U);
let v_codeType_220=Cell::new(U);
let v_make_221=Cell::new(U);
let v_code_222=Cell::new(U);
store(&v_base_218,c.add(D(4.0),D(c.num(v_index_217.get())*c.num(D(4.0)))));
if c.truth({let left=B(c.cmp(c.add(v_base_218.get(),D(4.0)),c.get(v_record_213.get(),S("length"))?)>0.0);if !c.truth(left){B(c.cmp(c.get(v_steps_215.get(),S("length"))?,c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_MAX_STEPS")?)>=0.0)}else{left}}){break 'v_loop_216;}
store(&v_delayMs_219,D((c.int(D((c.int(c.get(v_record_213.get(),v_base_218.get())?)|c.int(D((c.int(c.get(v_record_213.get(),c.add(v_base_218.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64))&c.int(D(65535.0)))as f64));
store(&v_codeType_220,D((c.int(c.get(v_record_213.get(),c.add(v_base_218.get(),D(2.0)))?)&c.int(D(127.0)))as f64));
store(&v_make_221,B(!c.eq(D((c.int(c.get(v_record_213.get(),c.add(v_base_218.get(),D(2.0)))?)&c.int(D(128.0)))as f64),D(0.0))));
store(&v_code_222,c.get(v_record_213.get(),c.add(v_base_218.get(),D(3.0)))?);
if c.truth({let left=B(c.eq(v_codeType_220.get(),c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_CODE")?,S("kbOrdinary"))?));if !c.truth(left){B(c.eq(v_codeType_220.get(),c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_CODE")?,S("kbModifier"))?))}else{left}}){{
let v_hidUsage_223=Cell::new(U);
store(&v_hidUsage_223,{if c.truth(B(c.eq(v_codeType_220.get(),c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_CODE")?,S("kbModifier"))?))){c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBitToModifier")?,U,&[v_code_222.get()])?}else{v_code_222.get()}});
if c.truth(B(c.eq(v_hidUsage_223.get(),Null))){break 'v_loop_216_next;}
let _=c.method(v_steps_215.get(),S("push"),&[c.obj(&[(S("delayMs"),v_delayMs_219.get()),
(S("event"),c.obj(&[(S("type"),{if c.truth(v_make_221.get()){S("keyDown")}else{S("keyUp")}}),
(S("hidUsage"),v_hidUsage_223.get())]))])])?;
}}else{if c.truth(B(c.eq(v_codeType_220.get(),c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_CODE")?,S("msButton"))?))){{
let v_button_224=Cell::new(U);
store(&v_button_224,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackLookupKey")?,U,&[c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_BUTTON_BITS")?,v_code_222.get()])?);
if c.truth(v_button_224.get()){let _=c.method(v_steps_215.get(),S("push"),&[c.obj(&[(S("delayMs"),v_delayMs_219.get()),
(S("event"),c.obj(&[(S("type"),{if c.truth(v_make_221.get()){S("buttonDown")}else{S("buttonUp")}}),
(S("button"),v_button_224.get())]))])])?;}
}}else{if c.truth(B(c.eq(v_codeType_220.get(),c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_CODE")?,S("wheel"))?))){{

if c.truth({let left=B(c.eq(v_code_222.get(),D(1.0)));if !c.truth(left){B(c.eq(v_code_222.get(),D(255.0)))}else{left}}){{

let _=c.method(v_steps_215.get(),S("push"),&[c.obj(&[(S("delayMs"),v_delayMs_219.get()),
(S("event"),{if c.truth(v_make_221.get()){c.obj(&[(S("type"),S("wheel")),
(S("direction"),{if c.truth(B(c.eq(v_code_222.get(),D(1.0)))){S("up")}else{S("down")}})])}else{c.obj(&[(S("type"),S("wheelReset"))])}})])])?;
}}
}}else{if c.truth({let left=B(c.eq(v_codeType_220.get(),c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_CODE")?,S("x"))?));if !c.truth(left){B(c.eq(v_codeType_220.get(),c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_CODE")?,S("y"))?))}else{left}}){{

let _=c.method(v_steps_215.get(),S("push"),&[c.obj(&[(S("delayMs"),v_delayMs_219.get()),
(S("event"),c.obj(&[(S("type"),S("move")),
(S("axis"),{if c.truth(B(c.eq(v_codeType_220.get(),c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_CODE")?,S("x"))?))){S("x")}else{S("y")}}),
(S("delta"),{if c.truth(v_make_221.get()){D(-c.num(v_code_222.get()))}else{v_code_222.get()}})]))])])?;
}}}}}
}}let _={let old=v_index_217.get();let new=c.add(old,D(1.0));store(&v_index_217,new);old};}}
return Ok(v_steps_215.get());
}
Ok(U)
}
// wallhackBuildGetMacro @ 886
fn v_wallhackBuildGetMacro_225(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_226=Cell::new(U);
let v_length_227=Cell::new(U);
store(&v_address_226,arg(args,0));
store(&v_length_227,arg(args,1));
{

return Ok(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackReport")?,U,&[c.list(&[D(0.0),D(0.0),c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("getMacro"))?,v_length_227.get(),D((c.int(v_address_226.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_address_226.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D(0.0)])])?);
}
Ok(U)
}
// wallhackBuildSetMacro @ 890
fn v_wallhackBuildSetMacro_228(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_229=Cell::new(U);
let v_bytes_230=Cell::new(U);
store(&v_address_229,arg(args,0));
store(&v_bytes_230,arg(args,1));
{

return Ok(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackReport")?,U,&[c.list(&{let mut v_v_231=Vec::new();v_v_231.push(D(0.0));v_v_231.push(D(0.0));v_v_231.push(c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("setMacro"))?);v_v_231.push(c.get(v_bytes_230.get(),S("length"))?);v_v_231.push(D((c.int(v_address_229.get())&c.int(D(255.0)))as f64));v_v_231.push(D((c.int(D((c.int(v_address_229.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_231.push(D(0.0));v_v_231.extend(c.items(v_bytes_230.get())?);v_v_231})])?);
}
Ok(U)
}
// wallhackMacroReplyBytes @ 894
fn v_wallhackMacroReplyBytes_232(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_233=Cell::new(U);
store(&v_response_233,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_response_233.get(),S("length"))?,D(8.0))<0.0)){return Ok(Null);}
return Ok(c.method(c.method(v_response_233.get(),S("subarray"),&[D(7.0),c.add(D(7.0),c.method(c.global("Math"),S("min"),&[c.get(v_response_233.get(),D(3.0))?,D(c.num(c.get(v_response_233.get(),S("length"))?)-c.num(D(7.0)))])?)])?,S("slice"),&[])?);
}
Ok(U)
}
// wallhackMacroIndexAddress @ 900
fn v_wallhackMacroIndexAddress_234(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_235=Cell::new(U);
store(&v_slot_235,arg(args,0));
{

return Ok(c.add(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_INDEX_BASE")?,D(c.num(v_slot_235.get())*c.num(D(2.0)))));
}
Ok(U)
}
// callback @ 919
fn v_callback_245(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_246=Cell::new(U);
store(&v_address_246,arg(args,0));
Ok({let left=c.method(c.global("Number"),S("isInteger"),&[v_address_246.get()])?;if c.truth(left){B(c.cmp(v_address_246.get(),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_CONTENT_BASE")?)>=0.0)}else{left}})
}
// callback @ 918
fn v_callback_247(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_248=Cell::new(U);
let v_v_249=arg(args,0);store(&v_address_248,c.get(v_v_249,D(1.0))?);
Ok(v_address_248.get())
}
// callback @ 917
fn v_callback_250(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_slot_237=caps[0];
let v_other_251=Cell::new(U);
let v_v_252=arg(args,0);store(&v_other_251,c.get(v_v_252,D(0.0))?);
Ok(B(!c.eq(v_other_251.get(),c.val(v_slot_237))))
}
// callback @ 920
fn v_callback_257(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_start_255=caps[0];
let v_length_256=caps[1];
let v_address_258=Cell::new(U);
store(&v_address_258,arg(args,0));
Ok({let left=B(c.cmp(c.val(v_start_255),c.add(v_address_258.get(),c.val(v_length_256)))<0.0);if c.truth(left){B(c.cmp(v_address_258.get(),c.add(c.val(v_start_255),c.val(v_length_256)))<0.0)}else{left}})
}
// callback @ 920
fn v_callback_254(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_occupied_241=caps[0];
let v_start_255=c.slot(U);
let v_length_256=c.slot(U);
c.assign(v_start_255,arg(args,0));
c.assign(v_length_256,arg(args,1));
Ok(c.method(c.val(v_occupied_241),S("some"),&[c.func(v_callback_257,false,Some(this),&[v_start_255,v_length_256])])?)
}
// callback @ 930
fn v_callback_263(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_264=Cell::new(U);
store(&v_value_264,arg(args,0));
Ok(D((c.int(c.add(v_value_264.get(),D(15.0)))&c.int(D(-c.num(D(16.0)))))as f64))
}
// callback @ 931
fn v_callback_265(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_266=Cell::new(U);
let v_b_267=Cell::new(U);
store(&v_a_266,arg(args,0));
store(&v_b_267,arg(args,1));
Ok(D(c.num(v_a_266.get())-c.num(v_b_267.get())))
}
// wallhackMacroWriteBlocks @ 911
fn v_wallhackMacroWriteBlocks_236(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_237=c.slot(U);
let v_record_238=Cell::new(U);
let v_index_239=Cell::new(U);
c.assign(v_slot_237,arg(args,0));
store(&v_record_238,arg(args,1));
store(&v_index_239,arg(args,2));
{
let v_blocks_240=Cell::new(U);
let v_occupied_241=c.slot(U);
let v_overlaps_242=Cell::new(U);
let v_current_243=Cell::new(U);
let v_address_244=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_slot_237)])?));if !c.truth(left){B(c.cmp(c.val(v_slot_237),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_slot_237),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_SLOTS")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Macro slot "),c.val(v_slot_237),S(" outside 0.."),D(c.num(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_SLOTS")?)-c.num(D(1.0))),S(".")])])?);
}}
store(&v_blocks_240,c.list(&[]));
c.assign(v_occupied_241,c.method(c.method(c.method(c.list(&{let mut v_v_253=Vec::new();v_v_253.extend(c.items(c.method(v_index_239.get(),S("entries"),&[])?)?);v_v_253}),S("filter"),&[c.func(v_callback_250,false,Some(this),&[v_slot_237])])?,S("map"),&[c.func(v_callback_247,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_245,false,Some(this),&[])])?);
store(&v_overlaps_242,c.func(v_callback_254,false,Some(this),&[v_occupied_241]));
store(&v_current_243,c.method(v_index_239.get(),S("get"),&[c.val(v_slot_237)])?);
store(&v_address_244,D(0.0));
if c.truth(B(c.cmp(c.get(v_record_238.get(),S("length"))?,D(0.0))>0.0)){{

if c.truth({let left={let left={let left=B(!c.eq(v_current_243.get(),U));if c.truth(left){B(c.cmp(v_current_243.get(),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_CONTENT_BASE")?)>=0.0)}else{left}};if c.truth(left){B(c.cmp(c.add(v_current_243.get(),c.get(v_record_238.get(),S("length"))?),c.add(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_CONTENT_BASE")?,D(c.num(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_SLOTS")?)*c.num(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_SLOT_BYTES")?))))<=0.0)}else{left}};if c.truth(left){B(!c.truth(c.call(v_overlaps_242.get(),U,&[v_current_243.get(),c.get(v_record_238.get(),S("length"))?])?))}else{left}}){{

let _={store(&v_address_244,v_current_243.get())};
}}else{{
let v_align_259=Cell::new(U);
let v_sorted_260=Cell::new(U);
let v_candidate_261=Cell::new(U);
let v_top_262=Cell::new(U);
store(&v_align_259,c.func(v_callback_263,false,Some(this),&[]));
store(&v_sorted_260,c.method(c.list(&{let mut v_v_268=Vec::new();v_v_268.extend(c.items(c.val(v_occupied_241))?);v_v_268}),S("sort"),&[c.func(v_callback_265,false,Some(this),&[])])?);
store(&v_candidate_261,c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_CONTENT_BASE")?);
{'v_loop_269: for elem in c.items(v_sorted_260.get())?{c.step()?;let v_other_270=Cell::new(U);store(&v_other_270,elem);'v_loop_269_next: {{

if c.truth(B(c.cmp(c.add(v_candidate_261.get(),c.get(v_record_238.get(),S("length"))?),v_other_270.get())<=0.0)){break 'v_loop_269;}
let _={store(&v_candidate_261,c.method(c.global("Math"),S("max"),&[v_candidate_261.get(),c.call(v_align_259.get(),U,&[c.add(v_other_270.get(),c.get(v_record_238.get(),S("length"))?)])?])?)};
}}}}
store(&v_top_262,c.add(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_CONTENT_BASE")?,D(c.num(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_SLOTS")?)*c.num(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_SLOT_BYTES")?))));
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_candidate_261.get()])?));if !c.truth(left){B(c.cmp(v_candidate_261.get(),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_CONTENT_BASE")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.add(v_candidate_261.get(),c.get(v_record_238.get(),S("length"))?),v_top_262.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("No non-overlapping macro storage range is available.")])?);
}}
let _={store(&v_address_244,v_candidate_261.get())};
}}
}}
let _=c.method(v_blocks_240.get(),S("push"),&[c.obj(&[(S("offset"),c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackMacroIndexAddress")?,U,&[c.val(v_slot_237)])?),
(S("bytes"),c.list(&[D((c.int(v_address_244.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_address_244.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)]))])])?;
{let v_offset_272=Cell::new(U);store(&v_offset_272,D(0.0));'v_loop_271: while c.truth(B(c.cmp(v_offset_272.get(),c.get(v_record_238.get(),S("length"))?)<0.0)){c.step()?;'v_loop_271_next: {{

let _=c.method(v_blocks_240.get(),S("push"),&[c.obj(&[(S("offset"),c.add(v_address_244.get(),v_offset_272.get())),
(S("bytes"),c.list(&{let mut v_v_273=Vec::new();v_v_273.extend(c.items(c.method(v_record_238.get(),S("subarray"),&[v_offset_272.get(),c.add(v_offset_272.get(),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_WRITE_BLOCK")?)])?)?);v_v_273}))])])?;
}}let _={let old=v_offset_272.get();let new=c.add(old,c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_WRITE_BLOCK")?);store(&v_offset_272,new);new};}}
return Ok(v_blocks_240.get());
}
Ok(U)
}
