// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// bloody/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_bloody_index","bloodyPollingCodeToHz",c.func(v_bloodyPollingCodeToHz_1,false,None,&[]));
c.define("m_bloody_index","bloodyHzToPollingCode",c.func(v_bloodyHzToPollingCode_4,false,None,&[]));
c.define("m_bloody_index","bloodyBuildSensitivityQuery",c.func(v_bloodyBuildSensitivityQuery_7,false,None,&[]));
c.define("m_bloody_index","bloodyBuildPollingQuery",c.func(v_bloodyBuildPollingQuery_9,false,None,&[]));
c.define("m_bloody_index","bloodyBuildDeviceQuery",c.func(v_bloodyBuildDeviceQuery_11,false,None,&[]));
c.define("m_bloody_index","bloodyBuildBacklightQuery",c.func(v_bloodyBuildBacklightQuery_13,false,None,&[]));
c.define("m_bloody_index","bloodyBuildSetBacklight",c.func(v_bloodyBuildSetBacklight_15,false,None,&[]));
c.define("m_bloody_index","bloodyBuildSaveCommand",c.func(v_bloodyBuildSaveCommand_18,false,None,&[]));
c.define("m_bloody_index","bloodyValidateDpi",c.func(v_bloodyValidateDpi_20,false,None,&[]));
c.define("m_bloody_index","bloodyDpiToRawStep",c.func(v_bloodyDpiToRawStep_22,false,None,&[]));
c.define("m_bloody_index","bloodyBuildSetDpi",c.func(v_bloodyBuildSetDpi_29,false,None,&[]));
c.define("m_bloody_index","bloodyDecodeDeviceStatus",c.func(v_bloodyDecodeDeviceStatus_38,false,None,&[]));
c.define("m_bloody_index","bloodyBuildSensitivitySet",c.func(v_bloodyBuildSensitivitySet_42,false,None,&[]));
c.define("m_bloody_index","bloodyBuildFlashUnlock",c.func(v_bloodyBuildFlashUnlock_57,false,None,&[]));
c.define("m_bloody_index","bloodyBuildFlashChunk",c.func(v_bloodyBuildFlashChunk_60,false,None,&[]));
c.define("m_bloody_index","bloodyBuildFlashMagicCommit",c.func(v_bloodyBuildFlashMagicCommit_66,false,None,&[]));
c.define("m_bloody_index","bloodyBuildFlashReset",c.func(v_bloodyBuildFlashReset_70,false,None,&[]));
c.define("m_bloody_index","bloodyIsValidFlashSector",c.func(v_bloodyIsValidFlashSector_72,false,None,&[]));
c.define("m_bloody_index","bloodyBuildFlashReadChunk",c.func(v_bloodyBuildFlashReadChunk_77,false,None,&[]));
c.define("m_bloody_index","bloodyParseFlashReadChunk",c.func(v_bloodyParseFlashReadChunk_82,false,None,&[]));
c.define("m_bloody_index","bloodyBuildFlashSector",c.func(v_bloodyBuildFlashSector_85,false,None,&[]));
c.define("m_bloody_index","bloodyDecodeFlashSector",c.func(v_bloodyDecodeFlashSector_93,false,None,&[]));
c.define("m_bloody_index","bloodyDecodeSensitivity",c.func(v_bloodyDecodeSensitivity_103,false,None,&[]));
c.define("m_bloody_index","bloodyDecodePollingRate",c.func(v_bloodyDecodePollingRate_116,false,None,&[]));
c.define("m_bloody_index","bloodyDecodeBacklight",c.func(v_bloodyDecodeBacklight_119,false,None,&[]));
c.define("m_bloody_index","bloodyGetDpiOptions",c.func(v_bloodyGetDpiOptions_123,false,None,&[]));
c.define("m_bloody_index","BLOODY_VENDOR_ID",D(2522.0));
c.define("m_bloody_index","BLOODY_W70_MAX_PRODUCT_ID",D(6245.0));
c.define("m_bloody_index","BLOODY_W70_MAX_ALT_PRODUCT_ID",D(31215.0));
c.define("m_bloody_index","BLOODY_PRODUCT_NAMES",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_W70_MAX_PRODUCT_ID")?,S("Bloody W70 Max")]),c.list(&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_W70_MAX_ALT_PRODUCT_ID")?,S("Bloody W70 Max")])])])?);
c.define("m_bloody_index","BLOODY_PRODUCT_IDS",c.list(&{let mut v_v_127=Vec::new();v_v_127.extend(c.items(c.method(c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_PRODUCT_NAMES")?,S("keys"),&[])?)?);v_v_127}));
c.define("m_bloody_index","BLOODY_REPORT_ID",D(7.0));
c.define("m_bloody_index","BLOODY_REPORT_SIZE",D(63.0));
c.define("m_bloody_index","BLOODY_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_bloody_index","BLOODY_DPI_MIN",D(100.0));
c.define("m_bloody_index","BLOODY_DPI_MAX",D(10000.0));
c.define("m_bloody_index","BLOODY_DPI_STEP",D(100.0));
c.define("m_bloody_index","BLOODY_LEGACY_DPI_UNIT",D(50.0));
c.define("m_bloody_index","BLOODY_POLLING_CODE_MAP",c.obj(&[(S("1000"),D(1.0)),
(S("500"),D(2.0)),
(S("250"),D(4.0)),
(S("125"),D(8.0))]));
c.define("m_bloody_index","BLOODY_FLASH_SECTOR_HEADER",c.list(&[D(255.0),D(255.0),D(255.0),D(255.0),D(212.0),D(146.0),D(69.0),D(151.0)]));
c.define("m_bloody_index","BLOODY_FLASH_SECTOR_SIZE",D(256.0));
c.define("m_bloody_index","BLOODY_FLASH_STAGE_BASE",D(12.0));
c.define("m_bloody_index","BLOODY_FLASH_STAGE_SIZE",D(6.0));
c.define("m_bloody_index","BLOODY_FLASH_STAGE_RAW_OFFSET",D(4.0));
Ok(U)
}
// bloodyPollingCodeToHz @ 47
fn v_bloodyPollingCodeToHz_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_2=Cell::new(U);
store(&v_code_2,arg(args,0));
{

'v_switch_3:{let disc=v_code_2.get();let start=if c.eq(disc,D(1.0)){0}else if c.eq(disc,D(2.0)){1}else if c.eq(disc,D(4.0)){2}else if c.eq(disc,D(8.0)){3}else {4};if start<=0 {return Ok(D(1000.0));}
if start<=1 {return Ok(D(500.0));}
if start<=2 {return Ok(D(250.0));}
if start<=3 {return Ok(D(125.0));}
if start<=4 {return Ok(Null);}}
}
Ok(U)
}
// bloodyHzToPollingCode @ 62
fn v_bloodyHzToPollingCode_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_5=Cell::new(U);
store(&v_hz_5,arg(args,0));
{

'v_switch_6:{let disc=v_hz_5.get();let start=if c.eq(disc,D(125.0)){0}else if c.eq(disc,D(250.0)){1}else if c.eq(disc,D(500.0)){2}else if c.eq(disc,D(1000.0)){3}else {4};if start<=0 {return Ok(D(8.0));}
if start<=1 {return Ok(D(4.0));}
if start<=2 {return Ok(D(2.0));}
if start<=3 {return Ok(D(1.0));}
if start<=4 {return Ok(D(1.0));}}
}
Ok(U)
}
// bloodyBuildSensitivityQuery @ 76
fn v_bloodyBuildSensitivityQuery_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buffer_8=Cell::new(U);
store(&v_buffer_8,c.new_(c.global("Uint8Array"),&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_SIZE")?])?);
let _={let obj=v_buffer_8.get();let key=D(0.0);c.set(obj,key,D(2.0))?};
let _={let obj=v_buffer_8.get();let key=D(2.0);c.set(obj,key,D(42.0))?};
let _={let obj=v_buffer_8.get();let key=D(4.0);c.set(obj,key,D(96.0))?};
return Ok(v_buffer_8.get());
}
Ok(U)
}
// bloodyBuildPollingQuery @ 88
fn v_bloodyBuildPollingQuery_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buffer_10=Cell::new(U);
store(&v_buffer_10,c.new_(c.global("Uint8Array"),&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_SIZE")?])?);
let _={let obj=v_buffer_10.get();let key=D(0.0);c.set(obj,key,D(14.0))?};
return Ok(v_buffer_10.get());
}
Ok(U)
}
// bloodyBuildDeviceQuery @ 98
fn v_bloodyBuildDeviceQuery_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buffer_12=Cell::new(U);
store(&v_buffer_12,c.new_(c.global("Uint8Array"),&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_SIZE")?])?);
let _={let obj=v_buffer_12.get();let key=D(0.0);c.set(obj,key,D(5.0))?};
return Ok(v_buffer_12.get());
}
Ok(U)
}
// bloodyBuildBacklightQuery @ 108
fn v_bloodyBuildBacklightQuery_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buffer_14=Cell::new(U);
store(&v_buffer_14,c.new_(c.global("Uint8Array"),&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_SIZE")?])?);
let _={let obj=v_buffer_14.get();let key=D(0.0);c.set(obj,key,D(17.0))?};
return Ok(v_buffer_14.get());
}
Ok(U)
}
// bloodyBuildSetBacklight @ 119
fn v_bloodyBuildSetBacklight_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_16=Cell::new(U);
store(&v_level_16,arg(args,0));
{
let v_buffer_17=Cell::new(U);
store(&v_buffer_17,c.new_(c.global("Uint8Array"),&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_SIZE")?])?);
let _={let obj=v_buffer_17.get();let key=D(0.0);c.set(obj,key,D(17.0))?};
let _={let obj=v_buffer_17.get();let key=D(3.0);c.set(obj,key,D(128.0))?};
let _={let obj=v_buffer_17.get();let key=D(7.0);c.set(obj,key,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(3.0),c.method(c.global("Math"),S("round"),&[v_level_16.get()])?])?])?)?};
return Ok(v_buffer_17.get());
}
Ok(U)
}
// bloodyBuildSaveCommand @ 131
fn v_bloodyBuildSaveCommand_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buffer_19=Cell::new(U);
store(&v_buffer_19,c.new_(c.global("Uint8Array"),&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_SIZE")?])?);
let _={let obj=v_buffer_19.get();let key=D(0.0);c.set(obj,key,D(10.0))?};
return Ok(v_buffer_19.get());
}
Ok(U)
}
// bloodyValidateDpi @ 145
fn v_bloodyValidateDpi_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_21=Cell::new(U);
store(&v_dpi_21,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_21.get()])?));if !c.truth(left){B(c.cmp(v_dpi_21.get(),c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_21.get(),c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_21.get())%c.num(c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI "),v_dpi_21.get(),S(" must be a multiple of "),c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_DPI_STEP")?,S(" between "),c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_DPI_MIN")?,S(" and "),c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_DPI_MAX")?,S("")])])?);
}}
}
Ok(U)
}
// bloodyDpiToRawStep @ 156
fn v_bloodyDpiToRawStep_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_23=Cell::new(U);
store(&v_dpi_23,arg(args,0));
{
let v_input_24=Cell::new(U);
let v_x_25=Cell::new(U);
let v_y_26=Cell::new(U);
let _=c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyValidateDpi")?,U,&[v_dpi_23.get()])?;
store(&v_input_24,D(c.num(v_dpi_23.get())/c.num(D(100.0))));
store(&v_x_25,D(0.0));
{let v_i_28=Cell::new(U);store(&v_i_28,D(0.0));'v_loop_27: while c.truth(B(c.cmp(v_i_28.get(),v_input_24.get())<0.0)){c.step()?;'v_loop_27_next: {{

if c.truth(B(c.eq(D(c.num(v_i_28.get())%c.num(D(3.0))),D(1.0)))){let _={let old=v_x_25.get();let new=c.add(old,D(1.0));store(&v_x_25,new);old};}
}}let _={let old=v_i_28.get();let new=c.add(old,D(1.0));store(&v_i_28,new);old};}}
store(&v_y_26,D(c.num(D(c.num(v_input_24.get())-c.num(v_x_25.get())))-c.num(D(1.0))));
return Ok(D((c.int(c.add(c.add(D(1.0),D(c.num(D(3.0))*c.num(v_x_25.get()))),D(c.num(D(2.0))*c.num(v_y_26.get()))))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// bloodyBuildSetDpi @ 176
fn v_bloodyBuildSetDpi_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_30=Cell::new(U);
let v_activeStage_31=Cell::new(U);
let v_totalStages_32=Cell::new(U);
let v_pollingHz_33=Cell::new(U);
store(&v_dpi_30,arg(args,0));
let v_v_34=arg(args,1);store(&v_activeStage_31,if v_v_34.undef(){D(0.0)}else{v_v_34});
let v_v_35=arg(args,2);store(&v_totalStages_32,if v_v_35.undef(){D(5.0)}else{v_v_35});
let v_v_36=arg(args,3);store(&v_pollingHz_33,if v_v_36.undef(){D(1000.0)}else{v_v_36});
{
let v_buffer_37=Cell::new(U);
store(&v_buffer_37,c.new_(c.global("Uint8Array"),&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_SIZE")?])?);
let _={let obj=v_buffer_37.get();let key=D(0.0);c.set(obj,key,D(13.0))?};
let _={let obj=v_buffer_37.get();let key=D(7.0);c.set(obj,key,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(4.0),D(c.num(v_totalStages_32.get())-c.num(D(1.0)))])?])?)?};
let _={let obj=v_buffer_37.get();let key=D(8.0);c.set(obj,key,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(4.0),v_activeStage_31.get()])?])?)?};
let _={let obj=v_buffer_37.get();let key=D(9.0);c.set(obj,key,D(64.0))?};
let _={let obj=v_buffer_37.get();let key=D(10.0);c.set(obj,key,D(64.0))?};
let _={let obj=v_buffer_37.get();let key=D(11.0);c.set(obj,key,c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyDpiToRawStep")?,U,&[v_dpi_30.get()])?)?};
let _={let obj=v_buffer_37.get();let key=D(12.0);c.set(obj,key,c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyHzToPollingCode")?,U,&[v_pollingHz_33.get()])?)?};
return Ok(v_buffer_37.get());
}
Ok(U)
}
// bloodyDecodeDeviceStatus @ 193
fn v_bloodyDecodeDeviceStatus_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_39=Cell::new(U);
store(&v_reply_39,arg(args,0));
{
let v_bytes_40=Cell::new(U);
let v_dpi_41=Cell::new(U);
store(&v_bytes_40,{if c.truth({let left=B(c.cmp(c.get(v_reply_39.get(),S("length"))?,D(0.0))>0.0);if c.truth(left){B(c.eq(c.get(v_reply_39.get(),D(0.0))?,c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_ID")?))}else{left}}){c.method(v_reply_39.get(),S("subarray"),&[D(1.0)])?}else{v_reply_39.get()}});
if c.truth({let left=B(c.cmp(c.get(v_bytes_40.get(),S("length"))?,D(12.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_bytes_40.get(),D(0.0))?,D(5.0)))}else{left}}){return Ok(Null);}
store(&v_dpi_41,D((c.int(c.get(v_bytes_40.get(),D(9.0))?)|c.int(D((c.int(c.get(v_bytes_40.get(),D(10.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
return Ok(c.obj(&[(S("dpi"),{if c.truth(B(c.cmp(v_dpi_41.get(),D(0.0))>0.0)){v_dpi_41.get()}else{D(1000.0)}}),
(S("activeStage"),{let left=c.get(v_bytes_40.get(),D(8.0))?;if left.nil(){D(0.0)}else{left}}),
(S("modesEnabled"),c.add({let left=c.get(v_bytes_40.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}},D(1.0)))]));
}
Ok(U)
}
// bloodyBuildSensitivitySet @ 212
fn v_bloodyBuildSensitivitySet_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_43=Cell::new(U);
let v_activeStageIndex_44=Cell::new(U);
let v_baseBuffer_45=Cell::new(U);
let v_enabledStageCount_46=Cell::new(U);
store(&v_stages_43,arg(args,0));
store(&v_activeStageIndex_44,arg(args,1));
store(&v_baseBuffer_45,arg(args,2));
let v_v_47=arg(args,3);store(&v_enabledStageCount_46,if v_v_47.undef(){c.get(v_stages_43.get(),S("length"))?}else{v_v_47});
{
let v_buffer_48=Cell::new(U);
let v_totalStages_49=Cell::new(U);
store(&v_buffer_48,c.new_(c.global("Uint8Array"),&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_SIZE")?])?);
if c.truth({let left=v_baseBuffer_45.get();if c.truth(left){B(c.cmp(c.get(v_baseBuffer_45.get(),S("length"))?,D(25.0))>=0.0)}else{left}}){{
let v_src_50=Cell::new(U);
store(&v_src_50,{if c.truth(B(c.eq(c.get(v_baseBuffer_45.get(),D(0.0))?,c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_ID")?))){c.method(v_baseBuffer_45.get(),S("subarray"),&[D(1.0)])?}else{v_baseBuffer_45.get()}});
let _=c.method(v_buffer_48.get(),S("set"),&[c.method(v_src_50.get(),S("subarray"),&[D(0.0),c.method(c.global("Math"),S("min"),&[c.get(v_buffer_48.get(),S("length"))?,c.get(v_src_50.get(),S("length"))?])?])?])?;
}}else{{

let _={let obj=v_buffer_48.get();let key=D(0.0);c.set(obj,key,D(2.0))?};
let _={let obj=v_buffer_48.get();let key=D(2.0);c.set(obj,key,D(42.0))?};
let _={let obj=v_buffer_48.get();let key=D(4.0);c.set(obj,key,D(96.0))?};
}}
let _={let obj=v_buffer_48.get();let key=D(0.0);c.set(obj,key,D(2.0))?};
let _={let obj=v_buffer_48.get();let key=D(7.0);c.set(obj,key,D(255.0))?};
let _={let obj=v_buffer_48.get();let key=D(8.0);c.set(obj,key,D(255.0))?};
store(&v_totalStages_49,c.method(c.global("Math"),S("min"),&[D(5.0),c.method(c.global("Math"),S("max"),&[D(1.0),v_enabledStageCount_46.get()])?])?);
let _={let obj=v_buffer_48.get();let key=D(15.0);c.set(obj,key,D(c.num(v_totalStages_49.get())-c.num(D(1.0))))?};
let _={let obj=v_buffer_48.get();let key=D(17.0);c.set(obj,key,c.method(c.global("Math"),S("min"),&[D(c.num(v_totalStages_49.get())-c.num(D(1.0))),c.method(c.global("Math"),S("max"),&[D(0.0),v_activeStageIndex_44.get()])?])?)?};
{let v_i_52=Cell::new(U);store(&v_i_52,D(0.0));'v_loop_51: while c.truth(B(c.cmp(v_i_52.get(),c.method(c.global("Math"),S("min"),&[D(5.0),c.method(c.global("Math"),S("max"),&[v_totalStages_49.get(),c.get(v_stages_43.get(),S("length"))?])?])?)<0.0)){c.step()?;'v_loop_51_next: {{
let v_dpi_53=Cell::new(U);
let v_offset_54=Cell::new(U);
let v_step_55=Cell::new(U);
let v_dpiStep_56=Cell::new(U);
store(&v_dpi_53,{let left=c.get(v_stages_43.get(),v_i_52.get())?;if left.nil(){D(1000.0)}else{left}});
store(&v_offset_54,c.add(D(19.0),D(c.num(v_i_52.get())*c.num(D(6.0)))));
store(&v_step_55,c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyDpiToRawStep")?,U,&[v_dpi_53.get()])?);
store(&v_dpiStep_56,c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[D(255.0),c.method(c.global("Math"),S("round"),&[D(c.num(v_dpi_53.get())/c.num(c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_LEGACY_DPI_UNIT")?))])?])?])?);
let _={let obj=v_buffer_48.get();let key=v_offset_54.get();c.set(obj,key,v_step_55.get())?};
let _={let obj=v_buffer_48.get();let key=c.add(v_offset_54.get(),D(1.0));c.set(obj,key,v_dpiStep_56.get())?};
let _={let obj=v_buffer_48.get();let key=c.add(v_offset_54.get(),D(2.0));c.set(obj,key,v_step_55.get())?};
let _={let obj=v_buffer_48.get();let key=c.add(v_offset_54.get(),D(3.0));c.set(obj,key,v_dpiStep_56.get())?};
let _={let obj=v_buffer_48.get();let key=c.add(v_offset_54.get(),D(4.0));c.set(obj,key,D(0.0))?};
let _={let obj=v_buffer_48.get();let key=c.add(v_offset_54.get(),D(5.0));c.set(obj,key,D(0.0))?};
}}let _={let old=v_i_52.get();let new=c.add(old,D(1.0));store(&v_i_52,new);old};}}
return Ok(v_buffer_48.get());
}
Ok(U)
}
// bloodyBuildFlashUnlock @ 250
fn v_bloodyBuildFlashUnlock_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_unlock_58=Cell::new(U);
store(&v_unlock_58,arg(args,0));
{
let v_buffer_59=Cell::new(U);
store(&v_buffer_59,c.new_(c.global("Uint8Array"),&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_SIZE")?])?);
let _={let obj=v_buffer_59.get();let key=D(0.0);c.set(obj,key,D(32.0))?};
let _={let obj=v_buffer_59.get();let key=D(6.0);c.set(obj,key,{if c.truth(v_unlock_58.get()){D(1.0)}else{D(0.0)}})?};
return Ok(v_buffer_59.get());
}
Ok(U)
}
// bloodyBuildFlashChunk @ 264
fn v_bloodyBuildFlashChunk_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sectorOffset_61=Cell::new(U);
let v_chunk32_62=Cell::new(U);
let v_sectorAddr_63=Cell::new(U);
store(&v_sectorOffset_61,arg(args,0));
store(&v_chunk32_62,arg(args,1));
let v_v_64=arg(args,2);store(&v_sectorAddr_63,if v_v_64.undef(){D(224.0)}else{v_v_64});
{
let v_buffer_65=Cell::new(U);
store(&v_buffer_65,c.new_(c.global("Uint8Array"),&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_SIZE")?])?);
let _={let obj=v_buffer_65.get();let key=D(0.0);c.set(obj,key,D(47.0))?};
let _={let obj=v_buffer_65.get();let key=D(1.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_buffer_65.get();let key=D(23.0);c.set(obj,key,D(8.0))?};
let _={let obj=v_buffer_65.get();let key=D(27.0);c.set(obj,key,D((c.int(v_sectorOffset_61.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_buffer_65.get();let key=D(28.0);c.set(obj,key,D((c.int(v_sectorAddr_63.get())&c.int(D(255.0)))as f64))?};
let _=c.method(v_buffer_65.get(),S("set"),&[c.method(v_chunk32_62.get(),S("subarray"),&[D(0.0),D(32.0)])?,D(31.0)])?;
return Ok(v_buffer_65.get());
}
Ok(U)
}
// bloodyBuildFlashMagicCommit @ 280
fn v_bloodyBuildFlashMagicCommit_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sectorAddr_67=Cell::new(U);
let v_v_68=arg(args,0);store(&v_sectorAddr_67,if v_v_68.undef(){D(224.0)}else{v_v_68});
{
let v_buffer_69=Cell::new(U);
store(&v_buffer_69,c.new_(c.global("Uint8Array"),&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_SIZE")?])?);
let _={let obj=v_buffer_69.get();let key=D(0.0);c.set(obj,key,D(47.0))?};
let _={let obj=v_buffer_69.get();let key=D(1.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_buffer_69.get();let key=D(23.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_buffer_69.get();let key=D(27.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_buffer_69.get();let key=D(28.0);c.set(obj,key,D((c.int(v_sectorAddr_67.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_buffer_69.get();let key=D(31.0);c.set(obj,key,D(164.0))?};
let _={let obj=v_buffer_69.get();let key=D(32.0);c.set(obj,key,D(164.0))?};
let _={let obj=v_buffer_69.get();let key=D(33.0);c.set(obj,key,D(164.0))?};
let _={let obj=v_buffer_69.get();let key=D(34.0);c.set(obj,key,D(164.0))?};
return Ok(v_buffer_69.get());
}
Ok(U)
}
// bloodyBuildFlashReset @ 298
fn v_bloodyBuildFlashReset_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buffer_71=Cell::new(U);
store(&v_buffer_71,c.new_(c.global("Uint8Array"),&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_SIZE")?])?);
let _={let obj=v_buffer_71.get();let key=D(0.0);c.set(obj,key,D(19.0))?};
let _={let obj=v_buffer_71.get();let key=D(3.0);c.set(obj,key,D(128.0))?};
let _={let obj=v_buffer_71.get();let key=D(7.0);c.set(obj,key,D(128.0))?};
return Ok(v_buffer_71.get());
}
Ok(U)
}
// callback @ 319
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_sector_73=caps[0];
let v_byte_75=Cell::new(U);
let v_i_76=Cell::new(U);
store(&v_byte_75,arg(args,0));
store(&v_i_76,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_sector_73),v_i_76.get())?,v_byte_75.get())))
}
// bloodyIsValidFlashSector @ 317
fn v_bloodyIsValidFlashSector_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sector_73=c.slot(U);
c.assign(v_sector_73,arg(args,0));
{

return Ok({let left={let left=B(!c.truth(B(!c.truth(c.val(v_sector_73)))));if c.truth(left){B(c.eq(c.get(c.val(v_sector_73),S("length"))?,c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_FLASH_SECTOR_SIZE")?))}else{left}};if c.truth(left){c.method(c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_FLASH_SECTOR_HEADER")?,S("every"),&[c.func(v_callback_74,false,Some(this),&[v_sector_73])])?}else{left}});
}
Ok(U)
}
// bloodyBuildFlashReadChunk @ 329
fn v_bloodyBuildFlashReadChunk_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sectorOffset_78=Cell::new(U);
let v_sectorAddr_79=Cell::new(U);
store(&v_sectorOffset_78,arg(args,0));
let v_v_80=arg(args,1);store(&v_sectorAddr_79,if v_v_80.undef(){D(224.0)}else{v_v_80});
{
let v_buffer_81=Cell::new(U);
store(&v_buffer_81,c.new_(c.global("Uint8Array"),&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_SIZE")?])?);
let _={let obj=v_buffer_81.get();let key=D(0.0);c.set(obj,key,D(47.0))?};
let _={let obj=v_buffer_81.get();let key=D(1.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_buffer_81.get();let key=D(23.0);c.set(obj,key,D(8.0))?};
let _={let obj=v_buffer_81.get();let key=D(27.0);c.set(obj,key,D((c.int(v_sectorOffset_78.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_buffer_81.get();let key=D(28.0);c.set(obj,key,D((c.int(v_sectorAddr_79.get())&c.int(D(255.0)))as f64))?};
return Ok(v_buffer_81.get());
}
Ok(U)
}
// bloodyParseFlashReadChunk @ 344
fn v_bloodyParseFlashReadChunk_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_83=Cell::new(U);
store(&v_reply_83,arg(args,0));
{
let v_bytes_84=Cell::new(U);
store(&v_bytes_84,{if c.truth({let left=B(c.cmp(c.get(v_reply_83.get(),S("length"))?,D(0.0))>0.0);if c.truth(left){B(c.eq(c.get(v_reply_83.get(),D(0.0))?,c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_ID")?))}else{left}}){c.method(v_reply_83.get(),S("subarray"),&[D(1.0)])?}else{v_reply_83.get()}});
if c.truth({let left=B(c.cmp(c.get(v_bytes_84.get(),S("length"))?,D(63.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_bytes_84.get(),D(0.0))?,D(47.0)))}else{left}}){return Ok(Null);}
return Ok(c.new_(c.global("Uint8Array"),&[c.method(v_bytes_84.get(),S("subarray"),&[D(31.0),D(63.0)])?])?);
}
Ok(U)
}
// bloodyBuildFlashSector @ 360
fn v_bloodyBuildFlashSector_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_86=Cell::new(U);
let v_enabledStageCount_87=Cell::new(U);
let v_baseSector_88=Cell::new(U);
store(&v_stages_86,arg(args,0));
store(&v_enabledStageCount_87,arg(args,1));
store(&v_baseSector_88,arg(args,2));
{
let v_sector_89=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyIsValidFlashSector")?,U,&[v_baseSector_88.get()])?))){{

return Err(c.new_(c.global("Error"),&[S("Bloody flash sector is missing or invalid; refusing to build a replacement")])?);
}}
store(&v_sector_89,c.new_(c.global("Uint8Array"),&[v_baseSector_88.get()])?);
let _={let obj=v_sector_89.get();let key=D(8.0);c.set(obj,key,D(c.num(c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[D(5.0),c.method(c.global("Math"),S("round"),&[v_enabledStageCount_87.get()])?])?])?)-c.num(D(1.0))))?};
{let v_i_91=Cell::new(U);store(&v_i_91,D(0.0));'v_loop_90: while c.truth(B(c.cmp(v_i_91.get(),D(5.0))<0.0)){c.step()?;'v_loop_90_next: {{
let v_dpi_92=Cell::new(U);
store(&v_dpi_92,c.get(v_stages_86.get(),v_i_91.get())?);
if c.truth(B(c.eq(v_dpi_92.get(),U))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Missing DPI for stage "),v_i_91.get(),S("")])])?);}
let _={let obj=v_sector_89.get();let key=c.add(c.add(c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_FLASH_STAGE_BASE")?,D(c.num(v_i_91.get())*c.num(c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_FLASH_STAGE_SIZE")?))),c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_FLASH_STAGE_RAW_OFFSET")?);c.set(obj,key,c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyDpiToRawStep")?,U,&[v_dpi_92.get()])?)?};
}}let _={let old=v_i_91.get();let new=c.add(old,D(1.0));store(&v_i_91,new);old};}}
return Ok(v_sector_89.get());
}
Ok(U)
}
// bloodyDecodeFlashSector @ 381
fn v_bloodyDecodeFlashSector_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sector_94=Cell::new(U);
store(&v_sector_94,arg(args,0));
{
let v_count_95=Cell::new(U);
let v_byRaw_96=Cell::new(U);
let v_stages_97=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyIsValidFlashSector")?,U,&[v_sector_94.get()])?))){return Ok(Null);}
store(&v_count_95,c.add(c.get(v_sector_94.get(),D(8.0))?,D(1.0)));
if c.truth({let left=B(c.cmp(v_count_95.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_count_95.get(),D(5.0))>0.0)}else{left}}){return Ok(Null);}
store(&v_byRaw_96,c.new_(c.global("Map"),&[])?);
{let v_dpi_99=Cell::new(U);store(&v_dpi_99,c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_DPI_MIN")?);'v_loop_98: while c.truth(B(c.cmp(v_dpi_99.get(),c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_98_next: {{

let _=c.method(v_byRaw_96.get(),S("set"),&[c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyDpiToRawStep")?,U,&[v_dpi_99.get()])?,v_dpi_99.get()])?;
}}let _={let old=v_dpi_99.get();let new=c.add(old,c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_DPI_STEP")?);store(&v_dpi_99,new);new};}}
store(&v_stages_97,c.list(&[]));
{let v_i_101=Cell::new(U);store(&v_i_101,D(0.0));'v_loop_100: while c.truth(B(c.cmp(v_i_101.get(),D(5.0))<0.0)){c.step()?;'v_loop_100_next: {{
let v_dpi_102=Cell::new(U);
store(&v_dpi_102,c.method(v_byRaw_96.get(),S("get"),&[c.get(v_sector_94.get(),c.add(c.add(c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_FLASH_STAGE_BASE")?,D(c.num(v_i_101.get())*c.num(c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_FLASH_STAGE_SIZE")?))),c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_FLASH_STAGE_RAW_OFFSET")?))?])?);
if c.truth(B(c.eq(v_dpi_102.get(),U))){return Ok(Null);}
let _=c.method(v_stages_97.get(),S("push"),&[v_dpi_102.get()])?;
}}let _={let old=v_i_101.get();let new=c.add(old,D(1.0));store(&v_i_101,new);old};}}
return Ok(c.obj(&[(S("enabledStageCount"),v_count_95.get()),
(S("stages"),v_stages_97.get())]));
}
Ok(U)
}
// bloodyDecodeSensitivity @ 406
fn v_bloodyDecodeSensitivity_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_104=Cell::new(U);
store(&v_reply_104,arg(args,0));
{
let v_bytes_105=Cell::new(U);
let v_stage0Step_106=Cell::new(U);
let v_stage0DpiStep_107=Cell::new(U);
let v_extraStages_108=Cell::new(U);
let v_totalStages_109=Cell::new(U);
let v_activeStageIndex_110=Cell::new(U);
let v_slots_111=Cell::new(U);
let v_stages_112=Cell::new(U);
store(&v_bytes_105,{if c.truth({let left=B(c.cmp(c.get(v_reply_104.get(),S("length"))?,D(0.0))>0.0);if c.truth(left){B(c.eq(c.get(v_reply_104.get(),D(0.0))?,c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_ID")?))}else{left}}){c.method(v_reply_104.get(),S("subarray"),&[D(1.0)])?}else{v_reply_104.get()}});
if c.truth({let left=B(c.cmp(c.get(v_bytes_105.get(),S("length"))?,c.add(D(19.0),D(c.num(D(5.0))*c.num(D(6.0)))))<0.0);if !c.truth(left){B(!c.eq(c.get(v_bytes_105.get(),D(0.0))?,D(2.0)))}else{left}}){return Ok(Null);}
if c.truth({let left=B(!c.eq(c.get(v_bytes_105.get(),D(2.0))?,D(42.0)));if c.truth(left){B(!c.eq(c.get(v_bytes_105.get(),D(2.0))?,D(0.0)))}else{left}}){return Ok(Null);}
store(&v_stage0Step_106,{let left=c.get(v_bytes_105.get(),D(19.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_stage0DpiStep_107,{let left=c.get(v_bytes_105.get(),D(20.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth({let left=B(c.eq(v_stage0Step_106.get(),D(0.0)));if c.truth(left){B(c.eq(v_stage0DpiStep_107.get(),D(0.0)))}else{left}}){return Ok(Null);}
store(&v_extraStages_108,{let left=c.get(v_bytes_105.get(),D(15.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_totalStages_109,c.method(c.global("Math"),S("min"),&[D(5.0),c.method(c.global("Math"),S("max"),&[D(1.0),c.add(v_extraStages_108.get(),D(1.0))])?])?);
store(&v_activeStageIndex_110,c.method(c.global("Math"),S("min"),&[D(c.num(v_totalStages_109.get())-c.num(D(1.0))),c.method(c.global("Math"),S("max"),&[D(0.0),{let left=c.get(v_bytes_105.get(),D(17.0))?;if left.nil(){D(0.0)}else{left}}])?])?);
store(&v_slots_111,c.list(&[]));
{let v_i_114=Cell::new(U);store(&v_i_114,D(0.0));'v_loop_113: while c.truth(B(c.cmp(v_i_114.get(),D(5.0))<0.0)){c.step()?;'v_loop_113_next: {{
let v_step_115=Cell::new(U);
store(&v_step_115,c.get(v_bytes_105.get(),c.add(c.add(D(19.0),D(c.num(v_i_114.get())*c.num(D(6.0)))),D(1.0)))?);
if c.truth(B(c.eq(v_step_115.get(),D(0.0)))){{

if c.truth(B(c.cmp(v_i_114.get(),v_totalStages_109.get())<0.0)){return Ok(Null);}
break 'v_loop_113;
}}
let _=c.method(v_slots_111.get(),S("push"),&[D(c.num(v_step_115.get())*c.num(c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_LEGACY_DPI_UNIT")?))])?;
}}let _={let old=v_i_114.get();let new=c.add(old,D(1.0));store(&v_i_114,new);old};}}
store(&v_stages_112,c.method(v_slots_111.get(),S("slice"),&[D(0.0),v_totalStages_109.get()])?);
return Ok(c.obj(&[(S("totalStages"),v_totalStages_109.get()),
(S("activeStageIndex"),v_activeStageIndex_110.get()),
(S("stages"),v_stages_112.get()),
(S("slots"),v_slots_111.get()),
(S("currentDpi"),c.get(v_stages_112.get(),v_activeStageIndex_110.get())?)]));
}
Ok(U)
}
// bloodyDecodePollingRate @ 446
fn v_bloodyDecodePollingRate_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_117=Cell::new(U);
store(&v_reply_117,arg(args,0));
{
let v_bytes_118=Cell::new(U);
store(&v_bytes_118,{if c.truth({let left=B(c.cmp(c.get(v_reply_117.get(),S("length"))?,D(0.0))>0.0);if c.truth(left){B(c.eq(c.get(v_reply_117.get(),D(0.0))?,c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_ID")?))}else{left}}){c.method(v_reply_117.get(),S("subarray"),&[D(1.0)])?}else{v_reply_117.get()}});
if c.truth({let left=B(c.cmp(c.get(v_bytes_118.get(),S("length"))?,D(15.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_bytes_118.get(),D(0.0))?,D(14.0)))}else{left}}){return Ok(Null);}
return Ok({let left=c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyPollingCodeToHz")?,U,&[c.get(v_bytes_118.get(),D(14.0))?])?;if left.nil(){{if c.truth(B(!c.eq(c.get(v_bytes_118.get(),D(13.0))?,U))){c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyPollingCodeToHz")?,U,&[c.get(v_bytes_118.get(),D(13.0))?])?}else{Null}}}else{left}});
}
Ok(U)
}
// bloodyDecodeBacklight @ 458
fn v_bloodyDecodeBacklight_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_120=Cell::new(U);
store(&v_reply_120,arg(args,0));
{
let v_bytes_121=Cell::new(U);
let v_level_122=Cell::new(U);
store(&v_bytes_121,{if c.truth(B(c.eq(c.get(v_reply_120.get(),D(0.0))?,c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_ID")?))){c.method(v_reply_120.get(),S("subarray"),&[D(1.0)])?}else{v_reply_120.get()}});
if c.truth({let left=B(c.cmp(c.get(v_bytes_121.get(),S("length"))?,D(8.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_bytes_121.get(),D(0.0))?,D(17.0)))}else{left}}){return Ok(Null);}
store(&v_level_122,c.get(v_bytes_121.get(),D(7.0))?);
if c.truth({let left={let left=B(!c.eq(v_level_122.get(),U));if c.truth(left){B(c.cmp(v_level_122.get(),D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_level_122.get(),D(3.0))<=0.0)}else{left}}){return Ok(v_level_122.get());}
return Ok(Null);
}
Ok(U)
}
// bloodyGetDpiOptions @ 472
fn v_bloodyGetDpiOptions_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_124=Cell::new(U);
store(&v_options_124,c.list(&[]));
{let v_dpi_126=Cell::new(U);store(&v_dpi_126,c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_DPI_MIN")?);'v_loop_125: while c.truth(B(c.cmp(v_dpi_126.get(),c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_125_next: {{

let _=c.method(v_options_124.get(),S("push"),&[v_dpi_126.get()])?;
}}let _={let old=v_dpi_126.get();let new=c.add(old,c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_DPI_STEP")?);store(&v_dpi_126,new);new};}}
return Ok(v_options_124.get());
}
Ok(U)
}
