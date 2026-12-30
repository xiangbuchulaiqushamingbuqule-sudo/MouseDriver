// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/corsair/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_corsair_hid","corsairTransferError",c.func(v_corsairTransferError_1,false,None,&[]));
c.define("m_drivers_corsair_hid","numberedSlots",c.func(v_numberedSlots_5,false,None,&[]));
c.define("m_drivers_corsair_hid","firmwareLines",c.func(v_firmwareLines_10,false,None,&[]));
c.define("m_drivers_corsair_hid","hasConfigCollection",c.func(v_hasConfigCollection_28,false,None,&[]));
c.define("m_drivers_corsair_hid","stripReportId",c.func(v_stripReportId_34,false,None,&[]));
c.define("m_drivers_corsair_hid","buffer",c.func(v_buffer_37,false,None,&[]));
c.define("m_drivers_corsair_hid","delay",c.func(v_delay_39,false,None,&[]));
c.define("m_drivers_corsair_hid","PRODUCT_IDS",c.new_(c.global("Set"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_PRODUCTS")?,S("keys"),&[])?])?);
c.define("m_drivers_corsair_hid","REPLY_DELAY_MS",D(20.0));
c.define("m_drivers_corsair_hid","REQUEST_ATTEMPTS",D(3.0));
c.define("m_drivers_corsair_hid","SUPPORTED_POLLING_RATES",c.list(&[D(1000.0),D(500.0),D(250.0),D(125.0)]));
c.define("m_drivers_corsair_hid","LIFT_NAMES",c.list(&[S("Low"),S("Medium"),S("High")]));
c.define("m_drivers_corsair_hid","DPI_MIN",D(100.0));
c.define("m_drivers_corsair_hid","DPI_OPTION_STEP",D(50.0));
c.define("m_drivers_corsair_hid","CorsairHidClient",{let class=c.class("CorsairHidClient",U,c.func(v_CorsairHidClient_fields_196,false,None,&[]),c.func(v_CorsairHidClient_constructor_43,false,None,&[]),&[(true,false,"isSupported",c.func(v_CorsairHidClient_isSupported_45,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_CorsairHidClient_pollIntervalMs_47,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_CorsairHidClient_getDpiOptions_48,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_CorsairHidClient_getSupportedPollingRates_54,false,None,&[])),
(false,false,"open",c.func(v_CorsairHidClient_open_56,true,None,&[])),
(false,false,"close",c.func(v_CorsairHidClient_close_57,true,None,&[])),
(false,false,"startNotifications",c.func(v_CorsairHidClient_startNotifications_58,true,None,&[])),
(false,false,"readStatus",c.func(v_CorsairHidClient_readStatus_60,true,None,&[])),
(false,false,"setDpi",c.func(v_CorsairHidClient_setDpi_62,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_CorsairHidClient_setDpiStageValue_69,true,None,&[])),
(false,false,"setDpiStageColor",c.func(v_CorsairHidClient_setDpiStageColor_77,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_CorsairHidClient_setDpiStageCount_86,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_CorsairHidClient_setActiveDpiStage_103,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_CorsairHidClient_setLiftOffDistance_110,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_CorsairHidClient_setAngleSnapping_116,true,None,&[])),
(false,false,"readStatusDirect",c.func(v_CorsairHidClient_readStatusDirect_120,true,None,&[])),
(false,false,"readDpi",c.func(v_CorsairHidClient_readDpi_148,true,None,&[])),
(false,false,"numberedSlot",c.func(v_CorsairHidClient_numberedSlot_155,true,None,&[])),
(false,false,"writeSlot",c.func(v_CorsairHidClient_writeSlot_161,true,None,&[])),
(false,false,"selectSlot",c.func(v_CorsairHidClient_selectSlot_171,true,None,&[])),
(false,false,"assertDpi",c.func(v_CorsairHidClient_assertDpi_174,false,None,&[])),
(false,false,"request",c.func(v_CorsairHidClient_request_178,true,None,&[])),
(false,false,"send",c.func(v_CorsairHidClient_send_185,true,None,&[])),
(false,false,"transfer",c.func(v_CorsairHidClient_transfer_188,true,None,&[])),
(false,false,"run",c.func(v_CorsairHidClient_run_191,true,None,&[]))]);class});
Ok(U)
}
// corsairTransferError @ 358
fn v_corsairTransferError_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_2=Cell::new(U);
store(&v_error_2,arg(args,0));
{
let v_name_3=Cell::new(U);
let v_detail_4=Cell::new(U);
store(&v_name_3,{if c.truth(B(c.is_a(v_error_2.get(),c.global("Error")))){c.get(v_error_2.get(),S("name"))?}else{S("")}});
store(&v_detail_4,{if c.truth(B(c.is_a(v_error_2.get(),c.global("Error")))){c.get(v_error_2.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_2.get()])?}});
if c.truth(B(!c.eq(v_name_3.get(),S("NotAllowedError")))){return Ok({if c.truth(B(c.is_a(v_error_2.get(),c.global("Error")))){v_error_2.get()}else{c.new_(c.global("Error"),&[v_detail_4.get()])?}});}
return Ok(c.new_(c.global("Error"),&[c.add(c.add(c.add(S("Chrome refused the Corsair mouse's feature report. Remove the device and add it again, choosing the "),S("entry that lists usage 4 (the config interface). If that entry was already selected, close iCUE ")),S("and stop the \"Corsair Service\" Windows service, then reconnect. ")),c.concat(&[S("("),v_detail_4.get(),S(")")]))])?);
}
Ok(U)
}
// callback @ 370
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_9=Cell::new(U);
store(&v_slot_9,arg(args,0));
Ok(B(!c.eq(v_slot_9.get(),c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_SNIPER_STAGE")?)))
}
// numberedSlots @ 369
fn v_numberedSlots_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mask_6=Cell::new(U);
let v_stages_7=Cell::new(U);
store(&v_mask_6,arg(args,0));
store(&v_stages_7,arg(args,1));
{

return Ok(c.method(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEnabledStages")?,U,&[v_mask_6.get(),v_stages_7.get()])?,S("filter"),&[c.func(v_callback_8,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 378
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_12=caps[0];
let v_slot_20=Cell::new(U);
store(&v_slot_20,arg(args,0));
{
let v_stage_21=Cell::new(U);
let v_value_22=Cell::new(U);
store(&v_stage_21,c.method(c.get(c.val(v_dpi_12),S("stages"))?,S("get"),&[v_slot_20.get()])?);
if c.truth(B(!c.truth(v_stage_21.get()))){return Ok(S("?"));}
store(&v_value_22,{if c.truth(B(c.eq(c.get(v_stage_21.get(),S("x"))?,c.get(v_stage_21.get(),S("y"))?))){c.concat(&[S(""),c.get(v_stage_21.get(),S("x"))?,S("")])}else{c.concat(&[S(""),c.get(v_stage_21.get(),S("x"))?,S("×"),c.get(v_stage_21.get(),S("y"))?,S("")])}});
return Ok(c.concat(&[S(""),v_value_22.get(),S(" "),c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairRgbHex")?,U,&[c.get(v_stage_21.get(),S("rgb"))?])?,S("")]));
}
Ok(U)
}
// callback @ 388
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_describe_16=caps[0];
let v_slot_24=Cell::new(U);
store(&v_slot_24,arg(args,0));
Ok(c.concat(&[S(""),v_slot_24.get(),S(": "),c.call(c.val(v_describe_16),U,&[v_slot_24.get()])?,S("")]))
}
// callback @ 387
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_26=Cell::new(U);
store(&v_slot_26,arg(args,0));
Ok(B(!c.eq(v_slot_26.get(),c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_SNIPER_STAGE")?)))
}
// firmwareLines @ 372
fn v_firmwareLines_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ident_11=Cell::new(U);
let v_dpi_12=c.slot(U);
let v_enabled_13=Cell::new(U);
let v_lift_14=Cell::new(U);
store(&v_ident_11,arg(args,0));
c.assign(v_dpi_12,arg(args,1));
store(&v_enabled_13,arg(args,2));
store(&v_lift_14,arg(args,3));
{
let v_lines_15=Cell::new(U);
store(&v_lines_15,c.list(&[c.concat(&[S("Firmware "),c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairFormatVersion")?,U,&[c.get(v_ident_11.get(),S("firmware"))?])?,S("")]),c.concat(&[S("Bootloader "),c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairFormatVersion")?,U,&[c.get(v_ident_11.get(),S("bootloader"))?])?,S("")])]));
if c.truth(c.val(v_dpi_12)){{
let v_describe_16=c.slot(U);
let v_sniper_17=Cell::new(U);
let v_stages_18=Cell::new(U);
c.assign(v_describe_16,c.func(v_callback_19,false,Some(this),&[v_dpi_12]));
store(&v_sniper_17,{if c.truth(c.method(v_enabled_13.get(),S("includes"),&[c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_SNIPER_STAGE")?])?){c.list(&[c.concat(&[S("Sniper "),c.call(c.val(v_describe_16),U,&[c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_SNIPER_STAGE")?])?,S("")])])}else{c.list(&[])}});
store(&v_stages_18,c.method(c.method(v_enabled_13.get(),S("filter"),&[c.func(v_callback_25,false,Some(this),&[])])?,S("map"),&[c.func(v_callback_23,false,Some(this),&[v_describe_16])])?);
let _=c.method(v_lines_15.get(),S("push"),&{let mut v_v_27=Vec::new();v_v_27.extend(c.items(v_sniper_17.get())?);v_v_27})?;
if c.truth(B(c.cmp(c.get(v_stages_18.get(),S("length"))?,D(0.0))>0.0)){let _=c.method(v_lines_15.get(),S("push"),&[c.concat(&[S("DPI stages "),c.method(v_stages_18.get(),S("join"),&[S(", ")])?,S("")])])?;}
}}
if c.truth(B(!c.eq(v_lift_14.get(),Null))){let _=c.method(v_lines_15.get(),S("push"),&[c.concat(&[S("Lift-off height "),v_lift_14.get(),S("")])])?;}
return Ok(v_lines_15.get());
}
Ok(U)
}
// callback @ 400
fn v_callback_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_33=Cell::new(U);
store(&v_report_33,arg(args,0));
Ok(B(c.eq(c.get(v_report_33.get(),S("reportId"))?,c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_REPORT_ID")?)))
}
// callback @ 398
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_31=Cell::new(U);
store(&v_collection_31,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_collection_31.get(),S("usagePage"))?,c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_31.get(),S("usage"))?,c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_CONFIG_USAGE")?))}else{left}};if c.truth(left){c.method(c.get(v_collection_31.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_32,false,Some(this),&[])])?}else{left}};if !c.truth(left){c.call(c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"hasConfigCollection")?,U,&[c.get(v_collection_31.get(),S("children"))?])?}else{left}})
}
// hasConfigCollection @ 397
fn v_hasConfigCollection_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_items_29=Cell::new(U);
store(&v_items_29,arg(args,0));
{

return Ok(c.method(v_items_29.get(),S("some"),&[c.func(v_callback_30,false,Some(this),&[])])?);
}
Ok(U)
}
// stripReportId @ 403
fn v_stripReportId_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_35=Cell::new(U);
let v_request_36=Cell::new(U);
store(&v_reply_35,arg(args,0));
store(&v_request_36,arg(args,1));
{

if c.truth({let left={let left=B(c.eq(c.get(v_reply_35.get(),S("length"))?,D(65.0)));if c.truth(left){B(c.eq(c.get(v_reply_35.get(),D(0.0))?,c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_REPORT_ID")?))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_35.get(),D(1.0))?,c.get(v_request_36.get(),D(0.0))?))}else{left}}){return Ok(c.method(v_reply_35.get(),S("subarray"),&[D(1.0)])?);}
return Ok(v_reply_35.get());
}
Ok(U)
}
// buffer @ 408
fn v_buffer_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_38=Cell::new(U);
store(&v_payload_38,arg(args,0));
{

return Ok(c.get(c.new_(c.global("Uint8Array"),&[v_payload_38.get()])?,S("buffer"))?);
}
Ok(U)
}
// callback @ 412
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_40=caps[0];
let v_resolve_42=Cell::new(U);
store(&v_resolve_42,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_42.get(),c.val(v_ms_40)])?)
}
// delay @ 411
fn v_delay_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_40=c.slot(U);
c.assign(v_ms_40,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_41,false,Some(this),&[v_ms_40])])?);
}
Ok(U)
}
// CorsairHidClient_constructor @ 44
fn v_CorsairHidClient_constructor_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_44=Cell::new(U);
store(&v_device_44,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_44.get())?};
}
Ok(U)
}
// CorsairHidClient_isSupported @ 52
fn v_CorsairHidClient_isSupported_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_46=Cell::new(U);
store(&v_device_46,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.get(v_device_46.get(),S("vendorId"))?,c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_VENDOR_ID")?));if !c.truth(left){B(!c.truth(c.method(c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"PRODUCT_IDS")?,S("has"),&[c.get(v_device_46.get(),S("productId"))?])?))}else{left}}){return Ok(B(false));}
return Ok(c.call(c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"hasConfigCollection")?,U,&[c.get(v_device_46.get(),S("collections"))?])?);
}
Ok(U)
}
// CorsairHidClient_pollIntervalMs @ 57
fn v_CorsairHidClient_pollIntervalMs_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// CorsairHidClient_getDpiOptions @ 58
fn v_CorsairHidClient_getDpiOptions_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_dpiMax_49=Cell::new(U);
let v_options_50=Cell::new(U);
let v_v_51=c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDevice")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?;store(&v_dpiMax_49,c.get(v_v_51,S("dpiMax"))?);
store(&v_options_50,c.list(&[]));
{let v_dpi_53=Cell::new(U);store(&v_dpi_53,c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"DPI_MIN")?);'v_loop_52: while c.truth(B(c.cmp(v_dpi_53.get(),v_dpiMax_49.get())<=0.0)){c.step()?;'v_loop_52_next: {let _=c.method(v_options_50.get(),S("push"),&[v_dpi_53.get()])?;}let _={let old=v_dpi_53.get();let new=c.add(old,c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"DPI_OPTION_STEP")?);store(&v_dpi_53,new);new};}}
return Ok(v_options_50.get());
}
Ok(U)
}
// CorsairHidClient_getSupportedPollingRates @ 65
fn v_CorsairHidClient_getSupportedPollingRates_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_55=Vec::new();v_v_55.extend(c.items(c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"SUPPORTED_POLLING_RATES")?)?);v_v_55}));
}
Ok(U)
}
// CorsairHidClient_open @ 66
fn v_CorsairHidClient_open_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// CorsairHidClient_close @ 70
fn v_CorsairHidClient_close_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// CorsairHidClient_startNotifications @ 74
fn v_CorsairHidClient_startNotifications_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__onChange_59=Cell::new(U);
store(&v__onChange_59,arg(args,0));
{

return Ok(B(false));
}
Ok(U)
}
// callback @ 76
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.wait(c.method(this,S("readStatusDirect"),&[])?)?);
}
Ok(U)
}
// CorsairHidClient_readStatus @ 75
fn v_CorsairHidClient_readStatus_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_61,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 89
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_63=caps[0];
let v_dpiY_64=caps[1];


