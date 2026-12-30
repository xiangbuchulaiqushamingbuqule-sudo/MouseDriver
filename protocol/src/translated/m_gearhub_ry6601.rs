// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// gearhub/ry6601.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_gearhub_ry6601","decodeRy6601ButtonAction",c.func(v_decodeRy6601ButtonAction_1,false,None,&[]));
c.define("m_gearhub_ry6601","encodeRy6601ButtonAction",c.func(v_encodeRy6601ButtonAction_10,false,None,&[]));
c.define("m_gearhub_ry6601","ry6601ProfileFor",c.func(v_ry6601ProfileFor_16,false,None,&[]));
c.define("m_gearhub_ry6601","encodeRy6601Command",c.func(v_encodeRy6601Command_18,false,None,&[]));
c.define("m_gearhub_ry6601","isRy6601Unanswered",c.func(v_isRy6601Unanswered_24,false,None,&[]));
c.define("m_gearhub_ry6601","parseRy6601Identity",c.func(v_parseRy6601Identity_32,false,None,&[]));
c.define("m_gearhub_ry6601","formatRy6601UsbVersion",c.func(v_formatRy6601UsbVersion_36,false,None,&[]));
c.define("m_gearhub_ry6601","parseRy6601AllParams",c.func(v_parseRy6601AllParams_38,false,None,&[]));
c.define("m_gearhub_ry6601","parseRy6601Dpi",c.func(v_parseRy6601Dpi_44,false,None,&[]));
c.define("m_gearhub_ry6601","encodeRy6601SetReportRate",c.func(v_encodeRy6601SetReportRate_51,false,None,&[]));
c.define("m_gearhub_ry6601","encodeRy6601SetDebounce",c.func(v_encodeRy6601SetDebounce_56,false,None,&[]));
c.define("m_gearhub_ry6601","encodeRy6601SetSleep24g",c.func(v_encodeRy6601SetSleep24g_64,false,None,&[]));
c.define("m_gearhub_ry6601","encodeRy6601SetSleepBt",c.func(v_encodeRy6601SetSleepBt_66,false,None,&[]));
c.define("m_gearhub_ry6601","encodeRy6601SetAngleSnapping",c.func(v_encodeRy6601SetAngleSnapping_68,false,None,&[]));
c.define("m_gearhub_ry6601","encodeRy6601SetRippleControl",c.func(v_encodeRy6601SetRippleControl_70,false,None,&[]));
c.define("m_gearhub_ry6601","encodeRy6601SetDpi",c.func(v_encodeRy6601SetDpi_72,false,None,&[]));
c.define("m_gearhub_ry6601","encodeRy6601SetKey",c.func(v_encodeRy6601SetKey_80,false,None,&[]));
c.define("m_gearhub_ry6601","RY6601_CMD",c.literal("{\"GET_FIRMWARE\":128,\"GET_ALL_KEYS\":129,\"GET_DEBOUNCE\":132,\"GET_SCROLL_UP_TIME\":133,\"GET_USB_VERSION\":143,\"GET_DPI\":144,\"GET_ALL_PARAMS\":159,\"SET_KEY\":0,\"SET_DEBOUNCE\":4,\"SET_SLEEP_24G\":6,\"SET_SLEEP_BT\":7,\"SET_REPORT_RATE\":8,\"SET_DPI\":16,\"SET_LINE_REPAIR\":18,\"SET_WAVE_REPAIR\":19}")?);
c.define("m_gearhub_ry6601","RY6601_PARAM",c.obj(&[(S("PROFILE"),D(8.0)),
(S("DEBOUNCE"),D(9.0)),
(S("SCROLL_UP_TIME"),D(10.0)),
(S("SLEEP_24G"),D(11.0)),
(S("SLEEP_BT"),D(13.0)),
(S("REPORT_RATE"),D(15.0)),
(S("SILENT_HEIGHT"),D(16.0)),
(S("LINE_REPAIR"),D(17.0)),
(S("WAVE_REPAIR"),D(18.0)),
(S("MOTION_SYNC"),D(19.0)),
(S("PROFILE_RATES"),D(20.0))]));
c.define("m_gearhub_ry6601","RY6601_DEBOUNCE_MIN_MS",D(1.0));
c.define("m_gearhub_ry6601","RY6601_DEBOUNCE_MAX_MS",D(10.0));
c.define("m_gearhub_ry6601","RY6601_SLEEP_OPTIONS",c.list(&[D(0.0),D(15.0),D(30.0),D(60.0),D(300.0),D(600.0),D(1800.0)]));
c.define("m_gearhub_ry6601","RY6601_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_gearhub_ry6601","RY6601_KEY_SLOT_COUNT",D(16.0));
c.define("m_gearhub_ry6601","RY6601_BUTTON_ACTIONS",c.list(&[c.list(&[S("Left Click"),c.list(&[D(1.0),D(0.0),D(240.0),D(0.0)])]),c.list(&[S("Right Click"),c.list(&[D(1.0),D(0.0),D(241.0),D(0.0)])]),c.list(&[S("Middle Click"),c.list(&[D(1.0),D(0.0),D(242.0),D(0.0)])]),c.list(&[S("Back"),c.list(&[D(1.0),D(0.0),D(243.0),D(0.0)])]),c.list(&[S("Forward"),c.list(&[D(1.0),D(0.0),D(244.0),D(0.0)])]),c.list(&[S("DPI Loop"),c.list(&[D(20.0),D(0.0),D(0.0),D(0.0)])]),c.list(&[S("DPI +"),c.list(&[D(20.0),D(0.0),D(1.0),D(0.0)])]),c.list(&[S("Disabled"),c.list(&[D(0.0),D(0.0),D(0.0),D(0.0)])])]));
c.define("m_gearhub_ry6601","DEFAULT_RY6601_BUTTONS",c.list(&[c.obj(&[(S("name"),S("Left")),
(S("slot"),D(0.0))]),c.obj(&[(S("name"),S("Right")),
(S("slot"),D(1.0))]),c.obj(&[(S("name"),S("Middle")),
(S("slot"),D(2.0))]),c.obj(&[(S("name"),S("Back")),
(S("slot"),D(3.0))]),c.obj(&[(S("name"),S("Forward")),
(S("slot"),D(4.0))]),c.obj(&[(S("name"),S("DPI")),
(S("slot"),D(5.0))])]));
c.define("m_gearhub_ry6601","XINMENG_M3_PROFILE",c.obj(&[(S("deviceId"),D(3854.0)),
(S("brand"),S("XINMENG")),
(S("model"),S("M3")),
(S("sensor"),S("PixArt PAW3311")),
(S("verified"),B(true)),
(S("maxPollingHz"),D(1000.0)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(24000.0)),
(S("dpiStep"),D(50.0)),
(S("debounceMinMs"),c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_DEBOUNCE_MIN_MS")?),
(S("debounceMaxMs"),c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_DEBOUNCE_MAX_MS")?),
(S("supportsLiftOff"),B(false)),
(S("supportsMotionSync"),B(false)),
(S("buttons"),c.list(&[c.obj(&[(S("name"),S("Left")),
(S("slot"),D(0.0))]),c.obj(&[(S("name"),S("Right")),
(S("slot"),D(1.0))]),c.obj(&[(S("name"),S("Middle")),
(S("slot"),D(2.0))]),c.obj(&[(S("name"),S("Back")),
(S("slot"),D(4.0))]),c.obj(&[(S("name"),S("Forward")),
(S("slot"),D(3.0))]),c.obj(&[(S("name"),S("DPI")),
(S("slot"),D(5.0))])])),
(S("dpiStageCountIsCapacity"),B(true)),
(S("batteryPercentageOnly"),B(true))]));
c.define("m_gearhub_ry6601","RY6601_DEVICE_PROFILES",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"XINMENG_M3_PROFILE")?,S("deviceId"))?,c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"XINMENG_M3_PROFILE")?])])])?);
c.define("m_gearhub_ry6601","RY6601_FALLBACK_PROFILE",c.obj(&[(S("deviceId"),D(0.0)),
(S("brand"),S("GearHub")),
(S("model"),S("RY6601 mouse")),
(S("sensor"),S("PixArt (RY6601)")),
(S("verified"),B(false)),
(S("maxPollingHz"),D(1000.0)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(24000.0)),
(S("dpiStep"),D(50.0)),
(S("debounceMinMs"),c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_DEBOUNCE_MIN_MS")?),
(S("debounceMaxMs"),c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_DEBOUNCE_MAX_MS")?),
(S("supportsLiftOff"),B(false)),
(S("supportsMotionSync"),B(false)),
(S("buttons"),c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"DEFAULT_RY6601_BUTTONS")?),
(S("dpiStageCountIsCapacity"),B(true)),
(S("batteryPercentageOnly"),B(true))]));
Ok(U)
}
// callback @ 83
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_2=caps[0];
let v_b_8=Cell::new(U);
let v_i_9=Cell::new(U);
store(&v_b_8,arg(args,0));
store(&v_i_9,arg(args,1));
Ok(B(c.eq(v_b_8.get(),c.get(c.val(v_bytes_2),v_i_9.get())?)))
}
// decodeRy6601ButtonAction @ 79
fn v_decodeRy6601ButtonAction_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_2=c.slot(U);
c.assign(v_bytes_2,arg(args,0));
{

if c.truth(B(c.cmp(c.get(c.val(v_bytes_2),S("length"))?,D(4.0))<0.0)){return Ok(S("Custom"));}
{'v_loop_3: for elem in c.items(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_BUTTON_ACTIONS")?)?{c.step()?;let v_label_4=Cell::new(U);
let v_value_5=Cell::new(U);let v_v_6=elem;store(&v_label_4,c.get(v_v_6,D(0.0))?);store(&v_value_5,c.get(v_v_6,D(1.0))?);'v_loop_3_next: {{

if c.truth(c.method(v_value_5.get(),S("every"),&[c.func(v_callback_7,false,Some(this),&[v_bytes_2])])?){return Ok(v_label_4.get());}
}}}}
return Ok(S("Custom"));
}
Ok(U)
}
// callback @ 89
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_11=caps[0];
let v_l_14=Cell::new(U);
let v_v_15=arg(args,0);store(&v_l_14,c.get(v_v_15,D(0.0))?);
Ok(B(c.eq(v_l_14.get(),c.val(v_label_11))))
}
// encodeRy6601ButtonAction @ 88
fn v_encodeRy6601ButtonAction_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_11=c.slot(U);
c.assign(v_label_11,arg(args,0));
{

return Ok({let left='v_opt_12: {c.get({let optional=c.method(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_13,false,Some(this),&[v_label_11])])?;if optional.nil(){break 'v_opt_12 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// ry6601ProfileFor @ 153
fn v_ry6601ProfileFor_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_deviceId_17=Cell::new(U);
store(&v_deviceId_17,arg(args,0));
{

return Ok({let left={let left=B(!c.loose(v_deviceId_17.get(),Null));if c.truth(left){c.method(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_DEVICE_PROFILES")?,S("get"),&[v_deviceId_17.get()])?}else{left}};if !c.truth(left){Null}else{left}});
}
Ok(U)
}
// encodeRy6601Command @ 157
fn v_encodeRy6601Command_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_19=Cell::new(U);
store(&v_bytes_19,arg(args,0));
{
let v_out_20=Cell::new(U);
let v_sum_21=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_bytes_19.get(),S("length"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?)>0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 command exceeds "),c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?,S(" bytes.")])])?);
}}
store(&v_out_20,c.new_(c.global("Uint8Array"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?])?);
let _=c.method(v_out_20.get(),S("set"),&[v_bytes_19.get()])?;
store(&v_sum_21,D(0.0));
{let v_i_23=Cell::new(U);store(&v_i_23,D(0.0));'v_loop_22: while c.truth(B(c.cmp(v_i_23.get(),D(7.0))<0.0)){c.step()?;'v_loop_22_next: {let _={store(&v_sum_21,D((c.int(c.add(v_sum_21.get(),c.get(v_out_20.get(),v_i_23.get())?))&c.int(D(255.0)))as f64))};}let _={let old=v_i_23.get();let new=c.add(old,D(1.0));store(&v_i_23,new);old};}}
let _={let obj=v_out_20.get();let key=D(7.0);c.set(obj,key,D((c.int(D(c.num(D(255.0))-c.num(v_sum_21.get())))&c.int(D(255.0)))as f64))?};
return Ok(v_out_20.get());
}
Ok(U)
}
// callback @ 177
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_28=Cell::new(U);
store(&v_byte_28,arg(args,0));
Ok(B(c.eq(v_byte_28.get(),D(0.0))))
}
// isRy6601Unanswered @ 174
fn v_isRy6601Unanswered_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_25=Cell::new(U);
let v_request_26=Cell::new(U);
store(&v_reply_25,arg(args,0));
store(&v_request_26,arg(args,1));
{

if c.truth(B(c.cmp(c.get(v_reply_25.get(),S("length"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?)<0.0)){return Ok(B(true));}
if c.truth(c.method(v_reply_25.get(),S("every"),&[c.func(v_callback_27,false,Some(this),&[])])?){return Ok(B(true));}
if c.truth(B(c.cmp(c.get(v_request_26.get(),S("length"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?)>=0.0)){{
let v_identical_29=Cell::new(U);
store(&v_identical_29,B(true));
{let v_i_31=Cell::new(U);store(&v_i_31,D(0.0));'v_loop_30: while c.truth(B(c.cmp(v_i_31.get(),c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?)<0.0)){c.step()?;'v_loop_30_next: {{

if c.truth(B(!c.eq(c.get(v_reply_25.get(),v_i_31.get())?,c.get(v_request_26.get(),v_i_31.get())?))){{

let _={store(&v_identical_29,B(false))};
break 'v_loop_30;
}}
}}let _={let old=v_i_31.get();let new=c.add(old,D(1.0));store(&v_i_31,new);old};}}
if c.truth(v_identical_29.get()){return Ok(B(true));}
}}
return Ok(B(false));
}
Ok(U)
}
// parseRy6601Identity @ 192
fn v_parseRy6601Identity_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_33=Cell::new(U);
store(&v_reply_33,arg(args,0));
{
let v_deviceId_34=Cell::new(U);
let v_usbVersion_35=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_reply_33.get(),S("length"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?)<0.0);if !c.truth(left){B(!c.eq(c.get(v_reply_33.get(),D(0.0))?,c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_CMD")?,S("GET_USB_VERSION"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Invalid RY6601 GET_USB_VERSION reply.")])?);
}}
store(&v_deviceId_34,D(((c.int(D((c.int(D((c.int(D((c.int(c.get(v_reply_33.get(),D(1.0))?)|c.int(D((c.int(c.get(v_reply_33.get(),D(2.0))?)<<(c.int(D(8.0))&31))as f64)))as f64))|c.int(D((c.int(c.get(v_reply_33.get(),D(3.0))?)<<(c.int(D(16.0))&31))as f64)))as f64))|c.int(D((c.int(c.get(v_reply_33.get(),D(4.0))?)<<(c.int(D(24.0))&31))as f64)))as f64))as u32)>>(c.int(D(0.0))&31))as f64));
store(&v_usbVersion_35,D((c.int(c.get(v_reply_33.get(),D(5.0))?)|c.int(D((c.int(c.get(v_reply_33.get(),D(6.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
return Ok(c.obj(&[(S("deviceId"),v_deviceId_34.get()),
(S("usbVersion"),v_usbVersion_35.get())]));
}
Ok(U)
}
// formatRy6601UsbVersion @ 200
fn v_formatRy6601UsbVersion_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_version_37=Cell::new(U);
store(&v_version_37,arg(args,0));
{

return Ok(c.concat(&[S("v"),D((c.int(D((c.int(v_version_37.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),S("."),c.method(c.call(c.global("String"),U,&[D((c.int(v_version_37.get())&c.int(D(255.0)))as f64)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));
}
Ok(U)
}
// parseRy6601AllParams @ 203
fn v_parseRy6601AllParams_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_39=Cell::new(U);
store(&v_reply_39,arg(args,0));
{
let v_reportRateCode_40=Cell::new(U);
let v_profileRateCodes_41=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_reply_39.get(),S("length"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?)<0.0);if !c.truth(left){B(!c.eq(c.get(v_reply_39.get(),D(0.0))?,c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_CMD")?,S("GET_ALL_PARAMS"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Invalid RY6601 GET_ALL_PARAMS reply.")])?);
}}
store(&v_reportRateCode_40,c.get(v_reply_39.get(),c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_PARAM")?,S("REPORT_RATE"))?)?);
store(&v_profileRateCodes_41,c.list(&[]));
{let v_i_43=Cell::new(U);store(&v_i_43,D(0.0));'v_loop_42: while c.truth(B(c.cmp(v_i_43.get(),D(8.0))<0.0)){c.step()?;'v_loop_42_next: {{

let _=c.method(v_profileRateCodes_41.get(),S("push"),&[c.get(v_reply_39.get(),c.add(c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_PARAM")?,S("PROFILE_RATES"))?,v_i_43.get()))?])?;
}}let _={let old=v_i_43.get();let new=c.add(old,D(1.0));store(&v_i_43,new);old};}}
return Ok(c.obj(&[(S("currentProfile"),c.get(v_reply_39.get(),c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_PARAM")?,S("PROFILE"))?)?),
(S("debounceMs"),c.get(v_reply_39.get(),c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_PARAM")?,S("DEBOUNCE"))?)?),
(S("scrollUpTime"),c.get(v_reply_39.get(),c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_PARAM")?,S("SCROLL_UP_TIME"))?)?),
(S("sleep24gSeconds"),D((c.int(c.get(v_reply_39.get(),c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_PARAM")?,S("SLEEP_24G"))?)?)|c.int(D((c.int(c.get(v_reply_39.get(),c.add(c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_PARAM")?,S("SLEEP_24G"))?,D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("sleepBtSeconds"),D((c.int(c.get(v_reply_39.get(),c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_PARAM")?,S("SLEEP_BT"))?)?)|c.int(D((c.int(c.get(v_reply_39.get(),c.add(c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_PARAM")?,S("SLEEP_BT"))?,D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("reportRateCode"),v_reportRateCode_40.get()),
(S("pollingRateHz"),{let left=c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"REPORT_RATE_DECODE")?,v_reportRateCode_40.get())?;if left.nil(){Null}else{left}}),
(S("silentHeight"),c.get(v_reply_39.get(),c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_PARAM")?,S("SILENT_HEIGHT"))?)?),
(S("angleSnapping"),B(c.eq(c.get(v_reply_39.get(),c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_PARAM")?,S("LINE_REPAIR"))?)?,D(1.0)))),
(S("rippleControl"),B(c.eq(c.get(v_reply_39.get(),c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_PARAM")?,S("WAVE_REPAIR"))?)?,D(1.0)))),
(S("motionSync"),B(c.eq(c.get(v_reply_39.get(),c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_PARAM")?,S("MOTION_SYNC"))?)?,D(1.0)))),
(S("profileRateCodes"),v_profileRateCodes_41.get())]));
}
Ok(U)
}
// parseRy6601Dpi @ 227
fn v_parseRy6601Dpi_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_45=Cell::new(U);
store(&v_reply_45,arg(args,0));
{
let v_count_46=Cell::new(U);
let v_activeIndex_47=Cell::new(U);
let v_stages_48=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_reply_45.get(),S("length"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?)<0.0);if !c.truth(left){B(!c.eq(c.get(v_reply_45.get(),D(0.0))?,c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_CMD")?,S("GET_DPI"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Invalid RY6601 GET_DPI reply.")])?);
}}
store(&v_count_46,c.method(c.global("Math"),S("min"),&[c.get(v_reply_45.get(),D(3.0))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_MAX_DPI_STAGES")?])?);
if c.truth(B(c.eq(v_count_46.get(),D(0.0)))){return Err(c.new_(c.global("Error"),&[S("RY6601 GET_DPI reported no DPI stages.")])?);}
store(&v_activeIndex_47,c.get(v_reply_45.get(),D(2.0))?);
store(&v_stages_48,c.list(&[]));
{let v_i_50=Cell::new(U);store(&v_i_50,D(0.0));'v_loop_49: while c.truth(B(c.cmp(v_i_50.get(),v_count_46.get())<0.0)){c.step()?;'v_loop_49_next: {{

let _=c.method(v_stages_48.get(),S("push"),&[c.obj(&[(S("x"),D((c.int(c.get(v_reply_45.get(),c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_X_OFFSET")?,D(c.num(v_i_50.get())*c.num(D(2.0)))))?)|c.int(D((c.int(c.get(v_reply_45.get(),c.add(c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_X_OFFSET")?,D(1.0)),D(c.num(v_i_50.get())*c.num(D(2.0)))))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("y"),D((c.int(c.get(v_reply_45.get(),c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_Y_OFFSET")?,D(c.num(v_i_50.get())*c.num(D(2.0)))))?)|c.int(D((c.int(c.get(v_reply_45.get(),c.add(c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_Y_OFFSET")?,D(1.0)),D(c.num(v_i_50.get())*c.num(D(2.0)))))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("rgb"),D((c.int(D((c.int(D((c.int(c.get(v_reply_45.get(),c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_RGB_OFFSET")?,D(c.num(v_i_50.get())*c.num(D(3.0)))))?)<<(c.int(D(16.0))&31))as f64))|c.int(D((c.int(c.get(v_reply_45.get(),c.add(c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_RGB_OFFSET")?,D(1.0)),D(c.num(v_i_50.get())*c.num(D(3.0)))))?)<<(c.int(D(8.0))&31))as f64)))as f64))|c.int(c.get(v_reply_45.get(),c.add(c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_RGB_OFFSET")?,D(2.0)),D(c.num(v_i_50.get())*c.num(D(3.0)))))?))as f64))])])?;
}}let _={let old=v_i_50.get();let new=c.add(old,D(1.0));store(&v_i_50,new);old};}}
return Ok(c.obj(&[(S("profile"),c.get(v_reply_45.get(),D(1.0))?),
(S("activeIndex"),v_activeIndex_47.get()),
(S("count"),v_count_46.get()),
(S("stages"),v_stages_48.get())]));
}
Ok(U)
}
// encodeRy6601SetReportRate @ 247
fn v_encodeRy6601SetReportRate_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_52=Cell::new(U);
let v_allowedRates_53=Cell::new(U);
store(&v_hz_52,arg(args,0));
let v_v_54=arg(args,1);store(&v_allowedRates_53,if v_v_54.undef(){c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_RATES")?}else{v_v_54});
{
let v_code_55=Cell::new(U);
store(&v_code_55,c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"REPORT_RATE_ENCODE")?,v_hz_52.get())?);
if c.truth({let left=B(c.eq(v_code_55.get(),U));if !c.truth(left){B(!c.truth(c.method(v_allowedRates_53.get(),S("includes"),&[v_hz_52.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported RY6601 polling rate "),v_hz_52.get(),S(" Hz. Supported: "),c.method(v_allowedRates_53.get(),S("join"),&[S(", ")])?,S("")])])?);
}}
return Ok(c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601Command")?,U,&[c.list(&[c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_CMD")?,S("SET_REPORT_RATE"))?,v_code_55.get()])])?);
}
Ok(U)
}
// encodeRy6601SetDebounce @ 254
fn v_encodeRy6601SetDebounce_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_57=Cell::new(U);
let v_minMs_58=Cell::new(U);
let v_maxMs_59=Cell::new(U);
store(&v_ms_57,arg(args,0));
let v_v_60=arg(args,1);store(&v_minMs_58,if v_v_60.undef(){c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_DEBOUNCE_MIN_MS")?}else{v_v_60});
let v_v_61=arg(args,2);store(&v_maxMs_59,if v_v_61.undef(){c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_DEBOUNCE_MAX_MS")?}else{v_v_61});
{
let v_lower_62=Cell::new(U);
let v_upper_63=Cell::new(U);
store(&v_lower_62,c.method(c.global("Math"),S("max"),&[D(0.0),v_minMs_58.get()])?);
store(&v_upper_63,c.method(c.global("Math"),S("min"),&[D(255.0),v_maxMs_59.get()])?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_ms_57.get()])?));if !c.truth(left){B(c.cmp(v_ms_57.get(),v_lower_62.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_ms_57.get(),v_upper_63.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 debounce must be an integer between "),v_lower_62.get(),S(" and "),v_upper_63.get(),S(" ms.")])])?);
}}
return Ok(c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601Command")?,U,&[c.list(&[c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_CMD")?,S("SET_DEBOUNCE"))?,v_ms_57.get()])])?);
}
Ok(U)
}
// encodeRy6601SetSleep24g @ 262
fn v_encodeRy6601SetSleep24g_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_65=Cell::new(U);
store(&v_seconds_65,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_seconds_65.get()])?));if !c.truth(left){B(c.cmp(v_seconds_65.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_seconds_65.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("RY6601 2.4 GHz sleep timeout must be an integer between 0 and 65535 seconds.")])?);
}}
return Ok(c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601Command")?,U,&[c.list(&[c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_CMD")?,S("SET_SLEEP_24G"))?,D((c.int(v_seconds_65.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_seconds_65.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
// encodeRy6601SetSleepBt @ 268
fn v_encodeRy6601SetSleepBt_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_67=Cell::new(U);
store(&v_seconds_67,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_seconds_67.get()])?));if !c.truth(left){B(c.cmp(v_seconds_67.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_seconds_67.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("RY6601 Bluetooth sleep timeout must be an integer between 0 and 65535 seconds.")])?);
}}
return Ok(c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601Command")?,U,&[c.list(&[c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_CMD")?,S("SET_SLEEP_BT"))?,D((c.int(v_seconds_67.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_seconds_67.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
// encodeRy6601SetAngleSnapping @ 274
fn v_encodeRy6601SetAngleSnapping_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_69=Cell::new(U);
store(&v_enabled_69,arg(args,0));
{

return Ok(c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601Command")?,U,&[c.list(&[c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_CMD")?,S("SET_LINE_REPAIR"))?,{if c.truth(v_enabled_69.get()){D(1.0)}else{D(0.0)}}])])?);
}
Ok(U)
}
// encodeRy6601SetRippleControl @ 277
fn v_encodeRy6601SetRippleControl_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_71=Cell::new(U);
store(&v_enabled_71,arg(args,0));
{

return Ok(c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601Command")?,U,&[c.list(&[c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_CMD")?,S("SET_WAVE_REPAIR"))?,{if c.truth(v_enabled_71.get()){D(1.0)}else{D(0.0)}}])])?);
}
Ok(U)
}
// callback @ 295
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_raw_76=caps[0];
let v_stage_78=Cell::new(U);
let v_i_79=Cell::new(U);
store(&v_stage_78,arg(args,0));
store(&v_i_79,arg(args,1));
{

if c.truth({let left={let left={let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_stage_78.get(),S("x"))?])?));if !c.truth(left){B(c.cmp(c.get(v_stage_78.get(),S("x"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_stage_78.get(),S("x"))?,D(65535.0))>0.0)}else{left}};if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_stage_78.get(),S("y"))?])?))}else{left}};if !c.truth(left){B(c.cmp(c.get(v_stage_78.get(),S("y"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_stage_78.get(),S("y"))?,D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 DPI stage "),v_i_79.get(),S(" has out-of-range resolution.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_stage_78.get(),S("rgb"))?])?));if !c.truth(left){B(c.cmp(c.get(v_stage_78.get(),S("rgb"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_stage_78.get(),S("rgb"))?,D(16777215.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 DPI stage "),v_i_79.get(),S(" has out-of-range RGB color.")])])?);
}}
let _={let obj=c.val(v_raw_76);let key=c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_X_OFFSET")?,D(c.num(v_i_79.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(c.get(v_stage_78.get(),S("x"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_raw_76);let key=c.add(c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_X_OFFSET")?,D(1.0)),D(c.num(v_i_79.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(D((c.int(c.get(v_stage_78.get(),S("x"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_raw_76);let key=c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_Y_OFFSET")?,D(c.num(v_i_79.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(c.get(v_stage_78.get(),S("y"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_raw_76);let key=c.add(c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_Y_OFFSET")?,D(1.0)),D(c.num(v_i_79.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(D((c.int(c.get(v_stage_78.get(),S("y"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_raw_76);let key=c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_RGB_OFFSET")?,D(c.num(v_i_79.get())*c.num(D(3.0))));c.set(obj,key,D((c.int(D((c.int(c.get(v_stage_78.get(),S("rgb"))?)>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_raw_76);let key=c.add(c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_RGB_OFFSET")?,D(1.0)),D(c.num(v_i_79.get())*c.num(D(3.0))));c.set(obj,key,D((c.int(D((c.int(c.get(v_stage_78.get(),S("rgb"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_raw_76);let key=c.add(c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_RGB_OFFSET")?,D(2.0)),D(c.num(v_i_79.get())*c.num(D(3.0))));c.set(obj,key,D((c.int(c.get(v_stage_78.get(),S("rgb"))?)&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// encodeRy6601SetDpi @ 280
fn v_encodeRy6601SetDpi_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_73=Cell::new(U);
let v_activeIndex_74=Cell::new(U);
let v_stages_75=Cell::new(U);
store(&v_profile_73,arg(args,0));
store(&v_activeIndex_74,arg(args,1));
store(&v_stages_75,arg(args,2));
{
let v_raw_76=c.slot(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_73.get()])?));if !c.truth(left){B(c.cmp(v_profile_73.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_73.get(),D(7.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("RY6601 profile index must be an integer between 0 and 7.")])?);
}}
if c.truth({let left=B(c.eq(c.get(v_stages_75.get(),S("length"))?,D(0.0)));if !c.truth(left){B(c.cmp(c.get(v_stages_75.get(),S("length"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_MAX_DPI_STAGES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 DPI table must contain 1.."),c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_MAX_DPI_STAGES")?,S(" stages.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_activeIndex_74.get()])?));if !c.truth(left){B(c.cmp(v_activeIndex_74.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_activeIndex_74.get(),c.get(v_stages_75.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("RY6601 active DPI stage index is out of range.")])?);
}}
c.assign(v_raw_76,c.method(c.new_(c.global("Array"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?])?,S("fill"),&[D(0.0)])?);
let _={let obj=c.val(v_raw_76);let key=D(0.0);c.set(obj,key,c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_CMD")?,S("SET_DPI"))?)?};
let _={let obj=c.val(v_raw_76);let key=D(1.0);c.set(obj,key,v_profile_73.get())?};
let _={let obj=c.val(v_raw_76);let key=D(2.0);c.set(obj,key,v_activeIndex_74.get())?};
let _={let obj=c.val(v_raw_76);let key=D(3.0);c.set(obj,key,c.get(v_stages_75.get(),S("length"))?)?};
let _=c.method(v_stages_75.get(),S("forEach"),&[c.func(v_callback_77,false,Some(this),&[v_raw_76])])?;
return Ok(c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601Command")?,U,&[c.val(v_raw_76)])?);
}
Ok(U)
}
// encodeRy6601SetKey @ 313
fn v_encodeRy6601SetKey_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_81=Cell::new(U);
let v_action_82=Cell::new(U);
store(&v_slot_81,arg(args,0));
store(&v_action_82,arg(args,1));
{
let v_raw_83=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_slot_81.get()])?));if !c.truth(left){B(c.cmp(v_slot_81.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_slot_81.get(),c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_KEY_SLOT_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 button slot must be an integer between 0 and "),D(c.num(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_KEY_SLOT_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
store(&v_raw_83,c.method(c.new_(c.global("Array"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?])?,S("fill"),&[D(0.0)])?);
let _={let obj=v_raw_83.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_CMD")?,S("SET_KEY"))?)?};
let _={let obj=v_raw_83.get();let key=D(1.0);c.set(obj,key,v_slot_81.get())?};
let _={let obj=v_raw_83.get();let key=D(8.0);c.set(obj,key,D((c.int(c.get(v_action_82.get(),D(0.0))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_raw_83.get();let key=D(9.0);c.set(obj,key,D((c.int(c.get(v_action_82.get(),D(1.0))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_raw_83.get();let key=D(10.0);c.set(obj,key,D((c.int(c.get(v_action_82.get(),D(2.0))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_raw_83.get();let key=D(11.0);c.set(obj,key,D((c.int(c.get(v_action_82.get(),D(3.0))?)&c.int(D(255.0)))as f64))?};
return Ok(c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601Command")?,U,&[v_raw_83.get()])?);
}
Ok(U)
}
