// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// logitech/haptics.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_logitech_haptics","decodeHapticConfig",c.func(v_decodeHapticConfig_1,false,None,&[]));
c.define("m_logitech_haptics","encodeHapticFlags",c.func(v_encodeHapticFlags_5,false,None,&[]));
c.define("m_logitech_haptics","buildHapticConfigWrite",c.func(v_buildHapticConfigWrite_10,false,None,&[]));
c.define("m_logitech_haptics","isLogitechHapticIntensity",c.func(v_isLogitechHapticIntensity_13,false,None,&[]));
c.define("m_logitech_haptics","isLogitechHapticEffect",c.func(v_isLogitechHapticEffect_15,false,None,&[]));
c.define("m_logitech_haptics","decodeHapticPlayReply",c.func(v_decodeHapticPlayReply_17,false,None,&[]));
c.define("m_logitech_haptics","decodeHapticDefaultIntensity",c.func(v_decodeHapticDefaultIntensity_21,false,None,&[]));
c.define("m_logitech_haptics","LOGITECH_HAPTIC",c.obj(&[(S("capabilities"),D(0.0)),
(S("get"),D(16.0)),
(S("set"),D(32.0)),
(S("play"),D(64.0))]));
c.define("m_logitech_haptics","LOGITECH_HAPTIC_PRESETS",c.obj(&[(S("Subtle"),D(25.0)),
(S("Low"),D(45.0)),
(S("Medium"),D(60.0)),
(S("High"),D(100.0))]));
c.define("m_logitech_haptics","LOGITECH_HAPTIC_INTENSITY_MAX",c.get(c.load("m_logitech_haptics",super::m_logitech_haptics::init,"LOGITECH_HAPTIC_PRESETS")?,S("High"))?);
c.define("m_logitech_haptics","LOGITECH_HAPTIC_FLAG",c.obj(&[(S("enabled"),D(1.0)),
(S("batterySaving"),D(2.0))]));
c.define("m_logitech_haptics","LOGITECH_HAPTIC_EFFECT_IDS",c.list(&[D(0.0),D(1.0),D(2.0),D(3.0),D(4.0),D(5.0),D(6.0),D(7.0),D(8.0),D(9.0),D(10.0),D(11.0),D(12.0),D(13.0),D(14.0),D(27.0)]));
c.define("m_logitech_haptics","LOGITECH_HAPTIC_EFFECTS",c.obj(&[(S("strengthSample"),D(8.0)),
(S("enableConfirmation"),D(0.0))]));
Ok(U)
}
// decodeHapticConfig @ 68
fn v_decodeHapticConfig_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_2=Cell::new(U);
store(&v_payload_2,arg(args,0));
{
let v_flagByte_3=Cell::new(U);
let v_intensity_4=Cell::new(U);
store(&v_flagByte_3,c.get(v_payload_2.get(),D(0.0))?);
store(&v_intensity_4,c.get(v_payload_2.get(),D(1.0))?);
if c.truth({let left=B(c.eq(v_flagByte_3.get(),U));if !c.truth(left){B(c.eq(v_intensity_4.get(),U))}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("enabled"),B(!c.eq(D((c.int(v_flagByte_3.get())&c.int(c.get(c.load("m_logitech_haptics",super::m_logitech_haptics::init,"LOGITECH_HAPTIC_FLAG")?,S("enabled"))?))as f64),D(0.0)))),
(S("batterySaving"),B(!c.eq(D((c.int(v_flagByte_3.get())&c.int(c.get(c.load("m_logitech_haptics",super::m_logitech_haptics::init,"LOGITECH_HAPTIC_FLAG")?,S("batterySaving"))?))as f64),D(0.0)))),
(S("intensity"),v_intensity_4.get()),
(S("flagByte"),v_flagByte_3.get())]));
}
Ok(U)
}
// encodeHapticFlags @ 81
fn v_encodeHapticFlags_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_flagByte_6=Cell::new(U);
let v_flag_7=Cell::new(U);
let v_on_8=Cell::new(U);
store(&v_flagByte_6,arg(args,0));
store(&v_flag_7,arg(args,1));
store(&v_on_8,arg(args,2));
{
let v_mask_9=Cell::new(U);
store(&v_mask_9,c.get(c.load("m_logitech_haptics",super::m_logitech_haptics::init,"LOGITECH_HAPTIC_FLAG")?,v_flag_7.get())?);
return Ok({if c.truth(v_on_8.get()){D((c.int(v_flagByte_6.get())|c.int(v_mask_9.get()))as f64)}else{D((c.int(v_flagByte_6.get())&c.int(D((!c.int(v_mask_9.get()))as f64)))as f64)}});
}
Ok(U)
}
// buildHapticConfigWrite @ 90
fn v_buildHapticConfigWrite_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_flagByte_11=Cell::new(U);
let v_intensity_12=Cell::new(U);
store(&v_flagByte_11,arg(args,0));
store(&v_intensity_12,arg(args,1));
{

return Ok(c.list(&[D((c.int(v_flagByte_11.get())&c.int(D(255.0)))as f64),D((c.int(v_intensity_12.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// isLogitechHapticIntensity @ 93
fn v_isLogitechHapticIntensity_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_14=Cell::new(U);
store(&v_value_14,arg(args,0));
{

return Ok({let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_value_14.get()])?;if c.truth(left){B(c.cmp(v_value_14.get(),D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_value_14.get(),c.load("m_logitech_haptics",super::m_logitech_haptics::init,"LOGITECH_HAPTIC_INTENSITY_MAX")?)<=0.0)}else{left}});
}
Ok(U)
}
// isLogitechHapticEffect @ 96
fn v_isLogitechHapticEffect_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_16=Cell::new(U);
store(&v_effect_16,arg(args,0));
{

return Ok(c.method(c.load("m_logitech_haptics",super::m_logitech_haptics::init,"LOGITECH_HAPTIC_EFFECT_IDS")?,S("includes"),&[v_effect_16.get()])?);
}
Ok(U)
}
// decodeHapticPlayReply @ 105
fn v_decodeHapticPlayReply_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_18=Cell::new(U);
store(&v_payload_18,arg(args,0));
{
let v_effect_19=Cell::new(U);
let v_busy_20=Cell::new(U);
store(&v_effect_19,c.get(v_payload_18.get(),D(0.0))?);
store(&v_busy_20,c.get(v_payload_18.get(),D(1.0))?);
if c.truth({let left=B(c.eq(v_effect_19.get(),U));if !c.truth(left){B(c.eq(v_busy_20.get(),U))}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("effect"),v_effect_19.get()),
(S("motorWasBusy"),B(!c.eq(v_busy_20.get(),D(0.0))))]));
}
Ok(U)
}
// decodeHapticDefaultIntensity @ 113
fn v_decodeHapticDefaultIntensity_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_22=Cell::new(U);
store(&v_payload_22,arg(args,0));
{

return Ok({let left=c.get(v_payload_22.get(),D(3.0))?;if left.nil(){Null}else{left}});
}
Ok(U)
}
