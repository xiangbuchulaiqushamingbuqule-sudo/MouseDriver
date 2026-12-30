// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/keychron/mouse-4k-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_keychron_mouse_4k_hid","commandPacket",c.func(v_commandPacket_1,false,None,&[]));
c.define("m_drivers_keychron_mouse_4k_hid","replyTo",c.func(v_replyTo_4,false,None,&[]));
c.define("m_drivers_keychron_mouse_4k_hid","readU16",c.func(v_readU16_8,false,None,&[]));
c.define("m_drivers_keychron_mouse_4k_hid","writeU16",c.func(v_writeU16_11,false,None,&[]));
c.define("m_drivers_keychron_mouse_4k_hid","PACKET_LENGTH",D(64.0));
c.define("m_drivers_keychron_mouse_4k_hid","QUERY_TIMEOUT_MS",D(1500.0));
c.define("m_drivers_keychron_mouse_4k_hid","DPI_STAGE_COUNT",D(5.0));
c.define("m_drivers_keychron_mouse_4k_hid","DPI_MIN",D(100.0));
c.define("m_drivers_keychron_mouse_4k_hid","DPI_MAX",D(26000.0));
c.define("m_drivers_keychron_mouse_4k_hid","DPI_STEP",D(50.0));
c.define("m_drivers_keychron_mouse_4k_hid","POLLING_RATES",c.list(&[D(125.0),D(500.0),D(1000.0),D(2000.0),D(4000.0)]));
c.define("m_drivers_keychron_mouse_4k_hid","LOD_BY_LEVEL",c.obj(&[(S("Low"),D(1.0)),
(S("High"),D(2.0))]));
c.define("m_drivers_keychron_mouse_4k_hid","DEBOUNCE_MAX_MS",D(20.0));
c.define("m_drivers_keychron_mouse_4k_hid","PROFILE_COUNT",D(5.0));
c.define("m_drivers_keychron_mouse_4k_hid","FLAG",c.obj(&[(S("angleSnapping"),D(1.0)),
(S("rippleControl"),D(16.0)),
(S("motionSync"),D(32.0))]));
c.define("m_drivers_keychron_mouse_4k_hid","WRITABLE_FLAGS",D(177.0));
c.define("m_drivers_keychron_mouse_4k_hid","CMD",c.obj(&[(S("version"),c.list(&[D(0.0),D(129.0),D(0.0)])),
(S("power"),c.list(&[D(1.0),D(129.0),D(1.0)])),
(S("profile"),c.list(&[D(2.0),D(130.0),D(1.0)])),
(S("readSettings"),c.list(&[D(4.0),D(129.0),D(1.0)])),
(S("writeSettings"),c.list(&[D(4.0),D(181.0),D(2.0)])),
(S("save"),c.list(&[D(10.0),D(129.0),D(1.0)]))]));
c.define("m_drivers_keychron_mouse_4k_hid","Keychron4kHidClient",{let class=c.class("Keychron4kHidClient",U,c.func(v_Keychron4kHidClient_fields_159,false,None,&[]),c.func(v_Keychron4kHidClient_constructor_15,false,None,&[]),&[(true,false,"isSupported",c.func(v_Keychron4kHidClient_isSupported_19,false,None,&[])),
(false,false,"open",c.func(v_Keychron4kHidClient_open_25,true,None,&[])),
(false,false,"close",c.func(v_Keychron4kHidClient_close_26,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_Keychron4kHidClient_getDpiOptions_28,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_Keychron4kHidClient_getDebounceOptions_32,false,None,&[])),
(false,false,"readStatus",c.func(v_Keychron4kHidClient_readStatus_36,true,None,&[])),
(false,false,"setDpi",c.func(v_Keychron4kHidClient_setDpi_44,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_Keychron4kHidClient_setDpiStageValue_47,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_Keychron4kHidClient_setActiveDpiStage_54,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_Keychron4kHidClient_setDpiStageCount_59,true,None,&[])),
(false,false,"setPollingRate",c.func(v_Keychron4kHidClient_setPollingRate_65,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_Keychron4kHidClient_setLiftOffDistance_71,true,None,&[])),
(false,false,"setMotionSync",c.func(v_Keychron4kHidClient_setMotionSync_77,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_Keychron4kHidClient_setAngleSnapping_79,true,None,&[])),
(false,false,"setRippleControl",c.func(v_Keychron4kHidClient_setRippleControl_81,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_Keychron4kHidClient_setDebounceTime_83,true,None,&[])),
(false,false,"setProfile",c.func(v_Keychron4kHidClient_setProfile_88,true,None,&[])),
(false,true,"label",c.func(v_Keychron4kHidClient_label_96,false,None,&[])),
(false,false,"writeFlag",c.func(v_Keychron4kHidClient_writeFlag_98,true,None,&[])),
(false,false,"write",c.func(v_Keychron4kHidClient_write_105,true,None,&[])),
(false,false,"requireDpi",c.func(v_Keychron4kHidClient_requireDpi_113,false,None,&[])),
(false,false,"requireStage",c.func(v_Keychron4kHidClient_requireStage_115,false,None,&[])),
(false,false,"readIdentity",c.func(v_Keychron4kHidClient_readIdentity_118,true,None,&[])),
(false,false,"readSettings",c.func(v_Keychron4kHidClient_readSettings_131,true,None,&[])),
(false,false,"readPower",c.func(v_Keychron4kHidClient_readPower_140,true,None,&[])),
(false,false,"request",c.func(v_Keychron4kHidClient_request_142,true,None,&[]))]);class});
Ok(U)
}
// commandPacket @ 360
fn v_commandPacket_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_2=Cell::new(U);
store(&v_command_2,arg(args,0));
{
let v_packet_3=Cell::new(U);
store(&v_packet_3,c.new_(c.global("Uint8Array"),&[c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"PACKET_LENGTH")?])?);
let _={let obj=v_packet_3.get();let key=D(0.0);c.set(obj,key,c.get(v_command_2.get(),D(0.0))?)?};
let _={let obj=v_packet_3.get();let key=D(2.0);c.set(obj,key,c.get(v_command_2.get(),D(1.0))?)?};
let _={let obj=v_packet_3.get();let key=D(3.0);c.set(obj,key,c.get(v_command_2.get(),D(2.0))?)?};
return Ok(v_packet_3.get());
}
Ok(U)
}
// callback @ 369
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_5=caps[0];
let v_bytes_7=Cell::new(U);
store(&v_bytes_7,arg(args,0));
Ok({let left=B(c.eq(D((c.int({let left=c.get(v_bytes_7.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(191.0)))as f64),c.get(c.val(v_command_5),D(0.0))?));if c.truth(left){B(c.eq(c.get(v_bytes_7.get(),D(3.0))?,c.get(c.val(v_command_5),D(2.0))?))}else{left}})
}
// replyTo @ 368
fn v_replyTo_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_5=c.slot(U);
c.assign(v_command_5,arg(args,0));
{

return Ok(c.func(v_callback_6,false,Some(this),&[v_command_5]));
}
Ok(U)
}
// readU16 @ 371
fn v_readU16_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_9=Cell::new(U);
let v_offset_10=Cell::new(U);
store(&v_bytes_9,arg(args,0));
store(&v_offset_10,arg(args,1));
{

return Ok(D((c.int({let left=c.get(v_bytes_9.get(),v_offset_10.get())?;if left.nil(){D(0.0)}else{left}})|c.int(D((c.int({let left=c.get(v_bytes_9.get(),c.add(v_offset_10.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64)))as f64));
}
Ok(U)
}
// writeU16 @ 374
fn v_writeU16_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_12=Cell::new(U);
let v_offset_13=Cell::new(U);
let v_value_14=Cell::new(U);
store(&v_bytes_12,arg(args,0));
store(&v_offset_13,arg(args,1));
store(&v_value_14,arg(args,2));
{

let _={let obj=v_bytes_12.get();let key=v_offset_13.get();c.set(obj,key,D((c.int(v_value_14.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_bytes_12.get();let key=c.add(v_offset_13.get(),D(1.0));c.set(obj,key,D((c.int(D((c.int(v_value_14.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// callback @ 63
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_device_16=caps[0];
let v_mouse_18=Cell::new(U);
store(&v_mouse_18,arg(args,0));
Ok(B(c.eq(c.get(v_mouse_18.get(),S("productId"))?,c.get(c.val(v_device_16),S("productId"))?)))
}
// Keychron4kHidClient_constructor @ 61
fn v_Keychron4kHidClient_constructor_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_16=c.slot(U);
c.assign(v_device_16,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,c.val(v_device_16))?};
let _={let obj=this;let key=S("receiver");c.set(obj,key,B(!c.truth(c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_4K_MICE")?,S("some"),&[c.func(v_callback_17,false,Some(this),&[v_device_16])])?)))?};
}
Ok(U)
}
// callback @ 73
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_22=Cell::new(U);
store(&v_collection_22,arg(args,0));
Ok({let left=B(c.eq(c.get(v_collection_22.get(),S("usagePage"))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_4K_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_22.get(),S("usage"))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_4K_USAGE")?))}else{left}})
}
// callback @ 74
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_24=Cell::new(U);
store(&v_collection_24,arg(args,0));
Ok(B(c.eq(c.get(v_collection_24.get(),S("usagePage"))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_USAGE_PAGE")?)))
}
// Keychron4kHidClient_isSupported @ 70
fn v_Keychron4kHidClient_isSupported_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_20=Cell::new(U);
store(&v_device_20,arg(args,0));
{

return Ok({let left={let left={let left=B(c.eq(c.get(v_device_20.get(),S("vendorId"))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VENDOR_ID")?));if c.truth(left){B(!c.truth(c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_8K_NORDIC_PRODUCT_IDS")?,S("includes"),&[c.get(v_device_20.get(),S("productId"))?])?))}else{left}};if c.truth(left){c.method(c.get(v_device_20.get(),S("collections"))?,S("some"),&[c.func(v_callback_21,false,Some(this),&[])])?}else{left}};if c.truth(left){B(!c.truth(c.method(c.get(v_device_20.get(),S("collections"))?,S("some"),&[c.func(v_callback_23,false,Some(this),&[])])?))}else{left}});
}
Ok(U)
}
// Keychron4kHidClient_open @ 76
fn v_Keychron4kHidClient_open_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listening"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// Keychron4kHidClient_close @ 84
fn v_Keychron4kHidClient_close_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listening"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
}}
let _='v_opt_27: {{let recv=c.get(this,S("waiter"))?;if recv.nil(){break 'v_opt_27 U;}c.method(recv,S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" was closed.")])])?])?}};
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 95
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___30=Cell::new(U);
let v_index_31=Cell::new(U);
store(&v___30,arg(args,0));
store(&v_index_31,arg(args,1));
Ok(c.add(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_MIN")?,D(c.num(v_index_31.get())*c.num(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_STEP")?))))
}
// Keychron4kHidClient_getDpiOptions @ 94
fn v_Keychron4kHidClient_getDpiOptions_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(D(c.num(D(c.num(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_MAX")?)-c.num(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_MIN")?)))/c.num(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_STEP")?)),D(1.0)))]),c.func(v_callback_29,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 98
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___34=Cell::new(U);
let v_ms_35=Cell::new(U);
store(&v___34,arg(args,0));
store(&v_ms_35,arg(args,1));
Ok(v_ms_35.get())
}
// Keychron4kHidClient_getDebounceOptions @ 97
fn v_Keychron4kHidClient_getDebounceOptions_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DEBOUNCE_MAX_MS")?,D(1.0)))]),c.func(v_callback_33,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 106
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_settings_38=caps[0];
let v_level_42=Cell::new(U);
store(&v_level_42,arg(args,0));
Ok(B(c.eq(c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"LOD_BY_LEVEL")?,v_level_42.get())?,c.get(c.val(v_settings_38),S("lod"))?)))
}
// Keychron4kHidClient_readStatus @ 100
fn v_Keychron4kHidClient_readStatus_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_identity_37=Cell::new(U);
let v_settings_38=c.slot(U);
let v_power_39=Cell::new(U);
let v_liftOffDistance_40=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_identity_37,c.wait(c.method(this,S("readIdentity"),&[])?)?);
c.assign(v_settings_38,c.wait(c.method(this,S("readSettings"),&[])?)?);
store(&v_power_39,c.wait(c.method(this,S("readPower"),&[])?)?);
store(&v_liftOffDistance_40,{let left=c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"LOD_BY_LEVEL")?])?,S("find"),&[c.func(v_callback_41,false,Some(this),&[v_settings_38])])?;if left.nil(){Null}else{left}});
return Ok(c.obj(&[(S("brand"),S("Keychron")),
(S("name"),c.get(v_identity_37.get(),S("name"))?),
(S("ui"),c.obj(&[(S("family"),S("keychron-4k")),
(S("defaultDisplayName"),c.get(v_identity_37.get(),S("name"))?),
(S("hideUnsupportedPollingRates"),B(true)),
(S("forceShowBattery"),B(true)),
(S("statusNote"),S("Lift-off: Low is 1 mm, High is 2 mm.")),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_STAGE_COUNT")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_MIN")?),
(S("maxDpi"),c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_MAX")?),
(S("stepDpi"),c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_STEP")?)]))])),
(S("batteryPercent"),{if c.truth(B(c.cmp(c.get(v_power_39.get(),S("percent"))?,D(100.0))<=0.0)){c.get(v_power_39.get(),S("percent"))?}else{Null}}),
(S("batteryState"),{if c.truth(B(c.eq(c.get(v_power_39.get(),S("state"))?,D(2.0)))){S("Full")}else{{if c.truth({let left=B(c.eq(c.get(v_power_39.get(),S("state"))?,D(1.0)));if !c.truth(left){B(c.eq(c.get(v_power_39.get(),S("state"))?,D(3.0)))}else{left}}){S("Charging")}else{S("Discharging")}}}}),
(S("dpi"),{let left={let left=c.get(c.get(c.val(v_settings_38),S("dpiStages"))?,c.get(c.val(v_settings_38),S("activeDpiStage"))?)?;if left.nil(){c.get(c.get(c.val(v_settings_38),S("dpiStages"))?,D(0.0))?}else{left}};if left.nil(){D(800.0)}else{left}}),
(S("dpiStages"),c.method(c.get(c.val(v_settings_38),S("dpiStages"))?,S("slice"),&[D(0.0),c.get(c.val(v_settings_38),S("stageCount"))?])?),
(S("activeDpiStage"),c.get(c.val(v_settings_38),S("activeDpiStage"))?),
(S("pollingRateHz"),{let left=c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"POLLING_RATES")?,c.get(c.val(v_settings_38),S("pollingIndex"))?)?;if left.nil(){D(1000.0)}else{left}}),
(S("supportedPollingRates"),c.list(&{let mut v_v_43=Vec::new();v_v_43.extend(c.items(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"POLLING_RATES")?)?);v_v_43})),
(S("activeProfile"),c.add(c.get(v_power_39.get(),S("profile"))?,D(1.0))),
(S("profileCount"),c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"PROFILE_COUNT")?),
(S("connectionType"),{if c.truth(c.get(this,S("receiver"))?){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(c.get(this,S("receiver"))?){S("2.4 GHz (Keychron 4K receiver)")}else{S("Wired USB")}}),
(S("liftOffDistance"),v_liftOffDistance_40.get()),
(S("supportedLiftOffDistances"),c.method(c.global("Object"),S("keys"),&[c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"LOD_BY_LEVEL")?])?),
(S("motionSync"),B(!c.eq(D((c.int(c.get(c.val(v_settings_38),S("flags"))?)&c.int(c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"FLAG")?,S("motionSync"))?))as f64),D(0.0)))),
(S("angleSnapping"),B(!c.eq(D((c.int(c.get(c.val(v_settings_38),S("flags"))?)&c.int(c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"FLAG")?,S("angleSnapping"))?))as f64),D(0.0)))),
(S("rippleControl"),B(!c.eq(D((c.int(c.get(c.val(v_settings_38),S("flags"))?)&c.int(c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"FLAG")?,S("rippleControl"))?))as f64),D(0.0)))),
(S("debounceMs"),c.get(c.val(v_settings_38),S("debounceMs"))?),
(S("firmware"),c.list(&[{let left=c.get(v_identity_37.get(),S("firmware"))?;if left.nil(){S("Firmware unavailable")}else{left}}]))]));
}
Ok(U)
}
// Keychron4kHidClient_setDpi @ 144
fn v_Keychron4kHidClient_setDpi_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_45=Cell::new(U);
store(&v_dpi_45,arg(args,0));
{
let v_settings_46=Cell::new(U);
let _=c.method(this,S("requireDpi"),&[v_dpi_45.get()])?;
store(&v_settings_46,c.wait(c.method(this,S("readSettings"),&[])?)?);
return Ok(c.method(this,S("setDpiStageValue"),&[c.get(v_settings_46.get(),S("activeDpiStage"))?,v_dpi_45.get()])?);
}
Ok(U)
}
// Keychron4kHidClient_setDpiStageValue @ 149
fn v_Keychron4kHidClient_setDpiStageValue_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_48=Cell::new(U);
let v_dpi_49=Cell::new(U);
store(&v_stage_48,arg(args,0));
store(&v_dpi_49,arg(args,1));
{
let v_settings_50=Cell::new(U);
let v_dpiStages_51=Cell::new(U);
let v_confirmed_52=Cell::new(U);
let _=c.method(this,S("requireDpi"),&[v_dpi_49.get()])?;
store(&v_settings_50,c.wait(c.method(this,S("readSettings"),&[])?)?);
let _=c.method(this,S("requireStage"),&[v_stage_48.get(),c.get(v_settings_50.get(),S("stageCount"))?])?;
store(&v_dpiStages_51,c.method(c.get(v_settings_50.get(),S("dpiStages"))?,S("slice"),&[])?);
let _={let obj=v_dpiStages_51.get();let key=v_stage_48.get();c.set(obj,key,v_dpi_49.get())?};
store(&v_confirmed_52,c.get(c.get(c.wait(c.method(this,S("write"),&[{let v_obj_53=c.obj(&[]);c.copy(v_obj_53,v_settings_50.get())?;
c.set(v_obj_53,S("dpiStages"),v_dpiStages_51.get())?;v_obj_53}])?)?,S("dpiStages"))?,v_stage_48.get())?);
if c.truth(B(!c.eq(v_confirmed_52.get(),v_dpi_49.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_52.get(),S(" DPI on stage "),c.add(v_stage_48.get(),D(1.0)),S(" instead of "),v_dpi_49.get(),S(" DPI.")])])?);}
return Ok(v_confirmed_52.get());
}
Ok(U)
}
// Keychron4kHidClient_setActiveDpiStage @ 160
fn v_Keychron4kHidClient_setActiveDpiStage_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_55=Cell::new(U);
store(&v_stage_55,arg(args,0));
{
let v_settings_56=Cell::new(U);
let v_confirmed_57=Cell::new(U);
store(&v_settings_56,c.wait(c.method(this,S("readSettings"),&[])?)?);
let _=c.method(this,S("requireStage"),&[v_stage_55.get(),c.get(v_settings_56.get(),S("stageCount"))?])?;
store(&v_confirmed_57,c.get(c.wait(c.method(this,S("write"),&[{let v_obj_58=c.obj(&[]);c.copy(v_obj_58,v_settings_56.get())?;
c.set(v_obj_58,S("activeDpiStage"),v_stage_55.get())?;v_obj_58}])?)?,S("activeDpiStage"))?);
if c.truth(B(!c.eq(v_confirmed_57.get(),v_stage_55.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept DPI stage "),c.add(v_confirmed_57.get(),D(1.0)),S(".")])])?);}
return Ok(v_confirmed_57.get());
}
Ok(U)
}
// Keychron4kHidClient_setDpiStageCount @ 168
fn v_Keychron4kHidClient_setDpiStageCount_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_60=Cell::new(U);
store(&v_count_60,arg(args,0));
{
let v_settings_61=Cell::new(U);
let v_activeDpiStage_62=Cell::new(U);
let v_confirmed_63=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_count_60.get()])?));if !c.truth(left){B(c.cmp(v_count_60.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_count_60.get(),c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_STAGE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" holds between 1 and "),c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_STAGE_COUNT")?,S(" DPI stages.")])])?);
}}
store(&v_settings_61,c.wait(c.method(this,S("readSettings"),&[])?)?);
store(&v_activeDpiStage_62,c.method(c.global("Math"),S("min"),&[c.get(v_settings_61.get(),S("activeDpiStage"))?,D(c.num(v_count_60.get())-c.num(D(1.0)))])?);
store(&v_confirmed_63,c.get(c.wait(c.method(this,S("write"),&[{let v_obj_64=c.obj(&[]);c.copy(v_obj_64,v_settings_61.get())?;
c.set(v_obj_64,S("stageCount"),v_count_60.get())?;
c.set(v_obj_64,S("activeDpiStage"),v_activeDpiStage_62.get())?;v_obj_64}])?)?,S("stageCount"))?);
if c.truth(B(!c.eq(v_confirmed_63.get(),v_count_60.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_63.get(),S(" DPI stages instead of "),v_count_60.get(),S(".")])])?);}
return Ok(v_confirmed_63.get());
}
Ok(U)
}
// Keychron4kHidClient_setPollingRate @ 179
fn v_Keychron4kHidClient_setPollingRate_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rateHz_66=Cell::new(U);
store(&v_rateHz_66,arg(args,0));
{
let v_pollingIndex_67=Cell::new(U);
let v_settings_68=Cell::new(U);
let v_actual_69=Cell::new(U);
store(&v_pollingIndex_67,c.method(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"POLLING_RATES")?,S("indexOf"),&[v_rateHz_66.get()])?);
if c.truth(B(c.cmp(v_pollingIndex_67.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" does not support "),v_rateHz_66.get(),S(" Hz.")])])?);}
store(&v_settings_68,c.wait(c.method(this,S("readSettings"),&[])?)?);
store(&v_actual_69,c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"POLLING_RATES")?,c.get(c.wait(c.method(this,S("write"),&[{let v_obj_70=c.obj(&[]);c.copy(v_obj_70,v_settings_68.get())?;
c.set(v_obj_70,S("pollingIndex"),v_pollingIndex_67.get())?;v_obj_70}])?)?,S("pollingIndex"))?)?);
if c.truth(B(!c.eq(v_actual_69.get(),v_rateHz_66.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),{let left=v_actual_69.get();if left.nil(){S("an unknown rate")}else{left}},S(" Hz instead of "),v_rateHz_66.get(),S(" Hz.")])])?);}
return Ok(v_actual_69.get());
}
Ok(U)
}
// Keychron4kHidClient_setLiftOffDistance @ 189
fn v_Keychron4kHidClient_setLiftOffDistance_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lod_72=Cell::new(U);
store(&v_lod_72,arg(args,0));
{
let v_code_73=Cell::new(U);
let v_settings_74=Cell::new(U);
let v_confirmed_75=Cell::new(U);
store(&v_code_73,c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"LOD_BY_LEVEL")?,v_lod_72.get())?);
if c.truth(B(c.eq(v_code_73.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" has no "),v_lod_72.get(),S(" lift-off distance.")])])?);}
store(&v_settings_74,c.wait(c.method(this,S("readSettings"),&[])?)?);
store(&v_confirmed_75,c.get(c.wait(c.method(this,S("write"),&[{let v_obj_76=c.obj(&[]);c.copy(v_obj_76,v_settings_74.get())?;
c.set(v_obj_76,S("lod"),v_code_73.get())?;v_obj_76}])?)?,S("lod"))?);
if c.truth(B(!c.eq(v_confirmed_75.get(),v_code_73.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept lift-off code "),v_confirmed_75.get(),S(".")])])?);}
return Ok(v_lod_72.get());
}
Ok(U)
}
// Keychron4kHidClient_setMotionSync @ 199
fn v_Keychron4kHidClient_setMotionSync_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_78=Cell::new(U);
store(&v_enabled_78,arg(args,0));
{

return Ok(c.method(this,S("writeFlag"),&[S("motionSync"),v_enabled_78.get()])?);
}
Ok(U)
}
// Keychron4kHidClient_setAngleSnapping @ 202
fn v_Keychron4kHidClient_setAngleSnapping_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_80=Cell::new(U);
store(&v_enabled_80,arg(args,0));
{

return Ok(c.method(this,S("writeFlag"),&[S("angleSnapping"),v_enabled_80.get()])?);
}
Ok(U)
}
// Keychron4kHidClient_setRippleControl @ 205
fn v_Keychron4kHidClient_setRippleControl_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_82=Cell::new(U);
store(&v_enabled_82,arg(args,0));
{

return Ok(c.method(this,S("writeFlag"),&[S("rippleControl"),v_enabled_82.get()])?);
}
Ok(U)
}
// Keychron4kHidClient_setDebounceTime @ 208
fn v_Keychron4kHidClient_setDebounceTime_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_debounceMs_84=Cell::new(U);
store(&v_debounceMs_84,arg(args,0));
{
let v_settings_85=Cell::new(U);
let v_confirmed_86=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_debounceMs_84.get()])?));if !c.truth(left){B(c.cmp(v_debounceMs_84.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_debounceMs_84.get(),c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" debounce must be between 0 and "),c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DEBOUNCE_MAX_MS")?,S(" ms.")])])?);
}}
store(&v_settings_85,c.wait(c.method(this,S("readSettings"),&[])?)?);
store(&v_confirmed_86,c.get(c.wait(c.method(this,S("write"),&[{let v_obj_87=c.obj(&[]);c.copy(v_obj_87,v_settings_85.get())?;
c.set(v_obj_87,S("debounceMs"),v_debounceMs_84.get())?;v_obj_87}])?)?,S("debounceMs"))?);
if c.truth(B(!c.eq(v_confirmed_86.get(),v_debounceMs_84.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_86.get(),S(" ms debounce instead of "),v_debounceMs_84.get(),S(" ms.")])])?);}
return Ok(v_confirmed_86.get());
}
Ok(U)
}
// callback @ 233
fn v_callback_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_95=Cell::new(U);
store(&v_resolve_95,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_95.get(),D(150.0)])?)
}
// Keychron4kHidClient_setProfile @ 219
fn v_Keychron4kHidClient_setProfile_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_89=Cell::new(U);
store(&v_profile_89,arg(args,0));
{
let v_packet_90=Cell::new(U);
let v_current_91=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_89.get()])?));if !c.truth(left){B(c.cmp(v_profile_89.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_89.get(),c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"PROFILE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" profile must be between 1 and "),c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"PROFILE_COUNT")?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("readIdentity"),&[])?)?;
store(&v_packet_90,c.call(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"commandPacket")?,U,&[c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"CMD")?,S("profile"))?])?);
let _={let obj=v_packet_90.get();let key=D(4.0);c.set(obj,key,D(c.num(v_profile_89.get())-c.num(D(1.0))))?};
let _=c.wait(c.method(this,S("request"),&[v_packet_90.get(),c.call(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"replyTo")?,U,&[c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"CMD")?,S("profile"))?])?])?)?;
store(&v_current_91,D(-c.num(D(1.0))));
{let v_attempt_93=Cell::new(U);store(&v_attempt_93,D(0.0));'v_loop_92: while c.truth(B(c.cmp(v_attempt_93.get(),D(3.0))<0.0)){c.step()?;'v_loop_92_next: {{

let _={store(&v_current_91,c.get(c.wait(c.method(this,S("readPower"),&[])?)?,S("profile"))?)};
if c.truth(B(c.eq(v_current_91.get(),D(c.num(v_profile_89.get())-c.num(D(1.0)))))){return Ok(v_profile_89.get());}
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_94,false,Some(this),&[])])?)?;
}}let _={let old=v_attempt_93.get();let new=c.add(old,D(1.0));store(&v_attempt_93,new);new};}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" stayed on profile "),c.add(v_current_91.get(),D(1.0)),S(".")])])?);
}
Ok(U)
}
// Keychron4kHidClient_label @ 237
fn v_Keychron4kHidClient_label_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_97: {c.get({let optional=c.get(this,S("identity"))?;if optional.nil(){break 'v_opt_97 U;}optional},S("name"))?};if left.nil(){S("Keychron mouse")}else{left}});
}
Ok(U)
}
// Keychron4kHidClient_writeFlag @ 240
fn v_Keychron4kHidClient_writeFlag_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_flag_99=Cell::new(U);
let v_enabled_100=Cell::new(U);
store(&v_flag_99,arg(args,0));
store(&v_enabled_100,arg(args,1));
{
let v_settings_101=Cell::new(U);
let v_flags_102=Cell::new(U);
let v_confirmed_103=Cell::new(U);
store(&v_settings_101,c.wait(c.method(this,S("readSettings"),&[])?)?);
store(&v_flags_102,{if c.truth(v_enabled_100.get()){D((c.int(c.get(v_settings_101.get(),S("flags"))?)|c.int(c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"FLAG")?,v_flag_99.get())?))as f64)}else{D((c.int(c.get(v_settings_101.get(),S("flags"))?)&c.int(D((!c.int(c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"FLAG")?,v_flag_99.get())?))as f64)))as f64)}});
store(&v_confirmed_103,B(!c.eq(D((c.int(c.get(c.wait(c.method(this,S("write"),&[{let v_obj_104=c.obj(&[]);c.copy(v_obj_104,v_settings_101.get())?;
c.set(v_obj_104,S("flags"),v_flags_102.get())?;v_obj_104}])?)?,S("flags"))?)&c.int(c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"FLAG")?,v_flag_99.get())?))as f64),D(0.0))));
if c.truth(B(!c.eq(v_confirmed_103.get(),v_enabled_100.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_flag_99.get(),S(" "),{if c.truth(v_confirmed_103.get()){S("on")}else{S("off")}},S(".")])])?);}
return Ok(v_confirmed_103.get());
}
Ok(U)
}
// callback @ 255
fn v_callback_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packet_107=caps[0];
let v_dpi_109=Cell::new(U);
let v_stage_110=Cell::new(U);
store(&v_dpi_109,arg(args,0));
store(&v_stage_110,arg(args,1));
{

let _=c.call(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"writeU16")?,U,&[c.val(v_packet_107),c.add(D(8.0),D(c.num(v_stage_110.get())*c.num(D(4.0)))),v_dpi_109.get()])?;
let _=c.call(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"writeU16")?,U,&[c.val(v_packet_107),c.add(D(10.0),D(c.num(v_stage_110.get())*c.num(D(4.0)))),v_dpi_109.get()])?;
}
Ok(U)
}
// callback @ 264
fn v_callback_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_112=Cell::new(U);
store(&v_bytes_112,arg(args,0));
Ok(B(c.eq(D((c.int({let left=c.get(v_bytes_112.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(191.0)))as f64),c.get(c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"CMD")?,S("save"))?,D(0.0))?)))
}
// Keychron4kHidClient_write @ 249
fn v_Keychron4kHidClient_write_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_next_106=Cell::new(U);
store(&v_next_106,arg(args,0));
{
let v_packet_107=c.slot(U);
c.assign(v_packet_107,c.call(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"commandPacket")?,U,&[c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"CMD")?,S("writeSettings"))?])?);
let _={let obj=c.val(v_packet_107);let key=D(4.0);c.set(obj,key,D((c.int(c.get(v_next_106.get(),S("flags"))?)&c.int(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"WRITABLE_FLAGS")?))as f64))?};
let _={let obj=c.val(v_packet_107);let key=D(5.0);c.set(obj,key,{if c.truth(B(c.cmp(c.get(v_next_106.get(),S("pollingIndex"))?,D(0.0))>0.0)){c.add(c.get(v_next_106.get(),S("pollingIndex"))?,D(1.0))}else{D(0.0)}})?};
let _={let obj=c.val(v_packet_107);let key=D(6.0);c.set(obj,key,D(c.num(D((c.int(D(1.0))<<(c.int(c.get(v_next_106.get(),S("stageCount"))?)&31))as f64))-c.num(D(1.0))))?};
let _={let obj=c.val(v_packet_107);let key=D(7.0);c.set(obj,key,c.get(v_next_106.get(),S("activeDpiStage"))?)?};
let _=c.method(c.get(v_next_106.get(),S("dpiStages"))?,S("forEach"),&[c.func(v_callback_108,false,Some(this),&[v_packet_107])])?;
let _={let obj=c.val(v_packet_107);let key=D(43.0);c.set(obj,key,c.get(v_next_106.get(),S("lod"))?)?};
let _=c.call(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"writeU16")?,U,&[c.val(v_packet_107),D(50.0),c.get(v_next_106.get(),S("sleepSeconds"))?])?;
let _=c.call(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"writeU16")?,U,&[c.val(v_packet_107),D(52.0),c.get(v_next_106.get(),S("sleepSeconds"))?])?;
let _={let obj=c.val(v_packet_107);let key=D(54.0);c.set(obj,key,c.get(v_next_106.get(),S("debounceMs"))?)?};
let _=c.wait(c.method(this,S("request"),&[c.val(v_packet_107),c.call(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"replyTo")?,U,&[c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"CMD")?,S("writeSettings"))?])?])?)?;
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"commandPacket")?,U,&[c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"CMD")?,S("save"))?])?,c.func(v_callback_111,false,Some(this),&[])])?)?;
return Ok(c.wait(c.method(this,S("readSettings"),&[])?)?);
}
Ok(U)
}
// Keychron4kHidClient_requireDpi @ 267
fn v_Keychron4kHidClient_requireDpi_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_114=Cell::new(U);
store(&v_dpi_114,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_114.get()])?));if !c.truth(left){B(c.cmp(v_dpi_114.get(),c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_114.get(),c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_114.get())%c.num(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" DPI must be a multiple of "),c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_STEP")?,S(" between "),c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_MIN")?,S(" and "),c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_MAX")?,S(".")])])?);
}}
}
Ok(U)
}
// Keychron4kHidClient_requireStage @ 272
fn v_Keychron4kHidClient_requireStage_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_116=Cell::new(U);
let v_stageCount_117=Cell::new(U);
store(&v_stage_116,arg(args,0));
store(&v_stageCount_117,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_116.get()])?));if !c.truth(left){B(c.cmp(v_stage_116.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_116.get(),v_stageCount_117.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),v_stageCount_117.get(),S(".")])])?);
}}
}
Ok(U)
}
// callback @ 289
fn v_callback_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_124=Cell::new(U);
store(&v_bytes_124,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_124.get(),D(0.0))?,c.get(c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"CMD")?,S("power"))?,D(0.0))?));if c.truth(left){B(c.eq(c.get(v_bytes_124.get(),D(3.0))?,c.get(c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"CMD")?,S("power"))?,D(2.0))?))}else{left}})
}
// callback @ 293
fn v_callback_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 295
fn v_callback_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_127=Cell::new(U);
store(&v_entry_127,arg(args,0));
Ok(B(c.eq(c.get(v_entry_127.get(),S("productId"))?,c.get(c.get(this,S("device"))?,S("productId"))?)))
}
// callback @ 296
fn v_callback_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_modelId_121=caps[0];
let v_entry_129=Cell::new(U);
store(&v_entry_129,arg(args,0));
Ok(B(c.eq(c.get(v_entry_129.get(),S("modelId"))?,c.val(v_modelId_121))))
}
// Keychron4kHidClient_readIdentity @ 284
fn v_Keychron4kHidClient_readIdentity_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_handshake_119=Cell::new(U);
let v_version_120=Cell::new(U);
let v_modelId_121=c.slot(U);
let v_mouse_122=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(c.get(this,S("identity"))?){return Ok(c.get(this,S("identity"))?);}
store(&v_handshake_119,c.wait(c.method(this,S("request"),&[c.call(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"commandPacket")?,U,&[c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"CMD")?,S("power"))?])?,c.func(v_callback_123,false,Some(this),&[]),B(false)])?)?);
if c.truth({let left={let left=B(c.eq(c.get(v_handshake_119.get(),D(6.0))?,D(52.0)));if c.truth(left){B(c.eq(c.get(v_handshake_119.get(),D(7.0))?,D(52.0)))}else{left}};if !c.truth(left){{let left=B(c.eq(c.get(v_handshake_119.get(),D(6.0))?,D(45.0)));if c.truth(left){B(c.eq(c.get(v_handshake_119.get(),D(7.0))?,D(54.0)))}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This Keychron device (product ID 0x"),c.method(c.method(c.get(c.get(this,S("device"))?,S("productId"))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(4.0),S("0")])?,S(") uses the 8K Nordic protocol, but OpenMouse does not know it yet. Please report the ID.")])])?);
}}
store(&v_version_120,c.wait(c.method(c.method(this,S("request"),&[c.call(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"commandPacket")?,U,&[c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"CMD")?,S("version"))?])?,c.call(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"replyTo")?,U,&[c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"CMD")?,S("version"))?])?])?,S("catch"),&[c.func(v_callback_125,false,Some(this),&[])])?)?);
c.assign(v_modelId_121,{if c.truth(v_version_120.get()){c.call(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"readU16")?,U,&[v_version_120.get(),D(4.0)])?}else{D(-c.num(D(1.0)))}});
store(&v_mouse_122,{let left=c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_4K_MICE")?,S("find"),&[c.func(v_callback_126,false,Some(this),&[])])?;if left.nil(){c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_4K_MICE")?,S("find"),&[c.func(v_callback_128,false,Some(this),&[v_modelId_121])])?}else{left}});
let _={let obj=this;let key=S("identity");c.set(obj,key,c.obj(&[(S("name"),{let left='v_opt_130: {c.get({let optional=v_mouse_122.get();if optional.nil(){break 'v_opt_130 U;}optional},S("name"))?};if left.nil(){S("Keychron 4K mouse")}else{left}}),
(S("firmware"),{if c.truth(v_version_120.get()){c.concat(&[S("v"),c.get(v_version_120.get(),D(9.0))?,S("."),D((c.int({let left=c.get(v_version_120.get(),D(8.0))?;if left.nil(){D(0.0)}else{left}})>>(c.int(D(4.0))&31))as f64),S("."),D((c.int({let left=c.get(v_version_120.get(),D(8.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(15.0)))as f64),S("")])}else{Null}})]))?};
return Ok(c.get(this,S("identity"))?);
}
Ok(U)
}
// callback @ 317
fn v_callback_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_132=caps[0];
let v___138=Cell::new(U);
let v_stage_139=Cell::new(U);
store(&v___138,arg(args,0));
store(&v_stage_139,arg(args,1));
Ok(c.call(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"readU16")?,U,&[c.val(v_bytes_132),c.add(D(8.0),D(c.num(v_stage_139.get())*c.num(D(4.0))))])?)
}
// Keychron4kHidClient_readSettings @ 303
fn v_Keychron4kHidClient_readSettings_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_bytes_132=c.slot(U);
let v_stageCount_133=Cell::new(U);
let v_polling_134=Cell::new(U);
let _=c.wait(c.method(this,S("readIdentity"),&[])?)?;
c.assign(v_bytes_132,c.wait(c.method(this,S("request"),&[c.call(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"commandPacket")?,U,&[c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"CMD")?,S("readSettings"))?])?,c.call(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"replyTo")?,U,&[c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"CMD")?,S("readSettings"))?])?])?)?);
store(&v_stageCount_133,D(0.0));
{let v_mask_136=Cell::new(U);store(&v_mask_136,{let left=c.get(c.val(v_bytes_132),D(6.0))?;if left.nil(){D(0.0)}else{left}});'v_loop_135: while c.truth(v_mask_136.get()){c.step()?;'v_loop_135_next: {let _={let old=v_stageCount_133.get();let new=c.add(old,D((c.int(v_mask_136.get())&c.int(D(1.0)))as f64));store(&v_stageCount_133,new);new};}let _={let old=v_mask_136.get();let new=D((c.int(old)>>(c.int(D(1.0))&31))as f64);store(&v_mask_136,new);new};}}
let _={store(&v_stageCount_133,c.method(c.global("Math"),S("min"),&[{let left=v_stageCount_133.get();if !c.truth(left){c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_STAGE_COUNT")?}else{left}},c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_STAGE_COUNT")?])?)};
store(&v_polling_134,{let left=c.get(c.val(v_bytes_132),D(5.0))?;if left.nil(){D(0.0)}else{left}});
return Ok(c.obj(&[(S("flags"),{let left=c.get(c.val(v_bytes_132),D(4.0))?;if left.nil(){D(0.0)}else{left}}),
(S("pollingIndex"),{if c.truth(B(c.cmp(v_polling_134.get(),D(1.0))>0.0)){D(c.num(v_polling_134.get())-c.num(D(1.0)))}else{D(0.0)}}),
(S("stageCount"),v_stageCount_133.get()),
(S("activeDpiStage"),c.method(c.global("Math"),S("min"),&[{let left=c.get(c.val(v_bytes_132),D(7.0))?;if left.nil(){D(0.0)}else{left}},D(c.num(v_stageCount_133.get())-c.num(D(1.0)))])?),
(S("dpiStages"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"DPI_STAGE_COUNT")?)]),c.func(v_callback_137,false,Some(this),&[v_bytes_132])])?),
(S("lod"),{let left=c.get(c.val(v_bytes_132),D(43.0))?;if left.nil(){D(0.0)}else{left}}),
(S("sleepSeconds"),c.call(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"readU16")?,U,&[c.val(v_bytes_132),D(52.0)])?),
(S("debounceMs"),{let left=c.get(c.val(v_bytes_132),D(54.0))?;if left.nil(){D(0.0)}else{left}})]));
}
Ok(U)
}
// Keychron4kHidClient_readPower @ 323
fn v_Keychron4kHidClient_readPower_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_bytes_141=Cell::new(U);
store(&v_bytes_141,c.wait(c.method(this,S("request"),&[c.call(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"commandPacket")?,U,&[c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"CMD")?,S("power"))?])?,c.call(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"replyTo")?,U,&[c.get(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"CMD")?,S("power"))?])?])?)?);
return Ok(c.obj(&[(S("state"),{let left=c.get(v_bytes_141.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}}),
(S("percent"),{let left=c.get(v_bytes_141.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}}),
(S("profile"),c.method(c.global("Math"),S("min"),&[{let left=c.get(v_bytes_141.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}},D(c.num(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"PROFILE_COUNT")?)-c.num(D(1.0)))])?)]));
}
Ok(U)
}
// callback @ 333
fn v_callback_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 336
fn v_callback_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packet_143=caps[0];
let v_reject_154=caps[1];


