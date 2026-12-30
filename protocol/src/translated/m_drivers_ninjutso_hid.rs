// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/ninjutso/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_ninjutso_hid","hasFeatureReport",c.func(v_hasFeatureReport_1,false,None,&[]));
c.define("m_drivers_ninjutso_hid","delay",c.func(v_delay_8,false,None,&[]));
c.define("m_drivers_ninjutso_hid","buffer",c.func(v_buffer_12,false,None,&[]));
c.define("m_drivers_ninjutso_hid","CURRENT_IDS",c.new_(c.global("Set"),&[c.list(&{let mut v_v_14=Vec::new();v_v_14.extend(c.items(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_MOUSE_PRODUCT_IDS")?)?);v_v_14.extend(c.items(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_RECEIVER_PRODUCT_IDS")?)?);v_v_14})])?);
c.define("m_drivers_ninjutso_hid","LEGACY_IDS",c.new_(c.global("Set"),&[c.list(&{let mut v_v_15=Vec::new();v_v_15.extend(c.items(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_MOUSE_PRODUCT_IDS")?)?);v_v_15.extend(c.items(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_RECEIVER_PRODUCT_IDS")?)?);v_v_15})])?);
c.define("m_drivers_ninjutso_hid","CURRENT_RECEIVERS",c.new_(c.global("Set"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_RECEIVER_PRODUCT_IDS")?])?);
c.define("m_drivers_ninjutso_hid","LEGACY_RECEIVERS",c.new_(c.global("Set"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_RECEIVER_PRODUCT_IDS")?])?);
c.define("m_drivers_ninjutso_hid","SORA_V3_IDS",c.new_(c.global("Set"),&[c.list(&[D(57360.0),D(60162.0)])])?);
c.define("m_drivers_ninjutso_hid","SORA_V2_3950_IDS",c.new_(c.global("Set"),&[c.list(&[D(44564.0),D(44565.0),D(44566.0)])])?);
c.define("m_drivers_ninjutso_hid","LEGACY_HIGH_RATE_RECEIVERS",c.new_(c.global("Set"),&[c.list(&[D(44684.0),D(44682.0)])])?);
c.define("m_drivers_ninjutso_hid","LOD_VALUES",c.list(&[S("Low"),S("Medium"),S("High")]));
c.define("m_drivers_ninjutso_hid","SLEEP_OPTIONS",c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(15.0))]),c.func(v_callback_16,false,Some(this),&[])])?);
c.define("m_drivers_ninjutso_hid","SYSTEM_MODES",c.list(&[S("High Speed"),S("Competitive"),S("Ultra")]));
c.define("m_drivers_ninjutso_hid","SLAM_CLICK_LEVELS",c.list(&[S("Low"),S("Medium"),S("High")]));
c.define("m_drivers_ninjutso_hid","RESPONSE_DELAY_MS",D(30.0));
c.define("m_drivers_ninjutso_hid","RETRY_DELAY_MS",D(60.0));
c.define("m_drivers_ninjutso_hid","CONFIRM_ATTEMPTS",D(16.0));
c.define("m_drivers_ninjutso_hid","NinjutsoCommandTimeoutError",{let class=c.class("NinjutsoCommandTimeoutError",c.global("Error"),U,U,&[]);class});
c.define("m_drivers_ninjutso_hid","NinjutsoHidClient",{let class=c.class("NinjutsoHidClient",U,c.func(v_NinjutsoHidClient_fields_299,false,None,&[]),c.func(v_NinjutsoHidClient_constructor_19,false,None,&[]),&[(true,false,"isSupported",c.func(v_NinjutsoHidClient_isSupported_21,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_NinjutsoHidClient_pollIntervalMs_23,false,None,&[])),
(false,false,"open",c.func(v_NinjutsoHidClient_open_24,true,None,&[])),
(false,false,"close",c.func(v_NinjutsoHidClient_close_25,true,None,&[])),
(false,false,"startNotifications",c.func(v_NinjutsoHidClient_startNotifications_26,true,None,&[])),
(false,false,"isLegacy",c.func(v_NinjutsoHidClient_isLegacy_28,false,None,&[])),
(false,false,"isWireless",c.func(v_NinjutsoHidClient_isWireless_29,false,None,&[])),
(false,false,"displayName",c.func(v_NinjutsoHidClient_displayName_30,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_NinjutsoHidClient_getDpiOptions_33,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_NinjutsoHidClient_getSupportedPollingRates_40,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_NinjutsoHidClient_getSleepOptions_42,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_NinjutsoHidClient_getDebounceMaxMs_43,false,None,&[])),
(false,false,"readStatus",c.func(v_NinjutsoHidClient_readStatus_44,true,None,&[])),
(false,false,"setDpi",c.func(v_NinjutsoHidClient_setDpi_49,true,None,&[])),
(false,false,"setPollingRate",c.func(v_NinjutsoHidClient_setPollingRate_52,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_NinjutsoHidClient_setLiftOffDistance_57,true,None,&[])),
(false,false,"setMotionSync",c.func(v_NinjutsoHidClient_setMotionSync_64,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_NinjutsoHidClient_setSleepTimeout_69,true,None,&[])),
(false,false,"setNinjutsoSystemMode",c.func(v_NinjutsoHidClient_setNinjutsoSystemMode_73,true,None,&[])),
(false,false,"setNinjutsoHyperClick",c.func(v_NinjutsoHidClient_setNinjutsoHyperClick_80,true,None,&[])),
(false,false,"setNinjutsoOpticalEngine",c.func(v_NinjutsoHidClient_setNinjutsoOpticalEngine_82,true,None,&[])),
(false,false,"setNinjutsoSlamClick",c.func(v_NinjutsoHidClient_setNinjutsoSlamClick_86,true,None,&[])),
(false,false,"setNinjutsoActiveDpiStage",c.func(v_NinjutsoHidClient_setNinjutsoActiveDpiStage_93,true,None,&[])),
(false,false,"setLighting",c.func(v_NinjutsoHidClient_setLighting_102,true,None,&[])),
(false,false,"readCurrentStatus",c.func(v_NinjutsoHidClient_readCurrentStatus_110,true,None,&[])),
(false,false,"readLegacyStatus",c.func(v_NinjutsoHidClient_readLegacyStatus_143,true,None,&[])),
(false,false,"setCurrentDpi",c.func(v_NinjutsoHidClient_setCurrentDpi_156,true,None,&[])),
(false,false,"setLegacyDpi",c.func(v_NinjutsoHidClient_setLegacyDpi_167,true,None,&[])),
(false,false,"ensureEffectiveProductId",c.func(v_NinjutsoHidClient_ensureEffectiveProductId_189,true,None,&[])),
(false,false,"readCurrent",c.func(v_NinjutsoHidClient_readCurrent_193,true,None,&[])),
(false,false,"confirmCurrent",c.func(v_NinjutsoHidClient_confirmCurrent_205,true,None,&[])),
(false,false,"readCurrentOptional",c.func(v_NinjutsoHidClient_readCurrentOptional_209,true,None,&[])),
(false,false,"sendCurrent",c.func(v_NinjutsoHidClient_sendCurrent_214,true,None,&[])),
(false,false,"setCurrentOption",c.func(v_NinjutsoHidClient_setCurrentOption_217,true,None,&[])),
(false,false,"readCurrentLighting",c.func(v_NinjutsoHidClient_readCurrentLighting_225,true,None,&[])),
(false,false,"rgbToHex",c.func(v_NinjutsoHidClient_rgbToHex_239,false,None,&[])),
(false,false,"hexToRgb",c.func(v_NinjutsoHidClient_hexToRgb_245,false,None,&[])),
(false,false,"setControl",c.func(v_NinjutsoHidClient_setControl_249,true,None,&[])),
(false,false,"receiveLegacyReply",c.func(v_NinjutsoHidClient_receiveLegacyReply_252,true,None,&[])),
(false,false,"readLegacySettings",c.func(v_NinjutsoHidClient_readLegacySettings_256,true,None,&[])),
(false,false,"readLegacyFirmware",c.func(v_NinjutsoHidClient_readLegacyFirmware_272,true,None,&[])),
(false,false,"decodeFirmware",c.func(v_NinjutsoHidClient_decodeFirmware_281,false,None,&[])),
(false,false,"legacyRate",c.func(v_NinjutsoHidClient_legacyRate_286,false,None,&[])),
(false,false,"decodeLod",c.func(v_NinjutsoHidClient_decodeLod_288,false,None,&[])),
(false,false,"signedByte",c.func(v_NinjutsoHidClient_signedByte_290,false,None,&[])),
(false,false,"patch",c.func(v_NinjutsoHidClient_patch_292,false,None,&[])),
(false,false,"run",c.func(v_NinjutsoHidClient_run_295,true,None,&[]))]);class});
Ok(U)
}
// callback @ 683
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_3=caps[0];
let v_report_7=Cell::new(U);
store(&v_report_7,arg(args,0));
Ok(B(c.eq(c.get(v_report_7.get(),S("reportId"))?,c.val(v_reportId_3))))
}
// callback @ 683
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_3=caps[0];
let v_collection_5=Cell::new(U);
store(&v_collection_5,arg(args,0));
Ok({let left=c.method(c.get(v_collection_5.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_6,false,Some(this),&[v_reportId_3])])?;if !c.truth(left){c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"hasFeatureReport")?,U,&[c.get(v_collection_5.get(),S("children"))?,c.val(v_reportId_3)])?}else{left}})
}
// hasFeatureReport @ 682
fn v_hasFeatureReport_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_2=Cell::new(U);
let v_reportId_3=c.slot(U);
store(&v_collections_2,arg(args,0));
c.assign(v_reportId_3,arg(args,1));
{

return Ok(c.method(v_collections_2.get(),S("some"),&[c.func(v_callback_4,false,Some(this),&[v_reportId_3])])?);
}
Ok(U)
}
// callback @ 687
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_9=caps[0];
let v_resolve_11=Cell::new(U);
store(&v_resolve_11,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_11.get(),c.val(v_milliseconds_9)])?)
}
// delay @ 686
fn v_delay_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_9=c.slot(U);
c.assign(v_milliseconds_9,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_10,false,Some(this),&[v_milliseconds_9])])?);
}
Ok(U)
}
// buffer @ 689
fn v_buffer_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_13=Cell::new(U);
store(&v_payload_13,arg(args,0));
{

return Ok(c.get(c.new_(c.global("Uint8Array"),&[v_payload_13.get()])?,S("buffer"))?);
}
Ok(U)
}
// callback @ 10
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___17=Cell::new(U);
let v_index_18=Cell::new(U);
store(&v___17,arg(args,0));
store(&v_index_18,arg(args,1));
Ok(D(c.num(c.add(v_index_18.get(),D(1.0)))*c.num(D(60.0))))
}
// NinjutsoHidClient_constructor @ 29
fn v_NinjutsoHidClient_constructor_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_20=Cell::new(U);
store(&v_device_20,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_20.get())?};
}
Ok(U)
}
// NinjutsoHidClient_isSupported @ 32
fn v_NinjutsoHidClient_isSupported_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_22=Cell::new(U);
store(&v_device_22,arg(args,0));
{

if c.truth({let left=B(c.eq(c.get(v_device_22.get(),S("vendorId"))?,c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"CURRENT_IDS")?,S("has"),&[c.get(v_device_22.get(),S("productId"))?])?}else{left}}){{

return Ok(c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"hasFeatureReport")?,U,&[c.get(v_device_22.get(),S("collections"))?,c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_REPORT_ID")?])?);
}}
if c.truth({let left=B(c.eq(c.get(v_device_22.get(),S("vendorId"))?,c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"LEGACY_IDS")?,S("has"),&[c.get(v_device_22.get(),S("productId"))?])?}else{left}}){{

return Ok({let left=c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"hasFeatureReport")?,U,&[c.get(v_device_22.get(),S("collections"))?,c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_REPORT_ID")?])?;if c.truth(left){c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"hasFeatureReport")?,U,&[c.get(v_device_22.get(),S("collections"))?,D(4.0)])?}else{left}});
}}
return Ok(B(false));
}
Ok(U)
}
// NinjutsoHidClient_pollIntervalMs @ 42
fn v_NinjutsoHidClient_pollIntervalMs_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.method(this,S("isWireless"),&[])?){D(10000.0)}else{D(30000.0)}});
}
Ok(U)
}
// NinjutsoHidClient_open @ 45
fn v_NinjutsoHidClient_open_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// NinjutsoHidClient_close @ 49
fn v_NinjutsoHidClient_close_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("effectiveProductId");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// NinjutsoHidClient_startNotifications @ 55
fn v_NinjutsoHidClient_startNotifications_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__onChange_27=Cell::new(U);
store(&v__onChange_27,arg(args,0));
{

return Ok(B(false));
}
Ok(U)
}
// NinjutsoHidClient_isLegacy @ 58
fn v_NinjutsoHidClient_isLegacy_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_VENDOR_ID")?)));
}
Ok(U)
}
// NinjutsoHidClient_isWireless @ 61
fn v_NinjutsoHidClient_isWireless_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method({if c.truth(c.method(this,S("isLegacy"),&[])?){c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"LEGACY_RECEIVERS")?}else{c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"CURRENT_RECEIVERS")?}},S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
}
Ok(U)
}
// NinjutsoHidClient_displayName @ 64
fn v_NinjutsoHidClient_displayName_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reported_31=Cell::new(U);
if c.truth({let left=c.method(this,S("isWireless"),&[])?;if c.truth(left){B(!c.eq(c.get(this,S("effectiveProductId"))?,Null))}else{left}}){{

if c.truth(c.method(this,S("isLegacy"),&[])?){return Ok(S("Ninjutso Sora V2"));}
return Ok({if c.truth(c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SORA_V3_IDS")?,S("has"),&[c.get(this,S("effectiveProductId"))?])?){S("Ninjutso Sora V3")}else{S("Ninjutso TEN / TEN AIR")}});
}}
store(&v_reported_31,'v_opt_32: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_32 U;}c.method(recv,S("trim"),&[])?}});
if c.truth({let left=v_reported_31.get();if c.truth(left){B(!c.truth(c.method(c.pattern("^usb (input|hid)","i"),S("test"),&[v_reported_31.get()])?))}else{left}}){return Ok(v_reported_31.get());}
if c.truth(c.method(this,S("isLegacy"),&[])?){return Ok(S("Ninjutso Sora V2"));}
if c.truth(c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SORA_V3_IDS")?,S("has"),&[{let left=c.get(this,S("effectiveProductId"))?;if left.nil(){c.get(c.get(this,S("device"))?,S("productId"))?}else{left}}])?){return Ok(S("Ninjutso Sora V3"));}
return Ok(S("Ninjutso TEN / TEN AIR"));
}
Ok(U)
}
// callback @ 83
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_step_36=caps[0];
let v___38=Cell::new(U);
let v_index_39=Cell::new(U);
store(&v___38,arg(args,0));
store(&v_index_39,arg(args,1));
Ok(D(c.num(c.add(v_index_39.get(),D(1.0)))*c.num(c.val(v_step_36))))
}
// NinjutsoHidClient_getDpiOptions @ 79
fn v_NinjutsoHidClient_getDpiOptions_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_direct_34=Cell::new(U);
let v_max_35=Cell::new(U);
let v_step_36=c.slot(U);
store(&v_direct_34,{let left=B(!c.truth(c.method(this,S("isLegacy"),&[])?));if c.truth(left){c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SORA_V3_IDS")?,S("has"),&[{let left=c.get(this,S("effectiveProductId"))?;if left.nil(){c.get(c.get(this,S("device"))?,S("productId"))?}else{left}}])?}else{left}});
store(&v_max_35,{if c.truth(v_direct_34.get()){D(45000.0)}else{{if c.truth(c.method(this,S("isLegacy"),&[])?){D(30000.0)}else{D(30000.0)}}}});
c.assign(v_step_36,{if c.truth(v_direct_34.get()){D(1.0)}else{D(50.0)}});
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.method(c.global("Math"),S("floor"),&[D(c.num(v_max_35.get())/c.num(c.val(v_step_36)))])?)]),c.func(v_callback_37,false,Some(this),&[v_step_36])])?);
}
Ok(U)
}
// NinjutsoHidClient_getSupportedPollingRates @ 85
fn v_NinjutsoHidClient_getSupportedPollingRates_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.method(this,S("isLegacy"),&[])?))){return Ok(c.list(&{let mut v_v_41=Vec::new();v_v_41.extend(c.items(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_POLLING_RATES")?)?);v_v_41}));}
return Ok({if c.truth(c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"LEGACY_HIGH_RATE_RECEIVERS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?){c.list(&[D(1000.0),D(2000.0),D(4000.0),D(8000.0)])}else{c.list(&[D(1000.0)])}});
}
Ok(U)
}
// NinjutsoHidClient_getSleepOptions @ 90
fn v_NinjutsoHidClient_getSleepOptions_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.method(this,S("isLegacy"),&[])?){c.list(&[])}else{c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SLEEP_OPTIONS")?}});
}
Ok(U)
}
// NinjutsoHidClient_getDebounceMaxMs @ 93
fn v_NinjutsoHidClient_getDebounceMaxMs_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(0.0));
}
Ok(U)
}
// callback @ 98
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_status_48=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_status_48,{if c.truth(c.method(this,S("isLegacy"),&[])?){c.wait(c.method(this,S("readLegacyStatus"),&[])?)?}else{c.wait(c.method(this,S("readCurrentStatus"),&[])?)?}});
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,v_status_48.get())?};
return Ok(v_status_48.get());
}
Ok(U)
}
// NinjutsoHidClient_readStatus @ 97
fn v_NinjutsoHidClient_readStatus_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__live_45=Cell::new(U);
let v_v_46=arg(args,0);store(&v__live_45,if v_v_46.undef(){B(false)}else{v_v_46});
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_47,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 106
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_50=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok({if c.truth(c.method(this,S("isLegacy"),&[])?){c.wait(c.method(this,S("setLegacyDpi"),&[c.val(v_dpi_50)])?)?}else{c.wait(c.method(this,S("setCurrentDpi"),&[c.val(v_dpi_50)])?)?}});
}
Ok(U)
}
// NinjutsoHidClient_setDpi @ 105
fn v_NinjutsoHidClient_setDpi_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_50=c.slot(U);
c.assign(v_dpi_50,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_51,true,Some(this),&[v_dpi_50])])?)?);
}
Ok(U)
}
// callback @ 112
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rate_53=caps[0];


