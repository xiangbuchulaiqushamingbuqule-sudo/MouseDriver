// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// coolermaster/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_coolermaster_index","coolermasterEncodePollingCode",c.func(v_coolermasterEncodePollingCode_1,false,None,&[]));
c.define("m_coolermaster_index","coolermasterDecodePollingRateCode",c.func(v_coolermasterDecodePollingRateCode_4,false,None,&[]));
c.define("m_coolermaster_index","coolermasterEncodeDpi",c.func(v_coolermasterEncodeDpi_7,false,None,&[]));
c.define("m_coolermaster_index","coolermasterDecodeDpi",c.func(v_coolermasterDecodeDpi_11,false,None,&[]));
c.define("m_coolermaster_index","normalizePayload",c.func(v_normalizePayload_13,false,None,&[]));
c.define("m_coolermaster_index","coolermasterEncodeHandshake",c.func(v_coolermasterEncodeHandshake_16,false,None,&[]));
c.define("m_coolermaster_index","coolermasterEncodeGetPollingRate",c.func(v_coolermasterEncodeGetPollingRate_18,false,None,&[]));
c.define("m_coolermaster_index","coolermasterEncodeSetPollingRate",c.func(v_coolermasterEncodeSetPollingRate_20,false,None,&[]));
c.define("m_coolermaster_index","coolermasterDecodePollingRate",c.func(v_coolermasterDecodePollingRate_24,false,None,&[]));
c.define("m_coolermaster_index","coolermasterEncodeGetDpiLevel",c.func(v_coolermasterEncodeGetDpiLevel_29,false,None,&[]));
c.define("m_coolermaster_index","coolermasterDecodeDpiLevel",c.func(v_coolermasterDecodeDpiLevel_31,false,None,&[]));
c.define("m_coolermaster_index","coolermasterEncodeGetPerformance",c.func(v_coolermasterEncodeGetPerformance_38,false,None,&[]));
c.define("m_coolermaster_index","coolermasterDecodePerformance",c.func(v_coolermasterDecodePerformance_40,false,None,&[]));
c.define("m_coolermaster_index","coolermasterEncodeSetPerformance",c.func(v_coolermasterEncodeSetPerformance_62,false,None,&[]));
c.define("m_coolermaster_index","coolermasterEncodeGetDebounce",c.func(v_coolermasterEncodeGetDebounce_75,false,None,&[]));
c.define("m_coolermaster_index","coolermasterDecodeDebounce",c.func(v_coolermasterDecodeDebounce_77,false,None,&[]));
c.define("m_coolermaster_index","coolermasterEncodeSetDebounce",c.func(v_coolermasterEncodeSetDebounce_82,false,None,&[]));
c.define("m_coolermaster_index","coolermasterDecodeBreathingSpeed",c.func(v_coolermasterDecodeBreathingSpeed_86,false,None,&[]));
c.define("m_coolermaster_index","coolermasterDecodeColorCycleSpeed",c.func(v_coolermasterDecodeColorCycleSpeed_95,false,None,&[]));
c.define("m_coolermaster_index","coolermasterParseHexColor",c.func(v_coolermasterParseHexColor_104,false,None,&[]));
c.define("m_coolermaster_index","coolermasterToHexColor",c.func(v_coolermasterToHexColor_107,false,None,&[]));
c.define("m_coolermaster_index","coolermasterEncodeGetEffectMode",c.func(v_coolermasterEncodeGetEffectMode_112,false,None,&[]));
c.define("m_coolermaster_index","coolermasterDecodeEffectMode",c.func(v_coolermasterDecodeEffectMode_114,false,None,&[]));
c.define("m_coolermaster_index","coolermasterEncodeSetEffectMode",c.func(v_coolermasterEncodeSetEffectMode_119,false,None,&[]));
c.define("m_coolermaster_index","coolermasterEncodeGetGeneralEffect",c.func(v_coolermasterEncodeGetGeneralEffect_122,false,None,&[]));
c.define("m_coolermaster_index","coolermasterDecodeGeneralEffect",c.func(v_coolermasterDecodeGeneralEffect_125,false,None,&[]));
c.define("m_coolermaster_index","coolermasterEncodeSetGeneralEffect",c.func(v_coolermasterEncodeSetGeneralEffect_130,false,None,&[]));
c.define("m_coolermaster_index","coolermasterEncodeGetCustomEffect",c.func(v_coolermasterEncodeGetCustomEffect_136,false,None,&[]));
c.define("m_coolermaster_index","coolermasterDecodeCustomEffect",c.func(v_coolermasterDecodeCustomEffect_138,false,None,&[]));
c.define("m_coolermaster_index","coolermasterEncodeSetCustomEffect",c.func(v_coolermasterEncodeSetCustomEffect_143,false,None,&[]));
c.define("m_coolermaster_index","COOLERMASTER_VENDOR_ID",D(9494.0));
c.define("m_coolermaster_index","COOLERMASTER_MM711_PRODUCT_ID",D(257.0));
c.define("m_coolermaster_index","COOLERMASTER_USAGE_PAGE",D(65280.0));
c.define("m_coolermaster_index","COOLERMASTER_USAGE",D(1.0));
c.define("m_coolermaster_index","COOLERMASTER_REPORT_ID",D(0.0));
c.define("m_coolermaster_index","COOLERMASTER_PAYLOAD_SIZE",D(64.0));
c.define("m_coolermaster_index","COOLERMASTER_REPORT_SIZE",D(65.0));
c.define("m_coolermaster_index","COOLERMASTER_PRODUCT_IDS",c.list(&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_MM711_PRODUCT_ID")?]));
c.define("m_coolermaster_index","COOLERMASTER_PRODUCT_NAMES",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_MM711_PRODUCT_ID")?,S("Cooler Master MM711")])])])?);
c.define("m_coolermaster_index","COOLERMASTER_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_coolermaster_index","COOLERMASTER_DPI_MIN",D(100.0));
c.define("m_coolermaster_index","COOLERMASTER_DPI_MAX",D(16000.0));
c.define("m_coolermaster_index","COOLERMASTER_DPI_STEP",D(100.0));
c.define("m_coolermaster_index","COOLERMASTER_DPI_STAGE_COUNT",D(7.0));
c.define("m_coolermaster_index","COOLERMASTER_DPI_OPTIONS",c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(160.0))]),c.func(v_callback_147,false,Some(this),&[])])?);
c.define("m_coolermaster_index","COOLERMASTER_CMD_HANDSHAKE_1",D(65.0));
c.define("m_coolermaster_index","COOLERMASTER_CMD_HANDSHAKE_2",D(128.0));
c.define("m_coolermaster_index","COOLERMASTER_CMD_READ",D(82.0));
c.define("m_coolermaster_index","COOLERMASTER_CMD_WRITE",D(81.0));
c.define("m_coolermaster_index","COOLERMASTER_SUB_PERFORMANCE",D(64.0));
c.define("m_coolermaster_index","COOLERMASTER_SUB_DPI_LEVEL",D(155.0));
c.define("m_coolermaster_index","COOLERMASTER_SUB_POLLING",D(240.0));
c.define("m_coolermaster_index","COOLERMASTER_SUB_DEBOUNCE",D(16.0));
c.define("m_coolermaster_index","COOLERMASTER_SUB_EFFECT_MODE",D(40.0));
c.define("m_coolermaster_index","COOLERMASTER_SUB_GENERAL_EFFECT",D(43.0));
c.define("m_coolermaster_index","COOLERMASTER_SUB_CUSTOM_EFFECT",D(168.0));
c.define("m_coolermaster_index","COOLERMASTER_LIGHTING_MODE_STATIC",D(0.0));
c.define("m_coolermaster_index","COOLERMASTER_LIGHTING_MODE_BREATH",D(1.0));
c.define("m_coolermaster_index","COOLERMASTER_LIGHTING_MODE_COLOR_CYCLE",D(2.0));
c.define("m_coolermaster_index","COOLERMASTER_LIGHTING_MODE_INDICATOR",D(4.0));
c.define("m_coolermaster_index","COOLERMASTER_LIGHTING_MODE_CUSTOM",D(176.0));
c.define("m_coolermaster_index","COOLERMASTER_LIGHTING_MODE_OFF",D(254.0));
c.define("m_coolermaster_index","COOLERMASTER_LIGHTING_ZONES",c.list(&[S("Mouse")]));
c.define("m_coolermaster_index","COOLERMASTER_BREATHING_SPEED_MAP",c.obj(&[(S("1"),D(60.0)),
(S("2"),D(55.0)),
(S("3"),D(49.0)),
(S("4"),D(44.0)),
(S("5"),D(38.0))]));
c.define("m_coolermaster_index","COOLERMASTER_COLOR_CYCLE_SPEED_MAP",c.obj(&[(S("1"),D(50.0)),
(S("2"),D(45.0)),
(S("3"),D(40.0)),
(S("4"),D(35.0)),
(S("5"),D(30.0))]));
c.define("m_coolermaster_index","COOLERMASTER_POLLING_RATE_MAP",c.obj(&[(S("1000"),D(1.0)),
(S("500"),D(2.0)),
(S("250"),D(4.0)),
(S("125"),D(8.0))]));
c.define("m_coolermaster_index","COOLERMASTER_POLLING_CODE_MAP",c.obj(&[(S("1"),D(1000.0)),
(S("2"),D(500.0)),
(S("4"),D(250.0)),
(S("8"),D(125.0))]));
Ok(U)
}
// coolermasterEncodePollingCode @ 80
fn v_coolermasterEncodePollingCode_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_2=Cell::new(U);
store(&v_hz_2,arg(args,0));
{
let v_code_3=Cell::new(U);
store(&v_code_3,c.get(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_POLLING_RATE_MAP")?,v_hz_2.get())?);
if c.truth(B(c.eq(v_code_3.get(),U))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported Cooler Master polling rate: "),v_hz_2.get(),S(" Hz")])])?);
}}
return Ok(v_code_3.get());
}
Ok(U)
}
// coolermasterDecodePollingRateCode @ 87
fn v_coolermasterDecodePollingRateCode_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_5=Cell::new(U);
store(&v_code_5,arg(args,0));
{
let v_hz_6=Cell::new(U);
store(&v_hz_6,c.get(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_POLLING_CODE_MAP")?,v_code_5.get())?);
if c.truth(B(c.eq(v_hz_6.get(),U))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unknown Cooler Master polling rate code: 0x"),c.method(v_code_5.get(),S("toString"),&[D(16.0)])?,S("")])])?);
}}
return Ok(v_hz_6.get());
}
Ok(U)
}
// coolermasterEncodeDpi @ 98
fn v_coolermasterEncodeDpi_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_8=Cell::new(U);
store(&v_dpi_8,arg(args,0));
{
let v_clamped_9=Cell::new(U);
let v_rounded_10=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[v_dpi_8.get()])?))){{

return Err(c.new_(c.global("RangeError"),&[S("DPI must be a finite number")])?);
}}
store(&v_clamped_9,c.method(c.global("Math"),S("max"),&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_MIN")?,c.method(c.global("Math"),S("min"),&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_MAX")?,v_dpi_8.get()])?])?);
store(&v_rounded_10,D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_clamped_9.get())/c.num(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_STEP")?))])?)*c.num(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_STEP")?)));
return Ok(D(c.num(D(c.num(v_rounded_10.get())/c.num(D(100.0))))-c.num(D(1.0))));
}
Ok(U)
}
// coolermasterDecodeDpi @ 109
fn v_coolermasterDecodeDpi_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_12=Cell::new(U);
store(&v_code_12,arg(args,0));
{

return Ok(D(c.num(c.add(v_code_12.get(),D(1.0)))*c.num(D(100.0))));
}
Ok(U)
}
// normalizePayload @ 112
fn v_normalizePayload_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_source_14=Cell::new(U);
store(&v_source_14,arg(args,0));
{
let v_bytes_15=Cell::new(U);
store(&v_bytes_15,{if c.truth(B(c.is_a(v_source_14.get(),c.global("Uint8Array")))){v_source_14.get()}else{c.new_(c.global("Uint8Array"),&[c.get(v_source_14.get(),S("buffer"))?,c.get(v_source_14.get(),S("byteOffset"))?,c.get(v_source_14.get(),S("byteLength"))?])?}});
if c.truth({let left=B(c.eq(c.get(v_bytes_15.get(),S("length"))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_REPORT_SIZE")?));if c.truth(left){B(c.eq(c.get(v_bytes_15.get(),D(0.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_REPORT_ID")?))}else{left}}){{

return Ok(c.method(v_bytes_15.get(),S("subarray"),&[D(1.0)])?);
}}
if c.truth(B(c.eq(c.get(v_bytes_15.get(),S("length"))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_PAYLOAD_SIZE")?))){{

return Ok(v_bytes_15.get());
}}
return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid Cooler Master report length: expected 64 or 65 bytes, got "),c.get(v_bytes_15.get(),S("length"))?,S("")])])?);
}
Ok(U)
}
// coolermasterEncodeHandshake @ 125
fn v_coolermasterEncodeHandshake_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buf_17=Cell::new(U);
store(&v_buf_17,c.new_(c.global("Uint8Array"),&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_PAYLOAD_SIZE")?])?);
let _={let obj=v_buf_17.get();let key=D(0.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_HANDSHAKE_1")?)?};
let _={let obj=v_buf_17.get();let key=D(1.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_HANDSHAKE_2")?)?};
return Ok(v_buf_17.get());
}
Ok(U)
}
// coolermasterEncodeGetPollingRate @ 132
fn v_coolermasterEncodeGetPollingRate_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buf_19=Cell::new(U);
store(&v_buf_19,c.new_(c.global("Uint8Array"),&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_PAYLOAD_SIZE")?])?);
let _={let obj=v_buf_19.get();let key=D(0.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_READ")?)?};
let _={let obj=v_buf_19.get();let key=D(1.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_POLLING")?)?};
return Ok(v_buf_19.get());
}
Ok(U)
}
// coolermasterEncodeSetPollingRate @ 139
fn v_coolermasterEncodeSetPollingRate_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_21=Cell::new(U);
store(&v_hz_21,arg(args,0));
{
let v_code_22=Cell::new(U);
let v_buf_23=Cell::new(U);
store(&v_code_22,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodePollingCode")?,U,&[v_hz_21.get()])?);
store(&v_buf_23,c.new_(c.global("Uint8Array"),&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_PAYLOAD_SIZE")?])?);
let _={let obj=v_buf_23.get();let key=D(0.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_WRITE")?)?};
let _={let obj=v_buf_23.get();let key=D(1.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_POLLING")?)?};
let _={let obj=v_buf_23.get();let key=D(2.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_buf_23.get();let key=D(3.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_buf_23.get();let key=D(4.0);c.set(obj,key,v_code_22.get())?};
return Ok(v_buf_23.get());
}
Ok(U)
}
// coolermasterDecodePollingRate @ 150
fn v_coolermasterDecodePollingRate_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_source_25=Cell::new(U);
store(&v_source_25,arg(args,0));
{
let v_payload_26=Cell::new(U);
store(&v_payload_26,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"normalizePayload")?,U,&[v_source_25.get()])?);
if c.truth({let left={let left=B(!c.eq(c.get(v_payload_26.get(),D(0.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_READ")?));if c.truth(left){B(!c.eq(c.get(v_payload_26.get(),D(0.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_WRITE")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_payload_26.get(),D(1.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_POLLING")?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid Cooler Master polling reply: [0x"),'v_opt_27: {{let recv=c.get(v_payload_26.get(),D(0.0))?;if recv.nil(){break 'v_opt_27 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S(", 0x"),'v_opt_28: {{let recv=c.get(v_payload_26.get(),D(1.0))?;if recv.nil(){break 'v_opt_28 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S("]")])])?);
}}
return Ok(c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodePollingRateCode")?,U,&[c.get(v_payload_26.get(),D(4.0))?])?);
}
Ok(U)
}
// coolermasterEncodeGetDpiLevel @ 159
fn v_coolermasterEncodeGetDpiLevel_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buf_30=Cell::new(U);
store(&v_buf_30,c.new_(c.global("Uint8Array"),&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_PAYLOAD_SIZE")?])?);
let _={let obj=v_buf_30.get();let key=D(0.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_READ")?)?};
let _={let obj=v_buf_30.get();let key=D(1.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_DPI_LEVEL")?)?};
return Ok(v_buf_30.get());
}
Ok(U)
}
// coolermasterDecodeDpiLevel @ 166
fn v_coolermasterDecodeDpiLevel_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_source_32=Cell::new(U);
store(&v_source_32,arg(args,0));
{
let v_payload_33=Cell::new(U);
let v_activeDpiStage_34=Cell::new(U);
let v_stageOrder_35=Cell::new(U);
store(&v_payload_33,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"normalizePayload")?,U,&[v_source_32.get()])?);
if c.truth({let left=B(!c.eq(c.get(v_payload_33.get(),D(0.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_READ")?));if !c.truth(left){B(!c.eq(c.get(v_payload_33.get(),D(1.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_DPI_LEVEL")?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Invalid Cooler Master DPI level reply.")])?);
}}
store(&v_activeDpiStage_34,c.get(v_payload_33.get(),D(5.0))?);
store(&v_stageOrder_35,c.list(&[]));
{let v_i_37=Cell::new(U);store(&v_i_37,D(6.0));'v_loop_36: while c.truth(B(c.cmp(v_i_37.get(),D(13.0))<0.0)){c.step()?;'v_loop_36_next: {{

let _=c.method(v_stageOrder_35.get(),S("push"),&[c.get(v_payload_33.get(),v_i_37.get())?])?;
}}let _={let old=v_i_37.get();let new=c.add(old,D(1.0));store(&v_i_37,new);old};}}
return Ok(c.obj(&[(S("activeDpiStage"),v_activeDpiStage_34.get()),
(S("stageOrder"),v_stageOrder_35.get())]));
}
Ok(U)
}
// coolermasterEncodeGetPerformance @ 179
fn v_coolermasterEncodeGetPerformance_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buf_39=Cell::new(U);
store(&v_buf_39,c.new_(c.global("Uint8Array"),&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_PAYLOAD_SIZE")?])?);
let _={let obj=v_buf_39.get();let key=D(0.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_READ")?)?};
let _={let obj=v_buf_39.get();let key=D(1.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_PERFORMANCE")?)?};
return Ok(v_buf_39.get());
}
Ok(U)
}
// coolermasterDecodePerformance @ 188
fn v_coolermasterDecodePerformance_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_source_41=Cell::new(U);
store(&v_source_41,arg(args,0));
{
let v_payload_42=Cell::new(U);
let v_activeDpiStage_43=Cell::new(U);
let v_stageCount_44=Cell::new(U);
let v_dpiStages_45=Cell::new(U);
let v_dpiStagesY_46=Cell::new(U);
let v_currentDpi_47=Cell::new(U);
let v_currentDpiY_48=Cell::new(U);
let v_rawAngleTune_49=Cell::new(U);
let v_angleTuning_50=Cell::new(U);
let v_flags_51=Cell::new(U);
let v_angleSnapping_52=Cell::new(U);
let v_liftOffDistance_53=Cell::new(U);
let v_pixelThreshold_54=Cell::new(U);
let v_minSqRun_55=Cell::new(U);
store(&v_payload_42,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"normalizePayload")?,U,&[v_source_41.get()])?);
if c.truth({let left={let left=B(!c.eq(c.get(v_payload_42.get(),D(0.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_READ")?));if c.truth(left){B(!c.eq(c.get(v_payload_42.get(),D(0.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_WRITE")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_payload_42.get(),D(1.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_PERFORMANCE")?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid Cooler Master performance reply: [0x"),'v_opt_56: {{let recv=c.get(v_payload_42.get(),D(0.0))?;if recv.nil(){break 'v_opt_56 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S(", 0x"),'v_opt_57: {{let recv=c.get(v_payload_42.get(),D(1.0))?;if recv.nil(){break 'v_opt_57 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S("]")])])?);
}}
store(&v_activeDpiStage_43,c.get(v_payload_42.get(),D(4.0))?);
store(&v_stageCount_44,c.get(v_payload_42.get(),D(5.0))?);
store(&v_dpiStages_45,c.list(&[]));
{let v_i_59=Cell::new(U);store(&v_i_59,D(0.0));'v_loop_58: while c.truth(B(c.cmp(v_i_59.get(),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_STAGE_COUNT")?)<0.0)){c.step()?;'v_loop_58_next: {{

let _=c.method(v_dpiStages_45.get(),S("push"),&[c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodeDpi")?,U,&[c.get(v_payload_42.get(),c.add(D(6.0),v_i_59.get()))?])?])?;
}}let _={let old=v_i_59.get();let new=c.add(old,D(1.0));store(&v_i_59,new);old};}}
store(&v_dpiStagesY_46,c.list(&[]));
{let v_i_61=Cell::new(U);store(&v_i_61,D(0.0));'v_loop_60: while c.truth(B(c.cmp(v_i_61.get(),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_STAGE_COUNT")?)<0.0)){c.step()?;'v_loop_60_next: {{

let _=c.method(v_dpiStagesY_46.get(),S("push"),&[c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodeDpi")?,U,&[c.get(v_payload_42.get(),c.add(D(13.0),v_i_61.get()))?])?])?;
}}let _={let old=v_i_61.get();let new=c.add(old,D(1.0));store(&v_i_61,new);old};}}
store(&v_currentDpi_47,{let left=c.get(v_dpiStages_45.get(),v_activeDpiStage_43.get())?;if left.nil(){c.get(v_dpiStages_45.get(),D(0.0))?}else{left}});
store(&v_currentDpiY_48,{let left=c.get(v_dpiStagesY_46.get(),v_activeDpiStage_43.get())?;if left.nil(){c.get(v_dpiStagesY_46.get(),D(0.0))?}else{left}});
store(&v_rawAngleTune_49,c.get(v_payload_42.get(),D(27.0))?);
store(&v_angleTuning_50,D((c.int(D((c.int(v_rawAngleTune_49.get())<<(c.int(D(24.0))&31))as f64))>>(c.int(D(24.0))&31))as f64));
store(&v_flags_51,c.get(v_payload_42.get(),D(28.0))?);
store(&v_angleSnapping_52,B(c.eq(D((c.int(v_flags_51.get())&c.int(D(1.0)))as f64),D(1.0))));
store(&v_liftOffDistance_53,{if c.truth(B(c.eq(D((c.int(v_flags_51.get())&c.int(D(6.0)))as f64),D(6.0)))){S("High")}else{S("Low")}});
store(&v_pixelThreshold_54,c.get(v_payload_42.get(),D(29.0))?);
store(&v_minSqRun_55,c.get(v_payload_42.get(),D(30.0))?);
return Ok(c.obj(&[(S("activeDpiStage"),v_activeDpiStage_43.get()),
(S("stageCount"),v_stageCount_44.get()),
(S("dpiStages"),v_dpiStages_45.get()),
(S("dpiStagesY"),v_dpiStagesY_46.get()),
(S("currentDpi"),v_currentDpi_47.get()),
(S("currentDpiY"),v_currentDpiY_48.get()),
(S("angleTuning"),v_angleTuning_50.get()),
(S("angleSnapping"),v_angleSnapping_52.get()),
(S("liftOffDistance"),v_liftOffDistance_53.get()),
(S("pixelThreshold"),v_pixelThreshold_54.get()),
(S("minSqRun"),v_minSqRun_55.get()),
(S("rawPayload"),c.new_(c.global("Uint8Array"),&[v_payload_42.get()])?)]));
}
Ok(U)
}
// coolermasterEncodeSetPerformance @ 235
fn v_coolermasterEncodeSetPerformance_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_update_63=Cell::new(U);
let v_baseFrame_64=Cell::new(U);
store(&v_update_63,arg(args,0));
store(&v_baseFrame_64,arg(args,1));
{
let v_buf_65=Cell::new(U);
let v_currentFlags_66=Cell::new(U);
store(&v_buf_65,c.new_(c.global("Uint8Array"),&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_PAYLOAD_SIZE")?])?);
if c.truth(v_baseFrame_64.get()){{
let v_base_67=Cell::new(U);
store(&v_base_67,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"normalizePayload")?,U,&[v_baseFrame_64.get()])?);
let _=c.method(v_buf_65.get(),S("set"),&[v_base_67.get()])?;
}}
let _={let obj=v_buf_65.get();let key=D(0.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_WRITE")?)?};
let _={let obj=v_buf_65.get();let key=D(1.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_PERFORMANCE")?)?};
if c.truth(B(!c.eq(c.get(v_update_63.get(),S("activeDpiStage"))?,U))){{

if c.truth({let left=B(c.cmp(c.get(v_update_63.get(),S("activeDpiStage"))?,D(0.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_update_63.get(),S("activeDpiStage"))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Active DPI stage must be 0-"),D(c.num(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_STAGE_COUNT")?)-c.num(D(1.0))),S("")])])?);
}}
let _={let obj=v_buf_65.get();let key=D(4.0);c.set(obj,key,c.get(v_update_63.get(),S("activeDpiStage"))?)?};
}}
if c.truth(B(!c.eq(c.get(v_update_63.get(),S("stageCount"))?,U))){{

let _={let obj=v_buf_65.get();let key=D(5.0);c.set(obj,key,c.get(v_update_63.get(),S("stageCount"))?)?};
}}else{if c.truth(B(!c.truth(v_baseFrame_64.get()))){{

let _={let obj=v_buf_65.get();let key=D(5.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_STAGE_COUNT")?)?};
}}}
if c.truth(c.get(v_update_63.get(),S("dpiStages"))?){{

{let v_i_69=Cell::new(U);store(&v_i_69,D(0.0));'v_loop_68: while c.truth({let left=B(c.cmp(v_i_69.get(),c.get(c.get(v_update_63.get(),S("dpiStages"))?,S("length"))?)<0.0);if c.truth(left){B(c.cmp(v_i_69.get(),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_STAGE_COUNT")?)<0.0)}else{left}}){c.step()?;'v_loop_68_next: {{

let _={let obj=v_buf_65.get();let key=c.add(D(6.0),v_i_69.get());c.set(obj,key,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeDpi")?,U,&[c.get(c.get(v_update_63.get(),S("dpiStages"))?,v_i_69.get())?])?)?};
}}let _={let old=v_i_69.get();let new=c.add(old,D(1.0));store(&v_i_69,new);old};}}
}}
if c.truth(c.get(v_update_63.get(),S("dpiStagesY"))?){{

{let v_i_71=Cell::new(U);store(&v_i_71,D(0.0));'v_loop_70: while c.truth({let left=B(c.cmp(v_i_71.get(),c.get(c.get(v_update_63.get(),S("dpiStagesY"))?,S("length"))?)<0.0);if c.truth(left){B(c.cmp(v_i_71.get(),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_STAGE_COUNT")?)<0.0)}else{left}}){c.step()?;'v_loop_70_next: {{

let _={let obj=v_buf_65.get();let key=c.add(D(13.0),v_i_71.get());c.set(obj,key,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeDpi")?,U,&[c.get(c.get(v_update_63.get(),S("dpiStagesY"))?,v_i_71.get())?])?)?};
}}let _={let old=v_i_71.get();let new=c.add(old,D(1.0));store(&v_i_71,new);old};}}
}}else{if c.truth({let left=c.get(v_update_63.get(),S("dpiStages"))?;if c.truth(left){B(!c.truth(v_baseFrame_64.get()))}else{left}}){{

{let v_i_73=Cell::new(U);store(&v_i_73,D(0.0));'v_loop_72: while c.truth({let left=B(c.cmp(v_i_73.get(),c.get(c.get(v_update_63.get(),S("dpiStages"))?,S("length"))?)<0.0);if c.truth(left){B(c.cmp(v_i_73.get(),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_STAGE_COUNT")?)<0.0)}else{left}}){c.step()?;'v_loop_72_next: {{

let _={let obj=v_buf_65.get();let key=c.add(D(13.0),v_i_73.get());c.set(obj,key,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeDpi")?,U,&[c.get(c.get(v_update_63.get(),S("dpiStages"))?,v_i_73.get())?])?)?};
}}let _={let old=v_i_73.get();let new=c.add(old,D(1.0));store(&v_i_73,new);old};}}
}}}
if c.truth(B(!c.eq(c.get(v_update_63.get(),S("angleTuning"))?,U))){{
let v_clamped_74=Cell::new(U);
store(&v_clamped_74,c.method(c.global("Math"),S("max"),&[D(-c.num(D(30.0))),c.method(c.global("Math"),S("min"),&[D(30.0),c.get(v_update_63.get(),S("angleTuning"))?])?])?);
let _={let obj=v_buf_65.get();let key=D(27.0);c.set(obj,key,D((c.int(v_clamped_74.get())&c.int(D(255.0)))as f64))?};
}}
store(&v_currentFlags_66,c.get(v_buf_65.get(),D(28.0))?);
if c.truth(B(!c.eq(c.get(v_update_63.get(),S("angleSnapping"))?,U))){{

let _={store(&v_currentFlags_66,{if c.truth(c.get(v_update_63.get(),S("angleSnapping"))?){D((c.int(v_currentFlags_66.get())|c.int(D(1.0)))as f64)}else{D((c.int(v_currentFlags_66.get())&c.int(D((!c.int(D(1.0)))as f64)))as f64)}})};
}}
if c.truth(B(!c.eq(c.get(v_update_63.get(),S("liftOffDistance"))?,U))){{

if c.truth(B(c.eq(c.get(v_update_63.get(),S("liftOffDistance"))?,S("High")))){{

let _={store(&v_currentFlags_66,D((c.int(D((c.int(v_currentFlags_66.get())&c.int(D((!c.int(D(6.0)))as f64)))as f64))|c.int(D(6.0)))as f64))};
}}else{{

let _={store(&v_currentFlags_66,D((c.int(D((c.int(v_currentFlags_66.get())&c.int(D((!c.int(D(6.0)))as f64)))as f64))|c.int(D(2.0)))as f64))};
}}
}}
let _={let obj=v_buf_65.get();let key=D(28.0);c.set(obj,key,v_currentFlags_66.get())?};
if c.truth(B(!c.truth(v_baseFrame_64.get()))){{

let _={let obj=v_buf_65.get();let key=D(29.0);c.set(obj,key,D(10.0))?};
let _={let obj=v_buf_65.get();let key=D(30.0);c.set(obj,key,D(6.0))?};
}}
return Ok(v_buf_65.get());
}
Ok(U)
}
// coolermasterEncodeGetDebounce @ 294
fn v_coolermasterEncodeGetDebounce_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buf_76=Cell::new(U);
store(&v_buf_76,c.new_(c.global("Uint8Array"),&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_PAYLOAD_SIZE")?])?);
let _={let obj=v_buf_76.get();let key=D(0.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_READ")?)?};
let _={let obj=v_buf_76.get();let key=D(1.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_DEBOUNCE")?)?};
return Ok(v_buf_76.get());
}
Ok(U)
}
// coolermasterDecodeDebounce @ 301
fn v_coolermasterDecodeDebounce_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_source_78=Cell::new(U);
store(&v_source_78,arg(args,0));
{
let v_payload_79=Cell::new(U);
store(&v_payload_79,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"normalizePayload")?,U,&[v_source_78.get()])?);
if c.truth({let left={let left=B(!c.eq(c.get(v_payload_79.get(),D(0.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_READ")?));if c.truth(left){B(!c.eq(c.get(v_payload_79.get(),D(0.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_WRITE")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_payload_79.get(),D(1.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_DEBOUNCE")?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid Cooler Master debounce reply: [0x"),'v_opt_80: {{let recv=c.get(v_payload_79.get(),D(0.0))?;if recv.nil(){break 'v_opt_80 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S(", 0x"),'v_opt_81: {{let recv=c.get(v_payload_79.get(),D(1.0))?;if recv.nil(){break 'v_opt_81 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S("]")])])?);
}}
return Ok(c.get(v_payload_79.get(),D(12.0))?);
}
Ok(U)
}
// coolermasterEncodeSetDebounce @ 310
fn v_coolermasterEncodeSetDebounce_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_debounceMs_83=Cell::new(U);
let v_baseFrame_84=Cell::new(U);
store(&v_debounceMs_83,arg(args,0));
store(&v_baseFrame_84,arg(args,1));
{
let v_buf_85=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_debounceMs_83.get()])?));if !c.truth(left){B(c.cmp(v_debounceMs_83.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_debounceMs_83.get(),D(32.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Cooler Master debounce time must be an integer between 1 and 32 ms.")])?);
}}
store(&v_buf_85,c.new_(c.global("Uint8Array"),&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_PAYLOAD_SIZE")?])?);
if c.truth(v_baseFrame_84.get()){{

let _=c.method(v_buf_85.get(),S("set"),&[c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"normalizePayload")?,U,&[v_baseFrame_84.get()])?])?;
}}
let _={let obj=v_buf_85.get();let key=D(0.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_WRITE")?)?};
let _={let obj=v_buf_85.get();let key=D(1.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_DEBOUNCE")?)?};
let _={let obj=v_buf_85.get();let key=D(12.0);c.set(obj,key,v_debounceMs_83.get())?};
let _={let obj=v_buf_85.get();let key=D(16.0);c.set(obj,key,v_debounceMs_83.get())?};
return Ok(v_buf_85.get());
}
Ok(U)
}
// coolermasterDecodeBreathingSpeed @ 324
fn v_coolermasterDecodeBreathingSpeed_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wireVal_87=Cell::new(U);
store(&v_wireVal_87,arg(args,0));
{
let v_bestLevel_88=Cell::new(U);
let v_bestDiff_89=Cell::new(U);
store(&v_bestLevel_88,D(3.0));
store(&v_bestDiff_89,D(f64::INFINITY));
{'v_loop_90: for elem in c.items(c.method(c.global("Object"),S("entries"),&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_BREATHING_SPEED_MAP")?])?)?{c.step()?;let v_lvlStr_91=Cell::new(U);
let v_val_92=Cell::new(U);let v_v_93=elem;store(&v_lvlStr_91,c.get(v_v_93,D(0.0))?);store(&v_val_92,c.get(v_v_93,D(1.0))?);'v_loop_90_next: {{
let v_diff_94=Cell::new(U);
store(&v_diff_94,c.method(c.global("Math"),S("abs"),&[D(c.num(v_val_92.get())-c.num(v_wireVal_87.get()))])?);
if c.truth(B(c.cmp(v_diff_94.get(),v_bestDiff_89.get())<0.0)){{

let _={store(&v_bestDiff_89,v_diff_94.get())};
let _={store(&v_bestLevel_88,c.call(c.global("Number"),U,&[v_lvlStr_91.get()])?)};
}}
}}}}
return Ok(v_bestLevel_88.get());
}
Ok(U)
}
// coolermasterDecodeColorCycleSpeed @ 336
fn v_coolermasterDecodeColorCycleSpeed_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wireVal_96=Cell::new(U);
store(&v_wireVal_96,arg(args,0));
{
let v_bestLevel_97=Cell::new(U);
let v_bestDiff_98=Cell::new(U);
store(&v_bestLevel_97,D(3.0));
store(&v_bestDiff_98,D(f64::INFINITY));
{'v_loop_99: for elem in c.items(c.method(c.global("Object"),S("entries"),&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_COLOR_CYCLE_SPEED_MAP")?])?)?{c.step()?;let v_lvlStr_100=Cell::new(U);
let v_val_101=Cell::new(U);let v_v_102=elem;store(&v_lvlStr_100,c.get(v_v_102,D(0.0))?);store(&v_val_101,c.get(v_v_102,D(1.0))?);'v_loop_99_next: {{
let v_diff_103=Cell::new(U);
store(&v_diff_103,c.method(c.global("Math"),S("abs"),&[D(c.num(v_val_101.get())-c.num(v_wireVal_96.get()))])?);
if c.truth(B(c.cmp(v_diff_103.get(),v_bestDiff_98.get())<0.0)){{

let _={store(&v_bestDiff_98,v_diff_103.get())};
let _={store(&v_bestLevel_97,c.call(c.global("Number"),U,&[v_lvlStr_100.get()])?)};
}}
}}}}
return Ok(v_bestLevel_97.get());
}
Ok(U)
}
// coolermasterParseHexColor @ 349
fn v_coolermasterParseHexColor_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_105=Cell::new(U);
store(&v_color_105,arg(args,0));
{
let v_clean_106=Cell::new(U);
if c.truth({let left=B(!c.truth(v_color_105.get()));if !c.truth(left){B(!c.truth(c.method(v_color_105.get(),S("startsWith"),&[S("#")])?))}else{left}}){{

return Ok(c.obj(&[(S("r"),D(255.0)),
(S("g"),D(0.0)),
(S("b"),D(0.0))]));
}}
store(&v_clean_106,c.method(v_color_105.get(),S("slice"),&[D(1.0)])?);
if c.truth(B(c.eq(c.get(v_clean_106.get(),S("length"))?,D(6.0)))){{

return Ok(c.obj(&[(S("r"),{let left=c.method(c.global("Number"),S("parseInt"),&[c.method(v_clean_106.get(),S("slice"),&[D(0.0),D(2.0)])?,D(16.0)])?;if !c.truth(left){D(0.0)}else{left}}),
(S("g"),{let left=c.method(c.global("Number"),S("parseInt"),&[c.method(v_clean_106.get(),S("slice"),&[D(2.0),D(4.0)])?,D(16.0)])?;if !c.truth(left){D(0.0)}else{left}}),
(S("b"),{let left=c.method(c.global("Number"),S("parseInt"),&[c.method(v_clean_106.get(),S("slice"),&[D(4.0),D(6.0)])?,D(16.0)])?;if !c.truth(left){D(0.0)}else{left}})]));
}}
return Ok(c.obj(&[(S("r"),D(255.0)),
(S("g"),D(0.0)),
(S("b"),D(0.0))]));
}
Ok(U)
}
// callback @ 365
fn v_callback_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_n_111=Cell::new(U);
store(&v_n_111,arg(args,0));
Ok(c.method(c.method(c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(255.0),c.method(c.global("Math"),S("round"),&[v_n_111.get()])?])?])?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// coolermasterToHexColor @ 364
fn v_coolermasterToHexColor_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rgb_108=Cell::new(U);
store(&v_rgb_108,arg(args,0));
{
let v_hexByte_109=Cell::new(U);
store(&v_hexByte_109,c.func(v_callback_110,false,Some(this),&[]));
return Ok(c.concat(&[S("#"),c.call(v_hexByte_109.get(),U,&[c.get(v_rgb_108.get(),S("r"))?])?,S(""),c.call(v_hexByte_109.get(),U,&[c.get(v_rgb_108.get(),S("g"))?])?,S(""),c.call(v_hexByte_109.get(),U,&[c.get(v_rgb_108.get(),S("b"))?])?,S("")]));
}
Ok(U)
}
// coolermasterEncodeGetEffectMode @ 369
fn v_coolermasterEncodeGetEffectMode_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buf_113=Cell::new(U);
store(&v_buf_113,c.new_(c.global("Uint8Array"),&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_PAYLOAD_SIZE")?])?);
let _={let obj=v_buf_113.get();let key=D(0.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_READ")?)?};
let _={let obj=v_buf_113.get();let key=D(1.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_EFFECT_MODE")?)?};
return Ok(v_buf_113.get());
}
Ok(U)
}
// coolermasterDecodeEffectMode @ 376
fn v_coolermasterDecodeEffectMode_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_source_115=Cell::new(U);
store(&v_source_115,arg(args,0));
{
let v_payload_116=Cell::new(U);
store(&v_payload_116,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"normalizePayload")?,U,&[v_source_115.get()])?);
if c.truth({let left={let left=B(!c.eq(c.get(v_payload_116.get(),D(0.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_READ")?));if c.truth(left){B(!c.eq(c.get(v_payload_116.get(),D(0.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_WRITE")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_payload_116.get(),D(1.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_EFFECT_MODE")?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid Cooler Master effect mode reply: [0x"),'v_opt_117: {{let recv=c.get(v_payload_116.get(),D(0.0))?;if recv.nil(){break 'v_opt_117 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S(", 0x"),'v_opt_118: {{let recv=c.get(v_payload_116.get(),D(1.0))?;if recv.nil(){break 'v_opt_118 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S("]")])])?);
}}
return Ok(c.get(v_payload_116.get(),D(4.0))?);
}
Ok(U)
}
// coolermasterEncodeSetEffectMode @ 385
fn v_coolermasterEncodeSetEffectMode_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_modeId_120=Cell::new(U);
store(&v_modeId_120,arg(args,0));
{
let v_buf_121=Cell::new(U);
store(&v_buf_121,c.new_(c.global("Uint8Array"),&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_PAYLOAD_SIZE")?])?);
let _={let obj=v_buf_121.get();let key=D(0.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_WRITE")?)?};
let _={let obj=v_buf_121.get();let key=D(1.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_EFFECT_MODE")?)?};
let _={let obj=v_buf_121.get();let key=D(4.0);c.set(obj,key,D((c.int(v_modeId_120.get())&c.int(D(255.0)))as f64))?};
return Ok(v_buf_121.get());
}
Ok(U)
}
// coolermasterEncodeGetGeneralEffect @ 393
fn v_coolermasterEncodeGetGeneralEffect_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_modeId_123=Cell::new(U);
store(&v_modeId_123,arg(args,0));
{
let v_buf_124=Cell::new(U);
store(&v_buf_124,c.new_(c.global("Uint8Array"),&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_PAYLOAD_SIZE")?])?);
let _={let obj=v_buf_124.get();let key=D(0.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_READ")?)?};
let _={let obj=v_buf_124.get();let key=D(1.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_GENERAL_EFFECT")?)?};
let _={let obj=v_buf_124.get();let key=D(4.0);c.set(obj,key,D((c.int(v_modeId_123.get())&c.int(D(255.0)))as f64))?};
return Ok(v_buf_124.get());
}
Ok(U)
}
// coolermasterDecodeGeneralEffect @ 401
fn v_coolermasterDecodeGeneralEffect_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_source_126=Cell::new(U);
store(&v_source_126,arg(args,0));
{
let v_payload_127=Cell::new(U);
store(&v_payload_127,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"normalizePayload")?,U,&[v_source_126.get()])?);
if c.truth({let left={let left=B(!c.eq(c.get(v_payload_127.get(),D(0.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_READ")?));if c.truth(left){B(!c.eq(c.get(v_payload_127.get(),D(0.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_WRITE")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_payload_127.get(),D(1.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_GENERAL_EFFECT")?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid Cooler Master general effect reply: [0x"),'v_opt_128: {{let recv=c.get(v_payload_127.get(),D(0.0))?;if recv.nil(){break 'v_opt_128 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S(", 0x"),'v_opt_129: {{let recv=c.get(v_payload_127.get(),D(1.0))?;if recv.nil(){break 'v_opt_129 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S("]")])])?);
}}
return Ok(c.obj(&[(S("modeId"),c.get(v_payload_127.get(),D(4.0))?),
(S("speedCode"),c.get(v_payload_127.get(),D(5.0))?),
(S("random"),B(!c.eq(D((c.int(c.get(v_payload_127.get(),D(6.0))?)&c.int(D(128.0)))as f64),D(0.0)))),
(S("brightness"),c.get(v_payload_127.get(),D(9.0))?),
(S("color"),c.obj(&[(S("r"),c.get(v_payload_127.get(),D(10.0))?),
(S("g"),c.get(v_payload_127.get(),D(11.0))?),
(S("b"),c.get(v_payload_127.get(),D(12.0))?)]))]));
}
Ok(U)
}
// coolermasterEncodeSetGeneralEffect @ 420
fn v_coolermasterEncodeSetGeneralEffect_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_131=Cell::new(U);
store(&v_config_131,arg(args,0));
{
let v_buf_132=Cell::new(U);
store(&v_buf_132,c.new_(c.global("Uint8Array"),&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_PAYLOAD_SIZE")?])?);
let _={let obj=v_buf_132.get();let key=D(0.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_WRITE")?)?};
let _={let obj=v_buf_132.get();let key=D(1.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_GENERAL_EFFECT")?)?};
let _={let obj=v_buf_132.get();let key=D(4.0);c.set(obj,key,D((c.int(c.get(v_config_131.get(),S("modeId"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_buf_132.get();let key=D(5.0);c.set(obj,key,D((c.int({let left=c.get(v_config_131.get(),S("speedCode"))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64))?};
let _={let obj=v_buf_132.get();let key=D(6.0);c.set(obj,key,{if c.truth(c.get(v_config_131.get(),S("random"))?){D(160.0)}else{{if c.truth(B(c.eq(c.get(v_config_131.get(),S("modeId"))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_LIGHTING_MODE_BREATH")?))){D(32.0)}else{D(0.0)}}}})?};
let _={let obj=v_buf_132.get();let key=D(7.0);c.set(obj,key,D(255.0))?};
let _={let obj=v_buf_132.get();let key=D(8.0);c.set(obj,key,D(255.0))?};
let _={let obj=v_buf_132.get();let key=D(9.0);c.set(obj,key,D((c.int({let left=c.get(v_config_131.get(),S("brightness"))?;if left.nil(){D(255.0)}else{left}})&c.int(D(255.0)))as f64))?};
let _={let obj=v_buf_132.get();let key=D(10.0);c.set(obj,key,D((c.int({let left='v_opt_133: {c.get({let optional=c.get(v_config_131.get(),S("color"))?;if optional.nil(){break 'v_opt_133 U;}optional},S("r"))?};if left.nil(){D(255.0)}else{left}})&c.int(D(255.0)))as f64))?};
let _={let obj=v_buf_132.get();let key=D(11.0);c.set(obj,key,D((c.int({let left='v_opt_134: {c.get({let optional=c.get(v_config_131.get(),S("color"))?;if optional.nil(){break 'v_opt_134 U;}optional},S("g"))?};if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64))?};
let _={let obj=v_buf_132.get();let key=D(12.0);c.set(obj,key,D((c.int({let left='v_opt_135: {c.get({let optional=c.get(v_config_131.get(),S("color"))?;if optional.nil(){break 'v_opt_135 U;}optional},S("b"))?};if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64))?};
return Ok(v_buf_132.get());
}
Ok(U)
}
// coolermasterEncodeGetCustomEffect @ 436
fn v_coolermasterEncodeGetCustomEffect_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buf_137=Cell::new(U);
store(&v_buf_137,c.new_(c.global("Uint8Array"),&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_PAYLOAD_SIZE")?])?);
let _={let obj=v_buf_137.get();let key=D(0.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_READ")?)?};
let _={let obj=v_buf_137.get();let key=D(1.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_CUSTOM_EFFECT")?)?};
return Ok(v_buf_137.get());
}
Ok(U)
}
// coolermasterDecodeCustomEffect @ 443
fn v_coolermasterDecodeCustomEffect_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_source_139=Cell::new(U);
store(&v_source_139,arg(args,0));
{
let v_payload_140=Cell::new(U);
store(&v_payload_140,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"normalizePayload")?,U,&[v_source_139.get()])?);
if c.truth({let left={let left=B(!c.eq(c.get(v_payload_140.get(),D(0.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_READ")?));if c.truth(left){B(!c.eq(c.get(v_payload_140.get(),D(0.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_WRITE")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_payload_140.get(),D(1.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_CUSTOM_EFFECT")?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid Cooler Master custom effect reply: [0x"),'v_opt_141: {{let recv=c.get(v_payload_140.get(),D(0.0))?;if recv.nil(){break 'v_opt_141 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S(", 0x"),'v_opt_142: {{let recv=c.get(v_payload_140.get(),D(1.0))?;if recv.nil(){break 'v_opt_142 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S("]")])])?);
}}
return Ok(c.obj(&[(S("wheel"),c.obj(&[(S("r"),c.get(v_payload_140.get(),D(4.0))?),
(S("g"),c.get(v_payload_140.get(),D(5.0))?),
(S("b"),c.get(v_payload_140.get(),D(6.0))?)])),
(S("logo"),c.obj(&[(S("r"),c.get(v_payload_140.get(),D(7.0))?),
(S("g"),c.get(v_payload_140.get(),D(8.0))?),
(S("b"),c.get(v_payload_140.get(),D(9.0))?)]))]));
}
Ok(U)
}
// coolermasterEncodeSetCustomEffect @ 463
fn v_coolermasterEncodeSetCustomEffect_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wheel_144=Cell::new(U);
let v_logo_145=Cell::new(U);
store(&v_wheel_144,arg(args,0));
store(&v_logo_145,arg(args,1));
{
let v_buf_146=Cell::new(U);
store(&v_buf_146,c.new_(c.global("Uint8Array"),&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_PAYLOAD_SIZE")?])?);
let _={let obj=v_buf_146.get();let key=D(0.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_WRITE")?)?};
let _={let obj=v_buf_146.get();let key=D(1.0);c.set(obj,key,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_SUB_CUSTOM_EFFECT")?)?};
let _={let obj=v_buf_146.get();let key=D(4.0);c.set(obj,key,D((c.int(c.get(v_wheel_144.get(),S("r"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_buf_146.get();let key=D(5.0);c.set(obj,key,D((c.int(c.get(v_wheel_144.get(),S("g"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_buf_146.get();let key=D(6.0);c.set(obj,key,D((c.int(c.get(v_wheel_144.get(),S("b"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_buf_146.get();let key=D(7.0);c.set(obj,key,D((c.int(c.get(v_logo_145.get(),S("r"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_buf_146.get();let key=D(8.0);c.set(obj,key,D((c.int(c.get(v_logo_145.get(),S("g"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_buf_146.get();let key=D(9.0);c.set(obj,key,D((c.int(c.get(v_logo_145.get(),S("b"))?)&c.int(D(255.0)))as f64))?};
return Ok(v_buf_146.get());
}
Ok(U)
}
// callback @ 32
fn v_callback_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___148=Cell::new(U);
let v_i_149=Cell::new(U);
store(&v___148,arg(args,0));
store(&v_i_149,arg(args,1));
Ok(D(c.num(c.add(v_i_149.get(),D(1.0)))*c.num(D(100.0))))
}
