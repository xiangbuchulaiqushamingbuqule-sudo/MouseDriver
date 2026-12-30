// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// logitech/wheel.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_logitech_wheel","decodeRatchetControl",c.func(v_decodeRatchetControl_1,false,None,&[]));
c.define("m_logitech_wheel","buildRatchetControlWrite",c.func(v_buildRatchetControlWrite_5,false,None,&[]));
c.define("m_logitech_wheel","decodeHiresWheelCapabilities",c.func(v_decodeHiresWheelCapabilities_10,false,None,&[]));
c.define("m_logitech_wheel","decodeHiresWheelMode",c.func(v_decodeHiresWheelMode_14,false,None,&[]));
c.define("m_logitech_wheel","encodeHiresWheelMode",c.func(v_encodeHiresWheelMode_16,false,None,&[]));
c.define("m_logitech_wheel","decodeThumbWheelSupportsInvert",c.func(v_decodeThumbWheelSupportsInvert_20,false,None,&[]));
c.define("m_logitech_wheel","decodeThumbWheelStatus",c.func(v_decodeThumbWheelStatus_24,false,None,&[]));
c.define("m_logitech_wheel","buildThumbWheelWrite",c.func(v_buildThumbWheelWrite_28,false,None,&[]));
c.define("m_logitech_wheel","LOGITECH_SMART_SHIFT",c.obj(&[(S("capabilities"),D(0.0)),
(S("get"),D(16.0)),
(S("set"),D(32.0))]));
c.define("m_logitech_wheel","LOGITECH_SMART_SHIFT_LEGACY",c.obj(&[(S("get"),D(0.0)),
(S("set"),D(16.0))]));
c.define("m_logitech_wheel","LOGITECH_WHEEL_MODE",c.obj(&[(S("freespin"),D(1.0)),
(S("ratchet"),D(2.0))]));
c.define("m_logitech_wheel","LOGITECH_SMART_SHIFT_OFF",D(255.0));
c.define("m_logitech_wheel","LOGITECH_HIRES_WHEEL",c.obj(&[(S("capabilities"),D(0.0)),
(S("get"),D(16.0)),
(S("set"),D(32.0)),
(S("ratchetState"),D(48.0))]));
c.define("m_logitech_wheel","LOGITECH_HIRES_WHEEL_BIT",c.obj(&[(S("divert"),D(1.0)),
(S("hiRes"),D(2.0)),
(S("invert"),D(4.0))]));
c.define("m_logitech_wheel","LOGITECH_HIRES_WHEEL_SUPPORTS_INVERT",D(8.0));
c.define("m_logitech_wheel","LOGITECH_THUMB_WHEEL",c.obj(&[(S("info"),D(0.0)),
(S("get"),D(16.0)),
(S("set"),D(32.0))]));
c.define("m_logitech_wheel","LOGITECH_THUMB_WHEEL_SUPPORTS_INVERT",D(1.0));
Ok(U)
}
// decodeRatchetControl @ 67
fn v_decodeRatchetControl_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_2=Cell::new(U);
store(&v_payload_2,arg(args,0));
{
let v_mode_3=Cell::new(U);
let v_threshold_4=Cell::new(U);
store(&v_mode_3,c.get(v_payload_2.get(),D(0.0))?);
store(&v_threshold_4,c.get(v_payload_2.get(),D(1.0))?);
if c.truth({let left=B(c.eq(v_mode_3.get(),U));if !c.truth(left){B(c.eq(v_threshold_4.get(),U))}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("mode"),{if c.truth(B(c.eq(v_mode_3.get(),c.get(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_WHEEL_MODE")?,S("freespin"))?))){S("Freespin")}else{{if c.truth(B(c.eq(v_mode_3.get(),c.get(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_WHEEL_MODE")?,S("ratchet"))?))){S("Ratchet")}else{Null}}}}),
(S("threshold"),v_threshold_4.get()),
(S("defaultThreshold"),{let left=c.get(v_payload_2.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}})]));
}
Ok(U)
}
// buildRatchetControlWrite @ 85
fn v_buildRatchetControlWrite_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_current_6=Cell::new(U);
let v_change_7=Cell::new(U);
store(&v_current_6,arg(args,0));
store(&v_change_7,arg(args,1));
{
let v_mode_8=Cell::new(U);
let v_encoded_9=Cell::new(U);
store(&v_mode_8,{let left=c.get(v_change_7.get(),S("mode"))?;if left.nil(){c.get(v_current_6.get(),S("mode"))?}else{left}});
store(&v_encoded_9,{if c.truth(B(c.eq(v_mode_8.get(),S("Freespin")))){c.get(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_WHEEL_MODE")?,S("freespin"))?}else{c.get(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_WHEEL_MODE")?,S("ratchet"))?}});
return Ok(c.list(&[v_encoded_9.get(),D((c.int({let left=c.get(v_change_7.get(),S("threshold"))?;if left.nil(){c.get(v_current_6.get(),S("threshold"))?}else{left}})&c.int(D(255.0)))as f64),D((c.int(c.get(v_current_6.get(),S("defaultThreshold"))?)&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// decodeHiresWheelCapabilities @ 95
fn v_decodeHiresWheelCapabilities_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_11=Cell::new(U);
store(&v_payload_11,arg(args,0));
{
let v_multiplier_12=Cell::new(U);
let v_flags_13=Cell::new(U);
store(&v_multiplier_12,c.get(v_payload_11.get(),D(0.0))?);
store(&v_flags_13,c.get(v_payload_11.get(),D(1.0))?);
if c.truth({let left=B(c.eq(v_multiplier_12.get(),U));if !c.truth(left){B(c.eq(v_flags_13.get(),U))}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("multiplier"),v_multiplier_12.get()),
(S("supportsInvert"),B(!c.eq(D((c.int(v_flags_13.get())&c.int(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_HIRES_WHEEL_SUPPORTS_INVERT")?))as f64),D(0.0))))]));
}
Ok(U)
}
// decodeHiresWheelMode @ 102
fn v_decodeHiresWheelMode_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_modeByte_15=Cell::new(U);
store(&v_modeByte_15,arg(args,0));
{

return Ok(c.obj(&[(S("hiRes"),B(!c.eq(D((c.int(v_modeByte_15.get())&c.int(c.get(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_HIRES_WHEEL_BIT")?,S("hiRes"))?))as f64),D(0.0)))),
(S("inverted"),B(!c.eq(D((c.int(v_modeByte_15.get())&c.int(c.get(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_HIRES_WHEEL_BIT")?,S("invert"))?))as f64),D(0.0)))),
(S("diverted"),B(!c.eq(D((c.int(v_modeByte_15.get())&c.int(c.get(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_HIRES_WHEEL_BIT")?,S("divert"))?))as f64),D(0.0))))]));
}
Ok(U)
}
// encodeHiresWheelMode @ 110
fn v_encodeHiresWheelMode_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_modeByte_17=Cell::new(U);
let v_bit_18=Cell::new(U);
let v_on_19=Cell::new(U);
store(&v_modeByte_17,arg(args,0));
store(&v_bit_18,arg(args,1));
store(&v_on_19,arg(args,2));
{

return Ok(D((c.int({if c.truth(v_on_19.get()){D((c.int(v_modeByte_17.get())|c.int(v_bit_18.get()))as f64)}else{D((c.int(v_modeByte_17.get())&c.int(D((!c.int(v_bit_18.get()))as f64)))as f64)}})&c.int(D(255.0)))as f64));
}
Ok(U)
}
// decodeThumbWheelSupportsInvert @ 118
fn v_decodeThumbWheelSupportsInvert_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_21=Cell::new(U);
store(&v_payload_21,arg(args,0));
{
let v_high_22=Cell::new(U);
let v_low_23=Cell::new(U);
store(&v_high_22,c.get(v_payload_21.get(),D(4.0))?);
store(&v_low_23,c.get(v_payload_21.get(),D(5.0))?);
if c.truth({let left=B(c.eq(v_high_22.get(),U));if !c.truth(left){B(c.eq(v_low_23.get(),U))}else{left}}){return Ok(Null);}
return Ok(B(!c.eq(D((c.int(D((c.int(D((c.int(v_high_22.get())<<(c.int(D(8.0))&31))as f64))|c.int(v_low_23.get()))as f64))&c.int(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_THUMB_WHEEL_SUPPORTS_INVERT")?))as f64),D(0.0))));
}
Ok(U)
}
// decodeThumbWheelStatus @ 125
fn v_decodeThumbWheelStatus_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_25=Cell::new(U);
store(&v_payload_25,arg(args,0));
{
let v_diverted_26=Cell::new(U);
let v_inverted_27=Cell::new(U);
store(&v_diverted_26,c.get(v_payload_25.get(),D(0.0))?);
store(&v_inverted_27,c.get(v_payload_25.get(),D(1.0))?);
if c.truth({let left=B(c.eq(v_diverted_26.get(),U));if !c.truth(left){B(c.eq(v_inverted_27.get(),U))}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("diverted"),B(!c.eq(v_diverted_26.get(),D(0.0)))),
(S("inverted"),B(!c.eq(v_inverted_27.get(),D(0.0))))]));
}
Ok(U)
}
// buildThumbWheelWrite @ 136
fn v_buildThumbWheelWrite_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_current_29=Cell::new(U);
let v_inverted_30=Cell::new(U);
store(&v_current_29,arg(args,0));
store(&v_inverted_30,arg(args,1));
{

return Ok(c.list(&[{if c.truth(c.get(v_current_29.get(),S("diverted"))?){D(1.0)}else{D(0.0)}},{if c.truth(v_inverted_30.get()){D(1.0)}else{D(0.0)}}]));
}
Ok(U)
}
