// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/pulsar/pulsar-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_pulsar_pulsar_hid","VGN_VENDOR_ID",D(13652.0));
c.define("m_drivers_pulsar_pulsar_hid","CLAIMED_VGN_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&{let mut v_v_1=Vec::new();v_v_1.push(D(62752.0));v_v_1.push(D(62755.0));v_v_1.push(D(62907.0));v_v_1.push(D(62754.0));v_v_1.push(D(64342.0));v_v_1.push(D(64343.0));v_v_1.push(D(62720.0));v_v_1.extend(c.items(c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"ATK_COMPX_PRODUCT_IDS")?)?);v_v_1.extend(c.items(c.method(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_PRODUCTS")?,S("keys"),&[])?)?);v_v_1.extend(c.items(c.load("m_drivers_gravastar_products",super::m_drivers_gravastar_products::init,"GRAVASTAR_PRODUCT_IDS")?)?);v_v_1.extend(c.items(c.load("m_scyrox_index",super::m_scyrox_index::init,"SCYROX_PRODUCT_IDS")?)?);v_v_1.extend(c.items(c.load("m_fantech_index",super::m_fantech_index::init,"FANTECH_COMPX_PRODUCT_IDS")?)?);v_v_1.extend(c.items(c.load("m_zaopin_index",super::m_zaopin_index::init,"ZAOPIN_PRODUCT_IDS")?)?);v_v_1.extend(c.items(c.load("m_redragon_m933_ult",super::m_redragon_m933_ult::init,"REDRAGON_COMPX_PRODUCT_IDS")?)?);v_v_1})])?);
c.define("m_drivers_pulsar_pulsar_hid","PULSAR_NORDIC_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[D(62727.0),D(62728.0),D(62729.0)])])?);
c.define("m_drivers_pulsar_pulsar_hid","PULSAR_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_drivers_pulsar_pulsar_hid","PULSAR_NORDIC_BUTTONS",c.list(&[S("Left"),S("Right"),S("Middle"),S("Back"),S("Forward"),S("DPI"),S("Right Back"),S("Right Front")]));
c.define("m_drivers_pulsar_pulsar_hid","PulsarHidClient",{let class=c.class("PulsarHidClient",U,c.func(v_PulsarHidClient_fields_214,false,None,&[]),c.func(v_PulsarHidClient_constructor_2,false,None,&[]),&[(true,false,"isSupported",c.func(v_PulsarHidClient_isSupported_4,false,None,&[])),
(true,false,"hasConfigCollection",c.func(v_PulsarHidClient_hasConfigCollection_7,false,None,&[])),
(false,false,"open",c.func(v_PulsarHidClient_open_11,true,None,&[])),
(false,false,"describeCollections",c.func(v_PulsarHidClient_describeCollections_13,false,None,&[])),
(false,false,"readDeviceInfo",c.func(v_PulsarHidClient_readDeviceInfo_25,true,None,&[])),
(false,false,"readStatus",c.func(v_PulsarHidClient_readStatus_29,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_PulsarHidClient_getDpiOptions_52,false,None,&[])),
(false,false,"isVgnReceiver",c.func(v_PulsarHidClient_isVgnReceiver_53,false,None,&[])),
(false,false,"isNordicReceiver",c.func(v_PulsarHidClient_isNordicReceiver_54,false,None,&[])),
(false,false,"encodeDpi",c.func(v_PulsarHidClient_encodeDpi_55,false,None,&[])),
(false,false,"decodeDpi",c.func(v_PulsarHidClient_decodeDpi_57,false,None,&[])),
(false,false,"decodeLiftOffDistance",c.func(v_PulsarHidClient_decodeLiftOffDistance_59,false,None,&[])),
(false,false,"encodeLiftOffDistance",c.func(v_PulsarHidClient_encodeLiftOffDistance_61,false,None,&[])),
(false,false,"decodeButtonMappings",c.func(v_PulsarHidClient_decodeButtonMappings_63,false,None,&[])),
(false,false,"setPollingRate",c.func(v_PulsarHidClient_setPollingRate_71,true,None,&[])),
(false,false,"setDpi",c.func(v_PulsarHidClient_setDpi_77,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_PulsarHidClient_setLiftOffDistance_83,true,None,&[])),
(false,false,"setDongleLed",c.func(v_PulsarHidClient_setDongleLed_89,true,None,&[])),
(false,false,"setMotionSync",c.func(v_PulsarHidClient_setMotionSync_96,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_PulsarHidClient_setAngleSnapping_98,true,None,&[])),
(false,false,"setRippleControl",c.func(v_PulsarHidClient_setRippleControl_100,true,None,&[])),
(false,false,"setPerformanceMode",c.func(v_PulsarHidClient_setPerformanceMode_102,true,None,&[])),
(false,false,"getDebounceOptions",c.func(v_PulsarHidClient_getDebounceOptions_104,false,None,&[])),
(false,false,"setDebounceTime",c.func(v_PulsarHidClient_setDebounceTime_108,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_PulsarHidClient_setSleepTimeout_110,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_PulsarHidClient_setButtonMapping_116,true,None,&[])),
(false,false,"close",c.func(v_PulsarHidClient_close_128,true,None,&[])),
(false,false,"withDeviceControl",c.func(v_PulsarHidClient_withDeviceControl_130,true,None,&[])),
(false,false,"setDeviceOnline",c.func(v_PulsarHidClient_setDeviceOnline_133,true,None,&[])),
(false,false,"readFlash",c.func(v_PulsarHidClient_readFlash_141,true,None,&[])),
(false,false,"readDongleLed",c.func(v_PulsarHidClient_readDongleLed_151,true,None,&[])),
(false,false,"writeCheckedByte",c.func(v_PulsarHidClient_writeCheckedByte_156,true,None,&[])),
(false,false,"setVerifiedByte",c.func(v_PulsarHidClient_setVerifiedByte_159,true,None,&[])),
(false,false,"setVerifiedBoolean",c.func(v_PulsarHidClient_setVerifiedBoolean_165,true,None,&[])),
(false,false,"writeFlash",c.func(v_PulsarHidClient_writeFlash_169,true,None,&[])),
(false,false,"query",c.func(v_PulsarHidClient_query_177,true,None,&[])),
(false,false,"exchange",c.func(v_PulsarHidClient_exchange_182,true,None,&[])),
(false,false,"sendPacket",c.func(v_PulsarHidClient_sendPacket_200,true,None,&[])),
(false,false,"createPacket",c.func(v_PulsarHidClient_createPacket_202,false,None,&[])),
(false,false,"decodeVersion",c.func(v_PulsarHidClient_decodeVersion_205,false,None,&[])),
(false,false,"decodeVersionOptional",c.func(v_PulsarHidClient_decodeVersionOptional_208,false,None,&[])),
(false,false,"assertAccepted",c.func(v_PulsarHidClient_assertAccepted_211,false,None,&[]))]);class});
Ok(U)
}
// PulsarHidClient_constructor @ 58
fn v_PulsarHidClient_constructor_2(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_3=Cell::new(U);
store(&v_device_3,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_3.get())?};
}
Ok(U)
}
// PulsarHidClient_isSupported @ 61
fn v_PulsarHidClient_isSupported_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_5=Cell::new(U);
store(&v_device_5,arg(args,0));
{
let v_vendorSupported_6=Cell::new(U);
store(&v_vendorSupported_6,{let left=B(c.eq(c.get(v_device_5.get(),S("vendorId"))?,c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_VENDOR_ID")?));if !c.truth(left){{let left=B(c.eq(c.get(v_device_5.get(),S("vendorId"))?,c.load("m_drivers_pulsar_pulsar_hid",super::m_drivers_pulsar_pulsar_hid::init,"VGN_VENDOR_ID")?));if c.truth(left){{let left=B(!c.truth(c.method(c.load("m_drivers_pulsar_pulsar_hid",super::m_drivers_pulsar_pulsar_hid::init,"CLAIMED_VGN_PRODUCT_IDS")?,S("has"),&[c.get(v_device_5.get(),S("productId"))?])?));if !c.truth(left){c.call(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"isFantechCompxReceiver")?,U,&[v_device_5.get()])?}else{left}}}else{left}}}else{left}});
return Ok({let left=v_vendorSupported_6.get();if c.truth(left){c.method(c.load("m_drivers_pulsar_pulsar_hid",super::m_drivers_pulsar_pulsar_hid::init,"PulsarHidClient")?,S("hasConfigCollection"),&[v_device_5.get()])?}else{left}});
}
Ok(U)
}
// callback @ 68
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_10=Cell::new(U);
store(&v_collection_10,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(c.get(v_collection_10.get(),S("inputReports"))?,S("length"))?,D(1.0)));if c.truth(left){B(c.eq(c.get(c.get(v_collection_10.get(),S("outputReports"))?,S("length"))?,D(1.0)))}else{left}};if c.truth(left){B(c.eq(c.get(c.get(c.get(v_collection_10.get(),S("inputReports"))?,D(0.0))?,S("reportId"))?,c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_CONFIG_REPORT_ID")?))}else{left}};if c.truth(left){B(c.eq(c.get(c.get(c.get(v_collection_10.get(),S("outputReports"))?,D(0.0))?,S("reportId"))?,c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_CONFIG_REPORT_ID")?))}else{left}})
}
// PulsarHidClient_hasConfigCollection @ 67
fn v_PulsarHidClient_hasConfigCollection_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_8=Cell::new(U);
store(&v_device_8,arg(args,0));
{

return Ok(c.method(c.get(v_device_8.get(),S("collections"))?,S("some"),&[c.func(v_callback_9,false,Some(this),&[])])?);
}
Ok(U)
}
// PulsarHidClient_open @ 73
fn v_PulsarHidClient_open_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_onReport_12=Cell::new(U);
store(&v_onReport_12,arg(args,0));
{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
let _={let obj=this;let key=S("reportListener");c.set(obj,key,{let left=v_onReport_12.get();if left.nil(){c.get(this,S("reportListener"))?}else{left}})?};
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
}
Ok(U)
}
// callback @ 81
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_20=Cell::new(U);
store(&v_report_20,arg(args,0));
Ok(c.get(v_report_20.get(),S("reportId"))?)
}
// callback @ 82
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_22=Cell::new(U);
store(&v_report_22,arg(args,0));
Ok(c.get(v_report_22.get(),S("reportId"))?)
}
// callback @ 83
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_24=Cell::new(U);
store(&v_report_24,arg(args,0));
Ok(c.get(v_report_24.get(),S("reportId"))?)
}
// callback @ 80
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_15=Cell::new(U);
store(&v_collection_15,arg(args,0));
{
let v_inputIds_16=Cell::new(U);
let v_outputIds_17=Cell::new(U);
let v_featureIds_18=Cell::new(U);
store(&v_inputIds_16,c.method(c.get(v_collection_15.get(),S("inputReports"))?,S("map"),&[c.func(v_callback_19,false,Some(this),&[])])?);
store(&v_outputIds_17,c.method(c.get(v_collection_15.get(),S("outputReports"))?,S("map"),&[c.func(v_callback_21,false,Some(this),&[])])?);
store(&v_featureIds_18,c.method(c.get(v_collection_15.get(),S("featureReports"))?,S("map"),&[c.func(v_callback_23,false,Some(this),&[])])?);
return Ok(c.method(c.list(&[c.concat(&[S("usage 0x"),c.method(c.get(v_collection_15.get(),S("usagePage"))?,S("toString"),&[D(16.0)])?,S(":"),c.method(c.get(v_collection_15.get(),S("usage"))?,S("toString"),&[D(16.0)])?,S("")]),c.concat(&[S("in ["),{let left=c.method(v_inputIds_16.get(),S("join"),&[S(", ")])?;if !c.truth(left){S("none")}else{left}},S("]")]),c.concat(&[S("out ["),{let left=c.method(v_outputIds_17.get(),S("join"),&[S(", ")])?;if !c.truth(left){S("none")}else{left}},S("]")]),c.concat(&[S("feature ["),{let left=c.method(v_featureIds_18.get(),S("join"),&[S(", ")])?;if !c.truth(left){S("none")}else{left}},S("]")])]),S("join"),&[S(" · ")])?);
}
Ok(U)
}
// PulsarHidClient_describeCollections @ 79
fn v_PulsarHidClient_describeCollections_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.method(c.method(c.get(c.get(this,S("device"))?,S("collections"))?,S("map"),&[c.func(v_callback_14,false,Some(this),&[])])?,S("join"),&[S(" | ")])?;if !c.truth(left){S("No HID collections reported")}else{left}});
}
Ok(U)
}
// PulsarHidClient_readDeviceInfo @ 92
fn v_PulsarHidClient_readDeviceInfo_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_challenge_26=Cell::new(U);
let v_response_27=Cell::new(U);
let v_type_28=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_challenge_26,c.new_(c.global("Uint8Array"),&[D(8.0)])?);
let _=c.method(c.global("crypto"),S("getRandomValues"),&[v_challenge_26.get()])?;
let _=c.method(v_challenge_26.get(),S("fill"),&[D(0.0),D(4.0)])?;
store(&v_response_27,c.wait(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_COMMAND")?,S("encryptionData"))?,v_challenge_26.get()])?)?);
let _=c.method(this,S("assertAccepted"),&[v_response_27.get(),S("identification")])?;
store(&v_type_28,{let left=c.get(v_response_27.get(),D(11.0))?;if left.nil(){D(255.0)}else{left}});
let _={let obj=this;let key=S("deviceInfo");c.set(obj,key,c.obj(&[(S("cid"),{let left=c.get(v_response_27.get(),D(9.0))?;if left.nil(){D(0.0)}else{left}}),
(S("mid"),{let left=c.get(v_response_27.get(),D(10.0))?;if left.nil(){D(0.0)}else{left}}),
(S("type"),v_type_28.get()),
(S("dongleType"),{let left=c.get(v_response_27.get(),D(12.0))?;if left.nil(){D(0.0)}else{left}}),
(S("connection"),{if c.truth({let left=B(c.eq(v_type_28.get(),D(2.0)));if !c.truth(left){B(c.eq(v_type_28.get(),D(3.0)))}else{left}}){S("Wired")}else{S("Wireless")}}),
(S("maximumPollingRateHz"),{let left=c.get(c.obj(&[(S("0"),D(1000.0)),
(S("1"),D(4000.0)),
(S("2"),D(1000.0)),
(S("3"),D(8000.0)),
(S("4"),D(2000.0)),
(S("5"),D(8000.0))]),v_type_28.get())?;if left.nil(){D(1000.0)}else{left}})]))?};
return Ok(c.get(this,S("deviceInfo"))?);
}
Ok(U)
}
// callback @ 117
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 118
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 119
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 121
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 123
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 141
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_info_30=caps[0];
let v_rate_50=Cell::new(U);
store(&v_rate_50,arg(args,0));
Ok(B(c.cmp(v_rate_50.get(),c.get(c.val(v_info_30),S("maximumPollingRateHz"))?)<=0.0))
}
// callback @ 113
fn v_callback_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_info_30=caps[0];
let v_rightFlank_31=caps[1];


