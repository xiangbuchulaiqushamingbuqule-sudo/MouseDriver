// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/mchose/v3-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_mchose_v3_hid","REPLY_TIMEOUT_MS",D(1500.0));
c.define("m_drivers_mchose_v3_hid","READ_ATTEMPTS",D(3.0));
c.define("m_drivers_mchose_v3_hid","BUSY_ATTEMPTS",D(2.0));
c.define("m_drivers_mchose_v3_hid","BUSY_RETRY_MS",D(30.0));
c.define("m_drivers_mchose_v3_hid","VERSION_TARGET_MOUSE",D(0.0));
c.define("m_drivers_mchose_v3_hid","DPI_AXIS_X",D(0.0));
c.define("m_drivers_mchose_v3_hid","WRITE_SETTLE_MS",D(400.0));
c.define("m_drivers_mchose_v3_hid","delay",c.func(v_callback_1,false,Some(this),&[]));
c.define("m_drivers_mchose_v3_hid","LINK_PRODUCT_IDS",c.method(c.global("Object"),S("values"),&[c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_LINK_PRODUCT_IDS")?])?);
c.define("m_drivers_mchose_v3_hid","MchoseV3HidClient",{let class=c.class("MchoseV3HidClient",U,c.func(v_MchoseV3HidClient_fields_225,false,None,&[]),c.func(v_MchoseV3HidClient_constructor_5,false,None,&[]),&[(true,false,"isSupported",c.func(v_MchoseV3HidClient_isSupported_7,false,None,&[])),
(false,false,"open",c.func(v_MchoseV3HidClient_open_12,true,None,&[])),
(false,false,"close",c.func(v_MchoseV3HidClient_close_13,true,None,&[])),
(false,false,"startNotifications",c.func(v_MchoseV3HidClient_startNotifications_14,true,None,&[])),
(false,false,"displayName",c.func(v_MchoseV3HidClient_displayName_15,false,None,&[])),
(false,false,"isWired",c.func(v_MchoseV3HidClient_isWired_17,false,None,&[])),
(false,false,"request",c.func(v_MchoseV3HidClient_request_18,false,None,&[])),
(false,false,"attempt",c.func(v_MchoseV3HidClient_attempt_32,false,None,&[])),
(false,false,"readDeviceInfo",c.func(v_MchoseV3HidClient_readDeviceInfo_48,true,None,&[])),
(false,false,"readSettings",c.func(v_MchoseV3HidClient_readSettings_50,true,None,&[])),
(false,false,"readVersion",c.func(v_MchoseV3HidClient_readVersion_52,true,None,&[])),
(false,false,"readLiftOffIndex",c.func(v_MchoseV3HidClient_readLiftOffIndex_56,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_MchoseV3HidClient_getDpiOptions_61,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_MchoseV3HidClient_getSleepOptions_62,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_MchoseV3HidClient_getDebounceMaxMs_64,false,None,&[])),
(false,false,"write",c.func(v_MchoseV3HidClient_write_65,true,None,&[])),
(false,false,"resolveProduct",c.func(v_MchoseV3HidClient_resolveProduct_73,true,None,&[])),
(false,false,"updateSettings",c.func(v_MchoseV3HidClient_updateSettings_77,true,None,&[])),
(false,false,"setPollingRate",c.func(v_MchoseV3HidClient_setPollingRate_84,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_MchoseV3HidClient_setSleepTimeout_94,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_MchoseV3HidClient_setDebounceTime_100,true,None,&[])),
(false,false,"setAngleTuning",c.func(v_MchoseV3HidClient_setAngleTuning_105,true,None,&[])),
(false,false,"setProfile",c.func(v_MchoseV3HidClient_setProfile_110,true,None,&[])),
(false,false,"setPowerMode",c.func(v_MchoseV3HidClient_setPowerMode_116,true,None,&[])),
(false,false,"setSensor",c.func(v_MchoseV3HidClient_setSensor_120,false,None,&[])),
(false,false,"setProcessing",c.func(v_MchoseV3HidClient_setProcessing_124,true,None,&[])),
(false,false,"setMotionSync",c.func(v_MchoseV3HidClient_setMotionSync_128,false,None,&[])),
(false,false,"setAngleSnapping",c.func(v_MchoseV3HidClient_setAngleSnapping_130,false,None,&[])),
(false,false,"setRippleControl",c.func(v_MchoseV3HidClient_setRippleControl_132,false,None,&[])),
(false,false,"setGlassMode",c.func(v_MchoseV3HidClient_setGlassMode_134,false,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_MchoseV3HidClient_setLiftOffDistance_136,true,None,&[])),
(false,false,"readDpiTable",c.func(v_MchoseV3HidClient_readDpiTable_143,true,None,&[])),
(false,false,"updateDpiTable",c.func(v_MchoseV3HidClient_updateDpiTable_147,true,None,&[])),
(false,false,"setDpi",c.func(v_MchoseV3HidClient_setDpi_156,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_MchoseV3HidClient_setDpiStageValue_163,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_MchoseV3HidClient_setActiveDpiStage_171,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_MchoseV3HidClient_setDpiStageCount_176,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_MchoseV3HidClient_setButtonMapping_181,true,None,&[])),
(false,false,"readStatus",c.func(v_MchoseV3HidClient_readStatus_193,true,None,&[]))]);class});
Ok(U)
}
// callback @ 66
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_2=caps[0];
let v_resolve_4=Cell::new(U);
store(&v_resolve_4,arg(args,0));
{

let _=c.call(c.global("setTimeout"),U,&[v_resolve_4.get(),c.val(v_ms_2)])?;
}
Ok(U)
}
// callback @ 66
fn v_callback_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_2=c.slot(U);
c.assign(v_ms_2,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_3,false,Some(this),&[v_ms_2])])?)
}
// MchoseV3HidClient_constructor @ 88
fn v_MchoseV3HidClient_constructor_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_6=Cell::new(U);
store(&v_device_6,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_6.get())?};
}
Ok(U)
}
// callback @ 92
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_search_9=caps[0];
let v_collection_11=Cell::new(U);
store(&v_collection_11,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_11.get(),S("usagePage"))?,c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_11.get(),S("usage"))?,c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_USAGE")?))}else{left}};if !c.truth(left){c.method(c.get(v_collection_11.get(),S("children"))?,S("some"),&[c.val(v_search_9)])?}else{left}})
}
// MchoseV3HidClient_isSupported @ 91
fn v_MchoseV3HidClient_isSupported_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_8=Cell::new(U);
store(&v_device_8,arg(args,0));
{
let v_search_9=c.slot(U);
c.assign(v_search_9,c.func(v_callback_10,false,Some(this),&[v_search_9]));
return Ok({let left={let left=B(c.eq(c.get(v_device_8.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("mchose"))?));if c.truth(left){c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3IsProductId")?,U,&[c.get(v_device_8.get(),S("productId"))?])?}else{left}};if c.truth(left){c.method(c.get(v_device_8.get(),S("collections"))?,S("some"),&[c.val(v_search_9)])?}else{left}});
}
Ok(U)
}
// MchoseV3HidClient_open @ 100
fn v_MchoseV3HidClient_open_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// MchoseV3HidClient_close @ 104
fn v_MchoseV3HidClient_close_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// MchoseV3HidClient_startNotifications @ 109
fn v_MchoseV3HidClient_startNotifications_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// MchoseV3HidClient_displayName @ 112
fn v_MchoseV3HidClient_displayName_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_16: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_16 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){S("MCHOSE")}else{left}});
}
Ok(U)
}
// MchoseV3HidClient_isWired @ 116
fn v_MchoseV3HidClient_isWired_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(!c.truth(c.method(c.load("m_drivers_mchose_v3_hid",super::m_drivers_mchose_v3_hid::init,"LINK_PRODUCT_IDS")?,S("includes"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?)));
}
Ok(U)
}
// callback @ 127
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_19=caps[0];
let v_data_20=caps[1];


