// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/mchose/dock-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_mchose_dock_hid","REPLY_TIMEOUT_MS",D(700.0));
c.define("m_drivers_mchose_dock_hid","WRITE_SETTLE_MS",D(400.0));
c.define("m_drivers_mchose_dock_hid","READ_ATTEMPTS",D(6.0));
c.define("m_drivers_mchose_dock_hid","delay",c.func(v_callback_1,false,Some(this),&[]));
c.define("m_drivers_mchose_dock_hid","MchoseDockHidClient",{let class=c.class("MchoseDockHidClient",U,c.func(v_MchoseDockHidClient_fields_67,false,None,&[]),c.func(v_MchoseDockHidClient_constructor_5,false,None,&[]),&[(true,false,"isSupported",c.func(v_MchoseDockHidClient_isSupported_7,false,None,&[])),
(false,false,"open",c.func(v_MchoseDockHidClient_open_12,true,None,&[])),
(false,false,"close",c.func(v_MchoseDockHidClient_close_13,true,None,&[])),
(false,false,"startNotifications",c.func(v_MchoseDockHidClient_startNotifications_14,true,None,&[])),
(false,false,"displayName",c.func(v_MchoseDockHidClient_displayName_15,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_MchoseDockHidClient_getDpiOptions_17,false,None,&[])),
(false,false,"request",c.func(v_MchoseDockHidClient_request_18,false,None,&[])),
(false,false,"readLighting",c.func(v_MchoseDockHidClient_readLighting_40,true,None,&[])),
(false,false,"readStatus",c.func(v_MchoseDockHidClient_readStatus_43,true,None,&[])),
(false,false,"toMouseLighting",c.func(v_MchoseDockHidClient_toMouseLighting_45,false,None,&[])),
(false,false,"setLighting",c.func(v_MchoseDockHidClient_setLighting_54,true,None,&[]))]);class});
Ok(U)
}
// callback @ 14
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_2=caps[0];
let v_resolve_4=Cell::new(U);
store(&v_resolve_4,arg(args,0));
{

let _=c.call(c.global("setTimeout"),U,&[v_resolve_4.get(),c.val(v_ms_2)])?;
}
Ok(U)
}
// callback @ 14
fn v_callback_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_2=c.slot(U);
c.assign(v_ms_2,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_3,false,Some(this),&[v_ms_2])])?)
}
// MchoseDockHidClient_constructor @ 19
fn v_MchoseDockHidClient_constructor_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_6=Cell::new(U);
store(&v_device_6,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_6.get())?};
}
Ok(U)
}
// callback @ 23
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_search_9=caps[0];
let v_collection_11=Cell::new(U);
store(&v_collection_11,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_11.get(),S("usagePage"))?,c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_11.get(),S("usage"))?,c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_USAGE")?))}else{left}};if !c.truth(left){c.method(c.get(v_collection_11.get(),S("children"))?,S("some"),&[c.val(v_search_9)])?}else{left}})
}
// MchoseDockHidClient_isSupported @ 22
fn v_MchoseDockHidClient_isSupported_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_8=Cell::new(U);
store(&v_device_8,arg(args,0));
{
let v_search_9=c.slot(U);
c.assign(v_search_9,c.func(v_callback_10,false,Some(this),&[v_search_9]));
return Ok({let left={let left=B(c.eq(c.get(v_device_8.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("mchose"))?));if c.truth(left){B(c.eq(c.get(v_device_8.get(),S("productId"))?,c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_PRODUCT_ID")?))}else{left}};if c.truth(left){c.method(c.get(v_device_8.get(),S("collections"))?,S("some"),&[c.val(v_search_9)])?}else{left}});
}
Ok(U)
}
// MchoseDockHidClient_open @ 30
fn v_MchoseDockHidClient_open_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// MchoseDockHidClient_close @ 34
fn v_MchoseDockHidClient_close_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("lastKnown");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// MchoseDockHidClient_startNotifications @ 40
fn v_MchoseDockHidClient_startNotifications_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// MchoseDockHidClient_displayName @ 43
fn v_MchoseDockHidClient_displayName_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_16: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_16 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){S("MCHOSE MagDock")}else{left}});
}
Ok(U)
}
// MchoseDockHidClient_getDpiOptions @ 47
fn v_MchoseDockHidClient_getDpiOptions_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[]));
}
Ok(U)
}
// callback @ 56
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_listener_32=caps[0];
let v_resolve_30=caps[1];