{
let v_flash_33=Cell::new(U);
let v_battery_34=Cell::new(U);
let v_deviceVersion_35=Cell::new(U);
let v_dongleVersion_36=Cell::new(U);
let v_profile_37=Cell::new(U);
let v_dongleLed_38=Cell::new(U);
let v_rssi_39=Cell::new(U);
let v_currentDpi_40=Cell::new(U);
let v_dpi_41=Cell::new(U);
let v_lodValue_42=Cell::new(U);
let v_modelName_43=Cell::new(U);
store(&v_flash_33,c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("reportRate"))?,c.add(c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("performanceTime"))?,D(2.0))])?)?);
let _={let obj=this;let key=S("lastFlash");c.set(obj,key,v_flash_33.get())?};
store(&v_battery_34,c.wait(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_COMMAND")?,S("batteryLevel"))?])?)?);
store(&v_deviceVersion_35,c.wait(c.method(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_COMMAND")?,S("readVersionId"))?])?,S("catch"),&[c.func(v_callback_44,false,Some(this),&[])])?)?);
store(&v_dongleVersion_36,c.wait(c.method(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_COMMAND")?,S("getDongleVersion"))?])?,S("catch"),&[c.func(v_callback_45,false,Some(this),&[])])?)?);
store(&v_profile_37,c.wait(c.method(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_COMMAND")?,S("getCurrentConfig"))?])?,S("catch"),&[c.func(v_callback_46,false,Some(this),&[])])?)?);
store(&v_dongleLed_38,{if c.truth(c.method(c.list(&[D(0.0),D(3.0)]),S("includes"),&[c.get(c.val(v_info_30),S("dongleType"))?])?){c.wait(c.method(c.method(this,S("readDongleLed"),&[])?,S("catch"),&[c.func(v_callback_47,false,Some(this),&[])])?)?}else{Null}});
store(&v_rssi_39,c.wait(c.method(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_COMMAND")?,S("getRssi"))?])?,S("catch"),&[c.func(v_callback_48,false,Some(this),&[])])?)?);
store(&v_currentDpi_40,c.method(c.global("Math"),S("min"),&[{let left=c.get(v_flash_33.get(),c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("currentDpi"))?)?;if left.nil(){D(0.0)}else{left}},D(7.0)])?);
store(&v_dpi_41,{let left=c.method(this,S("decodeDpi"),&[c.method(v_flash_33.get(),S("slice"),&[c.add(c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("dpiValues"))?,D(c.num(v_currentDpi_40.get())*c.num(D(4.0)))),c.add(c.add(c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("dpiValues"))?,D(c.num(v_currentDpi_40.get())*c.num(D(4.0)))),D(4.0))])?])?;if left.nil(){D(800.0)}else{left}});
store(&v_lodValue_42,c.get(v_flash_33.get(),c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("liftOffDistance"))?)?);
store(&v_modelName_43,{if c.truth(B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_VENDOR_ID")?))){{let left=c.method(c.load("m_drivers_pulsar_model_names",super::m_drivers_pulsar_model_names::init,"PULSAR_MODEL_NAMES")?,S("get"),&[D((c.int(D((c.int(c.get(c.val(v_info_30),S("cid"))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(c.val(v_info_30),S("mid"))?))as f64)])?;if left.nil(){{if c.truth(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,D(21510.0)))){S("Pulsar CrazyLight 8K Dongle")}else{Null}}}else{left}}}else{{if c.truth(c.method(this,S("isNordicReceiver"),&[])?){c.call(c.load("m_drivers_pulsar_model_names",super::m_drivers_pulsar_model_names::init,"pulsarNordicModelName")?,U,&[c.get(c.val(v_info_30),S("cid"))?,c.get(c.val(v_info_30),S("mid"))?])?}else{Null}}}});
return Ok(c.obj(&[(S("brand"),S("Pulsar")),
(S("name"),{let left=v_modelName_43.get();if left.nil(){{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("Pulsar Mouse")}else{left}}}else{left}}),
(S("ui"),c.obj(&[(S("family"),S("pulsar")),
(S("hideUnsupportedPollingRates"),B(true))])),
(S("batteryPercent"),{if c.truth(B(c.cmp(c.get(v_battery_34.get(),D(5.0))?,D(100.0))<=0.0)){c.get(v_battery_34.get(),D(5.0))?}else{Null}}),
(S("batteryState"),{if c.truth(B(c.eq(c.get(v_battery_34.get(),D(6.0))?,D(1.0)))){S("Charging")}else{S("Discharging")}}),
(S("dpi"),v_dpi_41.get()),
(S("pollingRateHz"),c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarDecodePollingRate")?,U,&[c.get(v_flash_33.get(),c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("reportRate"))?)?])?),
(S("supportedPollingRates"),c.method(c.load("m_drivers_pulsar_pulsar_hid",super::m_drivers_pulsar_pulsar_hid::init,"PULSAR_POLLING_RATES")?,S("filter"),&[c.func(v_callback_49,false,Some(this),&[v_info_30])])?),
(S("activeProfile"),{if c.truth({let left=v_profile_37.get();if c.truth(left){B(c.eq(c.get(v_profile_37.get(),D(1.0))?,D(0.0)))}else{left}}){c.add({let left=c.get(v_profile_37.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}},D(1.0))}else{Null}}),
(S("connectionDetail"),c.concat(&[S("CID 0x"),c.method(c.method(c.method(c.get(c.val(v_info_30),S("cid"))?,S("toString"),&[D(16.0)])?,S("toUpperCase"),&[])?,S("padStart"),&[D(2.0),S("0")])?,S(" · MID 0x"),c.method(c.method(c.method(c.get(c.val(v_info_30),S("mid"))?,S("toString"),&[D(16.0)])?,S("toUpperCase"),&[])?,S("padStart"),&[D(2.0),S("0")])?,S(" · Dongle type "),c.get(c.val(v_info_30),S("dongleType"))?,S("")])),
(S("dongleLedEnabled"),{let left='v_opt_51: {c.get({let optional=v_dongleLed_38.get();if optional.nil(){break 'v_opt_51 U;}optional},S("enabled"))?};if left.nil(){Null}else{left}}),
(S("signalStrength"),{if c.truth({let left=v_rssi_39.get();if c.truth(left){B(c.eq(c.get(v_rssi_39.get(),D(1.0))?,D(0.0)))}else{left}}){c.method(c.global("Math"),S("min"),&[{let left=c.get(v_rssi_39.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}},D(4.0)])?}else{Null}}),
(S("debounceMs"),{let left=c.get(v_flash_33.get(),c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("debounceTime"))?)?;if left.nil(){Null}else{left}}),
(S("motionSync"),B(c.eq(c.get(v_flash_33.get(),c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("motionSync"))?)?,D(1.0)))),
(S("sleepTimeout"),{let left=c.get(v_flash_33.get(),{if c.truth(c.method(this,S("isNordicReceiver"),&[])?){c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("performanceTime"))?}else{c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("sleepTime"))?}})?;if left.nil(){Null}else{left}}),
(S("angleSnapping"),B(c.eq(c.get(v_flash_33.get(),c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("angleSnapping"))?)?,D(1.0)))),
(S("rippleControl"),B(c.eq(c.get(v_flash_33.get(),c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("rippleControl"))?)?,D(1.0)))),
(S("performanceMode"),B(c.eq(c.get(v_flash_33.get(),c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("performanceState"))?)?,D(1.0)))),
(S("supportedLiftOffDistances"),{if c.truth(c.method(this,S("isNordicReceiver"),&[])?){c.list(&[S("Medium"),S("High")])}else{U}}),
(S("liftOffDistance"),c.method(this,S("decodeLiftOffDistance"),&[v_lodValue_42.get()])?),
(S("buttonMappings"),c.method(this,S("decodeButtonMappings"),&[v_flash_33.get(),c.val(v_rightFlank_31)])?),
(S("buttonOptions"),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_SHARED_BUTTON_OPTIONS")?),
(S("firmware"),c.list(&[{let left=c.method(this,S("decodeVersionOptional"),&[S("Mouse"),v_deviceVersion_35.get()])?;if left.nil(){S("Mouse firmware unavailable")}else{left}},{let left=c.method(this,S("decodeVersionOptional"),&[S("Dongle"),v_dongleVersion_36.get()])?;if left.nil(){S("Dongle firmware unavailable")}else{left}}]))]));
}
Ok(U)
}
// PulsarHidClient_readStatus @ 110
fn v_PulsarHidClient_readStatus_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_info_30=c.slot(U);
let v_rightFlank_31=c.slot(U);
c.assign(v_info_30,{let left=c.get(this,S("deviceInfo"))?;if left.nil(){c.wait(c.method(this,S("readDeviceInfo"),&[])?)?}else{left}});
c.assign(v_rightFlank_31,{let left=B(c.eq(c.get(c.val(v_info_30),S("cid"))?,D(6.0)));if c.truth(left){c.method(c.load("m_drivers_pulsar_model_names",super::m_drivers_pulsar_model_names::init,"PULSAR_NORDIC_RIGHT_FLANK_MIDS")?,S("has"),&[c.get(c.val(v_info_30),S("mid"))?])?}else{left}});
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_32,true,Some(this),&[v_info_30,v_rightFlank_31])])?)?);
}
Ok(U)
}
// PulsarHidClient_getDpiOptions @ 167
fn v_PulsarHidClient_getDpiOptions_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.method(this,S("isVgnReceiver"),&[])?){c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarVgnDpiOptions")?,U,&[])?}else{c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarDpiOptions")?,U,&[])?}});
}
Ok(U)
}
// PulsarHidClient_isVgnReceiver @ 176
fn v_PulsarHidClient_isVgnReceiver_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.load("m_drivers_pulsar_pulsar_hid",super::m_drivers_pulsar_pulsar_hid::init,"VGN_VENDOR_ID")?)));
}
Ok(U)
}
// PulsarHidClient_isNordicReceiver @ 184
fn v_PulsarHidClient_isNordicReceiver_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.load("m_drivers_pulsar_pulsar_hid",super::m_drivers_pulsar_pulsar_hid::init,"VGN_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_drivers_pulsar_pulsar_hid",super::m_drivers_pulsar_pulsar_hid::init,"PULSAR_NORDIC_PRODUCT_IDS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?}else{left}});
}
Ok(U)
}
// PulsarHidClient_encodeDpi @ 187
fn v_PulsarHidClient_encodeDpi_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_56=Cell::new(U);
store(&v_dpi_56,arg(args,0));
{

return Ok({if c.truth(c.method(this,S("isVgnReceiver"),&[])?){c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarVgnEncodeDpi")?,U,&[v_dpi_56.get()])?}else{c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarEncodeDpi")?,U,&[v_dpi_56.get()])?}});
}
Ok(U)
}
// PulsarHidClient_decodeDpi @ 190
fn v_PulsarHidClient_decodeDpi_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_58=Cell::new(U);
store(&v_data_58,arg(args,0));
{

return Ok({if c.truth(c.method(this,S("isVgnReceiver"),&[])?){c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarVgnDecodeDpi")?,U,&[v_data_58.get()])?}else{c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarDecodeDpi")?,U,&[v_data_58.get()])?}});
}
Ok(U)
}
// PulsarHidClient_decodeLiftOffDistance @ 198
fn v_PulsarHidClient_decodeLiftOffDistance_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_60=Cell::new(U);
store(&v_value_60,arg(args,0));
{

if c.truth(c.method(this,S("isNordicReceiver"),&[])?){return Ok({if c.truth(B(c.eq(v_value_60.get(),D(1.0)))){S("Medium")}else{{if c.truth(B(c.eq(v_value_60.get(),D(2.0)))){S("High")}else{Null}}}});}
return Ok({if c.truth(B(c.eq(v_value_60.get(),D(3.0)))){S("Low")}else{{if c.truth(B(c.eq(v_value_60.get(),D(1.0)))){S("Medium")}else{{if c.truth(B(c.eq(v_value_60.get(),D(2.0)))){S("High")}else{Null}}}}}});
}
Ok(U)
}
// PulsarHidClient_encodeLiftOffDistance @ 203
fn v_PulsarHidClient_encodeLiftOffDistance_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_62=Cell::new(U);
store(&v_level_62,arg(args,0));
{

if c.truth(B(!c.truth(c.method(this,S("isNordicReceiver"),&[])?))){return Ok(c.get(c.obj(&[(S("Low"),D(3.0)),
(S("Medium"),D(1.0)),
(S("High"),D(2.0))]),v_level_62.get())?);}
if c.truth(B(c.eq(v_level_62.get(),S("Low")))){return Err(c.new_(c.global("Error"),&[S("This Pulsar receiver supports 1 mm and 2 mm lift-off.")])?);}
return Ok({if c.truth(B(c.eq(v_level_62.get(),S("Medium")))){D(1.0)}else{D(2.0)}});
}
Ok(U)
}
// callback @ 220
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_flash_64=caps[0];
let v_mappings_66=caps[1];
let v_name_68=Cell::new(U);
let v_index_69=Cell::new(U);
store(&v_name_68,arg(args,0));
store(&v_index_69,arg(args,1));
{
let v_offset_70=Cell::new(U);
store(&v_offset_70,c.add(c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("keyFunction"))?,D(c.num(v_index_69.get())*c.num(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?))));
let _={let obj=c.val(v_mappings_66);let key=v_name_68.get();c.set(obj,key,{if c.truth(B(c.cmp(c.get(c.val(v_flash_64),S("length"))?,c.add(v_offset_70.get(),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?))>=0.0)){c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionKeyFunctionLabel")?,U,&[c.method(c.val(v_flash_64),S("slice"),&[v_offset_70.get(),c.add(v_offset_70.get(),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?)])?])?}else{S("Custom")}})?};
}
Ok(U)
}
// PulsarHidClient_decodeButtonMappings @ 216
fn v_PulsarHidClient_decodeButtonMappings_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_flash_64=c.slot(U);
let v_rightFlank_65=Cell::new(U);
c.assign(v_flash_64,arg(args,0));
store(&v_rightFlank_65,arg(args,1));
{
let v_mappings_66=c.slot(U);
if c.truth(B(!c.truth(v_rightFlank_65.get()))){return Ok(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeButtonMappings")?,U,&[c.val(v_flash_64)])?);}
c.assign(v_mappings_66,c.obj(&[]));
let _=c.method(c.load("m_drivers_pulsar_pulsar_hid",super::m_drivers_pulsar_pulsar_hid::init,"PULSAR_NORDIC_BUTTONS")?,S("forEach"),&[c.func(v_callback_67,false,Some(this),&[v_flash_64,v_mappings_66])])?;
return Ok(c.val(v_mappings_66));
}
Ok(U)
}
// callback @ 234
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encoded_74=caps[0];
let v_pollingRateHz_72=caps[1];


{
let v_confirmed_76=Cell::new(U);
let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("reportRate"))?,c.val(v_encoded_74)])?)?;
store(&v_confirmed_76,c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarDecodePollingRate")?,U,&[c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("reportRate"))?,D(2.0)])?)?,D(0.0))?])?);
if c.truth(B(!c.eq(v_confirmed_76.get(),c.val(v_pollingRateHz_72)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_76.get(),S(" Hz instead of "),c.val(v_pollingRateHz_72),S(" Hz.")])])?);}
return Ok(v_confirmed_76.get());
}
Ok(U)
}
// PulsarHidClient_setPollingRate @ 228
fn v_PulsarHidClient_setPollingRate_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_72=c.slot(U);
c.assign(v_pollingRateHz_72,arg(args,0));
{
let v_info_73=Cell::new(U);
let v_encoded_74=c.slot(U);
store(&v_info_73,{let left=c.get(this,S("deviceInfo"))?;if left.nil(){c.wait(c.method(this,S("readDeviceInfo"),&[])?)?}else{left}});
if c.truth(B(c.cmp(c.val(v_pollingRateHz_72),c.get(v_info_73.get(),S("maximumPollingRateHz"))?)>0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This connection supports at most "),c.get(v_info_73.get(),S("maximumPollingRateHz"))?,S(" Hz.")])])?);
}}
c.assign(v_encoded_74,c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarEncodePollingRate")?,U,&[c.val(v_pollingRateHz_72)])?);
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_75,true,Some(this),&[v_encoded_74,v_pollingRateHz_72])])?)?);
}
Ok(U)
}
// callback @ 245
fn v_callback_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_78=caps[0];


