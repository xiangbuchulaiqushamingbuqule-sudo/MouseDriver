// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/pwnage/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_pwnage_hid","POLL_DELAY_MS",D(20.0));
c.define("m_drivers_pwnage_hid","POLLS_PER_SEND",D(25.0));
c.define("m_drivers_pwnage_hid","SENDS",D(5.0));
c.define("m_drivers_pwnage_hid","PwnageHidClient",{let class=c.class("PwnageHidClient",U,c.func(v_PwnageHidClient_fields_146,false,None,&[]),c.func(v_PwnageHidClient_constructor_1,false,None,&[]),&[(false,false,"serialize",c.func(v_PwnageHidClient_serialize_3,false,None,&[])),
(true,false,"isSupported",c.func(v_PwnageHidClient_isSupported_10,false,None,&[])),
(false,true,"product",c.func(v_PwnageHidClient_product_19,false,None,&[])),
(false,false,"isWirelessPath",c.func(v_PwnageHidClient_isWirelessPath_21,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_PwnageHidClient_pollIntervalMs_22,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_PwnageHidClient_getDpiOptions_23,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_PwnageHidClient_getSleepOptions_27,false,None,&[])),
(false,false,"open",c.func(v_PwnageHidClient_open_29,true,None,&[])),
(false,false,"close",c.func(v_PwnageHidClient_close_30,true,None,&[])),
(false,false,"readStatus",c.func(v_PwnageHidClient_readStatus_31,true,None,&[])),
(false,false,"readStatusLocked",c.func(v_PwnageHidClient_readStatusLocked_33,true,None,&[])),
(false,false,"setDpi",c.func(v_PwnageHidClient_setDpi_65,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_PwnageHidClient_setDpiStageValue_73,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_PwnageHidClient_setActiveDpiStage_87,true,None,&[])),
(false,false,"setPollingRate",c.func(v_PwnageHidClient_setPollingRate_93,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_PwnageHidClient_setLiftOffDistance_97,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_PwnageHidClient_setSleepTimeout_101,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_PwnageHidClient_setDebounceTime_105,true,None,&[])),
(false,false,"setMotionSync",c.func(v_PwnageHidClient_setMotionSync_109,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_PwnageHidClient_setAngleSnapping_111,true,None,&[])),
(false,false,"setRippleControl",c.func(v_PwnageHidClient_setRippleControl_113,true,None,&[])),
(false,false,"optional",c.func(v_PwnageHidClient_optional_115,true,None,&[])),
(false,false,"readFirmware",c.func(v_PwnageHidClient_readFirmware_118,true,None,&[])),
(false,false,"readPollingRate",c.func(v_PwnageHidClient_readPollingRate_120,true,None,&[])),
(false,false,"readLiftOffDistance",c.func(v_PwnageHidClient_readLiftOffDistance_121,true,None,&[])),
(false,false,"readSleep",c.func(v_PwnageHidClient_readSleep_122,true,None,&[])),
(false,false,"readDebounce",c.func(v_PwnageHidClient_readDebounce_123,true,None,&[])),
(false,false,"readDpiStages",c.func(v_PwnageHidClient_readDpiStages_124,true,None,&[])),
(false,false,"readFlag",c.func(v_PwnageHidClient_readFlag_127,true,None,&[])),
(false,false,"writeFlag",c.func(v_PwnageHidClient_writeFlag_129,true,None,&[])),
(false,false,"transact",c.func(v_PwnageHidClient_transact_136,true,None,&[]))]);class});
Ok(U)
}
// PwnageHidClient_constructor @ 9
fn v_PwnageHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// callback @ 13
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_fn_4=caps[0];


{

if c.truth(c.get(this,S("closed"))?){return Err(c.new_(c.global("Error"),&[S("Device closed.")])?);}
return Ok(c.call(c.val(v_fn_4),U,&[])?);
}
Ok(U)
}
// callback @ 17
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_fn_4=caps[0];


