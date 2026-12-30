// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/rival-100.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_rival_100","steelseriesRival100DpiOptions",c.func(v_steelseriesRival100DpiOptions_1,false,None,&[]));
c.define("m_steelseries_rival_100","encodeDpiByte",c.func(v_encodeDpiByte_6,false,None,&[]));
c.define("m_steelseries_rival_100","steelseriesRival100EncodeSensitivity1",c.func(v_steelseriesRival100EncodeSensitivity1_9,false,None,&[]));
c.define("m_steelseries_rival_100","steelseriesRival100EncodeSensitivity2",c.func(v_steelseriesRival100EncodeSensitivity2_12,false,None,&[]));
c.define("m_steelseries_rival_100","steelseriesRival100EncodePollingRate",c.func(v_steelseriesRival100EncodePollingRate_15,false,None,&[]));
c.define("m_steelseries_rival_100","steelseriesRival100SaveCommand",c.func(v_steelseriesRival100SaveCommand_19,false,None,&[]));
c.define("m_steelseries_rival_100","steelseriesRival100FirmwareQuery",c.func(v_steelseriesRival100FirmwareQuery_20,false,None,&[]));
c.define("m_steelseries_rival_100","steelseriesRival100ActiveCpiQuery",c.func(v_steelseriesRival100ActiveCpiQuery_21,false,None,&[]));
c.define("m_steelseries_rival_100","steelseriesRival100DecodeFirmware",c.func(v_steelseriesRival100DecodeFirmware_22,false,None,&[]));
c.define("m_steelseries_rival_100","encodeRgb",c.func(v_encodeRgb_25,false,None,&[]));
c.define("m_steelseries_rival_100","steelseriesRival100EncodeLedColor",c.func(v_steelseriesRival100EncodeLedColor_31,false,None,&[]));
c.define("m_steelseries_rival_100","steelseriesRival100EncodeLightEffect",c.func(v_steelseriesRival100EncodeLightEffect_36,false,None,&[]));
c.define("m_steelseries_rival_100","steelseriesRival100EncodeButton6Mode",c.func(v_steelseriesRival100EncodeButton6Mode_40,false,None,&[]));
c.define("m_steelseries_rival_100","RIVAL100_REPORT_ID",D(0.0));
c.define("m_steelseries_rival_100","RIVAL100_COMMAND",c.obj(&[(S("sensitivity1"),c.list(&[D(3.0),D(1.0)])),
(S("sensitivity2"),c.list(&[D(3.0),D(2.0)])),
(S("pollingRate"),c.list(&[D(4.0),D(0.0)])),
(S("ledColor"),c.list(&[D(5.0),D(0.0)])),
(S("ledPulsation"),c.list(&[D(7.0),D(0.0)])),
(S("button6Mode"),c.list(&[D(11.0)])),
(S("save"),c.list(&[D(9.0),D(0.0)])),
(S("firmware"),c.list(&[D(16.0),D(0.0)])),
(S("activeCpiIndex"),c.list(&[D(22.0),D(0.0)]))]));
c.define("m_steelseries_rival_100","RIVAL100_SAVE_COMMAND",c.list(&[D(9.0),D(0.0)]));
c.define("m_steelseries_rival_100","RIVAL100_FIRMWARE_RESPONSE_LENGTH",D(2.0));
c.define("m_steelseries_rival_100","RIVAL100_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_rival_100","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(1.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(250.0),D(3.0)]),c.list(&[D(125.0),D(4.0)])])])?);
c.define("m_steelseries_rival_100","RIVAL100_DPI_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(250.0),D(8.0)]),c.list(&[D(500.0),D(7.0)]),c.list(&[D(1000.0),D(6.0)]),c.list(&[D(1250.0),D(5.0)]),c.list(&[D(1500.0),D(4.0)]),c.list(&[D(1750.0),D(3.0)]),c.list(&[D(2000.0),D(2.0)]),c.list(&[D(4000.0),D(1.0)])])])?);
c.define("m_steelseries_rival_100","RIVAL100_DEFAULT_DPI_PRESET_1",D(1000.0));
c.define("m_steelseries_rival_100","RIVAL100_DEFAULT_DPI_PRESET_2",D(2000.0));
c.define("m_steelseries_rival_100","RIVAL100_DEFAULT_POLLING_RATE",D(1000.0));
c.define("m_steelseries_rival_100","Rival100ProtocolError",{let class=c.class("Rival100ProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_rival_100","RIVAL100_LIGHT_EFFECT_TO_BYTE",c.obj(&[(S("steady"),D(1.0)),
(S("breath"),D(3.0))]));
c.define("m_steelseries_rival_100","RIVAL100_BUTTON6_MODE_TO_BYTE",c.obj(&[(S("dpi"),D(0.0)),
(S("os"),D(1.0))]));
c.define("m_steelseries_rival_100","RIVAL100_PC_BANG_BUTTON6_PREFIX",c.list(&[D(0.0),D(14.0),D(1.0)]));
Ok(U)
}
// callback @ 94
fn v_callback_2(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_3=Cell::new(U);
let v_b_4=Cell::new(U);
store(&v_a_3,arg(args,0));
store(&v_b_4,arg(args,1));
Ok(D(c.num(v_a_3.get())-c.num(v_b_4.get())))
}
// steelseriesRival100DpiOptions @ 93
fn v_steelseriesRival100DpiOptions_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.list(&{let mut v_v_5=Vec::new();v_v_5.extend(c.items(c.method(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"RIVAL100_DPI_TO_BYTE")?,S("keys"),&[])?)?);v_v_5}),S("sort"),&[c.func(v_callback_2,false,Some(this),&[])])?);
}
Ok(U)
}
// encodeDpiByte @ 96
fn v_encodeDpiByte_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_7=Cell::new(U);
store(&v_dpi_7,arg(args,0));
{
let v_byte_8=Cell::new(U);
store(&v_byte_8,c.method(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"RIVAL100_DPI_TO_BYTE")?,S("get"),&[v_dpi_7.get()])?);
if c.truth(B(c.eq(v_byte_8.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"Rival100ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 100 DPI must be one of: "),c.method(c.call(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"steelseriesRival100DpiOptions")?,U,&[])?,S("join"),&[S(", ")])?,S(".")])])?);
}}
return Ok(v_byte_8.get());
}
Ok(U)
}
// steelseriesRival100EncodeSensitivity1 @ 104
fn v_steelseriesRival100EncodeSensitivity1_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_10=Cell::new(U);
store(&v_dpi_10,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_11=Vec::new();v_v_11.extend(c.items(c.get(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"RIVAL100_COMMAND")?,S("sensitivity1"))?)?);v_v_11.push(c.call(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"encodeDpiByte")?,U,&[v_dpi_10.get()])?);v_v_11})])?);
}
Ok(U)
}
// steelseriesRival100EncodeSensitivity2 @ 108
fn v_steelseriesRival100EncodeSensitivity2_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_13=Cell::new(U);
store(&v_dpi_13,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_14=Vec::new();v_v_14.extend(c.items(c.get(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"RIVAL100_COMMAND")?,S("sensitivity2"))?)?);v_v_14.push(c.call(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"encodeDpiByte")?,U,&[v_dpi_13.get()])?);v_v_14})])?);
}
Ok(U)
}
// steelseriesRival100EncodePollingRate @ 112
fn v_steelseriesRival100EncodePollingRate_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_16=Cell::new(U);
store(&v_pollingRateHz_16,arg(args,0));
{
let v_byte_17=Cell::new(U);
store(&v_byte_17,c.method(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_16.get()])?);
if c.truth(B(c.eq(v_byte_17.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"Rival100ProtocolError")?,&[S("SteelSeries Rival 100 supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_18=Vec::new();v_v_18.extend(c.items(c.get(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"RIVAL100_COMMAND")?,S("pollingRate"))?)?);v_v_18.push(v_byte_17.get());v_v_18})])?);
}
Ok(U)
}
// steelseriesRival100SaveCommand @ 120
fn v_steelseriesRival100SaveCommand_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"RIVAL100_SAVE_COMMAND")?])?);
}
Ok(U)
}
// steelseriesRival100FirmwareQuery @ 124
fn v_steelseriesRival100FirmwareQuery_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"RIVAL100_COMMAND")?,S("firmware"))?])?);
}
Ok(U)
}
// steelseriesRival100ActiveCpiQuery @ 128
fn v_steelseriesRival100ActiveCpiQuery_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"RIVAL100_COMMAND")?,S("activeCpiIndex"))?])?);
}
Ok(U)
}
// steelseriesRival100DecodeFirmware @ 136
fn v_steelseriesRival100DecodeFirmware_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_23=Cell::new(U);
store(&v_payload_23,arg(args,0));
{
let v_bytes_24=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_23.get(),S("length"))?,c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"RIVAL100_FIRMWARE_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"Rival100ProtocolError")?,&[S("SteelSeries Rival 100 firmware response is shorter than two bytes.")])?);
}}
store(&v_bytes_24,c.list(&[c.get(v_payload_23.get(),D(0.0))?,c.get(v_payload_23.get(),D(1.0))?]));
return Ok(c.obj(&[(S("bytes"),v_bytes_24.get()),
(S("display"),c.concat(&[S(""),c.get(v_bytes_24.get(),D(1.0))?,S("."),c.get(v_bytes_24.get(),D(0.0))?,S("")]))]));
}
Ok(U)
}
// encodeRgb @ 144
fn v_encodeRgb_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_26=Cell::new(U);
let v_g_27=Cell::new(U);
let v_b_28=Cell::new(U);
store(&v_r_26,arg(args,0));
store(&v_g_27,arg(args,1));
store(&v_b_28,arg(args,2));
{

{'v_loop_29: for elem in c.items(c.list(&[v_r_26.get(),v_g_27.get(),v_b_28.get()]))?{c.step()?;let v_channel_30=Cell::new(U);store(&v_channel_30,elem);'v_loop_29_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_channel_30.get()])?));if !c.truth(left){B(c.cmp(v_channel_30.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_channel_30.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"Rival100ProtocolError")?,&[S("RGB channels must be integers 0–255.")])?);
}}
}}}}
return Ok(c.list(&[v_r_26.get(),v_g_27.get(),v_b_28.get()]));
}
Ok(U)
}
// steelseriesRival100EncodeLedColor @ 158
fn v_steelseriesRival100EncodeLedColor_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_32=Cell::new(U);
let v_g_33=Cell::new(U);
let v_b_34=Cell::new(U);
store(&v_r_32,arg(args,0));
store(&v_g_33,arg(args,1));
store(&v_b_34,arg(args,2));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_35=Vec::new();v_v_35.extend(c.items(c.get(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"RIVAL100_COMMAND")?,S("ledColor"))?)?);v_v_35.extend(c.items(c.call(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"encodeRgb")?,U,&[v_r_32.get(),v_g_33.get(),v_b_34.get()])?)?);v_v_35})])?);
}
Ok(U)
}
// steelseriesRival100EncodeLightEffect @ 167
fn v_steelseriesRival100EncodeLightEffect_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_37=Cell::new(U);
store(&v_effect_37,arg(args,0));
{
let v_byte_38=Cell::new(U);
store(&v_byte_38,c.get(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"RIVAL100_LIGHT_EFFECT_TO_BYTE")?,v_effect_37.get())?);
if c.truth(B(c.eq(v_byte_38.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"Rival100ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 100 light effect must be one of: "),c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"RIVAL100_LIGHT_EFFECT_TO_BYTE")?])?,S("join"),&[S(", ")])?,S(".")])])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_39=Vec::new();v_v_39.extend(c.items(c.get(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"RIVAL100_COMMAND")?,S("ledPulsation"))?)?);v_v_39.push(v_byte_38.get());v_v_39})])?);
}
Ok(U)
}
// steelseriesRival100EncodeButton6Mode @ 186
fn v_steelseriesRival100EncodeButton6Mode_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_41=Cell::new(U);
store(&v_mode_41,arg(args,0));
{
let v_byte_42=Cell::new(U);
store(&v_byte_42,c.get(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"RIVAL100_BUTTON6_MODE_TO_BYTE")?,v_mode_41.get())?);
if c.truth(B(c.eq(v_byte_42.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"Rival100ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 100 button-6 mode must be one of: "),c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"RIVAL100_BUTTON6_MODE_TO_BYTE")?])?,S("join"),&[S(", ")])?,S(".")])])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_43=Vec::new();v_v_43.extend(c.items(c.get(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"RIVAL100_COMMAND")?,S("button6Mode"))?)?);v_v_43.push(v_byte_42.get());v_v_43})])?);
}
Ok(U)
}