{
let v_currentDpi_80=Cell::new(U);
let v_address_81=Cell::new(U);
let v_confirmed_82=Cell::new(U);
store(&v_currentDpi_80,{let left=c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("currentDpi"))?,D(2.0)])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_address_81,c.add(c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("dpiValues"))?,D(c.num(c.method(c.global("Math"),S("min"),&[v_currentDpi_80.get(),D(7.0)])?)*c.num(D(4.0)))));
let _=c.wait(c.method(this,S("writeFlash"),&[v_address_81.get(),c.method(this,S("encodeDpi"),&[c.val(v_dpi_78)])?])?)?;
store(&v_confirmed_82,c.method(this,S("decodeDpi"),&[c.wait(c.method(this,S("readFlash"),&[v_address_81.get(),D(4.0)])?)?])?);
if c.truth(B(!c.eq(v_confirmed_82.get(),c.val(v_dpi_78)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_confirmed_82.get();if left.nil(){S("an unknown DPI")}else{left}},S(" instead of "),c.val(v_dpi_78),S(" DPI.")])])?);}
return Ok(v_confirmed_82.get());
}
Ok(U)
}
// PulsarHidClient_setDpi @ 242
fn v_PulsarHidClient_setDpi_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_78=c.slot(U);
c.assign(v_dpi_78,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.method(this,S("getDpiOptions"),&[])?,S("includes"),&[c.val(v_dpi_78)])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.val(v_dpi_78),S(" DPI is not supported by this Pulsar sensor.")])])?);}
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_79,true,Some(this),&[v_dpi_78])])?)?);
}
Ok(U)
}
// callback @ 257
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encoded_85=caps[0];
let v_liftOffDistance_84=caps[1];


