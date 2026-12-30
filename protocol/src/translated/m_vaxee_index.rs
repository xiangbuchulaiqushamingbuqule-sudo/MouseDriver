// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// vaxee/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_vaxee_index","vaxeeRequest",c.func(v_vaxeeRequest_1,false,None,&[]));
c.define("m_vaxee_index","vaxeeBytes",c.func(v_vaxeeBytes_12,false,None,&[]));
c.define("m_vaxee_index","vaxeeReplyOffset",c.func(v_vaxeeReplyOffset_14,false,None,&[]));
c.define("m_vaxee_index","vaxeeReply",c.func(v_vaxeeReply_16,false,None,&[]));
c.define("m_vaxee_index","vaxeeReplyData",c.func(v_vaxeeReplyData_24,false,None,&[]));
c.define("m_vaxee_index","vaxeeDpi",c.func(v_vaxeeDpi_31,false,None,&[]));
c.define("m_vaxee_index","vaxeePollingRate",c.func(v_vaxeePollingRate_34,false,None,&[]));
c.define("m_vaxee_index","vaxeePollingCode",c.func(v_vaxeePollingCode_38,false,None,&[]));
c.define("m_vaxee_index","VAXEE_VENDOR_ID",D(12375.0));
c.define("m_vaxee_index","VAXEE_USAGE_PAGE",D(65285.0));
c.define("m_vaxee_index","VAXEE_USAGE",D(1.0));
c.define("m_vaxee_index","VAXEE_REPORT_ID",D(14.0));
c.define("m_vaxee_index","VAXEE_REPORT_SIZE",D(63.0));
c.define("m_vaxee_index","VAXEE_DPI_STAGE_COUNT",D(4.0));
c.define("m_vaxee_index","VAXEE_DPI_MIN",D(100.0));
c.define("m_vaxee_index","VAXEE_DPI_MAX",D(26000.0));
c.define("m_vaxee_index","VAXEE_DPI_STEP",D(50.0));
c.define("m_vaxee_index","VAXEE_PRODUCT_IDS",c.list(&[D(4097.0),D(4098.0),D(4099.0),D(4100.0),D(4101.0),D(4102.0),D(4103.0),D(4104.0),D(4105.0),D(4112.0),D(4113.0),D(4114.0),D(4115.0),D(5.0),D(8193.0),D(4116.0),D(8194.0),D(4117.0)]));
c.define("m_vaxee_index","VAXEE_MOUSE_NAMES",c.literal("{\"4099\":\"XE Wireless\",\"4100\":\"NP-01S Wireless\",\"4101\":\"AX Wireless\",\"4102\":\"NP-01 Wireless\",\"4103\":\"XE-S Wireless\",\"4104\":\"XE-S-L Wireless\",\"4105\":\"VAXEE x Ninjutso Sora\",\"4112\":\"E1 Wireless\",\"4113\":\"NP-01S V2 Wireless\",\"4114\":\"XE V2 Wireless\",\"4115\":\"NP-01S Ergo Wireless\",\"4116\":\"NP-01S V3 Wireless\",\"4117\":\"NP-01 Ergo Wireless\"}")?);
c.define("m_vaxee_index","VAXEE_RECEIVER_IDS",c.new_(c.global("Set"),&[c.list(&[D(5.0),D(4097.0),D(4098.0),D(8193.0),D(8194.0)])])?);
c.define("m_vaxee_index","VAXEE_COMMAND",c.obj(&[(S("firmware"),D(1.0)),
(S("dpiStage"),D(2.0)),
(S("dpiEnabled"),D(3.0)),
(S("dpiValue"),D(4.0)),
(S("debounce"),D(5.0)),
(S("polling"),D(7.0)),
(S("tracking"),D(8.0)),
(S("lod"),D(9.0)),
(S("mousePid"),D(10.0)),
(S("battery"),D(11.0)),
(S("charging"),D(16.0)),
(S("trajectory"),D(19.0)),
(S("profile"),D(20.0))]));
Ok(U)
}
// callback @ 41
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_8=caps[0];
let v_value_10=Cell::new(U);
let v_index_11=Cell::new(U);
store(&v_value_10,arg(args,0));
store(&v_index_11,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_10.get()])?));if !c.truth(left){B(c.cmp(v_value_10.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_10.get(),D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Invalid VAXEE payload byte.")])?);}
let _={let obj=c.val(v_bytes_8);let key=c.add(D(4.0),v_index_11.get());c.set(obj,key,v_value_10.get())?};
}
Ok(U)
}
// vaxeeRequest @ 33
fn v_vaxeeRequest_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_2=Cell::new(U);
let v_length_3=Cell::new(U);
let v_values_4=Cell::new(U);
let v_write_5=Cell::new(U);
store(&v_command_2,arg(args,0));
store(&v_length_3,arg(args,1));
let v_v_6=arg(args,2);store(&v_values_4,if v_v_6.undef(){c.list(&[])}else{v_v_6});
let v_v_7=arg(args,3);store(&v_write_5,if v_v_7.undef(){B(false)}else{v_v_7});
{
let v_bytes_8=c.slot(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_command_2.get()])?));if !c.truth(left){B(c.cmp(v_command_2.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_command_2.get(),D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Invalid VAXEE command.")])?);}
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_length_3.get()])?));if !c.truth(left){B(c.cmp(v_length_3.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_length_3.get(),D(c.num(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_REPORT_SIZE")?)-c.num(D(4.0))))>0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_values_4.get(),S("length"))?,v_length_3.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Invalid VAXEE payload length.")])?);
}}
c.assign(v_bytes_8,c.new_(c.global("Uint8Array"),&[c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_REPORT_SIZE")?])?);
let _=c.method(c.val(v_bytes_8),S("set"),&[c.list(&[D(165.0),v_command_2.get(),{if c.truth(v_write_5.get()){D(2.0)}else{D(1.0)}},v_length_3.get()])])?;
let _=c.method(v_values_4.get(),S("forEach"),&[c.func(v_callback_9,false,Some(this),&[v_bytes_8])])?;
return Ok(c.val(v_bytes_8));
}
Ok(U)
}
// vaxeeBytes @ 48
fn v_vaxeeBytes_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_source_13=Cell::new(U);
store(&v_source_13,arg(args,0));
{

return Ok({if c.truth(B(c.is_a(v_source_13.get(),c.global("Uint8Array")))){v_source_13.get()}else{c.new_(c.global("Uint8Array"),&[c.get(v_source_13.get(),S("buffer"))?,c.get(v_source_13.get(),S("byteOffset"))?,c.get(v_source_13.get(),S("byteLength"))?])?}});
}
Ok(U)
}
// vaxeeReplyOffset @ 57
fn v_vaxeeReplyOffset_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_15=Cell::new(U);
store(&v_bytes_15,arg(args,0));
{

return Ok({if c.truth(B(c.eq(c.get(v_bytes_15.get(),D(0.0))?,c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_REPORT_ID")?))){D(1.0)}else{D(0.0)}});
}
Ok(U)
}
// vaxeeReply @ 67
fn v_vaxeeReply_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_source_17=Cell::new(U);
let v_command_18=Cell::new(U);
let v_minimumDataLength_19=Cell::new(U);
store(&v_source_17,arg(args,0));
store(&v_command_18,arg(args,1));
store(&v_minimumDataLength_19,arg(args,2));
{
let v_bytes_20=Cell::new(U);
let v_offset_21=Cell::new(U);
let v_type_22=Cell::new(U);
store(&v_bytes_20,c.call(c.load("m_vaxee_index",super::m_vaxee_index::init,"vaxeeBytes")?,U,&[v_source_17.get()])?);
store(&v_offset_21,c.call(c.load("m_vaxee_index",super::m_vaxee_index::init,"vaxeeReplyOffset")?,U,&[v_bytes_20.get()])?);
if c.truth({let left=B(!c.eq(c.get(v_bytes_20.get(),v_offset_21.get())?,D(165.0)));if !c.truth(left){B(!c.eq(c.get(v_bytes_20.get(),c.add(v_offset_21.get(),D(1.0)))?,v_command_18.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid VAXEE reply for command 0x"),c.method(v_command_18.get(),S("toString"),&[D(16.0)])?,S(".")])])?);
}}
store(&v_type_22,c.get(v_bytes_20.get(),c.add(v_offset_21.get(),D(2.0)))?);
if c.truth(B(c.eq(v_type_22.get(),D(1.0)))){{
let v_length_23=Cell::new(U);
store(&v_length_23,{let left=c.get(v_bytes_20.get(),c.add(v_offset_21.get(),D(3.0)))?;if left.nil(){D(0.0)}else{left}});
if c.truth({let left=B(c.cmp(v_length_23.get(),v_minimumDataLength_19.get())<0.0);if !c.truth(left){B(c.cmp(c.get(v_bytes_20.get(),S("length"))?,c.add(c.add(v_offset_21.get(),D(4.0)),v_length_23.get()))<0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Truncated VAXEE reply payload.")])?);
}}
}}else{if c.truth(B(c.eq(v_type_22.get(),D(3.0)))){{

if c.truth(B(c.cmp(c.get(v_bytes_20.get(),S("length"))?,c.add(v_offset_21.get(),D(5.0)))<0.0)){return Err(c.new_(c.global("Error"),&[S("Truncated VAXEE reply payload.")])?);}
}}else{{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid VAXEE reply for command 0x"),c.method(v_command_18.get(),S("toString"),&[D(16.0)])?,S(".")])])?);
}}}
return Ok(v_bytes_20.get());
}
Ok(U)
}
// vaxeeReplyData @ 90
fn v_vaxeeReplyData_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_source_25=Cell::new(U);
let v_command_26=Cell::new(U);
let v_minimumDataLength_27=Cell::new(U);
store(&v_source_25,arg(args,0));
store(&v_command_26,arg(args,1));
store(&v_minimumDataLength_27,arg(args,2));
{
let v_bytes_28=Cell::new(U);
let v_offset_29=Cell::new(U);
let v_length_30=Cell::new(U);
store(&v_bytes_28,c.call(c.load("m_vaxee_index",super::m_vaxee_index::init,"vaxeeReply")?,U,&[v_source_25.get(),v_command_26.get(),v_minimumDataLength_27.get()])?);
store(&v_offset_29,c.call(c.load("m_vaxee_index",super::m_vaxee_index::init,"vaxeeReplyOffset")?,U,&[v_bytes_28.get()])?);
if c.truth(B(!c.eq(c.get(v_bytes_28.get(),c.add(v_offset_29.get(),D(2.0)))?,D(1.0)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("VAXEE command 0x"),c.method(v_command_26.get(),S("toString"),&[D(16.0)])?,S(" did not return a read reply.")])])?);
}}
store(&v_length_30,c.get(v_bytes_28.get(),c.add(v_offset_29.get(),D(3.0)))?);
return Ok(c.method(v_bytes_28.get(),S("subarray"),&[c.add(v_offset_29.get(),D(4.0)),c.add(c.add(v_offset_29.get(),D(4.0)),v_length_30.get())])?);
}
Ok(U)
}
// vaxeeDpi @ 99
fn v_vaxeeDpi_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_32=Cell::new(U);
store(&v_reply_32,arg(args,0));
{
let v_data_33=Cell::new(U);
store(&v_data_33,c.call(c.load("m_vaxee_index",super::m_vaxee_index::init,"vaxeeReplyData")?,U,&[v_reply_32.get(),c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("dpiValue"))?,D(3.0)])?);
return Ok(D((c.int(c.get(v_data_33.get(),D(1.0))?)|c.int(D((c.int(c.get(v_data_33.get(),D(2.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
}
Ok(U)
}
// vaxeePollingRate @ 103
fn v_vaxeePollingRate_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_35=Cell::new(U);
store(&v_code_35,arg(args,0));
{
let v_rates_36=Cell::new(U);
let v_rate_37=Cell::new(U);
store(&v_rates_36,c.list(&[D(0.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
store(&v_rate_37,c.get(v_rates_36.get(),v_code_35.get())?);
if c.truth(B(!c.truth(v_rate_37.get()))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported VAXEE polling code "),v_code_35.get(),S(".")])])?);}
return Ok(v_rate_37.get());
}
Ok(U)
}
// vaxeePollingCode @ 110
fn v_vaxeePollingCode_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_39=Cell::new(U);
store(&v_rate_39,arg(args,0));
{
let v_codes_40=Cell::new(U);
let v_code_41=Cell::new(U);
store(&v_codes_40,c.obj(&[(S("500"),D(1.0)),
(S("1000"),D(2.0)),
(S("2000"),D(3.0)),
(S("4000"),D(4.0)),
(S("8000"),D(5.0))]));
store(&v_code_41,c.get(v_codes_40.get(),v_rate_39.get())?);
if c.truth(B(!c.truth(v_code_41.get()))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported VAXEE polling rate "),v_rate_39.get(),S(".")])])?);}
return Ok(v_code_41.get());
}
Ok(U)
}
