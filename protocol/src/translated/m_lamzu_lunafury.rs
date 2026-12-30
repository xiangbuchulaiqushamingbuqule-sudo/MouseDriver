// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// lamzu/lunafury.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_lamzu_lunafury","whole",c.func(v_whole_1,false,None,&[]));
c.define("m_lamzu_lunafury","lunafuryDecodeAngle",c.func(v_lunafuryDecodeAngle_6,false,None,&[]));
c.define("m_lamzu_lunafury","lunafuryDecodeLightning",c.func(v_lunafuryDecodeLightning_9,false,None,&[]));
c.define("m_lamzu_lunafury","lunafuryDecodeButtonDebounce",c.func(v_lunafuryDecodeButtonDebounce_11,false,None,&[]));
c.define("m_lamzu_lunafury","lunafuryDecodeWheelGuard",c.func(v_lunafuryDecodeWheelGuard_15,false,None,&[]));
c.define("m_lamzu_lunafury","BUTTON_ID",c.obj(&[(S("left"),D(1.0)),
(S("right"),D(2.0)),
(S("middle"),D(3.0))]));
c.define("m_lamzu_lunafury","request",c.func(v_callback_19,false,Some(this),&[]));
c.define("m_lamzu_lunafury","LUNAFURY_READ",c.obj(&[(S("angle"),c.func(v_callback_24,false,Some(this),&[])),
(S("lightning"),c.func(v_callback_26,false,Some(this),&[])),
(S("buttonDebounce"),c.func(v_callback_28,false,Some(this),&[])),
(S("wheelGuard"),c.func(v_callback_31,false,Some(this),&[]))]));
c.define("m_lamzu_lunafury","LUNAFURY_WRITE",c.obj(&[(S("angle"),c.func(v_callback_33,false,None,&[])),
(S("lightning"),c.func(v_callback_36,false,None,&[])),
(S("buttonDebounce"),c.func(v_callback_39,false,None,&[])),
(S("wheelGuard"),c.func(v_callback_43,false,None,&[]))]));
Ok(U)
}
// whole @ 12
fn v_whole_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_2=Cell::new(U);
let v_min_3=Cell::new(U);
let v_max_4=Cell::new(U);
let v_label_5=Cell::new(U);
store(&v_value_2,arg(args,0));
store(&v_min_3,arg(args,1));
store(&v_max_4,arg(args,2));
store(&v_label_5,arg(args,3));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_2.get()])?));if !c.truth(left){B(c.cmp(v_value_2.get(),v_min_3.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_2.get(),v_max_4.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_label_5.get(),S(" must be a whole number between "),v_min_3.get(),S(" and "),v_max_4.get(),S(".")])])?);
}}
}
Ok(U)
}
// lunafuryDecodeAngle @ 50
fn v_lunafuryDecodeAngle_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_7=Cell::new(U);
store(&v_payload_7,arg(args,0));
{
let v_angle_8=Cell::new(U);
if c.truth({let left=B(!c.truth(v_payload_7.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_7.get(),S("length"))?,D(2.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_angle_8,{if c.truth(B(c.cmp(c.get(v_payload_7.get(),D(1.0))?,D(127.0))>0.0)){D(c.num(c.get(v_payload_7.get(),D(1.0))?)-c.num(D(256.0)))}else{c.get(v_payload_7.get(),D(1.0))?}});
return Ok({if c.truth({let left=B(c.cmp(v_angle_8.get(),D(-c.num(D(30.0))))>=0.0);if c.truth(left){B(c.cmp(v_angle_8.get(),D(30.0))<=0.0)}else{left}}){v_angle_8.get()}else{Null}});
}
Ok(U)
}
// lunafuryDecodeLightning @ 56
fn v_lunafuryDecodeLightning_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_10=Cell::new(U);
store(&v_payload_10,arg(args,0));
{

return Ok({if c.truth({let left={let left=v_payload_10.get();if c.truth(left){B(c.cmp(c.get(v_payload_10.get(),S("length"))?,D(2.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(v_payload_10.get(),D(1.0))?,D(2.0))<=0.0)}else{left}}){c.get(v_payload_10.get(),D(1.0))?}else{U}});
}
Ok(U)
}
// lunafuryDecodeButtonDebounce @ 60
fn v_lunafuryDecodeButtonDebounce_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_12=Cell::new(U);
let v_button_13=Cell::new(U);
store(&v_payload_12,arg(args,0));
store(&v_button_13,arg(args,1));
{
let v_value_14=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(v_payload_12.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_12.get(),S("length"))?,D(5.0))<0.0)}else{left}};if !c.truth(left){B(!c.eq(c.get(v_payload_12.get(),D(2.0))?,c.get(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"BUTTON_ID")?,v_button_13.get())?))}else{left}}){return Ok(U);}
store(&v_value_14,D((c.int(D((c.int(c.get(v_payload_12.get(),D(3.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_payload_12.get(),D(4.0))?))as f64));
return Ok({if c.truth({let left=B(c.cmp(v_value_14.get(),{if c.truth(B(c.eq(v_button_13.get(),S("middle")))){D(1.0)}else{D(0.0)}})>=0.0);if c.truth(left){B(c.cmp(v_value_14.get(),{if c.truth(B(c.eq(v_button_13.get(),S("middle")))){D(30.0)}else{D(15.0)}})<=0.0)}else{left}}){v_value_14.get()}else{U}});
}
Ok(U)
}
// lunafuryDecodeWheelGuard @ 67
fn v_lunafuryDecodeWheelGuard_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_16=Cell::new(U);
store(&v_payload_16,arg(args,0));
{
let v_windowMs_17=Cell::new(U);
let v_enabled_18=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(v_payload_16.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_16.get(),S("length"))?,D(4.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_payload_16.get(),D(1.0))?,D(1.0))>0.0)}else{left}}){return Ok(U);}
store(&v_windowMs_17,D((c.int(D((c.int(c.get(v_payload_16.get(),D(2.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_payload_16.get(),D(3.0))?))as f64));
store(&v_enabled_18,B(c.eq(c.get(v_payload_16.get(),D(1.0))?,D(1.0))));
if c.truth({let left=B(!c.truth({let left={let left=B(c.cmp(v_windowMs_17.get(),D(20.0))>=0.0);if c.truth(left){B(c.cmp(v_windowMs_17.get(),D(200.0))<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(v_windowMs_17.get())%c.num(D(20.0))),D(0.0)))}else{left}}));if c.truth(left){B(!c.truth({let left=B(!c.truth(v_enabled_18.get()));if c.truth(left){B(c.eq(v_windowMs_17.get(),D(0.0)))}else{left}}))}else{left}}){return Ok(U);}
return Ok(c.obj(&[(S("enabled"),v_enabled_18.get()),
(S("windowMs"),v_windowMs_17.get())]));
}
Ok(U)
}
// callback @ 2
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_page_20=Cell::new(U);
let v_command_21=Cell::new(U);
let v_length_22=Cell::new(U);
let v_args_23=Cell::new(U);
store(&v_page_20,arg(args,0));
store(&v_command_21,arg(args,1));
store(&v_length_22,arg(args,2));
store(&v_args_23,arg(args,3));
{

let _=c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"whole")?,U,&[c.get(v_args_23.get(),D(0.0))?,D(1.0),D(255.0),S("Profile ID")])?;
return Ok(c.obj(&[(S("target"),D(2.0)),
(S("page"),v_page_20.get()),
(S("command"),v_command_21.get()),
(S("length"),v_length_22.get()),
(S("args"),v_args_23.get())]));
}
Ok(U)
}
// callback @ 7
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_25=Cell::new(U);
store(&v_profile_25,arg(args,0));
Ok(c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"request")?,U,&[D(1.0),D(148.0),D(2.0),c.list(&[v_profile_25.get()])])?)
}
// callback @ 8
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_27=Cell::new(U);
store(&v_profile_27,arg(args,0));
Ok(c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"request")?,U,&[D(0.0),D(152.0),D(4.0),c.list(&[v_profile_27.get()])])?)
}
// callback @ 9
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_29=Cell::new(U);
let v_button_30=Cell::new(U);
store(&v_profile_29,arg(args,0));
store(&v_button_30,arg(args,1));
Ok(c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"request")?,U,&[D(0.0),D(146.0),D(19.0),c.list(&[v_profile_29.get(),D(0.0),c.get(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"BUTTON_ID")?,v_button_30.get())?])])?)
}
// callback @ 10
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_32=Cell::new(U);
store(&v_profile_32,arg(args,0));
Ok(c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"request")?,U,&[D(0.0),D(153.0),D(4.0),c.list(&[v_profile_32.get()])])?)
}
// callback @ 18
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_34=Cell::new(U);
let v_degrees_35=Cell::new(U);
store(&v_profile_34,arg(args,0));
store(&v_degrees_35,arg(args,1));
{

let _=c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"whole")?,U,&[v_degrees_35.get(),D(-c.num(D(30.0))),D(30.0),S("Sensor angle")])?;
return Ok(c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"request")?,U,&[D(1.0),D(20.0),D(2.0),c.list(&[v_profile_34.get(),D((c.int(v_degrees_35.get())&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
// callback @ 22
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_37=Cell::new(U);
let v_mode_38=Cell::new(U);
store(&v_profile_37,arg(args,0));
store(&v_mode_38,arg(args,1));
{

let _=c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"whole")?,U,&[v_mode_38.get(),D(0.0),D(2.0),S("Lightning Trigger mode")])?;
return Ok(c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"request")?,U,&[D(0.0),D(24.0),D(4.0),c.list(&[v_profile_37.get(),v_mode_38.get()])])?);
}
Ok(U)
}
// callback @ 26
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_40=Cell::new(U);
let v_button_41=Cell::new(U);
let v_milliseconds_42=Cell::new(U);
store(&v_profile_40,arg(args,0));
store(&v_button_41,arg(args,1));
store(&v_milliseconds_42,arg(args,2));
{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"BUTTON_ID")?,v_button_41.get()])?))){return Err(c.new_(c.global("Error"),&[S("Unknown LunaFury button.")])?);}
let _=c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"whole")?,U,&[v_milliseconds_42.get(),{if c.truth(B(c.eq(v_button_41.get(),S("middle")))){D(1.0)}else{D(0.0)}},{if c.truth(B(c.eq(v_button_41.get(),S("middle")))){D(30.0)}else{D(15.0)}},S("Button latency")])?;
return Ok(c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"request")?,U,&[D(0.0),D(18.0),D(19.0),c.list(&[v_profile_40.get(),D(0.0),c.get(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"BUTTON_ID")?,v_button_41.get())?,D(0.0),v_milliseconds_42.get(),D(0.0),D(0.0),D(0.0),v_milliseconds_42.get(),D(0.0),D(0.0),D(0.0),D(20.0),D(0.0),D(0.0),D(0.0),D(20.0),D(0.0),D(0.0)])])?);
}
Ok(U)
}
// callback @ 37
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_44=Cell::new(U);
let v_guard_45=Cell::new(U);
store(&v_profile_44,arg(args,0));
store(&v_guard_45,arg(args,1));
{

if c.truth(B(!c.eq(S(c.typeof_(c.get(v_guard_45.get(),S("enabled"))?)),S("boolean")))){return Err(c.new_(c.global("Error"),&[S("Wheel guard needs an on/off value.")])?);}
if c.truth({let left=B(!c.truth(c.get(v_guard_45.get(),S("enabled"))?));if c.truth(left){B(c.eq(c.get(v_guard_45.get(),S("windowMs"))?,D(0.0)))}else{left}}){return Ok(c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"request")?,U,&[D(0.0),D(25.0),D(4.0),c.list(&[v_profile_44.get(),D(0.0),D(0.0),D(0.0)])])?);}
let _=c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"whole")?,U,&[c.get(v_guard_45.get(),S("windowMs"))?,D(20.0),D(200.0),S("Wheel guard window")])?;
if c.truth(B(!c.eq(D(c.num(c.get(v_guard_45.get(),S("windowMs"))?)%c.num(D(20.0))),D(0.0)))){return Err(c.new_(c.global("Error"),&[S("Wheel guard window must use 20 ms steps.")])?);}
return Ok(c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"request")?,U,&[D(0.0),D(25.0),D(4.0),c.list(&[v_profile_44.get(),{if c.truth(c.get(v_guard_45.get(),S("enabled"))?){D(1.0)}else{D(0.0)}},D(0.0),c.get(v_guard_45.get(),S("windowMs"))?])])?);
}
Ok(U)
}