{
let v_confirmedValue_87=Cell::new(U);
let v_confirmed_88=Cell::new(U);
let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("liftOffDistance"))?,c.val(v_encoded_85)])?)?;
store(&v_confirmedValue_87,c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("liftOffDistance"))?,D(2.0)])?)?,D(0.0))?);
store(&v_confirmed_88,c.method(this,S("decodeLiftOffDistance"),&[v_confirmedValue_87.get()])?);
if c.truth(B(!c.eq(v_confirmed_88.get(),c.val(v_liftOffDistance_84)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_confirmed_88.get();if left.nil(){S("an unknown LOD")}else{left}},S(" instead of "),c.val(v_liftOffDistance_84),S(".")])])?);}
return Ok(v_confirmed_88.get());
}
Ok(U)
}
// PulsarHidClient_setLiftOffDistance @ 255
fn v_PulsarHidClient_setLiftOffDistance_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_liftOffDistance_84=c.slot(U);
c.assign(v_liftOffDistance_84,arg(args,0));
{
let v_encoded_85=c.slot(U);
c.assign(v_encoded_85,c.method(this,S("encodeLiftOffDistance"),&[c.val(v_liftOffDistance_84)])?);
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_86,true,Some(this),&[v_encoded_85,v_liftOffDistance_84])])?)?);
}
Ok(U)
}
// callback @ 271
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_90=caps[0];


