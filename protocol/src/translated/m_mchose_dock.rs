// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// mchose/dock.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_mchose_dock","mchoseDockEncode",c.func(v_mchoseDockEncode_1,false,None,&[]));
c.define("m_mchose_dock","mchoseDockPayload",c.func(v_mchoseDockPayload_9,false,None,&[]));
c.define("m_mchose_dock","mchoseDockDecodeLighting",c.func(v_mchoseDockDecodeLighting_12,false,None,&[]));
c.define("m_mchose_dock","mchoseDockEncodeLighting",c.func(v_mchoseDockEncodeLighting_14,false,None,&[]));
c.define("m_mchose_dock","mchoseDockModeLabel",c.func(v_mchoseDockModeLabel_16,false,None,&[]));
c.define("m_mchose_dock","mchoseDockEffectFor",c.func(v_mchoseDockEffectFor_22,false,None,&[]));
c.define("m_mchose_dock","mchoseDockColorToHex",c.func(v_mchoseDockColorToHex_28,false,None,&[]));
c.define("m_mchose_dock","mchoseDockColorFromHex",c.func(v_mchoseDockColorFromHex_32,false,None,&[]));
c.define("m_mchose_dock","MCHOSE_DOCK_PRODUCT_ID",D(4114.0));
c.define("m_mchose_dock","MCHOSE_DOCK_USAGE_PAGE",D(65280.0));
c.define("m_mchose_dock","MCHOSE_DOCK_USAGE",D(1.0));
c.define("m_mchose_dock","MCHOSE_DOCK_REPORT_ID",D(0.0));
c.define("m_mchose_dock","MCHOSE_DOCK_FRAME_LENGTH",D(63.0));
c.define("m_mchose_dock","MCHOSE_DOCK_PAYLOAD_OFFSET",D(6.0));
c.define("m_mchose_dock","START",D(170.0));
c.define("m_mchose_dock","REQUEST",D(0.0));
c.define("m_mchose_dock","RESPONSE",D(2.0));
c.define("m_mchose_dock","MCHOSE_DOCK_COMMAND",c.obj(&[(S("readLighting"),D(7.0)),
(S("writeLighting"),D(39.0))]));
c.define("m_mchose_dock","MCHOSE_DOCK_EFFECT",c.obj(&[(S("static"),D(0.0)),
(S("breathing"),D(1.0)),
(S("shining"),D(2.0)),
(S("cycling"),D(3.0)),
(S("flow"),D(4.0)),
(S("music"),D(5.0))]));
c.define("m_mchose_dock","MCHOSE_DOCK_MODE_LABELS",c.list(&[c.list(&[c.get(c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_EFFECT")?,S("static"))?,S("Static")]),c.list(&[c.get(c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_EFFECT")?,S("breathing"))?,S("Breathing single")]),c.list(&[c.get(c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_EFFECT")?,S("shining"))?,S("Spectrum")]),c.list(&[c.get(c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_EFFECT")?,S("cycling"))?,S("Cycling")]),c.list(&[c.get(c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_EFFECT")?,S("flow"))?,S("Wave")]),c.list(&[c.get(c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_EFFECT")?,S("music"))?,S("Reactive")])]));
c.define("m_mchose_dock","MCHOSE_DOCK_COLOR_MODES",c.list(&[S("Static"),S("Breathing single")]));
c.define("m_mchose_dock","MCHOSE_DOCK_LEVELS",c.list(&[D(0.0),D(1.0),D(2.0),D(3.0),D(4.0)]));
c.define("m_mchose_dock","clampByte",c.func(v_callback_36,false,Some(this),&[]));
Ok(U)
}
// callback @ 41
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frame_5=caps[0];
let v_value_7=Cell::new(U);
let v_index_8=Cell::new(U);
store(&v_value_7,arg(args,0));
store(&v_index_8,arg(args,1));
{

let _={let obj=c.val(v_frame_5);let key=c.add(c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_PAYLOAD_OFFSET")?,v_index_8.get());c.set(obj,key,D((c.int(v_value_7.get())&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// mchoseDockEncode @ 33
fn v_mchoseDockEncode_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_2=Cell::new(U);
let v_params_3=Cell::new(U);
store(&v_command_2,arg(args,0));
let v_v_4=arg(args,1);store(&v_params_3,if v_v_4.undef(){c.list(&[])}else{v_v_4});
{
let v_frame_5=c.slot(U);
c.assign(v_frame_5,c.new_(c.global("Uint8Array"),&[c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_FRAME_LENGTH")?])?);
let _={let obj=c.val(v_frame_5);let key=D(0.0);c.set(obj,key,c.load("m_mchose_dock",super::m_mchose_dock::init,"START")?)?};
let _={let obj=c.val(v_frame_5);let key=D(1.0);c.set(obj,key,v_command_2.get())?};
let _={let obj=c.val(v_frame_5);let key=D(2.0);c.set(obj,key,c.load("m_mchose_dock",super::m_mchose_dock::init,"REQUEST")?)?};
let _={let obj=c.val(v_frame_5);let key=D(3.0);c.set(obj,key,D(0.0))?};
let _={let obj=c.val(v_frame_5);let key=D(4.0);c.set(obj,key,D(0.0))?};
let _={let obj=c.val(v_frame_5);let key=D(5.0);c.set(obj,key,c.get(v_params_3.get(),S("length"))?)?};
let _=c.method(v_params_3.get(),S("forEach"),&[c.func(v_callback_6,false,Some(this),&[v_frame_5])])?;
return Ok(c.val(v_frame_5));
}
Ok(U)
}
// mchoseDockPayload @ 45
fn v_mchoseDockPayload_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_10=Cell::new(U);
let v_command_11=Cell::new(U);
store(&v_raw_10,arg(args,0));
store(&v_command_11,arg(args,1));
{

if c.truth(B(c.cmp(c.get(v_raw_10.get(),S("length"))?,c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_PAYLOAD_OFFSET")?)<=0.0)){return Ok(Null);}
if c.truth({let left=B(!c.eq(c.get(v_raw_10.get(),D(0.0))?,c.load("m_mchose_dock",super::m_mchose_dock::init,"START")?));if !c.truth(left){B(!c.eq(c.get(v_raw_10.get(),D(1.0))?,v_command_11.get()))}else{left}}){return Ok(Null);}
if c.truth({let left=B(!c.eq(c.get(v_raw_10.get(),D(2.0))?,c.load("m_mchose_dock",super::m_mchose_dock::init,"RESPONSE")?));if c.truth(left){B(!c.eq(c.get(v_raw_10.get(),D(2.0))?,c.load("m_mchose_dock",super::m_mchose_dock::init,"REQUEST")?))}else{left}}){return Ok(Null);}
return Ok(c.method(v_raw_10.get(),S("subarray"),&[c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_PAYLOAD_OFFSET")?])?);
}
Ok(U)
}
// mchoseDockDecodeLighting @ 84
fn v_mchoseDockDecodeLighting_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_13=Cell::new(U);
store(&v_payload_13,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_13.get(),S("length"))?,D(30.0))<0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("enabled"),B(c.eq(c.get(v_payload_13.get(),D(0.0))?,D(1.0)))),
(S("effect"),{let left=c.get(v_payload_13.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}),
(S("effectCount"),{let left=c.get(v_payload_13.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}}),
(S("speed"),{let left=c.get(v_payload_13.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}}),
(S("brightness"),{let left=c.get(v_payload_13.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}),
(S("musicSync"),B(c.eq(c.get(v_payload_13.get(),D(5.0))?,D(1.0)))),
(S("color"),c.list(&[{let left=c.get(v_payload_13.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_payload_13.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_payload_13.get(),D(8.0))?;if left.nil(){D(0.0)}else{left}}])),
(S("direction"),{let left=c.get(v_payload_13.get(),D(29.0))?;if left.nil(){D(0.0)}else{left}})]));
}
Ok(U)
}
// mchoseDockEncodeLighting @ 102
fn v_mchoseDockEncodeLighting_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_state_15=Cell::new(U);
store(&v_state_15,arg(args,0));
{

return Ok(c.call(c.load("m_mchose_dock",super::m_mchose_dock::init,"mchoseDockEncode")?,U,&[c.get(c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_COMMAND")?,S("writeLighting"))?,c.list(&[{if c.truth(c.get(v_state_15.get(),S("enabled"))?){D(1.0)}else{D(0.0)}},c.get(v_state_15.get(),S("effect"))?,c.get(v_state_15.get(),S("effectCount"))?,c.get(v_state_15.get(),S("speed"))?,c.get(v_state_15.get(),S("brightness"))?,{if c.truth(c.get(v_state_15.get(),S("musicSync"))?){D(1.0)}else{D(0.0)}},c.get(c.get(v_state_15.get(),S("color"))?,D(0.0))?,c.get(c.get(v_state_15.get(),S("color"))?,D(1.0))?,c.get(c.get(v_state_15.get(),S("color"))?,D(2.0))?,c.get(v_state_15.get(),S("direction"))?])])?);
}
Ok(U)
}
// callback @ 117
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_effect_17=caps[0];
let v_id_20=Cell::new(U);
let v_v_21=arg(args,0);store(&v_id_20,c.get(v_v_21,D(0.0))?);
Ok(B(c.eq(v_id_20.get(),c.val(v_effect_17))))
}
// mchoseDockModeLabel @ 116
fn v_mchoseDockModeLabel_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_17=c.slot(U);
c.assign(v_effect_17,arg(args,0));
{

return Ok({let left='v_opt_18: {c.get({let optional=c.method(c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_MODE_LABELS")?,S("find"),&[c.func(v_callback_19,false,Some(this),&[v_effect_17])])?;if optional.nil(){break 'v_opt_18 U;}optional},D(1.0))?};if left.nil(){S("Static")}else{left}});
}
Ok(U)
}
// callback @ 120
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_23=caps[0];
let v_name_26=Cell::new(U);
let v_v_27=arg(args,0);store(&v_name_26,c.get(v_v_27,D(1.0))?);
Ok(B(c.eq(v_name_26.get(),c.val(v_label_23))))
}
// mchoseDockEffectFor @ 119
fn v_mchoseDockEffectFor_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_23=c.slot(U);
c.assign(v_label_23,arg(args,0));
{

return Ok({let left='v_opt_24: {c.get({let optional=c.method(c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_MODE_LABELS")?,S("find"),&[c.func(v_callback_25,false,Some(this),&[v_label_23])])?;if optional.nil(){break 'v_opt_24 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 124
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_c_31=Cell::new(U);
store(&v_c_31,arg(args,0));
Ok(c.method(c.method(c.call(c.load("m_mchose_dock",super::m_mchose_dock::init,"clampByte")?,U,&[v_c_31.get()])?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// mchoseDockColorToHex @ 123
fn v_mchoseDockColorToHex_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_29=Cell::new(U);
store(&v_color_29,arg(args,0));
{

return Ok(c.concat(&[S("#"),c.method(c.method(v_color_29.get(),S("map"),&[c.func(v_callback_30,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]));
}
Ok(U)
}
// mchoseDockColorFromHex @ 126
fn v_mchoseDockColorFromHex_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hex_33=Cell::new(U);
store(&v_hex_33,arg(args,0));
{
let v_match_34=Cell::new(U);
let v_value_35=Cell::new(U);
store(&v_match_34,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[c.method(v_hex_33.get(),S("trim"),&[])?])?);
if c.truth(B(!c.truth(v_match_34.get()))){return Ok(Null);}
store(&v_value_35,c.call(c.global("parseInt"),U,&[c.get(v_match_34.get(),D(1.0))?,D(16.0)])?);
return Ok(c.list(&[D((c.int(D((c.int(v_value_35.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_35.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_value_35.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// callback @ 122
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_37=Cell::new(U);
store(&v_value_37,arg(args,0));
Ok(c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(255.0),c.method(c.global("Math"),S("round"),&[v_value_37.get()])?])?])?)
}
