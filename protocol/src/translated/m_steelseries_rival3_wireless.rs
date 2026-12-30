// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/rival3-wireless.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_rival3_wireless","steelseriesRival3WirelessDpiOptions",c.func(v_steelseriesRival3WirelessDpiOptions_1,false,None,&[]));
c.define("m_steelseries_rival3_wireless","steelseriesRival3WirelessEncodeDpiPresets",c.func(v_steelseriesRival3WirelessEncodeDpiPresets_6,false,None,&[]));
c.define("m_steelseries_rival3_wireless","steelseriesRival3WirelessEncodePollingRate",c.func(v_steelseriesRival3WirelessEncodePollingRate_14,false,None,&[]));
c.define("m_steelseries_rival3_wireless","steelseriesRival3WirelessSaveCommand",c.func(v_steelseriesRival3WirelessSaveCommand_18,false,None,&[]));
c.define("m_steelseries_rival3_wireless","steelseriesRival3WirelessFirmwareQuery",c.func(v_steelseriesRival3WirelessFirmwareQuery_19,false,None,&[]));
c.define("m_steelseries_rival3_wireless","steelseriesRival3WirelessDecodeFirmware",c.func(v_steelseriesRival3WirelessDecodeFirmware_20,false,None,&[]));
c.define("m_steelseries_rival3_wireless","steelseriesRival3WirelessBatteryQuery",c.func(v_steelseriesRival3WirelessBatteryQuery_23,false,None,&[]));
c.define("m_steelseries_rival3_wireless","steelseriesRival3WirelessDecodeBattery",c.func(v_steelseriesRival3WirelessDecodeBattery_24,false,None,&[]));
c.define("m_steelseries_rival3_wireless","steelseriesRival3WirelessEncodeButtonsMapping",c.func(v_steelseriesRival3WirelessEncodeButtonsMapping_26,false,None,&[]));
c.define("m_steelseries_rival3_wireless","RIVAL3_WIRELESS_REPORT_ID",D(0.0));
c.define("m_steelseries_rival3_wireless","RIVAL3_WIRELESS_COMMAND",c.literal("{\"sensitivity\":[32],\"pollingRate\":[23],\"buttonsMapping\":[25],\"batteryLevel\":[170,1],\"save\":[9],\"firmware\":[144,0]}")?);
c.define("m_steelseries_rival3_wireless","RIVAL3_WIRELESS_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_rival3_wireless","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(0.0)]),c.list(&[D(500.0),D(1.0)]),c.list(&[D(250.0),D(2.0)]),c.list(&[D(125.0),D(3.0)])])])?);
c.define("m_steelseries_rival3_wireless","RIVAL3_WIRELESS_DPI_MIN",D(100.0));
c.define("m_steelseries_rival3_wireless","RIVAL3_WIRELESS_DPI_MAX",D(18000.0));
c.define("m_steelseries_rival3_wireless","RIVAL3_WIRELESS_DPI_STEP",D(100.0));
c.define("m_steelseries_rival3_wireless","RIVAL3_WIRELESS_MAX_DPI_PRESETS",D(5.0));
c.define("m_steelseries_rival3_wireless","RIVAL3_WIRELESS_FIRMWARE_RESPONSE_LENGTH",D(2.0));
c.define("m_steelseries_rival3_wireless","RIVAL3_WIRELESS_BATTERY_RESPONSE_LENGTH",D(3.0));
c.define("m_steelseries_rival3_wireless","TRUEMOVE_AIR_DPI_TO_BYTE",c.new_(c.global("Map"),&[c.literal("[[100,0],[200,2],[300,3],[400,4],[500,5],[600,6],[700,7],[800,9],[900,10],[1000,11],[1100,12],[1200,13],[1300,14],[1400,16],[1500,17],[1600,18],[1700,19],[1800,20],[1900,22],[2000,23],[2100,24],[2200,25],[2300,26],[2400,27],[2500,29],[2600,30],[2700,31],[2800,32],[2900,33],[3000,35],[3100,37],[3200,38],[3300,39],[3400,40],[3500,41],[3600,42],[3700,44],[3800,45],[3900,46],[4000,47],[4100,48],[4200,50],[4300,51],[4400,52],[4500,53],[4600,54],[4700,56],[4800,57],[4900,58],[5000,59],[5100,60],[5200,62],[5300,63],[5400,64],[5500,65],[5600,66],[5700,68],[5800,69],[5900,70],[6000,71],[6100,72],[6200,74],[6300,75],[6400,76],[6500,77],[6600,78],[6700,80],[6800,81],[6900,82],[7000,83],[7100,84],[7200,86],[7300,87],[7400,88],[7500,89],[7600,90],[7700,92],[7800,93],[7900,94],[8000,95],[8100,96],[8200,98],[8300,99],[8400,100],[8500,101],[8600,102],[8700,104],[8800,105],[8900,106],[9000,107],[9100,108],[9200,110],[9300,111],[9400,112],[9500,113],[9600,114],[9700,116],[9800,117],[9900,118],[10000,119],[10100,120],[10200,122],[10300,123],[10400,124],[10500,125],[10600,126],[10700,128],[10800,129],[10900,130],[11000,131],[11100,132],[11200,134],[11300,135],[11400,136],[11500,137],[11600,138],[11700,140],[11800,141],[11900,142],[12000,143],[12100,144],[12200,146],[12300,147],[12400,148],[12500,149],[12600,150],[12700,152],[12800,153],[12900,154],[13000,155],[13100,156],[13200,158],[13300,159],[13400,160],[13500,161],[13600,162],[13700,164],[13800,165],[13900,166],[14000,167],[14100,168],[14200,170],[14300,171],[14400,172],[14500,173],[14600,174],[14700,176],[14800,177],[14900,178],[15000,179],[15100,180],[15200,181],[15300,182],[15400,183],[15500,184],[15600,185],[15700,186],[15800,187],[15900,188],[16000,189],[16100,191],[16200,192],[16300,194],[16400,195],[16500,196],[16600,197],[16700,198],[16800,199],[16900,201],[17000,202],[17100,203],[17200,204],[17300,205],[17400,207],[17500,208],[17600,209],[17700,210],[17800,211],[17900,213],[18000,214]]")?])?);
c.define("m_steelseries_rival3_wireless","Rival3WirelessProtocolError",{let class=c.class("Rival3WirelessProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_rival3_wireless","RIVAL3_WIRELESS_BUTTONS",c.obj(&[(S("button1"),c.obj(&[(S("id"),D(1.0)),
(S("offset"),D(0.0))])),
(S("button2"),c.obj(&[(S("id"),D(2.0)),
(S("offset"),D(5.0))])),
(S("button3"),c.obj(&[(S("id"),D(3.0)),
(S("offset"),D(10.0))])),
(S("button4"),c.obj(&[(S("id"),D(4.0)),
(S("offset"),D(15.0))])),
(S("button5"),c.obj(&[(S("id"),D(5.0)),
(S("offset"),D(20.0))])),
(S("button6"),c.obj(&[(S("id"),D(6.0)),
(S("offset"),D(25.0))]))]));
c.define("m_steelseries_rival3_wireless","RIVAL3_WIRELESS_BUTTON_FIELD_LENGTH",D(5.0));
c.define("m_steelseries_rival3_wireless","RIVAL3_WIRELESS_BUTTON_DISABLE",D(0.0));
c.define("m_steelseries_rival3_wireless","RIVAL3_WIRELESS_BUTTON_DPI_SWITCH",D(48.0));
c.define("m_steelseries_rival3_wireless","RIVAL3_WIRELESS_BUTTON_SCROLL_UP",D(49.0));
c.define("m_steelseries_rival3_wireless","RIVAL3_WIRELESS_BUTTON_SCROLL_DOWN",D(50.0));
c.define("m_steelseries_rival3_wireless","RIVAL3_WIRELESS_BUTTON_KEYBOARD",D(81.0));
c.define("m_steelseries_rival3_wireless","RIVAL3_WIRELESS_BUTTON_MULTIMEDIA",D(97.0));
Ok(U)
}
// callback @ 159
fn v_callback_2(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_3=Cell::new(U);
let v_b_4=Cell::new(U);
store(&v_a_3,arg(args,0));
store(&v_b_4,arg(args,1));
Ok(D(c.num(v_a_3.get())-c.num(v_b_4.get())))
}
// steelseriesRival3WirelessDpiOptions @ 158
fn v_steelseriesRival3WirelessDpiOptions_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.list(&{let mut v_v_5=Vec::new();v_v_5.extend(c.items(c.method(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"TRUEMOVE_AIR_DPI_TO_BYTE")?,S("keys"),&[])?)?);v_v_5}),S("sort"),&[c.func(v_callback_2,false,Some(this),&[])])?);
}
Ok(U)
}
// steelseriesRival3WirelessEncodeDpiPresets @ 170
fn v_steelseriesRival3WirelessEncodeDpiPresets_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_presets_7=Cell::new(U);
let v_selectedIndex_8=Cell::new(U);
store(&v_presets_7,arg(args,0));
store(&v_selectedIndex_8,arg(args,1));
{
let v_encoded_9=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_presets_7.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_presets_7.get(),S("length"))?,c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_MAX_DPI_PRESETS")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"Rival3WirelessProtocolError")?,&[c.concat(&[S("SteelSeries Rival 3 Wireless supports 1–"),c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_MAX_DPI_PRESETS")?,S(" DPI presets.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_selectedIndex_8.get()])?));if !c.truth(left){B(c.cmp(v_selectedIndex_8.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_selectedIndex_8.get(),c.get(v_presets_7.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"Rival3WirelessProtocolError")?,&[c.concat(&[S("Selected DPI preset must be an index into the "),c.get(v_presets_7.get(),S("length"))?,S(" presets being written.")])])?);
}}
store(&v_encoded_9,c.list(&[]));
{'v_loop_10: for elem in c.items(v_presets_7.get())?{c.step()?;let v_dpi_11=Cell::new(U);store(&v_dpi_11,elem);'v_loop_10_next: {{
let v_byte_12=Cell::new(U);
store(&v_byte_12,c.method(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"TRUEMOVE_AIR_DPI_TO_BYTE")?,S("get"),&[v_dpi_11.get()])?);
if c.truth(B(c.eq(v_byte_12.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"Rival3WirelessProtocolError")?,&[c.concat(&[S("SteelSeries Rival 3 Wireless DPI must be "),c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_DPI_STEP")?,S(" DPI steps.")])])?);
}}
let _=c.method(v_encoded_9.get(),S("push"),&[D((c.int(v_byte_12.get())&c.int(D(255.0)))as f64),D(0.0)])?;
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_13=Vec::new();v_v_13.extend(c.items(c.get(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_COMMAND")?,S("sensitivity"))?)?);v_v_13.push(c.get(v_presets_7.get(),S("length"))?);v_v_13.push(c.add(v_selectedIndex_8.get(),D(1.0)));v_v_13.extend(c.items(v_encoded_9.get())?);v_v_13})])?);
}
Ok(U)
}
// steelseriesRival3WirelessEncodePollingRate @ 193
fn v_steelseriesRival3WirelessEncodePollingRate_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_15=Cell::new(U);
store(&v_pollingRateHz_15,arg(args,0));
{
let v_byte_16=Cell::new(U);
store(&v_byte_16,c.method(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_15.get()])?);
if c.truth(B(c.eq(v_byte_16.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"Rival3WirelessProtocolError")?,&[S("SteelSeries Rival 3 Wireless supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_17=Vec::new();v_v_17.extend(c.items(c.get(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_COMMAND")?,S("pollingRate"))?)?);v_v_17.push(v_byte_16.get());v_v_17})])?);
}
Ok(U)
}
// steelseriesRival3WirelessSaveCommand @ 201
fn v_steelseriesRival3WirelessSaveCommand_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_COMMAND")?,S("save"))?])?);
}
Ok(U)
}
// steelseriesRival3WirelessFirmwareQuery @ 205
fn v_steelseriesRival3WirelessFirmwareQuery_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_COMMAND")?,S("firmware"))?])?);
}
Ok(U)
}
// steelseriesRival3WirelessDecodeFirmware @ 209
fn v_steelseriesRival3WirelessDecodeFirmware_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_21=Cell::new(U);
store(&v_payload_21,arg(args,0));
{
let v_bytes_22=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_21.get(),S("length"))?,c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_FIRMWARE_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"Rival3WirelessProtocolError")?,&[S("SteelSeries Rival 3 Wireless firmware response is shorter than two bytes.")])?);
}}
store(&v_bytes_22,c.list(&[c.get(v_payload_21.get(),D(0.0))?,c.get(v_payload_21.get(),D(1.0))?]));
return Ok(c.obj(&[(S("bytes"),v_bytes_22.get()),
(S("display"),c.concat(&[S(""),c.get(v_bytes_22.get(),D(0.0))?,S("."),c.get(v_bytes_22.get(),D(1.0))?,S("")]))]));
}
Ok(U)
}
// steelseriesRival3WirelessBatteryQuery @ 217
fn v_steelseriesRival3WirelessBatteryQuery_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_COMMAND")?,S("batteryLevel"))?])?);
}
Ok(U)
}
// steelseriesRival3WirelessDecodeBattery @ 226
fn v_steelseriesRival3WirelessDecodeBattery_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_25=Cell::new(U);
store(&v_payload_25,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_25.get(),S("length"))?,c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_BATTERY_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"Rival3WirelessProtocolError")?,&[S("SteelSeries Rival 3 Wireless battery response is shorter than three bytes.")])?);
}}
return Ok(c.obj(&[(S("level"),c.get(v_payload_25.get(),D(0.0))?),
(S("isCharging"),B(!c.eq(c.get(v_payload_25.get(),D(2.0))?,D(0.0))))]));
}
Ok(U)
}
// steelseriesRival3WirelessEncodeButtonsMapping @ 255
fn v_steelseriesRival3WirelessEncodeButtonsMapping_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_27=Cell::new(U);
store(&v_mapping_27,arg(args,0));
{
let v_names_28=Cell::new(U);
let v_packet_29=Cell::new(U);
store(&v_names_28,c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_BUTTONS")?])?);
store(&v_packet_29,c.method(c.new_(c.global("Array"),&[D(c.num(c.get(v_names_28.get(),S("length"))?)*c.num(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_BUTTON_FIELD_LENGTH")?))])?,S("fill"),&[D(0.0)])?);
{'v_loop_30: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_mapping_27.get()])?)?{c.step()?;let v_name_31=Cell::new(U);
let v_action_32=Cell::new(U);let v_v_33=elem;store(&v_name_31,c.get(v_v_33,D(0.0))?);store(&v_action_32,c.get(v_v_33,D(1.0))?);'v_loop_30_next: {{
let v_slot_34=Cell::new(U);
let v_offset_35=Cell::new(U);
store(&v_slot_34,c.get(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_BUTTONS")?,v_name_31.get())?);
if c.truth(B(!c.truth(v_slot_34.get()))){{

return Err(c.new_(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"Rival3WirelessProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Rival 3 Wireless button \""),v_name_31.get(),S("\".")])])?);
}}
let v_v_36=v_slot_34.get();store(&v_offset_35,c.get(v_v_36,S("offset"))?);
'v_switch_37:{let disc=c.get(v_action_32.get(),S("type"))?;let start=if c.eq(disc,S("button")){0}else if c.eq(disc,S("disabled")){1}else if c.eq(disc,S("dpiSwitch")){2}else if c.eq(disc,S("scrollUp")){3}else if c.eq(disc,S("scrollDown")){4}else if c.eq(disc,S("keyboard")){5}else if c.eq(disc,S("multimedia")){6}else {7};if start<=0 {{

let _={let obj=v_packet_29.get();let key=v_offset_35.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_BUTTONS")?,c.get(v_action_32.get(),S("target"))?)?,S("id"))?)?};
break 'v_switch_37;
}}
if start<=1 {{

let _={let obj=v_packet_29.get();let key=v_offset_35.get();c.set(obj,key,c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_BUTTON_DISABLE")?)?};
break 'v_switch_37;
}}
if start<=2 {{

let _={let obj=v_packet_29.get();let key=v_offset_35.get();c.set(obj,key,c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_BUTTON_DPI_SWITCH")?)?};
break 'v_switch_37;
}}
if start<=3 {{

let _={let obj=v_packet_29.get();let key=v_offset_35.get();c.set(obj,key,c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_BUTTON_SCROLL_UP")?)?};
break 'v_switch_37;
}}
if start<=4 {{

let _={let obj=v_packet_29.get();let key=v_offset_35.get();c.set(obj,key,c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_BUTTON_SCROLL_DOWN")?)?};
break 'v_switch_37;
}}
if start<=5 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_32.get(),S("code"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_32.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_32.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"Rival3WirelessProtocolError")?,&[S("Keyboard scan codes must be integers 0–255.")])?);
}}
let _={let obj=v_packet_29.get();let key=v_offset_35.get();c.set(obj,key,c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_BUTTON_KEYBOARD")?)?};
let _={let obj=v_packet_29.get();let key=c.add(v_offset_35.get(),D(1.0));c.set(obj,key,c.get(v_action_32.get(),S("code"))?)?};
break 'v_switch_37;
}}
if start<=6 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_32.get(),S("code"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_32.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_32.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"Rival3WirelessProtocolError")?,&[S("Multimedia key codes must be integers 0–255.")])?);
}}
let _={let obj=v_packet_29.get();let key=v_offset_35.get();c.set(obj,key,c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_BUTTON_MULTIMEDIA")?)?};
let _={let obj=v_packet_29.get();let key=c.add(v_offset_35.get(),D(1.0));c.set(obj,key,c.get(v_action_32.get(),S("code"))?)?};
break 'v_switch_37;
}}
if start<=7 {{

return Err(c.new_(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"Rival3WirelessProtocolError")?,&[S("Unsupported SteelSeries Rival 3 Wireless button action.")])?);
}}}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_38=Vec::new();v_v_38.extend(c.items(c.get(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_COMMAND")?,S("buttonsMapping"))?)?);v_v_38.extend(c.items(v_packet_29.get())?);v_v_38})])?);
}
Ok(U)
}