{
let v_confirmed_55=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(B(!c.truth(c.method(c.method(this,S("getSupportedPollingRates"),&[])?,S("includes"),&[c.val(v_rate_53)])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This Ninjutso connection does not support "),c.val(v_rate_53),S(" Hz.")])])?);}
if c.truth(c.method(this,S("isLegacy"),&[])?){{
let v_confirmed_56=Cell::new(U);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_REPORT_ID")?,c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"buffer")?,U,&[c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoLegacyRequest")?,U,&[D(10.0),c.get(this,S("profile"))?,c.method(c.global("Math"),S("log2"),&[D(c.num(c.val(v_rate_53))/c.num(D(1000.0)))])?])?])?])?)?;
store(&v_confirmed_56,c.method(this,S("legacyRate"),&[c.get(c.get(c.wait(c.method(this,S("readLegacySettings"),&[])?)?,S("data"))?,D(24.0))?])?);
if c.truth(B(!c.eq(v_confirmed_56.get(),c.val(v_rate_53)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_56.get(),S(" Hz instead of "),c.val(v_rate_53),S(" Hz.")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("pollingRateHz"),v_confirmed_56.get())])])?;
return Ok(v_confirmed_56.get());
}}
let _=c.wait(c.method(this,S("sendCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("setPollingRate"))?,c.list(&[c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoEncodePollingRate")?,U,&[c.val(v_rate_53)])?])])?)?;
store(&v_confirmed_55,{let left=c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoDecodePollingRate")?,U,&[c.get(c.wait(c.method(this,S("confirmCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("pollingRate"))?])?)?,D(0.0))?])?;if left.nil(){D(0.0)}else{left}});
if c.truth(B(!c.eq(v_confirmed_55.get(),c.val(v_rate_53)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_55.get(),S(" Hz instead of "),c.val(v_rate_53),S(" Hz.")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("pollingRateHz"),v_confirmed_55.get())])])?;
return Ok(v_confirmed_55.get());
}
Ok(U)
}
// NinjutsoHidClient_setPollingRate @ 111
fn v_NinjutsoHidClient_setPollingRate_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_53=c.slot(U);
c.assign(v_rate_53,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_54,true,Some(this),&[v_rate_53])])?)?);
}
Ok(U)
}
// callback @ 133
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_58=caps[0];


{
let v_code_60=Cell::new(U);
let v_confirmed_61=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_code_60,c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"LOD_VALUES")?,S("indexOf"),&[c.val(v_value_58)])?);
if c.truth(B(c.cmp(v_code_60.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported lift-off distance: "),c.val(v_value_58),S(".")])])?);}
if c.truth(c.method(this,S("isLegacy"),&[])?){{
let v_effective_62=Cell::new(U);
let v_confirmed_63=Cell::new(U);
store(&v_effective_62,c.wait(c.method(this,S("ensureEffectiveProductId"),&[])?)?);
if c.truth({let left=B(!c.truth(c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SORA_V2_3950_IDS")?,S("has"),&[v_effective_62.get()])?));if c.truth(left){B(c.eq(v_code_60.get(),D(0.0)))}else{left}}){return Err(c.new_(c.global("Error"),&[S("This Sora V2 supports Medium or High lift-off distance only.")])?);}
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_REPORT_ID")?,c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"buffer")?,U,&[c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoLegacyRequest")?,U,&[D(11.0),c.get(this,S("profile"))?,v_code_60.get()])?])?])?)?;
store(&v_confirmed_63,c.method(this,S("decodeLod"),&[c.get(c.get(c.wait(c.method(this,S("readLegacySettings"),&[])?)?,S("data"))?,D(22.0))?])?);
if c.truth(B(!c.eq(v_confirmed_63.get(),c.val(v_value_58)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_63.get(),S(" lift-off distance instead of "),c.val(v_value_58),S(".")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("liftOffDistance"),v_confirmed_63.get())])])?;
return Ok(v_confirmed_63.get());
}}
let _=c.wait(c.method(this,S("sendCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("setLiftOffDistance"))?,c.list(&[v_code_60.get()])])?)?;
store(&v_confirmed_61,c.method(this,S("decodeLod"),&[c.get(c.wait(c.method(this,S("confirmCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("liftOffDistance"))?])?)?,D(0.0))?])?);
if c.truth(B(!c.eq(v_confirmed_61.get(),c.val(v_value_58)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_61.get(),S(" lift-off distance instead of "),c.val(v_value_58),S(".")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("liftOffDistance"),v_confirmed_61.get())])])?;
return Ok(v_confirmed_61.get());
}
Ok(U)
}
// NinjutsoHidClient_setLiftOffDistance @ 132
fn v_NinjutsoHidClient_setLiftOffDistance_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_58=c.slot(U);
c.assign(v_value_58,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_59,true,Some(this),&[v_value_58])])?)?);
}
Ok(U)
}
// callback @ 158
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_65=caps[0];