{

if c.truth(c.get(this,S("closed"))?){return Err(c.new_(c.global("Error"),&[S("Device closed.")])?);}
return Ok(c.call(c.val(v_fn_4),U,&[])?);
}
Ok(U)
}
// callback @ 22
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 22
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// PwnageHidClient_serialize @ 12
fn v_PwnageHidClient_serialize_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_fn_4=c.slot(U);
c.assign(v_fn_4,arg(args,0));
{
let v_next_5=Cell::new(U);
store(&v_next_5,c.method(c.get(this,S("opQueue"))?,S("then"),&[c.func(v_callback_6,false,Some(this),&[v_fn_4]),c.func(v_callback_7,false,Some(this),&[v_fn_4])])?);
let _={let obj=this;let key=S("opQueue");c.set(obj,key,c.method(v_next_5.get(),S("then"),&[c.func(v_callback_8,false,Some(this),&[]),c.func(v_callback_9,false,Some(this),&[])])?)?};
return Ok(v_next_5.get());
}
Ok(U)
}
// callback @ 31
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bits_17=Cell::new(U);
let v_item_18=Cell::new(U);
store(&v_bits_17,arg(args,0));
store(&v_item_18,arg(args,1));
Ok(c.add(v_bits_17.get(),D(c.num(c.get(v_item_18.get(),S("reportSize"))?)*c.num(c.get(v_item_18.get(),S("reportCount"))?))))
}
// callback @ 30
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_15=Cell::new(U);
store(&v_report_15,arg(args,0));
Ok({let left=B(c.eq(c.get(v_report_15.get(),S("reportId"))?,c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_REPORT_ID")?));if c.truth(left){B(c.eq(c.method(c.get(v_report_15.get(),S("items"))?,S("reduce"),&[c.func(v_callback_16,false,Some(this),&[]),D(0.0)])?,D(c.num(c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PACKET_LENGTH")?)*c.num(D(8.0)))))}else{left}})
}
// callback @ 30
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_13=Cell::new(U);
store(&v_collection_13,arg(args,0));
Ok(c.method(c.get(v_collection_13.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_14,false,Some(this),&[])])?)
}
// PwnageHidClient_isSupported @ 25
fn v_PwnageHidClient_isSupported_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_11=Cell::new(U);
store(&v_device_11,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_11.get(),S("vendorId"))?,c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(!c.truth(c.method(c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PRODUCTS")?,S("has"),&[c.get(v_device_11.get(),S("productId"))?])?))){return Ok(B(false));}
return Ok(c.method(c.get(v_device_11.get(),S("collections"))?,S("some"),&[c.func(v_callback_12,false,Some(this),&[])])?);
}
Ok(U)
}
// PwnageHidClient_product @ 34
fn v_PwnageHidClient_product_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_product_20=Cell::new(U);
store(&v_product_20,c.method(c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
if c.truth(B(!c.truth(v_product_20.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unrecognized Pwnage product id 0x"),c.method(c.get(c.get(this,S("device"))?,S("productId"))?,S("toString"),&[D(16.0)])?,S(".")])])?);
}}
return Ok(v_product_20.get());
}
Ok(U)
}
// PwnageHidClient_isWirelessPath @ 41
fn v_PwnageHidClient_isWirelessPath_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.get(this,S("product"))?,S("wireless"))?);
}
Ok(U)
}
// PwnageHidClient_pollIntervalMs @ 44
fn v_PwnageHidClient_pollIntervalMs_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.method(this,S("isWirelessPath"),&[])?){D(10000.0)}else{D(30000.0)}});
}
Ok(U)
}
// PwnageHidClient_getDpiOptions @ 47
fn v_PwnageHidClient_getDpiOptions_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_values_24=Cell::new(U);
store(&v_values_24,c.list(&[]));
{let v_dpi_26=Cell::new(U);store(&v_dpi_26,c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_DPI_MIN")?);'v_loop_25: while c.truth(B(c.cmp(v_dpi_26.get(),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_25_next: {let _=c.method(v_values_24.get(),S("push"),&[v_dpi_26.get()])?;}let _={let old=v_dpi_26.get();let new=c.add(old,c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_DPI_STEP")?);store(&v_dpi_26,new);new};}}
return Ok(v_values_24.get());
}
Ok(U)
}
// PwnageHidClient_getSleepOptions @ 53
fn v_PwnageHidClient_getSleepOptions_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_28=Vec::new();v_v_28.extend(c.items(c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_SLEEP_OPTIONS")?)?);v_v_28}));
}
Ok(U)
}
// PwnageHidClient_open @ 56
fn v_PwnageHidClient_open_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("closed");c.set(obj,key,B(false))?};
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// PwnageHidClient_close @ 61
fn v_PwnageHidClient_close_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("closed");c.set(obj,key,B(true))?};
let _=c.wait(c.get(this,S("opQueue"))?)?;
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 68
fn v_callback_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readStatusLocked"),&[])?)
}
// PwnageHidClient_readStatus @ 67
fn v_PwnageHidClient_readStatus_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("serialize"),&[c.func(v_callback_32,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 72
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readFirmware"),&[])?)
}
// callback @ 77
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readLiftOffDistance"),&[])?)
}
// callback @ 78
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readSleep"),&[])?)
}
// callback @ 79
fn v_callback_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readDebounce"),&[])?)
}
// callback @ 80
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readFlag"),&[c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("getMotionSync"))?])?)
}
// callback @ 81
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readFlag"),&[c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("getAngleSnap"))?])?)
}
// callback @ 82
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readFlag"),&[c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("getRippleControl"))?])?)
}
// callback @ 103
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_63=Cell::new(U);
let v_v_64=arg(args,0);store(&v_x_63,c.get(v_v_64,D(0.0))?);
Ok(v_x_63.get())
}
// PwnageHidClient_readStatusLocked @ 70
fn v_PwnageHidClient_readStatusLocked_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_model_34=Cell::new(U);
let v_wireless_35=Cell::new(U);
let v_firmware_36=Cell::new(U);
let v_batteryReply_37=Cell::new(U);
let v_charging_38=Cell::new(U);
let v_percent_39=Cell::new(U);
let v_pollingRateHz_40=Cell::new(U);
let v_stages_41=Cell::new(U);
let v_active_42=Cell::new(U);
let v_liftOffDistance_43=Cell::new(U);
let v_sleepTimeout_44=Cell::new(U);
let v_debounceMs_45=Cell::new(U);
let v_motionSync_46=Cell::new(U);
let v_angleSnapping_47=Cell::new(U);
let v_rippleControl_48=Cell::new(U);
let v_v_49=c.get(this,S("product"))?;store(&v_model_34,c.get(v_v_49,S("model"))?);store(&v_wireless_35,c.get(v_v_49,S("wireless"))?);
store(&v_firmware_36,c.wait(c.method(this,S("optional"),&[c.func(v_callback_50,false,Some(this),&[])])?)?);
store(&v_batteryReply_37,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageGetBatteryRequest")?,U,&[])?])?)?);
let v_v_51=c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageDecodeBattery")?,U,&[v_batteryReply_37.get()])?;store(&v_charging_38,c.get(v_v_51,S("charging"))?);store(&v_percent_39,c.get(v_v_51,S("percent"))?);
store(&v_pollingRateHz_40,c.wait(c.method(this,S("readPollingRate"),&[])?)?);
let v_v_52=c.wait(c.method(this,S("readDpiStages"),&[])?)?;store(&v_stages_41,c.get(v_v_52,S("stages"))?);store(&v_active_42,c.get(v_v_52,S("active"))?);
store(&v_liftOffDistance_43,c.wait(c.method(this,S("optional"),&[c.func(v_callback_53,false,Some(this),&[])])?)?);
store(&v_sleepTimeout_44,c.wait(c.method(this,S("optional"),&[c.func(v_callback_54,false,Some(this),&[])])?)?);
store(&v_debounceMs_45,c.wait(c.method(this,S("optional"),&[c.func(v_callback_55,false,Some(this),&[])])?)?);
store(&v_motionSync_46,c.wait(c.method(this,S("optional"),&[c.func(v_callback_56,false,Some(this),&[])])?)?);
store(&v_angleSnapping_47,c.wait(c.method(this,S("optional"),&[c.func(v_callback_57,false,Some(this),&[])])?)?);
store(&v_rippleControl_48,c.wait(c.method(this,S("optional"),&[c.func(v_callback_58,false,Some(this),&[])])?)?);
return Ok(c.obj(&[(S("brand"),S("Pwnage")),
(S("name"),c.concat(&[S("Pwnage "),v_model_34.get(),S("")])),
(S("batteryPercent"),v_percent_39.get()),
(S("batteryState"),{if c.truth(v_charging_38.get()){{if c.truth({let left=B(!c.eq(v_percent_39.get(),Null));if c.truth(left){B(c.cmp(v_percent_39.get(),D(100.0))>=0.0)}else{left}}){S("Full")}else{S("Charging")}}}else{S("Discharging")}}),
(S("dpi"),{let left='v_opt_59: {c.get({let optional=c.get(v_stages_41.get(),D(c.num(v_active_42.get())-c.num(D(1.0))))?;if optional.nil(){break 'v_opt_59 U;}optional},D(0.0))?};if left.nil(){D(800.0)}else{left}}),
(S("pollingRateHz"),v_pollingRateHz_40.get()),
(S("supportedPollingRates"),c.list(&{let mut v_v_60=Vec::new();v_v_60.extend(c.items(c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_POLLING_RATES")?)?);v_v_60})),
(S("activeProfile"),Null),
(S("connectionType"),{if c.truth(v_wireless_35.get()){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(v_wireless_35.get()){S("2.4 GHz receiver · XVI protocol")}else{S("USB · XVI protocol")}}),
(S("motionSync"),v_motionSync_46.get()),
(S("debounceMs"),v_debounceMs_45.get()),
(S("sleepTimeout"),v_sleepTimeout_44.get()),
(S("angleSnapping"),v_angleSnapping_47.get()),
(S("rippleControl"),v_rippleControl_48.get()),
(S("performanceMode"),Null),
(S("liftOffDistance"),v_liftOffDistance_43.get()),
(S("supportedLiftOffDistances"),c.list(&{let mut v_v_61=Vec::new();v_v_61.extend(c.items(c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_LOD_LEVELS")?)?);v_v_61})),
(S("firmware"),{if c.truth(v_firmware_36.get()){c.list(&[c.concat(&[S("Mouse "),v_firmware_36.get(),S("")])])}else{c.list(&[])}}),
(S("dpiStages"),c.method(v_stages_41.get(),S("map"),&[c.func(v_callback_62,false,Some(this),&[])])?),
(S("activeDpiStage"),D(c.num(v_active_42.get())-c.num(D(1.0)))),
(S("ui"),c.obj(&[(S("family"),S("pwnage-xvi")),
(S("showAdvancedSection"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideRippleControl"),B(false)),
(S("forceShowBattery"),B(false)),
(S("defaultDisplayName"),c.concat(&[S("Pwnage "),v_model_34.get(),S("")])),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_MAX_STAGES")?),
(S("countEditable"),B(false)),
(S("minDpi"),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_DPI_MIN")?),
(S("maxDpi"),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_DPI_MAX")?),
(S("stepDpi"),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_DPI_STEP")?)]))]))]));
}
Ok(U)
}
// callback @ 126
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_66=caps[0];


{
let v_stages_68=Cell::new(U);
let v_active_69=Cell::new(U);
let v_confirmed_70=Cell::new(U);
let v_v_71=c.wait(c.method(this,S("readDpiStages"),&[])?)?;store(&v_stages_68,c.get(v_v_71,S("stages"))?);store(&v_active_69,c.get(v_v_71,S("active"))?);
if c.truth(B(c.eq(c.get(v_stages_68.get(),S("length"))?,D(0.0)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" reported no DPI stages.")])])?);}
let _={let obj=v_stages_68.get();let key=D(c.num(v_active_69.get())-c.num(D(1.0)));c.set(obj,key,c.list(&[c.val(v_dpi_66),c.val(v_dpi_66)]))?};
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageSetDpiStagesRequest")?,U,&[v_stages_68.get()])?])?)?;
store(&v_confirmed_70,'v_opt_72: {c.get({let optional=c.get(c.get(c.wait(c.method(this,S("readDpiStages"),&[])?)?,S("stages"))?,D(c.num(v_active_69.get())-c.num(D(1.0))))?;if optional.nil(){break 'v_opt_72 U;}optional},D(0.0))?});
if c.truth(B(!c.eq(v_confirmed_70.get(),c.val(v_dpi_66)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),{let left=v_confirmed_70.get();if left.nil(){S("an unknown")}else{left}},S(" DPI instead of "),c.val(v_dpi_66),S(" DPI.")])])?);
}}
return Ok(v_confirmed_70.get());
}
Ok(U)
}
// PwnageHidClient_setDpi @ 122
fn v_PwnageHidClient_setDpi_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_66=c.slot(U);
c.assign(v_dpi_66,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.method(this,S("getDpiOptions"),&[])?,S("includes"),&[c.val(v_dpi_66)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" takes "),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_DPI_MIN")?,S("-"),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_DPI_MAX")?,S(" DPI in steps of "),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_DPI_STEP")?,S(".")])])?);
}}
return Ok(c.method(this,S("serialize"),&[c.func(v_callback_67,true,Some(this),&[v_dpi_66])])?);
}
Ok(U)
}
// callback @ 148
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_74=caps[0];
let v_dpi_75=caps[1];
let v_x_82=Cell::new(U);
let v_y_83=Cell::new(U);
let v_idx_84=Cell::new(U);
let v_v_85=arg(args,0);store(&v_x_82,c.get(v_v_85,D(0.0))?);store(&v_y_83,c.get(v_v_85,D(1.0))?);
store(&v_idx_84,arg(args,1));
Ok({if c.truth(B(c.eq(v_idx_84.get(),c.val(v_stage_74)))){c.list(&[c.val(v_dpi_75),{if c.truth(B(c.eq(v_y_83.get(),v_x_82.get()))){c.val(v_dpi_75)}else{v_y_83.get()}}])}else{c.list(&[v_x_82.get(),v_y_83.get()])}})
}
// callback @ 143
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_74=caps[0];
let v_dpi_75=caps[1];


