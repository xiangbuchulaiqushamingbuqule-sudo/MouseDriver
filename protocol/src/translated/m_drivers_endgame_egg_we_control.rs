// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/endgame/egg-we-control.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_endgame_egg_we_control","isEggWeClient",c.func(v_isEggWeClient_1,false,None,&[]));
c.define("m_drivers_endgame_egg_we_control","eggWeIsSupported",c.func(v_eggWeIsSupported_3,false,None,&[]));
c.define("m_drivers_endgame_egg_we_control","eggWeSupportScore",c.func(v_eggWeSupportScore_5,false,None,&[]));
c.define("m_drivers_endgame_egg_we_control","eggWeCreate",c.func(v_eggWeCreate_7,false,None,&[]));
c.define("m_drivers_endgame_egg_we_control","eggWePickDevices",c.func(v_eggWePickDevices_9,false,None,&[]));
c.define("m_drivers_endgame_egg_we_control","eggWeFromAuthorized",c.func(v_eggWeFromAuthorized_11,false,None,&[]));
c.define("m_drivers_endgame_egg_we_control","eggWeAuthorizedPool",c.func(v_eggWeAuthorizedPool_13,true,None,&[]));
c.define("m_drivers_endgame_egg_we_control","eggWePrepare",c.func(v_eggWePrepare_21,true,None,&[]));
c.define("m_drivers_endgame_egg_we_control","eggWeMergeLogicalDevices",c.func(v_eggWeMergeLogicalDevices_25,false,None,&[]));
c.define("m_drivers_endgame_egg_we_control","eggWeResolveConnect",c.func(v_eggWeResolveConnect_32,true,None,&[]));
c.define("m_drivers_endgame_egg_we_control","eggWeOwnsDevice",c.func(v_eggWeOwnsDevice_41,false,None,&[]));
c.define("m_drivers_endgame_egg_we_control","EGG_WE_HID_FILTERS",c.list(&[c.obj(&[(S("vendorId"),D(13159.0)),
(S("usagePage"),D(65282.0))]),c.obj(&[(S("vendorId"),D(13159.0)),
(S("usagePage"),D(65281.0))]),c.obj(&[(S("vendorId"),D(13159.0)),
(S("usagePage"),D(65284.0))]),c.obj(&[(S("vendorId"),D(13159.0))])]));
c.define("m_drivers_endgame_egg_we_control","EGG_WE_DISPLAY_NAME",S("Endgame Gear OP1we"));
Ok(U)
}
// isEggWeClient @ 16
fn v_isEggWeClient_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_client_2=Cell::new(U);
store(&v_client_2,arg(args,0));
{

return Ok(B(c.is_a(v_client_2.get(),c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?)));
}
Ok(U)
}
// eggWeIsSupported @ 19
fn v_eggWeIsSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