{
let v_confirmed_67=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(c.method(this,S("isLegacy"),&[])?){{
let v_confirmed_68=Cell::new(U);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_REPORT_ID")?,c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"buffer")?,U,&[c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoLegacyRequest")?,U,&[D(6.0),c.get(this,S("profile"))?,{if c.truth(c.val(v_enabled_65)){D(1.0)}else{D(0.0)}}])?])?])?)?;
store(&v_confirmed_68,B(c.eq(c.get(c.get(c.wait(c.method(this,S("readLegacySettings"),&[])?)?,S("data"))?,D(23.0))?,D(1.0))));
if c.truth(B(!c.eq(v_confirmed_68.get(),c.val(v_enabled_65)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left Motion Sync "),{if c.truth(v_confirmed_68.get()){S("on")}else{S("off")}},S(".")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("motionSync"),v_confirmed_68.get())])])?;
return Ok(v_confirmed_68.get());
}}
let _=c.wait(c.method(this,S("sendCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("setMotionSync"))?,c.list(&[{if c.truth(c.val(v_enabled_65)){D(1.0)}else{D(0.0)}}])])?)?;
store(&v_confirmed_67,B(c.eq(c.get(c.wait(c.method(this,S("confirmCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("motionSync"))?])?)?,D(0.0))?,D(1.0))));
if c.truth(B(!c.eq(v_confirmed_67.get(),c.val(v_enabled_65)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left Motion Sync "),{if c.truth(v_confirmed_67.get()){S("on")}else{S("off")}},S(".")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("motionSync"),v_confirmed_67.get())])])?;
return Ok(v_confirmed_67.get());
}
Ok(U)
}
// NinjutsoHidClient_setMotionSync @ 157
fn v_NinjutsoHidClient_setMotionSync_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_65=c.slot(U);
c.assign(v_enabled_65,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_66,true,Some(this),&[v_enabled_65])])?)?);
}
Ok(U)
}
// callback @ 177
fn v_callback_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_seconds_70=caps[0];


{
let v_confirmed_72=Cell::new(U);
if c.truth(c.method(this,S("isLegacy"),&[])?){return Err(c.new_(c.global("Error"),&[S("Sora V2 does not expose a sleep timer in NinjaForce.")])?);}
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_seconds_70)])?));if !c.truth(left){B(c.cmp(c.val(v_seconds_70),D(60.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_seconds_70),D(900.0))>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(c.val(v_seconds_70))%c.num(D(60.0))),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Ninjutso sleep timeout must be 1–15 minutes.")])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("sendCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("setSleepMinutes"))?,c.list(&[D(c.num(c.val(v_seconds_70))/c.num(D(60.0)))])])?)?;
store(&v_confirmed_72,D(c.num(c.get(c.wait(c.method(this,S("confirmCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("sleepMinutes"))?])?)?,D(0.0))?)*c.num(D(60.0))));
if c.truth(B(!c.eq(v_confirmed_72.get(),c.val(v_seconds_70)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),v_confirmed_72.get(),S(" second sleep timeout instead of "),c.val(v_seconds_70),S(".")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("sleepTimeout"),v_confirmed_72.get())])])?;
return Ok(v_confirmed_72.get());
}
Ok(U)
}
// NinjutsoHidClient_setSleepTimeout @ 176
fn v_NinjutsoHidClient_setSleepTimeout_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_70=c.slot(U);
c.assign(v_seconds_70,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_71,true,Some(this),&[v_seconds_70])])?)?);
}
Ok(U)
}
// callback @ 193
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_74=caps[0];


{
let v_direct_76=Cell::new(U);
let v_code_77=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_direct_76,c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SORA_V3_IDS")?,S("has"),&[c.wait(c.method(this,S("ensureEffectiveProductId"),&[])?)?])?);
store(&v_code_77,c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SYSTEM_MODES")?,S("indexOf"),&[c.val(v_mode_74)])?);
if c.truth({let left=B(c.cmp(v_code_77.get(),D(0.0))<0.0);if !c.truth(left){{let left=B(!c.truth(v_direct_76.get()));if c.truth(left){B(c.cmp(v_code_77.get(),D(1.0))>0.0)}else{left}}}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.method(this,S("displayName"),&[])?,S(" does not support "),c.val(v_mode_74),S(" mode.")])])?);}
if c.truth(c.method(this,S("isLegacy"),&[])?){{
let v_confirmed_78=Cell::new(U);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_REPORT_ID")?,c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"buffer")?,U,&[c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoLegacyRequest")?,U,&[D(23.0),c.get(this,S("profile"))?,c.add(v_code_77.get(),D(1.0))])?])?])?)?;
store(&v_confirmed_78,{let left=c.get(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SYSTEM_MODES")?,c.method(c.global("Math"),S("max"),&[D(0.0),D(c.num({let left=c.get(c.get(c.wait(c.method(this,S("readLegacySettings"),&[])?)?,S("data"))?,D(21.0))?;if left.nil(){D(1.0)}else{left}})-c.num(D(1.0)))])?)?;if left.nil(){S("High Speed")}else{left}});
if c.truth(B(!c.eq(v_confirmed_78.get(),c.val(v_mode_74)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_78.get(),S(" mode instead of "),c.val(v_mode_74),S(".")])])?);}
}}else{{
let v_confirmed_79=Cell::new(U);
let _=c.wait(c.method(this,S("sendCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("setSystemMode"))?,c.list(&[v_code_77.get()])])?)?;
store(&v_confirmed_79,{let left=c.get(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SYSTEM_MODES")?,c.get(c.wait(c.method(this,S("confirmCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("systemMode"))?])?)?,D(0.0))?)?;if left.nil(){S("High Speed")}else{left}});
if c.truth(B(!c.eq(v_confirmed_79.get(),c.val(v_mode_74)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_79.get(),S(" mode instead of "),c.val(v_mode_74),S(".")])])?);}
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("ninjutsoSystemMode"),c.val(v_mode_74))])])?;
return Ok(c.val(v_mode_74));
}
Ok(U)
}
// NinjutsoHidClient_setNinjutsoSystemMode @ 192
fn v_NinjutsoHidClient_setNinjutsoSystemMode_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_74=c.slot(U);
c.assign(v_mode_74,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_75,true,Some(this),&[v_mode_74])])?)?);
}
Ok(U)
}
// NinjutsoHidClient_setNinjutsoHyperClick @ 215
fn v_NinjutsoHidClient_setNinjutsoHyperClick_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_81=Cell::new(U);
store(&v_enabled_81,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setCurrentOption"),&[S("HyperClick"),c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("setHyperClick"))?,c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("hyperClick"))?,v_enabled_81.get(),S("ninjutsoHyperClick")])?)?);
}
Ok(U)
}
// callback @ 219
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_83=caps[0];


