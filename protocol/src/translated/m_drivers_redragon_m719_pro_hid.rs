// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/redragon/m719-pro-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_redragon_m719_pro_hid","decodeLiftOff",c.func(v_decodeLiftOff_1,false,None,&[]));
c.define("m_drivers_redragon_m719_pro_hid","isM913Product",c.func(v_isM913Product_4,false,None,&[]));
c.define("m_drivers_redragon_m719_pro_hid","compxModel",c.func(v_compxModel_9,false,None,&[]));
c.define("m_drivers_redragon_m719_pro_hid","m913Lighting",c.func(v_m913Lighting_13,false,None,&[]));
c.define("m_drivers_redragon_m719_pro_hid","rgbToHex",c.func(v_rgbToHex_20,false,None,&[]));
c.define("m_drivers_redragon_m719_pro_hid","hexToRgb",c.func(v_hexToRgb_27,false,None,&[]));
c.define("m_drivers_redragon_m719_pro_hid","effectToMode",c.func(v_effectToMode_30,false,None,&[]));
c.define("m_drivers_redragon_m719_pro_hid","modeToEffect",c.func(v_modeToEffect_33,false,None,&[]));
c.define("m_drivers_redragon_m719_pro_hid","dpiLedCodeToMode",c.func(v_dpiLedCodeToMode_36,false,None,&[]));
c.define("m_drivers_redragon_m719_pro_hid","modeToDpiLedCode",c.func(v_modeToDpiLedCode_38,false,None,&[]));
c.define("m_drivers_redragon_m719_pro_hid","hasFeatureReport",c.func(v_hasFeatureReport_41,false,None,&[]));
c.define("m_drivers_redragon_m719_pro_hid","hasInputReport",c.func(v_hasInputReport_48,false,None,&[]));
c.define("m_drivers_redragon_m719_pro_hid","hasUsagePage",c.func(v_hasUsagePage_55,false,None,&[]));
c.define("m_drivers_redragon_m719_pro_hid","hasCommandChannel",c.func(v_hasCommandChannel_60,false,None,&[]));
c.define("m_drivers_redragon_m719_pro_hid","hasResponseChannel",c.func(v_hasResponseChannel_62,false,None,&[]));
c.define("m_drivers_redragon_m719_pro_hid","delay",c.func(v_delay_64,false,None,&[]));
c.define("m_drivers_redragon_m719_pro_hid","M719_PRO_MODEL",c.obj(&[(S("brand"),S("Redragon")),
(S("name"),S("Redragon M719RGB-PRO")),
(S("wiredProductId"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_WIRED_PRODUCT_ID")?),
(S("dpiMin"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_DPI_MIN")?),
(S("dpiMax"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_DPI_MAX")?),
(S("dpiStep"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_DPI_STEP")?),
(S("dpiOptions"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_DPI_OPTIONS")?),
(S("nearestDpi"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProNearestDpi")?),
(S("encodeDpiStage"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeDpiStage")?),
(S("decodeDpiStage"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodeDpiStage")?),
(S("buttons"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_BUTTONS")?)]));
c.define("m_drivers_redragon_m719_pro_hid","M991_MODEL",c.obj(&[(S("brand"),S("Redragon")),
(S("name"),S("Redragon M991")),
(S("wiredProductId"),c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_WIRED_PRODUCT_ID")?),
(S("dpiMin"),c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_DPI_MIN")?),
(S("dpiMax"),c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_DPI_MAX")?),
(S("dpiStep"),c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_DPI_STEP")?),
(S("dpiOptions"),c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_DPI_OPTIONS")?),
(S("nearestDpi"),c.load("m_redragon_m991",super::m_redragon_m991::init,"redragonM991NearestDpi")?),
(S("encodeDpiStage"),c.load("m_redragon_m991",super::m_redragon_m991::init,"redragonM991EncodeDpiStage")?),
(S("decodeDpiStage"),c.load("m_redragon_m991",super::m_redragon_m991::init,"redragonM991DecodeDpiStage")?),
(S("buttons"),c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_BUTTONS")?)]));
c.define("m_drivers_redragon_m719_pro_hid","M913_MODEL",c.obj(&[(S("brand"),S("Redragon")),
(S("name"),S("Redragon Impact Elite")),
(S("wiredProductId"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_WIRED_PRODUCT_ID")?),
(S("dpiMin"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_DPI_MIN")?),
(S("dpiMax"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_DPI_MAX")?),
(S("dpiStep"),D(100.0)),
(S("dpiOptions"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_DPI_OPTIONS")?),
(S("nearestDpi"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM913NearestDpi")?),
(S("encodeDpiStage"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM913EncodeDpiStage")?),
(S("decodeDpiStage"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM913DecodeDpiStage")?),
(S("buttons"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_BUTTONS")?)]));
c.define("m_drivers_redragon_m719_pro_hid","POLARIS_MODEL",c.obj(&[(S("brand"),S("AQIRYS")),
(S("handshakeKey"),c.load("m_redragon_polaris",super::m_redragon_polaris::init,"AQIRYS_POLARIS_HANDSHAKE_KEY")?),
(S("mainLightingOnly"),B(true)),
(S("maxDpiStages"),c.load("m_redragon_polaris",super::m_redragon_polaris::init,"AQIRYS_POLARIS_MAX_DPI_STAGES")?),
(S("liftOffAddress"),c.load("m_redragon_polaris",super::m_redragon_polaris::init,"AQIRYS_POLARIS_LOD_ADDRESS")?),
(S("factoryReset"),B(true)),
(S("name"),S("AQIRYS Polaris")),
(S("wiredProductId"),c.load("m_redragon_polaris",super::m_redragon_polaris::init,"AQIRYS_POLARIS_WIRED_PRODUCT_ID")?),
(S("dpiMin"),c.load("m_redragon_polaris",super::m_redragon_polaris::init,"AQIRYS_POLARIS_DPI_MIN")?),
(S("dpiMax"),c.load("m_redragon_polaris",super::m_redragon_polaris::init,"AQIRYS_POLARIS_DPI_MAX")?),
(S("dpiStep"),D(100.0)),
(S("dpiOptions"),c.load("m_redragon_polaris",super::m_redragon_polaris::init,"AQIRYS_POLARIS_DPI_OPTIONS")?),
(S("nearestDpi"),c.load("m_redragon_polaris",super::m_redragon_polaris::init,"aqirysPolarisNearestDpi")?),
(S("encodeDpiStage"),c.load("m_redragon_polaris",super::m_redragon_polaris::init,"aqirysPolarisEncodeDpiStage")?),
(S("decodeDpiStage"),c.load("m_redragon_polaris",super::m_redragon_polaris::init,"aqirysPolarisDecodeDpiStage")?),
(S("buttons"),c.load("m_redragon_polaris",super::m_redragon_polaris::init,"AQIRYS_POLARIS_BUTTONS")?)]));
c.define("m_drivers_redragon_m719_pro_hid","LIFT_OFF_LEVELS",c.list(&[S("Medium"),S("High")]));
c.define("m_drivers_redragon_m719_pro_hid","M913_DISPLAY_NAME",S("Redragon Impact Elite"));
c.define("m_drivers_redragon_m719_pro_hid","COMMAND_TIMEOUT_MS",D(900.0));
c.define("m_drivers_redragon_m719_pro_hid","WRITE_RETRY_LIMIT",D(4.0));
c.define("m_drivers_redragon_m719_pro_hid","WRITE_SETTLE_DELAY_MS",D(15.0));
c.define("m_drivers_redragon_m719_pro_hid","OFFLINE_NOTE",S("The mouse is off or asleep. Wake it or switch it on to read and change its settings."));
c.define("m_drivers_redragon_m719_pro_hid","MAIN_LIGHTING_MODES",c.list(&[S("Static"),S("Breathing single"),S("Neon"),S("Off")]));
c.define("m_drivers_redragon_m719_pro_hid","MAIN_COLOR_MODES",c.list(&[S("Static"),S("Breathing single")]));
c.define("m_drivers_redragon_m719_pro_hid","MAIN_REACTIVE_MODES",c.list(&[S("Breathing single"),S("Neon")]));
c.define("m_drivers_redragon_m719_pro_hid","M913_SPEED_LEVELS",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0)]));
c.define("m_drivers_redragon_m719_pro_hid","M913_BRIGHTNESS_LEVELS",c.list(&[D(10.0),D(20.0),D(30.0),D(40.0),D(50.0),D(60.0),D(70.0),D(80.0),D(90.0),D(100.0)]));
c.define("m_drivers_redragon_m719_pro_hid","DPI_INDICATOR_MODES",c.list(&[S("Static"),S("Breathing single"),S("Off")]));
c.define("m_drivers_redragon_m719_pro_hid","RedragonM719ProHidClient",{let class=c.class("RedragonM719ProHidClient",U,c.func(v_RedragonM719ProHidClient_fields_496,false,None,&[]),c.func(v_RedragonM719ProHidClient_constructor_68,false,None,&[]),&[(true,false,"isSupported",c.func(v_RedragonM719ProHidClient_isSupported_70,false,None,&[])),
(true,false,"supportScore",c.func(v_RedragonM719ProHidClient_supportScore_72,false,None,&[])),
(false,false,"displayName",c.func(v_RedragonM719ProHidClient_displayName_76,false,None,&[])),
(false,false,"deviceBrand",c.func(v_RedragonM719ProHidClient_deviceBrand_77,false,None,&[])),
(false,false,"isWireless",c.func(v_RedragonM719ProHidClient_isWireless_78,false,None,&[])),
(false,false,"isM913",c.func(v_RedragonM719ProHidClient_isM913_79,false,None,&[])),
(false,true,"maxDpiStages",c.func(v_RedragonM719ProHidClient_maxDpiStages_80,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_RedragonM719ProHidClient_getDpiOptions_81,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_RedragonM719ProHidClient_getSupportedPollingRates_83,false,None,&[])),
(false,false,"bindPeers",c.func(v_RedragonM719ProHidClient_bindPeers_85,false,None,&[])),
(false,false,"open",c.func(v_RedragonM719ProHidClient_open_98,true,None,&[])),
(false,false,"close",c.func(v_RedragonM719ProHidClient_close_104,true,None,&[])),
(false,false,"startNotifications",c.func(v_RedragonM719ProHidClient_startNotifications_111,true,None,&[])),
(false,false,"readStatus",c.func(v_RedragonM719ProHidClient_readStatus_113,true,None,&[])),
(false,false,"setPollingRate",c.func(v_RedragonM719ProHidClient_setPollingRate_136,true,None,&[])),
(false,false,"setDpi",c.func(v_RedragonM719ProHidClient_setDpi_142,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_RedragonM719ProHidClient_setDpiStageValue_149,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_RedragonM719ProHidClient_setActiveDpiStage_156,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_RedragonM719ProHidClient_setDpiStageCount_161,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_RedragonM719ProHidClient_setLiftOffDistance_168,true,None,&[])),
(false,false,"factoryReset",c.func(v_RedragonM719ProHidClient_factoryReset_174,true,None,&[])),
(false,false,"setDpiStageColor",c.func(v_RedragonM719ProHidClient_setDpiStageColor_176,true,None,&[])),
(false,false,"setDpiIndicatorMode",c.func(v_RedragonM719ProHidClient_setDpiIndicatorMode_185,true,None,&[])),
(false,false,"setM913Lighting",c.func(v_RedragonM719ProHidClient_setM913Lighting_191,true,None,&[])),
(false,false,"setLighting",c.func(v_RedragonM719ProHidClient_setLighting_228,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_RedragonM719ProHidClient_setButtonMapping_249,true,None,&[])),
(false,false,"getM913Macros",c.func(v_RedragonM719ProHidClient_getM913Macros_279,true,None,&[])),
(false,false,"setM913Macro",c.func(v_RedragonM719ProHidClient_setM913Macro_292,true,None,&[])),
(false,false,"clearM913Macro",c.func(v_RedragonM719ProHidClient_clearM913Macro_325,true,None,&[])),
(false,false,"unreadyStatus",c.func(v_RedragonM719ProHidClient_unreadyStatus_335,false,None,&[])),
(false,false,"buildM913MainLighting",c.func(v_RedragonM719ProHidClient_buildM913MainLighting_339,false,None,&[])),
(false,false,"buildMainLighting",c.func(v_RedragonM719ProHidClient_buildMainLighting_341,false,None,&[])),
(false,false,"buildDpiIndicatorLighting",c.func(v_RedragonM719ProHidClient_buildDpiIndicatorLighting_348,false,None,&[])),
(false,false,"requireReady",c.func(v_RedragonM719ProHidClient_requireReady_351,true,None,&[])),
(false,false,"checkOnline",c.func(v_RedragonM719ProHidClient_checkOnline_353,true,None,&[])),
(false,false,"ensureHandshake",c.func(v_RedragonM719ProHidClient_ensureHandshake_355,true,None,&[])),
(false,false,"readBattery",c.func(v_RedragonM719ProHidClient_readBattery_359,true,None,&[])),
(false,false,"readStageCount",c.func(v_RedragonM719ProHidClient_readStageCount_361,true,None,&[])),
(false,false,"readActiveStageIndex",c.func(v_RedragonM719ProHidClient_readActiveStageIndex_364,true,None,&[])),
(false,false,"writeStageDpi",c.func(v_RedragonM719ProHidClient_writeStageDpi_368,true,None,&[])),
(false,false,"readButtons",c.func(v_RedragonM719ProHidClient_readButtons_376,true,None,&[])),
(false,false,"buttonDefinitions",c.func(v_RedragonM719ProHidClient_buttonDefinitions_396,false,None,&[])),
(false,false,"readHardwareSnapshot",c.func(v_RedragonM719ProHidClient_readHardwareSnapshot_397,true,None,&[])),
(false,false,"readStageRecords",c.func(v_RedragonM719ProHidClient_readStageRecords_435,true,None,&[])),
(false,false,"readEeprom",c.func(v_RedragonM719ProHidClient_readEeprom_440,true,None,&[])),
(false,false,"writeEeprom",c.func(v_RedragonM719ProHidClient_writeEeprom_451,true,None,&[])),
(false,false,"sendOnly",c.func(v_RedragonM719ProHidClient_sendOnly_465,true,None,&[])),
(false,false,"encodeM913ReadEeprom",c.func(v_RedragonM719ProHidClient_encodeM913ReadEeprom_469,false,None,&[])),
(false,false,"exchange",c.func(v_RedragonM719ProHidClient_exchange_473,true,None,&[])),
(false,false,"failWaiter",c.func(v_RedragonM719ProHidClient_failWaiter_488,false,None,&[])),
(false,false,"serialized",c.func(v_RedragonM719ProHidClient_serialized_491,false,None,&[]))]);class});
Ok(U)
}
// decodeLiftOff @ 61
fn v_decodeLiftOff_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_record_2=Cell::new(U);
store(&v_record_2,arg(args,0));
{
let v_code_3=Cell::new(U);
store(&v_code_3,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProUnpackScalar")?,U,&[v_record_2.get()])?);
return Ok({if c.truth(B(c.eq(v_code_3.get(),Null))){Null}else{{let left=c.get(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"LIFT_OFF_LEVELS")?,D(c.num(v_code_3.get())-c.num(D(1.0))))?;if left.nil(){Null}else{left}}}});
}
Ok(U)
}
// isM913Product @ 65
fn v_isM913Product_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_5=Cell::new(U);
let v_productName_6=Cell::new(U);
store(&v_productId_5,arg(args,0));
let v_v_7=arg(args,1);store(&v_productName_6,if v_v_7.undef(){S("")}else{v_v_7});
{
let v_name_8=Cell::new(U);
if c.truth({let left=B(!c.eq(v_productId_5.get(),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_WIRELESS_PRODUCT_ID")?));if c.truth(left){B(!c.eq(v_productId_5.get(),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_WIRED_PRODUCT_ID")?))}else{left}}){return Ok(B(false));}
store(&v_name_8,c.method(v_productName_6.get(),S("toLowerCase"),&[])?);
return Ok({let left=c.method(v_name_8.get(),S("includes"),&[S("m913")])?;if !c.truth(left){c.method(v_name_8.get(),S("includes"),&[S("impact elite")])?}else{left}});
}
Ok(U)
}
// compxModel @ 71
fn v_compxModel_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_10=Cell::new(U);
let v_productName_11=Cell::new(U);
store(&v_productId_10,arg(args,0));
let v_v_12=arg(args,1);store(&v_productName_11,if v_v_12.undef(){S("")}else{v_v_12});
{

if c.truth({let left=B(c.eq(v_productId_10.get(),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_WIRELESS_PRODUCT_ID")?));if !c.truth(left){B(c.eq(v_productId_10.get(),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_WIRED_PRODUCT_ID")?))}else{left}}){{

if c.truth(c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"isM913Product")?,U,&[v_productId_10.get(),v_productName_11.get()])?){return Ok(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"M913_MODEL")?);}
return Ok(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"M991_MODEL")?);
}}
if c.truth(c.method(c.load("m_redragon_polaris",super::m_redragon_polaris::init,"AQIRYS_POLARIS_PRODUCT_IDS")?,S("includes"),&[v_productId_10.get()])?){return Ok(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"POLARIS_MODEL")?);}
if c.truth(c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_PRODUCTS")?,S("has"),&[v_productId_10.get()])?){return Ok(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"M719_PRO_MODEL")?);}
if c.truth(c.method(c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_PRODUCTS")?,S("has"),&[v_productId_10.get()])?){return Ok(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"M991_MODEL")?);}
return Ok(U);
}
Ok(U)
}
// m913Lighting @ 104
fn v_m913Lighting_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_14=Cell::new(U);
let v_color_15=Cell::new(U);
let v_speed_16=Cell::new(U);
let v_brightness_17=Cell::new(U);
store(&v_mode_14,arg(args,0));
store(&v_color_15,arg(args,1));
store(&v_speed_16,arg(args,2));
store(&v_brightness_17,arg(args,3));
{

return Ok(c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"MAIN_LIGHTING_MODES")?),
(S("mode"),v_mode_14.get()),
(S("color"),v_color_15.get()),
(S("color2"),Null),
(S("colorModes"),c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"MAIN_COLOR_MODES")?),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"MAIN_REACTIVE_MODES")?),
(S("speeds"),c.list(&{let mut v_v_18=Vec::new();v_v_18.extend(c.items(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"M913_SPEED_LEVELS")?)?);v_v_18})),
(S("speed"),v_speed_16.get()),
(S("brightness"),v_brightness_17.get()),
(S("brightnessLevels"),c.list(&{let mut v_v_19=Vec::new();v_v_19.extend(c.items(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"M913_BRIGHTNESS_LEVELS")?)?);v_v_19}))]));
}
Ok(U)
}
// callback @ 129
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_channel_26=Cell::new(U);
store(&v_channel_26,arg(args,0));
Ok(c.method(c.method(D((c.int(v_channel_26.get())&c.int(D(255.0)))as f64),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// rgbToHex @ 128
fn v_rgbToHex_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_21=Cell::new(U);
let v_g_22=Cell::new(U);
let v_b_23=Cell::new(U);
let v_v_24=arg(args,0);store(&v_r_21,c.get(v_v_24,S("r"))?);store(&v_g_22,c.get(v_v_24,S("g"))?);store(&v_b_23,c.get(v_v_24,S("b"))?);
{

return Ok(c.concat(&[S("#"),c.method(c.method(c.list(&[v_r_21.get(),v_g_22.get(),v_b_23.get()]),S("map"),&[c.func(v_callback_25,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]));
}
Ok(U)
}
// hexToRgb @ 134
fn v_hexToRgb_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_28=Cell::new(U);
store(&v_color_28,arg(args,0));
{
let v_match_29=Cell::new(U);
store(&v_match_29,c.method(c.pattern("^#?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$","i"),S("exec"),&[c.method(v_color_28.get(),S("trim"),&[])?])?);
if c.truth(B(!c.truth(v_match_29.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Expected a #rrggbb colour, got \""),v_color_28.get(),S("\".")])])?);}
return Ok(c.obj(&[(S("r"),c.call(c.global("parseInt"),U,&[c.get(v_match_29.get(),D(1.0))?,D(16.0)])?),
(S("g"),c.call(c.global("parseInt"),U,&[c.get(v_match_29.get(),D(2.0))?,D(16.0)])?),
(S("b"),c.call(c.global("parseInt"),U,&[c.get(v_match_29.get(),D(3.0))?,D(16.0)])?)]));
}
Ok(U)
}
// effectToMode @ 147
fn v_effectToMode_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_31=Cell::new(U);
store(&v_effect_31,arg(args,0));
{

'v_switch_32:{let disc=v_effect_31.get();let start=if c.eq(disc,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("steady"))?){0}else if c.eq(disc,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("breathing"))?){1}else if c.eq(disc,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("neon"))?){2}else {3};if start<=0 {return Ok(S("Static"));}
if start<=1 {return Ok(S("Breathing single"));}
if start<=2 {return Ok(S("Neon"));}
if start<=3 {return Ok(S("Off"));}}
}
Ok(U)
}
// modeToEffect @ 162
fn v_modeToEffect_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_34=Cell::new(U);
store(&v_mode_34,arg(args,0));
{

'v_switch_35:{let disc=v_mode_34.get();let start=if c.eq(disc,S("Static")){0}else if c.eq(disc,S("Breathing single")){1}else if c.eq(disc,S("Neon")){2}else if c.eq(disc,S("Off")){3}else {4};if start<=0 {return Ok(c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("steady"))?);}
if start<=1 {return Ok(c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("breathing"))?);}
if start<=2 {return Ok(c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("neon"))?);}
if start<=3 {return Ok(c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("off"))?);}
if start<=4 {return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Redragon M719RGB-PRO lighting mode: "),c.call(c.global("String"),U,&[v_mode_34.get()])?,S(".")])])?);}}
}
Ok(U)
}
// dpiLedCodeToMode @ 179
fn v_dpiLedCodeToMode_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_37=Cell::new(U);
store(&v_code_37,arg(args,0));
{

if c.truth(B(c.eq(v_code_37.get(),D(1.0)))){return Ok(S("Static"));}
if c.truth(B(c.eq(v_code_37.get(),D(2.0)))){return Ok(S("Breathing single"));}
return Ok(S("Off"));
}
Ok(U)
}
// modeToDpiLedCode @ 189
fn v_modeToDpiLedCode_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_39=Cell::new(U);
store(&v_mode_39,arg(args,0));
{

'v_switch_40:{let disc=v_mode_39.get();let start=if c.eq(disc,S("Static")){0}else if c.eq(disc,S("Breathing single")){1}else if c.eq(disc,S("Off")){2}else {3};if start<=0 {return Ok(D(1.0));}
if start<=1 {return Ok(D(2.0));}
if start<=2 {return Ok(D(0.0));}
if start<=3 {return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Redragon M719RGB-PRO DPI indicator mode: "),c.call(c.global("String"),U,&[v_mode_39.get()])?,S(".")])])?);}}
}
Ok(U)
}
// callback @ 206
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_43=caps[0];
let v_report_47=Cell::new(U);
store(&v_report_47,arg(args,0));
Ok(B(c.eq(c.get(v_report_47.get(),S("reportId"))?,c.val(v_reportId_43))))
}
// hasFeatureReport @ 204
fn v_hasFeatureReport_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_42=Cell::new(U);
let v_reportId_43=c.slot(U);
store(&v_collections_42,arg(args,0));
c.assign(v_reportId_43,arg(args,1));
{

{'v_loop_44: for elem in c.items({let left=v_collections_42.get();if left.nil(){c.list(&[])}else{left}})?{c.step()?;let v_collection_45=Cell::new(U);store(&v_collection_45,elem);'v_loop_44_next: {{

if c.truth(c.method({let left=c.get(v_collection_45.get(),S("featureReports"))?;if left.nil(){c.list(&[])}else{left}},S("some"),&[c.func(v_callback_46,false,Some(this),&[v_reportId_43])])?){{

return Ok(B(true));
}}
if c.truth(c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hasFeatureReport")?,U,&[c.get(v_collection_45.get(),S("children"))?,c.val(v_reportId_43)])?){return Ok(B(true));}
}}}}
return Ok(B(false));
}
Ok(U)
}
// callback @ 219
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_50=caps[0];
let v_report_54=Cell::new(U);
store(&v_report_54,arg(args,0));
Ok(B(c.eq(c.get(v_report_54.get(),S("reportId"))?,c.val(v_reportId_50))))
}
// hasInputReport @ 217
fn v_hasInputReport_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_49=Cell::new(U);
let v_reportId_50=c.slot(U);
store(&v_collections_49,arg(args,0));
c.assign(v_reportId_50,arg(args,1));
{

{'v_loop_51: for elem in c.items({let left=v_collections_49.get();if left.nil(){c.list(&[])}else{left}})?{c.step()?;let v_collection_52=Cell::new(U);store(&v_collection_52,elem);'v_loop_51_next: {{

if c.truth(c.method({let left=c.get(v_collection_52.get(),S("inputReports"))?;if left.nil(){c.list(&[])}else{left}},S("some"),&[c.func(v_callback_53,false,Some(this),&[v_reportId_50])])?){{

return Ok(B(true));
}}
if c.truth(c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hasInputReport")?,U,&[c.get(v_collection_52.get(),S("children"))?,c.val(v_reportId_50)])?){return Ok(B(true));}
}}}}
return Ok(B(false));
}
Ok(U)
}
// hasUsagePage @ 230
fn v_hasUsagePage_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_56=Cell::new(U);
let v_usagePage_57=Cell::new(U);
store(&v_collections_56,arg(args,0));
store(&v_usagePage_57,arg(args,1));
{

{'v_loop_58: for elem in c.items({let left=v_collections_56.get();if left.nil(){c.list(&[])}else{left}})?{c.step()?;let v_collection_59=Cell::new(U);store(&v_collection_59,elem);'v_loop_58_next: {{

if c.truth(B(c.eq(c.get(v_collection_59.get(),S("usagePage"))?,v_usagePage_57.get()))){return Ok(B(true));}
if c.truth(c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hasUsagePage")?,U,&[c.get(v_collection_59.get(),S("children"))?,v_usagePage_57.get()])?){return Ok(B(true));}
}}}}
return Ok(B(false));
}
Ok(U)
}
// hasCommandChannel @ 243
fn v_hasCommandChannel_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_61=Cell::new(U);
store(&v_device_61,arg(args,0));
{

return Ok({let left=c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hasFeatureReport")?,U,&[c.get(v_device_61.get(),S("collections"))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND_REPORT_ID")?])?;if !c.truth(left){c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hasUsagePage")?,U,&[c.get(v_device_61.get(),S("collections"))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND_USAGE_PAGE")?])?}else{left}});
}
Ok(U)
}
// hasResponseChannel @ 251
fn v_hasResponseChannel_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_63=Cell::new(U);
store(&v_device_63,arg(args,0));
{

return Ok({let left=c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hasInputReport")?,U,&[c.get(v_device_63.get(),S("collections"))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RESPONSE_REPORT_ID")?])?;if !c.truth(left){c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hasUsagePage")?,U,&[c.get(v_device_63.get(),S("collections"))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_NOTIFY_USAGE_PAGE")?])?}else{left}});
}
Ok(U)
}
// callback @ 259
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_65=caps[0];
let v_resolve_67=Cell::new(U);
store(&v_resolve_67,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_67.get(),c.val(v_ms_65)])?)
}
// delay @ 258
fn v_delay_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_65=c.slot(U);
c.assign(v_ms_65,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_66,false,Some(this),&[v_ms_65])])?);
}
Ok(U)
}
// RedragonM719ProHidClient_constructor @ 315
fn v_RedragonM719ProHidClient_constructor_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_69=Cell::new(U);
store(&v_device_69,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_69.get())?};
let _={let obj=this;let key=S("model");c.set(obj,key,{let left=c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"compxModel")?,U,&[c.get(v_device_69.get(),S("productId"))?,{let left=c.get(v_device_69.get(),S("productName"))?;if left.nil(){S("")}else{left}}])?;if left.nil(){c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"M719_PRO_MODEL")?}else{left}})?};
}
Ok(U)
}
// RedragonM719ProHidClient_isSupported @ 322
fn v_RedragonM719ProHidClient_isSupported_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_71=Cell::new(U);
store(&v_device_71,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_71.get(),S("vendorId"))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(!c.truth(c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"compxModel")?,U,&[c.get(v_device_71.get(),S("productId"))?,{let left=c.get(v_device_71.get(),S("productName"))?;if left.nil(){S("")}else{left}}])?))){return Ok(B(false));}
return Ok({let left=c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hasCommandChannel")?,U,&[v_device_71.get()])?;if !c.truth(left){c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hasResponseChannel")?,U,&[v_device_71.get()])?}else{left}});
}
Ok(U)
}
// RedragonM719ProHidClient_supportScore @ 333
fn v_RedragonM719ProHidClient_supportScore_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_73=Cell::new(U);
store(&v_device_73,arg(args,0));
{
let v_score_74=Cell::new(U);
if c.truth(B(!c.truth(c.method(this,S("isSupported"),&[v_device_73.get()])?))){return Ok(D(0.0));}
store(&v_score_74,D(2.0));
if c.truth(c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hasCommandChannel")?,U,&[v_device_73.get()])?){let _={let old=v_score_74.get();let new=c.add(old,D(12.0));store(&v_score_74,new);new};}
if c.truth(c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hasResponseChannel")?,U,&[v_device_73.get()])?){let _={let old=v_score_74.get();let new=c.add(old,D(8.0));store(&v_score_74,new);new};}
if c.truth(B(c.eq(c.get(v_device_73.get(),S("productId"))?,'v_opt_75: {c.get({let optional=c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"compxModel")?,U,&[c.get(v_device_73.get(),S("productId"))?,{let left=c.get(v_device_73.get(),S("productName"))?;if left.nil(){S("")}else{left}}])?;if optional.nil(){break 'v_opt_75 U;}optional},S("wiredProductId"))?}))){let _={let old=v_score_74.get();let new=c.add(old,D(2.0));store(&v_score_74,new);new};}
return Ok(v_score_74.get());
}
Ok(U)
}
// RedragonM719ProHidClient_displayName @ 348
fn v_RedragonM719ProHidClient_displayName_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.method(this,S("isM913"),&[])?){c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"M913_DISPLAY_NAME")?}else{c.get(c.get(this,S("model"))?,S("name"))?}});
}
Ok(U)
}
// RedragonM719ProHidClient_deviceBrand @ 354
fn v_RedragonM719ProHidClient_deviceBrand_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.get(this,S("model"))?,S("brand"))?);
}
Ok(U)
}
// RedragonM719ProHidClient_isWireless @ 360
fn v_RedragonM719ProHidClient_isWireless_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(!c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.get(c.get(this,S("model"))?,S("wiredProductId"))?)));
}
Ok(U)
}
// RedragonM719ProHidClient_isM913 @ 363
fn v_RedragonM719ProHidClient_isM913_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"isM913Product")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?,{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if left.nil(){S("")}else{left}}])?);
}
Ok(U)
}
// RedragonM719ProHidClient_maxDpiStages @ 369
fn v_RedragonM719ProHidClient_maxDpiStages_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.get(c.get(this,S("model"))?,S("maxDpiStages"))?;if left.nil(){c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_DPI_STAGES")?}else{left}});
}
Ok(U)
}
// RedragonM719ProHidClient_getDpiOptions @ 372
fn v_RedragonM719ProHidClient_getDpiOptions_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_82=Vec::new();v_v_82.extend(c.items(c.get(c.get(this,S("model"))?,S("dpiOptions"))?)?);v_v_82}));
}
Ok(U)
}
// RedragonM719ProHidClient_getSupportedPollingRates @ 378
fn v_RedragonM719ProHidClient_getSupportedPollingRates_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_84=Vec::new();v_v_84.extend(c.items(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_POLLING_RATES")?)?);v_v_84}));
}
Ok(U)
}
// callback @ 395
fn v_callback_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_candidate_91=Cell::new(U);
store(&v_candidate_91,arg(args,0));
Ok({let left=B(c.eq(c.get(v_candidate_91.get(),S("vendorId"))?,c.get(c.get(this,S("device"))?,S("vendorId"))?));if c.truth(left){B(c.eq(c.get(v_candidate_91.get(),S("productId"))?,c.get(c.get(this,S("device"))?,S("productId"))?))}else{left}})
}
// callback @ 403
fn v_callback_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_c_97=Cell::new(U);
store(&v_c_97,arg(args,0));
Ok(B(c.eq(c.get(v_c_97.get(),S("productName"))?,c.get(c.get(this,S("device"))?,S("productName"))?)))
}
// callback @ 398
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pool_88=caps[0];
let v_predicate_93=Cell::new(U);
store(&v_predicate_93,arg(args,0));
{
let v_candidates_94=Cell::new(U);
if c.truth(c.call(v_predicate_93.get(),U,&[c.get(this,S("device"))?])?){return Ok(c.get(this,S("device"))?);}
store(&v_candidates_94,c.method(c.val(v_pool_88),S("filter"),&[v_predicate_93.get()])?);
if c.truth({let left=B(c.cmp(c.get(v_candidates_94.get(),S("length"))?,D(1.0))>0.0);if c.truth(left){c.get(c.get(this,S("device"))?,S("productName"))?}else{left}}){{
let v_sameName_95=Cell::new(U);
store(&v_sameName_95,c.method(v_candidates_94.get(),S("filter"),&[c.func(v_callback_96,false,Some(this),&[])])?);
if c.truth(B(c.cmp(c.get(v_sameName_95.get(),S("length"))?,D(0.0))>0.0)){let _={store(&v_candidates_94,v_sameName_95.get())};}
}}
if c.truth(B(c.cmp(c.get(v_candidates_94.get(),S("length"))?,D(1.0))>0.0)){{

let _={let obj=this;let key=S("ambiguousPeers");c.set(obj,key,B(true))?};
return Ok(Null);
}}
return Ok({let left=c.get(v_candidates_94.get(),D(0.0))?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// RedragonM719ProHidClient_bindPeers @ 387
fn v_RedragonM719ProHidClient_bindPeers_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_devices_86=Cell::new(U);
store(&v_devices_86,arg(args,0));
{
let v_peers_87=Cell::new(U);
let v_pool_88=c.slot(U);
let v_selectPeer_89=Cell::new(U);
let _={let obj=this;let key=S("ambiguousPeers");c.set(obj,key,B(false))?};
if c.truth({let left=c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hasCommandChannel")?,U,&[c.get(this,S("device"))?])?;if c.truth(left){c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hasResponseChannel")?,U,&[c.get(this,S("device"))?])?}else{left}}){{

let _={let obj=this;let key=S("cmdDevice");c.set(obj,key,c.get(this,S("device"))?)?};
let _={let obj=this;let key=S("notifyDevice");c.set(obj,key,c.get(this,S("device"))?)?};
let _={let obj=this;let key=S("channelsResolved");c.set(obj,key,B(true))?};
return Ok(U);
}}
store(&v_peers_87,c.method(v_devices_86.get(),S("filter"),&[c.func(v_callback_90,false,Some(this),&[])])?);
c.assign(v_pool_88,{if c.truth(B(c.cmp(c.get(v_peers_87.get(),S("length"))?,D(0.0))>0.0)){v_peers_87.get()}else{c.list(&[c.get(this,S("device"))?])}});
store(&v_selectPeer_89,c.func(v_callback_92,false,Some(this),&[v_pool_88]));
let _={let obj=this;let key=S("cmdDevice");c.set(obj,key,c.call(v_selectPeer_89.get(),U,&[c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hasCommandChannel")?])?)?};
let _={let obj=this;let key=S("notifyDevice");c.set(obj,key,c.call(v_selectPeer_89.get(),U,&[c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hasResponseChannel")?])?)?};
let _={let obj=this;let key=S("channelsResolved");c.set(obj,key,B(true))?};
}
Ok(U)
}
// callback @ 433
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.list(&[]))
}
// RedragonM719ProHidClient_open @ 420
fn v_RedragonM719ProHidClient_open_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_cmd_99=Cell::new(U);
let v_notify_100=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"RedragonM719ProHidClient")?,S("isSupported"),&[c.get(this,S("device"))?])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("model"))?,S("name"))?,S(" vendor configuration collection is not present on this HID interface.")])])?);
}}
if c.truth(B(!c.truth(c.get(this,S("channelsResolved"))?))){{

if c.truth({let left=c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hasCommandChannel")?,U,&[c.get(this,S("device"))?])?;if c.truth(left){c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hasResponseChannel")?,U,&[c.get(this,S("device"))?])?}else{left}}){{

let _={let obj=this;let key=S("cmdDevice");c.set(obj,key,c.get(this,S("device"))?)?};
let _={let obj=this;let key=S("notifyDevice");c.set(obj,key,c.get(this,S("device"))?)?};
let _={let obj=this;let key=S("ambiguousPeers");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("channelsResolved");c.set(obj,key,B(true))?};
}}else{{
let v_authorized_101=Cell::new(U);
store(&v_authorized_101,{if c.truth({let left=B(!c.eq(S(c.typeof_(c.global("navigator"))),S("undefined")));if c.truth(left){'v_opt_102: {c.get({let optional=c.get(c.global("navigator"),S("hid"))?;if optional.nil(){break 'v_opt_102 U;}optional},S("getDevices"))?}}else{left}}){c.wait(c.method(c.method(c.get(c.global("navigator"),S("hid"))?,S("getDevices"),&[])?,S("catch"),&[c.func(v_callback_103,false,Some(this),&[])])?)?}else{c.list(&[])}});
let _=c.method(this,S("bindPeers"),&[v_authorized_101.get()])?;
}}
}}
if c.truth(c.get(this,S("ambiguousPeers"))?){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Multiple "),c.get(c.get(this,S("model"))?,S("name"))?,S(" split HID interfaces are authorized; cannot unambiguously pair command (0xff02) and response (0xff01) collections.")])])?);
}}
store(&v_cmd_99,c.get(this,S("cmdDevice"))?);
if c.truth({let left=B(!c.truth(v_cmd_99.get()));if !c.truth(left){B(!c.truth(c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hasCommandChannel")?,U,&[v_cmd_99.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("model"))?,S("name"))?,S(" command collection (0xff02, feature report 8) is missing.")])])?);
}}
store(&v_notify_100,c.get(this,S("notifyDevice"))?);
if c.truth({let left=B(!c.truth(v_notify_100.get()));if !c.truth(left){B(!c.truth(c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hasResponseChannel")?,U,&[v_notify_100.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("model"))?,S("name"))?,S(" response collection (0xff01, input report 9) is missing.")])])?);
}}
if c.truth(B(!c.truth(c.get(v_cmd_99.get(),S("opened"))?))){let _=c.wait(c.method(v_cmd_99.get(),S("open"),&[])?)?;}
if c.truth({let left=B(!c.eq(v_notify_100.get(),v_cmd_99.get()));if c.truth(left){B(!c.truth(c.get(v_notify_100.get(),S("opened"))?))}else{left}}){let _=c.wait(c.method(v_notify_100.get(),S("open"),&[])?)?;}
let _=c.method(v_notify_100.get(),S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _=c.method(v_notify_100.get(),S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
if c.truth(B(!c.eq(c.get(this,S("device"))?,v_notify_100.get()))){{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
}}
}
Ok(U)
}
// callback @ 479
fn v_callback_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 467
fn v_callback_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_devices_106=Cell::new(U);
let _=c.method(this,S("failWaiter"),&[c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("model"))?,S("name"))?,S(" device was closed.")])])?])?;
let _={let obj=this;let key=S("notificationListener");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("handshakeCompleted");c.set(obj,key,B(false))?};
store(&v_devices_106,c.new_(c.global("Set"),&[c.list(&{let mut v_v_107=Vec::new();v_v_107.push(c.get(this,S("device"))?);v_v_107.extend(c.items({if c.truth(c.get(this,S("cmdDevice"))?){c.list(&[c.get(this,S("cmdDevice"))?])}else{c.list(&[])}})?);v_v_107.extend(c.items({if c.truth(c.get(this,S("notifyDevice"))?){c.list(&[c.get(this,S("notifyDevice"))?])}else{c.list(&[])}})?);v_v_107})])?);
{'v_loop_108: for elem in c.items(v_devices_106.get())?{c.step()?;let v_dev_109=Cell::new(U);store(&v_dev_109,elem);'v_loop_108_next: {{

let _=c.method(v_dev_109.get(),S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
if c.truth(c.get(v_dev_109.get(),S("opened"))?){let _=c.wait(c.method(c.method(v_dev_109.get(),S("close"),&[])?,S("catch"),&[c.func(v_callback_110,false,Some(this),&[])])?)?;}
}}}}
let _={let obj=this;let key=S("cmdDevice");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("notifyDevice");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("ambiguousPeers");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("channelsResolved");c.set(obj,key,B(false))?};
}
Ok(U)
}
// RedragonM719ProHidClient_close @ 465
fn v_RedragonM719ProHidClient_close_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(this,S("failWaiter"),&[c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("model"))?,S("name"))?,S(" device was closed.")])])?])?;
let _=c.wait(c.method(this,S("serialized"),&[c.func(v_callback_105,true,Some(this),&[])])?)?;
}
Ok(U)
}
// RedragonM719ProHidClient_startNotifications @ 490
fn v_RedragonM719ProHidClient_startNotifications_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_onChange_112=Cell::new(U);
store(&v_onChange_112,arg(args,0));
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _={let obj=this;let key=S("notificationListener");c.set(obj,key,{let left=v_onChange_112.get();if left.nil(){Null}else{left}})?};
return Ok(B(true));
}
Ok(U)
}
// callback @ 517
fn v_callback_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 499
fn v_callback_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_wireless_115=Cell::new(U);
let v_snapshot_116=Cell::new(U);
let v_battery_117=Cell::new(U);
let v_batteryPercent_118=Cell::new(U);
let v_batteryState_119=Cell::new(U);
let v_stageCount_120=Cell::new(U);
let v_activeStage_121=Cell::new(U);
let v_visibleStages_122=Cell::new(U);
let v_visibleColors_123=Cell::new(U);
let v_activeColorHex_124=Cell::new(U);
let v_mainLighting_125=Cell::new(U);
let v_dpiIndicatorLighting_126=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_wireless_115,c.method(this,S("isWireless"),&[])?);
if c.truth(v_wireless_115.get()){{
let v_online_127=Cell::new(U);
store(&v_online_127,c.wait(c.method(this,S("checkOnline"),&[])?)?);
if c.truth(B(!c.truth(v_online_127.get()))){{

return Ok(c.method(this,S("unreadyStatus"),&[c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"OFFLINE_NOTE")?])?);
}}
}}
let _=c.wait(c.method(this,S("ensureHandshake"),&[])?)?;
store(&v_snapshot_116,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_snapshot_116,c.wait(c.method(this,S("readHardwareSnapshot"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_128=Cell::new(U);store(&v_error_128,caught);{
let v_message_129=Cell::new(U);
store(&v_message_129,{if c.truth(B(c.is_a(v_error_128.get(),c.global("Error")))){c.get(v_error_128.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_128.get()])?}});
return Ok(Flow::Return(c.method(this,S("unreadyStatus"),&[v_message_129.get()])?));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_battery_117,c.wait(c.method(c.method(this,S("readBattery"),&[])?,S("catch"),&[c.func(v_callback_130,false,Some(this),&[])])?)?);
store(&v_batteryPercent_118,Null);
store(&v_batteryState_119,{if c.truth(v_wireless_115.get()){S("Unknown")}else{S("Charging")}});
if c.truth(v_battery_117.get()){{

let _={store(&v_batteryPercent_118,{if c.truth(c.method(this,S("isM913"),&[])?){c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(100.0),D(c.num(c.get(v_battery_117.get(),S("rawLevel"))?)*c.num(D(10.0)))])?])?}else{c.get(v_battery_117.get(),S("percent"))?}})};
if c.truth(v_wireless_115.get()){{

let _={store(&v_batteryState_119,{if c.truth(c.get(v_battery_117.get(),S("charging"))?){{if c.truth(B(c.cmp(v_batteryPercent_118.get(),D(100.0))>=0.0)){S("Full")}else{S("Charging")}}}else{S("Discharging")}})};
}}else{{

let _={store(&v_batteryState_119,{if c.truth(B(c.cmp(v_batteryPercent_118.get(),D(100.0))>=0.0)){S("Full")}else{S("Charging")}})};
}}
}}
store(&v_stageCount_120,c.get(v_snapshot_116.get(),S("stageCount"))?);
store(&v_activeStage_121,c.method(c.global("Math"),S("min"),&[c.get(v_snapshot_116.get(),S("activeStage"))?,D(c.num(v_stageCount_120.get())-c.num(D(1.0)))])?);
store(&v_visibleStages_122,c.method(c.get(v_snapshot_116.get(),S("stages"))?,S("slice"),&[D(0.0),v_stageCount_120.get()])?);
store(&v_visibleColors_123,c.method(c.method(c.get(v_snapshot_116.get(),S("stageColors"))?,S("slice"),&[D(0.0),v_stageCount_120.get()])?,S("map"),&[c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"rgbToHex")?])?);
store(&v_activeColorHex_124,{let left=c.get(v_visibleColors_123.get(),v_activeStage_121.get())?;if left.nil(){c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"rgbToHex")?,U,&[c.get(c.get(v_snapshot_116.get(),S("stageColors"))?,D(0.0))?])?}else{left}});
store(&v_mainLighting_125,{if c.truth(c.method(this,S("isM913"),&[])?){c.method(this,S("buildM913MainLighting"),&[c.get(v_snapshot_116.get(),S("rgb"))?])?}else{c.method(this,S("buildMainLighting"),&[c.get(v_snapshot_116.get(),S("rgb"))?])?}});
store(&v_dpiIndicatorLighting_126,c.method(this,S("buildDpiIndicatorLighting"),&[c.get(v_snapshot_116.get(),S("dpiLedMode"))?,v_activeColorHex_124.get()])?);
return Ok({let v_obj_131=c.obj(&[]);c.set(v_obj_131,S("brand"),c.get(c.get(this,S("model"))?,S("brand"))?)?;
c.set(v_obj_131,S("name"),c.method(this,S("displayName"),&[])?)?;
c.set(v_obj_131,S("ui"),c.obj(&[(S("family"),S("redragon")),
(S("defaultDisplayName"),c.method(this,S("displayName"),&[])?),
(S("settingsReady"),B(true)),
(S("valuesVerified"),B(!c.eq(c.get(v_snapshot_116.get(),S("dpiLedMode"))?,Null))),
(S("hideUnsupportedPollingRates"),B(true)),
(S("dpiStageEditor"),{if c.truth(c.method(this,S("isM913"),&[])?){c.obj(&[(S("maxStages"),c.get(this,S("maxDpiStages"))?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_DPI_MIN")?),
(S("maxDpi"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_DPI_MAX")?),
(S("stepDpi"),D(100.0))])}else{c.obj(&[(S("maxStages"),c.get(this,S("maxDpiStages"))?),
(S("countEditable"),B(true)),
(S("minDpi"),c.get(c.get(this,S("model"))?,S("dpiMin"))?),
(S("maxDpi"),c.get(c.get(this,S("model"))?,S("dpiMax"))?),
(S("stepDpi"),c.get(c.get(this,S("model"))?,S("dpiStep"))?)])}})]))?;
c.set(v_obj_131,S("batteryPercent"),v_batteryPercent_118.get())?;
c.set(v_obj_131,S("batteryState"),v_batteryState_119.get())?;
c.set(v_obj_131,S("dpi"),{let left={let left=c.get(v_visibleStages_122.get(),v_activeStage_121.get())?;if left.nil(){c.get(c.get(v_snapshot_116.get(),S("stages"))?,D(0.0))?}else{left}};if left.nil(){D(800.0)}else{left}})?;
c.set(v_obj_131,S("dpiStages"),v_visibleStages_122.get())?;
c.set(v_obj_131,S("dpiStageColors"),v_visibleColors_123.get())?;
c.set(v_obj_131,S("activeDpiStage"),v_activeStage_121.get())?;
c.set(v_obj_131,S("pollingRateHz"),c.get(v_snapshot_116.get(),S("pollingHz"))?)?;
c.set(v_obj_131,S("supportedPollingRates"),c.list(&{let mut v_v_132=Vec::new();v_v_132.extend(c.items(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_POLLING_RATES")?)?);v_v_132}))?;
c.set(v_obj_131,S("activeProfile"),Null)?;
c.set(v_obj_131,S("buttonMappings"),c.get(v_snapshot_116.get(),S("buttonMappings"))?)?;
c.set(v_obj_131,S("buttonOptions"),{if c.truth(c.method(this,S("isM913"),&[])?){c.list(&{let mut v_v_133=Vec::new();v_v_133.extend(c.items(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_BUTTON_ACTIONS")?)?);v_v_133.push(S("Macro"));v_v_133})}else{c.list(&{let mut v_v_134=Vec::new();v_v_134.extend(c.items(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_BUTTON_ACTIONS")?)?);v_v_134})}})?;
c.set(v_obj_131,S("fixedButtons"),c.get(v_snapshot_116.get(),S("fixedButtons"))?)?;
c.set(v_obj_131,S("connectionType"),{if c.truth(v_wireless_115.get()){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_131,S("connectionDetail"),{if c.truth(v_wireless_115.get()){S("2.4 GHz receiver")}else{S("USB")}})?;
c.set(v_obj_131,S("liftOffDistance"),c.get(v_snapshot_116.get(),S("liftOffDistance"))?)?;
c.copy(v_obj_131,{if c.truth(B(c.eq(c.get(c.get(this,S("model"))?,S("liftOffAddress"))?,U))){c.obj(&[])}else{c.obj(&[(S("supportedLiftOffDistances"),c.list(&{let mut v_v_135=Vec::new();v_v_135.extend(c.items(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"LIFT_OFF_LEVELS")?)?);v_v_135}))])}})?;
c.set(v_obj_131,S("lighting"),v_mainLighting_125.get())?;
c.set(v_obj_131,S("lightingZones"),{if c.truth({let left=c.method(this,S("isM913"),&[])?;if !c.truth(left){c.get(c.get(this,S("model"))?,S("mainLightingOnly"))?}else{left}}){c.list(&[v_mainLighting_125.get()])}else{c.list(&[v_mainLighting_125.get(),v_dpiIndicatorLighting_126.get()])}})?;
c.set(v_obj_131,S("firmware"),c.list(&[]))?;v_obj_131});
}
Ok(U)
}
// RedragonM719ProHidClient_readStatus @ 498
fn v_RedragonM719ProHidClient_readStatus_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_114,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 602
fn v_callback_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encoded_138=caps[0];
let v_hz_137=caps[1];


{
let v_readBack_140=Cell::new(U);
let _=c.wait(c.method(this,S("requireReady"),&[])?)?;
let _=c.wait(c.method(this,S("writeEeprom"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("pollingRate"))?,c.val(v_encoded_138)])?)?;
store(&v_readBack_140,c.wait(c.method(this,S("readEeprom"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("pollingRate"))?,D(2.0)])?)?);
if c.truth({let left=B(!c.eq(c.get(v_readBack_140.get(),D(0.0))?,c.get(c.val(v_encoded_138),D(0.0))?));if !c.truth(left){B(!c.eq(c.get(v_readBack_140.get(),D(1.0))?,c.get(c.val(v_encoded_138),D(1.0))?))}else{left}}){{
let v_confirmed_141=Cell::new(U);
store(&v_confirmed_141,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodePollingRate")?,U,&[v_readBack_140.get()])?);
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_141.get(),S(" Hz instead of "),c.val(v_hz_137),S(" Hz.")])])?);
}}
return Ok(c.val(v_hz_137));
}
Ok(U)
}
// RedragonM719ProHidClient_setPollingRate @ 600
fn v_RedragonM719ProHidClient_setPollingRate_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_137=c.slot(U);
c.assign(v_hz_137,arg(args,0));
{
let v_encoded_138=c.slot(U);
c.assign(v_encoded_138,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodePollingRate")?,U,&[c.val(v_hz_137)])?);
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_139,true,Some(this),&[v_encoded_138,v_hz_137])])?)?);
}
Ok(U)
}
// callback @ 623
fn v_callback_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_target_146=caps[0];


