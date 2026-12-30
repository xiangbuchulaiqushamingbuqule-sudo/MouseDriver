// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/lamzu-atlantis/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_lamzu_atlantis_hid","RESPONSE_TIMEOUT_MS",D(600.0));
c.define("m_drivers_lamzu_atlantis_hid","RESPONSE_ATTEMPTS",D(3.0));
c.define("m_drivers_lamzu_atlantis_hid","RESTORE_TIMEOUT_MS",D(6000.0));
c.define("m_drivers_lamzu_atlantis_hid","DEBOUNCE_MAX_MS",D(15.0));
c.define("m_drivers_lamzu_atlantis_hid","HANDSHAKE_COMMAND",D(1.0));
c.define("m_drivers_lamzu_atlantis_hid","IDENTIFY_RETRY_MS",D(30000.0));
c.define("m_drivers_lamzu_atlantis_hid","ANGLE_TUNING_MAX_DEGREES",D(30.0));
c.define("m_drivers_lamzu_atlantis_hid","FLASH_DPI_LED_MODE",D(76.0));
c.define("m_drivers_lamzu_atlantis_hid","FLASH_DPI_LED_BRIGHTNESS",D(78.0));
c.define("m_drivers_lamzu_atlantis_hid","FLASH_DPI_LED_SPEED",D(80.0));
c.define("m_drivers_lamzu_atlantis_hid","FLASH_DPI_LED_ENABLED",D(82.0));
c.define("m_drivers_lamzu_atlantis_hid","RECEIVER_LED_CONFIRM_ATTEMPTS",D(3.0));
c.define("m_drivers_lamzu_atlantis_hid","RECEIVER_LED_SETTLE_MS",D(50.0));
c.define("m_drivers_lamzu_atlantis_hid","LamzuAtlantisHidClient",{let class=c.class("LamzuAtlantisHidClient",U,c.func(v_LamzuAtlantisHidClient_fields_498,false,None,&[]),c.func(v_LamzuAtlantisHidClient_constructor_1,false,None,&[]),&[(true,false,"hasConfigCollection",c.func(v_LamzuAtlantisHidClient_hasConfigCollection_5,false,None,&[])),
(true,false,"isSupported",c.func(v_LamzuAtlantisHidClient_isSupported_12,false,None,&[])),
(false,false,"product",c.func(v_LamzuAtlantisHidClient_product_14,false,None,&[])),
(false,false,"rateFamily",c.func(v_LamzuAtlantisHidClient_rateFamily_15,false,None,&[])),
(false,false,"dpiLayout",c.func(v_LamzuAtlantisHidClient_dpiLayout_17,false,None,&[])),
(false,false,"isSensor3955",c.func(v_LamzuAtlantisHidClient_isSensor3955_19,false,None,&[])),
(false,false,"isOm76",c.func(v_LamzuAtlantisHidClient_isOm76_20,false,None,&[])),
(false,false,"dpiStageAddress",c.func(v_LamzuAtlantisHidClient_dpiStageAddress_21,false,None,&[])),
(false,false,"dpiStageStride",c.func(v_LamzuAtlantisHidClient_dpiStageStride_23,false,None,&[])),
(false,false,"decodeDpiStage",c.func(v_LamzuAtlantisHidClient_decodeDpiStage_24,false,None,&[])),
(false,false,"encodeDpiStage",c.func(v_LamzuAtlantisHidClient_encodeDpiStage_26,false,None,&[])),
(false,false,"turboModeAddress",c.func(v_LamzuAtlantisHidClient_turboModeAddress_30,false,None,&[])),
(false,false,"resolveSensorPerformanceState",c.func(v_LamzuAtlantisHidClient_resolveSensorPerformanceState_31,true,None,&[])),
(false,false,"supportsSensorPerformanceMode",c.func(v_LamzuAtlantisHidClient_supportsSensorPerformanceMode_35,false,None,&[])),
(false,false,"supportsLongDistanceCommand",c.func(v_LamzuAtlantisHidClient_supportsLongDistanceCommand_36,false,None,&[])),
(false,false,"supportsReceiverLedCommand",c.func(v_LamzuAtlantisHidClient_supportsReceiverLedCommand_37,false,None,&[])),
(false,false,"supportsSeparateDpiAxes",c.func(v_LamzuAtlantisHidClient_supportsSeparateDpiAxes_38,false,None,&[])),
(false,false,"supportsDpiLighting",c.func(v_LamzuAtlantisHidClient_supportsDpiLighting_39,false,None,&[])),
(false,false,"requiresPerformanceModeForTurbo",c.func(v_LamzuAtlantisHidClient_requiresPerformanceModeForTurbo_40,false,None,&[])),
(false,false,"linksTurboToPerformanceMode",c.func(v_LamzuAtlantisHidClient_linksTurboToPerformanceMode_41,false,None,&[])),
(false,false,"minimumDpi",c.func(v_LamzuAtlantisHidClient_minimumDpi_42,false,None,&[])),
(false,false,"maximumDpi",c.func(v_LamzuAtlantisHidClient_maximumDpi_44,false,None,&[])),
(false,false,"dpiStep",c.func(v_LamzuAtlantisHidClient_dpiStep_46,false,None,&[])),
(false,false,"maximumDpiStages",c.func(v_LamzuAtlantisHidClient_maximumDpiStages_48,false,None,&[])),
(false,false,"onboardProfileCount",c.func(v_LamzuAtlantisHidClient_onboardProfileCount_50,false,None,&[])),
(false,false,"supports",c.func(v_LamzuAtlantisHidClient_supports_52,false,None,&[])),
(false,false,"open",c.func(v_LamzuAtlantisHidClient_open_55,true,None,&[])),
(false,false,"lifecycle",c.func(v_LamzuAtlantisHidClient_lifecycle_57,true,None,&[])),
(false,false,"ensureOpen",c.func(v_LamzuAtlantisHidClient_ensureOpen_61,true,None,&[])),
(false,false,"openOnce",c.func(v_LamzuAtlantisHidClient_openOnce_64,true,None,&[])),
(false,false,"close",c.func(v_LamzuAtlantisHidClient_close_68,true,None,&[])),
(false,false,"closeOnce",c.func(v_LamzuAtlantisHidClient_closeOnce_70,true,None,&[])),
(false,false,"startNotifications",c.func(v_LamzuAtlantisHidClient_startNotifications_76,true,None,&[])),
(false,false,"displayName",c.func(v_LamzuAtlantisHidClient_displayName_77,false,None,&[])),
(false,false,"decodePollingRate",c.func(v_LamzuAtlantisHidClient_decodePollingRate_80,false,None,&[])),
(false,false,"deviceBrand",c.func(v_LamzuAtlantisHidClient_deviceBrand_84,false,None,&[])),
(false,false,"maxDpi",c.func(v_LamzuAtlantisHidClient_maxDpi_86,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_LamzuAtlantisHidClient_getDebounceMaxMs_87,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_LamzuAtlantisHidClient_getSleepOptions_88,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_LamzuAtlantisHidClient_getSupportedPollingRates_89,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_LamzuAtlantisHidClient_getDpiOptions_92,false,None,&[])),
(false,false,"isWireless",c.func(v_LamzuAtlantisHidClient_isWireless_96,false,None,&[])),
(false,false,"readStatus",c.func(v_LamzuAtlantisHidClient_readStatus_98,true,None,&[])),
(false,false,"readLiveStatus",c.func(v_LamzuAtlantisHidClient_readLiveStatus_154,true,None,&[])),
(false,false,"setPollingRate",c.func(v_LamzuAtlantisHidClient_setPollingRate_166,true,None,&[])),
(false,false,"debounceMaxMs",c.func(v_LamzuAtlantisHidClient_debounceMaxMs_174,false,None,&[])),
(false,false,"liftOffStopForCode",c.func(v_LamzuAtlantisHidClient_liftOffStopForCode_176,false,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_LamzuAtlantisHidClient_setLiftOffDistance_182,true,None,&[])),
(false,false,"setLiftOffScale",c.func(v_LamzuAtlantisHidClient_setLiftOffScale_191,true,None,&[])),
(false,false,"setAngleTuning",c.func(v_LamzuAtlantisHidClient_setAngleTuning_198,true,None,&[])),
(false,false,"factoryReset",c.func(v_LamzuAtlantisHidClient_factoryReset_204,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_LamzuAtlantisHidClient_setDebounceTime_207,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_LamzuAtlantisHidClient_setSleepTimeout_212,true,None,&[])),
(false,false,"setMotionSync",c.func(v_LamzuAtlantisHidClient_setMotionSync_219,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_LamzuAtlantisHidClient_setAngleSnapping_221,true,None,&[])),
(false,false,"setRippleControl",c.func(v_LamzuAtlantisHidClient_setRippleControl_223,true,None,&[])),
(false,false,"setLongRangeMode",c.func(v_LamzuAtlantisHidClient_setLongRangeMode_225,true,None,&[])),
(false,false,"readDpiLighting",c.func(v_LamzuAtlantisHidClient_readDpiLighting_228,true,None,&[])),
(false,false,"writeVerifiedByte",c.func(v_LamzuAtlantisHidClient_writeVerifiedByte_243,true,None,&[])),
(false,false,"setDpiLighting",c.func(v_LamzuAtlantisHidClient_setDpiLighting_248,true,None,&[])),
(false,false,"readReceiverLedModes",c.func(v_LamzuAtlantisHidClient_readReceiverLedModes_255,true,None,&[])),
(false,false,"requestReceiverLedModes",c.func(v_LamzuAtlantisHidClient_requestReceiverLedModes_258,true,None,&[])),
(false,false,"setReceiverLedModes",c.func(v_LamzuAtlantisHidClient_setReceiverLedModes_269,true,None,&[])),
(false,false,"setPerformanceMode",c.func(v_LamzuAtlantisHidClient_setPerformanceMode_284,true,None,&[])),
(false,false,"setHyperMode",c.func(v_LamzuAtlantisHidClient_setHyperMode_288,true,None,&[])),
(false,false,"setSensorMode",c.func(v_LamzuAtlantisHidClient_setSensorMode_290,true,None,&[])),
(false,false,"setTurboMode",c.func(v_LamzuAtlantisHidClient_setTurboMode_298,true,None,&[])),
(false,false,"setDpi",c.func(v_LamzuAtlantisHidClient_setDpi_303,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_LamzuAtlantisHidClient_setDpiStageValue_308,true,None,&[])),
(false,false,"writeStageAxes",c.func(v_LamzuAtlantisHidClient_writeStageAxes_312,true,None,&[])),
(false,false,"writeStage",c.func(v_LamzuAtlantisHidClient_writeStage_335,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_LamzuAtlantisHidClient_setActiveDpiStage_355,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_LamzuAtlantisHidClient_setDpiStageCount_362,true,None,&[])),
(false,false,"setDpiStageColor",c.func(v_LamzuAtlantisHidClient_setDpiStageColor_368,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_LamzuAtlantisHidClient_setButtonMapping_384,true,None,&[])),
(false,false,"setProfile",c.func(v_LamzuAtlantisHidClient_setProfile_399,true,None,&[])),
(false,false,"setFlag",c.func(v_LamzuAtlantisHidClient_setFlag_404,true,None,&[])),
(false,false,"writeLinkedFlags",c.func(v_LamzuAtlantisHidClient_writeLinkedFlags_411,true,None,&[])),
(false,false,"readAngleTuning",c.func(v_LamzuAtlantisHidClient_readAngleTuning_423,true,None,&[])),
(false,false,"patch",c.func(v_LamzuAtlantisHidClient_patch_428,false,None,&[])),
(false,false,"writeByte",c.func(v_LamzuAtlantisHidClient_writeByte_431,true,None,&[])),
(false,false,"writeField",c.func(v_LamzuAtlantisHidClient_writeField_434,true,None,&[])),
(false,false,"write",c.func(v_LamzuAtlantisHidClient_write_438,true,None,&[])),
(false,false,"readField",c.func(v_LamzuAtlantisHidClient_readField_441,true,None,&[])),
(false,false,"readRaw",c.func(v_LamzuAtlantisHidClient_readRaw_445,true,None,&[])),
(false,false,"transaction",c.func(v_LamzuAtlantisHidClient_transaction_449,true,None,&[])),
(false,false,"identify",c.func(v_LamzuAtlantisHidClient_identify_453,true,None,&[])),
(false,false,"identifyModel",c.func(v_LamzuAtlantisHidClient_identifyModel_454,true,None,&[])),
(false,false,"request",c.func(v_LamzuAtlantisHidClient_request_459,true,None,&[])),
(false,false,"exchange",c.func(v_LamzuAtlantisHidClient_exchange_465,true,None,&[])),
(false,false,"sendAndWait",c.func(v_LamzuAtlantisHidClient_sendAndWait_479,true,None,&[]))]);class});
Ok(U)
}
// LamzuAtlantisHidClient_constructor @ 60
fn v_LamzuAtlantisHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
let v_productOverride_3=Cell::new(U);
store(&v_device_2,arg(args,0));
let v_v_4=arg(args,1);store(&v_productOverride_3,if v_v_4.undef(){Null}else{v_v_4});
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
let _={let obj=this;let key=S("productOverride");c.set(obj,key,v_productOverride_3.get())?};
}
Ok(U)
}
// callback @ 67
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_11=Cell::new(U);
store(&v_report_11,arg(args,0));
Ok(B(c.eq(c.get(v_report_11.get(),S("reportId"))?,c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_REPORT_ID")?)))
}
// callback @ 65
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_search_7=caps[0];
let v_collection_9=Cell::new(U);
store(&v_collection_9,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_collection_9.get(),S("usagePage"))?,c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_9.get(),S("usage"))?,c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_USAGE")?))}else{left}};if c.truth(left){c.method(c.get(v_collection_9.get(),S("outputReports"))?,S("some"),&[c.func(v_callback_10,false,Some(this),&[])])?}else{left}};if !c.truth(left){c.method(c.get(v_collection_9.get(),S("children"))?,S("some"),&[c.val(v_search_7)])?}else{left}})
}
// LamzuAtlantisHidClient_hasConfigCollection @ 64
fn v_LamzuAtlantisHidClient_hasConfigCollection_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_6=Cell::new(U);
store(&v_device_6,arg(args,0));
{
let v_search_7=c.slot(U);
c.assign(v_search_7,c.func(v_callback_8,false,Some(this),&[v_search_7]));
return Ok(c.method(c.get(v_device_6.get(),S("collections"))?,S("some"),&[c.val(v_search_7)])?);
}
Ok(U)
}
// LamzuAtlantisHidClient_isSupported @ 71
fn v_LamzuAtlantisHidClient_isSupported_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_13=Cell::new(U);
store(&v_device_13,arg(args,0));
{

return Ok({let left=B(!c.eq(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisProduct")?,U,&[c.get(v_device_13.get(),S("vendorId"))?,c.get(v_device_13.get(),S("productId"))?])?,U));if c.truth(left){c.method(c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"LamzuAtlantisHidClient")?,S("hasConfigCollection"),&[v_device_13.get()])?}else{left}});
}
Ok(U)
}
// LamzuAtlantisHidClient_product @ 75
fn v_LamzuAtlantisHidClient_product_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.get(this,S("productOverride"))?;if left.nil(){c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisProduct")?,U,&[c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.get(this,S("device"))?,S("productId"))?])?}else{left}});
}
Ok(U)
}
// LamzuAtlantisHidClient_rateFamily @ 83
fn v_LamzuAtlantisHidClient_rateFamily_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_16: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_16 U;}optional},S("rateFamily"))?};if left.nil(){S("wired")}else{left}});
}
Ok(U)
}
// LamzuAtlantisHidClient_dpiLayout @ 93
fn v_LamzuAtlantisHidClient_dpiLayout_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_18: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_18 U;}optional},S("dpiLayout"))?};if left.nil(){S("legacy")}else{left}});
}
Ok(U)
}
// LamzuAtlantisHidClient_isSensor3955 @ 96
fn v_LamzuAtlantisHidClient_isSensor3955_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.method(this,S("dpiLayout"),&[])?,S("sensor3955"))));
}
Ok(U)
}
// LamzuAtlantisHidClient_isOm76 @ 99
fn v_LamzuAtlantisHidClient_isOm76_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.method(this,S("dpiLayout"),&[])?,S("om76"))));
}
Ok(U)
}
// LamzuAtlantisHidClient_dpiStageAddress @ 102
fn v_LamzuAtlantisHidClient_dpiStageAddress_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_22=Cell::new(U);
store(&v_stage_22,arg(args,0));
{

return Ok({if c.truth(c.method(this,S("isSensor3955"),&[])?){c.add(c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("sensor3955DpiValues"))?,D(c.num(v_stage_22.get())*c.num(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_SENSOR3955_STAGE_STRIDE")?)))}else{c.add(c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("dpiValues"))?,D(c.num(v_stage_22.get())*c.num(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_STAGE_STRIDE")?)))}});
}
Ok(U)
}
// LamzuAtlantisHidClient_dpiStageStride @ 107
fn v_LamzuAtlantisHidClient_dpiStageStride_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.method(this,S("isSensor3955"),&[])?){c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_SENSOR3955_STAGE_STRIDE")?}else{c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_STAGE_STRIDE")?}});
}
Ok(U)
}
// LamzuAtlantisHidClient_decodeDpiStage @ 110
fn v_LamzuAtlantisHidClient_decodeDpiStage_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_field_25=Cell::new(U);
store(&v_field_25,arg(args,0));
{

if c.truth(c.method(this,S("isSensor3955"),&[])?){return Ok(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisDecodeDpiStage3955")?,U,&[v_field_25.get()])?);}
if c.truth(c.method(this,S("isOm76"),&[])?){return Ok(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisDecodeDpiStageOm76")?,U,&[v_field_25.get()])?);}
return Ok(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisDecodeDpiStage")?,U,&[v_field_25.get()])?);
}
Ok(U)
}
// LamzuAtlantisHidClient_encodeDpiStage @ 117
fn v_LamzuAtlantisHidClient_encodeDpiStage_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpiX_27=Cell::new(U);
let v_dpiY_28=Cell::new(U);
store(&v_dpiX_27,arg(args,0));
let v_v_29=arg(args,1);store(&v_dpiY_28,if v_v_29.undef(){v_dpiX_27.get()}else{v_v_29});
{

if c.truth(c.method(this,S("isSensor3955"),&[])?){return Ok(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisEncodeDpiStage3955")?,U,&[v_dpiX_27.get(),v_dpiY_28.get()])?);}
if c.truth(c.method(this,S("isOm76"),&[])?){return Ok(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisEncodeDpiStageOm76")?,U,&[v_dpiX_27.get(),v_dpiY_28.get()])?);}
return Ok(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisEncodeDpiStage")?,U,&[v_dpiX_27.get()])?);
}
Ok(U)
}
// LamzuAtlantisHidClient_turboModeAddress @ 131
fn v_LamzuAtlantisHidClient_turboModeAddress_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(Null);
}
Ok(U)
}
// LamzuAtlantisHidClient_resolveSensorPerformanceState @ 141
fn v_LamzuAtlantisHidClient_resolveSensorPerformanceState_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_32=Cell::new(U);
let v_wireless_33=Cell::new(U);
store(&v_pollingRateHz_32,arg(args,0));
store(&v_wireless_33,arg(args,1));
{
let v_raw_34=Cell::new(U);
if c.truth(B(!c.truth(c.method(this,S("supportsSensorPerformanceMode"),&[])?))){return Ok(Null);}
store(&v_raw_34,{let left=c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("highPerformance"))?,D(1.0)])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth({let left=B(!c.truth(v_wireless_33.get()));if !c.truth(left){B(c.cmp(v_pollingRateHz_32.get(),D(2000.0))>=0.0)}else{left}}){{

return Ok(c.obj(&[(S("sensorMode"),S("Ultra")),
(S("sensorModeEditable"),B(false))]));
}}
return Ok(c.obj(&[(S("sensorMode"),{if c.truth(B(c.eq(v_raw_34.get(),D(0.0)))){S("Eco")}else{S("High")}}),
(S("sensorModeEditable"),B(true))]));
}
Ok(U)
}
// LamzuAtlantisHidClient_supportsSensorPerformanceMode @ 151
fn v_LamzuAtlantisHidClient_supportsSensorPerformanceMode_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// LamzuAtlantisHidClient_supportsLongDistanceCommand @ 155
fn v_LamzuAtlantisHidClient_supportsLongDistanceCommand_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// LamzuAtlantisHidClient_supportsReceiverLedCommand @ 159
fn v_LamzuAtlantisHidClient_supportsReceiverLedCommand_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// LamzuAtlantisHidClient_supportsSeparateDpiAxes @ 163
fn v_LamzuAtlantisHidClient_supportsSeparateDpiAxes_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// LamzuAtlantisHidClient_supportsDpiLighting @ 167
fn v_LamzuAtlantisHidClient_supportsDpiLighting_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// LamzuAtlantisHidClient_requiresPerformanceModeForTurbo @ 171
fn v_LamzuAtlantisHidClient_requiresPerformanceModeForTurbo_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(true));
}
Ok(U)
}
// LamzuAtlantisHidClient_linksTurboToPerformanceMode @ 174
fn v_LamzuAtlantisHidClient_linksTurboToPerformanceMode_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// LamzuAtlantisHidClient_minimumDpi @ 177
fn v_LamzuAtlantisHidClient_minimumDpi_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_43: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_43 U;}optional},S("minDpi"))?};if left.nil(){c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_MIN_DPI")?}else{left}});
}
Ok(U)
}
// LamzuAtlantisHidClient_maximumDpi @ 180
fn v_LamzuAtlantisHidClient_maximumDpi_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_45: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_45 U;}optional},S("maxDpi"))?};if left.nil(){c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_MAX_DPI")?}else{left}});
}
Ok(U)
}
// LamzuAtlantisHidClient_dpiStep @ 183
fn v_LamzuAtlantisHidClient_dpiStep_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_47: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_47 U;}optional},S("dpiStep"))?};if left.nil(){c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_DPI_STEP")?}else{left}});
}
Ok(U)
}
// LamzuAtlantisHidClient_maximumDpiStages @ 186
fn v_LamzuAtlantisHidClient_maximumDpiStages_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_49: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_49 U;}optional},S("maxDpiStages"))?};if left.nil(){c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_MAX_DPI_STAGES")?}else{left}});
}
Ok(U)
}
// LamzuAtlantisHidClient_onboardProfileCount @ 189
fn v_LamzuAtlantisHidClient_onboardProfileCount_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_51: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_51 U;}optional},S("profileCount"))?};if left.nil(){c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_PROFILE_COUNT")?}else{left}});
}
Ok(U)
}
// LamzuAtlantisHidClient_supports @ 192
fn v_LamzuAtlantisHidClient_supports_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_53=Cell::new(U);
store(&v_control_53,arg(args,0));
{

return Ok({let left='v_opt_54: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_54 U;}optional},v_control_53.get())?};if left.nil(){B(true)}else{left}});
}
Ok(U)
}
// callback @ 201
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("closed");c.set(obj,key,B(false))?};
let _=c.wait(c.method(this,S("ensureOpen"),&[])?)?;
}
Ok(U)
}
// LamzuAtlantisHidClient_open @ 200
fn v_LamzuAtlantisHidClient_open_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("lifecycle"),&[c.func(v_callback_56,true,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 215
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LamzuAtlantisHidClient_lifecycle @ 213
fn v_LamzuAtlantisHidClient_lifecycle_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_58=Cell::new(U);
store(&v_operation_58,arg(args,0));
{
let v_run_59=Cell::new(U);
store(&v_run_59,c.method(c.get(this,S("lifecycleQueue"))?,S("then"),&[v_operation_58.get(),v_operation_58.get()])?);
let _={let obj=this;let key=S("lifecycleQueue");c.set(obj,key,c.method(v_run_59.get(),S("catch"),&[c.func(v_callback_60,false,Some(this),&[])])?)?};
return Ok(c.wait(v_run_59.get())?);
}
Ok(U)
}
// callback @ 223
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_63=Cell::new(U);
store(&v_error_63,arg(args,0));
{

let _={let obj=this;let key=S("opening");c.set(obj,key,Null)?};
return Err(v_error_63.get());
}
Ok(U)
}
// LamzuAtlantisHidClient_ensureOpen @ 222
fn v_LamzuAtlantisHidClient_ensureOpen_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("opening");let old=c.get(obj,key)?;let new={let left=old;if left.nil(){c.method(c.method(this,S("openOnce"),&[])?,S("catch"),&[c.func(v_callback_62,false,Some(this),&[])])?}else{left}};c.set(obj,key,new)?;new};
let _=c.wait(c.get(this,S("opening"))?)?;
}
Ok(U)
}
// callback @ 234
fn v_callback_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_66=Cell::new(U);
store(&v_event_66,arg(args,0));
{
let v_view_67=Cell::new(U);
if c.truth({let left=B(!c.eq(c.get(v_event_66.get(),S("reportId"))?,c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_REPORT_ID")?));if !c.truth(left){B(!c.truth(c.get(this,S("pending"))?))}else{left}}){return Ok(U);}
store(&v_view_67,c.get(v_event_66.get(),S("data"))?);
let _=c.method(this,S("pending"),&[c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_67.get(),S("buffer"))?,S("slice"),&[c.get(v_view_67.get(),S("byteOffset"))?,c.add(c.get(v_view_67.get(),S("byteOffset"))?,c.get(v_view_67.get(),S("byteLength"))?)])?])?])?;
}
Ok(U)
}
// LamzuAtlantisHidClient_openOnce @ 229
fn v_LamzuAtlantisHidClient_openOnce_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(c.get(this,S("listener"))?){return Ok(U);}
let _={let obj=this;let key=S("listener");c.set(obj,key,c.func(v_callback_65,false,Some(this),&[]))?};
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("listener"))?])?;
}
Ok(U)
}
// callback @ 249
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("closeOnce"),&[])?)
}
// LamzuAtlantisHidClient_close @ 248
fn v_LamzuAtlantisHidClient_close_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("lifecycle"),&[c.func(v_callback_69,false,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 269
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LamzuAtlantisHidClient_closeOnce @ 251
fn v_LamzuAtlantisHidClient_closeOnce_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_abort_71=Cell::new(U);
let v_opening_72=Cell::new(U);
let _={let obj=this;let key=S("closed");c.set(obj,key,B(true))?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("stagesY");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("longRangeState");c.set(obj,key,U)?};
let _={let obj=this;let key=S("midSettled");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("handshakeModel");c.set(obj,key,U)?};
let _={let obj=this;let key=S("nextMidQueryAt");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("nextReceiverLedReadAt");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("pending");c.set(obj,key,Null)?};
store(&v_abort_71,c.get(this,S("abortPending"))?);
let _={let obj=this;let key=S("abortPending");c.set(obj,key,Null)?};
let _='v_opt_73: {c.call({let optional=v_abort_71.get();if optional.nil(){break 'v_opt_73 U;}optional},U,&[])?};
store(&v_opening_72,c.get(this,S("opening"))?);
let _={let obj=this;let key=S("opening");c.set(obj,key,Null)?};
let _=c.wait('v_opt_74: {{let recv=v_opening_72.get();if recv.nil(){break 'v_opt_74 U;}c.method(recv,S("catch"),&[c.func(v_callback_75,false,Some(this),&[])])?}})?;
if c.truth(c.get(this,S("listener"))?){let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("listener"))?])?;}
let _={let obj=this;let key=S("listener");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// LamzuAtlantisHidClient_startNotifications @ 283
fn v_LamzuAtlantisHidClient_startNotifications_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// LamzuAtlantisHidClient_displayName @ 286
fn v_LamzuAtlantisHidClient_displayName_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_known_78=Cell::new(U);
let v_model_79=Cell::new(U);
store(&v_known_78,c.method(this,S("product"),&[])?);
if c.truth(B(!c.truth(v_known_78.get()))){return Ok({let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("Lamzu")}else{left}});}
store(&v_model_79,{if c.truth(c.get(v_known_78.get(),S("wireless"))?){c.get(this,S("handshakeModel"))?}else{c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisModelFromProductName")?,U,&[c.get(c.get(this,S("device"))?,S("productName"))?])?}});
return Ok(c.concat(&[S(""),{let left=c.get(v_known_78.get(),S("brand"))?;if left.nil(){S("Lamzu")}else{left}},S(" "),{let left=v_model_79.get();if left.nil(){c.get(v_known_78.get(),S("model"))?}else{left}},S("")]));
}
Ok(U)
}
// LamzuAtlantisHidClient_decodePollingRate @ 301
fn v_LamzuAtlantisHidClient_decodePollingRate_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_81=Cell::new(U);
store(&v_raw_81,arg(args,0));
{
let v_rate_82=Cell::new(U);
store(&v_rate_82,c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisDecodePollingRate")?,U,&[v_raw_81.get(),c.method(this,S("rateFamily"),&[])?])?);
if c.truth({let left=B(c.eq(v_rate_82.get(),Null));if !c.truth(left){c.method(this,S("isWireless"),&[])?}else{left}}){return Ok(v_rate_82.get());}
return Ok(c.method(c.global("Math"),S("min"),&[v_rate_82.get(),c.method(c.global("Math"),S("max"),&{let mut v_v_83=Vec::new();v_v_83.extend(c.items(c.method(this,S("getSupportedPollingRates"),&[])?)?);v_v_83})?])?);
}
Ok(U)
}
// LamzuAtlantisHidClient_deviceBrand @ 307
fn v_LamzuAtlantisHidClient_deviceBrand_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_85: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_85 U;}optional},S("brand"))?};if left.nil(){S("Lamzu")}else{left}});
}
Ok(U)
}
// LamzuAtlantisHidClient_maxDpi @ 310
fn v_LamzuAtlantisHidClient_maxDpi_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("maximumDpi"),&[])?);
}
Ok(U)
}
// LamzuAtlantisHidClient_getDebounceMaxMs @ 313
fn v_LamzuAtlantisHidClient_getDebounceMaxMs_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("debounceMaxMs"),&[])?);
}
Ok(U)
}
// LamzuAtlantisHidClient_getSleepOptions @ 316
fn v_LamzuAtlantisHidClient_getSleepOptions_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_SLEEP_OPTIONS")?);
}
Ok(U)
}
// LamzuAtlantisHidClient_getSupportedPollingRates @ 319
fn v_LamzuAtlantisHidClient_getSupportedPollingRates_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_90=Vec::new();v_v_90.extend(c.items({let left='v_opt_91: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_91 U;}optional},S("pollingRates"))?};if left.nil(){c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)])}else{left}})?);v_v_90}));
}
Ok(U)
}
// LamzuAtlantisHidClient_getDpiOptions @ 322
fn v_LamzuAtlantisHidClient_getDpiOptions_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_93=Cell::new(U);
if c.truth(c.method(this,S("isOm76"),&[])?){return Ok(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisOm76DpiOptions")?,U,&[c.method(this,S("minimumDpi"),&[])?,c.method(this,S("maximumDpi"),&[])?])?);}
store(&v_options_93,c.list(&[]));
{let v_dpi_95=Cell::new(U);store(&v_dpi_95,c.method(this,S("minimumDpi"),&[])?);'v_loop_94: while c.truth(B(c.cmp(v_dpi_95.get(),c.method(this,S("maximumDpi"),&[])?)<=0.0)){c.step()?;'v_loop_94_next: {let _=c.method(v_options_93.get(),S("push"),&[v_dpi_95.get()])?;}let _={let old=v_dpi_95.get();let new=c.add(old,c.method(this,S("dpiStep"),&[])?);store(&v_dpi_95,new);new};}}
return Ok(v_options_93.get());
}
Ok(U)
}
// LamzuAtlantisHidClient_isWireless @ 330
fn v_LamzuAtlantisHidClient_isWireless_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_known_97=Cell::new(U);
store(&v_known_97,c.method(this,S("product"),&[])?);
if c.truth(v_known_97.get()){return Ok(c.get(v_known_97.get(),S("wireless"))?);}
return Ok(c.method(c.pattern("receiver|dongle","i"),S("test"),&[{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("")}else{left}}])?);
}
Ok(U)
}
// callback @ 375
fn v_callback_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_141=Cell::new(U);
store(&v_value_141,arg(args,0));
Ok(c.method(c.method(v_value_141.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// callback @ 430
fn v_callback_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_147=Cell::new(U);
let v_length_148=Cell::new(U);
store(&v_address_147,arg(args,0));
store(&v_length_148,arg(args,1));
Ok(c.method(this,S("readRaw"),&[v_address_147.get(),v_length_148.get()])?)
}
// callback @ 479
fn v_callback_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_liftOffStopCodes_112=caps[0];
let v_stop_153=Cell::new(U);
store(&v_stop_153,arg(args,0));
Ok(B(!c.eq(c.get(c.val(v_liftOffStopCodes_112),v_stop_153.get())?,U)))
}
// callback @ 338
fn v_callback_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_live_99=caps[0];


{
let v_battery_102=Cell::new(U);
let v_profileCount_103=Cell::new(U);
let v_activeProfile_104=Cell::new(U);
let v_pollingRaw_105=Cell::new(U);
let v_stageCount_106=Cell::new(U);
let v_stageIndex_107=Cell::new(U);
let v_stages_108=Cell::new(U);
let v_stagesY_109=Cell::new(U);
let v_colors_110=Cell::new(U);
let v_liftOffMillimetres_111=Cell::new(U);
let v_liftOffStopCodes_112=c.slot(U);
let v_liftOffRaw_113=Cell::new(U);
let v_liftOffScale_114=Cell::new(U);
let v_liftOffDistance_115=Cell::new(U);
let v_debounceMs_116=Cell::new(U);
let v_sleepRaw_117=Cell::new(U);
let v_motionSync_118=Cell::new(U);
let v_angleSnapping_119=Cell::new(U);
let v_rippleControl_120=Cell::new(U);
let v_performanceMode_121=Cell::new(U);
let v_hyperMode_122=Cell::new(U);
let v_pollingRateHz_123=Cell::new(U);
let v_wireless_124=Cell::new(U);
let v_sensorState_125=Cell::new(U);
let v_turboAddress_126=Cell::new(U);
let v_turboMode_127=Cell::new(U);
let v_longRangeMode_128=Cell::new(U);
let v_receiverLedModes_129=Cell::new(U);
let v_dpiLighting_130=Cell::new(U);
let v_angleTuning_131=Cell::new(U);
let v_keys_132=Cell::new(U);
let v_buttonMappings_133=Cell::new(U);
if c.truth({let left=c.val(v_live_99);if c.truth(left){c.get(this,S("lastStatus"))?}else{left}}){{
let v_named_134=Cell::new(U);
store(&v_named_134,c.method(this,S("displayName"),&[])?);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth(B(c.eq(c.method(this,S("displayName"),&[])?,v_named_134.get()))){return Ok(c.wait(c.method(this,S("readLiveStatus"),&[c.get(this,S("lastStatus"))?])?)?);}
}}
let _=c.wait(c.method(this,S("identify"),&[])?)?;
store(&v_battery_102,c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisDecodeBattery")?,U,&[c.wait(c.method(this,S("request"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_COMMAND")?,S("batteryLevel"))?])?)?])?);
store(&v_profileCount_103,c.method(this,S("onboardProfileCount"),&[])?);
store(&v_activeProfile_104,{if c.truth(B(c.cmp(v_profileCount_103.get(),D(0.0))>0.0)){{let left=c.get(c.wait(c.method(this,S("request"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_COMMAND")?,S("getCurrentConfig"))?])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}}}else{Null}});
if c.truth(B(c.eq(c.get(this,S("firmware"))?,Null))){{

let _={let obj=this;let key=S("firmware");c.set(obj,key,{let left=c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisDecodeFirmware")?,U,&[S("Mouse"),c.wait(c.method(this,S("request"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_COMMAND")?,S("readVersionId"))?])?)?])?;if left.nil(){S("Mouse firmware unavailable")}else{left}})?};
}}
store(&v_pollingRaw_105,{let left=c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("reportRate"))?,D(1.0)])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_stageCount_106,c.method(c.global("Math"),S("min"),&[{let left=c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("dpiStageCount"))?,D(1.0)])?)?,D(0.0))?;if left.nil(){D(1.0)}else{left}},c.method(this,S("maximumDpiStages"),&[])?])?);
store(&v_stageIndex_107,c.method(c.global("Math"),S("min"),&[{let left=c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("currentDpi"))?,D(1.0)])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}},c.method(c.global("Math"),S("max"),&[D(c.num(v_stageCount_106.get())-c.num(D(1.0))),D(0.0)])?])?);
store(&v_stages_108,c.list(&[]));
store(&v_stagesY_109,c.list(&[]));
store(&v_colors_110,c.list(&[]));
{let v_stage_136=Cell::new(U);store(&v_stage_136,D(0.0));'v_loop_135: while c.truth(B(c.cmp(v_stage_136.get(),v_stageCount_106.get())<0.0)){c.step()?;'v_loop_135_next: {{
let v_address_137=Cell::new(U);
let v_decoded_138=Cell::new(U);
let v_color_139=Cell::new(U);
store(&v_address_137,c.method(this,S("dpiStageAddress"),&[v_stage_136.get()])?);
store(&v_decoded_138,c.method(this,S("decodeDpiStage"),&[c.wait(c.method(this,S("readRaw"),&[v_address_137.get(),c.method(this,S("dpiStageStride"),&[])?])?)?])?);
if c.truth(B(!c.truth(v_decoded_138.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse returned a corrupt DPI stage from address "),v_address_137.get(),S(".")])])?);}
let _=c.method(v_stages_108.get(),S("push"),&[c.get(v_decoded_138.get(),S("x"))?])?;
let _=c.method(v_stagesY_109.get(),S("push"),&[c.get(v_decoded_138.get(),S("y"))?])?;
store(&v_color_139,c.wait(c.method(this,S("readField"),&[c.add(c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("dpiStageColors"))?,D(c.num(v_stage_136.get())*c.num(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_STAGE_STRIDE")?))),D(3.0)])?)?);
let _=c.method(v_colors_110.get(),S("push"),&[c.concat(&[S("#"),c.method(c.method(c.list(&{let mut v_v_142=Vec::new();v_v_142.extend(c.items(v_color_139.get())?);v_v_142}),S("map"),&[c.func(v_callback_140,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")])])?;
}}let _={let old=v_stage_136.get();let new=c.add(old,D(1.0));store(&v_stage_136,new);new};}}
store(&v_liftOffMillimetres_111,'v_opt_143: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_143 U;}optional},S("liftOffMillimetres"))?});
c.assign(v_liftOffStopCodes_112,'v_opt_144: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_144 U;}optional},S("liftOffStopCodes"))?});
store(&v_liftOffRaw_113,{if c.truth({let left={let left=c.method(this,S("supports"),&[S("supportsLiftOffDistance")])?;if !c.truth(left){v_liftOffMillimetres_111.get()}else{left}};if !c.truth(left){c.val(v_liftOffStopCodes_112)}else{left}}){{let left=c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("liftOffDistance"))?,D(1.0)])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}}}else{Null}});
store(&v_liftOffScale_114,{if c.truth({let left=v_liftOffMillimetres_111.get();if c.truth(left){B(!c.eq(v_liftOffRaw_113.get(),Null))}else{left}}){c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisLiftOffScale")?,U,&[v_liftOffRaw_113.get(),v_liftOffMillimetres_111.get()])?}else{U}});
store(&v_liftOffDistance_115,{if c.truth(c.val(v_liftOffStopCodes_112)){c.method(this,S("liftOffStopForCode"),&[v_liftOffRaw_113.get()])?}else{{if c.truth(v_liftOffScale_114.get()){c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisNearestLiftOffStop")?,U,&[c.get(v_liftOffScale_114.get(),S("millimetres"))?])?}else{{if c.truth({let left=B(c.eq(v_liftOffRaw_113.get(),Null));if !c.truth(left){v_liftOffMillimetres_111.get()}else{left}}){Null}else{c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisDecodeLiftOffDistance")?,U,&[v_liftOffRaw_113.get()])?}}}}}});
store(&v_debounceMs_116,{let left=c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("debounceTime"))?,D(1.0)])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_sleepRaw_117,{if c.truth(c.method(this,S("supports"),&[S("supportsSleepTimeout")])?){{let left=c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("sleepTime"))?,D(1.0)])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}}}else{Null}});
store(&v_motionSync_118,{if c.truth(c.method(this,S("supports"),&[S("supportsMotionSync")])?){B(c.eq(c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("motionSync"))?,D(1.0)])?)?,D(0.0))?,D(1.0)))}else{U}});
store(&v_angleSnapping_119,{if c.truth(c.method(this,S("supports"),&[S("supportsAngleSnapping")])?){B(c.eq(c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("angleSnapping"))?,D(1.0)])?)?,D(0.0))?,D(1.0)))}else{U}});
store(&v_rippleControl_120,{if c.truth(c.method(this,S("supports"),&[S("supportsRippleControl")])?){B(c.eq(c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("rippleControl"))?,D(1.0)])?)?,D(0.0))?,D(1.0)))}else{U}});
store(&v_performanceMode_121,{if c.truth(c.method(this,S("supports"),&[S("supportsPerformanceMode")])?){B(c.eq(c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("performanceState"))?,D(1.0)])?)?,D(0.0))?,D(1.0)))}else{U}});
store(&v_hyperMode_122,{if c.truth(c.method(this,S("supports"),&[S("supportsHyperMode")])?){B(c.eq(c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("highPerformance"))?,D(1.0)])?)?,D(0.0))?,D(1.0)))}else{U}});
store(&v_pollingRateHz_123,{let left={let left=c.method(this,S("decodePollingRate"),&[v_pollingRaw_105.get()])?;if left.nil(){c.get(c.method(this,S("getSupportedPollingRates"),&[])?,D(0.0))?}else{left}};if left.nil(){D(1000.0)}else{left}});
store(&v_wireless_124,c.method(this,S("isWireless"),&[])?);
store(&v_sensorState_125,c.wait(c.method(this,S("resolveSensorPerformanceState"),&[v_pollingRateHz_123.get(),v_wireless_124.get()])?)?);
store(&v_turboAddress_126,c.method(this,S("turboModeAddress"),&[])?);
store(&v_turboMode_127,{if c.truth(B(c.eq(v_turboAddress_126.get(),Null))){U}else{B(!c.eq(c.get(c.wait(c.method(this,S("readRaw"),&[v_turboAddress_126.get(),D(1.0)])?)?,D(0.0))?,D(0.0)))}});
store(&v_longRangeMode_128,{if c.truth(c.method(this,S("supportsLongDistanceCommand"),&[])?){{let left=c.get(this,S("longRangeState"))?;if left.nil(){B(false)}else{left}}}else{U}});
store(&v_receiverLedModes_129,{if c.truth({let left=v_wireless_124.get();if c.truth(left){c.method(this,S("supportsReceiverLedCommand"),&[])?}else{left}}){c.wait(c.method(this,S("readReceiverLedModes"),&[])?)?}else{U}});
store(&v_dpiLighting_130,{if c.truth(c.method(this,S("supportsDpiLighting"),&[])?){c.wait(c.method(this,S("readDpiLighting"),&[])?)?}else{U}});
store(&v_angleTuning_131,{if c.truth(B(c.eq('v_opt_145: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_145 U;}optional},S("supportsAngleTuning"))?},B(true)))){c.wait(c.method(this,S("readAngleTuning"),&[])?)?}else{U}});
store(&v_keys_132,c.wait(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionReadKeyTable")?,U,&[c.func(v_callback_146,false,Some(this),&[])])?)?);
store(&v_buttonMappings_133,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeButtonMappings")?,U,&[v_keys_132.get(),D(0.0)])?);
let _={let obj=this;let key=S("stagesY");c.set(obj,key,v_stagesY_109.get())?};
return Ok({let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_149=c.obj(&[]);c.set(v_obj_149,S("brand"),c.method(this,S("deviceBrand"),&[])?)?;
c.set(v_obj_149,S("name"),c.method(this,S("displayName"),&[])?)?;
c.set(v_obj_149,S("ui"),{let v_obj_150=c.obj(&[]);c.set(v_obj_150,S("family"),S("lamzu-atlantis"))?;
c.set(v_obj_150,S("forceShowBattery"),B(true))?;
c.set(v_obj_150,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_150,S("hideSignalCard"),B(true))?;
c.set(v_obj_150,S("showAdvancedSection"),B(true))?;
c.set(v_obj_150,S("dpiStageEditor"),{let v_obj_151=c.obj(&[]);c.set(v_obj_151,S("maxStages"),c.method(this,S("maximumDpiStages"),&[])?)?;
c.set(v_obj_151,S("countEditable"),B(true))?;
c.set(v_obj_151,S("minDpi"),c.method(this,S("minimumDpi"),&[])?)?;
c.set(v_obj_151,S("maxDpi"),c.method(this,S("maximumDpi"),&[])?)?;
c.set(v_obj_151,S("stepDpi"),c.method(this,S("dpiStep"),&[])?)?;
c.copy(v_obj_151,{if c.truth(c.method(this,S("isOm76"),&[])?){c.obj(&[(S("dpiValues"),c.method(this,S("getDpiOptions"),&[])?)])}else{c.obj(&[])}})?;v_obj_151})?;
c.copy(v_obj_150,{if c.truth(v_dpiLighting_130.get()){c.obj(&[(S("dpiLighting"),c.obj(&[(S("modes"),c.list(&[D(0.0),D(1.0),D(2.0)])),
(S("brightness"),c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0),D(6.0),D(7.0),D(8.0),D(9.0),D(10.0)])),
(S("speed"),c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0)]))]))])}else{c.obj(&[])}})?;v_obj_150})?;
c.set(v_obj_149,S("batteryPercent"),c.get(v_battery_102.get(),S("percent"))?)?;
c.set(v_obj_149,S("batteryVoltageMv"),c.get(v_battery_102.get(),S("millivolts"))?)?;
c.set(v_obj_149,S("batteryState"),{if c.truth(c.get(v_battery_102.get(),S("charging"))?){S("Charging")}else{S("Discharging")}})?;
c.set(v_obj_149,S("dpi"),{let left={let left=c.get(v_stages_108.get(),v_stageIndex_107.get())?;if left.nil(){c.get(v_stages_108.get(),D(0.0))?}else{left}};if left.nil(){c.method(this,S("minimumDpi"),&[])?}else{left}})?;
c.set(v_obj_149,S("dpiY"),{let left={let left=c.get(v_stagesY_109.get(),v_stageIndex_107.get())?;if left.nil(){c.get(v_stagesY_109.get(),D(0.0))?}else{left}};if left.nil(){c.method(this,S("minimumDpi"),&[])?}else{left}})?;
c.set(v_obj_149,S("dpiStages"),v_stages_108.get())?;
c.copy(v_obj_149,{if c.truth(c.method(this,S("supportsSeparateDpiAxes"),&[])?){c.obj(&[(S("dpiStagesY"),v_stagesY_109.get())])}else{c.obj(&[])}})?;
c.set(v_obj_149,S("dpiStageColors"),v_colors_110.get())?;
c.set(v_obj_149,S("activeDpiStage"),v_stageIndex_107.get())?;
c.set(v_obj_149,S("pollingRateHz"),v_pollingRateHz_123.get())?;
c.set(v_obj_149,S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?)?;
c.set(v_obj_149,S("activeProfile"),{if c.truth(B(c.eq(v_activeProfile_104.get(),Null))){Null}else{c.add(v_activeProfile_104.get(),D(1.0))}})?;
c.copy(v_obj_149,{if c.truth(B(c.cmp(v_profileCount_103.get(),D(0.0))>0.0)){c.obj(&[(S("profileCount"),v_profileCount_103.get())])}else{c.obj(&[])}})?;
c.set(v_obj_149,S("connectionType"),{if c.truth(v_wireless_124.get()){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_149,S("connectionDetail"),{if c.truth(v_wireless_124.get()){S("2.4 GHz receiver")}else{S("Wired USB")}})?;
c.set(v_obj_149,S("debounceMs"),v_debounceMs_116.get())?;
c.copy(v_obj_149,{if c.truth(B(!c.eq(v_sleepRaw_117.get(),Null))){c.obj(&[(S("sleepTimeout"),{if c.truth(B(c.cmp(v_sleepRaw_117.get(),D(0.0))>0.0)){D(c.num(v_sleepRaw_117.get())*c.num(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_TIMER_STEP_SECONDS")?))}else{Null}})])}else{c.obj(&[])}})?;
c.set(v_obj_149,S("liftOffDistance"),v_liftOffDistance_115.get())?;
c.copy(v_obj_149,{if c.truth(B(!c.eq(v_liftOffScale_114.get(),U))){c.obj(&[(S("liftOffScale"),v_liftOffScale_114.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_149,{if c.truth(c.val(v_liftOffStopCodes_112)){c.obj(&[(S("supportedLiftOffDistances"),c.method(c.list(&[S("Low"),S("Medium"),S("High")]),S("filter"),&[c.func(v_callback_152,false,Some(this),&[v_liftOffStopCodes_112])])?)])}else{c.obj(&[])}})?;
c.copy(v_obj_149,{if c.truth(B(!c.eq(v_motionSync_118.get(),U))){c.obj(&[(S("motionSync"),v_motionSync_118.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_149,{if c.truth(B(!c.eq(v_angleSnapping_119.get(),U))){c.obj(&[(S("angleSnapping"),v_angleSnapping_119.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_149,{if c.truth(B(!c.eq(v_rippleControl_120.get(),U))){c.obj(&[(S("rippleControl"),v_rippleControl_120.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_149,{if c.truth(B(!c.eq(v_performanceMode_121.get(),U))){c.obj(&[(S("performanceMode"),v_performanceMode_121.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_149,{if c.truth(B(!c.eq(v_hyperMode_122.get(),U))){c.obj(&[(S("hyperMode"),v_hyperMode_122.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_149,{let left=v_sensorState_125.get();if left.nil(){c.obj(&[])}else{left}})?;
c.copy(v_obj_149,{if c.truth(B(!c.eq(v_turboMode_127.get(),U))){c.obj(&[(S("turboMode"),v_turboMode_127.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_149,{if c.truth(B(!c.eq(v_longRangeMode_128.get(),U))){c.obj(&[(S("longRangeMode"),v_longRangeMode_128.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_149,{if c.truth(B(!c.eq(v_receiverLedModes_129.get(),U))){c.obj(&[(S("receiverLedModes"),v_receiverLedModes_129.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_149,{let left=v_dpiLighting_130.get();if left.nil(){c.obj(&[])}else{left}})?;
c.copy(v_obj_149,{if c.truth(B(!c.eq(v_angleTuning_131.get(),U))){c.obj(&[(S("angleTuning"),v_angleTuning_131.get())])}else{c.obj(&[])}})?;
c.set(v_obj_149,S("buttonMappings"),v_buttonMappings_133.get())?;
c.set(v_obj_149,S("buttonOptions"),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_SHARED_BUTTON_OPTIONS")?)?;
c.set(v_obj_149,S("firmware"),c.list(&[c.get(this,S("firmware"))?]))?;v_obj_149})?});
}
Ok(U)
}
// LamzuAtlantisHidClient_readStatus @ 336
fn v_LamzuAtlantisHidClient_readStatus_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_live_99=c.slot(U);
let v_v_100=arg(args,0);c.assign(v_live_99,if v_v_100.undef(){B(false)}else{v_v_100});
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_101,true,Some(this),&[v_live_99])])?)?);
}
Ok(U)
}
// LamzuAtlantisHidClient_readLiveStatus @ 498
fn v_LamzuAtlantisHidClient_readLiveStatus_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_previous_155=Cell::new(U);
store(&v_previous_155,arg(args,0));
{
let v_battery_156=Cell::new(U);
let v_pollingRaw_157=Cell::new(U);
let v_stages_158=Cell::new(U);
let v_stageIndex_159=Cell::new(U);
let v_dpi_160=Cell::new(U);
let v_pollingRateHz_161=Cell::new(U);
let v_wireless_162=Cell::new(U);
let v_sensorState_163=Cell::new(U);
let v_receiverLedModes_164=Cell::new(U);
store(&v_battery_156,c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisDecodeBattery")?,U,&[c.wait(c.method(this,S("request"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_COMMAND")?,S("batteryLevel"))?])?)?])?);
store(&v_pollingRaw_157,{let left=c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("reportRate"))?,D(1.0)])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_stages_158,{let left=c.get(v_previous_155.get(),S("dpiStages"))?;if left.nil(){c.list(&[])}else{left}});
store(&v_stageIndex_159,c.method(c.global("Math"),S("min"),&[{let left={let left=c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("currentDpi"))?,D(1.0)])?)?,D(0.0))?;if left.nil(){c.get(v_previous_155.get(),S("activeDpiStage"))?}else{left}};if left.nil(){D(0.0)}else{left}},c.method(c.global("Math"),S("max"),&[D(c.num(c.get(v_stages_158.get(),S("length"))?)-c.num(D(1.0))),D(0.0)])?])?);
store(&v_dpi_160,c.get(v_stages_158.get(),v_stageIndex_159.get())?);
store(&v_pollingRateHz_161,{let left=c.method(this,S("decodePollingRate"),&[v_pollingRaw_157.get()])?;if left.nil(){c.get(v_previous_155.get(),S("pollingRateHz"))?}else{left}});
store(&v_wireless_162,c.method(this,S("isWireless"),&[])?);
store(&v_sensorState_163,{if c.truth(B(!c.eq(v_pollingRateHz_161.get(),c.get(v_previous_155.get(),S("pollingRateHz"))?))){c.wait(c.method(this,S("resolveSensorPerformanceState"),&[v_pollingRateHz_161.get(),v_wireless_162.get()])?)?}else{Null}});
store(&v_receiverLedModes_164,{if c.truth({let left={let left=v_wireless_162.get();if c.truth(left){c.method(this,S("supportsReceiverLedCommand"),&[])?}else{left}};if c.truth(left){B(c.eq(c.get(v_previous_155.get(),S("receiverLedModes"))?,U))}else{left}}){c.wait(c.method(this,S("readReceiverLedModes"),&[])?)?}else{U}});
return Ok({let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_165=c.obj(&[]);c.copy(v_obj_165,v_previous_155.get())?;
c.set(v_obj_165,S("name"),c.method(this,S("displayName"),&[])?)?;
c.set(v_obj_165,S("batteryPercent"),c.get(v_battery_156.get(),S("percent"))?)?;
c.set(v_obj_165,S("batteryVoltageMv"),c.get(v_battery_156.get(),S("millivolts"))?)?;
c.set(v_obj_165,S("batteryState"),{if c.truth(c.get(v_battery_156.get(),S("charging"))?){S("Charging")}else{S("Discharging")}})?;
c.set(v_obj_165,S("pollingRateHz"),v_pollingRateHz_161.get())?;
c.copy(v_obj_165,{let left=v_sensorState_163.get();if left.nil(){c.obj(&[])}else{left}})?;
c.copy(v_obj_165,{if c.truth(B(!c.eq(v_receiverLedModes_164.get(),U))){c.obj(&[(S("receiverLedModes"),v_receiverLedModes_164.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_165,{if c.truth(B(c.eq(v_dpi_160.get(),U))){c.obj(&[])}else{c.obj(&[(S("activeDpiStage"),v_stageIndex_159.get()),
(S("dpi"),v_dpi_160.get()),
(S("dpiY"),{let left=c.get(c.get(this,S("stagesY"))?,v_stageIndex_159.get())?;if left.nil(){v_dpi_160.get()}else{left}})])}})?;v_obj_165})?});
}
Ok(U)
}
// callback @ 532
fn v_callback_168(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_167=caps[0];


{
let v_supported_169=Cell::new(U);
let v_encoded_170=Cell::new(U);
let v_confirmed_171=Cell::new(U);
let v_sensorState_172=Cell::new(U);
store(&v_supported_169,c.method(this,S("getSupportedPollingRates"),&[])?);
store(&v_encoded_170,c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisEncodePollingRate")?,U,&[c.val(v_pollingRateHz_167),c.method(this,S("rateFamily"),&[])?])?);
if c.truth({let left=B(c.eq(v_encoded_170.get(),Null));if !c.truth(left){B(!c.truth(c.method(v_supported_169.get(),S("includes"),&[c.val(v_pollingRateHz_167)])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),c.val(v_pollingRateHz_167),S(" Hz.")])])?);
}}
store(&v_confirmed_171,c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisDecodePollingRate")?,U,&[c.wait(c.method(this,S("writeByte"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("reportRate"))?,v_encoded_170.get()])?)?,c.method(this,S("rateFamily"),&[])?])?);
if c.truth(B(!c.eq(v_confirmed_171.get(),c.val(v_pollingRateHz_167)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_confirmed_171.get();if left.nil(){S("an unknown rate")}else{left}},S(" instead of "),c.val(v_pollingRateHz_167),S(" Hz.")])])?);
}}
store(&v_sensorState_172,c.wait(c.method(this,S("resolveSensorPerformanceState"),&[v_confirmed_171.get(),c.method(this,S("isWireless"),&[])?])?)?);
let _=c.method(this,S("patch"),&[{let v_obj_173=c.obj(&[]);c.set(v_obj_173,S("pollingRateHz"),v_confirmed_171.get())?;
c.copy(v_obj_173,{let left=v_sensorState_172.get();if left.nil(){c.obj(&[])}else{left}})?;v_obj_173}])?;
return Ok(v_confirmed_171.get());
}
Ok(U)
}
// LamzuAtlantisHidClient_setPollingRate @ 531
fn v_LamzuAtlantisHidClient_setPollingRate_166(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_167=c.slot(U);
c.assign(v_pollingRateHz_167,arg(args,0));
{

return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_168,true,Some(this),&[v_pollingRateHz_167])])?)?);
}
Ok(U)
}
// LamzuAtlantisHidClient_debounceMaxMs @ 547
fn v_LamzuAtlantisHidClient_debounceMaxMs_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_175: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_175 U;}optional},S("maxDebounceMs"))?};if left.nil(){c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"DEBOUNCE_MAX_MS")?}else{left}});
}
Ok(U)
}
// callback @ 554
fn v_callback_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_table_178=caps[0];
let v_code_177=caps[1];
let v_stop_181=Cell::new(U);
store(&v_stop_181,arg(args,0));
Ok(B(c.eq(c.get(c.val(v_table_178),v_stop_181.get())?,c.val(v_code_177))))
}
// LamzuAtlantisHidClient_liftOffStopForCode @ 550
fn v_LamzuAtlantisHidClient_liftOffStopForCode_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_177=c.slot(U);
c.assign(v_code_177,arg(args,0));
{
let v_table_178=c.slot(U);
c.assign(v_table_178,'v_opt_179: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_179 U;}optional},S("liftOffStopCodes"))?});
if c.truth({let left=B(!c.truth(c.val(v_table_178)));if !c.truth(left){B(c.eq(c.val(v_code_177),Null))}else{left}}){return Ok(Null);}
return Ok({let left=c.method(c.list(&[S("Low"),S("Medium"),S("High")]),S("find"),&[c.func(v_callback_180,false,Some(this),&[v_table_178,v_code_177])])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 557
fn v_callback_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_183=caps[0];


{
let v_stopCodes_185=Cell::new(U);
let v_encoded_186=Cell::new(U);
let v_confirmed_187=Cell::new(U);
store(&v_stopCodes_185,'v_opt_188: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_188 U;}optional},S("liftOffStopCodes"))?});
if c.truth(v_stopCodes_185.get()){{
let v_code_189=Cell::new(U);
let v_confirmed_190=Cell::new(U);
store(&v_code_189,c.get(v_stopCodes_185.get(),c.val(v_value_183))?);
if c.truth(B(c.eq(v_code_189.get(),U))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support a "),c.method(c.val(v_value_183),S("toLowerCase"),&[])?,S(" lift-off distance.")])])?);
}}
store(&v_confirmed_190,c.method(this,S("liftOffStopForCode"),&[c.wait(c.method(this,S("writeByte"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("liftOffDistance"))?,v_code_189.get()])?)?])?);
if c.truth(B(!c.eq(v_confirmed_190.get(),c.val(v_value_183)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),c.method(c.call(c.global("String"),U,&[v_confirmed_190.get()])?,S("toLowerCase"),&[])?,S(" lift-off distance instead of "),c.method(c.val(v_value_183),S("toLowerCase"),&[])?,S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("liftOffDistance"),v_confirmed_190.get())])])?;
return Ok(v_confirmed_190.get());
}}
if c.truth(B(!c.truth(c.method(this,S("supports"),&[S("supportsLiftOffDistance")])?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose a configurable lift-off distance.")])?);
}}
store(&v_encoded_186,c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisEncodeLiftOffDistance")?,U,&[c.val(v_value_183)])?);
if c.truth(B(c.eq(v_encoded_186.get(),Null))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support a "),c.method(c.val(v_value_183),S("toLowerCase"),&[])?,S(" lift-off distance.")])])?);
}}
store(&v_confirmed_187,c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisDecodeLiftOffDistance")?,U,&[c.wait(c.method(this,S("writeByte"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("liftOffDistance"))?,v_encoded_186.get()])?)?])?);
if c.truth(B(!c.eq(v_confirmed_187.get(),c.val(v_value_183)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),c.method(c.call(c.global("String"),U,&[v_confirmed_187.get()])?,S("toLowerCase"),&[])?,S(" lift-off distance instead of "),c.method(c.val(v_value_183),S("toLowerCase"),&[])?,S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("liftOffDistance"),v_confirmed_187.get())])])?;
return Ok(v_confirmed_187.get());
}
Ok(U)
}
// LamzuAtlantisHidClient_setLiftOffDistance @ 556
fn v_LamzuAtlantisHidClient_setLiftOffDistance_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_183=c.slot(U);
c.assign(v_value_183,arg(args,0));
{

return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_184,true,Some(this),&[v_value_183])])?)?);
}
Ok(U)
}
// callback @ 588
fn v_callback_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_192=caps[0];


{
let v_millimetres_194=Cell::new(U);
let v_confirmed_195=Cell::new(U);
let v_scale_196=Cell::new(U);
store(&v_millimetres_194,'v_opt_197: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_197 U;}optional},S("liftOffMillimetres"))?});
if c.truth(B(!c.truth(v_millimetres_194.get()))){return Err(c.new_(c.global("Error"),&[S("This mouse does not expose a lift-off scale.")])?);}
if c.truth(B(c.eq(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisLiftOffScale")?,U,&[c.val(v_code_192),v_millimetres_194.get()])?,Null))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Lift-off must be a code between 1 and "),c.get(v_millimetres_194.get(),S("length"))?,S(".")])])?);
}}
store(&v_confirmed_195,c.wait(c.method(this,S("writeByte"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("liftOffDistance"))?,c.val(v_code_192)])?)?);
store(&v_scale_196,c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisLiftOffScale")?,U,&[v_confirmed_195.get(),v_millimetres_194.get()])?);
if c.truth({let left=B(!c.eq(v_confirmed_195.get(),c.val(v_code_192)));if !c.truth(left){B(!c.truth(v_scale_196.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept lift-off code "),v_confirmed_195.get(),S(" instead of "),c.val(v_code_192),S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("liftOffScale"),v_scale_196.get()),
(S("liftOffDistance"),c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisNearestLiftOffStop")?,U,&[c.get(v_scale_196.get(),S("millimetres"))?])?)])])?;
return Ok(v_confirmed_195.get());
}
Ok(U)
}
// LamzuAtlantisHidClient_setLiftOffScale @ 587
fn v_LamzuAtlantisHidClient_setLiftOffScale_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_192=c.slot(U);
c.assign(v_code_192,arg(args,0));
{

return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_193,true,Some(this),&[v_code_192])])?)?);
}
Ok(U)
}
// callback @ 605
fn v_callback_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_degrees_199=caps[0];


{
let v_stored_201=Cell::new(U);
let v_confirmed_202=Cell::new(U);
if c.truth(B(!c.eq('v_opt_203: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_203 U;}optional},S("supportsAngleTuning"))?},B(true)))){return Err(c.new_(c.global("Error"),&[S("This mouse does not expose angle tuning.")])?);}
if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_degrees_199)])?));if !c.truth(left){B(c.cmp(c.method(c.global("Math"),S("abs"),&[c.val(v_degrees_199)])?,c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"ANGLE_TUNING_MAX_DEGREES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Angle tuning must be a whole number of degrees between -"),c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"ANGLE_TUNING_MAX_DEGREES")?,S(" and "),c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"ANGLE_TUNING_MAX_DEGREES")?,S(".")])])?);
}}
if c.truth({let left=B(!c.eq(c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("angleTuneState"))?,D(1.0)])?)?,D(0.0))?,D(1.0)));if c.truth(left){B(!c.eq(c.wait(c.method(this,S("writeByte"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("angleTuneState"))?,D(1.0)])?)?,D(1.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not switch angle tuning on.")])?);
}}
store(&v_stored_201,c.wait(c.method(this,S("writeByte"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("angleTune"))?,c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisEncodeAngleTuning")?,U,&[c.val(v_degrees_199)])?])?)?);
store(&v_confirmed_202,c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisDecodeAngleTuning")?,U,&[v_stored_201.get()])?);
if c.truth(B(!c.eq(v_confirmed_202.get(),c.val(v_degrees_199)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),v_confirmed_202.get(),S(" degree angle instead of "),c.val(v_degrees_199),S(".")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("angleTuning"),v_confirmed_202.get())])])?;
return Ok(v_confirmed_202.get());
}
Ok(U)
}
// LamzuAtlantisHidClient_setAngleTuning @ 604
fn v_LamzuAtlantisHidClient_setAngleTuning_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_199=c.slot(U);
c.assign(v_degrees_199,arg(args,0));
{

return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_200,true,Some(this),&[v_degrees_199])])?)?);
}
Ok(U)
}
// callback @ 633
fn v_callback_205(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.eq('v_opt_206: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_206 U;}optional},S("supportsFactoryReset"))?},B(true)))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose a settings restore.")])?);
}}
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("stagesY");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("longRangeState");c.set(obj,key,U)?};
let _=c.wait(c.method(this,S("exchange"),&[c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_CLEAR_SETTINGS")?,D(0.0),c.list(&[]),c.obj(&[(S("timeoutMs"),c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"RESTORE_TIMEOUT_MS")?),
(S("attempts"),D(1.0))])])?)?;
}
Ok(U)
}
// LamzuAtlantisHidClient_factoryReset @ 632
fn v_LamzuAtlantisHidClient_factoryReset_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("transaction"),&[c.func(v_callback_205,true,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 644
fn v_callback_209(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_208=caps[0];


{
let v_max_210=Cell::new(U);
let v_confirmed_211=Cell::new(U);
store(&v_max_210,c.method(this,S("debounceMaxMs"),&[])?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_milliseconds_208)])?));if !c.truth(left){B(c.cmp(c.val(v_milliseconds_208),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_milliseconds_208),v_max_210.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Debounce must be a whole number of milliseconds between 0 and "),v_max_210.get(),S(".")])])?);
}}
store(&v_confirmed_211,c.wait(c.method(this,S("writeByte"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("debounceTime"))?,c.val(v_milliseconds_208)])?)?);
if c.truth(B(!c.eq(v_confirmed_211.get(),c.val(v_milliseconds_208)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_211.get(),S(" ms of debounce instead of "),c.val(v_milliseconds_208),S(" ms.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("debounceMs"),v_confirmed_211.get())])])?;
return Ok(v_confirmed_211.get());
}
Ok(U)
}
// LamzuAtlantisHidClient_setDebounceTime @ 643
fn v_LamzuAtlantisHidClient_setDebounceTime_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_208=c.slot(U);
c.assign(v_milliseconds_208,arg(args,0));
{

return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_209,true,Some(this),&[v_milliseconds_208])])?)?);
}
Ok(U)
}
// callback @ 658
fn v_callback_214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_seconds_213=caps[0];


