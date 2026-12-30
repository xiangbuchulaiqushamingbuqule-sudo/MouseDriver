// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// dareu/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_dareu_index","assertAddress",c.func(v_assertAddress_1,false,None,&[]));
c.define("m_dareu_index","assertBufferRange",c.func(v_assertBufferRange_3,false,None,&[]));
c.define("m_dareu_index","frame",c.func(v_frame_6,false,None,&[]));
c.define("m_dareu_index","sealFrame",c.func(v_sealFrame_9,false,None,&[]));
c.define("m_dareu_index","dareuChecksum",c.func(v_dareuChecksum_11,false,None,&[]));
c.define("m_dareu_index","dareuWithMemoryChecksum",c.func(v_dareuWithMemoryChecksum_16,false,None,&[]));
c.define("m_dareu_index","dareuHasValidMemoryChecksum",c.func(v_dareuHasValidMemoryChecksum_19,false,None,&[]));
c.define("m_dareu_index","dareuGetDeviceInfoRequest",c.func(v_dareuGetDeviceInfoRequest_21,false,None,&[]));
c.define("m_dareu_index","dareuDecodeDeviceInfo",c.func(v_dareuDecodeDeviceInfo_23,false,None,&[]));
c.define("m_dareu_index","dareuCheckActiveRequest",c.func(v_dareuCheckActiveRequest_25,false,None,&[]));
c.define("m_dareu_index","dareuGetBatteryRequest",c.func(v_dareuGetBatteryRequest_26,false,None,&[]));
c.define("m_dareu_index","dareuGetActiveProfileRequest",c.func(v_dareuGetActiveProfileRequest_27,false,None,&[]));
c.define("m_dareu_index","dareuSetActiveProfileRequest",c.func(v_dareuSetActiveProfileRequest_28,false,None,&[]));
c.define("m_dareu_index","dareuGetMouseFirmwareRequest",c.func(v_dareuGetMouseFirmwareRequest_33,false,None,&[]));
c.define("m_dareu_index","dareuGetReceiverFirmwareRequest",c.func(v_dareuGetReceiverFirmwareRequest_34,false,None,&[]));
c.define("m_dareu_index","dareuMatchesReply",c.func(v_dareuMatchesReply_35,false,None,&[]));
c.define("m_dareu_index","dareuDecodeBattery",c.func(v_dareuDecodeBattery_38,false,None,&[]));
c.define("m_dareu_index","dareuDecodeActiveProfile",c.func(v_dareuDecodeActiveProfile_40,false,None,&[]));
c.define("m_dareu_index","dareuDecodeFirmwareVersion",c.func(v_dareuDecodeFirmwareVersion_43,false,None,&[]));
c.define("m_dareu_index","readBufferRequest",c.func(v_readBufferRequest_46,false,None,&[]));
c.define("m_dareu_index","dareuReadBufferRequests",c.func(v_dareuReadBufferRequests_50,false,None,&[]));
c.define("m_dareu_index","dareuDecodeReadBufferReply",c.func(v_dareuDecodeReadBufferReply_56,false,None,&[]));
c.define("m_dareu_index","writeBufferRequest",c.func(v_writeBufferRequest_60,false,None,&[]));
c.define("m_dareu_index","dareuWriteBufferRequests",c.func(v_dareuWriteBufferRequests_64,false,None,&[]));
c.define("m_dareu_index","dareuIsValidDpi",c.func(v_dareuIsValidDpi_70,false,None,&[]));
c.define("m_dareu_index","dareuDpiId",c.func(v_dareuDpiId_74,false,None,&[]));
c.define("m_dareu_index","dareuDpiFromId",c.func(v_dareuDpiFromId_79,false,None,&[]));
c.define("m_dareu_index","pollingRates",c.func(v_pollingRates_86,false,None,&[]));
c.define("m_dareu_index","dareuPollingRateId",c.func(v_dareuPollingRateId_88,false,None,&[]));
c.define("m_dareu_index","dareuPollingRateHz",c.func(v_dareuPollingRateHz_92,false,None,&[]));
c.define("m_dareu_index","dareuIsValidDpiLedSetting",c.func(v_dareuIsValidDpiLedSetting_100,false,None,&[]));
c.define("m_dareu_index","dareuIsValidSleepTimeout",c.func(v_dareuIsValidSleepTimeout_104,false,None,&[]));
c.define("m_dareu_index","dareuDecodeButtonAssignment",c.func(v_dareuDecodeButtonAssignment_106,false,None,&[]));
c.define("m_dareu_index","dareuEncodeButtonAssignment",c.func(v_dareuEncodeButtonAssignment_113,false,None,&[]));
c.define("m_dareu_index","dareuDecodeDpiLedState",c.func(v_dareuDecodeDpiLedState_117,false,None,&[]));
c.define("m_dareu_index","dareuEncodeDpiLedBrightness",c.func(v_dareuEncodeDpiLedBrightness_126,false,None,&[]));
c.define("m_dareu_index","DAREU_DIRECT_PRODUCT_ID",D(4375.0));
c.define("m_dareu_index","DAREU_RECEIVER_PRODUCT_ID",D(4372.0));
c.define("m_dareu_index","DAREU_A950_WING_PRODUCT_ID",D(4502.0));
c.define("m_dareu_index","DAREU_A950_WING_RECEIVER_PRODUCT_ID",D(4436.0));
c.define("m_dareu_index","DAREU_PRODUCT_IDS",c.list(&[c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DIRECT_PRODUCT_ID")?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_RECEIVER_PRODUCT_ID")?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_A950_WING_PRODUCT_ID")?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_A950_WING_RECEIVER_PRODUCT_ID")?]));
c.define("m_dareu_index","DAREU_VENDOR_ID",D(9741.0));
c.define("m_dareu_index","DAREU_RECEIVER_USAGE_PAGE",D(65285.0));
c.define("m_dareu_index","DAREU_RECEIVER_USAGE",D(0.0));
c.define("m_dareu_index","DAREU_COMMAND_USAGE_PAGE",D(65282.0));
c.define("m_dareu_index","DAREU_COMMAND_USAGE",D(2.0));
c.define("m_dareu_index","DAREU_REPORT_ID",D(8.0));
c.define("m_dareu_index","DAREU_REPORT_SIZE",D(16.0));
c.define("m_dareu_index","DAREU_MAX_BUFFER_CHUNK",D(10.0));
c.define("m_dareu_index","DAREU_MAX_BUFFER_ADDRESS",D(65535.0));
c.define("m_dareu_index","DAREU_DPI_MIN",D(100.0));
c.define("m_dareu_index","DAREU_DPI_MAX",D(26000.0));
c.define("m_dareu_index","DAREU_DPI_STEP",D(50.0));
c.define("m_dareu_index","DAREU_DEFAULT_DPI_STAGES",c.list(&[D(400.0),D(800.0),D(1600.0),D(3200.0),D(6400.0)]));
c.define("m_dareu_index","DAREU_DEFAULT_ACTIVE_DPI_STAGE",D(2.0));
c.define("m_dareu_index","DAREU_BUTTON_IDS",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0),D(6.0)]));
c.define("m_dareu_index","DAREU_PROFILE_COUNT",D(4.0));
c.define("m_dareu_index","DAREU_WIRED_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_dareu_index","DAREU_WIRELESS_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0)]));
c.define("m_dareu_index","DAREU_A950_WING_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_dareu_index","DAREU_SLEEP_TIMEOUT_SECONDS",c.list(&[D(60.0),D(180.0),D(300.0),D(600.0),D(1200.0),D(1800.0),D(2400.0),D(0.0)]));
c.define("m_dareu_index","A950_PRO_MG",c.obj(&[(S("name"),S("A950 PRO Mg")),
(S("dpiMax"),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_MAX")?),
(S("wiredPollingRates"),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_WIRED_POLLING_RATES")?),
(S("wirelessPollingRates"),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_WIRELESS_POLLING_RATES")?),
(S("buttonCount"),D(6.0)),
(S("hasDpiLed"),B(true)),
(S("profileTarget"),D(129.0))]));
c.define("m_dareu_index","A950_WING",c.obj(&[(S("name"),S("A950 Wing")),
(S("dpiMax"),D(30000.0)),
(S("wiredPollingRates"),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_A950_WING_POLLING_RATES")?),
(S("wirelessPollingRates"),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_A950_WING_POLLING_RATES")?),
(S("buttonCount"),D(5.0)),
(S("hasDpiLed"),B(false)),
(S("profileTarget"),D(1.0))]));
c.define("m_dareu_index","DAREU_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DIRECT_PRODUCT_ID")?,c.obj(&[(S("model"),S("TM271F")),
(S("name"),S("A950 PRO Mg")),
(S("transport"),S("wired")),
(S("verified"),B(false)),
(S("mouse"),c.load("m_dareu_index",super::m_dareu_index::init,"A950_PRO_MG")?)])]),c.list(&[c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_RECEIVER_PRODUCT_ID")?,c.obj(&[(S("model"),S("TM265Dongle")),
(S("name"),S("2.4G Receiver")),
(S("transport"),S("receiver")),
(S("verified"),B(true)),
(S("mouse"),c.load("m_dareu_index",super::m_dareu_index::init,"A950_PRO_MG")?)])]),c.list(&[c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_A950_WING_PRODUCT_ID")?,c.obj(&[(S("model"),S("TM275D")),
(S("name"),S("A950 Wing")),
(S("transport"),S("wired")),
(S("verified"),B(true)),
(S("mouse"),c.load("m_dareu_index",super::m_dareu_index::init,"A950_WING")?)])]),c.list(&[c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_A950_WING_RECEIVER_PRODUCT_ID")?,c.obj(&[(S("model"),S("TM275DGDongle")),
(S("name"),S("2.4G 8K Receiver")),
(S("transport"),S("receiver")),
(S("verified"),B(true)),
(S("mouse"),c.load("m_dareu_index",super::m_dareu_index::init,"A950_WING")?),
(S("pairing"),c.obj(&[(S("cid"),D(10.0)),
(S("mid"),D(13.0))]))])])])])?);
c.define("m_dareu_index","POLLING_RATE_IDS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(125.0),D(8.0)]),c.list(&[D(250.0),D(4.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(1000.0),D(1.0)]),c.list(&[D(2000.0),D(16.0)]),c.list(&[D(4000.0),D(32.0)]),c.list(&[D(8000.0),D(64.0)])])])?);
c.define("m_dareu_index","COMMAND",c.obj(&[(S("GET_DEVICE_INFO"),D(1.0)),
(S("CHECK_ACTIVE"),D(3.0)),
(S("GET_BATTERY"),D(4.0)),
(S("WRITE_BUFFER"),D(7.0)),
(S("READ_BUFFER"),D(8.0)),
(S("GET_ACTIVE_PROFILE"),D(14.0)),
(S("SET_ACTIVE_PROFILE"),D(15.0)),
(S("GET_MOUSE_FIRMWARE"),D(18.0)),
(S("GET_RECEIVER_FIRMWARE"),D(29.0))]));
c.define("m_dareu_index","DAREU_DPI_LED_EFFECTS",c.list(&[D(0.0),D(1.0),D(2.0)]));
c.define("m_dareu_index","DAREU_DPI_LED_BRIGHTNESS_RANGE",c.list(&[D(1.0),D(10.0)]));
c.define("m_dareu_index","DAREU_DPI_LED_SPEED_RANGE",c.list(&[D(1.0),D(5.0)]));
c.define("m_dareu_index","DAREU_MEMORY_ADDRESS",c.obj(&[(S("pollingRate"),D(0.0)),
(S("dpiHeader"),D(2.0)),
(S("dpiLegacyStages"),D(12.0)),
(S("buttonAssignments"),D(96.0)),
(S("dpiLed"),D(76.0)),
(S("dpiLedEnabled"),D(82.0)),
(S("dpiLedSleep"),D(173.0)),
(S("sleepEnabled"),D(181.0)),
(S("sleepTimeout"),D(183.0)),
(S("dpiExtendedStages"),D(6912.0))]));
c.define("m_dareu_index","DAREU_BUTTONS",c.list(&[c.obj(&[(S("id"),D(1.0)),
(S("name"),S("Left"))]),c.obj(&[(S("id"),D(2.0)),
(S("name"),S("Right"))]),c.obj(&[(S("id"),D(3.0)),
(S("name"),S("Middle"))]),c.obj(&[(S("id"),D(4.0)),
(S("name"),S("Back"))]),c.obj(&[(S("id"),D(5.0)),
(S("name"),S("Forward"))]),c.obj(&[(S("id"),D(6.0)),
(S("name"),S("DPI"))])]));
c.define("m_dareu_index","DAREU_BUTTON_ACTIONS",c.list(&[S("Left Click"),S("Right Click"),S("Middle Click"),S("Back"),S("Forward"),S("DPI Cycle"),S("DPI Up"),S("DPI Down")]));
c.define("m_dareu_index","BUTTON_MASKS",c.new_(c.global("Map"),&[c.list(&[c.list(&[S("Left Click"),D(1.0)]),c.list(&[S("Right Click"),D(2.0)]),c.list(&[S("Middle Click"),D(4.0)]),c.list(&[S("Back"),D(8.0)]),c.list(&[S("Forward"),D(16.0)])])])?);
c.define("m_dareu_index","DPI_BUTTON_ACTIONS",c.new_(c.global("Map"),&[c.list(&[c.list(&[S("DPI Cycle"),D(1.0)]),c.list(&[S("DPI Up"),D(2.0)]),c.list(&[S("DPI Down"),D(3.0)])])])?);
Ok(U)
}
// assertAddress @ 139
fn v_assertAddress_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_2=Cell::new(U);
store(&v_address_2,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_address_2.get()])?));if !c.truth(left){B(c.cmp(v_address_2.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_address_2.get(),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MAX_BUFFER_ADDRESS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Dareu buffer address must be an integer from 0 to "),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MAX_BUFFER_ADDRESS")?,S(".")])])?);
}}
}
Ok(U)
}
// assertBufferRange @ 144
fn v_assertBufferRange_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_4=Cell::new(U);
let v_length_5=Cell::new(U);
store(&v_address_4,arg(args,0));
store(&v_length_5,arg(args,1));
{

let _=c.call(c.load("m_dareu_index",super::m_dareu_index::init,"assertAddress")?,U,&[v_address_4.get()])?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_length_5.get()])?));if !c.truth(left){B(c.cmp(v_length_5.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.add(v_address_4.get(),v_length_5.get()),c.add(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MAX_BUFFER_ADDRESS")?,D(1.0)))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Dareu buffer range must stay within the 16-bit address space.")])?);
}}
}
Ok(U)
}
// frame @ 150
fn v_frame_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_7=Cell::new(U);
store(&v_command_7,arg(args,0));
{
let v_full_8=Cell::new(U);
store(&v_full_8,c.new_(c.global("Uint8Array"),&[c.add(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_REPORT_SIZE")?,D(1.0))])?);
let _={let obj=v_full_8.get();let key=D(0.0);c.set(obj,key,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_REPORT_ID")?)?};
let _={let obj=v_full_8.get();let key=D(1.0);c.set(obj,key,v_command_7.get())?};
return Ok(v_full_8.get());
}
Ok(U)
}
// sealFrame @ 156
fn v_sealFrame_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_full_10=Cell::new(U);
store(&v_full_10,arg(args,0));
{

let _={let obj=v_full_10.get();let key=D(c.num(c.get(v_full_10.get(),S("length"))?)-c.num(D(1.0)));c.set(obj,key,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuChecksum")?,U,&[v_full_10.get()])?)?};
return Ok(c.method(v_full_10.get(),S("slice"),&[D(1.0)])?);
}
Ok(U)
}
// dareuChecksum @ 164
fn v_dareuChecksum_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_12=Cell::new(U);
store(&v_bytes_12,arg(args,0));
{
let v_sum_13=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_bytes_12.get(),S("length"))?,D(2.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[S("Dareu checksum needs a payload byte and checksum slot.")])?);}
store(&v_sum_13,D(0.0));
{let v_index_15=Cell::new(U);store(&v_index_15,D(0.0));'v_loop_14: while c.truth(B(c.cmp(v_index_15.get(),D(c.num(c.get(v_bytes_12.get(),S("length"))?)-c.num(D(1.0))))<0.0)){c.step()?;'v_loop_14_next: {let _={let old=v_sum_13.get();let new=c.add(old,c.get(v_bytes_12.get(),v_index_15.get())?);store(&v_sum_13,new);new};}let _={let old=v_index_15.get();let new=c.add(old,D(1.0));store(&v_index_15,new);old};}}
return Ok(D((c.int({if c.truth(B(c.cmp(v_sum_13.get(),D(55.0))<0.0)){D(c.num(D(85.0))-c.num(v_sum_13.get()))}else{D(c.num(D(341.0))-c.num(v_sum_13.get()))}})&c.int(D(255.0)))as f64));
}
Ok(U)
}
// dareuWithMemoryChecksum @ 173
fn v_dareuWithMemoryChecksum_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_17=Cell::new(U);
store(&v_data_17,arg(args,0));
{
let v_result_18=Cell::new(U);
store(&v_result_18,c.new_(c.global("Uint8Array"),&[c.add(c.get(v_data_17.get(),S("length"))?,D(1.0))])?);
let _=c.method(v_result_18.get(),S("set"),&[v_data_17.get()])?;
let _={let obj=v_result_18.get();let key=D(c.num(c.get(v_result_18.get(),S("length"))?)-c.num(D(1.0)));c.set(obj,key,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuChecksum")?,U,&[v_result_18.get()])?)?};
return Ok(v_result_18.get());
}
Ok(U)
}
// dareuHasValidMemoryChecksum @ 179
fn v_dareuHasValidMemoryChecksum_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_20=Cell::new(U);
store(&v_bytes_20,arg(args,0));
{

return Ok({let left=B(c.cmp(c.get(v_bytes_20.get(),S("length"))?,D(2.0))>=0.0);if c.truth(left){B(c.eq(c.get(v_bytes_20.get(),D(c.num(c.get(v_bytes_20.get(),S("length"))?)-c.num(D(1.0))))?,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuChecksum")?,U,&[v_bytes_20.get()])?))}else{left}});
}
Ok(U)
}
// dareuGetDeviceInfoRequest @ 186
fn v_dareuGetDeviceInfoRequest_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_full_22=Cell::new(U);
store(&v_full_22,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"frame")?,U,&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"COMMAND")?,S("GET_DEVICE_INFO"))?])?);
let _={let obj=v_full_22.get();let key=D(5.0);c.set(obj,key,D(8.0))?};
return Ok(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"sealFrame")?,U,&[v_full_22.get()])?);
}
Ok(U)
}
// dareuDecodeDeviceInfo @ 192
fn v_dareuDecodeDeviceInfo_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_24=Cell::new(U);
store(&v_reply_24,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.eq(c.get(v_reply_24.get(),S("length"))?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_REPORT_SIZE")?));if !c.truth(left){B(!c.eq(c.get(v_reply_24.get(),D(0.0))?,c.get(c.load("m_dareu_index",super::m_dareu_index::init,"COMMAND")?,S("GET_DEVICE_INFO"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_reply_24.get(),D(1.0))?,D(0.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_reply_24.get(),D(4.0))?,D(8.0)))}else{left}}){{

return Ok(Null);
}}
return Ok(c.obj(&[(S("cid"),c.get(v_reply_24.get(),D(9.0))?),
(S("mid"),c.get(v_reply_24.get(),D(10.0))?)]));
}
Ok(U)
}
// dareuCheckActiveRequest @ 199
fn v_dareuCheckActiveRequest_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"sealFrame")?,U,&[c.call(c.load("m_dareu_index",super::m_dareu_index::init,"frame")?,U,&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"COMMAND")?,S("CHECK_ACTIVE"))?])?])?);
}
Ok(U)
}
// dareuGetBatteryRequest @ 203
fn v_dareuGetBatteryRequest_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"sealFrame")?,U,&[c.call(c.load("m_dareu_index",super::m_dareu_index::init,"frame")?,U,&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"COMMAND")?,S("GET_BATTERY"))?])?])?);
}
Ok(U)
}
// dareuGetActiveProfileRequest @ 207
fn v_dareuGetActiveProfileRequest_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"sealFrame")?,U,&[c.call(c.load("m_dareu_index",super::m_dareu_index::init,"frame")?,U,&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"COMMAND")?,S("GET_ACTIVE_PROFILE"))?])?])?);
}
Ok(U)
}
// dareuSetActiveProfileRequest @ 214
fn v_dareuSetActiveProfileRequest_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_29=Cell::new(U);
let v_target_30=Cell::new(U);
store(&v_profile_29,arg(args,0));
let v_v_31=arg(args,1);store(&v_target_30,if v_v_31.undef(){D(129.0)}else{v_v_31});
{
let v_full_32=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_29.get()])?));if !c.truth(left){B(c.cmp(v_profile_29.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_29.get(),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_PROFILE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Dareu profile must be between 1 and "),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_PROFILE_COUNT")?,S(".")])])?);
}}
store(&v_full_32,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"frame")?,U,&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"COMMAND")?,S("SET_ACTIVE_PROFILE"))?])?);
let _={let obj=v_full_32.get();let key=D(5.0);c.set(obj,key,v_target_30.get())?};
let _={let obj=v_full_32.get();let key=D(6.0);c.set(obj,key,D(c.num(v_profile_29.get())-c.num(D(1.0))))?};
return Ok(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"sealFrame")?,U,&[v_full_32.get()])?);
}
Ok(U)
}
// dareuGetMouseFirmwareRequest @ 224
fn v_dareuGetMouseFirmwareRequest_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"sealFrame")?,U,&[c.call(c.load("m_dareu_index",super::m_dareu_index::init,"frame")?,U,&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"COMMAND")?,S("GET_MOUSE_FIRMWARE"))?])?])?);
}
Ok(U)
}
// dareuGetReceiverFirmwareRequest @ 228
fn v_dareuGetReceiverFirmwareRequest_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"sealFrame")?,U,&[c.call(c.load("m_dareu_index",super::m_dareu_index::init,"frame")?,U,&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"COMMAND")?,S("GET_RECEIVER_FIRMWARE"))?])?])?);
}
Ok(U)
}
// dareuMatchesReply @ 232
fn v_dareuMatchesReply_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_36=Cell::new(U);
let v_reply_37=Cell::new(U);
store(&v_request_36,arg(args,0));
store(&v_reply_37,arg(args,1));
{

if c.truth({let left={let left={let left=B(!c.eq(c.get(v_request_36.get(),S("length"))?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_REPORT_SIZE")?));if !c.truth(left){B(!c.eq(c.get(v_reply_37.get(),S("length"))?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_REPORT_SIZE")?))}else{left}};if !c.truth(left){B(c.eq(c.get(v_reply_37.get(),D(0.0))?,D(10.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_request_36.get(),D(0.0))?,c.get(v_reply_37.get(),D(0.0))?))}else{left}}){{

return Ok(B(false));
}}
return Ok({let left=B(!c.eq(c.get(v_request_36.get(),D(0.0))?,c.get(c.load("m_dareu_index",super::m_dareu_index::init,"COMMAND")?,S("READ_BUFFER"))?));if !c.truth(left){{let left={let left=B(c.eq(c.get(v_request_36.get(),D(2.0))?,c.get(v_reply_37.get(),D(2.0))?));if c.truth(left){B(c.eq(c.get(v_request_36.get(),D(3.0))?,c.get(v_reply_37.get(),D(3.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_request_36.get(),D(4.0))?,c.get(v_reply_37.get(),D(4.0))?))}else{left}}}else{left}});
}
Ok(U)
}
// dareuDecodeBattery @ 243
fn v_dareuDecodeBattery_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_39=Cell::new(U);
store(&v_reply_39,arg(args,0));
{

if c.truth({let left={let left=B(!c.eq(c.get(v_reply_39.get(),S("length"))?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_REPORT_SIZE")?));if !c.truth(left){B(!c.eq(c.get(v_reply_39.get(),D(0.0))?,c.get(c.load("m_dareu_index",super::m_dareu_index::init,"COMMAND")?,S("GET_BATTERY"))?))}else{left}};if !c.truth(left){B(c.cmp(c.get(v_reply_39.get(),D(5.0))?,D(100.0))>0.0)}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("percent"),c.get(v_reply_39.get(),D(5.0))?),
(S("status"),c.get(v_reply_39.get(),D(6.0))?)]));
}
Ok(U)
}
// dareuDecodeActiveProfile @ 248
fn v_dareuDecodeActiveProfile_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_41=Cell::new(U);
store(&v_reply_41,arg(args,0));
{
let v_profile_42=Cell::new(U);
store(&v_profile_42,c.get(v_reply_41.get(),D(5.0))?);
return Ok({if c.truth({let left={let left={let left=B(c.eq(c.get(v_reply_41.get(),S("length"))?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_REPORT_SIZE")?));if c.truth(left){B(c.eq(c.get(v_reply_41.get(),D(0.0))?,c.get(c.load("m_dareu_index",super::m_dareu_index::init,"COMMAND")?,S("GET_ACTIVE_PROFILE"))?))}else{left}};if c.truth(left){B(!c.eq(v_profile_42.get(),U))}else{left}};if c.truth(left){B(c.cmp(v_profile_42.get(),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_PROFILE_COUNT")?)<0.0)}else{left}}){c.add(v_profile_42.get(),D(1.0))}else{Null}});
}
Ok(U)
}
// dareuDecodeFirmwareVersion @ 262
fn v_dareuDecodeFirmwareVersion_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_44=Cell::new(U);
let v_command_45=Cell::new(U);
store(&v_reply_44,arg(args,0));
store(&v_command_45,arg(args,1));
{

if c.truth({let left={let left=B(!c.eq(c.get(v_reply_44.get(),S("length"))?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_REPORT_SIZE")?));if !c.truth(left){B(!c.eq(c.get(v_reply_44.get(),D(0.0))?,v_command_45.get()))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_reply_44.get(),D(1.0))?,D(0.0)))}else{left}}){return Ok(Null);}
return Ok(D((c.int(D((c.int(c.get(v_reply_44.get(),D(5.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_reply_44.get(),D(6.0))?))as f64));
}
Ok(U)
}
// readBufferRequest @ 267
fn v_readBufferRequest_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_47=Cell::new(U);
let v_length_48=Cell::new(U);
store(&v_address_47,arg(args,0));
store(&v_length_48,arg(args,1));
{
let v_full_49=Cell::new(U);
let _=c.call(c.load("m_dareu_index",super::m_dareu_index::init,"assertBufferRange")?,U,&[v_address_47.get(),v_length_48.get()])?;
if c.truth(B(c.cmp(v_length_48.get(),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MAX_BUFFER_CHUNK")?)>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Dareu buffer requests may read at most "),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MAX_BUFFER_CHUNK")?,S(" bytes.")])])?);
}}
store(&v_full_49,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"frame")?,U,&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"COMMAND")?,S("READ_BUFFER"))?])?);
let _={let obj=v_full_49.get();let key=D(3.0);c.set(obj,key,D((c.int(v_address_47.get())>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=v_full_49.get();let key=D(4.0);c.set(obj,key,D((c.int(v_address_47.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_full_49.get();let key=D(5.0);c.set(obj,key,v_length_48.get())?};
return Ok(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"sealFrame")?,U,&[v_full_49.get()])?);
}
Ok(U)
}
// dareuReadBufferRequests @ 279
fn v_dareuReadBufferRequests_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_51=Cell::new(U);
let v_length_52=Cell::new(U);
store(&v_address_51,arg(args,0));
store(&v_length_52,arg(args,1));
{
let v_requests_53=Cell::new(U);
let _=c.call(c.load("m_dareu_index",super::m_dareu_index::init,"assertBufferRange")?,U,&[v_address_51.get(),v_length_52.get()])?;
store(&v_requests_53,c.list(&[]));
{let v_offset_55=Cell::new(U);store(&v_offset_55,D(0.0));'v_loop_54: while c.truth(B(c.cmp(v_offset_55.get(),v_length_52.get())<0.0)){c.step()?;'v_loop_54_next: {{

let _=c.method(v_requests_53.get(),S("push"),&[c.call(c.load("m_dareu_index",super::m_dareu_index::init,"readBufferRequest")?,U,&[c.add(v_address_51.get(),v_offset_55.get()),c.method(c.global("Math"),S("min"),&[c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MAX_BUFFER_CHUNK")?,D(c.num(v_length_52.get())-c.num(v_offset_55.get()))])?])?])?;
}}let _={let old=v_offset_55.get();let new=c.add(old,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MAX_BUFFER_CHUNK")?);store(&v_offset_55,new);new};}}
return Ok(v_requests_53.get());
}
Ok(U)
}
// dareuDecodeReadBufferReply @ 288
fn v_dareuDecodeReadBufferReply_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_57=Cell::new(U);
let v_reply_58=Cell::new(U);
store(&v_request_57,arg(args,0));
store(&v_reply_58,arg(args,1));
{
let v_length_59=Cell::new(U);
if c.truth({let left=B(!c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuMatchesReply")?,U,&[v_request_57.get(),v_reply_58.get()])?));if !c.truth(left){B(!c.eq(c.get(v_request_57.get(),D(0.0))?,c.get(c.load("m_dareu_index",super::m_dareu_index::init,"COMMAND")?,S("READ_BUFFER"))?))}else{left}}){return Ok(Null);}
store(&v_length_59,c.get(v_request_57.get(),D(4.0))?);
if c.truth({let left={let left=B(c.cmp(v_length_59.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_length_59.get(),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MAX_BUFFER_CHUNK")?)>0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_reply_58.get(),S("length"))?,c.add(D(5.0),v_length_59.get()))<0.0)}else{left}}){return Ok(Null);}
return Ok(c.method(v_reply_58.get(),S("slice"),&[D(5.0),c.add(D(5.0),v_length_59.get())])?);
}
Ok(U)
}
// writeBufferRequest @ 296
fn v_writeBufferRequest_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_61=Cell::new(U);
let v_data_62=Cell::new(U);
store(&v_address_61,arg(args,0));
store(&v_data_62,arg(args,1));
{
let v_full_63=Cell::new(U);
let _=c.call(c.load("m_dareu_index",super::m_dareu_index::init,"assertBufferRange")?,U,&[v_address_61.get(),c.get(v_data_62.get(),S("length"))?])?;
if c.truth(B(c.cmp(c.get(v_data_62.get(),S("length"))?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MAX_BUFFER_CHUNK")?)>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Dareu buffer requests may write at most "),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MAX_BUFFER_CHUNK")?,S(" bytes.")])])?);
}}
store(&v_full_63,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"frame")?,U,&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"COMMAND")?,S("WRITE_BUFFER"))?])?);
let _={let obj=v_full_63.get();let key=D(3.0);c.set(obj,key,D((c.int(v_address_61.get())>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=v_full_63.get();let key=D(4.0);c.set(obj,key,D((c.int(v_address_61.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_full_63.get();let key=D(5.0);c.set(obj,key,c.get(v_data_62.get(),S("length"))?)?};
let _=c.method(v_full_63.get(),S("set"),&[v_data_62.get(),D(6.0)])?;
return Ok(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"sealFrame")?,U,&[v_full_63.get()])?);
}
Ok(U)
}
// dareuWriteBufferRequests @ 309
fn v_dareuWriteBufferRequests_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_65=Cell::new(U);
let v_data_66=Cell::new(U);
store(&v_address_65,arg(args,0));
store(&v_data_66,arg(args,1));
{
let v_requests_67=Cell::new(U);
let _=c.call(c.load("m_dareu_index",super::m_dareu_index::init,"assertBufferRange")?,U,&[v_address_65.get(),c.get(v_data_66.get(),S("length"))?])?;
store(&v_requests_67,c.list(&[]));
{let v_offset_69=Cell::new(U);store(&v_offset_69,D(0.0));'v_loop_68: while c.truth(B(c.cmp(v_offset_69.get(),c.get(v_data_66.get(),S("length"))?)<0.0)){c.step()?;'v_loop_68_next: {{

let _=c.method(v_requests_67.get(),S("push"),&[c.call(c.load("m_dareu_index",super::m_dareu_index::init,"writeBufferRequest")?,U,&[c.add(v_address_65.get(),v_offset_69.get()),c.method(v_data_66.get(),S("slice"),&[v_offset_69.get(),c.add(v_offset_69.get(),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MAX_BUFFER_CHUNK")?)])?])?])?;
}}let _={let old=v_offset_69.get();let new=c.add(old,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MAX_BUFFER_CHUNK")?);store(&v_offset_69,new);new};}}
return Ok(v_requests_67.get());
}
Ok(U)
}
// dareuIsValidDpi @ 318
fn v_dareuIsValidDpi_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_71=Cell::new(U);
let v_maxDpi_72=Cell::new(U);
store(&v_dpi_71,arg(args,0));
let v_v_73=arg(args,1);store(&v_maxDpi_72,if v_v_73.undef(){c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_MAX")?}else{v_v_73});
{

return Ok({let left={let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_dpi_71.get()])?;if c.truth(left){B(c.cmp(v_dpi_71.get(),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_MIN")?)>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_dpi_71.get(),v_maxDpi_72.get())<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(D(c.num(v_dpi_71.get())-c.num(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_MIN")?)))%c.num(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_STEP")?)),D(0.0)))}else{left}});
}
Ok(U)
}
// dareuDpiId @ 325
fn v_dareuDpiId_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_75=Cell::new(U);
let v_maxDpi_76=Cell::new(U);
store(&v_dpi_75,arg(args,0));
let v_v_77=arg(args,1);store(&v_maxDpi_76,if v_v_77.undef(){c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_MAX")?}else{v_v_77});
{
let v_index_78=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuIsValidDpi")?,U,&[v_dpi_75.get(),v_maxDpi_76.get()])?))){return Ok(Null);}
store(&v_index_78,D(c.num(D(c.num(v_dpi_75.get())/c.num(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_STEP")?)))-c.num(D(1.0))));
return Ok({if c.truth(B(c.cmp(v_index_78.get(),D(256.0))<0.0)){v_index_78.get()}else{{if c.truth(B(c.cmp(v_index_78.get(),D(512.0))<0.0)){D((c.int(D(c.num(v_index_78.get())-c.num(D(256.0))))|c.int(D(17408.0)))as f64)}else{D((c.int(D(c.num(v_index_78.get())-c.num(D(512.0))))|c.int(D(34816.0)))as f64)}}}});
}
Ok(U)
}
// dareuDpiFromId @ 332
fn v_dareuDpiFromId_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_80=Cell::new(U);
let v_maxDpi_81=Cell::new(U);
store(&v_id_80,arg(args,0));
let v_v_82=arg(args,1);store(&v_maxDpi_81,if v_v_82.undef(){c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_MAX")?}else{v_v_82});
{
let v_high_83=Cell::new(U);
let v_index_84=Cell::new(U);
let v_dpi_85=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_id_80.get()])?));if !c.truth(left){B(c.cmp(v_id_80.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_id_80.get(),D(65535.0))>0.0)}else{left}}){return Ok(Null);}
store(&v_high_83,D((c.int(v_id_80.get())>>(c.int(D(8.0))&31))as f64));
store(&v_index_84,{if c.truth(B(c.eq(v_high_83.get(),D(0.0)))){v_id_80.get()}else{{if c.truth(B(c.eq(v_high_83.get(),D(68.0)))){c.add(D(256.0),D((c.int(v_id_80.get())&c.int(D(255.0)))as f64))}else{{if c.truth(B(c.eq(v_high_83.get(),D(136.0)))){c.add(D(512.0),D((c.int(v_id_80.get())&c.int(D(255.0)))as f64))}else{D(-c.num(D(1.0)))}}}}}});
store(&v_dpi_85,D(c.num(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_STEP")?)*c.num(c.add(v_index_84.get(),D(1.0)))));
return Ok({if c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuIsValidDpi")?,U,&[v_dpi_85.get(),v_maxDpi_81.get()])?){v_dpi_85.get()}else{Null}});
}
Ok(U)
}
// pollingRates @ 340
fn v_pollingRates_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_supported_87=Cell::new(U);
store(&v_supported_87,arg(args,0));
{

return Ok({if c.truth(B(c.eq(v_supported_87.get(),S("wired")))){c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_WIRED_POLLING_RATES")?}else{{if c.truth(B(c.eq(v_supported_87.get(),S("receiver")))){c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_WIRELESS_POLLING_RATES")?}else{v_supported_87.get()}}}});
}
Ok(U)
}
// dareuPollingRateId @ 345
fn v_dareuPollingRateId_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_89=Cell::new(U);
let v_supported_90=Cell::new(U);
store(&v_hz_89,arg(args,0));
store(&v_supported_90,arg(args,1));
{
let v_id_91=Cell::new(U);
store(&v_id_91,c.method(c.load("m_dareu_index",super::m_dareu_index::init,"POLLING_RATE_IDS")?,S("get"),&[v_hz_89.get()])?);
return Ok({if c.truth({let left=B(!c.eq(v_id_91.get(),U));if c.truth(left){c.method(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"pollingRates")?,U,&[v_supported_90.get()])?,S("includes"),&[v_hz_89.get()])?}else{left}}){v_id_91.get()}else{Null}});
}
Ok(U)
}
// dareuPollingRateHz @ 349
fn v_dareuPollingRateHz_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_93=Cell::new(U);
let v_supported_94=Cell::new(U);
store(&v_id_93,arg(args,0));
store(&v_supported_94,arg(args,1));
{
let v_rates_95=Cell::new(U);
store(&v_rates_95,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"pollingRates")?,U,&[v_supported_94.get()])?);
{'v_loop_96: for elem in c.items(c.load("m_dareu_index",super::m_dareu_index::init,"POLLING_RATE_IDS")?)?{c.step()?;let v_hz_97=Cell::new(U);
let v_candidate_98=Cell::new(U);let v_v_99=elem;store(&v_hz_97,c.get(v_v_99,D(0.0))?);store(&v_candidate_98,c.get(v_v_99,D(1.0))?);'v_loop_96_next: {{

if c.truth({let left=B(c.eq(v_candidate_98.get(),v_id_93.get()));if c.truth(left){c.method(v_rates_95.get(),S("includes"),&[v_hz_97.get()])?}else{left}}){return Ok(v_hz_97.get());}
}}}}
return Ok(Null);
}
Ok(U)
}
// dareuIsValidDpiLedSetting @ 357
fn v_dareuIsValidDpiLedSetting_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_101=Cell::new(U);
let v_brightness_102=Cell::new(U);
let v_speed_103=Cell::new(U);
store(&v_effect_101,arg(args,0));
store(&v_brightness_102,arg(args,1));
store(&v_speed_103,arg(args,2));
{

return Ok({let left={let left={let left={let left={let left={let left=c.method(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_LED_EFFECTS")?,S("includes"),&[v_effect_101.get()])?;if c.truth(left){c.method(c.global("Number"),S("isInteger"),&[v_brightness_102.get()])?}else{left}};if c.truth(left){B(c.cmp(v_brightness_102.get(),c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_LED_BRIGHTNESS_RANGE")?,D(0.0))?)>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_brightness_102.get(),c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_LED_BRIGHTNESS_RANGE")?,D(1.0))?)<=0.0)}else{left}};if c.truth(left){c.method(c.global("Number"),S("isInteger"),&[v_speed_103.get()])?}else{left}};if c.truth(left){B(c.cmp(v_speed_103.get(),c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_LED_SPEED_RANGE")?,D(0.0))?)>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_speed_103.get(),c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_LED_SPEED_RANGE")?,D(1.0))?)<=0.0)}else{left}});
}
Ok(U)
}
// dareuIsValidSleepTimeout @ 366
fn v_dareuIsValidSleepTimeout_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_105=Cell::new(U);
store(&v_seconds_105,arg(args,0));
{

return Ok(c.method(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_SLEEP_TIMEOUT_SECONDS")?,S("includes"),&[v_seconds_105.get()])?);
}
Ok(U)
}
// dareuDecodeButtonAssignment @ 370
fn v_dareuDecodeButtonAssignment_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_record_107=Cell::new(U);
store(&v_record_107,arg(args,0));
{
let v_actions_108=Cell::new(U);
if c.truth({let left={let left=B(!c.eq(c.get(v_record_107.get(),S("length"))?,D(4.0)));if !c.truth(left){B(!c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuHasValidMemoryChecksum")?,U,&[v_record_107.get()])?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_record_107.get(),D(2.0))?,D(0.0)))}else{left}}){{

return Ok(Null);
}}
store(&v_actions_108,{if c.truth(B(c.eq(c.get(v_record_107.get(),D(0.0))?,D(1.0)))){c.load("m_dareu_index",super::m_dareu_index::init,"BUTTON_MASKS")?}else{{if c.truth(B(c.eq(c.get(v_record_107.get(),D(0.0))?,D(2.0)))){c.load("m_dareu_index",super::m_dareu_index::init,"DPI_BUTTON_ACTIONS")?}else{Null}}}});
if c.truth(B(!c.truth(v_actions_108.get()))){return Ok(Null);}
{'v_loop_109: for elem in c.items(v_actions_108.get())?{c.step()?;let v_action_110=Cell::new(U);
let v_value_111=Cell::new(U);let v_v_112=elem;store(&v_action_110,c.get(v_v_112,D(0.0))?);store(&v_value_111,c.get(v_v_112,D(1.0))?);'v_loop_109_next: {{

if c.truth(B(c.eq(c.get(v_record_107.get(),D(1.0))?,v_value_111.get()))){return Ok(v_action_110.get());}
}}}}
return Ok(Null);
}
Ok(U)
}
// dareuEncodeButtonAssignment @ 384
fn v_dareuEncodeButtonAssignment_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_114=Cell::new(U);
store(&v_action_114,arg(args,0));
{
let v_mask_115=Cell::new(U);
let v_dpiAction_116=Cell::new(U);
store(&v_mask_115,c.method(c.load("m_dareu_index",super::m_dareu_index::init,"BUTTON_MASKS")?,S("get"),&[v_action_114.get()])?);
if c.truth(B(!c.eq(v_mask_115.get(),U))){return Ok(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuWithMemoryChecksum")?,U,&[c.new_(c.global("Uint8Array"),&[c.list(&[D(1.0),v_mask_115.get(),D(0.0)])])?])?);}
store(&v_dpiAction_116,c.method(c.load("m_dareu_index",super::m_dareu_index::init,"DPI_BUTTON_ACTIONS")?,S("get"),&[v_action_114.get()])?);
return Ok({if c.truth(B(c.eq(v_dpiAction_116.get(),U))){Null}else{c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuWithMemoryChecksum")?,U,&[c.new_(c.global("Uint8Array"),&[c.list(&[D(2.0),v_dpiAction_116.get(),D(0.0)])])?])?}});
}
Ok(U)
}
// dareuDecodeDpiLedState @ 392
fn v_dareuDecodeDpiLedState_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buffer_118=Cell::new(U);
store(&v_buffer_118,arg(args,0));
{
let v_enabled_119=Cell::new(U);
let v_rawMode_120=Cell::new(U);
let v_mode_121=Cell::new(U);
let v_brightness_122=Cell::new(U);
let v_speed_123=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_buffer_118.get(),S("length"))?,D(8.0)))){return Ok(Null);}
{let v_offset_125=Cell::new(U);store(&v_offset_125,D(0.0));'v_loop_124: while c.truth(B(c.cmp(v_offset_125.get(),c.get(v_buffer_118.get(),S("length"))?)<0.0)){c.step()?;'v_loop_124_next: {{

if c.truth(B(!c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuHasValidMemoryChecksum")?,U,&[c.method(v_buffer_118.get(),S("slice"),&[v_offset_125.get(),c.add(v_offset_125.get(),D(2.0))])?])?))){return Ok(Null);}
}}let _={let old=v_offset_125.get();let new=c.add(old,D(2.0));store(&v_offset_125,new);new};}}
store(&v_enabled_119,c.get(v_buffer_118.get(),D(6.0))?);
store(&v_rawMode_120,c.get(v_buffer_118.get(),D(0.0))?);
store(&v_mode_121,{if c.truth(B(c.eq(v_enabled_119.get(),D(0.0)))){D(0.0)}else{{if c.truth({let left=B(c.eq(v_rawMode_120.get(),D(1.0)));if !c.truth(left){B(c.eq(v_rawMode_120.get(),D(2.0)))}else{left}}){v_rawMode_120.get()}else{Null}}}});
store(&v_brightness_122,c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(c.get(v_buffer_118.get(),D(2.0))?)*c.num(D(10.0))))/c.num(D(255.0)))])?);
store(&v_speed_123,c.get(v_buffer_118.get(),D(4.0))?);
if c.truth({let left=B(c.eq(v_mode_121.get(),Null));if !c.truth(left){B(!c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuIsValidDpiLedSetting")?,U,&[v_mode_121.get(),v_brightness_122.get(),v_speed_123.get()])?))}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("mode"),v_mode_121.get()),
(S("brightness"),v_brightness_122.get()),
(S("speed"),v_speed_123.get())]));
}
Ok(U)
}
// dareuEncodeDpiLedBrightness @ 408
fn v_dareuEncodeDpiLedBrightness_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_brightness_127=Cell::new(U);
store(&v_brightness_127,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_brightness_127.get()])?));if !c.truth(left){B(c.cmp(v_brightness_127.get(),c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_LED_BRIGHTNESS_RANGE")?,D(0.0))?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_brightness_127.get(),c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_LED_BRIGHTNESS_RANGE")?,D(1.0))?)>0.0)}else{left}}){return Ok(Null);}
return Ok(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuWithMemoryChecksum")?,U,&[c.new_(c.global("Uint8Array"),&[c.list(&[c.method(c.global("Math"),S("floor"),&[D(c.num(D(c.num(D(255.0))*c.num(v_brightness_127.get())))/c.num(D(10.0)))])?])])?])?);
}
Ok(U)
}
