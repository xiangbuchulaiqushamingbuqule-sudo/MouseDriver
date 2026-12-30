// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// lamzu/magnetic.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_lamzu_magnetic","magneticDecodeFault",c.func(v_magneticDecodeFault_1,false,None,&[]));
c.define("m_lamzu_magnetic","magneticDecodeSwitchTypes",c.func(v_magneticDecodeSwitchTypes_3,false,None,&[]));
c.define("m_lamzu_magnetic","magneticDecodeTravel",c.func(v_magneticDecodeTravel_5,false,None,&[]));
c.define("m_lamzu_magnetic","magneticDecodeRapidTrigger",c.func(v_magneticDecodeRapidTrigger_7,false,None,&[]));
c.define("m_lamzu_magnetic","magneticDecodeEid",c.func(v_magneticDecodeEid_9,false,None,&[]));
c.define("m_lamzu_magnetic","magneticDecodeCalibration",c.func(v_magneticDecodeCalibration_14,false,None,&[]));
c.define("m_lamzu_magnetic","magneticCalibrationPrompt",c.func(v_magneticCalibrationPrompt_16,false,None,&[]));
c.define("m_lamzu_magnetic","MAGNETIC_PAGE",c.obj(&[(S("device"),D(0.0)),
(S("magnetic"),D(3.0))]));
c.define("m_lamzu_magnetic","MAGNETIC_SWITCH",c.obj(&[(S("optical"),D(2.0)),
(S("magnetic"),D(3.0))]));
c.define("m_lamzu_magnetic","MAGNETIC_TRAVEL_MAX",D(10.0));
c.define("m_lamzu_magnetic","MAGNETIC_RAPID_TRIGGER_MAX_MS",D(15.0));
c.define("m_lamzu_magnetic","MAGNETIC_RELEASE_FOLLOWS",D(9.0));
c.define("m_lamzu_magnetic","MOUSE",D(2.0));
c.define("m_lamzu_magnetic","magneticRead",c.obj(&[(S("fault"),c.obj(&[(S("target"),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MOUSE")?),
(S("page"),c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_PAGE")?,S("magnetic"))?),
(S("command"),D(134.0)),
(S("length"),D(6.0)),
(S("args"),c.list(&[]))])),
(S("switchTypes"),c.obj(&[(S("target"),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MOUSE")?),
(S("page"),c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_PAGE")?,S("device"))?),
(S("command"),D(149.0)),
(S("length"),D(8.0)),
(S("args"),c.list(&[]))])),
(S("eid"),c.obj(&[(S("target"),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MOUSE")?),
(S("page"),c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_PAGE")?,S("device"))?),
(S("command"),D(130.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[]))])),
(S("travel"),c.func(v_callback_24,false,Some(this),&[])),
(S("rapidTrigger"),c.func(v_callback_27,false,Some(this),&[]))]));
c.define("m_lamzu_magnetic","magneticWrite",c.obj(&[(S("switchTypes"),c.func(v_callback_30,false,Some(this),&[])),
(S("travel"),c.func(v_callback_34,false,Some(this),&[])),
(S("rapidTrigger"),c.func(v_callback_39,false,Some(this),&[])),
(S("calibration"),c.func(v_callback_43,false,Some(this),&[]))]));
c.define("m_lamzu_magnetic","MAGNETIC_CALIBRATION_STATE",c.obj(&[(S("success"),D(7.0)),
(S("failed"),D(8.0)),
(S("cancelled"),D(9.0))]));
c.define("m_lamzu_magnetic","MAGNETIC_CALIBRATION_STEPS",c.literal("{\"1\":\"Release the left and right buttons completely\",\"2\":\"Press and hold the left button fully\",\"3\":\"Release the left button\",\"4\":\"Press and hold the right button fully\",\"5\":\"Release the right button\",\"6\":\"Verifying and saving...\",\"7\":\"Calibration Successful\",\"8\":\"Calibration Failed\",\"9\":\"Calibration Cancelled\",\"10\":\"Press and hold both buttons fully\",\"11\":\"Release both buttons; either can be released first\"}")?);
c.define("m_lamzu_magnetic","MAGNETIC_CALIBRATION_ERRORS",c.literal("{\"2\":\"Calibration timed out. Fully press and release as prompted, then recalibrate.\",\"3\":\"Abnormal button travel. Fully press and release, then recalibrate.\",\"4\":\"Unstable calibration data. Keep the mouse still and operate the buttons smoothly, then recalibrate.\",\"8\":\"Calibration canceled. Previous settings restored.\",\"9\":\"Mouse is asleep. Move it to wake it, then recalibrate.\",\"10\":\"USB connection changed during calibration. Keep the connection unchanged, then recalibrate.\",\"11\":\"Another magnetic switch calibration is in progress. Try again later.\",\"12\":\"Magnetic switch signal unavailable. Check the battery and connection, then recalibrate.\",\"13\":\"Failed to save calibration. Previous settings restored. Please recalibrate.\",\"14\":\"Button not fully released or release positions inconsistent. Fully release both buttons, then recalibrate.\"}")?);
Ok(U)
}
// magneticDecodeFault @ 22
fn v_magneticDecodeFault_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_2=Cell::new(U);
store(&v_payload_2,arg(args,0));
{

return Ok(c.obj(&[(S("calibrated"),B(c.eq({let left=c.get(v_payload_2.get(),D(4.0))?;if left.nil(){D(1.0)}else{left}},D(0.0)))),
(S("needsRecalibration"),B(c.eq(c.get(v_payload_2.get(),D(5.0))?,D(64.0))))]));
}
Ok(U)
}
// magneticDecodeSwitchTypes @ 25
fn v_magneticDecodeSwitchTypes_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_4=Cell::new(U);
store(&v_payload_4,arg(args,0));
{

return Ok(c.list(&[{let left=c.get(v_payload_4.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_payload_4.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}}]));
}
Ok(U)
}
// magneticDecodeTravel @ 28
fn v_magneticDecodeTravel_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_6=Cell::new(U);
store(&v_payload_6,arg(args,0));
{

return Ok(c.obj(&[(S("press"),{let left=c.get(v_payload_6.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}}),
(S("release"),{let left=c.get(v_payload_6.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})]));
}
Ok(U)
}
// magneticDecodeRapidTrigger @ 31
fn v_magneticDecodeRapidTrigger_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_8=Cell::new(U);
store(&v_payload_8,arg(args,0));
{

return Ok({let left=c.get(v_payload_8.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}});
}
Ok(U)
}
// magneticDecodeEid @ 35
fn v_magneticDecodeEid_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_10=Cell::new(U);
store(&v_payload_10,arg(args,0));
{
let v_low_11=Cell::new(U);
let v_high_12=Cell::new(U);
let v_value_13=Cell::new(U);
store(&v_low_11,{let left=c.get(v_payload_10.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_high_12,{let left=c.get(v_payload_10.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_value_13,{if c.truth({let left=B(c.eq(v_high_12.get(),D(0.0)));if !c.truth(left){B(c.eq(v_high_12.get(),D(255.0)))}else{left}}){v_low_11.get()}else{c.add(v_high_12.get(),D((c.int(v_low_11.get())<<(c.int(D(8.0))&31))as f64))}});
return Ok({if c.truth(B(c.eq(v_value_13.get(),D(255.0)))){D(0.0)}else{v_value_13.get()}});
}
Ok(U)
}
// magneticDecodeCalibration @ 41
fn v_magneticDecodeCalibration_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_15=Cell::new(U);
store(&v_payload_15,arg(args,0));
{

return Ok(c.obj(&[(S("state"),{let left=c.get(v_payload_15.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}),
(S("code"),{let left=c.get(v_payload_15.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}}),
(S("twoButtons"),B(c.eq(c.get(v_payload_15.get(),D(21.0))?,D(7.0)))),
(S("mask"),{let left=c.get(v_payload_15.get(),D(19.0))?;if left.nil(){D(0.0)}else{left}}),
(S("left"),{let left=c.get(v_payload_15.get(),D(24.0))?;if left.nil(){D(0.0)}else{left}}),
(S("right"),{let left=c.get(v_payload_15.get(),D(25.0))?;if left.nil(){D(0.0)}else{left}}),
(S("progress"),{let left=c.get(v_payload_15.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}})]));
}
Ok(U)
}
// callback @ 82
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mask_17=caps[0];
let v_press_22=Cell::new(U);
let v_release_23=Cell::new(U);
store(&v_press_22,arg(args,0));
store(&v_release_23,arg(args,1));
Ok({if c.truth(D((c.int(c.val(v_mask_17))&c.int(v_press_22.get()))as f64)){S("Press and hold fully")}else{{if c.truth(D((c.int(c.val(v_mask_17))&c.int(v_release_23.get()))as f64)){S("Release")}else{{if c.truth(D((c.int(c.val(v_mask_17))&c.int(D(16.0)))as f64)){S("Keep steady")}else{S("")}}}}}})
}
// magneticCalibrationPrompt @ 79
fn v_magneticCalibrationPrompt_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mask_17=c.slot(U);
c.assign(v_mask_17,arg(args,0));
{
let v_side_18=Cell::new(U);
let v_left_19=Cell::new(U);
let v_right_20=Cell::new(U);
if c.truth(B(!c.truth(c.val(v_mask_17)))){return Ok(Null);}
store(&v_side_18,c.func(v_callback_21,false,Some(this),&[v_mask_17]));
store(&v_left_19,c.call(v_side_18.get(),U,&[D(4.0),D(1.0)])?);
store(&v_right_20,c.call(v_side_18.get(),U,&[D(8.0),D(2.0)])?);
return Ok({let left=c.method(c.method(c.list(&[{let left=v_left_19.get();if c.truth(left){c.concat(&[S("Left: "),v_left_19.get(),S("")])}else{left}},{let left=v_right_20.get();if c.truth(left){c.concat(&[S("Right: "),v_right_20.get(),S("")])}else{left}}]),S("filter"),&[c.global("Boolean")])?,S("join"),&[S("\n")])?;if !c.truth(left){Null}else{left}});
}
Ok(U)
}
// callback @ 12
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_25=Cell::new(U);
let v_key_26=Cell::new(U);
store(&v_profile_25,arg(args,0));
store(&v_key_26,arg(args,1));
Ok(c.obj(&[(S("target"),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MOUSE")?),
(S("page"),c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_PAGE")?,S("magnetic"))?),
(S("command"),D(133.0)),
(S("length"),D(4.0)),
(S("args"),c.list(&[v_profile_25.get(),v_key_26.get()]))]))
}
// callback @ 13
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_28=Cell::new(U);
let v_key_29=Cell::new(U);
store(&v_profile_28,arg(args,0));
store(&v_key_29,arg(args,1));
Ok(c.obj(&[(S("target"),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MOUSE")?),
(S("page"),c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_PAGE")?,S("device"))?),
(S("command"),D(152.0)),
(S("length"),D(3.0)),
(S("args"),c.list(&[v_profile_28.get(),v_key_29.get()]))]))
}
// callback @ 16
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_eid_31=Cell::new(U);
let v_left_32=Cell::new(U);
let v_right_33=Cell::new(U);
store(&v_eid_31,arg(args,0));
store(&v_left_32,arg(args,1));
store(&v_right_33,arg(args,2));
Ok(c.obj(&[(S("target"),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MOUSE")?),
(S("page"),c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_PAGE")?,S("device"))?),
(S("command"),D(21.0)),
(S("length"),D(8.0)),
(S("args"),c.list(&[D((c.int(v_eid_31.get())&c.int(D(255.0)))as f64),v_left_32.get(),v_right_33.get()]))]))
}
// callback @ 17
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_35=Cell::new(U);
let v_key_36=Cell::new(U);
let v_press_37=Cell::new(U);
let v_release_38=Cell::new(U);
store(&v_profile_35,arg(args,0));
store(&v_key_36,arg(args,1));
store(&v_press_37,arg(args,2));
store(&v_release_38,arg(args,3));
Ok(c.obj(&[(S("target"),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MOUSE")?),
(S("page"),c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_PAGE")?,S("magnetic"))?),
(S("command"),D(5.0)),
(S("length"),D(4.0)),
(S("args"),c.list(&[v_profile_35.get(),v_key_36.get(),v_press_37.get(),v_release_38.get()]))]))
}
// callback @ 18
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_40=Cell::new(U);
let v_key_41=Cell::new(U);
let v_milliseconds_42=Cell::new(U);
store(&v_profile_40,arg(args,0));
store(&v_key_41,arg(args,1));
store(&v_milliseconds_42,arg(args,2));
Ok(c.obj(&[(S("target"),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MOUSE")?),
(S("page"),c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_PAGE")?,S("device"))?),
(S("command"),D(24.0)),
(S("length"),D(3.0)),
(S("args"),c.list(&[v_profile_40.get(),v_key_41.get(),v_milliseconds_42.get()]))]))
}
// callback @ 20
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_state_44=Cell::new(U);
store(&v_state_44,arg(args,0));
Ok(c.obj(&[(S("target"),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MOUSE")?),
(S("page"),c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_PAGE")?,S("magnetic"))?),
(S("command"),D(7.0)),
(S("length"),D(3.0)),
(S("args"),c.list(&[v_state_44.get()]))]))
}
