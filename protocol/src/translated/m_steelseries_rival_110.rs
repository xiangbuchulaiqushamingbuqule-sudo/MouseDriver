// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/rival-110.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_rival_110","steelseriesRival110DpiOptions",c.func(v_steelseriesRival110DpiOptions_1,false,None,&[]));
c.define("m_steelseries_rival_110","encodeDpiByte",c.func(v_encodeDpiByte_6,false,None,&[]));
c.define("m_steelseries_rival_110","steelseriesRival110EncodeSensitivity1",c.func(v_steelseriesRival110EncodeSensitivity1_9,false,None,&[]));
c.define("m_steelseries_rival_110","steelseriesRival110EncodeSensitivity2",c.func(v_steelseriesRival110EncodeSensitivity2_12,false,None,&[]));
c.define("m_steelseries_rival_110","steelseriesRival110EncodePollingRate",c.func(v_steelseriesRival110EncodePollingRate_15,false,None,&[]));
c.define("m_steelseries_rival_110","steelseriesRival110SaveCommand",c.func(v_steelseriesRival110SaveCommand_19,false,None,&[]));
c.define("m_steelseries_rival_110","steelseriesRival110FirmwareQuery",c.func(v_steelseriesRival110FirmwareQuery_20,false,None,&[]));
c.define("m_steelseries_rival_110","steelseriesRival110ActiveCpiQuery",c.func(v_steelseriesRival110ActiveCpiQuery_21,false,None,&[]));
c.define("m_steelseries_rival_110","steelseriesRival110DecodeActivePreset",c.func(v_steelseriesRival110DecodeActivePreset_22,false,None,&[]));
c.define("m_steelseries_rival_110","steelseriesRival110DecodeFirmware",c.func(v_steelseriesRival110DecodeFirmware_25,false,None,&[]));
c.define("m_steelseries_rival_110","encodeRgb",c.func(v_encodeRgb_28,false,None,&[]));
c.define("m_steelseries_rival_110","steelseriesRival110EncodeLedColor",c.func(v_steelseriesRival110EncodeLedColor_34,false,None,&[]));
c.define("m_steelseries_rival_110","steelseriesRival110EncodeLightEffect",c.func(v_steelseriesRival110EncodeLightEffect_39,false,None,&[]));
c.define("m_steelseries_rival_110","steelseriesRival110EncodeButton6Mode",c.func(v_steelseriesRival110EncodeButton6Mode_43,false,None,&[]));
c.define("m_steelseries_rival_110","RIVAL110_REPORT_ID",D(0.0));
c.define("m_steelseries_rival_110","RIVAL110_COMMAND",c.obj(&[(S("sensitivity1"),c.list(&[D(3.0),D(1.0)])),
(S("sensitivity2"),c.list(&[D(3.0),D(2.0)])),
(S("pollingRate"),c.list(&[D(4.0),D(0.0)])),
(S("ledColor"),c.list(&[D(5.0),D(0.0)])),
(S("ledPulsation"),c.list(&[D(7.0),D(0.0)])),
(S("button6Mode"),c.list(&[D(11.0)])),
(S("save"),c.list(&[D(9.0),D(0.0)])),
(S("firmware"),c.list(&[D(16.0),D(0.0)])),
(S("activeCpiIndex"),c.list(&[D(22.0),D(0.0)]))]));
c.define("m_steelseries_rival_110","RIVAL110_SAVE_COMMAND",c.list(&[D(9.0),D(0.0)]));
c.define("m_steelseries_rival_110","RIVAL110_FIRMWARE_RESPONSE_LENGTH",D(2.0));
c.define("m_steelseries_rival_110","RIVAL110_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_rival_110","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(1.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(250.0),D(3.0)]),c.list(&[D(125.0),D(4.0)])])])?);
c.define("m_steelseries_rival_110","RIVAL110_DPI_TO_BYTE",c.new_(c.global("Map"),&[c.literal("[[200,4],[300,6],[400,8],[500,11],[600,13],[700,15],[800,18],[900,20],[1000,22],[1100,25],[1200,27],[1300,29],[1400,32],[1500,34],[1600,36],[1700,39],[1800,41],[1900,43],[2000,46],[2100,48],[2200,50],[2300,52],[2400,55],[2500,57],[2600,59],[2700,62],[2800,64],[2900,66],[3000,69],[3100,71],[3200,73],[3300,76],[3400,78],[3500,80],[3600,83],[3700,85],[3800,87],[3900,90],[4000,92],[4100,94],[4200,97],[4300,99],[4400,101],[4500,104],[4600,106],[4700,108],[4800,111],[4900,113],[5000,115],[5100,118],[5200,120],[5300,122],[5400,125],[5500,127],[5600,129],[5700,132],[5800,134],[5900,136],[6000,139],[6100,141],[6200,143],[6300,146],[6400,148],[6500,150],[6600,153],[6700,155],[6800,157],[6900,160],[7000,162],[7100,164],[7200,167]]")?])?);
c.define("m_steelseries_rival_110","RIVAL110_DEFAULT_DPI_PRESET_1",D(800.0));
c.define("m_steelseries_rival_110","RIVAL110_DEFAULT_DPI_PRESET_2",D(1600.0));
c.define("m_steelseries_rival_110","RIVAL110_DEFAULT_POLLING_RATE",D(1000.0));
c.define("m_steelseries_rival_110","Rival110ProtocolError",{let class=c.class("Rival110ProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_rival_110","RIVAL110_DPI_MIN",D(200.0));
c.define("m_steelseries_rival_110","RIVAL110_DPI_MAX",D(7200.0));
c.define("m_steelseries_rival_110","RIVAL110_LIGHT_EFFECT_TO_BYTE",c.obj(&[(S("steady"),D(1.0)),
(S("breath"),D(3.0))]));
c.define("m_steelseries_rival_110","RIVAL110_BUTTON6_MODE_TO_BYTE",c.obj(&[(S("dpi"),D(0.0)),
(S("os"),D(1.0))]));
Ok(U)
}
// callback @ 98
fn v_callback_2(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_3=Cell::new(U);
let v_b_4=Cell::new(U);
store(&v_a_3,arg(args,0));
store(&v_b_4,arg(args,1));
Ok(D(c.num(v_a_3.get())-c.num(v_b_4.get())))
}
// steelseriesRival110DpiOptions @ 97
fn v_steelseriesRival110DpiOptions_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.list(&{let mut v_v_5=Vec::new();v_v_5.extend(c.items(c.method(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"RIVAL110_DPI_TO_BYTE")?,S("keys"),&[])?)?);v_v_5}),S("sort"),&[c.func(v_callback_2,false,Some(this),&[])])?);
}
Ok(U)
}
// encodeDpiByte @ 100
fn v_encodeDpiByte_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_7=Cell::new(U);
store(&v_dpi_7,arg(args,0));
{
let v_byte_8=Cell::new(U);
store(&v_byte_8,c.method(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"RIVAL110_DPI_TO_BYTE")?,S("get"),&[v_dpi_7.get()])?);
if c.truth(B(c.eq(v_byte_8.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"Rival110ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 110 DPI must be "),c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"RIVAL110_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"RIVAL110_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in 100 DPI steps.")])])?);
}}
return Ok(v_byte_8.get());
}
Ok(U)
}
// steelseriesRival110EncodeSensitivity1 @ 108
fn v_steelseriesRival110EncodeSensitivity1_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_10=Cell::new(U);
store(&v_dpi_10,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_11=Vec::new();v_v_11.extend(c.items(c.get(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"RIVAL110_COMMAND")?,S("sensitivity1"))?)?);v_v_11.push(c.call(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"encodeDpiByte")?,U,&[v_dpi_10.get()])?);v_v_11})])?);
}
Ok(U)
}
// steelseriesRival110EncodeSensitivity2 @ 112
fn v_steelseriesRival110EncodeSensitivity2_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_13=Cell::new(U);
store(&v_dpi_13,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_14=Vec::new();v_v_14.extend(c.items(c.get(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"RIVAL110_COMMAND")?,S("sensitivity2"))?)?);v_v_14.push(c.call(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"encodeDpiByte")?,U,&[v_dpi_13.get()])?);v_v_14})])?);
}
Ok(U)
}
// steelseriesRival110EncodePollingRate @ 116
fn v_steelseriesRival110EncodePollingRate_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_16=Cell::new(U);
store(&v_pollingRateHz_16,arg(args,0));
{
let v_byte_17=Cell::new(U);
store(&v_byte_17,c.method(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_16.get()])?);
if c.truth(B(c.eq(v_byte_17.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"Rival110ProtocolError")?,&[S("SteelSeries Rival 110 supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_18=Vec::new();v_v_18.extend(c.items(c.get(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"RIVAL110_COMMAND")?,S("pollingRate"))?)?);v_v_18.push(v_byte_17.get());v_v_18})])?);
}
Ok(U)
}
// steelseriesRival110SaveCommand @ 124
fn v_steelseriesRival110SaveCommand_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"RIVAL110_SAVE_COMMAND")?])?);
}
Ok(U)
}
// steelseriesRival110FirmwareQuery @ 128
fn v_steelseriesRival110FirmwareQuery_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"RIVAL110_COMMAND")?,S("firmware"))?])?);
}
Ok(U)
}
// steelseriesRival110ActiveCpiQuery @ 132
fn v_steelseriesRival110ActiveCpiQuery_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"RIVAL110_COMMAND")?,S("activeCpiIndex"))?])?);
}
Ok(U)
}
// steelseriesRival110DecodeActivePreset @ 142
fn v_steelseriesRival110DecodeActivePreset_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_23=Cell::new(U);
store(&v_payload_23,arg(args,0));
{
let v_level_24=Cell::new(U);
store(&v_level_24,c.get(v_payload_23.get(),D(0.0))?);
if c.truth({let left=B(!c.eq(v_level_24.get(),D(1.0)));if c.truth(left){B(!c.eq(v_level_24.get(),D(2.0)))}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"Rival110ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 110 active preset reply was not 1 or 2 (got "),{if c.truth(B(c.eq(v_level_24.get(),U))){S("nothing")}else{c.concat(&[S("0x"),c.method(v_level_24.get(),S("toString"),&[D(16.0)])?,S("")])}},S(").")])])?);
}}
return Ok(v_level_24.get());
}
Ok(U)
}
// steelseriesRival110DecodeFirmware @ 154
fn v_steelseriesRival110DecodeFirmware_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_26=Cell::new(U);
store(&v_payload_26,arg(args,0));
{
let v_bytes_27=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_26.get(),S("length"))?,c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"RIVAL110_FIRMWARE_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"Rival110ProtocolError")?,&[S("SteelSeries Rival 110 firmware response is shorter than two bytes.")])?);
}}
store(&v_bytes_27,c.list(&[c.get(v_payload_26.get(),D(0.0))?,c.get(v_payload_26.get(),D(1.0))?]));
return Ok(c.obj(&[(S("bytes"),v_bytes_27.get()),
(S("display"),c.concat(&[S(""),c.get(v_bytes_27.get(),D(1.0))?,S("."),c.get(v_bytes_27.get(),D(0.0))?,S("")]))]));
}
Ok(U)
}
// encodeRgb @ 162
fn v_encodeRgb_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_29=Cell::new(U);
let v_g_30=Cell::new(U);
let v_b_31=Cell::new(U);
store(&v_r_29,arg(args,0));
store(&v_g_30,arg(args,1));
store(&v_b_31,arg(args,2));
{

{'v_loop_32: for elem in c.items(c.list(&[v_r_29.get(),v_g_30.get(),v_b_31.get()]))?{c.step()?;let v_channel_33=Cell::new(U);store(&v_channel_33,elem);'v_loop_32_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_channel_33.get()])?));if !c.truth(left){B(c.cmp(v_channel_33.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_channel_33.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"Rival110ProtocolError")?,&[S("RGB channels must be integers 0–255.")])?);
}}
}}}}
return Ok(c.list(&[v_r_29.get(),v_g_30.get(),v_b_31.get()]));
}
Ok(U)
}
// steelseriesRival110EncodeLedColor @ 176
fn v_steelseriesRival110EncodeLedColor_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_35=Cell::new(U);
let v_g_36=Cell::new(U);
let v_b_37=Cell::new(U);
store(&v_r_35,arg(args,0));
store(&v_g_36,arg(args,1));
store(&v_b_37,arg(args,2));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_38=Vec::new();v_v_38.extend(c.items(c.get(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"RIVAL110_COMMAND")?,S("ledColor"))?)?);v_v_38.extend(c.items(c.call(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"encodeRgb")?,U,&[v_r_35.get(),v_g_36.get(),v_b_37.get()])?)?);v_v_38})])?);
}
Ok(U)
}
// steelseriesRival110EncodeLightEffect @ 185
fn v_steelseriesRival110EncodeLightEffect_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_40=Cell::new(U);
store(&v_effect_40,arg(args,0));
{
let v_byte_41=Cell::new(U);
store(&v_byte_41,c.get(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"RIVAL110_LIGHT_EFFECT_TO_BYTE")?,v_effect_40.get())?);
if c.truth(B(c.eq(v_byte_41.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"Rival110ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 110 light effect must be one of: "),c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"RIVAL110_LIGHT_EFFECT_TO_BYTE")?])?,S("join"),&[S(", ")])?,S(".")])])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_42=Vec::new();v_v_42.extend(c.items(c.get(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"RIVAL110_COMMAND")?,S("ledPulsation"))?)?);v_v_42.push(v_byte_41.get());v_v_42})])?);
}
Ok(U)
}
// steelseriesRival110EncodeButton6Mode @ 198
fn v_steelseriesRival110EncodeButton6Mode_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_44=Cell::new(U);
store(&v_mode_44,arg(args,0));
{
let v_byte_45=Cell::new(U);
store(&v_byte_45,c.get(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"RIVAL110_BUTTON6_MODE_TO_BYTE")?,v_mode_44.get())?);
if c.truth(B(c.eq(v_byte_45.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"Rival110ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 110 button-6 mode must be one of: "),c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"RIVAL110_BUTTON6_MODE_TO_BYTE")?])?,S("join"),&[S(", ")])?,S(".")])])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_46=Vec::new();v_v_46.extend(c.items(c.get(c.load("m_steelseries_rival_110",super::m_steelseries_rival_110::init,"RIVAL110_COMMAND")?,S("button6Mode"))?)?);v_v_46.push(v_byte_45.get());v_v_46})])?);
}
Ok(U)
}
