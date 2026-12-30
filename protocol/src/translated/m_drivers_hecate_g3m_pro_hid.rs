// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/hecate/g3m-pro-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_hecate_g3m_pro_hid","isConfigReport",c.func(v_isConfigReport_1,false,None,&[]));
c.define("m_drivers_hecate_g3m_pro_hid","NAME",S("HECATE G3M Pro"));
c.define("m_drivers_hecate_g3m_pro_hid","REPLY_TIMEOUT_MS",D(1200.0));
c.define("m_drivers_hecate_g3m_pro_hid","HecateG3mProHidClient",{let class=c.class("HecateG3mProHidClient",U,c.func(v_HecateG3mProHidClient_fields_130,false,None,&[]),c.func(v_HecateG3mProHidClient_constructor_6,false,None,&[]),&[(true,false,"isSupported",c.func(v_HecateG3mProHidClient_isSupported_8,false,None,&[])),
(false,true,"wired",c.func(v_HecateG3mProHidClient_wired_12,false,None,&[])),
(false,false,"open",c.func(v_HecateG3mProHidClient_open_13,false,None,&[])),
(false,false,"close",c.func(v_HecateG3mProHidClient_close_15,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_HecateG3mProHidClient_getDpiOptions_17,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_HecateG3mProHidClient_getDebounceOptions_18,false,None,&[])),
(false,false,"readStatus",c.func(v_HecateG3mProHidClient_readStatus_20,false,None,&[])),
(false,false,"setDpi",c.func(v_HecateG3mProHidClient_setDpi_36,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_HecateG3mProHidClient_setDpiStageValue_38,true,None,&[])),
(false,false,"setDpiStageColor",c.func(v_HecateG3mProHidClient_setDpiStageColor_41,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_HecateG3mProHidClient_setActiveDpiStage_44,true,None,&[])),
(false,false,"setPollingRate",c.func(v_HecateG3mProHidClient_setPollingRate_46,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_HecateG3mProHidClient_setDebounceTime_48,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_HecateG3mProHidClient_setLiftOffDistance_50,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_HecateG3mProHidClient_setAngleSnapping_52,true,None,&[])),
(false,false,"setRippleControl",c.func(v_HecateG3mProHidClient_setRippleControl_54,true,None,&[])),
(false,false,"editProfile",c.func(v_HecateG3mProHidClient_editProfile_56,false,None,&[])),
(false,false,"withSession",c.func(v_HecateG3mProHidClient_withSession_81,true,None,&[])),
(false,false,"readProfile",c.func(v_HecateG3mProHidClient_readProfile_90,true,None,&[])),
(false,false,"enqueue",c.func(v_HecateG3mProHidClient_enqueue_96,false,None,&[])),
(false,false,"openDevice",c.func(v_HecateG3mProHidClient_openDevice_101,true,None,&[])),
(false,false,"exchange",c.func(v_HecateG3mProHidClient_exchange_102,true,None,&[])),
(false,false,"readChunks",c.func(v_HecateG3mProHidClient_readChunks_120,true,None,&[]))]);class});
Ok(U)
}
// callback @ 6
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bits_4=Cell::new(U);
let v_item_5=Cell::new(U);
store(&v_bits_4,arg(args,0));
store(&v_item_5,arg(args,1));
Ok(c.add(v_bits_4.get(),D(c.num(c.get(v_item_5.get(),S("reportSize"))?)*c.num(c.get(v_item_5.get(),S("reportCount"))?))))
}
// isConfigReport @ 4
fn v_isConfigReport_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_2=Cell::new(U);
store(&v_report_2,arg(args,0));
{

return Ok({let left=B(c.eq(c.get(v_report_2.get(),S("reportId"))?,c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_REPORT_ID")?));if c.truth(left){B(c.eq(c.method(c.get(v_report_2.get(),S("items"))?,S("reduce"),&[c.func(v_callback_3,false,Some(this),&[]),D(0.0)])?,D(c.num(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_REPORT_LENGTH")?)*c.num(D(8.0)))))}else{left}});
}
Ok(U)
}
// HecateG3mProHidClient_constructor @ 15
fn v_HecateG3mProHidClient_constructor_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_7=Cell::new(U);
store(&v_device_7,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_7.get())?};
}
Ok(U)
}
// callback @ 21
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_11=Cell::new(U);
store(&v_collection_11,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_collection_11.get(),S("usagePage"))?,c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_11.get(),S("usage"))?,c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_USAGE")?))}else{left}};if c.truth(left){c.method(c.get(v_collection_11.get(),S("inputReports"))?,S("some"),&[c.load("m_drivers_hecate_g3m_pro_hid",super::m_drivers_hecate_g3m_pro_hid::init,"isConfigReport")?])?}else{left}};if c.truth(left){c.method(c.get(v_collection_11.get(),S("outputReports"))?,S("some"),&[c.load("m_drivers_hecate_g3m_pro_hid",super::m_drivers_hecate_g3m_pro_hid::init,"isConfigReport")?])?}else{left}})
}
// HecateG3mProHidClient_isSupported @ 18
fn v_HecateG3mProHidClient_isSupported_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_9=Cell::new(U);
store(&v_device_9,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_9.get(),S("vendorId"))?,c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_VENDOR_ID")?));if c.truth(left){{let left=B(c.eq(c.get(v_device_9.get(),S("productId"))?,c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_RECEIVER_ID")?));if !c.truth(left){B(c.eq(c.get(v_device_9.get(),S("productId"))?,c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_WIRED_ID")?))}else{left}}}else{left}};if c.truth(left){c.method(c.get(v_device_9.get(),S("collections"))?,S("some"),&[c.func(v_callback_10,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// HecateG3mProHidClient_wired @ 26
fn v_HecateG3mProHidClient_wired_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_WIRED_ID")?)));
}
Ok(U)
}
// callback @ 30
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("openDevice"),&[])?)
}
// HecateG3mProHidClient_open @ 29
fn v_HecateG3mProHidClient_open_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_14,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 33
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listening"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// HecateG3mProHidClient_close @ 32
fn v_HecateG3mProHidClient_close_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_16,true,Some(this),&[])])?);
}
Ok(U)
}
// HecateG3mProHidClient_getDpiOptions @ 42
fn v_HecateG3mProHidClient_getDpiOptions_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.get(this,S("dpiOptions"))?,S("slice"),&[])?);
}
Ok(U)
}
// HecateG3mProHidClient_getDebounceOptions @ 45
fn v_HecateG3mProHidClient_getDebounceOptions_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_19=Vec::new();v_v_19.extend(c.items(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_DEBOUNCE_OPTIONS")?)?);v_v_19}));
}
Ok(U)
}
// callback @ 52
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 56
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_settings_24=caps[0];
let v___30=Cell::new(U);
let v_index_31=Cell::new(U);
store(&v___30,arg(args,0));
store(&v_index_31,arg(args,1));
Ok(c.add(c.get(c.val(v_settings_24),S("dpiBase"))?,D(c.num(v_index_31.get())*c.num(c.get(c.val(v_settings_24),S("dpiStep"))?))))
}
// callback @ 49
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_current_23=Cell::new(U);
let v_settings_24=c.slot(U);
let v_batteryReply_25=Cell::new(U);
let v_battery_26=Cell::new(U);
let v_maxDpi_27=Cell::new(U);
store(&v_current_23,c.wait(c.method(this,S("readProfile"),&[])?)?);
c.assign(v_settings_24,c.call(c.load("m_hecate_index",super::m_hecate_index::init,"decodeHecateG3mProSettings")?,U,&[c.get(v_current_23.get(),S("header"))?,c.get(v_current_23.get(),S("profile"))?])?);
store(&v_batteryReply_25,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_hecate_index",super::m_hecate_index::init,"encodeHecateG3mProRead")?,U,&[c.get(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_READ_COMMAND")?,S("battery"))?,D(6.0)])?])?,S("catch"),&[c.func(v_callback_28,false,Some(this),&[])])?)?);
store(&v_battery_26,{let left=v_batteryReply_25.get();if c.truth(left){c.call(c.load("m_hecate_index",super::m_hecate_index::init,"decodeHecateG3mProBattery")?,U,&[v_batteryReply_25.get(),c.get(this,S("wired"))?])?}else{left}});
store(&v_maxDpi_27,c.add(c.get(c.val(v_settings_24),S("dpiBase"))?,D(c.num(c.method(c.global("Math"),S("floor"),&[D(c.num(D(c.num(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_MAX_DPI")?)-c.num(c.get(c.val(v_settings_24),S("dpiBase"))?)))/c.num(c.get(c.val(v_settings_24),S("dpiStep"))?))])?)*c.num(c.get(c.val(v_settings_24),S("dpiStep"))?))));
let _={let obj=this;let key=S("dpiOptions");c.set(obj,key,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(D(1.0),D(c.num(D(c.num(v_maxDpi_27.get())-c.num(c.get(c.val(v_settings_24),S("dpiBase"))?)))/c.num(c.get(c.val(v_settings_24),S("dpiStep"))?))))]),c.func(v_callback_29,false,Some(this),&[v_settings_24])])?)?};
return Ok(c.obj(&[(S("brand"),S("HECATE")),
(S("name"),c.load("m_drivers_hecate_g3m_pro_hid",super::m_drivers_hecate_g3m_pro_hid::init,"NAME")?),
(S("dpi"),c.get(c.val(v_settings_24),S("dpi"))?),
(S("activeDpiStage"),c.get(c.val(v_settings_24),S("activeDpiStage"))?),
(S("dpiStages"),c.get(c.val(v_settings_24),S("dpiStages"))?),
(S("dpiStageColors"),c.get(c.val(v_settings_24),S("dpiStageColors"))?),
(S("pollingRateHz"),c.get(c.val(v_settings_24),S("pollingRateHz"))?),
(S("supportedPollingRates"),c.list(&{let mut v_v_32=Vec::new();v_v_32.extend(c.items(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_POLLING_RATES")?)?);v_v_32})),
(S("batteryPercent"),{let left='v_opt_33: {c.get({let optional=v_battery_26.get();if optional.nil(){break 'v_opt_33 U;}optional},S("percent"))?};if left.nil(){Null}else{left}}),
(S("batteryState"),{let left='v_opt_34: {c.get({let optional=v_battery_26.get();if optional.nil(){break 'v_opt_34 U;}optional},S("state"))?};if left.nil(){S("Unknown")}else{left}}),
(S("activeProfile"),Null),
(S("connectionType"),{if c.truth(c.get(this,S("wired"))?){S("Wired")}else{S("Wireless")}}),
(S("connectionDetail"),{if c.truth(c.get(this,S("wired"))?){S("USB-C")}else{S("2.4 GHz receiver")}}),
(S("debounceMs"),c.get(c.val(v_settings_24),S("debounceMs"))?),
(S("angleSnapping"),c.get(c.val(v_settings_24),S("angleSnapping"))?),
(S("rippleControl"),c.get(c.val(v_settings_24),S("rippleControl"))?),
(S("liftOffDistance"),c.get(c.val(v_settings_24),S("liftOffDistance"))?),
(S("supportedLiftOffDistances"),c.list(&{let mut v_v_35=Vec::new();v_v_35.extend(c.items(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_LIFT_OPTIONS")?)?);v_v_35})),
(S("firmware"),c.list(&[])),
(S("ui"),c.obj(&[(S("family"),S("hecate-g3m-pro")),
(S("defaultDisplayName"),c.load("m_drivers_hecate_g3m_pro_hid",super::m_drivers_hecate_g3m_pro_hid::init,"NAME")?),
(S("showAdvancedSection"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideSingleDpi"),B(true)),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.get(c.get(c.val(v_settings_24),S("dpiStages"))?,S("length"))?),
(S("minDpi"),c.get(c.val(v_settings_24),S("dpiBase"))?),
(S("maxDpi"),v_maxDpi_27.get()),
(S("stepDpi"),c.get(c.val(v_settings_24),S("dpiStep"))?)]))]))]));
}
Ok(U)
}
// callback @ 49
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("withSession"),&[c.func(v_callback_22,true,Some(this),&[])])?)
}
// HecateG3mProHidClient_readStatus @ 48
fn v_HecateG3mProHidClient_readStatus_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_21,false,Some(this),&[])])?);
}
Ok(U)
}
// HecateG3mProHidClient_setDpi @ 95
fn v_HecateG3mProHidClient_setDpi_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_37=Cell::new(U);
store(&v_dpi_37,arg(args,0));
{

return Ok(c.get(c.wait(c.method(this,S("editProfile"),&[c.obj(&[(S("kind"),S("dpi")),
(S("dpi"),v_dpi_37.get())])])?)?,S("dpi"))?);
}
Ok(U)
}
// HecateG3mProHidClient_setDpiStageValue @ 98
fn v_HecateG3mProHidClient_setDpiStageValue_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_39=Cell::new(U);
let v_dpi_40=Cell::new(U);
store(&v_stage_39,arg(args,0));
store(&v_dpi_40,arg(args,1));
{

return Ok(c.get(c.get(c.wait(c.method(this,S("editProfile"),&[c.obj(&[(S("kind"),S("dpi")),
(S("stage"),v_stage_39.get()),
(S("dpi"),v_dpi_40.get())])])?)?,S("dpiStages"))?,v_stage_39.get())?);
}
Ok(U)
}
// HecateG3mProHidClient_setDpiStageColor @ 101
fn v_HecateG3mProHidClient_setDpiStageColor_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_42=Cell::new(U);
let v_color_43=Cell::new(U);
store(&v_stage_42,arg(args,0));
store(&v_color_43,arg(args,1));
{

return Ok(c.get(c.get(c.wait(c.method(this,S("editProfile"),&[c.obj(&[(S("kind"),S("color")),
(S("stage"),v_stage_42.get()),
(S("color"),v_color_43.get())])])?)?,S("dpiStageColors"))?,v_stage_42.get())?);
}
Ok(U)
}
// HecateG3mProHidClient_setActiveDpiStage @ 104
fn v_HecateG3mProHidClient_setActiveDpiStage_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_45=Cell::new(U);
store(&v_stage_45,arg(args,0));
{

return Ok(c.get(c.wait(c.method(this,S("editProfile"),&[c.obj(&[(S("kind"),S("stage")),
(S("stage"),v_stage_45.get())])])?)?,S("activeDpiStage"))?);
}
Ok(U)
}
// HecateG3mProHidClient_setPollingRate @ 107
fn v_HecateG3mProHidClient_setPollingRate_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_47=Cell::new(U);
store(&v_rate_47,arg(args,0));
{

return Ok(c.get(c.wait(c.method(this,S("editProfile"),&[c.obj(&[(S("kind"),S("rate")),
(S("rate"),v_rate_47.get())])])?)?,S("pollingRateHz"))?);
}
Ok(U)
}
// HecateG3mProHidClient_setDebounceTime @ 110
fn v_HecateG3mProHidClient_setDebounceTime_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_49=Cell::new(U);
store(&v_milliseconds_49,arg(args,0));
{

let _=c.wait(c.method(this,S("editProfile"),&[c.obj(&[(S("kind"),S("debounce")),
(S("milliseconds"),v_milliseconds_49.get())])])?)?;
}
Ok(U)
}
// HecateG3mProHidClient_setLiftOffDistance @ 113
fn v_HecateG3mProHidClient_setLiftOffDistance_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_51=Cell::new(U);
store(&v_level_51,arg(args,0));
{

let _=c.wait(c.method(this,S("editProfile"),&[c.obj(&[(S("kind"),S("lift")),
(S("level"),v_level_51.get())])])?)?;
}
Ok(U)
}
// HecateG3mProHidClient_setAngleSnapping @ 116
fn v_HecateG3mProHidClient_setAngleSnapping_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_53=Cell::new(U);
store(&v_enabled_53,arg(args,0));
{

let _=c.wait(c.method(this,S("editProfile"),&[c.obj(&[(S("kind"),S("angle")),
(S("enabled"),v_enabled_53.get())])])?)?;
}
Ok(U)
}
// HecateG3mProHidClient_setRippleControl @ 119
fn v_HecateG3mProHidClient_setRippleControl_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_55=Cell::new(U);
store(&v_enabled_55,arg(args,0));
{

let _=c.wait(c.method(this,S("editProfile"),&[c.obj(&[(S("kind"),S("ripple")),
(S("enabled"),v_enabled_55.get())])])?)?;
}
Ok(U)
}
// callback @ 128
fn v_callback_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_63=caps[0];
let v_byte_72=Cell::new(U);
let v_position_73=Cell::new(U);
store(&v_byte_72,arg(args,0));
store(&v_position_73,arg(args,1));
Ok(B(c.eq(v_byte_72.get(),c.get(c.val(v_profile_63),v_position_73.get())?)))
}
// callback @ 124
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_edit_57=caps[0];


