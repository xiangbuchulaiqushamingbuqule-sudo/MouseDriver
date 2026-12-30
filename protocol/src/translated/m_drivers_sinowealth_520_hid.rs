// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/sinowealth-520/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_sinowealth_520_hid","READ_SIGNATURE",D(5.0));
c.define("m_drivers_sinowealth_520_hid","SIGNATURE_LENGTH",D(6.0));
c.define("m_drivers_sinowealth_520_hid","SIGNATURE_PREFIX",c.list(&[D(4.0),D(0.0),D(0.0),D(0.0),D(0.0)]));
c.define("m_drivers_sinowealth_520_hid","AULA_SC380_PRO",D(46.0));
c.define("m_drivers_sinowealth_520_hid","LEOBOG_GM3",D(34.0));
c.define("m_drivers_sinowealth_520_hid","ROYAL_KLUDGE_M30",D(38.0));
c.define("m_drivers_sinowealth_520_hid","DELEGATED",c.literal("[\"setPollingRate\",\"setActiveDpiStage\",\"setDpiStageValue\",\"setDpiStageAxes\",\"setDpi\",\"setDpiStageCount\",\"setDebounceTime\",\"setSleepTimeout\",\"setButtonMapping\",\"resetButtonMappings\",\"setMacro\",\"getDebounceOptions\",\"getSupportedPollingRates\",\"getSleepOptions\",\"getButtonOptions\",\"getButtonMappings\",\"getDefaultButtonMappings\",\"getMacros\"]")?);
c.define("m_drivers_sinowealth_520_hid","sleep",c.func(v_callback_1,false,Some(this),&[]));
c.define("m_drivers_sinowealth_520_hid","Sinowealth520HidClient",{let class=c.class("Sinowealth520HidClient",U,c.func(v_Sinowealth520HidClient_fields_31,false,None,&[]),c.func(v_Sinowealth520HidClient_constructor_5,false,None,&[]),&[(true,false,"isSupported",c.func(v_Sinowealth520HidClient_isSupported_7,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_Sinowealth520HidClient_pollIntervalMs_9,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_Sinowealth520HidClient_getDpiOptions_11,false,None,&[])),
(false,false,"deviceBrand",c.func(v_Sinowealth520HidClient_deviceBrand_13,false,None,&[])),
(false,false,"open",c.func(v_Sinowealth520HidClient_open_14,true,None,&[])),
(false,false,"close",c.func(v_Sinowealth520HidClient_close_15,true,None,&[])),
(false,false,"readStatus",c.func(v_Sinowealth520HidClient_readStatus_16,true,None,&[])),
(false,false,"name",c.func(v_Sinowealth520HidClient_name_17,false,None,&[])),
(false,false,"identify",c.func(v_Sinowealth520HidClient_identify_20,true,None,&[]))]);class});
Ok(U)
}
// callback @ 24
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_2=caps[0];
let v_resolve_4=Cell::new(U);
store(&v_resolve_4,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_4.get(),c.val(v_ms_2)])?)
}
// callback @ 24
fn v_callback_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_2=c.slot(U);
c.assign(v_ms_2,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_3,false,Some(this),&[v_ms_2])])?)
}
// Sinowealth520HidClient_constructor @ 38
fn v_Sinowealth520HidClient_constructor_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_6=Cell::new(U);
store(&v_device_6,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_6.get())?};
}
Ok(U)
}
// Sinowealth520HidClient_isSupported @ 41
fn v_Sinowealth520HidClient_isSupported_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_8=Cell::new(U);
store(&v_device_8,arg(args,0));
{

return Ok({let left=c.method(c.load("m_drivers_aula_hid",super::m_drivers_aula_hid::init,"AulaSc380ProHidClient")?,S("isSupported"),&[v_device_8.get()])?;if !c.truth(left){c.method(c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"LeobogGm3HidClient")?,S("isSupported"),&[v_device_8.get()])?}else{left}});
}
Ok(U)
}
// Sinowealth520HidClient_pollIntervalMs @ 45
fn v_Sinowealth520HidClient_pollIntervalMs_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_10: {c.get({let optional=c.get(this,S("inner"))?;if optional.nil(){break 'v_opt_10 U;}optional},S("pollIntervalMs"))?};if left.nil(){D(0.0)}else{left}});
}
Ok(U)
}
// Sinowealth520HidClient_getDpiOptions @ 48
fn v_Sinowealth520HidClient_getDpiOptions_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_12: {{let recv=c.get(this,S("inner"))?;if recv.nil(){break 'v_opt_12 U;}c.method(recv,S("getDpiOptions"),&[])?}};if left.nil(){c.list(&[])}else{left}});
}
Ok(U)
}
// Sinowealth520HidClient_deviceBrand @ 51
fn v_Sinowealth520HidClient_deviceBrand_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.get(this,S("identifiedBrand"))?;if left.nil(){S("SinoWealth")}else{left}});
}
Ok(U)
}
// Sinowealth520HidClient_open @ 54
fn v_Sinowealth520HidClient_open_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// Sinowealth520HidClient_close @ 58
fn v_Sinowealth520HidClient_close_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("inner"))?){let _=c.wait(c.method(c.get(this,S("inner"))?,S("close"),&[])?)?;}else{if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}}
}
Ok(U)
}
// Sinowealth520HidClient_readStatus @ 64
fn v_Sinowealth520HidClient_readStatus_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.wait(c.method(this,S("name"),&[])?)?,S("readStatus"),&[])?);
}
Ok(U)
}
// callback @ 68
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_19=Cell::new(U);
store(&v_error_19,arg(args,0));
{

let _={let obj=this;let key=S("naming");c.set(obj,key,Null)?};
return Err(v_error_19.get());
}
Ok(U)
}
// Sinowealth520HidClient_name @ 67
fn v_Sinowealth520HidClient_name_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("naming");let old=c.get(obj,key)?;let new={let left=old;if left.nil(){c.method(c.method(this,S("identify"),&[])?,S("catch"),&[c.func(v_callback_18,false,Some(this),&[])])?}else{left}};c.set(obj,key,new)?;new};
return Ok(c.get(this,S("naming"))?);
}
Ok(U)
}
// callback @ 80
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_signature_22=caps[0];
let v_byte_26=Cell::new(U);
let v_index_27=Cell::new(U);
store(&v_byte_26,arg(args,0));
store(&v_index_27,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_signature_22),v_index_27.get())?,v_byte_26.get())))
}
// Sinowealth520HidClient_identify @ 74
fn v_Sinowealth520HidClient_identify_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_view_21=Cell::new(U);
let v_signature_22=c.slot(U);
let v_model_23=Cell::new(U);
let v_inner_24=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_REPORT_ID")?,c.call(c.load("m_aula_index",super::m_aula_index::init,"encodeSc380ProReport")?,U,&[c.load("m_drivers_sinowealth_520_hid",super::m_drivers_sinowealth_520_hid::init,"READ_SIGNATURE")?,D(1.0),c.load("m_drivers_sinowealth_520_hid",super::m_drivers_sinowealth_520_hid::init,"SIGNATURE_LENGTH")?])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_sinowealth_520_hid",super::m_drivers_sinowealth_520_hid::init,"sleep")?,U,&[D(30.0)])?)?;
store(&v_view_21,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_REPORT_ID")?])?)?);
c.assign(v_signature_22,c.call(c.load("m_aula_index",super::m_aula_index::init,"decodeSc380ProReply")?,U,&[c.new_(c.global("Uint8Array"),&[c.get(v_view_21.get(),S("buffer"))?,c.get(v_view_21.get(),S("byteOffset"))?,c.get(v_view_21.get(),S("byteLength"))?])?,c.load("m_drivers_sinowealth_520_hid",super::m_drivers_sinowealth_520_hid::init,"READ_SIGNATURE")?,D(1.0),c.load("m_drivers_sinowealth_520_hid",super::m_drivers_sinowealth_520_hid::init,"SIGNATURE_LENGTH")?])?);
if c.truth(B(!c.truth(c.method(c.load("m_drivers_sinowealth_520_hid",super::m_drivers_sinowealth_520_hid::init,"SIGNATURE_PREFIX")?,S("every"),&[c.func(v_callback_25,false,Some(this),&[v_signature_22])])?))){{

return Err(c.new_(c.global("Error"),&[S("This SinoWealth mouse did not identify as a supported model; nothing was changed.")])?);
}}
store(&v_model_23,c.get(c.val(v_signature_22),c.get(c.load("m_drivers_sinowealth_520_hid",super::m_drivers_sinowealth_520_hid::init,"SIGNATURE_PREFIX")?,S("length"))?)?);
store(&v_inner_24,U);
if c.truth(B(c.eq(v_model_23.get(),c.load("m_drivers_sinowealth_520_hid",super::m_drivers_sinowealth_520_hid::init,"AULA_SC380_PRO")?))){{

if c.truth(B(!c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_RECEIVER_ID")?))){{

return Err(c.new_(c.global("Error"),&[S("The AULA SC380 Pro is supported through its 2.4 GHz receiver only; nothing was changed.")])?);
}}
let _={store(&v_inner_24,c.new_(c.load("m_drivers_aula_hid",super::m_drivers_aula_hid::init,"AulaSc380ProHidClient")?,&[c.get(this,S("device"))?])?)};
let _={let obj=this;let key=S("identifiedBrand");c.set(obj,key,S("AULA"))?};
}}else{if c.truth(B(c.eq(v_model_23.get(),c.load("m_drivers_sinowealth_520_hid",super::m_drivers_sinowealth_520_hid::init,"LEOBOG_GM3")?))){{

let _={store(&v_inner_24,c.new_(c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"LeobogGm3HidClient")?,&[c.get(this,S("device"))?])?)};
let _={let obj=this;let key=S("identifiedBrand");c.set(obj,key,S("LEOBOG"))?};
}}else{if c.truth(B(c.eq(v_model_23.get(),c.load("m_drivers_sinowealth_520_hid",super::m_drivers_sinowealth_520_hid::init,"ROYAL_KLUDGE_M30")?))){{

let _={store(&v_inner_24,c.new_(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"RoyalKludgeM30HidClient")?,&[c.get(this,S("device"))?])?)};
let _={let obj=this;let key=S("identifiedBrand");c.set(obj,key,S("Royal Kludge"))?};
}}else{{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This SinoWealth mouse reported model 0x"),c.method({let left=v_model_23.get();if left.nil(){D(0.0)}else{left}},S("toString"),&[D(16.0)])?,S(", which OpenMouse does not know; nothing was changed.")])])?);
}}}}
{'v_loop_28: for elem in c.items(c.load("m_drivers_sinowealth_520_hid",super::m_drivers_sinowealth_520_hid::init,"DELEGATED")?)?{c.step()?;let v_method_29=Cell::new(U);store(&v_method_29,elem);'v_loop_28_next: {{
let v_fn_30=Cell::new(U);
store(&v_fn_30,c.get(v_inner_24.get(),v_method_29.get())?);
if c.truth(B(c.eq(S(c.typeof_(v_fn_30.get())),S("function")))){let _={let obj=this;let key=v_method_29.get();c.set(obj,key,c.method(v_fn_30.get(),S("bind"),&[v_inner_24.get()])?)?};}
}}}}
let _={let obj=this;let key=S("inner");c.set(obj,key,v_inner_24.get())?};
return Ok(v_inner_24.get());
}
Ok(U)
}
// Sinowealth520HidClient_fields @ 0
fn v_Sinowealth520HidClient_fields_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("inner");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("naming");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("identifiedBrand");c.set(obj,key,Null)?};
}
Ok(U)
}
