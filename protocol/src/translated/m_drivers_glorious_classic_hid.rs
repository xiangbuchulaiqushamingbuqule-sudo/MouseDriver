// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/glorious/classic-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_glorious_classic_hid","CLASSIC_USAGE_PAGES",c.list(&[D(65281.0),D(65280.0),D(65535.0)]));
c.define("m_drivers_glorious_classic_hid","BATTERY_RESPONSE_DELAY_MS",D(60.0));
c.define("m_drivers_glorious_classic_hid","BATTERY_STATE_LABEL",c.obj(&[(S("Normal"),S("Discharging")),
(S("Asleep"),S("Unknown")),
(S("WakingUp"),S("Unknown")),
(S("Unknown"),S("Unknown"))]));
c.define("m_drivers_glorious_classic_hid","LIFT_OFF_DISTANCES",c.list(&[c.list(&[c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_LOD_MEDIUM_MM")?,S("Medium")]),c.list(&[c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_LOD_HIGH_MM")?,S("High")])]));
c.define("m_drivers_glorious_classic_hid","DEFAULT_STATE",c.obj(&[(S("profileId"),c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_PROFILE_DEFAULT")?),
(S("stageDpis"),c.list(&[D(800.0),D(1600.0),D(3200.0),D(6400.0)])),
(S("activeStage"),D(0.0)),
(S("pollingIntervalMs"),D(1.0)),
(S("lodMm"),c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_LOD_MEDIUM_MM")?),
(S("debounceMs"),D(0.0))]));
c.define("m_drivers_glorious_classic_hid","GloriousClassicHidClient",{let class=c.class("GloriousClassicHidClient",U,c.func(v_GloriousClassicHidClient_fields_103,false,None,&[]),c.func(v_GloriousClassicHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_GloriousClassicHidClient_isSupported_6,false,None,&[])),
(true,false,"findConfigReport",c.func(v_GloriousClassicHidClient_findConfigReport_8,false,None,&[])),
(true,false,"findConfigReportIn",c.func(v_GloriousClassicHidClient_findConfigReportIn_13,false,None,&[])),
(false,false,"fitPayload",c.func(v_GloriousClassicHidClient_fitPayload_23,false,None,&[])),
(false,false,"send",c.func(v_GloriousClassicHidClient_send_26,true,None,&[])),
(false,false,"open",c.func(v_GloriousClassicHidClient_open_28,true,None,&[])),
(false,false,"close",c.func(v_GloriousClassicHidClient_close_29,true,None,&[])),
(false,false,"displayName",c.func(v_GloriousClassicHidClient_displayName_30,false,None,&[])),
(false,false,"isWireless",c.func(v_GloriousClassicHidClient_isWireless_32,false,None,&[])),
(false,false,"isCore2",c.func(v_GloriousClassicHidClient_isCore2_34,false,None,&[])),
(false,false,"isConfirmedReportLength",c.func(v_GloriousClassicHidClient_isConfirmedReportLength_36,false,None,&[])),
(false,false,"assertWritable",c.func(v_GloriousClassicHidClient_assertWritable_37,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_GloriousClassicHidClient_getDpiOptions_39,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_GloriousClassicHidClient_getSupportedPollingRates_43,false,None,&[])),
(false,false,"readStatus",c.func(v_GloriousClassicHidClient_readStatus_50,true,None,&[])),
(false,false,"setDpi",c.func(v_GloriousClassicHidClient_setDpi_63,true,None,&[])),
(false,false,"setPollingRate",c.func(v_GloriousClassicHidClient_setPollingRate_67,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_GloriousClassicHidClient_setLiftOffDistance_71,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_GloriousClassicHidClient_setDebounceTime_79,true,None,&[])),
(false,false,"getRgb",c.func(v_GloriousClassicHidClient_getRgb_83,false,None,&[])),
(false,false,"setRgb",c.func(v_GloriousClassicHidClient_setRgb_84,true,None,&[])),
(false,false,"readBattery",c.func(v_GloriousClassicHidClient_readBattery_86,true,None,&[])),
(false,false,"delay",c.func(v_GloriousClassicHidClient_delay_89,false,None,&[])),
(false,false,"getUiHints",c.func(v_GloriousClassicHidClient_getUiHints_93,false,None,&[])),
(false,false,"stateKey",c.func(v_GloriousClassicHidClient_stateKey_94,false,None,&[])),
(false,false,"loadState",c.func(v_GloriousClassicHidClient_loadState_95,false,None,&[])),
(false,false,"saveState",c.func(v_GloriousClassicHidClient_saveState_101,false,None,&[]))]);class});
Ok(U)
}
// GloriousClassicHidClient_constructor @ 62
fn v_GloriousClassicHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{
let v_config_3=Cell::new(U);
let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
store(&v_config_3,c.method(c.load("m_drivers_glorious_classic_hid",super::m_drivers_glorious_classic_hid::init,"GloriousClassicHidClient")?,S("findConfigReport"),&[v_device_2.get()])?);
let _={let obj=this;let key=S("reportId");c.set(obj,key,{let left='v_opt_4: {c.get({let optional=v_config_3.get();if optional.nil(){break 'v_opt_4 U;}optional},S("reportId"))?};if left.nil(){c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_REPORT_ID")?}else{left}})?};
let _={let obj=this;let key=S("reportLength");c.set(obj,key,{let left='v_opt_5: {c.get({let optional=v_config_3.get();if optional.nil(){break 'v_opt_5 U;}optional},S("length"))?};if left.nil(){c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_PACKET_LENGTH")?}else{left}})?};
}
Ok(U)
}
// GloriousClassicHidClient_isSupported @ 68
fn v_GloriousClassicHidClient_isSupported_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_7=Cell::new(U);
store(&v_device_7,arg(args,0));
{

if c.truth({let left={let left=B(!c.eq(c.get(v_device_7.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("gloriousClassic"))?));if c.truth(left){B(!c.eq(c.get(v_device_7.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("gloriousClassicIWired"))?))}else{left}};if c.truth(left){B(!c.eq(c.get(v_device_7.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("gloriousO3"))?))}else{left}}){return Ok(B(false));}
if c.truth(B(!c.truth(c.method(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"GLORIOUS_CLASSIC_PRODUCTS")?,S("has"),&[c.get(v_device_7.get(),S("productId"))?])?))){return Ok(B(false));}
return Ok(B(!c.eq(c.method(this,S("findConfigReport"),&[v_device_7.get()])?,Null)));
}
Ok(U)
}
// GloriousClassicHidClient_findConfigReport @ 78
fn v_GloriousClassicHidClient_findConfigReport_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_9=Cell::new(U);
store(&v_device_9,arg(args,0));
{

{'v_loop_10: for elem in c.items(c.get(v_device_9.get(),S("collections"))?)?{c.step()?;let v_collection_11=Cell::new(U);store(&v_collection_11,elem);'v_loop_10_next: {{
let v_found_12=Cell::new(U);
store(&v_found_12,c.method(this,S("findConfigReportIn"),&[v_collection_11.get()])?);
if c.truth(B(!c.eq(v_found_12.get(),Null))){return Ok(v_found_12.get());}
}}}}
return Ok(Null);
}
Ok(U)
}
// callback @ 89
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_18=Cell::new(U);
let v_item_19=Cell::new(U);
store(&v_sum_18,arg(args,0));
store(&v_item_19,arg(args,1));
Ok(c.add(v_sum_18.get(),D(c.num({let left=c.get(v_item_19.get(),S("reportSize"))?;if left.nil(){D(0.0)}else{left}})*c.num({let left=c.get(v_item_19.get(),S("reportCount"))?;if left.nil(){D(0.0)}else{left}}))))
}
// GloriousClassicHidClient_findConfigReportIn @ 86
fn v_GloriousClassicHidClient_findConfigReportIn_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_14=Cell::new(U);
store(&v_collection_14,arg(args,0));
{

if c.truth({let left=c.method(c.load("m_drivers_glorious_classic_hid",super::m_drivers_glorious_classic_hid::init,"CLASSIC_USAGE_PAGES")?,S("includes"),&[c.get(v_collection_14.get(),S("usagePage"))?])?;if c.truth(left){B(c.cmp(c.get(c.get(v_collection_14.get(),S("featureReports"))?,S("length"))?,D(0.0))>0.0)}else{left}}){{
let v_report_15=Cell::new(U);
let v_bits_16=Cell::new(U);
store(&v_report_15,c.get(c.get(v_collection_14.get(),S("featureReports"))?,D(0.0))?);
store(&v_bits_16,c.method(c.get(v_report_15.get(),S("items"))?,S("reduce"),&[c.func(v_callback_17,false,Some(this),&[]),D(0.0)])?);
return Ok(c.obj(&[(S("reportId"),c.get(v_report_15.get(),S("reportId"))?),
(S("length"),{if c.truth(B(c.cmp(v_bits_16.get(),D(0.0))>0.0)){c.method(c.global("Math"),S("ceil"),&[D(c.num(v_bits_16.get())/c.num(D(8.0)))])?}else{c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_PACKET_LENGTH")?}})]));
}}
{'v_loop_20: for elem in c.items(c.get(v_collection_14.get(),S("children"))?)?{c.step()?;let v_child_21=Cell::new(U);store(&v_child_21,elem);'v_loop_20_next: {{
let v_found_22=Cell::new(U);
store(&v_found_22,c.method(this,S("findConfigReportIn"),&[v_child_21.get()])?);
if c.truth(B(!c.eq(v_found_22.get(),Null))){return Ok(v_found_22.get());}
}}}}
return Ok(Null);
}
Ok(U)
}
// GloriousClassicHidClient_fitPayload @ 100
fn v_GloriousClassicHidClient_fitPayload_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_24=Cell::new(U);
store(&v_payload_24,arg(args,0));
{
let v_resized_25=Cell::new(U);
if c.truth(B(c.eq(c.get(v_payload_24.get(),S("length"))?,c.get(this,S("reportLength"))?))){return Ok(v_payload_24.get());}
store(&v_resized_25,c.new_(c.global("Uint8Array"),&[c.get(this,S("reportLength"))?])?);
let _=c.method(v_resized_25.get(),S("set"),&[c.method(v_payload_24.get(),S("subarray"),&[D(0.0),c.method(c.global("Math"),S("min"),&[c.get(v_payload_24.get(),S("length"))?,c.get(this,S("reportLength"))?])?])?])?;
return Ok(v_resized_25.get());
}
Ok(U)
}
// GloriousClassicHidClient_send @ 107
fn v_GloriousClassicHidClient_send_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_27=Cell::new(U);
store(&v_payload_27,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.get(this,S("reportId"))?,c.method(this,S("fitPayload"),&[v_payload_27.get()])?])?)?;
}
Ok(U)
}
// GloriousClassicHidClient_open @ 110
fn v_GloriousClassicHidClient_open_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// GloriousClassicHidClient_close @ 114
fn v_GloriousClassicHidClient_close_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// GloriousClassicHidClient_displayName @ 118
fn v_GloriousClassicHidClient_displayName_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("productName"))?){return Ok(c.get(c.get(this,S("device"))?,S("productName"))?);}
return Ok({let left='v_opt_31: {c.get({let optional=c.method(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"GLORIOUS_CLASSIC_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if optional.nil(){break 'v_opt_31 U;}optional},S("name"))?};if left.nil(){S("Glorious mouse")}else{left}});
}
Ok(U)
}
// GloriousClassicHidClient_isWireless @ 123
fn v_GloriousClassicHidClient_isWireless_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_33: {c.get({let optional=c.method(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"GLORIOUS_CLASSIC_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if optional.nil(){break 'v_opt_33 U;}optional},S("wireless"))?};if left.nil(){B(false)}else{left}});
}
Ok(U)
}
// GloriousClassicHidClient_isCore2 @ 131
fn v_GloriousClassicHidClient_isCore2_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq('v_opt_35: {c.get({let optional=c.method(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"GLORIOUS_CLASSIC_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if optional.nil(){break 'v_opt_35 U;}optional},S("generation"))?},S("core2"))));
}
Ok(U)
}
// GloriousClassicHidClient_isConfirmedReportLength @ 146
fn v_GloriousClassicHidClient_isConfirmedReportLength_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.get(this,S("reportLength"))?,c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_PACKET_LENGTH")?)));
}
Ok(U)
}
// GloriousClassicHidClient_assertWritable @ 149
fn v_GloriousClassicHidClient_assertWritable_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_feature_38=Cell::new(U);
store(&v_feature_38,arg(args,0));
{

if c.truth(c.method(this,S("isCore2"),&[])?){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_feature_38.get(),S(" is not confirmed on this mouse's newer protocol generation yet.")])])?);}
if c.truth(B(!c.truth(c.method(this,S("isConfirmedReportLength"),&[])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_feature_38.get(),S(" is not confirmed on this unit's "),c.get(this,S("reportLength"))?,S("-byte feature report yet.")])])?);
}}
}
Ok(U)
}
// GloriousClassicHidClient_getDpiOptions @ 156
fn v_GloriousClassicHidClient_getDpiOptions_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_40=Cell::new(U);
if c.truth({let left=c.method(this,S("isCore2"),&[])?;if !c.truth(left){B(!c.truth(c.method(this,S("isConfirmedReportLength"),&[])?))}else{left}}){return Ok(c.list(&[]));}
store(&v_options_40,c.list(&[]));
{let v_dpi_42=Cell::new(U);store(&v_dpi_42,c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_DPI_MIN")?);'v_loop_41: while c.truth(B(c.cmp(v_dpi_42.get(),c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_41_next: {let _=c.method(v_options_40.get(),S("push"),&[v_dpi_42.get()])?;}let _={let old=v_dpi_42.get();let new=c.add(old,D(50.0));store(&v_dpi_42,new);new};}}
return Ok(v_options_40.get());
}
Ok(U)
}
// callback @ 167
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_left_45=Cell::new(U);
let v_right_46=Cell::new(U);
store(&v_left_45,arg(args,0));
store(&v_right_46,arg(args,1));
Ok(D(c.num(v_left_45.get())-c.num(v_right_46.get())))
}
// callback @ 167
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_48=Cell::new(U);
let v_v_49=arg(args,0);store(&v_hertz_48,c.get(v_v_49,D(1.0))?);
Ok(v_hertz_48.get())
}
// GloriousClassicHidClient_getSupportedPollingRates @ 164
fn v_GloriousClassicHidClient_getSupportedPollingRates_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth({let left=c.method(this,S("isCore2"),&[])?;if !c.truth(left){B(!c.truth(c.method(this,S("isConfirmedReportLength"),&[])?))}else{left}}){return Ok(c.list(&[]));}
return Ok(c.method(c.method(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_POLLING_RATES")?,S("map"),&[c.func(v_callback_47,false,Some(this),&[])])?,S("sort"),&[c.func(v_callback_44,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 172
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 176
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_state_51=caps[0];
let v_mm_60=Cell::new(U);
let v_v_61=arg(args,0);store(&v_mm_60,c.get(v_v_61,D(0.0))?);
Ok(B(c.eq(v_mm_60.get(),c.get(c.val(v_state_51),S("lodMm"))?)))
}
// GloriousClassicHidClient_readStatus @ 169
fn v_GloriousClassicHidClient_readStatus_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_state_51=c.slot(U);
let v_battery_52=Cell::new(U);
let v_wireless_53=Cell::new(U);
let v_core2_54=Cell::new(U);
let v_restricted_55=Cell::new(U);
let v_liftOffDistance_56=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
c.assign(v_state_51,c.method(this,S("loadState"),&[])?);
store(&v_battery_52,{if c.truth(c.method(this,S("isWireless"),&[])?){c.wait(c.method(c.method(this,S("readBattery"),&[])?,S("catch"),&[c.func(v_callback_57,false,Some(this),&[])])?)?}else{Null}});
store(&v_wireless_53,c.method(this,S("isWireless"),&[])?);
store(&v_core2_54,c.method(this,S("isCore2"),&[])?);
store(&v_restricted_55,{let left=v_core2_54.get();if !c.truth(left){B(!c.truth(c.method(this,S("isConfirmedReportLength"),&[])?))}else{left}});
store(&v_liftOffDistance_56,{if c.truth(v_restricted_55.get()){Null}else{{let left='v_opt_58: {c.get({let optional=c.method(c.load("m_drivers_glorious_classic_hid",super::m_drivers_glorious_classic_hid::init,"LIFT_OFF_DISTANCES")?,S("find"),&[c.func(v_callback_59,false,Some(this),&[v_state_51])])?;if optional.nil(){break 'v_opt_58 U;}optional},D(1.0))?};if left.nil(){S("Medium")}else{left}}}});
return Ok(c.obj(&[(S("brand"),S("Glorious")),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("ui"),c.method(this,S("getUiHints"),&[])?),
(S("batteryPercent"),{let left='v_opt_62: {c.get({let optional=v_battery_52.get();if optional.nil(){break 'v_opt_62 U;}optional},S("percent"))?};if left.nil(){Null}else{left}}),
(S("batteryState"),{if c.truth(v_battery_52.get()){{if c.truth({let left=B(c.eq(c.get(v_battery_52.get(),S("state"))?,S("Normal")));if c.truth(left){c.get(v_battery_52.get(),S("charging"))?}else{left}}){S("Charging")}else{c.get(c.load("m_drivers_glorious_classic_hid",super::m_drivers_glorious_classic_hid::init,"BATTERY_STATE_LABEL")?,c.get(v_battery_52.get(),S("state"))?)?}}}else{S("Unknown")}}),
(S("dpi"),{if c.truth(v_restricted_55.get()){D(0.0)}else{{let left={let left=c.get(c.get(c.val(v_state_51),S("stageDpis"))?,c.get(c.val(v_state_51),S("activeStage"))?)?;if left.nil(){c.get(c.get(c.val(v_state_51),S("stageDpis"))?,D(0.0))?}else{left}};if left.nil(){D(800.0)}else{left}}}}),
(S("pollingRateHz"),{if c.truth(v_restricted_55.get()){D(0.0)}else{{let left=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"gloriousClassicDecodePollingRate")?,U,&[c.get(c.val(v_state_51),S("pollingIntervalMs"))?])?;if left.nil(){D(1000.0)}else{left}}}}),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("activeProfile"),{if c.truth(v_restricted_55.get()){Null}else{c.get(c.val(v_state_51),S("profileId"))?}}),
(S("connectionType"),{if c.truth(v_wireless_53.get()){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(v_wireless_53.get()){S("2.4 GHz / Bluetooth · settings are write-only, not read back")}else{S("Wired USB · settings are write-only, not read back")}}),
(S("debounceMs"),c.get(c.val(v_state_51),S("debounceMs"))?),
(S("liftOffDistance"),v_liftOffDistance_56.get()),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// GloriousClassicHidClient_setDpi @ 198
fn v_GloriousClassicHidClient_setDpi_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_64=Cell::new(U);
store(&v_dpi_64,arg(args,0));
{
let v_state_65=Cell::new(U);
let v_rounded_66=Cell::new(U);
let _=c.method(this,S("assertWritable"),&[S("DPI")])?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[v_dpi_64.get()])?));if !c.truth(left){B(c.cmp(v_dpi_64.get(),c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_64.get(),c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_DPI_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI must be between "),c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_DPI_MIN")?,S(" and "),c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_DPI_MAX")?,S(".")])])?);
}}
store(&v_state_65,c.method(this,S("loadState"),&[])?);
store(&v_rounded_66,c.method(c.global("Math"),S("round"),&[v_dpi_64.get()])?);
let _={let obj=c.get(v_state_65.get(),S("stageDpis"))?;let key=c.get(v_state_65.get(),S("activeStage"))?;c.set(obj,key,v_rounded_66.get())?};
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"buildGloriousClassicDpiStagesPayload")?,U,&[c.get(v_state_65.get(),S("stageDpis"))?,c.get(v_state_65.get(),S("profileId"))?])?])?)?;
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"buildGloriousClassicActiveStagePayload")?,U,&[c.add(c.get(v_state_65.get(),S("activeStage"))?,D(1.0)),c.get(v_state_65.get(),S("profileId"))?])?])?)?;
let _=c.method(this,S("saveState"),&[v_state_65.get()])?;
return Ok(v_rounded_66.get());
}
Ok(U)
}
// GloriousClassicHidClient_setPollingRate @ 212
fn v_GloriousClassicHidClient_setPollingRate_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_68=Cell::new(U);
store(&v_pollingRateHz_68,arg(args,0));
{
let v_intervalMs_69=Cell::new(U);
let v_state_70=Cell::new(U);
let _=c.method(this,S("assertWritable"),&[S("Polling rate")])?;
store(&v_intervalMs_69,c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"gloriousClassicEncodePollingRate")?,U,&[v_pollingRateHz_68.get()])?);
if c.truth(B(c.eq(v_intervalMs_69.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),v_pollingRateHz_68.get(),S(" Hz.")])])?);}
store(&v_state_70,c.method(this,S("loadState"),&[])?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"buildGloriousClassicPollingRatePayload")?,U,&[v_intervalMs_69.get()])?])?)?;
let _={let obj=v_state_70.get();let key=S("pollingIntervalMs");c.set(obj,key,v_intervalMs_69.get())?};
let _=c.method(this,S("saveState"),&[v_state_70.get()])?;
return Ok(v_pollingRateHz_68.get());
}
Ok(U)
}
// callback @ 226
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_72=caps[0];
let v_name_77=Cell::new(U);
let v_v_78=arg(args,0);store(&v_name_77,c.get(v_v_78,D(1.0))?);
Ok(B(c.eq(v_name_77.get(),c.val(v_value_72))))
}
// GloriousClassicHidClient_setLiftOffDistance @ 224
fn v_GloriousClassicHidClient_setLiftOffDistance_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_72=c.slot(U);
c.assign(v_value_72,arg(args,0));
{
let v_millimetres_73=Cell::new(U);
let v_state_74=Cell::new(U);
let _=c.method(this,S("assertWritable"),&[S("Lift-off distance")])?;
store(&v_millimetres_73,'v_opt_75: {c.get({let optional=c.method(c.load("m_drivers_glorious_classic_hid",super::m_drivers_glorious_classic_hid::init,"LIFT_OFF_DISTANCES")?,S("find"),&[c.func(v_callback_76,false,Some(this),&[v_value_72])])?;if optional.nil(){break 'v_opt_75 U;}optional},D(0.0))?});
if c.truth(B(!c.truth(v_millimetres_73.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support a "),c.method(c.val(v_value_72),S("toLowerCase"),&[])?,S(" lift-off distance.")])])?);}
store(&v_state_74,c.method(this,S("loadState"),&[])?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"buildGloriousClassicLiftOffPayload")?,U,&[v_millimetres_73.get()])?])?)?;
let _={let obj=v_state_74.get();let key=S("lodMm");c.set(obj,key,v_millimetres_73.get())?};
let _=c.method(this,S("saveState"),&[v_state_74.get()])?;
return Ok(c.val(v_value_72));
}
Ok(U)
}
// GloriousClassicHidClient_setDebounceTime @ 236
fn v_GloriousClassicHidClient_setDebounceTime_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_80=Cell::new(U);
store(&v_milliseconds_80,arg(args,0));
{
let v_state_81=Cell::new(U);
let v_clamped_82=Cell::new(U);
if c.truth(B(!c.truth(c.method(this,S("isConfirmedReportLength"),&[])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Debounce is not confirmed on this unit's "),c.get(this,S("reportLength"))?,S("-byte feature report yet.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[v_milliseconds_80.get()])?));if !c.truth(left){B(c.cmp(v_milliseconds_80.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_milliseconds_80.get(),c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Debounce must be between 0 and "),c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_DEBOUNCE_MAX_MS")?,S(" ms.")])])?);
}}
store(&v_state_81,c.method(this,S("loadState"),&[])?);
store(&v_clamped_82,c.method(c.global("Math"),S("round"),&[v_milliseconds_80.get()])?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"buildGloriousClassicDebouncePayload")?,U,&[v_clamped_82.get(),c.get(v_state_81.get(),S("profileId"))?])?])?)?;
let _={let obj=v_state_81.get();let key=S("debounceMs");c.set(obj,key,v_clamped_82.get())?};
let _=c.method(this,S("saveState"),&[v_state_81.get()])?;
return Ok(v_clamped_82.get());
}
Ok(U)
}
// GloriousClassicHidClient_getRgb @ 253
fn v_GloriousClassicHidClient_getRgb_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(this,S("lastRgb"))?);
}
Ok(U)
}
// GloriousClassicHidClient_setRgb @ 256
fn v_GloriousClassicHidClient_setRgb_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rgb_85=Cell::new(U);
store(&v_rgb_85,arg(args,0));
{

if c.truth(B(!c.truth(c.method(this,S("isConfirmedReportLength"),&[])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RGB is not confirmed on this unit's "),c.get(this,S("reportLength"))?,S("-byte feature report yet.")])])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"buildGloriousClassicRgbPayload")?,U,&[v_rgb_85.get()])?])?)?;
let _={let obj=this;let key=S("lastRgb");c.set(obj,key,v_rgb_85.get())?};
return Ok(v_rgb_85.get());
}
Ok(U)
}
// GloriousClassicHidClient_readBattery @ 267
fn v_GloriousClassicHidClient_readBattery_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_view_87=Cell::new(U);
let v_body_88=Cell::new(U);
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"buildGloriousClassicBatteryRequestPayload")?,U,&[])?])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_glorious_classic_hid",super::m_drivers_glorious_classic_hid::init,"BATTERY_RESPONSE_DELAY_MS")?])?)?;
store(&v_view_87,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.get(this,S("reportId"))?])?)?);
store(&v_body_88,c.new_(c.global("Uint8Array"),&[c.get(v_view_87.get(),S("buffer"))?,c.get(v_view_87.get(),S("byteOffset"))?,c.method(c.global("Math"),S("min"),&[c.get(v_view_87.get(),S("byteLength"))?,c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_PACKET_LENGTH")?])?])?);
return Ok(c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"parseGloriousClassicBatteryResponse")?,U,&[v_body_88.get()])?);
}
Ok(U)
}
// callback @ 275
fn v_callback_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_90=caps[0];
let v_resolve_92=Cell::new(U);
store(&v_resolve_92,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_92.get(),c.val(v_milliseconds_90)])?)
}
// GloriousClassicHidClient_delay @ 274
fn v_GloriousClassicHidClient_delay_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_90=c.slot(U);
c.assign(v_milliseconds_90,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_91,false,Some(this),&[v_milliseconds_90])])?);
}
Ok(U)
}
// GloriousClassicHidClient_getUiHints @ 277
fn v_GloriousClassicHidClient_getUiHints_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.obj(&[(S("family"),S("glorious-classic")),
(S("valuesVerified"),B(false)),
(S("hideLodLow"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("hideSleepCard"),B(true)),
(S("hideSignalCard"),B(true)),
(S("forceShowBattery"),c.method(this,S("isWireless"),&[])?),
(S("statusNote"),{if c.truth(c.method(this,S("isCore2"),&[])?){S("This mouse's newer protocol generation only has confirmed commands for RGB, debounce, and battery — DPI, polling rate, and lift-off distance aren't wired in yet.")}else{{if c.truth(B(!c.truth(c.method(this,S("isConfirmedReportLength"),&[])?))){c.concat(&[S("This mouse connects, but its "),c.get(this,S("reportLength"))?,S("-byte feature report uses a byte layout this driver hasn't confirmed yet — no settings can be changed until a real capture is available.")])}else{S("DPI, polling rate, lift-off distance and RGB are written to this mouse but never read back.")}}}})]));
}
Ok(U)
}
// GloriousClassicHidClient_stateKey @ 295
fn v_GloriousClassicHidClient_stateKey_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.concat(&[S("openmouse-glorious-classic-state-v1:"),c.method(c.get(c.get(this,S("device"))?,S("vendorId"))?,S("toString"),&[D(16.0)])?,S("-"),c.method(c.get(c.get(this,S("device"))?,S("productId"))?,S("toString"),&[D(16.0)])?,S("")]));
}
Ok(U)
}
// GloriousClassicHidClient_loadState @ 298
fn v_GloriousClassicHidClient_loadState_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let result=match (||->Result<Flow,V>{{
let v_stored_96=Cell::new(U);
store(&v_stored_96,c.method(c.global("JSON"),S("parse"),&[{let left=c.method(c.global("localStorage"),S("getItem"),&[c.method(this,S("stateKey"),&[])?])?;if left.nil(){S("null")}else{left}}])?);
if c.truth(B(!c.truth(v_stored_96.get()))){return Err(c.new_(c.global("Error"),&[S("no stored state")])?);}
return Ok(Flow::Return(c.obj(&[(S("profileId"),{let left=c.get(v_stored_96.get(),S("profileId"))?;if left.nil(){c.get(c.load("m_drivers_glorious_classic_hid",super::m_drivers_glorious_classic_hid::init,"DEFAULT_STATE")?,S("profileId"))?}else{left}}),
(S("stageDpis"),{if c.truth({let left=c.method(c.global("Array"),S("isArray"),&[c.get(v_stored_96.get(),S("stageDpis"))?])?;if c.truth(left){B(c.eq(c.get(c.get(v_stored_96.get(),S("stageDpis"))?,S("length"))?,c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_DPI_STAGE_COUNT")?))}else{left}}){c.list(&{let mut v_v_97=Vec::new();v_v_97.extend(c.items(c.get(v_stored_96.get(),S("stageDpis"))?)?);v_v_97})}else{c.list(&{let mut v_v_98=Vec::new();v_v_98.extend(c.items(c.get(c.load("m_drivers_glorious_classic_hid",super::m_drivers_glorious_classic_hid::init,"DEFAULT_STATE")?,S("stageDpis"))?)?);v_v_98})}}),
(S("activeStage"),{let left=c.get(v_stored_96.get(),S("activeStage"))?;if left.nil(){c.get(c.load("m_drivers_glorious_classic_hid",super::m_drivers_glorious_classic_hid::init,"DEFAULT_STATE")?,S("activeStage"))?}else{left}}),
(S("pollingIntervalMs"),{let left=c.get(v_stored_96.get(),S("pollingIntervalMs"))?;if left.nil(){c.get(c.load("m_drivers_glorious_classic_hid",super::m_drivers_glorious_classic_hid::init,"DEFAULT_STATE")?,S("pollingIntervalMs"))?}else{left}}),
(S("lodMm"),{let left=c.get(v_stored_96.get(),S("lodMm"))?;if left.nil(){c.get(c.load("m_drivers_glorious_classic_hid",super::m_drivers_glorious_classic_hid::init,"DEFAULT_STATE")?,S("lodMm"))?}else{left}}),
(S("debounceMs"),{let left=c.get(v_stored_96.get(),S("debounceMs"))?;if left.nil(){c.get(c.load("m_drivers_glorious_classic_hid",super::m_drivers_glorious_classic_hid::init,"DEFAULT_STATE")?,S("debounceMs"))?}else{left}})])));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return({let v_obj_99=c.obj(&[]);c.copy(v_obj_99,c.load("m_drivers_glorious_classic_hid",super::m_drivers_glorious_classic_hid::init,"DEFAULT_STATE")?)?;
c.set(v_obj_99,S("stageDpis"),c.list(&{let mut v_v_100=Vec::new();v_v_100.extend(c.items(c.get(c.load("m_drivers_glorious_classic_hid",super::m_drivers_glorious_classic_hid::init,"DEFAULT_STATE")?,S("stageDpis"))?)?);v_v_100}))?;v_obj_99}));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// GloriousClassicHidClient_saveState @ 318
fn v_GloriousClassicHidClient_saveState_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_state_102=Cell::new(U);
store(&v_state_102,arg(args,0));
{

{let result=match (||->Result<Flow,V>{{

let _=c.method(c.global("localStorage"),S("setItem"),&[c.method(this,S("stateKey"),&[])?,c.method(c.global("JSON"),S("stringify"),&[v_state_102.get()])?])?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// GloriousClassicHidClient_fields @ 0
fn v_GloriousClassicHidClient_fields_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("pollIntervalMs");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("reportId");c.set(obj,key,U)?};
let _={let obj=this;let key=S("reportLength");c.set(obj,key,U)?};
let _={let obj=this;let key=S("lastRgb");c.set(obj,key,c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_DEFAULT_RGB")?)?};
}
Ok(U)
}
