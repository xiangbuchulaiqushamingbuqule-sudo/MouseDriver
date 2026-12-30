// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/razer/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_razer_hid","isMouseControlInterface",c.func(v_isMouseControlInterface_1,false,None,&[]));
c.define("m_drivers_razer_hid","hasVendorCollection",c.func(v_hasVendorCollection_5,false,None,&[]));
c.define("m_drivers_razer_hid","hasConsumerFeatureControlInterface",c.func(v_hasConsumerFeatureControlInterface_9,false,None,&[]));
c.define("m_drivers_razer_hid","razerModelKey",c.func(v_razerModelKey_16,false,None,&[]));
c.define("m_drivers_razer_hid","deviceIdentitySerial",c.func(v_deviceIdentitySerial_18,false,None,&[]));
c.define("m_drivers_razer_hid","collapseRazerWiredPeers",c.func(v_collapseRazerWiredPeers_24,false,None,&[]));
c.define("m_drivers_razer_hid","probeRazerSerial",c.func(v_probeRazerSerial_42,true,None,&[]));
c.define("m_drivers_razer_hid","resolveRazerWiredPeers",c.func(v_resolveRazerWiredPeers_47,true,None,&[]));
c.define("m_drivers_razer_hid","razerProbeControlInterface",c.func(v_razerProbeControlInterface_64,true,None,&[]));
c.define("m_drivers_razer_hid","DPI_MIN",D(100.0));
c.define("m_drivers_razer_hid","DPI_STEP",D(50.0));
c.define("m_drivers_razer_hid","RESPONSE_DELAY_MS",D(100.0));
c.define("m_drivers_razer_hid","WAKE_DPI_WINDOW_MS",D(250.0));
c.define("m_drivers_razer_hid","RESPONSE_ATTEMPTS",D(6.0));
c.define("m_drivers_razer_hid","POLLING_LINK_SETTLE_MS",D(150.0));
c.define("m_drivers_razer_hid","SLEEP_MIN_SECONDS",D(60.0));
c.define("m_drivers_razer_hid","SLEEP_MAX_SECONDS",D(900.0));
c.define("m_drivers_razer_hid","SLEEP_STEP_SECONDS",D(60.0));
c.define("m_drivers_razer_hid","SLEEP_OPTIONS",c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(c.num(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"SLEEP_MAX_SECONDS")?)/c.num(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"SLEEP_STEP_SECONDS")?)))]),c.func(v_callback_77,false,Some(this),&[])])?);
c.define("m_drivers_razer_hid","LOW_POWER_MIN_PERCENT",D(5.0));
c.define("m_drivers_razer_hid","LOW_POWER_MAX_PERCENT",D(100.0));
c.define("m_drivers_razer_hid","LOW_POWER_STEP_PERCENT",D(5.0));
c.define("m_drivers_razer_hid","LOW_POWER_OPTIONS",c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(D(c.num(D(c.num(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"LOW_POWER_MAX_PERCENT")?)-c.num(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"LOW_POWER_MIN_PERCENT")?)))/c.num(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"LOW_POWER_STEP_PERCENT")?)),D(1.0)))]),c.func(v_callback_80,false,Some(this),&[])])?);
c.define("m_drivers_razer_hid","LOW_POWER_MAX_POLLING_HZ",D(1000.0));
c.define("m_drivers_razer_hid","STANDARD_LIGHTING_ZONE",S("Mouse"));
c.define("m_drivers_razer_hid","STANDARD_LIGHTING_EFFECTS",c.obj(&[(S("Off"),S("off")),
(S("Spectrum"),S("spectrum")),
(S("Wave"),S("wave")),
(S("Static"),S("static")),
(S("Reactive"),S("reactive")),
(S("Breathing random"),S("breathing-random")),
(S("Breathing single"),S("breathing-single")),
(S("Breathing dual"),S("breathing-dual"))]));
c.define("m_drivers_razer_hid","STANDARD_LIGHTING_MODES",c.method(c.global("Object"),S("keys"),&[c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"STANDARD_LIGHTING_EFFECTS")?])?);
c.define("m_drivers_razer_hid","STANDARD_COLOR_MODES",c.list(&[S("Static"),S("Reactive"),S("Breathing single"),S("Breathing dual")]));
c.define("m_drivers_razer_hid","STANDARD_DUAL_COLOR_MODES",c.list(&[S("Breathing dual")]));
c.define("m_drivers_razer_hid","STANDARD_REACTIVE_MODES",c.list(&[S("Reactive")]));
c.define("m_drivers_razer_hid","STANDARD_REACTIVE_SPEEDS",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0)]));
c.define("m_drivers_razer_hid","STANDARD_BRIGHTNESS_LEVELS",c.list(&[D(25.0),D(50.0),D(75.0),D(100.0)]));
c.define("m_drivers_razer_hid","EXTENDED_LIGHTING_ZONES",c.list(&[c.obj(&[(S("zone"),S("Mouse")),
(S("led"),c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LED")?,S("all"))?)]),c.obj(&[(S("zone"),S("Scroll wheel")),
(S("led"),c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LED")?,S("scrollWheel"))?)]),c.obj(&[(S("zone"),S("Logo")),
(S("led"),c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LED")?,S("logo"))?)])]));
c.define("m_drivers_razer_hid","EXTENDED_LIGHTING_EFFECTS",c.obj(&[(S("Off"),S("off")),
(S("Spectrum"),S("spectrum")),
(S("Wave"),S("wave")),
(S("Static"),S("static"))]));
c.define("m_drivers_razer_hid","EXTENDED_LIGHTING_MODES",c.method(c.global("Object"),S("keys"),&[c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"EXTENDED_LIGHTING_EFFECTS")?])?);
c.define("m_drivers_razer_hid","EXTENDED_EFFECT_TO_MODE",c.obj(&[(S("off"),S("Off")),
(S("spectrum"),S("Spectrum")),
(S("wave"),S("Wave")),
(S("static"),S("Static"))]));
c.define("m_drivers_razer_hid","EXTENDED_COLOR_MODES",c.list(&[S("Static")]));
c.define("m_drivers_razer_hid","EXTENDED_LIGHTING_TRANSACTION_ID",c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TRANSACTION_ID_1F")?);
c.define("m_drivers_razer_hid","UNDERGLOW_LIGHTING_ZONE",c.obj(&[(S("zone"),S("Underglow")),
(S("led"),c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LED")?,S("underglow"))?)]));
c.define("m_drivers_razer_hid","RazerHidClient",{let class=c.class("RazerHidClient",U,c.func(v_RazerHidClient_fields_639,false,None,&[]),c.func(v_RazerHidClient_constructor_83,false,None,&[]),&[(true,false,"isSupported",c.func(v_RazerHidClient_isSupported_85,false,None,&[])),
(false,false,"profile",c.func(v_RazerHidClient_profile_88,false,None,&[])),
(false,false,"usesHighRatePolling",c.func(v_RazerHidClient_usesHighRatePolling_89,false,None,&[])),
(false,false,"dpiStorageByte",c.func(v_RazerHidClient_dpiStorageByte_91,false,None,&[])),
(false,false,"resolveProfileStorageByte",c.func(v_RazerHidClient_resolveProfileStorageByte_93,true,None,&[])),
(false,false,"resolveDpiStorageByte",c.func(v_RazerHidClient_resolveDpiStorageByte_97,true,None,&[])),
(false,false,"enqueueDpi",c.func(v_RazerHidClient_enqueueDpi_99,false,None,&[])),
(false,false,"syncLightingStorage",c.func(v_RazerHidClient_syncLightingStorage_103,false,None,&[])),
(false,false,"extendedLightingZoneDefs",c.func(v_RazerHidClient_extendedLightingZoneDefs_105,false,None,&[])),
(false,false,"open",c.func(v_RazerHidClient_open_108,true,None,&[])),
(false,false,"onDpiChange",c.func(v_RazerHidClient_onDpiChange_109,false,None,&[])),
(false,false,"close",c.func(v_RazerHidClient_close_112,true,None,&[])),
(false,false,"probeReachable",c.func(v_RazerHidClient_probeReachable_113,true,None,&[])),
(false,false,"readSerial",c.func(v_RazerHidClient_readSerial_114,true,None,&[])),
(false,false,"displayName",c.func(v_RazerHidClient_displayName_119,false,None,&[])),
(false,false,"isWireless",c.func(v_RazerHidClient_isWireless_121,false,None,&[])),
(false,false,"connectionDetail",c.func(v_RazerHidClient_connectionDetail_123,false,None,&[])),
(false,false,"maxDpi",c.func(v_RazerHidClient_maxDpi_128,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_RazerHidClient_getSupportedPollingRates_130,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_RazerHidClient_getSleepOptions_134,false,None,&[])),
(false,false,"getLowPowerOptions",c.func(v_RazerHidClient_getLowPowerOptions_136,false,None,&[])),
(false,false,"getLowPowerPollingCeiling",c.func(v_RazerHidClient_getLowPowerPollingCeiling_138,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_RazerHidClient_getDpiOptions_139,false,None,&[])),
(false,false,"readStatus",c.func(v_RazerHidClient_readStatus_143,true,None,&[])),
(false,false,"readButtonMappings",c.func(v_RazerHidClient_readButtonMappings_204,true,None,&[])),
(false,false,"currentButtonMappings",c.func(v_RazerHidClient_currentButtonMappings_218,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_RazerHidClient_setButtonMapping_219,true,None,&[])),
(false,false,"setToggleControl",c.func(v_RazerHidClient_setToggleControl_225,true,None,&[])),
(false,false,"getButtonLayout",c.func(v_RazerHidClient_getButtonLayout_231,false,None,&[])),
(false,false,"readButtonAction",c.func(v_RazerHidClient_readButtonAction_234,true,None,&[])),
(false,false,"readLayoutButtonActions",c.func(v_RazerHidClient_readLayoutButtonActions_242,true,None,&[])),
(false,false,"setButtonAction",c.func(v_RazerHidClient_setButtonAction_254,true,None,&[])),
(false,false,"readOnboardProfiles",c.func(v_RazerHidClient_readOnboardProfiles_266,true,None,&[])),
(false,false,"readScrollWheelConfig",c.func(v_RazerHidClient_readScrollWheelConfig_272,true,None,&[])),
(false,false,"setScrollMode",c.func(v_RazerHidClient_setScrollMode_291,true,None,&[])),
(false,false,"setScrollAcceleration",c.func(v_RazerHidClient_setScrollAcceleration_297,true,None,&[])),
(false,false,"setScrollSmartReel",c.func(v_RazerHidClient_setScrollSmartReel_302,true,None,&[])),
(false,false,"setScrollAccelerationLevel",c.func(v_RazerHidClient_setScrollAccelerationLevel_307,true,None,&[])),
(false,false,"setScrollSmartReelLevel",c.func(v_RazerHidClient_setScrollSmartReelLevel_312,true,None,&[])),
(false,false,"setAngleTuning",c.func(v_RazerHidClient_setAngleTuning_317,true,None,&[])),
(false,false,"setDynamicSensitivityEnabled",c.func(v_RazerHidClient_setDynamicSensitivityEnabled_322,true,None,&[])),
(false,false,"setDynamicSensitivityMode",c.func(v_RazerHidClient_setDynamicSensitivityMode_327,true,None,&[])),
(false,false,"getDynamicSensitivityCurves",c.func(v_RazerHidClient_getDynamicSensitivityCurves_332,true,None,&[])),
(false,false,"setCustomCurve",c.func(v_RazerHidClient_setCustomCurve_360,true,None,&[])),
(false,false,"setLighting",c.func(v_RazerHidClient_setLighting_378,true,None,&[])),
(false,false,"writeLighting",c.func(v_RazerHidClient_writeLighting_383,true,None,&[])),
(false,false,"setPerLedLighting",c.func(v_RazerHidClient_setPerLedLighting_397,true,None,&[])),
(false,false,"customFrameLedCount",c.func(v_RazerHidClient_customFrameLedCount_415,false,None,&[])),
(false,false,"perLedLightingFromCache",c.func(v_RazerHidClient_perLedLightingFromCache_418,false,None,&[])),
(false,false,"readLighting",c.func(v_RazerHidClient_readLighting_422,true,None,&[])),
(false,false,"setExtendedLighting",c.func(v_RazerHidClient_setExtendedLighting_427,true,None,&[])),
(false,false,"readExtendedLighting",c.func(v_RazerHidClient_readExtendedLighting_446,true,None,&[])),
(false,false,"extendedLightingFromCache",c.func(v_RazerHidClient_extendedLightingFromCache_469,false,None,&[])),
(false,false,"lightingFromCache",c.func(v_RazerHidClient_lightingFromCache_473,false,None,&[])),
(false,false,"setDpi",c.func(v_RazerHidClient_setDpi_474,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_RazerHidClient_setSleepTimeout_490,true,None,&[])),
(false,false,"setLowPowerThreshold",c.func(v_RazerHidClient_setLowPowerThreshold_494,true,None,&[])),
(false,false,"setPollingRate",c.func(v_RazerHidClient_setPollingRate_498,true,None,&[])),
(false,false,"readBattery",c.func(v_RazerHidClient_readBattery_507,true,None,&[])),
(false,false,"readLiftOff",c.func(v_RazerHidClient_readLiftOff_511,true,None,&[])),
(false,false,"readDpiStages",c.func(v_RazerHidClient_readDpiStages_514,true,None,&[])),
(false,false,"readDpiTable",c.func(v_RazerHidClient_readDpiTable_528,true,None,&[])),
(false,false,"writeDpiTable",c.func(v_RazerHidClient_writeDpiTable_533,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_RazerHidClient_setDpiStageValue_538,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_RazerHidClient_setActiveDpiStage_552,true,None,&[])),
(false,false,"probeAsymmetric",c.func(v_RazerHidClient_probeAsymmetric_559,true,None,&[])),
(false,false,"hasAsymmetricLiftOff",c.func(v_RazerHidClient_hasAsymmetricLiftOff_562,false,None,&[])),
(false,false,"asymmetricMode",c.func(v_RazerHidClient_asymmetricMode_564,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_RazerHidClient_setLiftOffDistance_566,true,None,&[])),
(false,false,"setLiftOff",c.func(v_RazerHidClient_setLiftOff_569,true,None,&[])),
(false,false,"writePairArmed",c.func(v_RazerHidClient_writePairArmed_576,true,None,&[])),
(false,false,"readPollingRateHz",c.func(v_RazerHidClient_readPollingRateHz_585,true,None,&[])),
(false,false,"once",c.func(v_RazerHidClient_once_600,false,None,&[])),
(false,false,"request",c.func(v_RazerHidClient_request_606,true,None,&[])),
(false,false,"exchange",c.func(v_RazerHidClient_exchange_613,true,None,&[])),
(false,false,"write",c.func(v_RazerHidClient_write_622,true,None,&[])),
(false,false,"awaitReply",c.func(v_RazerHidClient_awaitReply_627,true,None,&[])),
(false,false,"copyDataView",c.func(v_RazerHidClient_copyDataView_633,false,None,&[])),
(false,false,"delay",c.func(v_RazerHidClient_delay_635,false,None,&[]))]);class});
Ok(U)
}
// callback @ 99
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_4=Cell::new(U);
store(&v_collection_4,arg(args,0));
Ok({let left=B(c.eq(c.get(v_collection_4.get(),S("usagePage"))?,D(1.0)));if c.truth(left){B(c.eq(c.get(v_collection_4.get(),S("usage"))?,D(2.0)))}else{left}})
}
// isMouseControlInterface @ 98
fn v_isMouseControlInterface_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

return Ok(c.method(c.get(v_device_2.get(),S("collections"))?,S("some"),&[c.func(v_callback_3,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 107
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_8=Cell::new(U);
store(&v_collection_8,arg(args,0));
Ok(B(c.cmp({let left=c.get(v_collection_8.get(),S("usagePage"))?;if left.nil(){D(0.0)}else{left}},D(65280.0))>=0.0))
}
// hasVendorCollection @ 106
fn v_hasVendorCollection_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_6=Cell::new(U);
store(&v_device_6,arg(args,0));
{

return Ok(c.method(c.get(v_device_6.get(),S("collections"))?,S("some"),&[c.func(v_callback_7,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 118
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_15=Cell::new(U);
store(&v_report_15,arg(args,0));
Ok(B(c.eq(c.get(v_report_15.get(),S("reportId"))?,c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_REPORT_ID")?)))
}
// callback @ 116
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_12=Cell::new(U);
store(&v_collection_12,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_12.get(),S("usagePage"))?,D(12.0)));if c.truth(left){B(c.eq(c.get(v_collection_12.get(),S("usage"))?,D(1.0)))}else{left}};if c.truth(left){{let left='v_opt_13: {{let recv=c.get(v_collection_12.get(),S("featureReports"))?;if recv.nil(){break 'v_opt_13 U;}c.method(recv,S("some"),&[c.func(v_callback_14,false,Some(this),&[])])?}};if left.nil(){B(false)}else{left}}}else{left}})
}
// hasConsumerFeatureControlInterface @ 115
fn v_hasConsumerFeatureControlInterface_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_10=Cell::new(U);
store(&v_device_10,arg(args,0));
{

return Ok(c.method(c.get(v_device_10.get(),S("collections"))?,S("some"),&[c.func(v_callback_11,false,Some(this),&[])])?);
}
Ok(U)
}
// razerModelKey @ 1636
fn v_razerModelKey_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_17=Cell::new(U);
store(&v_model_17,arg(args,0));
{

return Ok(c.method(c.method(c.method(v_model_17.get(),S("replace"),&[c.pattern("\\s*\\(Wired\\)$","i"),S("")])?,S("trim"),&[])?,S("toLowerCase"),&[])?);
}
Ok(U)
}
// deviceIdentitySerial @ 1639
fn v_deviceIdentitySerial_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_19=Cell::new(U);
let v_serialByDevice_20=Cell::new(U);
store(&v_device_19,arg(args,0));
store(&v_serialByDevice_20,arg(args,1));
{
let v_candidate_21=Cell::new(U);
if c.truth('v_opt_22: {{let recv=v_serialByDevice_20.get();if recv.nil(){break 'v_opt_22 U;}c.method(recv,S("has"),&[v_device_19.get()])?}}){return Ok({let left=c.method(v_serialByDevice_20.get(),S("get"),&[v_device_19.get()])?;if left.nil(){Null}else{left}});}
store(&v_candidate_21,v_device_19.get());
if c.truth({let left=B(c.eq(S(c.typeof_(c.get(v_candidate_21.get(),S("serialNumber"))?)),S("string")));if c.truth(left){B(c.cmp(c.get(c.method(c.get(v_candidate_21.get(),S("serialNumber"))?,S("trim"),&[])?,S("length"))?,D(0.0))>0.0)}else{left}}){{

return Ok(c.method(c.get(v_candidate_21.get(),S("serialNumber"))?,S("trim"),&[])?);
}}
if c.truth(B(c.eq(S(c.typeof_(c.get(v_candidate_21.get(),S("key"))?)),S("string")))){{
let v_parts_23=Cell::new(U);
store(&v_parts_23,c.method(c.get(v_candidate_21.get(),S("key"))?,S("split"),&[S(":")])?);
if c.truth({let left=B(c.cmp(c.get(v_parts_23.get(),S("length"))?,D(3.0))>=0.0);if c.truth(left){B(c.cmp(c.get(c.method(c.get(v_parts_23.get(),D(2.0))?,S("trim"),&[])?,S("length"))?,D(0.0))>0.0)}else{left}}){return Ok(c.method(c.get(v_parts_23.get(),D(2.0))?,S("trim"),&[])?);}
}}
return Ok(U);
}
Ok(U)
}
// callback @ 1684
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_wiredModels_28=caps[0];
let v_serialByDevice_26=caps[1];
let v_wiredSerialsByModel_27=caps[2];
let v_device_37=Cell::new(U);
store(&v_device_37,arg(args,0));
{
let v_product_38=Cell::new(U);
let v_key_39=Cell::new(U);
let v_serial_40=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_device_37.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("razer"))?))){return Ok(B(true));}
store(&v_product_38,c.method(c.load("m_razer_devices",super::m_razer_devices::init,"RAZER_PRODUCTS")?,S("get"),&[c.get(v_device_37.get(),S("productId"))?])?);
if c.truth({let left=B(!c.truth(v_product_38.get()));if !c.truth(left){B(!c.truth(c.get(v_product_38.get(),S("wireless"))?))}else{left}}){return Ok(B(true));}
store(&v_key_39,c.call(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"razerModelKey")?,U,&[c.get(v_product_38.get(),S("model"))?])?);
if c.truth(B(!c.truth(c.method(c.val(v_wiredModels_28),S("has"),&[v_key_39.get()])?))){return Ok(B(true));}
store(&v_serial_40,c.call(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"deviceIdentitySerial")?,U,&[v_device_37.get(),c.val(v_serialByDevice_26)])?);
if c.truth(B(c.eq(v_serial_40.get(),U))){return Ok(B(true));}
if c.truth(B(c.eq(v_serial_40.get(),Null))){return Ok(B(false));}
return Ok(B(!c.truth({let left='v_opt_41: {{let recv=c.method(c.val(v_wiredSerialsByModel_27),S("get"),&[v_key_39.get()])?;if recv.nil(){break 'v_opt_41 U;}c.method(recv,S("has"),&[v_serial_40.get()])?}};if left.nil(){B(false)}else{left}})));
}
Ok(U)
}
// collapseRazerWiredPeers @ 1664
fn v_collapseRazerWiredPeers_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_devices_25=Cell::new(U);
let v_serialByDevice_26=c.slot(U);
store(&v_devices_25,arg(args,0));
c.assign(v_serialByDevice_26,arg(args,1));
{
let v_wiredSerialsByModel_27=c.slot(U);
let v_wiredModels_28=c.slot(U);
c.assign(v_wiredSerialsByModel_27,c.new_(c.global("Map"),&[])?);
c.assign(v_wiredModels_28,c.new_(c.global("Set"),&[])?);
{'v_loop_29: for elem in c.items(v_devices_25.get())?{c.step()?;let v_device_30=Cell::new(U);store(&v_device_30,elem);'v_loop_29_next: {{
let v_product_31=Cell::new(U);
let v_key_32=Cell::new(U);
let v_serial_33=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_device_30.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("razer"))?))){break 'v_loop_29_next;}
store(&v_product_31,c.method(c.load("m_razer_devices",super::m_razer_devices::init,"RAZER_PRODUCTS")?,S("get"),&[c.get(v_device_30.get(),S("productId"))?])?);
if c.truth({let left={let left=B(!c.truth(v_product_31.get()));if !c.truth(left){c.get(v_product_31.get(),S("wireless"))?}else{left}};if !c.truth(left){B(!c.truth(c.get(v_product_31.get(),S("hasBattery"))?))}else{left}}){break 'v_loop_29_next;}
store(&v_key_32,c.call(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"razerModelKey")?,U,&[c.get(v_product_31.get(),S("model"))?])?);
let _=c.method(c.val(v_wiredModels_28),S("add"),&[v_key_32.get()])?;
store(&v_serial_33,c.call(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"deviceIdentitySerial")?,U,&[v_device_30.get(),c.val(v_serialByDevice_26)])?);
if c.truth(v_serial_33.get()){{
let v_bucket_34=Cell::new(U);
store(&v_bucket_34,{let left=c.method(c.val(v_wiredSerialsByModel_27),S("get"),&[v_key_32.get()])?;if left.nil(){c.new_(c.global("Set"),&[])?}else{left}});
let _=c.method(v_bucket_34.get(),S("add"),&[v_serial_33.get()])?;
let _=c.method(c.val(v_wiredSerialsByModel_27),S("set"),&[v_key_32.get(),v_bucket_34.get()])?;
}}
}}}}
if c.truth(B(c.eq(c.get(c.val(v_wiredModels_28),S("size"))?,D(0.0)))){return Ok(c.list(&{let mut v_v_35=Vec::new();v_v_35.extend(c.items(v_devices_25.get())?);v_v_35}));}
return Ok(c.method(v_devices_25.get(),S("filter"),&[c.func(v_callback_36,false,Some(this),&[v_wiredModels_28,v_serialByDevice_26,v_wiredSerialsByModel_27])])?);
}
Ok(U)
}
// callback @ 1715
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// probeRazerSerial @ 1701
fn v_probeRazerSerial_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_43=Cell::new(U);
store(&v_device_43,arg(args,0));
{
let v_wasOpen_44=Cell::new(U);
let v_client_45=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"RazerHidClient")?,S("isSupported"),&[v_device_43.get()])?))){return Ok(Null);}
store(&v_wasOpen_44,c.get(v_device_43.get(),S("opened"))?);
store(&v_client_45,c.new_(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"RazerHidClient")?,&[v_device_43.get()])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(v_client_45.get(),S("open"),&[])?)?;
return Ok(Flow::Return(c.wait(c.method(v_client_45.get(),S("readSerial"),&[])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};{

if c.truth(B(!c.truth(v_wasOpen_44.get()))){let _=c.wait(c.method(c.method(v_client_45.get(),S("close"),&[])?,S("catch"),&[c.func(v_callback_46,false,Some(this),&[])])?)?;}
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 1735
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_wiredModels_49=caps[0];
let v_device_57=Cell::new(U);
store(&v_device_57,arg(args,0));
{
let v_product_58=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_device_57.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("razer"))?))){return Ok(B(false));}
store(&v_product_58,c.method(c.load("m_razer_devices",super::m_razer_devices::init,"RAZER_PRODUCTS")?,S("get"),&[c.get(v_device_57.get(),S("productId"))?])?);
return Ok(c.call(c.global("Boolean"),U,&[{let left={let left='v_opt_59: {c.get({let optional=v_product_58.get();if optional.nil(){break 'v_opt_59 U;}optional},S("wireless"))?};if c.truth(left){c.method(c.val(v_wiredModels_49),S("has"),&[c.call(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"razerModelKey")?,U,&[c.get(v_product_58.get(),S("model"))?])?])?}else{left}};if c.truth(left){B(c.eq(c.call(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"deviceIdentitySerial")?,U,&[v_device_57.get()])?,U))}else{left}}])?);
}
Ok(U)
}
// resolveRazerWiredPeers @ 1723
fn v_resolveRazerWiredPeers_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_devices_48=Cell::new(U);
store(&v_devices_48,arg(args,0));
{
let v_wiredModels_49=c.slot(U);
let v_needsProbe_50=Cell::new(U);
let v_serialByDevice_51=Cell::new(U);
c.assign(v_wiredModels_49,c.new_(c.global("Set"),&[])?);
{'v_loop_52: for elem in c.items(v_devices_48.get())?{c.step()?;let v_device_53=Cell::new(U);store(&v_device_53,elem);'v_loop_52_next: {{
let v_product_54=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_device_53.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("razer"))?))){break 'v_loop_52_next;}
store(&v_product_54,c.method(c.load("m_razer_devices",super::m_razer_devices::init,"RAZER_PRODUCTS")?,S("get"),&[c.get(v_device_53.get(),S("productId"))?])?);
if c.truth({let left={let left=v_product_54.get();if c.truth(left){B(!c.truth(c.get(v_product_54.get(),S("wireless"))?))}else{left}};if c.truth(left){c.get(v_product_54.get(),S("hasBattery"))?}else{left}}){{

let _=c.method(c.val(v_wiredModels_49),S("add"),&[c.call(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"razerModelKey")?,U,&[c.get(v_product_54.get(),S("model"))?])?])?;
}}
}}}}
if c.truth(B(c.eq(c.get(c.val(v_wiredModels_49),S("size"))?,D(0.0)))){return Ok(c.list(&{let mut v_v_55=Vec::new();v_v_55.extend(c.items(v_devices_48.get())?);v_v_55}));}
store(&v_needsProbe_50,c.method(v_devices_48.get(),S("some"),&[c.func(v_callback_56,false,Some(this),&[v_wiredModels_49])])?);
if c.truth(B(!c.truth(v_needsProbe_50.get()))){return Ok(c.call(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"collapseRazerWiredPeers")?,U,&[v_devices_48.get()])?);}
store(&v_serialByDevice_51,c.new_(c.global("Map"),&[])?);
{'v_loop_60: for elem in c.items(v_devices_48.get())?{c.step()?;let v_device_61=Cell::new(U);store(&v_device_61,elem);'v_loop_60_next: {{
let v_product_62=Cell::new(U);
let v_known_63=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_device_61.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("razer"))?))){break 'v_loop_60_next;}
store(&v_product_62,c.method(c.load("m_razer_devices",super::m_razer_devices::init,"RAZER_PRODUCTS")?,S("get"),&[c.get(v_device_61.get(),S("productId"))?])?);
if c.truth({let left=B(!c.truth(v_product_62.get()));if !c.truth(left){B(!c.truth(c.method(c.val(v_wiredModels_49),S("has"),&[c.call(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"razerModelKey")?,U,&[c.get(v_product_62.get(),S("model"))?])?])?))}else{left}}){break 'v_loop_60_next;}
store(&v_known_63,c.call(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"deviceIdentitySerial")?,U,&[v_device_61.get()])?);
if c.truth(B(!c.eq(v_known_63.get(),U))){{

let _=c.method(v_serialByDevice_51.get(),S("set"),&[v_device_61.get(),v_known_63.get()])?;
}}else{if c.truth(c.method(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"RazerHidClient")?,S("isSupported"),&[v_device_61.get()])?){{

let _=c.method(v_serialByDevice_51.get(),S("set"),&[v_device_61.get(),c.wait(c.call(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"probeRazerSerial")?,U,&[v_device_61.get()])?)?])?;
}}}
}}}}
return Ok(c.call(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"collapseRazerWiredPeers")?,U,&[v_devices_48.get(),v_serialByDevice_51.get()])?);
}
Ok(U)
}
// callback @ 1762
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_68=Cell::new(U);
store(&v_device_68,arg(args,0));
Ok(B(c.eq(c.get(v_device_68.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("razer"))?)))
}
// callback @ 1766
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_c_74=Cell::new(U);
store(&v_c_74,arg(args,0));
Ok(c.concat(&[S(""),c.method({let left=c.get(v_c_74.get(),S("usagePage"))?;if left.nil(){D(0.0)}else{left}},S("toString"),&[D(16.0)])?,S(":"),{let left=c.get(v_c_74.get(),S("usage"))?;if left.nil(){D(0.0)}else{left}},S("")]))
}
// callback @ 1778
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// razerProbeControlInterface @ 1761
fn v_razerProbeControlInterface_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_devices_65=Cell::new(U);
store(&v_devices_65,arg(args,0));
{
let v_candidates_66=Cell::new(U);
store(&v_candidates_66,c.method(v_devices_65.get(),S("filter"),&[c.func(v_callback_67,false,Some(this),&[])])?);
{'v_loop_69: for elem in c.items(v_candidates_66.get())?{c.step()?;let v_device_70=Cell::new(U);store(&v_device_70,elem);'v_loop_69_next: {{
let v_client_71=Cell::new(U);
let v_tag_72=Cell::new(U);
store(&v_client_71,c.new_(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"RazerHidClient")?,&[v_device_70.get()])?);
store(&v_tag_72,c.add(c.concat(&[S("[razer-probe] 0x"),c.method(c.method(c.get(v_device_70.get(),S("productId"))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(4.0),S("0")])?,S(" ")]),c.method(c.method(c.get(v_device_70.get(),S("collections"))?,S("map"),&[c.func(v_callback_73,false,Some(this),&[])])?,S("join"),&[S(",")])?));
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(v_client_71.get(),S("open"),&[])?)?;
if c.truth(c.wait(c.method(v_client_71.get(),S("probeReachable"),&[])?)?){{

let _=c.method(c.global("console"),S("info"),&[c.concat(&[S(""),v_tag_72.get(),S(" -> answered")])])?;
return Ok(Flow::Return(v_client_71.get()));
}}
let _=c.method(c.global("console"),S("info"),&[c.concat(&[S(""),v_tag_72.get(),S(" -> opened, no reply")])])?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_75=Cell::new(U);store(&v_error_75,caught);{

let _=c.method(c.global("console"),S("info"),&[c.concat(&[S(""),v_tag_72.get(),S(" -> "),{if c.truth(B(c.is_a(v_error_75.get(),c.global("Error")))){c.get(v_error_75.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_75.get()])?}},S("")])])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_69;},Flow::Continue=>{break 'v_loop_69_next;}}}
let _=c.wait(c.method(c.method(v_client_71.get(),S("close"),&[])?,S("catch"),&[c.func(v_callback_76,false,Some(this),&[])])?)?;
}}}}
return Ok(Null);
}
Ok(U)
}
// callback @ 27
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___78=Cell::new(U);
let v_index_79=Cell::new(U);
store(&v___78,arg(args,0));
store(&v_index_79,arg(args,1));
Ok(D(c.num(c.add(v_index_79.get(),D(1.0)))*c.num(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"SLEEP_STEP_SECONDS")?)))
}
// callback @ 34
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___81=Cell::new(U);
let v_index_82=Cell::new(U);
store(&v___81,arg(args,0));
store(&v_index_82,arg(args,1));
Ok(c.add(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"LOW_POWER_MIN_PERCENT")?,D(c.num(v_index_82.get())*c.num(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"LOW_POWER_STEP_PERCENT")?))))
}
// RazerHidClient_constructor @ 160
fn v_RazerHidClient_constructor_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_84=Cell::new(U);
store(&v_device_84,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_84.get())?};
}
Ok(U)
}
// RazerHidClient_isSupported @ 163
fn v_RazerHidClient_isSupported_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_86=Cell::new(U);
store(&v_device_86,arg(args,0));
{
let v_product_87=Cell::new(U);
store(&v_product_87,c.method(c.load("m_razer_devices",super::m_razer_devices::init,"RAZER_PRODUCTS")?,S("get"),&[c.get(v_device_86.get(),S("productId"))?])?);
if c.truth({let left=B(!c.eq(c.get(v_device_86.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("razer"))?));if !c.truth(left){B(!c.truth(v_product_87.get()))}else{left}}){return Ok(B(false));}
if c.truth(c.get(v_product_87.get(),S("nativeOnly"))?){return Ok(B(false));}
if c.truth(B(c.eq(c.get(v_product_87.get(),S("consumerControlInterface"))?,B(true)))){{

return Ok(c.call(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"hasConsumerFeatureControlInterface")?,U,&[v_device_86.get()])?);
}}
return Ok({let left=c.call(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"isMouseControlInterface")?,U,&[v_device_86.get()])?;if !c.truth(left){{let left=B(c.eq(c.get(v_product_87.get(),S("vendorControlInterface"))?,B(true)));if c.truth(left){c.call(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"hasVendorCollection")?,U,&[v_device_86.get()])?}else{left}}}else{left}});
}
Ok(U)
}
// RazerHidClient_profile @ 178
fn v_RazerHidClient_profile_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_razer_devices",super::m_razer_devices::init,"RAZER_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
}
Ok(U)
}
// RazerHidClient_usesHighRatePolling @ 190
fn v_RazerHidClient_usesHighRatePolling_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.eq(c.get(this,S("discoveredHighRatePolling"))?,Null))){return Ok(c.get(this,S("discoveredHighRatePolling"))?);}
return Ok({let left='v_opt_90: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_90 U;}optional},S("highRatePolling"))?};if left.nil(){c.method(this,S("isWireless"),&[])?}else{left}});
}
Ok(U)
}
// RazerHidClient_dpiStorageByte @ 196
fn v_RazerHidClient_dpiStorageByte_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_92: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_92 U;}optional},S("dpiStorageByte"))?};if left.nil(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{left}});
}
Ok(U)
}
// RazerHidClient_resolveProfileStorageByte @ 209
fn v_RazerHidClient_resolveProfileStorageByte_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_94=Cell::new(U);
let v_active_95=Cell::new(U);
if c.truth(B(!c.eq('v_opt_96: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_96 U;}optional},S("activeProfileStorage"))?},B(true)))){return Ok(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?);}
store(&v_reply_94,c.wait(c.method(this,S("request"),&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_PROFILE_READ")?,S("activeProfile"))?])?)?);
store(&v_active_95,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"decodeRazerActiveProfile")?,U,&[v_reply_94.get()])?);
if c.truth(B(c.eq(v_active_95.get(),Null))){{

return Err(c.new_(c.global("Error"),&[S("The mouse reported an invalid active onboard profile.")])?);
}}
return Ok(v_active_95.get());
}
Ok(U)
}
// RazerHidClient_resolveDpiStorageByte @ 224
fn v_RazerHidClient_resolveDpiStorageByte_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(c.eq('v_opt_98: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_98 U;}optional},S("activeProfileStorage"))?},B(true)))){return Ok(c.method(this,S("resolveProfileStorageByte"),&[])?);}
return Ok(c.method(this,S("dpiStorageByte"),&[])?);
}
Ok(U)
}
// callback @ 231
fn v_callback_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// RazerHidClient_enqueueDpi @ 229
fn v_RazerHidClient_enqueueDpi_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_work_100=Cell::new(U);
store(&v_work_100,arg(args,0));
{
let v_run_101=Cell::new(U);
store(&v_run_101,c.method(c.get(this,S("dpiQueue"))?,S("then"),&[v_work_100.get(),v_work_100.get()])?);
let _={let obj=this;let key=S("dpiQueue");c.set(obj,key,c.method(v_run_101.get(),S("catch"),&[c.func(v_callback_102,false,Some(this),&[])])?)?};
return Ok(v_run_101.get());
}
Ok(U)
}
// RazerHidClient_syncLightingStorage @ 234
fn v_RazerHidClient_syncLightingStorage_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_storage_104=Cell::new(U);
store(&v_storage_104,arg(args,0));
{

if c.truth(B(!c.eq(c.get(this,S("lightingStorage"))?,v_storage_104.get()))){{

let _={let obj=this;let key=S("lightingZones");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("perLedLighting");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lightingStorage");c.set(obj,key,v_storage_104.get())?};
}}
}
Ok(U)
}
// RazerHidClient_extendedLightingZoneDefs @ 241
fn v_RazerHidClient_extendedLightingZoneDefs_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(B(c.eq('v_opt_106: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_106 U;}optional},S("underglowLighting"))?},B(true)))){c.list(&{let mut v_v_107=Vec::new();v_v_107.extend(c.items(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"EXTENDED_LIGHTING_ZONES")?)?);v_v_107.push(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"UNDERGLOW_LIGHTING_ZONE")?);v_v_107})}else{c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"EXTENDED_LIGHTING_ZONES")?}});
}
Ok(U)
}
// RazerHidClient_open @ 246
fn v_RazerHidClient_open_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.call(c.load("m_drivers_razer_hid_open",super::m_drivers_razer_hid_open::init,"openRazerDevice")?,U,&[c.get(this,S("device"))?])?)?;
}
Ok(U)
}
// callback @ 276
fn v_callback_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_listener_110=caps[0];


