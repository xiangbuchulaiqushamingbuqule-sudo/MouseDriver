// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// lamzu/lunafury-buttons.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_lamzu_lunafury_buttons","lunafuryIsMappedButton",c.func(v_lunafuryIsMappedButton_1,false,None,&[]));
c.define("m_lamzu_lunafury_buttons","byte",c.func(v_byte_3,false,None,&[]));
c.define("m_lamzu_lunafury_buttons","keyUsage",c.func(v_keyUsage_5,false,None,&[]));
c.define("m_lamzu_lunafury_buttons","lunafuryKeyboardAction",c.func(v_lunafuryKeyboardAction_7,false,None,&[]));
c.define("m_lamzu_lunafury_buttons","lunafuryParseKeyboardAction",c.func(v_lunafuryParseKeyboardAction_10,false,None,&[]));
c.define("m_lamzu_lunafury_buttons","lunafuryEncodeButtonAction",c.func(v_lunafuryEncodeButtonAction_15,false,None,&[]));
c.define("m_lamzu_lunafury_buttons","lunafuryButtonActionWritable",c.func(v_lunafuryButtonActionWritable_19,false,None,&[]));
c.define("m_lamzu_lunafury_buttons","lunafuryDecodeButtonAction",c.func(v_lunafuryDecodeButtonAction_21,false,None,&[]));
c.define("m_lamzu_lunafury_buttons","scope",c.func(v_scope_35,false,None,&[]));
c.define("m_lamzu_lunafury_buttons","lunafuryReadButton",c.func(v_lunafuryReadButton_38,false,None,&[]));
c.define("m_lamzu_lunafury_buttons","lunafuryWriteButton",c.func(v_lunafuryWriteButton_42,false,None,&[]));
c.define("m_lamzu_lunafury_buttons","lunafuryDecodeButton",c.func(v_lunafuryDecodeButton_51,false,None,&[]));
c.define("m_lamzu_lunafury_buttons","LUNAFURY_BUTTON_IDS",c.obj(&[(S("Left"),D(1.0)),
(S("Right"),D(2.0)),
(S("Middle"),D(3.0)),
(S("Back"),D(4.0)),
(S("Forward"),D(5.0))]));
c.define("m_lamzu_lunafury_buttons","ACTIONS",c.literal("{\"Disabled\":{\"functionId\":0,\"data\":[]},\"Left Click\":{\"functionId\":1,\"data\":[1]},\"Right Click\":{\"functionId\":1,\"data\":[2]},\"Middle Click\":{\"functionId\":1,\"data\":[3]},\"Back\":{\"functionId\":1,\"data\":[4]},\"Forward\":{\"functionId\":1,\"data\":[5]},\"Scroll Up\":{\"functionId\":1,\"data\":[16]},\"Scroll Down\":{\"functionId\":1,\"data\":[17]},\"DPI Cycle\":{\"functionId\":7,\"data\":[6]},\"DPI Up\":{\"functionId\":7,\"data\":[1]},\"DPI Down\":{\"functionId\":7,\"data\":[2]}}")?);
{'v_loop_56: for elem in c.items(c.literal("[[\"Media Player\",387],[\"Play/Pause\",205],[\"Next Track\",181],[\"Previous Track\",182],[\"Volume Up\",233],[\"Volume Down\",234],[\"Mute\",226],[\"Stop\",183],[\"Calculator\",402],[\"My Computer\",404],[\"Browser Home\",547],[\"Email\",394],[\"Brightness Up\",111],[\"Brightness Down\",112]]")?)?{c.step()?;let v_name_57=Cell::new(U);
let v_usage_58=Cell::new(U);let v_v_59=elem;store(&v_name_57,c.get(v_v_59,D(0.0))?);store(&v_usage_58,c.get(v_v_59,D(1.0))?);'v_loop_56_next: {let _={let obj=c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"ACTIONS")?;let key=v_name_57.get();c.set(obj,key,c.obj(&[(S("functionId"),D(5.0)),
(S("data"),c.list(&[D((c.int(v_usage_58.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_usage_58.get())&c.int(D(255.0)))as f64)]))]))?};}}}
c.define("m_lamzu_lunafury_buttons","LUNAFURY_BUTTON_ACTIONS",c.method(c.global("Object"),S("freeze"),&[c.method(c.global("Object"),S("keys"),&[c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"ACTIONS")?])?])?);
Ok(U)
}
// lunafuryIsMappedButton @ 27
fn v_lunafuryIsMappedButton_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_2=Cell::new(U);
store(&v_button_2,arg(args,0));
{

return Ok(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"LUNAFURY_BUTTON_IDS")?,v_button_2.get()])?);
}
Ok(U)
}
// byte @ 30
fn v_byte_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_4=Cell::new(U);
store(&v_value_4,arg(args,0));
{

return Ok({let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_value_4.get()])?;if c.truth(left){B(c.cmp(v_value_4.get(),D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_value_4.get(),D(255.0))<=0.0)}else{left}});
}
Ok(U)
}
// keyUsage @ 31
fn v_keyUsage_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_usage_6=Cell::new(U);
store(&v_usage_6,arg(args,0));
{

return Ok({let left=c.method(c.global("Number"),S("isInteger"),&[v_usage_6.get()])?;if c.truth(left){{let left={let left={let left=B(c.cmp(v_usage_6.get(),D(4.0))>=0.0);if c.truth(left){B(c.cmp(v_usage_6.get(),D(99.0))<=0.0)}else{left}};if c.truth(left){B(!c.eq(v_usage_6.get(),D(50.0)))}else{left}};if !c.truth(left){c.method(c.list(&[D(224.0),D(225.0),D(226.0),D(228.0),D(229.0),D(230.0)]),S("includes"),&[v_usage_6.get()])?}else{left}}}else{left}});
}
Ok(U)
}
// lunafuryKeyboardAction @ 36
fn v_lunafuryKeyboardAction_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_modifiers_8=Cell::new(U);
let v_usage_9=Cell::new(U);
store(&v_modifiers_8,arg(args,0));
store(&v_usage_9,arg(args,1));
{

if c.truth({let left=B(!c.truth(c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"byte")?,U,&[v_modifiers_8.get()])?));if !c.truth(left){B(!c.truth(c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"keyUsage")?,U,&[v_usage_9.get()])?))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Unsupported LunaFury keyboard binding.")])?);}
return Ok(c.concat(&[S("Keyboard:"),v_modifiers_8.get(),S(":"),v_usage_9.get(),S("")]));
}
Ok(U)
}
// lunafuryParseKeyboardAction @ 41
fn v_lunafuryParseKeyboardAction_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_11=Cell::new(U);
store(&v_action_11,arg(args,0));
{
let v_match_12=Cell::new(U);
let v_modifiers_13=Cell::new(U);
let v_usage_14=Cell::new(U);
store(&v_match_12,c.method(c.pattern("^Keyboard:(0|[1-9]\\d{0,2}):(0|[1-9]\\d{0,2})$",""),S("exec"),&[v_action_11.get()])?);
if c.truth(B(!c.truth(v_match_12.get()))){return Ok(U);}
store(&v_modifiers_13,c.call(c.global("Number"),U,&[c.get(v_match_12.get(),D(1.0))?])?);
store(&v_usage_14,c.call(c.global("Number"),U,&[c.get(v_match_12.get(),D(2.0))?])?);
return Ok({if c.truth({let left=c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"byte")?,U,&[v_modifiers_13.get()])?;if c.truth(left){c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"keyUsage")?,U,&[v_usage_14.get()])?}else{left}}){c.obj(&[(S("modifiers"),v_modifiers_13.get()),
(S("usage"),v_usage_14.get())])}else{U}});
}
Ok(U)
}
// lunafuryEncodeButtonAction @ 48
fn v_lunafuryEncodeButtonAction_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_16=Cell::new(U);
store(&v_action_16,arg(args,0));
{
let v_keyboard_17=Cell::new(U);
if c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"ACTIONS")?,v_action_16.get()])?){return Ok(c.obj(&[(S("functionId"),c.get(c.get(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"ACTIONS")?,v_action_16.get())?,S("functionId"))?),
(S("data"),c.list(&{let mut v_v_18=Vec::new();v_v_18.extend(c.items(c.get(c.get(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"ACTIONS")?,v_action_16.get())?,S("data"))?)?);v_v_18}))]));}
store(&v_keyboard_17,c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"lunafuryParseKeyboardAction")?,U,&[v_action_16.get()])?);
if c.truth(v_keyboard_17.get()){return Ok(c.obj(&[(S("functionId"),D(4.0)),
(S("data"),c.list(&[c.get(v_keyboard_17.get(),S("modifiers"))?,c.get(v_keyboard_17.get(),S("usage"))?]))]));}
return Err(c.new_(c.global("Error"),&[S("Unsupported LunaFury button action.")])?);
}
Ok(U)
}
// lunafuryButtonActionWritable @ 56
fn v_lunafuryButtonActionWritable_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_20=Cell::new(U);
store(&v_action_20,arg(args,0));
{

return Ok({let left=c.method(c.global("Object"),S("hasOwn"),&[c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"ACTIONS")?,v_action_20.get()])?;if !c.truth(left){B(!c.eq(c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"lunafuryParseKeyboardAction")?,U,&[v_action_20.get()])?,U))}else{left}});
}
Ok(U)
}
// callback @ 62
fn v_callback_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_24=caps[0];
let v_value_33=Cell::new(U);
let v_index_34=Cell::new(U);
store(&v_value_33,arg(args,0));
store(&v_index_34,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_data_24),v_index_34.get())?,v_value_33.get())))
}
// callback @ 61
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_functionId_23=caps[0];
let v_data_24=caps[1];
let v_known_30=Cell::new(U);
let v_v_31=arg(args,0);store(&v_known_30,c.get(v_v_31,D(1.0))?);
Ok({let left={let left=B(c.eq(c.get(v_known_30.get(),S("functionId"))?,c.val(v_functionId_23)));if c.truth(left){B(c.eq(c.get(c.get(v_known_30.get(),S("data"))?,S("length"))?,c.get(c.val(v_data_24),S("length"))?))}else{left}};if c.truth(left){c.method(c.get(v_known_30.get(),S("data"))?,S("every"),&[c.func(v_callback_32,false,Some(this),&[v_data_24])])?}else{left}})
}
// lunafuryDecodeButtonAction @ 59
fn v_lunafuryDecodeButtonAction_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_binding_22=Cell::new(U);
store(&v_binding_22,arg(args,0));
{
let v_functionId_23=c.slot(U);
let v_data_24=c.slot(U);
let v_action_25=Cell::new(U);
let v_kind_26=Cell::new(U);
let v_v_27=v_binding_22.get();c.assign(v_functionId_23,c.get(v_v_27,S("functionId"))?);c.assign(v_data_24,c.get(v_v_27,S("data"))?);
store(&v_action_25,'v_opt_28: {c.get({let optional=c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"ACTIONS")?])?,S("find"),&[c.func(v_callback_29,false,Some(this),&[v_functionId_23,v_data_24])])?;if optional.nil(){break 'v_opt_28 U;}optional},D(0.0))?});
if c.truth(v_action_25.get()){return Ok(v_action_25.get());}
if c.truth({let left={let left={let left=B(c.eq(c.val(v_functionId_23),D(4.0)));if c.truth(left){B(c.eq(c.get(c.val(v_data_24),S("length"))?,D(2.0)))}else{left}};if c.truth(left){c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"byte")?,U,&[c.get(c.val(v_data_24),D(0.0))?])?}else{left}};if c.truth(left){c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"keyUsage")?,U,&[c.get(c.val(v_data_24),D(1.0))?])?}else{left}}){{

return Ok(c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"lunafuryKeyboardAction")?,U,&[c.get(c.val(v_data_24),D(0.0))?,c.get(c.val(v_data_24),D(1.0))?])?);
}}
store(&v_kind_26,{if c.truth(c.method(c.list(&[D(16.0),D(17.0),D(18.0)]),S("includes"),&[c.val(v_functionId_23)])?){S("Macro")}else{S("Unknown")}});
return Ok(c.concat(&[S(""),v_kind_26.get(),S(":"),c.val(v_functionId_23),S(":"),c.method(c.val(v_data_24),S("join"),&[S(",")])?,S("")]));
}
Ok(U)
}
// scope @ 72
fn v_scope_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_36=Cell::new(U);
let v_button_37=Cell::new(U);
store(&v_profile_36,arg(args,0));
store(&v_button_37,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_36.get()])?));if !c.truth(left){B(c.cmp(v_profile_36.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_36.get(),D(3.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid LunaFury profile.")])?);}
if c.truth(B(!c.truth(c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"lunafuryIsMappedButton")?,U,&[v_button_37.get()])?))){return Err(c.new_(c.global("Error"),&[S("Unknown LunaFury physical button.")])?);}
return Ok(c.get(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"LUNAFURY_BUTTON_IDS")?,v_button_37.get())?);
}
Ok(U)
}
// lunafuryReadButton @ 79
fn v_lunafuryReadButton_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_39=Cell::new(U);
let v_button_40=Cell::new(U);
store(&v_profile_39,arg(args,0));
store(&v_button_40,arg(args,1));
{
let v_id_41=Cell::new(U);
store(&v_id_41,c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"scope")?,U,&[v_profile_39.get(),v_button_40.get()])?);
return Ok(c.obj(&[(S("target"),D(2.0)),
(S("page"),D(3.0)),
(S("command"),D(128.0)),
(S("length"),D(15.0)),
(S("args"),c.list(&[v_profile_39.get(),v_id_41.get(),D(0.0),D(255.0),D(10.0)]))]));
}
Ok(U)
}
// lunafuryWriteButton @ 83
fn v_lunafuryWriteButton_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_43=Cell::new(U);
let v_button_44=Cell::new(U);
let v_action_45=Cell::new(U);
store(&v_profile_43,arg(args,0));
store(&v_button_44,arg(args,1));
store(&v_action_45,arg(args,2));
{
let v_id_46=Cell::new(U);
let v_functionId_47=Cell::new(U);
let v_data_48=Cell::new(U);
store(&v_id_46,c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"scope")?,U,&[v_profile_43.get(),v_button_44.get()])?);
let v_v_49=c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"lunafuryEncodeButtonAction")?,U,&[v_action_45.get()])?;store(&v_functionId_47,c.get(v_v_49,S("functionId"))?);store(&v_data_48,c.get(v_v_49,S("data"))?);
return Ok(c.obj(&[(S("target"),D(2.0)),
(S("page"),D(3.0)),
(S("command"),D(0.0)),
(S("length"),c.add(D(5.0),c.get(v_data_48.get(),S("length"))?)),
(S("args"),c.list(&{let mut v_v_50=Vec::new();v_v_50.push(v_profile_43.get());v_v_50.push(v_id_46.get());v_v_50.push(D(0.0));v_v_50.push(v_functionId_47.get());v_v_50.push(c.get(v_data_48.get(),S("length"))?);v_v_50.extend(c.items(v_data_48.get())?);v_v_50}))]));
}
Ok(U)
}
// lunafuryDecodeButton @ 89
fn v_lunafuryDecodeButton_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_52=Cell::new(U);
let v_profile_53=Cell::new(U);
let v_button_54=Cell::new(U);
store(&v_payload_52,arg(args,0));
store(&v_profile_53,arg(args,1));
store(&v_button_54,arg(args,2));
{
let v_id_55=Cell::new(U);
store(&v_id_55,c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"scope")?,U,&[v_profile_53.get(),v_button_54.get()])?);
if c.truth({let left={let left={let left={let left={let left=B(c.cmp(c.get(v_payload_52.get(),S("length"))?,D(5.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_payload_52.get(),D(0.0))?,v_profile_53.get()))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_payload_52.get(),D(1.0))?,v_id_55.get()))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_payload_52.get(),D(2.0))?,D(0.0)))}else{left}};if !c.truth(left){B(c.cmp(c.get(v_payload_52.get(),D(4.0))?,D(10.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_payload_52.get(),S("length"))?,c.add(D(5.0),c.get(v_payload_52.get(),D(4.0))?))<0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid LunaFury button reply.")])?);}
return Ok(c.obj(&[(S("functionId"),c.get(v_payload_52.get(),D(3.0))?),
(S("data"),c.method(c.global("Array"),S("from"),&[c.method(v_payload_52.get(),S("slice"),&[D(5.0),c.add(D(5.0),c.get(v_payload_52.get(),D(4.0))?)])?])?)]));
}
Ok(U)
}