{
let v_current_93=Cell::new(U);
let v_payload_94=Cell::new(U);
let v_confirmed_95=Cell::new(U);
store(&v_current_93,c.wait(c.method(this,S("readDongleLed"),&[])?)?);
store(&v_payload_94,c.new_(c.global("Uint8Array"),&[D(10.0)])?);
let _={let obj=v_payload_94.get();let key=D(0.0);c.set(obj,key,{if c.truth(c.val(v_enabled_90)){D(1.0)}else{D(0.0)}})?};
let _=c.method(v_payload_94.get(),S("set"),&[c.method(c.get(v_current_93.get(),S("colors"))?,S("flat"),&[])?,D(1.0)])?;
let _=c.method(this,S("assertAccepted"),&[c.wait(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_COMMAND")?,S("setDongleRgb"))?,v_payload_94.get()])?)?,S("dongle LED write")])?;
store(&v_confirmed_95,c.wait(c.method(this,S("readDongleLed"),&[])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_95.get(),S("enabled"))?,c.val(v_enabled_90)))){return Err(c.new_(c.global("Error"),&[S("The receiver did not confirm the requested LED state.")])?);}
return Ok(c.get(v_confirmed_95.get(),S("enabled"))?);
}
Ok(U)
}
// PulsarHidClient_setDongleLed @ 266
fn v_PulsarHidClient_setDongleLed_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_90=c.slot(U);
c.assign(v_enabled_90,arg(args,0));
{
let v_info_91=Cell::new(U);
store(&v_info_91,{let left=c.get(this,S("deviceInfo"))?;if left.nil(){c.wait(c.method(this,S("readDeviceInfo"),&[])?)?}else{left}});
if c.truth(B(!c.truth(c.method(c.list(&[D(0.0),D(3.0)]),S("includes"),&[c.get(v_info_91.get(),S("dongleType"))?])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Receiver LED control is not mapped for dongle type "),c.get(v_info_91.get(),S("dongleType"))?,S(".")])])?);
}}
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_92,true,Some(this),&[v_enabled_90])])?)?);
}
Ok(U)
}
// PulsarHidClient_setMotionSync @ 283
fn v_PulsarHidClient_setMotionSync_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_97=Cell::new(U);
store(&v_enabled_97,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setVerifiedBoolean"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("motionSync"))?,v_enabled_97.get(),S("Motion Sync")])?)?);
}
Ok(U)
}
// PulsarHidClient_setAngleSnapping @ 286
fn v_PulsarHidClient_setAngleSnapping_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_99=Cell::new(U);
store(&v_enabled_99,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setVerifiedBoolean"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("angleSnapping"))?,v_enabled_99.get(),S("angle snapping")])?)?);
}
Ok(U)
}
// PulsarHidClient_setRippleControl @ 289
fn v_PulsarHidClient_setRippleControl_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_101=Cell::new(U);
store(&v_enabled_101,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setVerifiedBoolean"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("rippleControl"))?,v_enabled_101.get(),S("ripple control")])?)?);
}
Ok(U)
}
// PulsarHidClient_setPerformanceMode @ 292
fn v_PulsarHidClient_setPerformanceMode_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_103=Cell::new(U);
store(&v_enabled_103,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setVerifiedBoolean"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("performanceState"))?,v_enabled_103.get(),S("performance mode")])?)?);
}
Ok(U)
}
// callback @ 296
fn v_callback_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___106=Cell::new(U);
let v_ms_107=Cell::new(U);
store(&v___106,arg(args,0));
store(&v_ms_107,arg(args,1));
Ok(v_ms_107.get())
}
// PulsarHidClient_getDebounceOptions @ 295
fn v_PulsarHidClient_getDebounceOptions_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(16.0))]),c.func(v_callback_105,false,Some(this),&[])])?);
}
Ok(U)
}
// PulsarHidClient_setDebounceTime @ 298
fn v_PulsarHidClient_setDebounceTime_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_debounceMs_109=Cell::new(U);
store(&v_debounceMs_109,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_debounceMs_109.get()])?));if !c.truth(left){B(c.cmp(v_debounceMs_109.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_debounceMs_109.get(),D(15.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("This Pulsar model supports a debounce time from 0 to 15 ms.")])?);
}}
return Ok(c.wait(c.method(this,S("setVerifiedByte"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("debounceTime"))?,v_debounceMs_109.get(),S("debounce time")])?)?);
}
Ok(U)
}
// callback @ 308
fn v_callback_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_111=caps[0];


