// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/aerox3-wireless-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_aerox3_wireless_hid","hasConfigCollection",c.func(v_hasConfigCollection_1,false,None,&[]));
c.define("m_drivers_steelseries_aerox3_wireless_hid","isMouseUnreachableEvent",c.func(v_isMouseUnreachableEvent_5,false,None,&[]));
c.define("m_drivers_steelseries_aerox3_wireless_hid","actionKey",c.func(v_actionKey_7,false,None,&[]));
c.define("m_drivers_steelseries_aerox3_wireless_hid","actionLabel",c.func(v_actionLabel_9,false,None,&[]));
c.define("m_drivers_steelseries_aerox3_wireless_hid","toHex",c.func(v_toHex_16,false,None,&[]));
c.define("m_drivers_steelseries_aerox3_wireless_hid","fromHex",c.func(v_fromHex_23,false,None,&[]));
c.define("m_drivers_steelseries_aerox3_wireless_hid","COMMAND_DELAY_MS",D(50.0));
c.define("m_drivers_steelseries_aerox3_wireless_hid","RESPONSE_TIMEOUT_MS",D(500.0));
c.define("m_drivers_steelseries_aerox3_wireless_hid","WIRELESS_READBACK_TIMEOUT_MS",D(200.0));
c.define("m_drivers_steelseries_aerox3_wireless_hid","CONFIG_USAGE_PAGE",D(65472.0));
c.define("m_drivers_steelseries_aerox3_wireless_hid","CONFIG_USAGE",D(1.0));
c.define("m_drivers_steelseries_aerox3_wireless_hid","WIRELESS_MODE_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[D(6200.0),D(6264.0)])])?);
c.define("m_drivers_steelseries_aerox3_wireless_hid","ZONE_LABELS",c.obj(&[(S("1"),S("Top")),
(S("2"),S("Middle")),
(S("3"),S("Bottom"))]));
c.define("m_drivers_steelseries_aerox3_wireless_hid","REACTIVE_ZONE",S("Click reaction"));
c.define("m_drivers_steelseries_aerox3_wireless_hid","ZONE_MODES",c.list(&[S("Static"),S("Off")]));
c.define("m_drivers_steelseries_aerox3_wireless_hid","REACTIVE_MODES",c.list(&[S("Reactive"),S("Off")]));
c.define("m_drivers_steelseries_aerox3_wireless_hid","BUTTON_LABELS",c.obj(&[(S("button1"),S("Left")),
(S("button2"),S("Right")),
(S("button3"),S("Middle")),
(S("button4"),S("Back")),
(S("button5"),S("Forward")),
(S("button6"),S("DPI")),
(S("scrollUp"),S("Scroll Up")),
(S("scrollDown"),S("Scroll Down"))]));
c.define("m_drivers_steelseries_aerox3_wireless_hid","ACTION_LABELS",c.list(&{let mut v_v_27=Vec::new();v_v_27.push(c.list(&[S("Left Click"),c.obj(&[(S("type"),S("button")),
(S("target"),S("button1"))])]));v_v_27.push(c.list(&[S("Right Click"),c.obj(&[(S("type"),S("button")),
(S("target"),S("button2"))])]));v_v_27.push(c.list(&[S("Middle Click"),c.obj(&[(S("type"),S("button")),
(S("target"),S("button3"))])]));v_v_27.push(c.list(&[S("Back"),c.obj(&[(S("type"),S("button")),
(S("target"),S("button4"))])]));v_v_27.push(c.list(&[S("Forward"),c.obj(&[(S("type"),S("button")),
(S("target"),S("button5"))])]));v_v_27.push(c.list(&[S("Scroll Up"),c.obj(&[(S("type"),S("button")),
(S("target"),S("scrollUp"))])]));v_v_27.push(c.list(&[S("Scroll Down"),c.obj(&[(S("type"),S("button")),
(S("target"),S("scrollDown"))])]));v_v_27.push(c.list(&[S("DPI Cycle"),c.obj(&[(S("type"),S("dpiSwitch"))])]));v_v_27.push(c.list(&[S("Disabled"),c.obj(&[(S("type"),S("disabled"))])]));v_v_27.push(c.list(&[S("Mute"),c.obj(&[(S("type"),S("multimedia")),
(S("code"),c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_MULTIMEDIA_KEYS")?,S("mute"))?)])]));v_v_27.push(c.list(&[S("Play/Pause"),c.obj(&[(S("type"),S("multimedia")),
(S("code"),c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_MULTIMEDIA_KEYS")?,S("playPause"))?)])]));v_v_27.push(c.list(&[S("Next Track"),c.obj(&[(S("type"),S("multimedia")),
(S("code"),c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_MULTIMEDIA_KEYS")?,S("next"))?)])]));v_v_27.push(c.list(&[S("Previous Track"),c.obj(&[(S("type"),S("multimedia")),
(S("code"),c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_MULTIMEDIA_KEYS")?,S("previous"))?)])]));v_v_27.push(c.list(&[S("Volume Up"),c.obj(&[(S("type"),S("multimedia")),
(S("code"),c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_MULTIMEDIA_KEYS")?,S("volumeUp"))?)])]));v_v_27.push(c.list(&[S("Volume Down"),c.obj(&[(S("type"),S("multimedia")),
(S("code"),c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_MULTIMEDIA_KEYS")?,S("volumeDown"))?)])]));v_v_27.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(26.0))]),c.func(v_callback_28,false,Some(this),&[])])?)?);v_v_27.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(10.0))]),c.func(v_callback_31,false,Some(this),&[])])?)?);v_v_27.push(c.list(&[S("Key Enter"),c.obj(&[(S("type"),S("keyboard")),
(S("code"),D(40.0))])]));v_v_27.push(c.list(&[S("Key Escape"),c.obj(&[(S("type"),S("keyboard")),
(S("code"),D(41.0))])]));v_v_27.push(c.list(&[S("Key Tab"),c.obj(&[(S("type"),S("keyboard")),
(S("code"),D(43.0))])]));v_v_27.push(c.list(&[S("Key Space"),c.obj(&[(S("type"),S("keyboard")),
(S("code"),D(44.0))])]));v_v_27.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(12.0))]),c.func(v_callback_34,false,Some(this),&[])])?)?);v_v_27.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(12.0))]),c.func(v_callback_37,false,Some(this),&[])])?)?);v_v_27}));
c.define("m_drivers_steelseries_aerox3_wireless_hid","SteelSeriesAerox3WirelessHidClient",{let class=c.class("SteelSeriesAerox3WirelessHidClient",U,c.func(v_SteelSeriesAerox3WirelessHidClient_fields_186,false,None,&[]),c.func(v_SteelSeriesAerox3WirelessHidClient_constructor_40,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesAerox3WirelessHidClient_isSupported_42,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesAerox3WirelessHidClient_pollIntervalMs_45,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesAerox3WirelessHidClient_supportedPollingRates_46,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesAerox3WirelessHidClient_getDpiOptions_48,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesAerox3WirelessHidClient_open_49,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesAerox3WirelessHidClient_close_50,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesAerox3WirelessHidClient_readStatus_51,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesAerox3WirelessHidClient_setDpi_64,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_SteelSeriesAerox3WirelessHidClient_setDpiStageValue_66,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_SteelSeriesAerox3WirelessHidClient_setActiveDpiStage_73,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_SteelSeriesAerox3WirelessHidClient_setDpiStageCount_75,true,None,&[])),
(false,false,"setDpiStages",c.func(v_SteelSeriesAerox3WirelessHidClient_setDpiStages_81,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesAerox3WirelessHidClient_setPollingRate_85,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_SteelSeriesAerox3WirelessHidClient_setSleepTimeout_87,true,None,&[])),
(false,false,"setSleepTimer",c.func(v_SteelSeriesAerox3WirelessHidClient_setSleepTimer_89,true,None,&[])),
(false,false,"setDimTimer",c.func(v_SteelSeriesAerox3WirelessHidClient_setDimTimer_91,true,None,&[])),
(false,true,"dimTimer",c.func(v_SteelSeriesAerox3WirelessHidClient_dimTimer_93,false,None,&[])),
(false,false,"setZoneColor",c.func(v_SteelSeriesAerox3WirelessHidClient_setZoneColor_94,true,None,&[])),
(false,false,"setReactiveColor",c.func(v_SteelSeriesAerox3WirelessHidClient_setReactiveColor_98,true,None,&[])),
(false,false,"setDefaultLighting",c.func(v_SteelSeriesAerox3WirelessHidClient_setDefaultLighting_101,true,None,&[])),
(false,false,"setLighting",c.func(v_SteelSeriesAerox3WirelessHidClient_setLighting_103,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_SteelSeriesAerox3WirelessHidClient_setButtonMapping_117,true,None,&[])),
(false,false,"setButtonsMapping",c.func(v_SteelSeriesAerox3WirelessHidClient_setButtonsMapping_132,true,None,&[])),
(false,false,"lightingZones",c.func(v_SteelSeriesAerox3WirelessHidClient_lightingZones_136,false,None,&[])),
(false,false,"requireStage",c.func(v_SteelSeriesAerox3WirelessHidClient_requireStage_144,false,None,&[])),
(false,false,"writePresets",c.func(v_SteelSeriesAerox3WirelessHidClient_writePresets_146,true,None,&[])),
(false,false,"commit",c.func(v_SteelSeriesAerox3WirelessHidClient_commit_150,true,None,&[])),
(false,false,"send",c.func(v_SteelSeriesAerox3WirelessHidClient_send_153,true,None,&[])),
(false,false,"probeBattery",c.func(v_SteelSeriesAerox3WirelessHidClient_probeBattery_156,true,None,&[])),
(false,false,"awaitResponse",c.func(v_SteelSeriesAerox3WirelessHidClient_awaitResponse_162,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesAerox3WirelessHidClient_write_175,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesAerox3WirelessHidClient_delay_177,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesAerox3WirelessHidClient_run_181,true,None,&[]))]);class});
Ok(U)
}
// callback @ 11
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_4=Cell::new(U);
store(&v_collection_4,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_4.get(),S("usagePage"))?,c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"CONFIG_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_4.get(),S("usage"))?,c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"CONFIG_USAGE")?))}else{left}};if !c.truth(left){c.call(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"hasConfigCollection")?,U,&[{let left=c.get(v_collection_4.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}}])?}else{left}})
}
// hasConfigCollection @ 10
fn v_hasConfigCollection_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_2=Cell::new(U);
store(&v_collections_2,arg(args,0));
{

return Ok(c.method(v_collections_2.get(),S("some"),&[c.func(v_callback_3,false,Some(this),&[])])?);
}
Ok(U)
}
// isMouseUnreachableEvent @ 18
fn v_isMouseUnreachableEvent_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_6=Cell::new(U);
store(&v_payload_6,arg(args,0));
{

return Ok({let left=B(c.eq(c.get(v_payload_6.get(),D(0.0))?,D(64.0)));if c.truth(left){B(c.eq(c.get(v_payload_6.get(),D(1.0))?,D(255.0)))}else{left}});
}
Ok(U)
}
// actionKey @ 63
fn v_actionKey_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_8=Cell::new(U);
store(&v_action_8,arg(args,0));
{

if c.truth(B(c.eq(c.get(v_action_8.get(),S("type"))?,S("button")))){return Ok(c.concat(&[S("button:"),c.get(v_action_8.get(),S("target"))?,S("")]));}
if c.truth({let left=B(c.eq(c.get(v_action_8.get(),S("type"))?,S("keyboard")));if !c.truth(left){B(c.eq(c.get(v_action_8.get(),S("type"))?,S("multimedia")))}else{left}}){return Ok(c.concat(&[S(""),c.get(v_action_8.get(),S("type"))?,S(":"),c.get(v_action_8.get(),S("code"))?,S("")]));}
return Ok(c.get(v_action_8.get(),S("type"))?);
}
Ok(U)
}
// callback @ 72
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_key_11=caps[0];
let v_candidate_14=Cell::new(U);
let v_v_15=arg(args,0);store(&v_candidate_14,c.get(v_v_15,D(1.0))?);
Ok(B(c.eq(c.call(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"actionKey")?,U,&[v_candidate_14.get()])?,c.val(v_key_11))))
}
// actionLabel @ 70
fn v_actionLabel_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_10=Cell::new(U);
store(&v_action_10,arg(args,0));
{
let v_key_11=c.slot(U);
c.assign(v_key_11,c.call(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"actionKey")?,U,&[v_action_10.get()])?);
return Ok({let left='v_opt_12: {c.get({let optional=c.method(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"ACTION_LABELS")?,S("find"),&[c.func(v_callback_13,false,Some(this),&[v_key_11])])?;if optional.nil(){break 'v_opt_12 U;}optional},D(0.0))?};if left.nil(){S("Unknown")}else{left}});
}
Ok(U)
}
// callback @ 75
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_channel_22=Cell::new(U);
store(&v_channel_22,arg(args,0));
Ok(c.method(c.method(v_channel_22.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// toHex @ 74
fn v_toHex_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_17=Cell::new(U);
let v_g_18=Cell::new(U);
let v_b_19=Cell::new(U);
let v_v_20=arg(args,0);store(&v_r_17,c.get(v_v_20,S("r"))?);store(&v_g_18,c.get(v_v_20,S("g"))?);store(&v_b_19,c.get(v_v_20,S("b"))?);
{

return Ok(c.concat(&[S("#"),c.method(c.method(c.list(&[v_r_17.get(),v_g_18.get(),v_b_19.get()]),S("map"),&[c.func(v_callback_21,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]));
}
Ok(U)
}
// fromHex @ 77
fn v_fromHex_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_24=Cell::new(U);
store(&v_color_24,arg(args,0));
{
let v_match_25=Cell::new(U);
let v_value_26=Cell::new(U);
store(&v_match_25,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[{let left=v_color_24.get();if left.nil(){S("")}else{left}}])?);
if c.truth(B(!c.truth(v_match_25.get()))){return Err(c.new_(c.global("Error"),&[S("Choose a #rrggbb color first.")])?);}
store(&v_value_26,c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_25.get(),D(1.0))?,D(16.0)])?);
return Ok(c.obj(&[(S("r"),D((c.int(D((c.int(v_value_26.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64)),
(S("g"),D((c.int(D((c.int(v_value_26.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)),
(S("b"),D((c.int(v_value_26.get())&c.int(D(255.0)))as f64))]));
}
Ok(U)
}
// callback @ 54
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___29=Cell::new(U);
let v_i_30=Cell::new(U);
store(&v___29,arg(args,0));
store(&v_i_30,arg(args,1));
Ok(c.list(&[c.concat(&[S("Key "),c.method(c.global("String"),S("fromCharCode"),&[c.add(D(65.0),v_i_30.get())])?,S("")]),c.obj(&[(S("type"),S("keyboard")),
(S("code"),c.add(D(4.0),v_i_30.get()))])]))
}
// callback @ 55
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___32=Cell::new(U);
let v_i_33=Cell::new(U);
store(&v___32,arg(args,0));
store(&v_i_33,arg(args,1));
Ok(c.list(&[c.concat(&[S("Key "),D(c.num(c.add(v_i_33.get(),D(1.0)))%c.num(D(10.0))),S("")]),c.obj(&[(S("type"),S("keyboard")),
(S("code"),c.add(D(30.0),v_i_33.get()))])]))
}
// callback @ 60
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___35=Cell::new(U);
let v_i_36=Cell::new(U);
store(&v___35,arg(args,0));
store(&v_i_36,arg(args,1));
Ok(c.list(&[c.concat(&[S("Key F"),c.add(v_i_36.get(),D(1.0)),S("")]),c.obj(&[(S("type"),S("keyboard")),
(S("code"),c.add(D(58.0),v_i_36.get()))])]))
}
// callback @ 61
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___38=Cell::new(U);
let v_i_39=Cell::new(U);
store(&v___38,arg(args,0));
store(&v_i_39,arg(args,1));
Ok(c.list(&[c.concat(&[S("Key F"),c.add(v_i_39.get(),D(13.0)),S("")]),c.obj(&[(S("type"),S("keyboard")),
(S("code"),c.add(D(104.0),v_i_39.get()))])]))
}
// SteelSeriesAerox3WirelessHidClient_constructor @ 122
fn v_SteelSeriesAerox3WirelessHidClient_constructor_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_41=Cell::new(U);
store(&v_device_41,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_41.get())?};
let _={let obj=this;let key=S("wireless");c.set(obj,key,c.method(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"WIRELESS_MODE_PRODUCT_IDS")?,S("has"),&[c.get(v_device_41.get(),S("productId"))?])?)?};
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_isSupported @ 126
fn v_SteelSeriesAerox3WirelessHidClient_isSupported_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_43=Cell::new(U);
store(&v_device_43,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_43.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
return Ok({let left=B(c.eq('v_opt_44: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_43.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_44 U;}optional},S("family"))?},S("aerox3-wireless")));if c.truth(left){c.call(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"hasConfigCollection")?,U,&[c.get(v_device_43.get(),S("collections"))?])?}else{left}});
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_pollIntervalMs @ 132
fn v_SteelSeriesAerox3WirelessHidClient_pollIntervalMs_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_supportedPollingRates @ 133
fn v_SteelSeriesAerox3WirelessHidClient_supportedPollingRates_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_47=Vec::new();v_v_47.extend(c.items(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_POLLING_RATES")?)?);v_v_47}));
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_getDpiOptions @ 134
fn v_SteelSeriesAerox3WirelessHidClient_getDpiOptions_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"steelseriesAerox3WirelessDpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_open @ 135
fn v_SteelSeriesAerox3WirelessHidClient_open_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listenerAttached"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_close @ 143
fn v_SteelSeriesAerox3WirelessHidClient_close_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listenerAttached"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 187
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_60=Cell::new(U);
store(&v_name_60,arg(args,0));
Ok(c.list(&[c.get(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"BUTTON_LABELS")?,v_name_60.get())?,c.call(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"actionLabel")?,U,&[c.get(c.get(this,S("buttons"))?,v_name_60.get())?])?]))
}
// callback @ 188
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_62=Cell::new(U);
let v_v_63=arg(args,0);store(&v_label_62,c.get(v_v_63,D(0.0))?);
Ok(v_label_62.get())
}
// callback @ 152
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_battery_53=Cell::new(U);
let v_product_54=Cell::new(U);
let v_lightingZones_55=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_battery_53,c.wait(c.method(this,S("probeBattery"),&[])?)?);
store(&v_product_54,c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_lightingZones_55,c.method(this,S("lightingZones"),&[])?);
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),{let left='v_opt_56: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_56 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){c.concat(&[S("SteelSeries "),{let left='v_opt_57: {c.get({let optional=v_product_54.get();if optional.nil(){break 'v_opt_57 U;}optional},S("model"))?};if left.nil(){S("Aerox 3 Wireless")}else{left}},S("")])}else{left}}),
(S("ui"),c.obj(&[(S("family"),S("steelseries-aerox3-wireless")),
(S("settingsReady"),B(true)),
(S("valuesVerified"),B(false)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("hideSignalCard"),B(true)),
(S("showAdvancedSection"),B(true)),
(S("pollingNote"),S("The Aerox 3 Wireless cannot report its settings; values shown are the last written by this app, or SteelSeries defaults.")),
(S("defaultDisplayName"),S("SteelSeries Aerox 3 Wireless")),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_MAX_DPI_PRESETS")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_DPI_MIN")?),
(S("maxDpi"),c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_DPI_MAX")?),
(S("stepDpi"),c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_DPI_STEP")?)]))])),
(S("batteryPercent"),c.get(v_battery_53.get(),S("level"))?),
(S("batteryState"),{if c.truth(c.get(v_battery_53.get(),S("isCharging"))?){S("Charging")}else{S("Discharging")}}),
(S("dpi"),c.get(c.get(this,S("dpiStages"))?,c.get(this,S("activeDpiStage"))?)?),
(S("dpiStages"),c.list(&{let mut v_v_58=Vec::new();v_v_58.extend(c.items(c.get(this,S("dpiStages"))?)?);v_v_58})),
(S("activeDpiStage"),c.get(this,S("activeDpiStage"))?),
(S("pollingRateHz"),c.get(this,S("pollingRateHz"))?),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("sleepTimeout"),D(c.num(c.get(this,S("sleepTimerMinutes"))?)*c.num(D(60.0)))),
(S("activeProfile"),Null),
(S("buttonMappings"),c.method(c.global("Object"),S("fromEntries"),&[c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"BUTTON_LABELS")?])?,S("map"),&[c.func(v_callback_59,false,Some(this),&[])])?])?),
(S("buttonOptions"),c.method(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"ACTION_LABELS")?,S("map"),&[c.func(v_callback_61,false,Some(this),&[])])?),
(S("lighting"),c.get(v_lightingZones_55.get(),D(0.0))?),
(S("lightingZones"),v_lightingZones_55.get()),
(S("connectionType"),{if c.truth(c.get(this,S("wireless"))?){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(c.get(this,S("wireless"))?){S("2.4 GHz dongle")}else{S("USB cable")}}),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_readStatus @ 151
fn v_SteelSeriesAerox3WirelessHidClient_readStatus_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_52,true,Some(this),&[])])?)?);
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_setDpi @ 199
fn v_SteelSeriesAerox3WirelessHidClient_setDpi_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_65=Cell::new(U);
store(&v_dpi_65,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setDpiStageValue"),&[c.get(this,S("activeDpiStage"))?,v_dpi_65.get()])?)?);
}
Ok(U)
}
// callback @ 204
fn v_callback_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_67=caps[0];
let v_dpi_68=caps[1];
let v_value_71=Cell::new(U);
let v_index_72=Cell::new(U);
store(&v_value_71,arg(args,0));
store(&v_index_72,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_72.get(),c.val(v_stage_67)))){c.val(v_dpi_68)}else{v_value_71.get()}})
}
// SteelSeriesAerox3WirelessHidClient_setDpiStageValue @ 202
fn v_SteelSeriesAerox3WirelessHidClient_setDpiStageValue_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_67=c.slot(U);
let v_dpi_68=c.slot(U);
c.assign(v_stage_67,arg(args,0));
c.assign(v_dpi_68,arg(args,1));
{
let v_stages_69=Cell::new(U);
let _=c.method(this,S("requireStage"),&[c.val(v_stage_67)])?;
store(&v_stages_69,c.method(c.get(this,S("dpiStages"))?,S("map"),&[c.func(v_callback_70,false,Some(this),&[v_stage_67,v_dpi_68])])?);
let _=c.wait(c.method(this,S("writePresets"),&[v_stages_69.get(),c.get(this,S("activeDpiStage"))?])?)?;
return Ok(c.val(v_dpi_68));
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_setActiveDpiStage @ 208
fn v_SteelSeriesAerox3WirelessHidClient_setActiveDpiStage_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_74=Cell::new(U);
store(&v_stage_74,arg(args,0));
{

let _=c.method(this,S("requireStage"),&[v_stage_74.get()])?;
let _=c.wait(c.method(this,S("writePresets"),&[c.get(this,S("dpiStages"))?,v_stage_74.get()])?)?;
return Ok(v_stage_74.get());
}
Ok(U)
}
// callback @ 218
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___79=Cell::new(U);
let v_index_80=Cell::new(U);
store(&v___79,arg(args,0));
store(&v_index_80,arg(args,1));
Ok({let left=c.get(c.get(this,S("dpiStages"))?,v_index_80.get())?;if left.nil(){c.method(c.get(this,S("dpiStages"))?,S("at"),&[D(-c.num(D(1.0)))])?}else{left}})
}
// SteelSeriesAerox3WirelessHidClient_setDpiStageCount @ 214
fn v_SteelSeriesAerox3WirelessHidClient_setDpiStageCount_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_76=Cell::new(U);
store(&v_count_76,arg(args,0));
{
let v_stages_77=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_count_76.get()])?));if !c.truth(left){B(c.cmp(v_count_76.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_count_76.get(),c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_MAX_DPI_PRESETS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Aerox 3 Wireless holds between 1 and "),c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_MAX_DPI_PRESETS")?,S(" DPI stages.")])])?);
}}
store(&v_stages_77,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_count_76.get())]),c.func(v_callback_78,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("writePresets"),&[v_stages_77.get(),c.method(c.global("Math"),S("min"),&[c.get(this,S("activeDpiStage"))?,D(c.num(v_count_76.get())-c.num(D(1.0)))])?])?)?;
return Ok(v_count_76.get());
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_setDpiStages @ 222
fn v_SteelSeriesAerox3WirelessHidClient_setDpiStages_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_82=Cell::new(U);
let v_activeStage_83=Cell::new(U);
store(&v_stages_82,arg(args,0));
let v_v_84=arg(args,1);store(&v_activeStage_83,if v_v_84.undef(){D(0.0)}else{v_v_84});
{

let _=c.wait(c.method(this,S("writePresets"),&[v_stages_82.get(),v_activeStage_83.get()])?)?;
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_setPollingRate @ 225
fn v_SteelSeriesAerox3WirelessHidClient_setPollingRate_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_86=Cell::new(U);
store(&v_pollingRateHz_86,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"steelseriesAerox3WirelessEncodePollingRate")?,U,&[v_pollingRateHz_86.get(),c.get(this,S("wireless"))?])?])?)?;
let _={let obj=this;let key=S("pollingRateHz");c.set(obj,key,v_pollingRateHz_86.get())?};
return Ok(v_pollingRateHz_86.get());
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_setSleepTimeout @ 231
fn v_SteelSeriesAerox3WirelessHidClient_setSleepTimeout_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_88=Cell::new(U);
store(&v_seconds_88,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_seconds_88.get()])?));if !c.truth(left){B(!c.eq(D(c.num(v_seconds_88.get())%c.num(D(60.0))),D(0.0)))}else{left}};if !c.truth(left){B(c.cmp(v_seconds_88.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_seconds_88.get(),D(c.num(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_SLEEP_TIMER_MAX_MINUTES")?)*c.num(D(60.0))))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Aerox 3 Wireless sleep timeout must be whole minutes up to "),c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_SLEEP_TIMER_MAX_MINUTES")?,S(" minutes, or 0 to disable it.")])])?);
}}
let _=c.wait(c.method(this,S("setSleepTimer"),&[D(c.num(v_seconds_88.get())/c.num(D(60.0)))])?)?;
return Ok(v_seconds_88.get());
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_setSleepTimer @ 238
fn v_SteelSeriesAerox3WirelessHidClient_setSleepTimer_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_minutes_90=Cell::new(U);
store(&v_minutes_90,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"steelseriesAerox3WirelessEncodeSleepTimer")?,U,&[v_minutes_90.get(),c.get(this,S("wireless"))?])?])?)?;
let _={let obj=this;let key=S("sleepTimerMinutes");c.set(obj,key,v_minutes_90.get())?};
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_setDimTimer @ 242
fn v_SteelSeriesAerox3WirelessHidClient_setDimTimer_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_92=Cell::new(U);
store(&v_seconds_92,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"steelseriesAerox3WirelessEncodeDimTimer")?,U,&[v_seconds_92.get(),c.get(this,S("wireless"))?])?])?)?;
let _={let obj=this;let key=S("dimTimerSeconds");c.set(obj,key,v_seconds_92.get())?};
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_dimTimer @ 246
fn v_SteelSeriesAerox3WirelessHidClient_dimTimer_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(this,S("dimTimerSeconds"))?);
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_setZoneColor @ 247
fn v_SteelSeriesAerox3WirelessHidClient_setZoneColor_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_zone_95=Cell::new(U);
let v_color_96=Cell::new(U);
store(&v_zone_95,arg(args,0));
store(&v_color_96,arg(args,1));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"steelseriesAerox3WirelessEncodeZoneColor")?,U,&[v_zone_95.get(),v_color_96.get(),c.get(this,S("wireless"))?])?])?)?;
let _=c.method(c.get(this,S("zones"))?,S("set"),&[v_zone_95.get(),c.obj(&[(S("mode"),S("Static")),
(S("color"),{let v_obj_97=c.obj(&[]);c.copy(v_obj_97,v_color_96.get())?;v_obj_97})])])?;
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_setReactiveColor @ 251
fn v_SteelSeriesAerox3WirelessHidClient_setReactiveColor_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_99=Cell::new(U);
store(&v_color_99,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"steelseriesAerox3WirelessEncodeReactiveColor")?,U,&[v_color_99.get(),c.get(this,S("wireless"))?])?])?)?;
let _={let obj=this;let key=S("reactiveColor");c.set(obj,key,{let left=v_color_99.get();if c.truth(left){{let v_obj_100=c.obj(&[]);c.copy(v_obj_100,v_color_99.get())?;v_obj_100}}else{left}})?};
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_setDefaultLighting @ 256
fn v_SteelSeriesAerox3WirelessHidClient_setDefaultLighting_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_102=Cell::new(U);
store(&v_mode_102,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"steelseriesAerox3WirelessEncodeDefaultLighting")?,U,&[v_mode_102.get(),c.get(this,S("wireless"))?])?])?)?;
}
Ok(U)
}
// callback @ 264
fn v_callback_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_zone_107=Cell::new(U);
let v_v_108=arg(args,0);store(&v_zone_107,c.get(v_v_108,S("zone"))?);
Ok(B(c.eq(v_zone_107.get(),c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"REACTIVE_ZONE")?)))
}
// callback @ 266
fn v_callback_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_104=caps[0];
let v_candidate_110=Cell::new(U);
store(&v_candidate_110,arg(args,0));
Ok(B(c.eq(c.get(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"ZONE_LABELS")?,v_candidate_110.get())?,c.get(c.val(v_lighting_104),S("zone"))?)))
}
// callback @ 284
fn v_callback_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_104=caps[0];
let v_label_115=Cell::new(U);
let v_v_116=arg(args,0);store(&v_label_115,c.get(v_v_116,S("zone"))?);
Ok(B(c.eq(v_label_115.get(),c.get(c.val(v_lighting_104),S("zone"))?)))
}
// SteelSeriesAerox3WirelessHidClient_setLighting @ 259
fn v_SteelSeriesAerox3WirelessHidClient_setLighting_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_104=c.slot(U);
c.assign(v_lighting_104,arg(args,0));
{
let v_zone_105=Cell::new(U);
if c.truth(B(c.eq(c.get(c.val(v_lighting_104),S("zone"))?,c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"REACTIVE_ZONE")?))){{

if c.truth({let left=B(!c.eq(c.get(c.val(v_lighting_104),S("mode"))?,S("Reactive")));if c.truth(left){B(!c.eq(c.get(c.val(v_lighting_104),S("mode"))?,S("Off")))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Choose Reactive or Off.")])?);}
let _=c.wait(c.method(this,S("setReactiveColor"),&[{if c.truth(B(c.eq(c.get(c.val(v_lighting_104),S("mode"))?,S("Off")))){Null}else{c.call(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"fromHex")?,U,&[c.get(c.val(v_lighting_104),S("color"))?])?}}])?)?;
return Ok(c.method(c.method(this,S("lightingZones"),&[])?,S("find"),&[c.func(v_callback_106,false,Some(this),&[])])?);
}}
store(&v_zone_105,c.method(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_ZONES")?,S("find"),&[c.func(v_callback_109,false,Some(this),&[v_lighting_104])])?);
if c.truth(B(c.eq(v_zone_105.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Aerox 3 Wireless has no \""),c.get(c.val(v_lighting_104),S("zone"))?,S("\" lighting zone.")])])?);}
'v_switch_111:{let disc=c.get(c.val(v_lighting_104),S("mode"))?;let start=if c.eq(disc,S("Static")){0}else if c.eq(disc,S("Off")){1}else {2};if start<=0 {let _=c.wait(c.method(this,S("setZoneColor"),&[v_zone_105.get(),c.call(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"fromHex")?,U,&[c.get(c.val(v_lighting_104),S("color"))?])?])?)?;
break 'v_switch_111;}
if start<=1 {{
let v_previous_112=Cell::new(U);
store(&v_previous_112,c.get(c.method(c.get(this,S("zones"))?,S("get"),&[v_zone_105.get()])?,S("color"))?);
let _=c.wait(c.method(this,S("setZoneColor"),&[v_zone_105.get(),c.obj(&[(S("r"),D(0.0)),
(S("g"),D(0.0)),
(S("b"),D(0.0))])])?)?;
let _=c.method(c.get(this,S("zones"))?,S("set"),&[v_zone_105.get(),c.obj(&[(S("mode"),S("Off")),
(S("color"),{let v_obj_113=c.obj(&[]);c.copy(v_obj_113,v_previous_112.get())?;v_obj_113})])])?;
break 'v_switch_111;
}}
if start<=2 {return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Aerox 3 Wireless does not support "),{let left=c.get(c.val(v_lighting_104),S("mode"))?;if left.nil(){S("that")}else{left}},S(" lighting.")])])?);}}
return Ok(c.method(c.method(this,S("lightingZones"),&[])?,S("find"),&[c.func(v_callback_114,false,Some(this),&[v_lighting_104])])?);
}
Ok(U)
}
// callback @ 287
fn v_callback_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_118=caps[0];
let v_candidate_124=Cell::new(U);
store(&v_candidate_124,arg(args,0));
Ok(B(c.eq(c.get(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"BUTTON_LABELS")?,v_candidate_124.get())?,c.val(v_button_118))))
}
// callback @ 292
fn v_callback_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_119=caps[0];
let v_label_127=Cell::new(U);
let v_v_128=arg(args,0);store(&v_label_127,c.get(v_v_128,D(0.0))?);
Ok(B(c.eq(v_label_127.get(),c.val(v_action_119))))
}
// callback @ 296
fn v_callback_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_candidate_131=Cell::new(U);
store(&v_candidate_131,arg(args,0));
Ok({let left=B(c.eq(c.get(v_candidate_131.get(),S("type"))?,S("button")));if c.truth(left){B(c.eq(c.get(v_candidate_131.get(),S("target"))?,S("button1")))}else{left}})
}
// SteelSeriesAerox3WirelessHidClient_setButtonMapping @ 286
fn v_SteelSeriesAerox3WirelessHidClient_setButtonMapping_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_118=c.slot(U);
let v_action_119=c.slot(U);
c.assign(v_button_118,arg(args,0));
c.assign(v_action_119,arg(args,1));
{
let v_name_120=Cell::new(U);
let v_resolved_121=Cell::new(U);
let v_next_122=Cell::new(U);
store(&v_name_120,c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"BUTTON_LABELS")?])?,S("find"),&[c.func(v_callback_123,false,Some(this),&[v_button_118])])?);
if c.truth(B(!c.truth(v_name_120.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Aerox 3 Wireless has no \""),c.val(v_button_118),S("\" button.")])])?);}
store(&v_resolved_121,{if c.truth(B(c.eq(c.val(v_action_119),S("Default")))){c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_DEFAULT_BUTTONS")?,v_name_120.get())?}else{'v_opt_125: {c.get({let optional=c.method(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"ACTION_LABELS")?,S("find"),&[c.func(v_callback_126,false,Some(this),&[v_action_119])])?;if optional.nil(){break 'v_opt_125 U;}optional},D(1.0))?}}});
if c.truth(B(!c.truth(v_resolved_121.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button action \""),c.val(v_action_119),S("\".")])])?);}
store(&v_next_122,{let v_obj_129=c.obj(&[]);c.copy(v_obj_129,c.get(this,S("buttons"))?)?;
c.set(v_obj_129,v_name_120.get(),v_resolved_121.get())?;v_obj_129});
if c.truth(B(!c.truth(c.method(c.method(c.global("Object"),S("values"),&[v_next_122.get()])?,S("some"),&[c.func(v_callback_130,false,Some(this),&[])])?))){{

return Err(c.new_(c.global("Error"),&[S("Keep at least one button as Left Click.")])?);
}}
let _=c.wait(c.method(this,S("setButtonsMapping"),&[v_next_122.get()])?)?;
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_setButtonsMapping @ 301
fn v_SteelSeriesAerox3WirelessHidClient_setButtonsMapping_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_133=Cell::new(U);
store(&v_mapping_133,arg(args,0));
{
let v_next_134=Cell::new(U);
store(&v_next_134,{let v_obj_135=c.obj(&[]);c.copy(v_obj_135,c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_DEFAULT_BUTTONS")?)?;
c.copy(v_obj_135,v_mapping_133.get())?;v_obj_135});
let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"steelseriesAerox3WirelessEncodeButtonsMapping")?,U,&[v_next_134.get(),c.get(this,S("wireless"))?])?])?)?;
let _={let obj=this;let key=S("buttons");c.set(obj,key,v_next_134.get())?};
}
Ok(U)
}
// callback @ 316
fn v_callback_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_base_137=caps[0];
let v_zone_140=Cell::new(U);
store(&v_zone_140,arg(args,0));
{
let v_state_141=Cell::new(U);
store(&v_state_141,c.method(c.get(this,S("zones"))?,S("get"),&[v_zone_140.get()])?);
return Ok({let v_obj_142=c.obj(&[]);c.copy(v_obj_142,c.val(v_base_137))?;
c.set(v_obj_142,S("zone"),c.get(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"ZONE_LABELS")?,v_zone_140.get())?)?;
c.set(v_obj_142,S("group"),S("Strip"))?;
c.set(v_obj_142,S("modes"),c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"ZONE_MODES")?)?;
c.set(v_obj_142,S("mode"),c.get(v_state_141.get(),S("mode"))?)?;
c.set(v_obj_142,S("color"),c.call(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"toHex")?,U,&[c.get(v_state_141.get(),S("color"))?])?)?;
c.set(v_obj_142,S("colorModes"),c.list(&[S("Static")]))?;v_obj_142});
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_lightingZones @ 306
fn v_SteelSeriesAerox3WirelessHidClient_lightingZones_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_base_137=c.slot(U);
c.assign(v_base_137,c.obj(&[(S("color2"),Null),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[])),
(S("speeds"),c.list(&[])),
(S("speed"),Null),
(S("writeOnly"),B(true))]));
return Ok(c.list(&{let mut v_v_138=Vec::new();v_v_138.extend(c.items(c.method(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_ZONES")?,S("map"),&[c.func(v_callback_139,false,Some(this),&[v_base_137])])?)?);v_v_138.push({let v_obj_143=c.obj(&[]);c.copy(v_obj_143,c.val(v_base_137))?;
c.set(v_obj_143,S("zone"),c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"REACTIVE_ZONE")?)?;
c.set(v_obj_143,S("modes"),c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"REACTIVE_MODES")?)?;
c.set(v_obj_143,S("mode"),{if c.truth(c.get(this,S("reactiveColor"))?){S("Reactive")}else{S("Off")}})?;
c.set(v_obj_143,S("color"),{if c.truth(c.get(this,S("reactiveColor"))?){c.call(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"toHex")?,U,&[c.get(this,S("reactiveColor"))?])?}else{S("#ffffff")}})?;
c.set(v_obj_143,S("colorModes"),c.list(&[S("Reactive")]))?;v_obj_143});v_v_138}));
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_requireStage @ 338
fn v_SteelSeriesAerox3WirelessHidClient_requireStage_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_145=Cell::new(U);
store(&v_stage_145,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_145.get()])?));if !c.truth(left){B(c.cmp(v_stage_145.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_145.get(),c.get(c.get(this,S("dpiStages"))?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Aerox 3 Wireless has DPI stages 1 to "),c.get(c.get(this,S("dpiStages"))?,S("length"))?,S(".")])])?);
}}
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_writePresets @ 343
fn v_SteelSeriesAerox3WirelessHidClient_writePresets_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_147=Cell::new(U);
let v_activeStage_148=Cell::new(U);
store(&v_stages_147,arg(args,0));
store(&v_activeStage_148,arg(args,1));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"steelseriesAerox3WirelessEncodeDpiPresets")?,U,&[v_stages_147.get(),v_activeStage_148.get(),c.get(this,S("wireless"))?])?])?)?;
let _={let obj=this;let key=S("dpiStages");c.set(obj,key,c.list(&{let mut v_v_149=Vec::new();v_v_149.extend(c.items(v_stages_147.get())?);v_v_149}))?};
let _={let obj=this;let key=S("activeDpiStage");c.set(obj,key,v_activeStage_148.get())?};
}
Ok(U)
}
// callback @ 350
fn v_callback_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_151=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("send"),&[c.val(v_report_151)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"steelseriesAerox3WirelessSaveCommand")?,U,&[c.get(this,S("wireless"))?])?])?)?;
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_commit @ 349
fn v_SteelSeriesAerox3WirelessHidClient_commit_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_151=c.slot(U);
c.assign(v_report_151,arg(args,0));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_152,true,Some(this),&[v_report_151])])?)?;
}
Ok(U)
}
// callback @ 363
fn v_callback_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(B(true))
}
// SteelSeriesAerox3WirelessHidClient_send @ 358
fn v_SteelSeriesAerox3WirelessHidClient_send_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_154=Cell::new(U);
store(&v_report_154,arg(args,0));
{

if c.truth(B(!c.truth(c.get(this,S("wireless"))?))){{

let _=c.wait(c.method(this,S("write"),&[v_report_154.get()])?)?;
return Ok(U);
}}
let _=c.wait(c.method(this,S("awaitResponse"),&[v_report_154.get(),c.func(v_callback_155,false,Some(this),&[]),c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"WIRELESS_READBACK_TIMEOUT_MS")?])?)?;
}
Ok(U)
}
// callback @ 369
fn v_callback_160(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_unreachable_158=caps[0];
let v_query_157=caps[1];
let v_reply_161=Cell::new(U);
store(&v_reply_161,arg(args,0));
{

if c.truth(c.call(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"isMouseUnreachableEvent")?,U,&[v_reply_161.get()])?){let _={c.assign(v_unreachable_158,B(true))};}
return Ok(B(c.eq(c.get(v_reply_161.get(),D(0.0))?,c.get(c.val(v_query_157),D(0.0))?)));
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_probeBattery @ 366
fn v_SteelSeriesAerox3WirelessHidClient_probeBattery_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_query_157=c.slot(U);
let v_unreachable_158=c.slot(U);
let v_payload_159=Cell::new(U);
c.assign(v_query_157,c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"steelseriesAerox3WirelessBatteryQuery")?,U,&[c.get(this,S("wireless"))?])?);
c.assign(v_unreachable_158,B(false));
store(&v_payload_159,c.wait(c.method(this,S("awaitResponse"),&[c.val(v_query_157),c.func(v_callback_160,false,Some(this),&[v_unreachable_158,v_query_157]),c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"RESPONSE_TIMEOUT_MS")?])?)?);
if c.truth({let left=B(!c.truth(v_payload_159.get()));if c.truth(left){c.val(v_unreachable_158)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The Aerox 3 Wireless is asleep or out of range of its dongle. Move or click it to wake it, then try again.")])?);
}}
if c.truth(B(!c.truth(v_payload_159.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Aerox 3 Wireless did not answer on this interface. Close SteelSeries GG (and the SteelSeriesEngine service); if it still does not answer, add the device again and choose another entry.")])?);
}}
return Ok(c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"steelseriesAerox3WirelessDecodeBattery")?,U,&[v_payload_159.get()])?);
}
Ok(U)
}
// callback @ 385
fn v_callback_171(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_accepts_164=caps[0];
let v_timer_169=caps[1];
let v_finish_170=caps[2];
let v_resolve_168=caps[3];
let v_payload_172=Cell::new(U);
store(&v_payload_172,arg(args,0));
{

if c.truth({let left=v_payload_172.get();if c.truth(left){B(!c.truth(c.call(c.val(v_accepts_164),U,&[v_payload_172.get()])?))}else{left}}){return Ok(U);}
let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_169)])?;
let _=c.method(c.get(this,S("inputWaiters"))?,S("delete"),&[c.val(v_finish_170)])?;
let _=c.call(c.val(v_resolve_168),U,&[v_payload_172.get()])?;
}
Ok(U)
}
// callback @ 392
fn v_callback_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_170=caps[0];