{
let v_activeStage_148=Cell::new(U);
let _=c.wait(c.method(this,S("requireReady"),&[])?)?;
store(&v_activeStage_148,c.wait(c.method(this,S("readActiveStageIndex"),&[])?)?);
return Ok(c.wait(c.method(this,S("writeStageDpi"),&[v_activeStage_148.get(),c.val(v_target_146)])?)?);
}
Ok(U)
}
// RedragonM719ProHidClient_setDpi @ 616
fn v_RedragonM719ProHidClient_setDpi_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_143=Cell::new(U);
store(&v_dpi_143,arg(args,0));
{
let v_min_144=Cell::new(U);
let v_max_145=Cell::new(U);
let v_target_146=c.slot(U);
store(&v_min_144,{if c.truth(c.method(this,S("isM913"),&[])?){c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_DPI_MIN")?}else{c.get(c.get(this,S("model"))?,S("dpiMin"))?}});
store(&v_max_145,{if c.truth(c.method(this,S("isM913"),&[])?){c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_DPI_MAX")?}else{c.get(c.get(this,S("model"))?,S("dpiMax"))?}});
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[v_dpi_143.get()])?));if !c.truth(left){B(c.cmp(v_dpi_143.get(),v_min_144.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_143.get(),v_max_145.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Redragon "),c.method(this,S("displayName"),&[])?,S(" DPI must be between "),v_min_144.get(),S(" and "),v_max_145.get(),S(".")])])?);
}}
c.assign(v_target_146,{if c.truth(c.method(this,S("isM913"),&[])?){c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM913NearestDpi")?,U,&[v_dpi_143.get()])?}else{c.method(c.get(this,S("model"))?,S("nearestDpi"),&[v_dpi_143.get()])?}});
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_147,true,Some(this),&[v_target_146])])?)?);
}
Ok(U)
}
// callback @ 642
fn v_callback_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_150=caps[0];
let v_target_154=caps[1];


{

let _=c.wait(c.method(this,S("requireReady"),&[])?)?;
return Ok(c.wait(c.method(this,S("writeStageDpi"),&[c.val(v_stage_150),c.val(v_target_154)])?)?);
}
Ok(U)
}
// RedragonM719ProHidClient_setDpiStageValue @ 632
fn v_RedragonM719ProHidClient_setDpiStageValue_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_150=c.slot(U);
let v_dpi_151=Cell::new(U);
c.assign(v_stage_150,arg(args,0));
store(&v_dpi_151,arg(args,1));
{
let v_min_152=Cell::new(U);
let v_max_153=Cell::new(U);
let v_target_154=c.slot(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_150)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_150),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_150),c.get(this,S("maxDpiStages"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" DPI stage must be 0–"),D(c.num(c.get(this,S("maxDpiStages"))?)-c.num(D(1.0))),S(".")])])?);
}}
store(&v_min_152,{if c.truth(c.method(this,S("isM913"),&[])?){c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_DPI_MIN")?}else{c.get(c.get(this,S("model"))?,S("dpiMin"))?}});
store(&v_max_153,{if c.truth(c.method(this,S("isM913"),&[])?){c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_DPI_MAX")?}else{c.get(c.get(this,S("model"))?,S("dpiMax"))?}});
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[v_dpi_151.get()])?));if !c.truth(left){B(c.cmp(v_dpi_151.get(),v_min_152.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_151.get(),v_max_153.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Redragon "),c.method(this,S("displayName"),&[])?,S(" DPI must be between "),v_min_152.get(),S(" and "),v_max_153.get(),S(".")])])?);
}}
c.assign(v_target_154,{if c.truth(c.method(this,S("isM913"),&[])?){c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM913NearestDpi")?,U,&[v_dpi_151.get()])?}else{c.method(c.get(this,S("model"))?,S("nearestDpi"),&[v_dpi_151.get()])?}});
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_155,true,Some(this),&[v_stage_150,v_target_154])])?)?);
}
Ok(U)
}
// callback @ 654
fn v_callback_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_157=caps[0];