{
let v_sleepConfirmed_113=Cell::new(U);
let v_performanceConfirmed_114=Cell::new(U);
if c.truth(c.method(this,S("isNordicReceiver"),&[])?){{
let v_confirmed_115=Cell::new(U);
let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("performanceTime"))?,c.val(v_timeout_111)])?)?;
store(&v_confirmed_115,c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("performanceTime"))?,D(2.0)])?)?,D(0.0))?);
if c.truth(B(!c.eq(v_confirmed_115.get(),c.val(v_timeout_111)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the requested sleep timeout.")])?);}
return Ok(v_confirmed_115.get());
}}
let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("sleepTime"))?,c.val(v_timeout_111)])?)?;
let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("performanceTime"))?,c.val(v_timeout_111)])?)?;
store(&v_sleepConfirmed_113,c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("sleepTime"))?,D(2.0)])?)?,D(0.0))?);
store(&v_performanceConfirmed_114,c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("performanceTime"))?,D(2.0)])?)?,D(0.0))?);
if c.truth({let left=B(!c.eq(v_sleepConfirmed_113.get(),c.val(v_timeout_111)));if !c.truth(left){B(!c.eq(v_performanceConfirmed_114.get(),c.val(v_timeout_111)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the requested sleep timeout.")])?);
}}
return Ok(v_sleepConfirmed_113.get());
}
Ok(U)
}
// PulsarHidClient_setSleepTimeout @ 304
fn v_PulsarHidClient_setSleepTimeout_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_timeout_111=c.slot(U);
c.assign(v_timeout_111,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.list(&[D(1.0),D(3.0),D(6.0),D(12.0),D(30.0),D(60.0),D(180.0)]),S("includes"),&[c.val(v_timeout_111)])?))){{

return Err(c.new_(c.global("Error"),&[S("Unsupported Pulsar sleep timeout.")])?);
}}
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_112,true,Some(this),&[v_timeout_111])])?)?);
}
Ok(U)
}
// callback @ 337
fn v_callback_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_123=Cell::new(U);
let v_length_124=Cell::new(U);
store(&v_address_123,arg(args,0));
store(&v_length_124,arg(args,1));
Ok(c.method(this,S("readFlash"),&[v_address_123.get(),v_length_124.get()])?)
}
// callback @ 337
fn v_callback_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_126=Cell::new(U);
let v_data_127=Cell::new(U);
store(&v_address_126,arg(args,0));
store(&v_data_127,arg(args,1));
Ok(c.method(this,S("writeFlash"),&[v_address_126.get(),v_data_127.get()])?)
}
// callback @ 337
fn v_callback_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_117=caps[0];
let v_action_118=caps[1];
let v_rightFlank_120=caps[2];


