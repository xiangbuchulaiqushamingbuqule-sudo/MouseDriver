// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/rival650.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_rival650","steelseriesRival650DpiOptions",c.func(v_steelseriesRival650DpiOptions_1,false,None,&[]));
c.define("m_steelseries_rival650","encodeDpiByte",c.func(v_encodeDpiByte_5,false,None,&[]));
c.define("m_steelseries_rival650","steelseriesRival650EncodeSensitivity1",c.func(v_steelseriesRival650EncodeSensitivity1_7,false,None,&[]));
c.define("m_steelseries_rival650","steelseriesRival650EncodeSensitivity2",c.func(v_steelseriesRival650EncodeSensitivity2_10,false,None,&[]));
c.define("m_steelseries_rival650","steelseriesRival650EncodePollingRate",c.func(v_steelseriesRival650EncodePollingRate_13,false,None,&[]));
c.define("m_steelseries_rival650","steelseriesRival650EncodeLiftOffDistance",c.func(v_steelseriesRival650EncodeLiftOffDistance_17,false,None,&[]));
c.define("m_steelseries_rival650","steelseriesRival650EncodeSleepTimer",c.func(v_steelseriesRival650EncodeSleepTimer_21,false,None,&[]));
c.define("m_steelseries_rival650","steelseriesRival650SaveCommand",c.func(v_steelseriesRival650SaveCommand_25,false,None,&[]));
c.define("m_steelseries_rival650","steelseriesRival650BatteryQuery",c.func(v_steelseriesRival650BatteryQuery_26,false,None,&[]));
c.define("m_steelseries_rival650","steelseriesRival650DecodeBattery",c.func(v_steelseriesRival650DecodeBattery_27,false,None,&[]));
c.define("m_steelseries_rival650","steelseriesRival650ButtonsQuery",c.func(v_steelseriesRival650ButtonsQuery_29,false,None,&[]));
c.define("m_steelseries_rival650","steelseriesRival650DecodeButtonsMapping",c.func(v_steelseriesRival650DecodeButtonsMapping_30,false,None,&[]));
c.define("m_steelseries_rival650","decodeButtonField",c.func(v_decodeButtonField_37,false,None,&[]));
c.define("m_steelseries_rival650","steelseriesRival650EncodeButtonsMapping",c.func(v_steelseriesRival650EncodeButtonsMapping_46,false,None,&[]));
c.define("m_steelseries_rival650","RIVAL650_REPORT_ID",D(0.0));
c.define("m_steelseries_rival650","RIVAL650_COMMAND",c.literal("{\"sensitivity1\":[21,1],\"sensitivity2\":[21,2],\"pollingRate\":[23],\"liftOffDistance\":[32,1],\"buttonsMapping\":[25],\"readButtonsMapping\":[153],\"sleepTimer\":[43,1,1,0,0,0],\"batteryLevel\":[170,1],\"save\":[9]}")?);
c.define("m_steelseries_rival650","RIVAL650_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_rival650","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(1.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(250.0),D(3.0)]),c.list(&[D(125.0),D(4.0)])])])?);
c.define("m_steelseries_rival650","RIVAL650_DPI_MIN",D(100.0));
c.define("m_steelseries_rival650","RIVAL650_DPI_MAX",D(12000.0));
c.define("m_steelseries_rival650","RIVAL650_DPI_STEP",D(100.0));
c.define("m_steelseries_rival650","RIVAL650_BATTERY_RESPONSE_LENGTH",D(3.0));
c.define("m_steelseries_rival650","RIVAL650_LIFT_OFF_DISTANCE_MIN",D(1.0));
c.define("m_steelseries_rival650","RIVAL650_LIFT_OFF_DISTANCE_MAX",D(8.0));
c.define("m_steelseries_rival650","LIFT_OFF_DISTANCE_TO_VALUE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1.0),D(30836.0)]),c.list(&[D(2.0),D(29551.0)]),c.list(&[D(3.0),D(28266.0)]),c.list(&[D(4.0),D(26981.0)]),c.list(&[D(5.0),D(25696.0)]),c.list(&[D(6.0),D(24411.0)]),c.list(&[D(7.0),D(23126.0)]),c.list(&[D(8.0),D(21841.0)])])])?);
c.define("m_steelseries_rival650","RIVAL650_SLEEP_TIMER_MIN_MINUTES",D(1.0));
c.define("m_steelseries_rival650","RIVAL650_SLEEP_TIMER_MAX_MINUTES",D(20.0));
c.define("m_steelseries_rival650","Rival650ProtocolError",{let class=c.class("Rival650ProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_rival650","RIVAL650_BUTTONS",c.literal("{\"button1\":{\"id\":1,\"offset\":0},\"button2\":{\"id\":2,\"offset\":5},\"button3\":{\"id\":3,\"offset\":10},\"button4\":{\"id\":4,\"offset\":15},\"button5\":{\"id\":5,\"offset\":20},\"button6\":{\"id\":6,\"offset\":25},\"button7\":{\"id\":0,\"offset\":30}}")?);
c.define("m_steelseries_rival650","RIVAL650_BUTTON_FIELD_LENGTH",D(5.0));
c.define("m_steelseries_rival650","RIVAL650_BUTTON_DISABLE",D(0.0));
c.define("m_steelseries_rival650","RIVAL650_BUTTON_DPI_SWITCH",D(48.0));
c.define("m_steelseries_rival650","RIVAL650_BUTTON_SCROLL_UP",D(49.0));
c.define("m_steelseries_rival650","RIVAL650_BUTTON_SCROLL_DOWN",D(50.0));
c.define("m_steelseries_rival650","RIVAL650_BUTTON_KEYBOARD",D(81.0));
c.define("m_steelseries_rival650","RIVAL650_BUTTON_MULTIMEDIA",D(97.0));
c.define("m_steelseries_rival650","BUTTON_NAMES",c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTONS")?])?);
c.define("m_steelseries_rival650","BUTTON_MAP_LENGTH",D(c.num(c.get(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"BUTTON_NAMES")?,S("length"))?)*c.num(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTON_FIELD_LENGTH")?)));
Ok(U)
}
// steelseriesRival650DpiOptions @ 136
fn v_steelseriesRival650DpiOptions_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_2=Cell::new(U);
store(&v_options_2,c.list(&[]));
{let v_dpi_4=Cell::new(U);store(&v_dpi_4,c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_DPI_MIN")?);'v_loop_3: while c.truth(B(c.cmp(v_dpi_4.get(),c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_3_next: {{

let _=c.method(v_options_2.get(),S("push"),&[v_dpi_4.get()])?;
}}let _={let old=v_dpi_4.get();let new=c.add(old,c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_DPI_STEP")?);store(&v_dpi_4,new);new};}}
return Ok(v_options_2.get());
}
Ok(U)
}
// encodeDpiByte @ 143
fn v_encodeDpiByte_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_6=Cell::new(U);
store(&v_dpi_6,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_6.get()])?));if !c.truth(left){B(c.cmp(v_dpi_6.get(),c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_6.get(),c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(D(c.num(v_dpi_6.get())-c.num(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_DPI_MIN")?)))%c.num(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"Rival650ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 650 Wireless DPI must be "),c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_DPI_STEP")?,S(" DPI steps.")])])?);
}}
return Ok(D(c.num(D(c.num(v_dpi_6.get())-c.num(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_DPI_MIN")?)))/c.num(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_DPI_STEP")?)));
}
Ok(U)
}
// steelseriesRival650EncodeSensitivity1 @ 150
fn v_steelseriesRival650EncodeSensitivity1_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_8=Cell::new(U);
store(&v_dpi_8,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_9=Vec::new();v_v_9.extend(c.items(c.get(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_COMMAND")?,S("sensitivity1"))?)?);v_v_9.push(c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"encodeDpiByte")?,U,&[v_dpi_8.get()])?);v_v_9})])?);
}
Ok(U)
}
// steelseriesRival650EncodeSensitivity2 @ 154
fn v_steelseriesRival650EncodeSensitivity2_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_11=Cell::new(U);
store(&v_dpi_11,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_12=Vec::new();v_v_12.extend(c.items(c.get(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_COMMAND")?,S("sensitivity2"))?)?);v_v_12.push(c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"encodeDpiByte")?,U,&[v_dpi_11.get()])?);v_v_12})])?);
}
Ok(U)
}
// steelseriesRival650EncodePollingRate @ 158
fn v_steelseriesRival650EncodePollingRate_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_14=Cell::new(U);
store(&v_pollingRateHz_14,arg(args,0));
{
let v_byte_15=Cell::new(U);
store(&v_byte_15,c.method(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_14.get()])?);
if c.truth(B(c.eq(v_byte_15.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"Rival650ProtocolError")?,&[S("SteelSeries Rival 650 Wireless supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_16=Vec::new();v_v_16.extend(c.items(c.get(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_COMMAND")?,S("pollingRate"))?)?);v_v_16.push(v_byte_15.get());v_v_16})])?);
}
Ok(U)
}
// steelseriesRival650EncodeLiftOffDistance @ 166
fn v_steelseriesRival650EncodeLiftOffDistance_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_millimeters_18=Cell::new(U);
store(&v_millimeters_18,arg(args,0));
{
let v_value_19=Cell::new(U);
store(&v_value_19,c.method(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"LIFT_OFF_DISTANCE_TO_VALUE")?,S("get"),&[v_millimeters_18.get()])?);
if c.truth(B(c.eq(v_value_19.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"Rival650ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 650 Wireless lift-off distance must be an integer "),c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_LIFT_OFF_DISTANCE_MIN")?,S("–"),c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_LIFT_OFF_DISTANCE_MAX")?,S(".")])])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_20=Vec::new();v_v_20.extend(c.items(c.get(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_COMMAND")?,S("liftOffDistance"))?)?);v_v_20.push(D((c.int(v_value_19.get())&c.int(D(255.0)))as f64));v_v_20.push(D((c.int(D((c.int(v_value_19.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_20})])?);
}
Ok(U)
}
// steelseriesRival650EncodeSleepTimer @ 174
fn v_steelseriesRival650EncodeSleepTimer_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_minutes_22=Cell::new(U);
store(&v_minutes_22,arg(args,0));
{
let v_seconds_23=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_minutes_22.get()])?));if !c.truth(left){B(c.cmp(v_minutes_22.get(),c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_SLEEP_TIMER_MIN_MINUTES")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_minutes_22.get(),c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_SLEEP_TIMER_MAX_MINUTES")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"Rival650ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 650 Wireless sleep timer must be an integer "),c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_SLEEP_TIMER_MIN_MINUTES")?,S("–"),c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_SLEEP_TIMER_MAX_MINUTES")?,S(" minutes.")])])?);
}}
store(&v_seconds_23,D(c.num(v_minutes_22.get())*c.num(D(60.0))));
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_24=Vec::new();v_v_24.extend(c.items(c.get(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_COMMAND")?,S("sleepTimer"))?)?);v_v_24.push(D((c.int(v_seconds_23.get())&c.int(D(255.0)))as f64));v_v_24.push(D((c.int(D((c.int(v_seconds_23.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_24})])?);
}
Ok(U)
}
// steelseriesRival650SaveCommand @ 184
fn v_steelseriesRival650SaveCommand_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_COMMAND")?,S("save"))?])?);
}
Ok(U)
}
// steelseriesRival650BatteryQuery @ 188
fn v_steelseriesRival650BatteryQuery_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_COMMAND")?,S("batteryLevel"))?])?);
}
Ok(U)
}
// steelseriesRival650DecodeBattery @ 198
fn v_steelseriesRival650DecodeBattery_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_28=Cell::new(U);
store(&v_payload_28,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_28.get(),S("length"))?,c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BATTERY_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"Rival650ProtocolError")?,&[S("SteelSeries Rival 650 Wireless battery response is shorter than three bytes.")])?);
}}
return Ok(c.obj(&[(S("level"),c.get(v_payload_28.get(),D(0.0))?),
(S("isCharging"),B(!c.eq(c.get(v_payload_28.get(),D(2.0))?,D(0.0))))]));
}
Ok(U)
}
// steelseriesRival650ButtonsQuery @ 229
fn v_steelseriesRival650ButtonsQuery_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_COMMAND")?,S("readButtonsMapping"))?])?);
}
Ok(U)
}
// callback @ 236
fn v_callback_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_31=caps[0];
let v_name_33=Cell::new(U);
store(&v_name_33,arg(args,0));
{
let v_offset_34=Cell::new(U);
let v_bytes_35=Cell::new(U);
let v_v_36=c.get(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTONS")?,v_name_33.get())?;store(&v_offset_34,c.get(v_v_36,S("offset"))?);
store(&v_bytes_35,c.method(c.global("Array"),S("from"),&[c.method(c.val(v_payload_31),S("subarray"),&[v_offset_34.get(),c.add(v_offset_34.get(),c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTON_FIELD_LENGTH")?)])?])?);
return Ok(c.list(&[v_name_33.get(),c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"decodeButtonField")?,U,&[v_bytes_35.get()])?]));
}
Ok(U)
}
// steelseriesRival650DecodeButtonsMapping @ 233
fn v_steelseriesRival650DecodeButtonsMapping_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_31=c.slot(U);
c.assign(v_payload_31,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.get(c.val(v_payload_31),S("length"))?,D(64.0)));if !c.truth(left){c.method(c.method(c.val(v_payload_31),S("subarray"),&[c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"BUTTON_MAP_LENGTH")?])?,S("some"),&[c.global("Boolean")])?}else{left}}){return Ok(U);}
return Ok(c.method(c.global("Object"),S("fromEntries"),&[c.method(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"BUTTON_NAMES")?,S("map"),&[c.func(v_callback_32,false,Some(this),&[v_payload_31])])?])?);
}
Ok(U)
}
// callback @ 258
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_type_39=caps[0];
let v_name_45=Cell::new(U);
store(&v_name_45,arg(args,0));
Ok({let left=B(!c.eq(v_name_45.get(),S("button7")));if c.truth(left){B(c.eq(c.get(c.get(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTONS")?,v_name_45.get())?,S("id"))?,c.val(v_type_39)))}else{left}})
}
// decodeButtonField @ 242
fn v_decodeButtonField_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_38=Cell::new(U);
store(&v_bytes_38,arg(args,0));
{
let v_type_39=c.slot(U);
let v_code_40=Cell::new(U);
let v_tail_41=Cell::new(U);
let v_v_42=v_bytes_38.get();c.assign(v_type_39,c.get(v_v_42,D(0.0))?);store(&v_code_40,c.get(v_v_42,D(1.0))?);store(&v_tail_41,c.rest(v_v_42,2)?);
if c.truth(B(!c.truth(c.method(v_tail_41.get(),S("some"),&[c.global("Boolean")])?))){{

if c.truth(B(c.eq(c.val(v_type_39),c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTON_KEYBOARD")?))){return Ok(c.obj(&[(S("type"),S("keyboard")),
(S("code"),v_code_40.get())]));}
if c.truth(B(c.eq(c.val(v_type_39),c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTON_MULTIMEDIA")?))){return Ok(c.obj(&[(S("type"),S("multimedia")),
(S("code"),v_code_40.get())]));}
if c.truth(B(c.eq(v_code_40.get(),D(0.0)))){{
let v_target_43=Cell::new(U);
if c.truth(B(c.eq(c.val(v_type_39),c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTON_DISABLE")?))){return Ok(c.obj(&[(S("type"),S("disabled"))]));}
if c.truth(B(c.eq(c.val(v_type_39),c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTON_DPI_SWITCH")?))){return Ok(c.obj(&[(S("type"),S("dpiSwitch"))]));}
if c.truth(B(c.eq(c.val(v_type_39),c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTON_SCROLL_UP")?))){return Ok(c.obj(&[(S("type"),S("scrollUp"))]));}
if c.truth(B(c.eq(c.val(v_type_39),c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTON_SCROLL_DOWN")?))){return Ok(c.obj(&[(S("type"),S("scrollDown"))]));}
store(&v_target_43,c.method(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"BUTTON_NAMES")?,S("find"),&[c.func(v_callback_44,false,Some(this),&[v_type_39])])?);
if c.truth({let left=v_target_43.get();if c.truth(left){B(!c.eq(v_target_43.get(),S("button7")))}else{left}}){return Ok(c.obj(&[(S("type"),S("button")),
(S("target"),v_target_43.get())]));}
}}
}}
return Ok(c.obj(&[(S("type"),S("raw")),
(S("bytes"),v_bytes_38.get())]));
}
Ok(U)
}
// callback @ 320
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_58=Cell::new(U);
store(&v_byte_58,arg(args,0));
Ok({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_byte_58.get()])?));if !c.truth(left){B(c.cmp(v_byte_58.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_byte_58.get(),D(255.0))>0.0)}else{left}})
}
// steelseriesRival650EncodeButtonsMapping @ 273
fn v_steelseriesRival650EncodeButtonsMapping_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_47=Cell::new(U);
store(&v_mapping_47,arg(args,0));
{
let v_packet_48=Cell::new(U);
store(&v_packet_48,c.method(c.new_(c.global("Array"),&[c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"BUTTON_MAP_LENGTH")?])?,S("fill"),&[D(0.0)])?);
{'v_loop_49: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_mapping_47.get()])?)?{c.step()?;let v_name_50=Cell::new(U);
let v_action_51=Cell::new(U);let v_v_52=elem;store(&v_name_50,c.get(v_v_52,D(0.0))?);store(&v_action_51,c.get(v_v_52,D(1.0))?);'v_loop_49_next: {{
let v_slot_53=Cell::new(U);
let v_offset_54=Cell::new(U);
store(&v_slot_53,c.get(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTONS")?,v_name_50.get())?);
if c.truth(B(!c.truth(v_slot_53.get()))){{

return Err(c.new_(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"Rival650ProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Rival 650 Wireless button \""),v_name_50.get(),S("\".")])])?);
}}
let v_v_55=v_slot_53.get();store(&v_offset_54,c.get(v_v_55,S("offset"))?);
'v_switch_56:{let disc=c.get(v_action_51.get(),S("type"))?;let start=if c.eq(disc,S("button")){0}else if c.eq(disc,S("disabled")){1}else if c.eq(disc,S("dpiSwitch")){2}else if c.eq(disc,S("scrollUp")){3}else if c.eq(disc,S("scrollDown")){4}else if c.eq(disc,S("keyboard")){5}else if c.eq(disc,S("multimedia")){6}else if c.eq(disc,S("raw")){7}else {8};if start<=0 {{

let _={let obj=v_packet_48.get();let key=v_offset_54.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTONS")?,c.get(v_action_51.get(),S("target"))?)?,S("id"))?)?};
break 'v_switch_56;
}}
if start<=1 {{

let _={let obj=v_packet_48.get();let key=v_offset_54.get();c.set(obj,key,c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTON_DISABLE")?)?};
break 'v_switch_56;
}}
if start<=2 {{

let _={let obj=v_packet_48.get();let key=v_offset_54.get();c.set(obj,key,c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTON_DPI_SWITCH")?)?};
break 'v_switch_56;
}}
if start<=3 {{

let _={let obj=v_packet_48.get();let key=v_offset_54.get();c.set(obj,key,c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTON_SCROLL_UP")?)?};
break 'v_switch_56;
}}
if start<=4 {{

let _={let obj=v_packet_48.get();let key=v_offset_54.get();c.set(obj,key,c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTON_SCROLL_DOWN")?)?};
break 'v_switch_56;
}}
if start<=5 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_51.get(),S("code"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_51.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_51.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"Rival650ProtocolError")?,&[S("Keyboard scan codes must be integers 0–255.")])?);
}}
let _={let obj=v_packet_48.get();let key=v_offset_54.get();c.set(obj,key,c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTON_KEYBOARD")?)?};
let _={let obj=v_packet_48.get();let key=c.add(v_offset_54.get(),D(1.0));c.set(obj,key,c.get(v_action_51.get(),S("code"))?)?};
break 'v_switch_56;
}}
if start<=6 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_51.get(),S("code"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_51.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_51.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"Rival650ProtocolError")?,&[S("Multimedia key codes must be integers 0–255.")])?);
}}
let _={let obj=v_packet_48.get();let key=v_offset_54.get();c.set(obj,key,c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTON_MULTIMEDIA")?)?};
let _={let obj=v_packet_48.get();let key=c.add(v_offset_54.get(),D(1.0));c.set(obj,key,c.get(v_action_51.get(),S("code"))?)?};
break 'v_switch_56;
}}
if start<=7 {{

if c.truth({let left=B(!c.eq(c.get(c.get(v_action_51.get(),S("bytes"))?,S("length"))?,c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTON_FIELD_LENGTH")?));if !c.truth(left){c.method(c.method(c.global("Array"),S("from"),&[c.get(v_action_51.get(),S("bytes"))?])?,S("some"),&[c.func(v_callback_57,false,Some(this),&[])])?}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"Rival650ProtocolError")?,&[S("A raw Rival 650 button field needs five bytes.")])?);
}}
let _=c.method(v_packet_48.get(),S("splice"),&{let mut v_v_59=Vec::new();v_v_59.push(v_offset_54.get());v_v_59.push(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTON_FIELD_LENGTH")?);v_v_59.extend(c.items(c.get(v_action_51.get(),S("bytes"))?)?);v_v_59})?;
break 'v_switch_56;
}}
if start<=8 {{

return Err(c.new_(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"Rival650ProtocolError")?,&[S("Unsupported SteelSeries Rival 650 Wireless button action.")])?);
}}}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_60=Vec::new();v_v_60.extend(c.items(c.get(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_COMMAND")?,S("buttonsMapping"))?)?);v_v_60.extend(c.items(v_packet_48.get())?);v_v_60})])?);
}
Ok(U)
}
