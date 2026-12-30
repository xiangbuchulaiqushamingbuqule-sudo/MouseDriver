// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/atk/bitmouse-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_atk_bitmouse_hid","liftOffName",c.func(v_liftOffName_1,false,None,&[]));
c.define("m_drivers_atk_bitmouse_hid","hasConfigChannel",c.func(v_hasConfigChannel_4,false,None,&[]));
c.define("m_drivers_atk_bitmouse_hid","copyDataView",c.func(v_copyDataView_9,false,None,&[]));
c.define("m_drivers_atk_bitmouse_hid","delay",c.func(v_delay_11,false,None,&[]));
c.define("m_drivers_atk_bitmouse_hid","REPLY_TIMEOUT_MS",D(700.0));
c.define("m_drivers_atk_bitmouse_hid","WRITE_SETTLE_MS",D(120.0));
c.define("m_drivers_atk_bitmouse_hid","DEBOUNCE_MAX_MS",D(15.0));
c.define("m_drivers_atk_bitmouse_hid","SLEEP_SECONDS",c.list(&[D(30.0),D(60.0),D(120.0),D(300.0),D(600.0),D(1800.0)]));
c.define("m_drivers_atk_bitmouse_hid","SLEEP_MIN_SECONDS",D(30.0));
c.define("m_drivers_atk_bitmouse_hid","SLEEP_MAX_SECONDS",D(65535.0));
c.define("m_drivers_atk_bitmouse_hid","AtkBitmouseHidClient",{let class=c.class("AtkBitmouseHidClient",U,c.func(v_AtkBitmouseHidClient_fields_307,false,None,&[]),c.func(v_AtkBitmouseHidClient_constructor_15,false,None,&[]),&[(true,false,"isSupported",c.func(v_AtkBitmouseHidClient_isSupported_17,false,None,&[])),
(false,true,"product",c.func(v_AtkBitmouseHidClient_product_21,false,None,&[])),
(false,true,"activeProduct",c.func(v_AtkBitmouseHidClient_activeProduct_22,false,None,&[])),
(false,true,"features",c.func(v_AtkBitmouseHidClient_features_23,false,None,&[])),
(false,true,"target",c.func(v_AtkBitmouseHidClient_target_28,false,None,&[])),
(false,false,"open",c.func(v_AtkBitmouseHidClient_open_30,true,None,&[])),
(false,false,"close",c.func(v_AtkBitmouseHidClient_close_31,true,None,&[])),
(false,false,"startNotifications",c.func(v_AtkBitmouseHidClient_startNotifications_32,true,None,&[])),
(false,false,"deviceBrand",c.func(v_AtkBitmouseHidClient_deviceBrand_33,false,None,&[])),
(false,false,"displayName",c.func(v_AtkBitmouseHidClient_displayName_35,false,None,&[])),
(false,false,"isWireless",c.func(v_AtkBitmouseHidClient_isWireless_38,false,None,&[])),
(false,false,"maxDpi",c.func(v_AtkBitmouseHidClient_maxDpi_40,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_AtkBitmouseHidClient_getSleepOptions_42,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_AtkBitmouseHidClient_getDebounceMaxMs_43,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_AtkBitmouseHidClient_getDebounceOptions_44,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_AtkBitmouseHidClient_getSupportedPollingRates_50,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_AtkBitmouseHidClient_getDpiOptions_62,false,None,&[])),
(false,false,"readStatus",c.func(v_AtkBitmouseHidClient_readStatus_64,true,None,&[])),
(false,false,"setPollingRate",c.func(v_AtkBitmouseHidClient_setPollingRate_103,true,None,&[])),
(false,false,"setDpi",c.func(v_AtkBitmouseHidClient_setDpi_108,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_AtkBitmouseHidClient_setDpiStageValue_111,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_AtkBitmouseHidClient_setActiveDpiStage_114,true,None,&[])),
(false,false,"writeStage",c.func(v_AtkBitmouseHidClient_writeStage_126,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_AtkBitmouseHidClient_setLiftOffDistance_143,true,None,&[])),
(false,false,"setLiftOffScale",c.func(v_AtkBitmouseHidClient_setLiftOffScale_151,true,None,&[])),
(false,true,"liftOff",c.func(v_AtkBitmouseHidClient_liftOff_155,false,None,&[])),
(false,false,"liftOffLevels",c.func(v_AtkBitmouseHidClient_liftOffLevels_157,false,None,&[])),
(false,false,"liftOffScale",c.func(v_AtkBitmouseHidClient_liftOffScale_163,false,None,&[])),
(false,false,"setAngleSnapping",c.func(v_AtkBitmouseHidClient_setAngleSnapping_168,true,None,&[])),
(false,false,"setLongRangeMode",c.func(v_AtkBitmouseHidClient_setLongRangeMode_172,true,None,&[])),
(false,false,"setSensorMode",c.func(v_AtkBitmouseHidClient_setSensorMode_177,true,None,&[])),
(false,false,"decodeLiftOff",c.func(v_AtkBitmouseHidClient_decodeLiftOff_182,false,None,&[])),
(false,false,"readAddressByte",c.func(v_AtkBitmouseHidClient_readAddressByte_190,true,None,&[])),
(false,false,"setMotionSync",c.func(v_AtkBitmouseHidClient_setMotionSync_195,true,None,&[])),
(false,false,"setRippleControl",c.func(v_AtkBitmouseHidClient_setRippleControl_197,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_AtkBitmouseHidClient_setDebounceTime_199,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_AtkBitmouseHidClient_setSleepTimeout_203,true,None,&[])),
(false,false,"setFlag",c.func(v_AtkBitmouseHidClient_setFlag_207,true,None,&[])),
(false,false,"activeStage",c.func(v_AtkBitmouseHidClient_activeStage_215,false,None,&[])),
(false,false,"readConfig",c.func(v_AtkBitmouseHidClient_readConfig_218,true,None,&[])),
(false,false,"readByte",c.func(v_AtkBitmouseHidClient_readByte_224,true,None,&[])),
(false,false,"readDpiBlock",c.func(v_AtkBitmouseHidClient_readDpiBlock_230,true,None,&[])),
(false,false,"readFirmware",c.func(v_AtkBitmouseHidClient_readFirmware_238,true,None,&[])),
(false,false,"readVersion",c.func(v_AtkBitmouseHidClient_readVersion_243,true,None,&[])),
(false,false,"readCidMid",c.func(v_AtkBitmouseHidClient_readCidMid_251,true,None,&[])),
(false,false,"readReceiverCidMid",c.func(v_AtkBitmouseHidClient_readReceiverCidMid_258,true,None,&[])),
(false,false,"confirmsProduct",c.func(v_AtkBitmouseHidClient_confirmsProduct_265,true,None,&[])),
(false,false,"checkPairedMouse",c.func(v_AtkBitmouseHidClient_checkPairedMouse_269,true,None,&[])),
(false,false,"write",c.func(v_AtkBitmouseHidClient_write_276,true,None,&[])),
(false,false,"exchange",c.func(v_AtkBitmouseHidClient_exchange_282,true,None,&[])),
(false,false,"patch",c.func(v_AtkBitmouseHidClient_patch_300,false,None,&[])),
(false,false,"run",c.func(v_AtkBitmouseHidClient_run_303,true,None,&[]))]);class});
Ok(U)
}
// liftOffName @ 32
fn v_liftOffName_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stopIndex_2=Cell::new(U);
let v_stopCount_3=Cell::new(U);
store(&v_stopIndex_2,arg(args,0));
store(&v_stopCount_3,arg(args,1));
{

if c.truth(B(c.eq(v_stopIndex_2.get(),D(0.0)))){return Ok(S("Low"));}
return Ok({if c.truth(B(c.eq(v_stopIndex_2.get(),D(c.num(v_stopCount_3.get())-c.num(D(1.0)))))){S("High")}else{S("Medium")}});
}
Ok(U)
}
// callback @ 639
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_8=Cell::new(U);
store(&v_report_8,arg(args,0));
Ok(B(c.eq(c.get(v_report_8.get(),S("reportId"))?,c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_REPORT_ID")?)))
}
// hasConfigChannel @ 636
fn v_hasConfigChannel_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_5=Cell::new(U);
store(&v_collection_5,arg(args,0));
{
let v_here_6=Cell::new(U);
store(&v_here_6,{let left={let left=B(c.eq(c.get(v_collection_5.get(),S("usagePage"))?,c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_5.get(),S("usage"))?,c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_USAGE")?))}else{left}};if c.truth(left){c.method(c.get(v_collection_5.get(),S("outputReports"))?,S("some"),&[c.func(v_callback_7,false,Some(this),&[])])?}else{left}});
return Ok({let left=v_here_6.get();if !c.truth(left){c.method(c.get(v_collection_5.get(),S("children"))?,S("some"),&[c.load("m_drivers_atk_bitmouse_hid",super::m_drivers_atk_bitmouse_hid::init,"hasConfigChannel")?])?}else{left}});
}
Ok(U)
}
// copyDataView @ 642
fn v_copyDataView_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_10=Cell::new(U);
store(&v_view_10,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_10.get(),S("buffer"))?,S("slice"),&[c.get(v_view_10.get(),S("byteOffset"))?,c.add(c.get(v_view_10.get(),S("byteOffset"))?,c.get(v_view_10.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// callback @ 646
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_12=caps[0];
let v_resolve_14=Cell::new(U);
store(&v_resolve_14,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_14.get(),c.val(v_milliseconds_12)])?)
}
// delay @ 645
fn v_delay_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_12=c.slot(U);
c.assign(v_milliseconds_12,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_13,false,Some(this),&[v_milliseconds_12])])?);
}
Ok(U)
}
// AtkBitmouseHidClient_constructor @ 46
fn v_AtkBitmouseHidClient_constructor_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_16=Cell::new(U);
store(&v_device_16,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_16.get())?};
}
Ok(U)
}
// callback @ 54
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_20=Cell::new(U);
store(&v_collection_20,arg(args,0));
Ok(c.call(c.load("m_drivers_atk_bitmouse_hid",super::m_drivers_atk_bitmouse_hid::init,"hasConfigChannel")?,U,&[v_collection_20.get()])?)
}
// AtkBitmouseHidClient_isSupported @ 49
fn v_AtkBitmouseHidClient_isSupported_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_18=Cell::new(U);
store(&v_device_18,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_18.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("atk"))?))){return Ok(B(false));}
if c.truth(B(!c.truth(c.method(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_PRODUCTS")?,S("has"),&[c.get(v_device_18.get(),S("productId"))?])?))){return Ok(B(false));}
return Ok(c.method(c.get(v_device_18.get(),S("collections"))?,S("some"),&[c.func(v_callback_19,false,Some(this),&[])])?);
}
Ok(U)
}
// AtkBitmouseHidClient_product @ 56
fn v_AtkBitmouseHidClient_product_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.method(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// AtkBitmouseHidClient_activeProduct @ 59
fn v_AtkBitmouseHidClient_activeProduct_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.get(this,S("pairedProduct"))?;if left.nil(){c.get(this,S("product"))?}else{left}});
}
Ok(U)
}
// AtkBitmouseHidClient_features @ 62
fn v_AtkBitmouseHidClient_features_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_pid_24=Cell::new(U);
store(&v_pid_24,'v_opt_25: {c.get({let optional=c.get(this,S("activeProduct"))?;if optional.nil(){break 'v_opt_25 U;}optional},S("catalogProductId"))?});
return Ok({if c.truth(B(c.eq(v_pid_24.get(),U))){U}else{'v_opt_26: {c.get({let optional=c.call(c.load("m_drivers_atk_device_catalog_generated",super::m_drivers_atk_device_catalog_generated::init,"atkDeviceForHid")?,U,&[c.get(c.get(this,S("device"))?,S("vendorId"))?,v_pid_24.get(),'v_opt_27: {c.get({let optional=c.get(this,S("activeProduct"))?;if optional.nil(){break 'v_opt_27 U;}optional},S("cidMid"))?}])?;if optional.nil(){break 'v_opt_26 U;}optional},S("features"))?}}});
}
Ok(U)
}
// AtkBitmouseHidClient_target @ 67
fn v_AtkBitmouseHidClient_target_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth('v_opt_29: {c.get({let optional=c.get(this,S("product"))?;if optional.nil(){break 'v_opt_29 U;}optional},S("receiver"))?}){c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_TARGET")?,S("mouseBehindReceiver"))?}else{c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_TARGET")?,S("device"))?}});
}
Ok(U)
}
// AtkBitmouseHidClient_open @ 70
fn v_AtkBitmouseHidClient_open_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// AtkBitmouseHidClient_close @ 74
fn v_AtkBitmouseHidClient_close_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("dpiBlock");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("pairedProduct");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("pairedResolved");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("identityConfirmed");c.set(obj,key,B(false))?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// AtkBitmouseHidClient_startNotifications @ 84
fn v_AtkBitmouseHidClient_startNotifications_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// AtkBitmouseHidClient_deviceBrand @ 87
fn v_AtkBitmouseHidClient_deviceBrand_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_34: {c.get({let optional=c.get(this,S("activeProduct"))?;if optional.nil(){break 'v_opt_34 U;}optional},S("brand"))?};if left.nil(){S("ATK")}else{left}});
}
Ok(U)
}
// AtkBitmouseHidClient_displayName @ 90
fn v_AtkBitmouseHidClient_displayName_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left={let left='v_opt_36: {c.get({let optional=c.get(this,S("activeProduct"))?;if optional.nil(){break 'v_opt_36 U;}optional},S("name"))?};if left.nil(){'v_opt_37: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_37 U;}c.method(recv,S("trim"),&[])?}}}else{left}};if left.nil(){S("ATK")}else{left}});
}
Ok(U)
}
// AtkBitmouseHidClient_isWireless @ 93
fn v_AtkBitmouseHidClient_isWireless_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_39: {c.get({let optional=c.get(this,S("product"))?;if optional.nil(){break 'v_opt_39 U;}optional},S("receiver"))?};if left.nil(){B(false)}else{left}});
}
Ok(U)
}
// AtkBitmouseHidClient_maxDpi @ 96
fn v_AtkBitmouseHidClient_maxDpi_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_DPI_RANGES")?,{let left='v_opt_41: {c.get({let optional=c.get(this,S("activeProduct"))?;if optional.nil(){break 'v_opt_41 U;}optional},S("sensor"))?};if left.nil(){S("PAW3950Ultra")}else{left}})?,S("max"))?);
}
Ok(U)
}
// AtkBitmouseHidClient_getSleepOptions @ 99
fn v_AtkBitmouseHidClient_getSleepOptions_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_drivers_atk_bitmouse_hid",super::m_drivers_atk_bitmouse_hid::init,"SLEEP_SECONDS")?);
}
Ok(U)
}
// AtkBitmouseHidClient_getDebounceMaxMs @ 102
fn v_AtkBitmouseHidClient_getDebounceMaxMs_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_drivers_atk_bitmouse_hid",super::m_drivers_atk_bitmouse_hid::init,"DEBOUNCE_MAX_MS")?);
}
Ok(U)
}
// callback @ 107
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_min_45=caps[0];
let v___48=Cell::new(U);
let v_i_49=Cell::new(U);
store(&v___48,arg(args,0));
store(&v_i_49,arg(args,1));
Ok(c.add(c.val(v_min_45),v_i_49.get()))
}
// AtkBitmouseHidClient_getDebounceOptions @ 105
fn v_AtkBitmouseHidClient_getDebounceOptions_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_min_45=c.slot(U);
c.assign(v_min_45,{if c.truth('v_opt_46: {c.get({let optional=c.get(this,S("features"))?;if optional.nil(){break 'v_opt_46 U;}optional},S("noZeroKeyDebounce"))?}){D(1.0)}else{D(0.0)}});
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(D(c.num(c.load("m_drivers_atk_bitmouse_hid",super::m_drivers_atk_bitmouse_hid::init,"DEBOUNCE_MAX_MS")?)-c.num(c.val(v_min_45))),D(1.0)))]),c.func(v_callback_47,false,Some(this),&[v_min_45])])?);
}
Ok(U)
}
// callback @ 114
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_left_55=Cell::new(U);
let v_right_56=Cell::new(U);
store(&v_left_55,arg(args,0));
store(&v_right_56,arg(args,1));
Ok(D(c.num(v_left_55.get())-c.num(v_right_56.get())))
}
// callback @ 113
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_max_51=caps[0];
let v_hertz_58=Cell::new(U);
store(&v_hertz_58,arg(args,0));
Ok(B(c.cmp(v_hertz_58.get(),c.val(v_max_51))<=0.0))
}
// callback @ 112
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_60=Cell::new(U);
let v_v_61=arg(args,0);store(&v_hertz_60,c.get(v_v_61,D(1.0))?);
Ok(v_hertz_60.get())
}
// AtkBitmouseHidClient_getSupportedPollingRates @ 109
fn v_AtkBitmouseHidClient_getSupportedPollingRates_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_max_51=c.slot(U);
c.assign(v_max_51,c.method(c.global("Math"),S("min"),&[{let left='v_opt_52: {c.get({let optional=c.get(this,S("activeProduct"))?;if optional.nil(){break 'v_opt_52 U;}optional},S("maxPollingHz"))?};if left.nil(){D(f64::INFINITY)}else{left}},{let left='v_opt_53: {c.get({let optional=c.get(this,S("product"))?;if optional.nil(){break 'v_opt_53 U;}optional},S("maxPollingHz"))?};if left.nil(){D(f64::INFINITY)}else{left}}])?);
return Ok(c.method(c.method(c.method(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_POLLING_RATES")?,S("map"),&[c.func(v_callback_59,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_57,false,Some(this),&[v_max_51])])?,S("sort"),&[c.func(v_callback_54,false,Some(this),&[])])?);
}
Ok(U)
}
// AtkBitmouseHidClient_getDpiOptions @ 116
fn v_AtkBitmouseHidClient_getDpiOptions_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseDpiOptions")?,U,&[c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_DPI_RANGES")?,{let left='v_opt_63: {c.get({let optional=c.get(this,S("activeProduct"))?;if optional.nil(){break 'v_opt_63 U;}optional},S("sensor"))?};if left.nil(){S("PAW3950Ultra")}else{left}})?])?);
}
Ok(U)
}
// callback @ 155
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_85=Cell::new(U);
store(&v_stage_85,arg(args,0));
Ok(c.get(v_stage_85.get(),S("x"))?)
}
// callback @ 205
fn v_callback_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_101=Cell::new(U);
let v_v_102=arg(args,0);store(&v_name_101,c.get(v_v_102,D(1.0))?);
Ok(v_name_101.get())
}
// AtkBitmouseHidClient_readStatus @ 119
fn v_AtkBitmouseHidClient_readStatus_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_live_65=Cell::new(U);
let v_v_66=arg(args,0);store(&v_live_65,if v_v_66.undef(){B(false)}else{v_v_66});
{
let v_config_67=Cell::new(U);
let v_battery_68=Cell::new(U);
let v_charging_69=Cell::new(U);
let v_dpi_70=Cell::new(U);
let v_sensorMode_71=Cell::new(U);
let v_longRangeByte_72=Cell::new(U);
let v_longRange_73=Cell::new(U);
let v_link_74=Cell::new(U);
let v_usable_75=Cell::new(U);
let v_stages_76=Cell::new(U);
let v_activeStage_77=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("checkPairedMouse"),&[])?)?;
if c.truth({let left={let left='v_opt_78: {c.get({let optional=c.get(this,S("product"))?;if optional.nil(){break 'v_opt_78 U;}optional},S("receiver"))?};if c.truth(left){B(!c.truth(c.get(c.get(this,S("product"))?,S("pairedMice"))?))}else{left}};if c.truth(left){B(!c.truth(c.get(this,S("pairedResolved"))?))}else{left}}){{
let v_cidMid_79=Cell::new(U);
let _={let obj=this;let key=S("pairedResolved");c.set(obj,key,B(true))?};
store(&v_cidMid_79,c.wait(c.method(this,S("readReceiverCidMid"),&[])?)?);
if c.truth(v_cidMid_79.get()){{

let _={let obj=this;let key=S("pairedProduct");c.set(obj,key,{let left=c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseProductForCidMid")?,U,&[v_cidMid_79.get()])?;if left.nil(){Null}else{left}})?};
}}
}}
store(&v_config_67,c.wait(c.method(this,S("readConfig"),&[])?)?);
store(&v_battery_68,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("getBatteryLevel"))?,c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LENGTHS")?,S("getBatteryLevel"))?])?)?);
store(&v_charging_69,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("getBatteryChargingStatus"))?,c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LENGTHS")?,S("getBatteryChargingStatus"))?])?)?);
if c.truth({let left=B(!c.truth(v_live_65.get()));if !c.truth(left){B(!c.truth(c.get(this,S("dpiBlock"))?))}else{left}}){let _={let obj=this;let key=S("dpiBlock");c.set(obj,key,c.wait(c.method(this,S("readDpiBlock"),&[])?)?)?};}
store(&v_dpi_70,c.method(this,S("activeStage"),&[])?);
if c.truth({let left=v_live_65.get();if c.truth(left){c.get(this,S("lastStatus"))?}else{left}}){{

return Ok({let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_80=c.obj(&[]);c.copy(v_obj_80,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_80,S("batteryPercent"),v_battery_68.get())?;
c.set(v_obj_80,S("batteryState"),{if c.truth(B(c.eq(v_charging_69.get(),D(1.0)))){S("Charging")}else{S("Discharging")}})?;
c.set(v_obj_80,S("pollingRateHz"),{let left='v_opt_81: {c.get({let optional=v_config_67.get();if optional.nil(){break 'v_opt_81 U;}optional},S("pollingRateHz"))?};if left.nil(){c.get(c.get(this,S("lastStatus"))?,S("pollingRateHz"))?}else{left}})?;
c.set(v_obj_80,S("dpi"),{let left=v_dpi_70.get();if left.nil(){c.get(c.get(this,S("lastStatus"))?,S("dpi"))?}else{left}})?;v_obj_80})?});
}}
store(&v_sensorMode_71,c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseDecodeSensorMode")?,U,&[{let left=c.wait(c.method(this,S("readAddressByte"),&[c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_ADDRESS")?,S("sensorModel"))?])?)?;if left.nil(){D(-c.num(D(1.0)))}else{left}}])?);
store(&v_longRangeByte_72,{if c.truth('v_opt_82: {c.get({let optional=c.get(this,S("features"))?;if optional.nil(){break 'v_opt_82 U;}optional},S("noFarDistance"))?}){Null}else{c.wait(c.method(this,S("readAddressByte"),&[c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_ADDRESS")?,S("farDistance"))?])?)?}});
store(&v_longRange_73,{if c.truth(B(c.eq(v_longRangeByte_72.get(),Null))){Null}else{B(c.eq(v_longRangeByte_72.get(),D(1.0)))}});
store(&v_link_74,{if c.truth('v_opt_83: {c.get({let optional=c.get(this,S("product"))?;if optional.nil(){break 'v_opt_83 U;}optional},S("pairedMice"))?}){c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("getDongleConnectStatus"))?,c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LENGTHS")?,S("getDongleConnectStatus"))?,c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_TARGET")?,S("device"))?])?)?}else{Null}});
store(&v_usable_75,{if c.truth(c.get(this,S("dpiBlock"))?){c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseEnabledStages")?,U,&[c.get(this,S("dpiBlock"))?])?}else{c.list(&[])}});
store(&v_stages_76,c.method(v_usable_75.get(),S("map"),&[c.func(v_callback_84,false,Some(this),&[])])?);
store(&v_activeStage_77,{if c.truth({let left=c.get(this,S("dpiBlock"))?;if c.truth(left){B(c.cmp(c.get(c.get(this,S("dpiBlock"))?,S("currentIndex"))?,c.get(v_usable_75.get(),S("length"))?)<0.0)}else{left}}){c.get(c.get(this,S("dpiBlock"))?,S("currentIndex"))?}else{U}});
return Ok({let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_86=c.obj(&[]);c.set(v_obj_86,S("brand"),c.method(this,S("deviceBrand"),&[])?)?;
c.set(v_obj_86,S("atkCatalogFeatures"),c.get(this,S("features"))?)?;
c.copy(v_obj_86,{if c.truth(B(c.eq(v_link_74.get(),Null))){c.obj(&[])}else{c.obj(&[(S("atkReceiver"),c.obj(&[(S("online"),B(!c.eq(v_link_74.get(),D(0.0)))),
(S("status"),v_link_74.get()),
(S("rfId"),Null),
(S("pairingStatus"),Null),
(S("pairingSecondsRemaining"),Null)]))])}})?;
c.set(v_obj_86,S("name"),c.method(this,S("displayName"),&[])?)?;
c.set(v_obj_86,S("ui"),{let v_obj_87=c.obj(&[]);c.set(v_obj_87,S("family"),S("atk-bitmouse"))?;
c.copy(v_obj_87,{if c.truth('v_opt_88: {c.get({let optional=c.get(this,S("activeProduct"))?;if optional.nil(){break 'v_opt_88 U;}optional},S("readOnly"))?}){c.obj(&[(S("settingsReady"),B(false)),
(S("valuesVerified"),B(true))])}else{c.obj(&[])}})?;
c.set(v_obj_87,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_87,S("showAdvancedSection"),B(true))?;
c.set(v_obj_87,S("forceShowBattery"),B(!c.eq(v_battery_68.get(),Null)))?;
c.set(v_obj_87,S("dpiStageEditor"),{if c.truth(c.get(v_stages_76.get(),S("length"))?){c.obj(&[(S("maxStages"),c.get(v_usable_75.get(),S("length"))?),
(S("countEditable"),B(false)),
(S("minDpi"),c.get(c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_DPI_RANGES")?,{let left='v_opt_89: {c.get({let optional=c.get(this,S("activeProduct"))?;if optional.nil(){break 'v_opt_89 U;}optional},S("sensor"))?};if left.nil(){S("PAW3950Ultra")}else{left}})?,S("min"))?),
(S("maxDpi"),c.method(this,S("maxDpi"),&[])?),
(S("stepDpi"),c.get(c.get(c.get(c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_DPI_RANGES")?,{let left='v_opt_90: {c.get({let optional=c.get(this,S("activeProduct"))?;if optional.nil(){break 'v_opt_90 U;}optional},S("sensor"))?};if left.nil(){S("PAW3950Ultra")}else{left}})?,S("segments"))?,D(0.0))?,S("step"))?)])}else{U}})?;v_obj_87})?;
c.set(v_obj_86,S("batteryPercent"),v_battery_68.get())?;
c.set(v_obj_86,S("batteryState"),{if c.truth(B(c.eq(v_charging_69.get(),D(1.0)))){S("Charging")}else{S("Discharging")}})?;
c.set(v_obj_86,S("dpi"),{let left=v_dpi_70.get();if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_86,S("supportsSeparateDpiAxes"),B(false))?;
c.set(v_obj_86,S("dpiStages"),{if c.truth(c.get(v_stages_76.get(),S("length"))?){v_stages_76.get()}else{U}})?;
c.set(v_obj_86,S("activeDpiStage"),v_activeStage_77.get())?;
c.set(v_obj_86,S("pollingRateHz"),{let left='v_opt_91: {c.get({let optional=v_config_67.get();if optional.nil(){break 'v_opt_91 U;}optional},S("pollingRateHz"))?};if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_86,S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?)?;
c.set(v_obj_86,S("activeProfile"),{if c.truth(v_config_67.get()){c.add(c.get(v_config_67.get(),S("profile"))?,{if c.truth('v_opt_92: {c.get({let optional=c.get(this,S("activeProduct"))?;if optional.nil(){break 'v_opt_92 U;}optional},S("profiles"))?}){D(1.0)}else{D(0.0)}})}else{Null}})?;
c.copy(v_obj_86,{if c.truth('v_opt_93: {c.get({let optional=c.get(this,S("activeProduct"))?;if optional.nil(){break 'v_opt_93 U;}optional},S("profiles"))?}){c.obj(&[(S("profileCount"),c.get(c.get(this,S("activeProduct"))?,S("profiles"))?)])}else{c.obj(&[])}})?;
c.set(v_obj_86,S("connectionType"),{if c.truth(c.method(this,S("isWireless"),&[])?){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_86,S("connectionDetail"),{if c.truth(c.method(this,S("isWireless"),&[])?){{if c.truth('v_opt_94: {c.get({let optional=c.get(this,S("features"))?;if optional.nil(){break 'v_opt_94 U;}optional},S("isNearlink"))?}){S("NearLink receiver")}else{S("2.4 GHz receiver")}}}else{S("Wired USB")}})?;
c.set(v_obj_86,S("motionSync"),{let left='v_opt_95: {c.get({let optional=v_config_67.get();if optional.nil(){break 'v_opt_95 U;}optional},S("motionSync"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_86,S("rippleControl"),{let left='v_opt_96: {c.get({let optional=v_config_67.get();if optional.nil(){break 'v_opt_96 U;}optional},S("rippleControl"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_86,S("debounceMs"),{let left='v_opt_97: {c.get({let optional=v_config_67.get();if optional.nil(){break 'v_opt_97 U;}optional},S("debounceMs"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_86,S("sleepTimeout"),{let left='v_opt_98: {c.get({let optional=v_config_67.get();if optional.nil(){break 'v_opt_98 U;}optional},S("sleepSeconds"))?};if !c.truth(left){Null}else{left}})?;
c.set(v_obj_86,S("angleSnapping"),{let left='v_opt_99: {c.get({let optional=v_config_67.get();if optional.nil(){break 'v_opt_99 U;}optional},S("linearCorrection"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_86,S("sensorMode"),v_sensorMode_71.get())?;
c.set(v_obj_86,S("sensorModeEditable"),B(!c.eq(v_sensorMode_71.get(),Null)))?;
c.set(v_obj_86,S("longRangeMode"),v_longRange_73.get())?;
c.set(v_obj_86,S("liftOffDistance"),c.method(this,S("decodeLiftOff"),&[v_config_67.get()])?)?;
c.set(v_obj_86,S("supportedLiftOffDistances"),c.method(c.method(this,S("liftOffLevels"),&[])?,S("map"),&[c.func(v_callback_100,false,Some(this),&[])])?)?;
c.set(v_obj_86,S("liftOffScale"),c.method(this,S("liftOffScale"),&[v_config_67.get()])?)?;
c.set(v_obj_86,S("firmware"),c.wait(c.method(this,S("readFirmware"),&[])?)?)?;v_obj_86})?});
}
Ok(U)
}
// AtkBitmouseHidClient_setPollingRate @ 210
fn v_AtkBitmouseHidClient_setPollingRate_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_104=Cell::new(U);
store(&v_pollingRateHz_104,arg(args,0));
{
let v_code_105=Cell::new(U);
let v_confirmed_106=Cell::new(U);
store(&v_code_105,c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseEncodePollingRate")?,U,&[v_pollingRateHz_104.get()])?);
if c.truth({let left=B(c.eq(v_code_105.get(),Null));if !c.truth(left){B(!c.truth(c.method(c.method(this,S("getSupportedPollingRates"),&[])?,S("includes"),&[v_pollingRateHz_104.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),v_pollingRateHz_104.get(),S(" Hz.")])])?);
}}
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseSetFlagRequest")?,U,&[c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("setReportRate"))?,c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LENGTHS")?,S("setReportRate"))?,v_code_105.get()])?])?)?;
store(&v_confirmed_106,'v_opt_107: {c.get({let optional=c.wait(c.method(this,S("readConfig"),&[])?)?;if optional.nil(){break 'v_opt_107 U;}optional},S("pollingRateHz"))?});
if c.truth(B(!c.eq(v_confirmed_106.get(),v_pollingRateHz_104.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_confirmed_106.get();if left.nil(){S("an unknown rate")}else{left}},S(" instead of "),v_pollingRateHz_104.get(),S(" Hz.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("pollingRateHz"),v_pollingRateHz_104.get())])])?;
return Ok(v_pollingRateHz_104.get());
}
Ok(U)
}
// AtkBitmouseHidClient_setDpi @ 224
fn v_AtkBitmouseHidClient_setDpi_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_109=Cell::new(U);
store(&v_dpi_109,arg(args,0));
{

if c.truth(B(!c.truth(c.get(this,S("dpiBlock"))?))){let _={let obj=this;let key=S("dpiBlock");c.set(obj,key,c.wait(c.method(this,S("readDpiBlock"),&[])?)?)?};}
return Ok(c.wait(c.method(this,S("writeStage"),&[{let left='v_opt_110: {c.get({let optional=c.get(this,S("dpiBlock"))?;if optional.nil(){break 'v_opt_110 U;}optional},S("currentIndex"))?};if left.nil(){D(0.0)}else{left}},v_dpi_109.get()])?)?);
}
Ok(U)
}
// AtkBitmouseHidClient_setDpiStageValue @ 230
fn v_AtkBitmouseHidClient_setDpiStageValue_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_112=Cell::new(U);
let v_dpi_113=Cell::new(U);
store(&v_stage_112,arg(args,0));
store(&v_dpi_113,arg(args,1));
{

return Ok(c.wait(c.method(this,S("writeStage"),&[v_stage_112.get(),v_dpi_113.get()])?)?);
}
Ok(U)
}
// callback @ 259
fn v_callback_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_122=Cell::new(U);
store(&v_entry_122,arg(args,0));
Ok(c.get(v_entry_122.get(),S("x"))?)
}
// AtkBitmouseHidClient_setActiveDpiStage @ 239
fn v_AtkBitmouseHidClient_setActiveDpiStage_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_115=Cell::new(U);
store(&v_index_115,arg(args,0));
{
let v_stage_116=Cell::new(U);
let v_confirmed_117=Cell::new(U);
let v_stages_118=Cell::new(U);
if c.truth(B(!c.truth(c.get(this,S("dpiBlock"))?))){let _={let obj=this;let key=S("dpiBlock");c.set(obj,key,c.wait(c.method(this,S("readDpiBlock"),&[])?)?)?};}
store(&v_stage_116,'v_opt_119: {c.get(c.get({let optional=c.get(this,S("dpiBlock"))?;if optional.nil(){break 'v_opt_119 U;}optional},S("stages"))?,v_index_115.get())?});
if c.truth(B(!c.truth(v_stage_116.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not report its DPI stages.")])?);}
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseSetDpiRequest")?,U,&[c.obj(&[(S("index"),v_index_115.get()),
(S("x"),c.get(v_stage_116.get(),S("x"))?),
(S("y"),c.get(v_stage_116.get(),S("y"))?),
(S("red"),c.get(v_stage_116.get(),S("red"))?),
(S("green"),c.get(v_stage_116.get(),S("green"))?),
(S("blue"),c.get(v_stage_116.get(),S("blue"))?),
(S("enable"),B(true))])])?])?)?;
let _={let obj=this;let key=S("dpiBlock");c.set(obj,key,c.wait(c.method(this,S("readDpiBlock"),&[])?)?)?};
store(&v_confirmed_117,'v_opt_120: {c.get({let optional=c.get(this,S("dpiBlock"))?;if optional.nil(){break 'v_opt_120 U;}optional},S("currentIndex"))?});
if c.truth(B(!c.eq(v_confirmed_117.get(),v_index_115.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse stayed on stage "),c.add({let left=v_confirmed_117.get();if left.nil(){D(0.0)}else{left}},D(1.0)),S(" instead of "),c.add(v_index_115.get(),D(1.0)),S(".")])])?);
}}
store(&v_stages_118,{if c.truth(c.get(this,S("dpiBlock"))?){c.method(c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseEnabledStages")?,U,&[c.get(this,S("dpiBlock"))?])?,S("map"),&[c.func(v_callback_121,false,Some(this),&[])])?}else{U}});
let _=c.method(this,S("patch"),&[c.obj(&[(S("dpiStages"),{if c.truth('v_opt_123: {c.get({let optional=v_stages_118.get();if optional.nil(){break 'v_opt_123 U;}optional},S("length"))?}){v_stages_118.get()}else{U}}),
(S("activeDpiStage"),v_confirmed_117.get()),
(S("dpi"),{let left={let left='v_opt_124: {c.get({let optional=c.get(c.get({let optional=c.get(this,S("dpiBlock"))?;if optional.nil(){break 'v_opt_124 U;}optional},S("stages"))?,v_index_115.get())?;if optional.nil(){break 'v_opt_124 U;}optional},S("x"))?};if left.nil(){'v_opt_125: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_125 U;}optional},S("dpi"))?}}else{left}};if left.nil(){D(0.0)}else{left}})])])?;
return Ok(v_index_115.get());
}
Ok(U)
}
// callback @ 299
fn v_callback_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_140=Cell::new(U);
store(&v_entry_140,arg(args,0));
Ok(c.get(v_entry_140.get(),S("x"))?)
}
// AtkBitmouseHidClient_writeStage @ 267
fn v_AtkBitmouseHidClient_writeStage_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_127=Cell::new(U);
let v_dpi_128=Cell::new(U);
store(&v_index_127,arg(args,0));
store(&v_dpi_128,arg(args,1));
{
let v_range_129=Cell::new(U);
let v_stage_130=Cell::new(U);
let v_active_131=Cell::new(U);
let v_confirmed_132=Cell::new(U);
let v_stages_133=Cell::new(U);
store(&v_range_129,c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_DPI_RANGES")?,{let left='v_opt_134: {c.get({let optional=c.get(this,S("activeProduct"))?;if optional.nil(){break 'v_opt_134 U;}optional},S("sensor"))?};if left.nil(){S("PAW3950Ultra")}else{left}})?);
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_128.get()])?));if !c.truth(left){B(c.cmp(v_dpi_128.get(),c.get(v_range_129.get(),S("min"))?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_128.get(),c.get(v_range_129.get(),S("max"))?)>0.0)}else{left}};if !c.truth(left){B(!c.truth(c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseDpiIsOnGrid")?,U,&[v_range_129.get(),v_dpi_128.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.method(v_dpi_128.get(),S("toLocaleString"),&[S("en-US")])?,S(" is not a supported DPI value.")])])?);
}}
if c.truth(B(!c.truth(c.get(this,S("dpiBlock"))?))){let _={let obj=this;let key=S("dpiBlock");c.set(obj,key,c.wait(c.method(this,S("readDpiBlock"),&[])?)?)?};}
store(&v_stage_130,'v_opt_135: {c.get(c.get({let optional=c.get(this,S("dpiBlock"))?;if optional.nil(){break 'v_opt_135 U;}optional},S("stages"))?,v_index_127.get())?});
if c.truth(B(!c.truth(v_stage_130.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not report its DPI stages.")])?);}
store(&v_active_131,{let left='v_opt_136: {c.get({let optional=c.get(this,S("dpiBlock"))?;if optional.nil(){break 'v_opt_136 U;}optional},S("currentIndex"))?};if left.nil(){D(0.0)}else{left}});
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseSetDpiRequest")?,U,&[c.obj(&[(S("index"),v_index_127.get()),
(S("x"),v_dpi_128.get()),
(S("y"),v_dpi_128.get()),
(S("red"),c.get(v_stage_130.get(),S("red"))?),
(S("green"),c.get(v_stage_130.get(),S("green"))?),
(S("blue"),c.get(v_stage_130.get(),S("blue"))?),
(S("enable"),B(c.eq(v_index_127.get(),v_active_131.get())))])])?])?)?;
let _={let obj=this;let key=S("dpiBlock");c.set(obj,key,c.wait(c.method(this,S("readDpiBlock"),&[])?)?)?};
store(&v_confirmed_132,'v_opt_137: {c.get({let optional=c.get(c.get({let optional=c.get(this,S("dpiBlock"))?;if optional.nil(){break 'v_opt_137 U;}optional},S("stages"))?,v_index_127.get())?;if optional.nil(){break 'v_opt_137 U;}optional},S("x"))?});
if c.truth(B(!c.eq(v_confirmed_132.get(),v_dpi_128.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left='v_opt_138: {{let recv=v_confirmed_132.get();if recv.nil(){break 'v_opt_138 U;}c.method(recv,S("toLocaleString"),&[S("en-US")])?}};if left.nil(){S("an unknown value")}else{left}},S(" instead of "),c.method(v_dpi_128.get(),S("toLocaleString"),&[S("en-US")])?,S(" DPI.")])])?);
}}
store(&v_stages_133,{if c.truth(c.get(this,S("dpiBlock"))?){c.method(c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseEnabledStages")?,U,&[c.get(this,S("dpiBlock"))?])?,S("map"),&[c.func(v_callback_139,false,Some(this),&[])])?}else{U}});
let _=c.method(this,S("patch"),&[{let v_obj_141=c.obj(&[]);c.set(v_obj_141,S("dpiStages"),{if c.truth('v_opt_142: {c.get({let optional=v_stages_133.get();if optional.nil(){break 'v_opt_142 U;}optional},S("length"))?}){v_stages_133.get()}else{U}})?;
c.copy(v_obj_141,{if c.truth(B(c.eq(v_index_127.get(),v_active_131.get()))){c.obj(&[(S("dpi"),v_dpi_128.get())])}else{c.obj(&[])}})?;v_obj_141}])?;
return Ok(v_dpi_128.get());
}
Ok(U)
}
// callback @ 312
fn v_callback_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_144=caps[0];
let v_name_149=Cell::new(U);
let v_v_150=arg(args,0);store(&v_name_149,c.get(v_v_150,D(1.0))?);
Ok(B(c.eq(v_name_149.get(),c.val(v_value_144))))
}
// AtkBitmouseHidClient_setLiftOffDistance @ 311
fn v_AtkBitmouseHidClient_setLiftOffDistance_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_144=c.slot(U);
c.assign(v_value_144,arg(args,0));
{
let v_level_145=Cell::new(U);
let v_confirmed_146=Cell::new(U);
store(&v_level_145,'v_opt_147: {c.get({let optional=c.method(c.method(this,S("liftOffLevels"),&[])?,S("find"),&[c.func(v_callback_148,false,Some(this),&[v_value_144])])?;if optional.nil(){break 'v_opt_147 U;}optional},D(0.0))?});
if c.truth(B(c.eq(v_level_145.get(),U))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support a "),c.method(c.val(v_value_144),S("toLowerCase"),&[])?,S(" lift-off distance.")])])?);
}}
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseSetLiftOffRequest")?,U,&[v_level_145.get()])?])?)?;
store(&v_confirmed_146,c.method(this,S("decodeLiftOff"),&[c.wait(c.method(this,S("readConfig"),&[])?)?])?);
if c.truth(B(!c.eq(v_confirmed_146.get(),c.val(v_value_144)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),c.method(c.call(c.global("String"),U,&[{let left=v_confirmed_146.get();if left.nil(){S("unknown")}else{left}}])?,S("toLowerCase"),&[])?,S(" lift-off distance instead of "),c.method(c.val(v_value_144),S("toLowerCase"),&[])?,S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("liftOffDistance"),v_confirmed_146.get())])])?;
return Ok(v_confirmed_146.get());
}
Ok(U)
}
// AtkBitmouseHidClient_setLiftOffScale @ 329
fn v_AtkBitmouseHidClient_setLiftOffScale_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_152=Cell::new(U);
store(&v_code_152,arg(args,0));
{
let v_config_153=Cell::new(U);
let v_confirmed_154=Cell::new(U);
if c.truth(B(!c.eq(c.get(c.get(this,S("liftOff"))?,S("kind"))?,S("slider")))){{

return Err(c.new_(c.global("Error"),&[S("This mouse offers whole-millimetre lift-off, not a continuous range.")])?);
}}
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseSetLiftOffRequest")?,U,&[v_code_152.get()])?])?)?;
store(&v_config_153,c.wait(c.method(this,S("readConfig"),&[])?)?);
store(&v_confirmed_154,{if c.truth(v_config_153.get()){c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseDecodeLiftOffLevel")?,U,&[c.get(v_config_153.get(),S("offsetCalibration"))?])?}else{Null}});
if c.truth(B(!c.eq(v_confirmed_154.get(),v_code_152.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept lift-off code "),{let left=v_confirmed_154.get();if left.nil(){S("unknown")}else{left}},S(" instead of "),v_code_152.get(),S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("liftOffDistance"),c.method(this,S("decodeLiftOff"),&[v_config_153.get()])?),
(S("liftOffScale"),c.method(this,S("liftOffScale"),&[v_config_153.get()])?)])])?;
return Ok(v_code_152.get());
}
Ok(U)
}
// AtkBitmouseHidClient_liftOff @ 345
fn v_AtkBitmouseHidClient_liftOff_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_156: {c.get({let optional=c.get(this,S("activeProduct"))?;if optional.nil(){break 'v_opt_156 U;}optional},S("liftOff"))?};if left.nil(){c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_DEFAULT_LIFT_OFF")?}else{left}});
}
Ok(U)
}
// callback @ 351
fn v_callback_160(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stops_158=caps[0];
let v_code_161=Cell::new(U);
let v_index_162=Cell::new(U);
store(&v_code_161,arg(args,0));
store(&v_index_162,arg(args,1));
Ok(c.list(&[v_code_161.get(),c.call(c.load("m_drivers_atk_bitmouse_hid",super::m_drivers_atk_bitmouse_hid::init,"liftOffName")?,U,&[v_index_162.get(),c.get(c.val(v_stops_158),S("length"))?])?]))
}
// AtkBitmouseHidClient_liftOffLevels @ 349
fn v_AtkBitmouseHidClient_liftOffLevels_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_stops_158=c.slot(U);
let v_v_159=c.get(this,S("liftOff"))?;c.assign(v_stops_158,c.get(v_v_159,S("stops"))?);
return Ok(c.method(c.val(v_stops_158),S("map"),&[c.func(v_callback_160,false,Some(this),&[v_stops_158])])?);
}
Ok(U)
}
// AtkBitmouseHidClient_liftOffScale @ 354
fn v_AtkBitmouseHidClient_liftOffScale_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_164=Cell::new(U);
store(&v_config_164,arg(args,0));
{
let v_liftOff_165=Cell::new(U);
let v_code_166=Cell::new(U);
let v_millimetres_167=Cell::new(U);
store(&v_liftOff_165,c.get(this,S("liftOff"))?);
if c.truth({let left=B(!c.truth(v_config_164.get()));if !c.truth(left){B(!c.eq(c.get(v_liftOff_165.get(),S("kind"))?,S("slider")))}else{left}}){return Ok(Null);}
store(&v_code_166,c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseDecodeLiftOffLevel")?,U,&[c.get(v_config_164.get(),S("offsetCalibration"))?])?);
store(&v_millimetres_167,c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseLiftOffMillimetres")?,U,&[v_code_166.get()])?);
if c.truth(B(c.eq(v_millimetres_167.get(),Null))){return Ok(Null);}
return Ok(c.obj(&[(S("value"),v_code_166.get()),
(S("min"),c.get(v_liftOff_165.get(),S("min"))?),
(S("max"),c.get(v_liftOff_165.get(),S("max"))?),
(S("millimetres"),v_millimetres_167.get()),
(S("minMillimetres"),c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseLiftOffMillimetres")?,U,&[c.get(v_liftOff_165.get(),S("min"))?])?),
(S("maxMillimetres"),c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseLiftOffMillimetres")?,U,&[c.get(v_liftOff_165.get(),S("max"))?])?)]));
}
Ok(U)
}
// AtkBitmouseHidClient_setAngleSnapping @ 372
fn v_AtkBitmouseHidClient_setAngleSnapping_168(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_169=Cell::new(U);
store(&v_enabled_169,arg(args,0));
{
let v_confirmed_170=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseSetFlagRequest")?,U,&[c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("setLinearCorrection"))?,c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LENGTHS")?,S("setLinearCorrection"))?,{if c.truth(v_enabled_169.get()){D(1.0)}else{D(0.0)}}])?])?)?;
store(&v_confirmed_170,'v_opt_171: {c.get({let optional=c.wait(c.method(this,S("readConfig"),&[])?)?;if optional.nil(){break 'v_opt_171 U;}optional},S("linearCorrection"))?});
if c.truth(B(!c.eq(v_confirmed_170.get(),v_enabled_169.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left angle snapping "),{if c.truth(v_confirmed_170.get()){S("on")}else{S("off")}},S(".")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("angleSnapping"),v_confirmed_170.get())])])?;
return Ok(v_confirmed_170.get());
}
Ok(U)
}
// AtkBitmouseHidClient_setLongRangeMode @ 381
fn v_AtkBitmouseHidClient_setLongRangeMode_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_173=Cell::new(U);
store(&v_enabled_173,arg(args,0));
{
let v_byte_174=Cell::new(U);
let v_confirmed_175=Cell::new(U);
if c.truth('v_opt_176: {c.get({let optional=c.get(this,S("features"))?;if optional.nil(){break 'v_opt_176 U;}optional},S("noFarDistance"))?}){return Err(c.new_(c.global("Error"),&[S("This mouse does not support long-range mode.")])?);}
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseSetFarDistanceRequest")?,U,&[v_enabled_173.get()])?])?)?;
store(&v_byte_174,c.wait(c.method(this,S("readAddressByte"),&[c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_ADDRESS")?,S("farDistance"))?])?)?);
store(&v_confirmed_175,{if c.truth(B(c.eq(v_byte_174.get(),Null))){Null}else{B(c.eq(v_byte_174.get(),D(1.0)))}});
if c.truth(B(!c.eq(v_confirmed_175.get(),v_enabled_173.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left long-range mode "),{if c.truth(v_confirmed_175.get()){S("on")}else{S("off")}},S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("longRangeMode"),v_confirmed_175.get())])])?;
return Ok(v_confirmed_175.get());
}
Ok(U)
}
// AtkBitmouseHidClient_setSensorMode @ 393
fn v_AtkBitmouseHidClient_setSensorMode_177(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_178=Cell::new(U);
store(&v_mode_178,arg(args,0));
{
let v_code_179=Cell::new(U);
let v_confirmed_180=Cell::new(U);
store(&v_code_179,c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseEncodeSensorMode")?,U,&[v_mode_178.get()])?);
if c.truth({let left=B(c.eq(v_code_179.get(),Null));if !c.truth(left){{let left=B(c.eq(v_mode_178.get(),S("Ultra")));if c.truth(left){'v_opt_181: {c.get({let optional=c.get(this,S("features"))?;if optional.nil(){break 'v_opt_181 U;}optional},S("noAthleticsMax"))?}}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support a "),v_mode_178.get(),S(" sensor mode.")])])?);
}}
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseSetSensorModeRequest")?,U,&[v_code_179.get()])?])?)?;
store(&v_confirmed_180,c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseDecodeSensorMode")?,U,&[{let left=c.wait(c.method(this,S("readAddressByte"),&[c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_ADDRESS")?,S("sensorModel"))?])?)?;if left.nil(){D(-c.num(D(1.0)))}else{left}}])?);
if c.truth(B(!c.eq(v_confirmed_180.get(),v_mode_178.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept the "),{let left=v_confirmed_180.get();if left.nil(){S("unknown")}else{left}},S(" sensor mode instead of "),v_mode_178.get(),S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("sensorMode"),v_confirmed_180.get())])])?;
return Ok(v_confirmed_180.get());
}
Ok(U)
}
// callback @ 411
fn v_callback_187(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_level_185=caps[0];
let v_code_188=Cell::new(U);
let v_v_189=arg(args,0);store(&v_code_188,c.get(v_v_189,D(0.0))?);
Ok(B(c.eq(v_code_188.get(),c.val(v_level_185))))
}
// AtkBitmouseHidClient_decodeLiftOff @ 406
fn v_AtkBitmouseHidClient_decodeLiftOff_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_183=Cell::new(U);
store(&v_config_183,arg(args,0));
{
let v_millimetres_184=Cell::new(U);
if c.truth(B(!c.truth(v_config_183.get()))){return Ok(Null);}
if c.truth(B(c.eq(c.get(c.get(this,S("liftOff"))?,S("kind"))?,S("millimetres")))){{
let v_level_185=c.slot(U);
c.assign(v_level_185,c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseDecodeLiftOffLevel")?,U,&[c.get(v_config_183.get(),S("offsetCalibration"))?])?);
return Ok({let left='v_opt_186: {c.get({let optional=c.method(c.method(this,S("liftOffLevels"),&[])?,S("find"),&[c.func(v_callback_187,false,Some(this),&[v_level_185])])?;if optional.nil(){break 'v_opt_186 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
}}
store(&v_millimetres_184,c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseLiftOffMillimetres")?,U,&[c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseDecodeLiftOffLevel")?,U,&[c.get(v_config_183.get(),S("offsetCalibration"))?])?])?);
if c.truth(B(c.eq(v_millimetres_184.get(),Null))){return Ok(Null);}
if c.truth(B(c.cmp(v_millimetres_184.get(),D(1.0))<0.0)){return Ok(S("Low"));}
return Ok({if c.truth(B(c.cmp(v_millimetres_184.get(),D(1.5))<0.0)){S("Medium")}else{S("High")}});
}
Ok(U)
}
// callback @ 422
fn v_callback_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// AtkBitmouseHidClient_readAddressByte @ 421
fn v_AtkBitmouseHidClient_readAddressByte_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_191=Cell::new(U);
store(&v_address_191,arg(args,0));
{
let v_reply_192=Cell::new(U);
store(&v_reply_192,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseAddressDataRequest")?,U,&[v_address_191.get(),D(1.0)])?])?,S("catch"),&[c.func(v_callback_193,false,Some(this),&[])])?)?);
return Ok({let left='v_opt_194: {c.get(c.get({let optional=v_reply_192.get();if optional.nil(){break 'v_opt_194 U;}optional},S("payload"))?,c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_ADDRESS_DATA_OFFSET")?)?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// AtkBitmouseHidClient_setMotionSync @ 425
fn v_AtkBitmouseHidClient_setMotionSync_195(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_196=Cell::new(U);
store(&v_enabled_196,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("setMotionSync"))?,c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LENGTHS")?,S("setMotionSync"))?,v_enabled_196.get(),S("motionSync"),S("Motion Sync")])?)?);
}
Ok(U)
}
// AtkBitmouseHidClient_setRippleControl @ 428
fn v_AtkBitmouseHidClient_setRippleControl_197(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_198=Cell::new(U);
store(&v_enabled_198,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("setRippleControl"))?,c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LENGTHS")?,S("setRippleControl"))?,v_enabled_198.get(),S("rippleControl"),S("ripple control")])?)?);
}
Ok(U)
}
// AtkBitmouseHidClient_setDebounceTime @ 431
fn v_AtkBitmouseHidClient_setDebounceTime_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_200=Cell::new(U);
store(&v_milliseconds_200,arg(args,0));
{
let v_confirmed_201=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.method(this,S("getDebounceOptions"),&[])?,S("includes"),&[v_milliseconds_200.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported debounce time: "),v_milliseconds_200.get(),S(" ms.")])])?);
}}
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseSetFlagRequest")?,U,&[c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("setStabilizationTime"))?,c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LENGTHS")?,S("setStabilizationTime"))?,v_milliseconds_200.get()])?])?)?;
store(&v_confirmed_201,'v_opt_202: {c.get({let optional=c.wait(c.method(this,S("readConfig"),&[])?)?;if optional.nil(){break 'v_opt_202 U;}optional},S("debounceMs"))?});
if c.truth(B(!c.eq(v_confirmed_201.get(),v_milliseconds_200.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_confirmed_201.get();if left.nil(){S("an unknown value")}else{left}},S(" ms of debounce instead of "),v_milliseconds_200.get(),S(" ms.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("debounceMs"),v_milliseconds_200.get())])])?;
return Ok(v_milliseconds_200.get());
}
Ok(U)
}
// AtkBitmouseHidClient_setSleepTimeout @ 443
fn v_AtkBitmouseHidClient_setSleepTimeout_203(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_204=Cell::new(U);
store(&v_seconds_204,arg(args,0));
{
let v_confirmed_205=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_seconds_204.get()])?));if !c.truth(left){B(c.cmp(v_seconds_204.get(),c.load("m_drivers_atk_bitmouse_hid",super::m_drivers_atk_bitmouse_hid::init,"SLEEP_MIN_SECONDS")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_seconds_204.get(),c.load("m_drivers_atk_bitmouse_hid",super::m_drivers_atk_bitmouse_hid::init,"SLEEP_MAX_SECONDS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The sleep timeout must be between "),c.load("m_drivers_atk_bitmouse_hid",super::m_drivers_atk_bitmouse_hid::init,"SLEEP_MIN_SECONDS")?,S(" and "),c.load("m_drivers_atk_bitmouse_hid",super::m_drivers_atk_bitmouse_hid::init,"SLEEP_MAX_SECONDS")?,S(" seconds.")])])?);
}}
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseSetSleepRequest")?,U,&[v_seconds_204.get()])?])?)?;
store(&v_confirmed_205,'v_opt_206: {c.get({let optional=c.wait(c.method(this,S("readConfig"),&[])?)?;if optional.nil(){break 'v_opt_206 U;}optional},S("sleepSeconds"))?});
if c.truth(B(!c.eq(v_confirmed_205.get(),v_seconds_204.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),{let left=v_confirmed_205.get();if left.nil(){S("unknown")}else{left}},S(" second sleep timeout instead of "),v_seconds_204.get(),S(" seconds.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("sleepTimeout"),v_seconds_204.get())])])?;
return Ok(v_seconds_204.get());
}
Ok(U)
}
// AtkBitmouseHidClient_setFlag @ 455
fn v_AtkBitmouseHidClient_setFlag_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_commandId_208=Cell::new(U);
let v_lengths_209=Cell::new(U);
let v_enabled_210=Cell::new(U);
let v_field_211=Cell::new(U);
let v_label_212=Cell::new(U);
store(&v_commandId_208,arg(args,0));
store(&v_lengths_209,arg(args,1));
store(&v_enabled_210,arg(args,2));
store(&v_field_211,arg(args,3));
store(&v_label_212,arg(args,4));
{
let v_config_213=Cell::new(U);
let v_confirmed_214=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseSetFlagRequest")?,U,&[v_commandId_208.get(),v_lengths_209.get(),{if c.truth(v_enabled_210.get()){D(1.0)}else{D(0.0)}}])?])?)?;
store(&v_config_213,c.wait(c.method(this,S("readConfig"),&[])?)?);
store(&v_confirmed_214,{if c.truth(v_config_213.get()){c.get(v_config_213.get(),v_field_211.get())?}else{Null}});
if c.truth(B(!c.eq(v_confirmed_214.get(),v_enabled_210.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left "),v_label_212.get(),S(" "),{if c.truth(v_confirmed_214.get()){S("on")}else{S("off")}},S(".")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(v_field_211.get(),v_confirmed_214.get())])])?;
return Ok(v_confirmed_214.get());
}
Ok(U)
}
// AtkBitmouseHidClient_activeStage @ 464
fn v_AtkBitmouseHidClient_activeStage_215(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_block_216=Cell::new(U);
store(&v_block_216,c.get(this,S("dpiBlock"))?);
if c.truth(B(!c.truth(v_block_216.get()))){return Ok(Null);}
return Ok({let left='v_opt_217: {c.get({let optional=c.get(c.get(v_block_216.get(),S("stages"))?,c.get(v_block_216.get(),S("currentIndex"))?)?;if optional.nil(){break 'v_opt_217 U;}optional},S("x"))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 476
fn v_callback_223(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// AtkBitmouseHidClient_readConfig @ 470
fn v_AtkBitmouseHidClient_readConfig_218(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_paramLen_219=Cell::new(U);
let v_cmdLen_220=Cell::new(U);
let v_reply_221=Cell::new(U);
let v_v_222=c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LENGTHS")?,S("getCurrentMouseConfig"))?;store(&v_paramLen_219,c.get(v_v_222,D(0.0))?);store(&v_cmdLen_220,c.get(v_v_222,D(1.0))?);
store(&v_reply_221,c.wait(c.method(c.method(this,S("exchange"),&[c.obj(&[(S("commandId"),c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("getCurrentMouseConfig"))?),
(S("paramLen"),v_paramLen_219.get()),
(S("cmdLen"),v_cmdLen_220.get())])])?,S("catch"),&[c.func(v_callback_223,false,Some(this),&[])])?)?);
return Ok({if c.truth(v_reply_221.get()){c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseDecodeConfig")?,U,&[c.get(v_reply_221.get(),S("payload"))?])?}else{Null}});
}
Ok(U)
}
// callback @ 481
fn v_callback_229(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// AtkBitmouseHidClient_readByte @ 479
fn v_AtkBitmouseHidClient_readByte_224(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_commandId_225=Cell::new(U);
let v_lengths_226=Cell::new(U);
let v_target_227=Cell::new(U);
store(&v_commandId_225,arg(args,0));
store(&v_lengths_226,arg(args,1));
store(&v_target_227,arg(args,2));
{
let v_reply_228=Cell::new(U);
store(&v_reply_228,c.wait(c.method(c.method(this,S("exchange"),&[c.obj(&[(S("commandId"),v_commandId_225.get()),
(S("paramLen"),c.get(v_lengths_226.get(),D(0.0))?),
(S("cmdLen"),c.get(v_lengths_226.get(),D(1.0))?),
(S("target"),v_target_227.get())])])?,S("catch"),&[c.func(v_callback_229,false,Some(this),&[])])?)?);
return Ok({if c.truth({let left=v_reply_228.get();if c.truth(left){c.get(c.get(v_reply_228.get(),S("payload"))?,S("length"))?}else{left}}){c.get(c.get(v_reply_228.get(),S("payload"))?,D(0.0))?}else{Null}});
}
Ok(U)
}
// callback @ 489
fn v_callback_236(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// AtkBitmouseHidClient_readDpiBlock @ 485
fn v_AtkBitmouseHidClient_readDpiBlock_230(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_bytes_231=Cell::new(U);
store(&v_bytes_231,c.list(&[]));
{'v_loop_232: for elem in c.items(c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseDpiBlockAddresses")?,U,&[])?)?{c.step()?;let v_address_233=Cell::new(U);store(&v_address_233,elem);'v_loop_232_next: {{
let v_reply_234=Cell::new(U);
let v_chunk_235=Cell::new(U);
store(&v_reply_234,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseAddressDataRequest")?,U,&[v_address_233.get(),c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_DPI_BLOCK_CHUNK")?])?])?,S("catch"),&[c.func(v_callback_236,false,Some(this),&[])])?)?);
if c.truth(B(!c.truth(v_reply_234.get()))){return Ok(Null);}
store(&v_chunk_235,c.method(c.get(v_reply_234.get(),S("payload"))?,S("subarray"),&[c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_ADDRESS_DATA_OFFSET")?,c.add(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_ADDRESS_DATA_OFFSET")?,c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_DPI_BLOCK_CHUNK")?)])?);
if c.truth(B(c.cmp(c.get(v_chunk_235.get(),S("length"))?,c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_DPI_BLOCK_CHUNK")?)<0.0)){return Ok(Null);}
let _=c.method(v_bytes_231.get(),S("push"),&{let mut v_v_237=Vec::new();v_v_237.extend(c.items(v_chunk_235.get())?);v_v_237})?;
}}}}
return Ok(c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseDecodeDpiBlock")?,U,&[v_bytes_231.get()])?);
}
Ok(U)
}
// AtkBitmouseHidClient_readFirmware @ 499
fn v_AtkBitmouseHidClient_readFirmware_238(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_lines_239=Cell::new(U);
let v_mouse_240=Cell::new(U);
store(&v_lines_239,c.list(&[]));
store(&v_mouse_240,c.wait(c.method(this,S("readVersion"),&[c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("getDeviceVersion"))?,c.get(this,S("target"))?])?)?);
if c.truth(v_mouse_240.get()){let _=c.method(v_lines_239.get(),S("push"),&[c.concat(&[S("Mouse "),v_mouse_240.get(),S("")])])?;}
if c.truth('v_opt_241: {c.get({let optional=c.get(this,S("product"))?;if optional.nil(){break 'v_opt_241 U;}optional},S("receiver"))?}){{
let v_dongle_242=Cell::new(U);
store(&v_dongle_242,c.wait(c.method(this,S("readVersion"),&[c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("getDongleVersion"))?,c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_TARGET")?,S("device"))?])?)?);
if c.truth(v_dongle_242.get()){let _=c.method(v_lines_239.get(),S("push"),&[c.concat(&[S("Dongle "),v_dongle_242.get(),S("")])])?;}
}}
return Ok(v_lines_239.get());
}
Ok(U)
}
// callback @ 514
fn v_callback_250(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// AtkBitmouseHidClient_readVersion @ 512
fn v_AtkBitmouseHidClient_readVersion_243(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_commandId_244=Cell::new(U);
let v_target_245=Cell::new(U);
store(&v_commandId_244,arg(args,0));
store(&v_target_245,arg(args,1));
{
let v_paramLen_246=Cell::new(U);
let v_cmdLen_247=Cell::new(U);
let v_reply_248=Cell::new(U);
let v_v_249=c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LENGTHS")?,S("getDeviceVersion"))?;store(&v_paramLen_246,c.get(v_v_249,D(0.0))?);store(&v_cmdLen_247,c.get(v_v_249,D(1.0))?);
store(&v_reply_248,c.wait(c.method(c.method(this,S("exchange"),&[c.obj(&[(S("commandId"),v_commandId_244.get()),
(S("paramLen"),v_paramLen_246.get()),
(S("cmdLen"),v_cmdLen_247.get()),
(S("target"),v_target_245.get())])])?,S("catch"),&[c.func(v_callback_250,false,Some(this),&[])])?)?);
return Ok({if c.truth(v_reply_248.get()){c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseDecodeVersion")?,U,&[c.get(v_reply_248.get(),S("payload"))?])?}else{Null}});
}
Ok(U)
}
// callback @ 529
fn v_callback_257(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// AtkBitmouseHidClient_readCidMid @ 522
fn v_AtkBitmouseHidClient_readCidMid_251(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_paramLen_252=Cell::new(U);
let v_cmdLen_253=Cell::new(U);
let v_reply_254=Cell::new(U);
let v_identity_255=Cell::new(U);
let v_v_256=c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LENGTHS")?,S("mouseCidMid"))?;store(&v_paramLen_252,c.get(v_v_256,D(0.0))?);store(&v_cmdLen_253,c.get(v_v_256,D(1.0))?);
store(&v_reply_254,c.wait(c.method(c.method(this,S("exchange"),&[c.obj(&[(S("commandId"),c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("mouseCidMid"))?),
(S("paramLen"),v_paramLen_252.get()),
(S("cmdLen"),v_cmdLen_253.get()),
(S("payload"),c.list(&[D(0.0)]))])])?,S("catch"),&[c.func(v_callback_257,false,Some(this),&[])])?)?);
store(&v_identity_255,{if c.truth(v_reply_254.get()){c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseDecodeCidMid")?,U,&[c.get(v_reply_254.get(),S("payload"))?])?}else{Null}});
return Ok({if c.truth(v_identity_255.get()){c.concat(&[S(""),c.get(v_identity_255.get(),S("cid"))?,S(","),c.get(v_identity_255.get(),S("mid"))?,S("")])}else{Null}});
}
Ok(U)
}
// callback @ 542
fn v_callback_264(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// AtkBitmouseHidClient_readReceiverCidMid @ 534
fn v_AtkBitmouseHidClient_readReceiverCidMid_258(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_paramLen_259=Cell::new(U);
let v_cmdLen_260=Cell::new(U);
let v_reply_261=Cell::new(U);
let v_identity_262=Cell::new(U);
let v_v_263=c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LENGTHS")?,S("getMouseCidMidDongle"))?;store(&v_paramLen_259,c.get(v_v_263,D(0.0))?);store(&v_cmdLen_260,c.get(v_v_263,D(1.0))?);
store(&v_reply_261,c.wait(c.method(c.method(this,S("exchange"),&[c.obj(&[(S("commandId"),c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("getMouseCidMidDongle"))?),
(S("paramLen"),v_paramLen_259.get()),
(S("cmdLen"),v_cmdLen_260.get()),
(S("target"),c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_TARGET")?,S("device"))?),
(S("payload"),c.list(&[D(0.0)]))])])?,S("catch"),&[c.func(v_callback_264,false,Some(this),&[])])?)?);
store(&v_identity_262,{if c.truth(v_reply_261.get()){c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseDecodeCidMid")?,U,&[c.get(v_reply_261.get(),S("payload"))?])?}else{Null}});
return Ok({if c.truth(v_identity_262.get()){c.concat(&[S(""),c.get(v_identity_262.get(),S("cid"))?,S(","),c.get(v_identity_262.get(),S("mid"))?,S("")])}else{Null}});
}
Ok(U)
}
// AtkBitmouseHidClient_confirmsProduct @ 547
fn v_AtkBitmouseHidClient_confirmsProduct_265(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_expected_266=Cell::new(U);
let v_actual_267=Cell::new(U);
store(&v_expected_266,'v_opt_268: {c.get({let optional=c.get(this,S("activeProduct"))?;if optional.nil(){break 'v_opt_268 U;}optional},S("cidMid"))?});
if c.truth(B(!c.truth(v_expected_266.get()))){return Ok(Null);}
store(&v_actual_267,c.wait(c.method(this,S("readCidMid"),&[])?)?);
return Ok({if c.truth(B(c.eq(v_actual_267.get(),Null))){Null}else{B(c.eq(v_actual_267.get(),v_expected_266.get()))}});
}
Ok(U)
}
// AtkBitmouseHidClient_checkPairedMouse @ 562
fn v_AtkBitmouseHidClient_checkPairedMouse_269(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_recheck_270=Cell::new(U);
let v_v_271=arg(args,0);store(&v_recheck_270,if v_v_271.undef(){B(false)}else{v_v_271});
{
let v_pairs_272=Cell::new(U);
let v_cidMid_273=Cell::new(U);
let v_paired_274=Cell::new(U);
store(&v_pairs_272,'v_opt_275: {c.get({let optional=c.get(this,S("product"))?;if optional.nil(){break 'v_opt_275 U;}optional},S("pairedMice"))?});
if c.truth({let left=B(!c.truth(v_pairs_272.get()));if !c.truth(left){{let left=c.get(this,S("identityConfirmed"))?;if c.truth(left){B(!c.truth(v_recheck_270.get()))}else{left}}}else{left}}){return Ok(U);}
store(&v_cidMid_273,c.wait(c.method(this,S("readCidMid"),&[])?)?);
store(&v_paired_274,{if c.truth({let left=v_cidMid_273.get();if c.truth(left){c.method(v_pairs_272.get(),S("includes"),&[v_cidMid_273.get()])?}else{left}}){c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseProductForCidMid")?,U,&[v_cidMid_273.get()])?}else{U}});
if c.truth(B(!c.truth(v_paired_274.get()))){{

let _={let obj=this;let key=S("identityConfirmed");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("dpiBlock");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
return Err(c.new_(c.global("Error"),&[{if c.truth(B(c.eq(v_cidMid_273.get(),Null))){S("The paired mouse did not answer — it may be asleep or out of range.")}else{c.concat(&[S("The paired mouse (model "),v_cidMid_273.get(),S(") is not one this receiver supports ("),c.method(v_pairs_272.get(),S("join"),&[S(" or ")])?,S(").")])}}])?);
}}
let _={let obj=this;let key=S("pairedProduct");c.set(obj,key,v_paired_274.get())?};
let _={let obj=this;let key=S("identityConfirmed");c.set(obj,key,B(true))?};
}
Ok(U)
}
// callback @ 584
fn v_callback_279(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_277=caps[0];


{
let v_frame_280=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_frame_280,c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseEncodeRequest")?,U,&[{let v_obj_281=c.obj(&[]);c.copy(v_obj_281,c.val(v_request_277))?;
c.set(v_obj_281,S("target"),{let left=c.get(c.val(v_request_277),S("target"))?;if left.nil(){c.get(this,S("target"))?}else{left}})?;v_obj_281}])?);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_REPORT_ID")?,v_frame_280.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_atk_bitmouse_hid",super::m_drivers_atk_bitmouse_hid::init,"delay")?,U,&[c.load("m_drivers_atk_bitmouse_hid",super::m_drivers_atk_bitmouse_hid::init,"WRITE_SETTLE_MS")?])?)?;
}
Ok(U)
}
// AtkBitmouseHidClient_write @ 579
fn v_AtkBitmouseHidClient_write_276(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_277=c.slot(U);
c.assign(v_request_277,arg(args,0));
{

let _=c.wait(c.method(this,S("checkPairedMouse"),&[B(true)])?)?;
if c.truth('v_opt_278: {c.get({let optional=c.get(this,S("activeProduct"))?;if optional.nil(){break 'v_opt_278 U;}optional},S("readOnly"))?}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("activeProduct"))?,S("name"))?,S(" is read-only for now: its settings are not all verified yet.")])])?);
}}
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_279,true,Some(this),&[v_request_277])])?)?;
}
Ok(U)
}
// callback @ 597
fn v_callback_293(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_291=caps[0];
let v_listener_292=caps[1];


{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_291)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_292)])?;
}
Ok(U)
}
// callback @ 601
fn v_callback_294(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_290=caps[0];
let v_reject_289=caps[1];


{

let _=c.call(c.val(v_finish_290),U,&[])?;
let _=c.call(c.val(v_reject_289),U,&[c.new_(c.global("Error"),&[S("The mouse did not answer — it may be asleep or out of range.")])?])?;
}
Ok(U)
}
// callback @ 605
fn v_callback_295(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_283=caps[0];
let v_finish_290=caps[1];
let v_reject_289=caps[2];
let v_resolve_288=caps[3];
let v_event_296=Cell::new(U);
store(&v_event_296,arg(args,0));
{
let v_decoded_297=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_296.get(),S("reportId"))?,c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_REPORT_ID")?))){return Ok(U);}
store(&v_decoded_297,c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseDecodeReply")?,U,&[c.call(c.load("m_drivers_atk_bitmouse_hid",super::m_drivers_atk_bitmouse_hid::init,"copyDataView")?,U,&[c.get(v_event_296.get(),S("data"))?])?])?);
if c.truth({let left=B(!c.truth(v_decoded_297.get()));if !c.truth(left){B(!c.eq(c.get(v_decoded_297.get(),S("commandId"))?,c.get(c.val(v_request_283),S("commandId"))?))}else{left}}){return Ok(U);}
let _=c.call(c.val(v_finish_290),U,&[])?;
if c.truth(c.get(v_decoded_297.get(),S("isError"))?){{

let _=c.call(c.val(v_reject_289),U,&[c.new_(c.global("Error"),&[c.concat(&[S("The mouse rejected command "),c.get(c.val(v_request_283),S("commandId"))?,S(".")])])?])?;
return Ok(U);
}}
let _=c.call(c.val(v_resolve_288),U,&[v_decoded_297.get()])?;
}
Ok(U)
}
// callback @ 619
fn v_callback_298(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_290=caps[0];
let v_reject_289=caps[1];
let v_error_299=Cell::new(U);
store(&v_error_299,arg(args,0));
{

let _=c.call(c.val(v_finish_290),U,&[])?;
let _=c.call(c.val(v_reject_289),U,&[v_error_299.get()])?;
}
Ok(U)
}
// callback @ 596
fn v_callback_287(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_283=caps[0];
let v_frame_284=caps[1];
let v_resolve_288=c.slot(U);
let v_reject_289=c.slot(U);
c.assign(v_resolve_288,arg(args,0));
c.assign(v_reject_289,arg(args,1));
{
let v_finish_290=c.slot(U);
let v_timer_291=c.slot(U);
let v_listener_292=c.slot(U);
c.assign(v_finish_290,c.func(v_callback_293,false,Some(this),&[v_timer_291,v_listener_292]));
c.assign(v_timer_291,c.call(c.global("setTimeout"),U,&[c.func(v_callback_294,false,Some(this),&[v_finish_290,v_reject_289]),c.load("m_drivers_atk_bitmouse_hid",super::m_drivers_atk_bitmouse_hid::init,"REPLY_TIMEOUT_MS")?])?);
c.assign(v_listener_292,c.func(v_callback_295,false,Some(this),&[v_request_283,v_finish_290,v_reject_289,v_resolve_288]));
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.val(v_listener_292)])?;
let _=c.method(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_REPORT_ID")?,c.val(v_frame_284)])?,S("catch"),&[c.func(v_callback_298,false,Some(this),&[v_finish_290,v_reject_289])])?;
}
Ok(U)
}
// callback @ 594
fn v_callback_286(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_283=caps[0];
let v_frame_284=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_287,false,Some(this),&[v_request_283,v_frame_284])])?)?);
}
Ok(U)
}
// AtkBitmouseHidClient_exchange @ 592
fn v_AtkBitmouseHidClient_exchange_282(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_283=c.slot(U);
c.assign(v_request_283,arg(args,0));
{
let v_frame_284=c.slot(U);
c.assign(v_frame_284,c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseEncodeRequest")?,U,&[{let v_obj_285=c.obj(&[]);c.copy(v_obj_285,c.val(v_request_283))?;
c.set(v_obj_285,S("target"),{let left=c.get(c.val(v_request_283),S("target"))?;if left.nil(){c.get(this,S("target"))?}else{left}})?;v_obj_285}])?);
return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_286,true,Some(this),&[v_request_283,v_frame_284])])?)?);
}
Ok(U)
}
// AtkBitmouseHidClient_patch @ 626
fn v_AtkBitmouseHidClient_patch_300(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changes_301=Cell::new(U);
store(&v_changes_301,arg(args,0));
{

if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_302=c.obj(&[]);c.copy(v_obj_302,c.get(this,S("lastStatus"))?)?;
c.copy(v_obj_302,v_changes_301.get())?;v_obj_302})?};}
}
Ok(U)
}
// callback @ 632
fn v_callback_306(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// AtkBitmouseHidClient_run @ 630
fn v_AtkBitmouseHidClient_run_303(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_304=Cell::new(U);
store(&v_task_304,arg(args,0));
{
let v_started_305=Cell::new(U);
store(&v_started_305,c.method(c.get(this,S("queue"))?,S("then"),&[v_task_304.get(),v_task_304.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_started_305.get(),S("catch"),&[c.func(v_callback_306,false,Some(this),&[])])?)?};
return Ok(c.wait(v_started_305.get())?);
}
Ok(U)
}
// AtkBitmouseHidClient_fields @ 0
fn v_AtkBitmouseHidClient_fields_307(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("canDisableSleep");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("dpiBlock");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("pairedProduct");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("pairedResolved");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("identityConfirmed");c.set(obj,key,B(false))?};
}
Ok(U)
}
