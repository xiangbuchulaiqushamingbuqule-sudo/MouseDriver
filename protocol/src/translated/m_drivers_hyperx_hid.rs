// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/hyperx/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_hyperx_hid","hex",c.func(v_hex_1,false,None,&[]));
c.define("m_drivers_hyperx_hid","REPORT_SIZE",D(64.0));
c.define("m_drivers_hyperx_hid","RESPONSE_TIMEOUT_MS",D(500.0));
c.define("m_drivers_hyperx_hid","RESPONSE_POLL_MS",D(5.0));
c.define("m_drivers_hyperx_hid","WRITE_SETTLE_MS",D(60.0));
c.define("m_drivers_hyperx_hid","WRITE_CONFIRM_ATTEMPTS",D(5.0));
c.define("m_drivers_hyperx_hid","HyperXHidClient",{let class=c.class("HyperXHidClient",U,c.func(v_HyperXHidClient_fields_115,false,None,&[]),c.func(v_HyperXHidClient_constructor_3,false,None,&[]),&[(true,false,"isSupported",c.func(v_HyperXHidClient_isSupported_5,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_HyperXHidClient_supportedPollingRates_22,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_HyperXHidClient_getDpiOptions_24,false,None,&[])),
(false,false,"open",c.func(v_HyperXHidClient_open_25,true,None,&[])),
(false,false,"close",c.func(v_HyperXHidClient_close_29,true,None,&[])),
(false,false,"sendQuery",c.func(v_HyperXHidClient_sendQuery_30,true,None,&[])),
(false,false,"sendCommand",c.func(v_HyperXHidClient_sendCommand_40,true,None,&[])),
(false,false,"delay",c.func(v_HyperXHidClient_delay_42,false,None,&[])),
(false,false,"getHardwareInfo",c.func(v_HyperXHidClient_getHardwareInfo_46,true,None,&[])),
(false,false,"getConnection",c.func(v_HyperXHidClient_getConnection_52,true,None,&[])),
(false,false,"getBattery",c.func(v_HyperXHidClient_getBattery_56,true,None,&[])),
(false,false,"getDpiSettings",c.func(v_HyperXHidClient_getDpiSettings_59,true,None,&[])),
(false,false,"setDpi",c.func(v_HyperXHidClient_setDpi_62,true,None,&[])),
(false,false,"setPollingRate",c.func(v_HyperXHidClient_setPollingRate_76,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_HyperXHidClient_setLiftOffDistance_79,true,None,&[])),
(false,false,"confirmDpi",c.func(v_HyperXHidClient_confirmDpi_86,true,None,&[])),
(false,false,"readStatus",c.func(v_HyperXHidClient_readStatus_93,true,None,&[]))]);class});
Ok(U)
}
// hex @ 7
fn v_hex_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_2=Cell::new(U);
store(&v_value_2,arg(args,0));
{

return Ok(c.concat(&[S("0x"),c.method(c.method(v_value_2.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));
}
Ok(U)
}
// HyperXHidClient_constructor @ 31
fn v_HyperXHidClient_constructor_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_4.get())?};
}
Ok(U)
}
// callback @ 40
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_14=Cell::new(U);
store(&v_r_14,arg(args,0));
Ok(B(c.eq(c.get(v_r_14.get(),S("reportId"))?,c.get(c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("DEVICE_INFO"))?,S("reportId"))?)))
}
// callback @ 41
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_17=Cell::new(U);
store(&v_r_17,arg(args,0));
Ok(B(c.eq(c.get(v_r_17.get(),S("reportId"))?,c.get(c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("DEVICE_INFO"))?,S("replyId"))?)))
}
// callback @ 40
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_11=Cell::new(U);
store(&v_collection_11,arg(args,0));
Ok({let left=B(c.eq('v_opt_12: {{let recv=c.get(v_collection_11.get(),S("outputReports"))?;if recv.nil(){break 'v_opt_12 U;}c.method(recv,S("some"),&[c.func(v_callback_13,false,Some(this),&[])])?}},B(true)));if c.truth(left){B(c.eq('v_opt_15: {{let recv=c.get(v_collection_11.get(),S("inputReports"))?;if recv.nil(){break 'v_opt_15 U;}c.method(recv,S("some"),&[c.func(v_callback_16,false,Some(this),&[])])?}},B(true)))}else{left}})
}
// callback @ 42
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_isUniversalCollection_8=caps[0];
let v_hasVendorCollection_9=caps[1];
let v_collection_21=Cell::new(U);
store(&v_collection_21,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_collection_21.get(),S("usagePage"))?,c.load("m_hyperx_index",super::m_hyperx_index::init,"HYPERX_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_21.get(),S("usage"))?,c.load("m_hyperx_index",super::m_hyperx_index::init,"HYPERX_USAGE")?))}else{left}};if c.truth(left){B(!c.truth(c.call(c.val(v_isUniversalCollection_8),U,&[v_collection_21.get()])?))}else{left}};if !c.truth(left){c.call(c.val(v_hasVendorCollection_9),U,&[c.get(v_collection_21.get(),S("children"))?])?}else{left}})
}
// callback @ 42
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_isUniversalCollection_8=caps[0];
let v_hasVendorCollection_9=caps[1];
let v_collections_19=Cell::new(U);
store(&v_collections_19,arg(args,0));
Ok(c.method(v_collections_19.get(),S("some"),&[c.func(v_callback_20,false,Some(this),&[v_isUniversalCollection_8,v_hasVendorCollection_9])])?)
}
// HyperXHidClient_isSupported @ 34
fn v_HyperXHidClient_isSupported_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_6=Cell::new(U);
store(&v_device_6,arg(args,0));
{
let v_vid_7=Cell::new(U);
let v_isUniversalCollection_8=c.slot(U);
let v_hasVendorCollection_9=c.slot(U);
store(&v_vid_7,c.get(v_device_6.get(),S("vendorId"))?);
if c.truth({let left=B(!c.eq(v_vid_7.get(),c.load("m_hyperx_index",super::m_hyperx_index::init,"HYPERX_VENDOR_ID_KINGSTON")?));if c.truth(left){B(!c.eq(v_vid_7.get(),c.load("m_hyperx_index",super::m_hyperx_index::init,"HYPERX_VENDOR_ID_HP")?))}else{left}}){return Ok(B(false));}
if c.truth({let left=B(c.eq(v_vid_7.get(),c.load("m_hyperx_index",super::m_hyperx_index::init,"HYPERX_VENDOR_ID_HP")?));if c.truth(left){c.method(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_PIDS")?,S("has"),&[c.get(v_device_6.get(),S("productId"))?])?}else{left}}){return Ok(B(false));}
c.assign(v_isUniversalCollection_8,c.func(v_callback_10,false,Some(this),&[]));
c.assign(v_hasVendorCollection_9,c.func(v_callback_18,false,Some(this),&[v_isUniversalCollection_8,v_hasVendorCollection_9]));
return Ok(c.call(c.val(v_hasVendorCollection_9),U,&[c.get(v_device_6.get(),S("collections"))?])?);
}
Ok(U)
}
// HyperXHidClient_supportedPollingRates @ 48
fn v_HyperXHidClient_supportedPollingRates_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_23=Vec::new();v_v_23.extend(c.items(c.load("m_hyperx_index",super::m_hyperx_index::init,"SUPPORTED_POLLING_RATES")?)?);v_v_23}));
}
Ok(U)
}
// HyperXHidClient_getDpiOptions @ 51
fn v_HyperXHidClient_getDpiOptions_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"dpiOptions")?,U,&[])?);
}
Ok(U)
}
// callback @ 59
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_27=Cell::new(U);
store(&v_event_27,arg(args,0));
{
let v_data_28=Cell::new(U);
store(&v_data_28,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_27.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_27.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_27.get(),S("data"))?,S("byteLength"))?])?);
if c.truth(B(c.cmp(c.get(v_data_28.get(),S("length"))?,c.load("m_drivers_hyperx_hid",super::m_drivers_hyperx_hid::init,"REPORT_SIZE")?)>=0.0)){{

let _=c.method(c.get(this,S("inbox"))?,S("push"),&[c.method(v_data_28.get(),S("subarray"),&[D(0.0),c.load("m_drivers_hyperx_hid",super::m_drivers_hyperx_hid::init,"REPORT_SIZE")?])?])?;
}}
}
Ok(U)
}
// HyperXHidClient_open @ 54
fn v_HyperXHidClient_open_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("onReport"))?))){{

let _={let obj=this;let key=S("inbox");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("onReport");c.set(obj,key,c.func(v_callback_26,false,Some(this),&[]))?};
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onReport"))?])?;
}}
}
Ok(U)
}
// HyperXHidClient_close @ 68
fn v_HyperXHidClient_close_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("onReport"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onReport"))?])?;
let _={let obj=this;let key=S("onReport");c.set(obj,key,Null)?};
}}
let _={let obj=this;let key=S("inbox");c.set(obj,key,c.list(&[]))?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 92
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_opcode_31=caps[0];
let v_candidate_39=Cell::new(U);
store(&v_candidate_39,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_39.get(),D(0.0))?,c.val(v_opcode_31))))
}
// callback @ 90
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_deadline_34=caps[0];
let v_opcode_31=caps[1];