return Ok(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("isSupported"),&[v_device_4.get()])?);
}
Ok(U)
}
// eggWeSupportScore @ 22
fn v_eggWeSupportScore_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_6=Cell::new(U);
store(&v_device_6,arg(args,0));
{

return Ok(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("supportScore"),&[v_device_6.get()])?);
}
Ok(U)
}
// eggWeCreate @ 25
fn v_eggWeCreate_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_8=Cell::new(U);
store(&v_device_8,arg(args,0));
{

return Ok(c.new_(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,&[v_device_8.get()])?);
}
Ok(U)
}
// eggWePickDevices @ 29
fn v_eggWePickDevices_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_devices_10=Cell::new(U);
store(&v_devices_10,arg(args,0));
{

return Ok(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("pickDevices"),&[v_devices_10.get()])?);
}
Ok(U)
}
// eggWeFromAuthorized @ 32
fn v_eggWeFromAuthorized_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_devices_12=Cell::new(U);
store(&v_devices_12,arg(args,0));
{

return Ok(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("fromAuthorizedDevices"),&[v_devices_12.get()])?);
}
Ok(U)
}
// callback @ 40
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_17=Cell::new(U);
let v_index_18=Cell::new(U);
let v_list_19=Cell::new(U);
store(&v_device_17,arg(args,0));
store(&v_index_18,arg(args,1));
store(&v_list_19,arg(args,2));
Ok(B(c.eq(c.method(v_list_19.get(),S("indexOf"),&[v_device_17.get()])?,v_index_18.get())))
}
// eggWeAuthorizedPool @ 36
fn v_eggWeAuthorizedPool_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_selected_14=Cell::new(U);
store(&v_selected_14,arg(args,0));
{
let v_granted_15=Cell::new(U);
store(&v_granted_15,{if c.truth({let left=B(!c.eq(S(c.typeof_(c.global("navigator"))),S("undefined")));if c.truth(left){c.get(c.global("navigator"),S("hid"))?}else{left}}){c.wait(c.method(c.get(c.global("navigator"),S("hid"))?,S("getDevices"),&[])?)?}else{c.list(&[])}});
return Ok(c.method(c.list(&{let mut v_v_20=Vec::new();v_v_20.extend(c.items(v_selected_14.get())?);v_v_20.extend(c.items(v_granted_15.get())?);v_v_20}),S("filter"),&[c.func(v_callback_16,false,Some(this),&[])])?);
}
Ok(U)
}
// eggWePrepare @ 42
fn v_eggWePrepare_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_client_22=Cell::new(U);
let v_devices_23=Cell::new(U);
store(&v_client_22,arg(args,0));
store(&v_devices_23,arg(args,1));
{
let v_all_24=Cell::new(U);
store(&v_all_24,{let left=v_devices_23.get();if left.nil(){{if c.truth({let left=B(!c.eq(S(c.typeof_(c.global("navigator"))),S("undefined")));if c.truth(left){c.get(c.global("navigator"),S("hid"))?}else{left}}){c.wait(c.method(c.get(c.global("navigator"),S("hid"))?,S("getDevices"),&[])?)?}else{c.list(&[])}}}else{left}});
let _=c.method(v_client_22.get(),S("bindPeers"),&[v_all_24.get()])?;
}
Ok(U)
}
// callback @ 54
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_isOtherSupported_27=caps[0];
let v_device_30=Cell::new(U);
store(&v_device_30,arg(args,0));
Ok({let left=c.call(c.val(v_isOtherSupported_27),U,&[v_device_30.get()])?;if c.truth(left){B(!c.truth(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("isSupported"),&[v_device_30.get()])?))}else{left}})
}
// eggWeMergeLogicalDevices @ 53
fn v_eggWeMergeLogicalDevices_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_all_26=Cell::new(U);
let v_isOtherSupported_27=c.slot(U);
store(&v_all_26,arg(args,0));
c.assign(v_isOtherSupported_27,arg(args,1));
{
let v_nonWe_28=Cell::new(U);
store(&v_nonWe_28,c.method(v_all_26.get(),S("filter"),&[c.func(v_callback_29,false,Some(this),&[v_isOtherSupported_27])])?);
return Ok(c.list(&{let mut v_v_31=Vec::new();v_v_31.extend(c.items(v_nonWe_28.get())?);v_v_31.extend(c.items(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("pickDevices"),&[v_all_26.get()])?)?);v_v_31}));
}
Ok(U)
}
// eggWeResolveConnect @ 60
fn v_eggWeResolveConnect_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_eventDevice_33=Cell::new(U);
let v_active_34=Cell::new(U);
let v_activeDevice_35=Cell::new(U);
let v_allDevices_36=Cell::new(U);
store(&v_eventDevice_33,arg(args,0));
store(&v_active_34,arg(args,1));
store(&v_activeDevice_35,arg(args,2));
store(&v_allDevices_36,arg(args,3));
{
let v_preferred_37=Cell::new(U);
let v_weClient_38=Cell::new(U);
store(&v_preferred_37,c.get(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("pickDevices"),&[v_allDevices_36.get()])?,D(0.0))?);
if c.truth(B(!c.truth(v_preferred_37.get()))){return Ok(c.obj(&[(S("action"),S("ignore"))]));}
if c.truth({let left='v_opt_39: {{let recv=v_active_34.get();if recv.nil(){break 'v_opt_39 U;}c.method(recv,S("ownsDevice"),&[v_eventDevice_33.get()])?}};if !c.truth(left){B(c.eq(v_activeDevice_35.get(),v_preferred_37.get()))}else{left}}){{

if c.truth(v_active_34.get()){{

let _=c.method(v_active_34.get(),S("bindPeers"),&[v_allDevices_36.get()])?;
return Ok(c.obj(&[(S("action"),S("refresh")),
(S("client"),v_active_34.get())]));
}}
return Ok(c.obj(&[(S("action"),S("ignore"))]));
}}
if c.truth(B(!c.eq(v_preferred_37.get(),v_eventDevice_33.get()))){{
let v_next_40=Cell::new(U);
store(&v_next_40,c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("fromAuthorizedDevices"),&[v_allDevices_36.get()])?);
if c.truth({let left=B(!c.truth(v_next_40.get()));if !c.truth(left){B(c.eq(c.get(v_next_40.get(),S("device"))?,v_activeDevice_35.get()))}else{left}}){return Ok(c.obj(&[(S("action"),S("ignore"))]));}
return Ok(c.obj(&[(S("action"),S("activate")),
(S("client"),v_next_40.get()),
(S("reason"),S("path"))]));
}}
if c.truth(B(c.eq(v_activeDevice_35.get(),v_preferred_37.get()))){return Ok(c.obj(&[(S("action"),S("ignore"))]));}
store(&v_weClient_38,c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("fromAuthorizedDevices"),&[v_allDevices_36.get()])?);
if c.truth(B(!c.truth(v_weClient_38.get()))){return Ok(c.obj(&[(S("action"),S("ignore"))]));}
return Ok(c.obj(&[(S("action"),S("activate")),
(S("client"),v_weClient_38.get()),
(S("reason"),S("new"))]));
}
Ok(U)
}
// eggWeOwnsDevice @ 84
fn v_eggWeOwnsDevice_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_client_42=Cell::new(U);
let v_device_43=Cell::new(U);
store(&v_client_42,arg(args,0));
store(&v_device_43,arg(args,1));
{

return Ok({let left='v_opt_44: {{let recv=v_client_42.get();if recv.nil(){break 'v_opt_44 U;}c.method(recv,S("ownsDevice"),&[v_device_43.get()])?}};if left.nil(){B(false)}else{left}});
}
Ok(U)
}