{
let v_stageCount_159=Cell::new(U);
let v_confirmed_160=Cell::new(U);
let _=c.wait(c.method(this,S("requireReady"),&[])?)?;
store(&v_stageCount_159,c.wait(c.method(this,S("readStageCount"),&[])?)?);
if c.truth(B(c.cmp(c.val(v_stage_157),v_stageCount_159.get())>=0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Stage "),c.add(c.val(v_stage_157),D(1.0)),S(" is disabled (only "),v_stageCount_159.get(),S(" stages active).")])])?);
}}
let _=c.wait(c.method(this,S("writeEeprom"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("activeDpiStage"))?,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProPackScalar")?,U,&[c.val(v_stage_157)])?])?)?;
store(&v_confirmed_160,c.wait(c.method(this,S("readActiveStageIndex"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_160.get(),c.val(v_stage_157)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept DPI stage "),c.add(v_confirmed_160.get(),D(1.0)),S(" instead of "),c.add(c.val(v_stage_157),D(1.0)),S(".")])])?);
}}
return Ok(v_confirmed_160.get());
}
Ok(U)
}
// RedragonM719ProHidClient_setActiveDpiStage @ 650
fn v_RedragonM719ProHidClient_setActiveDpiStage_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_157=c.slot(U);
c.assign(v_stage_157,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_157)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_157),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_157),c.get(this,S("maxDpiStages"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" active DPI stage must be 0–"),D(c.num(c.get(this,S("maxDpiStages"))?)-c.num(D(1.0))),S(".")])])?);
}}
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_158,true,Some(this),&[v_stage_157])])?)?);
}
Ok(U)
}
// callback @ 676
fn v_callback_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_162=caps[0];


