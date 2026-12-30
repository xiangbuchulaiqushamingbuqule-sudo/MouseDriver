// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/logitech/rgb-effects.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_logitech_rgb_effects","logitechColorLedLighting",c.func(v_logitechColorLedLighting_1,false,None,&[]));
c.define("m_drivers_logitech_rgb_effects","encodeLogitechColorLedEffect",c.func(v_encodeLogitechColorLedEffect_13,false,None,&[]));
c.define("m_drivers_logitech_rgb_effects","logitechRgbMode",c.func(v_logitechRgbMode_19,false,None,&[]));
c.define("m_drivers_logitech_rgb_effects","logitechRgbLighting",c.func(v_logitechRgbLighting_21,false,None,&[]));
c.define("m_drivers_logitech_rgb_effects","encodeLogitechRgbEffect",c.func(v_encodeLogitechRgbEffect_34,false,None,&[]));
c.define("m_drivers_logitech_rgb_effects","ZONE_NAMES",c.obj(&[(S("1"),S("Primary")),
(S("2"),S("Logo")),
(S("3"),S("Left side")),
(S("4"),S("Right side")),
(S("5"),S("Combined")),
(S("6"),S("Primary 1")),
(S("7"),S("Primary 2")),
(S("8"),S("Primary 3")),
(S("9"),S("Primary 4")),
(S("10"),S("Primary 5")),
(S("11"),S("Primary 6"))]));
c.define("m_drivers_logitech_rgb_effects","EFFECT_MODES",c.obj(&[(S("0"),S("Off")),
(S("1"),S("Static")),
(S("3"),S("Cycling")),
(S("4"),S("Wave")),
(S("10"),S("Breathing single")),
(S("21"),S("Cycling")),
(S("22"),S("Wave"))]));
Ok(U)
}
// callback @ 12
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_11=Cell::new(U);
store(&v_value_11,arg(args,0));
Ok(c.method(c.method(v_value_11.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// logitechColorLedLighting @ 5
fn v_logitechColorLedLighting_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_zone_2=Cell::new(U);
let v_raw_3=Cell::new(U);
store(&v_zone_2,arg(args,0));
store(&v_raw_3,arg(args,1));
{
let v_lighting_4=Cell::new(U);
let v_effectId_5=Cell::new(U);
let v_mode_6=Cell::new(U);
let v_color_7=Cell::new(U);
let v_speed_8=Cell::new(U);
store(&v_lighting_4,c.call(c.load("m_drivers_logitech_rgb_effects",super::m_drivers_logitech_rgb_effects::init,"logitechRgbLighting")?,U,&[v_zone_2.get()])?);
if c.truth(B(!c.truth(v_lighting_4.get()))){return Ok(Null);}
store(&v_effectId_5,'v_opt_9: {c.get({let optional=v_raw_3.get();if optional.nil(){break 'v_opt_9 U;}optional},D(0.0))?});
store(&v_mode_6,{if c.truth(B(c.eq(v_effectId_5.get(),U))){Null}else{c.call(c.load("m_drivers_logitech_rgb_effects",super::m_drivers_logitech_rgb_effects::init,"logitechRgbMode")?,U,&[v_effectId_5.get()])?}});
store(&v_color_7,{if c.truth({let left=v_raw_3.get();if c.truth(left){{let left=B(c.eq(v_mode_6.get(),S("Static")));if !c.truth(left){B(c.eq(v_mode_6.get(),S("Breathing single")))}else{left}}}else{left}}){c.concat(&[S("#"),c.method(c.method(c.method(v_raw_3.get(),S("slice"),&[D(1.0),D(4.0)])?,S("map"),&[c.func(v_callback_10,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")])}else{c.get(v_lighting_4.get(),S("color"))?}});
store(&v_speed_8,{if c.truth({let left=v_raw_3.get();if c.truth(left){B(c.eq(v_mode_6.get(),S("Cycling")))}else{left}}){D((c.int(D((c.int({let left=c.get(v_raw_3.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_raw_3.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}}))as f64)}else{{if c.truth({let left=v_raw_3.get();if c.truth(left){B(c.eq(v_mode_6.get(),S("Breathing single")))}else{left}}){D((c.int(D((c.int({let left=c.get(v_raw_3.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_raw_3.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}}))as f64)}else{c.get(v_lighting_4.get(),S("speed"))?}}}});
return Ok({let v_obj_12=c.obj(&[]);c.copy(v_obj_12,v_lighting_4.get())?;
c.set(v_obj_12,S("zone"),{let left=c.get(c.load("m_drivers_logitech_rgb_effects",super::m_drivers_logitech_rgb_effects::init,"ZONE_NAMES")?,c.get(v_zone_2.get(),S("location"))?)?;if left.nil(){c.concat(&[S("Zone "),c.add(c.get(v_zone_2.get(),S("index"))?,D(1.0)),S("")])}else{left}})?;
c.set(v_obj_12,S("mode"),v_mode_6.get())?;
c.set(v_obj_12,S("color"),v_color_7.get())?;
c.set(v_obj_12,S("speed"),v_speed_8.get())?;
c.set(v_obj_12,S("writeOnly"),B(!c.truth(c.get(v_zone_2.get(),S("readable"))?)))?;v_obj_12});
}
Ok(U)
}
// encodeLogitechColorLedEffect @ 19
fn v_encodeLogitechColorLedEffect_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_zone_14=Cell::new(U);
let v_lighting_15=Cell::new(U);
store(&v_zone_14,arg(args,0));
store(&v_lighting_15,arg(args,1));
{
let v_encoded_16=Cell::new(U);
let v_result_17=Cell::new(U);
store(&v_encoded_16,c.call(c.load("m_drivers_logitech_rgb_effects",super::m_drivers_logitech_rgb_effects::init,"encodeLogitechRgbEffect")?,U,&[v_zone_14.get(),v_lighting_15.get()])?);
if c.truth(B(!c.truth(v_encoded_16.get()))){return Ok(Null);}
store(&v_result_17,c.list(&{let mut v_v_18=Vec::new();v_v_18.push(c.get(v_encoded_16.get(),D(0.0))?);v_v_18.push(c.get(v_encoded_16.get(),D(1.0))?);v_v_18.extend(c.items(c.method(v_encoded_16.get(),S("slice"),&[D(2.0),D(12.0)])?)?);v_v_18}));
if c.truth(B(c.eq(c.get(v_lighting_15.get(),S("mode"))?,S("Static")))){let _={let obj=v_result_17.get();let key=D(5.0);c.set(obj,key,D(0.0))?};}
return Ok(v_result_17.get());
}
Ok(U)
}
// logitechRgbMode @ 39
fn v_logitechRgbMode_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effectId_20=Cell::new(U);
store(&v_effectId_20,arg(args,0));
{

return Ok({let left=c.get(c.load("m_drivers_logitech_rgb_effects",super::m_drivers_logitech_rgb_effects::init,"EFFECT_MODES")?,v_effectId_20.get())?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 43
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_26=Cell::new(U);
store(&v_mode_26,arg(args,0));
Ok(B(!c.eq(v_mode_26.get(),Null)))
}
// callback @ 43
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_28=Cell::new(U);
let v_v_29=arg(args,0);store(&v_id_28,c.get(v_v_29,S("id"))?);
Ok(c.call(c.load("m_drivers_logitech_rgb_effects",super::m_drivers_logitech_rgb_effects::init,"logitechRgbMode")?,U,&[v_id_28.get()])?)
}
// callback @ 52
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_31=Cell::new(U);
store(&v_mode_31,arg(args,0));
Ok({let left=B(c.eq(v_mode_31.get(),S("Static")));if !c.truth(left){B(c.eq(v_mode_31.get(),S("Breathing single")))}else{left}})
}
// callback @ 54
fn v_callback_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_33=Cell::new(U);
store(&v_mode_33,arg(args,0));
Ok({let left={let left=B(c.eq(v_mode_33.get(),S("Cycling")));if !c.truth(left){B(c.eq(v_mode_33.get(),S("Wave")))}else{left}};if !c.truth(left){B(c.eq(v_mode_33.get(),S("Breathing single")))}else{left}})
}
// logitechRgbLighting @ 42
fn v_logitechRgbLighting_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_zone_22=Cell::new(U);
store(&v_zone_22,arg(args,0));
{
let v_modes_23=Cell::new(U);
store(&v_modes_23,c.list(&{let mut v_v_24=Vec::new();v_v_24.extend(c.items(c.new_(c.global("Set"),&[c.method(c.method(c.get(v_zone_22.get(),S("effects"))?,S("map"),&[c.func(v_callback_27,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_25,false,Some(this),&[])])?])?)?);v_v_24}));
if c.truth(B(c.eq(c.get(v_modes_23.get(),S("length"))?,D(0.0)))){return Ok(Null);}
return Ok(c.obj(&[(S("zone"),{if c.truth(B(c.eq(c.get(v_zone_22.get(),S("location"))?,D(5.0)))){S("Combined")}else{S("RGB")}}),
(S("modes"),v_modes_23.get()),
(S("mode"),Null),
(S("color"),S("#00ff00")),
(S("color2"),Null),
(S("colorModes"),c.method(v_modes_23.get(),S("filter"),&[c.func(v_callback_30,false,Some(this),&[])])?),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.method(v_modes_23.get(),S("filter"),&[c.func(v_callback_32,false,Some(this),&[])])?),
(S("speeds"),c.list(&[D(1000.0),D(2000.0),D(3000.0),D(5000.0),D(10000.0)])),
(S("speed"),D(5000.0)),
(S("writeOnly"),B(true))]));
}
Ok(U)
}
// callback @ 63
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_36=caps[0];
let v_id_41=Cell::new(U);
let v_v_42=arg(args,0);store(&v_id_41,c.get(v_v_42,S("id"))?);
Ok(B(c.eq(c.call(c.load("m_drivers_logitech_rgb_effects",super::m_drivers_logitech_rgb_effects::init,"logitechRgbMode")?,U,&[v_id_41.get()])?,c.get(c.val(v_lighting_36),S("mode"))?)))
}
// encodeLogitechRgbEffect @ 60
fn v_encodeLogitechRgbEffect_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_zone_35=Cell::new(U);
let v_lighting_36=c.slot(U);
store(&v_zone_35,arg(args,0));
c.assign(v_lighting_36,arg(args,1));
{
let v_effect_37=Cell::new(U);
let v_parameters_38=Cell::new(U);
let v_period_39=Cell::new(U);
if c.truth(B(!c.truth(c.get(c.val(v_lighting_36),S("mode"))?))){return Ok(Null);}
store(&v_effect_37,c.method(c.get(v_zone_35.get(),S("effects"))?,S("find"),&[c.func(v_callback_40,false,Some(this),&[v_lighting_36])])?);
if c.truth(B(!c.truth(v_effect_37.get()))){return Ok(Null);}
store(&v_parameters_38,c.new_(c.global("Uint8Array"),&[D(10.0)])?);
if c.truth({let left=B(c.eq(c.get(c.val(v_lighting_36),S("mode"))?,S("Static")));if !c.truth(left){B(c.eq(c.get(c.val(v_lighting_36),S("mode"))?,S("Breathing single")))}else{left}}){{
let v_color_43=Cell::new(U);
store(&v_color_43,c.method(c.global("Number"),S("parseInt"),&[c.method({let left=c.get(c.val(v_lighting_36),S("color"))?;if left.nil(){S("#00ff00")}else{left}},S("slice"),&[D(1.0)])?,D(16.0)])?);
let _={let obj=v_parameters_38.get();let key=D(0.0);c.set(obj,key,D((c.int(D((c.int(v_color_43.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_parameters_38.get();let key=D(1.0);c.set(obj,key,D((c.int(D((c.int(v_color_43.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_parameters_38.get();let key=D(2.0);c.set(obj,key,D((c.int(v_color_43.get())&c.int(D(255.0)))as f64))?};
}}
store(&v_period_39,{let left=c.get(c.val(v_lighting_36),S("speed"))?;if left.nil(){{let left=c.get(v_effect_37.get(),S("period"))?;if !c.truth(left){D(5000.0)}else{left}}}else{left}});
if c.truth(B(c.eq(c.get(c.val(v_lighting_36),S("mode"))?,S("Cycling")))){{

let _={let obj=v_parameters_38.get();let key=D(5.0);c.set(obj,key,D((c.int(D((c.int(v_period_39.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_parameters_38.get();let key=D(6.0);c.set(obj,key,D((c.int(v_period_39.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_parameters_38.get();let key=D(7.0);c.set(obj,key,D(100.0))?};
}}else{if c.truth(B(c.eq(c.get(c.val(v_lighting_36),S("mode"))?,S("Wave")))){{

let _={let obj=v_parameters_38.get();let key=D(6.0);c.set(obj,key,D((c.int(D((c.int(v_period_39.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_parameters_38.get();let key=D(7.0);c.set(obj,key,D((c.int(v_period_39.get())&c.int(D(255.0)))as f64))?};
}}else{if c.truth(B(c.eq(c.get(c.val(v_lighting_36),S("mode"))?,S("Breathing single")))){{

let _={let obj=v_parameters_38.get();let key=D(3.0);c.set(obj,key,D((c.int(D((c.int(v_period_39.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_parameters_38.get();let key=D(4.0);c.set(obj,key,D((c.int(v_period_39.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_parameters_38.get();let key=D(6.0);c.set(obj,key,D(100.0))?};
}}else{if c.truth(B(c.eq(c.get(c.val(v_lighting_36),S("mode"))?,S("Static")))){{

let _={let obj=v_parameters_38.get();let key=D(3.0);c.set(obj,key,D(2.0))?};
}}}}}
return Ok(c.list(&{let mut v_v_44=Vec::new();v_v_44.push(c.get(v_zone_35.get(),S("index"))?);v_v_44.push(c.get(v_effect_37.get(),S("index"))?);v_v_44.extend(c.items(v_parameters_38.get())?);v_v_44.push(D(1.0));v_v_44}));
}
Ok(U)
}
