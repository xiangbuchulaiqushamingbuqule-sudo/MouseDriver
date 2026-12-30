// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// hitscan/xvi.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_hitscan_xvi","integer",c.func(v_integer_1,false,None,&[]));
c.define("m_hitscan_xvi","checkedBytes",c.func(v_checkedBytes_6,false,None,&[]));
c.define("m_hitscan_xvi","profile",c.func(v_profile_11,false,None,&[]));
c.define("m_hitscan_xvi","rate",c.func(v_rate_13,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviFrame",c.func(v_hitscanXviFrame_15,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviNormalize",c.func(v_hitscanXviNormalize_26,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviReply",c.func(v_hitscanXviReply_29,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecode",c.func(v_hitscanXviDecode_34,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeAngleByte",c.func(v_hitscanXviDecodeAngleByte_39,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviEncodeAngle",c.func(v_hitscanXviEncodeAngle_41,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviEncodeLiftOff",c.func(v_hitscanXviEncodeLiftOff_43,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeLiftOffByte",c.func(v_hitscanXviDecodeLiftOffByte_45,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviEncodePollingRate",c.func(v_hitscanXviEncodePollingRate_48,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodePollingRateCode",c.func(v_hitscanXviDecodePollingRateCode_51,false,None,&[]));
c.define("m_hitscan_xvi","word",c.func(v_word_58,false,None,&[]));
c.define("m_hitscan_xvi","splitWord",c.func(v_splitWord_61,false,None,&[]));
c.define("m_hitscan_xvi","offsetWord",c.func(v_offsetWord_63,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviFirmwareRequest",c.func(v_hitscanXviFirmwareRequest_66,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviBatteryRequest",c.func(v_hitscanXviBatteryRequest_69,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviSignalRequest",c.func(v_hitscanXviSignalRequest_70,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDevicePidRequest",c.func(v_hitscanXviDevicePidRequest_71,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviProfileListRequest",c.func(v_hitscanXviProfileListRequest_72,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviProfileGetRequest",c.func(v_hitscanXviProfileGetRequest_73,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviProfileSetRequest",c.func(v_hitscanXviProfileSetRequest_74,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviProfileNameGetRequest",c.func(v_hitscanXviProfileNameGetRequest_76,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviProfileNameSetRequest",c.func(v_hitscanXviProfileNameSetRequest_78,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviResetProfileRequest",c.func(v_hitscanXviResetProfileRequest_83,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviPollingRateGetRequest",c.func(v_hitscanXviPollingRateGetRequest_85,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviPollingRateSetRequest",c.func(v_hitscanXviPollingRateSetRequest_87,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviSleepGetRequest",c.func(v_hitscanXviSleepGetRequest_90,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviSleepSetRequest",c.func(v_hitscanXviSleepSetRequest_92,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviLiftOffGetRequest",c.func(v_hitscanXviLiftOffGetRequest_97,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviLiftOffSetRequest",c.func(v_hitscanXviLiftOffSetRequest_99,false,None,&[]));
c.define("m_hitscan_xvi","dpiValue",c.func(v_dpiValue_102,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDpiStagesGetRequest",c.func(v_hitscanXviDpiStagesGetRequest_104,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDpiStagesSetRequest",c.func(v_hitscanXviDpiStagesSetRequest_108,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviActiveStageGetRequest",c.func(v_hitscanXviActiveStageGetRequest_115,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviActiveStageSetRequest",c.func(v_hitscanXviActiveStageSetRequest_117,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDpiMaxRequest",c.func(v_hitscanXviDpiMaxRequest_120,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDpiColorsGetRequest",c.func(v_hitscanXviDpiColorsGetRequest_121,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDpiColorsSetRequest",c.func(v_hitscanXviDpiColorsSetRequest_123,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviSplitDpiGetRequest",c.func(v_hitscanXviSplitDpiGetRequest_128,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviSplitDpiSetRequest",c.func(v_hitscanXviSplitDpiSetRequest_130,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviAngleGetRequest",c.func(v_hitscanXviAngleGetRequest_133,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviAngleSetRequest",c.func(v_hitscanXviAngleSetRequest_135,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviFlagGetRequest",c.func(v_hitscanXviFlagGetRequest_138,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviFlagSetRequest",c.func(v_hitscanXviFlagSetRequest_141,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviSpdtGetRequest",c.func(v_hitscanXviSpdtGetRequest_145,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviSpdtSetRequest",c.func(v_hitscanXviSpdtSetRequest_147,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviScrollHighPerformanceGetRequest",c.func(v_hitscanXviScrollHighPerformanceGetRequest_151,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviScrollHighPerformanceSetRequest",c.func(v_hitscanXviScrollHighPerformanceSetRequest_153,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviTimingsGetRequest",c.func(v_hitscanXviTimingsGetRequest_159,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviTimingsSetRequest",c.func(v_hitscanXviTimingsSetRequest_161,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviButtonGetRequest",c.func(v_hitscanXviButtonGetRequest_169,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviButtonSetRequest",c.func(v_hitscanXviButtonSetRequest_174,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviMacroListRequest",c.func(v_hitscanXviMacroListRequest_181,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviMacroSizeRequest",c.func(v_hitscanXviMacroSizeRequest_184,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviMacroAllocateRequest",c.func(v_hitscanXviMacroAllocateRequest_186,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviMacroDataSetRequest",c.func(v_hitscanXviMacroDataSetRequest_190,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviMacroDataRequest",c.func(v_hitscanXviMacroDataRequest_196,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviMacroNameRequest",c.func(v_hitscanXviMacroNameRequest_201,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviMacroNameSetRequest",c.func(v_hitscanXviMacroNameSetRequest_203,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviMacroDeleteRequest",c.func(v_hitscanXviMacroDeleteRequest_208,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeFirmware",c.func(v_hitscanXviDecodeFirmware_210,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeBattery",c.func(v_hitscanXviDecodeBattery_214,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeSignal",c.func(v_hitscanXviDecodeSignal_219,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeDevicePid",c.func(v_hitscanXviDecodeDevicePid_223,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeProfileCount",c.func(v_hitscanXviDecodeProfileCount_227,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeProfileId",c.func(v_hitscanXviDecodeProfileId_232,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeProfileName",c.func(v_hitscanXviDecodeProfileName_237,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodePollingRate",c.func(v_hitscanXviDecodePollingRate_242,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeSleep",c.func(v_hitscanXviDecodeSleep_247,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeLiftOff",c.func(v_hitscanXviDecodeLiftOff_251,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeDpiStages",c.func(v_hitscanXviDecodeDpiStages_256,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeActiveStage",c.func(v_hitscanXviDecodeActiveStage_265,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeDpiColors",c.func(v_hitscanXviDecodeDpiColors_270,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeSplitDpi",c.func(v_hitscanXviDecodeSplitDpi_279,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeAngle",c.func(v_hitscanXviDecodeAngle_281,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeFlag",c.func(v_hitscanXviDecodeFlag_287,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeSpdt",c.func(v_hitscanXviDecodeSpdt_293,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeScrollHighPerformance",c.func(v_hitscanXviDecodeScrollHighPerformance_298,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeTimings",c.func(v_hitscanXviDecodeTimings_303,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeButton",c.func(v_hitscanXviDecodeButton_312,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeMacroIds",c.func(v_hitscanXviDecodeMacroIds_319,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeMacroSize",c.func(v_hitscanXviDecodeMacroSize_327,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeMacroName",c.func(v_hitscanXviDecodeMacroName_331,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeMacroData",c.func(v_hitscanXviDecodeMacroData_336,false,None,&[]));
c.define("m_hitscan_xvi","hitscanXviDecodeNotification",c.func(v_hitscanXviDecodeNotification_344,false,None,&[]));
c.define("m_hitscan_xvi","HITSCAN_XVI_VENDOR_ID",D(14192.0));
c.define("m_hitscan_xvi","HITSCAN_XVI_PRODUCTS",c.new_(c.global("Map"),&[c.literal("[[310,{\"model\":\"Hyperlight X\",\"transport\":\"wired\"}],[404,{\"model\":\"Hyperlight N\",\"transport\":\"wired\"}],[768,{\"model\":null,\"transport\":\"receiver\"}]]")?])?);
c.define("m_hitscan_xvi","HITSCAN_XVI_REPORT_ID",D(0.0));
c.define("m_hitscan_xvi","HITSCAN_XVI_PACKET_LENGTH",D(64.0));
c.define("m_hitscan_xvi","HITSCAN_XVI_DEVICE_ID",D(2.0));
c.define("m_hitscan_xvi","HITSCAN_XVI_DONGLE_DEVICE_ID",D(0.0));
c.define("m_hitscan_xvi","HITSCAN_XVI_STATUS_OK",D(161.0));
c.define("m_hitscan_xvi","HITSCAN_XVI_STATUS_ASLEEP",D(2.0));
c.define("m_hitscan_xvi","HITSCAN_XVI_NOTIFICATION_REPORT_ID",D(4.0));
c.define("m_hitscan_xvi","HITSCAN_XVI_MAX_PROFILES",D(10.0));
c.define("m_hitscan_xvi","HITSCAN_XVI_MAX_DPI_STAGES",D(4.0));
c.define("m_hitscan_xvi","HITSCAN_XVI_MAX_DPI_COLORS",D(6.0));
c.define("m_hitscan_xvi","HITSCAN_XVI_DPI_MIN",D(50.0));
c.define("m_hitscan_xvi","HITSCAN_XVI_DPI_MAX",D(30000.0));
c.define("m_hitscan_xvi","HITSCAN_XVI_DPI_STEP",D(50.0));
c.define("m_hitscan_xvi","HITSCAN_XVI_MAX_MACROS",D(20.0));
c.define("m_hitscan_xvi","HITSCAN_XVI_MAX_MACRO_BYTES",D(4096.0));
c.define("m_hitscan_xvi","HITSCAN_XVI_TIMING_MAX_MS",D(50.0));
c.define("m_hitscan_xvi","HITSCAN_XVI_ANGLE_LIMIT",D(30.0));
c.define("m_hitscan_xvi","HITSCAN_XVI_POLLING_CODES",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(125.0),D(8.0)]),c.list(&[D(250.0),D(4.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(1000.0),D(1.0)]),c.list(&[D(2000.0),D(32.0)]),c.list(&[D(4000.0),D(64.0)]),c.list(&[D(8000.0),D(128.0)])])])?);
c.define("m_hitscan_xvi","HITSCAN_XVI_POLLING_RATES",c.list(&[D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_hitscan_xvi","HITSCAN_XVI_LIFT_OFF_MILLIMETRES",c.list(&[D(0.7),D(1.0),D(2.0)]));
c.define("m_hitscan_xvi","HITSCAN_XVI_SLEEP_OPTIONS",c.list(&[D(10.0),D(30.0),D(60.0),D(300.0),D(600.0)]));
c.define("m_hitscan_xvi","HITSCAN_XVI_SLEEP_NEVER",D(65535.0));
c.define("m_hitscan_xvi","HITSCAN_XVI_CLASS",c.obj(&[(S("config"),D(0.0)),
(S("sensor"),D(1.0)),
(S("color"),D(2.0)),
(S("button"),D(3.0)),
(S("macro"),D(4.0))]));
c.define("m_hitscan_xvi","HITSCAN_XVI_COMMAND",c.literal("{\"profileSet\":5,\"profileGet\":133,\"profileList\":134,\"profileNameSet\":14,\"profileNameGet\":142,\"resetProfile\":13,\"firmware\":129,\"battery\":131,\"signal\":167,\"devicePid\":139,\"pollingSet\":0,\"pollingGet\":128,\"sleepSet\":7,\"sleepGet\":135,\"liftOffSet\":8,\"liftOffGet\":136,\"dpiStagesSet\":1,\"dpiStagesGet\":129,\"dpiStageSet\":2,\"dpiStageGet\":130,\"dpiMax\":140,\"colorsSet\":1,\"colorsGet\":129,\"splitDpiSet\":13,\"splitDpiGet\":141,\"angleSet\":20,\"angleGet\":148,\"motionSyncSet\":9,\"motionSyncGet\":137,\"hyperModeSet\":11,\"hyperModeGet\":139,\"trackingModeSet\":19,\"trackingModeGet\":147,\"spdtSet\":3,\"spdtGet\":131,\"scrollHighPerformanceSet\":25,\"scrollHighPerformanceGet\":153,\"timingsSet\":8,\"timingsGet\":136,\"buttonSet\":0,\"buttonGet\":128,\"macroAllocate\":1,\"macroSize\":129,\"macroDataSet\":3,\"macroDataGet\":131,\"macroNameSet\":6,\"macroNameGet\":134,\"macroList\":133,\"macroDelete\":2}")?);
c.define("m_hitscan_xvi","TIMING_KEYS",c.list(&[S("beforePress"),S("beforeRelease"),S("afterPress"),S("afterRelease")]));
c.define("m_hitscan_xvi","HITSCAN_XVI_BUTTON_IDS",c.list(&[D(1.0),D(2.0),D(3.0),D(5.0),D(4.0),D(20.0)]));
c.define("m_hitscan_xvi","HITSCAN_XVI_BUTTON_NAMES",c.list(&[S("Left"),S("Right"),S("Middle"),S("Forward"),S("Back"),S("DPI")]));
Ok(U)
}
// integer @ 123
fn v_integer_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_2=Cell::new(U);
let v_min_3=Cell::new(U);
let v_max_4=Cell::new(U);
let v_label_5=Cell::new(U);
store(&v_value_2,arg(args,0));
store(&v_min_3,arg(args,1));
store(&v_max_4,arg(args,2));
store(&v_label_5,arg(args,3));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_2.get()])?));if !c.truth(left){B(c.cmp(v_value_2.get(),v_min_3.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_2.get(),v_max_4.get())>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid Hitscan "),v_label_5.get(),S(": "),v_value_2.get(),S(".")])])?);}
}
Ok(U)
}
// checkedBytes @ 127
fn v_checkedBytes_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_7=Cell::new(U);
store(&v_data_7,arg(args,0));
{
let v_bytes_8=Cell::new(U);
store(&v_bytes_8,c.method(c.global("Uint8Array"),S("from"),&[v_data_7.get()])?);
{'v_loop_9: for elem in c.items(v_bytes_8.get())?{c.step()?;let v_byte_10=Cell::new(U);store(&v_byte_10,elem);'v_loop_9_next: {let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_byte_10.get(),D(0.0),D(255.0),S("byte")])?;}}}
return Ok(v_bytes_8.get());
}
Ok(U)
}
// profile @ 133
fn v_profile_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_12=Cell::new(U);
store(&v_value_12,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_value_12.get(),D(1.0),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_PROFILES")?,S("profile")])?;
}
Ok(U)
}
// rate @ 136
fn v_rate_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_14=Cell::new(U);
store(&v_value_14,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_value_14.get(),D(0.0),D(255.0),S("rate code")])?;
}
Ok(U)
}
// hitscanXviFrame @ 140
fn v_hitscanXviFrame_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_length_16=Cell::new(U);
let v_commandClass_17=Cell::new(U);
let v_command_18=Cell::new(U);
let v_data_19=Cell::new(U);
let v_deviceId_20=Cell::new(U);
store(&v_length_16,arg(args,0));
store(&v_commandClass_17,arg(args,1));
store(&v_command_18,arg(args,2));
let v_v_21=arg(args,3);store(&v_data_19,if v_v_21.undef(){c.list(&[])}else{v_v_21});
let v_v_22=arg(args,4);store(&v_deviceId_20,if v_v_22.undef(){c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DEVICE_ID")?}else{v_v_22});
{
let v_payload_23=Cell::new(U);
let v_packet_24=Cell::new(U);
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_length_16.get(),D(0.0),D(c.num(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_PACKET_LENGTH")?)-c.num(D(2.0))),S("length")])?;
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_commandClass_17.get(),D(0.0),D(255.0),S("class")])?;
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_command_18.get(),D(0.0),D(255.0),S("command")])?;
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_deviceId_20.get(),D(0.0),D(255.0),S("device id")])?;
store(&v_payload_23,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"checkedBytes")?,U,&[v_data_19.get()])?);
if c.truth(B(c.cmp(c.get(v_payload_23.get(),S("length"))?,D(c.num(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_PACKET_LENGTH")?)-c.num(D(6.0))))>0.0)){return Err(c.new_(c.global("RangeError"),&[S("Hitscan request payload exceeds 58 bytes.")])?);}
store(&v_packet_24,c.new_(c.global("Uint8Array"),&[c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_PACKET_LENGTH")?])?);
let _=c.method(v_packet_24.get(),S("set"),&[c.list(&{let mut v_v_25=Vec::new();v_v_25.push(v_deviceId_20.get());v_v_25.push(v_length_16.get());v_v_25.push(v_commandClass_17.get());v_v_25.push(v_command_18.get());v_v_25.extend(c.items(v_payload_23.get())?);v_v_25}),D(2.0)])?;
return Ok(v_packet_24.get());
}
Ok(U)
}
// hitscanXviNormalize @ 153
fn v_hitscanXviNormalize_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_27=Cell::new(U);
store(&v_reply_27,arg(args,0));
{
let v_bytes_28=Cell::new(U);
store(&v_bytes_28,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"checkedBytes")?,U,&[v_reply_27.get()])?);
return Ok({if c.truth({let left=B(c.cmp(c.get(v_bytes_28.get(),S("length"))?,c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_PACKET_LENGTH")?)>0.0);if !c.truth(left){B(c.eq(c.get(v_bytes_28.get(),D(0.0))?,c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_REPORT_ID")?))}else{left}}){c.method(v_bytes_28.get(),S("slice"),&[D(1.0)])?}else{v_bytes_28.get()}});
}
Ok(U)
}
// hitscanXviReply @ 164
fn v_hitscanXviReply_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_30=Cell::new(U);
let v_request_31=Cell::new(U);
store(&v_reply_30,arg(args,0));
store(&v_request_31,arg(args,1));
{
let v_bytes_32=Cell::new(U);
store(&v_bytes_32,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviNormalize")?,U,&[v_reply_30.get()])?);
if c.truth(B(c.cmp(c.get(v_bytes_32.get(),S("length"))?,D(6.0))<0.0)){return Ok(Null);}
if c.truth({let left=B(!c.eq(c.get(v_bytes_32.get(),D(0.0))?,c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_STATUS_OK")?));if c.truth(left){B(!c.eq(c.get(v_bytes_32.get(),D(0.0))?,c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_STATUS_ASLEEP")?))}else{left}}){return Ok(Null);}
if c.truth(v_request_31.get()){{
let v_sent_33=Cell::new(U);
store(&v_sent_33,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"checkedBytes")?,U,&[v_request_31.get()])?);
if c.truth({let left=B(!c.eq(c.get(v_bytes_32.get(),D(4.0))?,c.get(v_sent_33.get(),D(4.0))?));if !c.truth(left){B(!c.eq(c.get(v_bytes_32.get(),D(5.0))?,c.get(v_sent_33.get(),D(5.0))?))}else{left}}){return Ok(Null);}
}}
return Ok(v_bytes_32.get());
}
Ok(U)
}
// hitscanXviDecode @ 178
fn v_hitscanXviDecode_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_35=Cell::new(U);
let v_commandClass_36=Cell::new(U);
let v_command_37=Cell::new(U);
store(&v_reply_35,arg(args,0));
store(&v_commandClass_36,arg(args,1));
store(&v_command_37,arg(args,2));
{
let v_bytes_38=Cell::new(U);
store(&v_bytes_38,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviReply")?,U,&[v_reply_35.get()])?);
if c.truth({let left=B(!c.truth(v_bytes_38.get()));if !c.truth(left){B(!c.eq(c.get(v_bytes_38.get(),D(0.0))?,c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_STATUS_OK")?))}else{left}}){return Ok(Null);}
if c.truth({let left=B(!c.eq(c.get(v_bytes_38.get(),D(4.0))?,v_commandClass_36.get()));if !c.truth(left){B(!c.eq(c.get(v_bytes_38.get(),D(5.0))?,v_command_37.get()))}else{left}}){return Ok(Null);}
return Ok(c.method(v_bytes_38.get(),S("subarray"),&[D(6.0)])?);
}
Ok(U)
}
// hitscanXviDecodeAngleByte @ 187
fn v_hitscanXviDecodeAngleByte_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_40=Cell::new(U);
store(&v_value_40,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_value_40.get(),D(0.0),D(255.0),S("angle byte")])?;
return Ok({if c.truth(B(c.cmp(v_value_40.get(),D(127.0))>0.0)){D(c.num(v_value_40.get())-c.num(D(256.0)))}else{v_value_40.get()}});
}
Ok(U)
}
// hitscanXviEncodeAngle @ 191
fn v_hitscanXviEncodeAngle_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_42=Cell::new(U);
store(&v_degrees_42,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_degrees_42.get(),D(-c.num(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_ANGLE_LIMIT")?)),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_ANGLE_LIMIT")?,S("angle")])?;
return Ok({if c.truth(B(c.cmp(v_degrees_42.get(),D(0.0))<0.0)){c.add(D(256.0),v_degrees_42.get())}else{v_degrees_42.get()}});
}
Ok(U)
}
// hitscanXviEncodeLiftOff @ 196
fn v_hitscanXviEncodeLiftOff_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_millimetres_44=Cell::new(U);
store(&v_millimetres_44,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_LIFT_OFF_MILLIMETRES")?,S("includes"),&[v_millimetres_44.get()])?))){{

return Err(c.new_(c.global("RangeError"),&[S("Hitscan lift-off distance must be 0.7, 1 or 2 mm.")])?);
}}
return Ok({if c.truth(B(c.cmp(v_millimetres_44.get(),D(1.0))>=0.0)){v_millimetres_44.get()}else{D((c.int(c.method(c.global("Math"),S("round"),&[D(c.num(v_millimetres_44.get())*c.num(D(10.0)))])?)|c.int(D(128.0)))as f64)}});
}
Ok(U)
}
// hitscanXviDecodeLiftOffByte @ 202
fn v_hitscanXviDecodeLiftOffByte_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_46=Cell::new(U);
store(&v_value_46,arg(args,0));
{
let v_millimetres_47=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_46.get()])?));if !c.truth(left){B(c.cmp(v_value_46.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_46.get(),D(255.0))>0.0)}else{left}}){return Ok(Null);}
store(&v_millimetres_47,{if c.truth(B(!c.eq(D((c.int(v_value_46.get())&c.int(D(128.0)))as f64),D(0.0)))){D(c.num(D((c.int(v_value_46.get())&c.int(D(127.0)))as f64))/c.num(D(10.0)))}else{v_value_46.get()}});
return Ok({if c.truth(c.method(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_LIFT_OFF_MILLIMETRES")?,S("includes"),&[v_millimetres_47.get()])?){v_millimetres_47.get()}else{Null}});
}
Ok(U)
}
// hitscanXviEncodePollingRate @ 208
fn v_hitscanXviEncodePollingRate_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_49=Cell::new(U);
store(&v_hz_49,arg(args,0));
{
let v_code_50=Cell::new(U);
store(&v_code_50,c.method(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_POLLING_CODES")?,S("get"),&[v_hz_49.get()])?);
if c.truth(B(c.eq(v_code_50.get(),U))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported Hitscan polling rate: "),v_hz_49.get(),S(" Hz.")])])?);}
return Ok(v_code_50.get());
}
Ok(U)
}
// callback @ 218
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_52=caps[0];
let v_value_55=Cell::new(U);
let v_v_56=arg(args,0);store(&v_value_55,c.get(v_v_56,D(1.0))?);
Ok(B(c.eq(v_value_55.get(),c.val(v_code_52))))
}
// hitscanXviDecodePollingRateCode @ 215
fn v_hitscanXviDecodePollingRateCode_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_52=c.slot(U);
c.assign(v_code_52,arg(args,0));
{

if c.truth(B(c.eq(c.val(v_code_52),D(16.0)))){return Ok(D(1000.0));}
return Ok({let left='v_opt_53: {c.get({let optional=c.method(c.list(&{let mut v_v_57=Vec::new();v_v_57.extend(c.items(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_POLLING_CODES")?)?);v_v_57}),S("find"),&[c.func(v_callback_54,false,Some(this),&[v_code_52])])?;if optional.nil(){break 'v_opt_53 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// word @ 220
fn v_word_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_high_59=Cell::new(U);
let v_low_60=Cell::new(U);
store(&v_high_59,arg(args,0));
store(&v_low_60,arg(args,1));
{

return Ok(D((c.int(D((c.int(v_high_59.get())<<(c.int(D(8.0))&31))as f64))|c.int(v_low_60.get()))as f64));
}
Ok(U)
}
// splitWord @ 223
fn v_splitWord_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_62=Cell::new(U);
store(&v_value_62,arg(args,0));
{

return Ok(c.list(&[D((c.int(v_value_62.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_value_62.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// offsetWord @ 226
fn v_offsetWord_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_64=Cell::new(U);
let v_at_65=Cell::new(U);
store(&v_bytes_64,arg(args,0));
store(&v_at_65,arg(args,1));
{

return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"word")?,U,&[{let left=c.get(v_bytes_64.get(),v_at_65.get())?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_bytes_64.get(),c.add(v_at_65.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}}])?);
}
Ok(U)
}
// hitscanXviFirmwareRequest @ 230
fn v_hitscanXviFirmwareRequest_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_deviceId_67=Cell::new(U);
let v_v_68=arg(args,0);store(&v_deviceId_67,if v_v_68.undef(){c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DEVICE_ID")?}else{v_v_68});
{

return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(16.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("firmware"))?,c.list(&[]),v_deviceId_67.get()])?);
}
Ok(U)
}
// hitscanXviBatteryRequest @ 233
fn v_hitscanXviBatteryRequest_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(2.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("battery"))?])?);
}
Ok(U)
}
// hitscanXviSignalRequest @ 236
fn v_hitscanXviSignalRequest_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(2.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("signal"))?])?);
}
Ok(U)
}
// hitscanXviDevicePidRequest @ 240
fn v_hitscanXviDevicePidRequest_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(6.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("devicePid"))?,c.list(&[D(2.0)]),D(1.0)])?);
}
Ok(U)
}
// hitscanXviProfileListRequest @ 243
fn v_hitscanXviProfileListRequest_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(1.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("profileList"))?])?);
}
Ok(U)
}
// hitscanXviProfileGetRequest @ 246
fn v_hitscanXviProfileGetRequest_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(1.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("profileGet"))?])?);
}
Ok(U)
}
// hitscanXviProfileSetRequest @ 249
fn v_hitscanXviProfileSetRequest_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_75=Cell::new(U);
store(&v_profileId_75,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_75.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(1.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("profileSet"))?,c.list(&[v_profileId_75.get()])])?);
}
Ok(U)
}
// hitscanXviProfileNameGetRequest @ 253
fn v_hitscanXviProfileNameGetRequest_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_77=Cell::new(U);
store(&v_profileId_77,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_77.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(58.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("profileNameGet"))?,c.list(&[v_profileId_77.get()])])?);
}
Ok(U)
}
// hitscanXviProfileNameSetRequest @ 257
fn v_hitscanXviProfileNameSetRequest_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_79=Cell::new(U);
let v_nameBytes_80=Cell::new(U);
store(&v_profileId_79,arg(args,0));
store(&v_nameBytes_80,arg(args,1));
{
let v_bytes_81=Cell::new(U);
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_79.get()])?;
store(&v_bytes_81,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"checkedBytes")?,U,&[v_nameBytes_80.get()])?);
if c.truth(B(c.cmp(c.get(v_bytes_81.get(),S("length"))?,D(56.0))>0.0)){return Err(c.new_(c.global("RangeError"),&[S("Hitscan profile names are at most 56 encoded bytes.")])?);}
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[c.add(c.get(v_bytes_81.get(),S("length"))?,D(2.0)),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("profileNameSet"))?,c.list(&{let mut v_v_82=Vec::new();v_v_82.push(v_profileId_79.get());v_v_82.push(c.get(v_bytes_81.get(),S("length"))?);v_v_82.extend(c.items(v_bytes_81.get())?);v_v_82})])?);
}
Ok(U)
}
// hitscanXviResetProfileRequest @ 266
fn v_hitscanXviResetProfileRequest_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_84=Cell::new(U);
store(&v_profileId_84,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_84.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(1.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("resetProfile"))?,c.list(&[v_profileId_84.get()])])?);
}
Ok(U)
}
// hitscanXviPollingRateGetRequest @ 270
fn v_hitscanXviPollingRateGetRequest_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_86=Cell::new(U);
store(&v_profileId_86,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_86.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(2.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("pollingGet"))?,c.list(&[v_profileId_86.get()])])?);
}
Ok(U)
}
// hitscanXviPollingRateSetRequest @ 274
fn v_hitscanXviPollingRateSetRequest_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_88=Cell::new(U);
let v_hz_89=Cell::new(U);
store(&v_profileId_88,arg(args,0));
store(&v_hz_89,arg(args,1));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_88.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(2.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("pollingSet"))?,c.list(&[v_profileId_88.get(),c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviEncodePollingRate")?,U,&[v_hz_89.get()])?])])?);
}
Ok(U)
}
// hitscanXviSleepGetRequest @ 280
fn v_hitscanXviSleepGetRequest_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_91=Cell::new(U);
store(&v_profileId_91,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_91.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(3.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("sleepGet"))?,c.list(&[v_profileId_91.get()])])?);
}
Ok(U)
}
// hitscanXviSleepSetRequest @ 285
fn v_hitscanXviSleepSetRequest_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_93=Cell::new(U);
let v_seconds_94=Cell::new(U);
store(&v_profileId_93,arg(args,0));
store(&v_seconds_94,arg(args,1));
{
let v_value_95=Cell::new(U);
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_93.get()])?;
if c.truth(B(!c.eq(v_seconds_94.get(),Null))){let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_seconds_94.get(),D(0.0),D(65534.0),S("sleep seconds")])?;}
store(&v_value_95,{if c.truth(B(c.eq(v_seconds_94.get(),Null))){c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_SLEEP_NEVER")?}else{v_seconds_94.get()}});
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(3.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("sleepSet"))?,c.list(&{let mut v_v_96=Vec::new();v_v_96.push(v_profileId_93.get());v_v_96.extend(c.items(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"splitWord")?,U,&[v_value_95.get()])?)?);v_v_96})])?);
}
Ok(U)
}
// hitscanXviLiftOffGetRequest @ 294
fn v_hitscanXviLiftOffGetRequest_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_98=Cell::new(U);
store(&v_profileId_98,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_98.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(2.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("liftOffGet"))?,c.list(&[v_profileId_98.get()])])?);
}
Ok(U)
}
// hitscanXviLiftOffSetRequest @ 298
fn v_hitscanXviLiftOffSetRequest_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_100=Cell::new(U);
let v_millimetres_101=Cell::new(U);
store(&v_profileId_100,arg(args,0));
store(&v_millimetres_101,arg(args,1));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_100.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(2.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("liftOffSet"))?,c.list(&[v_profileId_100.get(),c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviEncodeLiftOff")?,U,&[v_millimetres_101.get()])?])])?);
}
Ok(U)
}
// dpiValue @ 304
fn v_dpiValue_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_103=Cell::new(U);
store(&v_value_103,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_value_103.get(),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_MIN")?,c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_MAX")?,S("DPI")])?;
if c.truth(B(!c.eq(D(c.num(v_value_103.get())%c.num(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_STEP")?)),D(0.0)))){return Err(c.new_(c.global("RangeError"),&[S("Hitscan DPI must use 50-DPI steps.")])?);}
}
Ok(U)
}
// hitscanXviDpiStagesGetRequest @ 309
fn v_hitscanXviDpiStagesGetRequest_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_105=Cell::new(U);
let v_capacity_106=Cell::new(U);
store(&v_profileId_105,arg(args,0));
let v_v_107=arg(args,1);store(&v_capacity_106,if v_v_107.undef(){D(6.0)}else{v_v_107});
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_105.get()])?;
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_capacity_106.get(),D(1.0),D(6.0),S("DPI stage capacity")])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(10.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("dpiStagesGet"))?,c.list(&[v_profileId_105.get(),v_capacity_106.get()])])?);
}
Ok(U)
}
// hitscanXviDpiStagesSetRequest @ 315
fn v_hitscanXviDpiStagesSetRequest_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_109=Cell::new(U);
let v_stages_110=Cell::new(U);
store(&v_profileId_109,arg(args,0));
store(&v_stages_110,arg(args,1));
{
let v_data_111=Cell::new(U);
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_109.get()])?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Array"),S("isArray"),&[v_stages_110.get()])?));if !c.truth(left){B(c.cmp(c.get(v_stages_110.get(),S("length"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_stages_110.get(),S("length"))?,c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_DPI_STAGES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Hitscan takes 1-"),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_DPI_STAGES")?,S(" DPI stages.")])])?);
}}
store(&v_data_111,c.list(&[v_profileId_109.get(),c.get(v_stages_110.get(),S("length"))?]));
{'v_loop_112: for elem in c.items(v_stages_110.get())?{c.step()?;let v_stage_113=Cell::new(U);store(&v_stage_113,elem);'v_loop_112_next: {{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"dpiValue")?,U,&[c.get(v_stage_113.get(),S("x"))?])?;
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"dpiValue")?,U,&[c.get(v_stage_113.get(),S("y"))?])?;
let _=c.method(v_data_111.get(),S("push"),&{let mut v_v_114=Vec::new();v_v_114.extend(c.items(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"splitWord")?,U,&[c.get(v_stage_113.get(),S("x"))?])?)?);v_v_114.extend(c.items(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"splitWord")?,U,&[c.get(v_stage_113.get(),S("y"))?])?)?);v_v_114})?;
}}}}
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(26.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("dpiStagesSet"))?,v_data_111.get()])?);
}
Ok(U)
}
// hitscanXviActiveStageGetRequest @ 328
fn v_hitscanXviActiveStageGetRequest_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_116=Cell::new(U);
store(&v_profileId_116,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_116.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(2.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("dpiStageGet"))?,c.list(&[v_profileId_116.get()])])?);
}
Ok(U)
}
// hitscanXviActiveStageSetRequest @ 333
fn v_hitscanXviActiveStageSetRequest_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_118=Cell::new(U);
let v_stage_119=Cell::new(U);
store(&v_profileId_118,arg(args,0));
store(&v_stage_119,arg(args,1));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_118.get()])?;
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_stage_119.get(),D(1.0),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_DPI_STAGES")?,S("DPI stage")])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(2.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("dpiStageSet"))?,c.list(&[v_profileId_118.get(),v_stage_119.get()])])?);
}
Ok(U)
}
// hitscanXviDpiMaxRequest @ 338
fn v_hitscanXviDpiMaxRequest_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(2.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("dpiMax"))?])?);
}
Ok(U)
}
// hitscanXviDpiColorsGetRequest @ 341
fn v_hitscanXviDpiColorsGetRequest_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_122=Cell::new(U);
store(&v_profileId_122,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_122.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(19.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("color"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("colorsGet"))?,c.list(&[v_profileId_122.get()])])?);
}
Ok(U)
}
// hitscanXviDpiColorsSetRequest @ 346
fn v_hitscanXviDpiColorsSetRequest_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_124=Cell::new(U);
let v_rgb_125=Cell::new(U);
store(&v_profileId_124,arg(args,0));
store(&v_rgb_125,arg(args,1));
{
let v_bytes_126=Cell::new(U);
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_124.get()])?;
store(&v_bytes_126,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"checkedBytes")?,U,&[v_rgb_125.get()])?);
if c.truth(B(!c.eq(c.get(v_bytes_126.get(),S("length"))?,D(c.num(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_DPI_COLORS")?)*c.num(D(3.0)))))){{

return Err(c.new_(c.global("RangeError"),&[S("Hitscan stage colours are six RGB triplets (18 bytes).")])?);
}}
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(19.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("color"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("colorsSet"))?,c.list(&{let mut v_v_127=Vec::new();v_v_127.push(v_profileId_124.get());v_v_127.extend(c.items(v_bytes_126.get())?);v_v_127})])?);
}
Ok(U)
}
// hitscanXviSplitDpiGetRequest @ 354
fn v_hitscanXviSplitDpiGetRequest_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_129=Cell::new(U);
store(&v_profileId_129,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_129.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(2.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("splitDpiGet"))?,c.list(&[v_profileId_129.get()])])?);
}
Ok(U)
}
// hitscanXviSplitDpiSetRequest @ 358
fn v_hitscanXviSplitDpiSetRequest_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_131=Cell::new(U);
let v_enabled_132=Cell::new(U);
store(&v_profileId_131,arg(args,0));
store(&v_enabled_132,arg(args,1));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_131.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(2.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("splitDpiSet"))?,c.list(&[v_profileId_131.get(),{if c.truth(v_enabled_132.get()){D(1.0)}else{D(0.0)}}])])?);
}
Ok(U)
}
// hitscanXviAngleGetRequest @ 362
fn v_hitscanXviAngleGetRequest_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_134=Cell::new(U);
store(&v_profileId_134,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_134.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(2.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("angleGet"))?,c.list(&[v_profileId_134.get()])])?);
}
Ok(U)
}
// hitscanXviAngleSetRequest @ 366
fn v_hitscanXviAngleSetRequest_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_136=Cell::new(U);
let v_degrees_137=Cell::new(U);
store(&v_profileId_136,arg(args,0));
store(&v_degrees_137,arg(args,1));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_136.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(2.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("angleSet"))?,c.list(&[v_profileId_136.get(),c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviEncodeAngle")?,U,&[v_degrees_137.get()])?])])?);
}
Ok(U)
}
// hitscanXviFlagGetRequest @ 372
fn v_hitscanXviFlagGetRequest_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_139=Cell::new(U);
let v_command_140=Cell::new(U);
store(&v_profileId_139,arg(args,0));
store(&v_command_140,arg(args,1));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_139.get()])?;
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"rate")?,U,&[v_command_140.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(2.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,v_command_140.get(),c.list(&[v_profileId_139.get()])])?);
}
Ok(U)
}
// hitscanXviFlagSetRequest @ 377
fn v_hitscanXviFlagSetRequest_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_142=Cell::new(U);
let v_command_143=Cell::new(U);
let v_enabled_144=Cell::new(U);
store(&v_profileId_142,arg(args,0));
store(&v_command_143,arg(args,1));
store(&v_enabled_144,arg(args,2));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_142.get()])?;
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"rate")?,U,&[v_command_143.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(2.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,v_command_143.get(),c.list(&[v_profileId_142.get(),{if c.truth(v_enabled_144.get()){D(1.0)}else{D(0.0)}}])])?);
}
Ok(U)
}
// hitscanXviSpdtGetRequest @ 382
fn v_hitscanXviSpdtGetRequest_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_146=Cell::new(U);
store(&v_profileId_146,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_146.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(3.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("button"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("spdtGet"))?,c.list(&[v_profileId_146.get()])])?);
}
Ok(U)
}
// hitscanXviSpdtSetRequest @ 387
fn v_hitscanXviSpdtSetRequest_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_148=Cell::new(U);
let v_left_149=Cell::new(U);
let v_right_150=Cell::new(U);
store(&v_profileId_148,arg(args,0));
store(&v_left_149,arg(args,1));
store(&v_right_150,arg(args,2));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_148.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(3.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("button"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("spdtSet"))?,c.list(&[v_profileId_148.get(),{if c.truth(v_left_149.get()){D(1.0)}else{D(0.0)}},{if c.truth(v_right_150.get()){D(1.0)}else{D(0.0)}}])])?);
}
Ok(U)
}
// hitscanXviScrollHighPerformanceGetRequest @ 393
fn v_hitscanXviScrollHighPerformanceGetRequest_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_152=Cell::new(U);
store(&v_profileId_152,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_152.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(4.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("scrollHighPerformanceGet"))?,c.list(&[v_profileId_152.get()])])?);
}
Ok(U)
}
// hitscanXviScrollHighPerformanceSetRequest @ 398
fn v_hitscanXviScrollHighPerformanceSetRequest_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_154=Cell::new(U);
let v_enabled_155=Cell::new(U);
let v_timeoutMs_156=Cell::new(U);
store(&v_profileId_154,arg(args,0));
store(&v_enabled_155,arg(args,1));
let v_v_157=arg(args,2);store(&v_timeoutMs_156,if v_v_157.undef(){D(300.0)}else{v_v_157});
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_154.get()])?;
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_timeoutMs_156.get(),D(0.0),D(65535.0),S("scroll timeout")])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(4.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("scrollHighPerformanceSet"))?,c.list(&{let mut v_v_158=Vec::new();v_v_158.push(v_profileId_154.get());v_v_158.push({if c.truth(v_enabled_155.get()){D(1.0)}else{D(0.0)}});v_v_158.extend(c.items(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"splitWord")?,U,&[v_timeoutMs_156.get()])?)?);v_v_158})])?);
}
Ok(U)
}
// hitscanXviTimingsGetRequest @ 406
fn v_hitscanXviTimingsGetRequest_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_160=Cell::new(U);
store(&v_profileId_160,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_160.get()])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(6.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("timingsGet"))?,c.list(&[v_profileId_160.get(),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0)])])?);
}
Ok(U)
}
// callback @ 413
fn v_callback_165(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timings_163=caps[0];
let v_key_166=Cell::new(U);
store(&v_key_166,arg(args,0));
{
let v_value_167=Cell::new(U);
store(&v_value_167,c.get(c.val(v_timings_163),v_key_166.get())?);
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_value_167.get(),D(0.0),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_TIMING_MAX_MS")?,v_key_166.get()])?;
return Ok(v_value_167.get());
}
Ok(U)
}
// hitscanXviTimingsSetRequest @ 411
fn v_hitscanXviTimingsSetRequest_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_162=Cell::new(U);
let v_timings_163=c.slot(U);
store(&v_profileId_162,arg(args,0));
c.assign(v_timings_163,arg(args,1));
{
let v_values_164=Cell::new(U);
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_162.get()])?;
store(&v_values_164,c.method(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"TIMING_KEYS")?,S("map"),&[c.func(v_callback_165,false,Some(this),&[v_timings_163])])?);
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(6.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("timingsSet"))?,c.list(&{let mut v_v_168=Vec::new();v_v_168.push(v_profileId_162.get());v_v_168.extend(c.items(v_values_164.get())?);v_v_168.push(D(3.0));v_v_168})])?);
}
Ok(U)
}
// hitscanXviButtonGetRequest @ 423
fn v_hitscanXviButtonGetRequest_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_170=Cell::new(U);
let v_buttonId_171=Cell::new(U);
let v_length_172=Cell::new(U);
store(&v_profileId_170,arg(args,0));
store(&v_buttonId_171,arg(args,1));
let v_v_173=arg(args,2);store(&v_length_172,if v_v_173.undef(){D(10.0)}else{v_v_173});
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_170.get()])?;
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_buttonId_171.get(),D(0.0),D(20.0),S("button id")])?;
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_length_172.get(),D(0.0),D(53.0),S("button data length")])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[c.add(D(5.0),v_length_172.get()),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("button"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("buttonGet"))?,c.list(&[v_profileId_170.get(),v_buttonId_171.get(),D(0.0),D(255.0),v_length_172.get()])])?);
}
Ok(U)
}
// hitscanXviButtonSetRequest @ 431
fn v_hitscanXviButtonSetRequest_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_175=Cell::new(U);
let v_buttonId_176=Cell::new(U);
let v_functionId_177=Cell::new(U);
let v_data_178=Cell::new(U);
store(&v_profileId_175,arg(args,0));
store(&v_buttonId_176,arg(args,1));
store(&v_functionId_177,arg(args,2));
store(&v_data_178,arg(args,3));
{
let v_payload_179=Cell::new(U);
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"profile")?,U,&[v_profileId_175.get()])?;
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_buttonId_176.get(),D(0.0),D(20.0),S("button id")])?;
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_functionId_177.get(),D(0.0),D(255.0),S("button function")])?;
store(&v_payload_179,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"checkedBytes")?,U,&[v_data_178.get()])?);
if c.truth(B(c.cmp(c.get(v_payload_179.get(),S("length"))?,D(53.0))>0.0)){return Err(c.new_(c.global("RangeError"),&[S("Hitscan button data exceeds 53 bytes.")])?);}
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[c.add(D(5.0),c.get(v_payload_179.get(),S("length"))?),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("button"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("buttonSet"))?,c.list(&{let mut v_v_180=Vec::new();v_v_180.push(v_profileId_175.get());v_v_180.push(v_buttonId_176.get());v_v_180.push(D(0.0));v_v_180.push(v_functionId_177.get());v_v_180.push(c.get(v_payload_179.get(),S("length"))?);v_v_180.extend(c.items(v_payload_179.get())?);v_v_180})])?);
}
Ok(U)
}
// hitscanXviMacroListRequest @ 443
fn v_hitscanXviMacroListRequest_181(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_capacity_182=Cell::new(U);
let v_v_183=arg(args,0);store(&v_capacity_182,if v_v_183.undef(){c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_MACROS")?}else{v_v_183});
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_capacity_182.get(),D(0.0),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_MACROS")?,S("macro capacity")])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(8.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("macro"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("macroList"))?,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"splitWord")?,U,&[v_capacity_182.get()])?])?);
}
Ok(U)
}
// hitscanXviMacroSizeRequest @ 447
fn v_hitscanXviMacroSizeRequest_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macroId_185=Cell::new(U);
store(&v_macroId_185,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_macroId_185.get(),D(1.0),D(65535.0),S("macro id")])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(6.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("macro"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("macroSize"))?,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"splitWord")?,U,&[v_macroId_185.get()])?])?);
}
Ok(U)
}
// hitscanXviMacroAllocateRequest @ 451
fn v_hitscanXviMacroAllocateRequest_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macroId_187=Cell::new(U);
let v_size_188=Cell::new(U);
store(&v_macroId_187,arg(args,0));
store(&v_size_188,arg(args,1));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_macroId_187.get(),D(1.0),D(65535.0),S("macro id")])?;
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_size_188.get(),D(0.0),D(4294967295.0),S("macro size")])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(6.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("macro"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("macroAllocate"))?,c.list(&{let mut v_v_189=Vec::new();v_v_189.extend(c.items(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"splitWord")?,U,&[v_macroId_187.get()])?)?);v_v_189.push(D((c.int(D(((c.int(v_size_188.get())as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_189.push(D((c.int(D(((c.int(v_size_188.get())as u32)>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_189.push(D((c.int(D(((c.int(v_size_188.get())as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_189.push(D((c.int(v_size_188.get())&c.int(D(255.0)))as f64));v_v_189})])?);
}
Ok(U)
}
// hitscanXviMacroDataSetRequest @ 458
fn v_hitscanXviMacroDataSetRequest_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macroId_191=Cell::new(U);
let v_offset_192=Cell::new(U);
let v_data_193=Cell::new(U);
store(&v_macroId_191,arg(args,0));
store(&v_offset_192,arg(args,1));
store(&v_data_193,arg(args,2));
{
let v_bytes_194=Cell::new(U);
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_macroId_191.get(),D(1.0),D(65535.0),S("macro id")])?;
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_offset_192.get(),D(0.0),D(4294967295.0),S("macro offset")])?;
store(&v_bytes_194,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"checkedBytes")?,U,&[v_data_193.get()])?);
if c.truth(B(c.cmp(c.get(v_bytes_194.get(),S("length"))?,D(51.0))>0.0)){return Err(c.new_(c.global("RangeError"),&[S("Hitscan macro chunks are at most 51 bytes.")])?);}
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[c.add(D(7.0),c.get(v_bytes_194.get(),S("length"))?),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("macro"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("macroDataSet"))?,c.list(&{let mut v_v_195=Vec::new();v_v_195.extend(c.items(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"splitWord")?,U,&[v_macroId_191.get()])?)?);v_v_195.push(D((c.int(D(((c.int(v_offset_192.get())as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_195.push(D((c.int(D(((c.int(v_offset_192.get())as u32)>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_195.push(D((c.int(D(((c.int(v_offset_192.get())as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_195.push(D((c.int(v_offset_192.get())&c.int(D(255.0)))as f64));v_v_195.push(c.get(v_bytes_194.get(),S("length"))?);v_v_195.extend(c.items(v_bytes_194.get())?);v_v_195})])?);
}
Ok(U)
}
// hitscanXviMacroDataRequest @ 470
fn v_hitscanXviMacroDataRequest_196(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macroId_197=Cell::new(U);
let v_offset_198=Cell::new(U);
let v_length_199=Cell::new(U);
store(&v_macroId_197,arg(args,0));
store(&v_offset_198,arg(args,1));
store(&v_length_199,arg(args,2));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_macroId_197.get(),D(1.0),D(65535.0),S("macro id")])?;
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_offset_198.get(),D(0.0),D(4294967295.0),S("macro offset")])?;
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_length_199.get(),D(1.0),D(50.0),S("macro chunk length")])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[c.add(v_length_199.get(),D(7.0)),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("macro"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("macroDataGet"))?,c.list(&{let mut v_v_200=Vec::new();v_v_200.extend(c.items(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"splitWord")?,U,&[v_macroId_197.get()])?)?);v_v_200.push(D((c.int(D(((c.int(v_offset_198.get())as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_200.push(D((c.int(D(((c.int(v_offset_198.get())as u32)>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_200.push(D((c.int(D(((c.int(v_offset_198.get())as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_200.push(D((c.int(v_offset_198.get())&c.int(D(255.0)))as f64));v_v_200.push(v_length_199.get());v_v_200})])?);
}
Ok(U)
}
// hitscanXviMacroNameRequest @ 480
fn v_hitscanXviMacroNameRequest_201(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macroId_202=Cell::new(U);
store(&v_macroId_202,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_macroId_202.get(),D(1.0),D(65535.0),S("macro id")])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(6.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("macro"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("macroNameGet"))?,c.list(&[v_macroId_202.get(),D(56.0)])])?);
}
Ok(U)
}
// hitscanXviMacroNameSetRequest @ 484
fn v_hitscanXviMacroNameSetRequest_203(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macroId_204=Cell::new(U);
let v_nameBytes_205=Cell::new(U);
store(&v_macroId_204,arg(args,0));
store(&v_nameBytes_205,arg(args,1));
{
let v_bytes_206=Cell::new(U);
let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_macroId_204.get(),D(1.0),D(65535.0),S("macro id")])?;
store(&v_bytes_206,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"checkedBytes")?,U,&[v_nameBytes_205.get()])?);
if c.truth(B(c.cmp(c.get(v_bytes_206.get(),S("length"))?,D(56.0))>0.0)){return Err(c.new_(c.global("RangeError"),&[S("Hitscan macro names are at most 56 encoded bytes.")])?);}
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[c.add(c.get(v_bytes_206.get(),S("length"))?,D(2.0)),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("macro"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("macroNameSet"))?,c.list(&{let mut v_v_207=Vec::new();v_v_207.push(v_macroId_204.get());v_v_207.push(c.get(v_bytes_206.get(),S("length"))?);v_v_207.extend(c.items(v_bytes_206.get())?);v_v_207})])?);
}
Ok(U)
}
// hitscanXviMacroDeleteRequest @ 493
fn v_hitscanXviMacroDeleteRequest_208(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macroId_209=Cell::new(U);
store(&v_macroId_209,arg(args,0));
{

let _=c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"integer")?,U,&[v_macroId_209.get(),D(1.0),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_MACROS")?,S("macro id")])?;
return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFrame")?,U,&[D(2.0),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("macro"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("macroDelete"))?,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"splitWord")?,U,&[v_macroId_209.get()])?])?);
}
Ok(U)
}
// hitscanXviDecodeFirmware @ 498
fn v_hitscanXviDecodeFirmware_210(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_211=Cell::new(U);
store(&v_reply_211,arg(args,0));
{
let v_payload_212=Cell::new(U);
let v_version_213=Cell::new(U);
store(&v_payload_212,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_211.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("firmware"))?])?);
if c.truth({let left=B(!c.truth(v_payload_212.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_212.get(),S("length"))?,D(4.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_version_213,c.concat(&[S(""),c.get(v_payload_212.get(),D(0.0))?,S("."),c.get(v_payload_212.get(),D(1.0))?,S("."),c.get(v_payload_212.get(),D(2.0))?,S("."),c.get(v_payload_212.get(),D(3.0))?,S("")]));
return Ok({if c.truth(B(c.eq(v_version_213.get(),S("0.0.0.0")))){Null}else{v_version_213.get()}});
}
Ok(U)
}
// hitscanXviDecodeBattery @ 506
fn v_hitscanXviDecodeBattery_214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_215=Cell::new(U);
store(&v_reply_215,arg(args,0));
{
let v_payload_216=Cell::new(U);
let v_charging_217=Cell::new(U);
let v_percent_218=Cell::new(U);
store(&v_payload_216,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_215.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("battery"))?])?);
if c.truth({let left=B(!c.truth(v_payload_216.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_216.get(),S("length"))?,D(2.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_charging_217,c.get(v_payload_216.get(),D(0.0))?);
store(&v_percent_218,c.get(v_payload_216.get(),D(1.0))?);
if c.truth({let left={let left=B(!c.eq(v_charging_217.get(),D(0.0)));if c.truth(left){B(!c.eq(v_charging_217.get(),D(1.0)))}else{left}};if !c.truth(left){B(c.cmp(v_percent_218.get(),D(100.0))>0.0)}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("percent"),v_percent_218.get()),
(S("charging"),B(c.eq(v_charging_217.get(),D(1.0))))]));
}
Ok(U)
}
// hitscanXviDecodeSignal @ 517
fn v_hitscanXviDecodeSignal_219(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_220=Cell::new(U);
store(&v_reply_220,arg(args,0));
{
let v_payload_221=Cell::new(U);
let v_level_222=Cell::new(U);
store(&v_payload_221,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_220.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("signal"))?])?);
if c.truth({let left=B(!c.truth(v_payload_221.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_221.get(),S("length"))?,D(2.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_level_222,c.get(v_payload_221.get(),D(0.0))?);
if c.truth({let left=B(c.eq(v_level_222.get(),U));if !c.truth(left){B(c.cmp(v_level_222.get(),D(3.0))>0.0)}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("level"),v_level_222.get()),
(S("rssi"),c.get(v_payload_221.get(),D(1.0))?)]));
}
Ok(U)
}
// hitscanXviDecodeDevicePid @ 527
fn v_hitscanXviDecodeDevicePid_223(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_224=Cell::new(U);
store(&v_reply_224,arg(args,0));
{
let v_payload_225=Cell::new(U);
let v_pid_226=Cell::new(U);
store(&v_payload_225,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_224.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("devicePid"))?])?);
if c.truth({let left=B(!c.truth(v_payload_225.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_225.get(),S("length"))?,D(6.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_pid_226,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"offsetWord")?,U,&[v_payload_225.get(),D(4.0)])?);
return Ok({if c.truth(B(c.eq(v_pid_226.get(),D(0.0)))){Null}else{v_pid_226.get()}});
}
Ok(U)
}
// hitscanXviDecodeProfileCount @ 534
fn v_hitscanXviDecodeProfileCount_227(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_228=Cell::new(U);
store(&v_reply_228,arg(args,0));
{
let v_payload_229=Cell::new(U);
let v_count_230=Cell::new(U);
store(&v_payload_229,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_228.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("profileList"))?])?);
store(&v_count_230,'v_opt_231: {c.get({let optional=v_payload_229.get();if optional.nil(){break 'v_opt_231 U;}optional},D(0.0))?});
return Ok({if c.truth({let left={let left=B(!c.eq(v_count_230.get(),U));if c.truth(left){B(c.cmp(v_count_230.get(),D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_count_230.get(),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_PROFILES")?)<=0.0)}else{left}}){v_count_230.get()}else{Null}});
}
Ok(U)
}
// hitscanXviDecodeProfileId @ 539
fn v_hitscanXviDecodeProfileId_232(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_233=Cell::new(U);
store(&v_reply_233,arg(args,0));
{
let v_payload_234=Cell::new(U);
let v_id_235=Cell::new(U);
store(&v_payload_234,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_233.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("profileGet"))?])?);
store(&v_id_235,'v_opt_236: {c.get({let optional=v_payload_234.get();if optional.nil(){break 'v_opt_236 U;}optional},D(0.0))?});
return Ok({if c.truth({let left={let left=B(!c.eq(v_id_235.get(),U));if c.truth(left){B(c.cmp(v_id_235.get(),D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_id_235.get(),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_PROFILES")?)<=0.0)}else{left}}){v_id_235.get()}else{Null}});
}
Ok(U)
}
// hitscanXviDecodeProfileName @ 545
fn v_hitscanXviDecodeProfileName_237(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_238=Cell::new(U);
store(&v_reply_238,arg(args,0));
{
let v_payload_239=Cell::new(U);
let v_id_240=Cell::new(U);
let v_length_241=Cell::new(U);
store(&v_payload_239,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_238.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("profileNameGet"))?])?);
if c.truth({let left=B(!c.truth(v_payload_239.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_239.get(),S("length"))?,D(2.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_id_240,c.get(v_payload_239.get(),D(0.0))?);
store(&v_length_241,c.get(v_payload_239.get(),D(1.0))?);
if c.truth({let left={let left=B(c.eq(v_id_240.get(),U));if !c.truth(left){B(c.cmp(v_id_240.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_id_240.get(),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_PROFILES")?)>0.0)}else{left}}){return Ok(Null);}
if c.truth({let left={let left=B(c.eq(v_length_241.get(),U));if !c.truth(left){B(c.cmp(v_length_241.get(),D(56.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_payload_239.get(),S("length"))?,c.add(D(2.0),v_length_241.get()))<0.0)}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("id"),v_id_240.get()),
(S("name"),c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"hitscanXviDecodeGbkName")?,U,&[c.method(v_payload_239.get(),S("subarray"),&[D(2.0),c.add(D(2.0),v_length_241.get())])?])?)]));
}
Ok(U)
}
// hitscanXviDecodePollingRate @ 557
fn v_hitscanXviDecodePollingRate_242(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_243=Cell::new(U);
store(&v_reply_243,arg(args,0));
{
let v_payload_244=Cell::new(U);
let v_code_245=Cell::new(U);
store(&v_payload_244,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_243.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("pollingGet"))?])?);
store(&v_code_245,'v_opt_246: {c.get({let optional=v_payload_244.get();if optional.nil(){break 'v_opt_246 U;}optional},D(1.0))?});
return Ok({if c.truth(B(c.eq(v_code_245.get(),U))){Null}else{c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodePollingRateCode")?,U,&[v_code_245.get()])?}});
}
Ok(U)
}
// hitscanXviDecodeSleep @ 562
fn v_hitscanXviDecodeSleep_247(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_248=Cell::new(U);
store(&v_reply_248,arg(args,0));
{
let v_payload_249=Cell::new(U);
let v_seconds_250=Cell::new(U);
store(&v_payload_249,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_248.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("sleepGet"))?])?);
if c.truth({let left=B(!c.truth(v_payload_249.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_249.get(),S("length"))?,D(3.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_seconds_250,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"offsetWord")?,U,&[v_payload_249.get(),D(1.0)])?);
return Ok({if c.truth({let left={let left=B(c.eq(v_seconds_250.get(),D(0.0)));if !c.truth(left){B(c.eq(v_seconds_250.get(),D(65280.0)))}else{left}};if !c.truth(left){B(c.eq(v_seconds_250.get(),D(65535.0)))}else{left}}){Null}else{v_seconds_250.get()}});
}
Ok(U)
}
// hitscanXviDecodeLiftOff @ 569
fn v_hitscanXviDecodeLiftOff_251(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_252=Cell::new(U);
store(&v_reply_252,arg(args,0));
{
let v_payload_253=Cell::new(U);
let v_value_254=Cell::new(U);
store(&v_payload_253,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_252.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("liftOffGet"))?])?);
store(&v_value_254,'v_opt_255: {c.get({let optional=v_payload_253.get();if optional.nil(){break 'v_opt_255 U;}optional},D(1.0))?});
return Ok({if c.truth(B(c.eq(v_value_254.get(),U))){Null}else{c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeLiftOffByte")?,U,&[v_value_254.get()])?}});
}
Ok(U)
}
// hitscanXviDecodeDpiStages @ 578
fn v_hitscanXviDecodeDpiStages_256(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_257=Cell::new(U);
store(&v_reply_257,arg(args,0));
{
let v_payload_258=Cell::new(U);
let v_count_259=Cell::new(U);
let v_stages_260=Cell::new(U);
store(&v_payload_258,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_257.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("dpiStagesGet"))?])?);
if c.truth({let left=B(!c.truth(v_payload_258.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_258.get(),S("length"))?,D(2.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_count_259,c.get(v_payload_258.get(),D(1.0))?);
if c.truth({let left={let left={let left=B(c.eq(v_count_259.get(),U));if !c.truth(left){B(c.cmp(v_count_259.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_count_259.get(),D(6.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_payload_258.get(),S("length"))?,c.add(D(2.0),D(c.num(v_count_259.get())*c.num(D(4.0)))))<0.0)}else{left}}){return Ok(Null);}
store(&v_stages_260,c.list(&[]));
{let v_index_262=Cell::new(U);store(&v_index_262,D(0.0));'v_loop_261: while c.truth(B(c.cmp(v_index_262.get(),v_count_259.get())<0.0)){c.step()?;'v_loop_261_next: {{
let v_x_263=Cell::new(U);
let v_y_264=Cell::new(U);
store(&v_x_263,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"offsetWord")?,U,&[v_payload_258.get(),c.add(D(2.0),D(c.num(v_index_262.get())*c.num(D(4.0))))])?);
store(&v_y_264,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"offsetWord")?,U,&[v_payload_258.get(),c.add(D(4.0),D(c.num(v_index_262.get())*c.num(D(4.0))))])?);
if c.truth({let left={let left={let left=B(c.cmp(v_x_263.get(),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_MIN")?)<0.0);if !c.truth(left){B(c.cmp(v_x_263.get(),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(c.cmp(v_y_264.get(),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_y_264.get(),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_MAX")?)>0.0)}else{left}}){return Ok(Null);}
let _=c.method(v_stages_260.get(),S("push"),&[c.obj(&[(S("x"),v_x_263.get()),
(S("y"),v_y_264.get())])])?;
}}let _={let old=v_index_262.get();let new=c.add(old,D(1.0));store(&v_index_262,new);old};}}
return Ok(c.obj(&[(S("stages"),v_stages_260.get())]));
}
Ok(U)
}
// hitscanXviDecodeActiveStage @ 595
fn v_hitscanXviDecodeActiveStage_265(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_266=Cell::new(U);
store(&v_reply_266,arg(args,0));
{
let v_payload_267=Cell::new(U);
let v_stage_268=Cell::new(U);
store(&v_payload_267,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_266.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("dpiStageGet"))?])?);
store(&v_stage_268,'v_opt_269: {c.get({let optional=v_payload_267.get();if optional.nil(){break 'v_opt_269 U;}optional},D(1.0))?});
return Ok({if c.truth({let left={let left=B(!c.eq(v_stage_268.get(),U));if c.truth(left){B(c.cmp(v_stage_268.get(),D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_stage_268.get(),D(6.0))<=0.0)}else{left}}){v_stage_268.get()}else{Null}});
}
Ok(U)
}
// callback @ 606
fn v_callback_277(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_272=caps[0];
let v_at_276=caps[1];
let v_channel_278=Cell::new(U);
store(&v_channel_278,arg(args,0));
Ok(c.method(c.method({let left=c.get(c.val(v_payload_272),c.add(c.val(v_at_276),v_channel_278.get()))?;if left.nil(){D(0.0)}else{left}},S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// callback @ 604
fn v_callback_273(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_272=caps[0];
let v___274=Cell::new(U);
let v_index_275=Cell::new(U);
store(&v___274,arg(args,0));
store(&v_index_275,arg(args,1));
{
let v_at_276=c.slot(U);
c.assign(v_at_276,c.add(D(1.0),D(c.num(v_index_275.get())*c.num(D(3.0)))));
return Ok(c.concat(&[S("#"),c.method(c.method(c.list(&[D(0.0),D(1.0),D(2.0)]),S("map"),&[c.func(v_callback_277,false,Some(this),&[v_payload_272,v_at_276])])?,S("join"),&[S("")])?,S("")]));
}
Ok(U)
}
// hitscanXviDecodeDpiColors @ 600
fn v_hitscanXviDecodeDpiColors_270(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_271=Cell::new(U);
store(&v_reply_271,arg(args,0));
{
let v_payload_272=c.slot(U);
c.assign(v_payload_272,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_271.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("color"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("colorsGet"))?])?);
if c.truth({let left=B(!c.truth(c.val(v_payload_272)));if !c.truth(left){B(c.cmp(c.get(c.val(v_payload_272),S("length"))?,c.add(D(1.0),D(c.num(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_DPI_COLORS")?)*c.num(D(3.0)))))<0.0)}else{left}}){return Ok(Null);}
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_DPI_COLORS")?)]),c.func(v_callback_273,false,Some(this),&[v_payload_272])])?);
}
Ok(U)
}
// hitscanXviDecodeSplitDpi @ 609
fn v_hitscanXviDecodeSplitDpi_279(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_280=Cell::new(U);
store(&v_reply_280,arg(args,0));
{

return Ok(c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeFlag")?,U,&[v_reply_280.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("splitDpiGet"))?])?);
}
Ok(U)
}
// hitscanXviDecodeAngle @ 612
fn v_hitscanXviDecodeAngle_281(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_282=Cell::new(U);
store(&v_reply_282,arg(args,0));
{
let v_payload_283=Cell::new(U);
let v_value_284=Cell::new(U);
let v_degrees_285=Cell::new(U);
store(&v_payload_283,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_282.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("angleGet"))?])?);
store(&v_value_284,'v_opt_286: {c.get({let optional=v_payload_283.get();if optional.nil(){break 'v_opt_286 U;}optional},D(1.0))?});
if c.truth(B(c.eq(v_value_284.get(),U))){return Ok(Null);}
store(&v_degrees_285,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeAngleByte")?,U,&[v_value_284.get()])?);
return Ok({if c.truth(B(c.cmp(c.method(c.global("Math"),S("abs"),&[v_degrees_285.get()])?,c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_ANGLE_LIMIT")?)<=0.0)){v_degrees_285.get()}else{Null}});
}
Ok(U)
}
// hitscanXviDecodeFlag @ 620
fn v_hitscanXviDecodeFlag_287(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_288=Cell::new(U);
let v_command_289=Cell::new(U);
store(&v_reply_288,arg(args,0));
store(&v_command_289,arg(args,1));
{
let v_payload_290=Cell::new(U);
let v_value_291=Cell::new(U);
store(&v_payload_290,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_288.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("sensor"))?,v_command_289.get()])?);
store(&v_value_291,'v_opt_292: {c.get({let optional=v_payload_290.get();if optional.nil(){break 'v_opt_292 U;}optional},D(1.0))?});
return Ok({if c.truth({let left=B(c.eq(v_value_291.get(),D(0.0)));if !c.truth(left){B(c.eq(v_value_291.get(),D(1.0)))}else{left}}){B(c.eq(v_value_291.get(),D(1.0)))}else{Null}});
}
Ok(U)
}
// hitscanXviDecodeSpdt @ 625
fn v_hitscanXviDecodeSpdt_293(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_294=Cell::new(U);
store(&v_reply_294,arg(args,0));
{
let v_payload_295=Cell::new(U);
let v_left_296=Cell::new(U);
let v_right_297=Cell::new(U);
store(&v_payload_295,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_294.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("button"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("spdtGet"))?])?);
if c.truth({let left=B(!c.truth(v_payload_295.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_295.get(),S("length"))?,D(3.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_left_296,c.get(v_payload_295.get(),D(1.0))?);
store(&v_right_297,c.get(v_payload_295.get(),D(2.0))?);
return Ok({if c.truth({let left=B(c.eq(v_left_296.get(),D(0.0)));if !c.truth(left){B(c.eq(v_left_296.get(),D(1.0)))}else{left}}){{if c.truth({let left=B(c.eq(v_right_297.get(),D(0.0)));if !c.truth(left){B(c.eq(v_right_297.get(),D(1.0)))}else{left}}){c.obj(&[(S("left"),B(c.eq(v_left_296.get(),D(1.0)))),
(S("right"),B(c.eq(v_right_297.get(),D(1.0))))])}else{Null}}}else{Null}});
}
Ok(U)
}
// hitscanXviDecodeScrollHighPerformance @ 633
fn v_hitscanXviDecodeScrollHighPerformance_298(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_299=Cell::new(U);
store(&v_reply_299,arg(args,0));
{
let v_payload_300=Cell::new(U);
let v_value_301=Cell::new(U);
store(&v_payload_300,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_299.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("scrollHighPerformanceGet"))?])?);
store(&v_value_301,'v_opt_302: {c.get({let optional=v_payload_300.get();if optional.nil(){break 'v_opt_302 U;}optional},D(1.0))?});
return Ok({if c.truth({let left=B(c.eq(v_value_301.get(),D(0.0)));if !c.truth(left){B(c.eq(v_value_301.get(),D(1.0)))}else{left}}){B(c.eq(v_value_301.get(),D(1.0)))}else{Null}});
}
Ok(U)
}
// callback @ 642
fn v_callback_307(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_305=caps[0];
let v__key_308=Cell::new(U);
let v_index_309=Cell::new(U);
store(&v__key_308,arg(args,0));
store(&v_index_309,arg(args,1));
Ok(c.get(c.val(v_payload_305),c.add(D(1.0),v_index_309.get()))?)
}
// callback @ 643
fn v_callback_310(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_311=Cell::new(U);
store(&v_value_311,arg(args,0));
Ok({let left=B(c.eq(v_value_311.get(),U));if !c.truth(left){B(c.cmp(v_value_311.get(),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_TIMING_MAX_MS")?)>0.0)}else{left}})
}
// hitscanXviDecodeTimings @ 638
fn v_hitscanXviDecodeTimings_303(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_304=Cell::new(U);
store(&v_reply_304,arg(args,0));
{
let v_payload_305=c.slot(U);
let v_values_306=Cell::new(U);
c.assign(v_payload_305,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_304.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("config"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("timingsGet"))?])?);
if c.truth({let left=B(!c.truth(c.val(v_payload_305)));if !c.truth(left){B(c.cmp(c.get(c.val(v_payload_305),S("length"))?,D(5.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_values_306,c.method(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"TIMING_KEYS")?,S("map"),&[c.func(v_callback_307,false,Some(this),&[v_payload_305])])?);
if c.truth(c.method(v_values_306.get(),S("some"),&[c.func(v_callback_310,false,Some(this),&[])])?){return Ok(Null);}
return Ok(c.obj(&[(S("beforePress"),c.get(v_values_306.get(),D(0.0))?),
(S("beforeRelease"),c.get(v_values_306.get(),D(1.0))?),
(S("afterPress"),c.get(v_values_306.get(),D(2.0))?),
(S("afterRelease"),c.get(v_values_306.get(),D(3.0))?)]));
}
Ok(U)
}
// hitscanXviDecodeButton @ 653
fn v_hitscanXviDecodeButton_312(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_313=Cell::new(U);
store(&v_reply_313,arg(args,0));
{
let v_payload_314=Cell::new(U);
let v_profileId_315=Cell::new(U);
let v_buttonId_316=Cell::new(U);
let v_functionId_317=Cell::new(U);
let v_length_318=Cell::new(U);
store(&v_payload_314,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_313.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("button"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("buttonGet"))?])?);
if c.truth({let left=B(!c.truth(v_payload_314.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_314.get(),S("length"))?,D(5.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_profileId_315,c.get(v_payload_314.get(),D(0.0))?);
store(&v_buttonId_316,c.get(v_payload_314.get(),D(1.0))?);
store(&v_functionId_317,c.get(v_payload_314.get(),D(3.0))?);
store(&v_length_318,c.get(v_payload_314.get(),D(4.0))?);
if c.truth({let left={let left=B(c.eq(v_profileId_315.get(),U));if !c.truth(left){B(c.cmp(v_profileId_315.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profileId_315.get(),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_PROFILES")?)>0.0)}else{left}}){return Ok(Null);}
if c.truth({let left={let left=B(c.eq(v_buttonId_316.get(),U));if !c.truth(left){B(c.eq(v_functionId_317.get(),U))}else{left}};if !c.truth(left){B(c.eq(v_length_318.get(),U))}else{left}}){return Ok(Null);}
if c.truth({let left=B(c.cmp(v_length_318.get(),D(53.0))>0.0);if !c.truth(left){B(c.cmp(c.get(v_payload_314.get(),S("length"))?,c.add(D(5.0),v_length_318.get()))<0.0)}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("profileId"),v_profileId_315.get()),
(S("buttonId"),v_buttonId_316.get()),
(S("functionId"),v_functionId_317.get()),
(S("data"),c.method(c.global("Array"),S("from"),&[c.method(v_payload_314.get(),S("subarray"),&[D(5.0),c.add(D(5.0),v_length_318.get())])?])?)]));
}
Ok(U)
}
// hitscanXviDecodeMacroIds @ 670
fn v_hitscanXviDecodeMacroIds_319(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_320=Cell::new(U);
store(&v_reply_320,arg(args,0));
{
let v_payload_321=Cell::new(U);
let v_count_322=Cell::new(U);
let v_ids_323=Cell::new(U);
store(&v_payload_321,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_320.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("macro"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("macroList"))?])?);
if c.truth({let left=B(!c.truth(v_payload_321.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_321.get(),S("length"))?,D(4.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_count_322,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"offsetWord")?,U,&[v_payload_321.get(),D(0.0)])?);
if c.truth({let left=B(c.cmp(v_count_322.get(),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_MACROS")?)>0.0);if !c.truth(left){B(c.cmp(c.get(v_payload_321.get(),S("length"))?,c.add(D(4.0),D(c.num(v_count_322.get())*c.num(D(2.0)))))<0.0)}else{left}}){return Ok(Null);}
store(&v_ids_323,c.list(&[]));
{let v_index_325=Cell::new(U);store(&v_index_325,D(0.0));'v_loop_324: while c.truth(B(c.cmp(v_index_325.get(),v_count_322.get())<0.0)){c.step()?;'v_loop_324_next: {{
let v_id_326=Cell::new(U);
store(&v_id_326,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"offsetWord")?,U,&[v_payload_321.get(),c.add(D(4.0),D(c.num(v_index_325.get())*c.num(D(2.0))))])?);
if c.truth(B(c.cmp(v_id_326.get(),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_MACROS")?)>0.0)){return Ok(Null);}
if c.truth({let left=B(!c.eq(v_id_326.get(),D(0.0)));if c.truth(left){B(!c.truth(c.method(v_ids_323.get(),S("includes"),&[v_id_326.get()])?))}else{left}}){let _=c.method(v_ids_323.get(),S("push"),&[v_id_326.get()])?;}
}}let _={let old=v_index_325.get();let new=c.add(old,D(1.0));store(&v_index_325,new);old};}}
return Ok(v_ids_323.get());
}
Ok(U)
}
// hitscanXviDecodeMacroSize @ 688
fn v_hitscanXviDecodeMacroSize_327(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_328=Cell::new(U);
store(&v_reply_328,arg(args,0));
{
let v_payload_329=Cell::new(U);
let v_size_330=Cell::new(U);
store(&v_payload_329,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_328.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("macro"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("macroSize"))?])?);
if c.truth({let left=B(!c.truth(v_payload_329.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_329.get(),S("length"))?,D(6.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_size_330,c.add(c.add(c.add(D(c.num(c.get(v_payload_329.get(),D(2.0))?)*c.num(D(16777216.0))),D((c.int(c.get(v_payload_329.get(),D(3.0))?)<<(c.int(D(16.0))&31))as f64)),D((c.int(c.get(v_payload_329.get(),D(4.0))?)<<(c.int(D(8.0))&31))as f64)),c.get(v_payload_329.get(),D(5.0))?));
return Ok({if c.truth(B(c.cmp(v_size_330.get(),D(1048576.0))<=0.0)){v_size_330.get()}else{Null}});
}
Ok(U)
}
// hitscanXviDecodeMacroName @ 696
fn v_hitscanXviDecodeMacroName_331(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_332=Cell::new(U);
store(&v_reply_332,arg(args,0));
{
let v_payload_333=Cell::new(U);
let v_id_334=Cell::new(U);
let v_length_335=Cell::new(U);
store(&v_payload_333,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_332.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("macro"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("macroNameGet"))?])?);
if c.truth({let left=B(!c.truth(v_payload_333.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_333.get(),S("length"))?,D(2.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_id_334,c.get(v_payload_333.get(),D(0.0))?);
store(&v_length_335,c.get(v_payload_333.get(),D(1.0))?);
if c.truth({let left={let left=B(c.eq(v_id_334.get(),U));if !c.truth(left){B(c.cmp(v_id_334.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_id_334.get(),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_MACROS")?)>0.0)}else{left}}){return Ok(Null);}
if c.truth({let left={let left=B(c.eq(v_length_335.get(),U));if !c.truth(left){B(c.cmp(v_length_335.get(),D(56.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_payload_333.get(),S("length"))?,c.add(D(2.0),v_length_335.get()))<0.0)}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("id"),v_id_334.get()),
(S("bytes"),c.method(c.global("Array"),S("from"),&[c.method(v_payload_333.get(),S("subarray"),&[D(2.0),c.add(D(2.0),v_length_335.get())])?])?)]));
}
Ok(U)
}
// hitscanXviDecodeMacroData @ 709
fn v_hitscanXviDecodeMacroData_336(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_337=Cell::new(U);
let v_macroId_338=Cell::new(U);
let v_offset_339=Cell::new(U);
let v_length_340=Cell::new(U);
store(&v_reply_337,arg(args,0));
store(&v_macroId_338,arg(args,1));
store(&v_offset_339,arg(args,2));
store(&v_length_340,arg(args,3));
{
let v_payload_341=Cell::new(U);
let v_echoedId_342=Cell::new(U);
let v_echoedOffset_343=Cell::new(U);
store(&v_payload_341,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecode")?,U,&[v_reply_337.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_CLASS")?,S("macro"))?,c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("macroDataGet"))?])?);
if c.truth({let left=B(!c.truth(v_payload_341.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_341.get(),S("length"))?,c.add(D(7.0),v_length_340.get()))<0.0)}else{left}}){return Ok(Null);}
store(&v_echoedId_342,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"offsetWord")?,U,&[v_payload_341.get(),D(0.0)])?);
store(&v_echoedOffset_343,c.add(c.add(c.add(D(c.num(c.get(v_payload_341.get(),D(2.0))?)*c.num(D(16777216.0))),D((c.int(c.get(v_payload_341.get(),D(3.0))?)<<(c.int(D(16.0))&31))as f64)),D((c.int(c.get(v_payload_341.get(),D(4.0))?)<<(c.int(D(8.0))&31))as f64)),c.get(v_payload_341.get(),D(5.0))?));
if c.truth({let left={let left=B(!c.eq(v_echoedId_342.get(),v_macroId_338.get()));if !c.truth(left){B(!c.eq(v_echoedOffset_343.get(),v_offset_339.get()))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_payload_341.get(),D(6.0))?,v_length_340.get()))}else{left}}){return Ok(Null);}
return Ok(c.method(c.global("Array"),S("from"),&[c.method(v_payload_341.get(),S("subarray"),&[D(7.0),c.add(D(7.0),v_length_340.get())])?])?);
}
Ok(U)
}
// hitscanXviDecodeNotification @ 723
fn v_hitscanXviDecodeNotification_344(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_345=Cell::new(U);
store(&v_bytes_345,arg(args,0));
{
let v_data_346=Cell::new(U);
let v_type_347=Cell::new(U);
store(&v_data_346,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"checkedBytes")?,U,&[v_bytes_345.get()])?);
if c.truth({let left={let left=B(c.eq(c.get(v_data_346.get(),D(0.0))?,c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_NOTIFICATION_REPORT_ID")?));if c.truth(left){B(c.cmp(c.get(v_data_346.get(),S("length"))?,D(1.0))>0.0)}else{left}};if c.truth(left){c.method(c.list(&[D(1.0),D(2.0),D(3.0),D(6.0),D(7.0),D(8.0),D(25.0)]),S("includes"),&[c.get(v_data_346.get(),D(1.0))?])?}else{left}}){{

let _={store(&v_data_346,c.method(v_data_346.get(),S("slice"),&[D(1.0)])?)};
}}
store(&v_type_347,c.get(v_data_346.get(),D(0.0))?);
if c.truth(B(c.eq(v_type_347.get(),D(25.0)))){{
let v_rssi_348=Cell::new(U);
let v_level_349=Cell::new(U);
store(&v_rssi_348,c.get(v_data_346.get(),D(1.0))?);
store(&v_level_349,c.get(v_data_346.get(),D(2.0))?);
if c.truth({let left={let left=B(c.eq(v_rssi_348.get(),U));if !c.truth(left){B(c.eq(v_level_349.get(),U))}else{left}};if !c.truth(left){B(c.cmp(v_level_349.get(),D(3.0))>0.0)}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("type"),S("signal")),
(S("level"),v_level_349.get()),
(S("rssi"),v_rssi_348.get())]));
}}
if c.truth(B(c.eq(v_type_347.get(),D(6.0)))){{

if c.truth(B(c.eq(c.get(v_data_346.get(),D(1.0))?,D(0.0)))){return Ok(c.obj(&[(S("type"),S("sleep"))]));}
if c.truth(B(c.eq(c.get(v_data_346.get(),D(1.0))?,D(1.0)))){return Ok(c.obj(&[(S("type"),S("wake"))]));}
return Ok(Null);
}}
if c.truth(B(c.eq(v_type_347.get(),D(3.0)))){{
let v_percent_350=Cell::new(U);
let v_charging_351=Cell::new(U);
store(&v_percent_350,c.get(v_data_346.get(),D(1.0))?);
store(&v_charging_351,c.get(v_data_346.get(),D(2.0))?);
if c.truth({let left={let left={let left=B(c.eq(v_percent_350.get(),U));if !c.truth(left){B(c.eq(v_charging_351.get(),U))}else{left}};if !c.truth(left){B(c.cmp(v_percent_350.get(),D(100.0))>0.0)}else{left}};if !c.truth(left){{let left=B(!c.eq(v_charging_351.get(),D(0.0)));if c.truth(left){B(!c.eq(v_charging_351.get(),D(1.0)))}else{left}}}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("type"),S("battery")),
(S("percent"),v_percent_350.get()),
(S("charging"),B(c.eq(v_charging_351.get(),D(1.0))))]));
}}
if c.truth(B(c.eq(v_type_347.get(),D(2.0)))){return Ok({if c.truth(B(c.cmp(c.get(v_data_346.get(),S("length"))?,D(2.0))>=0.0)){c.obj(&[(S("type"),S("profile"))])}else{Null}});}
if c.truth(B(c.eq(v_type_347.get(),D(1.0)))){{
let v_stage_352=Cell::new(U);
let v_x_353=Cell::new(U);
let v_y_354=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_data_346.get(),S("length"))?,D(6.0))<0.0)){return Ok(Null);}
store(&v_stage_352,D(c.num(c.get(v_data_346.get(),D(1.0))?)-c.num(D(1.0))));
store(&v_x_353,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"word")?,U,&[c.get(v_data_346.get(),D(2.0))?,c.get(v_data_346.get(),D(3.0))?])?);
store(&v_y_354,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"word")?,U,&[c.get(v_data_346.get(),D(4.0))?,c.get(v_data_346.get(),D(5.0))?])?);
if c.truth({let left={let left={let left={let left=B(c.cmp(v_stage_352.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(v_x_353.get(),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_x_353.get(),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(c.cmp(v_y_354.get(),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_y_354.get(),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_MAX")?)>0.0)}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("type"),S("dpi")),
(S("stage"),v_stage_352.get()),
(S("x"),v_x_353.get()),
(S("y"),v_y_354.get())]));
}}
if c.truth(B(c.eq(v_type_347.get(),D(7.0)))){{
let v_millimetres_355=Cell::new(U);
store(&v_millimetres_355,{if c.truth(B(c.eq(c.get(v_data_346.get(),D(1.0))?,U))){Null}else{c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeLiftOffByte")?,U,&[c.get(v_data_346.get(),D(1.0))?])?}});
return Ok({if c.truth(B(c.eq(v_millimetres_355.get(),Null))){Null}else{c.obj(&[(S("type"),S("liftOff")),
(S("millimetres"),v_millimetres_355.get())])}});
}}
if c.truth(B(c.eq(v_type_347.get(),D(8.0)))){{
let v_hz_356=Cell::new(U);
store(&v_hz_356,{if c.truth(B(c.eq(c.get(v_data_346.get(),D(1.0))?,U))){Null}else{c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodePollingRateCode")?,U,&[c.get(v_data_346.get(),D(1.0))?])?}});
return Ok({if c.truth(B(c.eq(v_hz_356.get(),Null))){Null}else{c.obj(&[(S("type"),S("polling")),
(S("hz"),v_hz_356.get())])}});
}}
return Ok(c.obj(&[(S("type"),S("unknown")),
(S("bytes"),c.method(c.global("Array"),S("from"),&[v_data_346.get()])?)]));
}
Ok(U)
}
