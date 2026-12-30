// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/razer/hid-open.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_razer_hid_open","openRazerDevice",c.func(v_openRazerDevice_1,true,None,&[]));
c.define("m_drivers_razer_hid_open","IS_MAC",{let left=B(!c.eq(S(c.typeof_(c.global("navigator"))),S("undefined")));if c.truth(left){c.method(c.pattern("Mac","i"),S("test"),&[c.get(c.global("navigator"),S("userAgent"))?])?}else{left}});
c.define("m_drivers_razer_hid_open","MACOS_INPUT_MONITORING_HINT",c.add(c.add(S("On macOS the browser is refused access to mouse-class HID interfaces unless it"),S(" has Input Monitoring permission. Enable it in System Settings → Privacy &")),S(" Security → Input Monitoring, then quit and reopen the browser.")));
Ok(U)
}
// openRazerDevice @ 16
fn v_openRazerDevice_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

if c.truth(c.get(v_device_2.get(),S("opened"))?){return Ok(U);}
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(v_device_2.get(),S("open"),&[])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_3=Cell::new(U);store(&v_error_3,caught);{

if c.truth({let left=c.load("m_drivers_razer_hid_open",super::m_drivers_razer_hid_open::init,"IS_MAC")?;if c.truth(left){B(c.is_a(v_error_3.get(),c.global("Error")))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(v_error_3.get(),S("message"))?,S(" "),c.load("m_drivers_razer_hid_open",super::m_drivers_razer_hid_open::init,"MACOS_INPUT_MONITORING_HINT")?,S("")])])?);
}}
return Err(v_error_3.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
