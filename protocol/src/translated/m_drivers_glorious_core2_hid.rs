// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/glorious/core2-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_glorious_core2_hid","factoryState",c.func(v_factoryState_1,false,None,&[]));
c.define("m_drivers_glorious_core2_hid","newStageDpi",c.func(v_newStageDpi_4,false,None,&[]));
c.define("m_drivers_glorious_core2_hid","REPLY_DELAY_MS",D(60.0));
c.define("m_drivers_glorious_core2_hid","FRAME_GAP_MS",D(30.0));
c.define("m_drivers_glorious_core2_hid","ACTIVE_STAGE_GAP_MS",D(120.0));
c.define("m_drivers_glorious_core2_hid","PROFILE_SWITCH_GAP_MS",D(50.0));
c.define("m_drivers_glorious_core2_hid","FACTORY_STAGE_DPIS",c.list(&[D(400.0),D(800.0),D(1600.0),D(3200.0)]));
c.define("m_drivers_glorious_core2_hid","STAGE_COLORS",c.list(&[S("#ffa40d"),S("#26b4ff"),S("#ff2626"),S("#18b30a"),S("#5500ff"),S("#00ffff")]));
c.define("m_drivers_glorious_core2_hid","FACTORY_STAGE_COLORS",c.method(c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"STAGE_COLORS")?,S("slice"),&[D(0.0),c.get(c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"FACTORY_STAGE_DPIS")?,S("length"))?])?);
c.define("m_drivers_glorious_core2_hid","FACTORY_ACTIVE_STAGE",D(2.0));
c.define("m_drivers_glorious_core2_hid","FACTORY_POLLING_HZ",D(1000.0));
c.define("m_drivers_glorious_core2_hid","delay",c.func(v_callback_6,false,Some(this),&[]));
c.define("m_drivers_glorious_core2_hid","GloriousCore2HidClient",{let class=c.class("GloriousCore2HidClient",U,c.func(v_GloriousCore2HidClient_fields_153,false,None,&[]),c.func(v_GloriousCore2HidClient_constructor_11,false,None,&[]),&[(false,true,"pollIntervalMs",c.func(v_GloriousCore2HidClient_pollIntervalMs_10,false,None,&[])),
(true,false,"isSupported",c.func(v_GloriousCore2HidClient_isSupported_13,false,None,&[])),
(true,false,"hasConfigReport",c.func(v_GloriousCore2HidClient_hasConfigReport_15,false,None,&[])),
(false,false,"open",c.func(v_GloriousCore2HidClient_open_21,true,None,&[])),
(false,false,"close",c.func(v_GloriousCore2HidClient_close_22,true,None,&[])),
(false,false,"isWireless",c.func(v_GloriousCore2HidClient_isWireless_23,false,None,&[])),
(false,false,"displayName",c.func(v_GloriousCore2HidClient_displayName_25,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_GloriousCore2HidClient_getDpiOptions_27,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_GloriousCore2HidClient_getDebounceOptions_31,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_GloriousCore2HidClient_getSupportedPollingRates_35,false,None,&[])),
(false,false,"readStatus",c.func(v_GloriousCore2HidClient_readStatus_41,true,None,&[])),
(false,false,"setDpi",c.func(v_GloriousCore2HidClient_setDpi_52,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_GloriousCore2HidClient_setDpiStageValue_54,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_GloriousCore2HidClient_setDpiStageCount_64,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_GloriousCore2HidClient_setActiveDpiStage_76,true,None,&[])),
(false,false,"setDpiStageColor",c.func(v_GloriousCore2HidClient_setDpiStageColor_81,true,None,&[])),
(false,false,"setPollingRate",c.func(v_GloriousCore2HidClient_setPollingRate_91,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_GloriousCore2HidClient_setDebounceTime_96,true,None,&[])),
(false,false,"setMotionSync",c.func(v_GloriousCore2HidClient_setMotionSync_100,true,None,&[])),
(false,false,"setProfile",c.func(v_GloriousCore2HidClient_setProfile_104,true,None,&[])),
(false,false,"assertStage",c.func(v_GloriousCore2HidClient_assertStage_107,false,None,&[])),
(false,false,"writeStages",c.func(v_GloriousCore2HidClient_writeStages_110,true,None,&[])),
(false,false,"write",c.func(v_GloriousCore2HidClient_write_116,false,None,&[])),
(false,false,"run",c.func(v_GloriousCore2HidClient_run_123,false,None,&[])),
(false,false,"send",c.func(v_GloriousCore2HidClient_send_127,true,None,&[])),
(false,false,"receive",c.func(v_GloriousCore2HidClient_receive_129,true,None,&[])),
(false,false,"readFirmware",c.func(v_GloriousCore2HidClient_readFirmware_131,true,None,&[])),
(false,false,"readBattery",c.func(v_GloriousCore2HidClient_readBattery_132,true,None,&[])),
(false,false,"getUiHints",c.func(v_GloriousCore2HidClient_getUiHints_133,false,None,&[])),
(false,false,"storageKey",c.func(v_GloriousCore2HidClient_storageKey_134,false,None,&[])),
(false,false,"loadProfile",c.func(v_GloriousCore2HidClient_loadProfile_137,false,None,&[])),
(false,false,"saveProfile",c.func(v_GloriousCore2HidClient_saveProfile_139,false,None,&[])),
(false,false,"loadState",c.func(v_GloriousCore2HidClient_loadState_141,false,None,&[])),
(false,false,"saveState",c.func(v_GloriousCore2HidClient_saveState_150,false,None,&[]))]);class});
Ok(U)
}
// factoryState @ 38
fn v_factoryState_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.obj(&[(S("stageDpis"),c.list(&{let mut v_v_2=Vec::new();v_v_2.extend(c.items(c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"FACTORY_STAGE_DPIS")?)?);v_v_2})),
(S("stageColors"),c.list(&{let mut v_v_3=Vec::new();v_v_3.extend(c.items(c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"FACTORY_STAGE_COLORS")?)?);v_v_3})),
(S("activeStage"),c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"FACTORY_ACTIVE_STAGE")?),
(S("pollingRateHz"),c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"FACTORY_POLLING_HZ")?),
(S("debounceMs"),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DEBOUNCE_DEFAULT_MS")?),
(S("motionSync"),B(true))]));
}
Ok(U)
}
// newStageDpi @ 56
fn v_newStageDpi_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_existing_5=Cell::new(U);
store(&v_existing_5,arg(args,0));
{

return Ok(c.method(c.global("Math"),S("min"),&[D(c.num(c.method(v_existing_5.get(),S("at"),&[D(-c.num(D(1.0)))])?)*c.num(D(2.0))),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DPI_MAX")?])?);
}
Ok(U)
}
// callback @ 48
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_7=caps[0];
let v_resolve_9=Cell::new(U);
store(&v_resolve_9,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_9.get(),c.val(v_milliseconds_7)])?)
}
// callback @ 48
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_7=c.slot(U);
c.assign(v_milliseconds_7,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_8,false,Some(this),&[v_milliseconds_7])])?)
}
// GloriousCore2HidClient_pollIntervalMs @ 60
fn v_GloriousCore2HidClient_pollIntervalMs_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// GloriousCore2HidClient_constructor @ 64
fn v_GloriousCore2HidClient_constructor_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_12=Cell::new(U);
store(&v_device_12,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_12.get())?};
}
Ok(U)
}
// GloriousCore2HidClient_isSupported @ 67
fn v_GloriousCore2HidClient_isSupported_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_14=Cell::new(U);
store(&v_device_14,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_14.get(),S("vendorId"))?,c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_PRODUCTS")?,S("has"),&[c.get(v_device_14.get(),S("productId"))?])?}else{left}};if c.truth(left){c.method(c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"GloriousCore2HidClient")?,S("hasConfigReport"),&[c.get(v_device_14.get(),S("collections"))?])?}else{left}});
}
Ok(U)
}
// callback @ 75
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_20=Cell::new(U);
store(&v_report_20,arg(args,0));
Ok(B(c.eq(c.get(v_report_20.get(),S("reportId"))?,c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_REPORT_ID")?)))
}
// callback @ 74
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_18=Cell::new(U);
store(&v_collection_18,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_18.get(),S("usagePage"))?,c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_USAGE_PAGE")?));if c.truth(left){c.method(c.get(v_collection_18.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_19,false,Some(this),&[])])?}else{left}};if !c.truth(left){c.method(c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"GloriousCore2HidClient")?,S("hasConfigReport"),&[c.get(v_collection_18.get(),S("children"))?])?}else{left}})
}
// GloriousCore2HidClient_hasConfigReport @ 73
fn v_GloriousCore2HidClient_hasConfigReport_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_16=Cell::new(U);
store(&v_collections_16,arg(args,0));
{

return Ok(c.method(v_collections_16.get(),S("some"),&[c.func(v_callback_17,false,Some(this),&[])])?);
}
Ok(U)
}
// GloriousCore2HidClient_open @ 78
fn v_GloriousCore2HidClient_open_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// GloriousCore2HidClient_close @ 82
fn v_GloriousCore2HidClient_close_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// GloriousCore2HidClient_isWireless @ 86
fn v_GloriousCore2HidClient_isWireless_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_24: {c.get({let optional=c.method(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if optional.nil(){break 'v_opt_24 U;}optional},S("wireless"))?};if left.nil(){B(false)}else{left}});
}
Ok(U)
}
// GloriousCore2HidClient_displayName @ 89
fn v_GloriousCore2HidClient_displayName_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left={let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){'v_opt_26: {c.get({let optional=c.method(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if optional.nil(){break 'v_opt_26 U;}optional},S("name"))?}}else{left}};if !c.truth(left){S("Glorious Model O2 Pro 4K/8K")}else{left}});
}
Ok(U)
}
// GloriousCore2HidClient_getDpiOptions @ 92
fn v_GloriousCore2HidClient_getDpiOptions_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_28=Cell::new(U);
store(&v_options_28,c.list(&[]));
{let v_dpi_30=Cell::new(U);store(&v_dpi_30,c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DPI_MIN")?);'v_loop_29: while c.truth(B(c.cmp(v_dpi_30.get(),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_29_next: {let _=c.method(v_options_28.get(),S("push"),&[v_dpi_30.get()])?;}let _={let old=v_dpi_30.get();let new=c.add(old,c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DPI_STEP")?);store(&v_dpi_30,new);new};}}
return Ok(v_options_28.get());
}
Ok(U)
}
// GloriousCore2HidClient_getDebounceOptions @ 98
fn v_GloriousCore2HidClient_getDebounceOptions_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_32=Cell::new(U);
store(&v_options_32,c.list(&[]));
{let v_ms_34=Cell::new(U);store(&v_ms_34,c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DEBOUNCE_MIN_MS")?);'v_loop_33: while c.truth(B(c.cmp(v_ms_34.get(),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DEBOUNCE_MAX_MS")?)<=0.0)){c.step()?;'v_loop_33_next: {let _=c.method(v_options_32.get(),S("push"),&[v_ms_34.get()])?;}let _={let old=v_ms_34.get();let new=c.add(old,c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DEBOUNCE_STEP_MS")?);store(&v_ms_34,new);new};}}
return Ok(v_options_32.get());
}
Ok(U)
}
// callback @ 108
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_37=Cell::new(U);
store(&v_hertz_37,arg(args,0));
Ok({let left=B(!c.truth(c.method(this,S("isWireless"),&[])?));if !c.truth(left){B(c.cmp(v_hertz_37.get(),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_WIRELESS_MAX_POLLING_HZ")?)<=0.0)}else{left}})
}
// callback @ 107
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_39=Cell::new(U);
let v_v_40=arg(args,0);store(&v_hertz_39,c.get(v_v_40,D(0.0))?);
Ok(v_hertz_39.get())
}
// GloriousCore2HidClient_getSupportedPollingRates @ 105
fn v_GloriousCore2HidClient_getSupportedPollingRates_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.method(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_POLLING_CODES")?,S("map"),&[c.func(v_callback_38,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_36,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 113
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 114
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 112
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.obj(&[(S("firmware"),c.wait(c.method(c.method(this,S("readFirmware"),&[])?,S("catch"),&[c.func(v_callback_48,false,Some(this),&[])])?)?),
(S("battery"),c.wait(c.method(c.method(this,S("readBattery"),&[])?,S("catch"),&[c.func(v_callback_49,false,Some(this),&[])])?)?)]))
}
// GloriousCore2HidClient_readStatus @ 110
fn v_GloriousCore2HidClient_readStatus_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_firmware_42=Cell::new(U);
let v_battery_43=Cell::new(U);
let v_profile_44=Cell::new(U);
let v_state_45=Cell::new(U);
let v_wireless_46=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let v_v_50=c.wait(c.method(this,S("run"),&[c.func(v_callback_47,true,Some(this),&[])])?)?;store(&v_firmware_42,c.get(v_v_50,S("firmware"))?);store(&v_battery_43,c.get(v_v_50,S("battery"))?);
store(&v_profile_44,c.method(this,S("loadProfile"),&[])?);
store(&v_state_45,c.method(this,S("loadState"),&[v_profile_44.get()])?);
store(&v_wireless_46,c.method(this,S("isWireless"),&[])?);
return Ok(c.obj(&[(S("brand"),S("Glorious")),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("ui"),c.method(this,S("getUiHints"),&[])?),
(S("batteryPercent"),{let left='v_opt_51: {c.get({let optional=v_battery_43.get();if optional.nil(){break 'v_opt_51 U;}optional},S("percent"))?};if left.nil(){Null}else{left}}),
(S("batteryState"),{if c.truth(B(!c.truth(v_battery_43.get()))){S("Unknown")}else{{if c.truth(c.get(v_battery_43.get(),S("charging"))?){S("Charging")}else{{if c.truth(B(c.eq(c.get(v_battery_43.get(),S("percent"))?,D(100.0)))){S("Full")}else{S("Discharging")}}}}}}),
(S("dpi"),{let left=c.get(c.get(v_state_45.get(),S("stageDpis"))?,c.get(v_state_45.get(),S("activeStage"))?)?;if left.nil(){c.get(c.get(v_state_45.get(),S("stageDpis"))?,D(0.0))?}else{left}}),
(S("dpiStages"),c.get(v_state_45.get(),S("stageDpis"))?),
(S("dpiStageColors"),c.get(v_state_45.get(),S("stageColors"))?),
(S("activeDpiStage"),c.get(v_state_45.get(),S("activeStage"))?),
(S("pollingRateHz"),{if c.truth(v_wireless_46.get()){c.method(c.global("Math"),S("min"),&[c.get(v_state_45.get(),S("pollingRateHz"))?,c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_WIRELESS_MAX_POLLING_HZ")?])?}else{c.get(v_state_45.get(),S("pollingRateHz"))?}}),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("debounceMs"),c.get(v_state_45.get(),S("debounceMs"))?),
(S("motionSync"),c.get(v_state_45.get(),S("motionSync"))?),
(S("profileCount"),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_PROFILE_COUNT")?),
(S("activeProfile"),v_profile_44.get()),
(S("connectionType"),{if c.truth(v_wireless_46.get()){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(v_wireless_46.get()){S("2.4 GHz receiver, up to 4000 Hz")}else{S("USB cable, up to 8000 Hz")}}),
(S("liftOffDistance"),Null),
(S("firmware"),{if c.truth(v_firmware_42.get()){c.list(&[{if c.truth(v_wireless_46.get()){c.concat(&[S("Receiver "),c.get(v_firmware_42.get(),S("version"))?,S("")])}else{c.get(v_firmware_42.get(),S("version"))?}}])}else{c.list(&[])}})]));
}
Ok(U)
}
// GloriousCore2HidClient_setDpi @ 143
fn v_GloriousCore2HidClient_setDpi_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_53=Cell::new(U);
store(&v_dpi_53,arg(args,0));
{

return Ok(c.method(this,S("setDpiStageValue"),&[c.get(c.method(this,S("loadState"),&[c.method(this,S("loadProfile"),&[])?])?,S("activeStage"))?,v_dpi_53.get()])?);
}
Ok(U)
}
// callback @ 151
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_55=caps[0];
let v_dpi_56=caps[1];
let v_value_61=Cell::new(U);
let v_index_62=Cell::new(U);
store(&v_value_61,arg(args,0));
store(&v_index_62,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_62.get(),c.val(v_stage_55)))){c.val(v_dpi_56)}else{v_value_61.get()}})
}
// GloriousCore2HidClient_setDpiStageValue @ 147
fn v_GloriousCore2HidClient_setDpiStageValue_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_55=c.slot(U);
let v_dpi_56=c.slot(U);
c.assign(v_stage_55,arg(args,0));
c.assign(v_dpi_56,arg(args,1));
{
let v_profile_57=Cell::new(U);
let v_state_58=Cell::new(U);
let v_stageDpis_59=Cell::new(U);
store(&v_profile_57,c.method(this,S("loadProfile"),&[])?);
store(&v_state_58,c.method(this,S("loadState"),&[v_profile_57.get()])?);
let _=c.method(this,S("assertStage"),&[c.val(v_stage_55),c.get(c.get(v_state_58.get(),S("stageDpis"))?,S("length"))?])?;
store(&v_stageDpis_59,c.method(c.get(v_state_58.get(),S("stageDpis"))?,S("map"),&[c.func(v_callback_60,false,Some(this),&[v_stage_55,v_dpi_56])])?);
let _=c.wait(c.method(this,S("writeStages"),&[v_profile_57.get(),v_stageDpis_59.get(),c.get(v_state_58.get(),S("activeStage"))?])?)?;
let _=c.method(this,S("saveState"),&[v_profile_57.get(),{let v_obj_63=c.obj(&[]);c.copy(v_obj_63,v_state_58.get())?;
c.set(v_obj_63,S("stageDpis"),v_stageDpis_59.get())?;v_obj_63}])?;
return Ok(c.val(v_dpi_56));
}
Ok(U)
}
// callback @ 166
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_state_67=caps[0];
let v___73=Cell::new(U);
let v_index_74=Cell::new(U);
store(&v___73,arg(args,0));
store(&v_index_74,arg(args,1));
Ok({let left=c.get(c.get(c.val(v_state_67),S("stageColors"))?,v_index_74.get())?;if left.nil(){c.get(c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"STAGE_COLORS")?,v_index_74.get())?}else{left}})
}
// GloriousCore2HidClient_setDpiStageCount @ 157
fn v_GloriousCore2HidClient_setDpiStageCount_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_65=Cell::new(U);
store(&v_count_65,arg(args,0));
{
let v_profile_66=Cell::new(U);
let v_state_67=c.slot(U);
let v_stageDpis_68=Cell::new(U);
let v_stageColors_69=Cell::new(U);
let v_activeStage_70=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_count_65.get()])?));if !c.truth(left){B(c.cmp(v_count_65.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_count_65.get(),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_MAX_DPI_STAGES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has 1 to "),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_MAX_DPI_STAGES")?,S(" DPI stages.")])])?);
}}
store(&v_profile_66,c.method(this,S("loadProfile"),&[])?);
c.assign(v_state_67,c.method(this,S("loadState"),&[v_profile_66.get()])?);
store(&v_stageDpis_68,c.method(c.get(c.val(v_state_67),S("stageDpis"))?,S("slice"),&[D(0.0),v_count_65.get()])?);
{'v_loop_71: while c.truth(B(c.cmp(c.get(v_stageDpis_68.get(),S("length"))?,v_count_65.get())<0.0)){c.step()?;'v_loop_71_next: {let _=c.method(v_stageDpis_68.get(),S("push"),&[c.call(c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"newStageDpi")?,U,&[v_stageDpis_68.get()])?])?;}}}
store(&v_stageColors_69,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_count_65.get())]),c.func(v_callback_72,false,Some(this),&[v_state_67])])?);
store(&v_activeStage_70,c.method(c.global("Math"),S("min"),&[c.get(c.val(v_state_67),S("activeStage"))?,D(c.num(v_count_65.get())-c.num(D(1.0)))])?);
let _=c.wait(c.method(this,S("writeStages"),&[v_profile_66.get(),v_stageDpis_68.get(),v_activeStage_70.get(),v_stageColors_69.get()])?)?;
let _=c.method(this,S("saveState"),&[v_profile_66.get(),{let v_obj_75=c.obj(&[]);c.copy(v_obj_75,c.val(v_state_67))?;
c.set(v_obj_75,S("stageDpis"),v_stageDpis_68.get())?;
c.set(v_obj_75,S("stageColors"),v_stageColors_69.get())?;
c.set(v_obj_75,S("activeStage"),v_activeStage_70.get())?;v_obj_75}])?;
return Ok(v_count_65.get());
}
Ok(U)
}
// GloriousCore2HidClient_setActiveDpiStage @ 172
fn v_GloriousCore2HidClient_setActiveDpiStage_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_77=Cell::new(U);
store(&v_stage_77,arg(args,0));
{
let v_profile_78=Cell::new(U);
let v_state_79=Cell::new(U);
store(&v_profile_78,c.method(this,S("loadProfile"),&[])?);
store(&v_state_79,c.method(this,S("loadState"),&[v_profile_78.get()])?);
let _=c.method(this,S("assertStage"),&[v_stage_77.get(),c.get(c.get(v_state_79.get(),S("stageDpis"))?,S("length"))?])?;
let _=c.wait(c.method(this,S("write"),&[c.list(&[c.list(&[c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"encodeGloriousCore2ActiveDpiStage")?,U,&[v_stage_77.get(),v_profile_78.get()])?,c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"ACTIVE_STAGE_GAP_MS")?])])])?)?;
let _=c.method(this,S("saveState"),&[v_profile_78.get(),{let v_obj_80=c.obj(&[]);c.copy(v_obj_80,v_state_79.get())?;
c.set(v_obj_80,S("activeStage"),v_stage_77.get())?;v_obj_80}])?;
return Ok(v_stage_77.get());
}
Ok(U)
}
// callback @ 184
fn v_callback_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_82=caps[0];
let v_color_83=caps[1];
let v_value_88=Cell::new(U);
let v_index_89=Cell::new(U);
store(&v_value_88,arg(args,0));
store(&v_index_89,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_89.get(),c.val(v_stage_82)))){c.method(c.val(v_color_83),S("toLowerCase"),&[])?}else{v_value_88.get()}})
}
// GloriousCore2HidClient_setDpiStageColor @ 180
fn v_GloriousCore2HidClient_setDpiStageColor_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_82=c.slot(U);
let v_color_83=c.slot(U);
c.assign(v_stage_82,arg(args,0));
c.assign(v_color_83,arg(args,1));
{
let v_profile_84=Cell::new(U);
let v_state_85=Cell::new(U);
let v_stageColors_86=Cell::new(U);
store(&v_profile_84,c.method(this,S("loadProfile"),&[])?);
store(&v_state_85,c.method(this,S("loadState"),&[v_profile_84.get()])?);
let _=c.method(this,S("assertStage"),&[c.val(v_stage_82),c.get(c.get(v_state_85.get(),S("stageDpis"))?,S("length"))?])?;
store(&v_stageColors_86,c.method(c.get(v_state_85.get(),S("stageColors"))?,S("map"),&[c.func(v_callback_87,false,Some(this),&[v_stage_82,v_color_83])])?);
let _=c.wait(c.method(this,S("write"),&[c.list(&[c.list(&[c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"encodeGloriousCore2DpiColors")?,U,&[v_stageColors_86.get(),v_profile_84.get()])?,c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"FRAME_GAP_MS")?])])])?)?;
let _=c.method(this,S("saveState"),&[v_profile_84.get(),{let v_obj_90=c.obj(&[]);c.copy(v_obj_90,v_state_85.get())?;
c.set(v_obj_90,S("stageColors"),v_stageColors_86.get())?;v_obj_90}])?;
return Ok(c.val(v_color_83));
}
Ok(U)
}
// GloriousCore2HidClient_setPollingRate @ 193
fn v_GloriousCore2HidClient_setPollingRate_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_92=Cell::new(U);
store(&v_pollingRateHz_92,arg(args,0));
{
let v_profile_93=Cell::new(U);
let v_wirelessHz_94=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.method(this,S("getSupportedPollingRates"),&[])?,S("includes"),&[v_pollingRateHz_92.get()])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This connection does not support "),v_pollingRateHz_92.get(),S(" Hz.")])])?);}
store(&v_profile_93,c.method(this,S("loadProfile"),&[])?);
store(&v_wirelessHz_94,c.method(c.global("Math"),S("min"),&[v_pollingRateHz_92.get(),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_WIRELESS_MAX_POLLING_HZ")?])?);
let _=c.wait(c.method(this,S("write"),&[c.list(&[c.list(&[c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"encodeGloriousCore2PollingRate")?,U,&[v_pollingRateHz_92.get(),v_wirelessHz_94.get(),v_profile_93.get()])?,c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"FRAME_GAP_MS")?])])])?)?;
let _=c.method(this,S("saveState"),&[v_profile_93.get(),{let v_obj_95=c.obj(&[]);c.copy(v_obj_95,c.method(this,S("loadState"),&[v_profile_93.get()])?)?;
c.set(v_obj_95,S("pollingRateHz"),v_pollingRateHz_92.get())?;v_obj_95}])?;
return Ok(v_pollingRateHz_92.get());
}
Ok(U)
}
// GloriousCore2HidClient_setDebounceTime @ 203
fn v_GloriousCore2HidClient_setDebounceTime_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_97=Cell::new(U);
store(&v_milliseconds_97,arg(args,0));
{
let v_profile_98=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.method(this,S("getDebounceOptions"),&[])?,S("includes"),&[v_milliseconds_97.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Debounce must be "),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DEBOUNCE_MIN_MS")?,S(" to "),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DEBOUNCE_MAX_MS")?,S(" ms in steps of "),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DEBOUNCE_STEP_MS")?,S(".")])])?);
}}
store(&v_profile_98,c.method(this,S("loadProfile"),&[])?);
let _=c.wait(c.method(this,S("write"),&[c.list(&[c.list(&[c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"encodeGloriousCore2Debounce")?,U,&[v_milliseconds_97.get(),v_profile_98.get()])?,c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"FRAME_GAP_MS")?])])])?)?;
let _=c.method(this,S("saveState"),&[v_profile_98.get(),{let v_obj_99=c.obj(&[]);c.copy(v_obj_99,c.method(this,S("loadState"),&[v_profile_98.get()])?)?;
c.set(v_obj_99,S("debounceMs"),v_milliseconds_97.get())?;v_obj_99}])?;
return Ok(v_milliseconds_97.get());
}
Ok(U)
}
// GloriousCore2HidClient_setMotionSync @ 212
fn v_GloriousCore2HidClient_setMotionSync_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_101=Cell::new(U);
store(&v_enabled_101,arg(args,0));
{
let v_profile_102=Cell::new(U);
store(&v_profile_102,c.method(this,S("loadProfile"),&[])?);
let _=c.wait(c.method(this,S("write"),&[c.list(&[c.list(&[c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"encodeGloriousCore2MotionSync")?,U,&[v_enabled_101.get(),v_profile_102.get()])?,c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"FRAME_GAP_MS")?])])])?)?;
let _=c.method(this,S("saveState"),&[v_profile_102.get(),{let v_obj_103=c.obj(&[]);c.copy(v_obj_103,c.method(this,S("loadState"),&[v_profile_102.get()])?)?;
c.set(v_obj_103,S("motionSync"),v_enabled_101.get())?;v_obj_103}])?;
return Ok(v_enabled_101.get());
}
Ok(U)
}
// GloriousCore2HidClient_setProfile @ 219
fn v_GloriousCore2HidClient_setProfile_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_105=Cell::new(U);
store(&v_profile_105,arg(args,0));
{
let v_frame_106=Cell::new(U);
store(&v_frame_106,c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"encodeGloriousCore2Profile")?,U,&[v_profile_105.get()])?);
let _=c.wait(c.method(this,S("write"),&[c.list(&[c.list(&[v_frame_106.get(),c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"PROFILE_SWITCH_GAP_MS")?])])])?)?;
let _=c.method(this,S("saveProfile"),&[v_profile_105.get()])?;
return Ok(v_profile_105.get());
}
Ok(U)
}
// GloriousCore2HidClient_assertStage @ 225
fn v_GloriousCore2HidClient_assertStage_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_108=Cell::new(U);
let v_count_109=Cell::new(U);
store(&v_stage_108,arg(args,0));
store(&v_count_109,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_108.get()])?));if !c.truth(left){B(c.cmp(v_stage_108.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_108.get(),v_count_109.get())>=0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),v_count_109.get(),S(".")])])?);}
}
Ok(U)
}
// GloriousCore2HidClient_writeStages @ 229
fn v_GloriousCore2HidClient_writeStages_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_111=Cell::new(U);
let v_stageDpis_112=Cell::new(U);
let v_activeStage_113=Cell::new(U);
let v_stageColors_114=Cell::new(U);
store(&v_profile_111,arg(args,0));
store(&v_stageDpis_112,arg(args,1));
store(&v_activeStage_113,arg(args,2));
store(&v_stageColors_114,arg(args,3));
{
let v_frames_115=Cell::new(U);
store(&v_frames_115,c.list(&[c.list(&[c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"encodeGloriousCore2DpiStages")?,U,&[v_stageDpis_112.get(),v_profile_111.get()])?,c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"FRAME_GAP_MS")?])]));
if c.truth(v_stageColors_114.get()){let _=c.method(v_frames_115.get(),S("push"),&[c.list(&[c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"encodeGloriousCore2DpiColors")?,U,&[v_stageColors_114.get(),v_profile_111.get()])?,c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"FRAME_GAP_MS")?])])?;}
let _=c.method(v_frames_115.get(),S("push"),&[c.list(&[c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"encodeGloriousCore2ActiveDpiStage")?,U,&[v_activeStage_113.get(),v_profile_111.get()])?,c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"ACTIVE_STAGE_GAP_MS")?])])?;
let _=c.wait(c.method(this,S("write"),&[v_frames_115.get()])?)?;
}
Ok(U)
}
// callback @ 239
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frames_117=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
{'v_loop_119: for elem in c.items(c.val(v_frames_117))?{c.step()?;let v_body_120=Cell::new(U);
let v_gapMs_121=Cell::new(U);let v_v_122=elem;store(&v_body_120,c.get(v_v_122,D(0.0))?);store(&v_gapMs_121,c.get(v_v_122,D(1.0))?);'v_loop_119_next: {{

let _=c.wait(c.method(this,S("send"),&[v_body_120.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"delay")?,U,&[v_gapMs_121.get()])?)?;
}}}}
}
Ok(U)
}
// GloriousCore2HidClient_write @ 238
fn v_GloriousCore2HidClient_write_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frames_117=c.slot(U);
c.assign(v_frames_117,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_118,true,Some(this),&[v_frames_117])])?);
}
Ok(U)
}
// callback @ 249
fn v_callback_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// GloriousCore2HidClient_run @ 247
fn v_GloriousCore2HidClient_run_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_124=Cell::new(U);
store(&v_task_124,arg(args,0));
{
let v_next_125=Cell::new(U);
store(&v_next_125,c.method(c.get(this,S("queue"))?,S("then"),&[v_task_124.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_next_125.get(),S("catch"),&[c.func(v_callback_126,false,Some(this),&[])])?)?};
return Ok(v_next_125.get());
}
Ok(U)
}
// GloriousCore2HidClient_send @ 252
fn v_GloriousCore2HidClient_send_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_body_128=Cell::new(U);
store(&v_body_128,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_REPORT_ID")?,v_body_128.get()])?)?;
}
Ok(U)
}
// GloriousCore2HidClient_receive @ 256
fn v_GloriousCore2HidClient_receive_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_view_130=Cell::new(U);
let _=c.wait(c.call(c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"delay")?,U,&[c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"REPLY_DELAY_MS")?])?)?;
store(&v_view_130,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_REPORT_ID")?])?)?);
return Ok(c.new_(c.global("Uint8Array"),&[c.get(v_view_130.get(),S("buffer"))?,c.get(v_view_130.get(),S("byteOffset"))?,c.method(c.global("Math"),S("min"),&[c.get(v_view_130.get(),S("byteLength"))?,c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_FRAME_LENGTH")?])?])?);
}
Ok(U)
}
// GloriousCore2HidClient_readFirmware @ 261
fn v_GloriousCore2HidClient_readFirmware_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"encodeGloriousCore2FirmwareRequest")?,U,&[{if c.truth(c.method(this,S("isWireless"),&[])?){S("receiver")}else{S("mouse")}}])?])?)?;
return Ok(c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"decodeGloriousCore2Firmware")?,U,&[c.wait(c.method(this,S("receive"),&[])?)?])?);
}
Ok(U)
}
// GloriousCore2HidClient_readBattery @ 265
fn v_GloriousCore2HidClient_readBattery_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"encodeGloriousCore2BatteryRequest")?,U,&[])?])?)?;
return Ok(c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"decodeGloriousCore2Battery")?,U,&[c.wait(c.method(this,S("receive"),&[])?)?])?);
}
Ok(U)
}
// GloriousCore2HidClient_getUiHints @ 269
fn v_GloriousCore2HidClient_getUiHints_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.obj(&[(S("family"),S("glorious-core2")),
(S("valuesVerified"),B(false)),
(S("showAdvancedSection"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideAngleSnapping"),B(true)),
(S("hideRippleControl"),B(true)),
(S("hideSleepCard"),B(true)),
(S("hideSignalCard"),B(true)),
(S("forceShowBattery"),c.method(this,S("isWireless"),&[])?),
(S("pollingNote"),S("8000 Hz needs the cable; the receiver stops at 4000 Hz. Glorious advises turning Motion Sync off at 8000 Hz.")),
(S("statusNote"),S("This mouse cannot report its settings or its active profile, so the values shown are the last ones written here. Pick the profile you use: that also selects it on the mouse. Changing one DPI stage rewrites the whole table from the values shown.")),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_MAX_DPI_STAGES")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DPI_MIN")?),
(S("maxDpi"),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DPI_MAX")?),
(S("stepDpi"),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DPI_STEP")?)]))]));
}
Ok(U)
}
// GloriousCore2HidClient_storageKey @ 297
fn v_GloriousCore2HidClient_storageKey_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_suffix_135=Cell::new(U);
store(&v_suffix_135,arg(args,0));
{
let v_family_136=Cell::new(U);
store(&v_family_136,{if c.truth({let left=B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,D(8220.0)));if !c.truth(left){B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,D(8246.0)))}else{left}}){S("d2-pro-4k8k")}else{S("o2-pro-4k8k")}});
return Ok(c.concat(&[S("openmouse-glorious-core2-v1:"),v_family_136.get(),S(":"),v_suffix_135.get(),S("")]));
}
Ok(U)
}
// GloriousCore2HidClient_loadProfile @ 301
fn v_GloriousCore2HidClient_loadProfile_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let result=match (||->Result<Flow,V>{{
let v_stored_138=Cell::new(U);
store(&v_stored_138,c.call(c.global("Number"),U,&[c.method(c.global("localStorage"),S("getItem"),&[c.method(this,S("storageKey"),&[S("profile")])?])?])?);
if c.truth({let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_stored_138.get()])?;if c.truth(left){B(c.cmp(v_stored_138.get(),D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_stored_138.get(),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_PROFILE_COUNT")?)<=0.0)}else{left}}){return Ok(Flow::Return(v_stored_138.get()));}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_PROFILE_DEFAULT")?);
}
Ok(U)
}
// GloriousCore2HidClient_saveProfile @ 312
fn v_GloriousCore2HidClient_saveProfile_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_140=Cell::new(U);
store(&v_profile_140,arg(args,0));
{

{let result=match (||->Result<Flow,V>{{

let _=c.method(c.global("localStorage"),S("setItem"),&[c.method(this,S("storageKey"),&[S("profile")])?,c.call(c.global("String"),U,&[v_profile_140.get()])?])?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 329
fn v_callback_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___148=Cell::new(U);
let v_index_149=Cell::new(U);
store(&v___148,arg(args,0));
store(&v_index_149,arg(args,1));
Ok(c.get(c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"STAGE_COLORS")?,v_index_149.get())?)
}
// GloriousCore2HidClient_loadState @ 320
fn v_GloriousCore2HidClient_loadState_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_142=Cell::new(U);
store(&v_profile_142,arg(args,0));
{
let v_factory_143=Cell::new(U);
store(&v_factory_143,c.call(c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"factoryState")?,U,&[])?);
{let result=match (||->Result<Flow,V>{{
let v_stored_144=Cell::new(U);
let v_stageDpis_145=Cell::new(U);
let v_stageColors_146=Cell::new(U);
store(&v_stored_144,c.method(c.global("JSON"),S("parse"),&[{let left=c.method(c.global("localStorage"),S("getItem"),&[c.method(this,S("storageKey"),&[c.concat(&[S("state-p"),v_profile_142.get(),S("")])])?])?;if left.nil(){S("null")}else{left}}])?);
if c.truth({let left={let left={let left=B(!c.truth(v_stored_144.get()));if !c.truth(left){B(!c.truth(c.method(c.global("Array"),S("isArray"),&[c.get(v_stored_144.get(),S("stageDpis"))?])?))}else{left}};if !c.truth(left){B(c.cmp(c.get(c.get(v_stored_144.get(),S("stageDpis"))?,S("length"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(c.get(v_stored_144.get(),S("stageDpis"))?,S("length"))?,c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_MAX_DPI_STAGES")?)>0.0)}else{left}}){return Ok(Flow::Return(v_factory_143.get()));}
store(&v_stageDpis_145,c.get(v_stored_144.get(),S("stageDpis"))?);
store(&v_stageColors_146,{if c.truth({let left=c.method(c.global("Array"),S("isArray"),&[c.get(v_stored_144.get(),S("stageColors"))?])?;if c.truth(left){B(c.eq(c.get(c.get(v_stored_144.get(),S("stageColors"))?,S("length"))?,c.get(v_stageDpis_145.get(),S("length"))?))}else{left}}){c.get(v_stored_144.get(),S("stageColors"))?}else{c.method(v_stageDpis_145.get(),S("map"),&[c.func(v_callback_147,false,Some(this),&[])])?}});
return Ok(Flow::Return(c.obj(&[(S("stageDpis"),v_stageDpis_145.get()),
(S("stageColors"),v_stageColors_146.get()),
(S("activeStage"),c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[{let left=c.get(v_stored_144.get(),S("activeStage"))?;if left.nil(){c.get(v_factory_143.get(),S("activeStage"))?}else{left}},D(0.0)])?,D(c.num(c.get(v_stageDpis_145.get(),S("length"))?)-c.num(D(1.0)))])?),
(S("pollingRateHz"),{let left=c.get(v_stored_144.get(),S("pollingRateHz"))?;if left.nil(){c.get(v_factory_143.get(),S("pollingRateHz"))?}else{left}}),
(S("debounceMs"),{let left=c.get(v_stored_144.get(),S("debounceMs"))?;if left.nil(){c.get(v_factory_143.get(),S("debounceMs"))?}else{left}}),
(S("motionSync"),{let left=c.get(v_stored_144.get(),S("motionSync"))?;if left.nil(){c.get(v_factory_143.get(),S("motionSync"))?}else{left}})])));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(v_factory_143.get()));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// GloriousCore2HidClient_saveState @ 343
fn v_GloriousCore2HidClient_saveState_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_151=Cell::new(U);
let v_state_152=Cell::new(U);
store(&v_profile_151,arg(args,0));
store(&v_state_152,arg(args,1));
{

{let result=match (||->Result<Flow,V>{{

let _=c.method(c.global("localStorage"),S("setItem"),&[c.method(this,S("storageKey"),&[c.concat(&[S("state-p"),v_profile_151.get(),S("")])])?,c.method(c.global("JSON"),S("stringify"),&[v_state_152.get()])?])?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// GloriousCore2HidClient_fields @ 0
fn v_GloriousCore2HidClient_fields_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
}
Ok(U)
}
