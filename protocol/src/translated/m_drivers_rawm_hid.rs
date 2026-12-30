// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/rawm/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_rawm_hid","QUERY_TIMEOUT_MS",D(1500.0));
c.define("m_drivers_rawm_hid","WRITE_CHUNK_DELAY_MS",D(25.0));
c.define("m_drivers_rawm_hid","WRITE_SETTLE_MS",D(100.0));
c.define("m_drivers_rawm_hid","delay",c.func(v_callback_1,false,Some(this),&[]));
c.define("m_drivers_rawm_hid","signedByte",c.func(v_callback_5,false,Some(this),&[]));
c.define("m_drivers_rawm_hid","RawmHidClient",{let class=c.class("RawmHidClient",U,c.func(v_RawmHidClient_fields_119,false,None,&[]),c.func(v_RawmHidClient_constructor_8,false,None,&[]),&[(false,false,"getDpiOptions",c.func(v_RawmHidClient_getDpiOptions_10,false,None,&[])),
(true,false,"isSupported",c.func(v_RawmHidClient_isSupported_14,false,None,&[])),
(false,false,"open",c.func(v_RawmHidClient_open_22,true,None,&[])),
(false,false,"close",c.func(v_RawmHidClient_close_23,true,None,&[])),
(false,false,"readStatus",c.func(v_RawmHidClient_readStatus_24,true,None,&[])),
(false,false,"setDpi",c.func(v_RawmHidClient_setDpi_41,true,None,&[])),
(false,false,"setPollingRate",c.func(v_RawmHidClient_setPollingRate_49,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_RawmHidClient_setLiftOffDistance_54,true,None,&[])),
(false,false,"setMotionSync",c.func(v_RawmHidClient_setMotionSync_60,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_RawmHidClient_setAngleSnapping_62,true,None,&[])),
(false,false,"setRippleControl",c.func(v_RawmHidClient_setRippleControl_64,true,None,&[])),
(false,false,"setPerformanceMode",c.func(v_RawmHidClient_setPerformanceMode_66,true,None,&[])),
(false,false,"setAngleTuning",c.func(v_RawmHidClient_setAngleTuning_72,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_RawmHidClient_setDebounceTime_78,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_RawmHidClient_setSleepTimeout_86,true,None,&[])),
(false,false,"setBoolean",c.func(v_RawmHidClient_setBoolean_90,true,None,&[])),
(false,false,"updateParams",c.func(v_RawmHidClient_updateParams_96,true,None,&[])),
(false,false,"sendCommand",c.func(v_RawmHidClient_sendCommand_99,true,None,&[])),
(false,false,"query",c.func(v_RawmHidClient_query_107,true,None,&[])),
(false,false,"fail",c.func(v_RawmHidClient_fail_117,false,None,&[]))]);class});
Ok(U)
}
// callback @ 5
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_2=caps[0];
let v_resolve_4=Cell::new(U);
store(&v_resolve_4,arg(args,0));
{

let _=c.call(c.global("setTimeout"),U,&[v_resolve_4.get(),c.val(v_milliseconds_2)])?;
}
Ok(U)
}
// callback @ 5
fn v_callback_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_2=c.slot(U);
c.assign(v_milliseconds_2,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_3,false,Some(this),&[v_milliseconds_2])])?)
}
// callback @ 6
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_6=Cell::new(U);
store(&v_value_6,arg(args,0));
{
let v_byte_7=Cell::new(U);
store(&v_byte_7,D((c.int(v_value_6.get())&c.int(D(255.0)))as f64));
return Ok({if c.truth(B(c.cmp(v_byte_7.get(),D(128.0))>=0.0)){D(c.num(v_byte_7.get())-c.num(D(256.0)))}else{v_byte_7.get()}});
}
Ok(U)
}
// RawmHidClient_constructor @ 37
fn v_RawmHidClient_constructor_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_9=Cell::new(U);
store(&v_device_9,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_9.get())?};
}
Ok(U)
}
// RawmHidClient_getDpiOptions @ 38
fn v_RawmHidClient_getDpiOptions_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_values_11=Cell::new(U);
store(&v_values_11,c.list(&[]));
{let v_dpi_13=Cell::new(U);store(&v_dpi_13,D(50.0));'v_loop_12: while c.truth(B(c.cmp(v_dpi_13.get(),D(42000.0))<=0.0)){c.step()?;'v_loop_12_next: {let _=c.method(v_values_11.get(),S("push"),&[v_dpi_13.get()])?;}let _={let old=v_dpi_13.get();let new=c.add(old,D(50.0));store(&v_dpi_13,new);new};}}
return Ok(v_values_11.get());
}
Ok(U)
}
// callback @ 49
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_19=Cell::new(U);
store(&v_report_19,arg(args,0));
Ok(B(c.eq(c.get(v_report_19.get(),S("reportId"))?,c.load("m_rawm_index",super::m_rawm_index::init,"RAWM_REPORT_ID")?)))
}
// callback @ 50
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_21=Cell::new(U);
store(&v_report_21,arg(args,0));
Ok(B(c.eq(c.get(v_report_21.get(),S("reportId"))?,c.load("m_rawm_index",super::m_rawm_index::init,"RAWM_REPORT_ID")?)))
}
// callback @ 47
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_17=Cell::new(U);
store(&v_collection_17,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_collection_17.get(),S("usagePage"))?,c.load("m_rawm_index",super::m_rawm_index::init,"RAWM_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_17.get(),S("usage"))?,c.load("m_rawm_index",super::m_rawm_index::init,"RAWM_USAGE")?))}else{left}};if c.truth(left){c.method(c.get(v_collection_17.get(),S("inputReports"))?,S("some"),&[c.func(v_callback_18,false,Some(this),&[])])?}else{left}};if c.truth(left){c.method(c.get(v_collection_17.get(),S("outputReports"))?,S("some"),&[c.func(v_callback_20,false,Some(this),&[])])?}else{left}})
}
// RawmHidClient_isSupported @ 44
fn v_RawmHidClient_isSupported_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_15=Cell::new(U);
store(&v_device_15,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.get(v_device_15.get(),S("vendorId"))?,c.load("m_rawm_index",super::m_rawm_index::init,"RAWM_VENDOR_ID")?));if !c.truth(left){B(!c.truth(c.method(c.load("m_rawm_index",super::m_rawm_index::init,"RAWM_PRODUCT_IDS")?,S("has"),&[c.get(v_device_15.get(),S("productId"))?])?))}else{left}}){return Ok(B(false));}
return Ok(c.method(c.get(v_device_15.get(),S("collections"))?,S("some"),&[c.func(v_callback_16,false,Some(this),&[])])?);
}
Ok(U)
}
// RawmHidClient_open @ 52
fn v_RawmHidClient_open_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
}
Ok(U)
}
// RawmHidClient_close @ 58
fn v_RawmHidClient_close_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _=c.method(this,S("fail"),&[c.new_(c.global("Error"),&[S("The RAWM device was closed.")])?])?;
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 69
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_32=Cell::new(U);
store(&v_value_32,arg(args,0));
Ok(B(c.cmp(v_value_32.get(),D(0.0))>0.0))
}
// callback @ 79
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_35=Cell::new(U);
store(&v_value_35,arg(args,0));
Ok(D((c.int(v_value_35.get())&c.int(D(65535.0)))as f64))
}
// callback @ 79
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_37=Cell::new(U);
store(&v_value_37,arg(args,0));
Ok(B(c.cmp(v_value_37.get(),D(0.0))>0.0))
}
// callback @ 93
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_40=Cell::new(U);
store(&v_value_40,arg(args,0));
Ok(c.call(c.global("Boolean"),U,&[v_value_40.get()])?)
}
// RawmHidClient_readStatus @ 64
fn v_RawmHidClient_readStatus_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_identity_25=Cell::new(U);
let v_definition_26=Cell::new(U);
let v_wireless_27=Cell::new(U);
let v_packedDpi_28=Cell::new(U);
let v_dpi_29=Cell::new(U);
store(&v_identity_25,c.wait(c.method(this,S("query"),&[])?)?);
store(&v_definition_26,c.method(c.load("m_rawm_index",super::m_rawm_index::init,"RAWM_DEVICES")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_wireless_27,{let left=c.get(v_definition_26.get(),S("receiver"))?;if !c.truth(left){B(c.eq(c.get(v_identity_25.get(),S("wired"))?,B(false)))}else{left}});
store(&v_packedDpi_28,{let left=c.get(v_identity_25.get(),S("dpi"))?;if left.nil(){D(0.0)}else{left}});
store(&v_dpi_29,{let left=D((c.int(v_packedDpi_28.get())&c.int(D(65535.0)))as f64);if !c.truth(left){{let left='v_opt_30: {{let recv=c.get(v_identity_25.get(),S("dpiLevels"))?;if recv.nil(){break 'v_opt_30 U;}c.method(recv,S("find"),&[c.func(v_callback_31,false,Some(this),&[])])?}};if left.nil(){D(0.0)}else{left}}}else{left}});
return Ok(c.obj(&[(S("brand"),S("RAWM")),
(S("name"),{let left=c.get(v_identity_25.get(),S("deviceName"))?;if !c.truth(left){c.get(v_definition_26.get(),S("name"))?}else{left}}),
(S("ui"),c.obj(&[(S("family"),S("rawm")),
(S("defaultDisplayName"),c.get(v_definition_26.get(),S("name"))?),
(S("settingsReady"),B(c.eq(c.get(v_definition_26.get(),S("verified"))?,B(true)))),
(S("valuesVerified"),B(c.eq(c.get(v_definition_26.get(),S("verified"))?,B(true)))),
(S("hideUnsupportedPollingRates"),B(true)),
(S("showAdvancedSection"),B(true))])),
(S("batteryPercent"),{let left=c.get(v_identity_25.get(),S("battery"))?;if left.nil(){Null}else{left}}),
(S("batteryState"),{if c.truth(c.get(v_identity_25.get(),S("charging"))?){S("Charging")}else{{if c.truth(v_wireless_27.get()){S("Discharging")}else{S("Unknown")}}}}),
(S("dpi"),v_dpi_29.get()),
(S("dpiY"),{if c.truth(B(c.cmp(v_packedDpi_28.get(),D(65535.0))>0.0)){D(((c.int(v_packedDpi_28.get())as u32)>>(c.int(D(16.0))&31))as f64)}else{U}}),
(S("supportsSeparateDpiAxes"),B(c.cmp(v_packedDpi_28.get(),D(65535.0))>0.0)),
(S("dpiStages"),'v_opt_33: {c.method({let recv=c.get(v_identity_25.get(),S("dpiLevels"))?;if recv.nil(){break 'v_opt_33 U;}c.method(recv,S("filter"),&[c.func(v_callback_36,false,Some(this),&[])])?},S("map"),&[c.func(v_callback_34,false,Some(this),&[])])?}),
(S("pollingRateHz"),{let left=c.get(v_identity_25.get(),S("pollingRate"))?;if left.nil(){D(0.0)}else{left}}),
(S("supportedPollingRates"),c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)])),
(S("activeProfile"),D(1.0)),
(S("connectionType"),{if c.truth(v_wireless_27.get()){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(c.get(v_definition_26.get(),S("receiver"))?){S("2.4 GHz receiver")}else{S("USB")}}),
(S("motionSync"),{let left=c.get(v_identity_25.get(),S("motionSync"))?;if left.nil(){Null}else{left}}),
(S("angleSnapping"),{let left=c.get(v_identity_25.get(),S("angleSnapping"))?;if left.nil(){Null}else{left}}),
(S("rippleControl"),{let left=c.get(v_identity_25.get(),S("rippleControl"))?;if left.nil(){Null}else{left}}),
(S("performanceMode"),{if c.truth(B(c.eq(c.get(v_identity_25.get(),S("powerMode"))?,U))){Null}else{B(c.cmp(c.get(v_identity_25.get(),S("powerMode"))?,D(2.0))>=0.0)}}),
(S("angleTuning"),{if c.truth(B(c.eq(c.get(v_identity_25.get(),S("angleTuning"))?,U))){Null}else{c.call(c.load("m_drivers_rawm_hid",super::m_drivers_rawm_hid::init,"signedByte")?,U,&[c.get(v_identity_25.get(),S("angleTuning"))?])?}}),
(S("debounceMs"),{let left='v_opt_38: {c.get({let optional=c.get(v_identity_25.get(),S("keyDelay"))?;if optional.nil(){break 'v_opt_38 U;}optional},D(0.0))?};if left.nil(){Null}else{left}}),
(S("sleepTimeout"),{let left=c.get(v_identity_25.get(),S("sleepTime"))?;if left.nil(){Null}else{left}}),
(S("liftOffDistance"),{if c.truth(B(c.eq(c.get(v_identity_25.get(),S("lod"))?,U))){Null}else{{if c.truth(B(c.cmp(c.get(v_identity_25.get(),S("lod"))?,D(1.0))<=0.0)){S("Low")}else{S("High")}}}}),
(S("firmware"),c.method(c.list(&[c.get(v_identity_25.get(),S("revision"))?,c.get(v_identity_25.get(),S("sensor"))?]),S("filter"),&[c.func(v_callback_39,false,Some(this),&[])])?)]));
}
Ok(U)
}
// callback @ 101
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packed_45=caps[0];
let v_identity_48=Cell::new(U);
store(&v_identity_48,arg(args,0));
{

let _={let obj=v_identity_48.get();let key=S("dpi");c.set(obj,key,c.val(v_packed_45))?};
}
Ok(U)
}
// RawmHidClient_setDpi @ 96
fn v_RawmHidClient_setDpi_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_42=Cell::new(U);
let v_dpiY_43=Cell::new(U);
store(&v_dpi_42,arg(args,0));
let v_v_44=arg(args,1);store(&v_dpiY_43,if v_v_44.undef(){v_dpi_42.get()}else{v_v_44});
{
let v_packed_45=c.slot(U);
let v_after_46=Cell::new(U);
if c.truth({let left={let left={let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_42.get()])?));if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpiY_43.get()])?))}else{left}};if !c.truth(left){B(c.cmp(v_dpi_42.get(),D(50.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_42.get(),D(42000.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpiY_43.get(),D(50.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpiY_43.get(),D(42000.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("RAWM DPI must be from 50 to 42000.")])?);
}}
c.assign(v_packed_45,{if c.truth(B(c.eq(v_dpi_42.get(),v_dpiY_43.get()))){v_dpi_42.get()}else{D(((c.int(D((c.int(D((c.int(v_dpi_42.get())&c.int(D(65535.0)))as f64))|c.int(D((c.int(D((c.int(v_dpiY_43.get())&c.int(D(65535.0)))as f64))<<(c.int(D(16.0))&31))as f64)))as f64))as u32)>>(c.int(D(0.0))&31))as f64)}});
store(&v_after_46,c.wait(c.method(this,S("updateParams"),&[c.func(v_callback_47,false,Some(this),&[v_packed_45])])?)?);
if c.truth(B(!c.eq(c.get(v_after_46.get(),S("dpi"))?,c.val(v_packed_45)))){return Err(c.new_(c.global("Error"),&[S("RAWM did not confirm the requested DPI.")])?);}
return Ok(D((c.int({let left=c.get(v_after_46.get(),S("dpi"))?;if left.nil(){D(0.0)}else{left}})&c.int(D(65535.0)))as f64));
}
Ok(U)
}
// callback @ 109
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_50=caps[0];
let v_identity_53=Cell::new(U);
store(&v_identity_53,arg(args,0));
{

let _={let obj=v_identity_53.get();let key=S("pollingRate");c.set(obj,key,c.val(v_pollingRateHz_50))?};
}
Ok(U)
}
// RawmHidClient_setPollingRate @ 106
fn v_RawmHidClient_setPollingRate_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_50=c.slot(U);
c.assign(v_pollingRateHz_50,arg(args,0));
{
let v_after_51=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]),S("includes"),&[c.val(v_pollingRateHz_50)])?))){return Err(c.new_(c.global("RangeError"),&[S("Unsupported RAWM polling rate.")])?);}
store(&v_after_51,c.wait(c.method(this,S("updateParams"),&[c.func(v_callback_52,false,Some(this),&[v_pollingRateHz_50])])?)?);
if c.truth(B(!c.eq(c.get(v_after_51.get(),S("pollingRate"))?,c.val(v_pollingRateHz_50)))){return Err(c.new_(c.global("Error"),&[S("RAWM did not confirm the requested polling rate.")])?);}
return Ok({let left=c.get(v_after_51.get(),S("pollingRate"))?;if left.nil(){c.val(v_pollingRateHz_50)}else{left}});
}
Ok(U)
}
// callback @ 117
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_55=caps[0];
let v_identity_59=Cell::new(U);
store(&v_identity_59,arg(args,0));
{

let _={let obj=v_identity_59.get();let key=S("lod");c.set(obj,key,{if c.truth(B(c.eq(c.val(v_value_55),S("Low")))){D(1.0)}else{D(2.0)}})?};
}
Ok(U)
}
// RawmHidClient_setLiftOffDistance @ 114
fn v_RawmHidClient_setLiftOffDistance_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_55=c.slot(U);
c.assign(v_value_55,arg(args,0));
{
let v_after_56=Cell::new(U);
let v_confirmed_57=Cell::new(U);
if c.truth({let left=B(!c.eq(c.val(v_value_55),S("Low")));if c.truth(left){B(!c.eq(c.val(v_value_55),S("High")))}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("RAWM supports Low or High lift-off distance.")])?);}
store(&v_after_56,c.wait(c.method(this,S("updateParams"),&[c.func(v_callback_58,false,Some(this),&[v_value_55])])?)?);
store(&v_confirmed_57,{if c.truth(B(c.cmp({let left=c.get(v_after_56.get(),S("lod"))?;if left.nil(){D(1.0)}else{left}},D(1.0))<=0.0)){S("Low")}else{S("High")}});
if c.truth(B(!c.eq(v_confirmed_57.get(),c.val(v_value_55)))){return Err(c.new_(c.global("Error"),&[S("RAWM did not confirm the requested lift-off distance.")])?);}
return Ok(v_confirmed_57.get());
}
Ok(U)
}
// RawmHidClient_setMotionSync @ 123
fn v_RawmHidClient_setMotionSync_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_61=Cell::new(U);
store(&v_enabled_61,arg(args,0));
{

return Ok(c.method(this,S("setBoolean"),&[S("motionSync"),v_enabled_61.get()])?);
}
Ok(U)
}
// RawmHidClient_setAngleSnapping @ 124
fn v_RawmHidClient_setAngleSnapping_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_63=Cell::new(U);
store(&v_enabled_63,arg(args,0));
{

return Ok(c.method(this,S("setBoolean"),&[S("angleSnapping"),v_enabled_63.get()])?);
}
Ok(U)
}
// RawmHidClient_setRippleControl @ 125
fn v_RawmHidClient_setRippleControl_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_65=Cell::new(U);
store(&v_enabled_65,arg(args,0));
{

return Ok(c.method(this,S("setBoolean"),&[S("rippleControl"),v_enabled_65.get()])?);
}
Ok(U)
}
// callback @ 127
fn v_callback_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_67=caps[0];
let v_identity_71=Cell::new(U);
store(&v_identity_71,arg(args,0));
{

let _={let obj=v_identity_71.get();let key=S("powerMode");c.set(obj,key,{if c.truth(c.val(v_enabled_67)){D(2.0)}else{D(1.0)}})?};
}
Ok(U)
}
// RawmHidClient_setPerformanceMode @ 126
fn v_RawmHidClient_setPerformanceMode_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_67=c.slot(U);
c.assign(v_enabled_67,arg(args,0));
{
let v_after_68=Cell::new(U);
let v_confirmed_69=Cell::new(U);
store(&v_after_68,c.wait(c.method(this,S("updateParams"),&[c.func(v_callback_70,false,Some(this),&[v_enabled_67])])?)?);
store(&v_confirmed_69,B(c.cmp({let left=c.get(v_after_68.get(),S("powerMode"))?;if left.nil(){D(0.0)}else{left}},D(2.0))>=0.0));
if c.truth(B(!c.eq(v_confirmed_69.get(),c.val(v_enabled_67)))){return Err(c.new_(c.global("Error"),&[S("RAWM did not confirm the requested performance mode.")])?);}
return Ok(v_confirmed_69.get());
}
Ok(U)
}
// callback @ 136
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_degrees_73=caps[0];
let v_identity_77=Cell::new(U);
store(&v_identity_77,arg(args,0));
{

let _={let obj=v_identity_77.get();let key=S("angleTuning");c.set(obj,key,c.val(v_degrees_73))?};
}
Ok(U)
}
// RawmHidClient_setAngleTuning @ 133
fn v_RawmHidClient_setAngleTuning_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_73=c.slot(U);
c.assign(v_degrees_73,arg(args,0));
{
let v_after_74=Cell::new(U);
let v_confirmed_75=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_degrees_73)])?));if !c.truth(left){B(c.cmp(c.val(v_degrees_73),D(-c.num(D(30.0))))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_degrees_73),D(30.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("RAWM angle tuning must be from -30 to 30 degrees.")])?);}
store(&v_after_74,c.wait(c.method(this,S("updateParams"),&[c.func(v_callback_76,false,Some(this),&[v_degrees_73])])?)?);
store(&v_confirmed_75,{if c.truth(B(c.eq(c.get(v_after_74.get(),S("angleTuning"))?,U))){U}else{c.call(c.load("m_drivers_rawm_hid",super::m_drivers_rawm_hid::init,"signedByte")?,U,&[c.get(v_after_74.get(),S("angleTuning"))?])?}});
if c.truth(B(!c.eq(v_confirmed_75.get(),c.val(v_degrees_73)))){return Err(c.new_(c.global("Error"),&[S("RAWM did not confirm the requested angle tuning.")])?);}
return Ok(v_confirmed_75.get());
}
Ok(U)
}
// callback @ 146
fn v_callback_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_79=caps[0];


