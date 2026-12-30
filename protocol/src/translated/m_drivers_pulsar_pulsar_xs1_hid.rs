// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/pulsar/pulsar-xs1-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_pulsar_pulsar_xs1_hid","RESPONSE_ATTEMPTS",D(5.0));
c.define("m_drivers_pulsar_pulsar_xs1_hid","RESPONSE_DELAY_MS",D(25.0));
c.define("m_drivers_pulsar_pulsar_xs1_hid","DPI_VALUE_OFFSET",D(7.0));
c.define("m_drivers_pulsar_pulsar_xs1_hid","EIGHT_K_RECEIVER_PRODUCT_ID",D(21507.0));
c.define("m_drivers_pulsar_pulsar_xs1_hid","EIGHT_K_POLLING_RATES",c.list(&{let mut v_v_1=Vec::new();v_v_1.extend(c.items(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_XS1_POLLING_RATES")?)?);v_v_1.push(D(2000.0));v_v_1.push(D(4000.0));v_v_1.push(D(8000.0));v_v_1}));
c.define("m_drivers_pulsar_pulsar_xs1_hid","XS1_PRODUCT_NAMES",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(13316.0),S("Pulsar X2A v3")]),c.list(&[D(21506.0),S("Pulsar X3 M")]),c.list(&[c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"EIGHT_K_RECEIVER_PRODUCT_ID")?,S("Pulsar 8K Dongle")]),c.list(&[D(21510.0),S("Pulsar CrazyLight 8K Dongle")])])])?);
c.define("m_drivers_pulsar_pulsar_xs1_hid","LIFT_OFF_DISTANCES",c.list(&[c.list(&[D(7.0),S("Low")]),c.list(&[D(10.0),S("Medium")]),c.list(&[D(20.0),S("High")])]));
c.define("m_drivers_pulsar_pulsar_xs1_hid","QUERY",c.literal("{\"version\":[1,135,4],\"dpi\":[5,130,5],\"stage\":[5,129,2],\"motionSync\":[7,133,2],\"rippleControl\":[7,131,2],\"angleSnapping\":[7,132,2],\"liftOffDistance\":[7,130,3],\"debounce\":[4,131,3],\"battery\":[8,129,1],\"pollingRate\":[8,133,3]}")?);
c.define("m_drivers_pulsar_pulsar_xs1_hid","WRITE",c.obj(&[(S("dpi"),c.func(v_callback_2,false,Some(this),&[])),
(S("stage"),c.func(v_callback_4,false,Some(this),&[])),
(S("motionSync"),c.func(v_callback_6,false,Some(this),&[])),
(S("rippleControl"),c.func(v_callback_8,false,Some(this),&[])),
(S("angleSnapping"),c.func(v_callback_10,false,Some(this),&[])),
(S("liftOffDistance"),c.func(v_callback_12,false,Some(this),&[])),
(S("debounce"),c.func(v_callback_14,false,Some(this),&[]))]));
c.define("m_drivers_pulsar_pulsar_xs1_hid","PulsarXs1HidClient",{let class=c.class("PulsarXs1HidClient",U,c.func(v_PulsarXs1HidClient_fields_147,false,None,&[]),c.func(v_PulsarXs1HidClient_constructor_16,false,None,&[]),&[(true,false,"isSupported",c.func(v_PulsarXs1HidClient_isSupported_18,false,None,&[])),
(false,false,"open",c.func(v_PulsarXs1HidClient_open_32,true,None,&[])),
(false,false,"close",c.func(v_PulsarXs1HidClient_close_33,true,None,&[])),
(false,false,"describeCollections",c.func(v_PulsarXs1HidClient_describeCollections_34,false,None,&[])),
(false,false,"readDeviceInfo",c.func(v_PulsarXs1HidClient_readDeviceInfo_46,true,None,&[])),
(false,false,"readStatus",c.func(v_PulsarXs1HidClient_readStatus_47,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_PulsarXs1HidClient_getDpiOptions_70,false,None,&[])),
(false,false,"setDpi",c.func(v_PulsarXs1HidClient_setDpi_71,true,None,&[])),
(false,false,"setMotionSync",c.func(v_PulsarXs1HidClient_setMotionSync_76,true,None,&[])),
(false,false,"setRippleControl",c.func(v_PulsarXs1HidClient_setRippleControl_78,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_PulsarXs1HidClient_setAngleSnapping_80,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_PulsarXs1HidClient_setLiftOffDistance_82,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_PulsarXs1HidClient_setDebounceTime_89,true,None,&[])),
(false,false,"setFlag",c.func(v_PulsarXs1HidClient_setFlag_92,true,None,&[])),
(false,false,"query",c.func(v_PulsarXs1HidClient_query_99,true,None,&[])),
(false,false,"send",c.func(v_PulsarXs1HidClient_send_105,true,None,&[])),
(false,false,"exchange",c.func(v_PulsarXs1HidClient_exchange_111,true,None,&[])),
(false,false,"write",c.func(v_PulsarXs1HidClient_write_119,true,None,&[])),
(false,false,"delay",c.func(v_PulsarXs1HidClient_delay_122,false,None,&[])),
(false,false,"copyDataView",c.func(v_PulsarXs1HidClient_copyDataView_126,false,None,&[])),
(false,false,"patch",c.func(v_PulsarXs1HidClient_patch_128,false,None,&[])),
(false,false,"decodeLiftOffDistance",c.func(v_PulsarXs1HidClient_decodeLiftOffDistance_131,false,None,&[])),
(false,false,"decodeFirmware",c.func(v_PulsarXs1HidClient_decodeFirmware_137,false,None,&[])),
(false,false,"describe",c.func(v_PulsarXs1HidClient_describe_141,false,None,&[])),
(false,false,"describeError",c.func(v_PulsarXs1HidClient_describeError_145,false,None,&[]))]);class});
Ok(U)
}
// callback @ 34
fn v_callback_2(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_3=Cell::new(U);
store(&v_dpi_3,arg(args,0));
Ok(c.list(&[D(5.0),D(2.0),D(5.0),D(0.0),D(0.0),D(1.0),D((c.int(v_dpi_3.get())&c.int(D(255.0)))as f64),D((c.int(v_dpi_3.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_dpi_3.get())&c.int(D(255.0)))as f64),D((c.int(v_dpi_3.get())>>(c.int(D(8.0))&31))as f64)]))
}
// callback @ 38
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_5=Cell::new(U);
store(&v_stage_5,arg(args,0));
Ok(c.list(&[D(5.0),D(1.0),D(2.0),D(0.0),D(0.0),D(1.0),v_stage_5.get()]))
}
// callback @ 39
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_7=Cell::new(U);
store(&v_enabled_7,arg(args,0));
Ok(c.list(&[D(7.0),D(5.0),D(2.0),D(0.0),D(0.0),D(1.0),{if c.truth(v_enabled_7.get()){D(1.0)}else{D(0.0)}}]))
}
// callback @ 40
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_9=Cell::new(U);
store(&v_enabled_9,arg(args,0));
Ok(c.list(&[D(7.0),D(3.0),D(2.0),D(0.0),D(0.0),D(1.0),{if c.truth(v_enabled_9.get()){D(1.0)}else{D(0.0)}}]))
}
// callback @ 41
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_11=Cell::new(U);
store(&v_enabled_11,arg(args,0));
Ok(c.list(&[D(7.0),D(4.0),D(2.0),D(0.0),D(0.0),D(1.0),{if c.truth(v_enabled_11.get()){D(1.0)}else{D(0.0)}}]))
}
// callback @ 42
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_13=Cell::new(U);
store(&v_value_13,arg(args,0));
Ok(c.list(&[D(7.0),D(2.0),D(3.0),D(0.0),D(0.0),D(1.0),D(2.0),v_value_13.get()]))
}
// callback @ 43
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_15=Cell::new(U);
store(&v_milliseconds_15,arg(args,0));
Ok(c.list(&[D(4.0),D(3.0),D(3.0),D(0.0),D(0.0),D(1.0),v_milliseconds_15.get()]))
}
// PulsarXs1HidClient_constructor @ 50
fn v_PulsarXs1HidClient_constructor_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_17=Cell::new(U);
store(&v_device_17,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_17.get())?};
}
Ok(U)
}
// callback @ 59
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_25=Cell::new(U);
store(&v_report_25,arg(args,0));
Ok(B(c.eq(c.get(v_report_25.get(),S("reportId"))?,c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_XS1_FEATURE_REPORT_ID")?)))
}
// callback @ 58
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_23=Cell::new(U);
store(&v_collection_23,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_23.get(),S("usagePage"))?,D(65535.0)));if c.truth(left){B(c.eq(c.get(v_collection_23.get(),S("usage"))?,D(1.0)))}else{left}};if c.truth(left){c.method(c.get(v_collection_23.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_24,false,Some(this),&[])])?}else{left}})
}
// callback @ 60
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_29=Cell::new(U);
store(&v_report_29,arg(args,0));
Ok(B(c.eq(c.get(v_report_29.get(),S("reportId"))?,c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_CONFIG_REPORT_ID")?)))
}
// callback @ 61
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_31=Cell::new(U);
store(&v_report_31,arg(args,0));
Ok(B(c.eq(c.get(v_report_31.get(),S("reportId"))?,c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_CONFIG_REPORT_ID")?)))
}
// callback @ 60
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_27=Cell::new(U);
store(&v_collection_27,arg(args,0));
Ok({let left=c.method(c.get(v_collection_27.get(),S("inputReports"))?,S("some"),&[c.func(v_callback_28,false,Some(this),&[])])?;if c.truth(left){c.method(c.get(v_collection_27.get(),S("outputReports"))?,S("some"),&[c.func(v_callback_30,false,Some(this),&[])])?}else{left}})
}
// PulsarXs1HidClient_isSupported @ 53
fn v_PulsarXs1HidClient_isSupported_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_19=Cell::new(U);
store(&v_device_19,arg(args,0));
{
let v_hasXs1Feature_20=Cell::new(U);
let v_hasLegacyControl_21=Cell::new(U);
if c.truth({let left=B(!c.eq(c.get(v_device_19.get(),S("vendorId"))?,c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_VENDOR_ID")?));if !c.truth(left){B(!c.truth(c.method(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_XS1_PRODUCT_IDS")?,S("has"),&[c.get(v_device_19.get(),S("productId"))?])?))}else{left}}){return Ok(B(false));}
store(&v_hasXs1Feature_20,c.method(c.get(v_device_19.get(),S("collections"))?,S("some"),&[c.func(v_callback_22,false,Some(this),&[])])?);
store(&v_hasLegacyControl_21,c.method(c.get(v_device_19.get(),S("collections"))?,S("some"),&[c.func(v_callback_26,false,Some(this),&[])])?);
return Ok({let left=v_hasXs1Feature_20.get();if c.truth(left){B(!c.truth(v_hasLegacyControl_21.get()))}else{left}});
}
Ok(U)
}
// PulsarXs1HidClient_open @ 64
fn v_PulsarXs1HidClient_open_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// PulsarXs1HidClient_close @ 68
fn v_PulsarXs1HidClient_close_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 74
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_41=Cell::new(U);
store(&v_report_41,arg(args,0));
Ok(c.get(v_report_41.get(),S("reportId"))?)
}
// callback @ 75
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_43=Cell::new(U);
store(&v_report_43,arg(args,0));
Ok(c.get(v_report_43.get(),S("reportId"))?)
}
// callback @ 76
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_45=Cell::new(U);
store(&v_report_45,arg(args,0));
Ok(c.get(v_report_45.get(),S("reportId"))?)
}
// callback @ 73
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_36=Cell::new(U);
store(&v_collection_36,arg(args,0));
{
let v_inputIds_37=Cell::new(U);
let v_outputIds_38=Cell::new(U);
let v_featureIds_39=Cell::new(U);
store(&v_inputIds_37,c.method(c.get(v_collection_36.get(),S("inputReports"))?,S("map"),&[c.func(v_callback_40,false,Some(this),&[])])?);
store(&v_outputIds_38,c.method(c.get(v_collection_36.get(),S("outputReports"))?,S("map"),&[c.func(v_callback_42,false,Some(this),&[])])?);
store(&v_featureIds_39,c.method(c.get(v_collection_36.get(),S("featureReports"))?,S("map"),&[c.func(v_callback_44,false,Some(this),&[])])?);
return Ok(c.method(c.list(&[c.concat(&[S("usage 0x"),c.method(c.get(v_collection_36.get(),S("usagePage"))?,S("toString"),&[D(16.0)])?,S(":"),c.method(c.get(v_collection_36.get(),S("usage"))?,S("toString"),&[D(16.0)])?,S("")]),c.concat(&[S("in ["),{let left=c.method(v_inputIds_37.get(),S("join"),&[S(", ")])?;if !c.truth(left){S("none")}else{left}},S("]")]),c.concat(&[S("out ["),{let left=c.method(v_outputIds_38.get(),S("join"),&[S(", ")])?;if !c.truth(left){S("none")}else{left}},S("]")]),c.concat(&[S("feature ["),{let left=c.method(v_featureIds_39.get(),S("join"),&[S(", ")])?;if !c.truth(left){S("none")}else{left}},S("]")])]),S("join"),&[S(" · ")])?);
}
Ok(U)
}
// PulsarXs1HidClient_describeCollections @ 72
fn v_PulsarXs1HidClient_describeCollections_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.method(c.method(c.get(c.get(this,S("device"))?,S("collections"))?,S("map"),&[c.func(v_callback_35,false,Some(this),&[])])?,S("join"),&[S(" | ")])?;if !c.truth(left){S("No HID collections reported")}else{left}});
}
Ok(U)
}
// PulsarXs1HidClient_readDeviceInfo @ 85
fn v_PulsarXs1HidClient_readDeviceInfo_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _={let obj=this;let key=S("deviceInfo");c.set(obj,key,c.obj(&[(S("connection"),{if c.truth(c.method(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_XS1_WIRELESS_PRODUCT_IDS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?){S("Wireless")}else{S("Wired")}}),
(S("maximumPollingRateHz"),{if c.truth({let left=B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"EIGHT_K_RECEIVER_PRODUCT_ID")?));if !c.truth(left){B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,D(21510.0)))}else{left}}){D(8000.0)}else{D(1000.0)}})]))?};
return Ok(c.get(this,S("deviceInfo"))?);
}
Ok(U)
}
// callback @ 99
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 100
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 101
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 102
fn v_callback_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 103
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 104
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 105
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// PulsarXs1HidClient_readStatus @ 93
fn v_PulsarXs1HidClient_readStatus_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_info_48=Cell::new(U);
let v_battery_49=Cell::new(U);
let v_dpiReply_50=Cell::new(U);
let v_batteryPercent_51=Cell::new(U);
let v_version_52=Cell::new(U);
let v_motionSync_53=Cell::new(U);
let v_rippleControl_54=Cell::new(U);
let v_angleSnapping_55=Cell::new(U);
let v_liftOffDistance_56=Cell::new(U);
let v_debounce_57=Cell::new(U);
let v_pollingRate_58=Cell::new(U);
let v_supportedPollingRates_59=Cell::new(U);
let v_decodedPollingRate_60=Cell::new(U);
let v_pollingRateHz_61=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_info_48,{let left=c.get(this,S("deviceInfo"))?;if left.nil(){c.wait(c.method(this,S("readDeviceInfo"),&[])?)?}else{left}});
store(&v_battery_49,c.wait(c.method(this,S("query"),&[c.get(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"QUERY")?,S("battery"))?])?)?);
store(&v_dpiReply_50,c.wait(c.method(this,S("query"),&[c.get(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"QUERY")?,S("dpi"))?])?)?);
store(&v_batteryPercent_51,{if c.truth(B(c.cmp(c.get(v_battery_49.get(),D(6.0))?,D(100.0))<=0.0)){c.get(v_battery_49.get(),D(6.0))?}else{Null}});
store(&v_version_52,c.wait(c.method(c.method(this,S("query"),&[c.get(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"QUERY")?,S("version"))?])?,S("catch"),&[c.func(v_callback_62,false,Some(this),&[])])?)?);
store(&v_motionSync_53,c.wait(c.method(c.method(this,S("query"),&[c.get(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"QUERY")?,S("motionSync"))?])?,S("catch"),&[c.func(v_callback_63,false,Some(this),&[])])?)?);
store(&v_rippleControl_54,c.wait(c.method(c.method(this,S("query"),&[c.get(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"QUERY")?,S("rippleControl"))?])?,S("catch"),&[c.func(v_callback_64,false,Some(this),&[])])?)?);
store(&v_angleSnapping_55,c.wait(c.method(c.method(this,S("query"),&[c.get(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"QUERY")?,S("angleSnapping"))?])?,S("catch"),&[c.func(v_callback_65,false,Some(this),&[])])?)?);
store(&v_liftOffDistance_56,c.wait(c.method(c.method(this,S("query"),&[c.get(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"QUERY")?,S("liftOffDistance"))?])?,S("catch"),&[c.func(v_callback_66,false,Some(this),&[])])?)?);
store(&v_debounce_57,c.wait(c.method(c.method(this,S("query"),&[c.get(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"QUERY")?,S("debounce"))?])?,S("catch"),&[c.func(v_callback_67,false,Some(this),&[])])?)?);
store(&v_pollingRate_58,c.wait(c.method(c.method(this,S("query"),&[c.get(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"QUERY")?,S("pollingRate"))?])?,S("catch"),&[c.func(v_callback_68,false,Some(this),&[])])?)?);
store(&v_supportedPollingRates_59,{if c.truth(B(c.eq(c.get(v_info_48.get(),S("maximumPollingRateHz"))?,D(8000.0)))){c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"EIGHT_K_POLLING_RATES")?}else{c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_XS1_POLLING_RATES")?}});
store(&v_decodedPollingRate_60,{if c.truth(v_pollingRate_58.get()){c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarXs1DecodePollingRate")?,U,&[c.get(v_pollingRate_58.get(),D(7.0))?])?}else{Null}});
store(&v_pollingRateHz_61,{if c.truth({let left=B(!c.eq(v_decodedPollingRate_60.get(),Null));if c.truth(left){c.method(v_supportedPollingRates_59.get(),S("includes"),&[v_decodedPollingRate_60.get()])?}else{left}}){v_decodedPollingRate_60.get()}else{D(0.0)}});
return Ok({let obj=this;let key=S("lastStatus");c.set(obj,key,c.obj(&[(S("brand"),S("Pulsar")),
(S("name"),{let left=c.method(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"XS1_PRODUCT_NAMES")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if left.nil(){{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("Pulsar XS-1 mouse")}else{left}}}else{left}}),
(S("ui"),c.obj(&[(S("family"),S("pulsar")),
(S("hideUnsupportedPollingRates"),B(true)),
(S("pollingReadOnly"),B(true)),
(S("hideSleepCard"),B(true)),
(S("hideSignalCard"),B(true)),
(S("forceShowBattery"),B(true)),
(S("pollingNote"),{if c.truth(B(c.cmp(v_pollingRateHz_61.get(),D(0.0))>0.0)){S("The XS-1 polling readout is not hardware-verified. Polling changes are unavailable; check the rate in Pulsar's software.")}else{S("The XS-1 interface did not return a recognized polling rate. Polling changes are unavailable; check the rate in Pulsar's software.")}})])),
(S("batteryPercent"),v_batteryPercent_51.get()),
(S("batteryState"),{if c.truth(B(c.eq(v_batteryPercent_51.get(),Null))){S("Unknown")}else{{if c.truth(B(c.eq(v_batteryPercent_51.get(),D(100.0)))){S("Full")}else{S("Discharging")}}}}),
(S("dpi"),c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"readUint16LE")?,U,&[v_dpiReply_50.get(),c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"DPI_VALUE_OFFSET")?])?),
(S("pollingRateHz"),v_pollingRateHz_61.get()),
(S("supportedPollingRates"),c.list(&{let mut v_v_69=Vec::new();v_v_69.extend(c.items(v_supportedPollingRates_59.get())?);v_v_69})),
(S("activeProfile"),Null),
(S("connectionType"),c.get(v_info_48.get(),S("connection"))?),
(S("connectionDetail"),S("XS-1 feature-report interface")),
(S("motionSync"),{if c.truth(v_motionSync_53.get()){B(c.eq(c.get(v_motionSync_53.get(),D(7.0))?,D(1.0)))}else{Null}}),
(S("rippleControl"),{if c.truth(v_rippleControl_54.get()){B(c.eq(c.get(v_rippleControl_54.get(),D(7.0))?,D(1.0)))}else{Null}}),
(S("angleSnapping"),{if c.truth(v_angleSnapping_55.get()){B(c.eq(c.get(v_angleSnapping_55.get(),D(7.0))?,D(1.0)))}else{Null}}),
(S("debounceMs"),{if c.truth(v_debounce_57.get()){c.get(v_debounce_57.get(),D(7.0))?}else{Null}}),
(S("liftOffDistance"),c.method(this,S("decodeLiftOffDistance"),&[{if c.truth(v_liftOffDistance_56.get()){c.get(v_liftOffDistance_56.get(),D(8.0))?}else{D(0.0)}}])?),
(S("firmware"),c.list(&[c.method(this,S("decodeFirmware"),&[v_version_52.get()])?]))]))?});
}
Ok(U)
}
// PulsarXs1HidClient_getDpiOptions @ 142
fn v_PulsarXs1HidClient_getDpiOptions_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarXs1DpiOptions")?,U,&[])?);
}
Ok(U)
}
// PulsarXs1HidClient_setDpi @ 145
fn v_PulsarXs1HidClient_setDpi_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_72=Cell::new(U);
store(&v_dpi_72,arg(args,0));
{
let v_confirmed_73=Cell::new(U);
let v_confirmedX_74=Cell::new(U);
let v_confirmedY_75=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.method(this,S("getDpiOptions"),&[])?,S("includes"),&[v_dpi_72.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.method(v_dpi_72.get(),S("toLocaleString"),&[S("en-US")])?,S(" DPI is not supported by this Pulsar sensor.")])])?);
}}
let _=c.wait(c.method(this,S("send"),&[c.method(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"WRITE")?,S("dpi"),&[v_dpi_72.get()])?])?)?;
store(&v_confirmed_73,c.wait(c.method(this,S("query"),&[c.get(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"QUERY")?,S("dpi"))?])?)?);
store(&v_confirmedX_74,c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"readUint16LE")?,U,&[v_confirmed_73.get(),c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"DPI_VALUE_OFFSET")?])?);
store(&v_confirmedY_75,c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"readUint16LE")?,U,&[v_confirmed_73.get(),c.add(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"DPI_VALUE_OFFSET")?,D(2.0))])?);
if c.truth({let left=B(!c.eq(v_confirmedX_74.get(),v_dpi_72.get()));if !c.truth(left){B(!c.eq(v_confirmedY_75.get(),v_dpi_72.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(v_confirmedX_74.get(),S("toLocaleString"),&[S("en-US")])?,S(" DPI instead of "),c.method(v_dpi_72.get(),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("dpi"),v_confirmedX_74.get())])])?;
return Ok(v_confirmedX_74.get());
}
Ok(U)
}
// PulsarXs1HidClient_setMotionSync @ 159
fn v_PulsarXs1HidClient_setMotionSync_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_77=Cell::new(U);
store(&v_enabled_77,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"WRITE")?,S("motionSync"))?,c.get(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"QUERY")?,S("motionSync"))?,v_enabled_77.get(),S("motionSync"),S("Motion Sync")])?)?);
}
Ok(U)
}
// PulsarXs1HidClient_setRippleControl @ 162
fn v_PulsarXs1HidClient_setRippleControl_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_79=Cell::new(U);
store(&v_enabled_79,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"WRITE")?,S("rippleControl"))?,c.get(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"QUERY")?,S("rippleControl"))?,v_enabled_79.get(),S("rippleControl"),S("ripple control")])?)?);
}
Ok(U)
}
// PulsarXs1HidClient_setAngleSnapping @ 165
fn v_PulsarXs1HidClient_setAngleSnapping_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_81=Cell::new(U);
store(&v_enabled_81,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"WRITE")?,S("angleSnapping"))?,c.get(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"QUERY")?,S("angleSnapping"))?,v_enabled_81.get(),S("angleSnapping"),S("angle snapping")])?)?);
}
Ok(U)
}
// callback @ 169
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_liftOffDistance_83=caps[0];
let v_name_87=Cell::new(U);
let v_v_88=arg(args,0);store(&v_name_87,c.get(v_v_88,D(1.0))?);
Ok(B(c.eq(v_name_87.get(),c.val(v_liftOffDistance_83))))
}
// PulsarXs1HidClient_setLiftOffDistance @ 168
fn v_PulsarXs1HidClient_setLiftOffDistance_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_liftOffDistance_83=c.slot(U);
c.assign(v_liftOffDistance_83,arg(args,0));
{
let v_encoded_84=Cell::new(U);
let v_confirmed_85=Cell::new(U);
store(&v_encoded_84,c.method(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"LIFT_OFF_DISTANCES")?,S("find"),&[c.func(v_callback_86,false,Some(this),&[v_liftOffDistance_83])])?);
if c.truth(B(!c.truth(v_encoded_84.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support a "),c.method(c.val(v_liftOffDistance_83),S("toLowerCase"),&[])?,S(" lift-off distance.")])])?);
}}
let _=c.wait(c.method(this,S("send"),&[c.method(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"WRITE")?,S("liftOffDistance"),&[c.get(v_encoded_84.get(),D(0.0))?])?])?)?;
store(&v_confirmed_85,c.method(this,S("decodeLiftOffDistance"),&[c.get(c.wait(c.method(this,S("query"),&[c.get(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"QUERY")?,S("liftOffDistance"))?])?)?,D(8.0))?])?);
if c.truth(B(!c.eq(v_confirmed_85.get(),c.val(v_liftOffDistance_83)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_confirmed_85.get();if left.nil(){S("an unknown")}else{left}},S(" lift-off distance instead of "),c.method(c.val(v_liftOffDistance_83),S("toLowerCase"),&[])?,S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("liftOffDistance"),v_confirmed_85.get())])])?;
return Ok(v_confirmed_85.get());
}
Ok(U)
}
// PulsarXs1HidClient_setDebounceTime @ 181
fn v_PulsarXs1HidClient_setDebounceTime_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_debounceMs_90=Cell::new(U);
store(&v_debounceMs_90,arg(args,0));
{
let v_confirmed_91=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_debounceMs_90.get()])?));if !c.truth(left){B(c.cmp(v_debounceMs_90.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_debounceMs_90.get(),c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_XS1_DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This Pulsar model supports a debounce time from 0 to "),c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_XS1_DEBOUNCE_MAX_MS")?,S(" ms.")])])?);
}}
let _=c.wait(c.method(this,S("send"),&[c.method(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"WRITE")?,S("debounce"),&[v_debounceMs_90.get()])?])?)?;
store(&v_confirmed_91,c.get(c.wait(c.method(this,S("query"),&[c.get(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"QUERY")?,S("debounce"))?])?)?,D(7.0))?);
if c.truth(B(!c.eq(v_confirmed_91.get(),v_debounceMs_90.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_91.get(),S(" ms of debounce instead of "),v_debounceMs_90.get(),S(" ms.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("debounceMs"),v_confirmed_91.get())])])?;
return Ok(v_confirmed_91.get());
}
Ok(U)
}
// PulsarXs1HidClient_setFlag @ 193
fn v_PulsarXs1HidClient_setFlag_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_write_93=Cell::new(U);
let v_read_94=Cell::new(U);
let v_enabled_95=Cell::new(U);
let v_field_96=Cell::new(U);
let v_label_97=Cell::new(U);
store(&v_write_93,arg(args,0));
store(&v_read_94,arg(args,1));
store(&v_enabled_95,arg(args,2));
store(&v_field_96,arg(args,3));
store(&v_label_97,arg(args,4));
{
let v_confirmed_98=Cell::new(U);
let _=c.wait(c.method(this,S("send"),&[c.call(v_write_93.get(),U,&[v_enabled_95.get()])?])?)?;
store(&v_confirmed_98,B(c.eq(c.get(c.wait(c.method(this,S("query"),&[v_read_94.get()])?)?,D(7.0))?,D(1.0))));
if c.truth(B(!c.eq(v_confirmed_98.get(),v_enabled_95.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left "),v_label_97.get(),S(" "),{if c.truth(v_confirmed_98.get()){S("on")}else{S("off")}},S(".")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(v_field_96.get(),v_confirmed_98.get())])])?;
return Ok(v_confirmed_98.get());
}
Ok(U)
}
// callback @ 202
fn v_callback_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_100=caps[0];


Ok(c.method(this,S("exchange"),&[c.val(v_command_100)])?)
}
// callback @ 202
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_100=caps[0];


Ok(c.method(this,S("exchange"),&[c.val(v_command_100)])?)
}
// callback @ 203
fn v_callback_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// PulsarXs1HidClient_query @ 201
fn v_PulsarXs1HidClient_query_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_100=c.slot(U);
c.assign(v_command_100,arg(args,0));
{
let v_run_101=Cell::new(U);
store(&v_run_101,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_102,false,Some(this),&[v_command_100]),c.func(v_callback_103,false,Some(this),&[v_command_100])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_101.get(),S("catch"),&[c.func(v_callback_104,false,Some(this),&[])])?)?};
return Ok(c.wait(v_run_101.get())?);
}
Ok(U)
}
// callback @ 207
fn v_callback_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_106=caps[0];