{
let v_current_67=Cell::new(U);
let v_confirmed_68=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_current_67,c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDecode")?,S("dpiStage"),&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("dpiStage"),&[])?])?)?])?);
store(&v_confirmed_68,c.wait(c.method(this,S("writeSlot"),&[c.get(v_current_67.get(),S("stage"))?,c.val(v_dpi_63),c.val(v_dpiY_64)])?)?);
return Ok(c.get(v_confirmed_68.get(),S("x"))?);
}
Ok(U)
}
// CorsairHidClient_setDpi @ 86
fn v_CorsairHidClient_setDpi_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_63=c.slot(U);
let v_dpiY_64=c.slot(U);
c.assign(v_dpi_63,arg(args,0));
let v_v_65=arg(args,1);c.assign(v_dpiY_64,if v_v_65.undef(){c.val(v_dpi_63)}else{v_v_65});
{

let _=c.method(this,S("assertDpi"),&[c.val(v_dpi_63)])?;
let _=c.method(this,S("assertDpi"),&[c.val(v_dpiY_64)])?;
return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_66,true,Some(this),&[v_dpi_63,v_dpiY_64])])?)?);
}
Ok(U)
}
// callback @ 99
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_70=caps[0];
let v_dpi_71=caps[1];


{
let v_slot_73=Cell::new(U);
let v_entry_74=Cell::new(U);
let v_y_75=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let v_v_76=c.wait(c.method(this,S("numberedSlot"),&[c.val(v_stage_70)])?)?;store(&v_slot_73,c.get(v_v_76,S("slot"))?);store(&v_entry_74,c.get(v_v_76,S("entry"))?);
store(&v_y_75,{if c.truth(B(c.eq(c.get(v_entry_74.get(),S("y"))?,c.get(v_entry_74.get(),S("x"))?))){c.val(v_dpi_71)}else{c.get(v_entry_74.get(),S("y"))?}});
return Ok(c.get(c.wait(c.method(this,S("writeSlot"),&[v_slot_73.get(),c.val(v_dpi_71),v_y_75.get(),c.get(v_entry_74.get(),S("rgb"))?])?)?,S("x"))?);
}
Ok(U)
}
// CorsairHidClient_setDpiStageValue @ 97
fn v_CorsairHidClient_setDpiStageValue_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_70=c.slot(U);
let v_dpi_71=c.slot(U);
c.assign(v_stage_70,arg(args,0));
c.assign(v_dpi_71,arg(args,1));
{

let _=c.method(this,S("assertDpi"),&[c.val(v_dpi_71)])?;
return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_72,true,Some(this),&[v_stage_70,v_dpi_71])])?)?);
}
Ok(U)
}
// callback @ 110
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_78=caps[0];
let v_rgb_80=caps[1];


