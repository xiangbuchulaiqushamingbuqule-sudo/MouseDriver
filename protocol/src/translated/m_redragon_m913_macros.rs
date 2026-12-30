// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// redragon/m913-macros.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_redragon_m913_macros","repeatCode",c.func(v_repeatCode_1,false,None,&[]));
c.define("m_redragon_m913_macros","checksum",c.func(v_checksum_3,false,None,&[]));
c.define("m_redragon_m913_macros","redragonM913EncodeMacro",c.func(v_redragonM913EncodeMacro_8,false,None,&[]));
c.define("m_redragon_m913_macros","redragonM913MacroRepeatCode",c.func(v_redragonM913MacroRepeatCode_25,false,None,&[]));
c.define("m_redragon_m913_macros","redragonM913MacroWrittenLength",c.func(v_redragonM913MacroWrittenLength_27,false,None,&[]));
c.define("m_redragon_m913_macros","redragonM913DecodeMacro",c.func(v_redragonM913DecodeMacro_30,false,None,&[]));
c.define("m_redragon_m913_macros","redragonM913EncodeMacroAction",c.func(v_redragonM913EncodeMacroAction_49,false,None,&[]));
c.define("m_redragon_m913_macros","redragonM913DecodeMacroAction",c.func(v_redragonM913DecodeMacroAction_53,false,None,&[]));
c.define("m_redragon_m913_macros","redragonM913MacroRepeatFromCode",c.func(v_redragonM913MacroRepeatFromCode_55,false,None,&[]));
c.define("m_redragon_m913_macros","REDRAGON_M913_MACRO_BASE",D(768.0));
c.define("m_redragon_m913_macros","REDRAGON_M913_MACRO_STRIDE",D(384.0));
c.define("m_redragon_m913_macros","REDRAGON_M913_MACRO_SIZE",D(384.0));
c.define("m_redragon_m913_macros","REDRAGON_M913_MACRO_MAX_EVENTS",D(70.0));
c.define("m_redragon_m913_macros","REDRAGON_M913_MACRO_MIN_DELAY_MS",D(3.0));
Ok(U)
}
// repeatCode @ 7
fn v_repeatCode_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_repeat_2=Cell::new(U);
store(&v_repeat_2,arg(args,0));
{

if c.truth(B(c.eq(v_repeat_2.get(),S("hold")))){return Ok(D(254.0));}
if c.truth(B(c.eq(v_repeat_2.get(),S("toggle")))){return Ok(D(255.0));}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_repeat_2.get()])?));if !c.truth(left){B(c.cmp(v_repeat_2.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_repeat_2.get(),D(253.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("M913 macro repeat must be 1-253, hold, or toggle.")])?);
}}
return Ok(v_repeat_2.get());
}
Ok(U)
}
// checksum @ 17
fn v_checksum_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_4=Cell::new(U);
store(&v_bytes_4,arg(args,0));
{
let v_sum_5=Cell::new(U);
store(&v_sum_5,D(0.0));
{let v_i_7=Cell::new(U);store(&v_i_7,D(0.0));'v_loop_6: while c.truth(B(c.cmp(v_i_7.get(),c.get(v_bytes_4.get(),S("length"))?)<0.0)){c.step()?;'v_loop_6_next: {let _={store(&v_sum_5,D((c.int(c.add(v_sum_5.get(),{let left=c.get(v_bytes_4.get(),v_i_7.get())?;if left.nil(){D(0.0)}else{left}}))&c.int(D(255.0)))as f64))};}let _={let old=v_i_7.get();let new=c.add(old,D(1.0));store(&v_i_7,new);new};}}
return Ok(D((c.int(D(c.num(D(85.0))-c.num(v_sum_5.get())))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// callback @ 45
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_minDelayMs_11=caps[0];
let v_out_13=caps[1];
let v_event_20=Cell::new(U);
let v_index_21=Cell::new(U);
store(&v_event_20,arg(args,0));
store(&v_index_21,arg(args,1));
{
let v_kind_22=Cell::new(U);
let v_at_23=Cell::new(U);
let v_delay_24=Cell::new(U);
store(&v_kind_22,{if c.truth(B(c.eq(c.get(v_event_20.get(),S("kind"))?,S("modifier")))){D(0.0)}else{{if c.truth(B(c.eq(c.get(v_event_20.get(),S("kind"))?,S("key")))){D(1.0)}else{{if c.truth(B(c.eq(c.get(v_event_20.get(),S("kind"))?,S("mouse")))){D(4.0)}else{D(-c.num(D(1.0)))}}}}}});
if c.truth({let left={let left={let left=B(c.cmp(v_kind_22.get(),D(0.0))<0.0);if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_event_20.get(),S("code"))?])?))}else{left}};if !c.truth(left){B(c.cmp(c.get(v_event_20.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_event_20.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Invalid M913 macro event.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_event_20.get(),S("delayMs"))?])?));if !c.truth(left){B(c.cmp(c.get(v_event_20.get(),S("delayMs"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_event_20.get(),S("delayMs"))?,D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("M913 macro delays must be between 0 and 65535 ms.")])?);
}}
store(&v_at_23,c.add(D(32.0),D(c.num(v_index_21.get())*c.num(D(5.0)))));
store(&v_delay_24,c.method(c.global("Math"),S("max"),&[c.val(v_minDelayMs_11),c.get(v_event_20.get(),S("delayMs"))?])?);
let _={let obj=c.val(v_out_13);let key=v_at_23.get();c.set(obj,key,D((c.int({if c.truth(c.get(v_event_20.get(),S("press"))?){D(128.0)}else{D(64.0)}})|c.int(v_kind_22.get()))as f64))?};
let _={let obj=c.val(v_out_13);let key=c.add(v_at_23.get(),D(1.0));c.set(obj,key,c.get(v_event_20.get(),S("code"))?)?};
let _={let obj=c.val(v_out_13);let key=c.add(v_at_23.get(),D(3.0));c.set(obj,key,D((c.int(v_delay_24.get())>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=c.val(v_out_13);let key=c.add(v_at_23.get(),D(4.0));c.set(obj,key,D((c.int(v_delay_24.get())&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// redragonM913EncodeMacro @ 24
fn v_redragonM913EncodeMacro_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macro_9=Cell::new(U);
let v_options_10=Cell::new(U);
store(&v_macro_9,arg(args,0));
store(&v_options_10,arg(args,1));
{
let v_minDelayMs_11=c.slot(U);
let v_name_12=Cell::new(U);
let v_out_13=c.slot(U);
let v_end_14=Cell::new(U);
c.assign(v_minDelayMs_11,{let left='v_opt_15: {c.get({let optional=v_options_10.get();if optional.nil(){break 'v_opt_15 U;}optional},S("minDelayMs"))?};if left.nil(){c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_MIN_DELAY_MS")?}else{left}});
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_minDelayMs_11)])?));if !c.truth(left){B(c.cmp(c.val(v_minDelayMs_11),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_minDelayMs_11),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("M913 macro minimum delay must be between 0 and 65535 ms.")])?);
}}
store(&v_name_12,c.method(c.get(v_macro_9.get(),S("name"))?,S("trim"),&[])?);
if c.truth(B(c.cmp(c.get(v_name_12.get(),S("length"))?,D(15.0))>0.0)){return Err(c.new_(c.global("RangeError"),&[S("M913 macro names may contain at most 15 characters.")])?);}
if c.truth(B(c.cmp(c.get(c.get(v_macro_9.get(),S("events"))?,S("length"))?,c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_MAX_EVENTS")?)>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("M913 macros may contain at most "),c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_MAX_EVENTS")?,S(" events.")])])?);
}}
let _=c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"repeatCode")?,U,&[c.get(v_macro_9.get(),S("repeat"))?])?;
c.assign(v_out_13,c.new_(c.global("Uint8Array"),&[c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_SIZE")?])?);
let _={let obj=c.val(v_out_13);let key=D(0.0);c.set(obj,key,D(c.num(c.get(v_name_12.get(),S("length"))?)*c.num(D(2.0))))?};
{let v_index_17=Cell::new(U);store(&v_index_17,D(0.0));'v_loop_16: while c.truth(B(c.cmp(v_index_17.get(),c.get(v_name_12.get(),S("length"))?)<0.0)){c.step()?;'v_loop_16_next: {{
let v_code_18=Cell::new(U);
store(&v_code_18,c.method(v_name_12.get(),S("charCodeAt"),&[v_index_17.get()])?);
let _={let obj=c.val(v_out_13);let key=c.add(D(1.0),D(c.num(v_index_17.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(v_code_18.get())&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_13);let key=c.add(D(2.0),D(c.num(v_index_17.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(D((c.int(v_code_18.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}}let _={let old=v_index_17.get();let new=c.add(old,D(1.0));store(&v_index_17,new);new};}}
let _={let obj=c.val(v_out_13);let key=D(31.0);c.set(obj,key,c.get(c.get(v_macro_9.get(),S("events"))?,S("length"))?)?};
let _=c.method(c.get(v_macro_9.get(),S("events"))?,S("forEach"),&[c.func(v_callback_19,false,Some(this),&[v_minDelayMs_11,v_out_13])])?;
store(&v_end_14,c.add(D(32.0),D(c.num(c.get(c.get(v_macro_9.get(),S("events"))?,S("length"))?)*c.num(D(5.0)))));
let _={let obj=c.val(v_out_13);let key=v_end_14.get();c.set(obj,key,c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"checksum")?,U,&[c.method(c.val(v_out_13),S("subarray"),&[D(31.0),v_end_14.get()])?])?)?};
return Ok(c.val(v_out_13));
}
Ok(U)
}
// redragonM913MacroRepeatCode @ 64
fn v_redragonM913MacroRepeatCode_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_repeat_26=Cell::new(U);
store(&v_repeat_26,arg(args,0));
{

return Ok(c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"repeatCode")?,U,&[v_repeat_26.get()])?);
}
Ok(U)
}
// redragonM913MacroWrittenLength @ 71
fn v_redragonM913MacroWrittenLength_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_eventCount_28=Cell::new(U);
store(&v_eventCount_28,arg(args,0));
{
let v_end_29=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_eventCount_28.get()])?));if !c.truth(left){B(c.cmp(v_eventCount_28.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_eventCount_28.get(),c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_MAX_EVENTS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("M913 macro event count must be 0-"),c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_MAX_EVENTS")?,S(".")])])?);
}}
store(&v_end_29,c.add(c.add(D(32.0),D(c.num(v_eventCount_28.get())*c.num(D(5.0)))),D(1.0)));
return Ok(c.method(c.global("Math"),S("min"),&[c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_SIZE")?,D(c.num(c.method(c.global("Math"),S("ceil"),&[D(c.num(v_end_29.get())/c.num(D(10.0)))])?)*c.num(D(10.0)))])?);
}
Ok(U)
}
// callback @ 110
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_region_31=caps[0];
let v___47=Cell::new(U);
let v_i_48=Cell::new(U);
store(&v___47,arg(args,0));
store(&v_i_48,arg(args,1));
Ok({let left=c.get(c.val(v_region_31),c.add(D(31.0),v_i_48.get()))?;if left.nil(){D(0.0)}else{left}})
}
// redragonM913DecodeMacro @ 79
fn v_redragonM913DecodeMacro_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_region_31=c.slot(U);
c.assign(v_region_31,arg(args,0));
{
let v_nameBytes_32=Cell::new(U);
let v_name_33=Cell::new(U);
let v_count_34=Cell::new(U);
let v_events_35=Cell::new(U);
let v_end_36=Cell::new(U);
let v_storedChecksum_37=Cell::new(U);
if c.truth(B(c.cmp(c.get(c.val(v_region_31),S("length"))?,D(32.0))<0.0)){return Ok(Null);}
store(&v_nameBytes_32,c.method(c.global("Math"),S("min"),&[D((c.int({let left=c.get(c.val(v_region_31),D(0.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64),D(30.0)])?);
store(&v_name_33,S(""));
{let v_i_39=Cell::new(U);store(&v_i_39,D(0.0));'v_loop_38: while c.truth(B(c.cmp(c.add(v_i_39.get(),D(1.0)),v_nameBytes_32.get())<0.0)){c.step()?;'v_loop_38_next: {{

let _={let old=v_name_33.get();let new=c.add(old,c.method(c.global("String"),S("fromCharCode"),&[D((c.int(D((c.int({let left=c.get(c.val(v_region_31),c.add(D(1.0),v_i_39.get()))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64))|c.int(D((c.int(D((c.int({let left=c.get(c.val(v_region_31),c.add(D(2.0),v_i_39.get()))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64))<<(c.int(D(8.0))&31))as f64)))as f64)])?);store(&v_name_33,new);new};
}}let _={let old=v_i_39.get();let new=c.add(old,D(2.0));store(&v_i_39,new);new};}}
store(&v_count_34,D((c.int({let left=c.get(c.val(v_region_31),D(31.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64));
if c.truth({let left=B(c.eq(v_count_34.get(),D(0.0)));if !c.truth(left){B(c.cmp(v_count_34.get(),c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_MAX_EVENTS")?)>0.0)}else{left}}){return Ok(Null);}
store(&v_events_35,c.list(&[]));
{let v_index_41=Cell::new(U);store(&v_index_41,D(0.0));'v_loop_40: while c.truth(B(c.cmp(v_index_41.get(),v_count_34.get())<0.0)){c.step()?;'v_loop_40_next: {{
let v_at_42=Cell::new(U);
let v_flags_43=Cell::new(U);
let v_kindBits_44=Cell::new(U);
let v_kind_45=Cell::new(U);
store(&v_at_42,c.add(D(32.0),D(c.num(v_index_41.get())*c.num(D(5.0)))));
if c.truth(B(c.cmp(c.add(v_at_42.get(),D(5.0)),c.get(c.val(v_region_31),S("length"))?)>0.0)){return Ok(Null);}
store(&v_flags_43,D((c.int({let left=c.get(c.val(v_region_31),v_at_42.get())?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64));
store(&v_kindBits_44,D((c.int(v_flags_43.get())&c.int(D(15.0)))as f64));
store(&v_kind_45,{if c.truth(B(c.eq(v_kindBits_44.get(),D(0.0)))){S("modifier")}else{{if c.truth(B(c.eq(v_kindBits_44.get(),D(1.0)))){S("key")}else{{if c.truth(B(c.eq(v_kindBits_44.get(),D(4.0)))){S("mouse")}else{Null}}}}}});
if c.truth(B(c.eq(v_kind_45.get(),Null))){return Ok(Null);}
let _=c.method(v_events_35.get(),S("push"),&[c.obj(&[(S("kind"),v_kind_45.get()),
(S("code"),D((c.int({let left=c.get(c.val(v_region_31),c.add(v_at_42.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64)),
(S("press"),B(!c.eq(D((c.int(v_flags_43.get())&c.int(D(128.0)))as f64),D(0.0)))),
(S("delayMs"),D((c.int(D((c.int(D((c.int({let left=c.get(c.val(v_region_31),c.add(v_at_42.get(),D(3.0)))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64))<<(c.int(D(8.0))&31))as f64))|c.int(D((c.int({let left=c.get(c.val(v_region_31),c.add(v_at_42.get(),D(4.0)))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64)))as f64))])])?;
}}let _={let old=v_index_41.get();let new=c.add(old,D(1.0));store(&v_index_41,new);new};}}
store(&v_end_36,c.add(D(32.0),D(c.num(v_count_34.get())*c.num(D(5.0)))));
store(&v_storedChecksum_37,{let left=c.get(c.val(v_region_31),v_end_36.get())?;if left.nil(){Null}else{left}});
if c.truth({let left=B(c.eq(v_storedChecksum_37.get(),Null));if !c.truth(left){B(!c.eq(D((c.int(v_storedChecksum_37.get())&c.int(D(255.0)))as f64),c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"checksum")?,U,&[c.method(c.global("Uint8Array"),S("from"),&[c.obj(&[(S("length"),c.add(D(1.0),D(c.num(v_count_34.get())*c.num(D(5.0)))))]),c.func(v_callback_46,false,Some(this),&[v_region_31])])?])?))}else{left}}){{

return Ok(Null);
}}
return Ok(c.obj(&[(S("name"),v_name_33.get()),
(S("repeat"),D(1.0)),
(S("events"),v_events_35.get())]));
}
Ok(U)
}
// redragonM913EncodeMacroAction @ 116
fn v_redragonM913EncodeMacroAction_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_50=Cell::new(U);
let v_repeat_51=Cell::new(U);
store(&v_slot_50,arg(args,0));
store(&v_repeat_51,arg(args,1));
{
let v_code_52=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_slot_50.get()])?));if !c.truth(left){B(c.cmp(v_slot_50.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_slot_50.get(),D(15.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("M913 macro slot must be 0-15.")])?);
}}
store(&v_code_52,c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"repeatCode")?,U,&[v_repeat_51.get()])?);
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[D(6.0),v_slot_50.get(),v_code_52.get(),c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"checksum")?,U,&[c.list(&[D(6.0),v_slot_50.get(),v_code_52.get()])])?])])?);
}
Ok(U)
}
// redragonM913DecodeMacroAction @ 124
fn v_redragonM913DecodeMacroAction_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_54=Cell::new(U);
store(&v_bytes_54,arg(args,0));
{

if c.truth({let left=B(c.cmp(c.get(v_bytes_54.get(),S("length"))?,D(3.0))<0.0);if !c.truth(left){B(!c.eq({let left=c.get(v_bytes_54.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},D(6.0)))}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("slot"),D((c.int({let left=c.get(v_bytes_54.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64)),
(S("repeat"),D((c.int({let left=c.get(v_bytes_54.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64))]));
}
Ok(U)
}
// redragonM913MacroRepeatFromCode @ 130
fn v_redragonM913MacroRepeatFromCode_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_56=Cell::new(U);
store(&v_code_56,arg(args,0));
{

if c.truth(B(c.eq(v_code_56.get(),D(254.0)))){return Ok(S("hold"));}
if c.truth(B(c.eq(v_code_56.get(),D(255.0)))){return Ok(S("toggle"));}
return Ok({if c.truth({let left=B(c.cmp(v_code_56.get(),D(1.0))>=0.0);if c.truth(left){B(c.cmp(v_code_56.get(),D(253.0))<=0.0)}else{left}}){v_code_56.get()}else{D(1.0)}});
}
Ok(U)
}
