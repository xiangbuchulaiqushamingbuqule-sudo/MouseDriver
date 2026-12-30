// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// coolermaster/mm712.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_coolermaster_mm712","mm712PageSize",c.func(v_mm712PageSize_1,false,None,&[]));
c.define("m_coolermaster_mm712","mm712Request",c.func(v_mm712Request_3,false,None,&[]));
c.define("m_coolermaster_mm712","mm712ReadPageRequest",c.func(v_mm712ReadPageRequest_11,false,None,&[]));
c.define("m_coolermaster_mm712","mm712WriteBlockRequests",c.func(v_mm712WriteBlockRequests_15,false,None,&[]));
c.define("m_coolermaster_mm712","mm712IsReply",c.func(v_mm712IsReply_25,false,None,&[]));
c.define("m_coolermaster_mm712","mm712DecodePage",c.func(v_mm712DecodePage_30,false,None,&[]));
c.define("m_coolermaster_mm712","mm712DecodeStatus",c.func(v_mm712DecodeStatus_33,false,None,&[]));
c.define("m_coolermaster_mm712","checkBlock",c.func(v_checkBlock_35,false,None,&[]));
c.define("m_coolermaster_mm712","mm712DecodePerformance",c.func(v_mm712DecodePerformance_37,false,None,&[]));
c.define("m_coolermaster_mm712","checkDpi",c.func(v_checkDpi_52,false,None,&[]));
c.define("m_coolermaster_mm712","stageSlot",c.func(v_stageSlot_54,false,None,&[]));
c.define("m_coolermaster_mm712","mm712ReplaceStage",c.func(v_mm712ReplaceStage_56,false,None,&[]));
c.define("m_coolermaster_mm712","mm712UpdatePerformance",c.func(v_mm712UpdatePerformance_64,false,None,&[]));
c.define("m_coolermaster_mm712","mm712StageCountUpdate",c.func(v_mm712StageCountUpdate_78,false,None,&[]));
c.define("m_coolermaster_mm712","mm712StageOrder",c.func(v_mm712StageOrder_89,false,None,&[]));
c.define("m_coolermaster_mm712","mm712DecodeLightingEffect",c.func(v_mm712DecodeLightingEffect_98,false,None,&[]));
c.define("m_coolermaster_mm712","mm712LightingEffectRequest",c.func(v_mm712LightingEffectRequest_100,false,None,&[]));
c.define("m_coolermaster_mm712","mm712DecodeButtons",c.func(v_mm712DecodeButtons_109,false,None,&[]));
c.define("m_coolermaster_mm712","mm712SetButtonRequest",c.func(v_mm712SetButtonRequest_125,false,None,&[]));
c.define("m_coolermaster_mm712","MM712_VENDOR_ID",c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_VENDOR_ID")?);
c.define("m_coolermaster_mm712","MM712_WIRED_PRODUCT_ID",D(361.0));
c.define("m_coolermaster_mm712","MM712_DONGLE_PRODUCT_ID",D(439.0));
c.define("m_coolermaster_mm712","MM712_PRODUCT_IDS",c.list(&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_WIRED_PRODUCT_ID")?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DONGLE_PRODUCT_ID")?]));
c.define("m_coolermaster_mm712","MM712_USAGE_PAGE",D(65290.0));
c.define("m_coolermaster_mm712","MM712_USAGE",D(1.0));
c.define("m_coolermaster_mm712","MM712_REPORT_ID",D(0.0));
c.define("m_coolermaster_mm712","MM712_DONGLE_REPORT_SIZE",D(32.0));
c.define("m_coolermaster_mm712","MM712_WIRED_REPORT_SIZE",D(64.0));
c.define("m_coolermaster_mm712","MM712_CMD_PROFILE",D(68.0));
c.define("m_coolermaster_mm712","MM712_CMD_STATUS",D(70.0));
c.define("m_coolermaster_mm712","MM712_CMD_BUTTONS",D(72.0));
c.define("m_coolermaster_mm712","MM712_CMD_PERFORMANCE",D(74.0));
c.define("m_coolermaster_mm712","MM712_CMD_LIGHTING",D(76.0));
c.define("m_coolermaster_mm712","MM712_CMD_COMMIT",D(84.0));
c.define("m_coolermaster_mm712","MM712_CMD_DEBOUNCE",D(92.0));
c.define("m_coolermaster_mm712","MM712_PERFORMANCE_SIZE",D(76.0));
c.define("m_coolermaster_mm712","MM712_BUTTONS_SIZE",D(33.0));
c.define("m_coolermaster_mm712","MM712_PROFILE_COUNT",D(5.0));
c.define("m_coolermaster_mm712","MM712_DPI_STAGE_COUNT",D(7.0));
c.define("m_coolermaster_mm712","MM712_DPI_MIN",D(100.0));
c.define("m_coolermaster_mm712","MM712_DPI_MAX",D(38000.0));
c.define("m_coolermaster_mm712","MM712_DPI_STEP",D(50.0));
c.define("m_coolermaster_mm712","MM712_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_coolermaster_mm712","MM712_DEBOUNCE_OPTIONS",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0),D(6.0)]));
c.define("m_coolermaster_mm712","MM712_SLEEP_OPTIONS",c.list(&[D(60.0),D(120.0),D(180.0),D(300.0),D(600.0),D(900.0)]));
c.define("m_coolermaster_mm712","MM712_SLEEP_NEVER_RAW",D(23568.0));
c.define("m_coolermaster_mm712","SINGLE",D(129.0));
c.define("m_coolermaster_mm712","SUB_READ",D(1.0));
c.define("m_coolermaster_mm712","SUB_WRITE",D(2.0));
c.define("m_coolermaster_mm712","PERF_FLAGS",D(0.0));
c.define("m_coolermaster_mm712","PERF_ACTIVE_STAGE",D(1.0));
c.define("m_coolermaster_mm712","PERF_POLLING",D(7.0));
c.define("m_coolermaster_mm712","PERF_SLEEP",D(12.0));
c.define("m_coolermaster_mm712","PERF_STAGE_MASK",D(15.0));
c.define("m_coolermaster_mm712","PERF_DPI_TABLE",D(16.0));
c.define("m_coolermaster_mm712","FLAG_ANGLE_SNAPPING",D(1.0));
c.define("m_coolermaster_mm712","FLAG_HIGH_LIFT_OFF",D(2.0));
c.define("m_coolermaster_mm712","ALL_STAGES",D(c.num(D((c.int(D(1.0))<<(c.int(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_STAGE_COUNT")?)&31))as f64))-c.num(D(1.0))));
c.define("m_coolermaster_mm712","MM712_LIGHTING_STATIC",D(0.0));
c.define("m_coolermaster_mm712","MM712_LIGHTING_BREATHING",D(1.0));
c.define("m_coolermaster_mm712","MM712_LIGHTING_CYCLE",D(2.0));
c.define("m_coolermaster_mm712","MM712_LIGHTING_OFF",D(3.0));
c.define("m_coolermaster_mm712","MM712_LIGHTING_CUSTOM_COLOR",D(255.0));
c.define("m_coolermaster_mm712","MM712_BUTTONS",c.list(&[S("Left"),S("Right"),S("Middle"),S("Back"),S("Forward"),S("Bottom")]));
c.define("m_coolermaster_mm712","MM712_BUTTON_ACTIONS",c.new_(c.global("Map"),&[c.literal("[[\"Left Click\",[165,0]],[\"Right Click\",[166,0]],[\"Middle Click\",[167,0]],[\"Back\",[169,0]],[\"Forward\",[170,0]],[\"DPI Loop\",[253,21]],[\"DPI Loop reverse\",[253,22]],[\"DPI+\",[253,44]],[\"DPI-\",[253,45]],[\"Next Profile\",[253,11]],[\"Previous Profile\",[253,12]],[\"Profile 1\",[253,3]],[\"Profile 2\",[253,4]],[\"Profile 3\",[253,5]],[\"Profile 4\",[253,6]],[\"Profile 5\",[253,7]],[\"Sensor On/Off\",[253,23]],[\"Volume Up\",[232,0]],[\"Volume Down\",[233,0]],[\"Mute\",[234,0]],[\"Play/Pause\",[236,0]],[\"Stop\",[235,0]],[\"Next Track\",[237,0]],[\"Previous Track\",[238,0]],[\"Web Browser\",[245,0]],[\"Email\",[246,0]],[\"Calculator\",[249,0]],[\"Media Player\",[247,0]],[\"Disabled\",[0,0]]]")?])?);
Ok(U)
}
// mm712PageSize @ 62
fn v_mm712PageSize_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportSize_2=Cell::new(U);
store(&v_reportSize_2,arg(args,0));
{

if c.truth(B(c.eq(v_reportSize_2.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DONGLE_REPORT_SIZE")?))){return Ok(D(19.0));}
if c.truth(B(c.eq(v_reportSize_2.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_WIRED_REPORT_SIZE")?))){return Ok(D(61.0));}
return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported MM712 report size: "),v_reportSize_2.get(),S("")])])?);
}
Ok(U)
}
// mm712Request @ 70
fn v_mm712Request_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportSize_4=Cell::new(U);
let v_command_5=Cell::new(U);
let v_sub_6=Cell::new(U);
let v_args_7=Cell::new(U);
store(&v_reportSize_4,arg(args,0));
store(&v_command_5,arg(args,1));
store(&v_sub_6,arg(args,2));
let v_v_8=arg(args,3);store(&v_args_7,if v_v_8.undef(){c.list(&[])}else{v_v_8});
{
let v_report_9=Cell::new(U);
store(&v_report_9,c.new_(c.global("Uint8Array"),&[v_reportSize_4.get()])?);
let _=c.method(v_report_9.get(),S("set"),&[c.list(&{let mut v_v_10=Vec::new();v_v_10.push(v_command_5.get());v_v_10.push(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"SINGLE")?);v_v_10.push(v_sub_6.get());v_v_10.extend(c.items(v_args_7.get())?);v_v_10})])?;
return Ok(v_report_9.get());
}
Ok(U)
}
// mm712ReadPageRequest @ 75
fn v_mm712ReadPageRequest_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportSize_12=Cell::new(U);
let v_command_13=Cell::new(U);
let v_page_14=Cell::new(U);
store(&v_reportSize_12,arg(args,0));
store(&v_command_13,arg(args,1));
store(&v_page_14,arg(args,2));
{

return Ok(c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712Request")?,U,&[v_reportSize_12.get(),v_command_13.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"SUB_READ")?,c.list(&[v_page_14.get()])])?);
}
Ok(U)
}
// callback @ 82
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportSize_16=caps[0];
let v_command_17=caps[1];
let v_pages_20=caps[2];
let v_size_19=caps[3];
let v_block_18=caps[4];
let v___22=Cell::new(U);
let v_page_23=Cell::new(U);
store(&v___22,arg(args,0));
store(&v_page_23,arg(args,1));
{
let v_report_24=Cell::new(U);
store(&v_report_24,c.new_(c.global("Uint8Array"),&[c.val(v_reportSize_16)])?);
let _=c.method(v_report_24.get(),S("set"),&[c.list(&[c.val(v_command_17),{if c.truth(B(c.eq(v_page_23.get(),D(0.0)))){D((c.int(D(128.0))|c.int(c.val(v_pages_20)))as f64)}else{v_page_23.get()}},c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"SUB_WRITE")?])])?;
let _=c.method(v_report_24.get(),S("set"),&[c.method(c.val(v_block_18),S("subarray"),&[D(c.num(v_page_23.get())*c.num(c.val(v_size_19))),D(c.num(c.add(v_page_23.get(),D(1.0)))*c.num(c.val(v_size_19)))])?,D(3.0)])?;
return Ok(v_report_24.get());
}
Ok(U)
}
// mm712WriteBlockRequests @ 79
fn v_mm712WriteBlockRequests_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportSize_16=c.slot(U);
let v_command_17=c.slot(U);
let v_block_18=c.slot(U);
c.assign(v_reportSize_16,arg(args,0));
c.assign(v_command_17,arg(args,1));
c.assign(v_block_18,arg(args,2));
{
let v_size_19=c.slot(U);
let v_pages_20=c.slot(U);
c.assign(v_size_19,c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712PageSize")?,U,&[c.val(v_reportSize_16)])?);
c.assign(v_pages_20,c.method(c.global("Math"),S("ceil"),&[D(c.num(c.get(c.val(v_block_18),S("length"))?)/c.num(c.val(v_size_19)))])?);
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.val(v_pages_20))]),c.func(v_callback_21,false,Some(this),&[v_reportSize_16,v_command_17,v_pages_20,v_size_19,v_block_18])])?);
}
Ok(U)
}
// mm712IsReply @ 94
fn v_mm712IsReply_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_26=Cell::new(U);
let v_reply_27=Cell::new(U);
store(&v_request_26,arg(args,0));
store(&v_reply_27,arg(args,1));
{
let v_paged_28=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_reply_27.get(),S("length"))?,D(4.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_reply_27.get(),D(0.0))?,c.add(c.get(v_request_26.get(),D(0.0))?,D(1.0))))}else{left}}){return Ok(B(false));}
if c.truth(B(c.eq(c.get(v_request_26.get(),D(0.0))?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_STATUS")?))){return Ok(B(c.eq(c.get(v_reply_27.get(),D(1.0))?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"SINGLE")?)));}
if c.truth(B(!c.eq(c.get(v_reply_27.get(),D(2.0))?,c.get(v_request_26.get(),D(2.0))?))){return Ok(B(false));}
store(&v_paged_28,{let left=B(c.eq(c.get(v_request_26.get(),D(0.0))?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_BUTTONS")?));if !c.truth(left){B(c.eq(c.get(v_request_26.get(),D(0.0))?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_PERFORMANCE")?))}else{left}});
if c.truth({let left=v_paged_28.get();if c.truth(left){B(c.eq(c.get(v_request_26.get(),D(2.0))?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"SUB_READ")?))}else{left}}){{
let v_page_29=Cell::new(U);
store(&v_page_29,c.get(v_request_26.get(),D(3.0))?);
return Ok({if c.truth(B(c.eq(v_page_29.get(),D(0.0)))){B(!c.eq(D((c.int(c.get(v_reply_27.get(),D(1.0))?)&c.int(D(128.0)))as f64),D(0.0)))}else{B(c.eq(c.get(v_reply_27.get(),D(1.0))?,v_page_29.get()))}});
}}
return Ok(B(c.eq(c.get(v_reply_27.get(),D(1.0))?,c.get(v_request_26.get(),D(1.0))?)));
}
Ok(U)
}
// mm712DecodePage @ 108
fn v_mm712DecodePage_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_31=Cell::new(U);
store(&v_reply_31,arg(args,0));
{
let v_header_32=Cell::new(U);
store(&v_header_32,c.get(v_reply_31.get(),D(1.0))?);
return Ok(c.obj(&[(S("pageCount"),{if c.truth(B(!c.eq(D((c.int(v_header_32.get())&c.int(D(128.0)))as f64),D(0.0)))){D((c.int(v_header_32.get())&c.int(D(127.0)))as f64)}else{Null}}),
(S("data"),c.method(v_reply_31.get(),S("slice"),&[D(3.0),c.add(D(3.0),c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712PageSize")?,U,&[c.get(v_reply_31.get(),S("length"))?])?)])?)]));
}
Ok(U)
}
// mm712DecodeStatus @ 115
fn v_mm712DecodeStatus_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_34=Cell::new(U);
store(&v_reply_34,arg(args,0));
{

if c.truth({let left={let left=B(c.cmp(c.get(v_reply_34.get(),S("length"))?,D(18.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_reply_34.get(),D(0.0))?,c.add(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_STATUS")?,D(1.0))))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_reply_34.get(),D(1.0))?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"SINGLE")?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Invalid MM712 status report.")])?);
}}
if c.truth({let left=B(c.cmp(c.get(v_reply_34.get(),D(10.0))?,D(100.0))>0.0);if !c.truth(left){B(c.cmp(c.get(v_reply_34.get(),D(13.0))?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_PROFILE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The MM712 status report has an unexpected layout.")])?);
}}
return Ok(c.obj(&[(S("batteryPercent"),c.get(v_reply_34.get(),D(10.0))?),
(S("charging"),B(c.eq(c.get(v_reply_34.get(),D(11.0))?,D(1.0)))),
(S("wireless"),B(c.eq(c.get(v_reply_34.get(),D(12.0))?,D(1.0)))),
(S("profile"),c.get(v_reply_34.get(),D(13.0))?),
(S("activeDpiStage"),c.get(v_reply_34.get(),D(14.0))?),
(S("lightingMode"),c.get(v_reply_34.get(),D(16.0))?)]));
}
Ok(U)
}
// checkBlock @ 131
fn v_checkBlock_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_36=Cell::new(U);
store(&v_block_36,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_block_36.get(),S("length"))?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_PERFORMANCE_SIZE")?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("An MM712 settings block is "),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_PERFORMANCE_SIZE")?,S(" bytes, got "),c.get(v_block_36.get(),S("length"))?,S(".")])])?);
}}
}
Ok(U)
}
// callback @ 147
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___46=Cell::new(U);
let v_slot_47=Cell::new(U);
store(&v___46,arg(args,0));
store(&v_slot_47,arg(args,1));
Ok(v_slot_47.get())
}
// callback @ 155
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mask_43=caps[0];
let v_activeStage_40=caps[1];
let v_slot_49=Cell::new(U);
store(&v_slot_49,arg(args,0));
Ok({let left=B(!c.eq(D((c.int(c.val(v_mask_43))&c.int(D((c.int(D(1.0))<<(c.int(v_slot_49.get())&31))as f64)))as f64),D(0.0)));if !c.truth(left){B(c.eq(v_slot_49.get(),c.val(v_activeStage_40)))}else{left}})
}
// callback @ 156
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_view_41=caps[0];
let v_slot_51=Cell::new(U);
store(&v_slot_51,arg(args,0));
Ok(c.obj(&[(S("x"),c.method(c.val(v_view_41),S("getUint16"),&[c.add(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_DPI_TABLE")?,D(c.num(v_slot_51.get())*c.num(D(4.0)))),B(true)])?),
(S("y"),c.method(c.val(v_view_41),S("getUint16"),&[c.add(c.add(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_DPI_TABLE")?,D(c.num(v_slot_51.get())*c.num(D(4.0)))),D(2.0)),B(true)])?)]))
}
// mm712DecodePerformance @ 136
fn v_mm712DecodePerformance_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_38=Cell::new(U);
store(&v_block_38,arg(args,0));
{
let v_pollingRateHz_39=Cell::new(U);
let v_activeStage_40=c.slot(U);
let v_view_41=c.slot(U);
let v_sleep_42=Cell::new(U);
let v_mask_43=c.slot(U);
let v_slots_44=Cell::new(U);
let _=c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"checkBlock")?,U,&[v_block_38.get()])?;
store(&v_pollingRateHz_39,c.get(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_POLLING_RATES")?,D(c.num(c.get(v_block_38.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_POLLING")?)?)-c.num(D(1.0))))?);
c.assign(v_activeStage_40,c.get(v_block_38.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_ACTIVE_STAGE")?)?);
if c.truth({let left=B(c.eq(v_pollingRateHz_39.get(),U));if !c.truth(left){B(c.cmp(c.val(v_activeStage_40),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The MM712 settings block has an unexpected layout.")])?);
}}
c.assign(v_view_41,c.new_(c.global("DataView"),&[c.get(v_block_38.get(),S("buffer"))?,c.get(v_block_38.get(),S("byteOffset"))?,c.get(v_block_38.get(),S("byteLength"))?])?);
store(&v_sleep_42,c.method(c.val(v_view_41),S("getUint16"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_SLEEP")?,B(true)])?);
c.assign(v_mask_43,c.get(v_block_38.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_STAGE_MASK")?)?);
store(&v_slots_44,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_STAGE_COUNT")?)]),c.func(v_callback_45,false,Some(this),&[])])?);
return Ok(c.obj(&[(S("angleSnapping"),B(!c.eq(D((c.int(c.get(v_block_38.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_FLAGS")?)?)&c.int(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"FLAG_ANGLE_SNAPPING")?))as f64),D(0.0)))),
(S("liftOffDistance"),{if c.truth(B(!c.eq(D((c.int(c.get(v_block_38.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_FLAGS")?)?)&c.int(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"FLAG_HIGH_LIFT_OFF")?))as f64),D(0.0)))){S("High")}else{S("Low")}}),
(S("pollingRateHz"),v_pollingRateHz_39.get()),
(S("sleepTimeout"),{if c.truth(B(c.eq(v_sleep_42.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_SLEEP_NEVER_RAW")?))){Null}else{v_sleep_42.get()}}),
(S("activeStage"),c.val(v_activeStage_40)),
(S("enabledStages"),c.method(v_slots_44.get(),S("filter"),&[c.func(v_callback_48,false,Some(this),&[v_mask_43,v_activeStage_40])])?),
(S("stages"),c.method(v_slots_44.get(),S("map"),&[c.func(v_callback_50,false,Some(this),&[v_view_41])])?)]));
}
Ok(U)
}
// checkDpi @ 162
fn v_checkDpi_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_53=Cell::new(U);
store(&v_dpi_53,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_53.get()])?));if !c.truth(left){B(c.cmp(v_dpi_53.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_53.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("MM712 DPI must be between "),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_MIN")?,S(" and "),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_MAX")?,S(".")])])?);
}}
}
Ok(U)
}
// stageSlot @ 167
fn v_stageSlot_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_55=Cell::new(U);
store(&v_slot_55,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_slot_55.get()])?));if !c.truth(left){B(c.cmp(v_slot_55.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_slot_55.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("MM712 DPI stage must be 0-"),D(c.num(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_STAGE_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
return Ok(v_slot_55.get());
}
Ok(U)
}
// callback @ 178
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_slot_58=caps[0];
let v_x_59=caps[1];
let v_y_60=caps[2];
let v_stage_62=Cell::new(U);
let v_index_63=Cell::new(U);
store(&v_stage_62,arg(args,0));
store(&v_index_63,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_63.get(),c.val(v_slot_58)))){c.obj(&[(S("x"),c.val(v_x_59)),
(S("y"),c.val(v_y_60))])}else{v_stage_62.get()}})
}
// mm712ReplaceStage @ 174
fn v_mm712ReplaceStage_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_57=Cell::new(U);
let v_slot_58=c.slot(U);
let v_x_59=c.slot(U);
let v_y_60=c.slot(U);
store(&v_stages_57,arg(args,0));
c.assign(v_slot_58,arg(args,1));
c.assign(v_x_59,arg(args,2));
c.assign(v_y_60,arg(args,3));
{

let _=c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"stageSlot")?,U,&[c.val(v_slot_58)])?;
let _=c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"checkDpi")?,U,&[c.val(v_x_59)])?;
let _=c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"checkDpi")?,U,&[c.val(v_y_60)])?;
return Ok(c.method(v_stages_57.get(),S("map"),&[c.func(v_callback_61,false,Some(this),&[v_slot_58,v_x_59,v_y_60])])?);
}
Ok(U)
}
// callback @ 211
fn v_callback_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bits_72=Cell::new(U);
let v_slot_73=Cell::new(U);
store(&v_bits_72,arg(args,0));
store(&v_slot_73,arg(args,1));
Ok(D((c.int(v_bits_72.get())|c.int(D((c.int(D(1.0))<<(c.int(c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"stageSlot")?,U,&[v_slot_73.get()])?)&31))as f64)))as f64))
}
// callback @ 216
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_view_68=caps[0];
let v_stage_76=Cell::new(U);
let v_slot_77=Cell::new(U);
store(&v_stage_76,arg(args,0));
store(&v_slot_77,arg(args,1));
{

let _=c.method(c.val(v_view_68),S("setUint16"),&[c.add(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_DPI_TABLE")?,D(c.num(v_slot_77.get())*c.num(D(4.0)))),c.get(v_stage_76.get(),S("x"))?,B(true)])?;
let _=c.method(c.val(v_view_68),S("setUint16"),&[c.add(c.add(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_DPI_TABLE")?,D(c.num(v_slot_77.get())*c.num(D(4.0)))),D(2.0)),c.get(v_stage_76.get(),S("y"))?,B(true)])?;
}
Ok(U)
}
// mm712UpdatePerformance @ 186
fn v_mm712UpdatePerformance_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_65=Cell::new(U);
let v_update_66=Cell::new(U);
store(&v_block_65,arg(args,0));
store(&v_update_66,arg(args,1));
{
let v_next_67=Cell::new(U);
let v_view_68=c.slot(U);
let _=c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712DecodePerformance")?,U,&[v_block_65.get()])?;
store(&v_next_67,c.new_(c.global("Uint8Array"),&[v_block_65.get()])?);
c.assign(v_view_68,c.new_(c.global("DataView"),&[c.get(v_next_67.get(),S("buffer"))?])?);
if c.truth(B(!c.eq(c.get(v_update_66.get(),S("angleSnapping"))?,U))){{

let _={let obj=v_next_67.get();let key=c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_FLAGS")?;c.set(obj,key,{if c.truth(c.get(v_update_66.get(),S("angleSnapping"))?){D((c.int(c.get(v_next_67.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_FLAGS")?)?)|c.int(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"FLAG_ANGLE_SNAPPING")?))as f64)}else{D((c.int(c.get(v_next_67.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_FLAGS")?)?)&c.int(D((!c.int(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"FLAG_ANGLE_SNAPPING")?))as f64)))as f64)}})?};
}}
if c.truth(B(!c.eq(c.get(v_update_66.get(),S("liftOffDistance"))?,U))){{

let _={let obj=v_next_67.get();let key=c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_FLAGS")?;c.set(obj,key,{if c.truth(B(c.eq(c.get(v_update_66.get(),S("liftOffDistance"))?,S("High")))){D((c.int(c.get(v_next_67.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_FLAGS")?)?)|c.int(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"FLAG_HIGH_LIFT_OFF")?))as f64)}else{D((c.int(c.get(v_next_67.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_FLAGS")?)?)&c.int(D((!c.int(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"FLAG_HIGH_LIFT_OFF")?))as f64)))as f64)}})?};
}}
if c.truth(B(!c.eq(c.get(v_update_66.get(),S("pollingRateHz"))?,U))){{
let v_code_69=Cell::new(U);
store(&v_code_69,c.method(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_POLLING_RATES")?,S("indexOf"),&[c.get(v_update_66.get(),S("pollingRateHz"))?])?);
if c.truth(B(c.cmp(v_code_69.get(),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported MM712 polling rate: "),c.get(v_update_66.get(),S("pollingRateHz"))?,S(" Hz")])])?);}
let _={let obj=v_next_67.get();let key=c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_POLLING")?;c.set(obj,key,c.add(v_code_69.get(),D(1.0)))?};
}}
if c.truth(B(!c.eq(c.get(v_update_66.get(),S("sleepTimeout"))?,U))){{

if c.truth({let left=B(!c.eq(c.get(v_update_66.get(),S("sleepTimeout"))?,Null));if c.truth(left){B(!c.truth(c.method(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_SLEEP_OPTIONS")?,S("includes"),&[c.get(v_update_66.get(),S("sleepTimeout"))?])?))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported MM712 sleep timeout: "),c.get(v_update_66.get(),S("sleepTimeout"))?,S(" s")])])?);
}}
let _=c.method(c.val(v_view_68),S("setUint16"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_SLEEP")?,{let left=c.get(v_update_66.get(),S("sleepTimeout"))?;if left.nil(){c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_SLEEP_NEVER_RAW")?}else{left}},B(true)])?;
}}
if c.truth(B(!c.eq(c.get(v_update_66.get(),S("activeStage"))?,U))){let _={let obj=v_next_67.get();let key=c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_ACTIVE_STAGE")?;c.set(obj,key,c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"stageSlot")?,U,&[c.get(v_update_66.get(),S("activeStage"))?])?)?};}
if c.truth(B(!c.eq(c.get(v_update_66.get(),S("enabledStages"))?,U))){{
let v_mask_70=Cell::new(U);
store(&v_mask_70,c.method(c.get(v_update_66.get(),S("enabledStages"))?,S("reduce"),&[c.func(v_callback_71,false,Some(this),&[]),D(0.0)])?);
if c.truth(B(c.eq(v_mask_70.get(),D(0.0)))){return Err(c.new_(c.global("RangeError"),&[S("The MM712 needs at least one enabled DPI stage.")])?);}
let _={let obj=v_next_67.get();let key=c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_STAGE_MASK")?;c.set(obj,key,D((c.int(D((c.int(c.get(v_next_67.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"PERF_STAGE_MASK")?)?)&c.int(D((!c.int(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"ALL_STAGES")?))as f64)))as f64))|c.int(v_mask_70.get()))as f64))?};
}}
let _='v_opt_74: {c.method({let recv=c.get(v_update_66.get(),S("stages"))?;if recv.nil(){break 'v_opt_74 U;}c.method(recv,S("slice"),&[D(0.0),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_STAGE_COUNT")?])?},S("forEach"),&[c.func(v_callback_75,false,Some(this),&[v_view_68])])?};
return Ok(v_next_67.get());
}
Ok(U)
}
// callback @ 244
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_performance_79=caps[0];
let v_slot_85=Cell::new(U);
store(&v_slot_85,arg(args,0));
Ok(c.get(c.get(c.val(v_performance_79),S("stages"))?,v_slot_85.get())?)
}
// callback @ 245
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___87=Cell::new(U);
let v_slot_88=Cell::new(U);
store(&v___87,arg(args,0));
store(&v_slot_88,arg(args,1));
Ok(v_slot_88.get())
}
// mm712StageCountUpdate @ 230
fn v_mm712StageCountUpdate_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_performance_79=c.slot(U);
let v_count_80=Cell::new(U);
c.assign(v_performance_79,arg(args,0));
store(&v_count_80,arg(args,1));
{
let v_visible_81=Cell::new(U);
let v_order_82=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_count_80.get()])?));if !c.truth(left){B(c.cmp(v_count_80.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_count_80.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_STAGE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("MM712 DPI stage count must be between 1 and "),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_STAGE_COUNT")?,S(".")])])?);
}}
store(&v_visible_81,c.get(c.val(v_performance_79),S("enabledStages"))?);
if c.truth(B(c.cmp(v_count_80.get(),c.get(v_visible_81.get(),S("length"))?)<=0.0)){{
let v_kept_83=Cell::new(U);
store(&v_kept_83,c.method(v_visible_81.get(),S("slice"),&[D(0.0),v_count_80.get()])?);
return Ok(c.obj(&[(S("enabledStages"),v_kept_83.get()),
(S("activeStage"),{if c.truth(c.method(v_kept_83.get(),S("includes"),&[c.get(c.val(v_performance_79),S("activeStage"))?])?){c.get(c.val(v_performance_79),S("activeStage"))?}else{c.method(v_kept_83.get(),S("at"),&[D(-c.num(D(1.0)))])?}})]));
}}
store(&v_order_82,c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712StageOrder")?,U,&[c.val(v_performance_79)])?);
return Ok(c.obj(&[(S("stages"),c.method(v_order_82.get(),S("map"),&[c.func(v_callback_84,false,Some(this),&[v_performance_79])])?),
(S("enabledStages"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_count_80.get())]),c.func(v_callback_86,false,Some(this),&[])])?),
(S("activeStage"),c.method(v_order_82.get(),S("indexOf"),&[c.get(c.val(v_performance_79),S("activeStage"))?])?)]));
}
Ok(U)
}
// callback @ 251
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_performance_90=caps[0];
let v_slot_93=Cell::new(U);
store(&v_slot_93,arg(args,0));
Ok(B(!c.truth(c.method(c.get(c.val(v_performance_90),S("enabledStages"))?,S("includes"),&[v_slot_93.get()])?)))
}
// callback @ 251
fn v_callback_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___95=Cell::new(U);
let v_slot_96=Cell::new(U);
store(&v___95,arg(args,0));
store(&v_slot_96,arg(args,1));
Ok(v_slot_96.get())
}
// mm712StageOrder @ 250
fn v_mm712StageOrder_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_performance_90=c.slot(U);
c.assign(v_performance_90,arg(args,0));
{
let v_hidden_91=Cell::new(U);
store(&v_hidden_91,c.method(c.method(c.get(c.val(v_performance_90),S("stages"))?,S("map"),&[c.func(v_callback_94,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_92,false,Some(this),&[v_performance_90])])?);
return Ok(c.list(&{let mut v_v_97=Vec::new();v_v_97.extend(c.items(c.get(c.val(v_performance_90),S("enabledStages"))?)?);v_v_97.extend(c.items(v_hidden_91.get())?);v_v_97}));
}
Ok(U)
}
// mm712DecodeLightingEffect @ 261
fn v_mm712DecodeLightingEffect_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_99=Cell::new(U);
store(&v_reply_99,arg(args,0));
{

return Ok(c.obj(&[(S("preset"),c.get(v_reply_99.get(),D(3.0))?),
(S("brightness"),c.get(v_reply_99.get(),D(4.0))?),
(S("speed"),c.method(c.global("Math"),S("min"),&[D(4.0),c.get(v_reply_99.get(),D(5.0))?])?),
(S("color"),c.obj(&[(S("r"),c.get(v_reply_99.get(),D(6.0))?),
(S("g"),c.get(v_reply_99.get(),D(7.0))?),
(S("b"),c.get(v_reply_99.get(),D(8.0))?)]))]));
}
Ok(U)
}
// callback @ 273
fn v_callback_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_106=Cell::new(U);
let v_max_107=Cell::new(U);
store(&v_value_106,arg(args,0));
let v_v_108=arg(args,1);store(&v_max_107,if v_v_108.undef(){D(255.0)}else{v_v_108});
Ok(c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[v_max_107.get(),c.method(c.global("Math"),S("round"),&[v_value_106.get()])?])?])?)
}
// mm712LightingEffectRequest @ 269
fn v_mm712LightingEffectRequest_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportSize_101=Cell::new(U);
let v_mode_102=Cell::new(U);
let v_effect_103=Cell::new(U);
store(&v_reportSize_101,arg(args,0));
store(&v_mode_102,arg(args,1));
store(&v_effect_103,arg(args,2));
{
let v_byte_104=Cell::new(U);
if c.truth({let left=B(c.cmp(v_mode_102.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_LIGHTING_STATIC")?)<0.0);if !c.truth(left){B(c.cmp(v_mode_102.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_LIGHTING_CYCLE")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("MM712 lighting mode "),v_mode_102.get(),S(" takes no parameters.")])])?);
}}
store(&v_byte_104,c.func(v_callback_105,false,Some(this),&[]));
return Ok(c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712Request")?,U,&[v_reportSize_101.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_LIGHTING")?,D(4.0),c.list(&[v_mode_102.get(),c.call(v_byte_104.get(),U,&[c.get(v_effect_103.get(),S("preset"))?])?,c.call(v_byte_104.get(),U,&[c.get(v_effect_103.get(),S("brightness"))?])?,c.call(v_byte_104.get(),U,&[c.get(v_effect_103.get(),S("speed"))?,D(4.0)])?,c.call(v_byte_104.get(),U,&[c.get(c.get(v_effect_103.get(),S("color"))?,S("r"))?])?,c.call(v_byte_104.get(),U,&[c.get(c.get(v_effect_103.get(),S("color"))?,S("g"))?])?,c.call(v_byte_104.get(),U,&[c.get(c.get(v_effect_103.get(),S("color"))?,S("b"))?])?,D(255.0)])])?);
}
Ok(U)
}
// callback @ 327
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_type_117=caps[0];
let v_value_118=caps[1];
let v_code_121=Cell::new(U);
let v_v_122=arg(args,0);store(&v_code_121,c.get(v_v_122,D(1.0))?);
Ok({let left=B(c.eq(c.get(v_code_121.get(),D(0.0))?,c.val(v_type_117)));if c.truth(left){B(c.eq(c.get(v_code_121.get(),D(1.0))?,c.val(v_value_118)))}else{left}})
}
// callback @ 324
fn v_callback_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_block_110=caps[0];
let v_unknown_112=caps[1];
let v_mappings_111=caps[2];
let v_comboButton_113=caps[3];
let v_button_115=Cell::new(U);
let v_index_116=Cell::new(U);
store(&v_button_115,arg(args,0));
store(&v_index_116,arg(args,1));
{
let v_type_117=c.slot(U);
let v_value_118=c.slot(U);
let v_known_119=Cell::new(U);
c.assign(v_type_117,c.get(c.val(v_block_110),c.add(D(1.0),D(c.num(v_index_116.get())*c.num(D(2.0)))))?);
c.assign(v_value_118,c.get(c.val(v_block_110),c.add(D(2.0),D(c.num(v_index_116.get())*c.num(D(2.0)))))?);
store(&v_known_119,c.method(c.list(&{let mut v_v_123=Vec::new();v_v_123.extend(c.items(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_BUTTON_ACTIONS")?)?);v_v_123}),S("find"),&[c.func(v_callback_120,false,Some(this),&[v_type_117,v_value_118])])?);
if c.truth(B(!c.truth(v_known_119.get()))){let _=c.method(c.val(v_unknown_112),S("push"),&[v_button_115.get()])?;}
let _={let obj=c.val(v_mappings_111);let key=v_button_115.get();c.set(obj,key,{let left='v_opt_124: {c.get({let optional=v_known_119.get();if optional.nil(){break 'v_opt_124 U;}optional},D(0.0))?};if left.nil(){{if c.truth(B(c.eq(c.val(v_type_117),D(255.0)))){S("Macro")}else{S("Unknown")}}}else{left}})?};
if c.truth({let left=B(c.eq(c.get(c.val(v_block_110),D(0.0))?,D(1.0)));if c.truth(left){B(c.eq(c.get(c.val(v_block_110),c.add(D(17.0),D(c.num(v_index_116.get())*c.num(D(2.0)))))?,D(254.0)))}else{left}}){let _={c.assign(v_comboButton_113,v_button_115.get())};}
}
Ok(U)
}
// mm712DecodeButtons @ 317
fn v_mm712DecodeButtons_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_110=c.slot(U);
c.assign(v_block_110,arg(args,0));
{
let v_mappings_111=c.slot(U);
let v_unknown_112=c.slot(U);
let v_comboButton_113=c.slot(U);
if c.truth(B(!c.eq(c.get(c.val(v_block_110),S("length"))?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_BUTTONS_SIZE")?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("An MM712 button block is "),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_BUTTONS_SIZE")?,S(" bytes, got "),c.get(c.val(v_block_110),S("length"))?,S(".")])])?);
}}
c.assign(v_mappings_111,c.obj(&[]));
c.assign(v_unknown_112,c.list(&[]));
c.assign(v_comboButton_113,Null);
let _=c.method(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_BUTTONS")?,S("forEach"),&[c.func(v_callback_114,false,Some(this),&[v_block_110,v_unknown_112,v_mappings_111,v_comboButton_113])])?;
return Ok(c.obj(&[(S("mappings"),c.val(v_mappings_111)),
(S("unknown"),c.val(v_unknown_112)),
(S("comboButton"),c.val(v_comboButton_113))]));
}
Ok(U)
}
// mm712SetButtonRequest @ 337
fn v_mm712SetButtonRequest_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportSize_126=Cell::new(U);
let v_button_127=Cell::new(U);
let v_action_128=Cell::new(U);
store(&v_reportSize_126,arg(args,0));
store(&v_button_127,arg(args,1));
store(&v_action_128,arg(args,2));
{
let v_index_129=Cell::new(U);
let v_code_130=Cell::new(U);
store(&v_index_129,c.method(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_BUTTONS")?,S("indexOf"),&[v_button_127.get()])?);
store(&v_code_130,c.method(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_BUTTON_ACTIONS")?,S("get"),&[v_action_128.get()])?);
if c.truth(B(c.cmp(v_index_129.get(),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unknown MM712 button: "),v_button_127.get(),S("")])])?);}
if c.truth(B(!c.truth(v_code_130.get()))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unknown MM712 button action: "),v_action_128.get(),S("")])])?);}
if c.truth(B(c.eq(v_button_127.get(),S("Left")))){return Err(c.new_(c.global("RangeError"),&[S("The MM712 left button cannot be remapped.")])?);}
return Ok(c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712Request")?,U,&[v_reportSize_126.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_BUTTONS")?,D(4.0),c.list(&{let mut v_v_131=Vec::new();v_v_131.push(v_index_129.get());v_v_131.extend(c.items(v_code_130.get())?);v_v_131})])?);
}
Ok(U)
}