{
let v_units_215=Cell::new(U);
let v_confirmed_216=Cell::new(U);
if c.truth(B(!c.truth(c.method(this,S("supports"),&[S("supportsSleepTimeout")])?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose a configurable sleep timeout.")])?);
}}
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_seconds_213)])?));if !c.truth(left){B(c.cmp(c.val(v_seconds_213),c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_TIMER_STEP_SECONDS")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_seconds_213),c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_MAX_TIMER_SECONDS")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(c.val(v_seconds_213))%c.num(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_TIMER_STEP_SECONDS")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The sleep timeout must be a whole number of "),c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_TIMER_STEP_SECONDS")?,S("-second steps up to "),c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_MAX_TIMER_SECONDS")?,S(" seconds.")])])?);
}}
store(&v_units_215,D(c.num(c.val(v_seconds_213))/c.num(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_TIMER_STEP_SECONDS")?)));
store(&v_confirmed_216,D(c.num(c.wait(c.method(this,S("writeByte"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("sleepTime"))?,v_units_215.get()])?)?)*c.num(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_TIMER_STEP_SECONDS")?)));
if c.truth(B(!c.eq(v_confirmed_216.get(),c.val(v_seconds_213)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),v_confirmed_216.get(),S(" second sleep timeout instead of "),c.val(v_seconds_213),S(" seconds.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("sleepTimeout"),v_confirmed_216.get())])])?;
if c.truth(B(c.eq('v_opt_217: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_217 U;}optional},S("mirrorSleepToPerformanceTime"))?},B(true)))){{
let v_mirrored_218=Cell::new(U);
store(&v_mirrored_218,c.wait(c.method(this,S("writeByte"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("performanceTime"))?,v_units_215.get()])?)?);
if c.truth(B(!c.eq(v_mirrored_218.get(),v_units_215.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),D(c.num(v_mirrored_218.get())*c.num(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_TIMER_STEP_SECONDS")?)),S(" seconds in its performance timer instead of "),c.val(v_seconds_213),S(".")])])?);
}}
}}
return Ok(v_confirmed_216.get());
}
Ok(U)
}
// LamzuAtlantisHidClient_setSleepTimeout @ 657
fn v_LamzuAtlantisHidClient_setSleepTimeout_212(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_213=c.slot(U);
c.assign(v_seconds_213,arg(args,0));
{

return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_214,true,Some(this),&[v_seconds_213])])?)?);
}
Ok(U)
}
// LamzuAtlantisHidClient_setMotionSync @ 683
fn v_LamzuAtlantisHidClient_setMotionSync_219(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_220=Cell::new(U);
store(&v_enabled_220,arg(args,0));
{

if c.truth(B(!c.truth(c.method(this,S("supports"),&[S("supportsMotionSync")])?))){return Err(c.new_(c.global("Error"),&[S("This mouse does not expose Motion Sync.")])?);}
return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("motionSync"))?,v_enabled_220.get(),S("motionSync"),S("Motion Sync")])?)?);
}
Ok(U)
}
// LamzuAtlantisHidClient_setAngleSnapping @ 688
fn v_LamzuAtlantisHidClient_setAngleSnapping_221(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_222=Cell::new(U);
store(&v_enabled_222,arg(args,0));
{

if c.truth(B(!c.truth(c.method(this,S("supports"),&[S("supportsAngleSnapping")])?))){return Err(c.new_(c.global("Error"),&[S("This mouse does not expose angle snapping.")])?);}
return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("angleSnapping"))?,v_enabled_222.get(),S("angleSnapping"),S("angle snapping")])?)?);
}
Ok(U)
}
// LamzuAtlantisHidClient_setRippleControl @ 693
fn v_LamzuAtlantisHidClient_setRippleControl_223(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_224=Cell::new(U);
store(&v_enabled_224,arg(args,0));
{

if c.truth(B(!c.truth(c.method(this,S("supports"),&[S("supportsRippleControl")])?))){return Err(c.new_(c.global("Error"),&[S("This mouse does not expose ripple control.")])?);}
return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("rippleControl"))?,v_enabled_224.get(),S("rippleControl"),S("ripple control")])?)?);
}
Ok(U)
}
// callback @ 702
fn v_callback_227(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_226=caps[0];


{

let _=c.wait(c.method(this,S("request"),&[D(22.0),D(0.0),c.list(&[{if c.truth(c.val(v_enabled_226)){D(1.0)}else{D(0.0)}},D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0)])])?)?;
let _={let obj=this;let key=S("longRangeState");c.set(obj,key,c.val(v_enabled_226))?};
let _=c.method(this,S("patch"),&[c.obj(&[(S("longRangeMode"),c.val(v_enabled_226))])])?;
return Ok(c.val(v_enabled_226));
}
Ok(U)
}
// LamzuAtlantisHidClient_setLongRangeMode @ 698
fn v_LamzuAtlantisHidClient_setLongRangeMode_225(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_226=c.slot(U);
c.assign(v_enabled_226,arg(args,0));
{

if c.truth(B(!c.truth(c.method(this,S("supportsLongDistanceCommand"),&[])?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose a long-distance mode.")])?);
}}
return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_227,true,Some(this),&[v_enabled_226])])?)?);
}
Ok(U)
}
// LamzuAtlantisHidClient_readDpiLighting @ 709
fn v_LamzuAtlantisHidClient_readDpiLighting_228(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_fields_229=Cell::new(U);
let v_values_230=Cell::new(U);
let v_mode_231=Cell::new(U);
let v_brightness_232=Cell::new(U);
let v_speed_233=Cell::new(U);
let v_enabled_234=Cell::new(U);
store(&v_fields_229,c.wait(c.method(this,S("readRaw"),&[c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"FLASH_DPI_LED_MODE")?,c.add(D(c.num(c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"FLASH_DPI_LED_ENABLED")?)-c.num(c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"FLASH_DPI_LED_MODE")?)),D(2.0))])?)?);
store(&v_values_230,c.list(&[]));
{let v_offset_236=Cell::new(U);store(&v_offset_236,D(0.0));'v_loop_235: while c.truth(B(c.cmp(v_offset_236.get(),c.get(v_fields_229.get(),S("length"))?)<0.0)){c.step()?;'v_loop_235_next: {{
let v_field_237=Cell::new(U);
store(&v_field_237,c.method(v_fields_229.get(),S("subarray"),&[v_offset_236.get(),c.add(v_offset_236.get(),D(2.0))])?);
if c.truth(B(!c.truth(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisFieldIsIntact")?,U,&[v_field_237.get()])?))){return Ok(U);}
let _=c.method(v_values_230.get(),S("push"),&[{let left=c.get(v_field_237.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}}])?;
}}let _={let old=v_offset_236.get();let new=c.add(old,D(2.0));store(&v_offset_236,new);new};}}
let v_v_238=v_values_230.get();let v_v_239=c.get(v_v_238,D(0.0))?;store(&v_mode_231,if v_v_239.undef(){D(1.0)}else{v_v_239});let v_v_240=c.get(v_v_238,D(1.0))?;store(&v_brightness_232,if v_v_240.undef(){D(0.0)}else{v_v_240});let v_v_241=c.get(v_v_238,D(2.0))?;store(&v_speed_233,if v_v_241.undef(){D(0.0)}else{v_v_241});let v_v_242=c.get(v_v_238,D(3.0))?;store(&v_enabled_234,if v_v_242.undef(){D(0.0)}else{v_v_242});
return Ok(c.obj(&[(S("dpiLedMode"),c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeDpiLightMode")?,U,&[v_mode_231.get(),v_enabled_234.get()])?),
(S("dpiLedBrightness"),c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeDpiLightBrightness")?,U,&[v_brightness_232.get()])?),
(S("dpiLedSpeed"),c.method(c.global("Math"),S("min"),&[D(5.0),c.method(c.global("Math"),S("max"),&[D(1.0),{let left=v_speed_233.get();if !c.truth(left){D(3.0)}else{left}}])?])?)]));
}
Ok(U)
}
// LamzuAtlantisHidClient_writeVerifiedByte @ 725
fn v_LamzuAtlantisHidClient_writeVerifiedByte_243(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_244=Cell::new(U);
let v_target_245=Cell::new(U);
let v_label_246=Cell::new(U);
store(&v_address_244,arg(args,0));
store(&v_target_245,arg(args,1));
store(&v_label_246,arg(args,2));
{
let v_stored_247=Cell::new(U);
store(&v_stored_247,c.wait(c.method(this,S("writeByte"),&[v_address_244.get(),v_target_245.get()])?)?);
if c.truth(B(!c.eq(v_stored_247.get(),v_target_245.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_label_246.get(),S(" at "),v_stored_247.get(),S(" instead of "),v_target_245.get(),S(".")])])?);
}}
}
Ok(U)
}
// callback @ 744
fn v_callback_252(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_249=caps[0];
let v_brightness_250=caps[1];
let v_speed_251=caps[2];


{

{let result=match (||->Result<Flow,V>{{

if c.truth(B(c.eq(c.val(v_mode_249),D(0.0)))){{
let v_stored_253=Cell::new(U);
let _=c.wait(c.method(this,S("writeVerifiedByte"),&[c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"FLASH_DPI_LED_ENABLED")?,D(0.0),S("DPI LED enable")])?)?;
store(&v_stored_253,c.wait(c.method(this,S("readDpiLighting"),&[])?)?);
if c.truth(B(!c.truth(v_stored_253.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse returned corrupt DPI LED settings.")])?);}
let _=c.method(this,S("patch"),&[v_stored_253.get()])?;
return Ok(Flow::Return(c.obj(&[(S("mode"),c.get(v_stored_253.get(),S("dpiLedMode"))?),
(S("brightness"),c.get(v_stored_253.get(),S("dpiLedBrightness"))?),
(S("speed"),c.get(v_stored_253.get(),S("dpiLedSpeed"))?)])));
}}
let _=c.wait(c.method(this,S("writeVerifiedByte"),&[c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"FLASH_DPI_LED_MODE")?,c.val(v_mode_249),S("DPI LED mode")])?)?;
let _=c.wait(c.method(this,S("writeVerifiedByte"),&[c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"FLASH_DPI_LED_BRIGHTNESS")?,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionEncodeDpiLightBrightness")?,U,&[c.val(v_brightness_250)])?,S("DPI LED brightness")])?)?;
let _=c.wait(c.method(this,S("writeVerifiedByte"),&[c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"FLASH_DPI_LED_SPEED")?,c.val(v_speed_251),S("DPI LED speed")])?)?;
let _=c.wait(c.method(this,S("writeVerifiedByte"),&[c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"FLASH_DPI_LED_ENABLED")?,D(1.0),S("DPI LED enable")])?)?;
let _=c.method(this,S("patch"),&[c.obj(&[(S("dpiLedMode"),c.val(v_mode_249)),
(S("dpiLedBrightness"),c.val(v_brightness_250)),
(S("dpiLedSpeed"),c.val(v_speed_251))])])?;
return Ok(Flow::Return(c.obj(&[(S("mode"),c.val(v_mode_249)),
(S("brightness"),c.val(v_brightness_250)),
(S("speed"),c.val(v_speed_251))])));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_254=Cell::new(U);store(&v_error_254,caught);{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
return Err(v_error_254.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// LamzuAtlantisHidClient_setDpiLighting @ 731
fn v_LamzuAtlantisHidClient_setDpiLighting_248(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_249=c.slot(U);
let v_brightness_250=c.slot(U);
let v_speed_251=c.slot(U);
c.assign(v_mode_249,arg(args,0));
c.assign(v_brightness_250,arg(args,1));
c.assign(v_speed_251,arg(args,2));
{

if c.truth(B(!c.truth(c.method(this,S("supportsDpiLighting"),&[])?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose DPI LED lighting.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_mode_249)])?));if !c.truth(left){B(c.cmp(c.val(v_mode_249),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_mode_249),D(2.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("DPI LED mode must be 0 (Off), 1 (Always On), or 2 (Breathing).")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_brightness_250)])?));if !c.truth(left){B(c.cmp(c.val(v_brightness_250),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_brightness_250),D(10.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("DPI LED brightness must be between 1 and 10.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_speed_251)])?));if !c.truth(left){B(c.cmp(c.val(v_speed_251),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_speed_251),D(5.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("DPI LED speed must be between 1 and 5.")])?);
}}
return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_252,true,Some(this),&[v_mode_249,v_brightness_250,v_speed_251])])?)?);
}
Ok(U)
}
// callback @ 770
fn v_callback_257(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LamzuAtlantisHidClient_readReceiverLedModes @ 767
fn v_LamzuAtlantisHidClient_readReceiverLedModes_255(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_modes_256=Cell::new(U);
if c.truth(B(c.cmp(c.method(c.global("Date"),S("now"),&[])?,c.get(this,S("nextReceiverLedReadAt"))?)<0.0)){return Ok(U);}
store(&v_modes_256,c.wait(c.method(c.method(this,S("requestReceiverLedModes"),&[])?,S("catch"),&[c.func(v_callback_257,false,Some(this),&[])])?)?);
if c.truth({let left=B(!c.truth(v_modes_256.get()));if c.truth(left){B(!c.truth(c.get(this,S("closed"))?))}else{left}}){let _={let obj=this;let key=S("nextReceiverLedReadAt");c.set(obj,key,c.add(c.method(c.global("Date"),S("now"),&[])?,c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"IDENTIFY_RETRY_MS")?))?};}
return Ok(v_modes_256.get());
}
Ok(U)
}
// callback @ 778
fn v_callback_267(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_268=Cell::new(U);
store(&v_mode_268,arg(args,0));
Ok(B(c.cmp(v_mode_268.get(),D(3.0))<=0.0))
}
// LamzuAtlantisHidClient_requestReceiverLedModes @ 775
fn v_LamzuAtlantisHidClient_requestReceiverLedModes_258(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_first_259=Cell::new(U);
let v_second_260=Cell::new(U);
let v_third_261=Cell::new(U);
let v_modes_262=Cell::new(U);
let v_v_263=c.wait(c.method(this,S("request"),&[D(45.0),D(0.0),c.list(&[])])?)?;let v_v_264=c.get(v_v_263,D(0.0))?;store(&v_first_259,if v_v_264.undef(){D(0.0)}else{v_v_264});let v_v_265=c.get(v_v_263,D(1.0))?;store(&v_second_260,if v_v_265.undef(){D(0.0)}else{v_v_265});let v_v_266=c.get(v_v_263,D(2.0))?;store(&v_third_261,if v_v_266.undef(){D(0.0)}else{v_v_266});
store(&v_modes_262,c.list(&[v_first_259.get(),v_second_260.get(),v_third_261.get()]));
return Ok({if c.truth(c.method(v_modes_262.get(),S("every"),&[c.func(v_callback_267,false,Some(this),&[])])?){v_modes_262.get()}else{U}});
}
Ok(U)
}
// callback @ 785
fn v_callback_272(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_273=Cell::new(U);
store(&v_mode_273,arg(args,0));
Ok({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_mode_273.get()])?));if !c.truth(left){B(c.cmp(v_mode_273.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_mode_273.get(),D(3.0))>0.0)}else{left}})
}
// callback @ 793
fn v_callback_279(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_280=Cell::new(U);
store(&v_resolve_280,arg(args,0));
Ok(c.method(c.global("globalThis"),S("setTimeout"),&[v_resolve_280.get(),c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"RECEIVER_LED_SETTLE_MS")?])?)
}
// callback @ 788
fn v_callback_274(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_snapshot_271=caps[0];


{

{let result=match (||->Result<Flow,V>{{
let v_stored_275=Cell::new(U);
let _=c.wait(c.method(this,S("request"),&[D(44.0),D(0.0),c.list(&[c.get(c.val(v_snapshot_271),D(0.0))?,c.get(c.val(v_snapshot_271),D(1.0))?,c.get(c.val(v_snapshot_271),D(2.0))?,D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0)])])?)?;
store(&v_stored_275,c.wait(c.method(this,S("requestReceiverLedModes"),&[])?)?);
{let v_attempt_277=Cell::new(U);store(&v_attempt_277,D(1.0));'v_loop_276: while c.truth({let left=B(c.cmp(v_attempt_277.get(),c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"RECEIVER_LED_CONFIRM_ATTEMPTS")?)<0.0);if c.truth(left){B(!c.eq('v_opt_278: {{let recv=v_stored_275.get();if recv.nil(){break 'v_opt_278 U;}c.method(recv,S("join"),&[])?}},c.method(c.val(v_snapshot_271),S("join"),&[])?))}else{left}}){c.step()?;'v_loop_276_next: {{

let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_279,false,Some(this),&[])])?)?;
let _={store(&v_stored_275,c.wait(c.method(this,S("requestReceiverLedModes"),&[])?)?)};
}}let _={let old=v_attempt_277.get();let new=c.add(old,D(1.0));store(&v_attempt_277,new);new};}}
if c.truth(B(!c.eq('v_opt_281: {{let recv=v_stored_275.get();if recv.nil(){break 'v_opt_281 U;}c.method(recv,S("join"),&[])?}},c.method(c.val(v_snapshot_271),S("join"),&[])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The receiver kept LED modes "),{let left='v_opt_282: {{let recv=v_stored_275.get();if recv.nil(){break 'v_opt_282 U;}c.method(recv,S("join"),&[S(", ")])?}};if left.nil(){S("unknown")}else{left}},S(" instead of "),c.method(c.val(v_snapshot_271),S("join"),&[S(", ")])?,S(".")])])?);
}}
let _={let obj=this;let key=S("nextReceiverLedReadAt");c.set(obj,key,D(0.0))?};
let _=c.method(this,S("patch"),&[c.obj(&[(S("receiverLedModes"),c.val(v_snapshot_271))])])?;
return Ok(Flow::Return(c.val(v_snapshot_271)));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_283=Cell::new(U);store(&v_error_283,caught);{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
return Err(v_error_283.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// LamzuAtlantisHidClient_setReceiverLedModes @ 780
fn v_LamzuAtlantisHidClient_setReceiverLedModes_269(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_modes_270=Cell::new(U);
store(&v_modes_270,arg(args,0));
{
let v_snapshot_271=c.slot(U);
if c.truth({let left=B(!c.truth(c.method(this,S("supportsReceiverLedCommand"),&[])?));if !c.truth(left){B(!c.truth(c.method(this,S("isWireless"),&[])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose wireless receiver LED modes.")])?);
}}
c.assign(v_snapshot_271,c.list(&[c.get(v_modes_270.get(),D(0.0))?,c.get(v_modes_270.get(),D(1.0))?,c.get(v_modes_270.get(),D(2.0))?]));
if c.truth({let left=B(!c.eq(c.get(v_modes_270.get(),S("length"))?,D(3.0)));if !c.truth(left){c.method(c.val(v_snapshot_271),S("some"),&[c.func(v_callback_272,false,Some(this),&[])])?}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Receiver LED modes must be three integers from 0 to 3.")])?);
}}
return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_274,true,Some(this),&[v_snapshot_271])])?)?);
}
Ok(U)
}
// callback @ 819
fn v_callback_287(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_turboAddress_286=caps[0];


{

let _=c.wait(c.method(this,S("writeLinkedFlags"),&[c.obj(&[(S("address"),c.val(v_turboAddress_286)),
(S("field"),S("turboMode")),
(S("label"),S("turbo mode"))]),c.obj(&[(S("address"),c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("performanceState"))?),
(S("field"),S("performanceMode")),
(S("label"),S("competition mode"))]),B(false)])?)?;
return Ok(B(false));
}
Ok(U)
}
// LamzuAtlantisHidClient_setPerformanceMode @ 809
fn v_LamzuAtlantisHidClient_setPerformanceMode_284(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_285=Cell::new(U);
store(&v_enabled_285,arg(args,0));
{
let v_turboAddress_286=c.slot(U);
if c.truth(B(!c.truth(c.method(this,S("supports"),&[S("supportsPerformanceMode")])?))){return Err(c.new_(c.global("Error"),&[S("This mouse does not expose performance mode.")])?);}
c.assign(v_turboAddress_286,c.method(this,S("turboModeAddress"),&[])?);
if c.truth({let left={let left=v_enabled_285.get();if !c.truth(left){B(c.eq(c.val(v_turboAddress_286),Null))}else{left}};if !c.truth(left){B(!c.truth(c.method(this,S("linksTurboToPerformanceMode"),&[])?))}else{left}}){{

return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("performanceState"))?,v_enabled_285.get(),S("performanceMode"),S("competition mode")])?)?);
}}
return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_287,true,Some(this),&[v_turboAddress_286])])?)?);
}
Ok(U)
}
// LamzuAtlantisHidClient_setHyperMode @ 824
fn v_LamzuAtlantisHidClient_setHyperMode_288(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_289=Cell::new(U);
store(&v_enabled_289,arg(args,0));
{

if c.truth(B(!c.truth(c.method(this,S("supports"),&[S("supportsHyperMode")])?))){return Err(c.new_(c.global("Error"),&[S("This mouse does not expose a high-performance mode.")])?);}
return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("highPerformance"))?,v_enabled_289.get(),S("hyperMode"),S("high performance")])?)?);
}
Ok(U)
}
// callback @ 836
fn v_callback_292(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_291=caps[0];


{
let v_pollingRaw_293=Cell::new(U);
let v_pollingRateHz_294=Cell::new(U);
let v_target_295=Cell::new(U);
let v_stored_296=Cell::new(U);
let v_confirmed_297=Cell::new(U);
if c.truth(B(!c.truth(c.method(this,S("isWireless"),&[])?))){{

return Err(c.new_(c.global("Error"),&[S("Sensor performance mode is locked to Corded over a wired connection.")])?);
}}
store(&v_pollingRaw_293,{let left=c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("reportRate"))?,D(1.0)])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_pollingRateHz_294,{let left={let left=c.method(this,S("decodePollingRate"),&[v_pollingRaw_293.get()])?;if left.nil(){c.get(c.method(this,S("getSupportedPollingRates"),&[])?,D(0.0))?}else{left}};if left.nil(){D(1000.0)}else{left}});
if c.truth(B(c.cmp(v_pollingRateHz_294.get(),D(2000.0))>=0.0)){{

return Err(c.new_(c.global("Error"),&[S("Sensor performance mode is locked to Corded at 2,000 Hz or higher.")])?);
}}
store(&v_target_295,{if c.truth(B(c.eq(c.val(v_mode_291),S("Eco")))){D(0.0)}else{D(1.0)}});
store(&v_stored_296,c.wait(c.method(this,S("writeByte"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("highPerformance"))?,v_target_295.get()])?)?);
store(&v_confirmed_297,{if c.truth(B(c.eq(v_stored_296.get(),D(0.0)))){S("Eco")}else{S("High")}});
if c.truth(B(!c.eq(v_stored_296.get(),v_target_295.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left sensor mode on "),{if c.truth(B(c.eq(v_confirmed_297.get(),S("Eco")))){S("LP")}else{S("HP")}},S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("sensorMode"),v_confirmed_297.get()),
(S("sensorModeEditable"),B(true))])])?;
return Ok(v_confirmed_297.get());
}
Ok(U)
}
// LamzuAtlantisHidClient_setSensorMode @ 829
fn v_LamzuAtlantisHidClient_setSensorMode_290(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_291=c.slot(U);
c.assign(v_mode_291,arg(args,0));
{

if c.truth(B(!c.truth(c.method(this,S("supportsSensorPerformanceMode"),&[])?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose a sensor performance mode.")])?);
}}
if c.truth(B(c.eq(c.val(v_mode_291),S("Ultra")))){{

return Err(c.new_(c.global("Error"),&[S("Corded mode is automatic at 2,000 Hz or higher and cannot be selected manually.")])?);
}}
return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_292,true,Some(this),&[v_mode_291])])?)?);
}
Ok(U)
}
// callback @ 862
fn v_callback_300(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_299=caps[0];


{
let v_address_301=Cell::new(U);
let v_confirmed_302=Cell::new(U);
store(&v_address_301,c.method(this,S("turboModeAddress"),&[])?);
if c.truth(B(c.eq(v_address_301.get(),Null))){return Err(c.new_(c.global("Error"),&[S("This mouse does not expose a turbo frame-rate mode.")])?);}
if c.truth({let left={let left=c.val(v_enabled_299);if c.truth(left){c.method(this,S("requiresPerformanceModeForTurbo"),&[])?}else{left}};if c.truth(left){B(!c.eq(c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("performanceState"))?,D(1.0)])?)?,D(0.0))?,D(1.0)))}else{left}}){{

if c.truth(B(!c.truth(c.method(this,S("linksTurboToPerformanceMode"),&[])?))){{

return Err(c.new_(c.global("Error"),&[S("20,000 FPS mode requires performance mode to be turned on first.")])?);
}}
let _=c.wait(c.method(this,S("writeLinkedFlags"),&[c.obj(&[(S("address"),c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("performanceState"))?),
(S("field"),S("performanceMode")),
(S("label"),S("competition mode"))]),c.obj(&[(S("address"),v_address_301.get()),
(S("field"),S("turboMode")),
(S("label"),S("turbo mode"))]),B(true)])?)?;
return Ok(B(true));
}}
store(&v_confirmed_302,B(c.eq(c.wait(c.method(this,S("writeByte"),&[v_address_301.get(),{if c.truth(c.val(v_enabled_299)){D(1.0)}else{D(0.0)}}])?)?,D(1.0))));
if c.truth(B(!c.eq(v_confirmed_302.get(),c.val(v_enabled_299)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left turbo mode "),{if c.truth(v_confirmed_302.get()){S("on")}else{S("off")}},S(".")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("turboMode"),v_confirmed_302.get())])])?;
return Ok(v_confirmed_302.get());
}
Ok(U)
}
// LamzuAtlantisHidClient_setTurboMode @ 861
fn v_LamzuAtlantisHidClient_setTurboMode_298(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_299=c.slot(U);
c.assign(v_enabled_299,arg(args,0));
{

return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_300,true,Some(this),&[v_enabled_299])])?)?);
}
Ok(U)
}
// callback @ 883
fn v_callback_305(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_304=caps[0];


{
let v_stage_306=Cell::new(U);
store(&v_stage_306,{let left={let left='v_opt_307: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_307 U;}optional},S("activeDpiStage"))?};if left.nil(){c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("currentDpi"))?,D(1.0)])?)?,D(0.0))?}else{left}};if left.nil(){D(0.0)}else{left}});
return Ok(c.wait(c.method(this,S("writeStage"),&[v_stage_306.get(),c.val(v_dpi_304)])?)?);
}
Ok(U)
}
// LamzuAtlantisHidClient_setDpi @ 882
fn v_LamzuAtlantisHidClient_setDpi_303(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_304=c.slot(U);
c.assign(v_dpi_304,arg(args,0));
{

return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_305,true,Some(this),&[v_dpi_304])])?)?);
}
Ok(U)
}
// callback @ 891
fn v_callback_311(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_309=caps[0];
let v_dpi_310=caps[1];


Ok(c.method(this,S("writeStage"),&[c.val(v_stage_309),c.val(v_dpi_310)])?)
}
// LamzuAtlantisHidClient_setDpiStageValue @ 890
fn v_LamzuAtlantisHidClient_setDpiStageValue_308(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_309=c.slot(U);
let v_dpi_310=c.slot(U);
c.assign(v_stage_309,arg(args,0));
c.assign(v_dpi_310,arg(args,1));
{

return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_311,false,Some(this),&[v_stage_309,v_dpi_310])])?)?);
}
Ok(U)
}
// callback @ 894
fn v_callback_316(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_313=caps[0];
let v_dpiX_314=caps[1];
let v_dpiY_315=caps[2];


{
let v_maxStages_317=Cell::new(U);
let v_minDpi_318=Cell::new(U);
let v_maxDpi_319=Cell::new(U);
let v_dpiStep_320=Cell::new(U);
let v_address_321=Cell::new(U);
let v_record_322=Cell::new(U);
store(&v_maxStages_317,c.method(this,S("maximumDpiStages"),&[])?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_313)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_313),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_313),v_maxStages_317.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no DPI stage "),c.add(c.val(v_stage_313),D(1.0)),S(".")])])?);
}}
store(&v_minDpi_318,c.method(this,S("minimumDpi"),&[])?);
store(&v_maxDpi_319,c.method(this,S("maximumDpi"),&[])?);
store(&v_dpiStep_320,c.method(this,S("dpiStep"),&[])?);
{'v_loop_323: for elem in c.items(c.list(&[c.val(v_dpiX_314),c.val(v_dpiY_315)]))?{c.step()?;let v_value_324=Cell::new(U);store(&v_value_324,elem);'v_loop_323_next: {{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_324.get()])?));if !c.truth(left){B(c.cmp(v_value_324.get(),v_minDpi_318.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_324.get(),v_maxDpi_319.get())>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(D(c.num(v_value_324.get())-c.num(v_minDpi_318.get())))%c.num(v_dpiStep_320.get())),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI must be between "),v_minDpi_318.get(),S(" and "),v_maxDpi_319.get(),S(" in "),v_dpiStep_320.get(),S("-DPI steps.")])])?);
}}
}}}}
store(&v_address_321,c.method(this,S("dpiStageAddress"),&[c.val(v_stage_313)])?);
store(&v_record_322,c.method(this,S("encodeDpiStage"),&[c.val(v_dpiX_314),c.val(v_dpiY_315)])?);
{let result=match (||->Result<Flow,V>{{
let v_stored_325=Cell::new(U);
let v_stages_326=Cell::new(U);
let v_stagesY_327=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[v_address_321.get(),v_record_322.get()])?)?;
store(&v_stored_325,c.method(this,S("decodeDpiStage"),&[c.wait(c.method(this,S("readRaw"),&[v_address_321.get(),c.method(this,S("dpiStageStride"),&[])?])?)?])?);
if c.truth({let left={let left=B(!c.truth(v_stored_325.get()));if !c.truth(left){B(!c.eq(c.get(v_stored_325.get(),S("x"))?,c.val(v_dpiX_314)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_stored_325.get(),S("y"))?,c.val(v_dpiY_315)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse stored "),{if c.truth(v_stored_325.get()){c.concat(&[S(""),c.get(v_stored_325.get(),S("x"))?,S("×"),c.get(v_stored_325.get(),S("y"))?,S("")])}else{S("an invalid stage")}},S(" instead of "),c.val(v_dpiX_314),S("×"),c.val(v_dpiY_315),S(" DPI.")])])?);
}}
store(&v_stages_326,{if c.truth('v_opt_328: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_328 U;}optional},S("dpiStages"))?}){c.list(&{let mut v_v_329=Vec::new();v_v_329.extend(c.items(c.get(c.get(this,S("lastStatus"))?,S("dpiStages"))?)?);v_v_329})}else{U}});
if c.truth({let left=v_stages_326.get();if c.truth(left){B(c.cmp(c.val(v_stage_313),c.get(v_stages_326.get(),S("length"))?)<0.0)}else{left}}){let _={let obj=v_stages_326.get();let key=c.val(v_stage_313);c.set(obj,key,c.get(v_stored_325.get(),S("x"))?)?};}
if c.truth(B(c.cmp(c.val(v_stage_313),c.get(c.get(this,S("stagesY"))?,S("length"))?)<0.0)){let _={let obj=c.get(this,S("stagesY"))?;let key=c.val(v_stage_313);c.set(obj,key,c.get(v_stored_325.get(),S("y"))?)?};}
store(&v_stagesY_327,{if c.truth('v_opt_330: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_330 U;}optional},S("dpiStagesY"))?}){c.list(&{let mut v_v_331=Vec::new();v_v_331.extend(c.items(c.get(c.get(this,S("lastStatus"))?,S("dpiStagesY"))?)?);v_v_331})}else{U}});
if c.truth({let left=v_stagesY_327.get();if c.truth(left){B(c.cmp(c.val(v_stage_313),c.get(v_stagesY_327.get(),S("length"))?)<0.0)}else{left}}){let _={let obj=v_stagesY_327.get();let key=c.val(v_stage_313);c.set(obj,key,c.get(v_stored_325.get(),S("y"))?)?};}
let _=c.method(this,S("patch"),&[{let v_obj_332=c.obj(&[]);c.copy(v_obj_332,{if c.truth(v_stages_326.get()){c.obj(&[(S("dpiStages"),v_stages_326.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_332,{if c.truth(v_stagesY_327.get()){c.obj(&[(S("dpiStagesY"),v_stagesY_327.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_332,{if c.truth(B(c.eq('v_opt_333: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_333 U;}optional},S("activeDpiStage"))?},c.val(v_stage_313)))){c.obj(&[(S("dpi"),c.get(v_stored_325.get(),S("x"))?),
(S("dpiY"),c.get(v_stored_325.get(),S("y"))?)])}else{c.obj(&[])}})?;v_obj_332}])?;
return Ok(Flow::Return(v_stored_325.get()));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_334=Cell::new(U);store(&v_error_334,caught);{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("stagesY");c.set(obj,key,c.list(&[]))?};
return Err(v_error_334.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// LamzuAtlantisHidClient_writeStageAxes @ 893
fn v_LamzuAtlantisHidClient_writeStageAxes_312(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_313=c.slot(U);
let v_dpiX_314=c.slot(U);
let v_dpiY_315=c.slot(U);
c.assign(v_stage_313,arg(args,0));
c.assign(v_dpiX_314,arg(args,1));
c.assign(v_dpiY_315,arg(args,2));
{

return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_316,true,Some(this),&[v_stage_313,v_dpiX_314,v_dpiY_315])])?)?);
}
Ok(U)
}
// LamzuAtlantisHidClient_writeStage @ 937
fn v_LamzuAtlantisHidClient_writeStage_335(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_336=Cell::new(U);
let v_dpi_337=Cell::new(U);
store(&v_stage_336,arg(args,0));
store(&v_dpi_337,arg(args,1));
{
let v_maxStages_338=Cell::new(U);
let v_minDpi_339=Cell::new(U);
let v_maxDpi_340=Cell::new(U);
let v_dpiStep_341=Cell::new(U);
let v_address_342=Cell::new(U);
let v_record_343=Cell::new(U);
store(&v_maxStages_338,c.method(this,S("maximumDpiStages"),&[])?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_336.get()])?));if !c.truth(left){B(c.cmp(v_stage_336.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_336.get(),v_maxStages_338.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no DPI stage "),c.add(v_stage_336.get(),D(1.0)),S(".")])])?);
}}
store(&v_minDpi_339,c.method(this,S("minimumDpi"),&[])?);
store(&v_maxDpi_340,c.method(this,S("maximumDpi"),&[])?);
store(&v_dpiStep_341,c.method(this,S("dpiStep"),&[])?);
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_337.get()])?));if !c.truth(left){B(c.cmp(v_dpi_337.get(),v_minDpi_339.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_337.get(),v_maxDpi_340.get())>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(D(c.num(v_dpi_337.get())-c.num(v_minDpi_339.get())))%c.num(v_dpiStep_341.get())),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI must be between "),v_minDpi_339.get(),S(" and "),v_maxDpi_340.get(),S(" in "),v_dpiStep_341.get(),S("-DPI steps.")])])?);
}}
store(&v_address_342,c.method(this,S("dpiStageAddress"),&[v_stage_336.get()])?);
store(&v_record_343,c.method(this,S("encodeDpiStage"),&[v_dpi_337.get()])?);
{let result=match (||->Result<Flow,V>{{
let v_stored_344=Cell::new(U);
let v_confirmed_345=Cell::new(U);
let v_stages_346=Cell::new(U);
let v_stagesY_347=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[v_address_342.get(),v_record_343.get()])?)?;
store(&v_stored_344,c.method(this,S("decodeDpiStage"),&[c.wait(c.method(this,S("readRaw"),&[v_address_342.get(),c.method(this,S("dpiStageStride"),&[])?])?)?])?);
store(&v_confirmed_345,{let left='v_opt_348: {c.get({let optional=v_stored_344.get();if optional.nil(){break 'v_opt_348 U;}optional},S("x"))?};if left.nil(){Null}else{left}});
if c.truth(B(!c.eq(v_confirmed_345.get(),v_dpi_337.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left='v_opt_349: {{let recv=v_confirmed_345.get();if recv.nil(){break 'v_opt_349 U;}c.method(recv,S("toLocaleString"),&[S("en-US")])?}};if left.nil(){S("an unknown DPI")}else{left}},S(" instead of "),c.method(v_dpi_337.get(),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
store(&v_stages_346,'v_opt_350: {{let recv=c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_350 U;}optional},S("dpiStages"))?;if recv.nil(){break 'v_opt_350 U;}c.method(recv,S("slice"),&[])?}});
if c.truth({let left=v_stages_346.get();if c.truth(left){B(c.cmp(v_stage_336.get(),c.get(v_stages_346.get(),S("length"))?)<0.0)}else{left}}){let _={let obj=v_stages_346.get();let key=v_stage_336.get();c.set(obj,key,v_confirmed_345.get())?};}
if c.truth(B(c.cmp(v_stage_336.get(),c.get(c.get(this,S("stagesY"))?,S("length"))?)<0.0)){let _={let obj=c.get(this,S("stagesY"))?;let key=v_stage_336.get();c.set(obj,key,v_confirmed_345.get())?};}
store(&v_stagesY_347,'v_opt_351: {{let recv=c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_351 U;}optional},S("dpiStagesY"))?;if recv.nil(){break 'v_opt_351 U;}c.method(recv,S("slice"),&[])?}});
if c.truth({let left=v_stagesY_347.get();if c.truth(left){B(c.cmp(v_stage_336.get(),c.get(v_stagesY_347.get(),S("length"))?)<0.0)}else{left}}){let _={let obj=v_stagesY_347.get();let key=v_stage_336.get();c.set(obj,key,v_confirmed_345.get())?};}
let _=c.method(this,S("patch"),&[{let v_obj_352=c.obj(&[]);c.copy(v_obj_352,{if c.truth(v_stages_346.get()){c.obj(&[(S("dpiStages"),v_stages_346.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_352,{if c.truth(v_stagesY_347.get()){c.obj(&[(S("dpiStagesY"),v_stagesY_347.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_352,{if c.truth(B(c.eq('v_opt_353: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_353 U;}optional},S("activeDpiStage"))?},v_stage_336.get()))){c.obj(&[(S("dpi"),v_confirmed_345.get()),
(S("dpiY"),v_confirmed_345.get())])}else{c.obj(&[])}})?;v_obj_352}])?;
return Ok(Flow::Return(v_confirmed_345.get()));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_354=Cell::new(U);store(&v_error_354,caught);{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("stagesY");c.set(obj,key,c.list(&[]))?};
return Err(v_error_354.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 985
fn v_callback_357(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_356=caps[0];


{
let v_count_358=Cell::new(U);
let v_confirmed_359=Cell::new(U);
store(&v_count_358,{let left=c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("dpiStageCount"))?,D(1.0)])?)?,D(0.0))?;if left.nil(){D(1.0)}else{left}});
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_356)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_356),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_356),v_count_358.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no DPI stage "),c.add(c.val(v_stage_356),D(1.0)),S(".")])])?);
}}
store(&v_confirmed_359,c.wait(c.method(this,S("writeByte"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("currentDpi"))?,c.val(v_stage_356)])?)?);
if c.truth(B(!c.eq(v_confirmed_359.get(),c.val(v_stage_356)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse stayed on DPI stage "),c.add(v_confirmed_359.get(),D(1.0)),S(" instead of "),c.add(c.val(v_stage_356),D(1.0)),S(".")])])?);
}}
let _=c.method(this,S("patch"),&[{let v_obj_360=c.obj(&[]);c.set(v_obj_360,S("activeDpiStage"),v_confirmed_359.get())?;
c.copy(v_obj_360,{if c.truth(B(!c.eq('v_opt_361: {c.get({let optional=c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_361 U;}optional},S("dpiStages"))?;if optional.nil(){break 'v_opt_361 U;}optional},v_confirmed_359.get())?},U))){c.obj(&[(S("dpi"),c.get(c.get(c.get(this,S("lastStatus"))?,S("dpiStages"))?,v_confirmed_359.get())?)])}else{c.obj(&[])}})?;
c.copy(v_obj_360,{if c.truth(B(!c.eq(c.get(c.get(this,S("stagesY"))?,v_confirmed_359.get())?,U))){c.obj(&[(S("dpiY"),c.get(c.get(this,S("stagesY"))?,v_confirmed_359.get())?)])}else{c.obj(&[])}})?;v_obj_360}])?;
return Ok(v_confirmed_359.get());
}
Ok(U)
}
// LamzuAtlantisHidClient_setActiveDpiStage @ 984
fn v_LamzuAtlantisHidClient_setActiveDpiStage_355(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_356=c.slot(U);
c.assign(v_stage_356,arg(args,0));
{

return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_357,true,Some(this),&[v_stage_356])])?)?);
}
Ok(U)
}
// callback @ 1007
fn v_callback_364(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_363=caps[0];


{
let v_maxStages_365=Cell::new(U);
let v_confirmed_366=Cell::new(U);
let v_active_367=Cell::new(U);
store(&v_maxStages_365,c.method(this,S("maximumDpiStages"),&[])?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_363)])?));if !c.truth(left){B(c.cmp(c.val(v_count_363),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_363),v_maxStages_365.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse supports between 1 and "),v_maxStages_365.get(),S(" DPI stages.")])])?);
}}
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("stagesY");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("longRangeState");c.set(obj,key,U)?};
store(&v_confirmed_366,c.wait(c.method(this,S("writeByte"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("dpiStageCount"))?,c.val(v_count_363)])?)?);
if c.truth(B(!c.eq(v_confirmed_366.get(),c.val(v_count_363)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_366.get(),S(" DPI stages instead of "),c.val(v_count_363),S(".")])])?);
}}
store(&v_active_367,{let left=c.get(c.wait(c.method(this,S("readField"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("currentDpi"))?,D(1.0)])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth(B(c.cmp(v_active_367.get(),v_confirmed_366.get())>=0.0)){let _=c.wait(c.method(this,S("writeByte"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("currentDpi"))?,D(c.num(v_confirmed_366.get())-c.num(D(1.0)))])?)?;}
return Ok(v_confirmed_366.get());
}
Ok(U)
}
// LamzuAtlantisHidClient_setDpiStageCount @ 1006
fn v_LamzuAtlantisHidClient_setDpiStageCount_362(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_363=c.slot(U);
c.assign(v_count_363,arg(args,0));
{

return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_364,true,Some(this),&[v_count_363])])?)?);
}
Ok(U)
}
// callback @ 1042
fn v_callback_378(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_wanted_373=caps[0];
let v_offset_379=Cell::new(U);
store(&v_offset_379,arg(args,0));
Ok(c.method(c.global("Number"),S("parseInt"),&[c.method(c.val(v_wanted_373),S("slice"),&[v_offset_379.get(),c.add(v_offset_379.get(),D(2.0))])?,D(16.0)])?)
}
// callback @ 1044
fn v_callback_380(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_381=Cell::new(U);
store(&v_value_381,arg(args,0));
Ok(c.method(c.method(v_value_381.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// callback @ 1030
fn v_callback_371(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_369=caps[0];
let v_color_370=caps[1];


{
let v_match_372=Cell::new(U);
let v_wanted_373=c.slot(U);
let v_address_374=Cell::new(U);
let v_stored_375=Cell::new(U);
let v_confirmed_376=Cell::new(U);
let v_colors_377=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_369)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_369),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_369),c.method(this,S("maximumDpiStages"),&[])?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no DPI stage "),c.add(c.val(v_stage_369),D(1.0)),S(".")])])?);
}}
store(&v_match_372,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[c.method(c.val(v_color_370),S("trim"),&[])?])?);
if c.truth(B(!c.truth(v_match_372.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.val(v_color_370),S(" is not a #rrggbb colour.")])])?);}
c.assign(v_wanted_373,c.method(c.get(v_match_372.get(),D(1.0))?,S("toLowerCase"),&[])?);
store(&v_address_374,c.add(c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("dpiStageColors"))?,D(c.num(c.val(v_stage_369))*c.num(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_STAGE_STRIDE")?))));
let _=c.wait(c.method(this,S("writeField"),&[v_address_374.get(),c.method(c.list(&[D(0.0),D(2.0),D(4.0)]),S("map"),&[c.func(v_callback_378,false,Some(this),&[v_wanted_373])])?])?)?;
store(&v_stored_375,c.wait(c.method(this,S("readField"),&[v_address_374.get(),D(3.0)])?)?);
store(&v_confirmed_376,c.concat(&[S("#"),c.method(c.method(c.list(&{let mut v_v_382=Vec::new();v_v_382.extend(c.items(v_stored_375.get())?);v_v_382}),S("map"),&[c.func(v_callback_380,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]));
if c.truth(B(!c.eq(v_confirmed_376.get(),c.concat(&[S("#"),c.val(v_wanted_373),S("")])))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_376.get(),S(" instead of #"),c.val(v_wanted_373),S(".")])])?);}
store(&v_colors_377,'v_opt_383: {{let recv=c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_383 U;}optional},S("dpiStageColors"))?;if recv.nil(){break 'v_opt_383 U;}c.method(recv,S("slice"),&[])?}});
if c.truth({let left=v_colors_377.get();if c.truth(left){B(c.cmp(c.val(v_stage_369),c.get(v_colors_377.get(),S("length"))?)<0.0)}else{left}}){let _={let obj=v_colors_377.get();let key=c.val(v_stage_369);c.set(obj,key,v_confirmed_376.get())?};}
if c.truth(v_colors_377.get()){let _=c.method(this,S("patch"),&[c.obj(&[(S("dpiStageColors"),v_colors_377.get())])])?;}
return Ok(v_confirmed_376.get());
}
Ok(U)
}
// LamzuAtlantisHidClient_setDpiStageColor @ 1029
fn v_LamzuAtlantisHidClient_setDpiStageColor_368(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_369=c.slot(U);
let v_color_370=c.slot(U);
c.assign(v_stage_369,arg(args,0));
c.assign(v_color_370,arg(args,1));
{

return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_371,true,Some(this),&[v_stage_369,v_color_370])])?)?);
}
Ok(U)
}
// callback @ 1060
fn v_callback_390(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_391=Cell::new(U);
let v_length_392=Cell::new(U);
store(&v_address_391,arg(args,0));
store(&v_length_392,arg(args,1));
Ok(c.method(this,S("readRaw"),&[v_address_391.get(),v_length_392.get()])?)
}
// callback @ 1060
fn v_callback_393(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_394=Cell::new(U);
let v_data_395=Cell::new(U);
store(&v_address_394,arg(args,0));
store(&v_data_395,arg(args,1));
Ok(c.method(this,S("write"),&[v_address_394.get(),c.list(&{let mut v_v_396=Vec::new();v_v_396.extend(c.items(v_data_395.get())?);v_v_396})])?)
}
// callback @ 1057
fn v_callback_387(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_385=caps[0];
let v_action_386=caps[1];


{
let v_confirmed_388=Cell::new(U);
let v_mappings_389=Cell::new(U);
store(&v_confirmed_388,c.wait(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionRemapButton")?,U,&[c.func(v_callback_390,false,Some(this),&[]),c.func(v_callback_393,false,Some(this),&[]),c.val(v_button_385),c.val(v_action_386),c.obj(&[(S("actions"),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_SHARED_BUTTON_OPTIONS")?)])])?)?);
store(&v_mappings_389,'v_opt_397: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_397 U;}optional},S("buttonMappings"))?});
if c.truth({let left=v_confirmed_388.get();if c.truth(left){v_mappings_389.get()}else{left}}){let _=c.method(this,S("patch"),&[c.obj(&[(S("buttonMappings"),{let v_obj_398=c.obj(&[]);c.copy(v_obj_398,v_mappings_389.get())?;
c.set(v_obj_398,c.val(v_button_385),v_confirmed_388.get())?;v_obj_398})])])?;}
}
Ok(U)
}
// LamzuAtlantisHidClient_setButtonMapping @ 1056
fn v_LamzuAtlantisHidClient_setButtonMapping_384(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_385=c.slot(U);
let v_action_386=c.slot(U);
c.assign(v_button_385,arg(args,0));
c.assign(v_action_386,arg(args,1));
{

let _=c.wait(c.method(this,S("transaction"),&[c.func(v_callback_387,true,Some(this),&[v_button_385,v_action_386])])?)?;
}
Ok(U)
}
// callback @ 1067
fn v_callback_401(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_400=caps[0];


{
let v_profileCount_402=Cell::new(U);
let v_confirmed_403=Cell::new(U);
store(&v_profileCount_402,c.method(this,S("onboardProfileCount"),&[])?);
if c.truth(B(c.cmp(v_profileCount_402.get(),D(1.0))<0.0)){return Err(c.new_(c.global("Error"),&[S("This mouse does not expose firmware-managed profiles.")])?);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_profile_400)])?));if !c.truth(left){B(c.cmp(c.val(v_profile_400),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_profile_400),v_profileCount_402.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has profiles 1 to "),v_profileCount_402.get(),S(".")])])?);
}}
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("stagesY");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("longRangeState");c.set(obj,key,U)?};
let _=c.wait(c.method(this,S("request"),&[c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_WRITE_ACTIVE_PROFILE")?,D(0.0),c.list(&[D(c.num(c.val(v_profile_400))-c.num(D(1.0)))])])?)?;
store(&v_confirmed_403,c.add({let left=c.get(c.wait(c.method(this,S("request"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_COMMAND")?,S("getCurrentConfig"))?])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}},D(1.0)));
if c.truth(B(!c.eq(v_confirmed_403.get(),c.val(v_profile_400)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse stayed on profile "),v_confirmed_403.get(),S(" instead of "),c.val(v_profile_400),S(".")])])?);
}}
return Ok(v_confirmed_403.get());
}
Ok(U)
}
// LamzuAtlantisHidClient_setProfile @ 1066
fn v_LamzuAtlantisHidClient_setProfile_399(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_400=c.slot(U);
c.assign(v_profile_400,arg(args,0));
{

return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_401,true,Some(this),&[v_profile_400])])?)?);
}
Ok(U)
}
// callback @ 1090
fn v_callback_409(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_405=caps[0];
let v_enabled_406=caps[1];
let v_label_408=caps[2];
let v_field_407=caps[3];


{
let v_confirmed_410=Cell::new(U);
store(&v_confirmed_410,B(c.eq(c.wait(c.method(this,S("writeByte"),&[c.val(v_address_405),{if c.truth(c.val(v_enabled_406)){D(1.0)}else{D(0.0)}}])?)?,D(1.0))));
if c.truth(B(!c.eq(v_confirmed_410.get(),c.val(v_enabled_406)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left "),c.val(v_label_408),S(" "),{if c.truth(v_confirmed_410.get()){S("on")}else{S("off")}},S(".")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(c.val(v_field_407),v_confirmed_410.get())])])?;
return Ok(v_confirmed_410.get());
}
Ok(U)
}
// LamzuAtlantisHidClient_setFlag @ 1089
fn v_LamzuAtlantisHidClient_setFlag_404(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_405=c.slot(U);
let v_enabled_406=c.slot(U);
let v_field_407=c.slot(U);
let v_label_408=c.slot(U);
c.assign(v_address_405,arg(args,0));
c.assign(v_enabled_406,arg(args,1));
c.assign(v_field_407,arg(args,2));
c.assign(v_label_408,arg(args,3));
{

return Ok(c.wait(c.method(this,S("transaction"),&[c.func(v_callback_409,true,Some(this),&[v_address_405,v_enabled_406,v_label_408,v_field_407])])?)?);
}
Ok(U)
}
// LamzuAtlantisHidClient_writeLinkedFlags @ 1104
fn v_LamzuAtlantisHidClient_writeLinkedFlags_411(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_first_412=Cell::new(U);
let v_second_413=Cell::new(U);
let v_value_414=Cell::new(U);
store(&v_first_412,arg(args,0));
store(&v_second_413,arg(args,1));
store(&v_value_414,arg(args,2));
{
let v_target_415=Cell::new(U);
let v_state_416=Cell::new(U);
let v_before_417=Cell::new(U);
let v_secondTook_418=Cell::new(U);
let v_failure_419=Cell::new(U);
store(&v_target_415,{if c.truth(v_value_414.get()){D(1.0)}else{D(0.0)}});
store(&v_state_416,{if c.truth(v_value_414.get()){S("off")}else{S("on")}});
store(&v_before_417,{let left=c.get(c.wait(c.method(this,S("readRaw"),&[c.get(v_first_412.get(),S("address"))?,D(1.0)])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth(B(!c.eq(c.wait(c.method(this,S("writeByte"),&[c.get(v_first_412.get(),S("address"))?,v_target_415.get()])?)?,v_target_415.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left "),c.get(v_first_412.get(),S("label"))?,S(" "),v_state_416.get(),S(".")])])?);
}}
store(&v_secondTook_418,B(false));
store(&v_failure_419,Null);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_secondTook_418,B(c.eq(c.wait(c.method(this,S("writeByte"),&[c.get(v_second_413.get(),S("address"))?,v_target_415.get()])?)?,v_target_415.get())))};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_420=Cell::new(U);store(&v_error_420,caught);{

let _={store(&v_failure_419,v_error_420.get())};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
if c.truth(B(!c.truth(v_secondTook_418.get()))){{
let v_restored_421=Cell::new(U);
let v_cause_422=Cell::new(U);
store(&v_restored_421,B(true));
{let result=match (||->Result<Flow,V>{{

let _={store(&v_restored_421,B(c.eq(c.wait(c.method(this,S("writeByte"),&[c.get(v_first_412.get(),S("address"))?,v_before_417.get()])?)?,v_before_417.get())))};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _={store(&v_restored_421,B(false))};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_cause_422,{if c.truth(B(c.is_a(v_failure_419.get(),c.global("Error")))){c.concat(&[S(" ("),c.get(v_failure_419.get(),S("message"))?,S(")")])}else{S("")}});
return Err(c.new_(c.global("Error"),&[{if c.truth(v_restored_421.get()){c.concat(&[S("The mouse left "),c.get(v_second_413.get(),S("label"))?,S(" "),v_state_416.get(),S(""),v_cause_422.get(),S(", so "),c.get(v_first_412.get(),S("label"))?,S(" was put back.")])}else{c.concat(&[S("The mouse left "),c.get(v_second_413.get(),S("label"))?,S(" "),v_state_416.get(),S(""),v_cause_422.get(),S(", and "),c.get(v_first_412.get(),S("label"))?,S(" could not be put back.")])}}])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(c.get(v_first_412.get(),S("field"))?,v_value_414.get()),
(c.get(v_second_413.get(),S("field"))?,v_value_414.get())])])?;
}
Ok(U)
}
// LamzuAtlantisHidClient_readAngleTuning @ 1140
fn v_LamzuAtlantisHidClient_readAngleTuning_423(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_stateOffset_424=Cell::new(U);
let v_fields_425=Cell::new(U);
let v_angle_426=Cell::new(U);
let v_state_427=Cell::new(U);
store(&v_stateOffset_424,D(c.num(c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("angleTuneState"))?)-c.num(c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("angleTune"))?)));
store(&v_fields_425,c.wait(c.method(this,S("readRaw"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_FLASH")?,S("angleTune"))?,c.add(v_stateOffset_424.get(),D(2.0))])?)?);
store(&v_angle_426,c.method(v_fields_425.get(),S("subarray"),&[D(0.0),D(2.0)])?);
store(&v_state_427,c.method(v_fields_425.get(),S("subarray"),&[v_stateOffset_424.get(),c.add(v_stateOffset_424.get(),D(2.0))])?);
if c.truth({let left=B(!c.truth(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisFieldIsIntact")?,U,&[v_angle_426.get()])?));if !c.truth(left){B(!c.truth(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisFieldIsIntact")?,U,&[v_state_427.get()])?))}else{left}}){return Ok(U);}
return Ok(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisDecodeAngleTuning")?,U,&[{let left=c.get(v_angle_426.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}}])?);
}
Ok(U)
}
// LamzuAtlantisHidClient_patch @ 1149
fn v_LamzuAtlantisHidClient_patch_428(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changes_429=Cell::new(U);
store(&v_changes_429,arg(args,0));
{

if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_430=c.obj(&[]);c.copy(v_obj_430,c.get(this,S("lastStatus"))?)?;
c.copy(v_obj_430,v_changes_429.get())?;v_obj_430})?};}
}
Ok(U)
}
// LamzuAtlantisHidClient_writeByte @ 1159
fn v_LamzuAtlantisHidClient_writeByte_431(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_432=Cell::new(U);
let v_value_433=Cell::new(U);
store(&v_address_432,arg(args,0));
store(&v_value_433,arg(args,1));
{

let _=c.wait(c.method(this,S("writeField"),&[v_address_432.get(),c.list(&[v_value_433.get()])])?)?;
return Ok({let left=c.get(c.wait(c.method(this,S("readField"),&[v_address_432.get(),D(1.0)])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}});
}
Ok(U)
}
// LamzuAtlantisHidClient_writeField @ 1163
fn v_LamzuAtlantisHidClient_writeField_434(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_435=Cell::new(U);
let v_values_436=Cell::new(U);
store(&v_address_435,arg(args,0));
store(&v_values_436,arg(args,1));
{

let _=c.wait(c.method(this,S("write"),&[v_address_435.get(),c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisSealField")?,U,&[c.list(&{let mut v_v_437=Vec::new();v_v_437.extend(c.items(v_values_436.get())?);v_v_437})])?])?)?;
}
Ok(U)
}
// LamzuAtlantisHidClient_write @ 1166
fn v_LamzuAtlantisHidClient_write_438(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_439=Cell::new(U);
let v_bytes_440=Cell::new(U);
store(&v_address_439,arg(args,0));
store(&v_bytes_440,arg(args,1));
{

let _=c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_COMMAND")?,S("writeFlashData"))?,v_address_439.get(),v_bytes_440.get()])?)?;
}
Ok(U)
}
// LamzuAtlantisHidClient_readField @ 1173
fn v_LamzuAtlantisHidClient_readField_441(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_442=Cell::new(U);
let v_length_443=Cell::new(U);
store(&v_address_442,arg(args,0));
store(&v_length_443,arg(args,1));
{
let v_field_444=Cell::new(U);
store(&v_field_444,c.wait(c.method(this,S("readRaw"),&[v_address_442.get(),c.add(v_length_443.get(),D(1.0))])?)?);
if c.truth(B(!c.truth(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisFieldIsIntact")?,U,&[v_field_444.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse returned a corrupt value from address "),v_address_442.get(),S(".")])])?);
}}
return Ok(c.method(v_field_444.get(),S("subarray"),&[D(0.0),v_length_443.get()])?);
}
Ok(U)
}
// LamzuAtlantisHidClient_readRaw @ 1180
fn v_LamzuAtlantisHidClient_readRaw_445(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_446=Cell::new(U);
let v_length_447=Cell::new(U);
store(&v_address_446,arg(args,0));
store(&v_length_447,arg(args,1));
{
let v_payload_448=Cell::new(U);
if c.truth(B(c.cmp(v_length_447.get(),c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_MAX_PAYLOAD")?)>0.0)){return Err(c.new_(c.global("Error"),&[S("A CompX flash read spans at most 10 bytes.")])?);}
store(&v_payload_448,c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_COMMAND")?,S("readFlashData"))?,v_address_446.get(),c.method(c.new_(c.global("Array"),&[v_length_447.get()])?,S("fill"),&[D(0.0)])?])?)?);
return Ok(c.method(v_payload_448.get(),S("subarray"),&[D(0.0),v_length_447.get()])?);
}
Ok(U)
}
// callback @ 1203
fn v_callback_452(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LamzuAtlantisHidClient_transaction @ 1201
fn v_LamzuAtlantisHidClient_transaction_449(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_450=Cell::new(U);
store(&v_operation_450,arg(args,0));
{
let v_run_451=Cell::new(U);
store(&v_run_451,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_450.get(),v_operation_450.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_451.get(),S("catch"),&[c.func(v_callback_452,false,Some(this),&[])])?)?};
return Ok(c.wait(v_run_451.get())?);
}
Ok(U)
}
// LamzuAtlantisHidClient_identify @ 1211
fn v_LamzuAtlantisHidClient_identify_453(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("identifyModel"),&[])?)?;
}
Ok(U)
}
// LamzuAtlantisHidClient_identifyModel @ 1215
fn v_LamzuAtlantisHidClient_identifyModel_454(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth({let left={let left=c.get(this,S("productOverride"))?;if !c.truth(left){c.get(this,S("midSettled"))?}else{left}};if !c.truth(left){B(c.cmp(c.method(c.global("Date"),S("now"),&[])?,c.get(this,S("nextMidQueryAt"))?)<0.0)}else{left}}){return Ok(U);}
if c.truth(B(!c.truth('v_opt_455: {c.get({let optional=c.method(this,S("product"),&[])?;if optional.nil(){break 'v_opt_455 U;}optional},S("wireless"))?}))){{

let _={let obj=this;let key=S("midSettled");c.set(obj,key,B(true))?};
return Ok(U);
}}
{let result=match (||->Result<Flow,V>{{
let v_reply_456=Cell::new(U);
let v_identity_457=Cell::new(U);
store(&v_reply_456,c.wait(c.method(this,S("request"),&[c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"HANDSHAKE_COMMAND")?,D(0.0),c.call(c.load("m_scyrox_index",super::m_scyrox_index::init,"scyroxEncodeHandshake")?,U,&[c.load("m_scyrox_index",super::m_scyrox_index::init,"SCYROX_HANDSHAKE_KEY")?])?])?)?);
let _={let obj=this;let key=S("midSettled");c.set(obj,key,B(true))?};
store(&v_identity_457,c.call(c.load("m_scyrox_index",super::m_scyrox_index::init,"scyroxDecodeHandshake")?,U,&[v_reply_456.get()])?);
if c.truth(B(c.eq('v_opt_458: {c.get({let optional=v_identity_457.get();if optional.nil(){break 'v_opt_458 U;}optional},S("cid"))?},c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_CID")?))){let _={let obj=this;let key=S("handshakeModel");c.set(obj,key,c.method(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_MODELS_BY_MID")?,S("get"),&[c.get(v_identity_457.get(),S("mid"))?])?)?};}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _={let obj=this;let key=S("nextMidQueryAt");c.set(obj,key,c.add(c.method(c.global("Date"),S("now"),&[])?,c.get(this,S("midRetryMs"))?))?};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// LamzuAtlantisHidClient_request @ 1238
fn v_LamzuAtlantisHidClient_request_459(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_460=Cell::new(U);
let v_address_461=Cell::new(U);
let v_payload_462=Cell::new(U);
store(&v_command_460,arg(args,0));
let v_v_463=arg(args,1);store(&v_address_461,if v_v_463.undef(){D(0.0)}else{v_v_463});
let v_v_464=arg(args,2);store(&v_payload_462,if v_v_464.undef(){c.list(&[])}else{v_v_464});
{

return Ok(c.wait(c.method(this,S("exchange"),&[v_command_460.get(),v_address_461.get(),v_payload_462.get()])?)?);
}
Ok(U)
}
// LamzuAtlantisHidClient_exchange @ 1241
fn v_LamzuAtlantisHidClient_exchange_465(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_466=Cell::new(U);
let v_address_467=Cell::new(U);
let v_payload_468=Cell::new(U);
let v_timeoutMs_469=Cell::new(U);
let v_attempts_470=Cell::new(U);
store(&v_command_466,arg(args,0));
store(&v_address_467,arg(args,1));
store(&v_payload_468,arg(args,2));
let v_v_471=arg(args,3);let v_v_472=if v_v_471.undef(){c.obj(&[])}else{v_v_471};let v_v_473=c.get(v_v_472,S("timeoutMs"))?;store(&v_timeoutMs_469,if v_v_473.undef(){c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"RESPONSE_TIMEOUT_MS")?}else{v_v_473});let v_v_474=c.get(v_v_472,S("attempts"))?;store(&v_attempts_470,if v_v_474.undef(){c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"RESPONSE_ATTEMPTS")?}else{v_v_474});
{
let v_request_475=Cell::new(U);
if c.truth(c.get(this,S("closed"))?){return Err(c.new_(c.global("Error"),&[S("The connection to the mouse was closed.")])?);}
let _=c.wait(c.method(this,S("ensureOpen"),&[])?)?;
store(&v_request_475,c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisEncodeRequest")?,U,&[c.obj(&[(S("command"),v_command_466.get()),
(S("address"),v_address_467.get()),
(S("payload"),v_payload_468.get())])])?);
{let v_attempt_477=Cell::new(U);store(&v_attempt_477,D(0.0));'v_loop_476: while c.truth(B(c.cmp(v_attempt_477.get(),v_attempts_470.get())<0.0)){c.step()?;'v_loop_476_next: {{
let v_reply_478=Cell::new(U);
if c.truth(c.get(this,S("closed"))?){return Err(c.new_(c.global("Error"),&[S("The connection to the mouse was closed.")])?);}
store(&v_reply_478,c.wait(c.method(this,S("sendAndWait"),&[v_request_475.get(),v_command_466.get(),v_address_467.get(),v_timeoutMs_469.get()])?)?);
if c.truth(c.get(this,S("closed"))?){return Err(c.new_(c.global("Error"),&[S("The connection to the mouse was closed.")])?);}
if c.truth(B(!c.truth(v_reply_478.get()))){break 'v_loop_476_next;}
if c.truth(B(!c.eq(c.get(v_reply_478.get(),S("error"))?,D(0.0)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Command 0x"),c.method(c.method(v_command_466.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(" failed with status "),c.get(v_reply_478.get(),S("error"))?,S(".")])])?);
}}
return Ok(c.get(v_reply_478.get(),S("payload"))?);
}}let _={let old=v_attempt_477.get();let new=c.add(old,D(1.0));store(&v_attempt_477,new);new};}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("Command 0x"),c.method(c.method(v_command_466.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(" got no answer — the mouse may be asleep or out of range.")])])?);
}
Ok(U)
}
// callback @ 1275
fn v_callback_490(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_settled_487=caps[0];
let v_timer_489=caps[1];
let v_resolve_486=caps[2];
let v_value_491=Cell::new(U);
store(&v_value_491,arg(args,0));
{

if c.truth(c.val(v_settled_487)){return Ok(U);}
let _={c.assign(v_settled_487,B(true))};
let _={let obj=this;let key=S("pending");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("abortPending");c.set(obj,key,Null)?};
let _=c.method(c.global("globalThis"),S("clearTimeout"),&[c.val(v_timer_489)])?;
let _=c.call(c.val(v_resolve_486),U,&[v_value_491.get()])?;
}
Ok(U)
}
// callback @ 1284
fn v_callback_492(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_488=caps[0];


Ok(c.call(c.val(v_finish_488),U,&[Null])?)
}
// callback @ 1285
fn v_callback_493(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_488=caps[0];


Ok(c.call(c.val(v_finish_488),U,&[Null])?)
}
// callback @ 1286
fn v_callback_494(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_481=caps[0];
let v_addressed_484=caps[1];
let v_address_482=caps[2];
let v_finish_488=caps[3];
let v_body_495=Cell::new(U);
store(&v_body_495,arg(args,0));
{
let v_reply_496=Cell::new(U);
store(&v_reply_496,c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisDecodeReply")?,U,&[v_body_495.get()])?);
if c.truth({let left=B(!c.truth(v_reply_496.get()));if !c.truth(left){B(!c.eq(c.get(v_reply_496.get(),S("command"))?,c.val(v_command_481)))}else{left}}){return Ok(U);}
if c.truth({let left=c.val(v_addressed_484);if c.truth(left){B(!c.eq(c.get(v_reply_496.get(),S("address"))?,c.val(v_address_482)))}else{left}}){return Ok(U);}
let _=c.call(c.val(v_finish_488),U,&[v_reply_496.get()])?;
}
Ok(U)
}
// callback @ 1294
fn v_callback_497(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_488=caps[0];


Ok(c.call(c.val(v_finish_488),U,&[Null])?)
}
// callback @ 1273
fn v_callback_485(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeoutMs_483=caps[0];
let v_command_481=caps[1];
let v_addressed_484=caps[2];
let v_address_482=caps[3];
let v_request_480=caps[4];
let v_resolve_486=c.slot(U);
c.assign(v_resolve_486,arg(args,0));
{
let v_settled_487=c.slot(U);
let v_finish_488=c.slot(U);
let v_timer_489=c.slot(U);
c.assign(v_settled_487,B(false));
c.assign(v_finish_488,c.func(v_callback_490,false,Some(this),&[v_settled_487,v_timer_489,v_resolve_486]));
c.assign(v_timer_489,c.method(c.global("globalThis"),S("setTimeout"),&[c.func(v_callback_492,false,Some(this),&[v_finish_488]),c.val(v_timeoutMs_483)])?);
let _={let obj=this;let key=S("abortPending");c.set(obj,key,c.func(v_callback_493,false,Some(this),&[v_finish_488]))?};
let _={let obj=this;let key=S("pending");c.set(obj,key,c.func(v_callback_494,false,Some(this),&[v_command_481,v_addressed_484,v_address_482,v_finish_488]))?};
let _=c.method(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_REPORT_ID")?,c.val(v_request_480)])?,S("catch"),&[c.func(v_callback_497,false,Some(this),&[v_finish_488])])?;
}
Ok(U)
}
// LamzuAtlantisHidClient_sendAndWait @ 1271
fn v_LamzuAtlantisHidClient_sendAndWait_479(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_480=c.slot(U);
let v_command_481=c.slot(U);
let v_address_482=c.slot(U);
let v_timeoutMs_483=c.slot(U);
c.assign(v_request_480,arg(args,0));
c.assign(v_command_481,arg(args,1));
c.assign(v_address_482,arg(args,2));
c.assign(v_timeoutMs_483,arg(args,3));
{
let v_addressed_484=c.slot(U);
c.assign(v_addressed_484,{let left=B(c.eq(c.val(v_command_481),c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_COMMAND")?,S("readFlashData"))?));if !c.truth(left){B(c.eq(c.val(v_command_481),c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_COMMAND")?,S("writeFlashData"))?))}else{left}});
return Ok(c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_485,false,Some(this),&[v_timeoutMs_483,v_command_481,v_addressed_484,v_address_482,v_request_480])])?)?);
}
Ok(U)
}
// LamzuAtlantisHidClient_fields @ 0
fn v_LamzuAtlantisHidClient_fields_498(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("canDisableSleep");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("lifecycleQueue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("pending");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("abortPending");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("listener");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("opening");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("closed");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("firmware");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("stagesY");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("productOverride");c.set(obj,key,U)?};
let _={let obj=this;let key=S("handshakeModel");c.set(obj,key,U)?};
let _={let obj=this;let key=S("midSettled");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("nextMidQueryAt");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("longRangeState");c.set(obj,key,U)?};
let _={let obj=this;let key=S("nextReceiverLedReadAt");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("midRetryMs");c.set(obj,key,c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"IDENTIFY_RETRY_MS")?)?};
}
Ok(U)
}