{
let v_header_62=Cell::new(U);
let v_profile_63=c.slot(U);
let v_index_64=Cell::new(U);
let v_chunkLength_65=Cell::new(U);
let v_current_66=Cell::new(U);
let v_updated_67=Cell::new(U);
let v_runtime_68=Cell::new(U);
let v_v_69=c.wait(c.method(this,S("readProfile"),&[])?)?;store(&v_header_62,c.get(v_v_69,S("header"))?);c.assign(v_profile_63,c.get(v_v_69,S("profile"))?);store(&v_index_64,c.get(v_v_69,S("index"))?);store(&v_chunkLength_65,c.get(v_v_69,S("chunkLength"))?);
store(&v_current_66,c.call(c.load("m_hecate_index",super::m_hecate_index::init,"decodeHecateG3mProSettings")?,U,&[v_header_62.get(),c.val(v_profile_63)])?);
let v_v_70=c.call(c.load("m_hecate_index",super::m_hecate_index::init,"editHecateG3mProProfile")?,U,&[c.val(v_profile_63),v_current_66.get(),c.val(v_edit_57)])?;store(&v_updated_67,c.get(v_v_70,S("profile"))?);store(&v_runtime_68,c.get(v_v_70,S("runtime"))?);
if c.truth(c.method(v_updated_67.get(),S("every"),&[c.func(v_callback_71,false,Some(this),&[v_profile_63])])?){return Ok(c.obj(&[(S("unchanged"),B(true)),
(S("current"),v_current_66.get())]));}
if c.truth(v_runtime_68.get()){{

let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_hecate_index",super::m_hecate_index::init,"encodeHecateG3mProWrite")?,U,&[c.get(v_runtime_68.get(),S("command"))?,c.method(c.global("Uint8Array"),S("of"),&[c.get(v_runtime_68.get(),S("value"))?])?])?])?)?;
}}
{let v_start_75=Cell::new(U);store(&v_start_75,D(0.0));'v_loop_74: while c.truth(B(c.cmp(v_start_75.get(),c.get(v_updated_67.get(),S("length"))?)<0.0)){c.step()?;'v_loop_74_next: {{
let v_chunk_76=Cell::new(U);
store(&v_chunk_76,c.method(v_updated_67.get(),S("subarray"),&[v_start_75.get(),c.add(v_start_75.get(),v_chunkLength_65.get())])?);
let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_hecate_index",super::m_hecate_index::init,"encodeHecateG3mProWrite")?,U,&[c.get(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_WRITE_COMMAND")?,S("profile"))?,v_chunk_76.get(),c.add(D(c.num(v_index_64.get())*c.num(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_PROFILE_STRIDE")?)),v_start_75.get())])?])?)?;
}}let _={let old=v_start_75.get();let new=c.add(old,v_chunkLength_65.get());store(&v_start_75,new);new};}}
return Ok(c.obj(&[(S("unchanged"),B(false)),
(S("index"),v_index_64.get()),
(S("profile"),v_updated_67.get())]));
}
Ok(U)
}
// callback @ 141
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readProfile"),&[])?)
}
// callback @ 143
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_update_59=caps[0];
let v_byte_79=Cell::new(U);
let v_position_80=Cell::new(U);
store(&v_byte_79,arg(args,0));
store(&v_position_80,arg(args,1));
Ok(B(c.eq(v_byte_79.get(),c.get(c.get(c.val(v_update_59),S("profile"))?,v_position_80.get())?)))
}
// callback @ 123
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_edit_57=caps[0];