{
let v_slot_82=Cell::new(U);
let v_entry_83=Cell::new(U);
let v_confirmed_84=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let v_v_85=c.wait(c.method(this,S("numberedSlot"),&[c.val(v_stage_78)])?)?;store(&v_slot_82,c.get(v_v_85,S("slot"))?);store(&v_entry_83,c.get(v_v_85,S("entry"))?);
store(&v_confirmed_84,c.wait(c.method(this,S("writeSlot"),&[v_slot_82.get(),c.get(v_entry_83.get(),S("x"))?,c.get(v_entry_83.get(),S("y"))?,c.val(v_rgb_80)])?)?);
return Ok(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairRgbHex")?,U,&[c.get(v_confirmed_84.get(),S("rgb"))?])?);
}
Ok(U)
}
// CorsairHidClient_setDpiStageColor @ 108
fn v_CorsairHidClient_setDpiStageColor_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_78=c.slot(U);
let v_color_79=Cell::new(U);
c.assign(v_stage_78,arg(args,0));
store(&v_color_79,arg(args,1));
{
let v_rgb_80=c.slot(U);
c.assign(v_rgb_80,c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairParseRgbHex")?,U,&[v_color_79.get()])?);
return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_81,true,Some(this),&[v_stage_78,v_rgb_80])])?)?);
}
Ok(U)
}
// callback @ 130
fn v_callback_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stages_88=caps[0];
let v_count_87=caps[1];