{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_32)])?;
let _=c.call(c.val(v_resolve_30),U,&[Null])?;
}
Ok(U)
}
// callback @ 60
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_19=caps[0];
let v_timer_31=caps[1];
let v_listener_32=caps[2];
let v_resolve_30=caps[3];
let v_event_35=Cell::new(U);
store(&v_event_35,arg(args,0));
{
let v_report_36=Cell::new(U);
let v_payload_37=Cell::new(U);
store(&v_report_36,v_event_35.get());
store(&v_payload_37,c.call(c.load("m_mchose_dock",super::m_mchose_dock::init,"mchoseDockPayload")?,U,&[c.new_(c.global("Uint8Array"),&[c.get(c.get(v_report_36.get(),S("data"))?,S("buffer"))?])?,c.val(v_command_19)])?);
if c.truth(B(!c.truth(v_payload_37.get()))){return Ok(U);}
let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_31)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_32)])?;
let _=c.call(c.val(v_resolve_30),U,&[v_payload_37.get()])?;
}
Ok(U)
}
// callback @ 70
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_31=caps[0];
let v_listener_32=caps[1];
let v_resolve_30=caps[2];


{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_31)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_32)])?;
let _=c.call(c.val(v_resolve_30),U,&[Null])?;
}
Ok(U)
}
// callback @ 55
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_19=caps[0];
let v_frame_25=caps[1];
let v_resolve_30=c.slot(U);
c.assign(v_resolve_30,arg(args,0));
{
let v_timer_31=c.slot(U);
let v_listener_32=c.slot(U);
c.assign(v_timer_31,c.call(c.global("setTimeout"),U,&[c.func(v_callback_33,false,Some(this),&[v_listener_32,v_resolve_30]),c.load("m_drivers_mchose_dock_hid",super::m_drivers_mchose_dock_hid::init,"REPLY_TIMEOUT_MS")?])?);
c.assign(v_listener_32,c.func(v_callback_34,false,Some(this),&[v_command_19,v_timer_31,v_listener_32,v_resolve_30]));
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.val(v_listener_32)])?;
let _=c.method(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_REPORT_ID")?,c.val(v_frame_25)])?,S("catch"),&[c.func(v_callback_38,false,Some(this),&[v_timer_31,v_listener_32,v_resolve_30])])?;
}
Ok(U)
}
// callback @ 52
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_19=caps[0];
let v_params_20=caps[1];


