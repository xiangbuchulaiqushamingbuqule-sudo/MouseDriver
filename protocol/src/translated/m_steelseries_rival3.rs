// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/rival3.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_rival3","steelseriesRival3DpiOptions",c.func(v_steelseriesRival3DpiOptions_1,false,None,&[]));
c.define("m_steelseries_rival3","steelseriesRival3EncodeDpiPresets",c.func(v_steelseriesRival3EncodeDpiPresets_6,false,None,&[]));
c.define("m_steelseries_rival3","steelseriesRival3EncodePollingRate",c.func(v_steelseriesRival3EncodePollingRate_14,false,None,&[]));
c.define("m_steelseries_rival3","steelseriesRival3SaveCommand",c.func(v_steelseriesRival3SaveCommand_18,false,None,&[]));
c.define("m_steelseries_rival3","steelseriesRival3FirmwareQuery",c.func(v_steelseriesRival3FirmwareQuery_19,false,None,&[]));
c.define("m_steelseries_rival3","steelseriesRival3DecodeFirmware",c.func(v_steelseriesRival3DecodeFirmware_20,false,None,&[]));
c.define("m_steelseries_rival3","STEELSERIES_REPORT_ID",D(0.0));
c.define("m_steelseries_rival3","RIVAL3_COMMAND",c.obj(&[(S("pollingRate"),c.list(&[D(4.0),D(0.0)])),
(S("save"),c.list(&[D(9.0),D(0.0)])),
(S("dpiPresets"),c.list(&[D(11.0),D(0.0)])),
(S("firmware"),c.list(&[D(16.0),D(0.0)]))]));
c.define("m_steelseries_rival3","RIVAL3_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_rival3","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(1.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(250.0),D(3.0)]),c.list(&[D(125.0),D(4.0)])])])?);
c.define("m_steelseries_rival3","RIVAL3_DPI_MIN",D(200.0));
c.define("m_steelseries_rival3","RIVAL3_DPI_MAX",D(8500.0));
c.define("m_steelseries_rival3","RIVAL3_DPI_STEP",D(100.0));
c.define("m_steelseries_rival3","RIVAL3_MAX_DPI_PRESETS",D(5.0));
c.define("m_steelseries_rival3","RIVAL3_FIRMWARE_RESPONSE_LENGTH",D(2.0));
c.define("m_steelseries_rival3","TRUEMOVE_CORE_DPI_TO_BYTE",c.new_(c.global("Map"),&[c.literal("[[200,4],[300,6],[400,8],[500,11],[600,13],[700,15],[800,18],[900,20],[1000,22],[1100,25],[1200,27],[1300,29],[1400,32],[1500,34],[1600,36],[1700,39],[1800,41],[1900,43],[2000,46],[2100,48],[2200,50],[2300,53],[2400,55],[2500,57],[2600,60],[2700,62],[2800,64],[2900,67],[3000,69],[3100,71],[3200,74],[3300,76],[3400,78],[3500,81],[3600,83],[3700,85],[3800,88],[3900,90],[4000,92],[4100,95],[4200,97],[4300,99],[4400,102],[4500,104],[4600,106],[4700,109],[4800,111],[4900,113],[5000,116],[5100,118],[5200,120],[5300,123],[5400,125],[5500,127],[5600,130],[5700,132],[5800,134],[5900,137],[6000,139],[6100,141],[6200,144],[6300,146],[6400,148],[6500,151],[6600,153],[6700,155],[6800,158],[6900,160],[7000,162],[7100,165],[7200,167],[7300,169],[7400,172],[7500,174],[7600,176],[7700,179],[7800,181],[7900,183],[8000,186],[8100,188],[8200,190],[8300,193],[8400,195],[8500,197]]")?])?);
c.define("m_steelseries_rival3","SteelSeriesProtocolError",{let class=c.class("SteelSeriesProtocolError",c.global("Error"),U,U,&[]);class});
Ok(U)
}
// callback @ 89
fn v_callback_2(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_3=Cell::new(U);
let v_b_4=Cell::new(U);
store(&v_a_3,arg(args,0));
store(&v_b_4,arg(args,1));
Ok(D(c.num(v_a_3.get())-c.num(v_b_4.get())))
}
// steelseriesRival3DpiOptions @ 88
fn v_steelseriesRival3DpiOptions_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.list(&{let mut v_v_5=Vec::new();v_v_5.extend(c.items(c.method(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"TRUEMOVE_CORE_DPI_TO_BYTE")?,S("keys"),&[])?)?);v_v_5}),S("sort"),&[c.func(v_callback_2,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 107
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_11=Cell::new(U);
store(&v_dpi_11,arg(args,0));
{
let v_byte_12=Cell::new(U);
store(&v_byte_12,c.method(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"TRUEMOVE_CORE_DPI_TO_BYTE")?,S("get"),&[v_dpi_11.get()])?);
if c.truth(B(c.eq(v_byte_12.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"SteelSeriesProtocolError")?,&[c.concat(&[S("SteelSeries Rival 3 DPI must be "),c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"RIVAL3_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"RIVAL3_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"RIVAL3_DPI_STEP")?,S(" DPI steps.")])])?);
}}
return Ok(v_byte_12.get());
}
Ok(U)
}
// steelseriesRival3EncodeDpiPresets @ 100
fn v_steelseriesRival3EncodeDpiPresets_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_presets_7=Cell::new(U);
let v_selectedIndex_8=Cell::new(U);
store(&v_presets_7,arg(args,0));
store(&v_selectedIndex_8,arg(args,1));
{
let v_encoded_9=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_presets_7.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_presets_7.get(),S("length"))?,c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"RIVAL3_MAX_DPI_PRESETS")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"SteelSeriesProtocolError")?,&[c.concat(&[S("SteelSeries Rival 3 supports 1–"),c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"RIVAL3_MAX_DPI_PRESETS")?,S(" DPI presets.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_selectedIndex_8.get()])?));if !c.truth(left){B(c.cmp(v_selectedIndex_8.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_selectedIndex_8.get(),c.get(v_presets_7.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"SteelSeriesProtocolError")?,&[c.concat(&[S("Selected DPI preset must be an index into the "),c.get(v_presets_7.get(),S("length"))?,S(" presets being written.")])])?);
}}
store(&v_encoded_9,c.method(v_presets_7.get(),S("map"),&[c.func(v_callback_10,false,Some(this),&[])])?);
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_13=Vec::new();v_v_13.extend(c.items(c.get(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"RIVAL3_COMMAND")?,S("dpiPresets"))?)?);v_v_13.push(c.get(v_presets_7.get(),S("length"))?);v_v_13.push(c.add(v_selectedIndex_8.get(),D(1.0)));v_v_13.extend(c.items(v_encoded_9.get())?);v_v_13})])?);
}
Ok(U)
}
// steelseriesRival3EncodePollingRate @ 117
fn v_steelseriesRival3EncodePollingRate_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_15=Cell::new(U);
store(&v_pollingRateHz_15,arg(args,0));
{
let v_byte_16=Cell::new(U);
store(&v_byte_16,c.method(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_15.get()])?);
if c.truth(B(c.eq(v_byte_16.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"SteelSeriesProtocolError")?,&[S("SteelSeries Rival 3 supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_17=Vec::new();v_v_17.extend(c.items(c.get(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"RIVAL3_COMMAND")?,S("pollingRate"))?)?);v_v_17.push(v_byte_16.get());v_v_17})])?);
}
Ok(U)
}
// steelseriesRival3SaveCommand @ 125
fn v_steelseriesRival3SaveCommand_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"RIVAL3_COMMAND")?,S("save"))?])?);
}
Ok(U)
}
// steelseriesRival3FirmwareQuery @ 129
fn v_steelseriesRival3FirmwareQuery_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"RIVAL3_COMMAND")?,S("firmware"))?])?);
}
Ok(U)
}
// steelseriesRival3DecodeFirmware @ 140
fn v_steelseriesRival3DecodeFirmware_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_21=Cell::new(U);
store(&v_payload_21,arg(args,0));
{
let v_bytes_22=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_21.get(),S("length"))?,c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"RIVAL3_FIRMWARE_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"SteelSeriesProtocolError")?,&[S("SteelSeries Rival 3 firmware response is shorter than two bytes.")])?);
}}
store(&v_bytes_22,c.list(&[c.get(v_payload_21.get(),D(0.0))?,c.get(v_payload_21.get(),D(1.0))?]));
return Ok(c.obj(&[(S("bytes"),v_bytes_22.get()),
(S("display"),c.concat(&[S(""),c.get(v_bytes_22.get(),D(0.0))?,S("."),c.get(v_bytes_22.get(),D(1.0))?,S("")]))]));
}
Ok(U)
}