Ok(c.val(v_milliseconds_79))
}
// callback @ 145
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_79=caps[0];
let v_identity_82=Cell::new(U);
store(&v_identity_82,arg(args,0));
{

let _={let obj=v_identity_82.get();let key=S("keyDelay");c.set(obj,key,c.method(c.get(v_identity_82.get(),S("keyDelay"))?,S("map"),&[c.func(v_callback_83,false,Some(this),&[v_milliseconds_79])])?)?};
}
Ok(U)
}
// RawmHidClient_setDebounceTime @ 142
fn v_RawmHidClient_setDebounceTime_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_79=c.slot(U);
c.assign(v_milliseconds_79,arg(args,0));
{
let v_after_80=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_milliseconds_79)])?));if !c.truth(left){B(c.cmp(c.val(v_milliseconds_79),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_milliseconds_79),D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("RAWM debounce must fit in one byte.")])?);}
store(&v_after_80,c.wait(c.method(this,S("updateParams"),&[c.func(v_callback_81,false,Some(this),&[v_milliseconds_79])])?)?);
if c.truth(B(!c.eq('v_opt_84: {c.get({let optional=c.get(v_after_80.get(),S("keyDelay"))?;if optional.nil(){break 'v_opt_84 U;}optional},D(0.0))?},c.val(v_milliseconds_79)))){return Err(c.new_(c.global("Error"),&[S("RAWM did not confirm the requested debounce time.")])?);}
return Ok({let left='v_opt_85: {c.get({let optional=c.get(v_after_80.get(),S("keyDelay"))?;if optional.nil(){break 'v_opt_85 U;}optional},D(0.0))?};if left.nil(){c.val(v_milliseconds_79)}else{left}});
}
Ok(U)
}
// RawmHidClient_setSleepTimeout @ 152
fn v_RawmHidClient_setSleepTimeout_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_87=Cell::new(U);
store(&v_seconds_87,arg(args,0));
{
let v_before_88=Cell::new(U);
let v_after_89=Cell::new(U);
store(&v_before_88,c.wait(c.method(this,S("query"),&[])?)?);
let _=c.wait(c.method(this,S("sendCommand"),&[c.call(c.load("m_rawm_index",super::m_rawm_index::init,"buildRawmSleepCommand")?,U,&[v_seconds_87.get(),B(c.eq(c.get(v_before_88.get(),S("crcSupported"))?,B(true)))])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_rawm_hid",super::m_drivers_rawm_hid::init,"delay")?,U,&[c.load("m_drivers_rawm_hid",super::m_drivers_rawm_hid::init,"WRITE_SETTLE_MS")?])?)?;
store(&v_after_89,c.wait(c.method(this,S("query"),&[])?)?);
if c.truth(B(!c.eq(c.get(v_after_89.get(),S("sleepTime"))?,v_seconds_87.get()))){return Err(c.new_(c.global("Error"),&[S("RAWM did not confirm the requested sleep timeout.")])?);}
return Ok({let left=c.get(v_after_89.get(),S("sleepTime"))?;if left.nil(){v_seconds_87.get()}else{left}});
}
Ok(U)
}
// callback @ 162
fn v_callback_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_92=caps[0];
let v_field_91=caps[1];
let v_identity_95=Cell::new(U);
store(&v_identity_95,arg(args,0));
{

let _={let obj=v_identity_95.get();let key=c.val(v_field_91);c.set(obj,key,c.val(v_enabled_92))?};
}
Ok(U)
}
// RawmHidClient_setBoolean @ 161
fn v_RawmHidClient_setBoolean_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_field_91=c.slot(U);
let v_enabled_92=c.slot(U);
c.assign(v_field_91,arg(args,0));
c.assign(v_enabled_92,arg(args,1));
{
let v_after_93=Cell::new(U);
store(&v_after_93,c.wait(c.method(this,S("updateParams"),&[c.func(v_callback_94,false,Some(this),&[v_enabled_92,v_field_91])])?)?);
if c.truth(B(!c.eq(c.get(v_after_93.get(),c.val(v_field_91))?,c.val(v_enabled_92)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("RAWM did not confirm "),c.val(v_field_91),S(".")])])?);}
return Ok(c.get(v_after_93.get(),c.val(v_field_91))?);
}
Ok(U)
}
// RawmHidClient_updateParams @ 167
fn v_RawmHidClient_updateParams_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_change_97=Cell::new(U);
store(&v_change_97,arg(args,0));
{
let v_identity_98=Cell::new(U);
store(&v_identity_98,c.wait(c.method(this,S("query"),&[])?)?);
let _=c.call(v_change_97.get(),U,&[v_identity_98.get()])?;
let _=c.wait(c.method(this,S("sendCommand"),&[c.call(c.load("m_rawm_index",super::m_rawm_index::init,"buildRawmMouseParams")?,U,&[v_identity_98.get()])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_rawm_hid",super::m_drivers_rawm_hid::init,"delay")?,U,&[c.load("m_drivers_rawm_hid",super::m_drivers_rawm_hid::init,"WRITE_SETTLE_MS")?])?)?;
return Ok(c.method(this,S("query"),&[])?);
}
Ok(U)
}
// RawmHidClient_sendCommand @ 174
fn v_RawmHidClient_sendCommand_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_100=Cell::new(U);
store(&v_command_100,arg(args,0));
{
let v_receiver_101=Cell::new(U);
let v_frames_102=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_receiver_101,c.get(c.method(c.load("m_rawm_index",super::m_rawm_index::init,"RAWM_DEVICES")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?,S("receiver"))?);
store(&v_frames_102,c.call(c.load("m_rawm_index",super::m_rawm_index::init,"frameRawmEvents")?,U,&[v_command_100.get(),{if c.truth(v_receiver_101.get()){D(0.0)}else{U}}])?);
{'v_loop_103: for elem in c.items(c.method(v_frames_102.get(),S("entries"),&[])?)?{c.step()?;let v_index_104=Cell::new(U);
let v_frame_105=Cell::new(U);let v_v_106=elem;store(&v_index_104,c.get(v_v_106,D(0.0))?);store(&v_frame_105,c.get(v_v_106,D(1.0))?);'v_loop_103_next: {{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_rawm_index",super::m_rawm_index::init,"RAWM_REPORT_ID")?,c.method(c.get(v_frame_105.get(),S("buffer"))?,S("slice"),&[c.get(v_frame_105.get(),S("byteOffset"))?,c.add(c.get(v_frame_105.get(),S("byteOffset"))?,c.get(v_frame_105.get(),S("byteLength"))?)])?])?)?;
if c.truth(B(c.cmp(c.add(v_index_104.get(),D(1.0)),c.get(v_frames_102.get(),S("length"))?)<0.0)){let _=c.wait(c.call(c.load("m_drivers_rawm_hid",super::m_drivers_rawm_hid::init,"delay")?,U,&[c.load("m_drivers_rawm_hid",super::m_drivers_rawm_hid::init,"WRITE_CHUNK_DELAY_MS")?])?)?;}
}}}}
}
Ok(U)
}
// callback @ 190
fn v_callback_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_114=caps[0];
let v_reject_113=caps[1];


