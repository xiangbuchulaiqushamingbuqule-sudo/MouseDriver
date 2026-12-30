// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// mchose/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_mchose_index","mchoseL7UltraFamilyIsProductId",c.func(v_mchoseL7UltraFamilyIsProductId_1,false,None,&[]));
c.define("m_mchose_index","mchoseDecodeMode",c.func(v_mchoseDecodeMode_3,false,None,&[]));
c.define("m_mchose_index","mchoseModeName",c.func(v_mchoseModeName_6,false,None,&[]));
c.define("m_mchose_index","mchoseModeNumber",c.func(v_mchoseModeNumber_8,false,None,&[]));
c.define("m_mchose_index","mchoseDecodeAngleTuning",c.func(v_mchoseDecodeAngleTuning_11,false,None,&[]));
c.define("m_mchose_index","mchoseEncodeAngleTuning",c.func(v_mchoseEncodeAngleTuning_14,false,None,&[]));
c.define("m_mchose_index","mchoseDecodeLiftOffIndex",c.func(v_mchoseDecodeLiftOffIndex_16,false,None,&[]));
c.define("m_mchose_index","mchoseDecodeProcessing",c.func(v_mchoseDecodeProcessing_18,false,None,&[]));
c.define("m_mchose_index","mchoseEncodePerformance",c.func(v_mchoseEncodePerformance_20,false,None,&[]));
c.define("m_mchose_index","mchoseEncodeLiftOff",c.func(v_mchoseEncodeLiftOff_26,false,None,&[]));
c.define("m_mchose_index","mchoseLiftOffLabels",c.func(v_mchoseLiftOffLabels_28,false,None,&[]));
c.define("m_mchose_index","mchoseEncodeSleep",c.func(v_mchoseEncodeSleep_30,false,None,&[]));
c.define("m_mchose_index","mchoseEncodeSetProfile",c.func(v_mchoseEncodeSetProfile_32,false,None,&[]));
c.define("m_mchose_index","mchoseEncodeCommand",c.func(v_mchoseEncodeCommand_34,false,None,&[]));
c.define("m_mchose_index","mchoseDecodeReply",c.func(v_mchoseDecodeReply_41,false,None,&[]));
c.define("m_mchose_index","mchoseDecodeIdentity",c.func(v_mchoseDecodeIdentity_46,false,None,&[]));
c.define("m_mchose_index","mchoseDecodeVersion",c.func(v_mchoseDecodeVersion_48,false,None,&[]));
c.define("m_mchose_index","mchoseDecodeBattery",c.func(v_mchoseDecodeBattery_52,false,None,&[]));
c.define("m_mchose_index","mchoseDecodeConfig",c.func(v_mchoseDecodeConfig_56,false,None,&[]));
c.define("m_mchose_index","mchosePackLinkByte",c.func(v_mchosePackLinkByte_68,false,None,&[]));
c.define("m_mchose_index","mchoseEncodeConfigWrite",c.func(v_mchoseEncodeConfigWrite_71,false,None,&[]));
c.define("m_mchose_index","mchoseEncodeDpiWrite",c.func(v_mchoseEncodeDpiWrite_81,false,None,&[]));
c.define("m_mchose_index","mchoseFindProduct",c.func(v_mchoseFindProduct_103,false,None,&[]));
c.define("m_mchose_index","mchosePollingRates",c.func(v_mchosePollingRates_118,false,None,&[]));
c.define("m_mchose_index","mchoseEncodeReadProfileName",c.func(v_mchoseEncodeReadProfileName_122,false,None,&[]));
c.define("m_mchose_index","mchoseDecodeProfileName",c.func(v_mchoseDecodeProfileName_124,false,None,&[]));
c.define("m_mchose_index","MCHOSE_VENDOR_ID",D(14391.0));
c.define("m_mchose_index","MCHOSE_REALTEK_VENDOR_ID",D(21075.0));
c.define("m_mchose_index","MCHOSE_A7_ULTRA_WIRED_PRODUCT_ID",D(17.0));
c.define("m_mchose_index","MCHOSE_A7_ULTRA_LEGACY_PRODUCT_ID",D(4113.0));
c.define("m_mchose_index","MCHOSE_L7_ULTRA_PRODUCT_ID",D(177.0));
c.define("m_mchose_index","MCHOSE_L7_ULTRA_PLUS_PRODUCT_ID",D(16406.0));
c.define("m_mchose_index","MCHOSE_REALTEK_PRODUCT_IDS",c.list(&[D(4128.0),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_A7_ULTRA_WIRED_PRODUCT_ID")?,c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_A7_ULTRA_LEGACY_PRODUCT_ID")?,c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_L7_ULTRA_PRODUCT_ID")?]));
c.define("m_mchose_index","MCHOSE_CONFIG_USAGE_PAGE",D(65281.0));
c.define("m_mchose_index","MCHOSE_CONFIG_USAGE",D(1.0));
c.define("m_mchose_index","MCHOSE_SHORT_REPORT_ID",D(17.0));
c.define("m_mchose_index","MCHOSE_SHORT_TOKENS",D(20.0));
c.define("m_mchose_index","MCHOSE_LONG_REPORT_ID",D(18.0));
c.define("m_mchose_index","MCHOSE_LONG_TOKENS",D(64.0));
c.define("m_mchose_index","MCHOSE_REPORT_LENGTH",D(64.0));
c.define("m_mchose_index","MCHOSE_COMMAND",c.literal("{\"identity\":3,\"version\":4,\"battery\":6,\"config\":103,\"writeConfig\":87,\"writeDpi\":64,\"setProfile\":88,\"setButton\":82,\"readButtonName\":99,\"readProfileName\":104,\"setSleep\":10,\"setPerformance\":66}")?);
c.define("m_mchose_index","MCHOSE_LOD_MASK",D(3.0));
c.define("m_mchose_index","MCHOSE_SENSOR_RIPPLE",D(4.0));
c.define("m_mchose_index","MCHOSE_SENSOR_LINEAR",D(8.0));
c.define("m_mchose_index","MCHOSE_SENSOR_MOTION_SYNC",D(16.0));
c.define("m_mchose_index","MCHOSE_SENSOR_MODE_MASK",D(192.0));
c.define("m_mchose_index","MCHOSE_MODES",c.list(&[S("Performance"),S("eSports"),S("Ultra")]));
c.define("m_mchose_index","MCHOSE_ANGLE_TUNING_OFFSET",D(49.0));
c.define("m_mchose_index","MCHOSE_ANGLE_TUNING_MIN",D(-c.num(D(30.0))));
c.define("m_mchose_index","MCHOSE_ANGLE_TUNING_MAX",D(30.0));
c.define("m_mchose_index","toggle",c.func(v_callback_129,false,Some(this),&[]));
c.define("m_mchose_index","MCHOSE_SLEEP_MAX_MINUTES",D(255.0));
c.define("m_mchose_index","MCHOSE_SLEEP_OPTIONS",c.list(&[D(0.0),D(60.0),D(120.0),D(180.0),D(300.0),D(600.0),D(1800.0)]));
c.define("m_mchose_index","MCHOSE_DEBOUNCE_MAX_MS",D(20.0));
c.define("m_mchose_index","MCHOSE_PROFILE_COUNT",D(3.0));
c.define("m_mchose_index","u16",c.func(v_callback_131,false,Some(this),&[]));
c.define("m_mchose_index","MCHOSE_DPI_STAGES",D(6.0));
c.define("m_mchose_index","MCHOSE_LINK_PRODUCT_IDS",c.obj(&[(S("receiver"),D(4107.0)),
(S("bluetooth"),D(4106.0)),
(S("receiver8k"),D(4128.0))]));
c.define("m_mchose_index","MCHOSE_PRODUCTS",c.list(&[c.obj(&[(S("name"),S("A7 V2 Pro")),
(S("productId"),D(16408.0)),
(S("dpiMax"),D(26000.0)),
(S("liftOffDistances"),c.list(&[D(1.0),D(2.0)])),
(S("liftOffIndexBase"),D(1.0)),
(S("maxPollingRate"),D(8000.0))]),c.obj(&[(S("name"),S("A7 V2 Pro+")),
(S("productId"),D(16419.0)),
(S("dpiMax"),D(26000.0)),
(S("liftOffDistances"),c.list(&[D(1.0),D(2.0)])),
(S("maxPollingRate"),D(8000.0))]),c.obj(&[(S("name"),S("A7 V2 Ultra")),
(S("productId"),D(16409.0)),
(S("dpiMax"),D(42000.0)),
(S("liftOffDistances"),c.list(&[D(0.7),D(1.0),D(2.0)])),
(S("maxPollingRate"),D(8000.0))]),c.obj(&[(S("name"),S("A7 V2 Ultra+")),
(S("productId"),D(16417.0)),
(S("dpiMax"),D(42000.0)),
(S("liftOffDistances"),c.list(&[D(0.7),D(1.0),D(2.0)])),
(S("maxPollingRate"),D(8000.0))]),c.obj(&[(S("name"),S("A7 Ultra")),
(S("productId"),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_A7_ULTRA_LEGACY_PRODUCT_ID")?),
(S("alternateProductIds"),c.list(&[c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_A7_ULTRA_WIRED_PRODUCT_ID")?])),
(S("dpiMax"),D(42000.0)),
(S("liftOffDistances"),c.list(&[D(0.7),D(1.0),D(2.0)])),
(S("maxPollingRate"),D(8000.0))]),c.obj(&[(S("name"),S("L7 Pro")),
(S("productId"),D(176.0)),
(S("dpiMax"),D(26000.0)),
(S("liftOffDistances"),c.list(&[D(1.0),D(2.0)])),
(S("maxPollingRate"),D(8000.0))]),c.obj(&[(S("name"),S("L7 Pro+")),
(S("productId"),D(16405.0)),
(S("dpiMax"),D(26000.0)),
(S("liftOffDistances"),c.list(&[D(1.0),D(2.0)])),
(S("liftOffIndexBase"),D(1.0)),
(S("maxPollingRate"),D(8000.0))]),c.obj(&[(S("name"),S("L7 Ultra")),
(S("productId"),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_L7_ULTRA_PRODUCT_ID")?),
(S("dpiMax"),D(42000.0)),
(S("liftOffDistances"),c.list(&[D(0.7),D(1.0),D(2.0)])),
(S("maxPollingRate"),D(8000.0))]),c.obj(&[(S("name"),S("L7 Ultra+")),
(S("productId"),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_L7_ULTRA_PLUS_PRODUCT_ID")?),
(S("dpiMax"),D(42000.0)),
(S("liftOffDistances"),c.list(&[D(0.7),D(1.0),D(2.0)])),
(S("maxPollingRate"),D(8000.0))])]));
c.define("m_mchose_index","MCHOSE_POLLING_RATES",c.obj(&[(S("1000"),c.list(&[D(125.0),D(500.0),D(1000.0)])),
(S("4000"),c.list(&[D(125.0),D(500.0),D(1000.0),D(2000.0),D(4000.0)])),
(S("8000"),c.list(&[D(125.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]))]));
c.define("m_mchose_index","FACTORY_PROFILE_NAME",c.pattern("^默认板载(\\d+)$",""));
Ok(U)
}
// mchoseL7UltraFamilyIsProductId @ 38
fn v_mchoseL7UltraFamilyIsProductId_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_2=Cell::new(U);
store(&v_id_2,arg(args,0));
{

return Ok({let left=B(c.eq(v_id_2.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_L7_ULTRA_PRODUCT_ID")?));if !c.truth(left){B(c.eq(v_id_2.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_L7_ULTRA_PLUS_PRODUCT_ID")?))}else{left}});
}
Ok(U)
}
// mchoseDecodeMode @ 119
fn v_mchoseDecodeMode_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_4=Cell::new(U);
store(&v_sensor_4,arg(args,0));
{
let v_stored_5=Cell::new(U);
store(&v_stored_5,D((c.int(D((c.int(v_sensor_4.get())&c.int(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SENSOR_MODE_MASK")?))as f64))>>(c.int(D(6.0))&31))as f64));
return Ok({if c.truth(B(c.eq(v_stored_5.get(),D(0.0)))){D(1.0)}else{v_stored_5.get()}});
}
Ok(U)
}
// mchoseModeName @ 123
fn v_mchoseModeName_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_7=Cell::new(U);
store(&v_sensor_7,arg(args,0));
{

return Ok({let left=c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_MODES")?,D(c.num(c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeMode")?,U,&[v_sensor_7.get()])?)-c.num(D(1.0))))?;if left.nil(){c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_MODES")?,D(0.0))?}else{left}});
}
Ok(U)
}
// mchoseModeNumber @ 126
fn v_mchoseModeNumber_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_9=Cell::new(U);
store(&v_name_9,arg(args,0));
{
let v_index_10=Cell::new(U);
store(&v_index_10,c.method(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_MODES")?,S("indexOf"),&[v_name_9.get()])?);
return Ok({if c.truth(B(c.cmp(v_index_10.get(),D(0.0))<0.0)){Null}else{c.add(v_index_10.get(),D(1.0))}});
}
Ok(U)
}
// mchoseDecodeAngleTuning @ 142
fn v_mchoseDecodeAngleTuning_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_12=Cell::new(U);
store(&v_raw_12,arg(args,0));
{
let v_byte_13=Cell::new(U);
store(&v_byte_13,D((c.int(v_raw_12.get())&c.int(D(255.0)))as f64));
return Ok({if c.truth(B(c.cmp(v_byte_13.get(),D(127.0))>0.0)){D(c.num(v_byte_13.get())-c.num(D(256.0)))}else{v_byte_13.get()}});
}
Ok(U)
}
// mchoseEncodeAngleTuning @ 146
fn v_mchoseEncodeAngleTuning_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_15=Cell::new(U);
store(&v_degrees_15,arg(args,0));
{

return Ok({if c.truth(B(c.cmp(v_degrees_15.get(),D(0.0))<0.0)){D((c.int(c.add(v_degrees_15.get(),D(256.0)))&c.int(D(255.0)))as f64)}else{D((c.int(v_degrees_15.get())&c.int(D(255.0)))as f64)}});
}
Ok(U)
}
// mchoseDecodeLiftOffIndex @ 149
fn v_mchoseDecodeLiftOffIndex_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_17=Cell::new(U);
store(&v_sensor_17,arg(args,0));
{

return Ok(D((c.int(v_sensor_17.get())&c.int(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_LOD_MASK")?))as f64));
}
Ok(U)
}
// mchoseDecodeProcessing @ 152
fn v_mchoseDecodeProcessing_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_19=Cell::new(U);
store(&v_sensor_19,arg(args,0));
{

return Ok(c.obj(&[(S("angleSnapping"),B(!c.eq(D((c.int(v_sensor_19.get())&c.int(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SENSOR_LINEAR")?))as f64),D(0.0)))),
(S("rippleControl"),B(!c.eq(D((c.int(v_sensor_19.get())&c.int(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SENSOR_RIPPLE")?))as f64),D(0.0)))),
(S("motionSync"),B(!c.eq(D((c.int(v_sensor_19.get())&c.int(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SENSOR_MOTION_SYNC")?))as f64),D(0.0))))]));
}
Ok(U)
}
// mchoseEncodePerformance @ 171
fn v_mchoseEncodePerformance_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_liftOffIndex_21=Cell::new(U);
let v_changes_22=Cell::new(U);
store(&v_liftOffIndex_21,arg(args,0));
let v_v_23=arg(args,1);store(&v_changes_22,if v_v_23.undef(){c.obj(&[])}else{v_v_23});
{
let v_tuning_24=Cell::new(U);
let v_mode_25=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_liftOffIndex_21.get()])?));if !c.truth(left){B(c.cmp(v_liftOffIndex_21.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_liftOffIndex_21.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_LOD_MASK")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Lift-off index must be 0-"),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_LOD_MASK")?,S(".")])])?);
}}
store(&v_tuning_24,c.get(v_changes_22.get(),S("angleTuning"))?);
if c.truth({let left=B(!c.eq(v_tuning_24.get(),U));if c.truth(left){{let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_tuning_24.get()])?));if !c.truth(left){B(c.cmp(v_tuning_24.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_ANGLE_TUNING_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_tuning_24.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_ANGLE_TUNING_MAX")?)>0.0)}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Angle tuning must be "),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_ANGLE_TUNING_MIN")?,S(" to "),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_ANGLE_TUNING_MAX")?,S(" degrees.")])])?);
}}
store(&v_mode_25,c.get(v_changes_22.get(),S("mode"))?);
if c.truth({let left=B(!c.eq(v_mode_25.get(),U));if c.truth(left){{let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_mode_25.get()])?));if !c.truth(left){B(c.cmp(v_mode_25.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_mode_25.get(),c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_MODES")?,S("length"))?)>0.0)}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Mode must be 1-"),c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_MODES")?,S("length"))?,S(".")])])?);
}}
return Ok(c.list(&[c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_COMMAND")?,S("setPerformance"))?,v_liftOffIndex_21.get(),c.call(c.load("m_mchose_index",super::m_mchose_index::init,"toggle")?,U,&[c.get(v_changes_22.get(),S("rippleControl"))?])?,c.call(c.load("m_mchose_index",super::m_mchose_index::init,"toggle")?,U,&[c.get(v_changes_22.get(),S("angleSnapping"))?])?,c.call(c.load("m_mchose_index",super::m_mchose_index::init,"toggle")?,U,&[c.get(v_changes_22.get(),S("motionSync"))?])?,D(0.0),D(0.0),{let left=v_mode_25.get();if left.nil(){D(0.0)}else{left}},{if c.truth(B(c.eq(v_tuning_24.get(),U))){D(0.0)}else{D(1.0)}},{if c.truth(B(c.eq(v_tuning_24.get(),U))){D(0.0)}else{c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseEncodeAngleTuning")?,U,&[v_tuning_24.get()])?}}]));
}
Ok(U)
}
// mchoseEncodeLiftOff @ 199
fn v_mchoseEncodeLiftOff_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_27=Cell::new(U);
store(&v_index_27,arg(args,0));
{

return Ok(c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseEncodePerformance")?,U,&[v_index_27.get()])?);
}
Ok(U)
}
// mchoseLiftOffLabels @ 202
fn v_mchoseLiftOffLabels_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_steps_29=Cell::new(U);
store(&v_steps_29,arg(args,0));
{

if c.truth(B(c.cmp(v_steps_29.get(),D(3.0))>=0.0)){return Ok(c.list(&[S("Low"),S("Medium"),S("High")]));}
if c.truth(B(c.eq(v_steps_29.get(),D(2.0)))){return Ok(c.list(&[S("Low"),S("High")]));}
return Ok(c.list(&[S("Low")]));
}
Ok(U)
}
// mchoseEncodeSleep @ 222
fn v_mchoseEncodeSleep_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_minutes_31=Cell::new(U);
store(&v_minutes_31,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_minutes_31.get()])?));if !c.truth(left){B(c.cmp(v_minutes_31.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_minutes_31.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SLEEP_MAX_MINUTES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Sleep must be 0-"),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SLEEP_MAX_MINUTES")?,S(" minutes.")])])?);
}}
return Ok(c.list(&[c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_COMMAND")?,S("setSleep"))?,{if c.truth(B(c.cmp(v_minutes_31.get(),D(0.0))>0.0)){D(1.0)}else{D(0.0)}},v_minutes_31.get()]));
}
Ok(U)
}
// mchoseEncodeSetProfile @ 239
fn v_mchoseEncodeSetProfile_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_33=Cell::new(U);
store(&v_index_33,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_index_33.get()])?));if !c.truth(left){B(c.cmp(v_index_33.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_index_33.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_PROFILE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("MCHOSE profile index must be 0-"),D(c.num(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_PROFILE_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
return Ok(c.list(&[c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_COMMAND")?,S("setProfile"))?,v_index_33.get()]));
}
Ok(U)
}
// mchoseEncodeCommand @ 250
fn v_mchoseEncodeCommand_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_tokens_35=Cell::new(U);
let v_tokenCount_36=Cell::new(U);
store(&v_tokens_35,arg(args,0));
store(&v_tokenCount_36,arg(args,1));
{
let v_body_37=Cell::new(U);
let v_spelled_38=Cell::new(U);
store(&v_body_37,c.new_(c.global("Uint8Array"),&[c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_REPORT_LENGTH")?])?);
store(&v_spelled_38,c.method(c.global("Math"),S("min"),&[v_tokenCount_36.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_REPORT_LENGTH")?])?);
{let v_index_40=Cell::new(U);store(&v_index_40,D(0.0));'v_loop_39: while c.truth(B(c.cmp(v_index_40.get(),v_spelled_38.get())<0.0)){c.step()?;'v_loop_39_next: {{

let _={let obj=v_body_37.get();let key=v_index_40.get();c.set(obj,key,D((c.int(D((c.int({let left=c.get(v_tokens_35.get(),v_index_40.get())?;if left.nil(){D(0.0)}else{left}})^c.int(D(255.0)))as f64))&c.int(D(255.0)))as f64))?};
}}let _={let old=v_index_40.get();let new=c.add(old,D(1.0));store(&v_index_40,new);new};}}
return Ok(v_body_37.get());
}
Ok(U)
}
// mchoseDecodeReply @ 262
fn v_mchoseDecodeReply_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_42=Cell::new(U);
store(&v_raw_42,arg(args,0));
{
let v_payload_43=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_raw_42.get(),S("length"))?,D(3.0))<0.0)){return Ok(Null);}
store(&v_payload_43,c.new_(c.global("Uint8Array"),&[D(c.num(c.get(v_raw_42.get(),S("length"))?)-c.num(D(2.0)))])?);
{let v_index_45=Cell::new(U);store(&v_index_45,D(0.0));'v_loop_44: while c.truth(B(c.cmp(v_index_45.get(),c.get(v_payload_43.get(),S("length"))?)<0.0)){c.step()?;'v_loop_44_next: {{

let _={let obj=v_payload_43.get();let key=v_index_45.get();c.set(obj,key,D((c.int(D((c.int({let left=c.get(v_raw_42.get(),c.add(v_index_45.get(),D(2.0)))?;if left.nil(){D(0.0)}else{left}})^c.int(D(255.0)))as f64))&c.int(D(255.0)))as f64))?};
}}let _={let old=v_index_45.get();let new=c.add(old,D(1.0));store(&v_index_45,new);new};}}
return Ok(c.obj(&[(S("command"),D((c.int(D((!c.int({let left=c.get(v_raw_42.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}))as f64))&c.int(D(255.0)))as f64)),
(S("payload"),v_payload_43.get())]));
}
Ok(U)
}
// mchoseDecodeIdentity @ 272
fn v_mchoseDecodeIdentity_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_47=Cell::new(U);
store(&v_payload_47,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_47.get(),S("length"))?,D(7.0))<0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("bonded"),B(!c.eq({let left=c.get(v_payload_47.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},D(0.0)))),
(S("vendorId"),c.call(c.load("m_mchose_index",super::m_mchose_index::init,"u16")?,U,&[v_payload_47.get(),D(1.0)])?),
(S("productId"),c.call(c.load("m_mchose_index",super::m_mchose_index::init,"u16")?,U,&[v_payload_47.get(),D(3.0)])?),
(S("connected"),B(!c.eq({let left=c.get(v_payload_47.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}},D(0.0)))),
(S("gameMode"),{let left=c.get(v_payload_47.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}})]));
}
Ok(U)
}
// mchoseDecodeVersion @ 285
fn v_mchoseDecodeVersion_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_49=Cell::new(U);
store(&v_payload_49,arg(args,0));
{
let v_length_50=Cell::new(U);
store(&v_length_50,{let left=c.get(v_payload_49.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth({let left=B(!c.truth(v_length_50.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_49.get(),S("length"))?,c.add(D(1.0),v_length_50.get()))<0.0)}else{left}}){return Ok(Null);}
return Ok(c.method(c.global("String"),S("fromCharCode"),&{let mut v_v_51=Vec::new();v_v_51.extend(c.items(c.method(v_payload_49.get(),S("subarray"),&[D(1.0),c.add(D(1.0),v_length_50.get())])?)?);v_v_51})?);
}
Ok(U)
}
// mchoseDecodeBattery @ 291
fn v_mchoseDecodeBattery_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_53=Cell::new(U);
store(&v_payload_53,arg(args,0));
{
let v_flags_54=Cell::new(U);
let v_l7Ultra_55=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_53.get(),S("length"))?,D(11.0))<0.0)){return Ok(Null);}
store(&v_flags_54,{let left=c.get(v_payload_53.get(),D(8.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_l7Ultra_55,c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseL7UltraFamilyIsProductId")?,U,&[c.call(c.load("m_mchose_index",super::m_mchose_index::init,"u16")?,U,&[v_payload_53.get(),D(2.0)])?])?);
return Ok(c.obj(&[(S("vendorId"),c.call(c.load("m_mchose_index",super::m_mchose_index::init,"u16")?,U,&[v_payload_53.get(),D(0.0)])?),
(S("productId"),c.call(c.load("m_mchose_index",super::m_mchose_index::init,"u16")?,U,&[v_payload_53.get(),D(2.0)])?),
(S("firmwareVersion"),D((c.int(c.call(c.load("m_mchose_index",super::m_mchose_index::init,"u16")?,U,&[v_payload_53.get(),D(4.0)])?)|c.int(D((c.int(c.call(c.load("m_mchose_index",super::m_mchose_index::init,"u16")?,U,&[v_payload_53.get(),D(6.0)])?)<<(c.int(D(16.0))&31))as f64)))as f64)),
(S("connectMode"),{if c.truth(v_l7Ultra_55.get()){D((c.int(v_flags_54.get())&c.int(D(7.0)))as f64)}else{D((c.int(D((c.int(v_flags_54.get())>>(c.int(D(5.0))&31))as f64))&c.int(D(7.0)))as f64)}}),
(S("connected"),{if c.truth(v_l7Ultra_55.get()){B(!c.eq(D((c.int(v_flags_54.get())&c.int(D(8.0)))as f64),D(0.0)))}else{B(!c.eq(D((c.int(v_flags_54.get())&c.int(D(16.0)))as f64),D(0.0)))}}),
(S("batteryPercent"),{let left=c.get(v_payload_53.get(),D(9.0))?;if left.nil(){D(0.0)}else{left}}),
(S("charging"),B(!c.eq({let left=c.get(v_payload_53.get(),D(10.0))?;if left.nil(){D(0.0)}else{left}},D(0.0))))]));
}
Ok(U)
}
// mchoseDecodeConfig @ 325
fn v_mchoseDecodeConfig_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_57=Cell::new(U);
let v_layout_58=Cell::new(U);
store(&v_payload_57,arg(args,0));
let v_v_59=arg(args,1);store(&v_layout_58,if v_v_59.undef(){S("legacy")}else{v_v_59});
{
let v_wired_60=Cell::new(U);
let v_wireless_61=Cell::new(U);
let v_dpiStages_62=Cell::new(U);
let v_dpiStagesY_63=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_57.get(),S("length"))?,c.add(D(4.0),D(c.num(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_DPI_STAGES")?)*c.num(D(2.0)))))<0.0)){return Ok(Null);}
if c.truth({let left=B(c.eq(v_layout_58.get(),S("l7-ultra")));if c.truth(left){B(c.cmp(c.get(v_payload_57.get(),S("length"))?,D(63.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_wired_60,{let left=c.get(v_payload_57.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_wireless_61,{let left=c.get(v_payload_57.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_dpiStages_62,c.list(&[]));
store(&v_dpiStagesY_63,{if c.truth(B(c.eq(v_layout_58.get(),S("l7-ultra")))){c.list(&[])}else{U}});
{let v_stage_65=Cell::new(U);store(&v_stage_65,D(0.0));'v_loop_64: while c.truth(B(c.cmp(v_stage_65.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_DPI_STAGES")?)<0.0)){c.step()?;'v_loop_64_next: {{

let _=c.method(v_dpiStages_62.get(),S("push"),&[c.call(c.load("m_mchose_index",super::m_mchose_index::init,"u16")?,U,&[v_payload_57.get(),c.add(D(4.0),D(c.num(v_stage_65.get())*c.num(D(2.0))))])?])?;
let _='v_opt_66: {{let recv=v_dpiStagesY_63.get();if recv.nil(){break 'v_opt_66 U;}c.method(recv,S("push"),&[c.call(c.load("m_mchose_index",super::m_mchose_index::init,"u16")?,U,&[v_payload_57.get(),c.add(D(51.0),D(c.num(v_stage_65.get())*c.num(D(2.0))))])?])?}};
}}let _={let old=v_stage_65.get();let new=c.add(old,D(1.0));store(&v_stage_65,new);new};}}
return Ok({let v_obj_67=c.obj(&[]);c.set(v_obj_67,S("profileIndex"),{let left=c.get(v_payload_57.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_67,S("wirelessDpiIndex"),D((c.int(v_wireless_61.get())&c.int(D(15.0)))as f64))?;
c.set(v_obj_67,S("wirelessRateIndex"),D((c.int(D((c.int(v_wireless_61.get())>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64))?;
c.set(v_obj_67,S("wiredDpiIndex"),D((c.int(v_wired_60.get())&c.int(D(15.0)))as f64))?;
c.set(v_obj_67,S("wiredRateIndex"),D((c.int(D((c.int(v_wired_60.get())>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64))?;
c.set(v_obj_67,S("dpiStages"),v_dpiStages_62.get())?;
c.copy(v_obj_67,{if c.truth(v_dpiStagesY_63.get()){c.obj(&[(S("dpiStagesY"),v_dpiStagesY_63.get())])}else{c.obj(&[])}})?;
c.set(v_obj_67,S("stageCount"),{let left=c.get(v_payload_57.get(),D(16.0))?;if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_67,S("sensor"),{let left=c.get(v_payload_57.get(),D(17.0))?;if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_67,S("liftOffIndex"),c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeLiftOffIndex")?,U,&[{let left=c.get(v_payload_57.get(),D(17.0))?;if left.nil(){D(0.0)}else{left}}])?)?;
c.set(v_obj_67,S("processing"),c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeProcessing")?,U,&[{let left=c.get(v_payload_57.get(),D(17.0))?;if left.nil(){D(0.0)}else{left}}])?)?;
c.set(v_obj_67,S("keyDebounce"),{let left=c.get(v_payload_57.get(),D(18.0))?;if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_67,S("sleep"),{let left=c.get(v_payload_57.get(),D(19.0))?;if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_67,S("angleTuning"),c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeAngleTuning")?,U,&[{let left=c.get(v_payload_57.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_ANGLE_TUNING_OFFSET")?)?;if left.nil(){D(0.0)}else{left}}])?)?;
c.set(v_obj_67,S("mode"),c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseModeName")?,U,&[{let left=c.get(v_payload_57.get(),D(17.0))?;if left.nil(){D(0.0)}else{left}}])?)?;v_obj_67});
}
Ok(U)
}
// mchosePackLinkByte @ 357
fn v_mchosePackLinkByte_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rateIndex_69=Cell::new(U);
let v_dpiIndex_70=Cell::new(U);
store(&v_rateIndex_69,arg(args,0));
store(&v_dpiIndex_70,arg(args,1));
{

return Ok(D((c.int(D((c.int(D((c.int(D((c.int(v_rateIndex_69.get())&c.int(D(15.0)))as f64))<<(c.int(D(4.0))&31))as f64))|c.int(D((c.int(v_dpiIndex_70.get())&c.int(D(15.0)))as f64)))as f64))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// mchoseEncodeConfigWrite @ 368
fn v_mchoseEncodeConfigWrite_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_readPayload_72=Cell::new(U);
let v_changes_73=Cell::new(U);
store(&v_readPayload_72,arg(args,0));
let v_v_74=arg(args,1);store(&v_changes_73,if v_v_74.undef(){c.obj(&[])}else{v_v_74});
{
let v_current_75=Cell::new(U);
let v_out_76=Cell::new(U);
store(&v_current_75,c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeConfig")?,U,&[v_readPayload_72.get()])?);
if c.truth(B(!c.truth(v_current_75.get()))){return Err(c.new_(c.global("Error"),&[S("mchoseEncodeConfigWrite needs a decodable 0x67 payload")])?);}
store(&v_out_76,c.list(&{let mut v_v_77=Vec::new();v_v_77.push(c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_COMMAND")?,S("writeConfig"))?);v_v_77.extend(c.items(v_readPayload_72.get())?);v_v_77}));
let _={let obj=v_out_76.get();let key=c.add(D(1.0),D(1.0));c.set(obj,key,c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchosePackLinkByte")?,U,&[{let left=c.get(v_changes_73.get(),S("wiredRateIndex"))?;if left.nil(){c.get(v_current_75.get(),S("wiredRateIndex"))?}else{left}},{let left=c.get(v_changes_73.get(),S("wiredDpiIndex"))?;if left.nil(){c.get(v_current_75.get(),S("wiredDpiIndex"))?}else{left}}])?)?};
let _={let obj=v_out_76.get();let key=c.add(D(1.0),D(2.0));c.set(obj,key,c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchosePackLinkByte")?,U,&[{let left=c.get(v_changes_73.get(),S("wirelessRateIndex"))?;if left.nil(){c.get(v_current_75.get(),S("wirelessRateIndex"))?}else{left}},{let left=c.get(v_changes_73.get(),S("wirelessDpiIndex"))?;if left.nil(){c.get(v_current_75.get(),S("wirelessDpiIndex"))?}else{left}}])?)?};
if c.truth(c.get(v_changes_73.get(),S("dpiStages"))?){{

{let v_stage_79=Cell::new(U);store(&v_stage_79,D(0.0));'v_loop_78: while c.truth(B(c.cmp(v_stage_79.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_DPI_STAGES")?)<0.0)){c.step()?;'v_loop_78_next: {{
let v_value_80=Cell::new(U);
store(&v_value_80,{let left={let left=c.get(c.get(v_changes_73.get(),S("dpiStages"))?,v_stage_79.get())?;if left.nil(){c.get(c.get(v_current_75.get(),S("dpiStages"))?,v_stage_79.get())?}else{left}};if left.nil(){D(0.0)}else{left}});
let _={let obj=v_out_76.get();let key=c.add(c.add(D(1.0),D(4.0)),D(c.num(v_stage_79.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(v_value_80.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_out_76.get();let key=c.add(c.add(c.add(D(1.0),D(4.0)),D(c.num(v_stage_79.get())*c.num(D(2.0)))),D(1.0));c.set(obj,key,D((c.int(D((c.int(v_value_80.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}}let _={let old=v_stage_79.get();let new=c.add(old,D(1.0));store(&v_stage_79,new);new};}}
}}
if c.truth(B(!c.eq(c.get(v_changes_73.get(),S("keyDebounce"))?,U))){let _={let obj=v_out_76.get();let key=c.add(D(1.0),D(18.0));c.set(obj,key,D((c.int(c.get(v_changes_73.get(),S("keyDebounce"))?)&c.int(D(255.0)))as f64))?};}
if c.truth(B(!c.eq(c.get(v_changes_73.get(),S("stageCount"))?,U))){let _={let obj=v_out_76.get();let key=c.add(D(1.0),D(16.0));c.set(obj,key,D((c.int(c.get(v_changes_73.get(),S("stageCount"))?)&c.int(D(255.0)))as f64))?};}
return Ok(v_out_76.get());
}
Ok(U)
}
// callback @ 398
fn v_callback_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_88=caps[0];
let v_index_94=Cell::new(U);
store(&v_index_94,arg(args,0));
Ok({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_index_94.get()])?));if !c.truth(left){B(c.cmp(v_index_94.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_index_94.get(),c.val(v_count_88))>=0.0)}else{left}})
}
// callback @ 402
fn v_callback_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_table_96=Cell::new(U);
store(&v_table_96,arg(args,0));
{
let v_bytes_97=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_table_96.get(),S("length"))?,c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_DPI_STAGES")?))){{

return Err(c.new_(c.global("RangeError"),&[S("MCHOSE DPI tables must contain six uint16 values.")])?);
}}
store(&v_bytes_97,c.list(&[]));
{let v_stage_99=Cell::new(U);store(&v_stage_99,D(0.0));'v_loop_98: while c.truth(B(c.cmp(v_stage_99.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_DPI_STAGES")?)<0.0)){c.step()?;'v_loop_98_next: {{
let v_value_100=Cell::new(U);
store(&v_value_100,c.get(v_table_96.get(),v_stage_99.get())?);
if c.truth({let left={let left={let left=B(c.eq(v_value_100.get(),U));if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_100.get()])?))}else{left}};if !c.truth(left){B(c.cmp(v_value_100.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_100.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("MCHOSE DPI tables must contain six uint16 values.")])?);
}}
let _=c.method(v_bytes_97.get(),S("push"),&[D((c.int(v_value_100.get())&c.int(D(255.0)))as f64),D((c.int(v_value_100.get())>>(c.int(D(8.0))&31))as f64)])?;
}}let _={let old=v_stage_99.get();let new=c.add(old,D(1.0));store(&v_stage_99,new);new};}}
return Ok(v_bytes_97.get());
}
Ok(U)
}
// mchoseEncodeDpiWrite @ 390
fn v_mchoseEncodeDpiWrite_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_readPayload_82=Cell::new(U);
let v_changes_83=Cell::new(U);
store(&v_readPayload_82,arg(args,0));
let v_v_84=arg(args,1);store(&v_changes_83,if v_v_84.undef(){c.obj(&[])}else{v_v_84});
{
let v_config_85=Cell::new(U);
let v_wired_86=Cell::new(U);
let v_wireless_87=Cell::new(U);
let v_count_88=c.slot(U);
let v_axes_89=Cell::new(U);
let v_x_90=Cell::new(U);
let v_y_91=Cell::new(U);
store(&v_config_85,c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeConfig")?,U,&[v_readPayload_82.get(),S("l7-ultra")])?);
if c.truth(B(!c.truth('v_opt_92: {c.get({let optional=v_config_85.get();if optional.nil(){break 'v_opt_92 U;}optional},S("dpiStagesY"))?}))){return Err(c.new_(c.global("RangeError"),&[S("MCHOSE extended DPI write requires 63 configuration bytes.")])?);}
store(&v_wired_86,{let left=c.get(v_changes_83.get(),S("wiredDpiIndex"))?;if left.nil(){c.get(v_config_85.get(),S("wiredDpiIndex"))?}else{left}});
store(&v_wireless_87,{let left=c.get(v_changes_83.get(),S("wirelessDpiIndex"))?;if left.nil(){c.get(v_config_85.get(),S("wirelessDpiIndex"))?}else{left}});
c.assign(v_count_88,{let left=c.get(v_changes_83.get(),S("stageCount"))?;if left.nil(){c.get(v_config_85.get(),S("stageCount"))?}else{left}});
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_88)])?));if !c.truth(left){B(c.cmp(c.val(v_count_88),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_88),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_DPI_STAGES")?)>0.0)}else{left}};if !c.truth(left){c.method(c.list(&[v_wired_86.get(),v_wireless_87.get()]),S("some"),&[c.func(v_callback_93,false,Some(this),&[v_count_88])])?}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("MCHOSE active DPI stage must be enabled.")])?);
}}
store(&v_axes_89,c.list(&[{let left=c.get(v_changes_83.get(),S("dpiStages"))?;if left.nil(){c.get(v_config_85.get(),S("dpiStages"))?}else{left}},{let left=c.get(v_changes_83.get(),S("dpiStagesY"))?;if left.nil(){c.get(v_config_85.get(),S("dpiStagesY"))?}else{left}}]));
let v_v_101=c.method(v_axes_89.get(),S("map"),&[c.func(v_callback_95,false,Some(this),&[])])?;store(&v_x_90,c.get(v_v_101,D(0.0))?);store(&v_y_91,c.get(v_v_101,D(1.0))?);
return Ok(c.list(&{let mut v_v_102=Vec::new();v_v_102.push(c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_COMMAND")?,S("writeDpi"))?);v_v_102.push(v_wired_86.get());v_v_102.push(v_wireless_87.get());v_v_102.push(c.get(v_readPayload_82.get(),D(3.0))?);v_v_102.extend(c.items(v_x_90.get())?);v_v_102.push(c.val(v_count_88));v_v_102.push(D(255.0));v_v_102.extend(c.items(v_y_91.get())?);v_v_102}));
}
Ok(U)
}
// callback @ 473
fn v_callback_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mouseProductId_104=caps[0];
let v_product_109=Cell::new(U);
store(&v_product_109,arg(args,0));
Ok({let left=B(c.eq(c.get(v_product_109.get(),S("productId"))?,c.val(v_mouseProductId_104)));if !c.truth(left){'v_opt_110: {{let recv=c.get(v_product_109.get(),S("alternateProductIds"))?;if recv.nil(){break 'v_opt_110 U;}c.method(recv,S("includes"),&[c.val(v_mouseProductId_104)])?}}}else{left}})
}
// callback @ 484
fn v_callback_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_name_106=caps[0];
let v_product_113=Cell::new(U);
store(&v_product_113,arg(args,0));
Ok(c.method(c.val(v_name_106),S("includes"),&[c.method(c.get(v_product_113.get(),S("name"))?,S("toUpperCase"),&[])?])?)
}
// callback @ 483
fn v_callback_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_115=Cell::new(U);
let v_b_116=Cell::new(U);
store(&v_a_115,arg(args,0));
store(&v_b_116,arg(args,1));
Ok(D(c.num(c.get(c.get(v_b_116.get(),S("name"))?,S("length"))?)-c.num(c.get(c.get(v_a_115.get(),S("name"))?,S("length"))?)))
}
// mchoseFindProduct @ 471
fn v_mchoseFindProduct_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mouseProductId_104=c.slot(U);
let v_productName_105=Cell::new(U);
c.assign(v_mouseProductId_104,arg(args,0));
store(&v_productName_105,arg(args,1));
{
let v_name_106=c.slot(U);
if c.truth(B(!c.eq(c.val(v_mouseProductId_104),Null))){{
let v_byId_107=Cell::new(U);
store(&v_byId_107,c.method(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_PRODUCTS")?,S("find"),&[c.func(v_callback_108,false,Some(this),&[v_mouseProductId_104])])?);
if c.truth(v_byId_107.get()){return Ok(v_byId_107.get());}
}}
c.assign(v_name_106,{let left='v_opt_111: {c.method({let recv=v_productName_105.get();if recv.nil(){break 'v_opt_111 U;}c.method(recv,S("trim"),&[])?},S("toUpperCase"),&[])?};if left.nil(){S("")}else{left}});
if c.truth(B(!c.truth(c.val(v_name_106)))){return Ok(Null);}
return Ok({let left=c.method(c.method(c.list(&{let mut v_v_117=Vec::new();v_v_117.extend(c.items(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_PRODUCTS")?)?);v_v_117}),S("sort"),&[c.func(v_callback_114,false,Some(this),&[])])?,S("find"),&[c.func(v_callback_112,false,Some(this),&[v_name_106])])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// mchosePollingRates @ 487
fn v_mchosePollingRates_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_product_119=Cell::new(U);
let v_hostProductId_120=Cell::new(U);
store(&v_product_119,arg(args,0));
store(&v_hostProductId_120,arg(args,1));
{
let v_max_121=Cell::new(U);
store(&v_max_121,{if c.truth(B(c.eq(v_hostProductId_120.get(),c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_LINK_PRODUCT_IDS")?,S("bluetooth"))?))){D(1000.0)}else{c.get(v_product_119.get(),S("maxPollingRate"))?}});
return Ok({let left=c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_POLLING_RATES")?,v_max_121.get())?;if left.nil(){c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_POLLING_RATES")?,D(1000.0))?}else{left}});
}
Ok(U)
}
// mchoseEncodeReadProfileName @ 501
fn v_mchoseEncodeReadProfileName_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_123=Cell::new(U);
store(&v_index_123,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_index_123.get()])?));if !c.truth(left){B(c.cmp(v_index_123.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_index_123.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_PROFILE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("MCHOSE profile index must be 0-"),D(c.num(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_PROFILE_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
return Ok(c.list(&[c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_COMMAND")?,S("readProfileName"))?,v_index_123.get()]));
}
Ok(U)
}
// mchoseDecodeProfileName @ 513
fn v_mchoseDecodeProfileName_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_125=Cell::new(U);
store(&v_payload_125,arg(args,0));
{
let v_end_126=Cell::new(U);
let v_name_127=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_125.get(),S("length"))?,D(2.0))<0.0)){return Ok(Null);}
store(&v_end_126,D(1.0));
{'v_loop_128: while c.truth({let left=B(c.cmp(v_end_126.get(),c.get(v_payload_125.get(),S("length"))?)<0.0);if c.truth(left){B(!c.eq(c.get(v_payload_125.get(),v_end_126.get())?,D(0.0)))}else{left}}){c.step()?;'v_loop_128_next: {let _={let old=v_end_126.get();let new=c.add(old,D(1.0));store(&v_end_126,new);new};}}}
store(&v_name_127,c.method(c.method(c.new_(c.global("TextDecoder"),&[])?,S("decode"),&[c.method(v_payload_125.get(),S("subarray"),&[D(1.0),v_end_126.get()])?])?,S("trim"),&[])?);
if c.truth(B(!c.truth(c.get(v_name_127.get(),S("length"))?))){return Ok(Null);}
return Ok(c.method(v_name_127.get(),S("replace"),&[c.load("m_mchose_index",super::m_mchose_index::init,"FACTORY_PROFILE_NAME")?,S("Default onboard $1")])?);
}
Ok(U)
}
// callback @ 163
fn v_callback_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_130=Cell::new(U);
store(&v_value_130,arg(args,0));
Ok({if c.truth(B(c.eq(v_value_130.get(),U))){D(0.0)}else{{if c.truth(v_value_130.get()){D(1.0)}else{D(2.0)}}}})
}
// callback @ 271
fn v_callback_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_132=Cell::new(U);
let v_offset_133=Cell::new(U);
store(&v_data_132,arg(args,0));
store(&v_offset_133,arg(args,1));
Ok(D((c.int({let left=c.get(v_data_132.get(),v_offset_133.get())?;if left.nil(){D(0.0)}else{left}})|c.int(D((c.int({let left=c.get(v_data_132.get(),c.add(v_offset_133.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64)))as f64))
}