{
let v_body_25=Cell::new(U);
let v_busy_26=Cell::new(U);
let v_heardAnything_27=Cell::new(U);
if c.truth(c.get(this,S("unresponsive"))?){return Ok(Null);}
store(&v_body_25,c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3Encode")?,U,&[c.val(v_command_19),c.val(v_data_20)])?);
store(&v_busy_26,D(0.0));
store(&v_heardAnything_27,B(false));
{let v_attempt_29=Cell::new(U);store(&v_attempt_29,D(0.0));'v_loop_28: while c.truth(B(c.cmp(v_attempt_29.get(),c.load("m_drivers_mchose_v3_hid",super::m_drivers_mchose_v3_hid::init,"READ_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_28_next: {{
let v_reply_30=Cell::new(U);
store(&v_reply_30,c.wait(c.method(this,S("attempt"),&[c.val(v_command_19),v_body_25.get()])?)?);
if c.truth(B(c.eq(c.get(v_reply_30.get(),S("kind"))?,S("payload")))){return Ok(c.get(v_reply_30.get(),S("payload"))?);}
if c.truth(B(!c.eq(c.get(v_reply_30.get(),S("kind"))?,S("timeout")))){let _={store(&v_heardAnything_27,B(true))};}
if c.truth(B(c.eq(c.get(v_reply_30.get(),S("kind"))?,S("rejected")))){return Ok(Null);}
if c.truth(B(c.eq(c.get(v_reply_30.get(),S("kind"))?,S("busy")))){{

let _={let old=v_busy_26.get();let new=c.add(old,D(1.0));store(&v_busy_26,new);new};
let _={let obj=this;let key=S("linkBusy");c.set(obj,key,B(true))?};
if c.truth(B(c.cmp(v_busy_26.get(),c.load("m_drivers_mchose_v3_hid",super::m_drivers_mchose_v3_hid::init,"BUSY_ATTEMPTS")?)>=0.0)){return Ok(Null);}
let _=c.wait(c.call(c.load("m_drivers_mchose_v3_hid",super::m_drivers_mchose_v3_hid::init,"delay")?,U,&[c.load("m_drivers_mchose_v3_hid",super::m_drivers_mchose_v3_hid::init,"BUSY_RETRY_MS")?])?)?;
let _={let old=v_attempt_29.get();let new=D(c.num(old)-c.num(D(1.0)));store(&v_attempt_29,new);new};
}}
}}let _={let old=v_attempt_29.get();let new=c.add(old,D(1.0));store(&v_attempt_29,new);new};}}
if c.truth(B(!c.truth(v_heardAnything_27.get()))){let _={let obj=this;let key=S("unresponsive");c.set(obj,key,B(true))?};}
return Ok(Null);
}
Ok(U)
}
// callback @ 161
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// MchoseV3HidClient_request @ 126
fn v_MchoseV3HidClient_request_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_19=c.slot(U);
let v_data_20=c.slot(U);
c.assign(v_command_19,arg(args,0));
let v_v_21=arg(args,1);c.assign(v_data_20,if v_v_21.undef(){c.list(&[])}else{v_v_21});
{
let v_run_22=Cell::new(U);
let v_next_23=Cell::new(U);
store(&v_run_22,c.func(v_callback_24,true,Some(this),&[v_command_19,v_data_20]));
store(&v_next_23,c.method(c.get(this,S("queue"))?,S("then"),&[v_run_22.get(),v_run_22.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_next_23.get(),S("catch"),&[c.func(v_callback_31,false,Some(this),&[])])?)?};
return Ok(v_next_23.get());
}
Ok(U)
}
// callback @ 167
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_39=caps[0];
let v_listener_38=caps[1];
let v_resolve_36=caps[2];
let v_reply_41=Cell::new(U);
store(&v_reply_41,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_39)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_38)])?;
let _=c.call(c.val(v_resolve_36),U,&[v_reply_41.get()])?;
}
Ok(U)
}
// callback @ 172
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_33=caps[0];
let v_finish_37=caps[1];
let v_event_43=Cell::new(U);
store(&v_event_43,arg(args,0));
{
let v_frame_44=Cell::new(U);
let v_payload_45=Cell::new(U);
store(&v_frame_44,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_43.get(),S("data"))?,S("buffer"))?])?);
store(&v_payload_45,c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3Payload")?,U,&[v_frame_44.get(),c.val(v_command_33)])?);
if c.truth(v_payload_45.get()){{

let _=c.call(c.val(v_finish_37),U,&[{if c.truth(c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3IsBusy")?,U,&[v_payload_45.get()])?){c.obj(&[(S("kind"),S("busy"))])}else{c.obj(&[(S("kind"),S("payload")),
(S("payload"),v_payload_45.get())])}}])?;
return Ok(U);
}}
if c.truth(c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3IsRejection")?,U,&[v_frame_44.get()])?){let _=c.call(c.val(v_finish_37),U,&[c.obj(&[(S("kind"),S("rejected"))])])?;}
}
Ok(U)
}
// callback @ 183
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_37=caps[0];


{

let _=c.call(c.val(v_finish_37),U,&[c.obj(&[(S("kind"),S("timeout"))])])?;
}
Ok(U)
}
// callback @ 186
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_37=caps[0];