Ok(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionRemapButton")?,U,&[c.func(v_callback_122,false,Some(this),&[]),c.func(v_callback_125,false,Some(this),&[]),c.val(v_button_117),c.val(v_action_118),{if c.truth(c.val(v_rightFlank_120)){c.obj(&[(S("buttons"),c.get(c.load("m_drivers_pulsar_pulsar_hid",super::m_drivers_pulsar_pulsar_hid::init,"PULSAR_NORDIC_BUTTONS")?,S("length"))?),
(S("names"),c.load("m_drivers_pulsar_pulsar_hid",super::m_drivers_pulsar_pulsar_hid::init,"PULSAR_NORDIC_BUTTONS")?),
(S("actions"),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_SHARED_BUTTON_OPTIONS")?)])}else{c.obj(&[(S("actions"),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_SHARED_BUTTON_OPTIONS")?)])}}])?)
}
// PulsarHidClient_setButtonMapping @ 334
fn v_PulsarHidClient_setButtonMapping_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_117=c.slot(U);
let v_action_118=c.slot(U);
c.assign(v_button_117,arg(args,0));
c.assign(v_action_118,arg(args,1));
{
let v_info_119=Cell::new(U);
let v_rightFlank_120=c.slot(U);
store(&v_info_119,{let left=c.get(this,S("deviceInfo"))?;if left.nil(){c.wait(c.method(this,S("readDeviceInfo"),&[])?)?}else{left}});
c.assign(v_rightFlank_120,{let left=B(c.eq(c.get(v_info_119.get(),S("cid"))?,D(6.0)));if c.truth(left){c.method(c.load("m_drivers_pulsar_model_names",super::m_drivers_pulsar_model_names::init,"PULSAR_NORDIC_RIGHT_FLANK_MIDS")?,S("has"),&[c.get(v_info_119.get(),S("mid"))?])?}else{left}});
let _=c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_121,false,Some(this),&[v_button_117,v_action_118,v_rightFlank_120])])?)?;
}
Ok(U)
}
// PulsarHidClient_close @ 341
fn v_PulsarHidClient_close_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("reportListener");c.set(obj,key,Null)?};
let _='v_opt_129: {{let recv=c.get(this,S("responseWaiter"))?;if recv.nil(){break 'v_opt_129 U;}c.method(recv,S("reject"),&[c.new_(c.global("Error"),&[S("The Pulsar device was closed.")])?])?}};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 355
fn v_callback_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// PulsarHidClient_withDeviceControl @ 349
fn v_PulsarHidClient_withDeviceControl_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_131=Cell::new(U);
store(&v_operation_131,arg(args,0));
{

let _=c.wait(c.method(this,S("setDeviceOnline"),&[B(true)])?)?;
{let result=(||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.call(v_operation_131.get(),U,&[])?)?));
}Ok(Flow::Next)})();{

let _=c.wait(c.method(c.method(this,S("setDeviceOnline"),&[B(false)])?,S("catch"),&[c.func(v_callback_132,false,Some(this),&[])])?)?;
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 368
fn v_callback_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_140=Cell::new(U);
store(&v_resolve_140,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_140.get(),D(10.0)])?)
}
// PulsarHidClient_setDeviceOnline @ 358
fn v_PulsarHidClient_setDeviceOnline_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_134=Cell::new(U);
store(&v_enabled_134,arg(args,0));
{
let v_response_135=Cell::new(U);
store(&v_response_135,Null);
{let v_attempt_137=Cell::new(U);store(&v_attempt_137,D(0.0));'v_loop_136: while c.truth(B(c.cmp(v_attempt_137.get(),D(20.0))<0.0)){c.step()?;'v_loop_136_next: {{
let v_packet_138=Cell::new(U);
store(&v_packet_138,c.method(this,S("createPacket"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_COMMAND")?,S("deviceOnline"))?])?);
let _={let obj=v_packet_138.get();let key=D(5.0);c.set(obj,key,{if c.truth(v_enabled_134.get()){D(1.0)}else{D(0.0)}})?};
let _={let obj=v_packet_138.get();let key=D(15.0);c.set(obj,key,c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarPacketChecksum")?,U,&[v_packet_138.get()])?)?};
let _={store(&v_response_135,c.wait(c.method(this,S("exchange"),&[v_packet_138.get()])?)?)};
let _=c.method(this,S("assertAccepted"),&[v_response_135.get(),{if c.truth(v_enabled_134.get()){S("host-control entry")}else{S("host-control exit")}}])?;
if c.truth(B(!c.eq(c.get(v_response_135.get(),D(9.0))?,D(1.0)))){break 'v_loop_136;}
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_139,false,Some(this),&[])])?)?;
}}let _={let old=v_attempt_137.get();let new=c.add(old,D(1.0));store(&v_attempt_137,new);new};}}
if c.truth({let left=B(!c.truth(v_response_135.get()));if !c.truth(left){B(c.eq(c.get(v_response_135.get(),D(9.0))?,D(1.0)))}else{left}}){return Err(c.new_(c.global("Error"),&[S("The Pulsar receiver stayed busy.")])?);}
if c.truth({let left=v_enabled_134.get();if c.truth(left){B(!c.eq(c.get(v_response_135.get(),D(5.0))?,D(1.0)))}else{left}}){return Err(c.new_(c.global("Error"),&[S("The Pulsar mouse is offline. Move it or click a button, then retry.")])?);}
}
Ok(U)
}
// PulsarHidClient_readFlash @ 375
fn v_PulsarHidClient_readFlash_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_142=Cell::new(U);
let v_length_143=Cell::new(U);
store(&v_address_142,arg(args,0));
store(&v_length_143,arg(args,1));
{
let v_result_144=Cell::new(U);
store(&v_result_144,c.new_(c.global("Uint8Array"),&[v_length_143.get()])?);
{let v_offset_146=Cell::new(U);store(&v_offset_146,D(0.0));'v_loop_145: while c.truth(B(c.cmp(v_offset_146.get(),v_length_143.get())<0.0)){c.step()?;'v_loop_145_next: {{
let v_count_147=Cell::new(U);
let v_packet_148=Cell::new(U);
let v_currentAddress_149=Cell::new(U);
let v_response_150=Cell::new(U);
store(&v_count_147,c.method(c.global("Math"),S("min"),&[D(10.0),D(c.num(v_length_143.get())-c.num(v_offset_146.get()))])?);
store(&v_packet_148,c.method(this,S("createPacket"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_COMMAND")?,S("readFlashData"))?])?);
store(&v_currentAddress_149,c.add(v_address_142.get(),v_offset_146.get()));
let _={let obj=v_packet_148.get();let key=D(2.0);c.set(obj,key,D((c.int(v_currentAddress_149.get())>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=v_packet_148.get();let key=D(3.0);c.set(obj,key,D((c.int(v_currentAddress_149.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_packet_148.get();let key=D(4.0);c.set(obj,key,v_count_147.get())?};
let _={let obj=v_packet_148.get();let key=D(15.0);c.set(obj,key,c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarPacketChecksum")?,U,&[v_packet_148.get()])?)?};
store(&v_response_150,c.wait(c.method(this,S("exchange"),&[v_packet_148.get()])?)?);
let _=c.method(this,S("assertAccepted"),&[v_response_150.get(),S("configuration read")])?;
let _=c.method(v_result_144.get(),S("set"),&[c.method(v_response_150.get(),S("slice"),&[D(5.0),c.add(D(5.0),v_count_147.get())])?,v_offset_146.get()])?;
}}let _={let old=v_offset_146.get();let new=c.add(old,D(10.0));store(&v_offset_146,new);new};}}
return Ok(v_result_144.get());
}
Ok(U)
}
// PulsarHidClient_readDongleLed @ 391
fn v_PulsarHidClient_readDongleLed_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_152=Cell::new(U);
store(&v_response_152,c.wait(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_COMMAND")?,S("getDongleRgb"))?])?)?);
let _=c.method(this,S("assertAccepted"),&[v_response_152.get(),S("dongle LED read")])?;
return Ok(c.obj(&[(S("enabled"),B(!c.eq(c.get(v_response_152.get(),D(5.0))?,D(0.0)))),
(S("colors"),c.list(&[c.list(&{let mut v_v_153=Vec::new();v_v_153.extend(c.items(c.method(v_response_152.get(),S("slice"),&[D(6.0),D(9.0)])?)?);v_v_153}),c.list(&{let mut v_v_154=Vec::new();v_v_154.extend(c.items(c.method(v_response_152.get(),S("slice"),&[D(9.0),D(12.0)])?)?);v_v_154}),c.list(&{let mut v_v_155=Vec::new();v_v_155.extend(c.items(c.method(v_response_152.get(),S("slice"),&[D(12.0),D(15.0)])?)?);v_v_155})]))]));
}
Ok(U)
}
// PulsarHidClient_writeCheckedByte @ 403
fn v_PulsarHidClient_writeCheckedByte_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_157=Cell::new(U);
let v_value_158=Cell::new(U);
store(&v_address_157,arg(args,0));
store(&v_value_158,arg(args,1));
{

let _=c.wait(c.method(this,S("writeFlash"),&[v_address_157.get(),c.new_(c.global("Uint8Array"),&[c.list(&[v_value_158.get(),D((c.int(D(c.num(D(85.0))-c.num(v_value_158.get())))&c.int(D(255.0)))as f64)])])?])?)?;
}
Ok(U)
}
// callback @ 407
fn v_callback_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_160=caps[0];
let v_value_161=caps[1];
let v_label_162=caps[2];


{
let v_confirmed_164=Cell::new(U);
let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.val(v_address_160),c.val(v_value_161)])?)?;
store(&v_confirmed_164,c.get(c.wait(c.method(this,S("readFlash"),&[c.val(v_address_160),D(2.0)])?)?,D(0.0))?);
if c.truth(B(!c.eq(v_confirmed_164.get(),c.val(v_value_161)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm the requested "),c.val(v_label_162),S(".")])])?);}
return Ok(v_confirmed_164.get());
}
Ok(U)
}
// PulsarHidClient_setVerifiedByte @ 406
fn v_PulsarHidClient_setVerifiedByte_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_160=c.slot(U);
let v_value_161=c.slot(U);
let v_label_162=c.slot(U);
c.assign(v_address_160,arg(args,0));
c.assign(v_value_161,arg(args,1));
c.assign(v_label_162,arg(args,2));
{

return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_163,true,Some(this),&[v_address_160,v_value_161,v_label_162])])?)?);
}
Ok(U)
}
// PulsarHidClient_setVerifiedBoolean @ 415
fn v_PulsarHidClient_setVerifiedBoolean_165(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_166=Cell::new(U);
let v_enabled_167=Cell::new(U);
let v_label_168=Cell::new(U);
store(&v_address_166,arg(args,0));
store(&v_enabled_167,arg(args,1));
store(&v_label_168,arg(args,2));
{

return Ok(B(c.eq(c.wait(c.method(this,S("setVerifiedByte"),&[v_address_166.get(),{if c.truth(v_enabled_167.get()){D(1.0)}else{D(0.0)}},v_label_168.get()])?)?,D(1.0))));
}
Ok(U)
}
// PulsarHidClient_writeFlash @ 418
fn v_PulsarHidClient_writeFlash_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_170=Cell::new(U);
let v_data_171=Cell::new(U);
store(&v_address_170,arg(args,0));
store(&v_data_171,arg(args,1));
{

{let v_offset_173=Cell::new(U);store(&v_offset_173,D(0.0));'v_loop_172: while c.truth(B(c.cmp(v_offset_173.get(),c.get(v_data_171.get(),S("length"))?)<0.0)){c.step()?;'v_loop_172_next: {{
let v_chunk_174=Cell::new(U);
let v_packet_175=Cell::new(U);
let v_currentAddress_176=Cell::new(U);
store(&v_chunk_174,c.method(v_data_171.get(),S("slice"),&[v_offset_173.get(),c.add(v_offset_173.get(),D(10.0))])?);
store(&v_packet_175,c.method(this,S("createPacket"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_COMMAND")?,S("writeFlashData"))?])?);
store(&v_currentAddress_176,c.add(v_address_170.get(),v_offset_173.get()));
let _={let obj=v_packet_175.get();let key=D(2.0);c.set(obj,key,D((c.int(v_currentAddress_176.get())>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=v_packet_175.get();let key=D(3.0);c.set(obj,key,D((c.int(v_currentAddress_176.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_packet_175.get();let key=D(4.0);c.set(obj,key,c.get(v_chunk_174.get(),S("length"))?)?};
let _=c.method(v_packet_175.get(),S("set"),&[v_chunk_174.get(),D(5.0)])?;
let _={let obj=v_packet_175.get();let key=D(15.0);c.set(obj,key,c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarPacketChecksum")?,U,&[v_packet_175.get()])?)?};
let _=c.method(this,S("assertAccepted"),&[c.wait(c.method(this,S("exchange"),&[v_packet_175.get()])?)?,S("configuration write")])?;
}}let _={let old=v_offset_173.get();let new=c.add(old,D(10.0));store(&v_offset_173,new);new};}}
}
Ok(U)
}
// PulsarHidClient_query @ 431
fn v_PulsarHidClient_query_177(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_178=Cell::new(U);
let v_parameters_179=Cell::new(U);
store(&v_command_178,arg(args,0));
let v_v_180=arg(args,1);store(&v_parameters_179,if v_v_180.undef(){c.new_(c.global("Uint8Array"),&[])?}else{v_v_180});
{
let v_packet_181=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_parameters_179.get(),S("length"))?,D(10.0))>0.0)){return Err(c.new_(c.global("Error"),&[S("Pulsar queries support at most 10 parameter bytes.")])?);}
store(&v_packet_181,c.method(this,S("createPacket"),&[v_command_178.get()])?);
let _={let obj=v_packet_181.get();let key=D(4.0);c.set(obj,key,c.get(v_parameters_179.get(),S("length"))?)?};
let _=c.method(v_packet_181.get(),S("set"),&[v_parameters_179.get(),D(5.0)])?;
let _={let obj=v_packet_181.get();let key=D(15.0);c.set(obj,key,c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarPacketChecksum")?,U,&[v_packet_181.get()])?)?};
return Ok(c.wait(c.method(this,S("exchange"),&[v_packet_181.get()])?)?);
}
Ok(U)
}
// callback @ 448
fn v_callback_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_184=caps[0];
let v_reject_190=caps[1];


{

let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _=c.call(c.val(v_reject_190),U,&[c.new_(c.global("Error"),&[c.concat(&[S("The Pulsar mouse did not answer command 0x"),c.method(c.method(c.val(v_command_184),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(".")])])?])?;
}
Ok(U)
}
// callback @ 454
fn v_callback_192(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_185=caps[0];
let v_resolve_189=caps[1];
let v_bytes_193=Cell::new(U);
store(&v_bytes_193,arg(args,0));
{

let _=c.method(c.global("window"),S("clearTimeout"),&[c.val(v_timeout_185)])?;
let _=c.call(c.val(v_resolve_189),U,&[v_bytes_193.get()])?;
}
Ok(U)
}
// callback @ 458
fn v_callback_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_185=caps[0];
let v_reject_190=caps[1];
let v_reason_195=Cell::new(U);
store(&v_reason_195,arg(args,0));
{

let _=c.method(c.global("window"),S("clearTimeout"),&[c.val(v_timeout_185)])?;
let _=c.call(c.val(v_reject_190),U,&[v_reason_195.get()])?;
}
Ok(U)
}
// callback @ 446
fn v_callback_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rejectResponse_186=caps[0];
let v_command_184=caps[1];
let v_timeout_185=caps[2];
let v_resolve_189=c.slot(U);
let v_reject_190=c.slot(U);
c.assign(v_resolve_189,arg(args,0));
c.assign(v_reject_190,arg(args,1));
{

let _={c.assign(v_rejectResponse_186,c.val(v_reject_190))};
let _={c.assign(v_timeout_185,c.method(c.global("window"),S("setTimeout"),&[c.func(v_callback_191,false,Some(this),&[v_command_184,v_reject_190]),D(1200.0)])?)};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,c.obj(&[(S("command"),c.val(v_command_184)),
(S("resolve"),c.func(v_callback_192,false,Some(this),&[v_timeout_185,v_resolve_189])),
(S("reject"),c.func(v_callback_194,false,Some(this),&[v_timeout_185,v_reject_190]))]))?};
}
Ok(U)
}
// callback @ 464
fn v_callback_196(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// PulsarHidClient_exchange @ 440
fn v_PulsarHidClient_exchange_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_183=Cell::new(U);
store(&v_packet_183,arg(args,0));
{
let v_command_184=c.slot(U);
let v_timeout_185=c.slot(U);
let v_rejectResponse_186=c.slot(U);
let v_response_187=Cell::new(U);
if c.truth(c.get(this,S("responseWaiter"))?){return Err(c.new_(c.global("Error"),&[S("Another Pulsar request is already in progress.")])?);}
c.assign(v_command_184,c.get(v_packet_183.get(),D(0.0))?);
c.assign(v_timeout_185,D(0.0));
c.assign(v_rejectResponse_186,Null);
store(&v_response_187,c.new_(c.global("Promise"),&[c.func(v_callback_188,false,Some(this),&[v_rejectResponse_186,v_command_184,v_timeout_185])])?);
let _={let _=c.method(v_response_187.get(),S("catch"),&[c.func(v_callback_196,false,Some(this),&[])])?;U};
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("sendPacket"),&[v_packet_183.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_197=Cell::new(U);store(&v_error_197,caught);{
let v_detail_198=Cell::new(U);
store(&v_detail_198,{if c.truth(B(c.is_a(v_error_197.get(),c.global("Error")))){c.get(v_error_197.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_197.get()])?}});
let _='v_opt_199: {c.call({let optional=c.val(v_rejectResponse_186);if optional.nil(){break 'v_opt_199 U;}optional},U,&[c.new_(c.global("Error"),&[c.concat(&[S("Chrome could not write Pulsar report 8. "),v_detail_198.get(),S("")])])?])?};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(c.wait(v_response_187.get())?);
}
Ok(U)
}
// PulsarHidClient_sendPacket @ 475
fn v_PulsarHidClient_sendPacket_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_201=Cell::new(U);
store(&v_packet_201,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_CONFIG_REPORT_ID")?,v_packet_201.get()])?)?;
}
Ok(U)
}
// PulsarHidClient_createPacket @ 478
fn v_PulsarHidClient_createPacket_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_203=Cell::new(U);
store(&v_command_203,arg(args,0));
{
let v_packet_204=Cell::new(U);
store(&v_packet_204,c.new_(c.global("Uint8Array"),&[c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_CONFIG_PACKET_LENGTH")?])?);
let _={let obj=v_packet_204.get();let key=D(0.0);c.set(obj,key,v_command_203.get())?};
return Ok(v_packet_204.get());
}
Ok(U)
}
// PulsarHidClient_decodeVersion @ 483
fn v_PulsarHidClient_decodeVersion_205(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_206=Cell::new(U);
let v_response_207=Cell::new(U);
store(&v_label_206,arg(args,0));
store(&v_response_207,arg(args,1));
{

let _=c.method(this,S("assertAccepted"),&[v_response_207.get(),c.concat(&[S(""),c.method(v_label_206.get(),S("toLowerCase"),&[])?,S(" firmware read")])])?;
return Ok(c.concat(&[S(""),v_label_206.get(),S(" v"),{let left=c.get(v_response_207.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}},S("."),c.method(c.method({let left=c.get(v_response_207.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}},S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));
}
Ok(U)
}
// PulsarHidClient_decodeVersionOptional @ 487
fn v_PulsarHidClient_decodeVersionOptional_208(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_209=Cell::new(U);
let v_response_210=Cell::new(U);
store(&v_label_209,arg(args,0));
store(&v_response_210,arg(args,1));
{

if c.truth({let left=B(!c.truth(v_response_210.get()));if !c.truth(left){B(!c.eq(c.get(v_response_210.get(),D(1.0))?,D(0.0)))}else{left}}){return Ok(Null);}
return Ok(c.method(this,S("decodeVersion"),&[v_label_209.get(),v_response_210.get()])?);
}
Ok(U)
}
// PulsarHidClient_assertAccepted @ 492
fn v_PulsarHidClient_assertAccepted_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_212=Cell::new(U);
let v_operation_213=Cell::new(U);
store(&v_response_212,arg(args,0));
store(&v_operation_213,arg(args,1));
{

if c.truth(B(!c.eq(c.get(v_response_212.get(),D(1.0))?,D(0.0)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Pulsar receiver rejected the "),v_operation_213.get(),S(" (status "),c.get(v_response_212.get(),D(1.0))?,S(").")])])?);}
}
Ok(U)
}
// callback @ 46
fn v_callback_215(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_216=Cell::new(U);
store(&v_event_216,arg(args,0));
{
let v_bytes_217=Cell::new(U);
store(&v_bytes_217,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_216.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_216.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_216.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_216.get(),S("data"))?,S("byteLength"))?)])?])?);
let _='v_opt_218: {{let recv=this;let meth={let optional=c.get(recv,S("reportListener"))?;if optional.nil(){break 'v_opt_218 U;}optional};c.call(meth,recv,&[c.obj(&[(S("timestamp"),c.method(c.global("Date"),S("now"),&[])?),
(S("reportId"),c.get(v_event_216.get(),S("reportId"))?),
(S("bytes"),c.list(&{let mut v_v_219=Vec::new();v_v_219.extend(c.items(v_bytes_217.get())?);v_v_219}))])])?}};
if c.truth({let left=B(c.eq(c.get(v_event_216.get(),S("reportId"))?,c.get(this,S("responseReportId"))?));if c.truth(left){B(c.eq(c.get(v_bytes_217.get(),D(0.0))?,'v_opt_220: {c.get({let optional=c.get(this,S("responseWaiter"))?;if optional.nil(){break 'v_opt_220 U;}optional},S("command"))?}))}else{left}}){{
let v_waiter_221=Cell::new(U);
store(&v_waiter_221,c.get(this,S("responseWaiter"))?);
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_221.get(),S("resolve"),&[v_bytes_217.get()])?;
}}
}
Ok(U)
}
// PulsarHidClient_fields @ 0
fn v_PulsarHidClient_fields_214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("deviceInfo");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastFlash");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("reportListener");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_215,false,Some(this),&[]))?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("responseReportId");c.set(obj,key,c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_CONFIG_REPORT_ID")?)?};
}
Ok(U)
}