{
let v_confirmed_85=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth({let left=c.method(this,S("isLegacy"),&[])?;if !c.truth(left){B(!c.truth(c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SORA_V3_IDS")?,S("has"),&[c.wait(c.method(this,S("ensureEffectiveProductId"),&[])?)?])?))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Optical Engine modes are only available on Sora V3.")])?);}
let _=c.wait(c.method(this,S("sendCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("setOpticalEngine"))?,c.list(&[{if c.truth(B(c.eq(c.val(v_mode_83),S("Burst")))){D(1.0)}else{D(0.0)}}])])?)?;
store(&v_confirmed_85,{if c.truth(B(c.eq(c.get(c.wait(c.method(this,S("confirmCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("opticalEngine"))?])?)?,D(0.0))?,D(1.0)))){S("Burst")}else{S("Standard")}});
if c.truth(B(!c.eq(v_confirmed_85.get(),c.val(v_mode_83)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_85.get(),S(" optical mode instead of "),c.val(v_mode_83),S(".")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("ninjutsoOpticalEngine"),v_confirmed_85.get())])])?;
return Ok(v_confirmed_85.get());
}
Ok(U)
}
// NinjutsoHidClient_setNinjutsoOpticalEngine @ 218
fn v_NinjutsoHidClient_setNinjutsoOpticalEngine_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_83=c.slot(U);
c.assign(v_mode_83,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_84,true,Some(this),&[v_mode_83])])?)?);
}
Ok(U)
}
// callback @ 232
fn v_callback_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_level_87=caps[0];


{
let v_code_89=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_code_89,c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SLAM_CLICK_LEVELS")?,S("indexOf"),&[c.val(v_level_87)])?);
if c.truth(B(c.cmp(v_code_89.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Slam-Click level: "),c.val(v_level_87),S(".")])])?);}
if c.truth(c.method(this,S("isLegacy"),&[])?){{
let v_request_90=Cell::new(U);
let v_confirmed_91=Cell::new(U);
store(&v_request_90,c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoLegacyRequest")?,U,&[D(36.0),c.get(this,S("profile"))?,v_code_89.get()])?);
let _={let obj=v_request_90.get();let key=D(6.0);c.set(obj,key,D(1.0))?};
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_REPORT_ID")?,c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"buffer")?,U,&[v_request_90.get()])?])?)?;
store(&v_confirmed_91,{let left=c.get(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SLAM_CLICK_LEVELS")?,c.get(c.get(c.wait(c.method(this,S("readLegacySettings"),&[])?)?,S("data"))?,D(25.0))?)?;if left.nil(){S("Medium")}else{left}});
if c.truth(B(!c.eq(v_confirmed_91.get(),c.val(v_level_87)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_91.get(),S(" Slam-Click instead of "),c.val(v_level_87),S(".")])])?);}
}}else{{
let v_confirmed_92=Cell::new(U);
let _=c.wait(c.method(this,S("sendCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("setSlamClick"))?,c.list(&[v_code_89.get()])])?)?;
store(&v_confirmed_92,{let left=c.get(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SLAM_CLICK_LEVELS")?,c.get(c.wait(c.method(this,S("confirmCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("slamClick"))?])?)?,D(0.0))?)?;if left.nil(){S("Medium")}else{left}});
if c.truth(B(!c.eq(v_confirmed_92.get(),c.val(v_level_87)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_92.get(),S(" Slam-Click instead of "),c.val(v_level_87),S(".")])])?);}
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("ninjutsoSlamClick"),c.val(v_level_87))])])?;
return Ok(c.val(v_level_87));
}
Ok(U)
}
// NinjutsoHidClient_setNinjutsoSlamClick @ 231
fn v_NinjutsoHidClient_setNinjutsoSlamClick_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_87=c.slot(U);
c.assign(v_level_87,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_88,true,Some(this),&[v_level_87])])?)?);
}
Ok(U)
}
// callback @ 256
fn v_callback_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_94=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_94)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_94),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_94),D(3.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("DPI stage must be between 1 and 4.")])?);}
if c.truth(c.method(this,S("isLegacy"),&[])?){{
let v_settings_96=Cell::new(U);
let v_confirmed_97=Cell::new(U);
let v_offset_98=Cell::new(U);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_REPORT_ID")?,c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"buffer")?,U,&[c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoLegacyRequest")?,U,&[D(14.0),c.get(this,S("profile"))?,c.val(v_stage_94)])?])?])?)?;
store(&v_settings_96,c.wait(c.method(this,S("readLegacySettings"),&[])?)?);
store(&v_confirmed_97,{let left=c.get(c.get(v_settings_96.get(),S("data"))?,D(20.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth(B(!c.eq(v_confirmed_97.get(),c.val(v_stage_94)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept DPI stage "),c.add(v_confirmed_97.get(),D(1.0)),S(".")])])?);}
store(&v_offset_98,c.add(D(12.0),D(c.num(c.val(v_stage_94))*c.num(D(2.0)))));
let _=c.method(this,S("patch"),&[c.obj(&[(S("activeDpiStage"),c.val(v_stage_94)),
(S("dpi"),c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoLegacyDecodeDpi")?,U,&[c.get(c.get(v_settings_96.get(),S("data"))?,v_offset_98.get())?,c.get(c.get(v_settings_96.get(),S("data"))?,c.add(v_offset_98.get(),D(1.0)))?])?)])])?;
}}else{{
let v_confirmed_99=Cell::new(U);
let v_direct_100=Cell::new(U);
let v_dpi_101=Cell::new(U);
let _=c.wait(c.method(this,S("sendCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("setActiveDpiStage"))?,c.list(&[c.val(v_stage_94)])])?)?;
store(&v_confirmed_99,{let left=c.get(c.wait(c.method(this,S("confirmCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("activeDpiStage"))?])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth(B(!c.eq(v_confirmed_99.get(),c.val(v_stage_94)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept DPI stage "),c.add(v_confirmed_99.get(),D(1.0)),S(".")])])?);}
store(&v_direct_100,c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SORA_V3_IDS")?,S("has"),&[c.wait(c.method(this,S("ensureEffectiveProductId"),&[])?)?])?);
store(&v_dpi_101,c.wait(c.method(this,S("readCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("dpi"))?,c.list(&[c.val(v_stage_94)])])?)?);
let _=c.method(this,S("patch"),&[c.obj(&[(S("activeDpiStage"),c.val(v_stage_94)),
(S("dpi"),c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoDecodeDpi")?,U,&[c.get(v_dpi_101.get(),D(0.0))?,c.get(v_dpi_101.get(),D(1.0))?,c.get(v_dpi_101.get(),D(2.0))?,v_direct_100.get()])?)])])?;
}}
return Ok(c.val(v_stage_94));
}
Ok(U)
}
// NinjutsoHidClient_setNinjutsoActiveDpiStage @ 255
fn v_NinjutsoHidClient_setNinjutsoActiveDpiStage_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_94=c.slot(U);
c.assign(v_stage_94,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_95,true,Some(this),&[v_stage_94])])?)?);
}
Ok(U)
}
// callback @ 282
fn v_callback_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_103=caps[0];


{
let v_modeCodes_105=Cell::new(U);
let v_confirmed_106=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth({let left=c.method(this,S("isLegacy"),&[])?;if !c.truth(left){B(!c.truth(c.method(this,S("isWireless"),&[])?))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Receiver lighting is not available on this connection.")])?);}
store(&v_modeCodes_105,c.obj(&[(S("Static"),D(1.0)),
(S("Cycling"),D(2.0)),
(S("Wave"),D(3.0))]));
if c.truth(B(c.eq(c.get(c.val(v_lighting_103),S("mode"))?,S("Off")))){let _=c.wait(c.method(this,S("sendCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("setLightingState"))?,c.list(&[D(0.0)])])?)?;}else{{
let v_mode_107=Cell::new(U);
let v_code_108=Cell::new(U);
store(&v_mode_107,c.get(c.val(v_lighting_103),S("mode"))?);
store(&v_code_108,{if c.truth(v_mode_107.get()){c.get(v_modeCodes_105.get(),v_mode_107.get())?}else{U}});
if c.truth(B(!c.truth(v_code_108.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported receiver lighting mode: "),c.get(c.val(v_lighting_103),S("mode"))?,S(".")])])?);}
let _=c.wait(c.method(this,S("sendCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("setLightingState"))?,c.list(&[D(1.0)])])?)?;
let _=c.wait(c.method(this,S("sendCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("setLightingMode"))?,c.list(&[v_code_108.get()])])?)?;
if c.truth({let left={let left=c.get(c.val(v_lighting_103),S("color"))?;if c.truth(left){v_mode_107.get()}else{left}};if c.truth(left){c.method(c.get(c.val(v_lighting_103),S("colorModes"))?,S("includes"),&[v_mode_107.get()])?}else{left}}){{

let _=c.wait(c.method(this,S("sendCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("setLightingColor"))?,c.method(this,S("hexToRgb"),&[c.get(c.val(v_lighting_103),S("color"))?])?])?)?;
}}
if c.truth({let left={let left=v_mode_107.get();if c.truth(left){c.method(c.get(c.val(v_lighting_103),S("reactiveModes"))?,S("includes"),&[v_mode_107.get()])?}else{left}};if c.truth(left){B(!c.eq(c.get(c.val(v_lighting_103),S("speed"))?,Null))}else{left}}){{

let _=c.wait(c.method(this,S("sendCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("setLightingSpeed"))?,c.list(&[D(c.num(D(20.0))-c.num(c.get(c.val(v_lighting_103),S("speed"))?))])])?)?;
}}
if c.truth({let left=B(!c.loose(c.get(c.val(v_lighting_103),S("brightness"))?,Null));if c.truth(left){'v_opt_109: {{let recv=c.get(c.val(v_lighting_103),S("brightnessLevels"))?;if recv.nil(){break 'v_opt_109 U;}c.method(recv,S("includes"),&[c.get(c.val(v_lighting_103),S("brightness"))?])?}}}else{left}}){{

let _=c.wait(c.method(this,S("sendCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("setLightingBrightness"))?,c.list(&[D(c.num(c.get(c.val(v_lighting_103),S("brightness"))?)/c.num(D(25.0)))])])?)?;
}}
}}
let _=c.wait(c.method(this,S("confirmCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("lightingState"))?])?)?;
store(&v_confirmed_106,c.wait(c.method(this,S("readCurrentLighting"),&[c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SORA_V3_IDS")?,S("has"),&[c.wait(c.method(this,S("ensureEffectiveProductId"),&[])?)?])?])?)?);
if c.truth(B(!c.truth(v_confirmed_106.get()))){return Err(c.new_(c.global("Error"),&[S("The receiver did not confirm its lighting settings.")])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("lighting"),v_confirmed_106.get())])])?;
return Ok(v_confirmed_106.get());
}
Ok(U)
}
// NinjutsoHidClient_setLighting @ 281
fn v_NinjutsoHidClient_setLighting_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_103=c.slot(U);
c.assign(v_lighting_103,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_104,true,Some(this),&[v_lighting_103])])?)?);
}
Ok(U)
}
// NinjutsoHidClient_readCurrentStatus @ 314
fn v_NinjutsoHidClient_readCurrentStatus_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_effective_111=Cell::new(U);
let v_stage_112=Cell::new(U);
let v_direct_113=Cell::new(U);
let v_battery_114=Cell::new(U);
let v_charging_115=Cell::new(U);
let v_dpi_116=Cell::new(U);
let v_polling_117=Cell::new(U);
let v_lod_118=Cell::new(U);
let v_motion_119=Cell::new(U);
let v_angle_120=Cell::new(U);
let v_sleep_121=Cell::new(U);
let v_stageCountReply_122=Cell::new(U);
let v_system_123=Cell::new(U);
let v_hyper_124=Cell::new(U);
let v_slam_125=Cell::new(U);
let v_optical_126=Cell::new(U);
let v_stageCount_127=Cell::new(U);
let v_dpiStages_128=Cell::new(U);
let v_lighting_129=Cell::new(U);
let v_firmware_130=Cell::new(U);
let v_batteryPercent_131=Cell::new(U);
let v_firmwareValues_132=Cell::new(U);
let v_pollingRateHz_133=Cell::new(U);
let v_supportedLiftOffDistances_134=Cell::new(U);
store(&v_effective_111,c.wait(c.method(this,S("ensureEffectiveProductId"),&[])?)?);
let _={let obj=this;let key=S("profile");c.set(obj,key,{let left=c.get(c.wait(c.method(this,S("readCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("profile"))?])?)?,D(0.0))?;if !c.truth(left){D(1.0)}else{left}})?};
store(&v_stage_112,{let left=c.get(c.wait(c.method(this,S("readCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("activeDpiStage"))?])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_direct_113,c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SORA_V3_IDS")?,S("has"),&[v_effective_111.get()])?);
store(&v_battery_114,c.wait(c.method(this,S("readCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("batteryPercent"))?])?)?);
store(&v_charging_115,c.wait(c.method(this,S("readCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("batteryCharging"))?])?)?);
store(&v_dpi_116,c.wait(c.method(this,S("readCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("dpi"))?,c.list(&[v_stage_112.get()])])?)?);
store(&v_polling_117,c.wait(c.method(this,S("readCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("pollingRate"))?])?)?);
store(&v_lod_118,c.wait(c.method(this,S("readCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("liftOffDistance"))?])?)?);
store(&v_motion_119,c.wait(c.method(this,S("readCurrentOptional"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("motionSync"))?])?)?);
store(&v_angle_120,c.wait(c.method(this,S("readCurrentOptional"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("angleTuning"))?])?)?);
store(&v_sleep_121,c.wait(c.method(this,S("readCurrentOptional"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("sleepMinutes"))?])?)?);
store(&v_stageCountReply_122,c.wait(c.method(this,S("readCurrentOptional"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("dpiStageCount"))?])?)?);
store(&v_system_123,c.wait(c.method(this,S("readCurrentOptional"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("systemMode"))?])?)?);
store(&v_hyper_124,c.wait(c.method(this,S("readCurrentOptional"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("hyperClick"))?])?)?);
store(&v_slam_125,c.wait(c.method(this,S("readCurrentOptional"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("slamClick"))?])?)?);
store(&v_optical_126,{if c.truth(v_direct_113.get()){c.wait(c.method(this,S("readCurrentOptional"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("opticalEngine"))?])?)?}else{Null}});
store(&v_stageCount_127,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[{let left='v_opt_135: {c.get({let optional=v_stageCountReply_122.get();if optional.nil(){break 'v_opt_135 U;}optional},D(0.0))?};if left.nil(){D(1.0)}else{left}},D(1.0)])?,D(4.0)])?);
store(&v_dpiStages_128,c.list(&[]));
{let v_index_137=Cell::new(U);store(&v_index_137,D(0.0));'v_loop_136: while c.truth(B(c.cmp(v_index_137.get(),v_stageCount_127.get())<0.0)){c.step()?;'v_loop_136_next: {{
let v_value_138=Cell::new(U);
store(&v_value_138,{if c.truth(B(c.eq(v_index_137.get(),v_stage_112.get()))){v_dpi_116.get()}else{c.wait(c.method(this,S("readCurrentOptional"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("dpi"))?,c.list(&[v_index_137.get()])])?)?}});
if c.truth(B(!c.truth(v_value_138.get()))){break 'v_loop_136;}
let _=c.method(v_dpiStages_128.get(),S("push"),&[c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoDecodeDpi")?,U,&[c.get(v_value_138.get(),D(0.0))?,c.get(v_value_138.get(),D(1.0))?,c.get(v_value_138.get(),D(2.0))?,v_direct_113.get()])?])?;
}}let _={let old=v_index_137.get();let new=c.add(old,D(1.0));store(&v_index_137,new);old};}}
store(&v_lighting_129,{if c.truth(c.method(this,S("isWireless"),&[])?){c.wait(c.method(this,S("readCurrentLighting"),&[v_direct_113.get()])?)?}else{Null}});
store(&v_firmware_130,c.wait(c.method(this,S("readCurrentOptional"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("firmware"))?,c.list(&[D(0.0)])])?)?);
store(&v_batteryPercent_131,c.method(c.global("Math"),S("min"),&[{let left=c.get(v_battery_114.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},D(100.0)])?);
store(&v_firmwareValues_132,{if c.truth(v_firmware_130.get()){c.list(&[c.concat(&[S("Mouse "),c.method(this,S("decodeFirmware"),&[v_firmware_130.get()])?,S("")])])}else{c.list(&[])}});
if c.truth(c.method(this,S("isWireless"),&[])?){{
let v_receiverVersion_139=Cell::new(U);
store(&v_receiverVersion_139,c.wait(c.method(this,S("readCurrentOptional"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("firmware"))?,c.list(&[D(1.0)])])?)?);
if c.truth(v_receiverVersion_139.get()){let _=c.method(v_firmwareValues_132.get(),S("push"),&[c.concat(&[S("Receiver "),c.method(this,S("decodeFirmware"),&[v_receiverVersion_139.get()])?,S("")])])?;}
}}
store(&v_pollingRateHz_133,{let left=c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoDecodePollingRate")?,U,&[c.get(v_polling_117.get(),D(0.0))?])?;if left.nil(){D(1000.0)}else{left}});
store(&v_supportedLiftOffDistances_134,c.list(&{let mut v_v_140=Vec::new();v_v_140.extend(c.items(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"LOD_VALUES")?)?);v_v_140}));
return Ok(c.obj(&[(S("brand"),S("Ninjutso")),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("ui"),c.obj(&[(S("family"),S("ninjutso")),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideSignalCard"),B(true)),
(S("hideSleepCard"),B(c.eq(v_sleep_121.get(),Null))),
(S("hideMotionSync"),B(c.eq(v_motion_119.get(),Null))),
(S("hideAngleSnapping"),B(true)),
(S("hideRippleControl"),B(true)),
(S("showAdvancedSection"),B(true)),
(S("forceShowBattery"),B(true)),
(S("defaultDisplayName"),c.method(this,S("displayName"),&[])?),
(S("pollingNote"),S("NinjaForce exposes 1,000–8,000 Hz on this protocol."))])),
(S("batteryPercent"),v_batteryPercent_131.get()),
(S("batteryState"),{if c.truth(c.get(v_charging_115.get(),D(0.0))?){S("Charging")}else{S("Discharging")}}),
(S("dpi"),c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoDecodeDpi")?,U,&[c.get(v_dpi_116.get(),D(0.0))?,c.get(v_dpi_116.get(),D(1.0))?,c.get(v_dpi_116.get(),D(2.0))?,v_direct_113.get()])?),
(S("dpiStages"),{if c.truth(c.get(v_dpiStages_128.get(),S("length"))?){v_dpiStages_128.get()}else{U}}),
(S("activeDpiStage"),v_stage_112.get()),
(S("pollingRateHz"),v_pollingRateHz_133.get()),
(S("supportedPollingRates"),c.list(&{let mut v_v_141=Vec::new();v_v_141.extend(c.items(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_POLLING_RATES")?)?);v_v_141})),
(S("activeProfile"),c.get(this,S("profile"))?),
(S("connectionType"),{if c.truth(c.method(this,S("isWireless"),&[])?){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(c.method(this,S("isWireless"),&[])?){S("2.4 GHz receiver · NinjaForce protocol")}else{S("USB · NinjaForce protocol")}}),
(S("motionSync"),{if c.truth(B(c.eq(v_motion_119.get(),Null))){Null}else{B(c.eq(c.get(v_motion_119.get(),D(0.0))?,D(1.0)))}}),
(S("ninjutsoSystemMode"),{if c.truth(v_system_123.get()){{let left=c.get(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SYSTEM_MODES")?,c.get(v_system_123.get(),D(0.0))?)?;if left.nil(){Null}else{left}}}else{Null}}),
(S("ninjutsoSystemModes"),{if c.truth(v_system_123.get()){c.list(&{let mut v_v_142=Vec::new();v_v_142.extend(c.items(c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SYSTEM_MODES")?,S("slice"),&[D(0.0),{if c.truth(v_direct_113.get()){D(3.0)}else{D(2.0)}}])?)?);v_v_142})}else{U}}),
(S("ninjutsoHyperClick"),{if c.truth(v_hyper_124.get()){B(c.eq(c.get(v_hyper_124.get(),D(0.0))?,D(1.0)))}else{Null}}),
(S("ninjutsoOpticalEngine"),{if c.truth(v_optical_126.get()){{if c.truth(B(c.eq(c.get(v_optical_126.get(),D(0.0))?,D(1.0)))){S("Burst")}else{S("Standard")}}}else{Null}}),
(S("ninjutsoSlamClick"),{if c.truth(v_slam_125.get()){{let left=c.get(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SLAM_CLICK_LEVELS")?,c.get(v_slam_125.get(),D(0.0))?)?;if left.nil(){Null}else{left}}}else{Null}}),
(S("debounceMs"),Null),
(S("sleepTimeout"),{if c.truth(B(c.eq(v_sleep_121.get(),Null))){Null}else{{let left=D(c.num({let left=c.get(v_sleep_121.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})*c.num(D(60.0)));if !c.truth(left){Null}else{left}}}}),
(S("angleTuning"),{if c.truth(B(c.eq(v_angle_120.get(),Null))){Null}else{c.method(this,S("signedByte"),&[{let left=c.get(v_angle_120.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}}])?}}),
(S("angleSnapping"),Null),
(S("rippleControl"),Null),
(S("liftOffDistance"),c.method(this,S("decodeLod"),&[c.get(v_lod_118.get(),D(0.0))?])?),
(S("supportedLiftOffDistances"),v_supportedLiftOffDistances_134.get()),
(S("lighting"),{let left=v_lighting_129.get();if left.nil(){U}else{left}}),
(S("firmware"),v_firmwareValues_132.get())]));
}
Ok(U)
}
// callback @ 426
fn v_callback_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_146=caps[0];
let v___153=Cell::new(U);
let v_index_154=Cell::new(U);
store(&v___153,arg(args,0));
store(&v_index_154,arg(args,1));
Ok(c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoLegacyDecodeDpi")?,U,&[c.get(c.val(v_data_146),c.add(D(12.0),D(c.num(v_index_154.get())*c.num(D(2.0)))))?,c.get(c.val(v_data_146),c.add(D(13.0),D(c.num(v_index_154.get())*c.num(D(2.0)))))?])?)
}
// NinjutsoHidClient_readLegacyStatus @ 398
fn v_NinjutsoHidClient_readLegacyStatus_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_effective_144=Cell::new(U);
let v_settings_145=Cell::new(U);
let v_data_146=c.slot(U);
let v_stageCount_147=Cell::new(U);
let v_stage_148=Cell::new(U);
let v_dpiOffset_149=Cell::new(U);
let v_rate_150=Cell::new(U);
let v_supportsUltraLow_151=Cell::new(U);
store(&v_effective_144,c.wait(c.method(this,S("ensureEffectiveProductId"),&[])?)?);
store(&v_settings_145,c.wait(c.method(this,S("readLegacySettings"),&[])?)?);
c.assign(v_data_146,c.get(v_settings_145.get(),S("data"))?);
let _={let obj=this;let key=S("profile");c.set(obj,key,c.get(v_settings_145.get(),S("profile"))?)?};
store(&v_stageCount_147,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[{let left=c.get(c.val(v_data_146),D(11.0))?;if left.nil(){D(1.0)}else{left}},D(1.0)])?,D(4.0)])?);
store(&v_stage_148,c.method(c.global("Math"),S("min"),&[{let left=c.get(c.val(v_data_146),D(20.0))?;if left.nil(){D(0.0)}else{left}},D(c.num(v_stageCount_147.get())-c.num(D(1.0)))])?);
store(&v_dpiOffset_149,c.add(D(12.0),D(c.num(v_stage_148.get())*c.num(D(2.0)))));
store(&v_rate_150,{if c.truth(c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"LEGACY_HIGH_RATE_RECEIVERS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?){c.method(this,S("legacyRate"),&[{let left=c.get(c.val(v_data_146),D(24.0))?;if left.nil(){D(0.0)}else{left}}])?}else{D(1000.0)}});
store(&v_supportsUltraLow_151,c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SORA_V2_3950_IDS")?,S("has"),&[v_effective_144.get()])?);
return Ok(c.obj(&[(S("brand"),S("Ninjutso")),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("ui"),c.literal("{\"family\":\"ninjutso\",\"hideUnsupportedPollingRates\":true,\"hideSignalCard\":true,\"hideSleepCard\":true,\"hideAngleSnapping\":true,\"hideRippleControl\":true,\"showAdvancedSection\":true,\"forceShowBattery\":true,\"defaultDisplayName\":\"Ninjutso Sora V2\",\"pollingNote\":\"Polling options follow the connected Sora V2 receiver generation.\"}")?),
(S("batteryPercent"),c.method(c.global("Math"),S("min"),&[{let left=c.get(c.val(v_data_146),D(7.0))?;if left.nil(){D(0.0)}else{left}},D(100.0)])?),
(S("batteryState"),{if c.truth(c.method(this,S("isWireless"),&[])?){{if c.truth(B(c.eq(c.get(c.val(v_data_146),D(8.0))?,D(1.0)))){S("Charging")}else{S("Discharging")}}}else{S("Unknown")}}),
(S("dpi"),c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoLegacyDecodeDpi")?,U,&[c.get(c.val(v_data_146),v_dpiOffset_149.get())?,c.get(c.val(v_data_146),c.add(v_dpiOffset_149.get(),D(1.0)))?])?),
(S("dpiStages"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_stageCount_147.get())]),c.func(v_callback_152,false,Some(this),&[v_data_146])])?),
(S("activeDpiStage"),v_stage_148.get()),
(S("pollingRateHz"),v_rate_150.get()),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("activeProfile"),c.get(this,S("profile"))?),
(S("connectionType"),{if c.truth(c.method(this,S("isWireless"),&[])?){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(c.method(this,S("isWireless"),&[])?){S("2.4 GHz receiver · Sora V2 protocol")}else{S("USB · Sora V2 protocol")}}),
(S("motionSync"),B(c.eq(c.get(c.val(v_data_146),D(23.0))?,D(1.0)))),
(S("ninjutsoSystemMode"),{let left=c.get(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SYSTEM_MODES")?,c.method(c.global("Math"),S("max"),&[D(0.0),D(c.num({let left=c.get(c.val(v_data_146),D(21.0))?;if left.nil(){D(1.0)}else{left}})-c.num(D(1.0)))])?)?;if left.nil(){S("High Speed")}else{left}}),
(S("ninjutsoSystemModes"),c.list(&[S("High Speed"),S("Competitive")])),
(S("ninjutsoSlamClick"),{let left=c.get(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SLAM_CLICK_LEVELS")?,c.get(c.val(v_data_146),D(25.0))?)?;if left.nil(){S("Medium")}else{left}}),
(S("debounceMs"),Null),
(S("sleepTimeout"),Null),
(S("angleTuning"),{if c.truth(v_supportsUltraLow_151.get()){c.method(this,S("signedByte"),&[{let left=c.get(c.val(v_data_146),D(26.0))?;if left.nil(){D(0.0)}else{left}}])?}else{Null}}),
(S("angleSnapping"),Null),
(S("rippleControl"),Null),
(S("liftOffDistance"),c.method(this,S("decodeLod"),&[c.get(c.val(v_data_146),D(22.0))?])?),
(S("supportedLiftOffDistances"),{if c.truth(v_supportsUltraLow_151.get()){c.list(&{let mut v_v_155=Vec::new();v_v_155.extend(c.items(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"LOD_VALUES")?)?);v_v_155})}else{c.list(&[S("Medium"),S("High")])}}),
(S("firmware"),c.wait(c.method(this,S("readLegacyFirmware"),&[])?)?)]));
}
Ok(U)
}
// NinjutsoHidClient_setCurrentDpi @ 447
fn v_NinjutsoHidClient_setCurrentDpi_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_157=Cell::new(U);
store(&v_dpi_157,arg(args,0));
{
let v_effective_158=Cell::new(U);
let v_stage_159=Cell::new(U);
let v_direct_160=Cell::new(U);
let v_encoded_161=Cell::new(U);
let v_value_162=Cell::new(U);
let v_confirmed_163=Cell::new(U);
let v_dpiStages_164=Cell::new(U);
store(&v_effective_158,c.wait(c.method(this,S("ensureEffectiveProductId"),&[])?)?);
let _={let obj=this;let key=S("profile");c.set(obj,key,{let left=c.get(c.wait(c.method(this,S("readCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("profile"))?])?)?,D(0.0))?;if !c.truth(left){D(1.0)}else{left}})?};
store(&v_stage_159,{let left=c.get(c.wait(c.method(this,S("readCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("activeDpiStage"))?])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_direct_160,c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"SORA_V3_IDS")?,S("has"),&[v_effective_158.get()])?);
store(&v_encoded_161,c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoEncodeDpi")?,U,&[v_dpi_157.get(),v_direct_160.get()])?);
let _=c.wait(c.method(this,S("setControl"),&[B(false)])?)?;
{let result=(||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("sendCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("setDpi"))?,c.list(&{let mut v_v_165=Vec::new();v_v_165.push(v_stage_159.get());v_v_165.extend(c.items(v_encoded_161.get())?);v_v_165})])?)?;
}Ok(Flow::Next)})();{

let _=c.wait(c.method(this,S("setControl"),&[B(true)])?)?;
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_value_162,c.wait(c.method(this,S("confirmCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("dpi"))?,c.list(&[v_stage_159.get()])])?)?);
store(&v_confirmed_163,c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoDecodeDpi")?,U,&[c.get(v_value_162.get(),D(0.0))?,c.get(v_value_162.get(),D(1.0))?,c.get(v_value_162.get(),D(2.0))?,v_direct_160.get()])?);
if c.truth(B(!c.eq(v_confirmed_163.get(),v_dpi_157.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_163.get(),S(" DPI instead of "),v_dpi_157.get(),S(" DPI.")])])?);}
store(&v_dpiStages_164,'v_opt_166: {{let recv=c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_166 U;}optional},S("dpiStages"))?;if recv.nil(){break 'v_opt_166 U;}c.method(recv,S("slice"),&[])?}});
if c.truth(v_dpiStages_164.get()){let _={let obj=v_dpiStages_164.get();let key=v_stage_159.get();c.set(obj,key,v_confirmed_163.get())?};}
let _=c.method(this,S("patch"),&[c.obj(&[(S("dpi"),v_confirmed_163.get()),
(S("dpiStages"),v_dpiStages_164.get())])])?;
return Ok(v_confirmed_163.get());
}
Ok(U)
}
// callback @ 474
fn v_callback_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_settings_169=caps[0];
let v___179=Cell::new(U);
let v_index_180=Cell::new(U);
store(&v___179,arg(args,0));
store(&v_index_180,arg(args,1));
{
let v_offset_181=Cell::new(U);
store(&v_offset_181,c.add(D(12.0),D(c.num(v_index_180.get())*c.num(D(2.0)))));
return Ok(c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoLegacyDecodeDpi")?,U,&[c.get(c.get(c.val(v_settings_169),S("data"))?,v_offset_181.get())?,c.get(c.get(c.val(v_settings_169),S("data"))?,c.add(v_offset_181.get(),D(1.0)))?])?);
}
Ok(U)
}
// callback @ 483
fn v_callback_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_173=caps[0];
let v_value_183=Cell::new(U);
let v_index_184=Cell::new(U);
store(&v_value_183,arg(args,0));
store(&v_index_184,arg(args,1));
Ok({let obj=c.val(v_payload_173);let key=c.add(D(9.0),v_index_184.get());c.set(obj,key,v_value_183.get())?})
}
// callback @ 482
fn v_callback_185(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stageCount_170=caps[0];
let v_value_186=Cell::new(U);
let v_index_187=Cell::new(U);
store(&v_value_186,arg(args,0));
store(&v_index_187,arg(args,1));
Ok({if c.truth(B(c.cmp(v_index_187.get(),c.val(v_stageCount_170))<0.0)){c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoLegacyEncodeDpi")?,U,&[v_value_186.get()])?}else{c.list(&[D(0.0),D(0.0)])}})
}
// NinjutsoHidClient_setLegacyDpi @ 470
fn v_NinjutsoHidClient_setLegacyDpi_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_168=Cell::new(U);
store(&v_dpi_168,arg(args,0));
{
let v_settings_169=c.slot(U);
let v_stageCount_170=c.slot(U);
let v_stage_171=Cell::new(U);
let v_stages_172=Cell::new(U);
let v_payload_173=c.slot(U);
let v_confirmedSettings_174=Cell::new(U);
let v_offset_175=Cell::new(U);
let v_confirmed_176=Cell::new(U);
let v_dpiStages_177=Cell::new(U);
c.assign(v_settings_169,c.wait(c.method(this,S("readLegacySettings"),&[])?)?);
c.assign(v_stageCount_170,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[{let left=c.get(c.get(c.val(v_settings_169),S("data"))?,D(11.0))?;if left.nil(){D(1.0)}else{left}},D(1.0)])?,D(4.0)])?);
store(&v_stage_171,c.method(c.global("Math"),S("min"),&[{let left=c.get(c.get(c.val(v_settings_169),S("data"))?,D(20.0))?;if left.nil(){D(0.0)}else{left}},D(c.num(c.val(v_stageCount_170))-c.num(D(1.0)))])?);
store(&v_stages_172,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(4.0))]),c.func(v_callback_178,false,Some(this),&[v_settings_169])])?);
let _={let obj=v_stages_172.get();let key=v_stage_171.get();c.set(obj,key,v_dpi_168.get())?};
c.assign(v_payload_173,c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoLegacyRequest")?,U,&[D(5.0),c.get(c.val(v_settings_169),S("profile"))?])?);
let _={let obj=c.val(v_payload_173);let key=D(8.0);c.set(obj,key,c.val(v_stageCount_170))?};
let _=c.method(c.method(v_stages_172.get(),S("flatMap"),&[c.func(v_callback_185,false,Some(this),&[v_stageCount_170])])?,S("forEach"),&[c.func(v_callback_182,false,Some(this),&[v_payload_173])])?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_REPORT_ID")?,c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"buffer")?,U,&[c.val(v_payload_173)])?])?)?;
store(&v_confirmedSettings_174,c.wait(c.method(this,S("readLegacySettings"),&[])?)?);
store(&v_offset_175,c.add(D(12.0),D(c.num(v_stage_171.get())*c.num(D(2.0)))));
store(&v_confirmed_176,c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoLegacyDecodeDpi")?,U,&[c.get(c.get(v_confirmedSettings_174.get(),S("data"))?,v_offset_175.get())?,c.get(c.get(v_confirmedSettings_174.get(),S("data"))?,c.add(v_offset_175.get(),D(1.0)))?])?);
if c.truth(B(!c.eq(v_confirmed_176.get(),v_dpi_168.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_176.get(),S(" DPI instead of "),v_dpi_168.get(),S(" DPI.")])])?);}
store(&v_dpiStages_177,'v_opt_188: {{let recv=c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_188 U;}optional},S("dpiStages"))?;if recv.nil(){break 'v_opt_188 U;}c.method(recv,S("slice"),&[])?}});
if c.truth(v_dpiStages_177.get()){let _={let obj=v_dpiStages_177.get();let key=v_stage_171.get();c.set(obj,key,v_confirmed_176.get())?};}
let _=c.method(this,S("patch"),&[c.obj(&[(S("dpi"),v_confirmed_176.get()),
(S("dpiStages"),v_dpiStages_177.get())])])?;
return Ok(v_confirmed_176.get());
}
Ok(U)
}
// NinjutsoHidClient_ensureEffectiveProductId @ 496
fn v_NinjutsoHidClient_ensureEffectiveProductId_189(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_190=Cell::new(U);
if c.truth(B(!c.eq(c.get(this,S("effectiveProductId"))?,Null))){return Ok(c.get(this,S("effectiveProductId"))?);}
if c.truth(B(!c.truth(c.method(this,S("isWireless"),&[])?))){return Ok({let obj=this;let key=S("effectiveProductId");c.set(obj,key,c.get(c.get(this,S("device"))?,S("productId"))?)?});}
if c.truth(c.method(this,S("isLegacy"),&[])?){{
let v_payload_191=Cell::new(U);
let v_response_192=Cell::new(U);
store(&v_payload_191,c.new_(c.global("Uint8Array"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_PAYLOAD_LENGTH")?])?);
let _=c.method(v_payload_191.get(),S("set"),&[c.list(&[D(40.0),D(0.0),D(0.0),D(1.0),D(0.0),D(0.0),D(2.0)])])?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_REPORT_ID")?,c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"buffer")?,U,&[v_payload_191.get()])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"delay")?,U,&[D(5.0)])?)?;
store(&v_response_192,c.wait(c.method(this,S("receiveLegacyReply"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_REPORT_ID")?,D(40.0)])?)?);
return Ok({let obj=this;let key=S("effectiveProductId");c.set(obj,key,D((c.int(D((c.int(c.method(v_response_192.get(),S("getUint8"),&[D(10.0)])?)<<(c.int(D(8.0))&31))as f64))|c.int(c.method(v_response_192.get(),S("getUint8"),&[D(9.0)])?))as f64))?});
}}
store(&v_response_190,c.wait(c.method(this,S("readCurrent"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("pairedProductId"))?])?)?);
return Ok({let obj=this;let key=S("effectiveProductId");c.set(obj,key,D((c.int(D((c.int(c.get(v_response_190.get(),D(1.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_response_190.get(),D(0.0))?))as f64))?});
}
Ok(U)
}
// NinjutsoHidClient_readCurrent @ 512
fn v_NinjutsoHidClient_readCurrent_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_194=Cell::new(U);
let v_args_195=Cell::new(U);
let v_attempts_196=Cell::new(U);
store(&v_command_194,arg(args,0));
let v_v_197=arg(args,1);store(&v_args_195,if v_v_197.undef(){c.list(&[])}else{v_v_197});
let v_v_198=arg(args,2);store(&v_attempts_196,if v_v_198.undef(){D(4.0)}else{v_v_198});
{
let v_profileCommands_199=Cell::new(U);
let v_request_200=Cell::new(U);
store(&v_profileCommands_199,c.new_(c.global("Set"),&[c.list(&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("activeDpiStage"))?,c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("dpiStageCount"))?,c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("dpi"))?,c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("pollingRate"))?,c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("liftOffDistance"))?,c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("angleTuning"))?,c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("motionSync"))?,c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("systemMode"))?,c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("hyperClick"))?,c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("slamClick"))?,c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("opticalEngine"))?,c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("sleepMinutes"))?,c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("lightingMode"))?,c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("lightingColor"))?,c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("lightingState"))?,c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("lightingSpeed"))?,c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("lightingBrightness"))?])])?);
store(&v_request_200,c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoBuildRequest")?,U,&[v_command_194.get(),{if c.truth(c.method(v_profileCommands_199.get(),S("has"),&[v_command_194.get()])?){c.get(this,S("profile"))?}else{D(0.0)}},v_args_195.get()])?);
{let v_attempt_202=Cell::new(U);store(&v_attempt_202,D(0.0));'v_loop_201: while c.truth(B(c.cmp(v_attempt_202.get(),v_attempts_196.get())<0.0)){c.step()?;'v_loop_201_next: {{
let v_response_203=Cell::new(U);
let v_value_204=Cell::new(U);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_REPORT_ID")?,c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"buffer")?,U,&[v_request_200.get()])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"delay")?,U,&[{if c.truth(B(c.eq(v_attempt_202.get(),D(0.0)))){c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"RESPONSE_DELAY_MS")?}else{c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"RETRY_DELAY_MS")?}}])?)?;
store(&v_response_203,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_REPORT_ID")?])?)?);
store(&v_value_204,c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoResponseValue")?,U,&[v_response_203.get(),v_command_194.get()])?);
if c.truth(v_value_204.get()){return Ok(v_value_204.get());}
}}let _={let old=v_attempt_202.get();let new=c.add(old,D(1.0));store(&v_attempt_202,new);old};}}
return Err(c.new_(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"NinjutsoCommandTimeoutError")?,&[c.concat(&[S("The Ninjutso mouse did not answer command 0x"),c.method(v_command_194.get(),S("toString"),&[D(16.0)])?,S(".")])])?);
}
Ok(U)
}
// NinjutsoHidClient_confirmCurrent @ 543
fn v_NinjutsoHidClient_confirmCurrent_205(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_206=Cell::new(U);
let v_args_207=Cell::new(U);
store(&v_command_206,arg(args,0));
let v_v_208=arg(args,1);store(&v_args_207,if v_v_208.undef(){c.list(&[])}else{v_v_208});
{

return Ok(c.wait(c.method(this,S("readCurrent"),&[v_command_206.get(),v_args_207.get(),c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"CONFIRM_ATTEMPTS")?])?)?);
}
Ok(U)
}
// NinjutsoHidClient_readCurrentOptional @ 546
fn v_NinjutsoHidClient_readCurrentOptional_209(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_210=Cell::new(U);
let v_args_211=Cell::new(U);
store(&v_command_210,arg(args,0));
let v_v_212=arg(args,1);store(&v_args_211,if v_v_212.undef(){c.list(&[])}else{v_v_212});
{

{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.method(this,S("readCurrent"),&[v_command_210.get(),v_args_211.get(),D(1.0)])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_213=Cell::new(U);store(&v_error_213,caught);{

if c.truth(B(c.is_a(v_error_213.get(),c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"NinjutsoCommandTimeoutError")?))){return Ok(Flow::Return(Null));}
return Err(v_error_213.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// NinjutsoHidClient_sendCurrent @ 558
fn v_NinjutsoHidClient_sendCurrent_214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_215=Cell::new(U);
let v_args_216=Cell::new(U);
store(&v_command_215,arg(args,0));
store(&v_args_216,arg(args,1));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_REPORT_ID")?,c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"buffer")?,U,&[c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoBuildRequest")?,U,&[v_command_215.get(),c.get(this,S("profile"))?,v_args_216.get()])?])?])?)?;
}
Ok(U)
}
// callback @ 562
fn v_callback_223(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_218=caps[0];
let v_write_219=caps[1];
let v_enabled_221=caps[2];
let v_read_220=caps[3];
let v_key_222=caps[4];


{
let v_confirmed_224=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(c.method(this,S("isLegacy"),&[])?){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.val(v_label_218),S(" is not available on Sora V2.")])])?);}
let _=c.wait(c.method(this,S("sendCurrent"),&[c.val(v_write_219),c.list(&[{if c.truth(c.val(v_enabled_221)){D(1.0)}else{D(0.0)}}])])?)?;
store(&v_confirmed_224,B(c.eq(c.get(c.wait(c.method(this,S("confirmCurrent"),&[c.val(v_read_220)])?)?,D(0.0))?,D(1.0))));
if c.truth(B(!c.eq(v_confirmed_224.get(),c.val(v_enabled_221)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left "),c.val(v_label_218),S(" "),{if c.truth(v_confirmed_224.get()){S("on")}else{S("off")}},S(".")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(c.val(v_key_222),v_confirmed_224.get())])])?;
return Ok(v_confirmed_224.get());
}
Ok(U)
}
// NinjutsoHidClient_setCurrentOption @ 561
fn v_NinjutsoHidClient_setCurrentOption_217(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_218=c.slot(U);
let v_write_219=c.slot(U);
let v_read_220=c.slot(U);
let v_enabled_221=c.slot(U);
let v_key_222=c.slot(U);
c.assign(v_label_218,arg(args,0));
c.assign(v_write_219,arg(args,1));
c.assign(v_read_220,arg(args,2));
c.assign(v_enabled_221,arg(args,3));
c.assign(v_key_222,arg(args,4));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_223,true,Some(this),&[v_label_218,v_write_219,v_enabled_221,v_read_220,v_key_222])])?)?);
}
Ok(U)
}
// callback @ 594
fn v_callback_236(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___237=Cell::new(U);
let v_index_238=Cell::new(U);
store(&v___237,arg(args,0));
store(&v_index_238,arg(args,1));
Ok(v_index_238.get())
}
// NinjutsoHidClient_readCurrentLighting @ 574
fn v_NinjutsoHidClient_readCurrentLighting_225(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_direct_226=Cell::new(U);
store(&v_direct_226,arg(args,0));
{
let v_state_227=Cell::new(U);
let v_modeReply_228=Cell::new(U);
let v_speedReply_229=Cell::new(U);
let v_colorReply_230=Cell::new(U);
let v_brightnessReply_231=Cell::new(U);
let v_modeMap_232=Cell::new(U);
let v_selected_233=Cell::new(U);
let v_effects_234=Cell::new(U);
store(&v_state_227,c.wait(c.method(this,S("readCurrentOptional"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("lightingState"))?])?)?);
if c.truth(B(!c.truth(v_state_227.get()))){return Ok(Null);}
store(&v_modeReply_228,c.wait(c.method(this,S("readCurrentOptional"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("lightingMode"))?])?)?);
store(&v_speedReply_229,c.wait(c.method(this,S("readCurrentOptional"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("lightingSpeed"))?])?)?);
store(&v_colorReply_230,c.wait(c.method(this,S("readCurrentOptional"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("lightingColor"))?])?)?);
store(&v_brightnessReply_231,{if c.truth(v_direct_226.get()){c.wait(c.method(this,S("readCurrentOptional"),&[c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_COMMAND")?,S("lightingBrightness"))?])?)?}else{Null}});
store(&v_modeMap_232,c.list(&[Null,S("Static"),S("Cycling"),S("Wave")]));
store(&v_selected_233,{if c.truth(B(c.eq(c.get(v_state_227.get(),D(0.0))?,D(0.0)))){S("Off")}else{{let left=c.get(v_modeMap_232.get(),{let left='v_opt_235: {c.get({let optional=v_modeReply_228.get();if optional.nil(){break 'v_opt_235 U;}optional},D(0.0))?};if left.nil(){D(0.0)}else{left}})?;if left.nil(){S("Static")}else{left}}}});
store(&v_effects_234,{if c.truth(v_direct_226.get()){c.list(&[S("Off"),S("Static"),S("Wave")])}else{c.list(&[S("Off"),S("Static"),S("Cycling"),S("Wave")])}});
return Ok(c.obj(&[(S("zone"),S("Receiver")),
(S("modes"),v_effects_234.get()),
(S("mode"),v_selected_233.get()),
(S("color"),{if c.truth(v_colorReply_230.get()){c.method(this,S("rgbToHex"),&[c.get(v_colorReply_230.get(),D(0.0))?,c.get(v_colorReply_230.get(),D(1.0))?,c.get(v_colorReply_230.get(),D(2.0))?])?}else{Null}}),
(S("color2"),Null),
(S("colorModes"),c.list(&[S("Static")])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[S("Cycling"),S("Wave")])),
(S("speeds"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(21.0))]),c.func(v_callback_236,false,Some(this),&[])])?),
(S("speed"),{if c.truth(v_speedReply_229.get()){D(c.num(D(20.0))-c.num({let left=c.get(v_speedReply_229.get(),D(0.0))?;if left.nil(){D(10.0)}else{left}}))}else{Null}}),
(S("brightness"),{if c.truth(v_brightnessReply_231.get()){D(c.num({let left=c.get(v_brightnessReply_231.get(),D(0.0))?;if left.nil(){D(1.0)}else{left}})*c.num(D(25.0)))}else{Null}}),
(S("brightnessLevels"),{if c.truth(v_direct_226.get()){c.list(&[D(25.0),D(50.0),D(75.0),D(100.0)])}else{c.list(&[])}})]));
}
Ok(U)
}
// callback @ 601
fn v_callback_243(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_244=Cell::new(U);
store(&v_value_244,arg(args,0));
Ok(c.method(c.method(v_value_244.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// NinjutsoHidClient_rgbToHex @ 600
fn v_NinjutsoHidClient_rgbToHex_239(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_red_240=Cell::new(U);
let v_green_241=Cell::new(U);
let v_blue_242=Cell::new(U);
store(&v_red_240,arg(args,0));
store(&v_green_241,arg(args,1));
store(&v_blue_242,arg(args,2));
{

return Ok(c.concat(&[S("#"),c.method(c.method(c.list(&[v_red_240.get(),v_green_241.get(),v_blue_242.get()]),S("map"),&[c.func(v_callback_243,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]));
}
Ok(U)
}
// callback @ 606
fn v_callback_247(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_246=caps[0];
let v_offset_248=Cell::new(U);
store(&v_offset_248,arg(args,0));
Ok(c.method(c.global("Number"),S("parseInt"),&[c.method(c.val(v_value_246),S("slice"),&[v_offset_248.get(),c.add(v_offset_248.get(),D(2.0))])?,D(16.0)])?)
}
// NinjutsoHidClient_hexToRgb @ 603
fn v_NinjutsoHidClient_hexToRgb_245(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_246=c.slot(U);
c.assign(v_value_246,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.pattern("^#[0-9a-f]{6}$","i"),S("test"),&[c.val(v_value_246)])?))){return Err(c.new_(c.global("Error"),&[S("Lighting colour must be a six-digit hex colour.")])?);}
return Ok(c.method(c.list(&[D(1.0),D(3.0),D(5.0)]),S("map"),&[c.func(v_callback_247,false,Some(this),&[v_value_246])])?);
}
Ok(U)
}
// NinjutsoHidClient_setControl @ 608
fn v_NinjutsoHidClient_setControl_249(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resume_250=Cell::new(U);
store(&v_resume_250,arg(args,0));
{
let v_payload_251=Cell::new(U);
store(&v_payload_251,c.new_(c.global("Uint8Array"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_CONTROL_PAYLOAD_LENGTH")?])?);
let _=c.method(v_payload_251.get(),S("set"),&[{if c.truth(v_resume_250.get()){c.list(&[D(28.0),D(27.0),D(0.0),D(0.0),D(1.0)])}else{c.list(&[D(27.0),D(26.0),D(0.0),D(0.0),D(1.0)])}}])?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_CONTROL_REPORT_ID")?,c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"buffer")?,U,&[v_payload_251.get()])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"delay")?,U,&[D(30.0)])?)?;
}
Ok(U)
}
// NinjutsoHidClient_receiveLegacyReply @ 615
fn v_NinjutsoHidClient_receiveLegacyReply_252(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_253=Cell::new(U);
let v_command_254=Cell::new(U);
store(&v_reportId_253,arg(args,0));
store(&v_command_254,arg(args,1));
{
let v_bytes_255=Cell::new(U);
store(&v_bytes_255,c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoLegacyReply")?,U,&[c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[v_reportId_253.get()])?)?,v_reportId_253.get(),v_command_254.get()])?);
return Ok(c.new_(c.global("DataView"),&[c.get(v_bytes_255.get(),S("buffer"))?,c.get(v_bytes_255.get(),S("byteOffset"))?,c.get(v_bytes_255.get(),S("byteLength"))?])?);
}
Ok(U)
}
// callback @ 640
fn v_callback_269(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_total_270=Cell::new(U);
let v_value_271=Cell::new(U);
store(&v_total_270,arg(args,0));
store(&v_value_271,arg(args,1));
Ok(c.add(v_total_270.get(),v_value_271.get()))
}
// NinjutsoHidClient_readLegacySettings @ 619
fn v_NinjutsoHidClient_readLegacySettings_256(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_profileRequest_257=Cell::new(U);
let v_profileReply_258=Cell::new(U);
let v_profile_259=Cell::new(U);
let v_compact_260=Cell::new(U);
let v_payloadLength_261=Cell::new(U);
let v_request_262=Cell::new(U);
let v_response_263=Cell::new(U);
let v_bytes_264=Cell::new(U);
let v_sumEnd_265=Cell::new(U);
let v_checksumOffset_266=Cell::new(U);
let v_sum_267=Cell::new(U);
let v_expected_268=Cell::new(U);
store(&v_profileRequest_257,c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoLegacyRequest")?,U,&[D(13.0)])?);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_REPORT_ID")?,c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"buffer")?,U,&[v_profileRequest_257.get()])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"delay")?,U,&[D(15.0)])?)?;
store(&v_profileReply_258,c.wait(c.method(this,S("receiveLegacyReply"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_REPORT_ID")?,D(13.0)])?)?);
if c.truth(B(c.eq(c.method(v_profileReply_258.get(),S("getUint8"),&[D(9.0)])?,D(0.0)))){{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_REPORT_ID")?,c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"buffer")?,U,&[v_profileRequest_257.get()])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"delay")?,U,&[D(15.0)])?)?;
let _={store(&v_profileReply_258,c.wait(c.method(this,S("receiveLegacyReply"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_REPORT_ID")?,D(13.0)])?)?)};
}}
store(&v_profile_259,c.method(v_profileReply_258.get(),S("getUint8"),&[D(9.0)])?);
store(&v_compact_260,B(c.eq(c.get(c.get(this,S("device"))?,S("productName"))?,S("Ninjutso Sora V2 8K"))));
store(&v_payloadLength_261,{if c.truth(v_compact_260.get()){D(73.0)}else{D(703.0)}});
store(&v_request_262,c.new_(c.global("Uint8Array"),&[v_payloadLength_261.get()])?);
let _=c.method(v_request_262.get(),S("set"),&[c.list(&[D(38.0),D(0.0),D(0.0),D(1.0),D(0.0),v_profile_259.get()])])?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[D(4.0),c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"buffer")?,U,&[v_request_262.get()])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"delay")?,U,&[D(90.0)])?)?;
store(&v_response_263,c.wait(c.method(this,S("receiveLegacyReply"),&[D(4.0),D(38.0)])?)?);
store(&v_bytes_264,c.new_(c.global("Uint8Array"),&[c.get(v_response_263.get(),S("buffer"))?,c.get(v_response_263.get(),S("byteOffset"))?,c.get(v_response_263.get(),S("byteLength"))?])?);
store(&v_sumEnd_265,{if c.truth(v_compact_260.get()){D(71.0)}else{D(701.0)}});
store(&v_checksumOffset_266,{if c.truth(v_compact_260.get()){D(72.0)}else{D(702.0)}});
store(&v_sum_267,c.method(c.method(v_bytes_264.get(),S("slice"),&[D(0.0),v_sumEnd_265.get()])?,S("reduce"),&[c.func(v_callback_269,false,Some(this),&[]),D(0.0)])?);
store(&v_expected_268,D((c.int(D((c.int({let left=c.get(v_bytes_264.get(),c.add(v_checksumOffset_266.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_bytes_264.get(),v_checksumOffset_266.get())?;if left.nil(){D(0.0)}else{left}}))as f64));
if c.truth(B(!c.eq(v_sum_267.get(),v_expected_268.get()))){return Err(c.new_(c.global("Error"),&[S("The Sora V2 settings checksum did not match.")])?);}
return Ok(c.obj(&[(S("profile"),v_profile_259.get()),
(S("data"),c.method(v_bytes_264.get(),S("slice"),&[D(9.0)])?)]));
}
Ok(U)
}
// callback @ 653
fn v_callback_279(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_response_278=caps[0];
let v_offset_280=Cell::new(U);
store(&v_offset_280,arg(args,0));
Ok(c.method(c.method(c.method(c.val(v_response_278),S("getUint8"),&[v_offset_280.get()])?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// callback @ 647
fn v_callback_275(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_selector_276=Cell::new(U);
store(&v_selector_276,arg(args,0));
{
let v_request_277=Cell::new(U);
let v_response_278=c.slot(U);
store(&v_request_277,c.call(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"ninjutsoLegacyRequest")?,U,&[D(9.0)])?);
let _={let obj=v_request_277.get();let key=D(6.0);c.set(obj,key,v_selector_276.get())?};
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_REPORT_ID")?,c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"buffer")?,U,&[v_request_277.get()])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"delay")?,U,&[D(15.0)])?)?;
c.assign(v_response_278,c.wait(c.method(this,S("receiveLegacyReply"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_REPORT_ID")?,D(9.0)])?)?);
return Ok(c.method(c.method(c.method(c.list(&[D(12.0),D(11.0),D(10.0),D(9.0)]),S("map"),&[c.func(v_callback_279,false,Some(this),&[v_response_278])])?,S("join"),&[S("")])?,S("toUpperCase"),&[])?);
}
Ok(U)
}
// NinjutsoHidClient_readLegacyFirmware @ 646
fn v_NinjutsoHidClient_readLegacyFirmware_272(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_read_273=Cell::new(U);
let v_versions_274=Cell::new(U);
store(&v_read_273,c.func(v_callback_275,true,Some(this),&[]));
store(&v_versions_274,c.list(&[c.concat(&[S("Mouse "),c.wait(c.call(v_read_273.get(),U,&[{if c.truth(c.method(this,S("isWireless"),&[])?){D(0.0)}else{D(4.0)}}])?)?,S("")])]));
if c.truth(c.method(this,S("isWireless"),&[])?){let _=c.method(v_versions_274.get(),S("push"),&[c.concat(&[S("Receiver "),c.wait(c.call(v_read_273.get(),U,&[D(4.0)])?)?,S("")])])?;}
return Ok(v_versions_274.get());
}
Ok(U)
}
// callback @ 661
fn v_callback_283(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_284=Cell::new(U);
store(&v_value_284,arg(args,0));
Ok(c.method(c.method(v_value_284.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// NinjutsoHidClient_decodeFirmware @ 660
fn v_NinjutsoHidClient_decodeFirmware_281(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_282=Cell::new(U);
store(&v_bytes_282,arg(args,0));
{

return Ok(c.method(c.method(c.method(c.method(c.list(&{let mut v_v_285=Vec::new();v_v_285.extend(c.items(c.method(v_bytes_282.get(),S("slice"),&[D(0.0),D(3.0)])?)?);v_v_285}),S("reverse"),&[])?,S("map"),&[c.func(v_callback_283,false,Some(this),&[])])?,S("join"),&[S("")])?,S("toUpperCase"),&[])?);
}
Ok(U)
}
// NinjutsoHidClient_legacyRate @ 663
fn v_NinjutsoHidClient_legacyRate_286(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_287=Cell::new(U);
store(&v_code_287,arg(args,0));
{

return Ok({let left=c.get(c.list(&[D(1000.0),D(2000.0),D(4000.0),D(8000.0)]),v_code_287.get())?;if left.nil(){D(1000.0)}else{left}});
}
Ok(U)
}
// NinjutsoHidClient_decodeLod @ 666
fn v_NinjutsoHidClient_decodeLod_288(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_289=Cell::new(U);
store(&v_code_289,arg(args,0));
{

return Ok({let left=c.get(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"LOD_VALUES")?,v_code_289.get())?;if left.nil(){S("Medium")}else{left}});
}
Ok(U)
}
// NinjutsoHidClient_signedByte @ 669
fn v_NinjutsoHidClient_signedByte_290(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_291=Cell::new(U);
store(&v_value_291,arg(args,0));
{

return Ok({if c.truth(B(c.cmp(v_value_291.get(),D(128.0))>=0.0)){D(c.num(v_value_291.get())-c.num(D(256.0)))}else{v_value_291.get()}});
}
Ok(U)
}
// NinjutsoHidClient_patch @ 672
fn v_NinjutsoHidClient_patch_292(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changes_293=Cell::new(U);
store(&v_changes_293,arg(args,0));
{

if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_294=c.obj(&[]);c.copy(v_obj_294,c.get(this,S("lastStatus"))?)?;
c.copy(v_obj_294,v_changes_293.get())?;v_obj_294})?};}
}
Ok(U)
}
// callback @ 678
fn v_callback_298(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// NinjutsoHidClient_run @ 676
fn v_NinjutsoHidClient_run_295(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_296=Cell::new(U);
store(&v_task_296,arg(args,0));
{
let v_started_297=Cell::new(U);
store(&v_started_297,c.method(c.get(this,S("queue"))?,S("then"),&[v_task_296.get(),v_task_296.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_started_297.get(),S("catch"),&[c.func(v_callback_298,false,Some(this),&[])])?)?};
return Ok(c.wait(v_started_297.get())?);
}
Ok(U)
}
// NinjutsoHidClient_fields @ 0
fn v_NinjutsoHidClient_fields_299(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("canDisableSleep");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("profile");c.set(obj,key,D(1.0))?};
let _={let obj=this;let key=S("effectiveProductId");c.set(obj,key,Null)?};
}
Ok(U)
}