Ok(c.call(c.val(v_finish_170),U,&[Null])?)
}
// callback @ 383
fn v_callback_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_accepts_164=caps[0];
let v_timeoutMs_165=caps[1];
let v_resolve_168=c.slot(U);
c.assign(v_resolve_168,arg(args,0));
{
let v_timer_169=c.slot(U);
let v_finish_170=c.slot(U);
c.assign(v_timer_169,U);
c.assign(v_finish_170,c.func(v_callback_171,false,Some(this),&[v_accepts_164,v_timer_169,v_finish_170,v_resolve_168]));
let _={c.assign(v_timer_169,c.call(c.global("setTimeout"),U,&[c.func(v_callback_173,false,Some(this),&[v_finish_170]),c.val(v_timeoutMs_165)])?)};
let _=c.method(c.get(this,S("inputWaiters"))?,S("add"),&[c.val(v_finish_170)])?;
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_awaitResponse @ 382
fn v_SteelSeriesAerox3WirelessHidClient_awaitResponse_162(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_query_163=Cell::new(U);
let v_accepts_164=c.slot(U);
let v_timeoutMs_165=c.slot(U);
store(&v_query_163,arg(args,0));
c.assign(v_accepts_164,arg(args,1));
c.assign(v_timeoutMs_165,arg(args,2));
{
let v_response_166=Cell::new(U);
store(&v_response_166,c.new_(c.global("Promise"),&[c.func(v_callback_167,false,Some(this),&[v_accepts_164,v_timeoutMs_165])])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("write"),&[v_query_163.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_174=Cell::new(U);store(&v_error_174,caught);{

let _=c.method(c.get(this,S("inputWaiters"))?,S("clear"),&[])?;
return Err(v_error_174.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(c.wait(v_response_166.get())?);
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_write @ 404
fn v_SteelSeriesAerox3WirelessHidClient_write_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_176=Cell::new(U);
store(&v_payload_176,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_REPORT_ID")?,c.get(v_payload_176.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 408
fn v_callback_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_178=caps[0];
let v_resolve_180=Cell::new(U);
store(&v_resolve_180,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_180.get(),c.val(v_milliseconds_178)])?)
}
// SteelSeriesAerox3WirelessHidClient_delay @ 407
fn v_SteelSeriesAerox3WirelessHidClient_delay_177(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_178=c.slot(U);
c.assign(v_milliseconds_178,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_179,false,Some(this),&[v_milliseconds_178])])?);
}
Ok(U)
}
// callback @ 412
fn v_callback_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 412
fn v_callback_185(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_run @ 410
fn v_SteelSeriesAerox3WirelessHidClient_run_181(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_182=Cell::new(U);
store(&v_operation_182,arg(args,0));
{
let v_result_183=Cell::new(U);
store(&v_result_183,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_182.get(),v_operation_182.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_183.get(),S("then"),&[c.func(v_callback_184,false,Some(this),&[]),c.func(v_callback_185,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_183.get())?);
}
Ok(U)
}
// callback @ 114
fn v_callback_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_zone_189=Cell::new(U);
store(&v_zone_189,arg(args,0));
Ok(c.list(&[v_zone_189.get(),c.obj(&[(S("mode"),S("Static")),
(S("color"),{let v_obj_190=c.obj(&[]);c.copy(v_obj_190,c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_DEFAULT_ZONE_COLORS")?,v_zone_189.get())?)?;v_obj_190})])]))
}
// callback @ 117
fn v_callback_192(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_193=Cell::new(U);
store(&v_event_193,arg(args,0));
{
let v_payload_194=Cell::new(U);
store(&v_payload_194,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_193.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_193.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_193.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_193.get(),S("data"))?,S("byteLength"))?)])?])?);
{'v_loop_195: for elem in c.items(c.list(&{let mut v_v_197=Vec::new();v_v_197.extend(c.items(c.get(this,S("inputWaiters"))?)?);v_v_197}))?{c.step()?;let v_finish_196=Cell::new(U);store(&v_finish_196,elem);'v_loop_195_next: {let _=c.call(v_finish_196.get(),U,&[v_payload_194.get()])?;}}}
}
Ok(U)
}
// SteelSeriesAerox3WirelessHidClient_fields @ 0
fn v_SteelSeriesAerox3WirelessHidClient_fields_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("wireless");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("inputWaiters");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("dpiStages");c.set(obj,key,c.list(&{let mut v_v_187=Vec::new();v_v_187.extend(c.items(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_DEFAULT_DPI_PRESETS")?)?);v_v_187}))?};
let _={let obj=this;let key=S("activeDpiStage");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("pollingRateHz");c.set(obj,key,c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_DEFAULT_POLLING_RATE")?)?};
let _={let obj=this;let key=S("sleepTimerMinutes");c.set(obj,key,c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_DEFAULT_SLEEP_TIMER_MINUTES")?)?};
let _={let obj=this;let key=S("dimTimerSeconds");c.set(obj,key,c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_DEFAULT_DIM_TIMER_SECONDS")?)?};
let _={let obj=this;let key=S("zones");c.set(obj,key,c.new_(c.global("Map"),&[c.method(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_ZONES")?,S("map"),&[c.func(v_callback_188,false,Some(this),&[])])?])?)?};
let _={let obj=this;let key=S("reactiveColor");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("buttons");c.set(obj,key,{let v_obj_191=c.obj(&[]);c.copy(v_obj_191,c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_DEFAULT_BUTTONS")?)?;v_obj_191})?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_192,false,Some(this),&[]))?};
}
Ok(U)
}
