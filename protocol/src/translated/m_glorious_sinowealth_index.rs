// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// glorious-sinowealth/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_glorious_sinowealth_index","gloriousSinowealthProduct",c.func(v_gloriousSinowealthProduct_1,false,None,&[]));
c.define("m_glorious_sinowealth_index","hex",c.func(v_hex_6,false,None,&[]));
c.define("m_glorious_sinowealth_index","gloriousSinowealthEncodeCommand",c.func(v_gloriousSinowealthEncodeCommand_10,false,None,&[]));
c.define("m_glorious_sinowealth_index","gloriousSinowealthCheckCommandReply",c.func(v_gloriousSinowealthCheckCommandReply_15,false,None,&[]));
c.define("m_glorious_sinowealth_index","gloriousSinowealthDecodeDebounce",c.func(v_gloriousSinowealthDecodeDebounce_18,false,None,&[]));
c.define("m_glorious_sinowealth_index","gloriousSinowealthEncodeDebounce",c.func(v_gloriousSinowealthEncodeDebounce_21,false,None,&[]));
c.define("m_glorious_sinowealth_index","gloriousSinowealthCheckConfig",c.func(v_gloriousSinowealthCheckConfig_23,false,None,&[]));
c.define("m_glorious_sinowealth_index","gloriousSinowealthConfigSize",c.func(v_gloriousSinowealthConfigSize_28,false,None,&[]));
c.define("m_glorious_sinowealth_index","rgbAt",c.func(v_rgbAt_34,false,None,&[]));
c.define("m_glorious_sinowealth_index","params",c.func(v_params_37,false,None,&[]));
c.define("m_glorious_sinowealth_index","rawToDpi",c.func(v_rawToDpi_40,false,None,&[]));
c.define("m_glorious_sinowealth_index","dpiToRaw",c.func(v_dpiToRaw_44,false,None,&[]));
c.define("m_glorious_sinowealth_index","gloriousSinowealthDpiOptions",c.func(v_gloriousSinowealthDpiOptions_48,false,None,&[]));
c.define("m_glorious_sinowealth_index","slotOffset",c.func(v_slotOffset_54,false,None,&[]));
c.define("m_glorious_sinowealth_index","gloriousSinowealthDecodeConfig",c.func(v_gloriousSinowealthDecodeConfig_57,false,None,&[]));
c.define("m_glorious_sinowealth_index","editable",c.func(v_editable_71,false,None,&[]));
c.define("m_glorious_sinowealth_index","gloriousSinowealthWithPollingRate",c.func(v_gloriousSinowealthWithPollingRate_73,false,None,&[]));
c.define("m_glorious_sinowealth_index","gloriousSinowealthWithStageDpi",c.func(v_gloriousSinowealthWithStageDpi_78,false,None,&[]));
c.define("m_glorious_sinowealth_index","gloriousSinowealthWithActiveStage",c.func(v_gloriousSinowealthWithActiveStage_88,false,None,&[]));
c.define("m_glorious_sinowealth_index","gloriousSinowealthSupportsEffect",c.func(v_gloriousSinowealthSupportsEffect_94,false,None,&[]));
c.define("m_glorious_sinowealth_index","checkNibble",c.func(v_checkNibble_98,false,None,&[]));
c.define("m_glorious_sinowealth_index","gloriousSinowealthWithLighting",c.func(v_gloriousSinowealthWithLighting_103,false,None,&[]));
c.define("m_glorious_sinowealth_index","gloriousSinowealthEncodeConfigWrite",c.func(v_gloriousSinowealthEncodeConfigWrite_111,false,None,&[]));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_COMMAND_REPORT_ID",D(5.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_COMMAND_LENGTH",D(6.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_CONFIG_REPORT_ID",D(4.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_CONFIG_LONG_REPORT_ID",D(6.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_REPORT_LENGTH",D(520.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_CONFIG_SIZE_MIN",D(123.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_CONFIG_SIZE_MAX",D(167.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_CMD_FIRMWARE",D(1.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_CMD_GET_CONFIG",D(17.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_CMD_GET_CONFIG2",D(33.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_CMD_GET_CONFIG3",D(49.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_CMD_DEBOUNCE",D(26.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_VENDOR_ID",D(9610.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_ETERNAL_VENDOR_ID",D(14228.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_USAGE_PAGE",D(65280.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_PRODUCTS",c.list(&[c.obj(&[(S("vendorId"),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_VENDOR_ID")?),
(S("productId"),D(54.0)),
(S("name"),S("Model O / O-")),
(S("verified"),B(false))]),c.obj(&[(S("vendorId"),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_VENDOR_ID")?),
(S("productId"),D(51.0)),
(S("name"),S("Model D / D-")),
(S("verified"),B(false))]),c.obj(&[(S("vendorId"),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_ETERNAL_VENDOR_ID")?),
(S("productId"),D(40960.0)),
(S("name"),S("Model O Eternal")),
(S("verified"),B(false))])]));
c.define("m_glorious_sinowealth_index","OFFSET_SENSOR",D(9.0));
c.define("m_glorious_sinowealth_index","OFFSET_POLLING",D(10.0));
c.define("m_glorious_sinowealth_index","OFFSET_STAGES",D(11.0));
c.define("m_glorious_sinowealth_index","OFFSET_DISABLED",D(12.0));
c.define("m_glorious_sinowealth_index","OFFSET_DPI",D(13.0));
c.define("m_glorious_sinowealth_index","OFFSET_EFFECT",D(53.0));
c.define("m_glorious_sinowealth_index","OFFSET_GLORIOUS",D(54.0));
c.define("m_glorious_sinowealth_index","OFFSET_SINGLE",D(56.0));
c.define("m_glorious_sinowealth_index","OFFSET_SINGLE_COLOR",D(57.0));
c.define("m_glorious_sinowealth_index","OFFSET_BREATHING",D(84.0));
c.define("m_glorious_sinowealth_index","OFFSET_WAVE",D(124.0));
c.define("m_glorious_sinowealth_index","OFFSET_BREATHING1",D(125.0));
c.define("m_glorious_sinowealth_index","OFFSET_BREATHING1_COLOR",D(126.0));
c.define("m_glorious_sinowealth_index","FLAG_XY_INDEPENDENT",D(8.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_SLOT_COUNT",D(8.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_DPI_STEP",D(100.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_DPI_MIN",D(400.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_POLLING_CODES",c.obj(&[(S("125"),D(1.0)),
(S("250"),D(2.0)),
(S("500"),D(3.0)),
(S("1000"),D(4.0))]));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_DEBOUNCE_MS",c.list(&[D(4.0),D(6.0),D(8.0),D(10.0),D(12.0),D(14.0),D(16.0)]));
c.define("m_glorious_sinowealth_index","SENSORS",c.obj(&[(S("6"),c.obj(&[(S("name"),S("PMW3360")),
(S("maxDpi"),D(12000.0)),
(S("offsetByOne"),B(true))])),
(S("8"),c.obj(&[(S("name"),S("PMW3212")),
(S("maxDpi"),D(7200.0)),
(S("offsetByOne"),B(false))])),
(S("14"),c.obj(&[(S("name"),S("PMW3327")),
(S("maxDpi"),D(10200.0)),
(S("offsetByOne"),B(true))])),
(S("15"),c.obj(&[(S("name"),S("PMW3389")),
(S("maxDpi"),D(16000.0)),
(S("offsetByOne"),B(false))]))]));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_EFFECT_OFF",D(0.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_EFFECT_GLORIOUS",D(1.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_EFFECT_STATIC",D(2.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_EFFECT_BREATHING",D(5.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_EFFECT_WAVE",D(9.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_EFFECT_BREATHING_SINGLE",D(10.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_EFFECT_NONE",D(255.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_MAX_BRIGHTNESS",D(4.0));
c.define("m_glorious_sinowealth_index","GLORIOUS_SINOWEALTH_MAX_SPEED",D(3.0));
Ok(U)
}
// callback @ 54
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_vendorId_2=caps[0];
let v_productId_3=caps[1];
let v_product_5=Cell::new(U);
store(&v_product_5,arg(args,0));
Ok({let left=B(c.eq(c.get(v_product_5.get(),S("vendorId"))?,c.val(v_vendorId_2)));if c.truth(left){B(c.eq(c.get(v_product_5.get(),S("productId"))?,c.val(v_productId_3)))}else{left}})
}
// gloriousSinowealthProduct @ 53
fn v_gloriousSinowealthProduct_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_vendorId_2=c.slot(U);
let v_productId_3=c.slot(U);
c.assign(v_vendorId_2,arg(args,0));
c.assign(v_productId_3,arg(args,1));
{

return Ok(c.method(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_PRODUCTS")?,S("find"),&[c.func(v_callback_4,false,Some(this),&[v_vendorId_2,v_productId_3])])?);
}
Ok(U)
}
// callback @ 106
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_9=Cell::new(U);
store(&v_byte_9,arg(args,0));
Ok(c.method(c.method(v_byte_9.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// hex @ 105
fn v_hex_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_7=Cell::new(U);
store(&v_bytes_7,arg(args,0));
{

return Ok(c.method(c.method(c.global("Array"),S("from"),&[v_bytes_7.get(),c.func(v_callback_8,false,Some(this),&[])])?,S("join"),&[S(" ")])?);
}
Ok(U)
}
// gloriousSinowealthEncodeCommand @ 109
fn v_gloriousSinowealthEncodeCommand_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_11=Cell::new(U);
let v_argument_12=Cell::new(U);
store(&v_command_11,arg(args,0));
let v_v_13=arg(args,1);store(&v_argument_12,if v_v_13.undef(){D(0.0)}else{v_v_13});
{
let v_frame_14=Cell::new(U);
store(&v_frame_14,c.new_(c.global("Uint8Array"),&[c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_COMMAND_LENGTH")?])?);
let _={let obj=v_frame_14.get();let key=D(0.0);c.set(obj,key,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_COMMAND_REPORT_ID")?)?};
let _={let obj=v_frame_14.get();let key=D(1.0);c.set(obj,key,v_command_11.get())?};
let _={let obj=v_frame_14.get();let key=D(2.0);c.set(obj,key,v_argument_12.get())?};
return Ok(v_frame_14.get());
}
Ok(U)
}
// gloriousSinowealthCheckCommandReply @ 117
fn v_gloriousSinowealthCheckCommandReply_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_16=Cell::new(U);
let v_command_17=Cell::new(U);
store(&v_reply_16,arg(args,0));
store(&v_command_17,arg(args,1));
{

if c.truth({let left={let left=B(c.cmp(c.get(v_reply_16.get(),S("length"))?,D(3.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_reply_16.get(),D(0.0))?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_COMMAND_REPORT_ID")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_reply_16.get(),D(1.0))?,v_command_17.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Glorious mouse answered command 0x"),c.method(v_command_17.get(),S("toString"),&[D(16.0)])?,S(" with "),c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"hex")?,U,&[c.method(v_reply_16.get(),S("subarray"),&[D(0.0),D(8.0)])?])?,S(".")])])?);
}}
}
Ok(U)
}
// gloriousSinowealthDecodeDebounce @ 123
fn v_gloriousSinowealthDecodeDebounce_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_19=Cell::new(U);
store(&v_reply_19,arg(args,0));
{
let v_milliseconds_20=Cell::new(U);
let _=c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthCheckCommandReply")?,U,&[v_reply_19.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_CMD_DEBOUNCE")?])?;
store(&v_milliseconds_20,D(c.num(c.get(v_reply_19.get(),D(2.0))?)*c.num(D(2.0))));
if c.truth(B(!c.truth(c.method(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DEBOUNCE_MS")?,S("includes"),&[v_milliseconds_20.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Glorious mouse reported a debounce of "),v_milliseconds_20.get(),S(" ms, outside "),c.get(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DEBOUNCE_MS")?,D(0.0))?,S("-"),c.get(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DEBOUNCE_MS")?,D(c.num(c.get(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DEBOUNCE_MS")?,S("length"))?)-c.num(D(1.0))))?,S(" ms.")])])?);
}}
return Ok(v_milliseconds_20.get());
}
Ok(U)
}
// gloriousSinowealthEncodeDebounce @ 131
fn v_gloriousSinowealthEncodeDebounce_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_22=Cell::new(U);
store(&v_milliseconds_22,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DEBOUNCE_MS")?,S("includes"),&[v_milliseconds_22.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Glorious debounce "),v_milliseconds_22.get(),S(" ms is not one of "),c.method(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DEBOUNCE_MS")?,S("join"),&[S(", ")])?,S(".")])])?);
}}
return Ok(c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthEncodeCommand")?,U,&[c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_CMD_DEBOUNCE")?,D(c.num(v_milliseconds_22.get())/c.num(D(2.0)))])?);
}
Ok(U)
}
// gloriousSinowealthCheckConfig @ 142
fn v_gloriousSinowealthCheckConfig_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_24=Cell::new(U);
let v_command_25=Cell::new(U);
store(&v_block_24,arg(args,0));
let v_v_26=arg(args,1);store(&v_command_25,if v_v_26.undef(){c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_CMD_GET_CONFIG")?}else{v_v_26});
{
let v_reportOk_27=Cell::new(U);
store(&v_reportOk_27,{let left=B(c.eq(c.get(v_block_24.get(),D(0.0))?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_CONFIG_REPORT_ID")?));if !c.truth(left){B(c.eq(c.get(v_block_24.get(),D(0.0))?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_CONFIG_LONG_REPORT_ID")?))}else{left}});
if c.truth({let left={let left=B(c.cmp(c.get(v_block_24.get(),S("length"))?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_CONFIG_SIZE_MIN")?)<0.0);if !c.truth(left){B(!c.truth(v_reportOk_27.get()))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_block_24.get(),D(1.0))?,v_command_25.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Glorious mouse answered its settings request with "),c.get(v_block_24.get(),S("length"))?,S(" bytes starting "),c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"hex")?,U,&[c.method(v_block_24.get(),S("subarray"),&[D(0.0),D(8.0)])?])?,S(".")])])?);
}}
}
Ok(U)
}
// callback @ 156
fn v_callback_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_size_33=Cell::new(U);
store(&v_size_33,arg(args,0));
Ok({let left=B(c.cmp(v_size_33.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_CONFIG_SIZE_MIN")?)>=0.0);if c.truth(left){B(c.cmp(v_size_33.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_CONFIG_SIZE_MAX")?)<=0.0)}else{left}})
}
// gloriousSinowealthConfigSize @ 155
fn v_gloriousSinowealthConfigSize_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_received_29=Cell::new(U);
let v_declared_30=Cell::new(U);
store(&v_received_29,arg(args,0));
store(&v_declared_30,arg(args,1));
{
let v_inRange_31=Cell::new(U);
store(&v_inRange_31,c.func(v_callback_32,false,Some(this),&[]));
if c.truth(c.call(v_inRange_31.get(),U,&[v_received_29.get()])?){return Ok(v_received_29.get());}
if c.truth({let left=B(!c.eq(v_declared_30.get(),Null));if c.truth(left){c.call(v_inRange_31.get(),U,&[v_declared_30.get()])?}else{left}}){return Ok(v_declared_30.get());}
return Ok(Null);
}
Ok(U)
}
// rgbAt @ 163
fn v_rgbAt_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_35=Cell::new(U);
let v_offset_36=Cell::new(U);
store(&v_block_35,arg(args,0));
store(&v_offset_36,arg(args,1));
{

if c.truth(B(c.cmp(c.add(v_offset_36.get(),D(3.0)),c.get(v_block_35.get(),S("length"))?)>0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("r"),c.get(v_block_35.get(),v_offset_36.get())?),
(S("g"),c.get(v_block_35.get(),c.add(v_offset_36.get(),D(2.0)))?),
(S("b"),c.get(v_block_35.get(),c.add(v_offset_36.get(),D(1.0)))?)]));
}
Ok(U)
}
// params @ 169
fn v_params_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_38=Cell::new(U);
let v_offset_39=Cell::new(U);
store(&v_block_38,arg(args,0));
store(&v_offset_39,arg(args,1));
{

if c.truth(B(c.cmp(v_offset_39.get(),c.get(v_block_38.get(),S("length"))?)>=0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("brightness"),D((c.int(c.get(v_block_38.get(),v_offset_39.get())?)>>(c.int(D(4.0))&31))as f64)),
(S("speed"),D((c.int(c.get(v_block_38.get(),v_offset_39.get())?)&c.int(D(15.0)))as f64))]));
}
Ok(U)
}
// rawToDpi @ 174
fn v_rawToDpi_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_41=Cell::new(U);
let v_raw_42=Cell::new(U);
store(&v_sensor_41,arg(args,0));
store(&v_raw_42,arg(args,1));
{
let v_info_43=Cell::new(U);
store(&v_info_43,c.get(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"SENSORS")?,v_sensor_41.get())?);
if c.truth(B(!c.truth(v_info_43.get()))){return Ok(Null);}
return Ok(D(c.num(c.add(v_raw_42.get(),{if c.truth(c.get(v_info_43.get(),S("offsetByOne"))?){D(1.0)}else{D(0.0)}}))*c.num(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DPI_STEP")?)));
}
Ok(U)
}
// dpiToRaw @ 180
fn v_dpiToRaw_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_45=Cell::new(U);
let v_dpi_46=Cell::new(U);
store(&v_sensor_45,arg(args,0));
store(&v_dpi_46,arg(args,1));
{
let v_info_47=Cell::new(U);
store(&v_info_47,c.get(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"SENSORS")?,v_sensor_45.get())?);
if c.truth(B(!c.truth(v_info_47.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Glorious sensor 0x"),c.method(v_sensor_45.get(),S("toString"),&[D(16.0)])?,S(" is unknown; not writing a DPI.")])])?);}
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_46.get()])?));if !c.truth(left){B(!c.eq(D(c.num(v_dpi_46.get())%c.num(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DPI_STEP")?)),D(0.0)))}else{left}};if !c.truth(left){B(c.cmp(v_dpi_46.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_46.get(),c.get(v_info_47.get(),S("maxDpi"))?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Glorious DPI "),v_dpi_46.get(),S(" is not a multiple of "),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DPI_STEP")?,S(" between "),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DPI_MIN")?,S(" and "),c.get(v_info_47.get(),S("maxDpi"))?,S(".")])])?);
}}
return Ok(D(c.num(D(c.num(v_dpi_46.get())/c.num(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DPI_STEP")?)))-c.num({if c.truth(c.get(v_info_47.get(),S("offsetByOne"))?){D(1.0)}else{D(0.0)}})));
}
Ok(U)
}
// gloriousSinowealthDpiOptions @ 190
fn v_gloriousSinowealthDpiOptions_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_49=Cell::new(U);
store(&v_block_49,arg(args,0));
{
let v_info_50=Cell::new(U);
let v_options_51=Cell::new(U);
store(&v_info_50,c.get(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"SENSORS")?,c.get(v_block_49.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_SENSOR")?)?)?);
if c.truth(B(!c.truth(v_info_50.get()))){return Ok(c.list(&[]));}
store(&v_options_51,c.list(&[]));
{let v_dpi_53=Cell::new(U);store(&v_dpi_53,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DPI_MIN")?);'v_loop_52: while c.truth(B(c.cmp(v_dpi_53.get(),c.get(v_info_50.get(),S("maxDpi"))?)<=0.0)){c.step()?;'v_loop_52_next: {let _=c.method(v_options_51.get(),S("push"),&[v_dpi_53.get()])?;}let _={let old=v_dpi_53.get();let new=c.add(old,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DPI_STEP")?);store(&v_dpi_53,new);new};}}
return Ok(v_options_51.get());
}
Ok(U)
}
// slotOffset @ 199
fn v_slotOffset_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_55=Cell::new(U);
let v_slot_56=Cell::new(U);
store(&v_block_55,arg(args,0));
store(&v_slot_56,arg(args,1));
{

return Ok(c.add(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_DPI")?,D(c.num({if c.truth(D((c.int(c.get(v_block_55.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_POLLING")?)?)&c.int(D((c.int(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"FLAG_XY_INDEPENDENT")?)<<(c.int(D(4.0))&31))as f64)))as f64)){D(2.0)}else{D(1.0)}})*c.num(v_slot_56.get()))));
}
Ok(U)
}
// callback @ 214
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingCode_63=caps[0];
let v_hz_68=Cell::new(U);
store(&v_hz_68,arg(args,0));
Ok(B(c.eq(c.get(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_POLLING_CODES")?,v_hz_68.get())?,c.val(v_pollingCode_63))))
}
// gloriousSinowealthDecodeConfig @ 203
fn v_gloriousSinowealthDecodeConfig_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_58=Cell::new(U);
store(&v_block_58,arg(args,0));
{
let v_sensor_59=Cell::new(U);
let v_info_60=Cell::new(U);
let v_disabled_61=Cell::new(U);
let v_stages_62=Cell::new(U);
let v_pollingCode_63=c.slot(U);
let v_pollingHz_64=Cell::new(U);
store(&v_sensor_59,c.get(v_block_58.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_SENSOR")?)?);
store(&v_info_60,c.get(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"SENSORS")?,v_sensor_59.get())?);
store(&v_disabled_61,c.get(v_block_58.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_DISABLED")?)?);
store(&v_stages_62,c.list(&[]));
{let v_slot_66=Cell::new(U);store(&v_slot_66,D(0.0));'v_loop_65: while c.truth(B(c.cmp(v_slot_66.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_SLOT_COUNT")?)<0.0)){c.step()?;'v_loop_65_next: {{

if c.truth(D((c.int(v_disabled_61.get())&c.int(D((c.int(D(1.0))<<(c.int(v_slot_66.get())&31))as f64)))as f64)){break 'v_loop_65_next;}
let _=c.method(v_stages_62.get(),S("push"),&[c.obj(&[(S("slot"),v_slot_66.get()),
(S("dpi"),c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"rawToDpi")?,U,&[v_sensor_59.get(),c.get(v_block_58.get(),c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"slotOffset")?,U,&[v_block_58.get(),v_slot_66.get()])?)?])?)])])?;
}}let _={let old=v_slot_66.get();let new=c.add(old,D(1.0));store(&v_slot_66,new);old};}}
c.assign(v_pollingCode_63,D((c.int(c.get(v_block_58.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_POLLING")?)?)&c.int(D(15.0)))as f64));
store(&v_pollingHz_64,{let left=c.method(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_POLLING_RATES")?,S("find"),&[c.func(v_callback_67,false,Some(this),&[v_pollingCode_63])])?;if left.nil(){Null}else{left}});
return Ok(c.obj(&[(S("sensor"),v_sensor_59.get()),
(S("sensorName"),{let left='v_opt_69: {c.get({let optional=v_info_60.get();if optional.nil(){break 'v_opt_69 U;}optional},S("name"))?};if left.nil(){Null}else{left}}),
(S("maxDpi"),{let left='v_opt_70: {c.get({let optional=v_info_60.get();if optional.nil(){break 'v_opt_70 U;}optional},S("maxDpi"))?};if left.nil(){Null}else{left}}),
(S("pollingHz"),v_pollingHz_64.get()),
(S("xyIndependent"),B(!c.eq(D((c.int(D((c.int(c.get(v_block_58.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_POLLING")?)?)>>(c.int(D(4.0))&31))as f64))&c.int(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"FLAG_XY_INDEPENDENT")?))as f64),D(0.0)))),
(S("stages"),v_stages_62.get()),
(S("activeStage"),D(c.num(D((c.int(c.get(v_block_58.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_STAGES")?)?)>>(c.int(D(4.0))&31))as f64))-c.num(D(1.0)))),
(S("effect"),c.get(v_block_58.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_EFFECT")?)?),
(S("staticColor"),c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"rgbAt")?,U,&[v_block_58.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_SINGLE_COLOR")?])?),
(S("breathingSingleColor"),c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"rgbAt")?,U,&[v_block_58.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_BREATHING1_COLOR")?])?),
(S("glorious"),c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"params")?,U,&[v_block_58.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_GLORIOUS")?])?),
(S("static"),c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"params")?,U,&[v_block_58.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_SINGLE")?])?),
(S("breathing"),c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"params")?,U,&[v_block_58.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_BREATHING")?])?),
(S("wave"),c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"params")?,U,&[v_block_58.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_WAVE")?])?),
(S("breathingSingle"),c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"params")?,U,&[v_block_58.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_BREATHING1")?])?)]));
}
Ok(U)
}
// editable @ 233
fn v_editable_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_72=Cell::new(U);
store(&v_block_72,arg(args,0));
{

return Ok(c.method(c.global("Uint8Array"),S("from"),&[v_block_72.get()])?);
}
Ok(U)
}
// gloriousSinowealthWithPollingRate @ 237
fn v_gloriousSinowealthWithPollingRate_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_74=Cell::new(U);
let v_hz_75=Cell::new(U);
store(&v_block_74,arg(args,0));
store(&v_hz_75,arg(args,1));
{
let v_code_76=Cell::new(U);
let v_next_77=Cell::new(U);
store(&v_code_76,c.get(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_POLLING_CODES")?,v_hz_75.get())?);
if c.truth(B(c.eq(v_code_76.get(),U))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Glorious polling rate "),v_hz_75.get(),S(" Hz is not one of "),c.method(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_POLLING_RATES")?,S("join"),&[S(", ")])?,S(".")])])?);
}}
store(&v_next_77,c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"editable")?,U,&[v_block_74.get()])?);
let _={let obj=v_next_77.get();let key=c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_POLLING")?;c.set(obj,key,D((c.int(D((c.int(c.get(v_next_77.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_POLLING")?)?)&c.int(D(240.0)))as f64))|c.int(v_code_76.get()))as f64))?};
return Ok(v_next_77.get());
}
Ok(U)
}
// gloriousSinowealthWithStageDpi @ 251
fn v_gloriousSinowealthWithStageDpi_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_79=Cell::new(U);
let v_stage_80=Cell::new(U);
let v_dpi_81=Cell::new(U);
store(&v_block_79,arg(args,0));
store(&v_stage_80,arg(args,1));
store(&v_dpi_81,arg(args,2));
{
let v_stages_82=Cell::new(U);
let v_entry_83=Cell::new(U);
let v_raw_84=Cell::new(U);
let v_next_85=Cell::new(U);
let v_offset_86=Cell::new(U);
let v_v_87=c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthDecodeConfig")?,U,&[v_block_79.get()])?;store(&v_stages_82,c.get(v_v_87,S("stages"))?);
store(&v_entry_83,c.get(v_stages_82.get(),v_stage_80.get())?);
if c.truth(B(!c.truth(v_entry_83.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Glorious DPI stage "),v_stage_80.get(),S(" is outside 0-"),D(c.num(c.get(v_stages_82.get(),S("length"))?)-c.num(D(1.0))),S(".")])])?);}
store(&v_raw_84,c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"dpiToRaw")?,U,&[c.get(v_block_79.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_SENSOR")?)?,v_dpi_81.get()])?);
store(&v_next_85,c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"editable")?,U,&[v_block_79.get()])?);
store(&v_offset_86,c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"slotOffset")?,U,&[v_next_85.get(),c.get(v_entry_83.get(),S("slot"))?])?);
let _={let obj=v_next_85.get();let key=v_offset_86.get();c.set(obj,key,v_raw_84.get())?};
if c.truth(D((c.int(D((c.int(c.get(v_next_85.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_POLLING")?)?)>>(c.int(D(4.0))&31))as f64))&c.int(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"FLAG_XY_INDEPENDENT")?))as f64)){let _={let obj=v_next_85.get();let key=c.add(v_offset_86.get(),D(1.0));c.set(obj,key,v_raw_84.get())?};}
return Ok(v_next_85.get());
}
Ok(U)
}
// gloriousSinowealthWithActiveStage @ 265
fn v_gloriousSinowealthWithActiveStage_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_89=Cell::new(U);
let v_stage_90=Cell::new(U);
store(&v_block_89,arg(args,0));
store(&v_stage_90,arg(args,1));
{
let v_stages_91=Cell::new(U);
let v_next_92=Cell::new(U);
let v_v_93=c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthDecodeConfig")?,U,&[v_block_89.get()])?;store(&v_stages_91,c.get(v_v_93,S("stages"))?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_90.get()])?));if !c.truth(left){B(c.cmp(v_stage_90.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_90.get(),c.get(v_stages_91.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Glorious DPI stage "),v_stage_90.get(),S(" is outside 0-"),D(c.num(c.get(v_stages_91.get(),S("length"))?)-c.num(D(1.0))),S(".")])])?);
}}
store(&v_next_92,c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"editable")?,U,&[v_block_89.get()])?);
let _={let obj=v_next_92.get();let key=c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_STAGES")?;c.set(obj,key,D((c.int(D((c.int(c.add(v_stage_90.get(),D(1.0)))<<(c.int(D(4.0))&31))as f64))|c.int(D((c.int(c.get(v_next_92.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_STAGES")?)?)&c.int(D(15.0)))as f64)))as f64))?};
return Ok(v_next_92.get());
}
Ok(U)
}
// gloriousSinowealthSupportsEffect @ 275
fn v_gloriousSinowealthSupportsEffect_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_95=Cell::new(U);
let v_effect_96=Cell::new(U);
store(&v_block_95,arg(args,0));
store(&v_effect_96,arg(args,1));
{

if c.truth(B(c.eq(c.get(v_block_95.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_EFFECT")?)?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_NONE")?))){return Ok(B(false));}
'v_switch_97:{let disc=v_effect_96.get();let start=if c.eq(disc,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_OFF")?){0}else if c.eq(disc,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_WAVE")?){1}else if c.eq(disc,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_BREATHING_SINGLE")?){2}else {3};if start<=0 {return Ok(B(true));}
if start<=1 {return Ok(B(c.cmp(c.get(v_block_95.get(),S("length"))?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_WAVE")?)>0.0));}
if start<=2 {return Ok(B(c.cmp(c.get(v_block_95.get(),S("length"))?,c.add(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_BREATHING1_COLOR")?,D(3.0)))>=0.0));}
if start<=3 {return Ok(B(c.cmp(c.get(v_block_95.get(),S("length"))?,c.add(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_SINGLE_COLOR")?,D(3.0)))>=0.0));}}
}
Ok(U)
}
// checkNibble @ 285
fn v_checkNibble_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_99=Cell::new(U);
let v_value_100=Cell::new(U);
let v_min_101=Cell::new(U);
let v_max_102=Cell::new(U);
store(&v_name_99,arg(args,0));
store(&v_value_100,arg(args,1));
store(&v_min_101,arg(args,2));
store(&v_max_102,arg(args,3));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_100.get()])?));if !c.truth(left){B(c.cmp(v_value_100.get(),v_min_101.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_100.get(),v_max_102.get())>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Glorious "),v_name_99.get(),S(" "),v_value_100.get(),S(" is outside "),v_min_101.get(),S("-"),v_max_102.get(),S(".")])])?);}
}
Ok(U)
}
// gloriousSinowealthWithLighting @ 294
fn v_gloriousSinowealthWithLighting_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_104=Cell::new(U);
let v_change_105=Cell::new(U);
store(&v_block_104,arg(args,0));
store(&v_change_105,arg(args,1));
{
let v_next_106=Cell::new(U);
let v_offset_107=Cell::new(U);
let v_brightness_108=Cell::new(U);
let v_speed_109=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthSupportsEffect")?,U,&[v_block_104.get(),c.get(v_change_105.get(),S("effect"))?])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This Glorious mouse's settings block cannot hold lighting effect "),c.get(v_change_105.get(),S("effect"))?,S(".")])])?);
}}
store(&v_next_106,c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"editable")?,U,&[v_block_104.get()])?);
let _={let obj=v_next_106.get();let key=c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_EFFECT")?;c.set(obj,key,c.get(v_change_105.get(),S("effect"))?)?};
if c.truth(B(c.eq(c.get(v_change_105.get(),S("effect"))?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_OFF")?))){return Ok(v_next_106.get());}
store(&v_offset_107,{if c.truth(B(c.eq(c.get(v_change_105.get(),S("effect"))?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_GLORIOUS")?))){c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_GLORIOUS")?}else{{if c.truth(B(c.eq(c.get(v_change_105.get(),S("effect"))?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_STATIC")?))){c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_SINGLE")?}else{{if c.truth(B(c.eq(c.get(v_change_105.get(),S("effect"))?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_BREATHING")?))){c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_BREATHING")?}else{{if c.truth(B(c.eq(c.get(v_change_105.get(),S("effect"))?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_WAVE")?))){c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_WAVE")?}else{c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_BREATHING1")?}}}}}}}});
store(&v_brightness_108,D((c.int(c.get(v_next_106.get(),v_offset_107.get())?)>>(c.int(D(4.0))&31))as f64));
store(&v_speed_109,D((c.int(c.get(v_next_106.get(),v_offset_107.get())?)&c.int(D(15.0)))as f64));
if c.truth(B(!c.eq(c.get(v_change_105.get(),S("brightness"))?,U))){{

let _=c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"checkNibble")?,U,&[S("brightness"),c.get(v_change_105.get(),S("brightness"))?,D(1.0),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_MAX_BRIGHTNESS")?])?;
let _={store(&v_brightness_108,c.get(v_change_105.get(),S("brightness"))?)};
}}
if c.truth(B(c.eq(c.get(v_change_105.get(),S("effect"))?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_STATIC")?))){{

if c.truth(B(!c.eq(c.get(v_change_105.get(),S("speed"))?,U))){return Err(c.new_(c.global("Error"),&[S("Glorious Static lighting has no speed.")])?);}
let _={store(&v_speed_109,D(0.0))};
}}else{if c.truth(B(!c.eq(c.get(v_change_105.get(),S("speed"))?,U))){{

let _=c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"checkNibble")?,U,&[S("lighting speed"),c.get(v_change_105.get(),S("speed"))?,D(1.0),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_MAX_SPEED")?])?;
let _={store(&v_speed_109,c.get(v_change_105.get(),S("speed"))?)};
}}}
let _={let obj=v_next_106.get();let key=v_offset_107.get();c.set(obj,key,D((c.int(D((c.int(v_brightness_108.get())<<(c.int(D(4.0))&31))as f64))|c.int(v_speed_109.get()))as f64))?};
if c.truth(B(!c.eq(c.get(v_change_105.get(),S("color"))?,U))){{
let v_colorOffset_110=Cell::new(U);
store(&v_colorOffset_110,{if c.truth(B(c.eq(c.get(v_change_105.get(),S("effect"))?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_STATIC")?))){c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_SINGLE_COLOR")?}else{{if c.truth(B(c.eq(c.get(v_change_105.get(),S("effect"))?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_BREATHING_SINGLE")?))){c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"OFFSET_BREATHING1_COLOR")?}else{Null}}}});
if c.truth(B(c.eq(v_colorOffset_110.get(),Null))){return Err(c.new_(c.global("Error"),&[S("Only Static and Breathing single lighting take a colour on this Glorious mouse.")])?);}
let _=c.method(v_next_106.get(),S("set"),&[c.list(&[c.get(c.get(v_change_105.get(),S("color"))?,S("r"))?,c.get(c.get(v_change_105.get(),S("color"))?,S("b"))?,c.get(c.get(v_change_105.get(),S("color"))?,S("g"))?]),v_colorOffset_110.get()])?;
}}
return Ok(v_next_106.get());
}
Ok(U)
}
// gloriousSinowealthEncodeConfigWrite @ 339
fn v_gloriousSinowealthEncodeConfigWrite_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_112=Cell::new(U);
let v_size_113=Cell::new(U);
let v_frameLength_114=Cell::new(U);
store(&v_block_112,arg(args,0));
store(&v_size_113,arg(args,1));
store(&v_frameLength_114,arg(args,2));
{
let v_frame_115=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_block_112.get(),S("length"))?,v_size_113.get())<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Glorious settings block is "),c.get(v_block_112.get(),S("length"))?,S(" bytes; expected "),v_size_113.get(),S(".")])])?);}
if c.truth(B(c.cmp(v_frameLength_114.get(),v_size_113.get())<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Glorious write report of "),v_frameLength_114.get(),S(" bytes cannot hold a "),v_size_113.get(),S("-byte settings block.")])])?);}
store(&v_frame_115,c.new_(c.global("Uint8Array"),&[v_frameLength_114.get()])?);
let _=c.method(v_frame_115.get(),S("set"),&[c.method(v_block_112.get(),S("subarray"),&[D(0.0),v_size_113.get()])?])?;
let _={let obj=v_frame_115.get();let key=D(3.0);c.set(obj,key,D(c.num(v_size_113.get())-c.num(D(8.0))))?};
return Ok(v_frame_115.get());
}
Ok(U)
}
