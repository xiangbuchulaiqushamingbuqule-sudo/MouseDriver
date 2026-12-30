// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/fantech/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_fantech_hid","rejectionMessage",c.func(v_rejectionMessage_1,false,None,&[]));
c.define("m_drivers_fantech_hid","CMD",c.literal("{\"GET_ALL_PARAMS\":159,\"GET_DPI\":144,\"SET_DPI\":16,\"GET_REPORT_RATE\":131,\"SET_REPORT_RATE\":8,\"GET_DEBOUNCE\":132,\"SET_DEBOUNCE\":4,\"SET_PROFILE\":2}")?);
c.define("m_drivers_fantech_hid","REPORT_RATE_ENCODE",c.obj(&[(S("8000"),D(0.0)),
(S("4000"),D(1.0)),
(S("2000"),D(2.0)),
(S("1000"),D(3.0)),
(S("500"),D(4.0)),
(S("125"),D(5.0))]));
c.define("m_drivers_fantech_hid","REPORT_RATE_DECODE",c.method(c.global("Object"),S("fromEntries"),&[c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"REPORT_RATE_ENCODE")?])?,S("map"),&[c.func(v_callback_3,false,Some(this),&[])])?])?);
c.define("m_drivers_fantech_hid","FANTECH_REPORT_ID",D(0.0));
c.define("m_drivers_fantech_hid","FANTECH_REPORT_SIZE",D(64.0));
c.define("m_drivers_fantech_hid","FANTECH_MAX_DPI_SLOTS",D(8.0));
c.define("m_drivers_fantech_hid","DPI_X_OFFSET",D(8.0));
c.define("m_drivers_fantech_hid","DPI_Y_OFFSET",c.add(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"DPI_X_OFFSET")?,D(c.num(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"FANTECH_MAX_DPI_SLOTS")?)*c.num(D(2.0)))));
c.define("m_drivers_fantech_hid","DPI_END",c.add(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"DPI_Y_OFFSET")?,D(c.num(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"FANTECH_MAX_DPI_SLOTS")?)*c.num(D(2.0)))));
c.define("m_drivers_fantech_hid","FantechHidClient",{let class=c.class("FantechHidClient",U,c.func(v_FantechHidClient_fields_83,false,None,&[]),c.func(v_FantechHidClient_constructor_7,false,None,&[]),&[(true,false,"isSupported",c.func(v_FantechHidClient_isSupported_9,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_FantechHidClient_supportedPollingRates_16,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_FantechHidClient_getDpiOptions_20,false,None,&[])),
(false,false,"open",c.func(v_FantechHidClient_open_21,true,None,&[])),
(false,false,"close",c.func(v_FantechHidClient_close_22,true,None,&[])),
(false,false,"sendCommand",c.func(v_FantechHidClient_sendCommand_23,true,None,&[])),
(false,false,"sendQuery",c.func(v_FantechHidClient_sendQuery_30,true,None,&[])),
(false,false,"readResponse",c.func(v_FantechHidClient_readResponse_38,true,None,&[])),
(false,false,"getDpi",c.func(v_FantechHidClient_getDpi_40,true,None,&[])),
(false,false,"setDpiForSlot",c.func(v_FantechHidClient_setDpiForSlot_48,true,None,&[])),
(false,false,"getReportRate",c.func(v_FantechHidClient_getReportRate_57,true,None,&[])),
(false,false,"setReportRate",c.func(v_FantechHidClient_setReportRate_63,true,None,&[])),
(false,false,"readStatus",c.func(v_FantechHidClient_readStatus_67,true,None,&[])),
(false,false,"setDpi",c.func(v_FantechHidClient_setDpi_76,true,None,&[])),
(false,false,"setPollingRate",c.func(v_FantechHidClient_setPollingRate_81,true,None,&[]))]);class});
Ok(U)
}
// rejectionMessage @ 45
fn v_rejectionMessage_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_result_2=Cell::new(U);
store(&v_result_2,arg(args,0));
{

return Ok({if c.truth(B(c.is_a(c.get(v_result_2.get(),S("reason"))?,c.global("Error")))){c.get(c.get(v_result_2.get(),S("reason"))?,S("message"))?}else{c.call(c.global("String"),U,&[c.get(v_result_2.get(),S("reason"))?])?}});
}
Ok(U)
}
// callback @ 34
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_k_4=Cell::new(U);
let v_v_5=Cell::new(U);
let v_v_6=arg(args,0);store(&v_k_4,c.get(v_v_6,D(0.0))?);store(&v_v_5,c.get(v_v_6,D(1.0))?);
Ok(c.list(&[v_v_5.get(),c.call(c.global("Number"),U,&[v_k_4.get()])?]))
}
// FantechHidClient_constructor @ 81
fn v_FantechHidClient_constructor_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_8=Cell::new(U);
store(&v_device_8,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_8.get())?};
}
Ok(U)
}
// callback @ 96
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hasVendorConfig_11=caps[0];
let v_collection_15=Cell::new(U);
store(&v_collection_15,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_15.get(),S("usagePage"))?,D(65535.0)));if c.truth(left){B(c.eq(c.get(v_collection_15.get(),S("usage"))?,D(2.0)))}else{left}};if !c.truth(left){c.call(c.val(v_hasVendorConfig_11),U,&[c.get(v_collection_15.get(),S("children"))?])?}else{left}})
}
// callback @ 96
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hasVendorConfig_11=caps[0];
let v_collections_13=Cell::new(U);
store(&v_collections_13,arg(args,0));
Ok(c.method(v_collections_13.get(),S("some"),&[c.func(v_callback_14,false,Some(this),&[v_hasVendorConfig_11])])?)
}
// FantechHidClient_isSupported @ 84
fn v_FantechHidClient_isSupported_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_10=Cell::new(U);
store(&v_device_10,arg(args,0));
{
let v_hasVendorConfig_11=c.slot(U);
if c.truth(B(!c.eq(c.get(v_device_10.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("fantech"))?))){return Ok(B(false));}
if c.truth({let left=c.method(c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_PRODUCTS")?,S("has"),&[c.get(v_device_10.get(),S("productId"))?])?;if !c.truth(left){c.method(c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_RY6601_PRODUCTS")?,S("has"),&[c.get(v_device_10.get(),S("productId"))?])?}else{left}}){{

return Ok(B(false));
}}
c.assign(v_hasVendorConfig_11,c.func(v_callback_12,false,Some(this),&[v_hasVendorConfig_11]));
return Ok(c.call(c.val(v_hasVendorConfig_11),U,&[c.get(v_device_10.get(),S("collections"))?])?);
}
Ok(U)
}
// callback @ 109
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_18=Cell::new(U);
let v_b_19=Cell::new(U);
store(&v_a_18,arg(args,0));
store(&v_b_19,arg(args,1));
Ok(D(c.num(v_a_18.get())-c.num(v_b_19.get())))
}
// FantechHidClient_supportedPollingRates @ 106
fn v_FantechHidClient_supportedPollingRates_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"REPORT_RATE_ENCODE")?])?,S("map"),&[c.global("Number")])?,S("sort"),&[c.func(v_callback_17,false,Some(this),&[])])?);
}
Ok(U)
}
// FantechHidClient_getDpiOptions @ 111
fn v_FantechHidClient_getDpiOptions_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[D(400.0),D(800.0),D(1200.0),D(1600.0),D(2000.0),D(2400.0),D(3200.0),D(4000.0),D(4800.0),D(5600.0),D(6400.0),D(8000.0),D(10000.0),D(12000.0),D(16000.0),D(20000.0),D(26000.0),D(30000.0)]));
}
Ok(U)
}
// FantechHidClient_open @ 117
fn v_FantechHidClient_open_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// FantechHidClient_close @ 121
fn v_FantechHidClient_close_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 135
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("readResponse"),&[])?);
}
Ok(U)
}
// FantechHidClient_sendCommand @ 129
fn v_FantechHidClient_sendCommand_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cmd_24=Cell::new(U);
let v_payload_25=Cell::new(U);
store(&v_cmd_24,arg(args,0));
store(&v_payload_25,c.list(args.get(1..).unwrap_or_default()));
{
let v_buf_26=Cell::new(U);
store(&v_buf_26,c.new_(c.global("Uint8Array"),&[c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"FANTECH_REPORT_SIZE")?])?);
let _={let obj=v_buf_26.get();let key=D(0.0);c.set(obj,key,v_cmd_24.get())?};
{let v_i_28=Cell::new(U);store(&v_i_28,D(0.0));'v_loop_27: while c.truth({let left=B(c.cmp(v_i_28.get(),c.get(v_payload_25.get(),S("length"))?)<0.0);if c.truth(left){B(c.cmp(c.add(v_i_28.get(),D(1.0)),c.get(v_buf_26.get(),S("length"))?)<0.0)}else{left}}){c.step()?;'v_loop_27_next: {{

let _={let obj=v_buf_26.get();let key=c.add(v_i_28.get(),D(1.0));c.set(obj,key,c.get(v_payload_25.get(),v_i_28.get())?)?};
}}let _={let old=v_i_28.get();let new=c.add(old,D(1.0));store(&v_i_28,new);old};}}
return Ok(c.method(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"FANTECH_REPORT_ID")?,v_buf_26.get()])?,S("then"),&[c.func(v_callback_29,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 151
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_36=Cell::new(U);
store(&v_byte_36,arg(args,0));
Ok(B(c.eq(v_byte_36.get(),D(0.0))))
}
// callback @ 147
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cmd_31=caps[0];
let v_resp_34=Cell::new(U);
store(&v_resp_34,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_resp_34.get(),S("length"))?,c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"FANTECH_REPORT_SIZE")?)<0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Fantech command "),c.val(v_cmd_31),S(" returned "),c.get(v_resp_34.get(),S("length"))?,S(" bytes, expected "),c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"FANTECH_REPORT_SIZE")?,S(".")])])?);
}}
if c.truth(c.method(v_resp_34.get(),S("every"),&[c.func(v_callback_35,false,Some(this),&[])])?){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Fantech command "),c.val(v_cmd_31),S(" was not answered (all-zero response); this device does not speak the Family B protocol.")])])?);
}}
return Ok(v_resp_34.get());
}
Ok(U)
}
// FantechHidClient_sendQuery @ 146
fn v_FantechHidClient_sendQuery_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cmd_31=c.slot(U);
let v_payload_32=Cell::new(U);
c.assign(v_cmd_31,arg(args,0));
store(&v_payload_32,c.list(args.get(1..).unwrap_or_default()));
{

return Ok(c.method(c.method(this,S("sendCommand"),&{let mut v_v_37=Vec::new();v_v_37.push(c.val(v_cmd_31));v_v_37.extend(c.items(v_payload_32.get())?);v_v_37})?,S("then"),&[c.func(v_callback_33,true,Some(this),&[v_cmd_31])])?);
}
Ok(U)
}
// FantechHidClient_readResponse @ 158
fn v_FantechHidClient_readResponse_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_view_39=Cell::new(U);
store(&v_view_39,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"FANTECH_REPORT_ID")?])?)?);
return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_39.get(),S("buffer"))?,S("slice"),&[c.get(v_view_39.get(),S("byteOffset"))?,c.add(c.get(v_view_39.get(),S("byteOffset"))?,c.get(v_view_39.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// callback @ 172
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resp_43=Cell::new(U);
store(&v_resp_43,arg(args,0));
{
let v_slot_44=Cell::new(U);
let v_numSlots_45=Cell::new(U);
let v_dpiX_46=Cell::new(U);
let v_dpiY_47=Cell::new(U);
store(&v_slot_44,{if c.truth(B(c.cmp(c.get(v_resp_43.get(),D(2.0))?,c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"FANTECH_MAX_DPI_SLOTS")?)>=0.0)){D(0.0)}else{c.get(v_resp_43.get(),D(2.0))?}});
store(&v_numSlots_45,{let left=c.get(v_resp_43.get(),D(3.0))?;if !c.truth(left){D(1.0)}else{left}});
store(&v_dpiX_46,D((c.int(c.get(v_resp_43.get(),c.add(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"DPI_X_OFFSET")?,D(c.num(v_slot_44.get())*c.num(D(2.0)))))?)|c.int(D((c.int(c.get(v_resp_43.get(),c.add(c.add(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"DPI_X_OFFSET")?,D(1.0)),D(c.num(v_slot_44.get())*c.num(D(2.0)))))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_dpiY_47,D((c.int(c.get(v_resp_43.get(),c.add(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"DPI_Y_OFFSET")?,D(c.num(v_slot_44.get())*c.num(D(2.0)))))?)|c.int(D((c.int(c.get(v_resp_43.get(),c.add(c.add(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"DPI_Y_OFFSET")?,D(1.0)),D(c.num(v_slot_44.get())*c.num(D(2.0)))))?)<<(c.int(D(8.0))&31))as f64)))as f64));
if c.truth(B(!c.truth(v_dpiX_46.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Fantech GET_DPI answered, but slot "),v_slot_44.get(),S(" carries no DPI value.")])])?);
}}
return Ok(c.obj(&[(S("dpiX"),v_dpiX_46.get()),
(S("dpiY"),{let left=v_dpiY_47.get();if !c.truth(left){v_dpiX_46.get()}else{left}}),
(S("slot"),v_slot_44.get()),
(S("numSlots"),v_numSlots_45.get())]));
}
Ok(U)
}
// callback @ 171
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.method(this,S("sendQuery"),&[c.get(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"CMD")?,S("GET_DPI"))?,c.get(this,S("currentProfile"))?])?,S("then"),&[c.func(v_callback_42,true,Some(this),&[])])?);
}
Ok(U)
}
// FantechHidClient_getDpi @ 170
fn v_FantechHidClient_getDpi_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.method(this,S("open"),&[])?,S("then"),&[c.func(v_callback_41,false,Some(this),&[])])?);
}
Ok(U)
}
// FantechHidClient_setDpiForSlot @ 190
fn v_FantechHidClient_setDpiForSlot_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpiX_49=Cell::new(U);
let v_dpiY_50=Cell::new(U);
let v_slot_51=Cell::new(U);
store(&v_dpiX_49,arg(args,0));
store(&v_dpiY_50,arg(args,1));
let v_v_52=arg(args,2);store(&v_slot_51,if v_v_52.undef(){D(0.0)}else{v_v_52});
{
let v_readResp_53=Cell::new(U);
let v_numSlots_54=Cell::new(U);
let v_target_55=Cell::new(U);
let v_buf_56=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_readResp_53,c.wait(c.method(this,S("sendQuery"),&[c.get(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"CMD")?,S("GET_DPI"))?,c.get(this,S("currentProfile"))?])?)?);
store(&v_numSlots_54,{let left=c.get(v_readResp_53.get(),D(3.0))?;if !c.truth(left){D(1.0)}else{left}});
store(&v_target_55,{if c.truth(B(c.cmp(v_slot_51.get(),c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"FANTECH_MAX_DPI_SLOTS")?)>=0.0)){D(0.0)}else{v_slot_51.get()}});
store(&v_buf_56,c.new_(c.global("Uint8Array"),&[c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"FANTECH_REPORT_SIZE")?])?);
let _={let obj=v_buf_56.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"CMD")?,S("SET_DPI"))?)?};
let _={let obj=v_buf_56.get();let key=D(1.0);c.set(obj,key,c.get(this,S("currentProfile"))?)?};
let _={let obj=v_buf_56.get();let key=D(2.0);c.set(obj,key,v_target_55.get())?};
let _={let obj=v_buf_56.get();let key=D(3.0);c.set(obj,key,v_numSlots_54.get())?};
let _=c.method(v_buf_56.get(),S("set"),&[c.method(v_readResp_53.get(),S("subarray"),&[c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"DPI_X_OFFSET")?,c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"DPI_END")?])?,c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"DPI_X_OFFSET")?])?;
let _={let obj=v_buf_56.get();let key=c.add(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"DPI_X_OFFSET")?,D(c.num(v_target_55.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(v_dpiX_49.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_buf_56.get();let key=c.add(c.add(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"DPI_X_OFFSET")?,D(1.0)),D(c.num(v_target_55.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(D((c.int(v_dpiX_49.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_buf_56.get();let key=c.add(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"DPI_Y_OFFSET")?,D(c.num(v_target_55.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(v_dpiY_50.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_buf_56.get();let key=c.add(c.add(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"DPI_Y_OFFSET")?,D(1.0)),D(c.num(v_target_55.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(D((c.int(v_dpiY_50.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"FANTECH_REPORT_ID")?,v_buf_56.get()])?)?;
return Ok(v_dpiX_49.get());
}
Ok(U)
}
// callback @ 221
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resp_60=Cell::new(U);
store(&v_resp_60,arg(args,0));
{
let v_code_61=Cell::new(U);
let v_hz_62=Cell::new(U);
store(&v_code_61,c.get(v_resp_60.get(),D(2.0))?);
store(&v_hz_62,c.get(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"REPORT_RATE_DECODE")?,v_code_61.get())?);
if c.truth(B(c.eq(v_hz_62.get(),U))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Fantech GET_REPORT_RATE returned unknown rate code "),v_code_61.get(),S(".")])])?);
}}
return Ok(v_hz_62.get());
}
Ok(U)
}
// callback @ 220
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.method(this,S("sendQuery"),&[c.get(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"CMD")?,S("GET_REPORT_RATE"))?])?,S("then"),&[c.func(v_callback_59,true,Some(this),&[])])?);
}
Ok(U)
}
// FantechHidClient_getReportRate @ 219
fn v_FantechHidClient_getReportRate_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.method(this,S("open"),&[])?,S("then"),&[c.func(v_callback_58,false,Some(this),&[])])?);
}
Ok(U)
}
// FantechHidClient_setReportRate @ 232
fn v_FantechHidClient_setReportRate_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_64=Cell::new(U);
store(&v_hz_64,arg(args,0));
{
let v_code_65=Cell::new(U);
let v_buf_66=Cell::new(U);
if c.truth(B(!c.truth(B(c.has(v_hz_64.get(),c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"REPORT_RATE_ENCODE")?))))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported rate "),v_hz_64.get(),S(" Hz. Supported: "),c.method(c.get(this,S("supportedPollingRates"))?,S("join"),&[S(", ")])?,S("")])])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_code_65,c.get(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"REPORT_RATE_ENCODE")?,v_hz_64.get())?);
store(&v_buf_66,c.new_(c.global("Uint8Array"),&[c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"FANTECH_REPORT_SIZE")?])?);
let _={let obj=v_buf_66.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"CMD")?,S("SET_REPORT_RATE"))?)?};
let _={let obj=v_buf_66.get();let key=D(1.0);c.set(obj,key,v_code_65.get())?};
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"FANTECH_REPORT_ID")?,v_buf_66.get()])?)?;
return Ok(v_hz_64.get());
}
Ok(U)
}
// FantechHidClient_readStatus @ 247
fn v_FantechHidClient_readStatus_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_dpiResult_68=Cell::new(U);
let v_pollRate_69=Cell::new(U);
let v_dpiData_70=Cell::new(U);
let v_pollRateVal_71=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let v_v_72=c.wait(c.method(c.global("Promise"),S("allSettled"),&[c.list(&[c.method(this,S("getDpi"),&[])?,c.method(this,S("getReportRate"),&[])?])])?)?;store(&v_dpiResult_68,c.get(v_v_72,D(0.0))?);store(&v_pollRate_69,c.get(v_v_72,D(1.0))?);
if c.truth({let left=B(c.eq(c.get(v_dpiResult_68.get(),S("status"))?,S("rejected")));if c.truth(left){B(c.eq(c.get(v_pollRate_69.get(),S("status"))?,S("rejected")))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Fantech control interface did not answer. "),c.call(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"rejectionMessage")?,U,&[v_dpiResult_68.get()])?,S(" "),c.call(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"rejectionMessage")?,U,&[v_pollRate_69.get()])?,S("")])])?);
}}
store(&v_dpiData_70,{if c.truth(B(c.eq(c.get(v_dpiResult_68.get(),S("status"))?,S("fulfilled")))){c.get(v_dpiResult_68.get(),S("value"))?}else{Null}});
store(&v_pollRateVal_71,{if c.truth(B(c.eq(c.get(v_pollRate_69.get(),S("status"))?,S("fulfilled")))){c.get(v_pollRate_69.get(),S("value"))?}else{D(1000.0)}});
return Ok(c.obj(&[(S("brand"),S("Fantech")),
(S("name"),{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("Fantech Mouse")}else{left}}),
(S("ui"),c.obj(&[(S("family"),S("fantech")),
(S("settingsReady"),B(!c.eq(v_dpiData_70.get(),Null))),
(S("hideLodLow"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("defaultDisplayName"),{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("Fantech Mouse")}else{left}})])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),{let left='v_opt_73: {c.get({let optional=v_dpiData_70.get();if optional.nil(){break 'v_opt_73 U;}optional},S("dpiX"))?};if left.nil(){D(1600.0)}else{left}}),
(S("dpiY"),{let left={let left='v_opt_74: {c.get({let optional=v_dpiData_70.get();if optional.nil(){break 'v_opt_74 U;}optional},S("dpiY"))?};if left.nil(){'v_opt_75: {c.get({let optional=v_dpiData_70.get();if optional.nil(){break 'v_opt_75 U;}optional},S("dpiX"))?}}else{left}};if left.nil(){D(1600.0)}else{left}}),
(S("pollingRateHz"),v_pollRateVal_71.get()),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),c.get(this,S("currentProfile"))?),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// FantechHidClient_setDpi @ 288
fn v_FantechHidClient_setDpi_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_77=Cell::new(U);
let v_dpiY_78=Cell::new(U);
store(&v_dpi_77,arg(args,0));
let v_v_79=arg(args,1);store(&v_dpiY_78,if v_v_79.undef(){v_dpi_77.get()}else{v_v_79});
{
let v_current_80=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_current_80,c.wait(c.method(this,S("getDpi"),&[])?)?);
let _=c.wait(c.method(this,S("setDpiForSlot"),&[v_dpi_77.get(),v_dpiY_78.get(),c.get(v_current_80.get(),S("slot"))?])?)?;
return Ok(v_dpi_77.get());
}
Ok(U)
}
// FantechHidClient_setPollingRate @ 294
fn v_FantechHidClient_setPollingRate_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_82=Cell::new(U);
store(&v_rate_82,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.get(this,S("supportedPollingRates"))?,S("includes"),&[v_rate_82.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Fantech supports "),c.method(c.get(this,S("supportedPollingRates"))?,S("join"),&[S(", ")])?,S(" Hz.")])])?);
}}
let _=c.wait(c.method(this,S("setReportRate"),&[v_rate_82.get()])?)?;
return Ok(v_rate_82.get());
}
Ok(U)
}
// FantechHidClient_fields @ 0
fn v_FantechHidClient_fields_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("currentProfile");c.set(obj,key,D(0.0))?};
}
Ok(U)
}