{
let v_currentActive_164=Cell::new(U);
let v_confirmed_165=Cell::new(U);
let _=c.wait(c.method(this,S("requireReady"),&[])?)?;
store(&v_currentActive_164,c.wait(c.method(this,S("readActiveStageIndex"),&[])?)?);
if c.truth(B(c.cmp(v_currentActive_164.get(),c.val(v_count_162))>=0.0)){{
let v_targetActive_166=Cell::new(U);
let v_confirmedActive_167=Cell::new(U);
store(&v_targetActive_166,D(c.num(c.val(v_count_162))-c.num(D(1.0))));
let _=c.wait(c.method(this,S("writeEeprom"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("activeDpiStage"))?,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProPackScalar")?,U,&[v_targetActive_166.get()])?])?)?;
store(&v_confirmedActive_167,c.wait(c.method(this,S("readActiveStageIndex"),&[])?)?);
if c.truth(B(!c.eq(v_confirmedActive_167.get(),v_targetActive_166.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept DPI stage "),c.add(v_confirmedActive_167.get(),D(1.0)),S(" instead of "),c.add(v_targetActive_166.get(),D(1.0)),S(".")])])?);
}}
}}
let _=c.wait(c.method(this,S("writeEeprom"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("dpiStageCount"))?,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProPackScalar")?,U,&[c.val(v_count_162)])?])?)?;
store(&v_confirmed_165,c.wait(c.method(this,S("readStageCount"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_165.get(),c.val(v_count_162)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_165.get(),S(" DPI stages instead of "),c.val(v_count_162),S(".")])])?);
}}
return Ok(v_confirmed_165.get());
}
Ok(U)
}
// RedragonM719ProHidClient_setDpiStageCount @ 672
fn v_RedragonM719ProHidClient_setDpiStageCount_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_162=c.slot(U);
c.assign(v_count_162,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_162)])?));if !c.truth(left){B(c.cmp(c.val(v_count_162),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_162),c.get(this,S("maxDpiStages"))?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" supports 1–"),c.get(this,S("maxDpiStages"))?,S(" DPI stages.")])])?);
}}
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_163,true,Some(this),&[v_count_162])])?)?);
}
Ok(U)
}
// callback @ 703
fn v_callback_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_170=caps[0];
let v_code_171=caps[1];
let v_value_169=caps[2];


