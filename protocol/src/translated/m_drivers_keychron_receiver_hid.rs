// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/keychron/receiver-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_keychron_receiver_hid","isKeychronConfigurableReceiver",c.func(v_isKeychronConfigurableReceiver_1,false,None,&[]));
c.define("m_drivers_keychron_receiver_hid","BUTTONS",c.list(&[c.obj(&[(S("name"),S("Polling")),
(S("index"),D(0.0)),
(S("action"),S("Polling Loop"))]),c.obj(&[(S("name"),S("Lighting")),
(S("index"),D(1.0)),
(S("action"),S("Lighting mode cycle"))]),c.obj(&[(S("name"),S("Switch type")),
(S("index"),D(2.0)),
(S("action"),S("Toggle optical / magnetic"))]),c.obj(&[(S("name"),S("DPI")),
(S("index"),D(3.0)),
(S("action"),S("DPI Loop"))])]));
c.define("m_drivers_keychron_receiver_hid","EXTRA",c.list(&{let mut v_v_3=Vec::new();v_v_3.push(c.list(&[S("Lighting mode cycle"),c.list(&[D(6.0),D(1.0)])]));v_v_3.push(c.list(&[S("Lighting speed cycle"),c.list(&[D(6.0),D(2.0)])]));v_v_3.push(c.list(&[S("Lighting colour cycle"),c.list(&[D(6.0),D(3.0)])]));v_v_3.push(c.list(&[S("Lighting brightness +"),c.list(&[D(6.0),D(4.0)])]));v_v_3.push(c.list(&[S("Lighting brightness -"),c.list(&[D(6.0),D(5.0)])]));v_v_3.extend(c.items(c.method(c.list(&[D(204.0),D(0.0),D(2.0)]),S("flatMap"),&[c.func(v_callback_4,false,Some(this),&[])])?)?);v_v_3}));
c.define("m_drivers_keychron_receiver_hid","KeychronReceiverControls",{let class=c.class("KeychronReceiverControls",U,c.func(v_KeychronReceiverControls_fields_64,false,None,&[]),c.func(v_KeychronReceiverControls_constructor_7,false,None,&[]),&[(false,false,"readStatus",c.func(v_KeychronReceiverControls_readStatus_10,true,None,&[])),
(false,false,"readReceiverButton",c.func(v_KeychronReceiverControls_readReceiverButton_21,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_KeychronReceiverControls_setButtonMapping_35,true,None,&[])),
(false,false,"readReceiverLighting",c.func(v_KeychronReceiverControls_readReceiverLighting_52,true,None,&[])),
(false,false,"setLighting",c.func(v_KeychronReceiverControls_setLighting_57,true,None,&[]))]);class});
Ok(U)
}
// isKeychronConfigurableReceiver @ 18
fn v_isKeychronConfigurableReceiver_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

