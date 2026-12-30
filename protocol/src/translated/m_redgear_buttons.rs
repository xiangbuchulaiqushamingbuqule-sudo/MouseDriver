// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// redgear/buttons.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_redgear_buttons","spans",c.func(v_spans_1,false,None,&[]));
c.define("m_redgear_buttons","actionAt",c.func(v_actionAt_13,false,None,&[]));
c.define("m_redgear_buttons","redgearDecodeButtons",c.func(v_redgearDecodeButtons_27,false,None,&[]));
c.define("m_redgear_buttons","redgearEncodeButton",c.func(v_redgearEncodeButton_37,false,None,&[]));
c.define("m_redgear_buttons","X13_BUTTON_NAMES",c.list(&[S("Left"),S("Right"),S("Middle"),S("DPI"),S("Forward"),S("Back")]));
c.define("m_redgear_buttons","X13_BUTTON_ACTIONS",c.list(&[S("Left click"),S("Right click"),S("Middle click"),S("Back"),S("Forward"),S("DPI cycle")]));
c.define("m_redgear_buttons","masks",c.obj(&[(S("Left click"),D(1.0)),
(S("Right click"),D(2.0)),
(S("Middle click"),D(4.0)),
(S("Back"),D(8.0)),
(S("Forward"),D(16.0))]));
Ok(U)
}
// callback @ 28
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_2=caps[0];
let v___5=Cell::new(U);
let v_i_6=Cell::new(U);
store(&v___5,arg(args,0));
store(&v_i_6,arg(args,1));
Ok(D((c.int(c.get(c.val(v_payload_2),D(c.num(v_i_6.get())*c.num(D(2.0))))?)|c.int(D((c.int(c.get(c.val(v_payload_2),c.add(D(c.num(v_i_6.get())*c.num(D(2.0))),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64))
}
// callback @ 30
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_offsets_3=caps[0];
let v_off_8=Cell::new(U);
let v_i_9=Cell::new(U);
store(&v_off_8,arg(args,0));
store(&v_i_9,arg(args,1));
Ok({let left=B(c.cmp(v_off_8.get(),D(2038.0))>0.0);if !c.truth(left){{let left=B(c.cmp(v_i_9.get(),D(0.0))>0.0);if c.truth(left){B(c.cmp(v_off_8.get(),c.get(c.val(v_offsets_3),D(c.num(v_i_9.get())-c.num(D(1.0))))?)<=0.0)}else{left}}}else{left}})
}
// callback @ 32
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_offsets_3=caps[0];
let v_offset_11=Cell::new(U);
let v_i_12=Cell::new(U);
store(&v_offset_11,arg(args,0));
store(&v_i_12,arg(args,1));
Ok(c.obj(&[(S("offset"),v_offset_11.get()),
(S("end"),{let left=c.get(c.val(v_offsets_3),c.add(v_i_12.get(),D(1.0)))?;if left.nil(){D(2048.0)}else{left}})]))
}
// spans @ 25
fn v_spans_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_2=c.slot(U);
c.assign(v_payload_2,arg(args,0));
{
let v_offsets_3=c.slot(U);
if c.truth(B(!c.eq(c.get(c.val(v_payload_2),S("length"))?,D(2048.0)))){return Err(c.new_(c.global("RangeError"),&[S("X13 Pro button payload must be 2048 bytes without ID")])?);}
c.assign(v_offsets_3,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(7.0))]),c.func(v_callback_4,false,Some(this),&[v_payload_2])])?);
if c.truth({let left=B(c.cmp(c.get(c.val(v_offsets_3),D(0.0))?,D(48.0))<0.0);if !c.truth(left){c.method(c.val(v_offsets_3),S("some"),&[c.func(v_callback_7,false,Some(this),&[v_offsets_3])])?}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid X13 Pro button pointers")])?);}
return Ok(c.method(c.val(v_offsets_3),S("map"),&[c.func(v_callback_10,false,Some(this),&[v_offsets_3])])?);
}
Ok(U)
}
// callback @ 39
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_v_20=Cell::new(U);
store(&v_v_20,arg(args,0));
Ok(B(c.eq(v_v_20.get(),D(0.0))))
}
// callback @ 42
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_v_22=Cell::new(U);
store(&v_v_22,arg(args,0));
Ok(B(!c.eq(v_v_22.get(),D(0.0))))
}
// callback @ 46
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_record_18=caps[0];
let v_value_25=Cell::new(U);
let v_v_26=arg(args,0);store(&v_value_25,c.get(v_v_26,D(1.0))?);
Ok(B(c.eq(v_value_25.get(),c.get(c.val(v_record_18),D(1.0))?)))
}
// actionAt @ 34
fn v_actionAt_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_14=Cell::new(U);
let v_slot_15=Cell::new(U);
let v_offset_16=Cell::new(U);
let v_end_17=Cell::new(U);
store(&v_payload_14,arg(args,0));
store(&v_slot_15,arg(args,1));
store(&v_offset_16,arg(args,2));
store(&v_end_17,arg(args,3));
{
let v_record_18=c.slot(U);
if c.truth({let left=B(!c.eq(D(c.num(v_end_17.get())-c.num(v_offset_16.get())),D(10.0)));if !c.truth(left){B(!c.eq(D(c.num(c.get(v_payload_14.get(),v_offset_16.get())?)%c.num(D(16.0))),c.add(v_slot_15.get(),D(1.0))))}else{left}}){return Ok(S("Unknown / macro"));}
c.assign(v_record_18,c.method(v_payload_14.get(),S("subarray"),&[v_offset_16.get(),c.add(v_offset_16.get(),D(10.0))])?);
if c.truth({let left=B(c.eq(c.get(c.val(v_record_18),D(0.0))?,D((c.int(D(64.0))|c.int(c.add(v_slot_15.get(),D(1.0))))as f64)));if c.truth(left){c.method(c.method(c.val(v_record_18),S("slice"),&[D(1.0)])?,S("every"),&[c.func(v_callback_19,false,Some(this),&[])])?}else{left}}){return Ok(S("DPI cycle"));}
if c.truth({let left={let left={let left=B(!c.eq(c.get(c.val(v_record_18),D(0.0))?,D((c.int(D(32.0))|c.int(c.add(v_slot_15.get(),D(1.0))))as f64)));if !c.truth(left){c.method(c.method(c.val(v_record_18),S("slice"),&[D(2.0),D(8.0)])?,S("some"),&[c.func(v_callback_21,false,Some(this),&[])])?}else{left}};if !c.truth(left){B(!c.eq(c.get(c.val(v_record_18),D(8.0))?,D(255.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(c.val(v_record_18),D(9.0))?,D(255.0)))}else{left}}){return Ok(S("Unknown / macro"));}
return Ok({let left='v_opt_23: {c.get({let optional=c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_redgear_buttons",super::m_redgear_buttons::init,"masks")?])?,S("find"),&[c.func(v_callback_24,false,Some(this),&[v_record_18])])?;if optional.nil(){break 'v_opt_23 U;}optional},D(0.0))?};if left.nil(){S("Unknown / macro")}else{left}});
}
Ok(U)
}
// callback @ 53
fn v_callback_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_records_29=caps[0];
let v_payload_28=caps[1];
let v_buttonMappings_30=caps[2];
let v_fixedButtons_31=caps[3];
let v_name_33=Cell::new(U);
let v_slot_34=Cell::new(U);
store(&v_name_33,arg(args,0));
store(&v_slot_34,arg(args,1));
{
let v_span_35=Cell::new(U);
let v_action_36=Cell::new(U);
store(&v_span_35,c.get(c.val(v_records_29),v_slot_34.get())?);
store(&v_action_36,c.call(c.load("m_redgear_buttons",super::m_redgear_buttons::init,"actionAt")?,U,&[c.val(v_payload_28),v_slot_34.get(),c.get(v_span_35.get(),S("offset"))?,c.get(v_span_35.get(),S("end"))?])?);
let _={let obj=c.val(v_buttonMappings_30);let key=v_name_33.get();c.set(obj,key,v_action_36.get())?};
if c.truth(B(c.eq(v_action_36.get(),S("Unknown / macro")))){let _=c.method(c.val(v_fixedButtons_31),S("push"),&[v_name_33.get()])?;}
}
Ok(U)
}
// redgearDecodeButtons @ 49
fn v_redgearDecodeButtons_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_28=c.slot(U);
c.assign(v_payload_28,arg(args,0));
{
let v_records_29=c.slot(U);
let v_buttonMappings_30=c.slot(U);
let v_fixedButtons_31=c.slot(U);
c.assign(v_records_29,c.call(c.load("m_redgear_buttons",super::m_redgear_buttons::init,"spans")?,U,&[c.val(v_payload_28)])?);
c.assign(v_buttonMappings_30,c.obj(&[]));
c.assign(v_fixedButtons_31,c.list(&[]));
let _=c.method(c.load("m_redgear_buttons",super::m_redgear_buttons::init,"X13_BUTTON_NAMES")?,S("forEach"),&[c.func(v_callback_32,false,Some(this),&[v_records_29,v_payload_28,v_buttonMappings_30,v_fixedButtons_31])])?;
return Ok(c.obj(&[(S("buttonMappings"),c.val(v_buttonMappings_30)),
(S("fixedButtons"),c.val(v_fixedButtons_31))]));
}
Ok(U)
}
// callback @ 73
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_39=caps[0];
let v_key_47=Cell::new(U);
let v_value_48=Cell::new(U);
let v_v_49=arg(args,0);store(&v_key_47,c.get(v_v_49,D(0.0))?);store(&v_value_48,c.get(v_v_49,D(1.0))?);
Ok({let left=B(!c.eq(v_key_47.get(),c.val(v_button_39)));if c.truth(left){B(c.eq(v_value_48.get(),S("Left click")))}else{left}})
}
// redgearEncodeButton @ 63
fn v_redgearEncodeButton_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_38=Cell::new(U);
let v_button_39=c.slot(U);
let v_action_40=Cell::new(U);
store(&v_payload_38,arg(args,0));
c.assign(v_button_39,arg(args,1));
store(&v_action_40,arg(args,2));
{
let v_records_41=Cell::new(U);
let v_slot_42=Cell::new(U);
let v_parsed_43=Cell::new(U);
let v_result_44=Cell::new(U);
let v_offset_45=Cell::new(U);
store(&v_records_41,c.call(c.load("m_redgear_buttons",super::m_redgear_buttons::init,"spans")?,U,&[v_payload_38.get()])?);
store(&v_slot_42,c.method(c.load("m_redgear_buttons",super::m_redgear_buttons::init,"X13_BUTTON_NAMES")?,S("indexOf"),&[c.val(v_button_39)])?);
if c.truth({let left=B(c.cmp(v_slot_42.get(),D(0.0))<0.0);if !c.truth(left){B(!c.truth(c.method(c.load("m_redgear_buttons",super::m_redgear_buttons::init,"X13_BUTTON_ACTIONS")?,S("includes"),&[v_action_40.get()])?))}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Unsupported X13 Pro button/action")])?);}
store(&v_parsed_43,c.call(c.load("m_redgear_buttons",super::m_redgear_buttons::init,"redgearDecodeButtons")?,U,&[v_payload_38.get()])?);
if c.truth(c.method(c.get(v_parsed_43.get(),S("fixedButtons"))?,S("includes"),&[c.val(v_button_39)])?){return Err(c.new_(c.global("Error"),&[S("Unknown/macro assignments are protected")])?);}
if c.truth({let left={let left=B(!c.eq(v_action_40.get(),S("Left click")));if c.truth(left){B(c.eq(c.get(c.get(v_parsed_43.get(),S("buttonMappings"))?,c.val(v_button_39))?,S("Left click")))}else{left}};if c.truth(left){B(!c.truth(c.method(c.method(c.global("Object"),S("entries"),&[c.get(v_parsed_43.get(),S("buttonMappings"))?])?,S("some"),&[c.func(v_callback_46,false,Some(this),&[v_button_39])])?))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Keep at least one primary left-click button")])?);}
store(&v_result_44,c.method(v_payload_38.get(),S("slice"),&[])?);
store(&v_offset_45,c.get(c.get(v_records_41.get(),v_slot_42.get())?,S("offset"))?);
let _=c.method(v_result_44.get(),S("fill"),&[D(0.0),v_offset_45.get(),c.add(v_offset_45.get(),D(10.0))])?;
if c.truth(B(c.eq(v_action_40.get(),S("DPI cycle")))){let _={let obj=v_result_44.get();let key=v_offset_45.get();c.set(obj,key,D((c.int(D(64.0))|c.int(c.add(v_slot_42.get(),D(1.0))))as f64))?};}else{{

let _={let obj=v_result_44.get();let key=v_offset_45.get();c.set(obj,key,D((c.int(D(32.0))|c.int(c.add(v_slot_42.get(),D(1.0))))as f64))?};
let _={let obj=v_result_44.get();let key=c.add(v_offset_45.get(),D(1.0));c.set(obj,key,c.get(c.load("m_redgear_buttons",super::m_redgear_buttons::init,"masks")?,v_action_40.get())?)?};
let _={let obj=v_result_44.get();let key=c.add(v_offset_45.get(),D(8.0));c.set(obj,key,D(255.0))?};
let _={let obj=v_result_44.get();let key=c.add(v_offset_45.get(),D(9.0));c.set(obj,key,D(255.0))?};
}}
return Ok(v_result_44.get());
}
Ok(U)
}
