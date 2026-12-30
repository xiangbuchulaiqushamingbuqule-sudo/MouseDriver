// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// logitech/controls.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_logitech_controls","decodeControlInfo",c.func(v_decodeControlInfo_1,false,None,&[]));
c.define("m_logitech_controls","decodeControlReporting",c.func(v_decodeControlReporting_6,false,None,&[]));
c.define("m_logitech_controls","remappableControlTargets",c.func(v_remappableControlTargets_15,false,None,&[]));
c.define("m_logitech_controls","buildControlRemapWrite",c.func(v_buildControlRemapWrite_23,false,None,&[]));
c.define("m_logitech_controls","buildControlReportingWrite",c.func(v_buildControlReportingWrite_26,false,None,&[]));
c.define("m_logitech_controls","buildControlDiversionClearWrite",c.func(v_buildControlDiversionClearWrite_39,false,None,&[]));
c.define("m_logitech_controls","decodeDivertedButtonsEvent",c.func(v_decodeDivertedButtonsEvent_43,false,None,&[]));
c.define("m_logitech_controls","decodeDivertedRawXyEvent",c.func(v_decodeDivertedRawXyEvent_50,false,None,&[]));
c.define("m_logitech_controls","buildControlDiversionSetWrite",c.func(v_buildControlDiversionSetWrite_54,false,None,&[]));
c.define("m_logitech_controls","LOGITECH_REPROG_CONTROLS",c.literal("{\"count\":0,\"info\":16,\"reporting\":32,\"setReporting\":48}")?);
c.define("m_logitech_controls","LOGITECH_REPROG_CONTROLS_FEATURES",c.list(&[D(6916.0),D(6915.0),D(6914.0),D(6913.0),D(6912.0)]));
c.define("m_logitech_controls","LOGITECH_REPROG_EVENT",c.obj(&[(S("divertedButtons"),D(0.0)),
(S("divertedRawXy"),D(1.0))]));
c.define("m_logitech_controls","LOGITECH_CONTROL_NAMES",c.literal("{\"1\":\"Volume up (legacy)\",\"2\":\"Volume down (legacy)\",\"3\":\"Mute (legacy)\",\"4\":\"Play / pause (legacy)\",\"5\":\"Next track (legacy)\",\"6\":\"Previous track (legacy)\",\"7\":\"Stop\",\"8\":\"Application switcher\",\"10\":\"Calculator\",\"11\":\"Calendar\",\"12\":\"Close\",\"13\":\"Eject\",\"14\":\"Mail\",\"20\":\"Undo\",\"22\":\"Redo\",\"24\":\"Print\",\"26\":\"Save\",\"36\":\"Maximize\",\"38\":\"Minimize\",\"62\":\"Search\",\"64\":\"Sleep\",\"67\":\"Zoom\",\"68\":\"Zoom in\",\"71\":\"Zoom out\",\"74\":\"Zoom reset\",\"76\":\"Print Screen\",\"79\":\"Context menu\",\"80\":\"Left click\",\"81\":\"Right click\",\"82\":\"Middle click\",\"83\":\"Back\",\"84\":\"Back (alt)\",\"85\":\"Back (Alt+Left)\",\"86\":\"Forward\",\"87\":\"Forward (as HID)\",\"88\":\"Forward (Alt+Right)\",\"89\":\"Button 6\",\"90\":\"Button 7\",\"91\":\"Button 8\",\"92\":\"Button 9\",\"93\":\"Button 10\",\"94\":\"Button 11\",\"95\":\"Button 12\",\"96\":\"Button 13\",\"97\":\"Button 14\",\"98\":\"Button 15\",\"99\":\"Button 16\",\"100\":\"Button 17\",\"101\":\"Button 18\",\"102\":\"Button 19\",\"103\":\"Button 20\",\"104\":\"Button 21\",\"105\":\"Button 22\",\"106\":\"Button 23\",\"107\":\"Button 24\",\"108\":\"Button 25\",\"109\":\"Button 26\",\"110\":\"Show desktop\",\"111\":\"Screen lock\",\"140\":\"Mission Control\",\"141\":\"Dashboard\",\"142\":\"Snap left\",\"143\":\"Snap right\",\"144\":\"Minimize window\",\"145\":\"Maximize window\",\"151\":\"Horizontal scroll\",\"166\":\"OS Settings\",\"170\":\"Zoom in (gesture)\",\"171\":\"Zoom out (gesture)\",\"172\":\"Back / horizontal scroll\",\"174\":\"Show desktop (HID++)\",\"183\":\"Fn + Left click\",\"184\":\"Second left click\",\"186\":\"Multiplatform app switch\",\"187\":\"Multiplatform home\",\"188\":\"Multiplatform menu\",\"189\":\"Multiplatform back\",\"191\":\"Screen capture\",\"194\":\"Multiplatform lock\",\"195\":\"Gesture button\",\"196\":\"SmartShift button\",\"197\":\"Microphone\",\"199\":\"Brightness down\",\"200\":\"Brightness up\",\"202\":\"View open apps\",\"203\":\"View all apps\",\"204\":\"Switch app\",\"206\":\"Multiplatform back (alt)\",\"207\":\"Multiplatform forward\",\"208\":\"Multiplatform gesture button\",\"209\":\"Easy-Switch 1\",\"210\":\"Easy-Switch 2\",\"211\":\"Easy-Switch 3\",\"212\":\"Multiplatform search\",\"213\":\"Mission Control / Home\",\"214\":\"Launchpad / Menu\",\"215\":\"Virtual gesture button\",\"216\":\"Cursor button (long press)\",\"217\":\"Forward (short press)\",\"218\":\"Forward (long press)\",\"219\":\"Back (short press)\",\"220\":\"Back (long press)\",\"221\":\"Language switch\",\"224\":\"Mission Control / Task View\",\"225\":\"Dashboard / Action Center\",\"226\":\"Backlight down\",\"227\":\"Backlight up\",\"228\":\"Previous track\",\"229\":\"Play / pause\",\"230\":\"Next track\",\"231\":\"Mute\",\"232\":\"Volume down\",\"233\":\"Volume up\",\"234\":\"Context menu / Right click\",\"235\":\"Right arrow\",\"236\":\"Left arrow\",\"237\":\"DPI change\",\"238\":\"Open new tab\",\"253\":\"DPI switch\",\"254\":\"Home / Show desktop\",\"255\":\"App switch / Dashboard\",\"256\":\"App switch (alt)\",\"258\":\"Left and right click\",\"259\":\"Dictation\",\"264\":\"Emoji\",\"265\":\"App switch / Launchpad\",\"266\":\"Screen capture (alt)\",\"284\":\"Mute microphone\",\"285\":\"Do Not Disturb\",\"287\":\"Refresh\",\"288\":\"Close tab\",\"289\":\"Language switch (alt)\",\"416\":\"Actions Ring\",\"425\":\"Cut\",\"426\":\"Copy\",\"427\":\"Paste\",\"428\":\"Video on / off\",\"436\":\"AI Prompt Builder\"}")?);
c.define("m_logitech_controls","LOGITECH_TASK_NAMES",c.literal("{\"1\":\"Volume up\",\"2\":\"Volume down\",\"3\":\"Mute\",\"4\":\"Play / pause\",\"5\":\"Next track\",\"6\":\"Previous track\",\"7\":\"Stop\",\"8\":\"Application switcher\",\"10\":\"Calculator\",\"11\":\"Calendar\",\"12\":\"Close application\",\"14\":\"Email\",\"19\":\"Undo\",\"20\":\"Redo\",\"21\":\"Print\",\"22\":\"Save\",\"41\":\"Search\",\"43\":\"Browser refresh\",\"47\":\"Sleep\",\"50\":\"Zoom\",\"52\":\"Zoom in\",\"54\":\"Zoom out\",\"55\":\"Zoom reset\",\"56\":\"Left click\",\"57\":\"Right click\",\"58\":\"Middle click\",\"59\":\"Browser back\",\"60\":\"Back\",\"61\":\"Browser forward\",\"62\":\"Forward\",\"63\":\"Scroll left\",\"64\":\"Scroll right\",\"65\":\"Quick switch\",\"66\":\"Battery status\",\"67\":\"Show desktop\",\"68\":\"Lock screen\",\"72\":\"Generic mouse button\",\"73\":\"Keystroke assignment\",\"78\":\"Copy\",\"81\":\"Cut\",\"82\":\"Do nothing\",\"83\":\"Page down\",\"84\":\"Page up\",\"85\":\"Paste\",\"95\":\"Generic button\",\"98\":\"Do nothing\",\"99\":\"Snap left\",\"100\":\"Snap right\",\"148\":\"Minimize window\",\"149\":\"Maximize window\",\"150\":\"Multiplatform app switch\",\"151\":\"Multiplatform home\",\"152\":\"Multiplatform menu\",\"153\":\"Multiplatform back\",\"154\":\"Switch language\",\"155\":\"Screen capture\",\"156\":\"Gesture button\",\"157\":\"SmartShift\",\"158\":\"App Expose\",\"159\":\"Smart Zoom\",\"161\":\"Microphone on / off\",\"163\":\"Brightness down\",\"164\":\"Brightness up\",\"166\":\"View open apps\",\"167\":\"View all open apps\",\"168\":\"App switch\",\"169\":\"Gesture button navigation\",\"171\":\"Multiplatform back\",\"172\":\"Multiplatform forward\",\"173\":\"Multiplatform gesture button\",\"174\":\"Easy-Switch 1\",\"175\":\"Easy-Switch 2\",\"176\":\"Easy-Switch 3\",\"177\":\"Multiplatform search\",\"178\":\"Mission Control / Home\",\"179\":\"Launchpad / Menu\",\"180\":\"Virtual gesture button\",\"191\":\"Mission Control / Task View\",\"192\":\"Dashboard / Action Center\",\"193\":\"Backlight down\",\"194\":\"Backlight up\",\"195\":\"Context menu\",\"196\":\"DPI change\",\"197\":\"New tab\",\"210\":\"DPI switch\",\"211\":\"Show desktop\",\"212\":\"App switch / Dashboard\",\"215\":\"Left and right click\",\"216\":\"Voice dictation\",\"221\":\"Open emoji panel\",\"222\":\"App switch / Launchpad\",\"223\":\"Snipping tool\",\"241\":\"Mute microphone\",\"242\":\"Do Not Disturb\",\"244\":\"Refresh\",\"245\":\"Close tab\",\"246\":\"Language switch\",\"265\":\"App switch / Launchpad\"}")?);
c.define("m_logitech_controls","LOGITECH_KEY_FLAG",c.obj(&[(S("mouseButton"),D(1.0)),
(S("fkey"),D(2.0)),
(S("hotkey"),D(4.0)),
(S("fnToggle"),D(8.0)),
(S("reprogrammable"),D(16.0)),
(S("divertable"),D(32.0)),
(S("persistentlyDivertable"),D(64.0)),
(S("virtual"),D(128.0))]));
c.define("m_logitech_controls","LOGITECH_ADDITIONAL_KEY_FLAG",c.obj(&[(S("rawXy"),D(1.0)),
(S("forceRawXy"),D(2.0)),
(S("analyticsKeyEvents"),D(4.0)),
(S("rawWheel"),D(8.0))]));
c.define("m_logitech_controls","LOGITECH_MAPPING_FLAG",c.obj(&[(S("diverted"),D(1.0)),
(S("persistentlyDiverted"),D(4.0)),
(S("rawXy"),D(16.0)),
(S("forceRawXy"),D(64.0)),
(S("analyticsKeyEvents"),D(256.0)),
(S("rawWheel"),D(1024.0))]));
c.define("m_logitech_controls","logitechControlName",c.func(v_callback_57,false,Some(this),&[]));
c.define("m_logitech_controls","logitechTaskName",c.func(v_callback_60,false,Some(this),&[]));
Ok(U)
}
// callback @ 346
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_2=caps[0];
let v_index_5=Cell::new(U);
store(&v_index_5,arg(args,0));
Ok({let left=c.get(c.val(v_payload_2),v_index_5.get())?;if left.nil(){D(0.0)}else{left}})
}
// decodeControlInfo @ 343
fn v_decodeControlInfo_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_2=c.slot(U);
c.assign(v_payload_2,arg(args,0));
{
let v_at_3=Cell::new(U);
if c.truth(B(c.cmp(c.get(c.val(v_payload_2),S("length"))?,D(8.0))<0.0)){return Ok(Null);}
store(&v_at_3,c.func(v_callback_4,false,Some(this),&[v_payload_2]));
return Ok(c.obj(&[(S("controlId"),D((c.int(D((c.int(c.call(v_at_3.get(),U,&[D(0.0)])?)<<(c.int(D(8.0))&31))as f64))|c.int(c.call(v_at_3.get(),U,&[D(1.0)])?))as f64)),
(S("taskId"),D((c.int(D((c.int(c.call(v_at_3.get(),U,&[D(2.0)])?)<<(c.int(D(8.0))&31))as f64))|c.int(c.call(v_at_3.get(),U,&[D(3.0)])?))as f64)),
(S("flags"),c.call(v_at_3.get(),U,&[D(4.0)])?),
(S("position"),c.call(v_at_3.get(),U,&[D(5.0)])?),
(S("group"),c.call(v_at_3.get(),U,&[D(6.0)])?),
(S("groupMask"),c.call(v_at_3.get(),U,&[D(7.0)])?),
(S("additionalFlags"),{if c.truth(B(c.cmp(c.get(c.val(v_payload_2),S("length"))?,D(9.0))>=0.0)){c.call(v_at_3.get(),U,&[D(8.0)])?}else{D(0.0)}})]));
}
Ok(U)
}
// callback @ 374
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_7=caps[0];
let v_index_14=Cell::new(U);
store(&v_index_14,arg(args,0));
Ok({let left=c.get(c.val(v_payload_7),v_index_14.get())?;if left.nil(){D(0.0)}else{left}})
}
// decodeControlReporting @ 371
fn v_decodeControlReporting_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_7=c.slot(U);
c.assign(v_payload_7,arg(args,0));
{
let v_at_8=Cell::new(U);
let v_controlId_9=Cell::new(U);
let v_rawMappedTo_10=Cell::new(U);
let v_mappingFlags_11=Cell::new(U);
let v_diverted_12=Cell::new(U);
if c.truth(B(c.cmp(c.get(c.val(v_payload_7),S("length"))?,D(6.0))<0.0)){return Ok(Null);}
store(&v_at_8,c.func(v_callback_13,false,Some(this),&[v_payload_7]));
store(&v_controlId_9,D((c.int(D((c.int(c.call(v_at_8.get(),U,&[D(0.0)])?)<<(c.int(D(8.0))&31))as f64))|c.int(c.call(v_at_8.get(),U,&[D(1.0)])?))as f64));
store(&v_rawMappedTo_10,D((c.int(D((c.int(c.call(v_at_8.get(),U,&[D(3.0)])?)<<(c.int(D(8.0))&31))as f64))|c.int(c.call(v_at_8.get(),U,&[D(4.0)])?))as f64));
store(&v_mappingFlags_11,D((c.int(c.call(v_at_8.get(),U,&[D(2.0)])?)|c.int(D((c.int(c.call(v_at_8.get(),U,&[D(5.0)])?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_diverted_12,D((c.int(c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_MAPPING_FLAG")?,S("diverted"))?)|c.int(c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_MAPPING_FLAG")?,S("persistentlyDiverted"))?))as f64));
return Ok(c.obj(&[(S("controlId"),v_controlId_9.get()),
(S("mappingFlags"),v_mappingFlags_11.get()),
(S("mappedTo"),{if c.truth(B(c.eq(v_rawMappedTo_10.get(),D(0.0)))){v_controlId_9.get()}else{v_rawMappedTo_10.get()}}),
(S("diverted"),B(!c.eq(D((c.int(v_mappingFlags_11.get())&c.int(v_diverted_12.get()))as f64),D(0.0))))]));
}
Ok(U)
}
// callback @ 407
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_candidate_20=Cell::new(U);
store(&v_candidate_20,arg(args,0));
Ok(c.get(v_candidate_20.get(),S("controlId"))?)
}
// callback @ 404
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_control_16=caps[0];
let v_candidate_22=Cell::new(U);
store(&v_candidate_22,arg(args,0));
Ok({let left={let left=B(c.cmp(c.get(v_candidate_22.get(),S("group"))?,D(0.0))>0.0);if c.truth(left){B(c.cmp(c.get(v_candidate_22.get(),S("group"))?,D(8.0))<=0.0)}else{left}};if c.truth(left){B(!c.eq(D((c.int(c.get(c.val(v_control_16),S("groupMask"))?)&c.int(D((c.int(D(1.0))<<(c.int(D(c.num(c.get(v_candidate_22.get(),S("group"))?)-c.num(D(1.0))))&31))as f64)))as f64),D(0.0)))}else{left}})
}
// remappableControlTargets @ 397
fn v_remappableControlTargets_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_16=c.slot(U);
let v_all_17=Cell::new(U);
c.assign(v_control_16,arg(args,0));
store(&v_all_17,arg(args,1));
{
let v_targets_18=Cell::new(U);
if c.truth(B(c.eq(c.get(c.val(v_control_16),S("groupMask"))?,D(0.0)))){return Ok(c.list(&[]));}
store(&v_targets_18,c.method(c.method(v_all_17.get(),S("filter"),&[c.func(v_callback_21,false,Some(this),&[v_control_16])])?,S("map"),&[c.func(v_callback_19,false,Some(this),&[])])?);
if c.truth({let left=B(c.cmp(c.get(c.val(v_control_16),S("group"))?,D(0.0))>0.0);if c.truth(left){B(!c.truth(c.method(v_targets_18.get(),S("includes"),&[c.get(c.val(v_control_16),S("controlId"))?])?))}else{left}}){{

let _=c.method(v_targets_18.get(),S("push"),&[c.get(c.val(v_control_16),S("controlId"))?])?;
}}
return Ok(v_targets_18.get());
}
Ok(U)
}
// buildControlRemapWrite @ 422
fn v_buildControlRemapWrite_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_controlId_24=Cell::new(U);
let v_targetControlId_25=Cell::new(U);
store(&v_controlId_24,arg(args,0));
store(&v_targetControlId_25,arg(args,1));
{

return Ok(c.list(&[D((c.int(v_controlId_24.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_controlId_24.get())&c.int(D(255.0)))as f64),D(0.0),D((c.int(v_targetControlId_25.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_targetControlId_25.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// buildControlReportingWrite @ 435
fn v_buildControlReportingWrite_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_controlId_27=Cell::new(U);
let v_options_28=Cell::new(U);
store(&v_controlId_27,arg(args,0));
store(&v_options_28,arg(args,1));
{
let v_setFlags_29=Cell::new(U);
let v_clearFlags_30=Cell::new(U);
let v_allFlags_31=Cell::new(U);
let v_encoded_32=Cell::new(U);
let v_target_33=Cell::new(U);
let v_low_34=Cell::new(U);
let v_high_35=Cell::new(U);
let v_payload_36=Cell::new(U);
store(&v_setFlags_29,{let left=c.get(v_options_28.get(),S("setFlags"))?;if left.nil(){D(0.0)}else{left}});
store(&v_clearFlags_30,{let left=c.get(v_options_28.get(),S("clearFlags"))?;if left.nil(){D(0.0)}else{left}});
if c.truth({let left=B(!c.truth(c.get(v_options_28.get(),S("allowPersistentDiversion"))?));if c.truth(left){B(!c.eq(D((c.int(v_setFlags_29.get())&c.int(c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_MAPPING_FLAG")?,S("persistentlyDiverted"))?))as f64),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Persistent diversion survives reconnects and is disabled by default.")])?);
}}
store(&v_allFlags_31,c.list(&[c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_MAPPING_FLAG")?,S("diverted"))?,c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_MAPPING_FLAG")?,S("persistentlyDiverted"))?,c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_MAPPING_FLAG")?,S("rawXy"))?,c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_MAPPING_FLAG")?,S("forceRawXy"))?,c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_MAPPING_FLAG")?,S("analyticsKeyEvents"))?,c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_MAPPING_FLAG")?,S("rawWheel"))?]));
store(&v_encoded_32,D(0.0));
{'v_loop_37: for elem in c.items(v_allFlags_31.get())?{c.step()?;let v_flag_38=Cell::new(U);store(&v_flag_38,elem);'v_loop_37_next: {{

if c.truth(B(!c.eq(D((c.int(v_setFlags_29.get())&c.int(v_flag_38.get()))as f64),D(0.0)))){{

let _={let old=v_encoded_32.get();let new=D((c.int(old)|c.int(D((c.int(v_flag_38.get())|c.int(D((c.int(v_flag_38.get())<<(c.int(D(1.0))&31))as f64)))as f64)))as f64);store(&v_encoded_32,new);new};
}}else{if c.truth(B(!c.eq(D((c.int(v_clearFlags_30.get())&c.int(v_flag_38.get()))as f64),D(0.0)))){{

let _={let old=v_encoded_32.get();let new=D((c.int(old)|c.int(D((c.int(v_flag_38.get())<<(c.int(D(1.0))&31))as f64)))as f64);store(&v_encoded_32,new);new};
}}}
}}}}
store(&v_target_33,{let left=c.get(v_options_28.get(),S("targetControlId"))?;if left.nil(){D(0.0)}else{left}});
store(&v_low_34,D((c.int(v_encoded_32.get())&c.int(D(255.0)))as f64));
store(&v_high_35,D((c.int(D((c.int(v_encoded_32.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));
store(&v_payload_36,c.list(&[D((c.int(v_controlId_27.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_controlId_27.get())&c.int(D(255.0)))as f64),v_low_34.get(),D((c.int(v_target_33.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_target_33.get())&c.int(D(255.0)))as f64)]));
if c.truth(B(!c.eq(v_high_35.get(),D(0.0)))){let _=c.method(v_payload_36.get(),S("push"),&[v_high_35.get()])?;}
return Ok(v_payload_36.get());
}
Ok(U)
}
// buildControlDiversionClearWrite @ 479
fn v_buildControlDiversionClearWrite_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_controlId_40=Cell::new(U);
store(&v_controlId_40,arg(args,0));
{
let v_clearDiverted_41=Cell::new(U);
let v_clearPersistent_42=Cell::new(U);
store(&v_clearDiverted_41,D((c.int(c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_MAPPING_FLAG")?,S("diverted"))?)<<(c.int(D(1.0))&31))as f64));
store(&v_clearPersistent_42,D((c.int(c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_MAPPING_FLAG")?,S("persistentlyDiverted"))?)<<(c.int(D(1.0))&31))as f64));
return Ok(c.list(&[D((c.int(v_controlId_40.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_controlId_40.get())&c.int(D(255.0)))as f64),D((c.int(v_clearDiverted_41.get())|c.int(v_clearPersistent_42.get()))as f64),D(0.0),D(0.0)]));
}
Ok(U)
}
// decodeDivertedButtonsEvent @ 488
fn v_decodeDivertedButtonsEvent_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_44=Cell::new(U);
store(&v_payload_44,arg(args,0));
{
let v_pressed_45=Cell::new(U);
let v_slots_46=Cell::new(U);
store(&v_pressed_45,c.list(&[]));
store(&v_slots_46,c.method(c.global("Math"),S("min"),&[D(4.0),c.method(c.global("Math"),S("floor"),&[D(c.num(c.get(v_payload_44.get(),S("length"))?)/c.num(D(2.0)))])?])?);
{let v_i_48=Cell::new(U);store(&v_i_48,D(0.0));'v_loop_47: while c.truth(B(c.cmp(v_i_48.get(),v_slots_46.get())<0.0)){c.step()?;'v_loop_47_next: {{
let v_cid_49=Cell::new(U);
store(&v_cid_49,D((c.int(D((c.int({let left=c.get(v_payload_44.get(),D(c.num(v_i_48.get())*c.num(D(2.0))))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_payload_44.get(),c.add(D(c.num(v_i_48.get())*c.num(D(2.0))),D(1.0)))?;if left.nil(){D(0.0)}else{left}}))as f64));
if c.truth(B(c.eq(v_cid_49.get(),D(0.0)))){break 'v_loop_47;}
let _=c.method(v_pressed_45.get(),S("push"),&[v_cid_49.get()])?;
}}let _={let old=v_i_48.get();let new=c.add(old,D(1.0));store(&v_i_48,new);new};}}
return Ok(v_pressed_45.get());
}
Ok(U)
}
// decodeDivertedRawXyEvent @ 507
fn v_decodeDivertedRawXyEvent_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_51=Cell::new(U);
store(&v_payload_51,arg(args,0));
{
let v_rawX_52=Cell::new(U);
let v_rawY_53=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_51.get(),S("length"))?,D(4.0))<0.0)){return Ok(Null);}
store(&v_rawX_52,D((c.int(D((c.int({let left=c.get(v_payload_51.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_payload_51.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
store(&v_rawY_53,D((c.int(D((c.int({let left=c.get(v_payload_51.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_payload_51.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
return Ok(c.obj(&[(S("dx"),{if c.truth(B(c.cmp(v_rawX_52.get(),D(32768.0))>=0.0)){D(c.num(v_rawX_52.get())-c.num(D(65536.0)))}else{v_rawX_52.get()}}),
(S("dy"),{if c.truth(B(c.cmp(v_rawY_53.get(),D(32768.0))>=0.0)){D(c.num(v_rawY_53.get())-c.num(D(65536.0)))}else{v_rawY_53.get()}})]));
}
Ok(U)
}
// buildControlDiversionSetWrite @ 517
fn v_buildControlDiversionSetWrite_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_controlId_55=Cell::new(U);
store(&v_controlId_55,arg(args,0));
{
let v_diverted_56=Cell::new(U);
store(&v_diverted_56,c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_MAPPING_FLAG")?,S("diverted"))?);
return Ok(c.list(&[D((c.int(v_controlId_55.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_controlId_55.get())&c.int(D(255.0)))as f64),D((c.int(v_diverted_56.get())|c.int(D((c.int(v_diverted_56.get())<<(c.int(D(1.0))&31))as f64)))as f64),D(0.0),D(0.0)]));
}
Ok(U)
}
// callback @ 328
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_controlId_58=Cell::new(U);
store(&v_controlId_58,arg(args,0));
{
let v_known_59=Cell::new(U);
store(&v_known_59,c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_CONTROL_NAMES")?,v_controlId_58.get())?);
if c.truth(v_known_59.get()){return Ok(v_known_59.get());}
if c.truth({let left=B(c.cmp(v_controlId_58.get(),D(4097.0))>=0.0);if c.truth(left){B(c.cmp(v_controlId_58.get(),D(4128.0))<=0.0)}else{left}}){return Ok(c.concat(&[S("G"),D(c.num(v_controlId_58.get())-c.num(D(4096.0))),S("")]));}
if c.truth({let left=B(c.cmp(v_controlId_58.get(),D(4353.0))>=0.0);if c.truth(left){B(c.cmp(v_controlId_58.get(),D(4360.0))<=0.0)}else{left}}){return Ok(c.concat(&[S("M"),D(c.num(v_controlId_58.get())-c.num(D(4352.0))),S("")]));}
if c.truth(B(c.eq(v_controlId_58.get(),D(4608.0)))){return Ok(S("MR"));}
return Ok(c.concat(&[S("Control 0x"),c.method(c.method(c.method(v_controlId_58.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(4.0),S("0")])?,S("toUpperCase"),&[])?,S("")]));
}
Ok(U)
}
// callback @ 341
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_taskId_61=Cell::new(U);
store(&v_taskId_61,arg(args,0));
Ok({let left=c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_TASK_NAMES")?,v_taskId_61.get())?;if left.nil(){c.concat(&[S("Task 0x"),c.method(c.method(c.method(v_taskId_61.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(4.0),S("0")])?,S("toUpperCase"),&[])?,S("")])}else{left}})
}
