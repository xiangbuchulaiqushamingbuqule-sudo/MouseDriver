// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// angry-miao/shared.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_angry_miao_shared","debounceRawList",c.func(v_debounceRawList_1,false,None,&[]));
c.define("m_angry_miao_shared","angryMiaoDebounceGear",c.func(v_angryMiaoDebounceGear_3,false,None,&[]));
c.define("m_angry_miao_shared","angryMiaoDebounceRaw",c.func(v_angryMiaoDebounceRaw_14,false,None,&[]));
c.define("m_angry_miao_shared","ANGRY_MIAO_BRAND",S("Angry Miao"));
c.define("m_angry_miao_shared","ANGRY_MIAO_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_angry_miao_shared","ANGRY_MIAO_LIFT_OFF_LEVELS",c.list(&[S("Low"),S("Medium"),S("High")]));
c.define("m_angry_miao_shared","ANGRY_MIAO_SLEEP_OPTIONS",c.list(&[D(0.0),D(15.0),D(30.0),D(60.0),D(600.0),D(1800.0),D(3600.0)]));
c.define("m_angry_miao_shared","ANGRY_MIAO_DEBOUNCE_GEARS_MS",c.list(&[D(30.0),D(25.0),D(20.0),D(15.0),D(10.0),D(5.0),D(0.0)]));
c.define("m_angry_miao_shared","LOW_RATE_DEBOUNCE",c.list(&[D(10.0),D(8.0),D(6.0),D(4.0),D(3.0),D(2.0),D(0.0)]));
c.define("m_angry_miao_shared","ANGRY_MIAO_DEBOUNCE_RAW",c.obj(&[(S("125"),c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"LOW_RATE_DEBOUNCE")?),
(S("250"),c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"LOW_RATE_DEBOUNCE")?),
(S("500"),c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"LOW_RATE_DEBOUNCE")?),
(S("1000"),c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"LOW_RATE_DEBOUNCE")?),
(S("2000"),c.list(&[D(20.0),D(16.0),D(12.0),D(8.0),D(4.0),D(2.0),D(0.0)])),
(S("4000"),c.list(&[D(39.0),D(31.0),D(23.0),D(15.0),D(7.0),D(3.0),D(0.0)])),
(S("8000"),c.list(&[D(79.0),D(63.0),D(47.0),D(31.0),D(15.0),D(7.0),D(0.0)]))]));
c.define("m_angry_miao_shared","ANGRY_MIAO_BUTTON_ACTION_LABELS",c.list(&[S("Left Click"),S("Right Click"),S("Middle Click"),S("Back"),S("Forward"),S("Scroll Up"),S("Scroll Down"),S("DPI Loop"),S("DPI +"),S("DPI -"),S("Volume Up"),S("Volume Down"),S("Mute"),S("Play/Pause"),S("Disabled")]));
Ok(U)
}
// debounceRawList @ 24
fn v_debounceRawList_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rateHz_2=Cell::new(U);
store(&v_rateHz_2,arg(args,0));
{

return Ok({let left={let left=B(!c.eq(v_rateHz_2.get(),U));if c.truth(left){c.get(c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"ANGRY_MIAO_DEBOUNCE_RAW")?,v_rateHz_2.get())?}else{left}};if !c.truth(left){c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"LOW_RATE_DEBOUNCE")?}else{left}});
}
Ok(U)
}
// callback @ 33
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_raw_5=caps[0];
let v_value_11=Cell::new(U);
store(&v_value_11,arg(args,0));
Ok(c.method(c.global("Math"),S("abs"),&[D(c.num(v_value_11.get())-c.num(c.val(v_raw_5)))])?)
}
// callback @ 34
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_raw_5=caps[0];
let v_nearest_8=caps[1];
let v_value_13=Cell::new(U);
store(&v_value_13,arg(args,0));
Ok(B(c.eq(c.method(c.global("Math"),S("abs"),&[D(c.num(v_value_13.get())-c.num(c.val(v_raw_5)))])?,c.val(v_nearest_8))))
}
// angryMiaoDebounceGear @ 28
fn v_angryMiaoDebounceGear_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rateHz_4=Cell::new(U);
let v_raw_5=c.slot(U);
store(&v_rateHz_4,arg(args,0));
c.assign(v_raw_5,arg(args,1));
{
let v_list_6=Cell::new(U);
let v_exact_7=Cell::new(U);
let v_nearest_8=c.slot(U);
store(&v_list_6,c.call(c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"debounceRawList")?,U,&[v_rateHz_4.get()])?);
store(&v_exact_7,c.method(v_list_6.get(),S("indexOf"),&[c.val(v_raw_5)])?);
if c.truth(B(c.cmp(v_exact_7.get(),D(0.0))>=0.0)){return Ok(v_exact_7.get());}
c.assign(v_nearest_8,c.method(c.global("Math"),S("min"),&{let mut v_v_9=Vec::new();v_v_9.extend(c.items(c.method(v_list_6.get(),S("map"),&[c.func(v_callback_10,false,Some(this),&[v_raw_5])])?)?);v_v_9})?);
return Ok(c.method(v_list_6.get(),S("findIndex"),&[c.func(v_callback_12,false,Some(this),&[v_raw_5,v_nearest_8])])?);
}
Ok(U)
}
// angryMiaoDebounceRaw @ 37
fn v_angryMiaoDebounceRaw_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rateHz_15=Cell::new(U);
let v_gear_16=Cell::new(U);
store(&v_rateHz_15,arg(args,0));
store(&v_gear_16,arg(args,1));
{
let v_list_17=Cell::new(U);
store(&v_list_17,c.call(c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"debounceRawList")?,U,&[v_rateHz_15.get()])?);
return Ok(c.obj(&[(S("usb"),c.get(v_list_17.get(),v_gear_16.get())?),
(S("rf"),c.get(v_list_17.get(),v_gear_16.get())?),
(S("bt"),c.get(c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"LOW_RATE_DEBOUNCE")?,v_gear_16.get())?)]));
}
Ok(U)
}