{
let v_stages_77=Cell::new(U);
let v_nextStages_78=Cell::new(U);
let v_confirmed_79=Cell::new(U);
let v_v_80=c.wait(c.method(this,S("readDpiStages"),&[])?)?;store(&v_stages_77,c.get(v_v_80,S("stages"))?);
if c.truth({let left=B(c.cmp(c.val(v_stage_74),D(0.0))<0.0);if !c.truth(left){B(c.cmp(c.val(v_stage_74),c.get(v_stages_77.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not have a DPI stage "),c.add(c.val(v_stage_74),D(1.0)),S(".")])])?);
}}
store(&v_nextStages_78,c.method(v_stages_77.get(),S("map"),&[c.func(v_callback_81,false,Some(this),&[v_stage_74,v_dpi_75])])?);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageSetDpiStagesRequest")?,U,&[v_nextStages_78.get()])?])?)?;
store(&v_confirmed_79,'v_opt_86: {c.get({let optional=c.get(c.get(c.wait(c.method(this,S("readDpiStages"),&[])?)?,S("stages"))?,c.val(v_stage_74))?;if optional.nil(){break 'v_opt_86 U;}optional},D(0.0))?});
if c.truth(B(!c.eq(v_confirmed_79.get(),c.val(v_dpi_75)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),{let left=v_confirmed_79.get();if left.nil(){S("an unknown")}else{left}},S(" DPI on stage "),c.add(c.val(v_stage_74),D(1.0)),S(" instead of "),c.val(v_dpi_75),S(" DPI.")])])?);
}}
return Ok(v_confirmed_79.get());
}
Ok(U)
}
// PwnageHidClient_setDpiStageValue @ 139
fn v_PwnageHidClient_setDpiStageValue_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_74=c.slot(U);
let v_dpi_75=c.slot(U);
c.assign(v_stage_74,arg(args,0));
c.assign(v_dpi_75,arg(args,1));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_dpi_75)])?));if !c.truth(left){B(c.cmp(c.val(v_dpi_75),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_dpi_75),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(c.val(v_dpi_75))%c.num(c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" takes "),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_DPI_MIN")?,S("-"),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_DPI_MAX")?,S(" DPI in steps of "),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_DPI_STEP")?,S(".")])])?);
}}
return Ok(c.method(this,S("serialize"),&[c.func(v_callback_76,true,Some(this),&[v_stage_74,v_dpi_75])])?);
}
Ok(U)
}
// callback @ 158
fn v_callback_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_88=caps[0];