return Ok({let left=B(c.eq(c.get(v_device_2.get(),S("vendorId"))?,D(13364.0)));if c.truth(left){B(c.eq(c.get(v_device_2.get(),S("productId"))?,D(53338.0)))}else{left}});
}
Ok(U)
}
// callback @ 12
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_target_5=Cell::new(U);
let v_i_6=Cell::new(U);
store(&v_target_5,arg(args,0));
store(&v_i_6,arg(args,1));
Ok(c.list(&[c.list(&[c.concat(&[S("Toggle optical / magnetic"),{if c.truth(v_i_6.get()){{if c.truth(B(c.eq(v_i_6.get(),D(1.0)))){S(" (left)")}else{S(" (right)")}}}else{S("")}},S("")]),c.list(&[D(15.0),D(3.0),v_target_5.get(),D(0.0)])]),c.list(&[c.concat(&[S("Optical"),{if c.truth(v_i_6.get()){{if c.truth(B(c.eq(v_i_6.get(),D(1.0)))){S(" (left)")}else{S(" (right)")}}}else{S(" (both)")}},S("")]),c.list(&[D(15.0),D(3.0),v_target_5.get(),D(1.0)])]),c.list(&[c.concat(&[S("Magnetic"),{if c.truth(v_i_6.get()){{if c.truth(B(c.eq(v_i_6.get(),D(1.0)))){S(" (left)")}else{S(" (right)")}}}else{S(" (both)")}},S("")]),c.list(&[D(15.0),D(3.0),v_target_5.get(),D(2.0)])])]))
}
// KeychronReceiverControls_constructor @ 25
fn v_KeychronReceiverControls_constructor_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_query_8=Cell::new(U);
let v_sendWithoutReply_9=Cell::new(U);
store(&v_query_8,arg(args,0));
store(&v_sendWithoutReply_9,arg(args,1));
{

let _={let obj=this;let key=S("query");c.set(obj,key,v_query_8.get())?};
let _={let obj=this;let key=S("sendWithoutReply");c.set(obj,key,v_sendWithoutReply_9.get())?};
}
Ok(U)
}
// callback @ 30
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_14=Cell::new(U);
store(&v_b_14,arg(args,0));
Ok(B(c.eq(c.get(v_b_14.get(),D(0.0))?,D(2.0))))
}
// callback @ 39
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_19=Cell::new(U);
let v_v_20=arg(args,0);store(&v_label_19,c.get(v_v_20,D(0.0))?);
Ok(v_label_19.get())
}
// KeychronReceiverControls_readStatus @ 29
fn v_KeychronReceiverControls_readStatus_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_version_11=Cell::new(U);
let v_buttonMappings_12=Cell::new(U);
store(&v_version_11,c.wait(c.method(this,S("query"),&[D(181.0),D(20.0),c.list(&[D(2.0),D(0.0)]),c.func(v_callback_13,false,Some(this),&[])])?)?);
if c.truth(B(c.cmp(c.get(v_version_11.get(),S("length"))?,D(9.0))<0.0)){return Err(c.new_(c.global("Error"),&[S("Incomplete receiver identity.")])?);}
store(&v_buttonMappings_12,c.obj(&[]));
{'v_loop_15: for elem in c.items(c.load("m_drivers_keychron_receiver_hid",super::m_drivers_keychron_receiver_hid::init,"BUTTONS")?)?{c.step()?;let v_button_16=Cell::new(U);store(&v_button_16,elem);'v_loop_15_next: {let _={let obj=v_buttonMappings_12.get();let key=c.get(v_button_16.get(),S("name"))?;c.set(obj,key,c.wait(c.method(this,S("readReceiverButton"),&[c.get(v_button_16.get(),S("index"))?,c.get(v_button_16.get(),S("action"))?])?)?)?};}}}
return Ok(c.obj(&[(S("name"),S("Keychron TurboLink 8K")),
(S("buttonMappings"),v_buttonMappings_12.get()),
(S("buttonOptions"),c.list(&{let mut v_v_17=Vec::new();v_v_17.extend(c.items(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronButtonOptions")?,U,&[S("8k"),B(true)])?)?);v_v_17.extend(c.items(c.method(c.load("m_drivers_keychron_receiver_hid",super::m_drivers_keychron_receiver_hid::init,"EXTRA")?,S("map"),&[c.func(v_callback_18,false,Some(this),&[])])?)?);v_v_17})),
(S("lighting"),c.wait(c.method(this,S("readReceiverLighting"),&[])?)?),
(S("firmware"),c.add(c.add(c.add(c.add(c.add(S("v"),c.get(v_version_11.get(),D(8.0))?),S(".")),D((c.int(c.get(v_version_11.get(),D(7.0))?)>>(c.int(D(4.0))&31))as f64)),S(".")),D((c.int(c.get(v_version_11.get(),D(7.0))?)&c.int(D(15.0)))as f64)))]));
}
Ok(U)
}
// callback @ 45
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_index_22=caps[0];
let v_b_27=Cell::new(U);
store(&v_b_27,arg(args,0));
Ok({let left=B(c.eq(c.get(v_b_27.get(),D(0.0))?,D(49.0)));if c.truth(left){B(c.eq(c.get(v_b_27.get(),D(1.0))?,c.val(v_index_22)))}else{left}})
}
// callback @ 48
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reply_24=caps[0];
let v_byte_32=Cell::new(U);
let v_i_33=Cell::new(U);
store(&v_byte_32,arg(args,0));
store(&v_i_33,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_reply_24),c.add(D(3.0),v_i_33.get()))?,v_byte_32.get())))
}
// callback @ 48
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reply_24=caps[0];
let v_bytes_29=Cell::new(U);
let v_v_30=arg(args,0);store(&v_bytes_29,c.get(v_v_30,D(1.0))?);
Ok(c.method(v_bytes_29.get(),S("every"),&[c.func(v_callback_31,false,Some(this),&[v_reply_24])])?)
}
// KeychronReceiverControls_readReceiverButton @ 44
fn v_KeychronReceiverControls_readReceiverButton_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_22=c.slot(U);
let v_fallback_23=Cell::new(U);
c.assign(v_index_22,arg(args,0));
store(&v_fallback_23,arg(args,1));
{
let v_reply_24=c.slot(U);
let v_special_25=Cell::new(U);
c.assign(v_reply_24,c.wait(c.method(this,S("query"),&[D(179.0),D(63.0),c.list(&[D(49.0),c.val(v_index_22)]),c.func(v_callback_26,false,Some(this),&[v_index_22])])?)?);
if c.truth(B(c.cmp(c.get(c.val(v_reply_24),S("length"))?,D(4.0))<0.0)){return Err(c.new_(c.global("Error"),&[S("Incomplete receiver button record.")])?);}
store(&v_special_25,c.method(c.load("m_drivers_keychron_receiver_hid",super::m_drivers_keychron_receiver_hid::init,"EXTRA")?,S("find"),&[c.func(v_callback_28,false,Some(this),&[v_reply_24])])?);
return Ok({let left={let left={let left='v_opt_34: {c.get({let optional=v_special_25.get();if optional.nil(){break 'v_opt_34 U;}optional},D(0.0))?};if left.nil(){c.call(c.load("m_keychron_receiver_keys",super::m_keychron_receiver_keys::init,"decodeReceiverKeys")?,U,&[c.val(v_reply_24)])?}else{left}};if left.nil(){c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronDecodeButton")?,U,&[c.val(v_reply_24),S("8k")])?}else{left}};if left.nil(){v_fallback_23.get()}else{left}});
}
Ok(U)
}
// callback @ 52
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_36=caps[0];
let v_b_44=Cell::new(U);
store(&v_b_44,arg(args,0));
Ok(B(c.eq(c.get(v_b_44.get(),S("name"))?,c.val(v_button_36))))
}
// callback @ 53
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_37=caps[0];
let v_label_47=Cell::new(U);
let v_v_48=arg(args,0);store(&v_label_47,c.get(v_v_48,D(0.0))?);
Ok(B(c.eq(v_label_47.get(),c.val(v_action_37))))
}
// callback @ 59
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_50=Cell::new(U);
store(&v_b_50,arg(args,0));
Ok({let left=B(c.eq(c.get(v_b_50.get(),D(0.0))?,D(228.0)));if c.truth(left){B(c.eq(c.get(v_b_50.get(),D(2.0))?,D(48.0)))}else{left}})
}
// KeychronReceiverControls_setButtonMapping @ 51
fn v_KeychronReceiverControls_setButtonMapping_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_36=c.slot(U);
let v_action_37=c.slot(U);
c.assign(v_button_36,arg(args,0));
c.assign(v_action_37,arg(args,1));
{
let v_target_38=Cell::new(U);
let v_bytes_39=Cell::new(U);
let v_packet_40=Cell::new(U);
let v_ack_41=Cell::new(U);
let v_expected_42=Cell::new(U);
store(&v_target_38,c.method(c.load("m_drivers_keychron_receiver_hid",super::m_drivers_keychron_receiver_hid::init,"BUTTONS")?,S("find"),&[c.func(v_callback_43,false,Some(this),&[v_button_36])])?);
store(&v_bytes_39,{let left={let left='v_opt_45: {c.get({let optional=c.method(c.load("m_drivers_keychron_receiver_hid",super::m_drivers_keychron_receiver_hid::init,"EXTRA")?,S("find"),&[c.func(v_callback_46,false,Some(this),&[v_action_37])])?;if optional.nil(){break 'v_opt_45 U;}optional},D(1.0))?};if left.nil(){c.call(c.load("m_keychron_receiver_keys",super::m_keychron_receiver_keys::init,"encodeReceiverKeys")?,U,&[c.val(v_action_37)])?}else{left}};if left.nil(){c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronEncodeButton")?,U,&[c.val(v_action_37),S("8k")])?}else{left}});
if c.truth({let left=B(!c.truth(v_target_38.get()));if !c.truth(left){B(!c.truth(v_bytes_39.get()))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Unknown receiver button assignment.")])?);}
store(&v_packet_40,c.new_(c.global("Uint8Array"),&[D(63.0)])?);
let _=c.method(v_packet_40.get(),S("set"),&[c.list(&[D(48.0),c.get(v_target_38.get(),S("index"))?,D(0.0)])])?;
let _=c.method(v_packet_40.get(),S("set"),&[v_bytes_39.get(),D(3.0)])?;
store(&v_ack_41,c.wait(c.method(this,S("query"),&[D(179.0),D(63.0),c.method(c.global("Array"),S("from"),&[v_packet_40.get()])?,c.func(v_callback_49,false,Some(this),&[])])?)?);
if c.truth(B(!c.eq(c.get(v_ack_41.get(),D(1.0))?,D(0.0)))){return Err(c.new_(c.global("Error"),&[S("The receiver rejected the button assignment.")])?);}
store(&v_expected_42,{if c.truth(B(c.eq(c.val(v_action_37),S("Default")))){c.get(v_target_38.get(),S("action"))?}else{{if c.truth(B(c.eq(c.get(v_bytes_39.get(),D(0.0))?,D(2.0)))){c.call(c.load("m_keychron_receiver_keys",super::m_keychron_receiver_keys::init,"decodeReceiverKeys")?,U,&[c.method(c.global("Uint8Array"),S("from"),&[c.list(&{let mut v_v_51=Vec::new();v_v_51.push(D(0.0));v_v_51.push(D(0.0));v_v_51.push(D(0.0));v_v_51.extend(c.items(v_bytes_39.get())?);v_v_51})])?])?}else{c.val(v_action_37)}}}});
if c.truth(B(!c.eq(c.wait(c.method(this,S("readReceiverButton"),&[c.get(v_target_38.get(),S("index"))?,c.get(v_target_38.get(),S("action"))?])?)?,v_expected_42.get()))){return Err(c.new_(c.global("Error"),&[S("The receiver did not keep the button assignment.")])?);}
}
Ok(U)
}
// callback @ 68
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_55=Cell::new(U);
store(&v_b_55,arg(args,0));
Ok({let left=B(c.eq(c.get(v_b_55.get(),D(0.0))?,D(32.0)));if c.truth(left){B(c.eq(c.get(v_b_55.get(),D(1.0))?,D(0.0)))}else{left}})
}
// KeychronReceiverControls_readReceiverLighting @ 67
fn v_KeychronReceiverControls_readReceiverLighting_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_r_53=Cell::new(U);
store(&v_r_53,c.wait(c.method(this,S("query"),&[D(181.0),D(20.0),c.list(&[D(32.0),D(0.0)]),c.func(v_callback_54,false,Some(this),&[])])?)?);
if c.truth(B(c.cmp(c.get(v_r_53.get(),S("length"))?,D(10.0))<0.0)){return Err(c.new_(c.global("Error"),&[S("Incomplete receiver lighting report.")])?);}
return Ok({let v_obj_56=c.obj(&[]);c.copy(v_obj_56,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronLighting")?,U,&[c.obj(&[(S("mode"),c.get(v_r_53.get(),D(4.0))?),
(S("brightness"),c.get(v_r_53.get(),D(5.0))?),
(S("speed"),c.get(v_r_53.get(),D(6.0))?),
(S("rgb"),c.list(&[c.get(v_r_53.get(),D(7.0))?,c.get(v_r_53.get(),D(8.0))?,c.get(v_r_53.get(),D(9.0))?]))]),c.list(&[D(1.0),D(2.0),D(3.0)])])?)?;
c.set(v_obj_56,S("zone"),S("Receiver"))?;v_obj_56});
}
Ok(U)
}
// KeychronReceiverControls_setLighting @ 73
fn v_KeychronReceiverControls_setLighting_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_58=Cell::new(U);
store(&v_lighting_58,arg(args,0));
{
let v_next_59=Cell::new(U);
let v_packet_60=Cell::new(U);
let v_confirmed_61=Cell::new(U);
let v_expected_62=Cell::new(U);
store(&v_next_59,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronEncodeLighting")?,U,&[v_lighting_58.get(),c.list(&[D(1.0),D(2.0),D(3.0)])])?);
store(&v_packet_60,c.new_(c.global("Uint8Array"),&[D(20.0)])?);
let _=c.method(v_packet_60.get(),S("set"),&[c.list(&{let mut v_v_63=Vec::new();v_v_63.push(D(36.0));v_v_63.push(D(0.0));v_v_63.push(c.get(v_next_59.get(),S("mode"))?);v_v_63.push(c.get(v_next_59.get(),S("brightness"))?);v_v_63.push(c.get(v_next_59.get(),S("speed"))?);v_v_63.extend(c.items(c.get(v_next_59.get(),S("rgb"))?)?);v_v_63})])?;
let _=c.wait(c.method(this,S("sendWithoutReply"),&[D(181.0),v_packet_60.get()])?)?;
store(&v_confirmed_61,c.wait(c.method(this,S("readReceiverLighting"),&[])?)?);
store(&v_expected_62,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronLighting")?,U,&[v_next_59.get(),c.list(&[D(1.0),D(2.0),D(3.0)])])?);
if c.truth({let left={let left={let left=B(!c.eq(c.get(v_confirmed_61.get(),S("mode"))?,c.get(v_expected_62.get(),S("mode"))?));if !c.truth(left){B(!c.eq(c.get(v_confirmed_61.get(),S("brightness"))?,c.get(v_expected_62.get(),S("brightness"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_confirmed_61.get(),S("speed"))?,c.get(v_expected_62.get(),S("speed"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_confirmed_61.get(),S("color"))?,c.get(v_expected_62.get(),S("color"))?))}else{left}}){return Err(c.new_(c.global("Error"),&[S("The receiver did not keep the lighting settings.")])?);}
return Ok(v_confirmed_61.get());
}
Ok(U)
}
// KeychronReceiverControls_fields @ 0
fn v_KeychronReceiverControls_fields_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("query");c.set(obj,key,U)?};
let _={let obj=this;let key=S("sendWithoutReply");c.set(obj,key,U)?};
}
Ok(U)
}