{
let v_state_92=Cell::new(U);
let v_numbered_93=Cell::new(U);
let v_template_94=Cell::new(U);
let v_sniperBit_95=Cell::new(U);
let v_wanted_96=Cell::new(U);
let v_confirmed_97=Cell::new(U);
let v_enabled_98=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_state_92,c.wait(c.method(this,S("readDpi"),&[])?)?);
store(&v_numbered_93,c.call(c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"numberedSlots")?,U,&[c.get(v_state_92.get(),S("mask"))?,c.val(v_stages_88)])?);
store(&v_template_94,{if c.truth(B(c.cmp(c.get(v_numbered_93.get(),S("length"))?,D(0.0))>0.0)){c.method(c.get(v_state_92.get(),S("stages"))?,S("get"),&[c.get(v_numbered_93.get(),D(c.num(c.get(v_numbered_93.get(),S("length"))?)-c.num(D(1.0))))?])?}else{U}});
store(&v_sniperBit_95,D((c.int(c.get(v_state_92.get(),S("mask"))?)&c.int(D((c.int(D(1.0))<<(c.int(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_SNIPER_STAGE")?)&31))as f64)))as f64));
store(&v_wanted_96,D((c.int(v_sniperBit_95.get())|c.int(D((c.int(D(c.num(D((c.int(D(1.0))<<(c.int(c.val(v_count_87))&31))as f64))-c.num(D(1.0))))<<(c.int(D(1.0))&31))as f64)))as f64));
let _=c.wait(c.method(this,S("send"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("setDpiMask"),&[v_wanted_96.get()])?])?)?;
store(&v_confirmed_97,c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDecode")?,S("dpiMask"),&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("dpiMask"),&[])?])?)?])?);
store(&v_enabled_98,c.get(c.call(c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"numberedSlots")?,U,&[v_confirmed_97.get(),c.val(v_stages_88)])?,S("length"))?);
if c.truth(B(!c.eq(v_enabled_98.get(),c.val(v_count_87)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_enabled_98.get(),S(" DPI stages instead of "),c.val(v_count_87),S(".")])])?);}
{let v_slot_100=Cell::new(U);store(&v_slot_100,D(1.0));'v_loop_99: while c.truth(B(c.cmp(v_slot_100.get(),c.val(v_count_87))<=0.0)){c.step()?;'v_loop_99_next: {{
let v_existing_101=Cell::new(U);
let v_seed_102=Cell::new(U);
if c.truth(c.method(v_numbered_93.get(),S("includes"),&[v_slot_100.get()])?){break 'v_loop_99_next;}
store(&v_existing_101,c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDecode")?,S("stage"),&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("stage"),&[v_slot_100.get()])?])?)?])?);
if c.truth({let left=B(c.cmp(c.get(v_existing_101.get(),S("x"))?,D(0.0))>0.0);if c.truth(left){B(c.cmp(c.get(v_existing_101.get(),S("y"))?,D(0.0))>0.0)}else{left}}){break 'v_loop_99_next;}
store(&v_seed_102,{let left=v_template_94.get();if left.nil(){c.obj(&[(S("x"),D(800.0)),
(S("y"),D(800.0)),
(S("rgb"),c.list(&[D(0.0),D(191.0),D(255.0)]))])}else{left}});
let _=c.wait(c.method(this,S("writeSlot"),&[v_slot_100.get(),c.get(v_seed_102.get(),S("x"))?,c.get(v_seed_102.get(),S("y"))?,c.get(v_seed_102.get(),S("rgb"))?])?)?;
}}let _={let old=v_slot_100.get();let new=c.add(old,D(1.0));store(&v_slot_100,new);new};}}
if c.truth(B(c.cmp(c.get(c.get(v_state_92.get(),S("current"))?,S("stage"))?,c.val(v_count_87))>0.0)){let _=c.wait(c.method(this,S("selectSlot"),&[c.val(v_count_87)])?)?;}
return Ok(v_enabled_98.get());
}
Ok(U)
}
// CorsairHidClient_setDpiStageCount @ 124
fn v_CorsairHidClient_setDpiStageCount_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_87=c.slot(U);
c.assign(v_count_87,arg(args,0));
{
let v_stages_88=c.slot(U);
let v_maxNumbered_89=Cell::new(U);
let v_v_90=c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDevice")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?;c.assign(v_stages_88,c.get(v_v_90,S("stages"))?);
store(&v_maxNumbered_89,D(c.num(c.val(v_stages_88))-c.num(D(1.0))));
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_87)])?));if !c.truth(left){B(c.cmp(c.val(v_count_87),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_87),v_maxNumbered_89.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse holds between 1 and "),v_maxNumbered_89.get(),S(" DPI stages.")])])?);
}}
return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_91,true,Some(this),&[v_stages_88,v_count_87])])?)?);
}
Ok(U)
}
// callback @ 158
fn v_callback_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_104=caps[0];


