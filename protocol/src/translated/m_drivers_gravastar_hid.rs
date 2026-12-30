// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/gravastar/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_gravastar_hid","GRAVASTAR_VENDOR_ID",D(13652.0));
c.define("m_drivers_gravastar_hid","PAW3950_MIDS",c.new_(c.global("Set"),&[c.list(&[D(3.0),D(4.0),D(5.0)])])?);
c.define("m_drivers_gravastar_hid","SLEEP_UNITS",c.list(&[D(1.0),D(3.0),D(6.0),D(12.0),D(18.0),D(30.0),D(60.0),D(90.0)]));
c.define("m_drivers_gravastar_hid","GravaStarHidClient",{let class=c.class("GravaStarHidClient",c.load("m_drivers_pulsar_pulsar_hid",super::m_drivers_pulsar_pulsar_hid::init,"PulsarHidClient")?,U,U,&[(true,false,"isSupported",c.func(v_GravaStarHidClient_isSupported_1,false,None,&[])),
(false,false,"readStatus",c.func(v_GravaStarHidClient_readStatus_3,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_GravaStarHidClient_getDpiOptions_6,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_GravaStarHidClient_getSleepOptions_13,false,None,&[])),
(false,false,"setSleepTimeout",c.func(v_GravaStarHidClient_setSleepTimeout_16,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_GravaStarHidClient_setLiftOffDistance_19,true,None,&[])),
(false,false,"encodeDpi",c.func(v_GravaStarHidClient_encodeDpi_21,false,None,&[])),
(false,false,"decodeDpi",c.func(v_GravaStarHidClient_decodeDpi_23,false,None,&[])),
(false,false,"liftOffDistances",c.func(v_GravaStarHidClient_liftOffDistances_25,false,None,&[])),
(false,false,"hasPaw3950",c.func(v_GravaStarHidClient_hasPaw3950_26,false,None,&[]))]);class});
Ok(U)
}
// GravaStarHidClient_isSupported @ 16
fn v_GravaStarHidClient_isSupported_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_2.get(),S("vendorId"))?,c.load("m_drivers_gravastar_hid",super::m_drivers_gravastar_hid::init,"GRAVASTAR_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_drivers_gravastar_products",super::m_drivers_gravastar_products::init,"GRAVASTAR_PRODUCT_IDS")?,S("has"),&[c.get(v_device_2.get(),S("productId"))?])?}else{left}};if c.truth(left){c.method(c.load("m_drivers_pulsar_pulsar_hid",super::m_drivers_pulsar_pulsar_hid::init,"PulsarHidClient")?,S("hasConfigCollection"),&[v_device_2.get()])?}else{left}});
}
Ok(U)
}
// GravaStarHidClient_readStatus @ 21
fn v_GravaStarHidClient_readStatus_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_status_4=Cell::new(U);
store(&v_status_4,c.wait(c.call(c.super_get(c.load("m_drivers_gravastar_hid",super::m_drivers_gravastar_hid::init,"GravaStarHidClient")?,this,S("readStatus"))?,this,&[])?)?);
return Ok({let v_obj_5=c.obj(&[]);c.copy(v_obj_5,v_status_4.get())?;
c.set(v_obj_5,S("brand"),S("GravaStar"))?;
c.set(v_obj_5,S("name"),{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("GravaStar Mouse")}else{left}})?;
c.set(v_obj_5,S("sleepTimeout"),{if c.truth(B(c.loose(c.get(v_status_4.get(),S("sleepTimeout"))?,Null))){Null}else{D(c.num(c.get(v_status_4.get(),S("sleepTimeout"))?)*c.num(D(10.0)))}})?;
c.set(v_obj_5,S("supportedLiftOffDistances"),c.method(this,S("liftOffDistances"),&[])?)?;
c.set(v_obj_5,S("dongleLedEnabled"),Null)?;v_obj_5});
}
Ok(U)
}
// GravaStarHidClient_getDpiOptions @ 33
fn v_GravaStarHidClient_getDpiOptions_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_paw3950_7=Cell::new(U);
let v_options_8=Cell::new(U);
store(&v_paw3950_7,c.method(this,S("hasPaw3950"),&[])?);
store(&v_options_8,c.list(&[]));
{let v_dpi_10=Cell::new(U);store(&v_dpi_10,D(50.0));'v_loop_9: while c.truth(B(c.cmp(v_dpi_10.get(),{if c.truth(v_paw3950_7.get()){D(30000.0)}else{D(26000.0)}})<=0.0)){c.step()?;'v_loop_9_next: {let _=c.method(v_options_8.get(),S("push"),&[v_dpi_10.get()])?;}let _={let old=v_dpi_10.get();let new=c.add(old,D(50.0));store(&v_dpi_10,new);new};}}
if c.truth(v_paw3950_7.get()){{let v_dpi_12=Cell::new(U);store(&v_dpi_12,D(30100.0));'v_loop_11: while c.truth(B(c.cmp(v_dpi_12.get(),D(32000.0))<=0.0)){c.step()?;'v_loop_11_next: {let _=c.method(v_options_8.get(),S("push"),&[v_dpi_12.get()])?;}let _={let old=v_dpi_12.get();let new=c.add(old,D(100.0));store(&v_dpi_12,new);new};}}}
return Ok(v_options_8.get());
}
Ok(U)
}
// callback @ 44
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_units_15=Cell::new(U);
store(&v_units_15,arg(args,0));
Ok(D(c.num(v_units_15.get())*c.num(D(10.0))))
}
// GravaStarHidClient_getSleepOptions @ 43
fn v_GravaStarHidClient_getSleepOptions_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_drivers_gravastar_hid",super::m_drivers_gravastar_hid::init,"SLEEP_UNITS")?,S("map"),&[c.func(v_callback_14,false,Some(this),&[])])?);
}
Ok(U)
}
// GravaStarHidClient_setSleepTimeout @ 46
fn v_GravaStarHidClient_setSleepTimeout_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_17=Cell::new(U);
store(&v_seconds_17,arg(args,0));
{
let v_units_18=Cell::new(U);
store(&v_units_18,D(c.num(v_seconds_17.get())/c.num(D(10.0))));
if c.truth(B(!c.truth(c.method(c.load("m_drivers_gravastar_hid",super::m_drivers_gravastar_hid::init,"SLEEP_UNITS")?,S("includes"),&[v_units_18.get()])?))){return Err(c.new_(c.global("Error"),&[S("Unsupported GravaStar sleep timeout.")])?);}
return Ok(D(c.num(c.wait(c.method(this,S("setVerifiedByte"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("sleepTime"))?,v_units_18.get(),S("sleep timeout")])?)?)*c.num(D(10.0))));
}
Ok(U)
}
// GravaStarHidClient_setLiftOffDistance @ 54
fn v_GravaStarHidClient_setLiftOffDistance_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_liftOffDistance_20=Cell::new(U);
store(&v_liftOffDistance_20,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.method(this,S("liftOffDistances"),&[])?,S("includes"),&[v_liftOffDistance_20.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_liftOffDistance_20.get(),S(" lift-off distance is not available on this sensor.")])])?);
}}
return Ok(c.wait(c.call(c.super_get(c.load("m_drivers_gravastar_hid",super::m_drivers_gravastar_hid::init,"GravaStarHidClient")?,this,S("setLiftOffDistance"))?,this,&[v_liftOffDistance_20.get()])?)?);
}
Ok(U)
}
// GravaStarHidClient_encodeDpi @ 60
fn v_GravaStarHidClient_encodeDpi_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_22=Cell::new(U);
store(&v_dpi_22,arg(args,0));
{

return Ok(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionEncodeDpi")?,U,&[v_dpi_22.get()])?);
}
Ok(U)
}
// GravaStarHidClient_decodeDpi @ 63
fn v_GravaStarHidClient_decodeDpi_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_24=Cell::new(U);
store(&v_data_24,arg(args,0));
{

return Ok(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeDpi")?,U,&[v_data_24.get()])?);
}
Ok(U)
}
// GravaStarHidClient_liftOffDistances @ 67
fn v_GravaStarHidClient_liftOffDistances_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.method(this,S("hasPaw3950"),&[])?){c.list(&[S("Low"),S("Medium"),S("High")])}else{c.list(&[S("Medium"),S("High")])}});
}
Ok(U)
}
// GravaStarHidClient_hasPaw3950 @ 70
fn v_GravaStarHidClient_hasPaw3950_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_drivers_gravastar_hid",super::m_drivers_gravastar_hid::init,"PAW3950_MIDS")?,S("has"),&[{let left='v_opt_27: {c.get({let optional=c.get(this,S("deviceInfo"))?;if optional.nil(){break 'v_opt_27 U;}optional},S("mid"))?};if left.nil(){D(0.0)}else{left}}])?);
}
Ok(U)
}
