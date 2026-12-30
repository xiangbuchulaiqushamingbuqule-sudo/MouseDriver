// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// hitscan/buttons.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_hitscan_buttons","bytes",c.func(v_bytes_1,false,None,&[]));
c.define("m_hitscan_buttons","hitscanEncodeButton",c.func(v_hitscanEncodeButton_5,false,None,&[]));
c.define("m_hitscan_buttons","hitscanDecodeButton",c.func(v_hitscanDecodeButton_10,false,None,&[]));
c.define("m_hitscan_buttons","hitscanButtonActionForLabel",c.func(v_hitscanButtonActionForLabel_19,false,None,&[]));
c.define("m_hitscan_buttons","hitscanButtonLabel",c.func(v_hitscanButtonLabel_25,false,None,&[]));
c.define("m_hitscan_buttons","HITSCAN_BUTTON_CATEGORY",c.obj(&[(S("disabled"),D(0.0)),
(S("mouse"),D(1.0)),
(S("dpi"),D(2.0)),
(S("shortcut"),D(5.0)),
(S("macro"),D(6.0)),
(S("pollingSwitch"),D(7.0))]));
c.define("m_hitscan_buttons","HITSCAN_MOUSE_BUTTON",c.obj(&[(S("left"),D(1.0)),
(S("right"),D(2.0)),
(S("middle"),D(4.0)),
(S("back"),D(8.0)),
(S("forward"),D(16.0))]));
c.define("m_hitscan_buttons","HITSCAN_DPI_BUTTON",c.obj(&[(S("loop"),D(1.0)),
(S("up"),D(2.0)),
(S("down"),D(3.0))]));
c.define("m_hitscan_buttons","HITSCAN_BUTTON_NAMES",c.list(&[S("Left"),S("Right"),S("Middle"),S("Forward"),S("Back"),S("DPI")]));
c.define("m_hitscan_buttons","HITSCAN_BUTTON_OPTIONS",c.literal("[[\"Left Click\",{\"kind\":\"mouse\",\"button\":\"left\"}],[\"Right Click\",{\"kind\":\"mouse\",\"button\":\"right\"}],[\"Middle Click\",{\"kind\":\"mouse\",\"button\":\"middle\"}],[\"Backward\",{\"kind\":\"mouse\",\"button\":\"back\"}],[\"Forward\",{\"kind\":\"mouse\",\"button\":\"forward\"}],[\"DPI Loop\",{\"kind\":\"dpi\",\"action\":\"loop\"}],[\"DPI+\",{\"kind\":\"dpi\",\"action\":\"up\"}],[\"DPI-\",{\"kind\":\"dpi\",\"action\":\"down\"}],[\"Polling Rate Switch\",{\"kind\":\"pollingSwitch\"}],[\"Disable\",{\"kind\":\"disabled\"}]]")?);
Ok(U)
}
// callback @ 10
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_4=Cell::new(U);
store(&v_value_4,arg(args,0));
Ok({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_4.get()])?));if !c.truth(left){B(c.cmp(v_value_4.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_4.get(),D(255.0))>0.0)}else{left}})
}
// bytes @ 9
fn v_bytes_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_values_2=Cell::new(U);
store(&v_values_2,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.get(v_values_2.get(),S("length"))?,D(3.0)));if !c.truth(left){c.method(v_values_2.get(),S("some"),&[c.func(v_callback_3,false,Some(this),&[])])?}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("A Hitscan button action requires three bytes.")])?);
}}
return Ok(c.list(&[c.get(v_values_2.get(),D(0.0))?,c.get(v_values_2.get(),D(1.0))?,c.get(v_values_2.get(),D(2.0))?]));
}
Ok(U)
}
// hitscanEncodeButton @ 16
fn v_hitscanEncodeButton_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_6=Cell::new(U);
store(&v_action_6,arg(args,0));
{

'v_switch_7:{let disc=c.get(v_action_6.get(),S("kind"))?;let start=if c.eq(disc,S("disabled")){0}else if c.eq(disc,S("mouse")){1}else if c.eq(disc,S("dpi")){2}else if c.eq(disc,S("pollingSwitch")){3}else if c.eq(disc,S("shortcut")){4}else if c.eq(disc,S("macro")){5}else if c.eq(disc,S("unknown")){6}else {7};if start<=0 {return Ok(c.list(&[D(0.0),D(0.0),D(0.0)]));}
if start<=1 {return Ok(c.call(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"bytes")?,U,&[c.list(&[D(1.0),c.get(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"HITSCAN_MOUSE_BUTTON")?,c.get(v_action_6.get(),S("button"))?)?,D(0.0)])])?);}
if start<=2 {return Ok(c.call(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"bytes")?,U,&[c.list(&[D(2.0),c.get(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"HITSCAN_DPI_BUTTON")?,c.get(v_action_6.get(),S("action"))?)?,D(0.0)])])?);}
if start<=3 {return Ok(c.list(&[D(7.0),D(0.0),D(0.0)]));}
if start<=4 {return Ok(c.call(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"bytes")?,U,&[c.list(&{let mut v_v_8=Vec::new();v_v_8.push(D(5.0));v_v_8.extend(c.items(c.get(v_action_6.get(),S("parameters"))?)?);v_v_8})])?);}
if start<=5 {return Ok(c.call(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"bytes")?,U,&[c.list(&{let mut v_v_9=Vec::new();v_v_9.push(D(6.0));v_v_9.extend(c.items(c.get(v_action_6.get(),S("parameters"))?)?);v_v_9})])?);}
if start<=6 {return Ok(c.call(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"bytes")?,U,&[c.get(v_action_6.get(),S("bytes"))?])?);}}
}
Ok(U)
}
// callback @ 40
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_raw_12=caps[0];
let v_key_15=Cell::new(U);
store(&v_key_15,arg(args,0));
Ok(B(c.eq(c.get(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"HITSCAN_MOUSE_BUTTON")?,v_key_15.get())?,c.get(c.val(v_raw_12),D(1.0))?)))
}
// callback @ 46
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_raw_12=caps[0];
let v_key_18=Cell::new(U);
store(&v_key_18,arg(args,0));
Ok(B(c.eq(c.get(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"HITSCAN_DPI_BUTTON")?,v_key_18.get())?,c.get(c.val(v_raw_12),D(1.0))?)))
}
// hitscanDecodeButton @ 28
fn v_hitscanDecodeButton_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_values_11=Cell::new(U);
store(&v_values_11,arg(args,0));
{
let v_raw_12=c.slot(U);
c.assign(v_raw_12,c.call(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"bytes")?,U,&[c.method(c.global("Array"),S("from"),&[v_values_11.get()])?])?);
if c.truth({let left=B(c.eq(c.get(c.val(v_raw_12),D(0.0))?,D(5.0)));if !c.truth(left){B(c.eq(c.get(c.val(v_raw_12),D(0.0))?,D(6.0)))}else{left}}){{

return Ok(c.obj(&[(S("kind"),{if c.truth(B(c.eq(c.get(c.val(v_raw_12),D(0.0))?,D(5.0)))){S("shortcut")}else{S("macro")}}),
(S("parameters"),c.list(&[c.get(c.val(v_raw_12),D(1.0))?,c.get(c.val(v_raw_12),D(2.0))?]))]));
}}
if c.truth(B(c.eq(c.get(c.val(v_raw_12),D(2.0))?,D(0.0)))){{

if c.truth({let left=B(c.eq(c.get(c.val(v_raw_12),D(0.0))?,D(0.0)));if c.truth(left){B(c.eq(c.get(c.val(v_raw_12),D(1.0))?,D(0.0)))}else{left}}){return Ok(c.obj(&[(S("kind"),S("disabled"))]));}
if c.truth({let left=B(c.eq(c.get(c.val(v_raw_12),D(0.0))?,D(7.0)));if c.truth(left){B(c.eq(c.get(c.val(v_raw_12),D(1.0))?,D(0.0)))}else{left}}){return Ok(c.obj(&[(S("kind"),S("pollingSwitch"))]));}
if c.truth(B(c.eq(c.get(c.val(v_raw_12),D(0.0))?,D(1.0)))){{
let v_button_13=Cell::new(U);
store(&v_button_13,c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"HITSCAN_MOUSE_BUTTON")?])?,S("find"),&[c.func(v_callback_14,false,Some(this),&[v_raw_12])])?);
if c.truth(v_button_13.get()){return Ok(c.obj(&[(S("kind"),S("mouse")),
(S("button"),v_button_13.get())]));}
}}
if c.truth(B(c.eq(c.get(c.val(v_raw_12),D(0.0))?,D(2.0)))){{
let v_action_16=Cell::new(U);
store(&v_action_16,c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"HITSCAN_DPI_BUTTON")?])?,S("find"),&[c.func(v_callback_17,false,Some(this),&[v_raw_12])])?);
if c.truth(v_action_16.get()){return Ok(c.obj(&[(S("kind"),S("dpi")),
(S("action"),v_action_16.get())]));}
}}
}}
return Ok(c.obj(&[(S("kind"),S("unknown")),
(S("bytes"),c.val(v_raw_12))]));
}
Ok(U)
}
// callback @ 73
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_20=caps[0];
let v_name_23=Cell::new(U);
let v_v_24=arg(args,0);store(&v_name_23,c.get(v_v_24,D(0.0))?);
Ok(B(c.eq(v_name_23.get(),c.val(v_label_20))))
}
// hitscanButtonActionForLabel @ 72
fn v_hitscanButtonActionForLabel_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_20=c.slot(U);
c.assign(v_label_20,arg(args,0));
{

return Ok({let left='v_opt_21: {c.get({let optional=c.method(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"HITSCAN_BUTTON_OPTIONS")?,S("find"),&[c.func(v_callback_22,false,Some(this),&[v_label_20])])?;if optional.nil(){break 'v_opt_21 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 82
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_29=Cell::new(U);
store(&v_b_29,arg(args,0));
Ok(c.method(c.method(v_b_29.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// callback @ 84
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encoded_27=caps[0];
let v_byte_35=Cell::new(U);
let v_index_36=Cell::new(U);
store(&v_byte_35,arg(args,0));
store(&v_index_36,arg(args,1));
Ok(B(c.eq(v_byte_35.get(),c.get(c.val(v_encoded_27),v_index_36.get())?)))
}
// callback @ 84
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encoded_27=caps[0];
let v_option_32=Cell::new(U);
let v_v_33=arg(args,0);store(&v_option_32,c.get(v_v_33,D(1.0))?);
Ok(c.method(c.call(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"hitscanEncodeButton")?,U,&[v_option_32.get()])?,S("every"),&[c.func(v_callback_34,false,Some(this),&[v_encoded_27])])?)
}
// hitscanButtonLabel @ 76
fn v_hitscanButtonLabel_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_26=Cell::new(U);
store(&v_action_26,arg(args,0));
{
let v_encoded_27=c.slot(U);
if c.truth(B(c.eq(c.get(v_action_26.get(),S("kind"))?,S("shortcut")))){return Ok(S("Shortcut"));}
if c.truth(B(c.eq(c.get(v_action_26.get(),S("kind"))?,S("macro")))){return Ok(S("Macro"));}
if c.truth(B(c.eq(c.get(v_action_26.get(),S("kind"))?,S("unknown")))){return Ok(c.concat(&[S("Unknown ("),c.method(c.method(c.get(v_action_26.get(),S("bytes"))?,S("map"),&[c.func(v_callback_28,false,Some(this),&[])])?,S("join"),&[S(" ")])?,S(")")]));}
c.assign(v_encoded_27,c.call(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"hitscanEncodeButton")?,U,&[v_action_26.get()])?);
return Ok({let left='v_opt_30: {c.get({let optional=c.method(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"HITSCAN_BUTTON_OPTIONS")?,S("find"),&[c.func(v_callback_31,false,Some(this),&[v_encoded_27])])?;if optional.nil(){break 'v_opt_30 U;}optional},D(0.0))?};if left.nil(){S("Unknown")}else{left}});
}
Ok(U)
}