Ok(c.method(this,S("write"),&[c.val(v_command_106)])?)
}
// callback @ 207
fn v_callback_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_106=caps[0];


Ok(c.method(this,S("write"),&[c.val(v_command_106)])?)
}
// callback @ 208
fn v_callback_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// PulsarXs1HidClient_send @ 206
fn v_PulsarXs1HidClient_send_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_106=c.slot(U);
c.assign(v_command_106,arg(args,0));
{
let v_run_107=Cell::new(U);
store(&v_run_107,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_108,false,Some(this),&[v_command_106]),c.func(v_callback_109,false,Some(this),&[v_command_106])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_107.get(),S("catch"),&[c.func(v_callback_110,false,Some(this),&[])])?)?};
let _=c.wait(v_run_107.get())?;
}
Ok(U)
}
// PulsarXs1HidClient_exchange @ 211
fn v_PulsarXs1HidClient_exchange_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_112=Cell::new(U);
store(&v_command_112,arg(args,0));
{
let v_packet_113=Cell::new(U);
let v_lastError_114=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_packet_113,c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarXs1EncodeRequest")?,U,&[v_command_112.get()])?);
store(&v_lastError_114,Null);
{let v_attempt_116=Cell::new(U);store(&v_attempt_116,D(0.0));'v_loop_115: while c.truth(B(c.cmp(v_attempt_116.get(),c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"RESPONSE_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_115_next: {{

{let result=match (||->Result<Flow,V>{{
let v_reply_117=Cell::new(U);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_XS1_FEATURE_REPORT_ID")?,v_packet_113.get()])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"RESPONSE_DELAY_MS")?])?)?;
store(&v_reply_117,c.method(this,S("copyDataView"),&[c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_XS1_FEATURE_REPORT_ID")?])?)?])?);
if c.truth(B(!c.eq(c.get(v_reply_117.get(),S("length"))?,c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_XS1_PACKET_LENGTH")?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Pulsar XS-1 device answered with "),c.get(v_reply_117.get(),S("length"))?,S(" bytes instead of "),c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_XS1_PACKET_LENGTH")?,S(".")])])?);
}}
return Ok(Flow::Return(v_reply_117.get()));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_118=Cell::new(U);store(&v_error_118,caught);{

let _={store(&v_lastError_114,v_error_118.get())};
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"RESPONSE_DELAY_MS")?])?)?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_115;},Flow::Continue=>{break 'v_loop_115_next;}}}
}}let _={let old=v_attempt_116.get();let new=c.add(old,D(1.0));store(&v_attempt_116,new);new};}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Pulsar XS-1 device did not answer "),c.method(this,S("describe"),&[v_command_112.get()])?,S(" after "),c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"RESPONSE_ATTEMPTS")?,S(" attempts. "),c.method(this,S("describeError"),&[v_lastError_114.get()])?,S("")])])?);
}
Ok(U)
}
// PulsarXs1HidClient_write @ 232
fn v_PulsarXs1HidClient_write_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_120=Cell::new(U);
store(&v_command_120,arg(args,0));
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_XS1_FEATURE_REPORT_ID")?,c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarXs1EncodeRequest")?,U,&[v_command_120.get()])?])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_121=Cell::new(U);store(&v_error_121,caught);{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The browser could not write the Pulsar XS-1 feature report. "),c.method(this,S("describeError"),&[v_error_121.get()])?,S("")])])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 242
fn v_callback_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_123=caps[0];
let v_resolve_125=Cell::new(U);
store(&v_resolve_125,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_125.get(),c.val(v_milliseconds_123)])?)
}
// PulsarXs1HidClient_delay @ 241
fn v_PulsarXs1HidClient_delay_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_123=c.slot(U);
c.assign(v_milliseconds_123,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_124,false,Some(this),&[v_milliseconds_123])])?);
}
Ok(U)
}
// PulsarXs1HidClient_copyDataView @ 244
fn v_PulsarXs1HidClient_copyDataView_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_127=Cell::new(U);
store(&v_view_127,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_127.get(),S("buffer"))?,S("slice"),&[c.get(v_view_127.get(),S("byteOffset"))?,c.add(c.get(v_view_127.get(),S("byteOffset"))?,c.get(v_view_127.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// PulsarXs1HidClient_patch @ 247
fn v_PulsarXs1HidClient_patch_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changes_129=Cell::new(U);
store(&v_changes_129,arg(args,0));
{

if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_130=c.obj(&[]);c.copy(v_obj_130,c.get(this,S("lastStatus"))?)?;
c.copy(v_obj_130,v_changes_129.get())?;v_obj_130})?};}
}
Ok(U)
}
// callback @ 252
fn v_callback_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_132=caps[0];
let v_encoded_135=Cell::new(U);
let v_v_136=arg(args,0);store(&v_encoded_135,c.get(v_v_136,D(0.0))?);
Ok(B(c.eq(v_encoded_135.get(),c.val(v_value_132))))
}
// PulsarXs1HidClient_decodeLiftOffDistance @ 251
fn v_PulsarXs1HidClient_decodeLiftOffDistance_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_132=c.slot(U);
c.assign(v_value_132,arg(args,0));
{

return Ok({let left='v_opt_133: {c.get({let optional=c.method(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"LIFT_OFF_DISTANCES")?,S("find"),&[c.func(v_callback_134,false,Some(this),&[v_value_132])])?;if optional.nil(){break 'v_opt_133 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// PulsarXs1HidClient_decodeFirmware @ 254
fn v_PulsarXs1HidClient_decodeFirmware_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_138=Cell::new(U);
store(&v_reply_138,arg(args,0));
{
let v_major_139=Cell::new(U);
let v_minor_140=Cell::new(U);
if c.truth(B(!c.truth(v_reply_138.get()))){return Ok(S("Mouse firmware unavailable"));}
store(&v_major_139,{let left=c.get(v_reply_138.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_minor_140,{let left=c.get(v_reply_138.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}});
return Ok(c.concat(&[S("Mouse v"),c.method(c.method(v_major_139.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("."),c.method(c.method(v_minor_140.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));
}
Ok(U)
}
// callback @ 262
fn v_callback_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_144=Cell::new(U);
store(&v_byte_144,arg(args,0));
Ok(c.method(c.method(v_byte_144.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// PulsarXs1HidClient_describe @ 261
fn v_PulsarXs1HidClient_describe_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_142=Cell::new(U);
store(&v_command_142,arg(args,0));
{

return Ok(c.concat(&[S("command 0x"),c.method(c.method(v_command_142.get(),S("map"),&[c.func(v_callback_143,false,Some(this),&[])])?,S("join"),&[S(" ")])?,S("")]));
}
Ok(U)
}
// PulsarXs1HidClient_describeError @ 264
fn v_PulsarXs1HidClient_describeError_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_146=Cell::new(U);
store(&v_error_146,arg(args,0));
{

return Ok({if c.truth(B(c.is_a(v_error_146.get(),c.global("Error")))){c.get(v_error_146.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_146.get()])?}});
}
Ok(U)
}
// PulsarXs1HidClient_fields @ 0
fn v_PulsarXs1HidClient_fields_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("deviceInfo");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