{
let v_stages_90=Cell::new(U);
let v_confirmed_91=Cell::new(U);
let v_v_92=c.wait(c.method(this,S("readDpiStages"),&[])?)?;store(&v_stages_90,c.get(v_v_92,S("stages"))?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_88)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_88),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_88),c.get(v_stages_90.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not have a DPI stage "),c.add(c.val(v_stage_88),D(1.0)),S(".")])])?);
}}
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageSetActiveDpiRequest")?,U,&[c.val(v_stage_88)])?])?)?;
store(&v_confirmed_91,D(c.num({let left=c.get(c.wait(c.method(this,S("transact"),&[c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageGetActiveDpiRequest")?,U,&[])?])?)?,D(7.0))?;if left.nil(){D(1.0)}else{left}})-c.num(D(1.0))));
if c.truth(B(!c.eq(v_confirmed_91.get(),c.val(v_stage_88)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept DPI stage "),c.add(v_confirmed_91.get(),D(1.0)),S(" active instead of stage "),c.add(c.val(v_stage_88),D(1.0)),S(".")])])?);
}}
return Ok(v_confirmed_91.get());
}
Ok(U)
}
// PwnageHidClient_setActiveDpiStage @ 157
fn v_PwnageHidClient_setActiveDpiStage_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_88=c.slot(U);
c.assign(v_stage_88,arg(args,0));
{

return Ok(c.method(this,S("serialize"),&[c.func(v_callback_89,true,Some(this),&[v_stage_88])])?);
}
Ok(U)
}
// callback @ 175
fn v_callback_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rate_94=caps[0];


{
let v_confirmed_96=Cell::new(U);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageSetPollingRequest")?,U,&[c.val(v_rate_94)])?])?)?;
store(&v_confirmed_96,c.wait(c.method(this,S("readPollingRate"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_96.get(),c.val(v_rate_94)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),v_confirmed_96.get(),S(" Hz instead of "),c.val(v_rate_94),S(" Hz.")])])?);
}}
return Ok(v_confirmed_96.get());
}
Ok(U)
}
// PwnageHidClient_setPollingRate @ 171
fn v_PwnageHidClient_setPollingRate_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_94=c.slot(U);
c.assign(v_rate_94,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_POLLING_RATES")?,S("includes"),&[c.val(v_rate_94)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" does not support "),c.val(v_rate_94),S(" Hz.")])])?);
}}
return Ok(c.method(this,S("serialize"),&[c.func(v_callback_95,true,Some(this),&[v_rate_94])])?);
}
Ok(U)
}
// callback @ 188
fn v_callback_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_98=caps[0];