{
let v_frame_25=c.slot(U);
c.assign(v_frame_25,c.call(c.load("m_mchose_dock",super::m_mchose_dock::init,"mchoseDockEncode")?,U,&[c.val(v_command_19),c.val(v_params_20)])?);
{let v_attempt_27=Cell::new(U);store(&v_attempt_27,D(0.0));'v_loop_26: while c.truth(B(c.cmp(v_attempt_27.get(),c.load("m_drivers_mchose_dock_hid",super::m_drivers_mchose_dock_hid::init,"READ_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_26_next: {{
let v_reply_28=Cell::new(U);
store(&v_reply_28,c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_29,false,Some(this),&[v_command_19,v_frame_25])])?)?);
if c.truth(v_reply_28.get()){return Ok(v_reply_28.get());}
}}let _={let old=v_attempt_27.get();let new=c.add(old,D(1.0));store(&v_attempt_27,new);new};}}
return Ok(Null);
}
Ok(U)
}
// callback @ 82
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// MchoseDockHidClient_request @ 51
fn v_MchoseDockHidClient_request_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_19=c.slot(U);
let v_params_20=c.slot(U);
c.assign(v_command_19,arg(args,0));
let v_v_21=arg(args,1);c.assign(v_params_20,if v_v_21.undef(){c.list(&[])}else{v_v_21});
{
let v_run_22=Cell::new(U);
let v_next_23=Cell::new(U);
store(&v_run_22,c.func(v_callback_24,true,Some(this),&[v_command_19,v_params_20]));
store(&v_next_23,c.method(c.get(this,S("queue"))?,S("then"),&[v_run_22.get(),v_run_22.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_next_23.get(),S("catch"),&[c.func(v_callback_39,false,Some(this),&[])])?)?};
return Ok(v_next_23.get());
}
Ok(U)
}
// MchoseDockHidClient_readLighting @ 85
fn v_MchoseDockHidClient_readLighting_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_41=Cell::new(U);
let v_decoded_42=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_payload_41,c.wait(c.method(this,S("request"),&[c.get(c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_COMMAND")?,S("readLighting"))?])?)?);
store(&v_decoded_42,{if c.truth(v_payload_41.get()){c.call(c.load("m_mchose_dock",super::m_mchose_dock::init,"mchoseDockDecodeLighting")?,U,&[v_payload_41.get()])?}else{Null}});
if c.truth(v_decoded_42.get()){let _={let obj=this;let key=S("lastKnown");c.set(obj,key,v_decoded_42.get())?};}
return Ok(v_decoded_42.get());
}
Ok(U)
}
// MchoseDockHidClient_readStatus @ 93
fn v_MchoseDockHidClient_readStatus_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_lighting_44=Cell::new(U);
store(&v_lighting_44,c.wait(c.method(this,S("readLighting"),&[])?)?);
return Ok(c.obj(&[(S("brand"),S("MCHOSE")),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("pollingRateHz"),D(0.0)),
(S("activeProfile"),Null),
(S("liftOffDistance"),Null),
(S("connectionType"),S("Wired")),
(S("firmware"),c.list(&[])),
(S("lighting"),{if c.truth(v_lighting_44.get()){c.method(this,S("toMouseLighting"),&[v_lighting_44.get()])?}else{U}}),
(S("ui"),c.obj(&[(S("family"),S("mchose-dock")),
(S("settingsReady"),B(false)),
(S("defaultDisplayName"),S("MCHOSE MagDock")),
(S("statusNote"),{if c.truth(v_lighting_44.get()){S("Charging base — lighting only. The A7 mice have no LEDs of their own.")}else{S("Charging base — the lighting state could not be read.")}})]))]));
}
Ok(U)
}
// callback @ 121
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_49=Cell::new(U);
let v_v_50=arg(args,0);store(&v_label_49,c.get(v_v_50,D(1.0))?);
Ok(v_label_49.get())
}
// MchoseDockHidClient_toMouseLighting @ 120
fn v_MchoseDockHidClient_toMouseLighting_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_state_46=Cell::new(U);
store(&v_state_46,arg(args,0));
{
let v_modes_47=Cell::new(U);
store(&v_modes_47,c.method(c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_MODE_LABELS")?,S("map"),&[c.func(v_callback_48,false,Some(this),&[])])?);
return Ok(c.obj(&[(S("zone"),S("Base")),
(S("modes"),c.list(&{let mut v_v_51=Vec::new();v_v_51.push(S("Off"));v_v_51.extend(c.items(v_modes_47.get())?);v_v_51})),
(S("mode"),{if c.truth(c.get(v_state_46.get(),S("enabled"))?){c.call(c.load("m_mchose_dock",super::m_mchose_dock::init,"mchoseDockModeLabel")?,U,&[c.get(v_state_46.get(),S("effect"))?])?}else{S("Off")}}),
(S("color"),c.call(c.load("m_mchose_dock",super::m_mchose_dock::init,"mchoseDockColorToHex")?,U,&[c.get(v_state_46.get(),S("color"))?])?),
(S("color2"),Null),
(S("colorModes"),c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_COLOR_MODES")?),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[])),
(S("speeds"),c.list(&{let mut v_v_52=Vec::new();v_v_52.extend(c.items(c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_LEVELS")?)?);v_v_52})),
(S("speed"),c.get(v_state_46.get(),S("speed"))?),
(S("brightness"),c.get(v_state_46.get(),S("brightness"))?),
(S("brightnessLevels"),c.list(&{let mut v_v_53=Vec::new();v_v_53.extend(c.items(c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_LEVELS")?)?);v_v_53}))]));
}
Ok(U)
}
// callback @ 161
fn v_callback_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frame_61=caps[0];


{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_REPORT_ID")?,c.val(v_frame_61)])?)?;
let _=c.wait(c.call(c.load("m_drivers_mchose_dock_hid",super::m_drivers_mchose_dock_hid::init,"delay")?,U,&[c.load("m_drivers_mchose_dock_hid",super::m_drivers_mchose_dock_hid::init,"WRITE_SETTLE_MS")?])?)?;
}
Ok(U)
}
// callback @ 166
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// MchoseDockHidClient_setLighting @ 141
fn v_MchoseDockHidClient_setLighting_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_next_55=Cell::new(U);
store(&v_next_55,arg(args,0));
{
let v_current_56=Cell::new(U);
let v_off_57=Cell::new(U);
let v_effect_58=Cell::new(U);
let v_color_59=Cell::new(U);
let v_state_60=Cell::new(U);
let v_frame_61=c.slot(U);
let v_send_62=Cell::new(U);
let v_queued_63=Cell::new(U);
let v_after_64=Cell::new(U);
store(&v_current_56,{let left=c.get(this,S("lastKnown"))?;if left.nil(){c.wait(c.method(this,S("readLighting"),&[])?)?}else{left}});
if c.truth(B(!c.truth(v_current_56.get()))){return Err(c.new_(c.global("Error"),&[S("The dock did not report its lighting state.")])?);}
store(&v_off_57,B(c.eq(c.get(v_next_55.get(),S("mode"))?,S("Off"))));
store(&v_effect_58,{if c.truth(v_off_57.get()){c.get(v_current_56.get(),S("effect"))?}else{{let left=c.call(c.load("m_mchose_dock",super::m_mchose_dock::init,"mchoseDockEffectFor")?,U,&[{let left=c.get(v_next_55.get(),S("mode"))?;if left.nil(){S("")}else{left}}])?;if left.nil(){c.get(v_current_56.get(),S("effect"))?}else{left}}}});
store(&v_color_59,{if c.truth(c.get(v_next_55.get(),S("color"))?){c.call(c.load("m_mchose_dock",super::m_mchose_dock::init,"mchoseDockColorFromHex")?,U,&[c.get(v_next_55.get(),S("color"))?])?}else{Null}});
store(&v_state_60,c.obj(&[(S("enabled"),B(!c.truth(v_off_57.get()))),
(S("effect"),v_effect_58.get()),
(S("effectCount"),c.get(v_current_56.get(),S("effectCount"))?),
(S("speed"),{let left=c.get(v_next_55.get(),S("speed"))?;if left.nil(){c.get(v_current_56.get(),S("speed"))?}else{left}}),
(S("brightness"),{let left=c.get(v_next_55.get(),S("brightness"))?;if left.nil(){c.get(v_current_56.get(),S("brightness"))?}else{left}}),
(S("musicSync"),B(c.eq(v_effect_58.get(),c.call(c.load("m_mchose_dock",super::m_mchose_dock::init,"mchoseDockEffectFor")?,U,&[S("Reactive")])?))),
(S("color"),{let left=v_color_59.get();if left.nil(){c.get(v_current_56.get(),S("color"))?}else{left}}),
(S("direction"),c.get(v_current_56.get(),S("direction"))?)]));
let _=c.wait(c.method(this,S("open"),&[])?)?;
c.assign(v_frame_61,c.call(c.load("m_mchose_dock",super::m_mchose_dock::init,"mchoseDockEncodeLighting")?,U,&[v_state_60.get()])?);
store(&v_send_62,c.func(v_callback_65,true,Some(this),&[v_frame_61]));
store(&v_queued_63,c.method(c.get(this,S("queue"))?,S("then"),&[v_send_62.get(),v_send_62.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_queued_63.get(),S("catch"),&[c.func(v_callback_66,false,Some(this),&[])])?)?};
let _=c.wait(v_queued_63.get())?;
store(&v_after_64,c.wait(c.method(this,S("readLighting"),&[])?)?);
if c.truth(B(!c.truth(v_after_64.get()))){return Err(c.new_(c.global("Error"),&[S("The dock did not confirm the lighting change.")])?);}
if c.truth({let left=B(!c.eq(c.get(v_after_64.get(),S("enabled"))?,c.get(v_state_60.get(),S("enabled"))?));if !c.truth(left){{let left=c.get(v_state_60.get(),S("enabled"))?;if c.truth(left){B(!c.eq(c.get(v_after_64.get(),S("effect"))?,c.get(v_state_60.get(),S("effect"))?))}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The dock did not accept the lighting change.")])?);
}}
}
Ok(U)
}
// MchoseDockHidClient_fields @ 0
fn v_MchoseDockHidClient_fields_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("lastKnown");c.set(obj,key,Null)?};
}
Ok(U)
}
