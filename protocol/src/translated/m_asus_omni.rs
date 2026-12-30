// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// asus/omni.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_asus_omni","command",c.func(v_command_1,false,None,&[]));
c.define("m_asus_omni","asusOmniPairedDevicesRequest",c.func(v_asusOmniPairedDevicesRequest_8,false,None,&[]));
c.define("m_asus_omni","asusOmniFirmwareRequest",c.func(v_asusOmniFirmwareRequest_9,false,None,&[]));
c.define("m_asus_omni","asusOmniPairingModeRequest",c.func(v_asusOmniPairingModeRequest_10,false,None,&[]));
c.define("m_asus_omni","asusOmniUnpairRequest",c.func(v_asusOmniUnpairRequest_12,false,None,&[]));
c.define("m_asus_omni","asusOmniRebootRequest",c.func(v_asusOmniRebootRequest_14,false,None,&[]));
c.define("m_asus_omni","asusOmniBoosterRequest",c.func(v_asusOmniBoosterRequest_16,false,None,&[]));
c.define("m_asus_omni","asusOmniDecodePairedDevices",c.func(v_asusOmniDecodePairedDevices_18,false,None,&[]));
c.define("m_asus_omni","asusOmniDeviceKind",c.func(v_asusOmniDeviceKind_25,false,None,&[]));
c.define("m_asus_omni","asusOmniDecodeFirmware",c.func(v_asusOmniDecodeFirmware_27,false,None,&[]));
c.define("m_asus_omni","ASUS_OMNI_PRODUCT_ID",D(6862.0));
c.define("m_asus_omni","ASUS_OMNI_USAGE_PAGE",D(65282.0));
c.define("m_asus_omni","ASUS_OMNI_REPORT_ID",D(1.0));
c.define("m_asus_omni","ASUS_OMNI_REPORT_SIZE",D(63.0));
c.define("m_asus_omni","KIND_BY_REPORT_ID",c.obj(&[(S("2"),S("keyboard")),
(S("3"),S("mouse"))]));
c.define("m_asus_omni","ASUS_OMNI_KEYBOARDS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(6789.0),S("ROG Azoth")]),c.list(&[D(6978.0),S("ROG Azoth Extreme")]),c.list(&[D(7409.0),S("ROG Azoth Extreme SE")]),c.list(&[D(6832.0),S("ROG Strix Scope II 96 Wireless")]),c.list(&[D(7034.0),S("ROG Strix Scope II 96 RX Wireless")]),c.list(&[D(6918.0),S("ROG Falchion RX Low Profile")])])])?);
Ok(U)
}
// command @ 37
fn v_command_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_2=Cell::new(U);
let v_sub_3=Cell::new(U);
let v_data_4=Cell::new(U);
store(&v_code_2,arg(args,0));
store(&v_sub_3,arg(args,1));
let v_v_5=arg(args,2);store(&v_data_4,if v_v_5.undef(){c.list(&[])}else{v_v_5});
{
let v_report_6=Cell::new(U);
store(&v_report_6,c.new_(c.global("Uint8Array"),&[c.load("m_asus_omni",super::m_asus_omni::init,"ASUS_OMNI_REPORT_SIZE")?])?);
let _=c.method(v_report_6.get(),S("set"),&[c.list(&{let mut v_v_7=Vec::new();v_v_7.push(v_code_2.get());v_v_7.push(v_sub_3.get());v_v_7.push(D(0.0));v_v_7.push(D(0.0));v_v_7.extend(c.items(v_data_4.get())?);v_v_7})])?;
return Ok(v_report_6.get());
}
Ok(U)
}
// asusOmniPairedDevicesRequest @ 42
fn v_asusOmniPairedDevicesRequest_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_asus_omni",super::m_asus_omni::init,"command")?,U,&[D(160.0),D(0.0)])?);
}
Ok(U)
}
// asusOmniFirmwareRequest @ 45
fn v_asusOmniFirmwareRequest_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_asus_omni",super::m_asus_omni::init,"command")?,U,&[D(161.0),D(1.0)])?);
}
Ok(U)
}
// asusOmniPairingModeRequest @ 48
fn v_asusOmniPairingModeRequest_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_11=Cell::new(U);
store(&v_enabled_11,arg(args,0));
{

return Ok(c.call(c.load("m_asus_omni",super::m_asus_omni::init,"command")?,U,&[D(162.0),D(0.0),c.list(&[{if c.truth(v_enabled_11.get()){D(1.0)}else{D(0.0)}}])])?);
}
Ok(U)
}
// asusOmniUnpairRequest @ 52
fn v_asusOmniUnpairRequest_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_13=Cell::new(U);
store(&v_productId_13,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_productId_13.get()])?));if !c.truth(left){B(c.cmp(v_productId_13.get(),D(0.0))<=0.0)}else{left}};if !c.truth(left){B(c.cmp(v_productId_13.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid ROG Omni device id: "),v_productId_13.get(),S("")])])?);
}}
return Ok(c.call(c.load("m_asus_omni",super::m_asus_omni::init,"command")?,U,&[D(162.0),D(1.0),c.list(&[D(5.0),D(11.0),D((c.int(v_productId_13.get())&c.int(D(255.0)))as f64),D((c.int(v_productId_13.get())>>(c.int(D(8.0))&31))as f64)])])?);
}
Ok(U)
}
// asusOmniRebootRequest @ 59
fn v_asusOmniRebootRequest_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_asus_omni",super::m_asus_omni::init,"command")?,U,&[D(176.0),D(0.0),c.list(&{let mut v_v_15=Vec::new();v_v_15.extend(c.items(c.method(c.new_(c.global("TextEncoder"),&[])?,S("encode"),&[S("reset")])?)?);v_v_15})])?);
}
Ok(U)
}
// asusOmniBoosterRequest @ 63
fn v_asusOmniBoosterRequest_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_report_17=Cell::new(U);
store(&v_report_17,c.new_(c.global("Uint8Array"),&[c.load("m_asus_omni",super::m_asus_omni::init,"ASUS_OMNI_REPORT_SIZE")?])?);
let _=c.method(v_report_17.get(),S("set"),&[c.list(&[D(125.0),D(32.0),D(2.0)])])?;
return Ok(v_report_17.get());
}
Ok(U)
}
// asusOmniDecodePairedDevices @ 68
fn v_asusOmniDecodePairedDevices_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_19=Cell::new(U);
store(&v_data_19,arg(args,0));
{
let v_count_20=Cell::new(U);
let v_slots_21=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_data_19.get(),S("length"))?,D(4.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_data_19.get(),D(0.0))?,D(160.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("ROG Omni pair list reply is malformed.")])?);
}}
store(&v_count_20,D((c.int(c.get(v_data_19.get(),D(2.0))?)|c.int(D((c.int(c.get(v_data_19.get(),D(3.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_slots_21,c.list(&[]));
{let v_i_23=Cell::new(U);store(&v_i_23,D(0.0));'v_loop_22: while c.truth({let left=B(c.cmp(v_i_23.get(),v_count_20.get())<0.0);if c.truth(left){B(c.cmp(c.add(D(8.0),D(c.num(v_i_23.get())*c.num(D(4.0)))),c.get(v_data_19.get(),S("length"))?)<=0.0)}else{left}}){c.step()?;'v_loop_22_next: {{
let v_offset_24=Cell::new(U);
store(&v_offset_24,c.add(D(4.0),D(c.num(v_i_23.get())*c.num(D(4.0)))));
let _=c.method(v_slots_21.get(),S("push"),&[c.obj(&[(S("productId"),D((c.int(c.get(v_data_19.get(),v_offset_24.get())?)|c.int(D((c.int(c.get(v_data_19.get(),c.add(v_offset_24.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("reportId"),c.get(v_data_19.get(),c.add(v_offset_24.get(),D(2.0)))?),
(S("notifyReportId"),c.get(v_data_19.get(),c.add(v_offset_24.get(),D(3.0)))?)])])?;
}}let _={let old=v_i_23.get();let new=c.add(old,D(1.0));store(&v_i_23,new);old};}}
return Ok(v_slots_21.get());
}
Ok(U)
}
// asusOmniDeviceKind @ 84
fn v_asusOmniDeviceKind_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_26=Cell::new(U);
store(&v_slot_26,arg(args,0));
{

return Ok({let left=c.get(c.load("m_asus_omni",super::m_asus_omni::init,"KIND_BY_REPORT_ID")?,c.get(v_slot_26.get(),S("reportId"))?)?;if left.nil(){S("unknown")}else{left}});
}
Ok(U)
}
// callback @ 92
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_31=Cell::new(U);
store(&v_value_31,arg(args,0));
Ok(c.method(c.method(v_value_31.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// asusOmniDecodeFirmware @ 88
fn v_asusOmniDecodeFirmware_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_28=Cell::new(U);
store(&v_data_28,arg(args,0));
{
let v_hex_29=Cell::new(U);
if c.truth({let left={let left=B(c.cmp(c.get(v_data_28.get(),S("length"))?,D(8.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_data_28.get(),D(0.0))?,D(161.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_data_28.get(),D(1.0))?,D(1.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("ROG Omni firmware reply is malformed.")])?);
}}
store(&v_hex_29,c.func(v_callback_30,false,Some(this),&[]));
return Ok(c.concat(&[S(""),c.method(c.get(v_data_28.get(),D(6.0))?,S("toString"),&[D(16.0)])?,S("."),c.call(v_hex_29.get(),U,&[c.get(v_data_28.get(),D(5.0))?])?,S("."),c.call(v_hex_29.get(),U,&[c.get(v_data_28.get(),D(4.0))?])?,S("")]));
}
Ok(U)
}
