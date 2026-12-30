// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// logitech/persistent-remapping.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_logitech_persistent_remapping","logitechHidKeyName",c.func(v_logitechHidKeyName_1,false,None,&[]));
c.define("m_logitech_persistent_remapping","logitechConsumerUsageName",c.func(v_logitechConsumerUsageName_3,false,None,&[]));
c.define("m_logitech_persistent_remapping","formatLogitechKeyChord",c.func(v_formatLogitechKeyChord_5,false,None,&[]));
c.define("m_logitech_persistent_remapping","decodePersistentRemapCapabilities",c.func(v_decodePersistentRemapCapabilities_9,false,None,&[]));
c.define("m_logitech_persistent_remapping","decodePersistentRemapCount",c.func(v_decodePersistentRemapCount_11,false,None,&[]));
c.define("m_logitech_persistent_remapping","buildPersistentRemapControlIdRead",c.func(v_buildPersistentRemapControlIdRead_13,false,None,&[]));
c.define("m_logitech_persistent_remapping","decodePersistentRemapControlId",c.func(v_decodePersistentRemapControlId_17,false,None,&[]));
c.define("m_logitech_persistent_remapping","buildPersistentRemapActionRead",c.func(v_buildPersistentRemapActionRead_19,false,None,&[]));
c.define("m_logitech_persistent_remapping","formatPersistentRemapAction",c.func(v_formatPersistentRemapAction_23,false,None,&[]));
c.define("m_logitech_persistent_remapping","decodePersistentRemapAction",c.func(v_decodePersistentRemapAction_26,false,None,&[]));
c.define("m_logitech_persistent_remapping","encodePersistentRemapActionBytes",c.func(v_encodePersistentRemapActionBytes_40,false,None,&[]));
c.define("m_logitech_persistent_remapping","buildPersistentRemapWrite",c.func(v_buildPersistentRemapWrite_46,false,None,&[]));
c.define("m_logitech_persistent_remapping","buildPersistentRemapReset",c.func(v_buildPersistentRemapReset_56,false,None,&[]));
c.define("m_logitech_persistent_remapping","LOGITECH_PERSISTENT_REMAP",c.literal("{\"capabilities\":0,\"count\":16,\"controlId\":32,\"getAction\":48,\"setAction\":64,\"resetAction\":80}")?);
c.define("m_logitech_persistent_remapping","LOGITECH_PERSISTENT_CURRENT_HOST",D(255.0));
c.define("m_logitech_persistent_remapping","LOGITECH_PERSISTENT_ACTION_ID",c.obj(&[(S("empty"),D(0.0)),
(S("key"),D(1.0)),
(S("mouse"),D(2.0)),
(S("xDisp"),D(3.0)),
(S("yDisp"),D(4.0)),
(S("vScroll"),D(5.0)),
(S("hScroll"),D(6.0)),
(S("consumer"),D(7.0)),
(S("internal"),D(8.0)),
(S("power"),D(9.0))]));
c.define("m_logitech_persistent_remapping","LOGITECH_PERSISTENT_KEY_MODIFIER",c.obj(&[(S("leftCtrl"),D(1.0)),
(S("leftShift"),D(2.0)),
(S("leftAlt"),D(4.0)),
(S("leftMeta"),D(8.0)),
(S("rightCtrl"),D(16.0)),
(S("rightShift"),D(32.0)),
(S("rightAlt"),D(64.0)),
(S("rightMeta"),D(128.0))]));
c.define("m_logitech_persistent_remapping","LOGITECH_PERSISTENT_MOUSE_BUTTON",c.literal("{\"left\":1,\"right\":2,\"middle\":4,\"back\":8,\"forward\":16,\"button6\":32,\"scrollLeft\":64,\"scrollRight\":128,\"button9\":256,\"button10\":512,\"button11\":1024,\"button12\":2048,\"button13\":4096,\"dpi\":8192,\"button15\":16384,\"button16\":32768}")?);
c.define("m_logitech_persistent_remapping","LOGITECH_PERSISTENT_MOUSE_BUTTON_NAMES",c.literal("{\"1\":\"Left Click\",\"2\":\"Right Click\",\"4\":\"Middle Click\",\"8\":\"Back\",\"16\":\"Forward\",\"32\":\"Button 6\",\"64\":\"Scroll Left\",\"128\":\"Scroll Right\",\"256\":\"Button 9\",\"512\":\"Button 10\",\"1024\":\"Button 11\",\"2048\":\"Button 12\",\"4096\":\"Button 13\",\"8192\":\"DPI Button\",\"16384\":\"Button 15\",\"32768\":\"Button 16\"}")?);
c.define("m_logitech_persistent_remapping","LOGITECH_PERSISTENT_HSCROLL",c.obj(&[(S("left"),D(16384.0)),
(S("right"),D(32768.0))]));
c.define("m_logitech_persistent_remapping","LOGITECH_CONSUMER_USAGE_NAMES",c.literal("{\"48\":\"Power\",\"50\":\"Sleep\",\"111\":\"Brightness Up\",\"112\":\"Brightness Down\",\"176\":\"Play\",\"177\":\"Pause\",\"179\":\"Fast Forward\",\"180\":\"Rewind\",\"181\":\"Next Track\",\"182\":\"Previous Track\",\"183\":\"Stop\",\"184\":\"Eject\",\"205\":\"Play / Pause\",\"226\":\"Mute\",\"233\":\"Volume Up\",\"234\":\"Volume Down\",\"394\":\"Email\",\"402\":\"Calculator\",\"404\":\"File Browser\",\"406\":\"Web Browser\",\"414\":\"Lock Screen\",\"538\":\"Undo\",\"539\":\"Copy\",\"540\":\"Cut\",\"541\":\"Paste\",\"543\":\"Find\",\"545\":\"Search\",\"547\":\"Browser Home\",\"548\":\"Browser Back\",\"549\":\"Browser Forward\",\"550\":\"Browser Stop\",\"551\":\"Browser Refresh\",\"554\":\"Bookmarks\",\"557\":\"Zoom In\",\"558\":\"Zoom Out\",\"566\":\"Pan Left\",\"567\":\"Pan Right\"}")?);
c.define("m_logitech_persistent_remapping","HID_KEY_NAMES",c.call(c.func(v_callback_60,false,Some(this),&[]),U,&[])?);
Ok(U)
}
// logitechHidKeyName @ 197
fn v_logitechHidKeyName_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_usage_2=Cell::new(U);
store(&v_usage_2,arg(args,0));
{

if c.truth({let left=B(c.cmp(v_usage_2.get(),D(89.0))>=0.0);if c.truth(left){B(c.cmp(v_usage_2.get(),D(97.0))<=0.0)}else{left}}){return Ok(c.concat(&[S("Numpad "),c.add(D(c.num(v_usage_2.get())-c.num(D(89.0))),D(1.0)),S("")]));}
return Ok({let left=c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"HID_KEY_NAMES")?,v_usage_2.get())?;if left.nil(){c.concat(&[S("Key 0x"),c.method(c.method(c.method(v_usage_2.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("toUpperCase"),&[])?,S("")])}else{left}});
}
Ok(U)
}
// logitechConsumerUsageName @ 202
fn v_logitechConsumerUsageName_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_usage_4=Cell::new(U);
store(&v_usage_4,arg(args,0));
{

return Ok({let left=c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_CONSUMER_USAGE_NAMES")?,v_usage_4.get())?;if left.nil(){c.concat(&[S("Consumer 0x"),c.method(c.method(c.method(v_usage_4.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(4.0),S("0")])?,S("toUpperCase"),&[])?,S("")])}else{left}});
}
Ok(U)
}
// formatLogitechKeyChord @ 206
fn v_formatLogitechKeyChord_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_modifiers_6=Cell::new(U);
let v_usage_7=Cell::new(U);
store(&v_modifiers_6,arg(args,0));
store(&v_usage_7,arg(args,1));
{
let v_parts_8=Cell::new(U);
store(&v_parts_8,c.list(&[]));
if c.truth(D((c.int(v_modifiers_6.get())&c.int(c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_KEY_MODIFIER")?,S("leftCtrl"))?))as f64)){let _=c.method(v_parts_8.get(),S("push"),&[S("Ctrl")])?;}
if c.truth(D((c.int(v_modifiers_6.get())&c.int(c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_KEY_MODIFIER")?,S("leftShift"))?))as f64)){let _=c.method(v_parts_8.get(),S("push"),&[S("Shift")])?;}
if c.truth(D((c.int(v_modifiers_6.get())&c.int(c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_KEY_MODIFIER")?,S("leftAlt"))?))as f64)){let _=c.method(v_parts_8.get(),S("push"),&[S("Alt")])?;}
if c.truth(D((c.int(v_modifiers_6.get())&c.int(c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_KEY_MODIFIER")?,S("leftMeta"))?))as f64)){let _=c.method(v_parts_8.get(),S("push"),&[S("Meta")])?;}
if c.truth(D((c.int(v_modifiers_6.get())&c.int(c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_KEY_MODIFIER")?,S("rightCtrl"))?))as f64)){let _=c.method(v_parts_8.get(),S("push"),&[S("RCtrl")])?;}
if c.truth(D((c.int(v_modifiers_6.get())&c.int(c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_KEY_MODIFIER")?,S("rightShift"))?))as f64)){let _=c.method(v_parts_8.get(),S("push"),&[S("RShift")])?;}
if c.truth(D((c.int(v_modifiers_6.get())&c.int(c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_KEY_MODIFIER")?,S("rightAlt"))?))as f64)){let _=c.method(v_parts_8.get(),S("push"),&[S("RAlt")])?;}
if c.truth(D((c.int(v_modifiers_6.get())&c.int(c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_KEY_MODIFIER")?,S("rightMeta"))?))as f64)){let _=c.method(v_parts_8.get(),S("push"),&[S("RMeta")])?;}
let _=c.method(v_parts_8.get(),S("push"),&[c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"logitechHidKeyName")?,U,&[v_usage_7.get()])?])?;
return Ok(c.method(v_parts_8.get(),S("join"),&[S("+")])?);
}
Ok(U)
}
// decodePersistentRemapCapabilities @ 228
fn v_decodePersistentRemapCapabilities_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_10=Cell::new(U);
store(&v_payload_10,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_10.get(),S("length"))?,D(2.0))<0.0)){return Ok(Null);}
return Ok(D((c.int(D((c.int({let left=c.get(v_payload_10.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_payload_10.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
}
Ok(U)
}
// decodePersistentRemapCount @ 234
fn v_decodePersistentRemapCount_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_12=Cell::new(U);
store(&v_payload_12,arg(args,0));
{

return Ok({let left=c.get(v_payload_12.get(),D(0.0))?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// buildPersistentRemapControlIdRead @ 238
fn v_buildPersistentRemapControlIdRead_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_14=Cell::new(U);
let v_host_15=Cell::new(U);
store(&v_index_14,arg(args,0));
let v_v_16=arg(args,1);store(&v_host_15,if v_v_16.undef(){c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_CURRENT_HOST")?}else{v_v_16});
{

return Ok(c.list(&[D((c.int(v_index_14.get())&c.int(D(255.0)))as f64),D((c.int(v_host_15.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// decodePersistentRemapControlId @ 242
fn v_decodePersistentRemapControlId_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_18=Cell::new(U);
store(&v_payload_18,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_18.get(),S("length"))?,D(2.0))<0.0)){return Ok(Null);}
return Ok(D((c.int(D((c.int({let left=c.get(v_payload_18.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_payload_18.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
}
Ok(U)
}
// buildPersistentRemapActionRead @ 248
fn v_buildPersistentRemapActionRead_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_controlId_20=Cell::new(U);
let v_host_21=Cell::new(U);
store(&v_controlId_20,arg(args,0));
let v_v_22=arg(args,1);store(&v_host_21,if v_v_22.undef(){c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_CURRENT_HOST")?}else{v_v_22});
{

return Ok(c.list(&[D((c.int(D((c.int(v_controlId_20.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_controlId_20.get())&c.int(D(255.0)))as f64),D((c.int(v_host_21.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// formatPersistentRemapAction @ 252
fn v_formatPersistentRemapAction_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_24=Cell::new(U);
store(&v_action_24,arg(args,0));
{

'v_switch_25:{let disc=c.get(v_action_24.get(),S("kind"))?;let start=if c.eq(disc,S("empty")){0}else if c.eq(disc,S("key")){1}else if c.eq(disc,S("mouse")){2}else if c.eq(disc,S("hScroll")){3}else if c.eq(disc,S("vScroll")){4}else if c.eq(disc,S("xDisp")){5}else if c.eq(disc,S("yDisp")){6}else if c.eq(disc,S("consumer")){7}else if c.eq(disc,S("internal")){8}else if c.eq(disc,S("power")){9}else if c.eq(disc,S("raw")){10}else {11};if start<=0 {return Ok(S("None"));}
if start<=1 {return Ok(c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"formatLogitechKeyChord")?,U,&[c.get(v_action_24.get(),S("modifiers"))?,c.get(v_action_24.get(),S("usage"))?])?);}
if start<=2 {return Ok({let left=c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_MOUSE_BUTTON_NAMES")?,c.get(v_action_24.get(),S("buttonMask"))?)?;if left.nil(){c.concat(&[S("Mouse Button 0x"),c.method(c.method(c.method(c.get(v_action_24.get(),S("buttonMask"))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(4.0),S("0")])?,S("toUpperCase"),&[])?,S("")])}else{left}});}
if start<=3 {if c.truth(B(c.eq(c.get(v_action_24.get(),S("direction"))?,S("left")))){return Ok(S("Scroll Left"));}
if c.truth(B(c.eq(c.get(v_action_24.get(),S("direction"))?,S("right")))){return Ok(S("Scroll Right"));}
return Ok(c.concat(&[S("Horizontal Scroll 0x"),c.method(c.method(c.method(c.get(v_action_24.get(),S("direction"))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(4.0),S("0")])?,S("toUpperCase"),&[])?,S("")]));}
if start<=4 {return Ok(c.concat(&[S("Vertical Scroll "),c.get(v_action_24.get(),S("amount"))?,S("")]));}
if start<=5 {return Ok(c.concat(&[S("X Displacement "),c.get(v_action_24.get(),S("amount"))?,S("")]));}
if start<=6 {return Ok(c.concat(&[S("Y Displacement "),c.get(v_action_24.get(),S("amount"))?,S("")]));}
if start<=7 {return Ok(c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"logitechConsumerUsageName")?,U,&[c.get(v_action_24.get(),S("usage"))?])?);}
if start<=8 {return Ok(c.concat(&[S("Internal Action 0x"),c.method(c.method(c.method(c.get(v_action_24.get(),S("code"))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(4.0),S("0")])?,S("toUpperCase"),&[])?,S("")]));}
if start<=9 {return Ok(c.concat(&[S("Power 0x"),c.method(c.method(c.method(c.get(v_action_24.get(),S("code"))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(4.0),S("0")])?,S("toUpperCase"),&[])?,S("")]));}
if start<=10 {return Ok(c.concat(&[S("Action 0x"),c.method(c.method(c.method(c.get(v_action_24.get(),S("actionId"))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("toUpperCase"),&[])?,S("")]));}}
}
Ok(U)
}
// callback @ 290
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_27=caps[0];
let v_i_38=Cell::new(U);
store(&v_i_38,arg(args,0));
Ok({let left=c.get(c.val(v_payload_27),v_i_38.get())?;if left.nil(){D(0.0)}else{left}})
}
// decodePersistentRemapAction @ 287
fn v_decodePersistentRemapAction_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_27=c.slot(U);
let v_fallbackControlId_28=Cell::new(U);
c.assign(v_payload_27,arg(args,0));
store(&v_fallbackControlId_28,arg(args,1));
{
let v_at_29=Cell::new(U);
let v_rawCid_30=Cell::new(U);
let v_controlId_31=Cell::new(U);
let v_actionId_32=Cell::new(U);
let v_value_33=Cell::new(U);
let v_modifiers_34=Cell::new(U);
let v_status_35=Cell::new(U);
let v_action_36=Cell::new(U);
if c.truth(B(c.cmp(c.get(c.val(v_payload_27),S("length"))?,D(8.0))<0.0)){return Ok(Null);}
store(&v_at_29,c.func(v_callback_37,false,Some(this),&[v_payload_27]));
store(&v_rawCid_30,D((c.int(D((c.int(c.call(v_at_29.get(),U,&[D(0.0)])?)<<(c.int(D(8.0))&31))as f64))|c.int(c.call(v_at_29.get(),U,&[D(1.0)])?))as f64));
store(&v_controlId_31,{if c.truth(B(!c.eq(v_rawCid_30.get(),D(0.0)))){v_rawCid_30.get()}else{{let left=v_fallbackControlId_28.get();if left.nil(){D(0.0)}else{left}}}});
store(&v_actionId_32,c.call(v_at_29.get(),U,&[D(3.0)])?);
store(&v_value_33,D((c.int(D((c.int(c.call(v_at_29.get(),U,&[D(4.0)])?)<<(c.int(D(8.0))&31))as f64))|c.int(c.call(v_at_29.get(),U,&[D(5.0)])?))as f64));
store(&v_modifiers_34,c.call(v_at_29.get(),U,&[D(6.0)])?);
store(&v_status_35,c.call(v_at_29.get(),U,&[D(7.0)])?);
store(&v_action_36,U);
'v_switch_39:{let disc=v_actionId_32.get();let start=if c.eq(disc,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("empty"))?){0}else if c.eq(disc,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("key"))?){1}else if c.eq(disc,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("mouse"))?){2}else if c.eq(disc,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("xDisp"))?){3}else if c.eq(disc,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("yDisp"))?){4}else if c.eq(disc,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("vScroll"))?){5}else if c.eq(disc,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("hScroll"))?){6}else if c.eq(disc,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("consumer"))?){7}else if c.eq(disc,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("internal"))?){8}else if c.eq(disc,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("power"))?){9}else {10};if start<=0 {let _={store(&v_action_36,c.obj(&[(S("kind"),S("empty"))]))};
break 'v_switch_39;}
if start<=1 {let _={store(&v_action_36,c.obj(&[(S("kind"),S("key")),
(S("usage"),v_value_33.get()),
(S("modifiers"),v_modifiers_34.get())]))};
break 'v_switch_39;}
if start<=2 {let _={store(&v_action_36,c.obj(&[(S("kind"),S("mouse")),
(S("buttonMask"),v_value_33.get())]))};
break 'v_switch_39;}
if start<=3 {let _={store(&v_action_36,c.obj(&[(S("kind"),S("xDisp")),
(S("amount"),v_value_33.get())]))};
break 'v_switch_39;}
if start<=4 {let _={store(&v_action_36,c.obj(&[(S("kind"),S("yDisp")),
(S("amount"),v_value_33.get())]))};
break 'v_switch_39;}
if start<=5 {let _={store(&v_action_36,c.obj(&[(S("kind"),S("vScroll")),
(S("amount"),v_value_33.get())]))};
break 'v_switch_39;}
if start<=6 {let _={store(&v_action_36,c.obj(&[(S("kind"),S("hScroll")),
(S("direction"),{if c.truth(B(c.eq(v_value_33.get(),c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_HSCROLL")?,S("left"))?))){S("left")}else{{if c.truth(B(c.eq(v_value_33.get(),c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_HSCROLL")?,S("right"))?))){S("right")}else{v_value_33.get()}}}})]))};
break 'v_switch_39;}
if start<=7 {let _={store(&v_action_36,c.obj(&[(S("kind"),S("consumer")),
(S("usage"),v_value_33.get())]))};
break 'v_switch_39;}
if start<=8 {let _={store(&v_action_36,c.obj(&[(S("kind"),S("internal")),
(S("code"),v_value_33.get())]))};
break 'v_switch_39;}
if start<=9 {let _={store(&v_action_36,c.obj(&[(S("kind"),S("power")),
(S("code"),v_value_33.get())]))};
break 'v_switch_39;}
if start<=10 {let _={store(&v_action_36,c.obj(&[(S("kind"),S("raw")),
(S("actionId"),v_actionId_32.get()),
(S("value"),v_value_33.get()),
(S("modifiers"),v_modifiers_34.get())]))};
break 'v_switch_39;}}
return Ok(c.obj(&[(S("controlId"),v_controlId_31.get()),
(S("name"),c.call(c.load("m_logitech_controls",super::m_logitech_controls::init,"logitechControlName")?,U,&[v_controlId_31.get()])?),
(S("actionId"),v_actionId_32.get()),
(S("value"),{if c.truth(B(c.eq(c.get(v_action_36.get(),S("kind"))?,S("empty")))){D(0.0)}else{v_value_33.get()}}),
(S("modifiers"),{if c.truth(B(c.eq(c.get(v_action_36.get(),S("kind"))?,S("empty")))){D(0.0)}else{v_modifiers_34.get()}}),
(S("status"),v_status_35.get()),
(S("remapped"),B(!c.eq(v_status_35.get(),D(0.0)))),
(S("action"),v_action_36.get()),
(S("label"),c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"formatPersistentRemapAction")?,U,&[v_action_36.get()])?)]));
}
Ok(U)
}
// encodePersistentRemapActionBytes @ 353
fn v_encodePersistentRemapActionBytes_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_41=Cell::new(U);
store(&v_action_41,arg(args,0));
{
let v_actionId_42=Cell::new(U);
let v_value_43=Cell::new(U);
let v_modifiers_44=Cell::new(U);
store(&v_actionId_42,U);
store(&v_value_43,D(0.0));
store(&v_modifiers_44,D(0.0));
'v_switch_45:{let disc=c.get(v_action_41.get(),S("kind"))?;let start=if c.eq(disc,S("empty")){0}else if c.eq(disc,S("key")){1}else if c.eq(disc,S("mouse")){2}else if c.eq(disc,S("hScroll")){3}else if c.eq(disc,S("vScroll")){4}else if c.eq(disc,S("xDisp")){5}else if c.eq(disc,S("yDisp")){6}else if c.eq(disc,S("consumer")){7}else if c.eq(disc,S("internal")){8}else if c.eq(disc,S("power")){9}else if c.eq(disc,S("raw")){10}else {11};if start<=0 {let _={store(&v_actionId_42,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("empty"))?)};
break 'v_switch_45;}
if start<=1 {if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_41.get(),S("usage"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_41.get(),S("usage"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_41.get(),S("usage"))?,D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid HID key usage "),c.get(v_action_41.get(),S("usage"))?,S(".")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_41.get(),S("modifiers"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_41.get(),S("modifiers"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_41.get(),S("modifiers"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid modifier mask "),c.get(v_action_41.get(),S("modifiers"))?,S(".")])])?);
}}
let _={store(&v_actionId_42,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("key"))?)};
let _={store(&v_value_43,c.get(v_action_41.get(),S("usage"))?)};
let _={store(&v_modifiers_44,c.get(v_action_41.get(),S("modifiers"))?)};
break 'v_switch_45;}
if start<=2 {if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_41.get(),S("buttonMask"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_41.get(),S("buttonMask"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_41.get(),S("buttonMask"))?,D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid mouse button mask "),c.get(v_action_41.get(),S("buttonMask"))?,S(".")])])?);
}}
let _={store(&v_actionId_42,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("mouse"))?)};
let _={store(&v_value_43,c.get(v_action_41.get(),S("buttonMask"))?)};
break 'v_switch_45;}
if start<=3 {let _={store(&v_actionId_42,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("hScroll"))?)};
let _={store(&v_value_43,{if c.truth(B(c.eq(c.get(v_action_41.get(),S("direction"))?,S("left")))){c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_HSCROLL")?,S("left"))?}else{{if c.truth(B(c.eq(c.get(v_action_41.get(),S("direction"))?,S("right")))){c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_HSCROLL")?,S("right"))?}else{c.get(v_action_41.get(),S("direction"))?}}}})};
break 'v_switch_45;}
if start<=4 {let _={store(&v_actionId_42,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("vScroll"))?)};
let _={store(&v_value_43,D((c.int(c.get(v_action_41.get(),S("amount"))?)&c.int(D(65535.0)))as f64))};
break 'v_switch_45;}
if start<=5 {let _={store(&v_actionId_42,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("xDisp"))?)};
let _={store(&v_value_43,D((c.int(c.get(v_action_41.get(),S("amount"))?)&c.int(D(65535.0)))as f64))};
break 'v_switch_45;}
if start<=6 {let _={store(&v_actionId_42,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("yDisp"))?)};
let _={store(&v_value_43,D((c.int(c.get(v_action_41.get(),S("amount"))?)&c.int(D(65535.0)))as f64))};
break 'v_switch_45;}
if start<=7 {if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_41.get(),S("usage"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_41.get(),S("usage"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_41.get(),S("usage"))?,D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid HID consumer usage "),c.get(v_action_41.get(),S("usage"))?,S(".")])])?);
}}
let _={store(&v_actionId_42,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("consumer"))?)};
let _={store(&v_value_43,c.get(v_action_41.get(),S("usage"))?)};
break 'v_switch_45;}
if start<=8 {let _={store(&v_actionId_42,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("internal"))?)};
let _={store(&v_value_43,D((c.int(c.get(v_action_41.get(),S("code"))?)&c.int(D(65535.0)))as f64))};
break 'v_switch_45;}
if start<=9 {let _={store(&v_actionId_42,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_ACTION_ID")?,S("power"))?)};
let _={store(&v_value_43,D((c.int(c.get(v_action_41.get(),S("code"))?)&c.int(D(65535.0)))as f64))};
break 'v_switch_45;}
if start<=10 {let _={store(&v_actionId_42,D((c.int(c.get(v_action_41.get(),S("actionId"))?)&c.int(D(255.0)))as f64))};
let _={store(&v_value_43,D((c.int(c.get(v_action_41.get(),S("value"))?)&c.int(D(65535.0)))as f64))};
let _={store(&v_modifiers_44,D((c.int(c.get(v_action_41.get(),S("modifiers"))?)&c.int(D(255.0)))as f64))};
break 'v_switch_45;}}
return Ok(c.list(&[v_actionId_42.get(),D((c.int(D((c.int(v_value_43.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_value_43.get())&c.int(D(255.0)))as f64),D((c.int(v_modifiers_44.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// buildPersistentRemapWrite @ 426
fn v_buildPersistentRemapWrite_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_controlId_47=Cell::new(U);
let v_action_48=Cell::new(U);
let v_host_49=Cell::new(U);
store(&v_controlId_47,arg(args,0));
store(&v_action_48,arg(args,1));
let v_v_50=arg(args,2);store(&v_host_49,if v_v_50.undef(){c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_CURRENT_HOST")?}else{v_v_50});
{
let v_actionId_51=Cell::new(U);
let v_valueHi_52=Cell::new(U);
let v_valueLo_53=Cell::new(U);
let v_modifiers_54=Cell::new(U);
let v_v_55=c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"encodePersistentRemapActionBytes")?,U,&[v_action_48.get()])?;store(&v_actionId_51,c.get(v_v_55,D(0.0))?);store(&v_valueHi_52,c.get(v_v_55,D(1.0))?);store(&v_valueLo_53,c.get(v_v_55,D(2.0))?);store(&v_modifiers_54,c.get(v_v_55,D(3.0))?);
return Ok(c.list(&[D((c.int(D((c.int(v_controlId_47.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_controlId_47.get())&c.int(D(255.0)))as f64),D((c.int(v_host_49.get())&c.int(D(255.0)))as f64),v_actionId_51.get(),v_valueHi_52.get(),v_valueLo_53.get(),v_modifiers_54.get()]));
}
Ok(U)
}
// buildPersistentRemapReset @ 434
fn v_buildPersistentRemapReset_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_controlId_57=Cell::new(U);
let v_host_58=Cell::new(U);
store(&v_controlId_57,arg(args,0));
let v_v_59=arg(args,1);store(&v_host_58,if v_v_59.undef(){c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_CURRENT_HOST")?}else{v_v_59});
{

return Ok(c.list(&[D((c.int(D((c.int(v_controlId_57.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_controlId_57.get())&c.int(D(255.0)))as f64),D((c.int(v_host_58.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// callback @ 144
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_names_61=Cell::new(U);
store(&v_names_61,c.obj(&[]));
{let v_i_63=Cell::new(U);store(&v_i_63,D(0.0));'v_loop_62: while c.truth(B(c.cmp(v_i_63.get(),D(26.0))<0.0)){c.step()?;'v_loop_62_next: {let _={let obj=v_names_61.get();let key=c.add(D(4.0),v_i_63.get());c.set(obj,key,c.method(c.global("String"),S("fromCharCode"),&[c.add(D(65.0),v_i_63.get())])?)?};}let _={let old=v_i_63.get();let new=c.add(old,D(1.0));store(&v_i_63,new);new};}}
{let v_i_65=Cell::new(U);store(&v_i_65,D(0.0));'v_loop_64: while c.truth(B(c.cmp(v_i_65.get(),D(10.0))<0.0)){c.step()?;'v_loop_64_next: {let _={let obj=v_names_61.get();let key=c.add(D(30.0),v_i_65.get());c.set(obj,key,c.call(c.global("String"),U,&[D(c.num(c.add(v_i_65.get(),D(1.0)))%c.num(D(10.0)))])?)?};}let _={let old=v_i_65.get();let new=c.add(old,D(1.0));store(&v_i_65,new);new};}}
{let v_i_67=Cell::new(U);store(&v_i_67,D(0.0));'v_loop_66: while c.truth(B(c.cmp(v_i_67.get(),D(12.0))<0.0)){c.step()?;'v_loop_66_next: {let _={let obj=v_names_61.get();let key=c.add(D(58.0),v_i_67.get());c.set(obj,key,c.concat(&[S("F"),c.add(v_i_67.get(),D(1.0)),S("")]))?};}let _={let old=v_i_67.get();let new=c.add(old,D(1.0));store(&v_i_67,new);new};}}
{let v_i_69=Cell::new(U);store(&v_i_69,D(0.0));'v_loop_68: while c.truth(B(c.cmp(v_i_69.get(),D(12.0))<0.0)){c.step()?;'v_loop_68_next: {let _={let obj=v_names_61.get();let key=c.add(D(104.0),v_i_69.get());c.set(obj,key,c.concat(&[S("F"),c.add(v_i_69.get(),D(13.0)),S("")]))?};}let _={let old=v_i_69.get();let new=c.add(old,D(1.0));store(&v_i_69,new);new};}}
return Ok(c.method(c.global("Object"),S("assign"),&[v_names_61.get(),c.literal("{\"0\":\"None\",\"40\":\"Enter\",\"41\":\"Esc\",\"42\":\"Backspace\",\"43\":\"Tab\",\"44\":\"Space\",\"45\":\"Minus\",\"46\":\"Equal\",\"47\":\"[\",\"48\":\"]\",\"49\":\"\\\\\",\"51\":\";\",\"52\":\"'\",\"53\":\"`\",\"54\":\",\",\"55\":\".\",\"56\":\"/\",\"57\":\"Caps Lock\",\"70\":\"Print Screen\",\"71\":\"Scroll Lock\",\"72\":\"Pause\",\"73\":\"Insert\",\"74\":\"Home\",\"75\":\"Page Up\",\"76\":\"Delete\",\"77\":\"End\",\"78\":\"Page Down\",\"79\":\"Right\",\"80\":\"Left\",\"81\":\"Down\",\"82\":\"Up\",\"83\":\"Num Lock\",\"84\":\"Numpad /\",\"85\":\"Numpad *\",\"86\":\"Numpad -\",\"87\":\"Numpad +\",\"88\":\"Numpad Enter\",\"98\":\"Numpad 0\",\"99\":\"Numpad .\",\"101\":\"Menu\"}")?])?);
}
Ok(U)
}
