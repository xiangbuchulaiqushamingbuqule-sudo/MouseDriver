// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// instant/protocol.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_instant_protocol","instantDpiCode",c.func(v_instantDpiCode_1,false,None,&[]));
c.define("m_instant_protocol","instantDpiFromCode",c.func(v_instantDpiFromCode_4,false,None,&[]));
c.define("m_instant_protocol","decodeInstantPollingRate",c.func(v_decodeInstantPollingRate_7,false,None,&[]));
c.define("m_instant_protocol","encodeInstantPollingRate",c.func(v_encodeInstantPollingRate_13,false,None,&[]));
c.define("m_instant_protocol","decodeInstantDpiStages",c.func(v_decodeInstantDpiStages_16,false,None,&[]));
c.define("m_instant_protocol","encodeInstantDpiStages",c.func(v_encodeInstantDpiStages_41,false,None,&[]));
c.define("m_instant_protocol","formatHexColor",c.func(v_formatHexColor_51,false,None,&[]));
c.define("m_instant_protocol","parseHexColor",c.func(v_parseHexColor_58,false,None,&[]));
c.define("m_instant_protocol","decodeInstantDpiStageColors",c.func(v_decodeInstantDpiStageColors_61,false,None,&[]));
c.define("m_instant_protocol","encodeInstantDpiStageColor",c.func(v_encodeInstantDpiStageColor_72,false,None,&[]));
c.define("m_instant_protocol","decodeInstantLighting",c.func(v_decodeInstantLighting_82,false,None,&[]));
c.define("m_instant_protocol","encodeInstantLighting",c.func(v_encodeInstantLighting_102,false,None,&[]));
c.define("m_instant_protocol","instantDpiGearIndex",c.func(v_instantDpiGearIndex_121,false,None,&[]));
c.define("m_instant_protocol","byte",c.func(v_byte_124,false,None,&[]));
c.define("m_instant_protocol","instantFrame",c.func(v_instantFrame_127,false,None,&[]));
c.define("m_instant_protocol","instantBlockWriteFrames",c.func(v_instantBlockWriteFrames_135,false,None,&[]));
c.define("m_instant_protocol","instantBlockReadFrames",c.func(v_instantBlockReadFrames_145,false,None,&[]));
c.define("m_instant_protocol","instantBlockReadByteFrame",c.func(v_instantBlockReadByteFrame_154,false,None,&[]));
c.define("m_instant_protocol","decodeInstantReadByte",c.func(v_decodeInstantReadByte_158,false,None,&[]));
c.define("m_instant_protocol","instantDpiFrames",c.func(v_instantDpiFrames_160,false,None,&[]));
c.define("m_instant_protocol","instantModeFrames",c.func(v_instantModeFrames_167,false,None,&[]));
c.define("m_instant_protocol","decodeInstantConfig",c.func(v_decodeInstantConfig_169,false,None,&[]));
c.define("m_instant_protocol","decodeInstantStatus",c.func(v_decodeInstantStatus_171,false,None,&[]));
c.define("m_instant_protocol","INSTANT_VENDOR_ID",D(12538.0));
c.define("m_instant_protocol","INSTANT_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[D(5184.0),D(7681.0),D(32639.0)])])?);
c.define("m_instant_protocol","INSTANT_USAGE_PAGE",D(65281.0));
c.define("m_instant_protocol","INSTANT_USAGE",D(1.0));
c.define("m_instant_protocol","INSTANT_INTERFACE",D(1.0));
c.define("m_instant_protocol","INSTANT_REPORT_ID",D(7.0));
c.define("m_instant_protocol","INSTANT_FRAME_LENGTH",D(8.0));
c.define("m_instant_protocol","INSTANT_STATUS_LENGTH",D(32.0));
c.define("m_instant_protocol","INSTANT_COMMAND",c.obj(&[(S("block"),D(24.0)),
(S("dpi"),D(18.0)),
(S("apply"),D(17.0)),
(S("buttonMap"),D(9.0)),
(S("keyCode"),D(23.0)),
(S("notice"),D(19.0))]));
c.define("m_instant_protocol","INSTANT_BLOCK",c.obj(&[(S("write"),D(3.0)),
(S("read"),D(5.0)),
(S("finish"),D(9.0)),
(S("commit"),D(0.0)),
(S("mode"),D(16.0))]));
c.define("m_instant_protocol","INSTANT_CONFIG",c.obj(&[(S("header"),D(0.0)),
(S("keymap"),D(7.0)),
(S("stageEnable"),D(28.0)),
(S("stageColorsA"),D(32.0)),
(S("stageColorsB"),D(40.0)),
(S("sensor"),D(48.0)),
(S("lightingDirection"),D(58.0)),
(S("lighting"),D(62.0)),
(S("trailer"),D(3968.0))]));
c.define("m_instant_protocol","INSTANT_CONFIG_LENGTH",D(4096.0));
c.define("m_instant_protocol","INSTANT_DPI_GEARS",c.list(&[D(200.0),D(400.0),D(600.0),D(800.0),D(1000.0),D(1200.0),D(1400.0),D(1600.0),D(1800.0),D(2000.0),D(2400.0),D(3200.0),D(4000.0),D(4800.0),D(5600.0),D(6400.0),D(7200.0),D(8000.0),D(8800.0),D(9600.0),D(10400.0),D(11200.0),D(12800.0)]));
c.define("m_instant_protocol","INSTANT_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_instant_protocol","INSTANT_SETTINGS_ADDR",c.literal("{\"profile\":1,\"dpiHighBits\":19,\"dpiStagesLow\":21,\"activeDpiStage\":24,\"dpiStageEnable\":25,\"lightingMode\":28,\"pollingRate\":30,\"stageColors\":32,\"lightingEnable\":51,\"lightingBrightness\":63,\"rangeStart\":0,\"rangeLength\":64}")?);
c.define("m_instant_protocol","INSTANT_MAX_DPI_STAGES",D(6.0));
c.define("m_instant_protocol","INSTANT_DPI_CODES",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0),D(6.0),D(7.0),D(8.0),D(9.0),D(10.0),D(12.0),D(13.0),D(14.0),D(15.0),D(16.0),D(17.0),D(18.0),D(19.0),D(20.0),D(21.0),D(22.0),D(23.0),D(24.0)]));
c.define("m_instant_protocol","INSTANT_POLLING_RATE_CODES",c.obj(&[(S("125"),D(7.0)),
(S("250"),D(3.0)),
(S("500"),D(1.0)),
(S("1000"),D(0.0))]));
c.define("m_instant_protocol","INSTANT_LIGHTING_MODES",c.obj(&[(S("Breathing single"),D(8.0)),
(S("Breathing Loop"),D(9.0)),
(S("Static DPI"),D(10.0)),
(S("Neon"),D(14.0)),
(S("Wave"),D(15.0)),
(S("Off"),D(13.0))]));
c.define("m_instant_protocol","INSTANT_BRIGHTNESS_LEVELS",c.list(&[D(15.0),D(30.0),D(45.0),D(60.0),D(75.0),D(90.0),D(100.0)]));
c.define("m_instant_protocol","INSTANT_SPEEDS",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0),D(6.0)]));
Ok(U)
}
// instantDpiCode @ 142
fn v_instantDpiCode_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_2=Cell::new(U);
store(&v_dpi_2,arg(args,0));
{
let v_index_3=Cell::new(U);
store(&v_index_3,c.method(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_DPI_GEARS")?,S("indexOf"),&[v_dpi_2.get()])?);
return Ok({if c.truth(B(c.cmp(v_index_3.get(),D(0.0))<0.0)){Null}else{c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_DPI_CODES")?,v_index_3.get())?}});
}
Ok(U)
}
// instantDpiFromCode @ 146
fn v_instantDpiFromCode_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_5=Cell::new(U);
store(&v_code_5,arg(args,0));
{
let v_index_6=Cell::new(U);
store(&v_index_6,c.method(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_DPI_CODES")?,S("indexOf"),&[v_code_5.get()])?);
return Ok({if c.truth(B(c.cmp(v_index_6.get(),D(0.0))<0.0)){Null}else{c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_DPI_GEARS")?,v_index_6.get())?}});
}
Ok(U)
}
// decodeInstantPollingRate @ 150
fn v_decodeInstantPollingRate_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_8=Cell::new(U);
store(&v_code_8,arg(args,0));
{

{'v_loop_9: for elem in c.items(c.method(c.global("Object"),S("entries"),&[c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_POLLING_RATE_CODES")?])?)?{c.step()?;let v_hz_10=Cell::new(U);
let v_value_11=Cell::new(U);let v_v_12=elem;store(&v_hz_10,c.get(v_v_12,D(0.0))?);store(&v_value_11,c.get(v_v_12,D(1.0))?);'v_loop_9_next: {{

if c.truth(B(c.eq(v_value_11.get(),v_code_8.get()))){return Ok(c.call(c.global("Number"),U,&[v_hz_10.get()])?);}
}}}}
return Ok(Null);
}
Ok(U)
}
// encodeInstantPollingRate @ 157
fn v_encodeInstantPollingRate_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_14=Cell::new(U);
store(&v_hz_14,arg(args,0));
{
let v_code_15=Cell::new(U);
store(&v_code_15,c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_POLLING_RATE_CODES")?,v_hz_14.get())?);
if c.truth(B(c.eq(v_code_15.get(),U))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported A825 polling rate: "),v_hz_14.get(),S("")])])?);
}}
return Ok(v_code_15.get());
}
Ok(U)
}
// callback @ 169
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_baseAddress_18=caps[0];
let v_addr_32=Cell::new(U);
store(&v_addr_32,arg(args,0));
Ok(D(c.num(v_addr_32.get())-c.num(c.val(v_baseAddress_18))))
}
// decodeInstantDpiStages @ 168
fn v_decodeInstantDpiStages_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_17=Cell::new(U);
let v_baseAddress_18=c.slot(U);
store(&v_bytes_17,arg(args,0));
let v_v_19=arg(args,1);c.assign(v_baseAddress_18,if v_v_19.undef(){D(0.0)}else{v_v_19});
{
let v_off_20=Cell::new(U);
let v_iHigh_21=Cell::new(U);
let v_iLow_22=Cell::new(U);
let v_iActive_23=Cell::new(U);
let v_iEnable_24=Cell::new(U);
let v_highBits_25=Cell::new(U);
let v_stages_26=Cell::new(U);
let v_enableMask_27=Cell::new(U);
let v_enabledCount_28=Cell::new(U);
let v_rawActiveByte_29=Cell::new(U);
let v_activeStage_30=Cell::new(U);
store(&v_off_20,c.func(v_callback_31,false,Some(this),&[v_baseAddress_18]));
store(&v_iHigh_21,c.call(v_off_20.get(),U,&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiHighBits"))?])?);
store(&v_iLow_22,c.call(v_off_20.get(),U,&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiStagesLow"))?])?);
store(&v_iActive_23,c.call(v_off_20.get(),U,&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("activeDpiStage"))?])?);
store(&v_iEnable_24,c.call(v_off_20.get(),U,&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiStageEnable"))?])?);
if c.truth({let left=B(c.cmp(v_iHigh_21.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(v_iEnable_24.get(),c.get(v_bytes_17.get(),S("length"))?)>=0.0)}else{left}}){return Ok(Null);}
store(&v_highBits_25,c.get(v_bytes_17.get(),v_iHigh_21.get())?);
store(&v_stages_26,c.list(&[]));
{let v_stage_34=Cell::new(U);store(&v_stage_34,D(0.0));'v_loop_33: while c.truth(B(c.cmp(v_stage_34.get(),c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_MAX_DPI_STAGES")?)<0.0)){c.step()?;'v_loop_33_next: {{
let v_packed_35=Cell::new(U);
let v_lowNibble_36=Cell::new(U);
let v_highBit_37=Cell::new(U);
let v_code_38=Cell::new(U);
store(&v_packed_35,c.get(v_bytes_17.get(),c.add(v_iLow_22.get(),D((c.int(v_stage_34.get())>>(c.int(D(1.0))&31))as f64)))?);
store(&v_lowNibble_36,{if c.truth(B(c.eq(D(c.num(v_stage_34.get())%c.num(D(2.0))),D(0.0)))){D((c.int(D(((c.int(v_packed_35.get())as u32)>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64)}else{D((c.int(v_packed_35.get())&c.int(D(15.0)))as f64)}});
store(&v_highBit_37,D((c.int(D(((c.int(v_highBits_25.get())as u32)>>(c.int(v_stage_34.get())&31))as f64))&c.int(D(1.0)))as f64));
store(&v_code_38,D((c.int(D((c.int(v_highBit_37.get())<<(c.int(D(4.0))&31))as f64))|c.int(v_lowNibble_36.get()))as f64));
let _=c.method(v_stages_26.get(),S("push"),&[{let left=c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantDpiFromCode")?,U,&[v_code_38.get()])?;if left.nil(){D(0.0)}else{left}}])?;
}}let _={let old=v_stage_34.get();let new=c.add(old,D(1.0));store(&v_stage_34,new);new};}}
store(&v_enableMask_27,D((c.int(c.get(v_bytes_17.get(),v_iEnable_24.get())?)&c.int(D(63.0)))as f64));
store(&v_enabledCount_28,D(1.0));
{let v_bit_40=Cell::new(U);store(&v_bit_40,D(c.num(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_MAX_DPI_STAGES")?)-c.num(D(1.0))));'v_loop_39: while c.truth(B(c.cmp(v_bit_40.get(),D(0.0))>=0.0)){c.step()?;'v_loop_39_next: {{

if c.truth(D((c.int(D(((c.int(v_enableMask_27.get())as u32)>>(c.int(v_bit_40.get())&31))as f64))&c.int(D(1.0)))as f64)){{

let _={store(&v_enabledCount_28,c.add(v_bit_40.get(),D(1.0)))};
break 'v_loop_39;
}}
}}let _={let old=v_bit_40.get();let new=D(c.num(old)-c.num(D(1.0)));store(&v_bit_40,new);new};}}
store(&v_rawActiveByte_29,c.get(v_bytes_17.get(),v_iActive_23.get())?);
store(&v_activeStage_30,c.method(c.global("Math"),S("min"),&[D((c.int(v_rawActiveByte_29.get())&c.int(D(7.0)))as f64),D(c.num(v_enabledCount_28.get())-c.num(D(1.0)))])?);
return Ok(c.obj(&[(S("stages"),v_stages_26.get()),
(S("enabledCount"),v_enabledCount_28.get()),
(S("activeStage"),v_activeStage_30.get()),
(S("rawActiveByte"),v_rawActiveByte_29.get())]));
}
Ok(U)
}
// encodeInstantDpiStages @ 198
fn v_encodeInstantDpiStages_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_42=Cell::new(U);
store(&v_stages_42,arg(args,0));
{
let v_highBits_43=Cell::new(U);
let v_lowBytes_44=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_stages_42.get(),S("length"))?,c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_MAX_DPI_STAGES")?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Expected "),c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_MAX_DPI_STAGES")?,S(" A825 DPI stages, got "),c.get(v_stages_42.get(),S("length"))?,S("")])])?);
}}
store(&v_highBits_43,D(0.0));
store(&v_lowBytes_44,c.list(&[D(0.0),D(0.0),D(0.0)]));
{let v_stage_46=Cell::new(U);store(&v_stage_46,D(0.0));'v_loop_45: while c.truth(B(c.cmp(v_stage_46.get(),c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_MAX_DPI_STAGES")?)<0.0)){c.step()?;'v_loop_45_next: {{
let v_dpi_47=Cell::new(U);
let v_code_48=Cell::new(U);
let v_nibble_49=Cell::new(U);
let v_byteIndex_50=Cell::new(U);
store(&v_dpi_47,c.get(v_stages_42.get(),v_stage_46.get())?);
store(&v_code_48,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantDpiCode")?,U,&[v_dpi_47.get()])?);
if c.truth(B(c.loose(v_code_48.get(),Null))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported A825 DPI: "),v_dpi_47.get(),S("")])])?);
}}
if c.truth(D((c.int(D(((c.int(v_code_48.get())as u32)>>(c.int(D(4.0))&31))as f64))&c.int(D(1.0)))as f64)){let _={let old=v_highBits_43.get();let new=D((c.int(old)|c.int(D((c.int(D(1.0))<<(c.int(v_stage_46.get())&31))as f64)))as f64);store(&v_highBits_43,new);new};}
store(&v_nibble_49,D((c.int(v_code_48.get())&c.int(D(15.0)))as f64));
store(&v_byteIndex_50,D((c.int(v_stage_46.get())>>(c.int(D(1.0))&31))as f64));
if c.truth(B(c.eq(D(c.num(v_stage_46.get())%c.num(D(2.0))),D(0.0)))){{

let _={let obj=v_lowBytes_44.get();let key=v_byteIndex_50.get();let old=c.get(obj,key)?;let new=D((c.int(old)|c.int(D((c.int(v_nibble_49.get())<<(c.int(D(4.0))&31))as f64)))as f64);c.set(obj,key,new)?;new};
}}else{{

let _={let obj=v_lowBytes_44.get();let key=v_byteIndex_50.get();let old=c.get(obj,key)?;let new=D((c.int(old)|c.int(v_nibble_49.get()))as f64);c.set(obj,key,new)?;new};
}}
}}let _={let old=v_stage_46.get();let new=c.add(old,D(1.0));store(&v_stage_46,new);new};}}
return Ok(c.obj(&[(S("highBits"),v_highBits_43.get()),
(S("lowBytes"),v_lowBytes_44.get())]));
}
Ok(U)
}
// callback @ 224
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_v_57=Cell::new(U);
store(&v_v_57,arg(args,0));
Ok(c.method(c.method(v_v_57.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// formatHexColor @ 223
fn v_formatHexColor_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_52=Cell::new(U);
let v_g_53=Cell::new(U);
let v_b_54=Cell::new(U);
store(&v_r_52,arg(args,0));
store(&v_g_53,arg(args,1));
store(&v_b_54,arg(args,2));
{
let v_hex_55=Cell::new(U);
store(&v_hex_55,c.func(v_callback_56,false,Some(this),&[]));
return Ok(c.concat(&[S("#"),c.call(v_hex_55.get(),U,&[v_r_52.get()])?,S(""),c.call(v_hex_55.get(),U,&[v_g_53.get()])?,S(""),c.call(v_hex_55.get(),U,&[v_b_54.get()])?,S("")]));
}
Ok(U)
}
// parseHexColor @ 227
fn v_parseHexColor_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_59=Cell::new(U);
store(&v_color_59,arg(args,0));
{
let v_match_60=Cell::new(U);
store(&v_match_60,c.method(c.pattern("^#?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$","i"),S("exec"),&[c.method(v_color_59.get(),S("trim"),&[])?])?);
if c.truth(B(!c.truth(v_match_60.get()))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid RGB hex color: "),v_color_59.get(),S("")])])?);
}}
return Ok(c.obj(&[(S("r"),c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_60.get(),D(1.0))?,D(16.0)])?),
(S("g"),c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_60.get(),D(2.0))?,D(16.0)])?),
(S("b"),c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_60.get(),D(3.0))?,D(16.0)])?)]));
}
Ok(U)
}
// decodeInstantDpiStageColors @ 242
fn v_decodeInstantDpiStageColors_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_62=Cell::new(U);
let v_baseAddress_63=Cell::new(U);
store(&v_bytes_62,arg(args,0));
let v_v_64=arg(args,1);store(&v_baseAddress_63,if v_v_64.undef(){D(0.0)}else{v_v_64});
{
let v_start_65=Cell::new(U);
let v_colors_66=Cell::new(U);
store(&v_start_65,D(c.num(c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("stageColors"))?)-c.num(v_baseAddress_63.get())));
if c.truth({let left=B(c.cmp(v_start_65.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(c.add(v_start_65.get(),D(c.num(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_MAX_DPI_STAGES")?)*c.num(D(3.0)))),c.get(v_bytes_62.get(),S("length"))?)>0.0)}else{left}}){return Ok(Null);}
store(&v_colors_66,c.list(&[]));
{let v_stage_68=Cell::new(U);store(&v_stage_68,D(0.0));'v_loop_67: while c.truth(B(c.cmp(v_stage_68.get(),c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_MAX_DPI_STAGES")?)<0.0)){c.step()?;'v_loop_67_next: {{
let v_gNib_69=Cell::new(U);
let v_rNib_70=Cell::new(U);
let v_bNib_71=Cell::new(U);
store(&v_gNib_69,D(c.num(D(15.0))-c.num(D((c.int(c.get(v_bytes_62.get(),c.add(v_start_65.get(),D(c.num(v_stage_68.get())*c.num(D(3.0)))))?)&c.int(D(15.0)))as f64))));
store(&v_rNib_70,D(c.num(D(15.0))-c.num(D((c.int(c.get(v_bytes_62.get(),c.add(c.add(v_start_65.get(),D(c.num(v_stage_68.get())*c.num(D(3.0)))),D(1.0)))?)&c.int(D(15.0)))as f64))));
store(&v_bNib_71,D(c.num(D(15.0))-c.num(D((c.int(c.get(v_bytes_62.get(),c.add(c.add(v_start_65.get(),D(c.num(v_stage_68.get())*c.num(D(3.0)))),D(2.0)))?)&c.int(D(15.0)))as f64))));
let _=c.method(v_colors_66.get(),S("push"),&[c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"formatHexColor")?,U,&[D(c.num(v_rNib_70.get())*c.num(D(17.0))),D(c.num(v_gNib_69.get())*c.num(D(17.0))),D(c.num(v_bNib_71.get())*c.num(D(17.0)))])?])?;
}}let _={let old=v_stage_68.get();let new=c.add(old,D(1.0));store(&v_stage_68,new);new};}}
return Ok(v_colors_66.get());
}
Ok(U)
}
// callback @ 258
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_v_81=Cell::new(U);
store(&v_v_81,arg(args,0));
Ok(D(c.num(D(15.0))-c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_v_81.get())/c.num(D(17.0)))])?)))
}
// encodeInstantDpiStageColor @ 256
fn v_encodeInstantDpiStageColor_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_prevBytes_73=Cell::new(U);
let v_color_74=Cell::new(U);
store(&v_prevBytes_73,arg(args,0));
store(&v_color_74,arg(args,1));
{
let v_r_75=Cell::new(U);
let v_g_76=Cell::new(U);
let v_b_77=Cell::new(U);
let v_toNib_78=Cell::new(U);
let v_v_79=c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"parseHexColor")?,U,&[v_color_74.get()])?;store(&v_r_75,c.get(v_v_79,S("r"))?);store(&v_g_76,c.get(v_v_79,S("g"))?);store(&v_b_77,c.get(v_v_79,S("b"))?);
store(&v_toNib_78,c.func(v_callback_80,false,Some(this),&[]));
return Ok(c.list(&[D((c.int(D((c.int(c.get(v_prevBytes_73.get(),D(0.0))?)&c.int(D(240.0)))as f64))|c.int(D((c.int(c.call(v_toNib_78.get(),U,&[v_g_76.get()])?)&c.int(D(15.0)))as f64)))as f64),D((c.int(D((c.int(c.get(v_prevBytes_73.get(),D(1.0))?)&c.int(D(240.0)))as f64))|c.int(D((c.int(c.call(v_toNib_78.get(),U,&[v_r_75.get()])?)&c.int(D(15.0)))as f64)))as f64),D((c.int(D((c.int(c.get(v_prevBytes_73.get(),D(2.0))?)&c.int(D(240.0)))as f64))|c.int(D((c.int(c.call(v_toNib_78.get(),U,&[v_b_77.get()])?)&c.int(D(15.0)))as f64)))as f64)]));
}
Ok(U)
}
// decodeInstantLighting @ 277
fn v_decodeInstantLighting_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_83=Cell::new(U);
let v_baseAddress_84=Cell::new(U);
store(&v_bytes_83,arg(args,0));
let v_v_85=arg(args,1);store(&v_baseAddress_84,if v_v_85.undef(){D(0.0)}else{v_v_85});
{
let v_iMode_86=Cell::new(U);
let v_iEnable_87=Cell::new(U);
let v_iBright_88=Cell::new(U);
let v_rawModeByte_89=Cell::new(U);
let v_rawEnableByte_90=Cell::new(U);
let v_rawBrightnessByte_91=Cell::new(U);
let v_off_92=Cell::new(U);
let v_mode_93=Cell::new(U);
let v_speed_94=Cell::new(U);
let v_brightStep_95=Cell::new(U);
let v_brightIndex_96=Cell::new(U);
store(&v_iMode_86,D(c.num(c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("lightingMode"))?)-c.num(v_baseAddress_84.get())));
store(&v_iEnable_87,D(c.num(c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("lightingEnable"))?)-c.num(v_baseAddress_84.get())));
store(&v_iBright_88,D(c.num(c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("lightingBrightness"))?)-c.num(v_baseAddress_84.get())));
if c.truth({let left=B(c.cmp(v_iMode_86.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(v_iBright_88.get(),c.get(v_bytes_83.get(),S("length"))?)>=0.0)}else{left}}){return Ok(Null);}
store(&v_rawModeByte_89,c.get(v_bytes_83.get(),v_iMode_86.get())?);
store(&v_rawEnableByte_90,c.get(v_bytes_83.get(),v_iEnable_87.get())?);
store(&v_rawBrightnessByte_91,c.get(v_bytes_83.get(),v_iBright_88.get())?);
store(&v_off_92,{let left=B(!c.eq(D((c.int(v_rawEnableByte_90.get())&c.int(D(128.0)))as f64),D(0.0)));if !c.truth(left){B(c.eq(D(((c.int(v_rawModeByte_89.get())as u32)>>(c.int(D(4.0))&31))as f64),D(13.0)))}else{left}});
store(&v_mode_93,{if c.truth(v_off_92.get()){S("Off")}else{Null}});
if c.truth(B(!c.truth(v_off_92.get()))){{
let v_hi_97=Cell::new(U);
store(&v_hi_97,D(((c.int(v_rawModeByte_89.get())as u32)>>(c.int(D(4.0))&31))as f64));
{'v_loop_98: for elem in c.items(c.method(c.global("Object"),S("entries"),&[c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_LIGHTING_MODES")?])?)?{c.step()?;let v_name_99=Cell::new(U);
let v_code_100=Cell::new(U);let v_v_101=elem;store(&v_name_99,c.get(v_v_101,D(0.0))?);store(&v_code_100,c.get(v_v_101,D(1.0))?);'v_loop_98_next: {{

if c.truth(B(c.eq(v_code_100.get(),v_hi_97.get()))){{

let _={store(&v_mode_93,v_name_99.get())};
break 'v_loop_98;
}}
}}}}
}}
store(&v_speed_94,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[c.add(D((c.int(v_rawModeByte_89.get())&c.int(D(15.0)))as f64),D(1.0)),D(1.0)])?,D(6.0)])?);
store(&v_brightStep_95,D((c.int(D(((c.int(v_rawBrightnessByte_91.get())as u32)>>(c.int(D(4.0))&31))as f64))&c.int(D(7.0)))as f64));
store(&v_brightIndex_96,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[D(c.num(D(6.0))-c.num(v_brightStep_95.get())),D(0.0)])?,D(6.0)])?);
return Ok(c.obj(&[(S("mode"),v_mode_93.get()),
(S("speed"),v_speed_94.get()),
(S("brightness"),c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_BRIGHTNESS_LEVELS")?,v_brightIndex_96.get())?),
(S("rawModeByte"),v_rawModeByte_89.get()),
(S("rawEnableByte"),v_rawEnableByte_90.get()),
(S("rawBrightnessByte"),v_rawBrightnessByte_91.get())]));
}
Ok(U)
}
// encodeInstantLighting @ 309
fn v_encodeInstantLighting_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_options_103=Cell::new(U);
store(&v_options_103,arg(args,0));
{
let v_modeHi_104=Cell::new(U);
let v_rawSpeed_105=Cell::new(U);
let v_speedIdx_106=Cell::new(U);
let v_modeByte_107=Cell::new(U);
let v_rawBrightness_108=Cell::new(U);
let v_nearestIdx_109=Cell::new(U);
let v_bestDiff_110=Cell::new(U);
let v_brightStep_111=Cell::new(U);
let v_prevBrightOther_112=Cell::new(U);
let v_brightnessByte_113=Cell::new(U);
let v_isOff_114=Cell::new(U);
let v_enableByte_115=Cell::new(U);
let v_liveModeByte_116=Cell::new(U);
let v_liveFrame_117=Cell::new(U);
store(&v_modeHi_104,c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_LIGHTING_MODES")?,c.get(v_options_103.get(),S("mode"))?)?);
store(&v_rawSpeed_105,{if c.truth(c.method(c.global("Number"),S("isFinite"),&[c.get(v_options_103.get(),S("speed"))?])?){c.get(v_options_103.get(),S("speed"))?}else{D(3.0)}});
store(&v_speedIdx_106,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[D(c.num(c.method(c.global("Math"),S("round"),&[v_rawSpeed_105.get()])?)-c.num(D(1.0))),D(0.0)])?,D(5.0)])?);
store(&v_modeByte_107,D((c.int(D((c.int(D((c.int(v_modeHi_104.get())&c.int(D(15.0)))as f64))<<(c.int(D(4.0))&31))as f64))|c.int(v_speedIdx_106.get()))as f64));
store(&v_rawBrightness_108,{if c.truth(c.method(c.global("Number"),S("isFinite"),&[c.get(v_options_103.get(),S("brightness"))?])?){c.get(v_options_103.get(),S("brightness"))?}else{D(100.0)}});
store(&v_nearestIdx_109,D(6.0));
store(&v_bestDiff_110,D(f64::INFINITY));
{let v_i_119=Cell::new(U);store(&v_i_119,D(0.0));'v_loop_118: while c.truth(B(c.cmp(v_i_119.get(),c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_BRIGHTNESS_LEVELS")?,S("length"))?)<0.0)){c.step()?;'v_loop_118_next: {{
let v_diff_120=Cell::new(U);
store(&v_diff_120,c.method(c.global("Math"),S("abs"),&[D(c.num(c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_BRIGHTNESS_LEVELS")?,v_i_119.get())?)-c.num(v_rawBrightness_108.get()))])?);
if c.truth(B(c.cmp(v_diff_120.get(),v_bestDiff_110.get())<0.0)){{

let _={store(&v_bestDiff_110,v_diff_120.get())};
let _={store(&v_nearestIdx_109,v_i_119.get())};
}}
}}let _={let old=v_i_119.get();let new=c.add(old,D(1.0));store(&v_i_119,new);new};}}
store(&v_brightStep_111,D(c.num(D(6.0))-c.num(v_nearestIdx_109.get())));
store(&v_prevBrightOther_112,D((c.int({let left=c.get(v_options_103.get(),S("prevBrightnessByte"))?;if left.nil(){D(0.0)}else{left}})&c.int(D(143.0)))as f64));
store(&v_brightnessByte_113,D((c.int(v_prevBrightOther_112.get())|c.int(D((c.int(D((c.int(v_brightStep_111.get())&c.int(D(7.0)))as f64))<<(c.int(D(4.0))&31))as f64)))as f64));
store(&v_isOff_114,B(c.eq(c.get(v_options_103.get(),S("mode"))?,S("Off"))));
store(&v_enableByte_115,{if c.truth(v_isOff_114.get()){D((c.int(c.get(v_options_103.get(),S("prevEnableByte"))?)|c.int(D(128.0)))as f64)}else{D((c.int(c.get(v_options_103.get(),S("prevEnableByte"))?)&c.int(D((!c.int(D(128.0)))as f64)))as f64)}});
store(&v_liveModeByte_116,{if c.truth(v_isOff_114.get()){D(84.0)}else{v_modeByte_107.get()}});
store(&v_liveFrame_117,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantFrame")?,U,&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_COMMAND")?,S("notice"))?,c.list(&[D(0.0),v_liveModeByte_116.get(),D(7.0),v_brightnessByte_113.get(),D(3.0),D(255.0)])])?);
return Ok(c.obj(&[(S("modeByte"),v_modeByte_107.get()),
(S("enableByte"),v_enableByte_115.get()),
(S("brightnessByte"),v_brightnessByte_113.get()),
(S("liveFrame"),v_liveFrame_117.get())]));
}
Ok(U)
}
// instantDpiGearIndex @ 342
fn v_instantDpiGearIndex_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_122=Cell::new(U);
store(&v_dpi_122,arg(args,0));
{
let v_index_123=Cell::new(U);
store(&v_index_123,c.method(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_DPI_GEARS")?,S("indexOf"),&[v_dpi_122.get()])?);
return Ok({if c.truth(B(c.cmp(v_index_123.get(),D(0.0))<0.0)){Null}else{c.add(v_index_123.get(),D(1.0))}});
}
Ok(U)
}
// byte @ 346
fn v_byte_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_125=Cell::new(U);
let v_name_126=Cell::new(U);
store(&v_value_125,arg(args,0));
store(&v_name_126,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_125.get()])?));if !c.truth(left){B(c.cmp(v_value_125.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_125.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S(""),v_name_126.get(),S(" is not a byte: "),v_value_125.get(),S("")])])?);
}}
return Ok(v_value_125.get());
}
Ok(U)
}
// callback @ 360
fn v_callback_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frame_131=caps[0];
let v_value_133=Cell::new(U);
let v_index_134=Cell::new(U);
store(&v_value_133,arg(args,0));
store(&v_index_134,arg(args,1));
{

let _={let obj=c.val(v_frame_131);let key=c.add(D(2.0),v_index_134.get());c.set(obj,key,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"byte")?,U,&[v_value_133.get(),c.concat(&[S("parameter "),v_index_134.get(),S("")])])?)?};
}
Ok(U)
}
// instantFrame @ 353
fn v_instantFrame_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_128=Cell::new(U);
let v_params_129=Cell::new(U);
store(&v_command_128,arg(args,0));
let v_v_130=arg(args,1);store(&v_params_129,if v_v_130.undef(){c.list(&[])}else{v_v_130});
{
let v_frame_131=c.slot(U);
if c.truth(B(c.cmp(c.get(v_params_129.get(),S("length"))?,D(6.0))>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Instant frame takes at most 6 parameters, got "),c.get(v_params_129.get(),S("length"))?,S("")])])?);
}}
c.assign(v_frame_131,c.new_(c.global("Uint8Array"),&[c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_FRAME_LENGTH")?])?);
let _={let obj=c.val(v_frame_131);let key=D(0.0);c.set(obj,key,c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_REPORT_ID")?)?};
let _={let obj=c.val(v_frame_131);let key=D(1.0);c.set(obj,key,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"byte")?,U,&[v_command_128.get(),S("command")])?)?};
let _=c.method(v_params_129.get(),S("forEach"),&[c.func(v_callback_132,false,Some(this),&[v_frame_131])])?;
return Ok(c.val(v_frame_131));
}
Ok(U)
}
// callback @ 376
fn v_callback_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_low_138=caps[0];
let v_high_139=caps[1];
let v_last_140=caps[2];
let v_value_143=Cell::new(U);
let v_index_144=Cell::new(U);
store(&v_value_143,arg(args,0));
store(&v_index_144,arg(args,1));
Ok(c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantFrame")?,U,&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_COMMAND")?,S("block"))?,c.list(&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_BLOCK")?,S("write"))?,v_index_144.get(),c.val(v_low_138),c.val(v_high_139),c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"byte")?,U,&[v_value_143.get(),c.concat(&[S("data byte "),v_index_144.get(),S("")])])?,c.val(v_last_140)])])?)
}
// instantBlockWriteFrames @ 366
fn v_instantBlockWriteFrames_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_136=Cell::new(U);
let v_data_137=Cell::new(U);
store(&v_address_136,arg(args,0));
store(&v_data_137,arg(args,1));
{
let v_low_138=c.slot(U);
let v_high_139=c.slot(U);
let v_last_140=c.slot(U);
let v_frames_141=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_address_136.get()])?));if !c.truth(left){B(c.cmp(v_address_136.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_address_136.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid Instant block address: "),v_address_136.get(),S("")])])?);
}}
if c.truth({let left=B(c.eq(c.get(v_data_137.get(),S("length"))?,D(0.0)));if !c.truth(left){B(c.cmp(c.get(v_data_137.get(),S("length"))?,D(256.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid Instant block length: "),c.get(v_data_137.get(),S("length"))?,S("")])])?);
}}
c.assign(v_low_138,D((c.int(v_address_136.get())&c.int(D(255.0)))as f64));
c.assign(v_high_139,D((c.int(D(((c.int(v_address_136.get())as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));
c.assign(v_last_140,D(c.num(c.get(v_data_137.get(),S("length"))?)-c.num(D(1.0))));
store(&v_frames_141,c.method(v_data_137.get(),S("map"),&[c.func(v_callback_142,false,Some(this),&[v_low_138,v_high_139,v_last_140])])?);
let _=c.method(v_frames_141.get(),S("push"),&[c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantFrame")?,U,&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_COMMAND")?,S("block"))?,c.list(&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_BLOCK")?,S("finish"))?,D(0.0),c.val(v_low_138),c.val(v_high_139),D(0.0),c.val(v_last_140)])])?])?;
let _=c.method(v_frames_141.get(),S("push"),&[c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantFrame")?,U,&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_COMMAND")?,S("block"))?,c.list(&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_BLOCK")?,S("commit"))?,D(0.0),c.val(v_low_138),c.val(v_high_139),D(0.0),D(0.0)])])?])?;
return Ok(v_frames_141.get());
}
Ok(U)
}
// instantBlockReadFrames @ 403
fn v_instantBlockReadFrames_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_146=Cell::new(U);
let v_length_147=Cell::new(U);
store(&v_address_146,arg(args,0));
store(&v_length_147,arg(args,1));
{
let v_low_148=Cell::new(U);
let v_high_149=Cell::new(U);
let v_last_150=Cell::new(U);
let v_frames_151=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_address_146.get()])?));if !c.truth(left){B(c.cmp(v_address_146.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_address_146.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid Instant block address: "),v_address_146.get(),S("")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_length_147.get()])?));if !c.truth(left){B(c.cmp(v_length_147.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_length_147.get(),D(256.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid Instant block length: "),v_length_147.get(),S("")])])?);
}}
store(&v_low_148,D((c.int(v_address_146.get())&c.int(D(255.0)))as f64));
store(&v_high_149,D((c.int(D(((c.int(v_address_146.get())as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));
store(&v_last_150,D(c.num(v_length_147.get())-c.num(D(1.0))));
store(&v_frames_151,c.list(&[]));
{let v_index_153=Cell::new(U);store(&v_index_153,D(0.0));'v_loop_152: while c.truth(B(c.cmp(v_index_153.get(),v_length_147.get())<0.0)){c.step()?;'v_loop_152_next: {{

let _=c.method(v_frames_151.get(),S("push"),&[c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantFrame")?,U,&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_COMMAND")?,S("block"))?,c.list(&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_BLOCK")?,S("write"))?,v_index_153.get(),v_low_148.get(),v_high_149.get(),D(0.0),v_last_150.get()])])?])?;
}}let _={let old=v_index_153.get();let new=c.add(old,D(1.0));store(&v_index_153,new);new};}}
let _=c.method(v_frames_151.get(),S("push"),&[c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantFrame")?,U,&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_COMMAND")?,S("block"))?,c.list(&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_BLOCK")?,S("commit"))?,D(0.0),v_low_148.get(),v_high_149.get(),D(0.0),D(0.0)])])?])?;
return Ok(v_frames_151.get());
}
Ok(U)
}
// instantBlockReadByteFrame @ 435
fn v_instantBlockReadByteFrame_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_155=Cell::new(U);
let v_index_156=Cell::new(U);
let v_length_157=Cell::new(U);
store(&v_address_155,arg(args,0));
store(&v_index_156,arg(args,1));
store(&v_length_157,arg(args,2));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_address_155.get()])?));if !c.truth(left){B(c.cmp(v_address_155.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_address_155.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid Instant block address: "),v_address_155.get(),S("")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_length_157.get()])?));if !c.truth(left){B(c.cmp(v_length_157.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_length_157.get(),D(256.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid Instant block length: "),v_length_157.get(),S("")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_index_156.get()])?));if !c.truth(left){B(c.cmp(v_index_156.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_index_156.get(),v_length_157.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Instant block index "),v_index_156.get(),S(" is outside a "),v_length_157.get(),S("-byte block")])])?);
}}
return Ok(c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantFrame")?,U,&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_COMMAND")?,S("block"))?,c.list(&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_BLOCK")?,S("read"))?,v_index_156.get(),D((c.int(v_address_155.get())&c.int(D(255.0)))as f64),D((c.int(D(((c.int(v_address_155.get())as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D(0.0),D(c.num(v_length_157.get())-c.num(D(1.0)))])])?);
}
Ok(U)
}
// decodeInstantReadByte @ 455
fn v_decodeInstantReadByte_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_159=Cell::new(U);
store(&v_report_159,arg(args,0));
{

return Ok({if c.truth({let left=B(c.cmp(c.get(v_report_159.get(),S("length"))?,D(1.0))>0.0);if c.truth(left){B(c.eq(c.get(v_report_159.get(),D(0.0))?,c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_REPORT_ID")?))}else{left}}){c.get(v_report_159.get(),D(1.0))?}else{Null}});
}
Ok(U)
}
// instantDpiFrames @ 459
fn v_instantDpiFrames_160(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_161=Cell::new(U);
let v_mode_162=Cell::new(U);
store(&v_dpi_161,arg(args,0));
let v_v_163=arg(args,1);store(&v_mode_162,if v_v_163.undef(){D(0.0)}else{v_v_163});
{
let v_gear_164=Cell::new(U);
let v_units_165=Cell::new(U);
store(&v_gear_164,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantDpiGearIndex")?,U,&[v_dpi_161.get()])?);
if c.truth(B(c.loose(v_gear_164.get(),Null))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported A825 DPI: "),v_dpi_161.get(),S("")])])?);
}}
if c.truth(B(c.eq(v_mode_162.get(),D(0.0)))){{
let v_units_166=Cell::new(U);
store(&v_units_166,c.method(c.global("Math"),S("round"),&[D(c.num(v_dpi_161.get())/c.num(D(8.0)))])?);
if c.truth(B(c.cmp(v_units_166.get(),D(255.0))>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("A825 mode 0 stores DPI/8 in one byte; "),v_dpi_161.get(),S(" needs the 16-bit mode")])])?);
}}
return Ok(c.list(&[c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantFrame")?,U,&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_COMMAND")?,S("dpi"))?,c.list(&[v_units_166.get(),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0)])])?,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantFrame")?,U,&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_COMMAND")?,S("apply"))?])?]));
}}
store(&v_units_165,c.method(c.global("Math"),S("round"),&[D(c.num(v_dpi_161.get())/c.num(D(16.0)))])?);
return Ok(c.list(&[c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantFrame")?,U,&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_COMMAND")?,S("dpi"))?,c.list(&[D((c.int(D(((c.int(v_units_165.get())as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_units_165.get())&c.int(D(255.0)))as f64),D(0.0),D(0.0),D(0.0),D(0.0)])])?,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantFrame")?,U,&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_COMMAND")?,S("apply"))?])?]));
}
Ok(U)
}
// instantModeFrames @ 488
fn v_instantModeFrames_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enter_168=Cell::new(U);
store(&v_enter_168,arg(args,0));
{

return Ok(c.list(&[c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantFrame")?,U,&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_COMMAND")?,S("block"))?,c.list(&[{if c.truth(v_enter_168.get()){c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_BLOCK")?,S("mode"))?}else{D(0.0)}},D(0.0),D(0.0),D(0.0),D(0.0),D(0.0)])])?]));
}
Ok(U)
}
// decodeInstantConfig @ 493
fn v_decodeInstantConfig_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_170=Cell::new(U);
store(&v_bytes_170,arg(args,0));
{

return Ok(c.obj(&[(S("bytes"),v_bytes_170.get()),
(S("lightingDirectionByte"),{if c.truth(B(c.cmp(c.get(v_bytes_170.get(),S("length"))?,c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_CONFIG")?,S("lightingDirection"))?)>0.0)){c.get(v_bytes_170.get(),c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_CONFIG")?,S("lightingDirection"))?)?}else{Null}})]));
}
Ok(U)
}
// decodeInstantStatus @ 501
fn v_decodeInstantStatus_171(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_172=Cell::new(U);
store(&v_report_172,arg(args,0));
{
let v_hasReportId_173=Cell::new(U);
let v_offset_174=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_report_172.get(),S("length"))?,D(20.0))<0.0)){return Ok(Null);}
store(&v_hasReportId_173,B(c.eq(c.get(v_report_172.get(),S("length"))?,c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_STATUS_LENGTH")?)));
store(&v_offset_174,{if c.truth(v_hasReportId_173.get()){D(1.0)}else{D(0.0)}});
if c.truth({let left=v_hasReportId_173.get();if c.truth(left){B(!c.eq(c.get(v_report_172.get(),D(0.0))?,c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_REPORT_ID")?))}else{left}}){return Ok(Null);}
if c.truth(B(c.cmp(c.get(v_report_172.get(),S("length"))?,c.add(v_offset_174.get(),D(19.0)))<0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("firmware"),D((c.int(c.get(v_report_172.get(),c.add(v_offset_174.get(),D(1.0)))?)|c.int(D((c.int(c.get(v_report_172.get(),c.add(v_offset_174.get(),D(2.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("state"),c.get(v_report_172.get(),v_offset_174.get())?),
(S("sensorCpi"),D((c.int(c.get(v_report_172.get(),c.add(v_offset_174.get(),D(10.0)))?)|c.int(D((c.int(c.get(v_report_172.get(),c.add(v_offset_174.get(),D(11.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("magicOk"),{let left={let left=B(c.eq(c.get(v_report_172.get(),c.add(v_offset_174.get(),D(15.0)))?,D(36.0)));if c.truth(left){B(c.eq(c.get(v_report_172.get(),c.add(v_offset_174.get(),D(16.0)))?,D(90.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_report_172.get(),c.add(v_offset_174.get(),D(17.0)))?,D(165.0)))}else{left}})]));
}
Ok(U)
}