{

let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.call(c.val(v_reject_154),U,&[c.new_(c.global("Error"),&[{if c.truth(c.get(this,S("receiver"))?){c.concat(&[S("The "),c.get(this,S("label"))?,S(" did not answer through the receiver. Wake the mouse and try again.")])}else{c.concat(&[S("The "),c.get(this,S("label"))?,S(" did not answer command 0x"),'v_opt_156: {{let recv=c.get(c.val(v_packet_143),D(0.0))?;if recv.nil(){break 'v_opt_156 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S(".")])}}])?])?;
}
Ok(U)
}
// callback @ 334
fn v_callback_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_fail_149=caps[0];
let v_packet_143=caps[1];
let v_timeout_148=caps[2];
let v_match_144=caps[3];
let v_resolve_153=Cell::new(U);
let v_reject_154=c.slot(U);
store(&v_resolve_153,arg(args,0));
c.assign(v_reject_154,arg(args,1));
{

let _={c.assign(v_fail_149,c.val(v_reject_154))};
let _={c.assign(v_timeout_148,c.call(c.global("setTimeout"),U,&[c.func(v_callback_155,false,Some(this),&[v_packet_143,v_reject_154]),c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"QUERY_TIMEOUT_MS")?])?)};
let _={let obj=this;let key=S("waiter");c.set(obj,key,c.obj(&[(S("match"),c.val(v_match_144)),
(S("resolve"),v_resolve_153.get()),
(S("reject"),c.val(v_reject_154))]))?};
}
Ok(U)
}
// callback @ 344
fn v_callback_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// Keychron4kHidClient_request @ 328
fn v_Keychron4kHidClient_request_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_143=c.slot(U);
let v_match_144=c.slot(U);
let v_route_145=Cell::new(U);
c.assign(v_packet_143,arg(args,0));
c.assign(v_match_144,arg(args,1));
let v_v_146=arg(args,2);store(&v_route_145,if v_v_146.undef(){B(true)}else{v_v_146});
{
let v_finished_147=Cell::new(U);
let v_timeout_148=c.slot(U);
let v_fail_149=c.slot(U);
let v_response_150=Cell::new(U);
if c.truth(c.get(this,S("waiter"))?){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Another "),c.get(this,S("label"))?,S(" request is already in progress.")])])?);}
store(&v_finished_147,c.new_(c.global("Uint8Array"),&[c.call(c.load("m_orbital_index",super::m_orbital_index::init,"orbitalFinishPacket")?,U,&[c.val(v_packet_143),{let left=c.get(this,S("receiver"))?;if c.truth(left){v_route_145.get()}else{left}}])?])?);
c.assign(v_timeout_148,U);
c.assign(v_fail_149,c.func(v_callback_151,false,Some(this),&[]));
store(&v_response_150,c.new_(c.global("Promise"),&[c.func(v_callback_152,false,Some(this),&[v_fail_149,v_packet_143,v_timeout_148,v_match_144])])?);
let _={let _=c.method(v_response_150.get(),S("catch"),&[c.func(v_callback_157,false,Some(this),&[])])?;U};
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[D(0.0),v_finished_147.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_158=Cell::new(U);store(&v_error_158,caught);{

let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.call(c.val(v_fail_149),U,&[c.new_(c.global("Error"),&[c.concat(&[S("Chrome could not write the "),c.get(this,S("label"))?,S(" HID report. "),{if c.truth(B(c.is_a(v_error_158.get(),c.global("Error")))){c.get(v_error_158.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_158.get()])?}},S("")])])?])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
{let result=(||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(v_response_150.get())?));
}Ok(Flow::Next)})();{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timeout_148)])?;
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 51
fn v_callback_160(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_161=Cell::new(U);
store(&v_event_161,arg(args,0));
{
let v_bytes_162=Cell::new(U);
let v_waiter_163=Cell::new(U);
if c.truth(B(!c.truth(c.get(this,S("waiter"))?))){return Ok(U);}
store(&v_bytes_162,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_161.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_161.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_161.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_161.get(),S("data"))?,S("byteLength"))?)])?])?);
if c.truth(B(!c.truth(c.method(c.get(this,S("waiter"))?,S("match"),&[v_bytes_162.get()])?))){return Ok(U);}
store(&v_waiter_163,c.get(this,S("waiter"))?);
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_163.get(),S("resolve"),&[v_bytes_162.get()])?;
}
Ok(U)
}
// Keychron4kHidClient_fields @ 0
fn v_Keychron4kHidClient_fields_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("receiver");c.set(obj,key,U)?};
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("identity");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_160,false,Some(this),&[]))?};
}
Ok(U)
}