{
let v_state_106=Cell::new(U);
let v_numbered_107=Cell::new(U);
let v_slot_108=Cell::new(U);
let v_confirmed_109=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_state_106,c.wait(c.method(this,S("readDpi"),&[])?)?);
store(&v_numbered_107,c.call(c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"numberedSlots")?,U,&[c.get(v_state_106.get(),S("mask"))?,c.get(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDevice")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?,S("stages"))?])?);
store(&v_slot_108,c.get(v_numbered_107.get(),c.val(v_stage_104))?);
if c.truth(B(c.eq(v_slot_108.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not have a DPI stage "),c.add(c.val(v_stage_104),D(1.0)),S(".")])])?);}
store(&v_confirmed_109,c.wait(c.method(this,S("selectSlot"),&[v_slot_108.get()])?)?);
return Ok(c.method(v_numbered_107.get(),S("indexOf"),&[v_confirmed_109.get()])?);
}
Ok(U)
}
// CorsairHidClient_setActiveDpiStage @ 157
fn v_CorsairHidClient_setActiveDpiStage_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_104=c.slot(U);
c.assign(v_stage_104,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_105,true,Some(this),&[v_stage_104])])?)?);
}
Ok(U)
}
// callback @ 173
fn v_callback_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_raw_112=caps[0];


{
let v_confirmed_114=Cell::new(U);
let v_name_115=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("send"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("setLift"),&[c.val(v_raw_112)])?])?)?;
store(&v_confirmed_114,c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDecode")?,S("lift"),&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("lift"),&[])?])?)?])?);
store(&v_name_115,c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairLiftName")?,U,&[v_confirmed_114.get()])?);
if c.truth({let left=B(!c.eq(v_confirmed_114.get(),c.val(v_raw_112)));if !c.truth(left){B(c.eq(v_name_115.get(),Null))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept lift-off height "),v_confirmed_114.get(),S(" instead of "),c.val(v_raw_112),S(".")])])?);
}}
return Ok(v_name_115.get());
}
Ok(U)
}
// CorsairHidClient_setLiftOffDistance @ 169
fn v_CorsairHidClient_setLiftOffDistance_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_111=Cell::new(U);
store(&v_value_111,arg(args,0));
{
let v_raw_112=c.slot(U);
c.assign(v_raw_112,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_LIFT_LEVELS")?,v_value_111.get())?);
if c.truth(B(c.eq(c.val(v_raw_112),U))){return Err(c.new_(c.global("Error"),&[S("Lift-off distance must be Low, Medium, or High.")])?);}
return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_113,true,Some(this),&[v_raw_112])])?)?);
}
Ok(U)
}
// callback @ 185
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_117=caps[0];