{

if c.truth(B(!c.eq('v_opt_116: {c.get({let optional=c.get(this,S("pending"))?;if optional.nil(){break 'v_opt_116 U;}optional},S("timer"))?},c.val(v_timer_114)))){return Ok(U);}
let _={let obj=this;let key=S("pending");c.set(obj,key,Null)?};
let _=c.call(c.val(v_reject_113),U,&[c.new_(c.global("Error"),&[S("RAWM did not answer the status query.")])?])?;
}
Ok(U)
}
// callback @ 189
fn v_callback_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_112=Cell::new(U);
let v_reject_113=c.slot(U);
store(&v_resolve_112,arg(args,0));
c.assign(v_reject_113,arg(args,1));
{
let v_timer_114=c.slot(U);
c.assign(v_timer_114,c.call(c.global("setTimeout"),U,&[c.func(v_callback_115,false,Some(this),&[v_timer_114,v_reject_113]),c.load("m_drivers_rawm_hid",super::m_drivers_rawm_hid::init,"QUERY_TIMEOUT_MS")?])?);
let _={let obj=this;let key=S("pending");c.set(obj,key,c.obj(&[(S("resolve"),v_resolve_112.get()),
(S("reject"),c.val(v_reject_113)),
(S("timer"),c.val(v_timer_114))]))?};
}
Ok(U)
}
// RawmHidClient_query @ 184
fn v_RawmHidClient_query_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_receiver_108=Cell::new(U);
let v_result_109=Cell::new(U);
let v_framed_110=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.method(this,S("fail"),&[c.new_(c.global("Error"),&[S("A newer RAWM status query replaced the previous one.")])?])?;
let _={let obj=this;let key=S("stream");c.set(obj,key,c.new_(c.global("Uint8Array"),&[])?)?};
store(&v_receiver_108,c.get(c.method(c.load("m_rawm_index",super::m_rawm_index::init,"RAWM_DEVICES")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?,S("receiver"))?);
store(&v_result_109,c.new_(c.global("Promise"),&[c.func(v_callback_111,false,Some(this),&[])])?);
store(&v_framed_110,c.call(c.load("m_rawm_index",super::m_rawm_index::init,"frameRawmEvent")?,U,&[c.call(c.load("m_rawm_index",super::m_rawm_index::init,"buildRawmQuery")?,U,&[])?,{if c.truth(v_receiver_108.get()){D(0.0)}else{U}}])?);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_rawm_index",super::m_rawm_index::init,"RAWM_REPORT_ID")?,c.method(c.get(v_framed_110.get(),S("buffer"))?,S("slice"),&[c.get(v_framed_110.get(),S("byteOffset"))?,c.add(c.get(v_framed_110.get(),S("byteOffset"))?,c.get(v_framed_110.get(),S("byteLength"))?)])?])?)?;
return Ok(c.wait(v_result_109.get())?);
}
Ok(U)
}
// RawmHidClient_fail @ 202
fn v_RawmHidClient_fail_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_118=Cell::new(U);
store(&v_error_118,arg(args,0));
{

if c.truth(B(!c.truth(c.get(this,S("pending"))?))){return Ok(U);}
let _=c.call(c.global("clearTimeout"),U,&[c.get(c.get(this,S("pending"))?,S("timer"))?])?;
let _=c.method(c.get(this,S("pending"))?,S("reject"),&[v_error_118.get()])?;
let _={let obj=this;let key=S("pending");c.set(obj,key,Null)?};
}
Ok(U)
}
// callback @ 14
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_121=Cell::new(U);
store(&v_event_121,arg(args,0));
{
let v_bytes_122=Cell::new(U);
let v_payload_123=Cell::new(U);
let v_combined_124=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_121.get(),S("reportId"))?,c.load("m_rawm_index",super::m_rawm_index::init,"RAWM_REPORT_ID")?))){return Ok(U);}
store(&v_bytes_122,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_121.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_121.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_121.get(),S("data"))?,S("byteLength"))?])?);
store(&v_payload_123,c.call(c.load("m_rawm_index",super::m_rawm_index::init,"rawmEventPayload")?,U,&[v_bytes_122.get(),{if c.truth('v_opt_125: {c.get({let optional=c.method(c.load("m_rawm_index",super::m_rawm_index::init,"RAWM_DEVICES")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if optional.nil(){break 'v_opt_125 U;}optional},S("receiver"))?}){D(0.0)}else{U}}])?);
if c.truth(B(!c.truth(v_payload_123.get()))){return Ok(U);}
store(&v_combined_124,c.new_(c.global("Uint8Array"),&[c.add(c.get(c.get(this,S("stream"))?,S("length"))?,c.get(v_payload_123.get(),S("length"))?)])?);
let _=c.method(v_combined_124.get(),S("set"),&[c.get(this,S("stream"))?])?;
let _=c.method(v_combined_124.get(),S("set"),&[v_payload_123.get(),c.get(c.get(this,S("stream"))?,S("length"))?])?;
let _={let obj=this;let key=S("stream");c.set(obj,key,v_combined_124.get())?};
{let result=match (||->Result<Flow,V>{{
let v_identity_126=Cell::new(U);
let v_resolve_127=Cell::new(U);
store(&v_identity_126,c.call(c.load("m_rawm_index",super::m_rawm_index::init,"parseRawmQueryResult")?,U,&[c.get(this,S("stream"))?])?);
if c.truth({let left=B(!c.truth(v_identity_126.get()));if !c.truth(left){B(!c.truth(c.get(this,S("pending"))?))}else{left}}){return Ok(Flow::Return(U));}
let _=c.call(c.global("clearTimeout"),U,&[c.get(c.get(this,S("pending"))?,S("timer"))?])?;
let v_v_128=c.get(this,S("pending"))?;store(&v_resolve_127,c.get(v_v_128,S("resolve"))?);
let _={let obj=this;let key=S("pending");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("stream");c.set(obj,key,c.new_(c.global("Uint8Array"),&[])?)?};
let _=c.call(v_resolve_127.get(),U,&[v_identity_126.get()])?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// RawmHidClient_fields @ 0
fn v_RawmHidClient_fields_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("stream");c.set(obj,key,c.new_(c.global("Uint8Array"),&[])?)?};
let _={let obj=this;let key=S("pending");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_120,false,Some(this),&[]))?};
}
Ok(U)
}