{
let v_confirmed_173=Cell::new(U);
let _=c.wait(c.method(this,S("requireReady"),&[])?)?;
let _=c.wait(c.method(this,S("writeEeprom"),&[c.val(v_address_170),c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProPackScalar")?,U,&[c.val(v_code_171)])?])?)?;
store(&v_confirmed_173,c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"decodeLiftOff")?,U,&[c.wait(c.method(this,S("readEeprom"),&[c.val(v_address_170),D(2.0)])?)?])?);
if c.truth(B(!c.eq(v_confirmed_173.get(),c.val(v_value_169)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not keep the lift-off distance.")])?);}
return Ok(v_confirmed_173.get());
}
Ok(U)
}
// RedragonM719ProHidClient_setLiftOffDistance @ 696
fn v_RedragonM719ProHidClient_setLiftOffDistance_168(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_169=c.slot(U);
c.assign(v_value_169,arg(args,0));
{
let v_address_170=c.slot(U);
let v_code_171=c.slot(U);
c.assign(v_address_170,c.get(c.get(this,S("model"))?,S("liftOffAddress"))?);
if c.truth(B(c.eq(c.val(v_address_170),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" has no configurable lift-off distance.")])])?);}
c.assign(v_code_171,c.add(c.method(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"LIFT_OFF_LEVELS")?,S("indexOf"),&[c.val(v_value_169)])?,D(1.0)));
if c.truth(B(c.eq(c.val(v_code_171),D(0.0)))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" lift-off distance must be 1 mm or 2 mm.")])])?);}
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_172,true,Some(this),&[v_address_170,v_code_171,v_value_169])])?)?);
}
Ok(U)
}
// callback @ 716
fn v_callback_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("requireReady"),&[])?)?;
let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeCommand")?,U,&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND")?,S("commit"))?])?])?)?;
let _={let obj=this;let key=S("handshakeCompleted");c.set(obj,key,B(false))?};
}
Ok(U)
}
// RedragonM719ProHidClient_factoryReset @ 713
fn v_RedragonM719ProHidClient_factoryReset_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("model"))?,S("factoryReset"))?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" does not support factory reset.")])])?);}
let _=c.wait(c.method(this,S("serialized"),&[c.func(v_callback_175,true,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 732
fn v_callback_181(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_177=caps[0];
let v_rgb_179=caps[1];
let v_expectedHex_180=caps[2];


{
let v_address_182=Cell::new(U);
let v_readBack_183=Cell::new(U);
let v_confirmedHex_184=Cell::new(U);
let _=c.wait(c.method(this,S("requireReady"),&[])?)?;
store(&v_address_182,c.add(c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("dpiColors"))?,D(c.num(c.val(v_stage_177))*c.num(D(4.0)))));
let _=c.wait(c.method(this,S("writeEeprom"),&[v_address_182.get(),c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeDpiStageColor")?,U,&[c.val(v_rgb_179)])?])?)?;
store(&v_readBack_183,c.wait(c.method(this,S("readEeprom"),&[v_address_182.get(),D(4.0)])?)?);
store(&v_confirmedHex_184,c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"rgbToHex")?,U,&[c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodeDpiStageColor")?,U,&[v_readBack_183.get()])?])?);
if c.truth(B(!c.eq(v_confirmedHex_184.get(),c.val(v_expectedHex_180)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept stage "),c.add(c.val(v_stage_177),D(1.0)),S(" colour "),v_confirmedHex_184.get(),S(" instead of "),c.val(v_expectedHex_180),S(".")])])?);
}}
return Ok(v_confirmedHex_184.get());
}
Ok(U)
}
// RedragonM719ProHidClient_setDpiStageColor @ 726
fn v_RedragonM719ProHidClient_setDpiStageColor_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_177=c.slot(U);
let v_color_178=Cell::new(U);
c.assign(v_stage_177,arg(args,0));
store(&v_color_178,arg(args,1));
{
let v_rgb_179=c.slot(U);
let v_expectedHex_180=c.slot(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_177)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_177),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_177),c.get(this,S("maxDpiStages"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" DPI stage must be 0–"),D(c.num(c.get(this,S("maxDpiStages"))?)-c.num(D(1.0))),S(".")])])?);
}}
c.assign(v_rgb_179,c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hexToRgb")?,U,&[v_color_178.get()])?);
c.assign(v_expectedHex_180,c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"rgbToHex")?,U,&[c.val(v_rgb_179)])?);
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_181,true,Some(this),&[v_stage_177,v_rgb_179,v_expectedHex_180])])?)?);
}
Ok(U)
}
// callback @ 753
fn v_callback_187(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_186=caps[0];


{
let v_activeStage_188=Cell::new(U);
let v_readBack_189=Cell::new(U);
let v_confirmed_190=Cell::new(U);
let _=c.wait(c.method(this,S("requireReady"),&[])?)?;
store(&v_activeStage_188,c.wait(c.method(this,S("readActiveStageIndex"),&[])?)?);
let _=c.wait(c.method(this,S("writeEeprom"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("dpiLedEffect"))?,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeDpiLedEffect")?,U,&[c.val(v_mode_186),v_activeStage_188.get()])?])?)?;
store(&v_readBack_189,c.wait(c.method(this,S("readEeprom"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("dpiLedEffect"))?,D(2.0)])?)?);
store(&v_confirmed_190,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodeDpiLedEffect")?,U,&[v_readBack_189.get()])?);
if c.truth(B(!c.eq(v_confirmed_190.get(),c.val(v_mode_186)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept DPI indicator mode "),v_confirmed_190.get(),S(" instead of "),c.val(v_mode_186),S(".")])])?);
}}
return Ok(v_confirmed_190.get());
}
Ok(U)
}
// RedragonM719ProHidClient_setDpiIndicatorMode @ 747
fn v_RedragonM719ProHidClient_setDpiIndicatorMode_185(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_186=c.slot(U);
c.assign(v_mode_186,arg(args,0));
{

if c.truth({let left={let left=B(!c.eq(c.val(v_mode_186),D(0.0)));if c.truth(left){B(!c.eq(c.val(v_mode_186),D(1.0)))}else{left}};if c.truth(left){B(!c.eq(c.val(v_mode_186),D(2.0)))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" DPI indicator mode must be 0, 1, or 2.")])])?);
}}
if c.truth({let left=c.method(this,S("isM913"),&[])?;if !c.truth(left){c.get(c.get(this,S("model"))?,S("mainLightingOnly"))?}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" has no configurable DPI-indicator LED mode.")])])?);}
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_187,true,Some(this),&[v_mode_186])])?)?);
}
Ok(U)
}
// callback @ 780
fn v_callback_196(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_values_197=Cell::new(U);
store(&v_values_197,arg(args,0));
{
let v_sum_198=Cell::new(U);
store(&v_sum_198,D(0.0));
{let v_i_200=Cell::new(U);store(&v_i_200,D(0.0));'v_loop_199: while c.truth(B(c.cmp(v_i_200.get(),c.get(v_values_197.get(),S("length"))?)<0.0)){c.step()?;'v_loop_199_next: {let _={store(&v_sum_198,D((c.int(c.add(v_sum_198.get(),{let left=c.get(v_values_197.get(),v_i_200.get())?;if left.nil(){D(0.0)}else{left}}))&c.int(D(255.0)))as f64))};}let _={let old=v_i_200.get();let new=c.add(old,D(1.0));store(&v_i_200,new);new};}}
return Ok(D((c.int(D(c.num(D(85.0))-c.num(v_sum_198.get())))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// callback @ 786
fn v_callback_201(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_202=Cell::new(U);
let v_min_203=Cell::new(U);
let v_max_204=Cell::new(U);
let v_fallback_205=Cell::new(U);
store(&v_value_202,arg(args,0));
store(&v_min_203,arg(args,1));
store(&v_max_204,arg(args,2));
let v_v_206=arg(args,3);store(&v_fallback_205,if v_v_206.undef(){v_min_203.get()}else{v_v_206});
{
let v_safe_207=Cell::new(U);
store(&v_safe_207,{if c.truth(c.method(c.global("Number"),S("isFinite"),&[v_value_202.get()])?){v_value_202.get()}else{v_fallback_205.get()}});
return Ok(c.method(c.global("Math"),S("max"),&[v_min_203.get(),c.method(c.global("Math"),S("min"),&[v_max_204.get(),c.method(c.global("Math"),S("round"),&[v_safe_207.get()])?])?])?);
}
Ok(U)
}
// callback @ 790
fn v_callback_208(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_clampInt_195=caps[0];
let v_lighting_192=caps[1];
let v_mode_193=caps[2];
let v_checksum_194=caps[3];


{
let v_currentRaw_209=Cell::new(U);
let v_currentSpeed_210=Cell::new(U);
let v_currentColor_211=Cell::new(U);
let v_currentBrightness_212=Cell::new(U);
let v_color_213=Cell::new(U);
let v_brightnessPercent_214=Cell::new(U);
let v_hardwareBrightness_215=Cell::new(U);
let v_speed_216=Cell::new(U);
let v_outputColor_217=Cell::new(U);
let v_effect_218=Cell::new(U);
let v_record_219=Cell::new(U);
let v_readBack_220=Cell::new(U);
let v_verifiedSpeed_221=Cell::new(U);
let _=c.wait(c.method(this,S("requireReady"),&[])?)?;
store(&v_currentRaw_209,c.wait(c.method(this,S("readEeprom"),&[D(84.0),D(8.0)])?)?);
store(&v_currentSpeed_210,c.wait(c.method(this,S("readEeprom"),&[D(92.0),D(1.0)])?)?);
store(&v_currentColor_211,c.obj(&[(S("r"),D((c.int({let left=c.get(v_currentRaw_209.get(),D(0.0))?;if left.nil(){D(255.0)}else{left}})&c.int(D(255.0)))as f64)),
(S("g"),D((c.int({let left=c.get(v_currentRaw_209.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64)),
(S("b"),D((c.int({let left=c.get(v_currentRaw_209.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64))]));
store(&v_currentBrightness_212,c.call(c.val(v_clampInt_195),U,&[D(c.num({let left=c.get(v_currentRaw_209.get(),D(6.0))?;if left.nil(){D(255.0)}else{left}})/c.num(D(2.55))),D(1.0),D(100.0),D(100.0)])?);
store(&v_color_213,{if c.truth(c.get(c.val(v_lighting_192),S("color"))?){c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hexToRgb")?,U,&[c.get(c.val(v_lighting_192),S("color"))?])?}else{v_currentColor_211.get()}});
store(&v_brightnessPercent_214,c.call(c.val(v_clampInt_195),U,&[{let left=c.get(c.val(v_lighting_192),S("brightness"))?;if left.nil(){v_currentBrightness_212.get()}else{left}},D(1.0),D(100.0),v_currentBrightness_212.get()])?);
store(&v_hardwareBrightness_215,c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[D(255.0),c.method(c.global("Math"),S("round"),&[D(c.num(v_brightnessPercent_214.get())*c.num(D(2.55)))])?])?])?);
store(&v_speed_216,c.call(c.val(v_clampInt_195),U,&[{let left=c.get(c.val(v_lighting_192),S("speed"))?;if left.nil(){{let left=c.get(v_currentSpeed_210.get(),D(0.0))?;if !c.truth(left){D(3.0)}else{left}}}else{left}},D(1.0),D(5.0),{let left=c.get(v_currentSpeed_210.get(),D(0.0))?;if !c.truth(left){D(3.0)}else{left}}])?);
if c.truth(B(c.eq(c.val(v_mode_193),S("Off")))){{
let v_record_222=Cell::new(U);
let v_readBack_223=Cell::new(U);
store(&v_record_222,c.new_(c.global("Uint8Array"),&[c.list(&[D(0.0),D(85.0)])])?);
let _=c.wait(c.method(this,S("writeEeprom"),&[D(88.0),v_record_222.get()])?)?;
store(&v_readBack_223,c.wait(c.method(this,S("readEeprom"),&[D(88.0),D(2.0)])?)?);
if c.truth({let left=B(!c.eq(c.get(v_readBack_223.get(),D(0.0))?,D(0.0)));if !c.truth(left){B(!c.eq(c.get(v_readBack_223.get(),D(1.0))?,D(85.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the requested lighting off state.")])?);
}}
return Ok(c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"m913Lighting")?,U,&[c.val(v_mode_193),c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"rgbToHex")?,U,&[v_color_213.get()])?,v_speed_216.get(),v_brightnessPercent_214.get()])?);
}}
store(&v_outputColor_217,{if c.truth(B(c.eq(c.val(v_mode_193),S("Neon")))){c.obj(&[(S("r"),D(255.0)),
(S("g"),D(0.0)),
(S("b"),D(255.0))])}else{v_color_213.get()}});
store(&v_effect_218,{if c.truth(B(c.eq(c.val(v_mode_193),S("Breathing single")))){D(2.0)}else{{if c.truth(B(c.eq(c.val(v_mode_193),S("Neon")))){D(3.0)}else{D(1.0)}}}});
store(&v_record_219,c.new_(c.global("Uint8Array"),&[c.list(&[c.get(v_outputColor_217.get(),S("r"))?,c.get(v_outputColor_217.get(),S("g"))?,c.get(v_outputColor_217.get(),S("b"))?,D(0.0),v_effect_218.get(),D(0.0),v_hardwareBrightness_215.get(),D(0.0)])])?);
let _={let obj=v_record_219.get();let key=D(3.0);c.set(obj,key,c.call(c.val(v_checksum_194),U,&[c.method(v_record_219.get(),S("subarray"),&[D(0.0),D(3.0)])?])?)?};
let _={let obj=v_record_219.get();let key=D(5.0);c.set(obj,key,c.call(c.val(v_checksum_194),U,&[c.method(v_record_219.get(),S("subarray"),&[D(4.0),D(5.0)])?])?)?};
let _={let obj=v_record_219.get();let key=D(7.0);c.set(obj,key,c.call(c.val(v_checksum_194),U,&[c.method(v_record_219.get(),S("subarray"),&[D(6.0),D(7.0)])?])?)?};
let _=c.wait(c.method(this,S("writeEeprom"),&[D(84.0),v_record_219.get()])?)?;
let _={let obj=this;let key=S("lastRgbColor");c.set(obj,key,c.obj(&[(S("r"),c.get(v_outputColor_217.get(),S("r"))?),
(S("g"),c.get(v_outputColor_217.get(),S("g"))?),
(S("b"),c.get(v_outputColor_217.get(),S("b"))?)]))?};
store(&v_readBack_220,c.wait(c.method(this,S("readEeprom"),&[D(84.0),D(8.0)])?)?);
{let v_i_225=Cell::new(U);store(&v_i_225,D(0.0));'v_loop_224: while c.truth(B(c.cmp(v_i_225.get(),c.get(v_record_219.get(),S("length"))?)<0.0)){c.step()?;'v_loop_224_next: {{

if c.truth(B(!c.eq(c.get(v_readBack_220.get(),v_i_225.get())?,c.get(v_record_219.get(),v_i_225.get())?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm the requested lighting record byte "),v_i_225.get(),S(".")])])?);
}}
}}let _={let old=v_i_225.get();let new=c.add(old,D(1.0));store(&v_i_225,new);new};}}
store(&v_verifiedSpeed_221,v_speed_216.get());
if c.truth(B(!c.eq(v_effect_218.get(),D(1.0)))){{
let v_speedRecord_226=Cell::new(U);
let v_speedBack_227=Cell::new(U);
store(&v_speedRecord_226,c.new_(c.global("Uint8Array"),&[c.list(&[v_speed_216.get(),c.call(c.val(v_checksum_194),U,&[c.list(&[v_speed_216.get()])])?])])?);
let _=c.wait(c.method(this,S("writeEeprom"),&[D(92.0),v_speedRecord_226.get()])?)?;
store(&v_speedBack_227,c.wait(c.method(this,S("readEeprom"),&[D(92.0),D(2.0)])?)?);
if c.truth({let left=B(!c.eq(c.get(v_speedBack_227.get(),D(0.0))?,c.get(v_speedRecord_226.get(),D(0.0))?));if !c.truth(left){B(!c.eq(c.get(v_speedBack_227.get(),D(1.0))?,c.get(v_speedRecord_226.get(),D(1.0))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the requested lighting speed.")])?);
}}
let _={store(&v_verifiedSpeed_221,{let left=c.get(v_speedBack_227.get(),D(0.0))?;if left.nil(){v_speed_216.get()}else{left}})};
}}
return Ok(c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"m913Lighting")?,U,&[c.val(v_mode_193),c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"rgbToHex")?,U,&[v_outputColor_217.get()])?,v_verifiedSpeed_221.get(),c.method(c.global("Math"),S("round"),&[D(c.num({let left=c.get(v_readBack_220.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}})/c.num(D(2.55)))])?])?);
}
Ok(U)
}
// RedragonM719ProHidClient_setM913Lighting @ 765
fn v_RedragonM719ProHidClient_setM913Lighting_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_192=c.slot(U);
c.assign(v_lighting_192,arg(args,0));
{
let v_mode_193=c.slot(U);
let v_checksum_194=c.slot(U);
let v_clampInt_195=c.slot(U);
if c.truth(B(c.eq(c.get(c.val(v_lighting_192),S("zone"))?,S("DPI indicator")))){{

return Ok(c.method(this,S("buildDpiIndicatorLighting"),&[{if c.truth(B(c.eq(c.get(c.val(v_lighting_192),S("mode"))?,S("Static")))){D(1.0)}else{{if c.truth(B(c.eq(c.get(c.val(v_lighting_192),S("mode"))?,S("Breathing single")))){D(2.0)}else{D(0.0)}}}},{let left=c.get(c.val(v_lighting_192),S("color"))?;if left.nil(){S("#ff0000")}else{left}}])?);
}}
if c.truth({let left=c.get(c.val(v_lighting_192),S("zone"))?;if c.truth(left){B(!c.eq(c.get(c.val(v_lighting_192),S("zone"))?,S("Mouse")))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown Redragon Impact Elite lighting zone: "),c.get(c.val(v_lighting_192),S("zone"))?,S(".")])])?);
}}
c.assign(v_mode_193,c.get(c.val(v_lighting_192),S("mode"))?);
if c.truth({let left=B(c.loose(c.val(v_mode_193),Null));if !c.truth(left){B(!c.truth(c.method(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"MAIN_LIGHTING_MODES")?,S("includes"),&[c.val(v_mode_193)])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Redragon Impact Elite lighting mode: "),c.call(c.global("String"),U,&[c.val(v_mode_193)])?,S(".")])])?);
}}
c.assign(v_checksum_194,c.func(v_callback_196,false,Some(this),&[]));
c.assign(v_clampInt_195,c.func(v_callback_201,false,Some(this),&[]));
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_208,true,Some(this),&[v_clampInt_195,v_lighting_192,v_mode_193,v_checksum_194])])?)?);
}
Ok(U)
}
// callback @ 847
fn v_callback_233(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_232=caps[0];


{
let v_activeStage_234=Cell::new(U);
let v_readBack_235=Cell::new(U);
let v_confirmed_236=Cell::new(U);
let v_stageColorRaw_237=Cell::new(U);
let v_activeStageColorHex_238=Cell::new(U);
let _=c.wait(c.method(this,S("requireReady"),&[])?)?;
store(&v_activeStage_234,c.wait(c.method(this,S("readActiveStageIndex"),&[])?)?);
let _=c.wait(c.method(this,S("writeEeprom"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("dpiLedEffect"))?,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeDpiLedEffect")?,U,&[c.val(v_code_232),v_activeStage_234.get()])?])?)?;
store(&v_readBack_235,c.wait(c.method(this,S("readEeprom"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("dpiLedEffect"))?,D(2.0)])?)?);
store(&v_confirmed_236,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodeDpiLedEffect")?,U,&[v_readBack_235.get()])?);
if c.truth(B(!c.eq(v_confirmed_236.get(),c.val(v_code_232)))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the requested DPI indicator effect.")])?);
}}
store(&v_stageColorRaw_237,c.wait(c.method(this,S("readEeprom"),&[c.add(c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("dpiColors"))?,D(c.num(v_activeStage_234.get())*c.num(D(4.0)))),D(4.0)])?)?);
store(&v_activeStageColorHex_238,c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"rgbToHex")?,U,&[c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodeDpiStageColor")?,U,&[v_stageColorRaw_237.get()])?])?);
return Ok(c.method(this,S("buildDpiIndicatorLighting"),&[v_confirmed_236.get(),v_activeStageColorHex_238.get()])?);
}
Ok(U)
}
// callback @ 866
fn v_callback_239(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_explicitColor_231=caps[0];
let v_lighting_229=caps[1];
let v_effect_230=caps[2];


{
let v_currentRaw_240=Cell::new(U);
let v_current_241=Cell::new(U);
let v_color_242=Cell::new(U);
let v_speed_243=Cell::new(U);
let v_brightnessPercent_244=Cell::new(U);
let v_brightnessLevel_245=Cell::new(U);
let v_encoded_246=Cell::new(U);
let v_readBack_247=Cell::new(U);
let v_confirmed_248=Cell::new(U);
let _=c.wait(c.method(this,S("requireReady"),&[])?)?;
store(&v_currentRaw_240,c.wait(c.method(this,S("readEeprom"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("rgbLighting"))?,D(7.0)])?)?);
store(&v_current_241,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodeRgbLighting")?,U,&[v_currentRaw_240.get()])?);
let _={let obj=this;let key=S("lastRgbColor");c.set(obj,key,c.get(v_current_241.get(),S("color"))?)?};
if c.truth(B(!c.eq(c.get(v_current_241.get(),S("effect"))?,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("off"))?))){{

let _={let obj=this;let key=S("lastRgbSpeed");c.set(obj,key,c.get(v_current_241.get(),S("speed"))?)?};
let _={let obj=this;let key=S("lastRgbBrightness");c.set(obj,key,c.get(v_current_241.get(),S("brightness"))?)?};
}}
store(&v_color_242,{let left=c.val(v_explicitColor_231);if left.nil(){c.get(this,S("lastRgbColor"))?}else{left}});
store(&v_speed_243,{if c.truth(B(!c.loose(c.get(c.val(v_lighting_229),S("speed"))?,Null))){c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[D(10.0),c.method(c.global("Math"),S("round"),&[c.get(c.val(v_lighting_229),S("speed"))?])?])?])?}else{c.get(this,S("lastRgbSpeed"))?}});
store(&v_brightnessPercent_244,{if c.truth(B(!c.loose(c.get(c.val(v_lighting_229),S("brightness"))?,Null))){c.method(c.global("Math"),S("max"),&[D(10.0),c.method(c.global("Math"),S("min"),&[D(100.0),D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(c.get(c.val(v_lighting_229),S("brightness"))?)/c.num(D(10.0)))])?)*c.num(D(10.0)))])?])?}else{D(c.num(c.get(this,S("lastRgbBrightness"))?)*c.num(D(10.0)))}});
store(&v_brightnessLevel_245,c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[D(10.0),c.method(c.global("Math"),S("round"),&[D(c.num(v_brightnessPercent_244.get())/c.num(D(10.0)))])?])?])?);
let _={let obj=this;let key=S("lastRgbColor");c.set(obj,key,v_color_242.get())?};
let _={let obj=this;let key=S("lastRgbSpeed");c.set(obj,key,v_speed_243.get())?};
let _={let obj=this;let key=S("lastRgbBrightness");c.set(obj,key,v_brightnessLevel_245.get())?};
store(&v_encoded_246,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeRgbLighting")?,U,&[c.obj(&[(S("effect"),c.val(v_effect_230)),
(S("color"),v_color_242.get()),
(S("speed"),v_speed_243.get()),
(S("brightness"),v_brightnessLevel_245.get())])])?);
let _=c.wait(c.method(this,S("writeEeprom"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("rgbLighting"))?,v_encoded_246.get()])?)?;
store(&v_readBack_247,c.wait(c.method(this,S("readEeprom"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("rgbLighting"))?,D(7.0)])?)?);
store(&v_confirmed_248,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodeRgbLighting")?,U,&[v_readBack_247.get()])?);
if c.truth(B(!c.eq(c.get(v_confirmed_248.get(),S("effect"))?,c.val(v_effect_230)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept lighting mode "),c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"effectToMode")?,U,&[c.get(v_confirmed_248.get(),S("effect"))?])?,S(" instead of "),c.get(c.val(v_lighting_229),S("mode"))?,S(".")])])?);
}}
return Ok(c.method(this,S("buildMainLighting"),&[v_confirmed_248.get()])?);
}
Ok(U)
}
// RedragonM719ProHidClient_setLighting @ 842
fn v_RedragonM719ProHidClient_setLighting_228(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_229=c.slot(U);
c.assign(v_lighting_229,arg(args,0));
{
let v_effect_230=c.slot(U);
let v_explicitColor_231=c.slot(U);
if c.truth(c.method(this,S("isM913"),&[])?){return Ok(c.wait(c.method(this,S("setM913Lighting"),&[c.val(v_lighting_229)])?)?);}
if c.truth(B(c.eq(c.get(c.val(v_lighting_229),S("zone"))?,S("DPI indicator")))){{
let v_code_232=c.slot(U);
c.assign(v_code_232,c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"modeToDpiLedCode")?,U,&[c.get(c.val(v_lighting_229),S("mode"))?])?);
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_233,true,Some(this),&[v_code_232])])?)?);
}}
if c.truth({let left=c.get(c.val(v_lighting_229),S("zone"))?;if c.truth(left){B(!c.eq(c.get(c.val(v_lighting_229),S("zone"))?,S("Mouse")))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown "),c.get(c.get(this,S("model"))?,S("name"))?,S(" lighting zone: "),c.get(c.val(v_lighting_229),S("zone"))?,S(".")])])?);
}}
c.assign(v_effect_230,c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"modeToEffect")?,U,&[c.get(c.val(v_lighting_229),S("mode"))?])?);
c.assign(v_explicitColor_231,{if c.truth(c.get(c.val(v_lighting_229),S("color"))?){c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"hexToRgb")?,U,&[c.get(c.val(v_lighting_229),S("color"))?])?}else{Null}});
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_239,true,Some(this),&[v_explicitColor_231,v_lighting_229,v_effect_230])])?)?);
}
Ok(U)
}
// callback @ 906
fn v_callback_255(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_250=caps[0];
let v_candidate_256=Cell::new(U);
store(&v_candidate_256,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_256.get(),S("label"))?,c.val(v_button_250))))
}
// callback @ 912
fn v_callback_257(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_macroSlot_253=caps[0];
let v_entry_252=caps[1];
let v_button_250=caps[2];
let v_macroNumbered_254=caps[3];
let v_action_251=caps[4];


{
let v_encoded_258=Cell::new(U);
let v_currentButtons_259=Cell::new(U);
let v_nextMappings_260=Cell::new(U);
let v_pairBaseSlot_261=Cell::new(U);
let v_pairAddress_262=Cell::new(U);
let v_pairChunk_263=Cell::new(U);
let v_inPairOffset_264=Cell::new(U);
let v_confirmedChunk_265=Cell::new(U);
let _=c.wait(c.method(this,S("requireReady"),&[])?)?;
store(&v_encoded_258,U);
if c.truth(c.val(v_macroSlot_253)){{
let v_slot_266=Cell::new(U);
let v_existing_267=Cell::new(U);
let v_repeat_268=Cell::new(U);
store(&v_slot_266,{if c.truth(c.get(c.val(v_macroSlot_253),D(1.0))?){D(c.num(c.call(c.global("Number"),U,&[c.get(c.val(v_macroSlot_253),D(1.0))?])?)-c.num(D(1.0)))}else{c.get(c.val(v_entry_252),S("slot"))?}});
if c.truth(B(!c.eq(v_slot_266.get(),c.get(c.val(v_entry_252),S("slot"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("M913 "),c.val(v_button_250),S(" can only bind its own macro region.")])])?);
}}
store(&v_existing_267,c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913DecodeMacroAction")?,U,&[c.wait(c.method(this,S("readEeprom"),&[c.get(c.val(v_entry_252),S("offset"))?,D(4.0)])?)?])?);
store(&v_repeat_268,{if c.truth({let left=v_existing_267.get();if c.truth(left){B(c.eq(c.get(v_existing_267.get(),S("slot"))?,v_slot_266.get()))}else{left}}){c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913MacroRepeatFromCode")?,U,&[c.get(v_existing_267.get(),S("repeat"))?])?}else{D(1.0)}});
let _={store(&v_encoded_258,c.obj(&[(S("slotBytes"),c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913EncodeMacroAction")?,U,&[v_slot_266.get(),v_repeat_268.get()])?)]))};
}}else{if c.truth(c.val(v_macroNumbered_254)){{
let v_slot_269=Cell::new(U);
let v_existing_270=Cell::new(U);
store(&v_slot_269,D(c.num(c.call(c.global("Number"),U,&[c.get(c.val(v_macroNumbered_254),D(1.0))?])?)-c.num(D(1.0))));
store(&v_existing_270,c.wait(c.method(this,S("readEeprom"),&[c.get(c.val(v_entry_252),S("offset"))?,D(4.0)])?)?);
if c.truth({let left=B(!c.eq(c.get(v_existing_270.get(),D(0.0))?,D(6.0)));if !c.truth(left){B(!c.eq({let left=c.get(v_existing_270.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},v_slot_269.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Cannot create "),c.val(v_button_250),S(" macro binding "),c.val(v_action_251),S("; only reselect an existing macro on this model.")])])?);
}}
let _={store(&v_encoded_258,c.obj(&[(S("slotBytes"),c.method(c.global("Uint8Array"),S("from"),&[v_existing_270.get()])?)]))};
}}else{{

let _={store(&v_encoded_258,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeButtonAction")?,U,&[c.val(v_action_251)])?)};
}}}
store(&v_currentButtons_259,c.wait(c.method(this,S("readButtons"),&[])?)?);
store(&v_nextMappings_260,{let v_obj_271=c.obj(&[]);c.copy(v_obj_271,c.get(v_currentButtons_259.get(),S("buttonMappings"))?)?;
c.set(v_obj_271,c.val(v_button_250),c.val(v_action_251))?;v_obj_271});
if c.truth(B(!c.truth(c.method(c.method(c.global("Object"),S("values"),&[v_nextMappings_260.get()])?,S("includes"),&[S("Left click")])?))){{

return Err(c.new_(c.global("Error"),&[S("Keep Left click on at least one button before reassigning this one.")])?);
}}
if c.truth(c.get(v_encoded_258.get(),S("comboPayload"))?){{
let v_comboAddress_272=Cell::new(U);
store(&v_comboAddress_272,c.add(c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("comboBase"))?,D(c.num(c.get(c.val(v_entry_252),S("slot"))?)*c.num(c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("comboSlotStride"))?))));
let _=c.wait(c.method(this,S("writeEeprom"),&[v_comboAddress_272.get(),c.get(v_encoded_258.get(),S("comboPayload"))?])?)?;
}}
store(&v_pairBaseSlot_261,D((c.int(c.get(c.val(v_entry_252),S("slot"))?)&c.int(D((!c.int(D(1.0)))as f64)))as f64));
store(&v_pairAddress_262,c.add(c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("buttonMatrix"))?,D(c.num(v_pairBaseSlot_261.get())*c.num(D(4.0)))));
store(&v_pairChunk_263,c.wait(c.method(this,S("readEeprom"),&[v_pairAddress_262.get(),D(8.0)])?)?);
store(&v_inPairOffset_264,D(c.num(D((c.int(c.get(c.val(v_entry_252),S("slot"))?)&c.int(D(1.0)))as f64))*c.num(D(4.0))));
let _=c.method(v_pairChunk_263.get(),S("set"),&[c.get(v_encoded_258.get(),S("slotBytes"))?,v_inPairOffset_264.get()])?;
let _=c.wait(c.method(this,S("writeEeprom"),&[v_pairAddress_262.get(),v_pairChunk_263.get()])?)?;
if c.truth(c.get(v_encoded_258.get(),S("comboPayload"))?){{
let v_comboAddress_273=Cell::new(U);
let v_comboBack_274=Cell::new(U);
store(&v_comboAddress_273,c.add(c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("comboBase"))?,D(c.num(c.get(c.val(v_entry_252),S("slot"))?)*c.num(c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("comboSlotStride"))?))));
store(&v_comboBack_274,c.wait(c.method(this,S("readEeprom"),&[v_comboAddress_273.get(),c.get(c.get(v_encoded_258.get(),S("comboPayload"))?,S("length"))?])?)?);
{let v_i_276=Cell::new(U);store(&v_i_276,D(0.0));'v_loop_275: while c.truth(B(c.cmp(v_i_276.get(),c.get(c.get(v_encoded_258.get(),S("comboPayload"))?,S("length"))?)<0.0)){c.step()?;'v_loop_275_next: {{

if c.truth(B(!c.eq(c.get(v_comboBack_274.get(),v_i_276.get())?,c.get(c.get(v_encoded_258.get(),S("comboPayload"))?,v_i_276.get())?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm the "),c.val(v_button_250),S(" shortcut payload.")])])?);
}}
}}let _={let old=v_i_276.get();let new=c.add(old,D(1.0));store(&v_i_276,new);new};}}
}}
store(&v_confirmedChunk_265,c.wait(c.method(this,S("readEeprom"),&[c.get(c.val(v_entry_252),S("offset"))?,D(4.0)])?)?);
{let v_i_278=Cell::new(U);store(&v_i_278,D(0.0));'v_loop_277: while c.truth(B(c.cmp(v_i_278.get(),D(4.0))<0.0)){c.step()?;'v_loop_277_next: {{

if c.truth(B(!c.eq(c.get(v_confirmedChunk_265.get(),v_i_278.get())?,c.get(c.get(v_encoded_258.get(),S("slotBytes"))?,v_i_278.get())?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm the "),c.val(v_button_250),S(" assignment.")])])?);
}}
}}let _={let old=v_i_278.get();let new=c.add(old,D(1.0));store(&v_i_278,new);new};}}
}
Ok(U)
}
// RedragonM719ProHidClient_setButtonMapping @ 905
fn v_RedragonM719ProHidClient_setButtonMapping_249(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_250=c.slot(U);
let v_action_251=c.slot(U);
c.assign(v_button_250,arg(args,0));
c.assign(v_action_251,arg(args,1));
{
let v_entry_252=c.slot(U);
let v_macroSlot_253=c.slot(U);
let v_macroNumbered_254=c.slot(U);
c.assign(v_entry_252,c.method(c.method(this,S("buttonDefinitions"),&[])?,S("find"),&[c.func(v_callback_255,false,Some(this),&[v_button_250])])?);
if c.truth(B(!c.truth(c.val(v_entry_252)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown "),c.get(c.get(this,S("model"))?,S("name"))?,S(" button: "),c.val(v_button_250),S(".")])])?);
}}
c.assign(v_macroSlot_253,{if c.truth(c.method(this,S("isM913"),&[])?){c.method(c.pattern("^Macro(?: ([1-9]|1[0-6]))?$",""),S("exec"),&[c.val(v_action_251)])?}else{Null}});
c.assign(v_macroNumbered_254,{if c.truth(c.method(this,S("isM913"),&[])?){Null}else{c.method(c.pattern("^Macro ([1-9]|1[0-6])$",""),S("exec"),&[c.val(v_action_251)])?}});
let _=c.wait(c.method(this,S("serialized"),&[c.func(v_callback_257,true,Some(this),&[v_macroSlot_253,v_entry_252,v_button_250,v_macroNumbered_254,v_action_251])])?)?;
}
Ok(U)
}
// callback @ 986
fn v_callback_280(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_macros_281=Cell::new(U);
let _=c.wait(c.method(this,S("requireReady"),&[])?)?;
store(&v_macros_281,c.list(&[]));
{'v_loop_282: for elem in c.items(c.method(this,S("buttonDefinitions"),&[])?)?{c.step()?;let v_button_283=Cell::new(U);store(&v_button_283,elem);'v_loop_282_next: {{
let v_base_284=Cell::new(U);
let v_header_285=Cell::new(U);
let v_count_286=Cell::new(U);
let v_tailLength_287=Cell::new(U);
let v_region_288=Cell::new(U);
let v_macro_289=Cell::new(U);
let v_binding_290=Cell::new(U);
store(&v_base_284,c.add(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_BASE")?,D(c.num(c.get(v_button_283.get(),S("slot"))?)*c.num(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_STRIDE")?))));
store(&v_header_285,c.wait(c.method(this,S("readEeprom"),&[v_base_284.get(),D(32.0)])?)?);
store(&v_count_286,{let left=c.get(v_header_285.get(),D(31.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth({let left=B(c.eq(v_count_286.get(),D(0.0)));if !c.truth(left){B(c.cmp(v_count_286.get(),D(70.0))>0.0)}else{left}}){{

let _=c.method(v_macros_281.get(),S("push"),&[Null])?;
break 'v_loop_282_next;
}}
store(&v_tailLength_287,D(c.num(c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913MacroWrittenLength")?,U,&[v_count_286.get()])?)-c.num(D(32.0))));
store(&v_region_288,c.new_(c.global("Uint8Array"),&[c.add(D(32.0),v_tailLength_287.get())])?);
let _=c.method(v_region_288.get(),S("set"),&[v_header_285.get(),D(0.0)])?;
let _=c.method(v_region_288.get(),S("set"),&[c.wait(c.method(this,S("readEeprom"),&[c.add(v_base_284.get(),D(32.0)),v_tailLength_287.get()])?)?,D(32.0)])?;
store(&v_macro_289,c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913DecodeMacro")?,U,&[v_region_288.get()])?);
if c.truth(B(!c.truth(v_macro_289.get()))){{

let _=c.method(v_macros_281.get(),S("push"),&[Null])?;
break 'v_loop_282_next;
}}
store(&v_binding_290,c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913DecodeMacroAction")?,U,&[c.wait(c.method(this,S("readEeprom"),&[c.get(v_button_283.get(),S("offset"))?,D(4.0)])?)?])?);
let _=c.method(v_macros_281.get(),S("push"),&[{if c.truth({let left=v_binding_290.get();if c.truth(left){B(c.eq(c.get(v_binding_290.get(),S("slot"))?,c.get(v_button_283.get(),S("slot"))?))}else{left}}){{let v_obj_291=c.obj(&[]);c.copy(v_obj_291,v_macro_289.get())?;
c.set(v_obj_291,S("repeat"),c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913MacroRepeatFromCode")?,U,&[c.get(v_binding_290.get(),S("repeat"))?])?)?;v_obj_291}}else{v_macro_289.get()}}])?;
}}}}
return Ok(v_macros_281.get());
}
Ok(U)
}
// RedragonM719ProHidClient_getM913Macros @ 983
fn v_RedragonM719ProHidClient_getM913Macros_279(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.method(this,S("isM913"),&[])?))){return Err(c.new_(c.global("Error"),&[S("M913 macros are only available on the Redragon Impact Elite.")])?);}
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_280,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 1021
fn v_callback_300(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_293=caps[0];
let v_candidate_301=Cell::new(U);
store(&v_candidate_301,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_301.get(),S("label"))?,c.val(v_button_293))))
}
// callback @ 1030
fn v_callback_302(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_293=caps[0];
let v_base_299=caps[1];
let v_written_297=caps[2];
let v_region_296=caps[3];
let v_entry_295=caps[4];
let v_action_298=caps[5];


{
let v_currentButtons_303=Cell::new(U);
let v_nextMappings_304=Cell::new(U);
let v_previousRegion_305=Cell::new(U);
let v_pairBaseSlot_306=Cell::new(U);
let v_pairAddress_307=Cell::new(U);
let v_pairChunk_308=Cell::new(U);
let v_confirmedAction_309=Cell::new(U);
let _=c.wait(c.method(this,S("requireReady"),&[])?)?;
store(&v_currentButtons_303,c.wait(c.method(this,S("readButtons"),&[])?)?);
store(&v_nextMappings_304,{let v_obj_310=c.obj(&[]);c.copy(v_obj_310,c.get(v_currentButtons_303.get(),S("buttonMappings"))?)?;
c.set(v_obj_310,c.val(v_button_293),S("Macro"))?;v_obj_310});
if c.truth(B(!c.truth(c.method(c.method(c.global("Object"),S("values"),&[v_nextMappings_304.get()])?,S("includes"),&[S("Left click")])?))){{

return Err(c.new_(c.global("Error"),&[S("Keep Left click on at least one button before assigning a macro to this one.")])?);
}}
store(&v_previousRegion_305,c.method(c.global("Uint8Array"),S("from"),&[c.wait(c.method(this,S("readEeprom"),&[c.val(v_base_299),c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_STRIDE")?])?)?])?);
{let result=match (||->Result<Flow,V>{{
let v_confirmedRegion_311=Cell::new(U);
let _=c.wait(c.method(this,S("writeEeprom"),&[c.val(v_base_299),c.method(c.val(v_region_296),S("subarray"),&[D(0.0),c.val(v_written_297)])?])?)?;
store(&v_confirmedRegion_311,c.wait(c.method(this,S("readEeprom"),&[c.val(v_base_299),c.val(v_written_297)])?)?);
{let v_i_313=Cell::new(U);store(&v_i_313,D(0.0));'v_loop_312: while c.truth(B(c.cmp(v_i_313.get(),c.val(v_written_297))<0.0)){c.step()?;'v_loop_312_next: {{

if c.truth(B(!c.eq(c.get(v_confirmedRegion_311.get(),v_i_313.get())?,c.get(c.val(v_region_296),v_i_313.get())?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm the "),c.val(v_button_293),S(" macro contents.")])])?);
}}
}}let _={let old=v_i_313.get();let new=c.add(old,D(1.0));store(&v_i_313,new);new};}}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_314=Cell::new(U);store(&v_error_314,caught);{
let v_restorationDetail_315=Cell::new(U);
let v_originalDetail_316=Cell::new(U);
store(&v_restorationDetail_315,S(""));
{let result=match (||->Result<Flow,V>{{
let v_restoredRegion_317=Cell::new(U);
let v_restorationMismatch_318=Cell::new(U);
let _=c.wait(c.method(this,S("writeEeprom"),&[c.val(v_base_299),v_previousRegion_305.get()])?)?;
store(&v_restoredRegion_317,c.wait(c.method(this,S("readEeprom"),&[c.val(v_base_299),c.get(v_previousRegion_305.get(),S("length"))?])?)?);
store(&v_restorationMismatch_318,B(!c.eq(c.get(v_restoredRegion_317.get(),S("length"))?,c.get(v_previousRegion_305.get(),S("length"))?)));
{let v_i_320=Cell::new(U);store(&v_i_320,D(0.0));'v_loop_319: while c.truth({let left=B(!c.truth(v_restorationMismatch_318.get()));if c.truth(left){B(c.cmp(v_i_320.get(),c.get(v_previousRegion_305.get(),S("length"))?)<0.0)}else{left}}){c.step()?;'v_loop_319_next: {{

if c.truth(B(!c.eq(c.get(v_restoredRegion_317.get(),v_i_320.get())?,c.get(v_previousRegion_305.get(),v_i_320.get())?))){let _={store(&v_restorationMismatch_318,B(true))};}
}}let _={let old=v_i_320.get();let new=c.add(old,D(1.0));store(&v_i_320,new);new};}}
if c.truth(v_restorationMismatch_318.get()){let _={store(&v_restorationDetail_315,S(" Original macro restoration readback did not match."))};}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_restoreError_321=Cell::new(U);store(&v_restoreError_321,caught);{
let v_detail_322=Cell::new(U);
store(&v_detail_322,{if c.truth(B(c.is_a(v_restoreError_321.get(),c.global("Error")))){c.get(v_restoreError_321.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_restoreError_321.get()])?}});
let _={store(&v_restorationDetail_315,c.concat(&[S(" Original macro restoration failed: "),v_detail_322.get(),S("")]))};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(Flow::Return(v));},Flow::Break=>{return Ok(Flow::Break);},Flow::Continue=>{return Ok(Flow::Continue);}}}
store(&v_originalDetail_316,{if c.truth(B(c.is_a(v_error_314.get(),c.global("Error")))){c.get(v_error_314.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_314.get()])?}});
if c.truth(v_restorationDetail_315.get()){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_originalDetail_316.get(),S(""),v_restorationDetail_315.get(),S("")])])?);}
return Err(v_error_314.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_pairBaseSlot_306,D((c.int(c.get(c.val(v_entry_295),S("slot"))?)&c.int(D((!c.int(D(1.0)))as f64)))as f64));
store(&v_pairAddress_307,c.add(c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("buttonMatrix"))?,D(c.num(v_pairBaseSlot_306.get())*c.num(D(4.0)))));
store(&v_pairChunk_308,c.wait(c.method(this,S("readEeprom"),&[v_pairAddress_307.get(),D(8.0)])?)?);
let _=c.method(v_pairChunk_308.get(),S("set"),&[c.val(v_action_298),D(c.num(D((c.int(c.get(c.val(v_entry_295),S("slot"))?)&c.int(D(1.0)))as f64))*c.num(D(4.0)))])?;
let _=c.wait(c.method(this,S("writeEeprom"),&[v_pairAddress_307.get(),v_pairChunk_308.get()])?)?;
store(&v_confirmedAction_309,c.wait(c.method(this,S("readEeprom"),&[c.get(c.val(v_entry_295),S("offset"))?,D(4.0)])?)?);
{let v_i_324=Cell::new(U);store(&v_i_324,D(0.0));'v_loop_323: while c.truth(B(c.cmp(v_i_324.get(),D(4.0))<0.0)){c.step()?;'v_loop_323_next: {{

if c.truth(B(!c.eq(c.get(v_confirmedAction_309.get(),v_i_324.get())?,c.get(c.val(v_action_298),v_i_324.get())?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm the "),c.val(v_button_293),S(" macro binding.")])])?);
}}
}}let _={let old=v_i_324.get();let new=c.add(old,D(1.0));store(&v_i_324,new);new};}}
}
Ok(U)
}
// RedragonM719ProHidClient_setM913Macro @ 1018
fn v_RedragonM719ProHidClient_setM913Macro_292(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_293=c.slot(U);
let v_macro_294=Cell::new(U);
c.assign(v_button_293,arg(args,0));
store(&v_macro_294,arg(args,1));
{
let v_entry_295=c.slot(U);
let v_region_296=c.slot(U);
let v_written_297=c.slot(U);
let v_action_298=c.slot(U);
let v_base_299=c.slot(U);
if c.truth(B(!c.truth(c.method(this,S("isM913"),&[])?))){return Err(c.new_(c.global("Error"),&[S("M913 macros are only available on the Redragon Impact Elite.")])?);}
c.assign(v_entry_295,c.method(c.method(this,S("buttonDefinitions"),&[])?,S("find"),&[c.func(v_callback_300,false,Some(this),&[v_button_293])])?);
if c.truth(B(!c.truth(c.val(v_entry_295)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown Redragon Impact Elite button: "),c.val(v_button_293),S(".")])])?);}
if c.truth(B(c.eq(c.get(c.get(v_macro_294.get(),S("events"))?,S("length"))?,D(0.0)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Cannot write empty "),c.val(v_button_293),S(" macro; use clearM913Macro() instead.")])])?);}
c.assign(v_region_296,c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913EncodeMacro")?,U,&[v_macro_294.get()])?);
c.assign(v_written_297,c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913MacroWrittenLength")?,U,&[c.get(c.get(v_macro_294.get(),S("events"))?,S("length"))?])?);
c.assign(v_action_298,c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913EncodeMacroAction")?,U,&[c.get(c.val(v_entry_295),S("slot"))?,c.get(v_macro_294.get(),S("repeat"))?])?);
c.assign(v_base_299,c.add(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_BASE")?,D(c.num(c.get(c.val(v_entry_295),S("slot"))?)*c.num(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_STRIDE")?))));
let _=c.wait(c.method(this,S("serialized"),&[c.func(v_callback_302,true,Some(this),&[v_button_293,v_base_299,v_written_297,v_region_296,v_entry_295,v_action_298])])?)?;
}
Ok(U)
}
// callback @ 1093
fn v_callback_329(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_326=caps[0];
let v_candidate_330=Cell::new(U);
store(&v_candidate_330,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_330.get(),S("label"))?,c.val(v_button_326))))
}
// callback @ 1101
fn v_callback_333(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_334=Cell::new(U);
store(&v_byte_334,arg(args,0));
Ok(B(!c.eq(v_byte_334.get(),D(0.0))))
}
// callback @ 1097
fn v_callback_331(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_base_328=caps[0];
let v_button_326=caps[1];


{
let v_confirmed_332=Cell::new(U);
let _=c.wait(c.method(this,S("requireReady"),&[])?)?;
let _=c.wait(c.method(this,S("writeEeprom"),&[c.val(v_base_328),c.new_(c.global("Uint8Array"),&[D(32.0)])?])?)?;
store(&v_confirmed_332,c.wait(c.method(this,S("readEeprom"),&[c.val(v_base_328),D(32.0)])?)?);
if c.truth(c.method(v_confirmed_332.get(),S("some"),&[c.func(v_callback_333,false,Some(this),&[])])?){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not clear the "),c.val(v_button_326),S(" macro.")])])?);
}}
}
Ok(U)
}
// RedragonM719ProHidClient_clearM913Macro @ 1090
fn v_RedragonM719ProHidClient_clearM913Macro_325(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_326=c.slot(U);
c.assign(v_button_326,arg(args,0));
{
let v_entry_327=Cell::new(U);
let v_base_328=c.slot(U);
if c.truth(B(!c.truth(c.method(this,S("isM913"),&[])?))){return Err(c.new_(c.global("Error"),&[S("M913 macros are only available on the Redragon Impact Elite.")])?);}
store(&v_entry_327,c.method(c.method(this,S("buttonDefinitions"),&[])?,S("find"),&[c.func(v_callback_329,false,Some(this),&[v_button_326])])?);
if c.truth(B(!c.truth(v_entry_327.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown Redragon Impact Elite button: "),c.val(v_button_326),S(".")])])?);}
c.assign(v_base_328,c.add(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_BASE")?,D(c.num(c.get(v_entry_327.get(),S("slot"))?)*c.num(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_STRIDE")?))));
let _=c.wait(c.method(this,S("serialized"),&[c.func(v_callback_331,true,Some(this),&[v_base_328,v_button_326])])?)?;
}
Ok(U)
}
// RedragonM719ProHidClient_unreadyStatus @ 1110
fn v_RedragonM719ProHidClient_unreadyStatus_335(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_statusNote_336=Cell::new(U);
store(&v_statusNote_336,arg(args,0));
{
let v_wireless_337=Cell::new(U);
store(&v_wireless_337,c.method(this,S("isWireless"),&[])?);
return Ok(c.obj(&[(S("brand"),c.get(c.get(this,S("model"))?,S("brand"))?),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("ui"),c.obj(&[(S("family"),S("redragon")),
(S("defaultDisplayName"),c.method(this,S("displayName"),&[])?),
(S("settingsReady"),B(false)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("statusNote"),v_statusNote_336.get())])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(800.0)),
(S("pollingRateHz"),D(1000.0)),
(S("supportedPollingRates"),c.list(&{let mut v_v_338=Vec::new();v_v_338.extend(c.items(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_POLLING_RATES")?)?);v_v_338})),
(S("activeProfile"),Null),
(S("connectionType"),{if c.truth(v_wireless_337.get()){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(v_wireless_337.get()){S("2.4 GHz receiver")}else{S("USB")}}),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// RedragonM719ProHidClient_buildM913MainLighting @ 1135
fn v_RedragonM719ProHidClient_buildM913MainLighting_339(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rgb_340=Cell::new(U);
store(&v_rgb_340,arg(args,0));
{

return Ok(c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"m913Lighting")?,U,&[c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"effectToMode")?,U,&[c.get(v_rgb_340.get(),S("effect"))?])?,c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"rgbToHex")?,U,&[c.get(v_rgb_340.get(),S("color"))?])?,c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[D(5.0),c.method(c.global("Math"),S("round"),&[c.get(v_rgb_340.get(),S("speed"))?])?])?])?,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(100.0),c.method(c.global("Math"),S("round"),&[c.get(v_rgb_340.get(),S("brightness"))?])?])?])?])?);
}
Ok(U)
}
// RedragonM719ProHidClient_buildMainLighting @ 1141
fn v_RedragonM719ProHidClient_buildMainLighting_341(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rgb_342=Cell::new(U);
store(&v_rgb_342,arg(args,0));
{
let v_mode_343=Cell::new(U);
let v_shownSpeed_344=Cell::new(U);
let v_shownBrightness_345=Cell::new(U);
store(&v_mode_343,c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"effectToMode")?,U,&[c.get(v_rgb_342.get(),S("effect"))?])?);
let _={let obj=this;let key=S("lastRgbColor");c.set(obj,key,c.get(v_rgb_342.get(),S("color"))?)?};
if c.truth(B(!c.eq(c.get(v_rgb_342.get(),S("effect"))?,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("off"))?))){{

let _={let obj=this;let key=S("lastRgbSpeed");c.set(obj,key,c.get(v_rgb_342.get(),S("speed"))?)?};
let _={let obj=this;let key=S("lastRgbBrightness");c.set(obj,key,c.get(v_rgb_342.get(),S("brightness"))?)?};
}}
store(&v_shownSpeed_344,{if c.truth(B(c.eq(c.get(v_rgb_342.get(),S("effect"))?,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("off"))?))){c.get(this,S("lastRgbSpeed"))?}else{c.get(v_rgb_342.get(),S("speed"))?}});
store(&v_shownBrightness_345,D(c.num({if c.truth(B(c.eq(c.get(v_rgb_342.get(),S("effect"))?,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("off"))?))){c.get(this,S("lastRgbBrightness"))?}else{c.get(v_rgb_342.get(),S("brightness"))?}})*c.num(D(10.0))));
return Ok(c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"MAIN_LIGHTING_MODES")?),
(S("mode"),v_mode_343.get()),
(S("color"),c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"rgbToHex")?,U,&[c.get(v_rgb_342.get(),S("color"))?])?),
(S("color2"),Null),
(S("colorModes"),c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"MAIN_COLOR_MODES")?),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"MAIN_REACTIVE_MODES")?),
(S("speeds"),c.list(&{let mut v_v_346=Vec::new();v_v_346.extend(c.items(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_SPEED_LEVELS")?)?);v_v_346})),
(S("speed"),v_shownSpeed_344.get()),
(S("brightness"),v_shownBrightness_345.get()),
(S("brightnessLevels"),c.list(&{let mut v_v_347=Vec::new();v_v_347.extend(c.items(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_BRIGHTNESS_PERCENTS")?)?);v_v_347}))]));
}
Ok(U)
}
// RedragonM719ProHidClient_buildDpiIndicatorLighting @ 1168
fn v_RedragonM719ProHidClient_buildDpiIndicatorLighting_348(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_modeCode_349=Cell::new(U);
let v_activeStageColorHex_350=Cell::new(U);
store(&v_modeCode_349,arg(args,0));
store(&v_activeStageColorHex_350,arg(args,1));
{

return Ok(c.obj(&[(S("zone"),S("DPI indicator")),
(S("modes"),c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"DPI_INDICATOR_MODES")?),
(S("mode"),{if c.truth(B(c.eq(v_modeCode_349.get(),Null))){Null}else{c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"dpiLedCodeToMode")?,U,&[v_modeCode_349.get()])?}}),
(S("color"),v_activeStageColorHex_350.get()),
(S("color2"),Null),
(S("colorModes"),c.list(&[])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[])),
(S("speeds"),c.list(&[])),
(S("speed"),Null)]));
}
Ok(U)
}
// RedragonM719ProHidClient_requireReady @ 1185
fn v_RedragonM719ProHidClient_requireReady_351(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(c.method(this,S("isWireless"),&[])?){{
let v_online_352=Cell::new(U);
store(&v_online_352,c.wait(c.method(this,S("checkOnline"),&[])?)?);
if c.truth(B(!c.truth(v_online_352.get()))){{

return Err(c.new_(c.global("Error"),&[c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"OFFLINE_NOTE")?])?);
}}
}}
let _=c.wait(c.method(this,S("ensureHandshake"),&[])?)?;
}
Ok(U)
}
// RedragonM719ProHidClient_checkOnline @ 1198
fn v_RedragonM719ProHidClient_checkOnline_353(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let result=match (||->Result<Flow,V>{{
let v_reply_354=Cell::new(U);
store(&v_reply_354,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeGetConnectStatus")?,U,&[])?])?)?);
return Ok(Flow::Return(c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodeConnectStatus")?,U,&[v_reply_354.get()])?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(B(false)));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 1217
fn v_callback_358(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// RedragonM719ProHidClient_ensureHandshake @ 1210
fn v_RedragonM719ProHidClient_ensureHandshake_355(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_challenge_356=Cell::new(U);
if c.truth(c.get(this,S("handshakeCompleted"))?){return Ok(U);}
store(&v_challenge_356,c.list(&[D(23.0),D(42.0),D(61.0),D(80.0)]));
{let result=match (||->Result<Flow,V>{{
let v_reply_357=Cell::new(U);
store(&v_reply_357,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeHandshake")?,U,&[v_challenge_356.get()])?])?)?);
if c.truth(c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProVerifyHandshakeReply")?,U,&[v_challenge_356.get(),v_reply_357.get(),c.get(c.get(this,S("model"))?,S("handshakeKey"))?])?){{

let _=c.wait(c.method(c.method(this,S("sendOnly"),&[c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeTellDriverStatus")?,U,&[B(true)])?])?,S("catch"),&[c.func(v_callback_358,false,Some(this),&[])])?)?;
}}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _={let obj=this;let key=S("handshakeCompleted");c.set(obj,key,B(true))?};
}
Ok(U)
}
// RedragonM719ProHidClient_readBattery @ 1228
fn v_RedragonM719ProHidClient_readBattery_359(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_360=Cell::new(U);
store(&v_reply_360,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeGetBattery")?,U,&[])?])?)?);
return Ok(c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodeBattery")?,U,&[v_reply_360.get()])?);
}
Ok(U)
}
// RedragonM719ProHidClient_readStageCount @ 1235
fn v_RedragonM719ProHidClient_readStageCount_361(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_raw_362=Cell::new(U);
let v_count_363=Cell::new(U);
store(&v_raw_362,c.wait(c.method(this,S("readEeprom"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("dpiStageCount"))?,D(2.0)])?)?);
store(&v_count_363,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProUnpackScalar")?,U,&[v_raw_362.get()])?);
if c.truth(B(c.eq(v_count_363.get(),Null))){{

return Err(c.new_(c.global("Error"),&[S("The mouse returned a corrupt DPI stage count record.")])?);
}}
return Ok(c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[c.get(this,S("maxDpiStages"))?,v_count_363.get()])?])?);
}
Ok(U)
}
// RedragonM719ProHidClient_readActiveStageIndex @ 1246
fn v_RedragonM719ProHidClient_readActiveStageIndex_364(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_raw_365=Cell::new(U);
let v_scalar_366=Cell::new(U);
let v_index_367=Cell::new(U);
store(&v_raw_365,c.wait(c.method(this,S("readEeprom"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("activeDpiStage"))?,D(2.0)])?)?);
store(&v_scalar_366,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProUnpackScalar")?,U,&[v_raw_365.get()])?);
if c.truth(B(c.eq(v_scalar_366.get(),Null))){{

return Err(c.new_(c.global("Error"),&[S("The mouse returned a corrupt active DPI stage record.")])?);
}}
store(&v_index_367,D((c.int(v_scalar_366.get())&c.int(D(15.0)))as f64));
return Ok(c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(c.num(c.get(this,S("maxDpiStages"))?)-c.num(D(1.0))),v_index_367.get()])?])?);
}
Ok(U)
}
// RedragonM719ProHidClient_writeStageDpi @ 1258
fn v_RedragonM719ProHidClient_writeStageDpi_368(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_369=Cell::new(U);
let v_targetDpi_370=Cell::new(U);
store(&v_stage_369,arg(args,0));
store(&v_targetDpi_370,arg(args,1));
{
let v_address_371=Cell::new(U);
let v_encoded_372=Cell::new(U);
let v_readBack_373=Cell::new(U);
let v_confirmed_374=Cell::new(U);
let v_exactMatch_375=Cell::new(U);
store(&v_address_371,c.add(c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("dpiStages"))?,D(c.num(v_stage_369.get())*c.num(D(4.0)))));
store(&v_encoded_372,{if c.truth(c.method(this,S("isM913"),&[])?){c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM913EncodeDpiStage")?,U,&[v_targetDpi_370.get()])?}else{c.method(c.get(this,S("model"))?,S("encodeDpiStage"),&[v_targetDpi_370.get()])?}});
let _=c.wait(c.method(this,S("writeEeprom"),&[v_address_371.get(),v_encoded_372.get()])?)?;
store(&v_readBack_373,c.wait(c.method(this,S("readEeprom"),&[v_address_371.get(),D(4.0)])?)?);
store(&v_confirmed_374,{if c.truth(c.method(this,S("isM913"),&[])?){c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM913DecodeDpiStage")?,U,&[v_readBack_373.get()])?}else{c.method(c.get(this,S("model"))?,S("decodeDpiStage"),&[v_readBack_373.get()])?}});
store(&v_exactMatch_375,{let left={let left={let left={let left=c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProVerifyDataChecksum")?,U,&[v_readBack_373.get()])?;if c.truth(left){B(c.eq(c.get(v_readBack_373.get(),D(0.0))?,c.get(v_encoded_372.get(),D(0.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_readBack_373.get(),D(1.0))?,c.get(v_encoded_372.get(),D(1.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_readBack_373.get(),D(2.0))?,c.get(v_encoded_372.get(),D(2.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_readBack_373.get(),D(3.0))?,c.get(v_encoded_372.get(),D(3.0))?))}else{left}});
if c.truth({let left=B(!c.truth(v_exactMatch_375.get()));if !c.truth(left){B(!c.eq(v_confirmed_374.get(),v_targetDpi_370.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_374.get(),S(" DPI instead of "),v_targetDpi_370.get(),S(" DPI.")])])?);
}}
return Ok(v_confirmed_374.get());
}
Ok(U)
}
// callback @ 1313
fn v_callback_395(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// RedragonM719ProHidClient_readButtons @ 1282
fn v_RedragonM719ProHidClient_readButtons_376(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_definitions_377=Cell::new(U);
let v_slotMap_378=Cell::new(U);
let v_buttonMappings_379=Cell::new(U);
let v_fixedButtons_380=Cell::new(U);
store(&v_definitions_377,c.method(this,S("buttonDefinitions"),&[])?);
store(&v_slotMap_378,c.new_(c.global("Map"),&[])?);
if c.truth(c.method(this,S("isM913"),&[])?){{

{'v_loop_381: for elem in c.items(v_definitions_377.get())?{c.step()?;let v_button_382=Cell::new(U);store(&v_button_382,elem);'v_loop_381_next: {{

let _=c.method(v_slotMap_378.get(),S("set"),&[c.get(v_button_382.get(),S("slot"))?,c.wait(c.method(this,S("readEeprom"),&[c.get(v_button_382.get(),S("offset"))?,D(4.0)])?)?])?;
}}}}
}}else{{
let v_chunk60_383=Cell::new(U);
let v_chunk68_384=Cell::new(U);
let v_chunk70_385=Cell::new(U);
let v_chunk80_386=Cell::new(U);
let v_chunk88_387=Cell::new(U);
store(&v_chunk60_383,c.wait(c.method(this,S("readEeprom"),&[D(96.0),D(8.0)])?)?);
store(&v_chunk68_384,c.wait(c.method(this,S("readEeprom"),&[D(104.0),D(8.0)])?)?);
store(&v_chunk70_385,c.wait(c.method(this,S("readEeprom"),&[D(112.0),D(8.0)])?)?);
store(&v_chunk80_386,c.wait(c.method(this,S("readEeprom"),&[D(128.0),D(8.0)])?)?);
store(&v_chunk88_387,c.wait(c.method(this,S("readEeprom"),&[D(136.0),D(8.0)])?)?);
let _=c.method(v_slotMap_378.get(),S("set"),&[D(0.0),c.method(v_chunk60_383.get(),S("subarray"),&[D(0.0),D(4.0)])?])?;
let _=c.method(v_slotMap_378.get(),S("set"),&[D(1.0),c.method(v_chunk60_383.get(),S("subarray"),&[D(4.0),D(8.0)])?])?;
let _=c.method(v_slotMap_378.get(),S("set"),&[D(2.0),c.method(v_chunk68_384.get(),S("subarray"),&[D(0.0),D(4.0)])?])?;
let _=c.method(v_slotMap_378.get(),S("set"),&[D(3.0),c.method(v_chunk68_384.get(),S("subarray"),&[D(4.0),D(8.0)])?])?;
let _=c.method(v_slotMap_378.get(),S("set"),&[D(4.0),c.method(v_chunk70_385.get(),S("subarray"),&[D(0.0),D(4.0)])?])?;
let _=c.method(v_slotMap_378.get(),S("set"),&[D(8.0),c.method(v_chunk80_386.get(),S("subarray"),&[D(0.0),D(4.0)])?])?;
let _=c.method(v_slotMap_378.get(),S("set"),&[D(9.0),c.method(v_chunk80_386.get(),S("subarray"),&[D(4.0),D(8.0)])?])?;
let _=c.method(v_slotMap_378.get(),S("set"),&[D(10.0),c.method(v_chunk88_387.get(),S("subarray"),&[D(0.0),D(4.0)])?])?;
let _=c.method(v_slotMap_378.get(),S("set"),&[D(11.0),c.method(v_chunk88_387.get(),S("subarray"),&[D(4.0),D(8.0)])?])?;
}}
store(&v_buttonMappings_379,c.obj(&[]));
store(&v_fixedButtons_380,c.list(&[]));
{'v_loop_388: for elem in c.items(v_definitions_377.get())?{c.step()?;let v_button_389=Cell::new(U);store(&v_button_389,elem);'v_loop_388_next: {{
let v_slotBytes_390=Cell::new(U);
let v_comboBytes_391=Cell::new(U);
let v_decoded_392=Cell::new(U);
let v_action_393=Cell::new(U);
store(&v_slotBytes_390,c.method(v_slotMap_378.get(),S("get"),&[c.get(v_button_389.get(),S("slot"))?])?);
store(&v_comboBytes_391,Null);
if c.truth(B(c.eq(c.get(v_slotBytes_390.get(),D(0.0))?,D(5.0)))){{
let v_comboAddress_394=Cell::new(U);
store(&v_comboAddress_394,c.add(c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("comboBase"))?,D(c.num(c.get(v_button_389.get(),S("slot"))?)*c.num(c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("comboSlotStride"))?))));
let _={store(&v_comboBytes_391,c.wait(c.method(c.method(this,S("readEeprom"),&[v_comboAddress_394.get(),c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("comboSlotStride"))?])?,S("catch"),&[c.func(v_callback_395,false,Some(this),&[])])?)?)};
}}
store(&v_decoded_392,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodeButtonAction")?,U,&[v_slotBytes_390.get(),v_comboBytes_391.get()])?);
store(&v_action_393,{if c.truth({let left=c.method(this,S("isM913"),&[])?;if c.truth(left){B(c.eq(c.get(v_slotBytes_390.get(),D(0.0))?,D(6.0)))}else{left}}){S("Macro")}else{v_decoded_392.get()}});
let _={let obj=v_buttonMappings_379.get();let key=c.get(v_button_389.get(),S("label"))?;c.set(obj,key,v_action_393.get())?};
if c.truth({let left=B(!c.truth(c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_BUTTON_ACTIONS")?,S("includes"),&[v_action_393.get()])?));if c.truth(left){B(!c.eq(c.get(v_slotBytes_390.get(),D(0.0))?,D(6.0)))}else{left}}){{

let _=c.method(v_fixedButtons_380.get(),S("push"),&[c.get(v_button_389.get(),S("label"))?])?;
}}
}}}}
return Ok(c.obj(&[(S("buttonMappings"),v_buttonMappings_379.get()),
(S("fixedButtons"),v_fixedButtons_380.get())]));
}
Ok(U)
}
// RedragonM719ProHidClient_buttonDefinitions @ 1327
fn v_RedragonM719ProHidClient_buttonDefinitions_396(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.get(this,S("model"))?,S("buttons"))?);
}
Ok(U)
}
// callback @ 1341
fn v_callback_413(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stagesRaw_402=caps[0];
let v___414=Cell::new(U);
let v_i_415=Cell::new(U);
store(&v___414,arg(args,0));
store(&v_i_415,arg(args,1));
Ok(c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM913DecodeDpiStage")?,U,&[c.method(c.val(v_stagesRaw_402),S("subarray"),&[D(c.num(v_i_415.get())*c.num(D(4.0))),c.add(D(c.num(v_i_415.get())*c.num(D(4.0))),D(4.0))])?])?)
}
// callback @ 1342
fn v_callback_416(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stagesRaw_402=caps[0];
let v___417=Cell::new(U);
let v_i_418=Cell::new(U);
store(&v___417,arg(args,0));
store(&v_i_418,arg(args,1));
Ok(c.method(c.get(this,S("model"))?,S("decodeDpiStage"),&[c.method(c.val(v_stagesRaw_402),S("subarray"),&[D(c.num(v_i_418.get())*c.num(D(4.0))),c.add(D(c.num(v_i_418.get())*c.num(D(4.0))),D(4.0))])?])?)
}
// callback @ 1344
fn v_callback_419(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_colorsRaw_404=caps[0];
let v___420=Cell::new(U);
let v_i_421=Cell::new(U);
store(&v___420,arg(args,0));
store(&v_i_421,arg(args,1));
Ok(c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodeDpiStageColor")?,U,&[c.method(c.val(v_colorsRaw_404),S("subarray"),&[D(c.num(v_i_421.get())*c.num(D(4.0))),c.add(D(c.num(v_i_421.get())*c.num(D(4.0))),D(4.0))])?])?)
}
// callback @ 1350
fn v_callback_422(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 1356
fn v_callback_432(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.new_(c.global("Uint8Array"),&[])?)
}
// callback @ 1357
fn v_callback_433(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.new_(c.global("Uint8Array"),&[])?)
}
// RedragonM719ProHidClient_readHardwareSnapshot @ 1334
fn v_RedragonM719ProHidClient_readHardwareSnapshot_397(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_pollingRaw_398=Cell::new(U);
let v_pollingHz_399=Cell::new(U);
let v_stageCount_400=Cell::new(U);
let v_activeStage_401=Cell::new(U);
let v_stagesRaw_402=c.slot(U);
let v_stages_403=Cell::new(U);
let v_colorsRaw_404=c.slot(U);
let v_stageColors_405=Cell::new(U);
let v_liftOffRaw_406=Cell::new(U);
let v_liftOffDistance_407=Cell::new(U);
let v_dpiLedRaw_408=Cell::new(U);
let v_dpiLedMode_409=Cell::new(U);
let v_buttonMappings_410=Cell::new(U);
let v_fixedButtons_411=Cell::new(U);
let v_rgb_412=Cell::new(U);
store(&v_pollingRaw_398,c.wait(c.method(this,S("readEeprom"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("pollingRate"))?,D(2.0)])?)?);
store(&v_pollingHz_399,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodePollingRate")?,U,&[v_pollingRaw_398.get()])?);
store(&v_stageCount_400,c.wait(c.method(this,S("readStageCount"),&[])?)?);
store(&v_activeStage_401,c.wait(c.method(this,S("readActiveStageIndex"),&[])?)?);
c.assign(v_stagesRaw_402,c.wait(c.method(this,S("readStageRecords"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("dpiStages"))?])?)?);
store(&v_stages_403,{if c.truth(c.method(this,S("isM913"),&[])?){c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.get(this,S("maxDpiStages"))?)]),c.func(v_callback_413,false,Some(this),&[v_stagesRaw_402])])?}else{c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.get(this,S("maxDpiStages"))?)]),c.func(v_callback_416,false,Some(this),&[v_stagesRaw_402])])?}});
c.assign(v_colorsRaw_404,c.wait(c.method(this,S("readStageRecords"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("dpiColors"))?])?)?);
store(&v_stageColors_405,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.get(this,S("maxDpiStages"))?)]),c.func(v_callback_419,false,Some(this),&[v_colorsRaw_404])])?);
store(&v_liftOffRaw_406,{if c.truth(B(c.eq(c.get(c.get(this,S("model"))?,S("liftOffAddress"))?,U))){Null}else{c.wait(c.method(this,S("readEeprom"),&[c.get(c.get(this,S("model"))?,S("liftOffAddress"))?,D(2.0)])?)?}});
store(&v_liftOffDistance_407,{if c.truth(v_liftOffRaw_406.get()){c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"decodeLiftOff")?,U,&[v_liftOffRaw_406.get()])?}else{Null}});
store(&v_dpiLedRaw_408,c.wait(c.method(c.method(this,S("readEeprom"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("dpiLedEffect"))?,D(6.0)])?,S("catch"),&[c.func(v_callback_422,false,Some(this),&[])])?)?);
store(&v_dpiLedMode_409,{if c.truth(v_dpiLedRaw_408.get()){c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodeDpiLedEffect")?,U,&[v_dpiLedRaw_408.get()])?}else{Null}});
let v_v_423=c.wait(c.method(this,S("readButtons"),&[])?)?;store(&v_buttonMappings_410,c.get(v_v_423,S("buttonMappings"))?);store(&v_fixedButtons_411,c.get(v_v_423,S("fixedButtons"))?);
store(&v_rgb_412,U);
if c.truth(c.method(this,S("isM913"),&[])?){{
let v_raw_424=Cell::new(U);
let v_off_425=Cell::new(U);
let v_speedRaw_426=Cell::new(U);
let v_off__427=Cell::new(U);
let v_m913effect_428=Cell::new(U);
let v_effect_429=Cell::new(U);
let v_speed_430=Cell::new(U);
let v_brightness_431=Cell::new(U);
store(&v_raw_424,c.wait(c.method(this,S("readEeprom"),&[D(84.0),D(8.0)])?)?);
store(&v_off_425,c.wait(c.method(c.method(this,S("readEeprom"),&[D(88.0),D(2.0)])?,S("catch"),&[c.func(v_callback_432,false,Some(this),&[])])?)?);
store(&v_speedRaw_426,c.wait(c.method(c.method(this,S("readEeprom"),&[D(92.0),D(1.0)])?,S("catch"),&[c.func(v_callback_433,false,Some(this),&[])])?)?);
store(&v_off__427,B(c.eq(c.get(v_off_425.get(),D(0.0))?,D(0.0))));
store(&v_m913effect_428,{let left=c.get(v_raw_424.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_effect_429,{if c.truth(v_off__427.get()){c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("off"))?}else{{if c.truth(B(c.eq(v_m913effect_428.get(),D(3.0)))){c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("neon"))?}else{{if c.truth(B(c.eq(v_m913effect_428.get(),D(2.0)))){c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("breathing"))?}else{{if c.truth(B(c.eq(v_m913effect_428.get(),D(1.0)))){c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("steady"))?}else{c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("off"))?}}}}}}}});
store(&v_speed_430,c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[D(5.0),{let left=c.get(v_speedRaw_426.get(),D(0.0))?;if !c.truth(left){D(3.0)}else{left}}])?])?);
store(&v_brightness_431,c.method(c.global("Math"),S("round"),&[D(c.num({let left=c.get(v_raw_424.get(),D(6.0))?;if left.nil(){D(255.0)}else{left}})/c.num(D(2.55)))])?);
let _={store(&v_rgb_412,c.obj(&[(S("effect"),v_effect_429.get()),
(S("color"),c.obj(&[(S("r"),D((c.int({let left=c.get(v_raw_424.get(),D(0.0))?;if left.nil(){D(255.0)}else{left}})&c.int(D(255.0)))as f64)),
(S("g"),D((c.int({let left=c.get(v_raw_424.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64)),
(S("b"),D((c.int({let left=c.get(v_raw_424.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64))])),
(S("speed"),v_speed_430.get()),
(S("brightness"),c.method(c.global("Math"),S("max"),&[D(10.0),c.method(c.global("Math"),S("min"),&[D(100.0),v_brightness_431.get()])?])?)]))};
}}else{{
let v_rgbRaw_434=Cell::new(U);
store(&v_rgbRaw_434,c.wait(c.method(this,S("readEeprom"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("rgbLighting"))?,D(7.0)])?)?);
let _={store(&v_rgb_412,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodeRgbLighting")?,U,&[v_rgbRaw_434.get()])?)};
}}
return Ok(c.obj(&[(S("pollingHz"),v_pollingHz_399.get()),
(S("stageCount"),v_stageCount_400.get()),
(S("activeStage"),v_activeStage_401.get()),
(S("stages"),v_stages_403.get()),
(S("stageColors"),v_stageColors_405.get()),
(S("dpiLedMode"),v_dpiLedMode_409.get()),
(S("buttonMappings"),v_buttonMappings_410.get()),
(S("fixedButtons"),v_fixedButtons_411.get()),
(S("rgb"),v_rgb_412.get()),
(S("liftOffDistance"),v_liftOffDistance_407.get())]));
}
Ok(U)
}
// RedragonM719ProHidClient_readStageRecords @ 1398
fn v_RedragonM719ProHidClient_readStageRecords_435(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_436=Cell::new(U);
store(&v_address_436,arg(args,0));
{
let v_out_437=Cell::new(U);
store(&v_out_437,c.new_(c.global("Uint8Array"),&[D(c.num(c.get(this,S("maxDpiStages"))?)*c.num(D(4.0)))])?);
{let v_offset_439=Cell::new(U);store(&v_offset_439,D(0.0));'v_loop_438: while c.truth(B(c.cmp(v_offset_439.get(),c.get(v_out_437.get(),S("length"))?)<0.0)){c.step()?;'v_loop_438_next: {{

let _=c.method(v_out_437.get(),S("set"),&[c.wait(c.method(this,S("readEeprom"),&[c.add(v_address_436.get(),v_offset_439.get()),c.method(c.global("Math"),S("min"),&[D(8.0),D(c.num(c.get(v_out_437.get(),S("length"))?)-c.num(v_offset_439.get()))])?])?)?,v_offset_439.get()])?;
}}let _={let old=v_offset_439.get();let new=c.add(old,D(8.0));store(&v_offset_439,new);new};}}
return Ok(v_out_437.get());
}
Ok(U)
}
// RedragonM719ProHidClient_readEeprom @ 1408
fn v_RedragonM719ProHidClient_readEeprom_440(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_441=Cell::new(U);
let v_length_442=Cell::new(U);
store(&v_address_441,arg(args,0));
store(&v_length_442,arg(args,1));
{
let v_out_443=Cell::new(U);
store(&v_out_443,c.new_(c.global("Uint8Array"),&[v_length_442.get()])?);
{let v_offset_445=Cell::new(U);store(&v_offset_445,D(0.0));'v_loop_444: while c.truth(B(c.cmp(v_offset_445.get(),v_length_442.get())<0.0)){c.step()?;'v_loop_444_next: {{
let v_chunkLen_446=Cell::new(U);
let v_currentAddr_447=Cell::new(U);
let v_packet_448=Cell::new(U);
let v_reply_449=Cell::new(U);
let v_decoded_450=Cell::new(U);
store(&v_chunkLen_446,c.method(c.global("Math"),S("min"),&[c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_CHUNK_LENGTH")?,D(c.num(v_length_442.get())-c.num(v_offset_445.get()))])?);
store(&v_currentAddr_447,c.add(v_address_441.get(),v_offset_445.get()));
store(&v_packet_448,{if c.truth(c.method(this,S("isM913"),&[])?){c.method(this,S("encodeM913ReadEeprom"),&[v_currentAddr_447.get(),v_chunkLen_446.get()])?}else{c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeReadEeprom")?,U,&[v_currentAddr_447.get(),v_chunkLen_446.get()])?}});
store(&v_reply_449,c.wait(c.method(this,S("exchange"),&[v_packet_448.get()])?)?);
store(&v_decoded_450,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodeReadEeprom")?,U,&[v_reply_449.get(),v_currentAddr_447.get(),v_chunkLen_446.get()])?);
if c.truth(B(!c.truth(v_decoded_450.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" rejected EEPROM read at 0x"),c.method(c.method(v_currentAddr_447.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(4.0),S("0")])?,S(".")])])?);
}}
let _=c.method(v_out_443.get(),S("set"),&[v_decoded_450.get(),v_offset_445.get()])?;
}}let _={let old=v_offset_445.get();let new=c.add(old,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_CHUNK_LENGTH")?);store(&v_offset_445,new);new};}}
return Ok(v_out_443.get());
}
Ok(U)
}
// RedragonM719ProHidClient_writeEeprom @ 1428
fn v_RedragonM719ProHidClient_writeEeprom_451(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_452=Cell::new(U);
let v_data_453=Cell::new(U);
store(&v_address_452,arg(args,0));
store(&v_data_453,arg(args,1));
{

{let v_offset_455=Cell::new(U);store(&v_offset_455,D(0.0));'v_loop_454: while c.truth(B(c.cmp(v_offset_455.get(),c.get(v_data_453.get(),S("length"))?)<0.0)){c.step()?;'v_loop_454_next: {{
let v_chunk_456=Cell::new(U);
let v_currentAddr_457=Cell::new(U);
let v_packet_458=Cell::new(U);
let v_acked_459=Cell::new(U);
store(&v_chunk_456,c.method(v_data_453.get(),S("subarray"),&[v_offset_455.get(),c.method(c.global("Math"),S("min"),&[c.get(v_data_453.get(),S("length"))?,c.add(v_offset_455.get(),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_CHUNK_LENGTH")?)])?])?);
store(&v_currentAddr_457,c.add(v_address_452.get(),v_offset_455.get()));
store(&v_packet_458,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeWriteEeprom")?,U,&[v_currentAddr_457.get(),v_chunk_456.get()])?);
store(&v_acked_459,B(false));
{let v_attempt_461=Cell::new(U);store(&v_attempt_461,D(0.0));'v_loop_460: while c.truth(B(c.cmp(v_attempt_461.get(),c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"WRITE_RETRY_LIMIT")?)<0.0)){c.step()?;'v_loop_460_next: {{
let v_reply_462=Cell::new(U);
let v_status_463=Cell::new(U);
store(&v_reply_462,c.wait(c.method(this,S("exchange"),&[v_packet_458.get()])?)?);
store(&v_status_463,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodeWriteEeprom")?,U,&[v_reply_462.get()])?);
if c.truth(B(c.eq(v_status_463.get(),S("ack")))){{

let _={store(&v_acked_459,B(true))};
break 'v_loop_460;
}}
if c.truth(B(c.eq(v_status_463.get(),S("busy")))){{

let _=c.wait(c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"delay")?,U,&[D(c.num(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"WRITE_SETTLE_DELAY_MS")?)*c.num(c.add(v_attempt_461.get(),D(1.0))))])?)?;
break 'v_loop_460_next;
}}
break 'v_loop_460;
}}let _={let old=v_attempt_461.get();let new=c.add(old,D(1.0));store(&v_attempt_461,new);new};}}
if c.truth(B(!c.truth(v_acked_459.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" did not acknowledge EEPROM write at 0x"),c.method(c.method(v_currentAddr_457.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(4.0),S("0")])?,S(".")])])?);
}}
if c.truth({let left=c.method(this,S("isWireless"),&[])?;if !c.truth(left){B(c.cmp(c.add(v_offset_455.get(),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_CHUNK_LENGTH")?),c.get(v_data_453.get(),S("length"))?)<0.0)}else{left}}){{

let _=c.wait(c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"delay")?,U,&[c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"WRITE_SETTLE_DELAY_MS")?])?)?;
}}
}}let _={let old=v_offset_455.get();let new=c.add(old,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_CHUNK_LENGTH")?);store(&v_offset_455,new);new};}}
if c.truth(c.method(this,S("isM913"),&[])?){{
let v_commit_464=Cell::new(U);
store(&v_commit_464,c.new_(c.global("Uint8Array"),&[D(16.0)])?);
let _={let obj=v_commit_464.get();let key=D(0.0);c.set(obj,key,D(4.0))?};
let _={let obj=v_commit_464.get();let key=D(15.0);c.set(obj,key,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProPacketChecksum")?,U,&[v_commit_464.get(),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND_REPORT_ID")?])?)?};
let _=c.wait(c.method(this,S("sendOnly"),&[v_commit_464.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"delay")?,U,&[c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"WRITE_SETTLE_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("sendOnly"),&[v_commit_464.get()])?)?;
}}
}
Ok(U)
}
// RedragonM719ProHidClient_sendOnly @ 1468
fn v_RedragonM719ProHidClient_sendOnly_465(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_466=Cell::new(U);
store(&v_payload_466,arg(args,0));
{
let v_cmd_467=Cell::new(U);
let v_copy_468=Cell::new(U);
store(&v_cmd_467,{let left=c.get(this,S("cmdDevice"))?;if left.nil(){c.get(this,S("device"))?}else{left}});
store(&v_copy_468,c.new_(c.global("Uint8Array"),&[v_payload_466.get()])?);
let _=c.wait(c.method(v_cmd_467.get(),S("sendFeatureReport"),&[c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND_REPORT_ID")?,v_copy_468.get()])?)?;
}
Ok(U)
}
// RedragonM719ProHidClient_encodeM913ReadEeprom @ 1474
fn v_RedragonM719ProHidClient_encodeM913ReadEeprom_469(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_470=Cell::new(U);
let v_length_471=Cell::new(U);
store(&v_address_470,arg(args,0));
store(&v_length_471,arg(args,1));
{
let v_payload_472=Cell::new(U);
store(&v_payload_472,c.new_(c.global("Uint8Array"),&[D(16.0)])?);
let _={let obj=v_payload_472.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND")?,S("readEeprom"))?)?};
let _={let obj=v_payload_472.get();let key=D(1.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_payload_472.get();let key=D(2.0);c.set(obj,key,D((c.int(D((c.int(v_address_470.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_472.get();let key=D(3.0);c.set(obj,key,D((c.int(v_address_470.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_472.get();let key=D(4.0);c.set(obj,key,D((c.int(v_length_471.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_472.get();let key=D(15.0);c.set(obj,key,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProPacketChecksum")?,U,&[v_payload_472.get(),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND_REPORT_ID")?])?)?};
return Ok(v_payload_472.get());
}
Ok(U)
}
// callback @ 1495
fn v_callback_484(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_resolve_481=caps[0];
let v_command_475=caps[1];
let v_reject_482=caps[2];


{

if c.truth(B(c.eq('v_opt_485: {c.get({let optional=c.get(this,S("waiter"))?;if optional.nil(){break 'v_opt_485 U;}optional},S("resolve"))?},c.val(v_resolve_481)))){let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};}
let _=c.call(c.val(v_reject_482),U,&[c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("model"))?,S("name"))?,S(" did not answer command 0x"),c.method(c.method(c.val(v_command_475),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(".")])])?])?;
}
Ok(U)
}
// callback @ 1494
fn v_callback_480(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_475=caps[0];
let v_address_476=caps[1];
let v_resolve_481=c.slot(U);
let v_reject_482=c.slot(U);
c.assign(v_resolve_481,arg(args,0));
c.assign(v_reject_482,arg(args,1));
{
let v_timer_483=Cell::new(U);
store(&v_timer_483,c.call(c.global("setTimeout"),U,&[c.func(v_callback_484,false,Some(this),&[v_resolve_481,v_command_475,v_reject_482]),c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"COMMAND_TIMEOUT_MS")?])?);
let _={let obj=this;let key=S("waiter");c.set(obj,key,c.obj(&[(S("command"),c.val(v_command_475)),
(S("address"),c.val(v_address_476)),
(S("resolve"),c.val(v_resolve_481)),
(S("reject"),c.val(v_reject_482)),
(S("timer"),v_timer_483.get())]))?};
}
Ok(U)
}
// RedragonM719ProHidClient_exchange @ 1487
fn v_RedragonM719ProHidClient_exchange_473(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_474=Cell::new(U);
store(&v_payload_474,arg(args,0));
{
let v_command_475=c.slot(U);
let v_address_476=c.slot(U);
let v_cmd_477=Cell::new(U);
let v_promise_478=Cell::new(U);
let v_copy_479=Cell::new(U);
let _=c.method(this,S("failWaiter"),&[c.new_(c.global("Error"),&[c.concat(&[S("Superseded by another "),c.get(c.get(this,S("model"))?,S("name"))?,S(" request.")])])?])?;
c.assign(v_command_475,c.get(v_payload_474.get(),D(0.0))?);
c.assign(v_address_476,{if c.truth({let left=B(c.eq(c.val(v_command_475),c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND")?,S("readEeprom"))?));if !c.truth(left){B(c.eq(c.val(v_command_475),c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND")?,S("writeEeprom"))?))}else{left}}){D((c.int(D((c.int(D((c.int({let left=c.get(v_payload_474.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_payload_474.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}}))as f64))&c.int(D(65535.0)))as f64)}else{U}});
store(&v_cmd_477,{let left=c.get(this,S("cmdDevice"))?;if left.nil(){c.get(this,S("device"))?}else{left}});
store(&v_promise_478,c.new_(c.global("Promise"),&[c.func(v_callback_480,false,Some(this),&[v_command_475,v_address_476])])?);
store(&v_copy_479,c.new_(c.global("Uint8Array"),&[v_payload_474.get()])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(v_cmd_477.get(),S("sendFeatureReport"),&[c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND_REPORT_ID")?,v_copy_479.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_486=Cell::new(U);store(&v_error_486,caught);{
let v_detail_487=Cell::new(U);
store(&v_detail_487,{if c.truth(B(c.is_a(v_error_486.get(),c.global("Error")))){c.get(v_error_486.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_486.get()])?}});
let _=c.method(this,S("failWaiter"),&[c.new_(c.global("Error"),&[c.concat(&[S("Could not write "),c.get(c.get(this,S("model"))?,S("name"))?,S(" feature report 8 ("),v_detail_487.get(),S(").")])])?])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(c.wait(v_promise_478.get())?);
}
Ok(U)
}
// RedragonM719ProHidClient_failWaiter @ 1515
fn v_RedragonM719ProHidClient_failWaiter_488(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_489=Cell::new(U);
store(&v_error_489,arg(args,0));
{
let v_waiter_490=Cell::new(U);
store(&v_waiter_490,c.get(this,S("waiter"))?);
if c.truth(B(!c.truth(v_waiter_490.get()))){return Ok(U);}
let _=c.call(c.global("clearTimeout"),U,&[c.get(v_waiter_490.get(),S("timer"))?])?;
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_490.get(),S("reject"),&[v_error_489.get()])?;
}
Ok(U)
}
// callback @ 1528
fn v_callback_494(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 1528
fn v_callback_495(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// RedragonM719ProHidClient_serialized @ 1526
fn v_RedragonM719ProHidClient_serialized_491(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_492=Cell::new(U);
store(&v_action_492,arg(args,0));
{
let v_next_493=Cell::new(U);
store(&v_next_493,c.method(c.get(this,S("queue"))?,S("then"),&[v_action_492.get(),v_action_492.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_next_493.get(),S("then"),&[c.func(v_callback_494,false,Some(this),&[]),c.func(v_callback_495,false,Some(this),&[])])?)?};
return Ok(v_next_493.get());
}
Ok(U)
}
// callback @ 282
fn v_callback_497(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_498=Cell::new(U);
store(&v_event_498,arg(args,0));
{
let v_raw_499=Cell::new(U);
let v_payload_500=Cell::new(U);
let v_waiter_501=Cell::new(U);
store(&v_raw_499,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_498.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_498.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_498.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_498.get(),S("data"))?,S("byteLength"))?)])?])?);
store(&v_payload_500,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProNormalizeReply")?,U,&[v_raw_499.get()])?);
if c.truth({let left=B(c.eq(c.get(v_event_498.get(),S("reportId"))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_NOTIFY_REPORT_ID")?));if !c.truth(left){{let left=B(c.eq(c.get(v_event_498.get(),S("reportId"))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RESPONSE_REPORT_ID")?));if c.truth(left){B(c.eq(c.get(v_payload_500.get(),D(0.0))?,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND")?,S("hardwareNotify"))?))}else{left}}}else{left}}){{
let v_notification_502=Cell::new(U);
store(&v_notification_502,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodeHardwareNotification")?,U,&[v_raw_499.get(),c.get(v_event_498.get(),S("reportId"))?])?);
if c.truth(v_notification_502.get()){{

let _='v_opt_503: {{let recv=this;let meth={let optional=c.get(recv,S("notificationListener"))?;if optional.nil(){break 'v_opt_503 U;}optional};c.call(meth,recv,&[])?}};
}}
return Ok(U);
}}
if c.truth({let left=B(!c.eq(c.get(v_event_498.get(),S("reportId"))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RESPONSE_REPORT_ID")?));if c.truth(left){B(!c.eq(c.get(v_event_498.get(),S("reportId"))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND_REPORT_ID")?))}else{left}}){{

return Ok(U);
}}
if c.truth(B(!c.truth(c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProVerifyPacketChecksum")?,U,&[v_payload_500.get(),c.get(v_event_498.get(),S("reportId"))?])?))){return Ok(U);}
store(&v_waiter_501,c.get(this,S("waiter"))?);
if c.truth({let left=B(!c.truth(v_waiter_501.get()));if !c.truth(left){B(!c.eq(c.get(v_payload_500.get(),D(0.0))?,c.get(v_waiter_501.get(),S("command"))?))}else{left}}){return Ok(U);}
if c.truth({let left=B(!c.eq(c.get(v_waiter_501.get(),S("address"))?,U));if c.truth(left){B(!c.eq(D((c.int(D((c.int(D((c.int({let left=c.get(v_payload_500.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_payload_500.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}}))as f64))&c.int(D(65535.0)))as f64),c.get(v_waiter_501.get(),S("address"))?))}else{left}}){{

return Ok(U);
}}
let _=c.call(c.global("clearTimeout"),U,&[c.get(v_waiter_501.get(),S("timer"))?])?;
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_501.get(),S("resolve"),&[v_payload_500.get()])?;
}
Ok(U)
}
// RedragonM719ProHidClient_fields @ 0
fn v_RedragonM719ProHidClient_fields_496(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("model");c.set(obj,key,U)?};
let _={let obj=this;let key=S("cmdDevice");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("notifyDevice");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("ambiguousPeers");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("channelsResolved");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("handshakeCompleted");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("notificationListener");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastRgbSpeed");c.set(obj,key,D(5.0))?};
let _={let obj=this;let key=S("lastRgbBrightness");c.set(obj,key,D(10.0))?};
let _={let obj=this;let key=S("lastRgbColor");c.set(obj,key,c.obj(&[(S("r"),D(255.0)),
(S("g"),D(0.0)),
(S("b"),D(0.0))]))?};
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_497,false,Some(this),&[]))?};
}
Ok(U)
}