{
let v_confirmed_119=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("send"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("setSnap"),&[c.val(v_enabled_117)])?])?)?;
store(&v_confirmed_119,c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDecode")?,S("snap"),&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("snap"),&[])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_119.get(),c.val(v_enabled_117)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept angle snapping "),{if c.truth(v_confirmed_119.get()){S("on")}else{S("off")}},S(".")])])?);}
return Ok(v_confirmed_119.get());
}
Ok(U)
}
// CorsairHidClient_setAngleSnapping @ 184
fn v_CorsairHidClient_setAngleSnapping_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_117=c.slot(U);
c.assign(v_enabled_117,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_118,true,Some(this),&[v_enabled_117])])?)?);
}
Ok(U)
}
// callback @ 200
fn v_callback_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 201
fn v_callback_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 202
fn v_callback_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 205
fn v_callback_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_135=Cell::new(U);
store(&v_slot_135,arg(args,0));
Ok(B(!c.eq(v_slot_135.get(),c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_SNIPER_STAGE")?)))
}
// callback @ 206
fn v_callback_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_137=Cell::new(U);
store(&v_stage_137,arg(args,0));
Ok(B(!c.truth(B(!c.truth(v_stage_137.get())))))
}
// callback @ 206
fn v_callback_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_123=caps[0];
let v_slot_139=Cell::new(U);
store(&v_slot_139,arg(args,0));
Ok(c.method(c.get(c.val(v_dpi_123),S("stages"))?,S("get"),&[v_slot_139.get()])?)
}
// callback @ 222
fn v_callback_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_144=Cell::new(U);
store(&v_stage_144,arg(args,0));
Ok(c.get(v_stage_144.get(),S("x"))?)
}
// callback @ 223
fn v_callback_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_146=Cell::new(U);
store(&v_stage_146,arg(args,0));
Ok(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairRgbHex")?,U,&[c.get(v_stage_146.get(),S("rgb"))?])?)
}
// CorsairHidClient_readStatusDirect @ 197
fn v_CorsairHidClient_readStatusDirect_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_definition_121=Cell::new(U);
let v_ident_122=Cell::new(U);
let v_dpi_123=c.slot(U);
let v_lift_124=Cell::new(U);
let v_snap_125=Cell::new(U);
let v_enabled_126=Cell::new(U);
let v_numbered_127=Cell::new(U);
let v_stageList_128=Cell::new(U);
let v_activeIndex_129=Cell::new(U);
let v_displayName_130=Cell::new(U);
store(&v_definition_121,c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDevice")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_ident_122,c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDecode")?,S("ident"),&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("ident"),&[])?])?)?])?);
c.assign(v_dpi_123,c.wait(c.method(c.method(this,S("readDpi"),&[])?,S("catch"),&[c.func(v_callback_131,false,Some(this),&[])])?)?);
store(&v_lift_124,{if c.truth(c.val(v_dpi_123)){c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("lift"),&[])?])?,S("then"),&[c.get(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDecode")?,S("lift"))?,c.func(v_callback_132,false,Some(this),&[])])?)?}else{Null}});
store(&v_snap_125,{if c.truth(c.val(v_dpi_123)){c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("snap"),&[])?])?,S("then"),&[c.get(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDecode")?,S("snap"))?,c.func(v_callback_133,false,Some(this),&[])])?)?}else{Null}});
store(&v_enabled_126,{if c.truth(c.val(v_dpi_123)){c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEnabledStages")?,U,&[c.get(c.val(v_dpi_123),S("mask"))?,c.get(v_definition_121.get(),S("stages"))?])?}else{c.list(&[])}});
store(&v_numbered_127,c.method(v_enabled_126.get(),S("filter"),&[c.func(v_callback_134,false,Some(this),&[])])?);
store(&v_stageList_128,c.method(c.method(v_numbered_127.get(),S("map"),&[c.func(v_callback_138,false,Some(this),&[v_dpi_123])])?,S("filter"),&[c.func(v_callback_136,false,Some(this),&[])])?);
store(&v_activeIndex_129,{if c.truth(c.val(v_dpi_123)){c.method(v_numbered_127.get(),S("indexOf"),&[c.get(c.get(c.val(v_dpi_123),S("current"))?,S("stage"))?])?}else{D(-c.num(D(1.0)))}});
store(&v_displayName_130,c.concat(&[S("Corsair "),c.get(v_definition_121.get(),S("name"))?,S("")]));
return Ok(c.obj(&[(S("brand"),S("Corsair")),
(S("name"),c.get(v_definition_121.get(),S("name"))?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),{let left='v_opt_140: {c.get(c.get({let optional=c.val(v_dpi_123);if optional.nil(){break 'v_opt_140 U;}optional},S("current"))?,S("x"))?};if left.nil(){D(0.0)}else{left}}),
(S("dpiY"),{let left='v_opt_141: {c.get(c.get({let optional=c.val(v_dpi_123);if optional.nil(){break 'v_opt_141 U;}optional},S("current"))?,S("y"))?};if left.nil(){D(0.0)}else{left}}),
(S("supportsSeparateDpiAxes"),B(true)),
(S("pollingRateHz"),c.get(v_ident_122.get(),S("pollingRateHz"))?),
(S("supportedPollingRates"),c.list(&{let mut v_v_142=Vec::new();v_v_142.extend(c.items(c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"SUPPORTED_POLLING_RATES")?)?);v_v_142})),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("connectionDetail"),S("USB")),
(S("dpiStages"),c.method(v_stageList_128.get(),S("map"),&[c.func(v_callback_143,false,Some(this),&[])])?),
(S("dpiStageColors"),c.method(v_stageList_128.get(),S("map"),&[c.func(v_callback_145,false,Some(this),&[])])?),
(S("activeDpiStage"),{if c.truth(B(c.cmp(v_activeIndex_129.get(),D(0.0))>=0.0)){v_activeIndex_129.get()}else{U}}),
(S("liftOffDistance"),{if c.truth(B(c.eq(v_lift_124.get(),Null))){Null}else{c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairLiftName")?,U,&[v_lift_124.get()])?}}),
(S("supportedLiftOffDistances"),c.list(&{let mut v_v_147=Vec::new();v_v_147.extend(c.items(c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"LIFT_NAMES")?)?);v_v_147})),
(S("angleSnapping"),v_snap_125.get()),
(S("motionSync"),Null),
(S("rippleControl"),Null),
(S("firmware"),c.call(c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"firmwareLines")?,U,&[v_ident_122.get(),c.val(v_dpi_123),v_enabled_126.get(),v_lift_124.get()])?),
(S("ui"),c.obj(&[(S("family"),S("corsair")),
(S("settingsReady"),B(!c.eq(c.val(v_dpi_123),Null))),
(S("valuesVerified"),B(!c.eq(c.val(v_dpi_123),Null))),
(S("pollingReadOnly"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideMotionSync"),B(true)),
(S("hideRippleControl"),B(true)),
(S("hideSleepCard"),B(true)),
(S("hideSignalCard"),B(true)),
(S("showAdvancedSection"),B(true)),
(S("pollingNote"),S("Changing the polling rate makes the mouse re-enumerate; use iCUE for that until reconnect handling lands.")),
(S("statusNote"),{if c.truth(c.val(v_dpi_123)){S("Changes apply to the live profile and are lost when the mouse loses power; the Sniper stage is left untouched.")}else{S("Identified the mouse but its DPI settings could not be read. Unplug and reconnect the mouse, then add it again.")}}),
(S("defaultDisplayName"),v_displayName_130.get()),
(S("dpiStageEditor"),{if c.truth(c.val(v_dpi_123)){c.obj(&[(S("maxStages"),D(c.num(c.get(v_definition_121.get(),S("stages"))?)-c.num(D(1.0)))),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"DPI_MIN")?),
(S("maxDpi"),c.get(v_definition_121.get(),S("dpiMax"))?),
(S("stepDpi"),c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"DPI_OPTION_STEP")?)])}else{U}})]))]));
}
Ok(U)
}
// CorsairHidClient_readDpi @ 260
fn v_CorsairHidClient_readDpi_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_definition_149=Cell::new(U);
let v_mask_150=Cell::new(U);
let v_current_151=Cell::new(U);
let v_stages_152=Cell::new(U);
store(&v_definition_149,c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDevice")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_mask_150,c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDecode")?,S("dpiMask"),&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("dpiMask"),&[])?])?)?])?);
store(&v_current_151,c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDecode")?,S("dpiStage"),&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("dpiStage"),&[])?])?)?])?);
store(&v_stages_152,c.new_(c.global("Map"),&[])?);
{'v_loop_153: for elem in c.items(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEnabledStages")?,U,&[v_mask_150.get(),c.get(v_definition_149.get(),S("stages"))?])?)?{c.step()?;let v_stage_154=Cell::new(U);store(&v_stage_154,elem);'v_loop_153_next: {{

let _=c.method(v_stages_152.get(),S("set"),&[v_stage_154.get(),c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDecode")?,S("stage"),&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("stage"),&[v_stage_154.get()])?])?)?])?])?;
}}}}
return Ok(c.obj(&[(S("mask"),v_mask_150.get()),
(S("current"),v_current_151.get()),
(S("stages"),v_stages_152.get())]));
}
Ok(U)
}
// CorsairHidClient_numberedSlot @ 271
fn v_CorsairHidClient_numberedSlot_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_156=Cell::new(U);
store(&v_stage_156,arg(args,0));
{
let v_mask_157=Cell::new(U);
let v_numbered_158=Cell::new(U);
let v_slot_159=Cell::new(U);
let v_entry_160=Cell::new(U);
store(&v_mask_157,c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDecode")?,S("dpiMask"),&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("dpiMask"),&[])?])?)?])?);
store(&v_numbered_158,c.call(c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"numberedSlots")?,U,&[v_mask_157.get(),c.get(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDevice")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?,S("stages"))?])?);
store(&v_slot_159,c.get(v_numbered_158.get(),v_stage_156.get())?);
if c.truth(B(c.eq(v_slot_159.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not have a DPI stage "),c.add(v_stage_156.get(),D(1.0)),S(".")])])?);}
store(&v_entry_160,c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDecode")?,S("stage"),&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("stage"),&[v_slot_159.get()])?])?)?])?);
return Ok(c.obj(&[(S("slot"),v_slot_159.get()),
(S("entry"),v_entry_160.get())]));
}
Ok(U)
}
// callback @ 295
fn v_callback_168(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_color_166=caps[0];
let v_channel_169=Cell::new(U);
let v_index_170=Cell::new(U);
store(&v_channel_169,arg(args,0));
store(&v_index_170,arg(args,1));
Ok(B(!c.eq(v_channel_169.get(),c.get(c.val(v_color_166),v_index_170.get())?)))
}
// CorsairHidClient_writeSlot @ 288
fn v_CorsairHidClient_writeSlot_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_162=Cell::new(U);
let v_x_163=Cell::new(U);
let v_y_164=Cell::new(U);
let v_rgb_165=Cell::new(U);
store(&v_slot_162,arg(args,0));
store(&v_x_163,arg(args,1));
store(&v_y_164,arg(args,2));
store(&v_rgb_165,arg(args,3));
{
let v_color_166=c.slot(U);
let v_confirmed_167=Cell::new(U);
c.assign(v_color_166,{let left=v_rgb_165.get();if left.nil(){c.get(c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDecode")?,S("stage"),&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("stage"),&[v_slot_162.get()])?])?)?])?,S("rgb"))?}else{left}});
let _=c.wait(c.method(this,S("send"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("setStageDpi"),&[v_slot_162.get(),v_x_163.get(),v_y_164.get(),c.val(v_color_166)])?])?)?;
store(&v_confirmed_167,c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDecode")?,S("stage"),&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("stage"),&[v_slot_162.get()])?])?)?])?);
if c.truth({let left=B(!c.eq(c.get(v_confirmed_167.get(),S("x"))?,v_x_163.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_167.get(),S("y"))?,v_y_164.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(c.get(v_confirmed_167.get(),S("x"))?,S("toLocaleString"),&[S("en-US")])?,S(" DPI on stage "),v_slot_162.get(),S(" instead of "),c.method(v_x_163.get(),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
if c.truth(c.method(c.get(v_confirmed_167.get(),S("rgb"))?,S("some"),&[c.func(v_callback_168,false,Some(this),&[v_color_166])])?){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept colour "),c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairRgbHex")?,U,&[c.get(v_confirmed_167.get(),S("rgb"))?])?,S(" on stage "),v_slot_162.get(),S(" instead of "),c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairRgbHex")?,U,&[c.val(v_color_166)])?,S(".")])])?);
}}
return Ok(v_confirmed_167.get());
}
Ok(U)
}
// CorsairHidClient_selectSlot @ 300
fn v_CorsairHidClient_selectSlot_171(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_172=Cell::new(U);
store(&v_slot_172,arg(args,0));
{
let v_confirmed_173=Cell::new(U);
let _=c.wait(c.method(this,S("send"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("setStage"),&[v_slot_172.get()])?])?)?;
store(&v_confirmed_173,c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDecode")?,S("dpiStage"),&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairEncode")?,S("dpiStage"),&[])?])?)?])?);
if c.truth(B(!c.eq(c.get(v_confirmed_173.get(),S("stage"))?,v_slot_172.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse stayed on DPI slot "),c.get(v_confirmed_173.get(),S("stage"))?,S(" instead of "),v_slot_172.get(),S(".")])])?);}
return Ok(c.get(v_confirmed_173.get(),S("stage"))?);
}
Ok(U)
}
// CorsairHidClient_assertDpi @ 307
fn v_CorsairHidClient_assertDpi_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_175=Cell::new(U);
store(&v_dpi_175,arg(args,0));
{
let v_dpiMax_176=Cell::new(U);
let v_v_177=c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDevice")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?;store(&v_dpiMax_176,c.get(v_v_177,S("dpiMax"))?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_175.get()])?));if !c.truth(left){B(c.cmp(v_dpi_175.get(),c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_175.get(),v_dpiMax_176.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Corsair DPI must be "),c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"DPI_MIN")?,S("–"),c.method(v_dpiMax_176.get(),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
}
Ok(U)
}
// callback @ 324
fn v_callback_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_REPORT_ID")?])?)
}
// CorsairHidClient_request @ 321
fn v_CorsairHidClient_request_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_179=Cell::new(U);
store(&v_packet_179,arg(args,0));
{

{let v_attempt_181=Cell::new(U);store(&v_attempt_181,D(0.0));'v_loop_180: while c.truth(B(c.cmp(v_attempt_181.get(),c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"REQUEST_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_180_next: {{
let v_view_182=Cell::new(U);
let v_reply_183=Cell::new(U);
let _=c.wait(c.method(this,S("send"),&[v_packet_179.get()])?)?;
store(&v_view_182,c.wait(c.method(this,S("transfer"),&[c.func(v_callback_184,false,Some(this),&[])])?)?);
store(&v_reply_183,c.call(c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"stripReportId")?,U,&[c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_182.get(),S("buffer"))?,S("slice"),&[c.get(v_view_182.get(),S("byteOffset"))?,c.add(c.get(v_view_182.get(),S("byteOffset"))?,c.get(v_view_182.get(),S("byteLength"))?)])?])?,v_packet_179.get()])?);
if c.truth(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairIsEcho")?,U,&[v_packet_179.get(),v_reply_183.get()])?){return Ok(v_reply_183.get());}
}}let _={let old=v_attempt_181.get();let new=c.add(old,D(1.0));store(&v_attempt_181,new);new};}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Corsair mouse did not answer command 0x"),c.method(c.method(c.get(v_packet_179.get(),D(1.0))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("/0x"),c.method(c.method(c.get(v_packet_179.get(),D(2.0))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(".")])])?);
}
Ok(U)
}
// callback @ 333
fn v_callback_187(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packet_186=caps[0];


Ok(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_REPORT_ID")?,c.call(c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"buffer")?,U,&[c.val(v_packet_186)])?])?)
}
// CorsairHidClient_send @ 332
fn v_CorsairHidClient_send_185(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_186=c.slot(U);
c.assign(v_packet_186,arg(args,0));
{

let _=c.wait(c.method(this,S("transfer"),&[c.func(v_callback_187,false,Some(this),&[v_packet_186])])?)?;
let _=c.wait(c.call(c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"delay")?,U,&[c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"REPLY_DELAY_MS")?])?)?;
}
Ok(U)
}
// CorsairHidClient_transfer @ 337
fn v_CorsairHidClient_transfer_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_189=Cell::new(U);
store(&v_operation_189,arg(args,0));
{

{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.call(v_operation_189.get(),U,&[])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_190=Cell::new(U);store(&v_error_190,caught);{

return Err(c.call(c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"corsairTransferError")?,U,&[v_error_190.get()])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 347
fn v_callback_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 347
fn v_callback_195(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// CorsairHidClient_run @ 345
fn v_CorsairHidClient_run_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_192=Cell::new(U);
store(&v_operation_192,arg(args,0));
{
let v_result_193=Cell::new(U);
store(&v_result_193,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_192.get(),v_operation_192.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_193.get(),S("then"),&[c.func(v_callback_194,false,Some(this),&[]),c.func(v_callback_195,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_193.get())?);
}
Ok(U)
}
// CorsairHidClient_fields @ 0
fn v_CorsairHidClient_fields_196(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("canDisableSleep");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
}
Ok(U)
}