{

{'v_loop_36: while c.truth(B(c.cmp(c.method(c.global("performance"),S("now"),&[])?,c.val(v_deadline_34))<0.0)){c.step()?;'v_loop_36_next: {{
let v_index_37=Cell::new(U);
store(&v_index_37,c.method(c.get(this,S("inbox"))?,S("findIndex"),&[c.func(v_callback_38,false,Some(this),&[v_opcode_31])])?);
if c.truth(B(!c.eq(v_index_37.get(),D(-c.num(D(1.0)))))){return Ok(c.get(c.method(c.get(this,S("inbox"))?,S("splice"),&[v_index_37.get(),D(1.0)])?,D(0.0))?);}
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_hyperx_hid",super::m_drivers_hyperx_hid::init,"RESPONSE_POLL_MS")?])?)?;
}}}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("HyperX command "),c.call(c.load("m_drivers_hyperx_hid",super::m_drivers_hyperx_hid::init,"hex")?,U,&[c.val(v_opcode_31)])?,S(" was not answered.")])])?);
}
Ok(U)
}
// callback @ 86
fn v_callback_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_opcode_31=caps[0];


{
let v_buf_33=Cell::new(U);
let v_deadline_34=c.slot(U);
store(&v_buf_33,c.new_(c.global("Uint8Array"),&[c.load("m_drivers_hyperx_hid",super::m_drivers_hyperx_hid::init,"REPORT_SIZE")?])?);
let _={let obj=v_buf_33.get();let key=D(0.0);c.set(obj,key,c.val(v_opcode_31))?};
c.assign(v_deadline_34,c.add(c.method(c.global("performance"),S("now"),&[])?,c.load("m_drivers_hyperx_hid",super::m_drivers_hyperx_hid::init,"RESPONSE_TIMEOUT_MS")?));
return Ok(c.method(c.method(c.get(this,S("device"))?,S("sendReport"),&[D(0.0),v_buf_33.get()])?,S("then"),&[c.func(v_callback_35,true,Some(this),&[v_deadline_34,v_opcode_31])])?);
}
Ok(U)
}
// HyperXHidClient_sendQuery @ 85
fn v_HyperXHidClient_sendQuery_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_opcode_31=c.slot(U);
c.assign(v_opcode_31,arg(args,0));
{

return Ok(c.method(c.method(this,S("open"),&[])?,S("then"),&[c.func(v_callback_32,false,Some(this),&[v_opcode_31])])?);
}
Ok(U)
}
// HyperXHidClient_sendCommand @ 102
fn v_HyperXHidClient_sendCommand_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buf_41=Cell::new(U);
store(&v_buf_41,arg(args,0));
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[D(0.0),c.get(v_buf_41.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 107
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_43=caps[0];
let v_resolve_45=Cell::new(U);
store(&v_resolve_45,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_45.get(),c.val(v_ms_43)])?)
}
// HyperXHidClient_delay @ 106
fn v_HyperXHidClient_delay_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_43=c.slot(U);
c.assign(v_ms_43,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_44,false,Some(this),&[v_ms_43])])?);
}
Ok(U)
}
// callback @ 113
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resp_48=Cell::new(U);
store(&v_resp_48,arg(args,0));
{
let v_info_49=Cell::new(U);
store(&v_info_49,c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"decodeHardwareInfo")?,U,&[v_resp_48.get()])?);
return Ok(c.obj(&[(S("firmware"),{let left='v_opt_50: {c.get({let optional=v_info_49.get();if optional.nil(){break 'v_opt_50 U;}optional},S("firmware"))?};if left.nil(){S("unknown")}else{left}}),
(S("product"),{let left={let left='v_opt_51: {c.get({let optional=v_info_49.get();if optional.nil(){break 'v_opt_51 U;}optional},S("product"))?};if left.nil(){c.get(c.get(this,S("device"))?,S("productName"))?}else{left}};if left.nil(){S("")}else{left}})]));
}
Ok(U)
}
// HyperXHidClient_getHardwareInfo @ 112
fn v_HyperXHidClient_getHardwareInfo_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.method(this,S("sendQuery"),&[c.get(c.load("m_hyperx_index",super::m_hyperx_index::init,"CMD")?,S("GET_HARDWARE_INFO"))?])?,S("then"),&[c.func(v_callback_47,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 122
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resp_54=Cell::new(U);
store(&v_resp_54,arg(args,0));
{
let v_type_55=Cell::new(U);
store(&v_type_55,c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"decodeConnection")?,U,&[v_resp_54.get()])?);
return Ok(c.obj(&[(S("type"),v_type_55.get()),
(S("detail"),{if c.truth(B(c.eq(v_type_55.get(),S("Wireless")))){S("2.4 GHz receiver")}else{{if c.truth(B(c.eq(v_type_55.get(),S("Wired")))){S("USB")}else{S("")}}}})]));
}
Ok(U)
}
// HyperXHidClient_getConnection @ 121
fn v_HyperXHidClient_getConnection_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.method(this,S("sendQuery"),&[c.get(c.load("m_hyperx_index",super::m_hyperx_index::init,"CMD")?,S("GET_CONNECTION"))?])?,S("then"),&[c.func(v_callback_53,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 128
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resp_58=Cell::new(U);
store(&v_resp_58,arg(args,0));
{

return Ok({let left=c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"decodeBattery")?,U,&[v_resp_58.get()])?;if left.nil(){c.obj(&[(S("percent"),Null),
(S("state"),S("Unknown"))])}else{left}});
}
Ok(U)
}
// HyperXHidClient_getBattery @ 127
fn v_HyperXHidClient_getBattery_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.method(this,S("sendQuery"),&[c.get(c.load("m_hyperx_index",super::m_hyperx_index::init,"CMD")?,S("GET_BATTERY"))?])?,S("then"),&[c.func(v_callback_57,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 133
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resp_61=Cell::new(U);
store(&v_resp_61,arg(args,0));
{

return Ok(c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"decodeDpiSettings")?,U,&[v_resp_61.get()])?);
}
Ok(U)
}
// HyperXHidClient_getDpiSettings @ 132
fn v_HyperXHidClient_getDpiSettings_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.method(this,S("sendQuery"),&[c.get(c.load("m_hyperx_index",super::m_hyperx_index::init,"CMD")?,S("GET_DPI"))?])?,S("then"),&[c.func(v_callback_60,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 153
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_63=caps[0];
let v_settings_74=Cell::new(U);
store(&v_settings_74,arg(args,0));
Ok({let left=B(!c.eq(v_settings_74.get(),Null));if c.truth(left){B(c.eq(c.get(c.get(v_settings_74.get(),S("profiles"))?,D(0.0))?,c.val(v_dpi_63)))}else{left}})
}
// HyperXHidClient_setDpi @ 140
fn v_HyperXHidClient_setDpi_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_63=c.slot(U);
let v_dpiY_64=Cell::new(U);
c.assign(v_dpi_63,arg(args,0));
let v_v_65=arg(args,1);store(&v_dpiY_64,if v_v_65.undef(){c.val(v_dpi_63)}else{v_v_65});
{
let v_save_66=Cell::new(U);
let v_confirmed_67=Cell::new(U);
if c.truth({let left=B(!c.truth(c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"isValidDpi")?,U,&[c.val(v_dpi_63)])?));if !c.truth(left){B(!c.truth(c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"isValidDpi")?,U,&[v_dpiY_64.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("HyperX DPI must be 200–16,000 in 100 DPI steps.")])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
{'v_loop_68: for elem in c.items(c.list(&[c.list(&[D(0.0),c.val(v_dpi_63)]),c.list(&[D(1.0),v_dpiY_64.get()])]))?{c.step()?;let v_profile_69=Cell::new(U);
let v_value_70=Cell::new(U);let v_v_71=elem;store(&v_profile_69,c.get(v_v_71,D(0.0))?);store(&v_value_70,c.get(v_v_71,D(1.0))?);'v_loop_68_next: {{
let v_buf_72=Cell::new(U);
store(&v_buf_72,c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"encodeSetDpi")?,U,&[v_profile_69.get(),v_value_70.get()])?);
if c.truth(v_buf_72.get()){let _=c.wait(c.method(this,S("sendCommand"),&[v_buf_72.get()])?)?;}
}}}}
store(&v_save_66,c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"encodeSave")?,U,&[D(3.0)])?);
let _=c.wait(c.method(this,S("sendCommand"),&[v_save_66.get()])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_hyperx_hid",super::m_drivers_hyperx_hid::init,"WRITE_SETTLE_MS")?])?)?;
store(&v_confirmed_67,c.wait(c.method(this,S("confirmDpi"),&[c.func(v_callback_73,false,Some(this),&[v_dpi_63])])?)?);
if c.truth({let left=v_confirmed_67.get();if c.truth(left){B(!c.eq(c.get(c.get(v_confirmed_67.get(),S("profiles"))?,D(0.0))?,c.val(v_dpi_63)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(c.get(c.get(v_confirmed_67.get(),S("profiles"))?,D(0.0))?,S("toLocaleString"),&[S("en-US")])?,S(" DPI instead of "),c.method(c.val(v_dpi_63),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
return Ok({let left='v_opt_75: {c.get(c.get({let optional=v_confirmed_67.get();if optional.nil(){break 'v_opt_75 U;}optional},S("profiles"))?,D(0.0))?};if left.nil(){c.val(v_dpi_63)}else{left}});
}
Ok(U)
}
// HyperXHidClient_setPollingRate @ 159
fn v_HyperXHidClient_setPollingRate_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_77=Cell::new(U);
store(&v_rate_77,arg(args,0));
{
let v_buf_78=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.load("m_hyperx_index",super::m_hyperx_index::init,"SUPPORTED_POLLING_RATES")?,S("includes"),&[v_rate_77.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("HyperX supports "),c.method(c.load("m_hyperx_index",super::m_hyperx_index::init,"SUPPORTED_POLLING_RATES")?,S("join"),&[S(", ")])?,S(" Hz.")])])?);
}}
store(&v_buf_78,c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"encodeSetPollingRate")?,U,&[v_rate_77.get()])?);
if c.truth(B(!c.truth(v_buf_78.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Failed to encode polling rate "),v_rate_77.get(),S(" Hz.")])])?);}
let _=c.wait(c.method(this,S("sendCommand"),&[v_buf_78.get()])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_hyperx_hid",super::m_drivers_hyperx_hid::init,"WRITE_SETTLE_MS")?])?)?;
return Ok(v_rate_77.get());
}
Ok(U)
}
// callback @ 179
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_80=caps[0];
let v_settings_85=Cell::new(U);
store(&v_settings_85,arg(args,0));
Ok({let left=B(!c.eq(v_settings_85.get(),Null));if c.truth(left){B(c.eq(c.get(v_settings_85.get(),S("liftOffDistance"))?,c.val(v_value_80)))}else{left}})
}
// HyperXHidClient_setLiftOffDistance @ 170
fn v_HyperXHidClient_setLiftOffDistance_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_80=c.slot(U);
c.assign(v_value_80,arg(args,0));
{
let v_buf_81=Cell::new(U);
let v_save_82=Cell::new(U);
let v_confirmed_83=Cell::new(U);
if c.truth({let left=B(!c.eq(c.val(v_value_80),S("Low")));if c.truth(left){B(!c.eq(c.val(v_value_80),S("High")))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("HyperX supports 1 mm (Low) or 2 mm (High) lift-off distance.")])?);
}}
store(&v_buf_81,c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"encodeSetLod")?,U,&[c.val(v_value_80)])?);
let _=c.wait(c.method(this,S("sendCommand"),&[v_buf_81.get()])?)?;
store(&v_save_82,c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"encodeSave")?,U,&[D(3.0)])?);
let _=c.wait(c.method(this,S("sendCommand"),&[v_save_82.get()])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_hyperx_hid",super::m_drivers_hyperx_hid::init,"WRITE_SETTLE_MS")?])?)?;
store(&v_confirmed_83,c.wait(c.method(this,S("confirmDpi"),&[c.func(v_callback_84,false,Some(this),&[v_value_80])])?)?);
if c.truth({let left=v_confirmed_83.get();if c.truth(left){B(!c.eq(c.get(v_confirmed_83.get(),S("liftOffDistance"))?,c.val(v_value_80)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=c.get(v_confirmed_83.get(),S("liftOffDistance"))?;if left.nil(){S("an unknown")}else{left}},S(" lift-off distance instead of "),c.val(v_value_80),S(".")])])?);
}}
}
Ok(U)
}
// callback @ 186
fn v_callback_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 189
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// HyperXHidClient_confirmDpi @ 185
fn v_HyperXHidClient_confirmDpi_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_matches_87=Cell::new(U);
store(&v_matches_87,arg(args,0));
{
let v_settings_88=Cell::new(U);
store(&v_settings_88,c.wait(c.method(c.method(this,S("getDpiSettings"),&[])?,S("catch"),&[c.func(v_callback_89,false,Some(this),&[])])?)?);
{let v_attempt_91=Cell::new(U);store(&v_attempt_91,D(1.0));'v_loop_90: while c.truth({let left=B(c.cmp(v_attempt_91.get(),c.load("m_drivers_hyperx_hid",super::m_drivers_hyperx_hid::init,"WRITE_CONFIRM_ATTEMPTS")?)<0.0);if c.truth(left){B(!c.truth(c.call(v_matches_87.get(),U,&[v_settings_88.get()])?))}else{left}}){c.step()?;'v_loop_90_next: {{

let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_hyperx_hid",super::m_drivers_hyperx_hid::init,"WRITE_SETTLE_MS")?])?)?;
let _={store(&v_settings_88,c.wait(c.method(c.method(this,S("getDpiSettings"),&[])?,S("catch"),&[c.func(v_callback_92,false,Some(this),&[])])?)?)};
}}let _={let old=v_attempt_91.get();let new=c.add(old,D(1.0));store(&v_attempt_91,new);new};}}
return Ok(v_settings_88.get());
}
Ok(U)
}
// HyperXHidClient_readStatus @ 196
fn v_HyperXHidClient_readStatus_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_infoResult_94=Cell::new(U);
let v_dpiResult_95=Cell::new(U);
let v_batteryResult_96=Cell::new(U);
let v_connectionResult_97=Cell::new(U);
let v_info_98=Cell::new(U);
let v_dpi_99=Cell::new(U);
let v_battery_100=Cell::new(U);
let v_connection_101=Cell::new(U);
let v_activeDpi_102=Cell::new(U);
let v_isWireless_103=Cell::new(U);
let v_settingsReady_104=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let v_v_105=c.wait(c.method(c.global("Promise"),S("allSettled"),&[c.list(&[c.method(this,S("getHardwareInfo"),&[])?,c.method(this,S("getDpiSettings"),&[])?,c.method(this,S("getBattery"),&[])?,c.method(this,S("getConnection"),&[])?])])?)?;store(&v_infoResult_94,c.get(v_v_105,D(0.0))?);store(&v_dpiResult_95,c.get(v_v_105,D(1.0))?);store(&v_batteryResult_96,c.get(v_v_105,D(2.0))?);store(&v_connectionResult_97,c.get(v_v_105,D(3.0))?);
if c.truth(B(c.eq(c.get(v_infoResult_94.get(),S("status"))?,S("rejected")))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("HyperX control interface did not answer hardware info. "),c.get(v_infoResult_94.get(),S("reason"))?,S("")])])?);
}}
store(&v_info_98,c.get(v_infoResult_94.get(),S("value"))?);
store(&v_dpi_99,{if c.truth(B(c.eq(c.get(v_dpiResult_95.get(),S("status"))?,S("fulfilled")))){c.get(v_dpiResult_95.get(),S("value"))?}else{Null}});
store(&v_battery_100,{if c.truth(B(c.eq(c.get(v_batteryResult_96.get(),S("status"))?,S("fulfilled")))){c.get(v_batteryResult_96.get(),S("value"))?}else{Null}});
store(&v_connection_101,{if c.truth(B(c.eq(c.get(v_connectionResult_97.get(),S("status"))?,S("fulfilled")))){c.get(v_connectionResult_97.get(),S("value"))?}else{Null}});
store(&v_activeDpi_102,{let left={let left='v_opt_106: {c.get(c.get({let optional=v_dpi_99.get();if optional.nil(){break 'v_opt_106 U;}optional},S("profiles"))?,c.get(v_dpi_99.get(),S("activeProfile"))?)?};if left.nil(){'v_opt_107: {c.get(c.get({let optional=v_dpi_99.get();if optional.nil(){break 'v_opt_107 U;}optional},S("profiles"))?,D(0.0))?}}else{left}};if left.nil(){D(1600.0)}else{left}});
store(&v_isWireless_103,B(c.eq('v_opt_108: {c.get({let optional=v_connection_101.get();if optional.nil(){break 'v_opt_108 U;}optional},S("type"))?},S("Wireless"))));
store(&v_settingsReady_104,B(!c.eq(v_dpi_99.get(),Null)));
return Ok(c.obj(&[(S("brand"),S("HyperX")),
(S("name"),{let left={let left=c.get(v_info_98.get(),S("product"))?;if !c.truth(left){c.get(c.get(this,S("device"))?,S("productName"))?}else{left}};if !c.truth(left){S("HyperX Mouse")}else{left}}),
(S("ui"),c.obj(&[(S("family"),S("hyperx")),
(S("settingsReady"),v_settingsReady_104.get()),
(S("hideLodLow"),B(false)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("defaultDisplayName"),{let left={let left=c.get(v_info_98.get(),S("product"))?;if !c.truth(left){c.get(c.get(this,S("device"))?,S("productName"))?}else{left}};if !c.truth(left){S("HyperX Mouse")}else{left}})])),
(S("batteryPercent"),{if c.truth(v_isWireless_103.get()){{let left='v_opt_109: {c.get({let optional=v_battery_100.get();if optional.nil(){break 'v_opt_109 U;}optional},S("percent"))?};if left.nil(){Null}else{left}}}else{Null}}),
(S("batteryState"),{if c.truth(v_isWireless_103.get()){{let left='v_opt_110: {c.get({let optional=v_battery_100.get();if optional.nil(){break 'v_opt_110 U;}optional},S("state"))?};if left.nil(){S("Unknown")}else{left}}}else{S("Unknown")}}),
(S("dpi"),v_activeDpi_102.get()),
(S("dpiY"),v_activeDpi_102.get()),
(S("pollingRateHz"),D(1000.0)),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),{let left='v_opt_111: {c.get({let optional=v_dpi_99.get();if optional.nil(){break 'v_opt_111 U;}optional},S("activeProfile"))?};if left.nil(){Null}else{left}}),
(S("connectionType"),{let left='v_opt_112: {c.get({let optional=v_connection_101.get();if optional.nil(){break 'v_opt_112 U;}optional},S("type"))?};if left.nil(){{if c.truth(v_isWireless_103.get()){S("Wireless")}else{S("Wired")}}}else{left}}),
(S("connectionDetail"),'v_opt_113: {c.get({let optional=v_connection_101.get();if optional.nil(){break 'v_opt_113 U;}optional},S("detail"))?}),
(S("liftOffDistance"),{let left='v_opt_114: {c.get({let optional=v_dpi_99.get();if optional.nil(){break 'v_opt_114 U;}optional},S("liftOffDistance"))?};if left.nil(){Null}else{left}}),
(S("supportedLiftOffDistances"),c.list(&[S("Low"),S("High")])),
(S("firmware"),{if c.truth(c.get(v_info_98.get(),S("firmware"))?){c.list(&[c.concat(&[S("Mouse v"),c.get(v_info_98.get(),S("firmware"))?,S("")])])}else{c.list(&[])}})]));
}
Ok(U)
}
// HyperXHidClient_fields @ 0
fn v_HyperXHidClient_fields_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("onReport");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("inbox");c.set(obj,key,c.list(&[]))?};
}
Ok(U)
}
