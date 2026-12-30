// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// leobog/buttons.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_leobog_buttons","leobogGm3ConsumerCode",c.func(v_leobogGm3ConsumerCode_1,false,None,&[]));
c.define("m_leobog_buttons","mouseFunction",c.func(v_mouseFunction_3,false,None,&[]));
c.define("m_leobog_buttons","consumer",c.func(v_consumer_8,false,None,&[]));
c.define("m_leobog_buttons","leobogGm3FindButtonAction",c.func(v_leobogGm3FindButtonAction_11,false,None,&[]));
c.define("m_leobog_buttons","leobogGm3ButtonLabel",c.func(v_leobogGm3ButtonLabel_17,false,None,&[]));
c.define("m_leobog_buttons","leobogGm3EncodeButtonTable",c.func(v_leobogGm3EncodeButtonTable_26,false,None,&[]));
c.define("m_leobog_buttons","leobogGm3DecodeButtonTable",c.func(v_leobogGm3DecodeButtonTable_32,false,None,&[]));
c.define("m_leobog_buttons","LEOBOG_GM3_BUTTON_TABLE_LENGTH",D(80.0));
c.define("m_leobog_buttons","LEOBOG_GM3_BUTTON_COMMAND",D(1.0));
c.define("m_leobog_buttons","LEOBOG_GM3_BUTTON_SUBCOMMAND",D(0.0));
c.define("m_leobog_buttons","LEOBOG_GM3_BUTTON_BYTES",D(4.0));
c.define("m_leobog_buttons","LEOBOG_GM3_BUTTON_NAMES",c.list(&[S("Left"),S("Middle"),S("Right"),S("Forward"),S("Backward"),S("DPI")]));
c.define("m_leobog_buttons","LEOBOG_GM3_BUTTON_CATEGORY",c.obj(&[(S("disabled"),D(0.0)),
(S("mouse"),D(1.0)),
(S("consumer"),D(2.0)),
(S("mouseFunction"),D(5.0))]));
c.define("m_leobog_buttons","LEOBOG_GM3_DISABLED",c.list(&[D(0.0),D(0.0),D(0.0),D(0.0)]));
c.define("m_leobog_buttons","LEOBOG_GM3_BUTTON_ACTIONS",c.list(&[c.obj(&[(S("label"),S("Disabled")),
(S("code"),c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_DISABLED")?)]),c.obj(&[(S("label"),S("Left click")),
(S("code"),c.list(&[D(1.0),D(1.0),D(1.0),D(0.0)]))]),c.obj(&[(S("label"),S("Middle click")),
(S("code"),c.list(&[D(1.0),D(2.0),D(1.0),D(0.0)]))]),c.obj(&[(S("label"),S("Right click")),
(S("code"),c.list(&[D(1.0),D(3.0),D(1.0),D(0.0)]))]),c.obj(&[(S("label"),S("Forward")),
(S("code"),c.list(&[D(1.0),D(4.0),D(1.0),D(0.0)]))]),c.obj(&[(S("label"),S("Backward")),
(S("code"),c.list(&[D(1.0),D(5.0),D(1.0),D(0.0)]))]),c.obj(&[(S("label"),S("Scroll up")),
(S("code"),c.list(&[D(1.0),D(8.0),D(0.0),D(0.0)]))]),c.obj(&[(S("label"),S("Scroll down")),
(S("code"),c.list(&[D(1.0),D(9.0),D(0.0),D(0.0)]))]),c.obj(&[(S("label"),S("Double click")),
(S("code"),c.list(&[D(1.0),D(1.0),D(2.0),D(50.0)]))]),c.obj(&[(S("label"),S("Triple click")),
(S("code"),c.list(&[D(1.0),D(1.0),D(3.0),D(50.0)]))]),c.obj(&[(S("label"),S("Fire button")),
(S("code"),c.list(&[D(1.0),D(1.0),D(0.0),D(50.0)]))]),c.obj(&[(S("label"),S("Tilt left")),
(S("code"),c.list(&[D(1.0),D(7.0),D(255.0),D(50.0)]))]),c.obj(&[(S("label"),S("Tilt right")),
(S("code"),c.list(&[D(1.0),D(6.0),D(255.0),D(50.0)]))]),c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"mouseFunction")?,U,&[S("DPI loop"),D(4.0)])?,c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"mouseFunction")?,U,&[S("DPI lock"),D(5.0),D(9.0)])?,c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"consumer")?,U,&[S("Play/Pause"),D(205.0)])?,c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"consumer")?,U,&[S("Stop"),D(183.0)])?,c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"consumer")?,U,&[S("Previous track"),D(182.0)])?,c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"consumer")?,U,&[S("Next track"),D(181.0)])?,c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"consumer")?,U,&[S("Volume +"),D(233.0)])?,c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"consumer")?,U,&[S("Volume −"),D(234.0)])?,c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"consumer")?,U,&[S("Mute"),D(226.0)])?,c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"consumer")?,U,&[S("Brightness +"),D(111.0)])?,c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"consumer")?,U,&[S("Brightness −"),D(112.0)])?,c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"consumer")?,U,&[S("Mail"),D(394.0)])?,c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"consumer")?,U,&[S("Browser"),D(547.0)])?,c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"consumer")?,U,&[S("My Computer"),D(404.0)])?,c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"consumer")?,U,&[S("Calculator"),D(402.0)])?,c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"consumer")?,U,&[S("Favorites"),D(554.0)])?,c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"consumer")?,U,&[S("Media player"),D(387.0)])?]));
c.define("m_leobog_buttons","LEOBOG_GM3_DEFAULT_BUTTONS",c.obj(&[(S("Left"),S("Left click")),
(S("Middle"),S("Middle click")),
(S("Right"),S("Right click")),
(S("Forward"),S("Forward")),
(S("Backward"),S("Backward")),
(S("DPI"),S("DPI loop"))]));
Ok(U)
}
// leobogGm3ConsumerCode @ 54
fn v_leobogGm3ConsumerCode_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_usage_2=Cell::new(U);
store(&v_usage_2,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_usage_2.get()])?));if !c.truth(left){B(c.cmp(v_usage_2.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_usage_2.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("A consumer usage must be 0-65535 (got "),v_usage_2.get(),S(").")])])?);
}}
return Ok(c.list(&[c.get(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_CATEGORY")?,S("consumer"))?,D(0.0),D((c.int(D((c.int(v_usage_2.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_usage_2.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// mouseFunction @ 66
fn v_mouseFunction_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_4=Cell::new(U);
let v_index_5=Cell::new(U);
let v_parameter_6=Cell::new(U);
store(&v_label_4,arg(args,0));
store(&v_index_5,arg(args,1));
let v_v_7=arg(args,2);store(&v_parameter_6,if v_v_7.undef(){D(0.0)}else{v_v_7});
{

return Ok(c.obj(&[(S("label"),v_label_4.get()),
(S("code"),c.list(&[c.get(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_CATEGORY")?,S("mouseFunction"))?,v_index_5.get(),D(0.0),v_parameter_6.get()]))]));
}
Ok(U)
}
// consumer @ 72
fn v_consumer_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_9=Cell::new(U);
let v_usage_10=Cell::new(U);
store(&v_label_9,arg(args,0));
store(&v_usage_10,arg(args,1));
{

return Ok(c.obj(&[(S("label"),v_label_9.get()),
(S("code"),c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"leobogGm3ConsumerCode")?,U,&[v_usage_10.get()])?)]));
}
Ok(U)
}
// callback @ 132
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_12=caps[0];
let v_entry_15=Cell::new(U);
store(&v_entry_15,arg(args,0));
Ok(B(c.eq(c.get(v_entry_15.get(),S("label"))?,c.val(v_label_12))))
}
// leobogGm3FindButtonAction @ 131
fn v_leobogGm3FindButtonAction_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_12=c.slot(U);
c.assign(v_label_12,arg(args,0));
{
let v_action_13=Cell::new(U);
store(&v_action_13,c.method(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_14,false,Some(this),&[v_label_12])])?);
return Ok({if c.truth(v_action_13.get()){c.list(&{let mut v_v_16=Vec::new();v_v_16.extend(c.items(c.get(v_action_13.get(),S("code"))?)?);v_v_16})}else{Null}});
}
Ok(U)
}
// callback @ 140
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_18=caps[0];
let v_byte_23=Cell::new(U);
let v_index_24=Cell::new(U);
store(&v_byte_23,arg(args,0));
store(&v_index_24,arg(args,1));
Ok(B(c.eq(v_byte_23.get(),c.get(c.val(v_code_18),v_index_24.get())?)))
}
// callback @ 139
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_18=caps[0];
let v_action_21=Cell::new(U);
store(&v_action_21,arg(args,0));
Ok({let left=B(c.eq(c.get(c.get(v_action_21.get(),S("code"))?,S("length"))?,c.get(c.val(v_code_18),S("length"))?));if c.truth(left){c.method(c.get(v_action_21.get(),S("code"))?,S("every"),&[c.func(v_callback_22,false,Some(this),&[v_code_18])])?}else{left}})
}
// leobogGm3ButtonLabel @ 136
fn v_leobogGm3ButtonLabel_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_18=c.slot(U);
c.assign(v_code_18,arg(args,0));
{
let v_match_19=Cell::new(U);
if c.truth(B(c.eq(c.val(v_code_18),Null))){return Ok(Null);}
store(&v_match_19,c.method(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_20,false,Some(this),&[v_code_18])])?);
return Ok({let left='v_opt_25: {c.get({let optional=v_match_19.get();if optional.nil(){break 'v_opt_25 U;}optional},S("label"))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 149
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_table_28=caps[0];
let v_code_30=Cell::new(U);
let v_slot_31=Cell::new(U);
store(&v_code_30,arg(args,0));
store(&v_slot_31,arg(args,1));
{

let _=c.method(c.val(v_table_28),S("set"),&[v_code_30.get(),D(c.num(v_slot_31.get())*c.num(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_BYTES")?))])?;
}
Ok(U)
}
// leobogGm3EncodeButtonTable @ 144
fn v_leobogGm3EncodeButtonTable_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_codes_27=Cell::new(U);
store(&v_codes_27,arg(args,0));
{
let v_table_28=c.slot(U);
if c.truth(B(c.cmp(c.get(v_codes_27.get(),S("length"))?,D(c.num(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_TABLE_LENGTH")?)/c.num(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_BYTES")?)))>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("The GM3 stores at most "),D(c.num(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_TABLE_LENGTH")?)/c.num(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_BYTES")?)),S(" button slots.")])])?);
}}
c.assign(v_table_28,c.new_(c.global("Uint8Array"),&[c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_TABLE_LENGTH")?])?);
let _=c.method(v_codes_27.get(),S("forEach"),&[c.func(v_callback_29,false,Some(this),&[v_table_28])])?;
return Ok(c.val(v_table_28));
}
Ok(U)
}
// callback @ 158
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_33=caps[0];
let v___35=Cell::new(U);
let v_slot_36=Cell::new(U);
store(&v___35,arg(args,0));
store(&v_slot_36,arg(args,1));
{
let v_at_37=Cell::new(U);
store(&v_at_37,D(c.num(v_slot_36.get())*c.num(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_BYTES")?)));
return Ok(c.list(&[c.get(c.val(v_payload_33),v_at_37.get())?,c.get(c.val(v_payload_33),c.add(v_at_37.get(),D(1.0)))?,c.get(c.val(v_payload_33),c.add(v_at_37.get(),D(2.0)))?,c.get(c.val(v_payload_33),c.add(v_at_37.get(),D(3.0)))?]));
}
Ok(U)
}
// leobogGm3DecodeButtonTable @ 155
fn v_leobogGm3DecodeButtonTable_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_33=c.slot(U);
c.assign(v_payload_33,arg(args,0));
{

if c.truth(B(c.cmp(c.get(c.val(v_payload_33),S("length"))?,c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_TABLE_LENGTH")?)<0.0)){return Ok(Null);}
return Ok(c.method(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_NAMES")?,S("map"),&[c.func(v_callback_34,false,Some(this),&[v_payload_33])])?);
}
Ok(U)
}