{

let _=c.call(c.val(v_finish_37),U,&[c.obj(&[(S("kind"),S("timeout"))])])?;
}
Ok(U)
}
// callback @ 166
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_33=caps[0];
let v_body_34=caps[1];
let v_resolve_36=c.slot(U);
c.assign(v_resolve_36,arg(args,0));
{
let v_finish_37=c.slot(U);
let v_listener_38=c.slot(U);
let v_timer_39=c.slot(U);
c.assign(v_finish_37,c.func(v_callback_40,false,Some(this),&[v_timer_39,v_listener_38,v_resolve_36]));
c.assign(v_listener_38,c.func(v_callback_42,false,Some(this),&[v_command_33,v_finish_37]));
c.assign(v_timer_39,c.call(c.global("setTimeout"),U,&[c.func(v_callback_46,false,Some(this),&[v_finish_37]),c.load("m_drivers_mchose_v3_hid",super::m_drivers_mchose_v3_hid::init,"REPLY_TIMEOUT_MS")?])?);
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.val(v_listener_38)])?;
let _=c.method(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_REPORT_ID")?,c.val(v_body_34)])?,S("catch"),&[c.func(v_callback_47,false,Some(this),&[v_finish_37])])?;
}
Ok(U)
}
// MchoseV3HidClient_attempt @ 165
fn v_MchoseV3HidClient_attempt_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_33=c.slot(U);
let v_body_34=c.slot(U);
c.assign(v_command_33,arg(args,0));
c.assign(v_body_34,arg(args,1));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_35,false,Some(this),&[v_command_33,v_body_34])])?);
}
Ok(U)
}
// MchoseV3HidClient_readDeviceInfo @ 189
fn v_MchoseV3HidClient_readDeviceInfo_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_49=Cell::new(U);
store(&v_payload_49,c.wait(c.method(this,S("request"),&[c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_COMMAND")?,S("readDeviceInfo"))?])?)?);
return Ok({if c.truth(v_payload_49.get()){c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3DecodeDeviceInfo")?,U,&[v_payload_49.get()])?}else{Null}});
}
Ok(U)
}
// MchoseV3HidClient_readSettings @ 193
fn v_MchoseV3HidClient_readSettings_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_51=Cell::new(U);
store(&v_payload_51,c.wait(c.method(this,S("request"),&[c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_COMMAND")?,S("readSettings"))?])?)?);
return Ok({if c.truth(v_payload_51.get()){c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3DecodeSettings")?,U,&[v_payload_51.get()])?}else{Null}});
}
Ok(U)
}
// MchoseV3HidClient_readVersion @ 202
fn v_MchoseV3HidClient_readVersion_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_53=Cell::new(U);
let v_raw_54=Cell::new(U);
let v_trimmed_55=Cell::new(U);
store(&v_payload_53,c.wait(c.method(this,S("request"),&[c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_COMMAND")?,S("readVersion"))?,c.list(&[c.load("m_drivers_mchose_v3_hid",super::m_drivers_mchose_v3_hid::init,"VERSION_TARGET_MOUSE")?])])?)?);
if c.truth({let left=B(!c.truth(v_payload_53.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_53.get(),S("length"))?,D(2.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_raw_54,c.add(c.concat(&[S(""),c.method(c.method({let left=c.get(v_payload_53.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]),c.concat(&[S(""),c.method(c.method({let left=c.get(v_payload_53.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")])));
store(&v_trimmed_55,c.method(v_raw_54.get(),S("replace"),&[c.pattern("^0+",""),S("")])?);
return Ok({if c.truth(v_trimmed_55.get()){v_trimmed_55.get()}else{Null}});
}
Ok(U)
}
// MchoseV3HidClient_readLiftOffIndex @ 216
fn v_MchoseV3HidClient_readLiftOffIndex_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_product_57=Cell::new(U);
let v_settings_58=Cell::new(U);
store(&v_product_57,arg(args,0));
store(&v_settings_58,arg(args,1));
{
let v_payload_59=Cell::new(U);
if c.truth(B(!c.truth('v_opt_60: {c.get({let optional=v_product_57.get();if optional.nil(){break 'v_opt_60 U;}optional},S("liftOffCommand"))?}))){return Ok(c.get(c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3DecodeSensor")?,U,&[c.get(v_settings_58.get(),S("sensor"))?])?,S("liftOffIndex"))?);}
store(&v_payload_59,c.wait(c.method(this,S("request"),&[c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_COMMAND")?,S("readLiftOff"))?,c.list(&[c.get(v_settings_58.get(),S("profileIndex"))?])])?)?);
return Ok({if c.truth(v_payload_59.get()){c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3DecodeLiftOff")?,U,&[v_payload_59.get()])?}else{Null}});
}
Ok(U)
}
// MchoseV3HidClient_getDpiOptions @ 222
fn v_MchoseV3HidClient_getDpiOptions_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[]));
}
Ok(U)
}
// MchoseV3HidClient_getSleepOptions @ 226
fn v_MchoseV3HidClient_getSleepOptions_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_63=Vec::new();v_v_63.extend(c.items(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SLEEP_OPTIONS")?)?);v_v_63}));
}
Ok(U)
}
// MchoseV3HidClient_getDebounceMaxMs @ 229
fn v_MchoseV3HidClient_getDebounceMaxMs_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_DEBOUNCE_MAX_MS")?);
}
Ok(U)
}
// callback @ 243
fn v_callback_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_body_68=caps[0];


{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_REPORT_ID")?,c.val(v_body_68)])?)?;
let _=c.wait(c.call(c.load("m_drivers_mchose_v3_hid",super::m_drivers_mchose_v3_hid::init,"delay")?,U,&[c.load("m_drivers_mchose_v3_hid",super::m_drivers_mchose_v3_hid::init,"WRITE_SETTLE_MS")?])?)?;
}
Ok(U)
}
// callback @ 248
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// MchoseV3HidClient_write @ 241
fn v_MchoseV3HidClient_write_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_66=Cell::new(U);
let v_data_67=Cell::new(U);
store(&v_command_66,arg(args,0));
store(&v_data_67,arg(args,1));
{
let v_body_68=c.slot(U);
let v_send_69=Cell::new(U);
let v_queued_70=Cell::new(U);
c.assign(v_body_68,c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3Encode")?,U,&[v_command_66.get(),v_data_67.get()])?);
store(&v_send_69,c.func(v_callback_71,true,Some(this),&[v_body_68]));
store(&v_queued_70,c.method(c.get(this,S("queue"))?,S("then"),&[v_send_69.get(),v_send_69.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_queued_70.get(),S("catch"),&[c.func(v_callback_72,false,Some(this),&[])])?)?};
let _=c.wait(v_queued_70.get())?;
}
Ok(U)
}
// MchoseV3HidClient_resolveProduct @ 252
fn v_MchoseV3HidClient_resolveProduct_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_info_74=Cell::new(U);
let v_product_75=Cell::new(U);
if c.truth(c.get(this,S("cachedProduct"))?){return Ok(c.get(this,S("cachedProduct"))?);}
store(&v_info_74,c.wait(c.method(this,S("readDeviceInfo"),&[])?)?);
store(&v_product_75,c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3FindProduct")?,U,&[{let left='v_opt_76: {c.get({let optional=v_info_74.get();if optional.nil(){break 'v_opt_76 U;}optional},S("productId"))?};if left.nil(){Null}else{left}},c.get(c.get(this,S("device"))?,S("productName"))?])?);
if c.truth(B(!c.truth(v_product_75.get()))){return Err(c.new_(c.global("Error"),&[S("This MCHOSE model is not recognised, so its limits are unknown.")])?);}
let _={let obj=this;let key=S("cachedProduct");c.set(obj,key,v_product_75.get())?};
return Ok(v_product_75.get());
}
Ok(U)
}
// MchoseV3HidClient_updateSettings @ 266
fn v_MchoseV3HidClient_updateSettings_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_edit_78=Cell::new(U);
store(&v_edit_78,arg(args,0));
{
let v_before_79=Cell::new(U);
let v_next_80=Cell::new(U);
let v_after_81=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _={let obj=this;let key=S("unresponsive");c.set(obj,key,B(false))?};
store(&v_before_79,c.wait(c.method(this,S("readSettings"),&[])?)?);
if c.truth(B(!c.truth(v_before_79.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not return its settings.")])?);}
store(&v_next_80,{let v_obj_82=c.obj(&[]);c.copy(v_obj_82,v_before_79.get())?;
c.set(v_obj_82,S("extra"),c.list(&{let mut v_v_83=Vec::new();v_v_83.extend(c.items(c.get(v_before_79.get(),S("extra"))?)?);v_v_83}))?;v_obj_82});
let _=c.call(v_edit_78.get(),U,&[v_next_80.get()])?;
let _=c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3CheckSettings")?,U,&[v_next_80.get()])?;
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_COMMAND")?,S("writeSettings"))?,c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3EncodeSettings")?,U,&[v_next_80.get()])?])?)?;
store(&v_after_81,c.wait(c.method(this,S("readSettings"),&[])?)?);
if c.truth(B(!c.truth(v_after_81.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the new settings.")])?);}
return Ok(v_after_81.get());
}
Ok(U)
}
// callback @ 289
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_wired_89=caps[0];
let v_index_88=caps[1];
let v_settings_93=Cell::new(U);
store(&v_settings_93,arg(args,0));
{

if c.truth(c.val(v_wired_89)){let _={let obj=v_settings_93.get();let key=S("wiredRateIndex");c.set(obj,key,c.val(v_index_88))?};}else{let _={let obj=v_settings_93.get();let key=S("wirelessRateIndex");c.set(obj,key,c.val(v_index_88))?};}
}
Ok(U)
}
// MchoseV3HidClient_setPollingRate @ 281
fn v_MchoseV3HidClient_setPollingRate_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_85=Cell::new(U);
store(&v_hertz_85,arg(args,0));
{
let v_product_86=Cell::new(U);
let v_rates_87=Cell::new(U);
let v_index_88=c.slot(U);
let v_wired_89=c.slot(U);
let v_after_90=Cell::new(U);
let v_applied_91=Cell::new(U);
store(&v_product_86,c.wait(c.method(this,S("resolveProduct"),&[])?)?);
store(&v_rates_87,c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3PollingRates")?,U,&[v_product_86.get()])?);
c.assign(v_index_88,c.method(v_rates_87.get(),S("indexOf"),&[v_hertz_85.get()])?);
if c.truth(B(c.cmp(c.val(v_index_88),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),v_hertz_85.get(),S(" Hz.")])])?);}
c.assign(v_wired_89,c.method(this,S("isWired"),&[])?);
store(&v_after_90,c.wait(c.method(this,S("updateSettings"),&[c.func(v_callback_92,false,Some(this),&[v_wired_89,v_index_88])])?)?);
store(&v_applied_91,{if c.truth(c.val(v_wired_89)){c.get(v_after_90.get(),S("wiredRateIndex"))?}else{c.get(v_after_90.get(),S("wirelessRateIndex"))?}});
if c.truth(B(!c.eq(v_applied_91.get(),c.val(v_index_88)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the new polling rate.")])?);}
}
Ok(U)
}
// callback @ 301
fn v_callback_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_minutes_96=caps[0];
let v_settings_99=Cell::new(U);
store(&v_settings_99,arg(args,0));
{

let _={let obj=v_settings_99.get();let key=S("sleep");c.set(obj,key,c.val(v_minutes_96))?};
let _={let obj=v_settings_99.get();let key=S("sleepMode");c.set(obj,key,{if c.truth(B(c.eq(c.val(v_minutes_96),D(0.0)))){D(1.0)}else{D(0.0)}})?};
}
Ok(U)
}
// MchoseV3HidClient_setSleepTimeout @ 299
fn v_MchoseV3HidClient_setSleepTimeout_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_95=Cell::new(U);
store(&v_seconds_95,arg(args,0));
{
let v_minutes_96=c.slot(U);
let v_after_97=Cell::new(U);
c.assign(v_minutes_96,c.method(c.global("Math"),S("round"),&[D(c.num(v_seconds_95.get())/c.num(D(60.0)))])?);
store(&v_after_97,c.wait(c.method(this,S("updateSettings"),&[c.func(v_callback_98,false,Some(this),&[v_minutes_96])])?)?);
if c.truth(B(!c.eq(c.get(v_after_97.get(),S("sleep"))?,c.val(v_minutes_96)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the new sleep timer.")])?);}
}
Ok(U)
}
// callback @ 315
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_101=caps[0];
let v_settings_104=Cell::new(U);
store(&v_settings_104,arg(args,0));
{

let _={let obj=v_settings_104.get();let key=S("leftDebounceMs");c.set(obj,key,c.val(v_ms_101))?};
let _={let obj=v_settings_104.get();let key=S("rightDebounceMs");c.set(obj,key,c.val(v_ms_101))?};
}
Ok(U)
}
// MchoseV3HidClient_setDebounceTime @ 314
fn v_MchoseV3HidClient_setDebounceTime_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_101=c.slot(U);
c.assign(v_ms_101,arg(args,0));
{
let v_after_102=Cell::new(U);
store(&v_after_102,c.wait(c.method(this,S("updateSettings"),&[c.func(v_callback_103,false,Some(this),&[v_ms_101])])?)?);
if c.truth(B(!c.eq(c.get(v_after_102.get(),S("leftDebounceMs"))?,c.val(v_ms_101)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the new debounce time.")])?);}
}
Ok(U)
}
// callback @ 323
fn v_callback_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_degrees_106=caps[0];
let v_settings_109=Cell::new(U);
store(&v_settings_109,arg(args,0));
{

let _={let obj=v_settings_109.get();let key=S("angleTuning");c.set(obj,key,c.val(v_degrees_106))?};
}
Ok(U)
}
// MchoseV3HidClient_setAngleTuning @ 322
fn v_MchoseV3HidClient_setAngleTuning_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_106=c.slot(U);
c.assign(v_degrees_106,arg(args,0));
{
let v_after_107=Cell::new(U);
store(&v_after_107,c.wait(c.method(this,S("updateSettings"),&[c.func(v_callback_108,false,Some(this),&[v_degrees_106])])?)?);
if c.truth(B(!c.eq(c.get(v_after_107.get(),S("angleTuning"))?,c.val(v_degrees_106)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the new angle.")])?);}
}
Ok(U)
}
// callback @ 329
fn v_callback_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_index_112=caps[0];
let v_settings_115=Cell::new(U);
store(&v_settings_115,arg(args,0));
{

let _={let obj=v_settings_115.get();let key=S("profileIndex");c.set(obj,key,c.val(v_index_112))?};
}
Ok(U)
}
// MchoseV3HidClient_setProfile @ 327
fn v_MchoseV3HidClient_setProfile_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_oneBased_111=Cell::new(U);
store(&v_oneBased_111,arg(args,0));
{
let v_index_112=c.slot(U);
let v_after_113=Cell::new(U);
c.assign(v_index_112,D(c.num(v_oneBased_111.get())-c.num(D(1.0))));
store(&v_after_113,c.wait(c.method(this,S("updateSettings"),&[c.func(v_callback_114,false,Some(this),&[v_index_112])])?)?);
if c.truth(B(!c.eq(c.get(v_after_113.get(),S("profileIndex"))?,c.val(v_index_112)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not switch profile.")])?);}
}
Ok(U)
}
// MchoseV3HidClient_setPowerMode @ 333
fn v_MchoseV3HidClient_setPowerMode_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_117=Cell::new(U);
store(&v_name_117,arg(args,0));
{
let v_modeIndex_118=Cell::new(U);
let v_after_119=Cell::new(U);
store(&v_modeIndex_118,c.method(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_MODES")?,S("indexOf"),&[v_name_117.get()])?);
if c.truth(B(c.cmp(v_modeIndex_118.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown power mode \""),v_name_117.get(),S("\".")])])?);}
store(&v_after_119,c.wait(c.method(this,S("setSensor"),&[c.obj(&[(S("modeIndex"),v_modeIndex_118.get())])])?)?);
if c.truth(B(!c.eq(c.get(c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3DecodeSensor")?,U,&[c.get(v_after_119.get(),S("sensor"))?])?,S("modeIndex"))?,v_modeIndex_118.get()))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the new power mode.")])?);
}}
}
Ok(U)
}
// callback @ 343
fn v_callback_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_changes_121=caps[0];
let v_settings_123=Cell::new(U);
store(&v_settings_123,arg(args,0));
{

let _={let obj=v_settings_123.get();let key=S("sensor");c.set(obj,key,c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3EncodeSensor")?,U,&[c.get(v_settings_123.get(),S("sensor"))?,c.val(v_changes_121)])?)?};
}
Ok(U)
}
// MchoseV3HidClient_setSensor @ 342
fn v_MchoseV3HidClient_setSensor_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changes_121=c.slot(U);
c.assign(v_changes_121,arg(args,0));
{

return Ok(c.method(this,S("updateSettings"),&[c.func(v_callback_122,false,Some(this),&[v_changes_121])])?);
}
Ok(U)
}
// MchoseV3HidClient_setProcessing @ 347
fn v_MchoseV3HidClient_setProcessing_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_125=Cell::new(U);
let v_enabled_126=Cell::new(U);
store(&v_key_125,arg(args,0));
store(&v_enabled_126,arg(args,1));
{
let v_after_127=Cell::new(U);
store(&v_after_127,c.wait(c.method(this,S("setSensor"),&[c.obj(&[(v_key_125.get(),v_enabled_126.get())])])?)?);
if c.truth(B(!c.eq(c.get(c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3DecodeSensor")?,U,&[c.get(v_after_127.get(),S("sensor"))?])?,v_key_125.get())?,v_enabled_126.get()))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the new sensor setting.")])?);
}}
}
Ok(U)
}
// MchoseV3HidClient_setMotionSync @ 353
fn v_MchoseV3HidClient_setMotionSync_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_129=Cell::new(U);
store(&v_enabled_129,arg(args,0));
{

return Ok(c.method(this,S("setProcessing"),&[S("motionSync"),v_enabled_129.get()])?);
}
Ok(U)
}
// MchoseV3HidClient_setAngleSnapping @ 354
fn v_MchoseV3HidClient_setAngleSnapping_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_131=Cell::new(U);
store(&v_enabled_131,arg(args,0));
{

return Ok(c.method(this,S("setProcessing"),&[S("angleSnapping"),v_enabled_131.get()])?);
}
Ok(U)
}
// MchoseV3HidClient_setRippleControl @ 355
fn v_MchoseV3HidClient_setRippleControl_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_133=Cell::new(U);
store(&v_enabled_133,arg(args,0));
{

return Ok(c.method(this,S("setProcessing"),&[S("rippleControl"),v_enabled_133.get()])?);
}
Ok(U)
}
// MchoseV3HidClient_setGlassMode @ 356
fn v_MchoseV3HidClient_setGlassMode_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_135=Cell::new(U);
store(&v_enabled_135,arg(args,0));
{

return Ok(c.method(this,S("setProcessing"),&[S("glassMode"),v_enabled_135.get()])?);
}
Ok(U)
}
// MchoseV3HidClient_setLiftOffDistance @ 362
fn v_MchoseV3HidClient_setLiftOffDistance_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_137=Cell::new(U);
store(&v_label_137,arg(args,0));
{
let v_product_138=Cell::new(U);
let v_index_139=Cell::new(U);
let v_settings_140=Cell::new(U);
let v_applied_141=Cell::new(U);
store(&v_product_138,c.wait(c.method(this,S("resolveProduct"),&[])?)?);
store(&v_index_139,c.method(c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3LiftOffLabels")?,U,&[v_product_138.get()])?,S("indexOf"),&[v_label_137.get()])?);
if c.truth(B(c.cmp(v_index_139.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no "),v_label_137.get(),S(" lift-off step.")])])?);}
if c.truth(B(!c.truth(c.get(v_product_138.get(),S("liftOffCommand"))?))){{
let v_after_142=Cell::new(U);
store(&v_after_142,c.wait(c.method(this,S("setSensor"),&[c.obj(&[(S("liftOffIndex"),v_index_139.get())])])?)?);
if c.truth(B(!c.eq(c.get(c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3DecodeSensor")?,U,&[c.get(v_after_142.get(),S("sensor"))?])?,S("liftOffIndex"))?,v_index_139.get()))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the new lift-off distance.")])?);
}}
return Ok(U);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _={let obj=this;let key=S("unresponsive");c.set(obj,key,B(false))?};
store(&v_settings_140,c.wait(c.method(this,S("readSettings"),&[])?)?);
if c.truth(B(!c.truth(v_settings_140.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not return its settings.")])?);}
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_COMMAND")?,S("writeLiftOff"))?,c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3EncodeLiftOff")?,U,&[c.get(v_settings_140.get(),S("profileIndex"))?,v_index_139.get(),v_product_138.get()])?])?)?;
store(&v_applied_141,c.wait(c.method(this,S("readLiftOffIndex"),&[v_product_138.get(),v_settings_140.get()])?)?);
if c.truth(B(!c.eq(v_applied_141.get(),v_index_139.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the new lift-off distance.")])?);}
}
Ok(U)
}
// MchoseV3HidClient_readDpiTable @ 385
fn v_MchoseV3HidClient_readDpiTable_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_settings_144=Cell::new(U);
let v_payload_145=Cell::new(U);
let v_dpi_146=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _={let obj=this;let key=S("unresponsive");c.set(obj,key,B(false))?};
store(&v_settings_144,c.wait(c.method(this,S("readSettings"),&[])?)?);
if c.truth(B(!c.truth(v_settings_144.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not return its settings.")])?);}
store(&v_payload_145,c.wait(c.method(this,S("request"),&[c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_COMMAND")?,S("readDpi"))?,c.list(&[c.get(v_settings_144.get(),S("profileIndex"))?,c.load("m_drivers_mchose_v3_hid",super::m_drivers_mchose_v3_hid::init,"DPI_AXIS_X")?])])?)?);
store(&v_dpi_146,{if c.truth(v_payload_145.get()){c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3DecodeDpi")?,U,&[v_payload_145.get()])?}else{Null}});
if c.truth(B(!c.truth(v_dpi_146.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not return its DPI table.")])?);}
return Ok(c.obj(&[(S("dpi"),v_dpi_146.get()),
(S("profileIndex"),c.get(v_settings_144.get(),S("profileIndex"))?)]));
}
Ok(U)
}
// MchoseV3HidClient_updateDpiTable @ 397
fn v_MchoseV3HidClient_updateDpiTable_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_edit_148=Cell::new(U);
store(&v_edit_148,arg(args,0));
{
let v_product_149=Cell::new(U);
let v_dpi_150=Cell::new(U);
let v_next_151=Cell::new(U);
let v_after_152=Cell::new(U);
store(&v_product_149,c.wait(c.method(this,S("resolveProduct"),&[])?)?);
let v_v_153=c.wait(c.method(this,S("readDpiTable"),&[])?)?;store(&v_dpi_150,c.get(v_v_153,S("dpi"))?);
store(&v_next_151,{let v_obj_154=c.obj(&[]);c.copy(v_obj_154,v_dpi_150.get())?;
c.set(v_obj_154,S("stages"),c.list(&{let mut v_v_155=Vec::new();v_v_155.extend(c.items(c.get(v_dpi_150.get(),S("stages"))?)?);v_v_155}))?;v_obj_154});
let _=c.call(v_edit_148.get(),U,&[v_next_151.get()])?;
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_COMMAND")?,S("writeDpi"))?,c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3EncodeDpiTable")?,U,&[v_next_151.get(),v_product_149.get()])?])?)?;
store(&v_after_152,c.get(c.wait(c.method(this,S("readDpiTable"),&[])?)?,S("dpi"))?);
return Ok(v_after_152.get());
}
Ok(U)
}
// callback @ 410
fn v_callback_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_159=caps[0];
let v_table_162=Cell::new(U);
store(&v_table_162,arg(args,0));
{

let _={let obj=c.get(v_table_162.get(),S("stages"))?;let key=c.get(v_table_162.get(),S("activeStage"))?;c.set(obj,key,c.val(v_value_159))?};
}
Ok(U)
}
// MchoseV3HidClient_setDpi @ 407
fn v_MchoseV3HidClient_setDpi_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_157=Cell::new(U);
store(&v_dpi_157,arg(args,0));
{
let v_product_158=Cell::new(U);
let v_value_159=c.slot(U);
let v_after_160=Cell::new(U);
store(&v_product_158,c.wait(c.method(this,S("resolveProduct"),&[])?)?);
c.assign(v_value_159,c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3RoundDpi")?,U,&[v_dpi_157.get(),v_product_158.get()])?);
store(&v_after_160,c.wait(c.method(this,S("updateDpiTable"),&[c.func(v_callback_161,false,Some(this),&[v_value_159])])?)?);
if c.truth(B(!c.eq(c.get(c.get(v_after_160.get(),S("stages"))?,c.get(v_after_160.get(),S("activeStage"))?)?,c.val(v_value_159)))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the new DPI.")])?);
}}
}
Ok(U)
}
// callback @ 418
fn v_callback_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_167=caps[0];
let v_stage_164=caps[1];
let v_table_170=Cell::new(U);
store(&v_table_170,arg(args,0));
{

let _={let obj=c.get(v_table_170.get(),S("stages"))?;let key=c.val(v_stage_164);c.set(obj,key,c.val(v_value_167))?};
}
Ok(U)
}
// MchoseV3HidClient_setDpiStageValue @ 415
fn v_MchoseV3HidClient_setDpiStageValue_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_164=c.slot(U);
let v_dpi_165=Cell::new(U);
c.assign(v_stage_164,arg(args,0));
store(&v_dpi_165,arg(args,1));
{
let v_product_166=Cell::new(U);
let v_value_167=c.slot(U);
let v_after_168=Cell::new(U);
store(&v_product_166,c.wait(c.method(this,S("resolveProduct"),&[])?)?);
c.assign(v_value_167,c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3RoundDpi")?,U,&[v_dpi_165.get(),v_product_166.get()])?);
store(&v_after_168,c.wait(c.method(this,S("updateDpiTable"),&[c.func(v_callback_169,false,Some(this),&[v_value_167,v_stage_164])])?)?);
if c.truth(B(!c.eq(c.get(c.get(v_after_168.get(),S("stages"))?,c.val(v_stage_164))?,c.val(v_value_167)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the new DPI stage.")])?);}
}
Ok(U)
}
// callback @ 423
fn v_callback_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_172=caps[0];
let v_table_175=Cell::new(U);
store(&v_table_175,arg(args,0));
{

let _={let obj=v_table_175.get();let key=S("activeStage");c.set(obj,key,c.val(v_stage_172))?};
}
Ok(U)
}
// MchoseV3HidClient_setActiveDpiStage @ 422
fn v_MchoseV3HidClient_setActiveDpiStage_171(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_172=c.slot(U);
c.assign(v_stage_172,arg(args,0));
{
let v_after_173=Cell::new(U);
store(&v_after_173,c.wait(c.method(this,S("updateDpiTable"),&[c.func(v_callback_174,false,Some(this),&[v_stage_172])])?)?);
if c.truth(B(!c.eq(c.get(v_after_173.get(),S("activeStage"))?,c.val(v_stage_172)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not switch DPI stage.")])?);}
}
Ok(U)
}
// callback @ 428
fn v_callback_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_177=caps[0];
let v_table_180=Cell::new(U);
store(&v_table_180,arg(args,0));
{

let _={let obj=v_table_180.get();let key=S("stageCount");c.set(obj,key,c.val(v_count_177))?};
if c.truth(B(c.cmp(c.get(v_table_180.get(),S("activeStage"))?,c.val(v_count_177))>=0.0)){let _={let obj=v_table_180.get();let key=S("activeStage");c.set(obj,key,D(c.num(c.val(v_count_177))-c.num(D(1.0))))?};}
}
Ok(U)
}
// MchoseV3HidClient_setDpiStageCount @ 427
fn v_MchoseV3HidClient_setDpiStageCount_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_177=c.slot(U);
c.assign(v_count_177,arg(args,0));
{
let v_after_178=Cell::new(U);
store(&v_after_178,c.wait(c.method(this,S("updateDpiTable"),&[c.func(v_callback_179,false,Some(this),&[v_count_177])])?)?);
if c.truth(B(!c.eq(c.get(v_after_178.get(),S("stageCount"))?,c.val(v_count_177)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the new stage count.")])?);}
}
Ok(U)
}
// MchoseV3HidClient_setButtonMapping @ 445
fn v_MchoseV3HidClient_setButtonMapping_181(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_182=Cell::new(U);
let v_action_183=Cell::new(U);
store(&v_button_182,arg(args,0));
store(&v_action_183,arg(args,1));
{
let v_settings_184=Cell::new(U);
let v_payload_185=Cell::new(U);
let v_buttons_186=Cell::new(U);
let v_assignment_187=Cell::new(U);
let v_next_188=Cell::new(U);
let v_confirmPayload_189=Cell::new(U);
let v_confirmed_190=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _={let obj=this;let key=S("unresponsive");c.set(obj,key,B(false))?};
store(&v_settings_184,c.wait(c.method(this,S("readSettings"),&[])?)?);
if c.truth(B(!c.truth(v_settings_184.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not return its settings.")])?);}
store(&v_payload_185,c.wait(c.method(this,S("request"),&[c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_COMMAND")?,S("readButtons"))?,c.list(&[c.get(v_settings_184.get(),S("profileIndex"))?,D(0.0),c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_BUTTONS")?,S("length"))?])])?)?);
store(&v_buttons_186,{if c.truth(v_payload_185.get()){c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3DecodeButtons")?,U,&[v_payload_185.get()])?}else{Null}});
if c.truth(B(!c.truth(v_buttons_186.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not return its button table.")])?);}
if c.truth(B(!c.truth(c.get(v_buttons_186.get(),v_button_182.get())?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no \""),v_button_182.get(),S("\" button.")])])?);}
store(&v_assignment_187,c.call(c.load("m_mchose_v3_buttons",super::m_mchose_v3_buttons::init,"mchoseV3ButtonAction")?,U,&[v_button_182.get(),v_action_183.get()])?);
if c.truth(B(!c.truth(v_assignment_187.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button action \""),v_action_183.get(),S("\".")])])?);}
store(&v_next_188,{let v_obj_191=c.obj(&[]);c.copy(v_obj_191,v_buttons_186.get())?;
c.set(v_obj_191,v_button_182.get(),v_assignment_187.get())?;v_obj_191});
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_COMMAND")?,S("writeButtons"))?,c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3EncodeButtons")?,U,&[c.get(v_settings_184.get(),S("profileIndex"))?,v_next_188.get()])?])?)?;
store(&v_confirmPayload_189,c.wait(c.method(this,S("request"),&[c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_COMMAND")?,S("readButtons"))?,c.list(&[c.get(v_settings_184.get(),S("profileIndex"))?,D(0.0),c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_BUTTONS")?,S("length"))?])])?)?);
store(&v_confirmed_190,{if c.truth(v_confirmPayload_189.get()){c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3DecodeButtons")?,U,&[v_confirmPayload_189.get()])?}else{Null}});
if c.truth({let left=B(!c.truth(v_confirmed_190.get()));if !c.truth(left){B(!c.eq('v_opt_192: {c.get({let optional=c.get(v_confirmed_190.get(),v_button_182.get())?;if optional.nil(){break 'v_opt_192 U;}optional},S("type"))?},c.get(v_assignment_187.get(),S("type"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the new button assignment.")])?);
}}
}
Ok(U)
}
// callback @ 534
fn v_callback_221(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_222=Cell::new(U);
let v_action_223=Cell::new(U);
let v_v_224=arg(args,0);store(&v_name_222,c.get(v_v_224,D(0.0))?);store(&v_action_223,c.get(v_v_224,D(1.0))?);
Ok(c.list(&[v_name_222.get(),c.call(c.load("m_mchose_v3_buttons",super::m_mchose_v3_buttons::init,"mchoseV3ButtonActionName")?,U,&[v_name_222.get(),v_action_223.get()])?]))
}
// MchoseV3HidClient_readStatus @ 468
fn v_MchoseV3HidClient_readStatus_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_info_194=Cell::new(U);
let v_product_195=Cell::new(U);
let v_settings_196=Cell::new(U);
let v_dpiPayload_197=Cell::new(U);
let v_dpi_198=Cell::new(U);
let v_buttonPayload_199=Cell::new(U);
let v_buttons_200=Cell::new(U);
let v_liftOffIndex_201=Cell::new(U);
let v_version_202=Cell::new(U);
let v_sensor_203=Cell::new(U);
let v_rates_204=Cell::new(U);
let v_rateIndex_205=Cell::new(U);
let v_stages_206=Cell::new(U);
let v_liftOffHeight_207=Cell::new(U);
let v_firmware_208=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _={let obj=this;let key=S("unresponsive");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("linkBusy");c.set(obj,key,B(false))?};
store(&v_info_194,c.wait(c.method(this,S("readDeviceInfo"),&[])?)?);
store(&v_product_195,c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3FindProduct")?,U,&[{let left='v_opt_209: {c.get({let optional=v_info_194.get();if optional.nil(){break 'v_opt_209 U;}optional},S("productId"))?};if left.nil(){Null}else{left}},c.get(c.get(this,S("device"))?,S("productName"))?])?);
store(&v_settings_196,c.wait(c.method(this,S("readSettings"),&[])?)?);
store(&v_dpiPayload_197,{if c.truth(v_settings_196.get()){c.wait(c.method(this,S("request"),&[c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_COMMAND")?,S("readDpi"))?,c.list(&[c.get(v_settings_196.get(),S("profileIndex"))?,D(0.0)])])?)?}else{Null}});
store(&v_dpi_198,{if c.truth(v_dpiPayload_197.get()){c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3DecodeDpi")?,U,&[v_dpiPayload_197.get()])?}else{Null}});
store(&v_buttonPayload_199,{if c.truth(v_settings_196.get()){c.wait(c.method(this,S("request"),&[c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_COMMAND")?,S("readButtons"))?,c.list(&[c.get(v_settings_196.get(),S("profileIndex"))?,D(0.0),D(6.0)])])?)?}else{Null}});
store(&v_buttons_200,{if c.truth(v_buttonPayload_199.get()){c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3DecodeButtons")?,U,&[v_buttonPayload_199.get()])?}else{Null}});
store(&v_liftOffIndex_201,{if c.truth(v_settings_196.get()){c.wait(c.method(this,S("readLiftOffIndex"),&[v_product_195.get(),v_settings_196.get()])?)?}else{Null}});
store(&v_version_202,c.wait(c.method(this,S("readVersion"),&[])?)?);
store(&v_sensor_203,{if c.truth(v_settings_196.get()){c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3DecodeSensor")?,U,&[c.get(v_settings_196.get(),S("sensor"))?])?}else{Null}});
store(&v_rates_204,{if c.truth(v_product_195.get()){c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3PollingRates")?,U,&[v_product_195.get()])?}else{c.list(&[])}});
store(&v_rateIndex_205,{if c.truth(v_settings_196.get()){{if c.truth(c.method(this,S("isWired"),&[])?){c.get(v_settings_196.get(),S("wiredRateIndex"))?}else{c.get(v_settings_196.get(),S("wirelessRateIndex"))?}}}else{D(-c.num(D(1.0)))}});
store(&v_stages_206,{let left='v_opt_210: {c.method(c.get({let optional=v_dpi_198.get();if optional.nil(){break 'v_opt_210 U;}optional},S("stages"))?,S("slice"),&[D(0.0),{let left=c.get(v_dpi_198.get(),S("stageCount"))?;if !c.truth(left){c.get(c.get(v_dpi_198.get(),S("stages"))?,S("length"))?}else{left}}])?};if left.nil(){c.list(&[])}else{left}});
store(&v_liftOffHeight_207,{if c.truth({let left=v_product_195.get();if c.truth(left){B(!c.eq(v_liftOffIndex_201.get(),Null))}else{left}}){{let left=c.get(c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3LiftOffLabels")?,U,&[v_product_195.get()])?,v_liftOffIndex_201.get())?;if left.nil(){Null}else{left}}}else{Null}});
store(&v_firmware_208,c.list(&[]));
if c.truth(v_version_202.get()){let _=c.method(v_firmware_208.get(),S("push"),&[c.concat(&[S("Firmware "),v_version_202.get(),S("")])])?;}
return Ok(c.obj(&[(S("brand"),S("MCHOSE")),
(S("name"),{if c.truth(v_product_195.get()){c.concat(&[S("MCHOSE "),c.get(v_product_195.get(),S("name"))?,S("")])}else{c.method(this,S("displayName"),&[])?}}),
(S("batteryPercent"),{let left='v_opt_211: {c.get({let optional=v_info_194.get();if optional.nil(){break 'v_opt_211 U;}optional},S("batteryPercent"))?};if left.nil(){Null}else{left}}),
(S("batteryState"),{if c.truth(v_info_194.get()){{if c.truth(c.get(v_info_194.get(),S("chargeStatus"))?){S("Charging")}else{S("Discharging")}}}else{S("Unknown")}}),
(S("dpi"),{if c.truth(v_dpi_198.get()){{let left=c.get(c.get(v_dpi_198.get(),S("stages"))?,c.get(v_dpi_198.get(),S("activeStage"))?)?;if left.nil(){D(0.0)}else{left}}}else{D(0.0)}}),
(S("dpiStages"),{if c.truth(c.get(v_stages_206.get(),S("length"))?){v_stages_206.get()}else{U}}),
(S("activeDpiStage"),{if c.truth(c.get(v_stages_206.get(),S("length"))?){c.get(v_dpi_198.get(),S("activeStage"))?}else{U}}),
(S("supportsSeparateDpiAxes"),{let left='v_opt_212: {c.get({let optional=v_dpi_198.get();if optional.nil(){break 'v_opt_212 U;}optional},S("hasSeparateY"))?};if !c.truth(left){U}else{left}}),
(S("pollingRateHz"),{let left=c.get(v_rates_204.get(),v_rateIndex_205.get())?;if left.nil(){D(0.0)}else{left}}),
(S("supportedPollingRates"),{if c.truth(c.get(v_rates_204.get(),S("length"))?){c.list(&{let mut v_v_213=Vec::new();v_v_213.extend(c.items(v_rates_204.get())?);v_v_213})}else{U}}),
(S("activeProfile"),{if c.truth(v_settings_196.get()){c.add(c.get(v_settings_196.get(),S("profileIndex"))?,D(1.0))}else{Null}}),
(S("profileCount"),{let left='v_opt_214: {c.get({let optional=v_info_194.get();if optional.nil(){break 'v_opt_214 U;}optional},S("profileCount"))?};if !c.truth(left){U}else{left}}),
(S("debounceMs"),{let left='v_opt_215: {c.get({let optional=v_settings_196.get();if optional.nil(){break 'v_opt_215 U;}optional},S("leftDebounceMs"))?};if left.nil(){Null}else{left}}),
(S("sleepTimeout"),{if c.truth(v_settings_196.get()){D(c.num(c.get(v_settings_196.get(),S("sleep"))?)*c.num(D(60.0)))}else{Null}}),
(S("connectionType"),{if c.truth(c.method(this,S("isWired"),&[])?){S("Wired")}else{S("Wireless")}}),
(S("connectionDetail"),{if c.truth({let left=v_info_194.get();if c.truth(left){B(c.eq(c.get(v_info_194.get(),S("connectStatus"))?,D(0.0)))}else{left}}){S("Receiver connected, mouse not linked")}else{U}}),
(S("liftOffDistance"),{if c.truth({let left=v_product_195.get();if c.truth(left){B(!c.eq(v_liftOffIndex_201.get(),Null))}else{left}}){c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3LiftOffStop")?,U,&[v_product_195.get(),v_liftOffIndex_201.get()])?}else{Null}}),
(S("motionSync"),{let left='v_opt_216: {c.get({let optional=v_sensor_203.get();if optional.nil(){break 'v_opt_216 U;}optional},S("motionSync"))?};if left.nil(){Null}else{left}}),
(S("angleSnapping"),{let left='v_opt_217: {c.get({let optional=v_sensor_203.get();if optional.nil(){break 'v_opt_217 U;}optional},S("angleSnapping"))?};if left.nil(){Null}else{left}}),
(S("rippleControl"),{let left='v_opt_218: {c.get({let optional=v_sensor_203.get();if optional.nil(){break 'v_opt_218 U;}optional},S("rippleControl"))?};if left.nil(){Null}else{left}}),
(S("angleTuning"),{let left='v_opt_219: {c.get({let optional=v_settings_196.get();if optional.nil(){break 'v_opt_219 U;}optional},S("angleTuning"))?};if left.nil(){Null}else{left}}),
(S("powerMode"),{if c.truth(v_sensor_203.get()){c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_MODES")?,c.get(v_sensor_203.get(),S("modeIndex"))?)?}else{U}}),
(S("powerModes"),{if c.truth(v_sensor_203.get()){c.list(&{let mut v_v_220=Vec::new();v_v_220.extend(c.items(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_MODES")?)?);v_v_220})}else{U}}),
(S("buttonMappings"),{if c.truth(v_buttons_200.get()){c.method(c.global("Object"),S("fromEntries"),&[c.method(c.method(c.global("Object"),S("entries"),&[v_buttons_200.get()])?,S("map"),&[c.func(v_callback_221,false,Some(this),&[])])?])?}else{U}}),
(S("buttonOptions"),{if c.truth(v_buttons_200.get()){c.call(c.load("m_mchose_v3_buttons",super::m_mchose_v3_buttons::init,"mchoseV3ButtonActionLabels")?,U,&[])?}else{U}}),
(S("firmware"),v_firmware_208.get()),
(S("ui"),c.obj(&[(S("family"),S("mchose-v3")),
(S("settingsReady"),c.call(c.global("Boolean"),U,&[v_settings_196.get()])?),
(S("valuesVerified"),c.call(c.global("Boolean"),U,&[v_settings_196.get()])?),
(S("defaultDisplayName"),S("MCHOSE")),
(S("forceShowBattery"),B(true)),
(S("hideSignalCard"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("showAdvancedSection"),B(true)),
(S("pollingNote"),{if c.truth(c.method(this,S("isWired"),&[])?){S("Applies to the wired connection.")}else{S("Applies to the 2.4 GHz connection.")}}),
(S("statusNote"),{if c.truth(v_settings_196.get()){c.method(c.method(c.list(&[{if c.truth(v_liftOffHeight_207.get()){c.concat(&[S("Lift-off "),v_liftOffHeight_207.get(),S(".")])}else{S("")}},S("Settings for this model are written to the same commands MCHOSE's own software uses, but have not been confirmed on hardware yet.")]),S("filter"),&[c.global("Boolean")])?,S("join"),&[S(" ")])?}else{{if c.truth(c.get(this,S("linkBusy"))?){S("Receiver connected, but the mouse is not reachable. Wake it or check it is switched on.")}else{S("This mouse did not answer. Please report the model and how it is connected.")}}}}),
(S("dpiStageEditor"),{if c.truth(v_product_195.get()){c.obj(&[(S("maxStages"),c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_DPI_STAGES")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_DPI_MIN")?),
(S("maxDpi"),c.get(v_product_195.get(),S("dpiMax"))?),
(S("stepDpi"),c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_DPI_STEP")?)])}else{U}})]))]));
}
Ok(U)
}
// MchoseV3HidClient_fields @ 0
fn v_MchoseV3HidClient_fields_225(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("unresponsive");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("cachedProduct");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("linkBusy");c.set(obj,key,B(false))?};
}
Ok(U)
}
