// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/logitech/mode-status.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_logitech_mode_status","decodeModeStatus",c.func(v_decodeModeStatus_1,false,None,&[]));
c.define("m_drivers_logitech_mode_status","encodeModeStatus",c.func(v_encodeModeStatus_10,false,None,&[]));
c.define("m_drivers_logitech_mode_status","buildModeStatusWrite",c.func(v_buildModeStatusWrite_14,false,None,&[]));
c.define("m_drivers_logitech_mode_status","buildModeStatusWriteMany",c.func(v_buildModeStatusWriteMany_18,false,None,&[]));
c.define("m_drivers_logitech_mode_status","hasLightforceSwitches",c.func(v_hasLightforceSwitches_25,false,None,&[]));
c.define("m_drivers_logitech_mode_status","MODE_STATUS",c.obj(&[(S("get"),D(0.0)),
(S("set"),D(16.0)),
(S("gamingSurface"),c.obj(&[(S("mask"),D(6.0)),
(S("shift"),D(1.0)),
(S("values"),c.obj(&[(S("Auto"),D(0.0)),
(S("On"),D(1.0)),
(S("Off"),D(2.0))]))])),
(S("lightforce"),c.obj(&[(S("mask"),D(1.0)),
(S("shift"),D(0.0)),
(S("values"),c.obj(&[(S("Optical"),D(0.0)),
(S("Hybrid"),D(1.0))]))]))]));
Ok(U)
}
// callback @ 27
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encoded_4=caps[0];
let v_value_7=Cell::new(U);
let v_v_8=arg(args,0);store(&v_value_7,c.get(v_v_8,D(1.0))?);
Ok(B(c.eq(v_value_7.get(),c.val(v_encoded_4))))
}
// decodeModeStatus @ 25
fn v_decodeModeStatus_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_statusByte_2=Cell::new(U);
let v_field_3=Cell::new(U);
store(&v_statusByte_2,arg(args,0));
store(&v_field_3,arg(args,1));
{
let v_encoded_4=c.slot(U);
let v_entry_5=Cell::new(U);
c.assign(v_encoded_4,D((c.int(D((c.int(v_statusByte_2.get())&c.int(c.get(v_field_3.get(),S("mask"))?))as f64))>>(c.int(c.get(v_field_3.get(),S("shift"))?)&31))as f64));
store(&v_entry_5,c.method(c.method(c.global("Object"),S("entries"),&[c.get(v_field_3.get(),S("values"))?])?,S("find"),&[c.func(v_callback_6,false,Some(this),&[v_encoded_4])])?);
return Ok({let left='v_opt_9: {c.get({let optional=v_entry_5.get();if optional.nil(){break 'v_opt_9 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// encodeModeStatus @ 31
fn v_encodeModeStatus_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_statusByte_11=Cell::new(U);
let v_field_12=Cell::new(U);
let v_mode_13=Cell::new(U);
store(&v_statusByte_11,arg(args,0));
store(&v_field_12,arg(args,1));
store(&v_mode_13,arg(args,2));
{

return Ok(D((c.int(D((c.int(v_statusByte_11.get())&c.int(D((!c.int(c.get(v_field_12.get(),S("mask"))?))as f64)))as f64))|c.int(D((c.int(c.get(c.get(v_field_12.get(),S("values"))?,v_mode_13.get())?)<<(c.int(c.get(v_field_12.get(),S("shift"))?)&31))as f64)))as f64));
}
Ok(U)
}
// buildModeStatusWrite @ 34
fn v_buildModeStatusWrite_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_statusByte_15=Cell::new(U);
let v_field_16=Cell::new(U);
let v_mode_17=Cell::new(U);
store(&v_statusByte_15,arg(args,0));
store(&v_field_16,arg(args,1));
store(&v_mode_17,arg(args,2));
{

return Ok(c.list(&[D(0.0),c.call(c.load("m_drivers_logitech_mode_status",super::m_drivers_logitech_mode_status::init,"encodeModeStatus")?,U,&[v_statusByte_15.get(),v_field_16.get(),v_mode_17.get()])?,D(0.0),c.get(v_field_16.get(),S("mask"))?]));
}
Ok(U)
}
// buildModeStatusWriteMany @ 43
fn v_buildModeStatusWriteMany_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_statusByte_19=Cell::new(U);
let v_updates_20=Cell::new(U);
store(&v_statusByte_19,arg(args,0));
store(&v_updates_20,arg(args,1));
{
let v_value_21=Cell::new(U);
let v_mask_22=Cell::new(U);
store(&v_value_21,v_statusByte_19.get());
store(&v_mask_22,D(0.0));
{'v_loop_23: for elem in c.items(v_updates_20.get())?{c.step()?;let v_update_24=Cell::new(U);store(&v_update_24,elem);'v_loop_23_next: {{

let _={store(&v_value_21,c.call(c.load("m_drivers_logitech_mode_status",super::m_drivers_logitech_mode_status::init,"encodeModeStatus")?,U,&[v_value_21.get(),c.get(v_update_24.get(),S("field"))?,c.get(v_update_24.get(),S("mode"))?])?)};
let _={let old=v_mask_22.get();let new=D((c.int(old)|c.int(c.get(c.get(v_update_24.get(),S("field"))?,S("mask"))?))as f64);store(&v_mask_22,new);new};
}}}}
return Ok(c.list(&[D(0.0),v_value_21.get(),D(0.0),v_mask_22.get()]));
}
Ok(U)
}
// hasLightforceSwitches @ 60
fn v_hasLightforceSwitches_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hasAnalogButtons_26=Cell::new(U);
store(&v_hasAnalogButtons_26,arg(args,0));
{

return Ok(B(!c.truth(v_hasAnalogButtons_26.get())));
}
Ok(U)
}