{
let v_confirmed_100=Cell::new(U);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageSetLodRequest")?,U,&[c.val(v_value_98)])?])?)?;
store(&v_confirmed_100,c.wait(c.method(this,S("readLiftOffDistance"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_100.get(),c.val(v_value_98)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),{let left=v_confirmed_100.get();if left.nil(){S("an unknown")}else{left}},S(" LOD instead of "),c.val(v_value_98),S(".")])])?);
}}
return Ok(v_confirmed_100.get());
}
Ok(U)
}
// PwnageHidClient_setLiftOffDistance @ 184
fn v_PwnageHidClient_setLiftOffDistance_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_98=c.slot(U);
c.assign(v_value_98,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_LOD_LEVELS")?,S("includes"),&[c.val(v_value_98)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" offers only Low, Medium, and High lift-off distances.")])])?);
}}
return Ok(c.method(this,S("serialize"),&[c.func(v_callback_99,true,Some(this),&[v_value_98])])?);
}
Ok(U)
}
// callback @ 201
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_seconds_102=caps[0];


{
let v_confirmed_104=Cell::new(U);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageSetSleepRequest")?,U,&[c.val(v_seconds_102)])?])?)?;
store(&v_confirmed_104,c.wait(c.method(this,S("readSleep"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_104.get(),c.val(v_seconds_102)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),{let left=v_confirmed_104.get();if left.nil(){S("no")}else{left}},S(" sleep timeout instead of "),c.val(v_seconds_102),S(" s.")])])?);
}}
return Ok(v_confirmed_104.get());
}
Ok(U)
}
// PwnageHidClient_setSleepTimeout @ 197
fn v_PwnageHidClient_setSleepTimeout_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_102=c.slot(U);
c.assign(v_seconds_102,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_seconds_102)])?));if !c.truth(left){B(c.cmp(c.val(v_seconds_102),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_SLEEP_MIN_S")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_seconds_102),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_SLEEP_MAX_S")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" sleeps after "),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_SLEEP_MIN_S")?,S("-"),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_SLEEP_MAX_S")?,S(" seconds.")])])?);
}}
return Ok(c.method(this,S("serialize"),&[c.func(v_callback_103,true,Some(this),&[v_seconds_102])])?);
}
Ok(U)
}
// callback @ 214
fn v_callback_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_106=caps[0];


