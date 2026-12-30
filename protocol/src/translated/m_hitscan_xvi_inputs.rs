// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// hitscan/xvi-inputs.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_hitscan_xvi_inputs","integer",c.func(v_integer_1,false,None,&[]));
c.define("m_hitscan_xvi_inputs","checkedData",c.func(v_checkedData_6,false,None,&[]));
c.define("m_hitscan_xvi_inputs","hitscanXviEncodeButtonAction",c.func(v_hitscanXviEncodeButtonAction_11,false,None,&[]));
c.define("m_hitscan_xvi_inputs","sameData",c.func(v_sameData_22,false,None,&[]));
c.define("m_hitscan_xvi_inputs","hitscanXviDecodeButtonAction",c.func(v_hitscanXviDecodeButtonAction_28,false,None,&[]));
c.define("m_hitscan_xvi_inputs","hitscanXviButtonActionForLabel",c.func(v_hitscanXviButtonActionForLabel_54,false,None,&[]));
c.define("m_hitscan_xvi_inputs","modifierLabel",c.func(v_modifierLabel_60,false,None,&[]));
c.define("m_hitscan_xvi_inputs","hitscanXviButtonLabel",c.func(v_hitscanXviButtonLabel_69,false,None,&[]));
c.define("m_hitscan_xvi_inputs","hitscanXviIsLeftClick",c.func(v_hitscanXviIsLeftClick_81,false,None,&[]));
c.define("m_hitscan_xvi_inputs","hitscanXviEncodeMacroEvents",c.func(v_hitscanXviEncodeMacroEvents_84,false,None,&[]));
c.define("m_hitscan_xvi_inputs","hitscanXviDecodeMacroEvents",c.func(v_hitscanXviDecodeMacroEvents_94,false,None,&[]));
c.define("m_hitscan_xvi_inputs","gbkEncoder",c.func(v_gbkEncoder_116,false,None,&[]));
c.define("m_hitscan_xvi_inputs","hitscanXviEncodeGbkName",c.func(v_hitscanXviEncodeGbkName_126,false,None,&[]));
c.define("m_hitscan_xvi_inputs","hitscanXviDecodeGbkName",c.func(v_hitscanXviDecodeGbkName_137,false,None,&[]));
c.define("m_hitscan_xvi_inputs","HITSCAN_XVI_KEY_CODES",c.call(c.func(v_callback_147,false,Some(this),&[]),U,&[])?);
c.define("m_hitscan_xvi_inputs","HITSCAN_XVI_MODIFIER_CODES",c.method(c.global("Object"),S("freeze"),&[c.obj(&[(S("ControlLeft"),D(1.0)),
(S("ShiftLeft"),D(2.0)),
(S("AltLeft"),D(4.0)),
(S("MetaLeft"),D(8.0)),
(S("ControlRight"),D(16.0)),
(S("ShiftRight"),D(32.0)),
(S("AltRight"),D(64.0)),
(S("MetaRight"),D(128.0))])])?);
c.define("m_hitscan_xvi_inputs","HITSCAN_XVI_MOUSE_BITS",c.method(c.global("Object"),S("freeze"),&[c.obj(&[(S("MouseLeft"),D(1.0)),
(S("MouseRight"),D(2.0)),
(S("MouseMiddle"),D(4.0)),
(S("MouseBack"),D(8.0)),
(S("MouseForward"),D(16.0))])])?);
c.define("m_hitscan_xvi_inputs","HITSCAN_XVI_SIMPLE_ACTIONS",c.method(c.global("Object"),S("freeze"),&[c.obj(&[(S("disabled"),c.obj(&[(S("functionId"),D(0.0)),
(S("data"),c.list(&[]))])),
(S("dpi"),c.obj(&[(S("functionId"),D(7.0)),
(S("data"),c.list(&[D(6.0)]))])),
(S("dpi-up"),c.obj(&[(S("functionId"),D(7.0)),
(S("data"),c.list(&[D(1.0)]))])),
(S("dpi-down"),c.obj(&[(S("functionId"),D(7.0)),
(S("data"),c.list(&[D(2.0)]))])),
(S("profile-switch"),c.obj(&[(S("functionId"),D(8.0)),
(S("data"),c.list(&[D(3.0)]))])),
(S("polling-loop"),c.obj(&[(S("functionId"),D(13.0)),
(S("data"),c.list(&[D(3.0)]))]))])])?);
c.define("m_hitscan_xvi_inputs","HITSCAN_XVI_MOUSE_ACTIONS",c.method(c.global("Object"),S("freeze"),&[c.obj(&[(S("left"),D(1.0)),
(S("right"),D(2.0)),
(S("middle"),D(3.0)),
(S("back"),D(4.0)),
(S("forward"),D(5.0)),
(S("scroll-up"),D(16.0)),
(S("scroll-down"),D(17.0))])])?);
c.define("m_hitscan_xvi_inputs","HITSCAN_XVI_MEDIA_CODES",c.method(c.global("Object"),S("freeze"),&[c.literal("{\"media-player\":387,\"media-play-pause\":205,\"media-next\":181,\"media-previous\":182,\"volume-up\":233,\"volume-down\":234,\"mute\":226,\"media-stop\":183,\"calculator\":402,\"my-pc\":404,\"www-home\":547,\"email\":394,\"lighting-up\":111,\"lighting-down\":112}")?])?);
c.define("m_hitscan_xvi_inputs","HITSCAN_XVI_MEDIA_LABELS",c.method(c.global("Object"),S("freeze"),&[c.literal("{\"media-player\":\"Media Player\",\"media-play-pause\":\"Play/Pause\",\"media-next\":\"Next Track\",\"media-previous\":\"Previous Track\",\"volume-up\":\"Volume Up\",\"volume-down\":\"Volume Down\",\"mute\":\"Mute\",\"media-stop\":\"Media Stop\",\"calculator\":\"Calculator\",\"my-pc\":\"My PC\",\"www-home\":\"WWW Home\",\"email\":\"Email\",\"lighting-up\":\"Lighting Up\",\"lighting-down\":\"Lighting Down\"}")?])?);
c.define("m_hitscan_xvi_inputs","HITSCAN_XVI_BUTTON_LABELS",c.list(&{let mut v_v_155=Vec::new();v_v_155.push(c.list(&[S("Left Click"),c.obj(&[(S("kind"),S("mouse")),
(S("button"),S("left"))])]));v_v_155.push(c.list(&[S("Right Click"),c.obj(&[(S("kind"),S("mouse")),
(S("button"),S("right"))])]));v_v_155.push(c.list(&[S("Middle Click"),c.obj(&[(S("kind"),S("mouse")),
(S("button"),S("middle"))])]));v_v_155.push(c.list(&[S("Backward"),c.obj(&[(S("kind"),S("mouse")),
(S("button"),S("back"))])]));v_v_155.push(c.list(&[S("Forward"),c.obj(&[(S("kind"),S("mouse")),
(S("button"),S("forward"))])]));v_v_155.push(c.list(&[S("Scroll Up"),c.obj(&[(S("kind"),S("mouse")),
(S("button"),S("scroll-up"))])]));v_v_155.push(c.list(&[S("Scroll Down"),c.obj(&[(S("kind"),S("mouse")),
(S("button"),S("scroll-down"))])]));v_v_155.push(c.list(&[S("DPI Loop"),c.obj(&[(S("kind"),S("simple")),
(S("action"),S("dpi"))])]));v_v_155.push(c.list(&[S("DPI+"),c.obj(&[(S("kind"),S("simple")),
(S("action"),S("dpi-up"))])]));v_v_155.push(c.list(&[S("DPI-"),c.obj(&[(S("kind"),S("simple")),
(S("action"),S("dpi-down"))])]));v_v_155.push(c.list(&[S("Profile Switch"),c.obj(&[(S("kind"),S("simple")),
(S("action"),S("profile-switch"))])]));v_v_155.push(c.list(&[S("Polling Rate Switch"),c.obj(&[(S("kind"),S("simple")),
(S("action"),S("polling-loop"))])]));v_v_155.extend(c.items(c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_MEDIA_CODES")?])?,S("map"),&[c.func(v_callback_156,false,Some(this),&[])])?)?);v_v_155.push(c.list(&[S("Disable"),c.obj(&[(S("kind"),S("simple")),
(S("action"),S("disabled"))])]));v_v_155}));
c.define("m_hitscan_xvi_inputs","DEFAULT_PROFILE_PREFIX",c.list(&[D(80.0),D(0.0),D(114.0),D(0.0),D(111.0),D(0.0),D(102.0),D(0.0),D(105.0),D(0.0),D(108.0),D(0.0),D(101.0),D(0.0),D(32.0),D(0.0)]));
c.define("m_hitscan_xvi_inputs","encodeTable",Null);
Ok(U)
}
// integer @ 11
fn v_integer_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_2=Cell::new(U);
let v_min_3=Cell::new(U);
let v_max_4=Cell::new(U);
let v_label_5=Cell::new(U);
store(&v_value_2,arg(args,0));
store(&v_min_3,arg(args,1));
store(&v_max_4,arg(args,2));
store(&v_label_5,arg(args,3));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_2.get()])?));if !c.truth(left){B(c.cmp(v_value_2.get(),v_min_3.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_2.get(),v_max_4.get())>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid Hitscan "),v_label_5.get(),S(": "),v_value_2.get(),S(".")])])?);}
}
Ok(U)
}
// checkedData @ 71
fn v_checkedData_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_7=Cell::new(U);
store(&v_data_7,arg(args,0));
{

{'v_loop_8: for elem in c.items(v_data_7.get())?{c.step()?;let v_byte_9=Cell::new(U);store(&v_byte_9,elem);'v_loop_8_next: {let _=c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"integer")?,U,&[v_byte_9.get(),D(0.0),D(255.0),S("button byte")])?;}}}
return Ok(c.list(&{let mut v_v_10=Vec::new();v_v_10.extend(c.items(v_data_7.get())?);v_v_10}));
}
Ok(U)
}
// hitscanXviEncodeButtonAction @ 76
fn v_hitscanXviEncodeButtonAction_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_12=Cell::new(U);
store(&v_action_12,arg(args,0));
{

'v_switch_13:{let disc=c.get(v_action_12.get(),S("kind"))?;let start=if c.eq(disc,S("custom")){0}else if c.eq(disc,S("mouse")){1}else if c.eq(disc,S("simple")){2}else if c.eq(disc,S("media")){3}else if c.eq(disc,S("key")){4}else if c.eq(disc,S("dpiLock")){5}else if c.eq(disc,S("macro")){6}else {7};if start<=0 {let _=c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"integer")?,U,&[c.get(v_action_12.get(),S("functionId"))?,D(0.0),D(255.0),S("button function")])?;
return Ok(c.obj(&[(S("functionId"),c.get(v_action_12.get(),S("functionId"))?),
(S("data"),c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"checkedData")?,U,&[c.get(v_action_12.get(),S("data"))?])?)]));}
if start<=1 {{
let v_code_14=Cell::new(U);
store(&v_code_14,c.get(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_MOUSE_ACTIONS")?,c.get(v_action_12.get(),S("button"))?)?);
if c.truth(B(c.eq(v_code_14.get(),U))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unknown Hitscan mouse action "),c.get(v_action_12.get(),S("button"))?,S(".")])])?);}
return Ok(c.obj(&[(S("functionId"),D(1.0)),
(S("data"),c.list(&[v_code_14.get()]))]));
}}
if start<=2 {{
let v_entry_15=Cell::new(U);
store(&v_entry_15,c.get(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_SIMPLE_ACTIONS")?,c.get(v_action_12.get(),S("action"))?)?);
if c.truth(B(!c.truth(v_entry_15.get()))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unknown Hitscan button action "),c.get(v_action_12.get(),S("action"))?,S(".")])])?);}
return Ok(c.obj(&[(S("functionId"),c.get(v_entry_15.get(),S("functionId"))?),
(S("data"),c.list(&{let mut v_v_16=Vec::new();v_v_16.extend(c.items(c.get(v_entry_15.get(),S("data"))?)?);v_v_16}))]));
}}
if start<=3 {{
let v_code_17=Cell::new(U);
store(&v_code_17,c.get(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_MEDIA_CODES")?,c.get(v_action_12.get(),S("media"))?)?);
if c.truth(B(c.eq(v_code_17.get(),U))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unknown Hitscan media action "),c.get(v_action_12.get(),S("media"))?,S(".")])])?);}
return Ok(c.obj(&[(S("functionId"),D(5.0)),
(S("data"),c.list(&[D((c.int(v_code_17.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_code_17.get())&c.int(D(255.0)))as f64)]))]));
}}
if start<=4 {{
let v_key_18=Cell::new(U);
let v_modifiers_19=Cell::new(U);
let _=c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"integer")?,U,&[c.get(v_action_12.get(),S("modifiers"))?,D(0.0),D(255.0),S("key modifiers")])?;
store(&v_key_18,{let left=c.get(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_KEY_CODES")?,c.get(v_action_12.get(),S("key"))?)?;if left.nil(){D(0.0)}else{left}});
store(&v_modifiers_19,D((c.int(c.get(v_action_12.get(),S("modifiers"))?)|c.int({let left=c.get(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_MODIFIER_CODES")?,c.get(v_action_12.get(),S("key"))?)?;if left.nil(){D(0.0)}else{left}}))as f64));
let _=c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"integer")?,U,&[v_modifiers_19.get(),D(0.0),D(255.0),S("key modifiers")])?;
if c.truth({let left=B(!c.truth(v_key_18.get()));if c.truth(left){B(!c.truth(v_modifiers_19.get()))}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("A Hitscan key binding needs a key or modifier.")])?);}
return Ok(c.obj(&[(S("functionId"),D(4.0)),
(S("data"),c.list(&[v_modifiers_19.get(),v_key_18.get()]))]));
}}
if start<=5 {{

let _=c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"integer")?,U,&[c.get(v_action_12.get(),S("dpi"))?,D(50.0),D(30000.0),S("DPI lock")])?;
return Ok(c.obj(&[(S("functionId"),D(7.0)),
(S("data"),c.list(&[D(5.0),D((c.int(c.get(v_action_12.get(),S("dpi"))?)>>(c.int(D(8.0))&31))as f64),D((c.int(c.get(v_action_12.get(),S("dpi"))?)&c.int(D(255.0)))as f64),D((c.int(c.get(v_action_12.get(),S("dpi"))?)>>(c.int(D(8.0))&31))as f64),D((c.int(c.get(v_action_12.get(),S("dpi"))?)&c.int(D(255.0)))as f64)]))]));
}}
if start<=6 {{
let v_functionId_20=Cell::new(U);
let v_data_21=Cell::new(U);
let _=c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"integer")?,U,&[c.get(v_action_12.get(),S("macro"))?,D(1.0),D(65535.0),S("macro id")])?;
let _=c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"integer")?,U,&[c.get(v_action_12.get(),S("runCount"))?,D(1.0),D(255.0),S("macro repeat count")])?;
store(&v_functionId_20,{if c.truth(B(c.eq(c.get(v_action_12.get(),S("runMode"))?,S("held")))){D(17.0)}else{{if c.truth(B(c.eq(c.get(v_action_12.get(),S("runMode"))?,S("toggle")))){D(18.0)}else{D(16.0)}}}});
store(&v_data_21,c.list(&[D((c.int(c.get(v_action_12.get(),S("macro"))?)>>(c.int(D(8.0))&31))as f64),D((c.int(c.get(v_action_12.get(),S("macro"))?)&c.int(D(255.0)))as f64)]));
if c.truth({let left=B(!c.eq(c.get(v_action_12.get(),S("runMode"))?,S("held")));if c.truth(left){B(!c.eq(c.get(v_action_12.get(),S("runMode"))?,S("toggle")))}else{left}}){let _=c.method(v_data_21.get(),S("push"),&[{if c.truth(B(c.eq(c.get(v_action_12.get(),S("runMode"))?,S("once")))){D(1.0)}else{c.get(v_action_12.get(),S("runCount"))?}}])?;}
return Ok(c.obj(&[(S("functionId"),v_functionId_20.get()),
(S("data"),v_data_21.get())]));
}}}
}
Ok(U)
}
// callback @ 124
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_right_24=caps[0];
let v_byte_26=Cell::new(U);
let v_index_27=Cell::new(U);
store(&v_byte_26,arg(args,0));
store(&v_index_27,arg(args,1));
Ok(B(c.eq(v_byte_26.get(),c.get(c.val(v_right_24),v_index_27.get())?)))
}
// sameData @ 123
fn v_sameData_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_left_23=Cell::new(U);
let v_right_24=c.slot(U);
store(&v_left_23,arg(args,0));
c.assign(v_right_24,arg(args,1));
{

return Ok({let left=B(c.eq(c.get(v_left_23.get(),S("length"))?,c.get(c.val(v_right_24),S("length"))?));if c.truth(left){c.method(v_left_23.get(),S("every"),&[c.func(v_callback_25,false,Some(this),&[v_right_24])])?}else{left}});
}
Ok(U)
}
// callback @ 142
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_key_46=caps[0];
let v_code_50=Cell::new(U);
store(&v_code_50,arg(args,0));
Ok(B(c.eq(c.get(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_KEY_CODES")?,v_code_50.get())?,c.val(v_key_46))))
}
// hitscanXviDecodeButtonAction @ 126
fn v_hitscanXviDecodeButtonAction_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_binding_29=Cell::new(U);
store(&v_binding_29,arg(args,0));
{
let v_functionId_30=Cell::new(U);
let v_data_31=Cell::new(U);
let v_v_32=v_binding_29.get();store(&v_functionId_30,c.get(v_v_32,S("functionId"))?);store(&v_data_31,c.get(v_v_32,S("data"))?);
{'v_loop_33: for elem in c.items(c.method(c.global("Object"),S("entries"),&[c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_MOUSE_ACTIONS")?])?)?{c.step()?;let v_button_34=Cell::new(U);
let v_code_35=Cell::new(U);let v_v_36=elem;store(&v_button_34,c.get(v_v_36,D(0.0))?);store(&v_code_35,c.get(v_v_36,D(1.0))?);'v_loop_33_next: {{

if c.truth({let left=B(c.eq(v_functionId_30.get(),D(1.0)));if c.truth(left){c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"sameData")?,U,&[v_data_31.get(),c.list(&[v_code_35.get()])])?}else{left}}){return Ok(c.obj(&[(S("kind"),S("mouse")),
(S("button"),v_button_34.get())]));}
}}}}
{'v_loop_37: for elem in c.items(c.method(c.global("Object"),S("entries"),&[c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_MEDIA_CODES")?])?)?{c.step()?;let v_media_38=Cell::new(U);
let v_code_39=Cell::new(U);let v_v_40=elem;store(&v_media_38,c.get(v_v_40,D(0.0))?);store(&v_code_39,c.get(v_v_40,D(1.0))?);'v_loop_37_next: {{

if c.truth({let left=B(c.eq(v_functionId_30.get(),D(5.0)));if c.truth(left){c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"sameData")?,U,&[v_data_31.get(),c.list(&[D((c.int(v_code_39.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_code_39.get())&c.int(D(255.0)))as f64)])])?}else{left}}){return Ok(c.obj(&[(S("kind"),S("media")),
(S("media"),v_media_38.get())]));}
}}}}
{'v_loop_41: for elem in c.items(c.method(c.global("Object"),S("entries"),&[c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_SIMPLE_ACTIONS")?])?)?{c.step()?;let v_action_42=Cell::new(U);
let v_entry_43=Cell::new(U);let v_v_44=elem;store(&v_action_42,c.get(v_v_44,D(0.0))?);store(&v_entry_43,c.get(v_v_44,D(1.0))?);'v_loop_41_next: {{

if c.truth({let left=B(c.eq(v_functionId_30.get(),c.get(v_entry_43.get(),S("functionId"))?));if c.truth(left){c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"sameData")?,U,&[v_data_31.get(),c.get(v_entry_43.get(),S("data"))?])?}else{left}}){return Ok(c.obj(&[(S("kind"),S("simple")),
(S("action"),v_action_42.get())]));}
}}}}
if c.truth({let left=B(c.eq(v_functionId_30.get(),D(4.0)));if c.truth(left){B(c.eq(c.get(v_data_31.get(),S("length"))?,D(2.0)))}else{left}}){{
let v_modifiers_45=Cell::new(U);
let v_key_46=c.slot(U);
let v_name_47=Cell::new(U);
let v_v_48=v_data_31.get();store(&v_modifiers_45,c.get(v_v_48,D(0.0))?);c.assign(v_key_46,c.get(v_v_48,D(1.0))?);
store(&v_name_47,c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_KEY_CODES")?])?,S("find"),&[c.func(v_callback_49,false,Some(this),&[v_key_46])])?);
if c.truth({let left=B(!c.eq(v_name_47.get(),U));if c.truth(left){B(c.cmp(c.add({let left=v_modifiers_45.get();if left.nil(){D(0.0)}else{left}},{let left=c.val(v_key_46);if left.nil(){D(0.0)}else{left}}),D(0.0))>0.0)}else{left}}){{

return Ok(c.obj(&[(S("kind"),S("key")),
(S("key"),v_name_47.get()),
(S("modifiers"),{let left=v_modifiers_45.get();if left.nil(){D(0.0)}else{left}})]));
}}
}}
if c.truth({let left={let left={let left={let left=B(c.eq(v_functionId_30.get(),D(7.0)));if c.truth(left){B(c.eq(c.get(v_data_31.get(),S("length"))?,D(5.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_data_31.get(),D(0.0))?,D(5.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_data_31.get(),D(1.0))?,c.get(v_data_31.get(),D(3.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_data_31.get(),D(2.0))?,c.get(v_data_31.get(),D(4.0))?))}else{left}}){{
let v_dpi_51=Cell::new(U);
store(&v_dpi_51,D((c.int(D((c.int(c.get(v_data_31.get(),D(1.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_data_31.get(),D(2.0))?))as f64));
if c.truth({let left=B(c.cmp(v_dpi_51.get(),D(50.0))>=0.0);if c.truth(left){B(c.cmp(v_dpi_51.get(),D(30000.0))<=0.0)}else{left}}){return Ok(c.obj(&[(S("kind"),S("dpiLock")),
(S("dpi"),v_dpi_51.get())]));}
}}
if c.truth(c.method(c.list(&[D(16.0),D(17.0),D(18.0)]),S("includes"),&[v_functionId_30.get()])?){{
let v_macro_52=Cell::new(U);
store(&v_macro_52,D((c.int(D((c.int({let left=c.get(v_data_31.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_data_31.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
if c.truth({let left={let left=B(c.cmp(v_macro_52.get(),D(0.0))>0.0);if c.truth(left){B(c.eq(c.get(v_data_31.get(),S("length"))?,{if c.truth(B(c.eq(v_functionId_30.get(),D(16.0)))){D(3.0)}else{D(2.0)}}))}else{left}};if c.truth(left){{let left=B(!c.eq(v_functionId_30.get(),D(16.0)));if !c.truth(left){B(c.cmp({let left=c.get(v_data_31.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}},D(0.0))>0.0)}else{left}}}else{left}}){{

return Ok(c.obj(&[(S("kind"),S("macro")),
(S("macro"),v_macro_52.get()),
(S("runMode"),{if c.truth(B(c.eq(v_functionId_30.get(),D(17.0)))){S("held")}else{{if c.truth(B(c.eq(v_functionId_30.get(),D(18.0)))){S("toggle")}else{S("count")}}}}),
(S("runCount"),{if c.truth(B(c.eq(v_functionId_30.get(),D(16.0)))){c.get(v_data_31.get(),D(2.0))?}else{D(1.0)}})]));
}}
}}
return Ok(c.obj(&[(S("kind"),S("custom")),
(S("functionId"),v_functionId_30.get()),
(S("data"),c.list(&{let mut v_v_53=Vec::new();v_v_53.extend(c.items(v_data_31.get())?);v_v_53}))]));
}
Ok(U)
}
// callback @ 183
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_55=caps[0];
let v_name_58=Cell::new(U);
let v_v_59=arg(args,0);store(&v_name_58,c.get(v_v_59,D(0.0))?);
Ok(B(c.eq(v_name_58.get(),c.val(v_label_55))))
}
// hitscanXviButtonActionForLabel @ 182
fn v_hitscanXviButtonActionForLabel_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_55=c.slot(U);
c.assign(v_label_55,arg(args,0));
{

return Ok({let left='v_opt_56: {c.get({let optional=c.method(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_BUTTON_LABELS")?,S("find"),&[c.func(v_callback_57,false,Some(this),&[v_label_55])])?;if optional.nil(){break 'v_opt_56 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 188
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_64=Cell::new(U);
let v_v_65=arg(args,0);store(&v_name_64,c.get(v_v_65,D(0.0))?);
Ok(c.method(v_name_64.get(),S("replace"),&[c.pattern("Left|Right$",""),S("")])?)
}
// callback @ 187
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_byte_61=caps[0];
let v_bit_67=Cell::new(U);
let v_v_68=arg(args,0);store(&v_bit_67,c.get(v_v_68,D(1.0))?);
Ok(B(!c.eq(D((c.int(c.val(v_byte_61))&c.int(v_bit_67.get()))as f64),D(0.0))))
}
// modifierLabel @ 185
fn v_modifierLabel_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_61=c.slot(U);
c.assign(v_byte_61,arg(args,0));
{
let v_names_62=Cell::new(U);
store(&v_names_62,c.method(c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_MODIFIER_CODES")?])?,S("filter"),&[c.func(v_callback_66,false,Some(this),&[v_byte_61])])?,S("map"),&[c.func(v_callback_63,false,Some(this),&[])])?);
return Ok(c.method(v_names_62.get(),S("join"),&[S("+")])?);
}
Ok(U)
}
// callback @ 201
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_74=Cell::new(U);
store(&v_byte_74,arg(args,0));
Ok(c.method(c.method(v_byte_74.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// callback @ 204
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_binding_71=caps[0];
let v_candidate_78=Cell::new(U);
let v_v_79=arg(args,0);store(&v_candidate_78,c.get(v_v_79,D(1.0))?);
{
let v_encoded_80=Cell::new(U);
store(&v_encoded_80,c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"hitscanXviEncodeButtonAction")?,U,&[v_candidate_78.get()])?);
return Ok({let left=B(c.eq(c.get(v_encoded_80.get(),S("functionId"))?,c.get(c.val(v_binding_71),S("functionId"))?));if c.truth(left){c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"sameData")?,U,&[c.get(v_encoded_80.get(),S("data"))?,c.get(c.val(v_binding_71),S("data"))?])?}else{left}});
}
Ok(U)
}
// hitscanXviButtonLabel @ 191
fn v_hitscanXviButtonLabel_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_70=Cell::new(U);
store(&v_action_70,arg(args,0));
{
let v_binding_71=c.slot(U);
if c.truth(B(c.eq(c.get(v_action_70.get(),S("kind"))?,S("macro")))){return Ok(c.concat(&[S("Macro "),c.get(v_action_70.get(),S("macro"))?,S("")]));}
if c.truth(B(c.eq(c.get(v_action_70.get(),S("kind"))?,S("dpiLock")))){return Ok(c.concat(&[S("DPI Lock "),c.get(v_action_70.get(),S("dpi"))?,S("")]));}
if c.truth(B(c.eq(c.get(v_action_70.get(),S("kind"))?,S("key")))){{
let v_modifiers_72=Cell::new(U);
store(&v_modifiers_72,c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"modifierLabel")?,U,&[D((c.int(c.get(v_action_70.get(),S("modifiers"))?)|c.int({let left=c.get(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_MODIFIER_CODES")?,c.get(v_action_70.get(),S("key"))?)?;if left.nil(){D(0.0)}else{left}}))as f64)])?);
return Ok(c.concat(&[S("Key "),c.get(v_action_70.get(),S("key"))?,S(""),{if c.truth(v_modifiers_72.get()){c.concat(&[S(" ("),v_modifiers_72.get(),S(")")])}else{S("")}},S("")]));
}}
if c.truth(B(c.eq(c.get(v_action_70.get(),S("kind"))?,S("custom")))){{

return Ok(c.concat(&[S("Custom ("),c.method(c.method(c.list(&{let mut v_v_75=Vec::new();v_v_75.push(c.get(v_action_70.get(),S("functionId"))?);v_v_75.extend(c.items(c.get(v_action_70.get(),S("data"))?)?);v_v_75}),S("map"),&[c.func(v_callback_73,false,Some(this),&[])])?,S("join"),&[S(" ")])?,S(")")]));
}}
c.assign(v_binding_71,c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"hitscanXviEncodeButtonAction")?,U,&[v_action_70.get()])?);
return Ok({let left='v_opt_76: {c.get({let optional=c.method(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_BUTTON_LABELS")?,S("find"),&[c.func(v_callback_77,false,Some(this),&[v_binding_71])])?;if optional.nil(){break 'v_opt_76 U;}optional},D(0.0))?};if left.nil(){S("Custom")}else{left}});
}
Ok(U)
}
// hitscanXviIsLeftClick @ 209
fn v_hitscanXviIsLeftClick_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_82=Cell::new(U);
store(&v_action_82,arg(args,0));
{
let v_binding_83=Cell::new(U);
store(&v_binding_83,c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"hitscanXviEncodeButtonAction")?,U,&[v_action_82.get()])?);
return Ok({let left=B(c.eq(c.get(v_binding_83.get(),S("functionId"))?,D(1.0)));if c.truth(left){c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"sameData")?,U,&[c.get(v_binding_83.get(),S("data"))?,c.list(&[c.get(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_MOUSE_ACTIONS")?,S("left"))?])])?}else{left}});
}
Ok(U)
}
// hitscanXviEncodeMacroEvents @ 214
fn v_hitscanXviEncodeMacroEvents_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_events_85=Cell::new(U);
store(&v_events_85,arg(args,0));
{
let v_bytes_86=Cell::new(U);
let v_held_87=Cell::new(U);
let v_mouse_88=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Array"),S("isArray"),&[v_events_85.get()])?));if !c.truth(left){B(c.eq(c.get(v_events_85.get(),S("length"))?,D(0.0)))}else{left}};if !c.truth(left){B(c.cmp(c.get(v_events_85.get(),S("length"))?,D(1000.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("A Hitscan macro needs 1-1000 events.")])?);
}}
store(&v_bytes_86,c.list(&[]));
store(&v_held_87,c.new_(c.global("Set"),&[])?);
store(&v_mouse_88,D(0.0));
{'v_loop_89: for elem in c.items(v_events_85.get())?{c.step()?;let v_event_90=Cell::new(U);store(&v_event_90,elem);'v_loop_89_next: {{
let v_down_91=Cell::new(U);
let v_mouseBit_92=Cell::new(U);
if c.truth(B(c.eq(c.get(v_event_90.get(),S("type"))?,S("delay")))){{

let _=c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"integer")?,U,&[c.get(v_event_90.get(),S("ms"))?,D(0.0),D(60000.0),S("macro delay")])?;
let _=c.method(v_bytes_86.get(),S("push"),&{let mut v_v_93=Vec::new();v_v_93.extend(c.items({if c.truth(B(c.cmp(c.get(v_event_90.get(),S("ms"))?,D(255.0))<=0.0)){c.list(&[D(32.0),c.get(v_event_90.get(),S("ms"))?])}else{c.list(&[D(33.0),D((c.int(c.get(v_event_90.get(),S("ms"))?)>>(c.int(D(8.0))&31))as f64),D((c.int(c.get(v_event_90.get(),S("ms"))?)&c.int(D(255.0)))as f64)])}})?);v_v_93})?;
break 'v_loop_89_next;
}}
if c.truth({let left=B(!c.eq(c.get(v_event_90.get(),S("type"))?,S("down")));if c.truth(left){B(!c.eq(c.get(v_event_90.get(),S("type"))?,S("up")))}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Unknown Hitscan macro event.")])?);}
store(&v_down_91,B(c.eq(c.get(v_event_90.get(),S("type"))?,S("down"))));
if c.truth(B(c.eq(c.method(v_held_87.get(),S("has"),&[c.get(v_event_90.get(),S("key"))?])?,v_down_91.get()))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Hitscan macro key "),c.get(v_event_90.get(),S("key"))?,S(" is not balanced.")])])?);}
if c.truth(v_down_91.get()){let _=c.method(v_held_87.get(),S("add"),&[c.get(v_event_90.get(),S("key"))?])?;}else{let _=c.method(v_held_87.get(),S("delete"),&[c.get(v_event_90.get(),S("key"))?])?;}
store(&v_mouseBit_92,c.get(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_MOUSE_BITS")?,c.get(v_event_90.get(),S("key"))?)?);
if c.truth(B(!c.eq(v_mouseBit_92.get(),U))){{

let _={store(&v_mouse_88,{if c.truth(v_down_91.get()){D((c.int(v_mouse_88.get())|c.int(v_mouseBit_92.get()))as f64)}else{D((c.int(v_mouse_88.get())&c.int(D((!c.int(v_mouseBit_92.get()))as f64)))as f64)}})};
let _=c.method(v_bytes_86.get(),S("push"),&[D(1.0),v_mouse_88.get()])?;
}}else{if c.truth(B(!c.eq(c.get(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_MODIFIER_CODES")?,c.get(v_event_90.get(),S("key"))?)?,U))){{

let _=c.method(v_bytes_86.get(),S("push"),&[{if c.truth(v_down_91.get()){D(9.0)}else{D(10.0)}},c.get(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_MODIFIER_CODES")?,c.get(v_event_90.get(),S("key"))?)?])?;
}}else{if c.truth(B(!c.eq(c.get(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_KEY_CODES")?,c.get(v_event_90.get(),S("key"))?)?,U))){{

let _=c.method(v_bytes_86.get(),S("push"),&[{if c.truth(v_down_91.get()){D(2.0)}else{D(3.0)}},c.get(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_KEY_CODES")?,c.get(v_event_90.get(),S("key"))?)?])?;
}}else{{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported Hitscan macro key "),c.get(v_event_90.get(),S("key"))?,S(".")])])?);
}}}}
}}}}
if c.truth(c.get(v_held_87.get(),S("size"))?){return Err(c.new_(c.global("RangeError"),&[S("A Hitscan macro cannot end with a key held down.")])?);}
return Ok(c.method(c.global("Uint8Array"),S("from"),&[v_bytes_86.get()])?);
}
Ok(U)
}
// callback @ 277
fn v_callback_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_102=caps[0];
let v_code_108=Cell::new(U);
store(&v_code_108,arg(args,0));
Ok(B(c.eq(c.get(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_KEY_CODES")?,v_code_108.get())?,c.val(v_value_102))))
}
// callback @ 283
fn v_callback_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_102=caps[0];
let v_code_111=Cell::new(U);
store(&v_code_111,arg(args,0));
Ok(B(c.eq(c.get(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_MODIFIER_CODES")?,v_code_111.get())?,c.val(v_value_102))))
}
// hitscanXviDecodeMacroEvents @ 255
fn v_hitscanXviDecodeMacroEvents_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_95=Cell::new(U);
store(&v_bytes_95,arg(args,0));
{
let v_data_96=Cell::new(U);
let v_events_97=Cell::new(U);
let v_offset_98=Cell::new(U);
let v_mouse_99=Cell::new(U);
store(&v_data_96,c.method(c.global("Uint8Array"),S("from"),&[v_bytes_95.get()])?);
store(&v_events_97,c.list(&[]));
store(&v_offset_98,D(0.0));
store(&v_mouse_99,D(0.0));
{'v_loop_100: while c.truth(B(c.cmp(v_offset_98.get(),c.get(v_data_96.get(),S("length"))?)<0.0)){c.step()?;'v_loop_100_next: {{
let v_type_101=Cell::new(U);
let v_value_102=c.slot(U);
store(&v_type_101,c.get(v_data_96.get(),{let old=v_offset_98.get();let new=c.add(old,D(1.0));store(&v_offset_98,new);old})?);
if c.truth(B(c.cmp(v_offset_98.get(),c.get(v_data_96.get(),S("length"))?)>=0.0)){return Ok(Null);}
c.assign(v_value_102,c.get(v_data_96.get(),{let old=v_offset_98.get();let new=c.add(old,D(1.0));store(&v_offset_98,new);old})?);
if c.truth({let left=B(c.cmp(v_type_101.get(),D(32.0))>=0.0);if c.truth(left){B(c.cmp(v_type_101.get(),D(35.0))<=0.0)}else{left}}){{
let v_delay_103=Cell::new(U);
store(&v_delay_103,c.val(v_value_102));
{let v_extra_105=Cell::new(U);store(&v_extra_105,D(0.0));'v_loop_104: while c.truth(B(c.cmp(v_extra_105.get(),D(c.num(v_type_101.get())-c.num(D(32.0))))<0.0)){c.step()?;'v_loop_104_next: {{

if c.truth(B(c.cmp(v_offset_98.get(),c.get(v_data_96.get(),S("length"))?)>=0.0)){return Ok(Null);}
let _={store(&v_delay_103,c.add(D(c.num(v_delay_103.get())*c.num(D(256.0))),c.get(v_data_96.get(),{let old=v_offset_98.get();let new=c.add(old,D(1.0));store(&v_offset_98,new);old})?))};
}}let _={let old=v_extra_105.get();let new=c.add(old,D(1.0));store(&v_extra_105,new);old};}}
if c.truth(B(c.cmp(v_delay_103.get(),D(60000.0))>0.0)){return Ok(Null);}
let _=c.method(v_events_97.get(),S("push"),&[c.obj(&[(S("type"),S("delay")),
(S("ms"),v_delay_103.get())])])?;
}}else{if c.truth({let left=B(c.eq(v_type_101.get(),D(2.0)));if !c.truth(left){B(c.eq(v_type_101.get(),D(3.0)))}else{left}}){{
let v_key_106=Cell::new(U);
store(&v_key_106,c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_KEY_CODES")?])?,S("find"),&[c.func(v_callback_107,false,Some(this),&[v_value_102])])?);
if c.truth(B(c.eq(v_key_106.get(),U))){return Ok(Null);}
let _=c.method(v_events_97.get(),S("push"),&[c.obj(&[(S("type"),{if c.truth(B(c.eq(v_type_101.get(),D(2.0)))){S("down")}else{S("up")}}),
(S("key"),v_key_106.get())])])?;
}}else{if c.truth({let left=B(c.eq(v_type_101.get(),D(9.0)));if !c.truth(left){B(c.eq(v_type_101.get(),D(10.0)))}else{left}}){{
let v_key_109=Cell::new(U);
store(&v_key_109,c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_MODIFIER_CODES")?])?,S("find"),&[c.func(v_callback_110,false,Some(this),&[v_value_102])])?);
if c.truth(B(c.eq(v_key_109.get(),U))){return Ok(Null);}
let _=c.method(v_events_97.get(),S("push"),&[c.obj(&[(S("type"),{if c.truth(B(c.eq(v_type_101.get(),D(9.0)))){S("down")}else{S("up")}}),
(S("key"),v_key_109.get())])])?;
}}else{if c.truth(B(c.eq(v_type_101.get(),D(1.0)))){{

if c.truth(B(c.cmp(c.val(v_value_102),D(31.0))>0.0)){return Ok(Null);}
{'v_loop_112: for elem in c.items(c.method(c.global("Object"),S("entries"),&[c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_MOUSE_BITS")?])?)?{c.step()?;let v_key_113=Cell::new(U);
let v_bit_114=Cell::new(U);let v_v_115=elem;store(&v_key_113,c.get(v_v_115,D(0.0))?);store(&v_bit_114,c.get(v_v_115,D(1.0))?);'v_loop_112_next: {{

if c.truth(B(!c.eq(D((c.int(v_mouse_99.get())&c.int(v_bit_114.get()))as f64),D((c.int(c.val(v_value_102))&c.int(v_bit_114.get()))as f64)))){let _=c.method(v_events_97.get(),S("push"),&[c.obj(&[(S("type"),{if c.truth(D((c.int(c.val(v_value_102))&c.int(v_bit_114.get()))as f64)){S("down")}else{S("up")}}),
(S("key"),v_key_113.get())])])?;}
}}}}
let _={store(&v_mouse_99,c.val(v_value_102))};
}}else{{

return Ok(Null);
}}}}}
if c.truth(B(c.cmp(c.get(v_events_97.get(),S("length"))?,D(1000.0))>0.0)){return Ok(Null);}
}}}}
{let result=match (||->Result<Flow,V>{{

let _=c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"hitscanXviEncodeMacroEvents")?,U,&[v_events_97.get()])?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(v_events_97.get());
}
Ok(U)
}
// gbkEncoder @ 315
fn v_gbkEncoder_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_decoder_117=Cell::new(U);
let v_table_118=Cell::new(U);
if c.truth(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"encodeTable")?){return Ok(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"encodeTable")?);}
store(&v_decoder_117,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_decoder_117,c.new_(c.global("TextDecoder"),&[S("gbk"),c.obj(&[(S("fatal"),B(true))])])?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Err(c.new_(c.global("Error"),&[S("This runtime does not provide a GBK TextDecoder.")])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_table_118,c.new_(c.global("Map"),&[])?);
{let v_byte_120=Cell::new(U);store(&v_byte_120,D(0.0));'v_loop_119: while c.truth(B(c.cmp(v_byte_120.get(),D(128.0))<0.0)){c.step()?;'v_loop_119_next: {let _=c.method(v_table_118.get(),S("set"),&[c.method(c.global("String"),S("fromCharCode"),&[v_byte_120.get()])?,c.list(&[v_byte_120.get()])])?;}let _={let old=v_byte_120.get();let new=c.add(old,D(1.0));store(&v_byte_120,new);old};}}
{let v_lead_122=Cell::new(U);store(&v_lead_122,D(129.0));'v_loop_121: while c.truth(B(c.cmp(v_lead_122.get(),D(254.0))<=0.0)){c.step()?;'v_loop_121_next: {{

{let v_trail_124=Cell::new(U);store(&v_trail_124,D(64.0));'v_loop_123: while c.truth(B(c.cmp(v_trail_124.get(),D(254.0))<=0.0)){c.step()?;'v_loop_123_next: {{

if c.truth(B(c.eq(v_trail_124.get(),D(127.0)))){break 'v_loop_123_next;}
{let result=match (||->Result<Flow,V>{{
let v_char_125=Cell::new(U);
store(&v_char_125,c.method(v_decoder_117.get(),S("decode"),&[c.method(c.global("Uint8Array"),S("of"),&[v_lead_122.get(),v_trail_124.get()])?])?);
if c.truth(B(!c.truth(c.method(v_table_118.get(),S("has"),&[v_char_125.get()])?))){let _=c.method(v_table_118.get(),S("set"),&[v_char_125.get(),c.list(&[v_lead_122.get(),v_trail_124.get()])])?;}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_123;},Flow::Continue=>{break 'v_loop_123_next;}}}
}}let _={let old=v_trail_124.get();let new=c.add(old,D(1.0));store(&v_trail_124,new);old};}}
}}let _={let old=v_lead_122.get();let new=c.add(old,D(1.0));store(&v_lead_122,new);old};}}
let _={c.define("m_hitscan_xvi_inputs","encodeTable",v_table_118.get())};
return Ok(v_table_118.get());
}
Ok(U)
}
// callback @ 353
fn v_callback_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_char_131=Cell::new(U);
store(&v_char_131,arg(args,0));
Ok(c.method(v_char_131.get(),S("charCodeAt"),&[D(0.0)])?)
}
// hitscanXviEncodeGbkName @ 346
fn v_hitscanXviEncodeGbkName_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_127=Cell::new(U);
store(&v_name_127,arg(args,0));
{
let v_table_128=Cell::new(U);
let v_bytes_129=Cell::new(U);
if c.truth({let left={let left=B(!c.eq(S(c.typeof_(v_name_127.get())),S("string")));if !c.truth(left){B(c.eq(c.get(c.method(v_name_127.get(),S("trim"),&[])?,S("length"))?,D(0.0)))}else{left}};if !c.truth(left){c.method(v_name_127.get(),S("includes"),&[S("\u{0000}")])?}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("A Hitscan name must be non-empty and free of NUL characters.")])?);
}}
if c.truth(c.method(c.pattern("^[\\x00-\\x7f]*$",""),S("test"),&[v_name_127.get()])?){{

if c.truth(B(c.cmp(c.get(v_name_127.get(),S("length"))?,D(56.0))>0.0)){return Err(c.new_(c.global("RangeError"),&[S("A Hitscan name is at most 56 encoded bytes.")])?);}
return Ok(c.method(c.global("Uint8Array"),S("from"),&[c.method(c.list(&{let mut v_v_132=Vec::new();v_v_132.extend(c.items(v_name_127.get())?);v_v_132}),S("map"),&[c.func(v_callback_130,false,Some(this),&[])])?])?);
}}
store(&v_table_128,c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"gbkEncoder")?,U,&[])?);
store(&v_bytes_129,c.list(&[]));
{'v_loop_133: for elem in c.items(v_name_127.get())?{c.step()?;let v_char_134=Cell::new(U);store(&v_char_134,elem);'v_loop_133_next: {{
let v_encoded_135=Cell::new(U);
store(&v_encoded_135,c.method(v_table_128.get(),S("get"),&[v_char_134.get()])?);
if c.truth(B(!c.truth(v_encoded_135.get()))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("The character "),c.method(c.global("JSON"),S("stringify"),&[v_char_134.get()])?,S(" has no GBK encoding.")])])?);}
let _=c.method(v_bytes_129.get(),S("push"),&{let mut v_v_136=Vec::new();v_v_136.extend(c.items(v_encoded_135.get())?);v_v_136})?;
}}}}
if c.truth(B(c.cmp(c.get(v_bytes_129.get(),S("length"))?,D(56.0))>0.0)){return Err(c.new_(c.global("RangeError"),&[S("A Hitscan name is at most 56 encoded bytes.")])?);}
return Ok(c.method(c.global("Uint8Array"),S("from"),&[v_bytes_129.get()])?);
}
Ok(U)
}
// callback @ 375
fn v_callback_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_139=caps[0];
let v_byte_142=Cell::new(U);
let v_index_143=Cell::new(U);
store(&v_byte_142,arg(args,0));
store(&v_index_143,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_data_139),v_index_143.get())?,v_byte_142.get())))
}
// hitscanXviDecodeGbkName @ 371
fn v_hitscanXviDecodeGbkName_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_138=Cell::new(U);
store(&v_bytes_138,arg(args,0));
{
let v_data_139=c.slot(U);
let v_utf16_140=Cell::new(U);
c.assign(v_data_139,c.method(c.global("Uint8Array"),S("from"),&[v_bytes_138.get()])?);
if c.truth(B(c.eq(c.get(c.val(v_data_139),S("length"))?,D(0.0)))){return Ok(S(""));}
store(&v_utf16_140,{let left=B(c.cmp(c.get(c.val(v_data_139),S("length"))?,D(16.0))>=0.0);if c.truth(left){c.method(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"DEFAULT_PROFILE_PREFIX")?,S("every"),&[c.func(v_callback_141,false,Some(this),&[v_data_139])])?}else{left}});
{let result=match (||->Result<Flow,V>{{
let v_end_144=Cell::new(U);
let v_trimmed_145=Cell::new(U);
if c.truth(v_utf16_140.get()){{

return Ok(Flow::Return(c.method(c.method(c.method(c.new_(c.global("TextDecoder"),&[S("utf-16le"),c.obj(&[(S("fatal"),B(true))])])?,S("decode"),&[c.val(v_data_139)])?,S("replace"),&[c.pattern("\\0+$",""),S("")])?,S("trim"),&[])?));
}}
store(&v_end_144,c.get(c.val(v_data_139),S("length"))?);
{'v_loop_146: while c.truth({let left=B(c.cmp(v_end_144.get(),D(0.0))>0.0);if c.truth(left){B(c.eq(c.get(c.val(v_data_139),D(c.num(v_end_144.get())-c.num(D(1.0))))?,D(0.0)))}else{left}}){c.step()?;'v_loop_146_next: {let _={let old=v_end_144.get();let new=D(c.num(old)-c.num(D(1.0)));store(&v_end_144,new);old};}}}
store(&v_trimmed_145,c.method(c.val(v_data_139),S("subarray"),&[D(0.0),v_end_144.get()])?);
if c.truth(c.method(v_trimmed_145.get(),S("includes"),&[D(0.0)])?){return Ok(Flow::Return(Null));}
return Ok(Flow::Return(c.method(c.method(c.new_(c.global("TextDecoder"),&[S("gbk"),c.obj(&[(S("fatal"),B(true))])])?,S("decode"),&[v_trimmed_145.get()])?,S("trim"),&[])?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 16
fn v_callback_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_codes_148=Cell::new(U);
store(&v_codes_148,c.literal("{\"Enter\":40,\"Escape\":41,\"Backspace\":42,\"Tab\":43,\"Space\":44,\"Minus\":45,\"Equal\":46,\"BracketLeft\":47,\"BracketRight\":48,\"Backslash\":49,\"IntlHash\":50,\"Semicolon\":51,\"Quote\":52,\"Backquote\":53,\"Comma\":54,\"Period\":55,\"Slash\":56,\"CapsLock\":57,\"PrintScreen\":70,\"ScrollLock\":71,\"Pause\":72,\"Insert\":73,\"Home\":74,\"PageUp\":75,\"Delete\":76,\"End\":77,\"PageDown\":78,\"ArrowRight\":79,\"ArrowLeft\":80,\"ArrowDown\":81,\"ArrowUp\":82,\"NumLock\":83,\"NumpadDivide\":84,\"NumpadMultiply\":85,\"NumpadSubtract\":86,\"NumpadAdd\":87,\"NumpadEnter\":88,\"Numpad0\":98,\"NumpadDecimal\":99,\"IntlBackslash\":100,\"ContextMenu\":101,\"NumpadEqual\":103}")?);
{let v_index_150=Cell::new(U);store(&v_index_150,D(0.0));'v_loop_149: while c.truth(B(c.cmp(v_index_150.get(),D(26.0))<0.0)){c.step()?;'v_loop_149_next: {let _={let obj=v_codes_148.get();let key=c.concat(&[S("Key"),c.method(c.global("String"),S("fromCharCode"),&[c.add(D(65.0),v_index_150.get())])?,S("")]);c.set(obj,key,c.add(D(4.0),v_index_150.get()))?};}let _={let old=v_index_150.get();let new=c.add(old,D(1.0));store(&v_index_150,new);old};}}
{let v_digit_152=Cell::new(U);store(&v_digit_152,D(1.0));'v_loop_151: while c.truth(B(c.cmp(v_digit_152.get(),D(9.0))<=0.0)){c.step()?;'v_loop_151_next: {{

let _={let obj=v_codes_148.get();let key=c.concat(&[S("Digit"),v_digit_152.get(),S("")]);c.set(obj,key,c.add(D(29.0),v_digit_152.get()))?};
let _={let obj=v_codes_148.get();let key=c.concat(&[S("Numpad"),v_digit_152.get(),S("")]);c.set(obj,key,c.add(D(88.0),v_digit_152.get()))?};
}}let _={let old=v_digit_152.get();let new=c.add(old,D(1.0));store(&v_digit_152,new);old};}}
let _={let obj=v_codes_148.get();let key=S("Digit0");c.set(obj,key,D(39.0))?};
{let v_index_154=Cell::new(U);store(&v_index_154,D(1.0));'v_loop_153: while c.truth(B(c.cmp(v_index_154.get(),D(24.0))<=0.0)){c.step()?;'v_loop_153_next: {let _={let obj=v_codes_148.get();let key=c.concat(&[S("F"),v_index_154.get(),S("")]);c.set(obj,key,{if c.truth(B(c.cmp(v_index_154.get(),D(12.0))<=0.0)){c.add(D(57.0),v_index_154.get())}else{c.add(D(91.0),v_index_154.get())}})?};}let _={let old=v_index_154.get();let new=c.add(old,D(1.0));store(&v_index_154,new);old};}}
return Ok(c.method(c.global("Object"),S("freeze"),&[v_codes_148.get()])?);
}
Ok(U)
}
// callback @ 179
fn v_callback_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_media_157=Cell::new(U);
store(&v_media_157,arg(args,0));
Ok(c.list(&[{let left=c.get(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_MEDIA_LABELS")?,v_media_157.get())?;if left.nil(){v_media_157.get()}else{left}},c.obj(&[(S("kind"),S("media")),
(S("media"),v_media_157.get())])]))
}
