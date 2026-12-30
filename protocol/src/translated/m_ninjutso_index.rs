// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// ninjutso/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_ninjutso_index","ninjutsoBuildRequest",c.func(v_ninjutsoBuildRequest_1,false,None,&[]));
c.define("m_ninjutso_index","ninjutsoLegacyReply",c.func(v_ninjutsoLegacyReply_11,false,None,&[]));
c.define("m_ninjutso_index","ninjutsoResponseValue",c.func(v_ninjutsoResponseValue_17,false,None,&[]));
c.define("m_ninjutso_index","ninjutsoEncodePollingRate",c.func(v_ninjutsoEncodePollingRate_23,false,None,&[]));
c.define("m_ninjutso_index","ninjutsoDecodePollingRate",c.func(v_ninjutsoDecodePollingRate_26,false,None,&[]));
c.define("m_ninjutso_index","ninjutsoEncodeDpi",c.func(v_ninjutsoEncodeDpi_28,false,None,&[]));
c.define("m_ninjutso_index","ninjutsoDecodeDpi",c.func(v_ninjutsoDecodeDpi_34,false,None,&[]));
c.define("m_ninjutso_index","ninjutsoLegacyRequest",c.func(v_ninjutsoLegacyRequest_40,false,None,&[]));
c.define("m_ninjutso_index","ninjutsoLegacyEncodeDpi",c.func(v_ninjutsoLegacyEncodeDpi_46,false,None,&[]));
c.define("m_ninjutso_index","ninjutsoLegacyDecodeDpi",c.func(v_ninjutsoLegacyDecodeDpi_49,false,None,&[]));
c.define("m_ninjutso_index","NINJUTSO_LEGACY_VENDOR_ID",D(6421.0));
c.define("m_ninjutso_index","NINJUTSO_VENDOR_ID",D(2362.0));
c.define("m_ninjutso_index","NINJUTSO_LEGACY_MOUSE_PRODUCT_IDS",c.list(&[D(44561.0),D(44562.0),D(44563.0),D(44564.0),D(44565.0),D(44566.0)]));
c.define("m_ninjutso_index","NINJUTSO_LEGACY_RECEIVER_PRODUCT_IDS",c.list(&[D(44572.0),D(44684.0),D(44682.0)]));
c.define("m_ninjutso_index","NINJUTSO_MOUSE_PRODUCT_IDS",c.list(&[D(57376.0),D(57360.0),D(59905.0)]));
c.define("m_ninjutso_index","NINJUTSO_RECEIVER_PRODUCT_IDS",c.list(&[D(60161.0),D(60162.0)]));
c.define("m_ninjutso_index","NINJUTSO_DEVICES",c.new_(c.global("Map"),&[c.list(&{let mut v_v_52=Vec::new();v_v_52.extend(c.items(c.method(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_MOUSE_PRODUCT_IDS")?,S("map"),&[c.func(v_callback_53,false,Some(this),&[])])?)?);v_v_52.extend(c.items(c.method(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_RECEIVER_PRODUCT_IDS")?,S("map"),&[c.func(v_callback_55,false,Some(this),&[])])?)?);v_v_52.push(c.list(&[c.concat(&[S(""),c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_VENDOR_ID")?,S(":"),D(57360.0),S("")]),c.obj(&[(S("name"),S("Ninjutso Sora V3")),
(S("receiver"),B(false)),
(S("protocol"),S("current")),
(S("verified"),B(false))])]));v_v_52.push(c.list(&[c.concat(&[S(""),c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_VENDOR_ID")?,S(":"),D(60162.0),S("")]),c.obj(&[(S("name"),S("Ninjutso Sora V3 receiver")),
(S("receiver"),B(true)),
(S("protocol"),S("current")),
(S("verified"),B(false))])]));v_v_52.push(c.list(&[c.concat(&[S(""),c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_VENDOR_ID")?,S(":"),D(57376.0),S("")]),c.obj(&[(S("name"),S("Ninjutso TEN / TEN AIR")),
(S("receiver"),B(false)),
(S("protocol"),S("current")),
(S("verified"),B(false))])]));v_v_52.push(c.list(&[c.concat(&[S(""),c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_VENDOR_ID")?,S(":"),D(59905.0),S("")]),c.obj(&[(S("name"),S("Ninjutso TEN / TEN AIR")),
(S("receiver"),B(false)),
(S("protocol"),S("current")),
(S("verified"),B(false))])]));v_v_52.push(c.list(&[c.concat(&[S(""),c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_VENDOR_ID")?,S(":"),D(60161.0),S("")]),c.obj(&[(S("name"),S("Ninjutso TEN / TEN AIR receiver")),
(S("receiver"),B(true)),
(S("protocol"),S("current")),
(S("verified"),B(false))])]));v_v_52})])?);
c.define("m_ninjutso_index","NINJUTSO_LEGACY_REPORT_ID",D(5.0));
c.define("m_ninjutso_index","NINJUTSO_LEGACY_PAYLOAD_LENGTH",D(31.0));
c.define("m_ninjutso_index","NINJUTSO_REPORT_ID",D(6.0));
c.define("m_ninjutso_index","NINJUTSO_PAYLOAD_LENGTH",D(15.0));
c.define("m_ninjutso_index","NINJUTSO_CONTROL_REPORT_ID",D(3.0));
c.define("m_ninjutso_index","NINJUTSO_CONTROL_PAYLOAD_LENGTH",D(63.0));
c.define("m_ninjutso_index","NINJUTSO_COMMAND",c.literal("{\"batteryCharging\":17,\"batteryPercent\":18,\"online\":19,\"firmware\":21,\"profile\":16,\"activeDpiStage\":28,\"dpiStageCount\":30,\"dpi\":4,\"pollingRate\":6,\"liftOffDistance\":8,\"angleTuning\":10,\"motionSync\":14,\"systemMode\":12,\"hyperClick\":23,\"slamClick\":42,\"opticalEngine\":50,\"sleepMinutes\":25,\"lightingMode\":32,\"lightingColor\":34,\"lightingState\":38,\"lightingSpeed\":40,\"lightingBrightness\":48,\"pairedProductId\":167,\"setDpi\":3,\"setActiveDpiStage\":27,\"setDpiStageCount\":29,\"setPollingRate\":5,\"setLiftOffDistance\":7,\"setAngleTuning\":9,\"setMotionSync\":13,\"setSystemMode\":11,\"setHyperClick\":22,\"setSlamClick\":41,\"setOpticalEngine\":49,\"setSleepMinutes\":24,\"setLightingMode\":31,\"setLightingColor\":33,\"setLightingState\":37,\"setLightingSpeed\":39,\"setLightingBrightness\":47}")?);
c.define("m_ninjutso_index","NINJUTSO_POLLING_RATES",c.list(&[D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
Ok(U)
}
// callback @ 79
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_9=Cell::new(U);
store(&v_value_9,arg(args,0));
Ok({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_9.get()])?));if !c.truth(left){B(c.cmp(v_value_9.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_9.get(),D(255.0))>0.0)}else{left}})
}
// ninjutsoBuildRequest @ 74
fn v_ninjutsoBuildRequest_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_2=Cell::new(U);
let v_profile_3=Cell::new(U);
let v_args_4=Cell::new(U);
store(&v_command_2,arg(args,0));
let v_v_5=arg(args,1);store(&v_profile_3,if v_v_5.undef(){D(0.0)}else{v_v_5});
let v_v_6=arg(args,2);store(&v_args_4,if v_v_6.undef(){c.list(&[])}else{v_v_6});
{
let v_payload_7=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_command_2.get()])?));if !c.truth(left){B(c.cmp(v_command_2.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_command_2.get(),D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Ninjutso command must be one byte.")])?);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_3.get()])?));if !c.truth(left){B(c.cmp(v_profile_3.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_3.get(),D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Ninjutso profile must be one byte.")])?);}
if c.truth({let left=B(c.cmp(c.get(v_args_4.get(),S("length"))?,D(8.0))>0.0);if !c.truth(left){c.method(v_args_4.get(),S("some"),&[c.func(v_callback_8,false,Some(this),&[])])?}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Ninjutso command arguments must be at most eight bytes.")])?);
}}
store(&v_payload_7,c.new_(c.global("Uint8Array"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_PAYLOAD_LENGTH")?])?);
let _=c.method(v_payload_7.get(),S("set"),&[c.list(&{let mut v_v_10=Vec::new();v_v_10.push(v_command_2.get());v_v_10.push(D(0.0));v_v_10.push(D(0.0));v_v_10.push(D(1.0));v_v_10.push(D(0.0));v_v_10.push(c.get(v_args_4.get(),S("length"))?);v_v_10.push(v_profile_3.get());v_v_10.extend(c.items(v_args_4.get())?);v_v_10})])?;
return Ok(v_payload_7.get());
}
Ok(U)
}
// ninjutsoLegacyReply @ 93
fn v_ninjutsoLegacyReply_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_12=Cell::new(U);
let v_reportId_13=Cell::new(U);
let v_command_14=Cell::new(U);
store(&v_response_12,arg(args,0));
store(&v_reportId_13,arg(args,1));
store(&v_command_14,arg(args,2));
{
let v_bytes_15=Cell::new(U);
store(&v_bytes_15,{if c.truth(B(c.is_a(v_response_12.get(),c.global("Uint8Array")))){v_response_12.get()}else{c.new_(c.global("Uint8Array"),&[c.get(v_response_12.get(),S("buffer"))?,c.get(v_response_12.get(),S("byteOffset"))?,c.get(v_response_12.get(),S("byteLength"))?])?}});
return Ok({if c.truth({let left=B(!c.eq(c.get(v_bytes_15.get(),D(0.0))?,v_reportId_13.get()));if c.truth(left){B(c.eq(c.get(v_bytes_15.get(),D(0.0))?,v_command_14.get()))}else{left}}){c.method(c.global("Uint8Array"),S("from"),&[c.list(&{let mut v_v_16=Vec::new();v_v_16.push(v_reportId_13.get());v_v_16.extend(c.items(v_bytes_15.get())?);v_v_16})])?}else{v_bytes_15.get()}});
}
Ok(U)
}
// ninjutsoResponseValue @ 99
fn v_ninjutsoResponseValue_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_18=Cell::new(U);
let v_command_19=Cell::new(U);
store(&v_response_18,arg(args,0));
store(&v_command_19,arg(args,1));
{
let v_bytes_20=Cell::new(U);
let v_padded_21=Cell::new(U);
store(&v_bytes_20,{if c.truth(B(c.is_a(v_response_18.get(),c.global("Uint8Array")))){v_response_18.get()}else{c.new_(c.global("Uint8Array"),&[c.get(v_response_18.get(),S("buffer"))?,c.get(v_response_18.get(),S("byteOffset"))?,c.get(v_response_18.get(),S("byteLength"))?])?}});
store(&v_padded_21,{if c.truth({let left={let left=B(!c.eq(c.get(v_bytes_20.get(),D(1.0))?,v_command_19.get()));if c.truth(left){B(c.eq(c.get(v_bytes_20.get(),D(0.0))?,v_command_19.get()))}else{left}};if c.truth(left){B(!c.eq(c.get(v_bytes_20.get(),D(5.0))?,D(0.0)))}else{left}}){c.method(c.global("Uint8Array"),S("from"),&[c.list(&{let mut v_v_22=Vec::new();v_v_22.push(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_REPORT_ID")?);v_v_22.extend(c.items(v_bytes_20.get())?);v_v_22})])?}else{v_bytes_20.get()}});
if c.truth({let left=B(c.cmp(c.get(v_padded_21.get(),S("length"))?,D(9.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_padded_21.get(),D(1.0))?,v_command_19.get()))}else{left}}){return Ok(Null);}
return Ok(c.method(v_padded_21.get(),S("slice"),&[D(8.0)])?);
}
Ok(U)
}
// ninjutsoEncodePollingRate @ 110
fn v_ninjutsoEncodePollingRate_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_24=Cell::new(U);
store(&v_rate_24,arg(args,0));
{
let v_index_25=Cell::new(U);
store(&v_index_25,c.method(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_POLLING_RATES")?,S("indexOf"),&[v_rate_24.get()])?);
if c.truth(B(c.cmp(v_index_25.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[S("Ninjutso polling rate must be 1000, 2000, 4000, or 8000 Hz.")])?);}
return Ok(c.add(v_index_25.get(),D(1.0)));
}
Ok(U)
}
// ninjutsoDecodePollingRate @ 116
fn v_ninjutsoDecodePollingRate_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_27=Cell::new(U);
store(&v_code_27,arg(args,0));
{

return Ok({let left=c.get(c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_POLLING_RATES")?,D(c.num(v_code_27.get())-c.num(D(1.0))))?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// ninjutsoEncodeDpi @ 119
fn v_ninjutsoEncodeDpi_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_29=Cell::new(U);
let v_direct_30=Cell::new(U);
store(&v_dpi_29,arg(args,0));
store(&v_direct_30,arg(args,1));
{
let v_max_31=Cell::new(U);
let v_step_32=Cell::new(U);
let v_encoded_33=Cell::new(U);
store(&v_max_31,{if c.truth(v_direct_30.get()){D(45000.0)}else{D(30000.0)}});
store(&v_step_32,{if c.truth(v_direct_30.get()){D(1.0)}else{D(50.0)}});
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_29.get()])?));if !c.truth(left){B(c.cmp(v_dpi_29.get(),{if c.truth(v_direct_30.get()){D(1.0)}else{D(50.0)}})<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_29.get(),v_max_31.get())>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_29.get())%c.num(v_step_32.get())),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Ninjutso DPI must be "),{if c.truth(v_direct_30.get()){S("1–45,000")}else{S("50–30,000 in 50 DPI steps")}},S(".")])])?);
}}
store(&v_encoded_33,{if c.truth(v_direct_30.get()){v_dpi_29.get()}else{D(c.num(D(c.num(v_dpi_29.get())/c.num(D(50.0))))-c.num(D(1.0)))}});
return Ok(c.list(&[D((c.int(v_encoded_33.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_encoded_33.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D(0.0)]));
}
Ok(U)
}
// ninjutsoDecodeDpi @ 128
fn v_ninjutsoDecodeDpi_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_low_35=Cell::new(U);
let v_high_36=Cell::new(U);
let v_tenth_37=Cell::new(U);
let v_direct_38=Cell::new(U);
store(&v_low_35,arg(args,0));
store(&v_high_36,arg(args,1));
store(&v_tenth_37,arg(args,2));
store(&v_direct_38,arg(args,3));
{
let v_encoded_39=Cell::new(U);
store(&v_encoded_39,D((c.int(D((c.int(v_high_36.get())<<(c.int(D(8.0))&31))as f64))|c.int(v_low_35.get()))as f64));
return Ok({if c.truth(v_direct_38.get()){c.add(v_encoded_39.get(),D(c.num(v_tenth_37.get())/c.num(D(10.0))))}else{D(c.num(c.add(v_encoded_39.get(),D(1.0)))*c.num(D(50.0)))}});
}
Ok(U)
}
// ninjutsoLegacyRequest @ 132
fn v_ninjutsoLegacyRequest_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_41=Cell::new(U);
let v_profile_42=Cell::new(U);
let v_value_43=Cell::new(U);
store(&v_command_41,arg(args,0));
let v_v_44=arg(args,1);store(&v_profile_42,if v_v_44.undef(){D(0.0)}else{v_v_44});
store(&v_value_43,arg(args,2));
{
let v_payload_45=Cell::new(U);
store(&v_payload_45,c.new_(c.global("Uint8Array"),&[c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_PAYLOAD_LENGTH")?])?);
let _=c.method(v_payload_45.get(),S("set"),&[c.list(&[v_command_41.get(),D(0.0),D(0.0),D(1.0),D(0.0),v_profile_42.get(),D(22.0)])])?;
if c.truth(B(!c.eq(v_value_43.get(),U))){let _={let obj=v_payload_45.get();let key=D(8.0);c.set(obj,key,D((c.int(v_value_43.get())&c.int(D(255.0)))as f64))?};}
return Ok(v_payload_45.get());
}
Ok(U)
}
// ninjutsoLegacyEncodeDpi @ 139
fn v_ninjutsoLegacyEncodeDpi_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_47=Cell::new(U);
store(&v_dpi_47,arg(args,0));
{
let v_encoded_48=Cell::new(U);
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_47.get()])?));if !c.truth(left){B(c.cmp(v_dpi_47.get(),D(50.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_47.get(),D(30000.0))>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_47.get())%c.num(D(50.0))),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Sora V2 DPI must be 50–30,000 in 50 DPI steps.")])?);
}}
store(&v_encoded_48,D(c.num(D(c.num(v_dpi_47.get())/c.num(D(50.0))))-c.num(D(1.0))));
return Ok(c.list(&[D((c.int(v_encoded_48.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_encoded_48.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// ninjutsoLegacyDecodeDpi @ 146
fn v_ninjutsoLegacyDecodeDpi_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_low_50=Cell::new(U);
let v_high_51=Cell::new(U);
store(&v_low_50,arg(args,0));
store(&v_high_51,arg(args,1));
{

return Ok(c.add(D(c.num(D((c.int(D((c.int(D((c.int(v_high_51.get())&c.int(D(255.0)))as f64))<<(c.int(D(8.0))&31))as f64))|c.int(D((c.int(v_low_50.get())&c.int(D(255.0)))as f64)))as f64))*c.num(D(50.0))),D(50.0)));
}
Ok(U)
}
// callback @ 11
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_54=Cell::new(U);
store(&v_productId_54,arg(args,0));
Ok(c.list(&[c.concat(&[S(""),c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_VENDOR_ID")?,S(":"),v_productId_54.get(),S("")]),c.obj(&[(S("name"),S("Ninjutso Sora V2")),
(S("receiver"),B(false)),
(S("protocol"),S("legacy")),
(S("verified"),B(false))])]))
}
// callback @ 15
fn v_callback_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_56=Cell::new(U);
store(&v_productId_56,arg(args,0));
Ok(c.list(&[c.concat(&[S(""),c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_VENDOR_ID")?,S(":"),v_productId_56.get(),S("")]),c.obj(&[(S("name"),S("Ninjutso Sora V2 receiver")),
(S("receiver"),B(true)),
(S("protocol"),S("legacy")),
(S("verified"),B(false))])]))
}