{
let v_confirmed_108=Cell::new(U);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageSetDebounceRequest")?,U,&[c.val(v_milliseconds_106)])?])?)?;
store(&v_confirmed_108,c.wait(c.method(this,S("readDebounce"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_108.get(),c.val(v_milliseconds_106)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),v_confirmed_108.get(),S(" ms debounce instead of "),c.val(v_milliseconds_106),S(" ms.")])])?);
}}
return Ok(v_confirmed_108.get());
}
Ok(U)
}
// PwnageHidClient_setDebounceTime @ 210
fn v_PwnageHidClient_setDebounceTime_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_106=c.slot(U);
c.assign(v_milliseconds_106,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_milliseconds_106)])?));if !c.truth(left){B(c.cmp(c.val(v_milliseconds_106),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_milliseconds_106),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" takes 0-"),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_DEBOUNCE_MAX_MS")?,S(" ms of debounce.")])])?);
}}
return Ok(c.method(this,S("serialize"),&[c.func(v_callback_107,true,Some(this),&[v_milliseconds_106])])?);
}
Ok(U)
}
// PwnageHidClient_setMotionSync @ 223
fn v_PwnageHidClient_setMotionSync_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_110=Cell::new(U);
store(&v_enabled_110,arg(args,0));
{

return Ok(c.method(this,S("writeFlag"),&[c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("setMotionSync"))?,c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("getMotionSync"))?,v_enabled_110.get(),S("Motion Sync")])?);
}
Ok(U)
}
// PwnageHidClient_setAngleSnapping @ 226
fn v_PwnageHidClient_setAngleSnapping_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_112=Cell::new(U);
store(&v_enabled_112,arg(args,0));
{

return Ok(c.method(this,S("writeFlag"),&[c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("setAngleSnap"))?,c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("getAngleSnap"))?,v_enabled_112.get(),S("angle snapping")])?);
}
Ok(U)
}
// PwnageHidClient_setRippleControl @ 229
fn v_PwnageHidClient_setRippleControl_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_114=Cell::new(U);
store(&v_enabled_114,arg(args,0));
{

return Ok(c.method(this,S("writeFlag"),&[c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("setRippleControl"))?,c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("getRippleControl"))?,v_enabled_114.get(),S("ripple control")])?);
}
Ok(U)
}
// PwnageHidClient_optional @ 232
fn v_PwnageHidClient_optional_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_read_116=Cell::new(U);
store(&v_read_116,arg(args,0));
{

if c.truth(c.get(this,S("closed"))?){return Err(c.new_(c.global("Error"),&[S("Device closed.")])?);}
{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.call(v_read_116.get(),U,&[])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_117=Cell::new(U);store(&v_error_117,caught);{

if c.truth(c.get(this,S("closed"))?){return Err(v_error_117.get());}
return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// PwnageHidClient_readFirmware @ 244
fn v_PwnageHidClient_readFirmware_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_119=Cell::new(U);
store(&v_reply_119,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageGetFirmwareRequest")?,U,&[])?])?)?);
if c.truth(B(!c.eq(c.get(v_reply_119.get(),D(5.0))?,c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("getFirmware"))?))){return Ok(Null);}
return Ok(c.concat(&[S(""),c.get(v_reply_119.get(),D(6.0))?,S("."),c.get(v_reply_119.get(),D(7.0))?,S("."),c.get(v_reply_119.get(),D(8.0))?,S("."),c.get(v_reply_119.get(),D(9.0))?,S("")]));
}
Ok(U)
}
// PwnageHidClient_readPollingRate @ 250
fn v_PwnageHidClient_readPollingRate_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageDecodePollingRate")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageGetPollingRequest")?,U,&[])?])?)?])?);
}
Ok(U)
}
// PwnageHidClient_readLiftOffDistance @ 253
fn v_PwnageHidClient_readLiftOffDistance_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageDecodeLod")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageGetLodRequest")?,U,&[])?])?)?])?);
}
Ok(U)
}
// PwnageHidClient_readSleep @ 256
fn v_PwnageHidClient_readSleep_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageDecodeSleep")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageGetSleepRequest")?,U,&[])?])?)?])?);
}
Ok(U)
}
// PwnageHidClient_readDebounce @ 259
fn v_PwnageHidClient_readDebounce_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.get(c.wait(c.method(this,S("transact"),&[c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageGetDebounceRequest")?,U,&[])?])?)?,D(7.0))?;if left.nil(){D(0.0)}else{left}});
}
Ok(U)
}
// PwnageHidClient_readDpiStages @ 262
fn v_PwnageHidClient_readDpiStages_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_stages_125=Cell::new(U);
let v_active_126=Cell::new(U);
store(&v_stages_125,c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageDecodeDpiStages")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageGetDpiStagesRequest")?,U,&[])?])?)?])?);
store(&v_active_126,{let left=c.get(c.wait(c.method(this,S("transact"),&[c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageGetActiveDpiRequest")?,U,&[])?])?)?,D(7.0))?;if left.nil(){D(1.0)}else{left}});
return Ok(c.obj(&[(S("stages"),v_stages_125.get()),
(S("active"),c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[v_active_126.get(),D(1.0)])?,c.method(c.global("Math"),S("max"),&[c.get(v_stages_125.get(),S("length"))?,D(1.0)])?])?)]));
}
Ok(U)
}
// PwnageHidClient_readFlag @ 267
fn v_PwnageHidClient_readFlag_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_128=Cell::new(U);
store(&v_command_128,arg(args,0));
{

return Ok(B(c.eq(c.get(c.wait(c.method(this,S("transact"),&[c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageGetFlagRequest")?,U,&[v_command_128.get()])?])?)?,D(7.0))?,D(1.0))));
}
Ok(U)
}
// callback @ 271
fn v_callback_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_setCommand_130=caps[0];
let v_enabled_132=caps[1];
let v_getCommand_131=caps[2];
let v_label_133=caps[3];


{
let v_confirmed_135=Cell::new(U);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageSetFlagRequest")?,U,&[c.val(v_setCommand_130),c.val(v_enabled_132)])?])?)?;
store(&v_confirmed_135,c.wait(c.method(this,S("readFlag"),&[c.val(v_getCommand_131)])?)?);
if c.truth(B(!c.eq(v_confirmed_135.get(),c.val(v_enabled_132)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),c.val(v_label_133),S(" "),{if c.truth(v_confirmed_135.get()){S("on")}else{S("off")}},S(".")])])?);
}}
return Ok(v_confirmed_135.get());
}
Ok(U)
}
// PwnageHidClient_writeFlag @ 270
fn v_PwnageHidClient_writeFlag_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_setCommand_130=c.slot(U);
let v_getCommand_131=c.slot(U);
let v_enabled_132=c.slot(U);
let v_label_133=c.slot(U);
c.assign(v_setCommand_130,arg(args,0));
c.assign(v_getCommand_131,arg(args,1));
c.assign(v_enabled_132,arg(args,2));
c.assign(v_label_133,arg(args,3));
{

return Ok(c.method(this,S("serialize"),&[c.func(v_callback_134,true,Some(this),&[v_setCommand_130,v_enabled_132,v_getCommand_131,v_label_133])])?);
}
Ok(U)
}
// callback @ 291
fn v_callback_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_145=Cell::new(U);
store(&v_resolve_145,arg(args,0));
Ok(c.method(c.global("globalThis"),S("setTimeout"),&[v_resolve_145.get(),c.load("m_drivers_pwnage_hid",super::m_drivers_pwnage_hid::init,"POLL_DELAY_MS")?])?)
}
// PwnageHidClient_transact @ 280
fn v_PwnageHidClient_transact_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_137=Cell::new(U);
store(&v_request_137,arg(args,0));
{

if c.truth(c.get(this,S("closed"))?){return Err(c.new_(c.global("Error"),&[S("Device closed.")])?);}
let _=c.wait(c.method(this,S("open"),&[])?)?;
{let v_send_139=Cell::new(U);store(&v_send_139,D(0.0));'v_loop_138: while c.truth(B(c.cmp(v_send_139.get(),c.load("m_drivers_pwnage_hid",super::m_drivers_pwnage_hid::init,"SENDS")?)<0.0)){c.step()?;'v_loop_138_next: {{

if c.truth(c.get(this,S("closed"))?){return Err(c.new_(c.global("Error"),&[S("Device closed.")])?);}
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_REPORT_ID")?,v_request_137.get()])?)?;
{let v_poll_141=Cell::new(U);store(&v_poll_141,D(0.0));'v_loop_140: while c.truth(B(c.cmp(v_poll_141.get(),c.load("m_drivers_pwnage_hid",super::m_drivers_pwnage_hid::init,"POLLS_PER_SEND")?)<0.0)){c.step()?;'v_loop_140_next: {{
let v_view_142=Cell::new(U);
let v_reply_143=Cell::new(U);
if c.truth(c.get(this,S("closed"))?){return Err(c.new_(c.global("Error"),&[S("Device closed.")])?);}
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_144,false,Some(this),&[])])?)?;
if c.truth(c.get(this,S("closed"))?){return Err(c.new_(c.global("Error"),&[S("Device closed.")])?);}
store(&v_view_142,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_REPORT_ID")?])?)?);
store(&v_reply_143,c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageNormalizeReply")?,U,&[c.new_(c.global("Uint8Array"),&[c.get(v_view_142.get(),S("buffer"))?,c.get(v_view_142.get(),S("byteOffset"))?,c.get(v_view_142.get(),S("byteLength"))?])?])?);
if c.truth({let left=B(!c.eq(c.get(v_reply_143.get(),D(4.0))?,c.get(v_request_137.get(),D(4.0))?));if !c.truth(left){B(!c.eq(c.get(v_reply_143.get(),D(5.0))?,c.get(v_request_137.get(),D(5.0))?))}else{left}}){break 'v_loop_140_next;}
if c.truth(B(c.eq(c.get(v_reply_143.get(),D(0.0))?,c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_STATUS_OK")?))){return Ok(v_reply_143.get());}
if c.truth(B(c.eq(c.get(v_reply_143.get(),D(0.0))?,c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_STATUS_ASLEEP")?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" is asleep or out of range. Move it, then retry.")])])?);
}}
if c.truth(B(c.cmp({let left=c.get(v_reply_143.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_STATUS_OK")?)>0.0)){break 'v_loop_140;}
}}let _={let old=v_poll_141.get();let new=c.add(old,D(1.0));store(&v_poll_141,new);new};}}
}}let _={let old=v_send_139.get();let new=c.add(old,D(1.0));store(&v_send_139,new);new};}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" did not answer command 0x"),c.method(c.get(v_request_137.get(),D(5.0))?,S("toString"),&[D(16.0)])?,S(".")])])?);
}
Ok(U)
}
// PwnageHidClient_fields @ 0
fn v_PwnageHidClient_fields_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("opQueue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("closed");c.set(obj,key,B(false))?};
}
Ok(U)
}