{

let _=c.method(c.get(this,S("dpiListeners"))?,S("delete"),&[c.val(v_listener_110)])?;
if c.truth(B(c.eq(c.get(c.get(this,S("dpiListeners"))?,S("size"))?,D(0.0)))){let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;}
}
Ok(U)
}
// RazerHidClient_onDpiChange @ 272
fn v_RazerHidClient_onDpiChange_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_listener_110=c.slot(U);
c.assign(v_listener_110,arg(args,0));
{

if c.truth(B(c.eq(c.get(c.get(this,S("dpiListeners"))?,S("size"))?,D(0.0)))){let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;}
let _=c.method(c.get(this,S("dpiListeners"))?,S("add"),&[c.val(v_listener_110)])?;
return Ok(c.func(v_callback_111,false,Some(this),&[v_listener_110]));
}
Ok(U)
}
// RazerHidClient_close @ 282
fn v_RazerHidClient_close_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(c.get(this,S("staticReads"))?,S("clear"),&[])?;
let _={let obj=this;let key=S("asymmetricKnown");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("buttonMappingsKnown");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("discoveredPollingRates");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("discoveredHighRatePolling");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lightingZones");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lightingStorage");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("perLedLighting");c.set(obj,key,Null)?};
let _=c.method(c.get(this,S("customDynamicCurvePoints"))?,S("clear"),&[])?;
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// RazerHidClient_probeReachable @ 306
fn v_RazerHidClient_probeReachable_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("firmware"))?])?)?;
return Ok(Flow::Return(B(true)));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(B(false)));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 317
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 317
fn v_callback_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("serial"))?])?,S("catch"),&[c.func(v_callback_118,false,Some(this),&[])])?)
}
// RazerHidClient_readSerial @ 316
fn v_RazerHidClient_readSerial_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_115=Cell::new(U);
let v_serial_116=Cell::new(U);
store(&v_reply_115,c.wait(c.method(this,S("once"),&[S("serial"),c.func(v_callback_117,false,Some(this),&[])])?)?);
store(&v_serial_116,{if c.truth(v_reply_115.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeSerial")?,U,&[v_reply_115.get()])?}else{S("")}});
return Ok({if c.truth(B(c.cmp(c.get(v_serial_116.get(),S("length"))?,D(0.0))>0.0)){v_serial_116.get()}else{Null}});
}
Ok(U)
}
// RazerHidClient_displayName @ 321
fn v_RazerHidClient_displayName_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_known_120=Cell::new(U);
store(&v_known_120,c.method(this,S("profile"),&[])?);
return Ok({if c.truth(v_known_120.get()){c.concat(&[S("Razer "),c.get(v_known_120.get(),S("model"))?,S("")])}else{{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("Razer")}else{left}}}});
}
Ok(U)
}
// RazerHidClient_isWireless @ 325
fn v_RazerHidClient_isWireless_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_122: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_122 U;}optional},S("wireless"))?};if left.nil(){B(false)}else{left}});
}
Ok(U)
}
// RazerHidClient_connectionDetail @ 335
fn v_RazerHidClient_connectionDetail_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wireless_124=Cell::new(U);
store(&v_wireless_124,arg(args,0));
{
let v_link_125=Cell::new(U);
store(&v_link_125,{let left='v_opt_126: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_126 U;}optional},S("connectionLabel"))?};if left.nil(){{if c.truth(v_wireless_124.get()){S("HyperSpeed receiver")}else{S("Wired USB")}}}else{left}});
return Ok({if c.truth(B(c.eq('v_opt_127: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_127 U;}optional},S("verified"))?},B(false)))){c.concat(&[S(""),v_link_125.get(),S(" · untested model")])}else{v_link_125.get()}});
}
Ok(U)
}
// RazerHidClient_maxDpi @ 340
fn v_RazerHidClient_maxDpi_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_129: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_129 U;}optional},S("maxDpi"))?};if left.nil(){D(35000.0)}else{left}});
}
Ok(U)
}
// RazerHidClient_getSupportedPollingRates @ 343
fn v_RazerHidClient_getSupportedPollingRates_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("discoveredPollingRates"))?){return Ok(c.list(&{let mut v_v_131=Vec::new();v_v_131.extend(c.items(c.get(this,S("discoveredPollingRates"))?)?);v_v_131}));}
return Ok(c.list(&{let mut v_v_132=Vec::new();v_v_132.extend(c.items({let left='v_opt_133: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_133 U;}optional},S("pollingRates"))?};if left.nil(){c.load("m_razer_devices",super::m_razer_devices::init,"RATES_1K")?}else{left}})?);v_v_132}));
}
Ok(U)
}
// RazerHidClient_getSleepOptions @ 349
fn v_RazerHidClient_getSleepOptions_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_135=Vec::new();v_v_135.extend(c.items(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"SLEEP_OPTIONS")?)?);v_v_135}));
}
Ok(U)
}
// RazerHidClient_getLowPowerOptions @ 353
fn v_RazerHidClient_getLowPowerOptions_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_137=Vec::new();v_v_137.extend(c.items(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"LOW_POWER_OPTIONS")?)?);v_v_137}));
}
Ok(U)
}
// RazerHidClient_getLowPowerPollingCeiling @ 357
fn v_RazerHidClient_getLowPowerPollingCeiling_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"LOW_POWER_MAX_POLLING_HZ")?);
}
Ok(U)
}
// RazerHidClient_getDpiOptions @ 361
fn v_RazerHidClient_getDpiOptions_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_140=Cell::new(U);
store(&v_options_140,c.list(&[]));
{let v_dpi_142=Cell::new(U);store(&v_dpi_142,c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"DPI_MIN")?);'v_loop_141: while c.truth(B(c.cmp(v_dpi_142.get(),c.method(this,S("maxDpi"),&[])?)<=0.0)){c.step()?;'v_loop_141_next: {let _=c.method(v_options_140.get(),S("push"),&[v_dpi_142.get()])?;}let _={let old=v_dpi_142.get();let new=c.add(old,D(1.0));store(&v_dpi_142,new);new};}}
return Ok(v_options_140.get());
}
Ok(U)
}
// callback @ 370
fn v_callback_168(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("firmware"))?])?)
}
// callback @ 373
fn v_callback_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 373
fn v_callback_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("serial"))?])?,S("catch"),&[c.func(v_callback_170,false,Some(this),&[])])?)
}
// callback @ 383
fn v_callback_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_173=Cell::new(U);
store(&v_error_173,arg(args,0));
{

if c.truth(B(c.eq('v_opt_174: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_174 U;}optional},S("verified"))?},B(true)))){return Err(v_error_173.get());}
return Ok(Null);
}
Ok(U)
}
// callback @ 392
fn v_callback_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 393
fn v_callback_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 411
fn v_callback_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 418
fn v_callback_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 419
fn v_callback_185(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// RazerHidClient_readStatus @ 367
fn v_RazerHidClient_readStatus_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_wireless_144=Cell::new(U);
let v_firmware_145=Cell::new(U);
let v_serial_146=Cell::new(U);
let v_hasBattery_147=Cell::new(U);
let v_battery_148=Cell::new(U);
let v_sleep_149=Cell::new(U);
let v_lowPower_150=Cell::new(U);
let v_activeProfile_151=Cell::new(U);
let v_dpiStorage_152=Cell::new(U);
let v_profileStorage_153=Cell::new(U);
let v_dpi_154=Cell::new(U);
let v_stages_155=Cell::new(U);
let v_pollingRateHz_156=Cell::new(U);
let v_buttonMappings_157=Cell::new(U);
let v_liftOff_158=Cell::new(U);
let v_angleTuningReply_159=Cell::new(U);
let v_angleTuning_160=Cell::new(U);
let v_dynamicSensitivityEnabled_161=Cell::new(U);
let v_dynamicSensitivityMode_162=Cell::new(U);
let v_lighting_163=Cell::new(U);
let v_extendedZones_164=Cell::new(U);
let v_lightingZones_165=Cell::new(U);
let v_scrollWheel_166=Cell::new(U);
let v_buttonLayout_167=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_wireless_144,c.method(this,S("isWireless"),&[])?);
store(&v_firmware_145,c.wait(c.method(this,S("once"),&[S("firmware"),c.func(v_callback_168,false,Some(this),&[])])?)?);
if c.truth(B(!c.truth(v_firmware_145.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not report a firmware version.")])?);}
store(&v_serial_146,c.wait(c.method(this,S("once"),&[S("serial"),c.func(v_callback_169,false,Some(this),&[])])?)?);
store(&v_hasBattery_147,B(!c.eq('v_opt_171: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_171 U;}optional},S("hasBattery"))?},B(false))));
store(&v_battery_148,{if c.truth(v_hasBattery_147.get()){c.wait(c.method(c.method(this,S("readBattery"),&[])?,S("catch"),&[c.func(v_callback_172,false,Some(this),&[])])?)?}else{Null}});
store(&v_sleep_149,{if c.truth(v_hasBattery_147.get()){c.wait(c.method(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("sleepTimeout"))?])?,S("catch"),&[c.func(v_callback_175,false,Some(this),&[])])?)?}else{Null}});
store(&v_lowPower_150,{if c.truth(v_hasBattery_147.get()){c.wait(c.method(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("lowPowerThreshold"))?])?,S("catch"),&[c.func(v_callback_176,false,Some(this),&[])])?)?}else{Null}});
store(&v_activeProfile_151,{if c.truth(B(c.eq('v_opt_177: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_177 U;}optional},S("activeProfileStorage"))?},B(true)))){c.wait(c.method(this,S("resolveProfileStorageByte"),&[])?)?}else{Null}});
store(&v_dpiStorage_152,{let left=v_activeProfile_151.get();if left.nil(){c.method(this,S("dpiStorageByte"),&[])?}else{left}});
store(&v_profileStorage_153,{let left=v_activeProfile_151.get();if left.nil(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{left}});
store(&v_dpi_154,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeDpi")?,U,&[c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadDpiCommand")?,U,&[v_dpiStorage_152.get()])?])?)?])?);
store(&v_stages_155,c.wait(c.method(this,S("readDpiStages"),&[{let left=v_activeProfile_151.get();if left.nil(){U}else{left}}])?)?);
store(&v_pollingRateHz_156,c.wait(c.method(this,S("readPollingRateHz"),&[])?)?);
store(&v_buttonMappings_157,c.wait(c.method(this,S("currentButtonMappings"),&[])?)?);
store(&v_liftOff_158,{if c.truth(B(c.eq('v_opt_178: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_178 U;}optional},S("liftOff"))?},B(true)))){c.wait(c.method(this,S("readLiftOff"),&[])?)?}else{Null}});
store(&v_angleTuningReply_159,{if c.truth(B(c.eq('v_opt_179: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_179 U;}optional},S("angleTuning"))?},B(true)))){c.wait(c.method(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadAngleTuningCommand")?,U,&[v_profileStorage_153.get()])?])?,S("catch"),&[c.func(v_callback_180,false,Some(this),&[])])?)?}else{Null}});
store(&v_angleTuning_160,{if c.truth(v_angleTuningReply_159.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeAngleTuning")?,U,&[v_angleTuningReply_159.get()])?}else{U}});
store(&v_dynamicSensitivityEnabled_161,U);
store(&v_dynamicSensitivityMode_162,U);
if c.truth(B(c.eq('v_opt_181: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_181 U;}optional},S("dynamicSensitivity"))?},B(true)))){{
let v_stateReply_182=Cell::new(U);
let v_modeReply_183=Cell::new(U);
let v_v_186=c.wait(c.method(c.global("Promise"),S("all"),&[c.list(&[c.method(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadDynamicSensitivityStateCommand")?,U,&[v_profileStorage_153.get()])?])?,S("catch"),&[c.func(v_callback_184,false,Some(this),&[])])?,c.method(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadDynamicSensitivityModeCommand")?,U,&[v_profileStorage_153.get()])?])?,S("catch"),&[c.func(v_callback_185,false,Some(this),&[])])?])])?)?;store(&v_stateReply_182,c.get(v_v_186,D(0.0))?);store(&v_modeReply_183,c.get(v_v_186,D(1.0))?);
if c.truth(v_stateReply_182.get()){let _={store(&v_dynamicSensitivityEnabled_161,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeDynamicSensitivityState")?,U,&[v_stateReply_182.get()])?)};}
if c.truth(v_modeReply_183.get()){let _={store(&v_dynamicSensitivityMode_162,{let left=c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeDynamicSensitivityMode")?,U,&[v_modeReply_183.get()])?;if left.nil(){U}else{left}})};}
}}
store(&v_lighting_163,{if c.truth(B(c.eq('v_opt_187: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_187 U;}optional},S("standardMatrixLighting"))?},B(true)))){c.wait(c.method(this,S("readLighting"),&[])?)?}else{Null}});
store(&v_extendedZones_164,{if c.truth(B(c.eq('v_opt_188: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_188 U;}optional},S("extendedMatrixLighting"))?},B(true)))){c.wait(c.method(this,S("readExtendedLighting"),&[v_profileStorage_153.get()])?)?}else{Null}});
store(&v_lightingZones_165,{if c.truth(v_extendedZones_164.get()){{if c.truth('v_opt_189: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_189 U;}optional},S("extendedCustomFrameLedCount"))?}){c.list(&{let mut v_v_190=Vec::new();v_v_190.extend(c.items(v_extendedZones_164.get())?);v_v_190.extend(c.items(c.method(this,S("perLedLightingFromCache"),&[])?)?);v_v_190})}else{v_extendedZones_164.get()}}}else{{if c.truth({let left=v_lighting_163.get();if c.truth(left){'v_opt_191: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_191 U;}optional},S("oneRowCustomFrameLedCount"))?}}else{left}}){c.list(&{let mut v_v_192=Vec::new();v_v_192.push(v_lighting_163.get());v_v_192.extend(c.items(c.method(this,S("perLedLightingFromCache"),&[])?)?);v_v_192})}else{Null}}}});
store(&v_scrollWheel_166,{if c.truth(B(c.eq('v_opt_193: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_193 U;}optional},S("scrollWheelControl"))?},B(true)))){c.wait(c.method(this,S("readScrollWheelConfig"),&[v_profileStorage_153.get()])?)?}else{Null}});
store(&v_buttonLayout_167,c.method(this,S("getButtonLayout"),&[])?);
return Ok({let v_obj_194=c.obj(&[]);c.set(v_obj_194,S("brand"),S("Razer"))?;
c.set(v_obj_194,S("name"),c.method(this,S("displayName"),&[])?)?;
c.set(v_obj_194,S("ui"),{let v_obj_195=c.obj(&[]);c.set(v_obj_195,S("family"),S("razer"))?;
c.set(v_obj_195,S("settingsReady"),B(true))?;
c.set(v_obj_195,S("valuesVerified"),B(true))?;
c.set(v_obj_195,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_195,S("hideProcessingCard"),B(true))?;
c.set(v_obj_195,S("hideSignalCard"),B(true))?;
c.set(v_obj_195,S("showAdvancedSection"),{let left=B(!c.eq(v_sleep_149.get(),Null));if !c.truth(left){B(!c.eq(v_buttonMappings_157.get(),Null))}else{left}})?;
c.set(v_obj_195,S("forceShowBattery"),{if c.truth(v_battery_148.get()){B(true)}else{U}})?;
c.set(v_obj_195,S("defaultDisplayName"),'v_opt_196: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_196 U;}optional},S("model"))?})?;
c.copy(v_obj_195,{if c.truth(B(!c.eq(v_angleTuning_160.get(),U))){c.obj(&[(S("angleTuningOnPerformance"),B(true)),
(S("angleTuningRange"),c.obj(&[(S("min"),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_ANGLE_TUNING_MIN")?),
(S("max"),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_ANGLE_TUNING_MAX")?)])),
(S("hideAdvancedAngleTuning"),B(true))])}else{c.obj(&[])}})?;
c.copy(v_obj_195,{if c.truth(v_stages_155.get()){c.obj(&[(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.get(c.get(v_stages_155.get(),S("stages"))?,S("length"))?),
(S("countEditable"),B(false)),
(S("minDpi"),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"DPI_MIN")?),
(S("maxDpi"),c.method(this,S("maxDpi"),&[])?),
(S("stepDpi"),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"DPI_STEP")?)]))])}else{c.obj(&[])}})?;v_obj_195})?;
c.set(v_obj_194,S("batteryPercent"),{let left='v_opt_197: {c.get({let optional=v_battery_148.get();if optional.nil(){break 'v_opt_197 U;}optional},S("percent"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_194,S("batteryState"),{let left='v_opt_198: {c.get({let optional=v_battery_148.get();if optional.nil(){break 'v_opt_198 U;}optional},S("state"))?};if left.nil(){S("Unknown")}else{left}})?;
c.set(v_obj_194,S("dpi"),c.get(v_dpi_154.get(),S("x"))?)?;
c.set(v_obj_194,S("dpiY"),c.get(v_dpi_154.get(),S("y"))?)?;
c.set(v_obj_194,S("supportsSeparateDpiAxes"),B(true))?;
c.set(v_obj_194,S("pollingRateHz"),v_pollingRateHz_156.get())?;
c.set(v_obj_194,S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?)?;
c.set(v_obj_194,S("activeProfile"),v_activeProfile_151.get())?;
c.set(v_obj_194,S("connectionType"),{if c.truth(v_wireless_144.get()){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_194,S("connectionDetail"),c.method(this,S("connectionDetail"),&[v_wireless_144.get()])?)?;
c.set(v_obj_194,S("sleepTimeout"),{if c.truth(v_sleep_149.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeSleepTimeout")?,U,&[v_sleep_149.get()])?}else{Null}})?;
c.set(v_obj_194,S("lowBatteryWarning"),{if c.truth(v_lowPower_150.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeLowPowerThreshold")?,U,&[v_lowPower_150.get()])?}else{Null}})?;
c.set(v_obj_194,S("unitId"),{if c.truth(v_serial_146.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeSerial")?,U,&[v_serial_146.get()])?}else{Null}})?;
c.set(v_obj_194,S("liftOffDistance"),{let left='v_opt_199: {c.get({let optional=v_liftOff_158.get();if optional.nil(){break 'v_opt_199 U;}optional},S("tracking"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_194,S("supportedLiftOffDistances"),{if c.truth(v_liftOff_158.get()){c.list(&{let mut v_v_200=Vec::new();v_v_200.extend(c.items(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TRACKING_DISTANCES")?)?);v_v_200})}else{c.list(&[])}})?;
c.set(v_obj_194,S("asymmetricLiftOff"),{if c.truth({let left=v_liftOff_158.get();if c.truth(left){c.method(this,S("hasAsymmetricLiftOff"),&[])?}else{left}}){c.obj(&[(S("enabled"),c.wait(c.method(this,S("asymmetricMode"),&[v_liftOff_158.get()])?)?),
(S("liftOff"),c.get(v_liftOff_158.get(),S("liftOff"))?),
(S("landing"),c.get(v_liftOff_158.get(),S("landing"))?),
(S("liftOffRange"),c.obj(&[(S("min"),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LIFT_OFF_MIN")?),
(S("max"),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LIFT_OFF_MAX")?)])),
(S("landingRange"),c.obj(&[(S("min"),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LANDING_MIN")?),
(S("max"),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LANDING_MAX")?)]))])}else{Null}})?;
c.copy(v_obj_194,{if c.truth(B(!c.eq(v_angleTuning_160.get(),U))){c.obj(&[(S("angleTuning"),v_angleTuning_160.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_194,{if c.truth(B(!c.eq(v_dynamicSensitivityEnabled_161.get(),U))){c.obj(&[(S("dynamicSensitivityEnabled"),v_dynamicSensitivityEnabled_161.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_194,{if c.truth(B(!c.eq(v_dynamicSensitivityMode_162.get(),U))){c.obj(&[(S("dynamicSensitivityMode"),v_dynamicSensitivityMode_162.get())])}else{c.obj(&[])}})?;
c.set(v_obj_194,S("razerButtonMappings"),{let left=v_buttonMappings_157.get();if left.nil(){U}else{left}})?;
c.copy(v_obj_194,{if c.truth(v_buttonLayout_167.get()){c.obj(&[(S("razerButtonLayout"),c.list(&{let mut v_v_201=Vec::new();v_v_201.extend(c.items(v_buttonLayout_167.get())?);v_v_201}))])}else{c.obj(&[])}})?;
c.copy(v_obj_194,{if c.truth(v_scrollWheel_166.get()){{let v_obj_202=c.obj(&[]);c.set(v_obj_202,S("razerScrollMode"),c.get(v_scrollWheel_166.get(),S("mode"))?)?;
c.set(v_obj_202,S("razerScrollAcceleration"),c.get(v_scrollWheel_166.get(),S("acceleration"))?)?;
c.set(v_obj_202,S("razerScrollSmartReel"),c.get(v_scrollWheel_166.get(),S("smartReel"))?)?;
c.copy(v_obj_202,{if c.truth(B(!c.loose(c.get(v_scrollWheel_166.get(),S("accelerationLevel"))?,Null))){c.obj(&[(S("razerScrollAccelerationLevel"),c.get(v_scrollWheel_166.get(),S("accelerationLevel"))?)])}else{c.obj(&[])}})?;
c.copy(v_obj_202,{if c.truth(B(!c.loose(c.get(v_scrollWheel_166.get(),S("smartReelLevel"))?,Null))){c.obj(&[(S("razerScrollSmartReelLevel"),c.get(v_scrollWheel_166.get(),S("smartReelLevel"))?)])}else{c.obj(&[])}})?;v_obj_202}}else{c.obj(&[])}})?;
c.set(v_obj_194,S("lighting"),{let left=v_lighting_163.get();if left.nil(){'v_opt_203: {c.get({let optional=v_lightingZones_165.get();if optional.nil(){break 'v_opt_203 U;}optional},D(0.0))?}}else{left}})?;
c.set(v_obj_194,S("lightingZones"),{let left=v_lightingZones_165.get();if left.nil(){U}else{left}})?;
c.copy(v_obj_194,{if c.truth(v_stages_155.get()){c.obj(&[(S("dpiStages"),c.get(v_stages_155.get(),S("stages"))?),
(S("activeDpiStage"),c.get(v_stages_155.get(),S("active"))?)])}else{c.obj(&[])}})?;
c.set(v_obj_194,S("firmware"),c.list(&[c.concat(&[S("Mouse "),c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeFirmwareVersion")?,U,&[v_firmware_145.get()])?,S("")])]))?;v_obj_194});
}
Ok(U)
}
// callback @ 551
fn v_callback_212(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 550
fn v_callback_208(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mappings_205=caps[0];
let v_control_209=Cell::new(U);
store(&v_control_209,arg(args,0));
{
let v_reply_210=Cell::new(U);
let v_mapping_211=Cell::new(U);
store(&v_reply_210,c.wait(c.method(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadButtonMappingCommand")?,U,&[v_control_209.get()])?])?,S("catch"),&[c.func(v_callback_212,false,Some(this),&[])])?)?);
store(&v_mapping_211,{if c.truth(v_reply_210.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerDecodeButtonMapping")?,U,&[v_reply_210.get()])?}else{Null}});
if c.truth(v_mapping_211.get()){let _={let obj=c.val(v_mappings_205);let key=v_control_209.get();c.set(obj,key,v_mapping_211.get())?};}
}
Ok(U)
}
// callback @ 557
fn v_callback_217(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 556
fn v_callback_213(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mappings_205=caps[0];
let v_control_214=Cell::new(U);
store(&v_control_214,arg(args,0));
{
let v_reply_215=Cell::new(U);
let v_state_216=Cell::new(U);
store(&v_reply_215,c.wait(c.method(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadToggleControlCommand")?,U,&[v_control_214.get()])?])?,S("catch"),&[c.func(v_callback_217,false,Some(this),&[])])?)?);
store(&v_state_216,{if c.truth(v_reply_215.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerDecodeToggleControl")?,U,&[v_control_214.get(),v_reply_215.get()])?}else{Null}});
if c.truth(v_state_216.get()){let _={let obj=c.val(v_mappings_205);let key=v_control_214.get();c.set(obj,key,v_state_216.get())?};}
}
Ok(U)
}
// RazerHidClient_readButtonMappings @ 545
fn v_RazerHidClient_readButtonMappings_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_mappings_205=c.slot(U);
if c.truth(B(!c.eq('v_opt_206: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_206 U;}optional},S("buttonMapping"))?},B(true)))){return Ok(Null);}
c.assign(v_mappings_205,c.obj(&[]));
let _=c.wait(c.method(c.global("Promise"),S("all"),&[c.list(&{let mut v_v_207=Vec::new();v_v_207.extend(c.items(c.method(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_BUTTON_CONTROLS")?,S("map"),&[c.func(v_callback_208,true,Some(this),&[v_mappings_205])])?)?);v_v_207.extend(c.items(c.method(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TOGGLE_CONTROLS")?,S("map"),&[c.func(v_callback_213,true,Some(this),&[v_mappings_205])])?)?);v_v_207})])?)?;
return Ok({if c.truth(B(c.cmp(c.get(c.method(c.global("Object"),S("keys"),&[c.val(v_mappings_205)])?,S("length"))?,D(0.0))>0.0)){c.val(v_mappings_205)}else{Null}});
}
Ok(U)
}
// RazerHidClient_currentButtonMappings @ 570
fn v_RazerHidClient_currentButtonMappings_218(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(this,S("buttonMappingsKnown"))?))){{

let _={let obj=this;let key=S("buttonMappings");c.set(obj,key,c.wait(c.method(this,S("readButtonMappings"),&[])?)?)?};
let _={let obj=this;let key=S("buttonMappingsKnown");c.set(obj,key,B(true))?};
}}
return Ok(c.get(this,S("buttonMappings"))?);
}
Ok(U)
}
// RazerHidClient_setButtonMapping @ 584
fn v_RazerHidClient_setButtonMapping_219(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_220=Cell::new(U);
let v_mapping_221=Cell::new(U);
store(&v_control_220,arg(args,0));
store(&v_mapping_221,arg(args,1));
{
let v_reply_222=Cell::new(U);
let v_confirmed_223=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_BUTTON_CONTROLS")?,S("includes"),&[v_control_220.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.method(this,S("displayName"),&[])?,S(" has no "),{let left=c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_BUTTON_CONTROL_LABEL")?,v_control_220.get())?;if left.nil(){c.call(c.global("String"),U,&[v_control_220.get()])?}else{left}},S(" control.")])])?);
}}
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetButtonMappingCommand")?,U,&[v_control_220.get(),v_mapping_221.get()])?])?)?;
store(&v_reply_222,c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadButtonMappingCommand")?,U,&[v_control_220.get()])?])?)?);
store(&v_confirmed_223,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerDecodeButtonMapping")?,U,&[v_reply_222.get()])?);
if c.truth(B(!c.eq(v_confirmed_223.get(),v_mapping_221.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_confirmed_223.get();if left.nil(){S("an unrecognised mapping")}else{left}},S(" for "),c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_BUTTON_CONTROL_LABEL")?,v_control_220.get())?,S(" instead of "),v_mapping_221.get(),S(".")])])?);
}}
let _={let obj=this;let key=S("buttonMappings");c.set(obj,key,{let v_obj_224=c.obj(&[]);c.copy(v_obj_224,c.get(this,S("buttonMappings"))?)?;
c.set(v_obj_224,v_control_220.get(),v_confirmed_223.get())?;v_obj_224})?};
let _={let obj=this;let key=S("buttonMappingsKnown");c.set(obj,key,B(true))?};
return Ok(v_confirmed_223.get());
}
Ok(U)
}
// RazerHidClient_setToggleControl @ 606
fn v_RazerHidClient_setToggleControl_225(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_226=Cell::new(U);
let v_label_227=Cell::new(U);
store(&v_control_226,arg(args,0));
store(&v_label_227,arg(args,1));
{
let v_reply_228=Cell::new(U);
let v_confirmed_229=Cell::new(U);
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetToggleControlCommand")?,U,&[v_control_226.get(),v_label_227.get()])?])?)?;
store(&v_reply_228,c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadToggleControlCommand")?,U,&[v_control_226.get()])?])?)?);
store(&v_confirmed_229,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerDecodeToggleControl")?,U,&[v_control_226.get(),v_reply_228.get()])?);
if c.truth(B(!c.eq(v_confirmed_229.get(),v_label_227.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_confirmed_229.get();if left.nil(){S("an unrecognised state")}else{left}},S(" for "),c.get(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TOGGLE_CONTROL_INFO")?,v_control_226.get())?,S("label"))?,S(" instead of "),v_label_227.get(),S(".")])])?);
}}
let _={let obj=this;let key=S("buttonMappings");c.set(obj,key,{let v_obj_230=c.obj(&[]);c.copy(v_obj_230,c.get(this,S("buttonMappings"))?)?;
c.set(v_obj_230,v_control_226.get(),v_confirmed_229.get())?;v_obj_230})?};
let _={let obj=this;let key=S("buttonMappingsKnown");c.set(obj,key,B(true))?};
return Ok(v_confirmed_229.get());
}
Ok(U)
}
// RazerHidClient_getButtonLayout @ 618
fn v_RazerHidClient_getButtonLayout_231(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_layoutId_232=Cell::new(U);
store(&v_layoutId_232,'v_opt_233: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_233 U;}optional},S("buttonLayout"))?});
return Ok({if c.truth(v_layoutId_232.get()){c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_BUTTON_LAYOUTS")?,v_layoutId_232.get())?}else{Null}});
}
Ok(U)
}
// RazerHidClient_readButtonAction @ 627
fn v_RazerHidClient_readButtonAction_234(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buttonId_235=Cell::new(U);
let v_options_236=Cell::new(U);
store(&v_buttonId_235,arg(args,0));
let v_v_237=arg(args,1);store(&v_options_236,if v_v_237.undef(){c.obj(&[])}else{v_v_237});
{
let v_profile_238=Cell::new(U);
let v_reply_239=Cell::new(U);
let v_action_240=Cell::new(U);
store(&v_profile_238,{let left=c.get(v_options_236.get(),S("profile"))?;if left.nil(){c.wait(c.method(this,S("resolveProfileStorageByte"),&[])?)?}else{left}});
store(&v_reply_239,c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerBuildButtonReadCommand")?,U,&[v_buttonId_235.get(),{let v_obj_241=c.obj(&[]);c.copy(v_obj_241,v_options_236.get())?;
c.set(v_obj_241,S("profile"),v_profile_238.get())?;v_obj_241}])?])?)?);
store(&v_action_240,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerDecodeAction")?,U,&[v_reply_239.get()])?);
return Ok(c.obj(&[(S("action"),v_action_240.get()),
(S("label"),c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerFormatAction")?,U,&[v_action_240.get()])?)]));
}
Ok(U)
}
// callback @ 645
fn v_callback_251(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// RazerHidClient_readLayoutButtonActions @ 638
fn v_RazerHidClient_readLayoutButtonActions_242(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_options_243=Cell::new(U);
let v_v_244=arg(args,0);store(&v_options_243,if v_v_244.undef(){c.obj(&[])}else{v_v_244});
{
let v_layout_245=Cell::new(U);
let v_profile_246=Cell::new(U);
let v_results_247=Cell::new(U);
store(&v_layout_245,c.method(this,S("getButtonLayout"),&[])?);
if c.truth(B(!c.truth(v_layout_245.get()))){return Ok(Null);}
store(&v_profile_246,{let left=c.get(v_options_243.get(),S("profile"))?;if left.nil(){c.wait(c.method(this,S("resolveProfileStorageByte"),&[])?)?}else{left}});
store(&v_results_247,c.list(&[]));
{'v_loop_248: for elem in c.items(v_layout_245.get())?{c.step()?;let v_control_249=Cell::new(U);store(&v_control_249,elem);'v_loop_248_next: {{
let v_read_250=Cell::new(U);
store(&v_read_250,c.wait(c.method(c.method(this,S("readButtonAction"),&[c.get(v_control_249.get(),S("id"))?,{let v_obj_252=c.obj(&[]);c.copy(v_obj_252,v_options_243.get())?;
c.set(v_obj_252,S("profile"),v_profile_246.get())?;v_obj_252}])?,S("catch"),&[c.func(v_callback_251,false,Some(this),&[])])?)?);
if c.truth(v_read_250.get()){let _=c.method(v_results_247.get(),S("push"),&[{let v_obj_253=c.obj(&[]);c.set(v_obj_253,S("control"),v_control_249.get())?;
c.copy(v_obj_253,v_read_250.get())?;v_obj_253}])?;}
}}}}
return Ok({if c.truth(B(c.cmp(c.get(v_results_247.get(),S("length"))?,D(0.0))>0.0)){v_results_247.get()}else{Null}});
}
Ok(U)
}
// RazerHidClient_setButtonAction @ 657
fn v_RazerHidClient_setButtonAction_254(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buttonId_255=Cell::new(U);
let v_action_256=Cell::new(U);
let v_options_257=Cell::new(U);
store(&v_buttonId_255,arg(args,0));
store(&v_action_256,arg(args,1));
let v_v_258=arg(args,2);store(&v_options_257,if v_v_258.undef(){c.obj(&[])}else{v_v_258});
{
let v_profile_259=Cell::new(U);
let v_command_260=Cell::new(U);
let v_readCommand_261=Cell::new(U);
let v_reply_262=Cell::new(U);
let v_decoded_263=Cell::new(U);
store(&v_profile_259,{let left=c.get(v_options_257.get(),S("profile"))?;if left.nil(){c.wait(c.method(this,S("resolveProfileStorageByte"),&[])?)?}else{left}});
store(&v_command_260,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerBuildButtonWriteCommand")?,U,&[v_buttonId_255.get(),v_action_256.get(),{let v_obj_264=c.obj(&[]);c.copy(v_obj_264,v_options_257.get())?;
c.set(v_obj_264,S("profile"),v_profile_259.get())?;v_obj_264}])?);
let _=c.wait(c.method(this,S("request"),&[v_command_260.get()])?)?;
store(&v_readCommand_261,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerBuildButtonReadCommand")?,U,&[v_buttonId_255.get(),c.obj(&[(S("profile"),v_profile_259.get()),
(S("layer"),{let left=c.get(v_options_257.get(),S("layer"))?;if left.nil(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?}else{left}})])])?);
store(&v_reply_262,c.wait(c.method(this,S("request"),&[v_readCommand_261.get()])?)?);
store(&v_decoded_263,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerDecodeAction")?,U,&[v_reply_262.get()])?);
if c.truth(B(!c.truth(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerButtonActionMatches")?,U,&[v_command_260.get(),v_reply_262.get()])?))){{
let v_name_265=Cell::new(U);
store(&v_name_265,{let left=c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_PHYSICAL_BUTTON_LABELS")?,v_buttonId_255.get())?;if left.nil(){c.concat(&[S("Button 0x"),c.method(v_buttonId_255.get(),S("toString"),&[D(16.0)])?,S("")])}else{left}});
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerFormatAction")?,U,&[v_decoded_263.get()])?,S(" for "),v_name_265.get(),S(" instead of "),c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerFormatAction")?,U,&[v_action_256.get()])?,S(".")])])?);
}}
return Ok(c.obj(&[(S("action"),v_decoded_263.get()),
(S("label"),c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerFormatAction")?,U,&[v_decoded_263.get()])?)]));
}
Ok(U)
}
// callback @ 678
fn v_callback_269(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 679
fn v_callback_270(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// RazerHidClient_readOnboardProfiles @ 677
fn v_RazerHidClient_readOnboardProfiles_266(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_countReply_267=Cell::new(U);
let v_listReply_268=Cell::new(U);
store(&v_countReply_267,c.wait(c.method(c.method(this,S("request"),&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_PROFILE_READ")?,S("availableCount"))?])?,S("catch"),&[c.func(v_callback_269,false,Some(this),&[])])?)?);
store(&v_listReply_268,c.wait(c.method(c.method(this,S("request"),&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_PROFILE_READ")?,S("list"))?])?,S("catch"),&[c.func(v_callback_270,false,Some(this),&[])])?)?);
if c.truth(B(!c.truth(v_listReply_268.get()))){return Ok(Null);}
return Ok(c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"decodeRazerProfileList")?,U,&[v_listReply_268.get(),'v_opt_271: {c.get({let optional=v_countReply_267.get();if optional.nil(){break 'v_opt_271 U;}optional},D(0.0))?}])?);
}
Ok(U)
}
// callback @ 695
fn v_callback_284(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 696
fn v_callback_285(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 697
fn v_callback_286(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 698
fn v_callback_287(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 699
fn v_callback_288(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// RazerHidClient_readScrollWheelConfig @ 688
fn v_RazerHidClient_readScrollWheelConfig_272(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_storageOverride_273=Cell::new(U);
store(&v_storageOverride_273,arg(args,0));
{
let v_storage_274=Cell::new(U);
let v_v2_275=Cell::new(U);
let v_modeCmd_276=Cell::new(U);
let v_modeReply_277=Cell::new(U);
let v_accelReply_278=Cell::new(U);
let v_smartReply_279=Cell::new(U);
let v_accelLevelReply_280=Cell::new(U);
let v_smartLevelReply_281=Cell::new(U);
if c.truth(B(!c.eq('v_opt_282: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_282 U;}optional},S("scrollWheelControl"))?},B(true)))){return Ok(Null);}
store(&v_storage_274,{let left=v_storageOverride_273.get();if left.nil(){c.wait(c.method(this,S("resolveProfileStorageByte"),&[])?)?}else{left}});
store(&v_v2_275,B(c.eq('v_opt_283: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_283 U;}optional},S("scrollModeV2"))?},B(true))));
store(&v_modeCmd_276,{if c.truth(v_v2_275.get()){c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerReadScrollModeV2Command")?,U,&[])?}else{c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerReadScrollModeCommand")?,U,&[])?}});
let v_v_289=c.wait(c.method(c.global("Promise"),S("all"),&[c.list(&[c.method(c.method(this,S("request"),&[v_modeCmd_276.get()])?,S("catch"),&[c.func(v_callback_284,false,Some(this),&[])])?,c.method(c.method(this,S("request"),&[c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerReadScrollAccelerationCommand")?,U,&[v_storage_274.get()])?])?,S("catch"),&[c.func(v_callback_285,false,Some(this),&[])])?,c.method(c.method(this,S("request"),&[c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerReadScrollSmartReelCommand")?,U,&[v_storage_274.get()])?])?,S("catch"),&[c.func(v_callback_286,false,Some(this),&[])])?,{if c.truth(v_v2_275.get()){c.method(c.method(this,S("request"),&[c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerReadScrollAccelerationLevelCommand")?,U,&[v_storage_274.get()])?])?,S("catch"),&[c.func(v_callback_287,false,Some(this),&[])])?}else{c.method(c.global("Promise"),S("resolve"),&[Null])?}},{if c.truth(v_v2_275.get()){c.method(c.method(this,S("request"),&[c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerReadScrollSmartReelLevelCommand")?,U,&[v_storage_274.get()])?])?,S("catch"),&[c.func(v_callback_288,false,Some(this),&[])])?}else{c.method(c.global("Promise"),S("resolve"),&[Null])?}}])])?)?;store(&v_modeReply_277,c.get(v_v_289,D(0.0))?);store(&v_accelReply_278,c.get(v_v_289,D(1.0))?);store(&v_smartReply_279,c.get(v_v_289,D(2.0))?);store(&v_accelLevelReply_280,c.get(v_v_289,D(3.0))?);store(&v_smartLevelReply_281,c.get(v_v_289,D(4.0))?);
return Ok({let v_obj_290=c.obj(&[]);c.set(v_obj_290,S("mode"),{if c.truth(v_modeReply_277.get()){c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"decodeRazerScrollMode")?,U,&[v_modeReply_277.get()])?}else{Null}})?;
c.set(v_obj_290,S("acceleration"),{if c.truth(v_accelReply_278.get()){c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"decodeRazerScrollAcceleration")?,U,&[v_accelReply_278.get()])?}else{Null}})?;
c.set(v_obj_290,S("smartReel"),{if c.truth(v_smartReply_279.get()){c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"decodeRazerScrollSmartReel")?,U,&[v_smartReply_279.get()])?}else{Null}})?;
c.copy(v_obj_290,{if c.truth(v_v2_275.get()){c.obj(&[(S("accelerationLevel"),{if c.truth(v_accelLevelReply_280.get()){c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"decodeRazerScrollLevel")?,U,&[v_accelLevelReply_280.get()])?}else{Null}}),
(S("smartReelLevel"),{if c.truth(v_smartLevelReply_281.get()){c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"decodeRazerScrollLevel")?,U,&[v_smartLevelReply_281.get()])?}else{Null}})])}else{c.obj(&[])}})?;v_obj_290});
}
Ok(U)
}
// RazerHidClient_setScrollMode @ 713
fn v_RazerHidClient_setScrollMode_291(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_292=Cell::new(U);
store(&v_mode_292,arg(args,0));
{
let v_v2_293=Cell::new(U);
let v_confirmed_294=Cell::new(U);
if c.truth(B(!c.eq('v_opt_295: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_295 U;}optional},S("scrollWheelControl"))?},B(true)))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not support HyperScroll wheel mode control.")])?);
}}
store(&v_v2_293,B(c.eq('v_opt_296: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_296 U;}optional},S("scrollModeV2"))?},B(true))));
let _=c.wait(c.method(this,S("request"),&[{if c.truth(v_v2_293.get()){c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerSetScrollModeV2Command")?,U,&[v_mode_292.get()])?}else{c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerSetScrollModeCommand")?,U,&[v_mode_292.get()])?}}])?)?;
if c.truth(v_v2_293.get()){let _=c.wait(c.method(this,S("delay"),&[D(100.0)])?)?;}
store(&v_confirmed_294,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"decodeRazerScrollMode")?,U,&[c.wait(c.method(this,S("request"),&[{if c.truth(v_v2_293.get()){c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerReadScrollModeV2Command")?,U,&[])?}else{c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerReadScrollModeCommand")?,U,&[])?}}])?)?])?);
if c.truth(B(!c.eq(v_confirmed_294.get(),v_mode_292.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept scroll mode "),{let left=v_confirmed_294.get();if left.nil(){S("unknown")}else{left}},S(" instead of "),v_mode_292.get(),S(".")])])?);
}}
return Ok(v_confirmed_294.get());
}
Ok(U)
}
// RazerHidClient_setScrollAcceleration @ 729
fn v_RazerHidClient_setScrollAcceleration_297(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_298=Cell::new(U);
store(&v_enabled_298,arg(args,0));
{
let v_storage_299=Cell::new(U);
let v_confirmed_300=Cell::new(U);
if c.truth(B(!c.eq('v_opt_301: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_301 U;}optional},S("scrollWheelControl"))?},B(true)))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not support scroll acceleration control.")])?);
}}
store(&v_storage_299,c.wait(c.method(this,S("resolveProfileStorageByte"),&[])?)?);
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerSetScrollAccelerationCommand")?,U,&[v_enabled_298.get(),v_storage_299.get()])?])?)?;
store(&v_confirmed_300,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"decodeRazerScrollAcceleration")?,U,&[c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerReadScrollAccelerationCommand")?,U,&[v_storage_299.get()])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_300.get(),v_enabled_298.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept scroll acceleration "),{if c.truth(v_confirmed_300.get()){S("on")}else{S("off")}},S(".")])])?);
}}
return Ok(v_confirmed_300.get());
}
Ok(U)
}
// RazerHidClient_setScrollSmartReel @ 741
fn v_RazerHidClient_setScrollSmartReel_302(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_303=Cell::new(U);
store(&v_enabled_303,arg(args,0));
{
let v_storage_304=Cell::new(U);
let v_confirmed_305=Cell::new(U);
if c.truth(B(!c.eq('v_opt_306: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_306 U;}optional},S("scrollWheelControl"))?},B(true)))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not support Smart-Reel control.")])?);
}}
store(&v_storage_304,c.wait(c.method(this,S("resolveProfileStorageByte"),&[])?)?);
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerSetScrollSmartReelCommand")?,U,&[v_enabled_303.get(),v_storage_304.get()])?])?)?;
store(&v_confirmed_305,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"decodeRazerScrollSmartReel")?,U,&[c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerReadScrollSmartReelCommand")?,U,&[v_storage_304.get()])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_305.get(),v_enabled_303.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept Smart-Reel "),{if c.truth(v_confirmed_305.get()){S("on")}else{S("off")}},S(".")])])?);
}}
return Ok(v_confirmed_305.get());
}
Ok(U)
}
// RazerHidClient_setScrollAccelerationLevel @ 753
fn v_RazerHidClient_setScrollAccelerationLevel_307(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_308=Cell::new(U);
store(&v_level_308,arg(args,0));
{
let v_storage_309=Cell::new(U);
let v_confirmed_310=Cell::new(U);
if c.truth(B(!c.eq('v_opt_311: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_311 U;}optional},S("scrollModeV2"))?},B(true)))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not support scroll acceleration level control.")])?);
}}
store(&v_storage_309,c.wait(c.method(this,S("resolveProfileStorageByte"),&[])?)?);
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerSetScrollAccelerationLevelCommand")?,U,&[v_level_308.get(),v_storage_309.get()])?])?)?;
store(&v_confirmed_310,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"decodeRazerScrollLevel")?,U,&[c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerReadScrollAccelerationLevelCommand")?,U,&[v_storage_309.get()])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_310.get(),v_level_308.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept scroll acceleration level "),{let left=v_confirmed_310.get();if left.nil(){S("unknown")}else{left}},S(" instead of "),v_level_308.get(),S(".")])])?);
}}
return Ok(v_confirmed_310.get());
}
Ok(U)
}
// RazerHidClient_setScrollSmartReelLevel @ 765
fn v_RazerHidClient_setScrollSmartReelLevel_312(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_313=Cell::new(U);
store(&v_level_313,arg(args,0));
{
let v_storage_314=Cell::new(U);
let v_confirmed_315=Cell::new(U);
if c.truth(B(!c.eq('v_opt_316: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_316 U;}optional},S("scrollModeV2"))?},B(true)))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not support Smart-Reel sensitivity control.")])?);
}}
store(&v_storage_314,c.wait(c.method(this,S("resolveProfileStorageByte"),&[])?)?);
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerSetScrollSmartReelLevelCommand")?,U,&[v_level_313.get(),v_storage_314.get()])?])?)?;
store(&v_confirmed_315,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"decodeRazerScrollLevel")?,U,&[c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerReadScrollSmartReelLevelCommand")?,U,&[v_storage_314.get()])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_315.get(),v_level_313.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept Smart-Reel sensitivity "),{let left=v_confirmed_315.get();if left.nil(){S("unknown")}else{left}},S(" instead of "),v_level_313.get(),S(".")])])?);
}}
return Ok(v_confirmed_315.get());
}
Ok(U)
}
// RazerHidClient_setAngleTuning @ 777
fn v_RazerHidClient_setAngleTuning_317(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_318=Cell::new(U);
store(&v_degrees_318,arg(args,0));
{
let v_storage_319=Cell::new(U);
let v_confirmed_320=Cell::new(U);
if c.truth(B(!c.eq('v_opt_321: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_321 U;}optional},S("angleTuning"))?},B(true)))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not support sensor rotation.")])?);
}}
store(&v_storage_319,c.wait(c.method(this,S("resolveProfileStorageByte"),&[])?)?);
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetAngleTuningCommand")?,U,&[v_degrees_318.get(),v_storage_319.get()])?])?)?;
store(&v_confirmed_320,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeAngleTuning")?,U,&[c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadAngleTuningCommand")?,U,&[v_storage_319.get()])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_320.get(),v_degrees_318.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept sensor rotation "),v_confirmed_320.get(),S("° instead of "),v_degrees_318.get(),S("°.")])])?);
}}
return Ok(v_confirmed_320.get());
}
Ok(U)
}
// RazerHidClient_setDynamicSensitivityEnabled @ 789
fn v_RazerHidClient_setDynamicSensitivityEnabled_322(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_323=Cell::new(U);
store(&v_enabled_323,arg(args,0));
{
let v_storage_324=Cell::new(U);
let v_confirmed_325=Cell::new(U);
if c.truth(B(!c.eq('v_opt_326: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_326 U;}optional},S("dynamicSensitivity"))?},B(true)))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not support Dynamic Sensitivity.")])?);
}}
store(&v_storage_324,c.wait(c.method(this,S("resolveProfileStorageByte"),&[])?)?);
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetDynamicSensitivityStateCommand")?,U,&[v_enabled_323.get(),v_storage_324.get()])?])?)?;
store(&v_confirmed_325,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeDynamicSensitivityState")?,U,&[c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadDynamicSensitivityStateCommand")?,U,&[v_storage_324.get()])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_325.get(),v_enabled_323.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept Dynamic Sensitivity "),{if c.truth(v_confirmed_325.get()){S("on")}else{S("off")}},S(".")])])?);
}}
return Ok(v_confirmed_325.get());
}
Ok(U)
}
// RazerHidClient_setDynamicSensitivityMode @ 801
fn v_RazerHidClient_setDynamicSensitivityMode_327(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_328=Cell::new(U);
store(&v_mode_328,arg(args,0));
{
let v_storage_329=Cell::new(U);
let v_confirmed_330=Cell::new(U);
if c.truth(B(!c.eq('v_opt_331: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_331 U;}optional},S("dynamicSensitivity"))?},B(true)))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not support Dynamic Sensitivity.")])?);
}}
store(&v_storage_329,c.wait(c.method(this,S("resolveProfileStorageByte"),&[])?)?);
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetDynamicSensitivityModeCommand")?,U,&[v_mode_328.get(),v_storage_329.get()])?])?)?;
store(&v_confirmed_330,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeDynamicSensitivityMode")?,U,&[c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadDynamicSensitivityModeCommand")?,U,&[v_storage_329.get()])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_330.get(),v_mode_328.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept Dynamic Sensitivity mode \""),{let left=v_confirmed_330.get();if left.nil(){S("unknown")}else{left}},S("\" instead of \""),v_mode_328.get(),S("\".")])])?);
}}
return Ok(v_confirmed_330.get());
}
Ok(U)
}
// callback @ 821
fn v_callback_337(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_point_338=Cell::new(U);
store(&v_point_338,arg(args,0));
Ok({let v_obj_339=c.obj(&[]);c.copy(v_obj_339,v_point_338.get())?;v_obj_339})
}
// callback @ 843
fn v_callback_348(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_point_349=Cell::new(U);
store(&v_point_349,arg(args,0));
Ok({let v_obj_350=c.obj(&[]);c.copy(v_obj_350,v_point_349.get())?;v_obj_350})
}
// callback @ 847
fn v_callback_351(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_point_352=Cell::new(U);
store(&v_point_352,arg(args,0));
Ok({let v_obj_353=c.obj(&[]);c.copy(v_obj_353,v_point_352.get())?;v_obj_353})
}
// callback @ 848
fn v_callback_354(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_point_355=Cell::new(U);
store(&v_point_355,arg(args,0));
Ok({let v_obj_356=c.obj(&[]);c.copy(v_obj_356,v_point_355.get())?;v_obj_356})
}
// callback @ 849
fn v_callback_357(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_point_358=Cell::new(U);
store(&v_point_358,arg(args,0));
Ok({let v_obj_359=c.obj(&[]);c.copy(v_obj_359,v_point_358.get())?;v_obj_359})
}
// RazerHidClient_getDynamicSensitivityCurves @ 813
fn v_RazerHidClient_getDynamicSensitivityCurves_332(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_storage_333=Cell::new(U);
let v_cached_334=Cell::new(U);
let v_customPoints_335=Cell::new(U);
if c.truth(B(!c.eq('v_opt_336: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_336 U;}optional},S("dynamicSensitivity"))?},B(true)))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not support Dynamic Sensitivity.")])?);
}}
store(&v_storage_333,c.wait(c.method(this,S("resolveProfileStorageByte"),&[])?)?);
store(&v_cached_334,c.method(c.get(this,S("customDynamicCurvePoints"))?,S("get"),&[v_storage_333.get()])?);
store(&v_customPoints_335,U);
if c.truth(v_cached_334.get()){{

let _={store(&v_customPoints_335,c.method(v_cached_334.get(),S("map"),&[c.func(v_callback_337,false,Some(this),&[])])?)};
}}else{{
let v_modeReply_340=Cell::new(U);
let v_activeMode_341=Cell::new(U);
store(&v_modeReply_340,c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadDynamicSensitivityModeCommand")?,U,&[v_storage_333.get()])?])?)?);
store(&v_activeMode_341,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeDynamicSensitivityMode")?,U,&[v_modeReply_340.get()])?);
if c.truth(B(c.eq(v_activeMode_341.get(),S("custom")))){{
let v_samples_342=Cell::new(U);
let v_anchorOffsets_343=Cell::new(U);
store(&v_samples_342,c.method(c.new_(c.global("Array"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_POINTS")?])?,S("fill"),&[c.get(c.global("Number"),S("NaN"))?])?);
store(&v_anchorOffsets_343,c.list(&[D(0.0),D(19.0),D(39.0),D(69.0),D(99.0)]));
{'v_loop_344: for elem in c.items(v_anchorOffsets_343.get())?{c.step()?;let v_offset_345=Cell::new(U);store(&v_offset_345,elem);'v_loop_344_next: {{
let v_reply_346=Cell::new(U);
let v_values_347=Cell::new(U);
store(&v_reply_346,c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadDynamicSensitivityCurveChunkCommand")?,U,&[v_offset_345.get(),D(1.0),v_storage_333.get(),S("custom")])?])?)?);
store(&v_values_347,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeDynamicSensitivityCurveChunk")?,U,&[v_reply_346.get()])?);
if c.truth(B(c.eq(c.get(v_values_347.get(),S("length"))?,D(0.0)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not report custom curve sample "),c.add(v_offset_345.get(),D(1.0)),S(".")])])?);
}}
let _={let obj=v_samples_342.get();let key=v_offset_345.get();c.set(obj,key,c.get(v_values_347.get(),D(0.0))?)?};
}}}}
let _={store(&v_customPoints_335,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerApproximateControlPointsFromCurve")?,U,&[v_samples_342.get()])?)};
}}else{{

let _={store(&v_customPoints_335,c.method(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_TEMPLATES")?,S("custom"))?,S("map"),&[c.func(v_callback_348,false,Some(this),&[])])?)};
}}
}}
return Ok(c.obj(&[(S("classic"),c.method(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_TEMPLATES")?,S("classic"))?,S("map"),&[c.func(v_callback_351,false,Some(this),&[])])?),
(S("natural"),c.method(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_TEMPLATES")?,S("natural"))?,S("map"),&[c.func(v_callback_354,false,Some(this),&[])])?),
(S("jump"),c.method(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_TEMPLATES")?,S("jump"))?,S("map"),&[c.func(v_callback_357,false,Some(this),&[])])?),
(S("custom"),v_customPoints_335.get())]));
}
Ok(U)
}
// callback @ 877
fn v_callback_372(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_point_373=Cell::new(U);
store(&v_point_373,arg(args,0));
Ok({let v_obj_374=c.obj(&[]);c.copy(v_obj_374,v_point_373.get())?;v_obj_374})
}
// callback @ 879
fn v_callback_375(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_point_376=Cell::new(U);
store(&v_point_376,arg(args,0));
Ok({let v_obj_377=c.obj(&[]);c.copy(v_obj_377,v_point_376.get())?;v_obj_377})
}
// RazerHidClient_setCustomCurve @ 853
fn v_RazerHidClient_setCustomCurve_360(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_points_361=Cell::new(U);
store(&v_points_361,arg(args,0));
{
let v_samples_362=Cell::new(U);
let v_storage_363=Cell::new(U);
let v_modeReply_364=Cell::new(U);
let v_verifyReply_365=Cell::new(U);
let v_confirmedChunk_366=Cell::new(U);
let v_saved_367=Cell::new(U);
if c.truth(B(!c.eq('v_opt_368: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_368 U;}optional},S("dynamicSensitivity"))?},B(true)))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not support Dynamic Sensitivity.")])?);
}}
let _=c.call(c.load("m_razer_codec",super::m_razer_codec::init,"validateRazerDynamicSensitivityPoints")?,U,&[v_points_361.get()])?;
store(&v_samples_362,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSampleDynamicSensitivityCurve")?,U,&[v_points_361.get()])?);
store(&v_storage_363,c.wait(c.method(this,S("resolveProfileStorageByte"),&[])?)?);
let _=c.method(c.get(this,S("customDynamicCurvePoints"))?,S("delete"),&[v_storage_363.get()])?;
store(&v_modeReply_364,c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadDynamicSensitivityModeCommand")?,U,&[v_storage_363.get()])?])?)?);
if c.truth(B(!c.eq(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeDynamicSensitivityMode")?,U,&[v_modeReply_364.get()])?,S("custom")))){{

let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetDynamicSensitivityModeCommand")?,U,&[S("custom"),v_storage_363.get()])?])?)?;
}}
{let v_offset_370=Cell::new(U);store(&v_offset_370,D(0.0));'v_loop_369: while c.truth(B(c.cmp(v_offset_370.get(),c.get(v_samples_362.get(),S("length"))?)<0.0)){c.step()?;'v_loop_369_next: {{
let v_chunk_371=Cell::new(U);
store(&v_chunk_371,c.method(v_samples_362.get(),S("slice"),&[v_offset_370.get(),c.add(v_offset_370.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_CHUNK")?)])?);
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetDynamicSensitivityCurveChunkCommand")?,U,&[v_offset_370.get(),v_chunk_371.get(),v_storage_363.get(),S("custom")])?])?)?;
}}let _={let old=v_offset_370.get();let new=c.add(old,c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_CHUNK")?);store(&v_offset_370,new);new};}}
store(&v_verifyReply_365,c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadDynamicSensitivityCurveChunkCommand")?,U,&[D(0.0),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_CHUNK")?,v_storage_363.get(),S("custom")])?])?)?);
store(&v_confirmedChunk_366,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeDynamicSensitivityCurveChunk")?,U,&[v_verifyReply_365.get()])?);
if c.truth({let left=B(c.eq(c.get(v_confirmedChunk_366.get(),S("length"))?,D(0.0)));if !c.truth(left){B(c.cmp(c.method(c.global("Math"),S("abs"),&[D(c.num(c.get(v_confirmedChunk_366.get(),D(0.0))?)-c.num(c.get(v_samples_362.get(),D(0.0))?))])?,D(0.01))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not retain the custom Dynamic Sensitivity curve.")])?);
}}
store(&v_saved_367,c.method(v_points_361.get(),S("map"),&[c.func(v_callback_372,false,Some(this),&[])])?);
let _=c.method(c.get(this,S("customDynamicCurvePoints"))?,S("set"),&[v_storage_363.get(),v_saved_367.get()])?;
return Ok(c.method(v_saved_367.get(),S("map"),&[c.func(v_callback_375,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 894
fn v_callback_381(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_379=caps[0];


Ok(c.method(this,S("writeLighting"),&[c.val(v_lighting_379)])?)
}
// callback @ 895
fn v_callback_382(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// RazerHidClient_setLighting @ 892
fn v_RazerHidClient_setLighting_378(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_379=c.slot(U);
c.assign(v_lighting_379,arg(args,0));
{
let v_run_380=Cell::new(U);
store(&v_run_380,c.method(c.get(this,S("lightingQueue"))?,S("then"),&[c.func(v_callback_381,false,Some(this),&[v_lighting_379])])?);
let _={let obj=this;let key=S("lightingQueue");c.set(obj,key,c.method(v_run_380.get(),S("catch"),&[c.func(v_callback_382,false,Some(this),&[])])?)?};
return Ok(v_run_380.get());
}
Ok(U)
}
// callback @ 912
fn v_callback_390(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_384=caps[0];
let v_candidate_391=Cell::new(U);
store(&v_candidate_391,arg(args,0));
Ok(B(c.eq(v_candidate_391.get(),c.get(c.val(v_lighting_384),S("speed"))?)))
}
// RazerHidClient_writeLighting @ 898
fn v_RazerHidClient_writeLighting_383(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_384=c.slot(U);
c.assign(v_lighting_384,arg(args,0));
{
let v_effect_385=Cell::new(U);
let v_speed_386=Cell::new(U);
let v_previous_387=Cell::new(U);
if c.truth(B(!c.eq(c.get(c.val(v_lighting_384),S("hardwareZoneId"))?,U))){return Ok(c.method(this,S("setPerLedLighting"),&[c.val(v_lighting_384)])?);}
if c.truth(B(c.eq('v_opt_388: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_388 U;}optional},S("extendedMatrixLighting"))?},B(true)))){return Ok(c.method(this,S("setExtendedLighting"),&[c.val(v_lighting_384)])?);}
if c.truth(B(!c.eq('v_opt_389: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_389 U;}optional},S("standardMatrixLighting"))?},B(true)))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not support changing the lighting yet.")])?);
}}
if c.truth(B(!c.eq(c.get(c.val(v_lighting_384),S("zone"))?,c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"STANDARD_LIGHTING_ZONE")?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no \""),c.get(c.val(v_lighting_384),S("zone"))?,S("\" lighting zone.")])])?);
}}
store(&v_effect_385,{if c.truth(c.get(c.val(v_lighting_384),S("mode"))?){c.get(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"STANDARD_LIGHTING_EFFECTS")?,c.get(c.val(v_lighting_384),S("mode"))?)?}else{U}});
if c.truth(B(!c.truth(v_effect_385.get()))){return Err(c.new_(c.global("Error"),&[S("Pick an effect first.")])?);}
store(&v_speed_386,c.method(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"STANDARD_REACTIVE_SPEEDS")?,S("find"),&[c.func(v_callback_390,false,Some(this),&[v_lighting_384])])?);
if c.truth({let left=B(!c.eq(c.get(c.val(v_lighting_384),S("speed"))?,Null));if c.truth(left){B(c.eq(v_speed_386.get(),U))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown reactive speed "),c.get(c.val(v_lighting_384),S("speed"))?,S(".")])])?);
}}
store(&v_previous_387,c.method(this,S("lightingFromCache"),&[])?);
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetStandardEffectCommand")?,U,&[v_effect_385.get(),c.obj(&[(S("color"),{let left=c.get(c.val(v_lighting_384),S("color"))?;if left.nil(){U}else{left}}),
(S("color2"),{let left=c.get(c.val(v_lighting_384),S("color2"))?;if left.nil(){U}else{left}}),
(S("speed"),v_speed_386.get())])])?])?)?;
let _={let obj=this;let key=S("lighting");c.set(obj,key,{let v_obj_392=c.obj(&[]);c.copy(v_obj_392,c.val(v_lighting_384))?;
c.set(v_obj_392,S("brightness"),c.get(v_previous_387.get(),S("brightness"))?)?;v_obj_392})?};
{'v_loop_393: for elem in c.items(c.method(this,S("perLedLightingFromCache"),&[])?)?{c.step()?;let v_cell_394=Cell::new(U);store(&v_cell_394,elem);'v_loop_393_next: {let _={let obj=v_cell_394.get();let key=S("mode");c.set(obj,key,Null)?};}}}
if c.truth({let left=B(!c.loose(c.get(c.val(v_lighting_384),S("brightness"))?,Null));if c.truth(left){B(!c.eq(c.get(c.val(v_lighting_384),S("brightness"))?,c.get(v_previous_387.get(),S("brightness"))?))}else{left}}){{
let v_confirmed_395=Cell::new(U);
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetBacklightBrightnessCommand")?,U,&[c.get(c.val(v_lighting_384),S("brightness"))?])?])?)?;
store(&v_confirmed_395,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeBacklightBrightness")?,U,&[c.wait(c.method(this,S("request"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_BACKLIGHT_BRIGHTNESS_READ")?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_395.get(),c.get(c.val(v_lighting_384),S("brightness"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_395.get(),S("% brightness instead of "),c.get(c.val(v_lighting_384),S("brightness"))?,S("%.")])])?);
}}
let _={let obj=this;let key=S("lighting");c.set(obj,key,{let v_obj_396=c.obj(&[]);c.copy(v_obj_396,c.get(this,S("lighting"))?)?;
c.set(v_obj_396,S("brightness"),v_confirmed_395.get())?;v_obj_396})?};
}}
return Ok(c.get(this,S("lighting"))?);
}
Ok(U)
}
// callback @ 956
fn v_callback_404(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cell_405=Cell::new(U);
store(&v_cell_405,arg(args,0));
Ok({if c.truth(B(c.eq(c.get(v_cell_405.get(),S("mode"))?,S("Static")))){{let left=c.get(v_cell_405.get(),S("color"))?;if left.nil(){S("#000000")}else{left}}}else{S("#000000")}})
}
// RazerHidClient_setPerLedLighting @ 939
fn v_RazerHidClient_setPerLedLighting_397(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_398=Cell::new(U);
store(&v_lighting_398,arg(args,0));
{
let v_cells_399=Cell::new(U);
let v_index_400=Cell::new(U);
let v_previous_401=Cell::new(U);
let v_colors_402=Cell::new(U);
let v_extendedCustom_403=Cell::new(U);
store(&v_cells_399,c.method(this,S("perLedLightingFromCache"),&[])?);
store(&v_index_400,c.get(v_lighting_398.get(),S("hardwareZoneId"))?);
store(&v_previous_401,c.get(v_cells_399.get(),v_index_400.get())?);
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_index_400.get()])?));if !c.truth(left){B(c.cmp(v_index_400.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(!c.truth(v_previous_401.get()))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_previous_401.get(),S("zone"))?,c.get(v_lighting_398.get(),S("zone"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no \""),c.get(v_lighting_398.get(),S("zone"))?,S("\" individual LED zone.")])])?);
}}
if c.truth({let left=B(!c.eq(c.get(v_lighting_398.get(),S("mode"))?,S("Off")));if c.truth(left){B(!c.eq(c.get(v_lighting_398.get(),S("mode"))?,S("Static")))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Individual LEDs support only Off or Static.")])?);
}}
if c.truth({let left=B(c.eq(c.get(v_lighting_398.get(),S("mode"))?,S("Static")));if c.truth(left){B(c.eq(c.get(v_lighting_398.get(),S("color"))?,Null))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("An individual LED needs a colour.")])?);
}}
store(&v_colors_402,c.method(v_cells_399.get(),S("map"),&[c.func(v_callback_404,false,Some(this),&[])])?);
let _={let obj=v_colors_402.get();let key=v_index_400.get();c.set(obj,key,{if c.truth(B(c.eq(c.get(v_lighting_398.get(),S("mode"))?,S("Off")))){S("#000000")}else{c.get(v_lighting_398.get(),S("color"))?}})?};
store(&v_extendedCustom_403,B(c.cmp({let left='v_opt_406: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_406 U;}optional},S("extendedCustomFrameLedCount"))?};if left.nil(){D(0.0)}else{left}},D(0.0))>0.0));
if c.truth(v_extendedCustom_403.get()){{

let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetExtendedCustomFrameCommand")?,U,&[D(0.0),v_colors_402.get()])?,c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"EXTENDED_LIGHTING_TRANSACTION_ID")?])?)?;
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetExtendedCustomEffectCommand")?,U,&[])?,c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"EXTENDED_LIGHTING_TRANSACTION_ID")?])?)?;
}}else{{

let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetOneRowCustomFrameCommand")?,U,&[D(0.0),v_colors_402.get()])?])?)?;
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetStandardCustomEffectCommand")?,U,&[])?])?)?;
}}
{let v_i_408=Cell::new(U);store(&v_i_408,D(0.0));'v_loop_407: while c.truth(B(c.cmp(v_i_408.get(),c.get(v_cells_399.get(),S("length"))?)<0.0)){c.step()?;'v_loop_407_next: {{

let _={let obj=v_cells_399.get();let key=v_i_408.get();c.set(obj,key,{if c.truth(B(c.eq(v_i_408.get(),v_index_400.get()))){{let v_obj_409=c.obj(&[]);c.copy(v_obj_409,v_previous_401.get())?;
c.set(v_obj_409,S("mode"),c.get(v_lighting_398.get(),S("mode"))?)?;
c.set(v_obj_409,S("color"),c.get(v_lighting_398.get(),S("color"))?)?;v_obj_409}}else{{let v_obj_410=c.obj(&[]);c.copy(v_obj_410,c.get(v_cells_399.get(),v_i_408.get())?)?;
c.set(v_obj_410,S("mode"),{let left=c.get(c.get(v_cells_399.get(),v_i_408.get())?,S("mode"))?;if left.nil(){S("Off")}else{left}})?;v_obj_410}}})?};
}}let _={let old=v_i_408.get();let new=c.add(old,D(1.0));store(&v_i_408,new);old};}}
if c.truth(v_extendedCustom_403.get()){{

{'v_loop_411: for elem in c.items(c.method(this,S("extendedLightingFromCache"),&[])?)?{c.step()?;let v_zone_412=Cell::new(U);store(&v_zone_412,elem);'v_loop_411_next: {let _={let obj=v_zone_412.get();let key=S("mode");c.set(obj,key,Null)?};}}}
}}else{{

let _={let obj=this;let key=S("lighting");c.set(obj,key,{let v_obj_413=c.obj(&[]);c.copy(v_obj_413,c.method(this,S("lightingFromCache"),&[])?)?;
c.set(v_obj_413,S("mode"),Null)?;v_obj_413})?};
}}
return Ok({let v_obj_414=c.obj(&[]);c.copy(v_obj_414,c.get(v_cells_399.get(),v_index_400.get())?)?;v_obj_414});
}
Ok(U)
}
// RazerHidClient_customFrameLedCount @ 982
fn v_RazerHidClient_customFrameLedCount_415(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left={let left='v_opt_416: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_416 U;}optional},S("extendedCustomFrameLedCount"))?};if left.nil(){'v_opt_417: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_417 U;}optional},S("oneRowCustomFrameLedCount"))?}}else{left}};if left.nil(){D(0.0)}else{left}});
}
Ok(U)
}
// callback @ 986
fn v_callback_419(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___420=Cell::new(U);
let v_index_421=Cell::new(U);
store(&v___420,arg(args,0));
store(&v_index_421,arg(args,1));
Ok(c.obj(&[(S("zone"),c.concat(&[S("LED "),v_index_421.get(),S("")])),
(S("group"),S("Custom frame")),
(S("hardwareZoneId"),v_index_421.get()),
(S("modes"),c.list(&[S("Off"),S("Static")])),
(S("mode"),Null),
(S("color"),S("#00ff00")),
(S("color2"),Null),
(S("colorModes"),c.list(&[S("Static")])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[])),
(S("speeds"),c.list(&[])),
(S("speed"),Null),
(S("writeOnly"),B(true))]))
}
// RazerHidClient_perLedLightingFromCache @ 985
fn v_RazerHidClient_perLedLightingFromCache_418(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("perLedLighting");let old=c.get(obj,key)?;let new={let left=old;if left.nil(){c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.method(this,S("customFrameLedCount"),&[])?)]),c.func(v_callback_419,false,Some(this),&[])])?}else{left}};c.set(obj,key,new)?;new};
return Ok(c.get(this,S("perLedLighting"))?);
}
Ok(U)
}
// callback @ 1008
fn v_callback_425(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// RazerHidClient_readLighting @ 1007
fn v_RazerHidClient_readLighting_422(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_423=Cell::new(U);
let v_brightness_424=Cell::new(U);
store(&v_reply_423,c.wait(c.method(c.method(this,S("request"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_BACKLIGHT_BRIGHTNESS_READ")?])?,S("catch"),&[c.func(v_callback_425,false,Some(this),&[])])?)?);
store(&v_brightness_424,{if c.truth(v_reply_423.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeBacklightBrightness")?,U,&[v_reply_423.get()])?}else{Null}});
let _={let obj=this;let key=S("lighting");c.set(obj,key,{let v_obj_426=c.obj(&[]);c.copy(v_obj_426,c.method(this,S("lightingFromCache"),&[])?)?;
c.set(v_obj_426,S("brightness"),v_brightness_424.get())?;
c.set(v_obj_426,S("brightnessLevels"),{if c.truth(B(c.eq(v_brightness_424.get(),Null))){c.list(&[])}else{c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"STANDARD_BRIGHTNESS_LEVELS")?}})?;v_obj_426})?};
return Ok(c.get(this,S("lighting"))?);
}
Ok(U)
}
// callback @ 1024
fn v_callback_436(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_428=caps[0];
let v_zone_437=Cell::new(U);
let v_v_438=arg(args,0);store(&v_zone_437,c.get(v_v_438,S("zone"))?);
Ok(B(c.eq(v_zone_437.get(),c.get(c.val(v_lighting_428),S("zone"))?)))
}
// RazerHidClient_setExtendedLighting @ 1022
fn v_RazerHidClient_setExtendedLighting_427(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_428=c.slot(U);
c.assign(v_lighting_428,arg(args,0));
{
let v_zoneDefs_429=Cell::new(U);
let v_index_430=Cell::new(U);
let v_led_431=Cell::new(U);
let v_effect_432=Cell::new(U);
let v_storage_433=Cell::new(U);
let v_zones_434=Cell::new(U);
let v_previous_435=Cell::new(U);
store(&v_zoneDefs_429,c.method(this,S("extendedLightingZoneDefs"),&[])?);
store(&v_index_430,c.method(v_zoneDefs_429.get(),S("findIndex"),&[c.func(v_callback_436,false,Some(this),&[v_lighting_428])])?);
if c.truth(B(c.cmp(v_index_430.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no \""),c.get(c.val(v_lighting_428),S("zone"))?,S("\" lighting zone.")])])?);}
let v_v_439=c.get(v_zoneDefs_429.get(),v_index_430.get())?;store(&v_led_431,c.get(v_v_439,S("led"))?);
store(&v_effect_432,{if c.truth(c.get(c.val(v_lighting_428),S("mode"))?){c.get(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"EXTENDED_LIGHTING_EFFECTS")?,c.get(c.val(v_lighting_428),S("mode"))?)?}else{U}});
if c.truth(B(!c.truth(v_effect_432.get()))){return Err(c.new_(c.global("Error"),&[S("Pick an effect first.")])?);}
store(&v_storage_433,c.wait(c.method(this,S("resolveProfileStorageByte"),&[])?)?);
let _=c.method(this,S("syncLightingStorage"),&[v_storage_433.get()])?;
store(&v_zones_434,c.method(this,S("extendedLightingFromCache"),&[])?);
store(&v_previous_435,c.get(v_zones_434.get(),v_index_430.get())?);
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetExtendedEffectCommand")?,U,&[v_effect_432.get(),c.obj(&[(S("color"),{let left=c.get(c.val(v_lighting_428),S("color"))?;if left.nil(){U}else{left}}),
(S("led"),v_led_431.get()),
(S("storage"),v_storage_433.get())])])?,c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"EXTENDED_LIGHTING_TRANSACTION_ID")?])?)?;
let _={let obj=v_zones_434.get();let key=v_index_430.get();c.set(obj,key,{let v_obj_440=c.obj(&[]);c.copy(v_obj_440,c.val(v_lighting_428))?;
c.set(v_obj_440,S("brightness"),c.get(v_previous_435.get(),S("brightness"))?)?;v_obj_440})?};
if c.truth('v_opt_441: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_441 U;}optional},S("extendedCustomFrameLedCount"))?}){{

{'v_loop_442: for elem in c.items(c.method(this,S("perLedLightingFromCache"),&[])?)?{c.step()?;let v_cell_443=Cell::new(U);store(&v_cell_443,elem);'v_loop_442_next: {let _={let obj=v_cell_443.get();let key=S("mode");c.set(obj,key,Null)?};}}}
}}
if c.truth({let left=B(!c.loose(c.get(c.val(v_lighting_428),S("brightness"))?,Null));if c.truth(left){B(!c.eq(c.get(c.val(v_lighting_428),S("brightness"))?,c.get(v_previous_435.get(),S("brightness"))?))}else{left}}){{
let v_confirmed_444=Cell::new(U);
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetExtendedBrightnessCommand")?,U,&[v_led_431.get(),c.get(c.val(v_lighting_428),S("brightness"))?,v_storage_433.get()])?,c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"EXTENDED_LIGHTING_TRANSACTION_ID")?])?)?;
store(&v_confirmed_444,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeBacklightBrightness")?,U,&[c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadExtendedBrightnessCommand")?,U,&[v_led_431.get(),v_storage_433.get()])?,c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"EXTENDED_LIGHTING_TRANSACTION_ID")?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_444.get(),c.get(c.val(v_lighting_428),S("brightness"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_444.get(),S("% brightness instead of "),c.get(c.val(v_lighting_428),S("brightness"))?,S("%.")])])?);
}}
let _={let obj=v_zones_434.get();let key=v_index_430.get();c.set(obj,key,{let v_obj_445=c.obj(&[]);c.copy(v_obj_445,c.get(v_zones_434.get(),v_index_430.get())?)?;
c.set(v_obj_445,S("brightness"),v_confirmed_444.get())?;v_obj_445})?};
}}
return Ok(c.get(v_zones_434.get(),v_index_430.get())?);
}
Ok(U)
}
// callback @ 1059
fn v_callback_461(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 1065
fn v_callback_466(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// RazerHidClient_readExtendedLighting @ 1053
fn v_RazerHidClient_readExtendedLighting_446(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_storageOverride_447=Cell::new(U);
store(&v_storageOverride_447,arg(args,0));
{
let v_storage_448=Cell::new(U);
let v_zoneDefs_449=Cell::new(U);
let v_zones_450=Cell::new(U);
store(&v_storage_448,{let left=v_storageOverride_447.get();if left.nil(){c.wait(c.method(this,S("resolveProfileStorageByte"),&[])?)?}else{left}});
let _=c.method(this,S("syncLightingStorage"),&[v_storage_448.get()])?;
store(&v_zoneDefs_449,c.method(this,S("extendedLightingZoneDefs"),&[])?);
store(&v_zones_450,c.method(this,S("extendedLightingFromCache"),&[])?);
{'v_loop_451: for elem in c.items(c.method(v_zoneDefs_449.get(),S("entries"),&[])?)?{c.step()?;let v_index_452=Cell::new(U);
let v_led_453=Cell::new(U);let v_v_454=elem;store(&v_index_452,c.get(v_v_454,D(0.0))?);let v_v_455=c.get(v_v_454,D(1.0))?;store(&v_led_453,c.get(v_v_455,S("led"))?);'v_loop_451_next: {{
let v_reply_456=Cell::new(U);
let v_brightness_457=Cell::new(U);
let v_mode_458=Cell::new(U);
let v_color_459=Cell::new(U);
let v_writeOnly_460=Cell::new(U);
store(&v_reply_456,c.wait(c.method(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadExtendedBrightnessCommand")?,U,&[v_led_453.get(),v_storage_448.get()])?,c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"EXTENDED_LIGHTING_TRANSACTION_ID")?])?,S("catch"),&[c.func(v_callback_461,false,Some(this),&[])])?)?);
store(&v_brightness_457,{if c.truth(v_reply_456.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeBacklightBrightness")?,U,&[v_reply_456.get()])?}else{Null}});
store(&v_mode_458,c.get(c.get(v_zones_450.get(),v_index_452.get())?,S("mode"))?);
store(&v_color_459,c.get(c.get(v_zones_450.get(),v_index_452.get())?,S("color"))?);
store(&v_writeOnly_460,c.get(c.get(v_zones_450.get(),v_index_452.get())?,S("writeOnly"))?);
if c.truth({let left=B(c.eq('v_opt_462: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_462 U;}optional},S("underglowLighting"))?},B(true)));if c.truth(left){B(c.eq(v_mode_458.get(),Null))}else{left}}){{
let v_effectReply_463=Cell::new(U);
let v_decoded_464=Cell::new(U);
let v_mappedMode_465=Cell::new(U);
store(&v_effectReply_463,c.wait(c.method(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadExtendedEffectCommand")?,U,&[v_led_453.get(),v_storage_448.get()])?,c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"EXTENDED_LIGHTING_TRANSACTION_ID")?])?,S("catch"),&[c.func(v_callback_466,false,Some(this),&[])])?)?);
store(&v_decoded_464,{if c.truth(v_effectReply_463.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeExtendedEffect")?,U,&[v_effectReply_463.get()])?}else{Null}});
store(&v_mappedMode_465,{if c.truth(v_decoded_464.get()){c.get(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"EXTENDED_EFFECT_TO_MODE")?,c.get(v_decoded_464.get(),S("effect"))?)?}else{U}});
if c.truth(v_mappedMode_465.get()){{

let _={store(&v_mode_458,v_mappedMode_465.get())};
if c.truth('v_opt_467: {c.get({let optional=v_decoded_464.get();if optional.nil(){break 'v_opt_467 U;}optional},S("color"))?}){let _={store(&v_color_459,c.get(v_decoded_464.get(),S("color"))?)};}
let _={store(&v_writeOnly_460,B(false))};
}}
}}
let _={let obj=v_zones_450.get();let key=v_index_452.get();c.set(obj,key,{let v_obj_468=c.obj(&[]);c.copy(v_obj_468,c.get(v_zones_450.get(),v_index_452.get())?)?;
c.set(v_obj_468,S("mode"),v_mode_458.get())?;
c.set(v_obj_468,S("color"),v_color_459.get())?;
c.set(v_obj_468,S("writeOnly"),v_writeOnly_460.get())?;
c.set(v_obj_468,S("brightness"),v_brightness_457.get())?;
c.set(v_obj_468,S("brightnessLevels"),{if c.truth(B(c.eq(v_brightness_457.get(),Null))){c.list(&[])}else{c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"STANDARD_BRIGHTNESS_LEVELS")?}})?;v_obj_468})?};
}}}}
return Ok(v_zones_450.get());
}
Ok(U)
}
// callback @ 1087
fn v_callback_470(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_zone_471=Cell::new(U);
let v_v_472=arg(args,0);store(&v_zone_471,c.get(v_v_472,S("zone"))?);
Ok(c.obj(&[(S("zone"),v_zone_471.get()),
(S("modes"),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"EXTENDED_LIGHTING_MODES")?),
(S("mode"),Null),
(S("color"),S("#00ff00")),
(S("color2"),Null),
(S("colorModes"),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"EXTENDED_COLOR_MODES")?),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[])),
(S("speeds"),c.list(&[])),
(S("speed"),Null),
(S("brightness"),Null),
(S("writeOnly"),B(true))]))
}
// RazerHidClient_extendedLightingFromCache @ 1086
fn v_RazerHidClient_extendedLightingFromCache_469(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("lightingZones");let old=c.get(obj,key)?;let new={let left=old;if left.nil(){c.method(c.method(this,S("extendedLightingZoneDefs"),&[])?,S("map"),&[c.func(v_callback_470,false,Some(this),&[])])?}else{left}};c.set(obj,key,new)?;new};
return Ok(c.get(this,S("lightingZones"))?);
}
Ok(U)
}
// RazerHidClient_lightingFromCache @ 1103
fn v_RazerHidClient_lightingFromCache_473(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("lighting");let old=c.get(obj,key)?;let new={let left=old;if left.nil(){c.obj(&[(S("zone"),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"STANDARD_LIGHTING_ZONE")?),
(S("modes"),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"STANDARD_LIGHTING_MODES")?),
(S("mode"),Null),
(S("color"),S("#00ff00")),
(S("color2"),S("#ff0000")),
(S("colorModes"),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"STANDARD_COLOR_MODES")?),
(S("dualColorModes"),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"STANDARD_DUAL_COLOR_MODES")?),
(S("reactiveModes"),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"STANDARD_REACTIVE_MODES")?),
(S("speeds"),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"STANDARD_REACTIVE_SPEEDS")?),
(S("speed"),c.get(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"STANDARD_REACTIVE_SPEEDS")?,D(1.0))?),
(S("brightness"),Null),
(S("writeOnly"),B(true))])}else{left}};c.set(obj,key,new)?;new};
return Ok(c.get(this,S("lighting"))?);
}
Ok(U)
}
// callback @ 1135
fn v_callback_487(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_table_485=caps[0];
let v_dpi_475=caps[1];
let v_dpiY_476=caps[2];
let v_entry_488=Cell::new(U);
let v_index_489=Cell::new(U);
store(&v_entry_488,arg(args,0));
store(&v_index_489,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_489.get(),D(c.num(c.get(c.val(v_table_485),S("active"))?)-c.num(D(1.0)))))){c.obj(&[(S("x"),c.val(v_dpi_475)),
(S("y"),c.val(v_dpiY_476))])}else{v_entry_488.get()}})
}
// callback @ 1130
fn v_callback_481(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_475=caps[0];
let v_dpiY_476=caps[1];


{
let v_storage_482=Cell::new(U);
let v_confirmed_483=Cell::new(U);
store(&v_storage_482,c.wait(c.method(this,S("resolveDpiStorageByte"),&[])?)?);
if c.truth(B(c.eq('v_opt_484: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_484 U;}optional},S("dpiViaStages"))?},B(true)))){{
let v_table_485=c.slot(U);
c.assign(v_table_485,c.wait(c.method(this,S("readDpiTable"),&[v_storage_482.get()])?)?);
if c.truth({let left={let left={let left=c.val(v_table_485);if c.truth(left){B(c.cmp(c.get(c.get(c.val(v_table_485),S("stages"))?,S("length"))?,D(0.0))>0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(c.val(v_table_485),S("active"))?,D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(c.val(v_table_485),S("active"))?,c.get(c.get(c.val(v_table_485),S("stages"))?,S("length"))?)<=0.0)}else{left}}){{
let v_stages_486=Cell::new(U);
store(&v_stages_486,c.method(c.get(c.val(v_table_485),S("stages"))?,S("map"),&[c.func(v_callback_487,false,Some(this),&[v_table_485,v_dpi_475,v_dpiY_476])])?);
let _=c.wait(c.method(this,S("writeDpiTable"),&[c.get(c.val(v_table_485),S("active"))?,v_stages_486.get(),v_storage_482.get()])?)?;
}}else{{

let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetDpiCommand")?,U,&[c.val(v_dpi_475),c.val(v_dpiY_476),v_storage_482.get()])?])?)?;
}}
}}else{{

let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetDpiCommand")?,U,&[c.val(v_dpi_475),c.val(v_dpiY_476),v_storage_482.get()])?])?)?;
}}
store(&v_confirmed_483,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeDpi")?,U,&[c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadDpiCommand")?,U,&[v_storage_482.get()])?])?)?])?);
if c.truth({let left=B(!c.eq(c.get(v_confirmed_483.get(),S("x"))?,c.val(v_dpi_475)));if !c.truth(left){B(!c.eq(c.get(v_confirmed_483.get(),S("y"))?,c.val(v_dpiY_476)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(c.get(v_confirmed_483.get(),S("x"))?,S("toLocaleString"),&[S("en-US")])?,S(" DPI instead of "),c.method(c.val(v_dpi_475),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
return Ok(c.get(v_confirmed_483.get(),S("x"))?);
}
Ok(U)
}
// RazerHidClient_setDpi @ 1123
fn v_RazerHidClient_setDpi_474(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_475=c.slot(U);
let v_dpiY_476=c.slot(U);
c.assign(v_dpi_475,arg(args,0));
let v_v_477=arg(args,1);c.assign(v_dpiY_476,if v_v_477.undef(){c.val(v_dpi_475)}else{v_v_477});
{
let v_ceiling_478=Cell::new(U);
store(&v_ceiling_478,c.method(this,S("maxDpi"),&[])?);
{'v_loop_479: for elem in c.items(c.list(&[c.val(v_dpi_475),c.val(v_dpiY_476)]))?{c.step()?;let v_value_480=Cell::new(U);store(&v_value_480,elem);'v_loop_479_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_480.get()])?));if !c.truth(left){B(c.cmp(v_value_480.get(),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_480.get(),v_ceiling_478.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI must be a whole number between "),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"DPI_MIN")?,S(" and "),c.method(v_ceiling_478.get(),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
}}}}
return Ok(c.method(this,S("enqueueDpi"),&[c.func(v_callback_481,true,Some(this),&[v_dpi_475,v_dpiY_476])])?);
}
Ok(U)
}
// RazerHidClient_setSleepTimeout @ 1152
fn v_RazerHidClient_setSleepTimeout_490(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_491=Cell::new(U);
store(&v_seconds_491,arg(args,0));
{
let v_confirmed_492=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_seconds_491.get()])?));if !c.truth(left){B(c.cmp(v_seconds_491.get(),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"SLEEP_MIN_SECONDS")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_seconds_491.get(),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"SLEEP_MAX_SECONDS")?)>0.0)}else{left}}){{
let v_minutes_493=Cell::new(U);
store(&v_minutes_493,D(c.num(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"SLEEP_MAX_SECONDS")?)/c.num(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"SLEEP_STEP_SECONDS")?)));
return Err(c.new_(c.global("Error"),&[c.concat(&[S("Auto sleep must be between 1 and "),v_minutes_493.get(),S(" minutes.")])])?);
}}
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetSleepTimeoutCommand")?,U,&[v_seconds_491.get()])?])?)?;
store(&v_confirmed_492,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeSleepTimeout")?,U,&[c.wait(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("sleepTimeout"))?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_492.get(),v_seconds_491.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_492.get(),S(" seconds instead of "),v_seconds_491.get(),S(".")])])?);
}}
return Ok(v_confirmed_492.get());
}
Ok(U)
}
// RazerHidClient_setLowPowerThreshold @ 1164
fn v_RazerHidClient_setLowPowerThreshold_494(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_percent_495=Cell::new(U);
store(&v_percent_495,arg(args,0));
{
let v_pollingRateHz_496=Cell::new(U);
let v_confirmed_497=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_percent_495.get()])?));if !c.truth(left){B(c.cmp(v_percent_495.get(),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"LOW_POWER_MIN_PERCENT")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_percent_495.get(),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"LOW_POWER_MAX_PERCENT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Low power mode must be between "),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"LOW_POWER_MIN_PERCENT")?,S("% and "),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"LOW_POWER_MAX_PERCENT")?,S("%.")])])?);
}}
store(&v_pollingRateHz_496,c.wait(c.method(this,S("readPollingRateHz"),&[])?)?);
if c.truth(B(c.cmp(v_pollingRateHz_496.get(),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"LOW_POWER_MAX_POLLING_HZ")?)>0.0)){{

return Err(c.new_(c.global("Error"),&[c.add(c.concat(&[S("Low power mode is unavailable at "),c.method(v_pollingRateHz_496.get(),S("toLocaleString"),&[S("en-US")])?,S(" Hz.")]),c.concat(&[S(" Set the polling rate to "),c.method(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"LOW_POWER_MAX_POLLING_HZ")?,S("toLocaleString"),&[S("en-US")])?,S(" Hz or lower first.")]))])?);
}}
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetLowPowerThresholdCommand")?,U,&[v_percent_495.get()])?])?)?;
store(&v_confirmed_497,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeLowPowerThreshold")?,U,&[c.wait(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("lowPowerThreshold"))?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_497.get(),v_percent_495.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_497.get(),S("% instead of "),v_percent_495.get(),S("%.")])])?);
}}
return Ok(v_confirmed_497.get());
}
Ok(U)
}
// RazerHidClient_setPollingRate @ 1185
fn v_RazerHidClient_setPollingRate_498(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_499=Cell::new(U);
store(&v_pollingRateHz_499,arg(args,0));
{
let v_highRate_500=Cell::new(U);
let v_commitTransactionId_501=Cell::new(U);
let v_confirmed_502=Cell::new(U);
if c.truth({let left=B(c.eq('v_opt_503: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_503 U;}optional},S("probePollingRates"))?},B(true)));if c.truth(left){B(!c.truth(c.get(this,S("discoveredPollingRates"))?))}else{left}}){{

let _=c.wait(c.method(this,S("readPollingRateHz"),&[])?)?;
}}
if c.truth(B(!c.truth(c.method(c.method(this,S("getSupportedPollingRates"),&[])?,S("includes"),&[v_pollingRateHz_499.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),c.method(v_pollingRateHz_499.get(),S("toLocaleString"),&[S("en-US")])?,S(" Hz on this connection.")])])?);
}}
store(&v_highRate_500,c.method(this,S("usesHighRatePolling"),&[])?);
let _=c.wait(c.method(this,S("request"),&[{if c.truth(v_highRate_500.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetExtendedPollingCommand")?,U,&[v_pollingRateHz_499.get()])?}else{c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetLegacyPollingCommand")?,U,&[v_pollingRateHz_499.get()])?}}])?)?;
store(&v_commitTransactionId_501,{if c.truth(v_highRate_500.get()){'v_opt_504: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_504 U;}optional},S("extendedPollingCommitTransactionId"))?}}else{U}});
if c.truth(B(!c.eq(v_commitTransactionId_501.get(),U))){{
let v_commit_505=Cell::new(U);
store(&v_commit_505,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetExtendedPollingCommand")?,U,&[v_pollingRateHz_499.get()])?);
let _={let obj=v_commit_505.get();let key=S("args");c.set(obj,key,c.list(&[D(1.0),{let left='v_opt_506: {c.get({let optional=c.get(v_commit_505.get(),S("args"))?;if optional.nil(){break 'v_opt_506 U;}optional},D(1.0))?};if left.nil(){D(0.0)}else{left}}]))?};
let _=c.wait(c.method(this,S("request"),&[v_commit_505.get(),v_commitTransactionId_501.get()])?)?;
}}
if c.truth(c.method(this,S("isWireless"),&[])?){let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"POLLING_LINK_SETTLE_MS")?])?)?;}
store(&v_confirmed_502,c.wait(c.method(this,S("readPollingRateHz"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_502.get(),v_pollingRateHz_499.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(v_confirmed_502.get(),S("toLocaleString"),&[S("en-US")])?,S(" Hz instead of "),c.method(v_pollingRateHz_499.get(),S("toLocaleString"),&[S("en-US")])?,S(" Hz.")])])?);
}}
return Ok(v_confirmed_502.get());
}
Ok(U)
}
// callback @ 1228
fn v_callback_510(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// RazerHidClient_readBattery @ 1226
fn v_RazerHidClient_readBattery_507(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_level_508=Cell::new(U);
let v_charging_509=Cell::new(U);
store(&v_level_508,c.wait(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("battery"))?])?)?);
store(&v_charging_509,c.wait(c.method(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("charging"))?])?,S("catch"),&[c.func(v_callback_510,false,Some(this),&[])])?)?);
return Ok(c.obj(&[(S("percent"),c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeBatteryPercent")?,U,&[v_level_508.get()])?),
(S("state"),{if c.truth(B(c.eq(v_charging_509.get(),Null))){S("Unknown")}else{{if c.truth(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeCharging")?,U,&[v_charging_509.get()])?){S("Charging")}else{S("Discharging")}}}})]));
}
Ok(U)
}
// callback @ 1245
fn v_callback_513(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// RazerHidClient_readLiftOff @ 1244
fn v_RazerHidClient_readLiftOff_511(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_512=Cell::new(U);
store(&v_reply_512,c.wait(c.method(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("liftOff"))?])?,S("catch"),&[c.func(v_callback_513,false,Some(this),&[])])?)?);
return Ok({if c.truth(v_reply_512.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeLiftOff")?,U,&[v_reply_512.get()])?}else{Null}});
}
Ok(U)
}
// callback @ 1266
fn v_callback_522(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 1273
fn v_callback_523(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ceiling_519=caps[0];
let v_value_524=Cell::new(U);
store(&v_value_524,arg(args,0));
Ok({let left=B(c.cmp(v_value_524.get(),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"DPI_MIN")?)>=0.0);if c.truth(left){B(c.cmp(v_value_524.get(),c.val(v_ceiling_519))<=0.0)}else{left}})
}
// callback @ 1272
fn v_callback_525(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_526=Cell::new(U);
let v_v_527=arg(args,0);store(&v_x_526,c.get(v_v_527,S("x"))?);
Ok(v_x_526.get())
}
// RazerHidClient_readDpiStages @ 1262
fn v_RazerHidClient_readDpiStages_514(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_storageOverride_515=Cell::new(U);
store(&v_storageOverride_515,arg(args,0));
{
let v_command_516=Cell::new(U);
let v_reply_517=Cell::new(U);
let v_decoded_518=Cell::new(U);
let v_ceiling_519=c.slot(U);
let v_stages_520=Cell::new(U);
let v_active_521=Cell::new(U);
store(&v_command_516,{if c.truth(B(!c.eq(v_storageOverride_515.get(),U))){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadDpiStagesCommand")?,U,&[v_storageOverride_515.get()])?}else{c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("dpiStages"))?}});
store(&v_reply_517,c.wait(c.method(c.method(this,S("request"),&[v_command_516.get()])?,S("catch"),&[c.func(v_callback_522,false,Some(this),&[])])?)?);
if c.truth(B(!c.truth(v_reply_517.get()))){return Ok(Null);}
store(&v_decoded_518,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeDpiStages")?,U,&[v_reply_517.get()])?);
c.assign(v_ceiling_519,c.method(this,S("maxDpi"),&[])?);
store(&v_stages_520,c.method(c.method(c.get(v_decoded_518.get(),S("stages"))?,S("map"),&[c.func(v_callback_525,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_523,false,Some(this),&[v_ceiling_519])])?);
if c.truth(B(c.eq(c.get(v_stages_520.get(),S("length"))?,D(0.0)))){return Ok(Null);}
store(&v_active_521,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[D(c.num(c.get(v_decoded_518.get(),S("active"))?)-c.num(D(1.0))),D(0.0)])?,D(c.num(c.get(v_stages_520.get(),S("length"))?)-c.num(D(1.0)))])?);
return Ok(c.obj(&[(S("stages"),v_stages_520.get()),
(S("active"),v_active_521.get())]));
}
Ok(U)
}
// callback @ 1290
fn v_callback_532(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// RazerHidClient_readDpiTable @ 1288
fn v_RazerHidClient_readDpiTable_528(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_storageOverride_529=Cell::new(U);
store(&v_storageOverride_529,arg(args,0));
{
let v_storage_530=Cell::new(U);
let v_reply_531=Cell::new(U);
store(&v_storage_530,{let left=v_storageOverride_529.get();if left.nil(){c.wait(c.method(this,S("resolveDpiStorageByte"),&[])?)?}else{left}});
store(&v_reply_531,c.wait(c.method(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadDpiStagesCommand")?,U,&[v_storage_530.get()])?])?,S("catch"),&[c.func(v_callback_532,false,Some(this),&[])])?)?);
if c.truth(B(!c.truth(v_reply_531.get()))){return Ok(Null);}
return Ok(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeDpiStages")?,U,&[v_reply_531.get()])?);
}
Ok(U)
}
// RazerHidClient_writeDpiTable @ 1295
fn v_RazerHidClient_writeDpiTable_533(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_active_534=Cell::new(U);
let v_stages_535=Cell::new(U);
let v_storageOverride_536=Cell::new(U);
store(&v_active_534,arg(args,0));
store(&v_stages_535,arg(args,1));
store(&v_storageOverride_536,arg(args,2));
{
let v_storage_537=Cell::new(U);
store(&v_storage_537,{let left=v_storageOverride_536.get();if left.nil(){c.wait(c.method(this,S("resolveDpiStorageByte"),&[])?)?}else{left}});
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetDpiStagesCommand")?,U,&[v_active_534.get(),v_stages_535.get(),v_storage_537.get()])?])?)?;
}
Ok(U)
}
// callback @ 1319
fn v_callback_547(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_539=caps[0];
let v_dpi_540=caps[1];
let v_entry_548=Cell::new(U);
let v_index_549=Cell::new(U);
store(&v_entry_548,arg(args,0));
store(&v_index_549,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_549.get(),c.val(v_stage_539)))){c.obj(&[(S("x"),c.val(v_dpi_540)),
(S("y"),c.val(v_dpi_540))])}else{v_entry_548.get()}})
}
// callback @ 1310
fn v_callback_542(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_539=caps[0];
let v_dpi_540=caps[1];


{
let v_storage_543=Cell::new(U);
let v_table_544=Cell::new(U);
let v_stages_545=Cell::new(U);
let v_confirmed_546=Cell::new(U);
store(&v_storage_543,c.wait(c.method(this,S("resolveDpiStorageByte"),&[])?)?);
store(&v_table_544,c.wait(c.method(this,S("readDpiTable"),&[v_storage_543.get()])?)?);
if c.truth({let left=B(!c.truth(v_table_544.get()));if !c.truth(left){B(c.eq(c.get(c.get(v_table_544.get(),S("stages"))?,S("length"))?,D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not report its DPI stages.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_539)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_539),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_539),c.get(c.get(v_table_544.get(),S("stages"))?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage "),c.val(v_stage_539),S(" is out of range 0-"),D(c.num(c.get(c.get(v_table_544.get(),S("stages"))?,S("length"))?)-c.num(D(1.0))),S(".")])])?);
}}
store(&v_stages_545,c.method(c.get(v_table_544.get(),S("stages"))?,S("map"),&[c.func(v_callback_547,false,Some(this),&[v_stage_539,v_dpi_540])])?);
let _=c.wait(c.method(this,S("writeDpiTable"),&[c.get(v_table_544.get(),S("active"))?,v_stages_545.get(),v_storage_543.get()])?)?;
store(&v_confirmed_546,c.wait(c.method(this,S("readDpiTable"),&[v_storage_543.get()])?)?);
if c.truth({let left=B(!c.truth(v_confirmed_546.get()));if !c.truth(left){B(!c.eq('v_opt_550: {c.get({let optional=c.get(c.get(v_confirmed_546.get(),S("stages"))?,c.val(v_stage_539))?;if optional.nil(){break 'v_opt_550 U;}optional},S("x"))?},c.val(v_dpi_540)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left='v_opt_551: {c.method(c.get({let optional=c.get(c.get({let optional=v_confirmed_546.get();if optional.nil(){break 'v_opt_551 U;}optional},S("stages"))?,c.val(v_stage_539))?;if optional.nil(){break 'v_opt_551 U;}optional},S("x"))?,S("toLocaleString"),&[S("en-US")])?};if left.nil(){S("no")}else{left}},S(" DPI on stage "),c.add(c.val(v_stage_539),D(1.0)),S(" instead of "),c.method(c.val(v_dpi_540),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
return Ok(c.val(v_dpi_540));
}
Ok(U)
}
// RazerHidClient_setDpiStageValue @ 1305
fn v_RazerHidClient_setDpiStageValue_538(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_539=c.slot(U);
let v_dpi_540=c.slot(U);
c.assign(v_stage_539,arg(args,0));
c.assign(v_dpi_540,arg(args,1));
{
let v_ceiling_541=Cell::new(U);
store(&v_ceiling_541,c.method(this,S("maxDpi"),&[])?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_dpi_540)])?));if !c.truth(left){B(c.cmp(c.val(v_dpi_540),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_dpi_540),v_ceiling_541.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI must be a whole number between "),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"DPI_MIN")?,S(" and "),c.method(v_ceiling_541.get(),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
return Ok(c.method(this,S("enqueueDpi"),&[c.func(v_callback_542,true,Some(this),&[v_stage_539,v_dpi_540])])?);
}
Ok(U)
}
// callback @ 1330
fn v_callback_554(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_553=caps[0];


{
let v_storage_555=Cell::new(U);
let v_table_556=Cell::new(U);
let v_confirmed_557=Cell::new(U);
store(&v_storage_555,c.wait(c.method(this,S("resolveDpiStorageByte"),&[])?)?);
store(&v_table_556,c.wait(c.method(this,S("readDpiTable"),&[v_storage_555.get()])?)?);
if c.truth({let left=B(!c.truth(v_table_556.get()));if !c.truth(left){B(c.eq(c.get(c.get(v_table_556.get(),S("stages"))?,S("length"))?,D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not report its DPI stages.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_553)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_553),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_553),c.get(c.get(v_table_556.get(),S("stages"))?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage "),c.val(v_stage_553),S(" is out of range 0-"),D(c.num(c.get(c.get(v_table_556.get(),S("stages"))?,S("length"))?)-c.num(D(1.0))),S(".")])])?);
}}
let _=c.wait(c.method(this,S("writeDpiTable"),&[c.add(c.val(v_stage_553),D(1.0)),c.get(v_table_556.get(),S("stages"))?,v_storage_555.get()])?)?;
store(&v_confirmed_557,c.wait(c.method(this,S("readDpiTable"),&[v_storage_555.get()])?)?);
if c.truth({let left=B(!c.truth(v_confirmed_557.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_557.get(),S("active"))?,c.add(c.val(v_stage_553),D(1.0))))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse stayed on DPI stage "),{let left='v_opt_558: {c.get({let optional=v_confirmed_557.get();if optional.nil(){break 'v_opt_558 U;}optional},S("active"))?};if left.nil(){S("an unknown one")}else{left}},S(" instead of "),c.add(c.val(v_stage_553),D(1.0)),S(".")])])?);
}}
return Ok(c.val(v_stage_553));
}
Ok(U)
}
// RazerHidClient_setActiveDpiStage @ 1329
fn v_RazerHidClient_setActiveDpiStage_552(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_553=c.slot(U);
c.assign(v_stage_553,arg(args,0));
{

return Ok(c.method(this,S("enqueueDpi"),&[c.func(v_callback_554,true,Some(this),&[v_stage_553])])?);
}
Ok(U)
}
// RazerHidClient_probeAsymmetric @ 1363
fn v_RazerHidClient_probeAsymmetric_559(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_current_560=Cell::new(U);
store(&v_current_560,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_current_560.get(),S("landing"))?,c.get(v_current_560.get(),S("liftOff"))?)>=0.0)){return Ok(Null);}
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetLiftOffCommand")?,U,&[c.get(v_current_560.get(),S("liftOff"))?,c.get(v_current_560.get(),S("landing"))?])?])?)?;
return Ok(Flow::Return(B(true)));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_561=Cell::new(U);store(&v_error_561,caught);{

if c.truth({let left=B(c.is_a(v_error_561.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?));if c.truth(left){B(c.eq(c.get(v_error_561.get(),S("status"))?,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STATUS")?,S("failure"))?))}else{left}}){return Ok(Flow::Return(B(false)));}
return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// RazerHidClient_hasAsymmetricLiftOff @ 1387
fn v_RazerHidClient_hasAsymmetricLiftOff_562(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq('v_opt_563: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_563 U;}optional},S("asymmetricLiftOff"))?},B(true))));
}
Ok(U)
}
// RazerHidClient_asymmetricMode @ 1391
fn v_RazerHidClient_asymmetricMode_564(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_current_565=Cell::new(U);
store(&v_current_565,arg(args,0));
{

if c.truth(B(!c.truth(c.get(this,S("asymmetricKnown"))?))){{

let _={let obj=this;let key=S("asymmetric");c.set(obj,key,c.wait(c.method(this,S("probeAsymmetric"),&[v_current_565.get()])?)?)?};
let _={let obj=this;let key=S("asymmetricKnown");c.set(obj,key,B(true))?};
}}
return Ok(c.get(this,S("asymmetric"))?);
}
Ok(U)
}
// RazerHidClient_setLiftOffDistance @ 1406
fn v_RazerHidClient_setLiftOffDistance_566(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_distance_567=Cell::new(U);
store(&v_distance_567,arg(args,0));
{
let v_confirmed_568=Cell::new(U);
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetTrackingDistanceCommand")?,U,&[v_distance_567.get()])?])?)?;
store(&v_confirmed_568,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeLiftOff")?,U,&[c.wait(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("liftOff"))?])?)?])?);
if c.truth(B(!c.eq(c.get(v_confirmed_568.get(),S("tracking"))?,v_distance_567.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=c.get(v_confirmed_568.get(),S("tracking"))?;if left.nil(){S("an unknown")}else{left}},S(" tracking distance instead of "),v_distance_567.get(),S(".")])])?);
}}
let _={let obj=this;let key=S("asymmetric");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("asymmetricKnown");c.set(obj,key,B(true))?};
return Ok(v_distance_567.get());
}
Ok(U)
}
// RazerHidClient_setLiftOff @ 1427
fn v_RazerHidClient_setLiftOff_569(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_liftOff_570=Cell::new(U);
let v_landing_571=Cell::new(U);
store(&v_liftOff_570,arg(args,0));
store(&v_landing_571,arg(args,1));
{
let v_capped_572=Cell::new(U);
let v_command_573=Cell::new(U);
let v_arms_574=Cell::new(U);
let v_confirmed_575=Cell::new(U);
store(&v_capped_572,c.method(c.global("Math"),S("min"),&[v_landing_571.get(),c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerMaxLanding")?,U,&[v_liftOff_570.get()])?])?);
store(&v_command_573,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetLiftOffCommand")?,U,&[v_liftOff_570.get(),v_capped_572.get()])?);
store(&v_arms_574,c.list(&[c.list(&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerEnableAsymmetricLiftOffCommand")?,U,&[])?]),c.list(&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerEnableAsymmetricLiftOffCanonicalCommand")?,U,&[])?]),c.list(&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerEnableSensorCalibrationCommand")?,U,&[])?,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerEnableAsymmetricLiftOffCommand")?,U,&[])?])]));
let _=c.wait(c.method(this,S("writePairArmed"),&[v_command_573.get(),v_arms_574.get()])?)?;
store(&v_confirmed_575,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeLiftOff")?,U,&[c.wait(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("liftOff"))?])?)?])?);
if c.truth({let left=B(!c.eq(c.get(v_confirmed_575.get(),S("liftOff"))?,v_liftOff_570.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_575.get(),S("landing"))?,v_capped_572.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept lift-off "),c.get(v_confirmed_575.get(),S("liftOff"))?,S(" and landing "),c.get(v_confirmed_575.get(),S("landing"))?,S(" instead of "),v_liftOff_570.get(),S(" and "),v_capped_572.get(),S(".")])])?);
}}
let _={let obj=this;let key=S("asymmetric");c.set(obj,key,B(true))?};
let _={let obj=this;let key=S("asymmetricKnown");c.set(obj,key,B(true))?};
return Ok(v_confirmed_575.get());
}
Ok(U)
}
// RazerHidClient_writePairArmed @ 1464
fn v_RazerHidClient_writePairArmed_576(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_577=Cell::new(U);
let v_arms_578=Cell::new(U);
store(&v_command_577,arg(args,0));
store(&v_arms_578,arg(args,1));
{
let v_lastRefusal_579=Cell::new(U);
store(&v_lastRefusal_579,U);
{'v_loop_580: for elem in c.items(v_arms_578.get())?{c.step()?;let v_sequence_581=Cell::new(U);store(&v_sequence_581,elem);'v_loop_580_next: {{

{'v_loop_582: for elem in c.items(v_sequence_581.get())?{c.step()?;let v_write_583=Cell::new(U);store(&v_write_583,elem);'v_loop_582_next: {{

let _=c.wait(c.method(this,S("request"),&[v_write_583.get()])?)?;
}}}}
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("request"),&[v_command_577.get()])?)?;
return Ok(Flow::Return(U));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_584=Cell::new(U);store(&v_error_584,caught);{

if c.truth({let left=B(c.is_a(v_error_584.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?));if c.truth(left){B(c.eq(c.get(v_error_584.get(),S("status"))?,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STATUS")?,S("failure"))?))}else{left}}){{

let _={store(&v_lastRefusal_579,v_error_584.get())};
return Ok(Flow::Continue);
}}
return Err(v_error_584.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_580;},Flow::Continue=>{break 'v_loop_580_next;}}}
}}}}
return Err({let left=v_lastRefusal_579.get();if left.nil(){c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("The mouse refused the lift-off write after "),c.get(v_arms_578.get(),S("length"))?,S(" attempts.")])])?}else{left}});
}
Ok(U)
}
// callback @ 1501
fn v_callback_599(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// RazerHidClient_readPollingRateHz @ 1493
fn v_RazerHidClient_readPollingRateHz_585(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_probe_586=Cell::new(U);
let v_extended_587=Cell::new(U);
let v_legacy_588=Cell::new(U);
let v_preferExtended_589=Cell::new(U);
store(&v_probe_586,B(c.eq('v_opt_590: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_590 U;}optional},S("probePollingRates"))?},B(true))));
store(&v_extended_587,c.list(&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("pollingRateExtended"))?,c.load("m_razer_codec",super::m_razer_codec::init,"decodeExtendedPollingRate")?,B(true)]));
store(&v_legacy_588,c.list(&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("pollingRate"))?,c.load("m_razer_codec",super::m_razer_codec::init,"decodeLegacyPollingRate")?,B(false)]));
store(&v_preferExtended_589,{let left={let left=c.get(this,S("discoveredHighRatePolling"))?;if left.nil(){'v_opt_591: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_591 U;}optional},S("highRatePolling"))?}}else{left}};if left.nil(){c.method(this,S("isWireless"),&[])?}else{left}});
{'v_loop_592: for elem in c.items({if c.truth(v_preferExtended_589.get()){c.list(&[v_extended_587.get(),v_legacy_588.get()])}else{c.list(&[v_legacy_588.get(),v_extended_587.get()])}})?{c.step()?;let v_command_593=Cell::new(U);
let v_decode_594=Cell::new(U);
let v_isExtended_595=Cell::new(U);let v_v_596=elem;store(&v_command_593,c.get(v_v_596,D(0.0))?);store(&v_decode_594,c.get(v_v_596,D(1.0))?);store(&v_isExtended_595,c.get(v_v_596,D(2.0))?);'v_loop_592_next: {{
let v_reply_597=Cell::new(U);
let v_hz_598=Cell::new(U);
store(&v_reply_597,c.wait(c.method(c.method(this,S("request"),&[v_command_593.get()])?,S("catch"),&[c.func(v_callback_599,false,Some(this),&[])])?)?);
if c.truth(B(!c.truth(v_reply_597.get()))){break 'v_loop_592_next;}
store(&v_hz_598,c.call(v_decode_594.get(),U,&[v_reply_597.get()])?);
if c.truth(v_probe_586.get()){{

let _={let obj=this;let key=S("discoveredHighRatePolling");c.set(obj,key,v_isExtended_595.get())?};
let _={let obj=this;let key=S("discoveredPollingRates");c.set(obj,key,{if c.truth(v_isExtended_595.get()){c.load("m_razer_devices",super::m_razer_devices::init,"RATES_8K")?}else{c.load("m_razer_devices",super::m_razer_devices::init,"RATES_1K")?}})?};
}}
return Ok(v_hz_598.get());
}}}}
return Err(c.new_(c.global("Error"),&[S("The mouse did not report a polling rate.")])?);
}
Ok(U)
}
// callback @ 1519
fn v_callback_605(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_key_601=caps[0];


Ok(c.method(c.get(this,S("staticReads"))?,S("delete"),&[c.val(v_key_601)])?)
}
// RazerHidClient_once @ 1513
fn v_RazerHidClient_once_600(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_601=c.slot(U);
let v_read_602=Cell::new(U);
c.assign(v_key_601,arg(args,0));
store(&v_read_602,arg(args,1));
{
let v_pending_603=Cell::new(U);
let v_started_604=Cell::new(U);
store(&v_pending_603,c.method(c.get(this,S("staticReads"))?,S("get"),&[c.val(v_key_601)])?);
if c.truth(v_pending_603.get()){return Ok(v_pending_603.get());}
store(&v_started_604,c.call(v_read_602.get(),U,&[])?);
let _=c.method(c.get(this,S("staticReads"))?,S("set"),&[c.val(v_key_601),v_started_604.get()])?;
let _=c.method(v_started_604.get(),S("catch"),&[c.func(v_callback_605,false,Some(this),&[v_key_601])])?;
return Ok(v_started_604.get());
}
Ok(U)
}
// callback @ 1523
fn v_callback_610(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_607=caps[0];
let v_transactionId_608=caps[1];


Ok(c.method(this,S("exchange"),&[c.val(v_command_607),c.val(v_transactionId_608)])?)
}
// callback @ 1523
fn v_callback_611(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_607=caps[0];
let v_transactionId_608=caps[1];


Ok(c.method(this,S("exchange"),&[c.val(v_command_607),c.val(v_transactionId_608)])?)
}
// callback @ 1524
fn v_callback_612(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// RazerHidClient_request @ 1522
fn v_RazerHidClient_request_606(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_607=c.slot(U);
let v_transactionId_608=c.slot(U);
c.assign(v_command_607,arg(args,0));
c.assign(v_transactionId_608,arg(args,1));
{
let v_run_609=Cell::new(U);
store(&v_run_609,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_610,false,Some(this),&[v_command_607,v_transactionId_608]),c.func(v_callback_611,false,Some(this),&[v_command_607,v_transactionId_608])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_609.get(),S("catch"),&[c.func(v_callback_612,false,Some(this),&[])])?)?};
return Ok(c.wait(v_run_609.get())?);
}
Ok(U)
}
// RazerHidClient_exchange @ 1527
fn v_RazerHidClient_exchange_613(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_614=Cell::new(U);
let v_transactionIdOverride_615=Cell::new(U);
store(&v_command_614,arg(args,0));
store(&v_transactionIdOverride_615,arg(args,1));
{
let v_transactionId_616=Cell::new(U);
let v_request_617=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_transactionId_616,{let left={let left={let left=v_transactionIdOverride_615.get();if left.nil(){c.get(v_command_614.get(),S("transactionId"))?}else{left}};if left.nil(){'v_opt_618: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_618 U;}optional},S("transactionId"))?}}else{left}};if left.nil(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TRANSACTION_ID")?}else{left}});
store(&v_request_617,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"encodeRazerRequest")?,U,&[v_command_614.get(),v_transactionId_616.get()])?);
{let v_attempt_620=Cell::new(U);store(&v_attempt_620,D(0.0));'v_loop_619: while c.truth(B(c.cmp(v_attempt_620.get(),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"RESPONSE_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_619_next: {{
let v_reply_621=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[v_command_614.get(),v_request_617.get()])?)?;
store(&v_reply_621,c.wait(c.method(this,S("awaitReply"),&[v_command_614.get()])?)?);
if c.truth(v_reply_621.get()){return Ok(v_reply_621.get());}
}}let _={let old=v_attempt_620.get();let new=c.add(old,D(1.0));store(&v_attempt_620,new);new};}}
return Err(c.new_(c.global("Error"),&[S("The mouse stayed busy — it may be asleep or out of range.")])?);
}
Ok(U)
}
// RazerHidClient_write @ 1562
fn v_RazerHidClient_write_622(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_623=Cell::new(U);
let v_request_624=Cell::new(U);
store(&v_command_623,arg(args,0));
store(&v_request_624,arg(args,1));
{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_REPORT_ID")?,v_request_624.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_625=Cell::new(U);store(&v_error_625,caught);{
let v_detail_626=Cell::new(U);
store(&v_detail_626,{if c.truth(B(c.is_a(v_error_625.get(),c.global("Error")))){c.get(v_error_625.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_625.get()])?}});
return Err(c.new_(c.global("Error"),&[c.add(c.add(c.add(c.add(c.concat(&[S("Chrome could not write the "),c.method(this,S("displayName"),&[])?,S("'s feature report (command 0x"),c.method(c.get(v_command_623.get(),S("commandClass"))?,S("toString"),&[D(16.0)])?,S("/"),c.method(c.get(v_command_623.get(),S("commandId"))?,S("toString"),&[D(16.0)])?,S("). ")]),S("Quit Razer Synapse and try again — it holds the control interface. If it still fails, ")),S("re-add the device and pick the other Razer Viper interface on the receiver, and on macOS ")),S("allow the browser under System Settings → Privacy & Security → Input Monitoring. ")),c.concat(&[S("("),v_detail_626.get(),S(")")]))])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// RazerHidClient_awaitReply @ 1582
fn v_RazerHidClient_awaitReply_627(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_628=Cell::new(U);
store(&v_command_628,arg(args,0));
{

{let v_read_630=Cell::new(U);store(&v_read_630,D(0.0));'v_loop_629: while c.truth(B(c.cmp(v_read_630.get(),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"RESPONSE_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_629_next: {{
let v_reply_631=Cell::new(U);
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"RESPONSE_DELAY_MS")?])?)?;
store(&v_reply_631,c.method(this,S("copyDataView"),&[c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_REPORT_ID")?])?)?])?);
{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeRazerResponse")?,U,&[v_reply_631.get(),v_command_628.get()])?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_632=Cell::new(U);store(&v_error_632,caught);{

if c.truth(B(!c.truth(B(c.is_a(v_error_632.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?))))){return Err(v_error_632.get());}
if c.truth(B(c.eq(c.get(v_error_632.get(),S("status"))?,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STATUS")?,S("busy"))?))){return Ok(Flow::Continue);}
if c.truth(B(c.eq(c.get(v_error_632.get(),S("status"))?,Null))){return Ok(Flow::Return(Null));}
if c.truth({let left=c.get(v_error_632.get(),S("stale"))?;if c.truth(left){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"isRazerGetter")?,U,&[v_command_628.get()])?}else{left}}){return Ok(Flow::Return(Null));}
return Err(v_error_632.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_629;},Flow::Continue=>{break 'v_loop_629_next;}}}
}}let _={let old=v_read_630.get();let new=c.add(old,D(1.0));store(&v_read_630,new);new};}}
return Ok(Null);
}
Ok(U)
}
// RazerHidClient_copyDataView @ 1607
fn v_RazerHidClient_copyDataView_633(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_634=Cell::new(U);
store(&v_view_634,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_634.get(),S("buffer"))?,S("slice"),&[c.get(v_view_634.get(),S("byteOffset"))?,c.add(c.get(v_view_634.get(),S("byteOffset"))?,c.get(v_view_634.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// callback @ 1611
fn v_callback_637(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_636=caps[0];
let v_resolve_638=Cell::new(U);
store(&v_resolve_638,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_638.get(),c.val(v_milliseconds_636)])?)
}
// RazerHidClient_delay @ 1610
fn v_RazerHidClient_delay_635(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_636=c.slot(U);
c.assign(v_milliseconds_636,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_637,false,Some(this),&[v_milliseconds_636])])?);
}
Ok(U)
}
// callback @ 269
fn v_callback_645(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_644=caps[0];
let v_listener_646=Cell::new(U);
store(&v_listener_646,arg(args,0));
Ok(c.call(v_listener_646.get(),U,&[c.val(v_dpi_644)])?)
}
// callback @ 254
fn v_callback_640(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_641=Cell::new(U);
store(&v_event_641,arg(args,0));
{
let v_bytes_642=Cell::new(U);
let v_at_643=Cell::new(U);
let v_dpi_644=c.slot(U);
store(&v_bytes_642,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_641.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_641.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_641.get(),S("data"))?,S("byteLength"))?])?);
store(&v_at_643,{if c.truth(B(c.eq(c.get(v_event_641.get(),S("reportId"))?,D(5.0)))){D(0.0)}else{{if c.truth({let left=B(c.eq(c.get(v_event_641.get(),S("reportId"))?,D(0.0)));if c.truth(left){B(c.eq(c.get(v_bytes_642.get(),D(0.0))?,D(5.0)))}else{left}}){D(1.0)}else{D(-c.num(D(1.0)))}}}});
if c.truth(B(c.cmp(v_at_643.get(),D(0.0))<0.0)){return Ok(U);}
if c.truth({let left=B(c.eq(c.get(v_bytes_642.get(),v_at_643.get())?,D(9.0)));if c.truth(left){B(c.eq(c.get(v_bytes_642.get(),c.add(v_at_643.get(),D(1.0)))?,D(3.0)))}else{left}}){let _={let obj=this;let key=S("wokeAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};}
if c.truth({let left=B(!c.eq(c.get(v_bytes_642.get(),v_at_643.get())?,D(2.0)));if !c.truth(left){B(c.cmp(c.get(v_bytes_642.get(),S("length"))?,c.add(v_at_643.get(),D(3.0)))<0.0)}else{left}}){return Ok(U);}
if c.truth(B(c.cmp(D(c.num(c.method(c.global("Date"),S("now"),&[])?)-c.num(c.get(this,S("wokeAt"))?)),c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"WAKE_DPI_WINDOW_MS")?)<0.0)){{

let _={let obj=this;let key=S("wokeAt");c.set(obj,key,D(-c.num(D(f64::INFINITY))))?};
return Ok(U);
}}
c.assign(v_dpi_644,D((c.int(D((c.int(c.get(v_bytes_642.get(),c.add(v_at_643.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_bytes_642.get(),c.add(v_at_643.get(),D(2.0)))?))as f64));
if c.truth(B(c.cmp(c.val(v_dpi_644),D(0.0))>0.0)){let _=c.method(c.get(this,S("dpiListeners"))?,S("forEach"),&[c.func(v_callback_645,false,Some(this),&[v_dpi_644])])?;}
}
Ok(U)
}
// RazerHidClient_fields @ 0
fn v_RazerHidClient_fields_639(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("staticReads");c.set(obj,key,c.new_(c.global("Map"),&[])?)?};
let _={let obj=this;let key=S("asymmetric");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("asymmetricKnown");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("buttonMappings");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("buttonMappingsKnown");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("discoveredPollingRates");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("discoveredHighRatePolling");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lighting");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lightingZones");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lightingStorage");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("perLedLighting");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lightingQueue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("dpiQueue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("customDynamicCurvePoints");c.set(obj,key,c.new_(c.global("Map"),&[])?)?};
let _={let obj=this;let key=S("dpiListeners");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("wokeAt");c.set(obj,key,D(-c.num(D(f64::INFINITY))))?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_640,false,Some(this),&[]))?};
}
Ok(U)
}