{
let v_update_59=c.slot(U);
let v_confirmed_60=Cell::new(U);
c.assign(v_update_59,c.wait(c.method(this,S("withSession"),&[c.func(v_callback_61,true,Some(this),&[v_edit_57])])?)?);
if c.truth(c.get(c.val(v_update_59),S("unchanged"))?){return Ok(c.get(c.val(v_update_59),S("current"))?);}
store(&v_confirmed_60,c.wait(c.method(this,S("withSession"),&[c.func(v_callback_77,false,Some(this),&[])])?)?);
if c.truth({let left=B(!c.eq(c.get(v_confirmed_60.get(),S("index"))?,c.get(c.val(v_update_59),S("index"))?));if !c.truth(left){B(!c.truth(c.method(c.get(v_confirmed_60.get(),S("profile"))?,S("every"),&[c.func(v_callback_78,false,Some(this),&[v_update_59])])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The G3M Pro settings did not match the requested change on read-back.")])?);
}}
return Ok(c.call(c.load("m_hecate_index",super::m_hecate_index::init,"decodeHecateG3mProSettings")?,U,&[c.get(v_confirmed_60.get(),S("header"))?,c.get(v_confirmed_60.get(),S("profile"))?])?);
}
Ok(U)
}
// HecateG3mProHidClient_editProfile @ 122
fn v_HecateG3mProHidClient_editProfile_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_edit_57=c.slot(U);
c.assign(v_edit_57,arg(args,0));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_58,true,Some(this),&[v_edit_57])])?);
}
Ok(U)
}
// callback @ 165
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_87=Cell::new(U);
store(&v_resolve_87,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_87.get(),D(10.0)])?)
}
// callback @ 166
fn v_callback_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_completed_83=caps[0];
let v_error_89=Cell::new(U);
store(&v_error_89,arg(args,0));
{

if c.truth(c.val(v_completed_83)){return Err(v_error_89.get());}
}
Ok(U)
}
// HecateG3mProHidClient_withSession @ 149
fn v_HecateG3mProHidClient_withSession_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_82=Cell::new(U);
store(&v_operation_82,arg(args,0));
{
let v_completed_83=c.slot(U);
let _=c.wait(c.method(this,S("openDevice"),&[])?)?;
if c.truth(B(!c.truth(c.get(this,S("wired"))?))){{
let v_online_84=Cell::new(U);
store(&v_online_84,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_hecate_index",super::m_hecate_index::init,"encodeHecateG3mProRead")?,U,&[c.get(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_READ_COMMAND")?,S("online"))?])?])?)?);
if c.truth(B(!c.eq(c.get(v_online_84.get(),D(0.0))?,D(255.0)))){return Err(c.new_(c.global("Error"),&[S("Wake the G3M Pro and try again.")])?);}
}}
let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_hecate_index",super::m_hecate_index::init,"encodeHecateG3mProRead")?,U,&[c.get(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_READ_COMMAND")?,S("begin"))?])?])?)?;
c.assign(v_completed_83,B(false));
{let result=(||->Result<Flow,V>{{
let v_result_85=Cell::new(U);
store(&v_result_85,c.wait(c.call(v_operation_82.get(),U,&[])?)?);
let _={c.assign(v_completed_83,B(true))};
return Ok(Flow::Return(v_result_85.get()));
}Ok(Flow::Next)})();{

let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_86,false,Some(this),&[])])?)?;
let _=c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_hecate_index",super::m_hecate_index::init,"encodeHecateG3mProRead")?,U,&[c.get(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_READ_COMMAND")?,S("end"))?])?])?,S("catch"),&[c.func(v_callback_88,false,Some(this),&[v_completed_83])])?)?;
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// HecateG3mProHidClient_readProfile @ 172
fn v_HecateG3mProHidClient_readProfile_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_header_91=Cell::new(U);
let v_chunkLength_92=Cell::new(U);
let v_index_93=Cell::new(U);
let v_profile_94=Cell::new(U);
store(&v_header_91,c.wait(c.method(this,S("readChunks"),&[c.get(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_READ_COMMAND")?,S("header"))?,c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_HEADER_LENGTH")?,D(0.0),c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_HEADER_CHUNK")?])?)?);
store(&v_chunkLength_92,c.call(c.load("m_hecate_index",super::m_hecate_index::init,"readHecateG3mProChunkLength")?,U,&[v_header_91.get()])?);
let v_v_95=c.wait(c.method(this,S("readChunks"),&[c.get(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_READ_COMMAND")?,S("profile"))?,D(1.0),D(0.0),v_chunkLength_92.get()])?)?;store(&v_index_93,c.get(v_v_95,D(0.0))?);
store(&v_profile_94,c.wait(c.method(this,S("readChunks"),&[c.get(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_READ_COMMAND")?,S("profile"))?,c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_PROFILE_LENGTH")?,D(c.num(v_index_93.get())*c.num(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_PROFILE_STRIDE")?)),v_chunkLength_92.get()])?)?);
return Ok(c.obj(&[(S("header"),v_header_91.get()),
(S("index"),v_index_93.get()),
(S("profile"),v_profile_94.get()),
(S("chunkLength"),v_chunkLength_92.get())]));
}
Ok(U)
}
// callback @ 181
fn v_callback_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 181
fn v_callback_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// HecateG3mProHidClient_enqueue @ 179
fn v_HecateG3mProHidClient_enqueue_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_97=Cell::new(U);
store(&v_operation_97,arg(args,0));
{
let v_result_98=Cell::new(U);
store(&v_result_98,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_97.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_98.get(),S("then"),&[c.func(v_callback_99,false,Some(this),&[]),c.func(v_callback_100,false,Some(this),&[])])?)?};
return Ok(v_result_98.get());
}
Ok(U)
}
// HecateG3mProHidClient_openDevice @ 184
fn v_HecateG3mProHidClient_openDevice_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.method(c.load("m_drivers_hecate_g3m_pro_hid",super::m_drivers_hecate_g3m_pro_hid::init,"HecateG3mProHidClient")?,S("isSupported"),&[c.get(this,S("device"))?])?))){{

return Err(c.new_(c.global("Error"),&[S("The G3M Pro configuration interface is unavailable.")])?);
}}
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listening"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// callback @ 202
fn v_callback_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_103=caps[0];
let v_resolve_108=caps[1];
let v_reject_109=caps[2];
let v_report_111=Cell::new(U);
store(&v_report_111,arg(args,0));
{

{let result=match (||->Result<Flow,V>{{
let v_data_112=Cell::new(U);
store(&v_data_112,c.call(c.load("m_hecate_index",super::m_hecate_index::init,"decodeHecateG3mProReply")?,U,&[v_report_111.get(),c.val(v_request_103)])?);
if c.truth(v_data_112.get()){let _=c.call(c.val(v_resolve_108),U,&[v_data_112.get()])?;}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_113=Cell::new(U);store(&v_error_113,caught);{

let _=c.call(c.val(v_reject_109),U,&[v_error_113.get()])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 201
fn v_callback_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_103=caps[0];
let v_resolve_108=c.slot(U);
let v_reject_109=c.slot(U);
c.assign(v_resolve_108,arg(args,0));
c.assign(v_reject_109,arg(args,1));
{

let _={let obj=this;let key=S("pendingReply");c.set(obj,key,c.func(v_callback_110,false,Some(this),&[v_request_103,v_resolve_108,v_reject_109]))?};
}
Ok(U)
}
// callback @ 214
fn v_callback_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reject_116=caps[0];


Ok(c.call(c.val(v_reject_116),U,&[c.new_(c.global("Error"),&[S("The G3M Pro did not answer. Check the connection and wake the mouse.")])?])?)
}
// callback @ 213
fn v_callback_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_104=caps[0];
let v___115=Cell::new(U);
let v_reject_116=c.slot(U);
store(&v___115,arg(args,0));
c.assign(v_reject_116,arg(args,1));
{

let _={c.assign(v_timer_104,c.call(c.global("setTimeout"),U,&[c.func(v_callback_117,false,Some(this),&[v_reject_116]),c.load("m_drivers_hecate_g3m_pro_hid",super::m_drivers_hecate_g3m_pro_hid::init,"REPLY_TIMEOUT_MS")?])?)};
}
Ok(U)
}
// HecateG3mProHidClient_exchange @ 199
fn v_HecateG3mProHidClient_exchange_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_103=c.slot(U);
c.assign(v_request_103,arg(args,0));
{
let v_timer_104=c.slot(U);
let v_reply_105=Cell::new(U);
let v_timeout_106=Cell::new(U);
c.assign(v_timer_104,U);
store(&v_reply_105,c.new_(c.global("Promise"),&[c.func(v_callback_107,false,Some(this),&[v_request_103])])?);
store(&v_timeout_106,c.new_(c.global("Promise"),&[c.func(v_callback_114,false,Some(this),&[v_timer_104])])?);
{let result=(||->Result<Flow,V>{{
let v_data_118=Cell::new(U);
let v_v_119=c.wait(c.method(c.global("Promise"),S("race"),&[c.list(&[c.method(c.global("Promise"),S("all"),&[c.list(&[c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_REPORT_ID")?,c.val(v_request_103)])?,v_reply_105.get()])])?,v_timeout_106.get()])])?)?;store(&v_data_118,c.get(v_v_119,D(1.0))?);
return Ok(Flow::Return(v_data_118.get()));
}Ok(Flow::Next)})();{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_104)])?;
let _={let obj=this;let key=S("pendingReply");c.set(obj,key,Null)?};
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// HecateG3mProHidClient_readChunks @ 228
fn v_HecateG3mProHidClient_readChunks_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_121=Cell::new(U);
let v_length_122=Cell::new(U);
let v_offset_123=Cell::new(U);
let v_chunkLength_124=Cell::new(U);
store(&v_command_121,arg(args,0));
store(&v_length_122,arg(args,1));
store(&v_offset_123,arg(args,2));
store(&v_chunkLength_124,arg(args,3));
{
let v_result_125=Cell::new(U);
store(&v_result_125,c.new_(c.global("Uint8Array"),&[v_length_122.get()])?);
{let v_start_127=Cell::new(U);store(&v_start_127,D(0.0));'v_loop_126: while c.truth(B(c.cmp(v_start_127.get(),v_length_122.get())<0.0)){c.step()?;'v_loop_126_next: {{
let v_size_128=Cell::new(U);
let v_chunk_129=Cell::new(U);
store(&v_size_128,c.method(c.global("Math"),S("min"),&[v_chunkLength_124.get(),D(c.num(v_length_122.get())-c.num(v_start_127.get()))])?);
store(&v_chunk_129,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_hecate_index",super::m_hecate_index::init,"encodeHecateG3mProRead")?,U,&[v_command_121.get(),v_size_128.get(),c.add(v_offset_123.get(),v_start_127.get())])?])?)?);
let _=c.method(v_result_125.get(),S("set"),&[c.method(v_chunk_129.get(),S("subarray"),&[D(0.0),v_size_128.get()])?,v_start_127.get()])?;
}}let _={let old=v_start_127.get();let new=c.add(old,v_chunkLength_124.get());store(&v_start_127,new);new};}}
return Ok(v_result_125.get());
}
Ok(U)
}
// callback @ 195
fn v_callback_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_132=Cell::new(U);
store(&v_event_132,arg(args,0));
{

if c.truth(B(c.eq(c.get(v_event_132.get(),S("reportId"))?,c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_REPORT_ID")?))){let _='v_opt_133: {{let recv=this;let meth={let optional=c.get(recv,S("pendingReply"))?;if optional.nil(){break 'v_opt_133 U;}optional};c.call(meth,recv,&[c.get(v_event_132.get(),S("data"))?])?}};}
}
Ok(U)
}
// HecateG3mProHidClient_fields @ 0
fn v_HecateG3mProHidClient_fields_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("pendingReply");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("dpiOptions");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_131,false,Some(this),&[]))?};
}
Ok(U)
}
