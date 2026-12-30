// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// leobog/macros.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_leobog_macros","assertMacroName",c.func(v_assertMacroName_1,false,None,&[]));
c.define("m_leobog_macros","assertStep",c.func(v_assertStep_4,false,None,&[]));
c.define("m_leobog_macros","leobogGm3EncodeMacroRecord",c.func(v_leobogGm3EncodeMacroRecord_6,false,None,&[]));
c.define("m_leobog_macros","leobogGm3MacroEventType",c.func(v_leobogGm3MacroEventType_23,false,None,&[]));
c.define("m_leobog_macros","leobogGm3DecodeMacroRecord",c.func(v_leobogGm3DecodeMacroRecord_27,false,None,&[]));
c.define("m_leobog_macros","leobogGm3MacroBindingCode",c.func(v_leobogGm3MacroBindingCode_38,false,None,&[]));
c.define("m_leobog_macros","leobogGm3IsMacroBinding",c.func(v_leobogGm3IsMacroBinding_45,false,None,&[]));
c.define("m_leobog_macros","LEOBOG_GM3_MACRO_COMMAND",D(3.0));
c.define("m_leobog_macros","LEOBOG_GM3_MACRO_SUBCOMMAND",D(0.0));
c.define("m_leobog_macros","LEOBOG_GM3_MACRO_RECORD_TAG",D(4.0));
c.define("m_leobog_macros","LEOBOG_GM3_MACRO_STEP_BYTES",D(4.0));
c.define("m_leobog_macros","LEOBOG_GM3_MACRO_SLOTS",D(3.0));
c.define("m_leobog_macros","LEOBOG_GM3_MACRO_MAX_NAME_BYTES",D(32.0));
c.define("m_leobog_macros","LEOBOG_GM3_MACRO_MAX_STEPS",D(60.0));
c.define("m_leobog_macros","LEOBOG_GM3_MACRO_RELEASE_FLAG",D(128.0));
c.define("m_leobog_macros","LEOBOG_GM3_MACRO_MOUSE_FLAG",D(32.0));
c.define("m_leobog_macros","LEOBOG_GM3_MOUSE_BUTTON",c.obj(&[(S("left"),D(1.0)),
(S("right"),D(2.0)),
(S("middle"),D(3.0)),
(S("back"),D(4.0)),
(S("forward"),D(5.0))]));
c.define("m_leobog_macros","LEOBOG_GM3_MACRO_MODE",c.obj(&[(S("repeat"),D(1.0)),
(S("untilAnyKey"),D(2.0)),
(S("untilRelease"),D(4.0))]));
Ok(U)
}
// assertMacroName @ 81
fn v_assertMacroName_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_2=Cell::new(U);
store(&v_name_2,arg(args,0));
{
let v_bytes_3=Cell::new(U);
store(&v_bytes_3,D(c.num(c.get(v_name_2.get(),S("length"))?)*c.num(D(2.0))));
if c.truth({let left=B(c.cmp(v_bytes_3.get(),D(2.0))<0.0);if !c.truth(left){B(c.cmp(v_bytes_3.get(),c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_MAX_NAME_BYTES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("A macro name must be 1-"),D(c.num(c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_MAX_NAME_BYTES")?)/c.num(D(2.0))),S(" characters (got \""),v_name_2.get(),S("\").")])])?);
}}
return Ok(v_bytes_3.get());
}
Ok(U)
}
// assertStep @ 92
fn v_assertStep_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_step_5=Cell::new(U);
store(&v_step_5,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_step_5.get(),S("delayMs"))?])?));if !c.truth(left){B(c.cmp(c.get(v_step_5.get(),S("delayMs"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_step_5.get(),S("delayMs"))?,D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("A macro delay must be 0-65535 ms (got "),c.get(v_step_5.get(),S("delayMs"))?,S(").")])])?);
}}
if c.truth(B(!c.truth(c.method(c.list(&[S("keyDown"),S("keyUp"),S("mouseDown"),S("mouseUp")]),S("includes"),&[c.get(c.get(v_step_5.get(),S("event"))?,S("type"))?])?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported macro event \""),c.get(c.get(v_step_5.get(),S("event"))?,S("type"))?,S("\".")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(c.get(v_step_5.get(),S("event"))?,S("hidUsage"))?])?));if !c.truth(left){B(c.cmp(c.get(c.get(v_step_5.get(),S("event"))?,S("hidUsage"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(c.get(v_step_5.get(),S("event"))?,S("hidUsage"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("A HID usage must be 0-255 (got "),c.get(c.get(v_step_5.get(),S("event"))?,S("hidUsage"))?,S(").")])])?);
}}
}
Ok(U)
}
// callback @ 128
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_nameBytes_9=caps[0];
let v_payload_12=caps[1];
let v_step_18=Cell::new(U);
let v_index_19=Cell::new(U);
store(&v_step_18,arg(args,0));
store(&v_index_19,arg(args,1));
{
let v_at_20=Cell::new(U);
let v_release_21=Cell::new(U);
let v_mouse_22=Cell::new(U);
store(&v_at_20,c.add(c.add(D(5.0),c.val(v_nameBytes_9)),D(c.num(v_index_19.get())*c.num(c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_STEP_BYTES")?))));
store(&v_release_21,{let left=B(c.eq(c.get(c.get(v_step_18.get(),S("event"))?,S("type"))?,S("keyUp")));if !c.truth(left){B(c.eq(c.get(c.get(v_step_18.get(),S("event"))?,S("type"))?,S("mouseUp")))}else{left}});
store(&v_mouse_22,{let left=B(c.eq(c.get(c.get(v_step_18.get(),S("event"))?,S("type"))?,S("mouseDown")));if !c.truth(left){B(c.eq(c.get(c.get(v_step_18.get(),S("event"))?,S("type"))?,S("mouseUp")))}else{left}});
let _={let obj=c.val(v_payload_12);let key=v_at_20.get();c.set(obj,key,D((c.int({if c.truth(v_release_21.get()){c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_RELEASE_FLAG")?}else{D(0.0)}})|c.int({if c.truth(v_mouse_22.get()){c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_MOUSE_FLAG")?}else{D(0.0)}}))as f64))?};
let _={let obj=c.val(v_payload_12);let key=c.add(v_at_20.get(),D(1.0));c.set(obj,key,D((c.int(D((c.int(c.get(v_step_18.get(),S("delayMs"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_payload_12);let key=c.add(v_at_20.get(),D(2.0));c.set(obj,key,D((c.int(c.get(v_step_18.get(),S("delayMs"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_payload_12);let key=c.add(v_at_20.get(),D(3.0));c.set(obj,key,D((c.int(c.get(c.get(v_step_18.get(),S("event"))?,S("hidUsage"))?)&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// leobogGm3EncodeMacroRecord @ 107
fn v_leobogGm3EncodeMacroRecord_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_7=Cell::new(U);
let v_steps_8=Cell::new(U);
store(&v_name_7,arg(args,0));
store(&v_steps_8,arg(args,1));
{
let v_nameBytes_9=c.slot(U);
let v_stepBytes_10=Cell::new(U);
let v_size_11=Cell::new(U);
let v_payload_12=c.slot(U);
let v_cursor_13=Cell::new(U);
c.assign(v_nameBytes_9,c.call(c.load("m_leobog_macros",super::m_leobog_macros::init,"assertMacroName")?,U,&[v_name_7.get()])?);
if c.truth(B(c.cmp(c.get(v_steps_8.get(),S("length"))?,c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_MAX_STEPS")?)>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("A GM3 macro holds at most "),c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_MAX_STEPS")?,S(" steps (got "),c.get(v_steps_8.get(),S("length"))?,S(").")])])?);
}}
let _=c.method(v_steps_8.get(),S("forEach"),&[c.load("m_leobog_macros",super::m_leobog_macros::init,"assertStep")?])?;
store(&v_stepBytes_10,D(c.num(c.get(v_steps_8.get(),S("length"))?)*c.num(c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_STEP_BYTES")?)));
store(&v_size_11,c.add(c.add(D(1.0),c.val(v_nameBytes_9)),v_stepBytes_10.get()));
c.assign(v_payload_12,c.new_(c.global("Uint8Array"),&[c.add(D(4.0),v_size_11.get())])?);
let _={let obj=c.val(v_payload_12);let key=D(0.0);c.set(obj,key,D((c.int(c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_RECORD_TAG")?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_payload_12);let key=D(1.0);c.set(obj,key,D((c.int(D((c.int(c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_RECORD_TAG")?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_payload_12);let key=D(2.0);c.set(obj,key,D((c.int(v_size_11.get())&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_payload_12);let key=D(3.0);c.set(obj,key,D((c.int(D((c.int(v_size_11.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_payload_12);let key=D(4.0);c.set(obj,key,c.val(v_nameBytes_9))?};
store(&v_cursor_13,D(5.0));
{let v_index_15=Cell::new(U);store(&v_index_15,D(0.0));'v_loop_14: while c.truth(B(c.cmp(v_index_15.get(),c.get(v_name_7.get(),S("length"))?)<0.0)){c.step()?;'v_loop_14_next: {{
let v_code_16=Cell::new(U);
store(&v_code_16,c.method(v_name_7.get(),S("charCodeAt"),&[v_index_15.get()])?);
let _={let obj=c.val(v_payload_12);let key=v_cursor_13.get();c.set(obj,key,D((c.int(v_code_16.get())&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_payload_12);let key=c.add(v_cursor_13.get(),D(1.0));c.set(obj,key,D((c.int(D((c.int(v_code_16.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let old=v_cursor_13.get();let new=c.add(old,D(2.0));store(&v_cursor_13,new);new};
}}let _={let old=v_index_15.get();let new=c.add(old,D(1.0));store(&v_index_15,new);old};}}
let _=c.method(v_steps_8.get(),S("forEach"),&[c.func(v_callback_17,false,Some(this),&[v_nameBytes_9,v_payload_12])])?;
return Ok(c.val(v_payload_12));
}
Ok(U)
}
// leobogGm3MacroEventType @ 142
fn v_leobogGm3MacroEventType_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_flags_24=Cell::new(U);
store(&v_flags_24,arg(args,0));
{
let v_mouse_25=Cell::new(U);
let v_release_26=Cell::new(U);
store(&v_mouse_25,B(!c.eq(D((c.int(v_flags_24.get())&c.int(c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_MOUSE_FLAG")?))as f64),D(0.0))));
store(&v_release_26,B(!c.eq(D((c.int(v_flags_24.get())&c.int(c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_RELEASE_FLAG")?))as f64),D(0.0))));
if c.truth(v_mouse_25.get()){return Ok({if c.truth(v_release_26.get()){S("mouseUp")}else{S("mouseDown")}});}
return Ok({if c.truth(v_release_26.get()){S("keyUp")}else{S("keyDown")}});
}
Ok(U)
}
// leobogGm3DecodeMacroRecord @ 150
fn v_leobogGm3DecodeMacroRecord_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_28=Cell::new(U);
store(&v_payload_28,arg(args,0));
{
let v_size_29=Cell::new(U);
let v_nameBytes_30=Cell::new(U);
let v_name_31=Cell::new(U);
let v_stepBytes_32=Cell::new(U);
let v_steps_33=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_28.get(),S("length"))?,D(6.0))<0.0)){return Ok(Null);}
if c.truth(B(!c.eq(D((c.int(c.get(v_payload_28.get(),D(0.0))?)|c.int(D((c.int(c.get(v_payload_28.get(),D(1.0))?)<<(c.int(D(8.0))&31))as f64)))as f64),c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_RECORD_TAG")?))){return Ok(Null);}
store(&v_size_29,D((c.int(c.get(v_payload_28.get(),D(2.0))?)|c.int(D((c.int(c.get(v_payload_28.get(),D(3.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
if c.truth(B(c.cmp(c.get(v_payload_28.get(),S("length"))?,c.add(D(4.0),v_size_29.get()))<0.0)){return Ok(Null);}
store(&v_nameBytes_30,c.get(v_payload_28.get(),D(4.0))?);
if c.truth({let left={let left=B(c.cmp(v_nameBytes_30.get(),D(2.0))<0.0);if !c.truth(left){B(!c.eq(D(c.num(v_nameBytes_30.get())%c.num(D(2.0))),D(0.0)))}else{left}};if !c.truth(left){B(c.cmp(c.add(D(5.0),v_nameBytes_30.get()),c.get(v_payload_28.get(),S("length"))?)>0.0)}else{left}}){return Ok(Null);}
store(&v_name_31,S(""));
{let v_at_35=Cell::new(U);store(&v_at_35,D(5.0));'v_loop_34: while c.truth(B(c.cmp(v_at_35.get(),c.add(D(5.0),v_nameBytes_30.get()))<0.0)){c.step()?;'v_loop_34_next: {{

let _={let old=v_name_31.get();let new=c.add(old,c.method(c.global("String"),S("fromCharCode"),&[D((c.int(c.get(v_payload_28.get(),v_at_35.get())?)|c.int(D((c.int(c.get(v_payload_28.get(),c.add(v_at_35.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64)])?);store(&v_name_31,new);new};
}}let _={let old=v_at_35.get();let new=c.add(old,D(2.0));store(&v_at_35,new);new};}}
store(&v_stepBytes_32,D(c.num(D(c.num(v_size_29.get())-c.num(D(1.0))))-c.num(v_nameBytes_30.get())));
if c.truth({let left=B(c.cmp(v_stepBytes_32.get(),D(0.0))<0.0);if !c.truth(left){B(!c.eq(D(c.num(v_stepBytes_32.get())%c.num(c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_STEP_BYTES")?)),D(0.0)))}else{left}}){return Ok(Null);}
store(&v_steps_33,c.list(&[]));
{let v_at_37=Cell::new(U);store(&v_at_37,c.add(D(5.0),v_nameBytes_30.get()));'v_loop_36: while c.truth(B(c.cmp(v_at_37.get(),c.add(D(4.0),v_size_29.get()))<0.0)){c.step()?;'v_loop_36_next: {{

let _=c.method(v_steps_33.get(),S("push"),&[c.obj(&[(S("delayMs"),D((c.int(D((c.int(c.get(v_payload_28.get(),c.add(v_at_37.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_payload_28.get(),c.add(v_at_37.get(),D(2.0)))?))as f64)),
(S("event"),c.obj(&[(S("type"),c.call(c.load("m_leobog_macros",super::m_leobog_macros::init,"leobogGm3MacroEventType")?,U,&[c.get(v_payload_28.get(),v_at_37.get())?])?),
(S("hidUsage"),c.get(v_payload_28.get(),c.add(v_at_37.get(),D(3.0)))?)]))])])?;
}}let _={let old=v_at_37.get();let new=c.add(old,c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_STEP_BYTES")?);store(&v_at_37,new);new};}}
return Ok(c.obj(&[(S("name"),v_name_31.get()),
(S("steps"),v_steps_33.get())]));
}
Ok(U)
}
// leobogGm3MacroBindingCode @ 185
fn v_leobogGm3MacroBindingCode_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_39=Cell::new(U);
let v_mode_40=Cell::new(U);
let v_count_41=Cell::new(U);
store(&v_slot_39,arg(args,0));
let v_v_42=arg(args,1);store(&v_mode_40,if v_v_42.undef(){c.get(c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_MODE")?,S("repeat"))?}else{v_v_42});
let v_v_43=arg(args,2);store(&v_count_41,if v_v_43.undef(){D(1.0)}else{v_v_43});
{
let v_repeats_44=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_slot_39.get()])?));if !c.truth(left){B(c.cmp(v_slot_39.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_slot_39.get(),c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_SLOTS")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("A GM3 macro slot must be 0-"),D(c.num(c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_SLOTS")?)-c.num(D(1.0))),S(" (got "),v_slot_39.get(),S(").")])])?);
}}
store(&v_repeats_44,{if c.truth(B(c.eq(v_mode_40.get(),c.get(c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_MODE")?,S("repeat"))?))){v_count_41.get()}else{D(1.0)}});
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_repeats_44.get()])?));if !c.truth(left){B(c.cmp(v_repeats_44.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_repeats_44.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("A repeat count must be 0-255 (got "),v_count_41.get(),S(").")])])?);
}}
return Ok(c.list(&[D(3.0),v_mode_40.get(),v_repeats_44.get(),v_slot_39.get()]));
}
Ok(U)
}
// leobogGm3IsMacroBinding @ 197
fn v_leobogGm3IsMacroBinding_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_46=Cell::new(U);
store(&v_code_46,arg(args,0));
{

return Ok({let left=B(c.eq(c.get(v_code_46.get(),S("length"))?,D(4.0)));if c.truth(left){B(c.eq(c.get(v_code_46.get(),D(0.0))?,D(3.0)))}else{left}});
}
Ok(U)
}
