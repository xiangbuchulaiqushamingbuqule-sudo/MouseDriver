// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// angry-miao/am35.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_angry_miao_am35","am35Product",c.func(v_am35Product_1,false,None,&[]));
c.define("m_angry_miao_am35","am35IsReceiver",c.func(v_am35IsReceiver_4,false,None,&[]));
c.define("m_angry_miao_am35","am35Frame",c.func(v_am35Frame_7,false,None,&[]));
c.define("m_angry_miao_am35","am35Reports",c.func(v_am35Reports_15,false,None,&[]));
c.define("m_angry_miao_am35","am35ParseFrame",c.func(v_am35ParseFrame_26,false,None,&[]));
c.define("m_angry_miao_am35","am35ParseFrames",c.func(v_am35ParseFrames_29,false,None,&[]));
c.define("m_angry_miao_am35","am35ReportChunk",c.func(v_am35ReportChunk_35,false,None,&[]));
c.define("m_angry_miao_am35","am35IsVersionAck",c.func(v_am35IsVersionAck_40,false,None,&[]));
c.define("m_angry_miao_am35","am35DecodeDeviceList",c.func(v_am35DecodeDeviceList_42,false,None,&[]));
c.define("m_angry_miao_am35","splitSleep",c.func(v_splitSleep_47,false,None,&[]));
c.define("m_angry_miao_am35","am35EncodeSleep",c.func(v_am35EncodeSleep_50,false,None,&[]));
c.define("m_angry_miao_am35","am35DecodeSleep",c.func(v_am35DecodeSleep_57,false,None,&[]));
c.define("m_angry_miao_am35","am35DecodeDpi",c.func(v_am35DecodeDpi_66,false,None,&[]));
c.define("m_angry_miao_am35","am35DecodeBattery",c.func(v_am35DecodeBattery_77,false,None,&[]));
c.define("m_angry_miao_am35","am35DecodeVersion",c.func(v_am35DecodeVersion_83,false,None,&[]));
c.define("m_angry_miao_am35","am35DecodeNvData",c.func(v_am35DecodeNvData_90,false,None,&[]));
c.define("m_angry_miao_am35","am35DecodeMouseLight",c.func(v_am35DecodeMouseLight_95,false,None,&[]));
c.define("m_angry_miao_am35","am35HueFromColor",c.func(v_am35HueFromColor_97,false,None,&[]));
c.define("m_angry_miao_am35","am35ColorFromHue",c.func(v_am35ColorFromHue_108,false,None,&[]));
c.define("m_angry_miao_am35","am35DecodeReceiverLight",c.func(v_am35DecodeReceiverLight_115,false,None,&[]));
c.define("m_angry_miao_am35","am35EncodeReceiverLight",c.func(v_am35EncodeReceiverLight_120,false,None,&[]));
c.define("m_angry_miao_am35","am35EncodeButtonAction",c.func(v_am35EncodeButtonAction_131,false,None,&[]));
c.define("m_angry_miao_am35","am35DecodeButtonAction",c.func(v_am35DecodeButtonAction_139,false,None,&[]));
c.define("m_angry_miao_am35","rgb",c.func(v_rgb_151,false,None,&[]));
c.define("m_angry_miao_am35","hex",c.func(v_hex_155,false,None,&[]));
c.define("m_angry_miao_am35","AM35_VENDOR_ID",D(3725.0));
c.define("m_angry_miao_am35","AM35_ALT_VENDOR_ID",D(13729.0));
c.define("m_angry_miao_am35","key",c.func(v_callback_159,false,Some(this),&[]));
c.define("m_angry_miao_am35","PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"key")?,U,&[c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_VENDOR_ID")?,D(2176.0)])?,c.obj(&[(S("family"),S("am35")),
(S("role"),S("either"))])]),c.list(&[c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"key")?,U,&[c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_ALT_VENDOR_ID")?,D(53.0)])?,c.obj(&[(S("family"),S("am35")),
(S("role"),S("either"))])]),c.list(&[c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"key")?,U,&[c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_VENDOR_ID")?,D(1795.0)])?,c.obj(&[(S("family"),S("am35")),
(S("role"),S("receiver"))])]),c.list(&[c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"key")?,U,&[c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_VENDOR_ID")?,D(2177.0)])?,c.obj(&[(S("family"),S("am30r2")),
(S("role"),S("mouse"))])]),c.list(&[c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"key")?,U,&[c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_VENDOR_ID")?,D(1796.0)])?,c.obj(&[(S("family"),S("am30r2")),
(S("role"),S("receiver"))])])])])?);
c.define("m_angry_miao_am35","AM35_PRODUCT_IDS",c.method(c.list(&{let mut v_v_170=Vec::new();v_v_170.extend(c.items(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"PRODUCTS")?)?);v_v_170}),S("map"),&[c.func(v_callback_162,false,Some(this),&[])])?);
c.define("m_angry_miao_am35","AM35_RECEIVER_NAME",c.pattern("dongle|receiver|2\\.4","i"));
c.define("m_angry_miao_am35","AM35_FEATURE_REPORT",D(20.0));
c.define("m_angry_miao_am35","AM35_OUTPUT_REPORT",D(6.0));
c.define("m_angry_miao_am35","AM35_INPUT_REPORT",D(7.0));
c.define("m_angry_miao_am35","AM35_REPORT_SIZE",D(61.0));
c.define("m_angry_miao_am35","AM35_CHUNK_SIZE",D(59.0));
c.define("m_angry_miao_am35","AM35_LOCAL_DEVICE",D(0.0));
c.define("m_angry_miao_am35","AM35_REMOTE_DEVICE",D(128.0));
c.define("m_angry_miao_am35","AM35_RACE_COMMAND",D(5.0));
c.define("m_angry_miao_am35","AM35_RACE_MAGIC",D(90.0));
c.define("m_angry_miao_am35","AM35_CMD",c.literal("{\"GET_DONGLE_MODE\":11395,\"SET_DONGLE_LINK_TYPE\":11442,\"GET_DONGLE_DEVICE_LIST\":11412,\"GET_DONGLE_PAIRED_LIST\":11414,\"SET_DONGLE_LIGHT\":12301,\"GET_DONGLE_LIGHT\":12302,\"GET_DONGLE_BATTERY\":12303,\"SET_REPORT_RATE\":12304,\"GET_REPORT_RATE\":12305,\"SET_SLEEP_TIME\":12306,\"GET_SLEEP_TIME\":12307,\"SET_LIGHT_SETTINGS\":12467,\"SET_KEY_REMAP\":12482,\"GET_KEY_REMAP\":12483,\"SET_DPI\":12484,\"GET_DPI\":12485,\"SET_DPI_LOOP_RANGE\":12486,\"SET_CURRENT_DPI_STAGE\":12487,\"SET_LOD\":12492,\"GET_LOD\":12493,\"GET_BATTERY\":12495,\"SET_MOTION_SYNC\":12498,\"GET_MOTION_SYNC\":12499,\"SET_ANGLE_SNAPPING\":12500,\"GET_ANGLE_SNAPPING\":12501,\"SET_RIPPLE_CONTROL\":12502,\"GET_RIPPLE_CONTROL\":12503,\"SET_FPS_MODE\":12510,\"GET_FPS_MODE\":12511,\"SET_SW_DEBOUNCE\":12520,\"GET_SW_DEBOUNCE\":12521,\"READ_NV_DATA\":2572,\"GET_VERSION\":7175}")?);
c.define("m_angry_miao_am35","ALLOWED",c.new_(c.global("Set"),&[c.method(c.global("Object"),S("values"),&[c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?])?])?);
c.define("m_angry_miao_am35","AM35_DONGLE_MODE_QUERY",c.list(&[D(18.0),D(0.0)]));
c.define("m_angry_miao_am35","AM35_DONGLE_LINK_TYPE",c.list(&[D(6.0)]));
c.define("m_angry_miao_am35","le16",c.func(v_callback_171,false,Some(this),&[]));
c.define("m_angry_miao_am35","u16",c.func(v_callback_174,false,Some(this),&[]));
c.define("m_angry_miao_am35","am35EncodeReportRate",c.func(v_callback_176,false,Some(this),&[]));
c.define("m_angry_miao_am35","am35DecodeReportRate",c.func(v_callback_178,false,Some(this),&[]));
c.define("m_angry_miao_am35","am35EncodeDebounce",c.func(v_callback_180,false,Some(this),&[]));
c.define("m_angry_miao_am35","am35DecodeDebounce",c.func(v_callback_182,false,Some(this),&[]));
c.define("m_angry_miao_am35","am35EncodeLiftOff",c.func(v_callback_184,false,Some(this),&[]));
c.define("m_angry_miao_am35","am35DecodeLiftOff",c.func(v_callback_186,false,Some(this),&[]));
c.define("m_angry_miao_am35","am35DecodeFlag",c.func(v_callback_188,false,Some(this),&[]));
c.define("m_angry_miao_am35","am35DecodeFpsMode",c.func(v_callback_190,false,Some(this),&[]));
c.define("m_angry_miao_am35","AM35_SLEEP_NEVER",D(65535.0));
c.define("m_angry_miao_am35","am35EncodeDpiStage",c.func(v_callback_192,false,Some(this),&[]));
c.define("m_angry_miao_am35","AM35_NV_LIGHT_SETTINGS",D(24586.0));
c.define("m_angry_miao_am35","AM35_NV_LIGHT_COLOR",D(25088.0));
c.define("m_angry_miao_am35","AM35_NV_DPI_COLOR",D(25121.0));
c.define("m_angry_miao_am35","AM35_NV_READ_LENGTH",D(1000.0));
c.define("m_angry_miao_am35","am35EncodeNvRead",c.func(v_callback_197,false,Some(this),&[]));
c.define("m_angry_miao_am35","am35EncodeMouseLight",c.func(v_callback_200,false,Some(this),&[]));
c.define("m_angry_miao_am35","am35DecodeStoredColor",c.func(v_callback_202,false,Some(this),&[]));
c.define("m_angry_miao_am35","HUE_MAX",D(1530.0));
c.define("m_angry_miao_am35","AM35_BUTTON_ACTIONS",c.literal("[[\"Left Click\",1,[]],[\"Right Click\",2,[]],[\"Middle Click\",3,[]],[\"Back\",5,[]],[\"Forward\",4,[]],[\"Scroll Up\",12,[]],[\"Scroll Down\",13,[]],[\"DPI Loop\",11,[3,0,0]],[\"DPI +\",11,[0,0,0]],[\"DPI -\",11,[1,0,0]],[\"Volume Up\",6,[233,0,0,0]],[\"Volume Down\",6,[234,0,0,0]],[\"Mute\",6,[226,0,0,0]],[\"Play/Pause\",6,[205,0,0,0]],[\"Disabled\",0,[]]]")?);
c.define("m_angry_miao_am35","AM30R2_KEY_OFFSET",D(239.0));
c.define("m_angry_miao_am35","AM35_BUTTONS",c.list(&[c.obj(&[(S("name"),S("Left")),
(S("slot"),D(1.0))]),c.obj(&[(S("name"),S("Right")),
(S("slot"),D(2.0))]),c.obj(&[(S("name"),S("Middle")),
(S("slot"),D(3.0))]),c.obj(&[(S("name"),S("Forward")),
(S("slot"),D(4.0))]),c.obj(&[(S("name"),S("Back")),
(S("slot"),D(5.0))])]));
c.define("m_angry_miao_am35","ANGRY_MIAO_INFINITY_97_MODEL",c.obj(&[(S("brand"),c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"ANGRY_MIAO_BRAND")?),
(S("model"),S("Infinity .97")),
(S("maxPollingHz"),D(8000.0)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(30000.0)),
(S("dpiStep"),D(50.0)),
(S("maxDpiStages"),D(8.0)),
(S("buttons"),c.list(&{let mut v_v_204=Vec::new();v_v_204.extend(c.items(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_BUTTONS")?)?);v_v_204.push(c.obj(&[(S("name"),S("Scroll Up")),
(S("slot"),D(6.0))]));v_v_204.push(c.obj(&[(S("name"),S("Scroll Down")),
(S("slot"),D(7.0))]));v_v_204})),
(S("defaultButtonMappings"),c.obj(&[(S("Left"),S("Left Click")),
(S("Right"),S("Right Click")),
(S("Middle"),S("Middle Click")),
(S("Forward"),S("Forward")),
(S("Back"),S("Back")),
(S("Scroll Up"),S("Scroll Up")),
(S("Scroll Down"),S("Scroll Down"))]))]));
c.define("m_angry_miao_am35","ANGRY_MIAO_INFINITY_100R2_MODEL",{let v_obj_205=c.obj(&[]);c.copy(v_obj_205,c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"ANGRY_MIAO_INFINITY_97_MODEL")?)?;
c.set(v_obj_205,S("model"),S("Infinity .100R2"))?;
c.set(v_obj_205,S("buttons"),c.list(&{let mut v_v_206=Vec::new();v_v_206.extend(c.items(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_BUTTONS")?)?);v_v_206.push(c.obj(&[(S("name"),S("Custom 1")),
(S("slot"),D(6.0))]));v_v_206.push(c.obj(&[(S("name"),S("Custom 2")),
(S("slot"),D(7.0))]));v_v_206}))?;
c.set(v_obj_205,S("defaultButtonMappings"),c.obj(&[(S("Left"),S("Left Click")),
(S("Right"),S("Right Click")),
(S("Middle"),S("Middle Click")),
(S("Forward"),S("Forward")),
(S("Back"),S("Back")),
(S("Custom 1"),S("Scroll Up")),
(S("Custom 2"),S("Scroll Down"))]))?;v_obj_205});
Ok(U)
}
// am35Product @ 26
fn v_am35Product_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_vendorId_2=Cell::new(U);
let v_productId_3=Cell::new(U);
store(&v_vendorId_2,arg(args,0));
store(&v_productId_3,arg(args,1));
{

return Ok(c.method(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"PRODUCTS")?,S("get"),&[c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"key")?,U,&[v_vendorId_2.get(),v_productId_3.get()])?])?);
}
Ok(U)
}
// am35IsReceiver @ 31
fn v_am35IsReceiver_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_product_5=Cell::new(U);
let v_productName_6=Cell::new(U);
store(&v_product_5,arg(args,0));
store(&v_productName_6,arg(args,1));
{

return Ok({let left=B(c.eq(c.get(v_product_5.get(),S("role"))?,S("receiver")));if !c.truth(left){{let left=B(c.eq(c.get(v_product_5.get(),S("role"))?,S("either")));if c.truth(left){c.method(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_RECEIVER_NAME")?,S("test"),&[{let left=v_productName_6.get();if left.nil(){S("")}else{left}}])?}else{left}}}else{left}});
}
Ok(U)
}
// callback @ 88
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_14=Cell::new(U);
store(&v_b_14,arg(args,0));
Ok(D((c.int(v_b_14.get())&c.int(D(255.0)))as f64))
}
// am35Frame @ 84
fn v_am35Frame_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_8=Cell::new(U);
let v_payload_9=Cell::new(U);
store(&v_command_8,arg(args,0));
let v_v_10=arg(args,1);store(&v_payload_9,if v_v_10.undef(){c.list(&[])}else{v_v_10});
{
let v_length_11=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"ALLOWED")?,S("has"),&[v_command_8.get()])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("RACE command 0x"),c.method(v_command_8.get(),S("toString"),&[D(16.0)])?,S(" is not one this driver sends.")])])?);}
store(&v_length_11,c.add(c.get(v_payload_9.get(),S("length"))?,D(2.0)));
return Ok(c.list(&{let mut v_v_12=Vec::new();v_v_12.push(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_RACE_COMMAND")?);v_v_12.push(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_RACE_MAGIC")?);v_v_12.push(D((c.int(v_length_11.get())&c.int(D(255.0)))as f64));v_v_12.push(D((c.int(v_length_11.get())>>(c.int(D(8.0))&31))as f64));v_v_12.push(D((c.int(v_command_8.get())&c.int(D(255.0)))as f64));v_v_12.push(D((c.int(v_command_8.get())>>(c.int(D(8.0))&31))as f64));v_v_12.extend(c.items(c.method(v_payload_9.get(),S("map"),&[c.func(v_callback_13,false,Some(this),&[])])?)?);v_v_12}));
}
Ok(U)
}
// callback @ 95
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_size_18=caps[0];
let v_deviceId_16=caps[1];
let v_chunk_24=Cell::new(U);
store(&v_chunk_24,arg(args,0));
{
let v_report_25=Cell::new(U);
store(&v_report_25,c.new_(c.global("Uint8Array"),&[c.method(c.global("Math"),S("max"),&[c.val(v_size_18),c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_REPORT_SIZE")?])?])?);
let _={let obj=v_report_25.get();let key=D(0.0);c.set(obj,key,c.get(v_chunk_24.get(),S("length"))?)?};
let _={let obj=v_report_25.get();let key=D(1.0);c.set(obj,key,c.val(v_deviceId_16))?};
let _=c.method(v_report_25.get(),S("set"),&[v_chunk_24.get(),D(2.0)])?;
return Ok(v_report_25.get());
}
Ok(U)
}
// am35Reports @ 91
fn v_am35Reports_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_deviceId_16=c.slot(U);
let v_frame_17=Cell::new(U);
let v_size_18=c.slot(U);
c.assign(v_deviceId_16,arg(args,0));
store(&v_frame_17,arg(args,1));
let v_v_19=arg(args,2);c.assign(v_size_18,if v_v_19.undef(){c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_REPORT_SIZE")?}else{v_v_19});
{
let v_chunks_20=Cell::new(U);
store(&v_chunks_20,c.list(&[]));
{let v_i_22=Cell::new(U);store(&v_i_22,D(0.0));'v_loop_21: while c.truth(B(c.cmp(v_i_22.get(),c.get(v_frame_17.get(),S("length"))?)<0.0)){c.step()?;'v_loop_21_next: {let _=c.method(v_chunks_20.get(),S("push"),&[c.method(v_frame_17.get(),S("slice"),&[v_i_22.get(),c.add(v_i_22.get(),c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CHUNK_SIZE")?)])?])?;}let _={let old=v_i_22.get();let new=c.add(old,c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CHUNK_SIZE")?);store(&v_i_22,new);new};}}
return Ok(c.method(v_chunks_20.get(),S("map"),&[c.func(v_callback_23,false,Some(this),&[v_size_18,v_deviceId_16])])?);
}
Ok(U)
}
// am35ParseFrame @ 104
fn v_am35ParseFrame_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_27=Cell::new(U);
store(&v_bytes_27,arg(args,0));
{
let v_total_28=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_bytes_27.get(),S("length"))?,D(6.0))<0.0);if !c.truth(left){{let left=B(!c.eq(c.get(v_bytes_27.get(),D(0.0))?,D(5.0)));if c.truth(left){B(!c.eq(c.get(v_bytes_27.get(),D(0.0))?,D(21.0)))}else{left}}}else{left}}){return Ok(Null);}
store(&v_total_28,c.add(D((c.int(c.get(v_bytes_27.get(),D(2.0))?)|c.int(D((c.int(c.get(v_bytes_27.get(),D(3.0))?)<<(c.int(D(8.0))&31))as f64)))as f64),D(4.0)));
if c.truth(B(c.cmp(c.get(v_bytes_27.get(),S("length"))?,v_total_28.get())<0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("command"),D((c.int(c.get(v_bytes_27.get(),D(4.0))?)|c.int(D((c.int(c.get(v_bytes_27.get(),D(5.0))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("payload"),c.method(c.method(c.global("Array"),S("from"),&[v_bytes_27.get()])?,S("slice"),&[D(6.0),v_total_28.get()])?)]));
}
Ok(U)
}
// am35ParseFrames @ 113
fn v_am35ParseFrames_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_30=Cell::new(U);
store(&v_bytes_30,arg(args,0));
{
let v_frames_31=Cell::new(U);
let v_rest_32=Cell::new(U);
store(&v_frames_31,c.list(&[]));
store(&v_rest_32,c.method(c.global("Array"),S("from"),&[v_bytes_30.get()])?);
{let v_frame_34=Cell::new(U);store(&v_frame_34,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35ParseFrame")?,U,&[v_rest_32.get()])?);'v_loop_33: while c.truth(v_frame_34.get()){c.step()?;'v_loop_33_next: {{

let _=c.method(v_frames_31.get(),S("push"),&[v_frame_34.get()])?;
let _={store(&v_rest_32,c.method(v_rest_32.get(),S("slice"),&[c.add(c.get(c.get(v_frame_34.get(),S("payload"))?,S("length"))?,D(6.0))])?)};
}}let _={store(&v_frame_34,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35ParseFrame")?,U,&[v_rest_32.get()])?)};}}
return Ok(v_frames_31.get());
}
Ok(U)
}
// am35ReportChunk @ 123
fn v_am35ReportChunk_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_36=Cell::new(U);
let v_data_37=Cell::new(U);
store(&v_reportId_36,arg(args,0));
store(&v_data_37,arg(args,1));
{
let v_bytes_38=Cell::new(U);
let v_body_39=Cell::new(U);
store(&v_bytes_38,c.method(c.global("Array"),S("from"),&[v_data_37.get()])?);
store(&v_body_39,{if c.truth({let left=B(c.cmp(c.get(v_bytes_38.get(),S("length"))?,D(62.0))>=0.0);if c.truth(left){B(c.eq(c.get(v_bytes_38.get(),D(0.0))?,v_reportId_36.get()))}else{left}}){c.method(v_bytes_38.get(),S("slice"),&[D(1.0)])?}else{v_bytes_38.get()}});
return Ok(c.method(v_body_39.get(),S("slice"),&[D(2.0),c.add(D(2.0),{let left=c.get(v_body_39.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})])?);
}
Ok(U)
}
// am35IsVersionAck @ 129
fn v_am35IsVersionAck_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_41=Cell::new(U);
store(&v_reply_41,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_reply_41.get(),S("command"))?,c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_VERSION"))?));if c.truth(left){B(c.eq(c.get(c.get(v_reply_41.get(),S("payload"))?,S("length"))?,D(1.0)))}else{left}};if c.truth(left){B(c.eq(c.get(c.get(v_reply_41.get(),S("payload"))?,D(0.0))?,D(0.0)))}else{left}});
}
Ok(U)
}
// am35DecodeDeviceList @ 136
fn v_am35DecodeDeviceList_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_43=Cell::new(U);
store(&v_payload_43,arg(args,0));
{
let v_devices_44=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_payload_43.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_payload_43.get(),D(0.0))?,D(0.0)))}else{left}}){return Ok(c.list(&[]));}
store(&v_devices_44,c.list(&[]));
{let v_at_46=Cell::new(U);store(&v_at_46,D(1.0));'v_loop_45: while c.truth(B(c.cmp(c.add(v_at_46.get(),D(9.0)),c.get(v_payload_43.get(),S("length"))?)<0.0)){c.step()?;'v_loop_45_next: {let _=c.method(v_devices_44.get(),S("push"),&[c.obj(&[(S("deviceId"),{let left=c.get(v_payload_43.get(),c.add(v_at_46.get(),D(7.0)))?;if left.nil(){D(0.0)}else{left}})])])?;}let _={let old=v_at_46.get();let new=c.add(old,D(10.0));store(&v_at_46,new);new};}}
return Ok(v_devices_44.get());
}
Ok(U)
}
// splitSleep @ 161
fn v_splitSleep_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_48=Cell::new(U);
store(&v_seconds_48,arg(args,0));
{
let v_third_49=Cell::new(U);
store(&v_third_49,c.method(c.global("Math"),S("floor"),&[D(c.num(v_seconds_48.get())/c.num(D(3.0)))])?);
return Ok(c.method(c.list(&[v_third_49.get(),v_third_49.get(),D(c.num(v_seconds_48.get())-c.num(D(c.num(v_third_49.get())*c.num(D(2.0)))))]),S("flatMap"),&[c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"u16")?])?);
}
Ok(U)
}
// callback @ 167
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_s_55=Cell::new(U);
store(&v_s_55,arg(args,0));
Ok({if c.truth(B(c.eq(v_s_55.get(),D(0.0)))){c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_SLEEP_NEVER")?}else{c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(65535.0),c.method(c.global("Math"),S("trunc"),&[v_s_55.get()])?])?])?}})
}
// am35EncodeSleep @ 166
fn v_am35EncodeSleep_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds24g_51=Cell::new(U);
let v_secondsBt_52=Cell::new(U);
store(&v_seconds24g_51,arg(args,0));
store(&v_secondsBt_52,arg(args,1));
{
let v_raw_53=Cell::new(U);
store(&v_raw_53,c.func(v_callback_54,false,Some(this),&[]));
return Ok(c.list(&{let mut v_v_56=Vec::new();v_v_56.extend(c.items(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"splitSleep")?,U,&[c.call(v_raw_53.get(),U,&[v_seconds24g_51.get()])?])?)?);v_v_56.push(D(0.0));v_v_56.push(D(0.0));v_v_56.extend(c.items(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"splitSleep")?,U,&[c.call(v_raw_53.get(),U,&[v_secondsBt_52.get()])?])?)?);v_v_56.push(D(0.0));v_v_56.push(D(0.0));v_v_56.push(D(60.0));v_v_56.push(D(0.0));v_v_56.push(D(30.0));v_v_56.push(D(0.0));v_v_56.push(D(60.0));v_v_56.push(D(0.0));v_v_56.push(D(30.0));v_v_56.push(D(0.0));v_v_56}));
}
Ok(U)
}
// callback @ 175
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_58=caps[0];
let v_from_63=Cell::new(U);
store(&v_from_63,arg(args,0));
Ok(c.add(c.add(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"le16")?,U,&[c.val(v_payload_58),v_from_63.get()])?,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"le16")?,U,&[c.val(v_payload_58),c.add(v_from_63.get(),D(2.0))])?),c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"le16")?,U,&[c.val(v_payload_58),c.add(v_from_63.get(),D(4.0))])?))
}
// callback @ 176
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_65=Cell::new(U);
store(&v_raw_65,arg(args,0));
Ok({if c.truth(B(c.eq(v_raw_65.get(),c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_SLEEP_NEVER")?))){D(0.0)}else{v_raw_65.get()}})
}
// am35DecodeSleep @ 171
fn v_am35DecodeSleep_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_58=c.slot(U);
c.assign(v_payload_58,arg(args,0));
{
let v_at_59=Cell::new(U);
let v_sum_60=Cell::new(U);
let v_seconds_61=Cell::new(U);
if c.truth(B(c.cmp(c.get(c.val(v_payload_58),S("length"))?,D(14.0))<0.0)){return Ok(c.obj(&[(S("seconds24g"),D(0.0)),
(S("secondsBt"),D(0.0))]));}
store(&v_at_59,D(c.num(c.get(c.val(v_payload_58),S("length"))?)%c.num(D(2.0))));
store(&v_sum_60,c.func(v_callback_62,false,Some(this),&[v_payload_58]));
store(&v_seconds_61,c.func(v_callback_64,false,Some(this),&[]));
return Ok(c.obj(&[(S("seconds24g"),c.call(v_seconds_61.get(),U,&[c.call(v_sum_60.get(),U,&[v_at_59.get()])?])?),
(S("secondsBt"),c.call(v_seconds_61.get(),U,&[c.call(v_sum_60.get(),U,&[c.add(v_at_59.get(),D(8.0))])?])?)]));
}
Ok(U)
}
// callback @ 189
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_67=caps[0];
let v_yAt_70=caps[1];
let v_hasRgb_72=caps[2];
let v_rgbAt_71=caps[3];
let v___75=Cell::new(U);
let v_i_76=Cell::new(U);
store(&v___75,arg(args,0));
store(&v_i_76,arg(args,1));
Ok(c.obj(&[(S("x"),c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"le16")?,U,&[c.val(v_payload_67),c.add(D(3.0),D(c.num(v_i_76.get())*c.num(D(2.0))))])?),
(S("y"),c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"le16")?,U,&[c.val(v_payload_67),c.add(c.val(v_yAt_70),D(c.num(v_i_76.get())*c.num(D(2.0))))])?),
(S("color"),{if c.truth(c.val(v_hasRgb_72)){c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"hex")?,U,&[c.method(c.val(v_payload_67),S("slice"),&[c.add(c.val(v_rgbAt_71),D(c.num(v_i_76.get())*c.num(D(3.0)))),c.add(c.add(c.val(v_rgbAt_71),D(c.num(v_i_76.get())*c.num(D(3.0)))),D(3.0))])?])?}else{Null}})]))
}
// am35DecodeDpi @ 180
fn v_am35DecodeDpi_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_67=c.slot(U);
c.assign(v_payload_67,arg(args,0));
{
let v_count_68=Cell::new(U);
let v_slots_69=Cell::new(U);
let v_yAt_70=c.slot(U);
let v_rgbAt_71=c.slot(U);
let v_hasRgb_72=c.slot(U);
let v_stages_73=Cell::new(U);
store(&v_count_68,{let left=c.get(c.val(v_payload_67),D(1.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_slots_69,{if c.truth({let left={let left=B(c.cmp(v_count_68.get(),D(0.0))>0.0);if c.truth(left){B(c.cmp(v_count_68.get(),D(8.0))<=0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(c.val(v_payload_67),S("length"))?,c.add(D(3.0),D(c.num(D(8.0))*c.num(D(4.0)))))>=0.0)}else{left}}){D(8.0)}else{v_count_68.get()}});
if c.truth(B(c.cmp(c.get(c.val(v_payload_67),S("length"))?,c.add(D(3.0),D(c.num(v_slots_69.get())*c.num(D(4.0)))))<0.0)){return Ok(c.obj(&[(S("count"),D(0.0)),
(S("activeIndex"),D(0.0)),
(S("stages"),c.list(&[]))]));}
c.assign(v_yAt_70,c.add(D(3.0),D(c.num(v_slots_69.get())*c.num(D(2.0)))));
c.assign(v_rgbAt_71,c.add(c.val(v_yAt_70),D(c.num(v_slots_69.get())*c.num(D(2.0)))));
c.assign(v_hasRgb_72,B(c.cmp(c.get(c.val(v_payload_67),S("length"))?,c.add(c.val(v_rgbAt_71),D(c.num(v_slots_69.get())*c.num(D(3.0)))))>=0.0));
store(&v_stages_73,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_slots_69.get())]),c.func(v_callback_74,false,Some(this),&[v_payload_67,v_yAt_70,v_hasRgb_72,v_rgbAt_71])])?);
return Ok(c.obj(&[(S("count"),v_count_68.get()),
(S("activeIndex"),{let left=c.get(c.val(v_payload_67),D(2.0))?;if left.nil(){D(0.0)}else{left}}),
(S("stages"),v_stages_73.get())]));
}
Ok(U)
}
// callback @ 202
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_82=Cell::new(U);
store(&v_value_82,arg(args,0));
Ok({let left=B(c.cmp(v_value_82.get(),D(0.0))>=0.0);if c.truth(left){B(c.cmp(v_value_82.get(),D(100.0))<=0.0)}else{left}})
}
// am35DecodeBattery @ 199
fn v_am35DecodeBattery_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_78=Cell::new(U);
store(&v_payload_78,arg(args,0));
{
let v_valid_79=Cell::new(U);
let v_percent_80=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_payload_78.get(),S("length"))?,D(3.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_payload_78.get(),D(0.0))?,D(0.0)))}else{left}}){return Ok(c.obj(&[(S("percent"),Null),
(S("charging"),B(false))]));}
store(&v_valid_79,c.func(v_callback_81,false,Some(this),&[]));
store(&v_percent_80,{if c.truth({let left=B(c.cmp(c.get(v_payload_78.get(),S("length"))?,D(7.0))>=0.0);if c.truth(left){c.call(v_valid_79.get(),U,&[c.get(v_payload_78.get(),D(2.0))?])?}else{left}}){c.get(v_payload_78.get(),D(2.0))?}else{{if c.truth(c.call(v_valid_79.get(),U,&[c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"le16")?,U,&[v_payload_78.get(),D(1.0)])?])?){c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"le16")?,U,&[v_payload_78.get(),D(1.0)])?}else{Null}}}});
return Ok(c.obj(&[(S("percent"),v_percent_80.get()),
(S("charging"),{let left=B(c.cmp(c.get(v_payload_78.get(),S("length"))?,D(5.0))>=0.0);if c.truth(left){B(!c.eq(c.get(v_payload_78.get(),D(1.0))?,D(0.0)))}else{left}})]));
}
Ok(U)
}
// callback @ 208
fn v_callback_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_88=Cell::new(U);
store(&v_b_88,arg(args,0));
Ok({let left=B(c.cmp(v_b_88.get(),D(32.0))>=0.0);if c.truth(left){B(c.cmp(v_b_88.get(),D(126.0))<=0.0)}else{left}})
}
// am35DecodeVersion @ 207
fn v_am35DecodeVersion_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_84=Cell::new(U);
store(&v_payload_84,arg(args,0));
{
let v_text_85=Cell::new(U);
store(&v_text_85,c.method(c.global("String"),S("fromCharCode"),&{let mut v_v_86=Vec::new();v_v_86.extend(c.items(c.method(v_payload_84.get(),S("filter"),&[c.func(v_callback_87,false,Some(this),&[])])?)?);v_v_86})?);
return Ok({let left='v_opt_89: {c.get({let optional=c.method(v_text_85.get(),S("match"),&[c.pattern("v?\\d+\\.\\d+\\.\\d+","i")])?;if optional.nil(){break 'v_opt_89 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// am35DecodeNvData @ 219
fn v_am35DecodeNvData_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_91=Cell::new(U);
let v_address_92=Cell::new(U);
store(&v_payload_91,arg(args,0));
store(&v_address_92,arg(args,1));
{
let v_length_93=Cell::new(U);
let v_data_94=Cell::new(U);
if c.truth({let left={let left=B(c.cmp(c.get(v_payload_91.get(),S("length"))?,D(6.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_payload_91.get(),D(0.0))?,D(0.0)))}else{left}};if !c.truth(left){B(!c.eq(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"le16")?,U,&[v_payload_91.get(),D(1.0)])?,v_address_92.get()))}else{left}}){return Ok(Null);}
store(&v_length_93,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"le16")?,U,&[v_payload_91.get(),D(3.0)])?);
store(&v_data_94,c.method(v_payload_91.get(),S("slice"),&[D(5.0)])?);
return Ok({if c.truth(B(c.cmp(v_length_93.get(),D(0.0))>0.0)){c.method(v_data_94.get(),S("slice"),&[D(0.0),v_length_93.get()])?}else{v_data_94.get()}});
}
Ok(U)
}
// am35DecodeMouseLight @ 226
fn v_am35DecodeMouseLight_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_96=Cell::new(U);
store(&v_data_96,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_data_96.get(),S("length"))?,D(3.0))<0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("enabled"),B(!c.eq(c.get(v_data_96.get(),D(0.0))?,D(0.0)))),
(S("effect"),{if c.truth(B(c.eq(c.get(v_data_96.get(),D(1.0))?,D(1.0)))){S("Breathing")}else{{if c.truth(B(c.eq(c.get(v_data_96.get(),D(1.0))?,D(2.0)))){S("Neon")}else{S("Solid")}}}}),
(S("speed"),c.get(v_data_96.get(),D(2.0))?)]));
}
Ok(U)
}
// callback @ 238
fn v_callback_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_v_106=Cell::new(U);
store(&v_v_106,arg(args,0));
Ok(D(c.num(v_v_106.get())/c.num(D(255.0))))
}
// am35HueFromColor @ 237
fn v_am35HueFromColor_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_98=Cell::new(U);
store(&v_color_98,arg(args,0));
{
let v_r_99=Cell::new(U);
let v_g_100=Cell::new(U);
let v_b_101=Cell::new(U);
let v_max_102=Cell::new(U);
let v_span_103=Cell::new(U);
let v_hue_104=Cell::new(U);
let v_v_107=c.method(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"rgb")?,U,&[v_color_98.get()])?,S("map"),&[c.func(v_callback_105,false,Some(this),&[])])?;store(&v_r_99,c.get(v_v_107,D(0.0))?);store(&v_g_100,c.get(v_v_107,D(1.0))?);store(&v_b_101,c.get(v_v_107,D(2.0))?);
store(&v_max_102,c.method(c.global("Math"),S("max"),&[v_r_99.get(),v_g_100.get(),v_b_101.get()])?);
store(&v_span_103,D(c.num(v_max_102.get())-c.num(c.method(c.global("Math"),S("min"),&[v_r_99.get(),v_g_100.get(),v_b_101.get()])?)));
store(&v_hue_104,D(0.0));
if c.truth(B(!c.eq(v_span_103.get(),D(0.0)))){{

let _={store(&v_hue_104,{if c.truth(B(c.eq(v_max_102.get(),v_r_99.get()))){D(c.num(D(c.num(D(c.num(v_g_100.get())-c.num(v_b_101.get())))/c.num(v_span_103.get())))%c.num(D(6.0)))}else{{if c.truth(B(c.eq(v_max_102.get(),v_g_100.get()))){c.add(D(c.num(D(c.num(v_b_101.get())-c.num(v_r_99.get())))/c.num(v_span_103.get())),D(2.0))}else{c.add(D(c.num(D(c.num(v_r_99.get())-c.num(v_g_100.get())))/c.num(v_span_103.get())),D(4.0))}}}})};
let _={let old=v_hue_104.get();let new=D(c.num(old)*c.num(D(60.0)));store(&v_hue_104,new);new};
if c.truth(B(c.cmp(v_hue_104.get(),D(0.0))<0.0)){let _={let old=v_hue_104.get();let new=c.add(old,D(360.0));store(&v_hue_104,new);new};}
}}
return Ok(c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"HUE_MAX")?,c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(D(c.num(c.add(D(c.num(v_hue_104.get())%c.num(D(360.0))),D(360.0)))%c.num(D(360.0))))/c.num(D(360.0))))*c.num(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"HUE_MAX")?))])?])?])?);
}
Ok(U)
}
// am35ColorFromHue @ 250
fn v_am35ColorFromHue_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hue_109=Cell::new(U);
store(&v_hue_109,arg(args,0));
{
let v_t_110=Cell::new(U);
let v_r_111=Cell::new(U);
let v_g_112=Cell::new(U);
let v_b_113=Cell::new(U);
store(&v_t_110,c.method(c.global("Math"),S("round"),&[v_hue_109.get()])?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[v_hue_109.get()])?));if !c.truth(left){B(c.cmp(v_t_110.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_t_110.get(),c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"HUE_MAX")?)>0.0)}else{left}}){return Ok(S("#ffffff"));}
let v_v_114={if c.truth(B(c.cmp(v_t_110.get(),D(255.0))<=0.0)){c.list(&[D(255.0),v_t_110.get(),D(0.0)])}else{{if c.truth(B(c.cmp(v_t_110.get(),D(510.0))<=0.0)){c.list(&[D(c.num(D(510.0))-c.num(v_t_110.get())),D(255.0),D(0.0)])}else{{if c.truth(B(c.cmp(v_t_110.get(),D(765.0))<=0.0)){c.list(&[D(0.0),D(255.0),D(c.num(v_t_110.get())-c.num(D(510.0)))])}else{{if c.truth(B(c.cmp(v_t_110.get(),D(1020.0))<=0.0)){c.list(&[D(0.0),D(c.num(D(1020.0))-c.num(v_t_110.get())),D(255.0)])}else{{if c.truth(B(c.cmp(v_t_110.get(),D(1275.0))<=0.0)){c.list(&[D(c.num(v_t_110.get())-c.num(D(1020.0))),D(0.0),D(255.0)])}else{c.list(&[D(255.0),D(0.0),D(c.num(D(1530.0))-c.num(v_t_110.get()))])}}}}}}}}}};store(&v_r_111,c.get(v_v_114,D(0.0))?);store(&v_g_112,c.get(v_v_114,D(1.0))?);store(&v_b_113,c.get(v_v_114,D(2.0))?);
return Ok(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"hex")?,U,&[c.list(&[v_r_111.get(),v_g_112.get(),v_b_113.get()])])?);
}
Ok(U)
}
// callback @ 266
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_116=caps[0];
let v_at_119=Cell::new(U);
store(&v_at_119,arg(args,0));
Ok(D((c.int(D((c.int(c.get(c.val(v_payload_116),v_at_119.get())?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(c.val(v_payload_116),c.add(v_at_119.get(),D(1.0)))?))as f64))
}
// am35DecodeReceiverLight @ 263
fn v_am35DecodeReceiverLight_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_116=c.slot(U);
c.assign(v_payload_116,arg(args,0));
{
let v_hue_117=Cell::new(U);
if c.truth(B(c.cmp(c.get(c.val(v_payload_116),S("length"))?,D(13.0))<0.0)){return Ok(Null);}
store(&v_hue_117,c.func(v_callback_118,false,Some(this),&[v_payload_116]));
return Ok(c.obj(&[(S("enabled"),B(!c.eq(c.get(c.val(v_payload_116),D(0.0))?,D(0.0)))),
(S("effect"),{if c.truth({let left=B(c.cmp(c.get(c.val(v_payload_116),D(1.0))?,D(1.0))>=0.0);if c.truth(left){B(c.cmp(c.get(c.val(v_payload_116),D(1.0))?,D(7.0))<=0.0)}else{left}}){c.get(c.val(v_payload_116),D(1.0))?}else{D(1.0)}}),
(S("hues"),c.list(&[c.call(v_hue_117.get(),U,&[D(2.0)])?,c.call(v_hue_117.get(),U,&[D(5.0)])?,c.call(v_hue_117.get(),U,&[D(8.0)])?])),
(S("saturations"),c.list(&[c.method(c.global("Math"),S("max"),&[D(1.0),c.get(c.val(v_payload_116),D(4.0))?])?,c.method(c.global("Math"),S("max"),&[D(1.0),c.get(c.val(v_payload_116),D(7.0))?])?,c.method(c.global("Math"),S("max"),&[D(1.0),c.get(c.val(v_payload_116),D(10.0))?])?])),
(S("speed"),c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("abs"),&[D(c.num(c.get(c.val(v_payload_116),D(11.0))?)-c.num(D(80.0)))])?])?),
(S("brightness"),c.method(c.global("Math"),S("max"),&[D(1.0),c.get(c.val(v_payload_116),D(12.0))?])?)]));
}
Ok(U)
}
// callback @ 277
fn v_callback_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_v_125=Cell::new(U);
let v_lo_126=Cell::new(U);
let v_hi_127=Cell::new(U);
store(&v_v_125,arg(args,0));
store(&v_lo_126,arg(args,1));
store(&v_hi_127,arg(args,2));
Ok(c.method(c.global("Math"),S("max"),&[v_lo_126.get(),c.method(c.global("Math"),S("min"),&[v_hi_127.get(),c.method(c.global("Math"),S("round"),&[v_v_125.get()])?])?])?)
}
// callback @ 278
fn v_callback_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_light_121=caps[0];
let v_clamp_122=caps[1];
let v_i_129=Cell::new(U);
store(&v_i_129,arg(args,0));
Ok(c.list(&[D((c.int(D((c.int(c.get(c.get(c.val(v_light_121),S("hues"))?,v_i_129.get())?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(c.get(c.val(v_light_121),S("hues"))?,v_i_129.get())?)&c.int(D(255.0)))as f64),c.call(c.val(v_clamp_122),U,&[c.get(c.get(c.val(v_light_121),S("saturations"))?,v_i_129.get())?,D(1.0),D(100.0)])?]))
}
// am35EncodeReceiverLight @ 276
fn v_am35EncodeReceiverLight_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_light_121=c.slot(U);
c.assign(v_light_121,arg(args,0));
{
let v_clamp_122=c.slot(U);
let v_hue_123=Cell::new(U);
c.assign(v_clamp_122,c.func(v_callback_124,false,Some(this),&[]));
store(&v_hue_123,c.func(v_callback_128,false,Some(this),&[v_light_121,v_clamp_122]));
return Ok(c.list(&{let mut v_v_130=Vec::new();v_v_130.push({if c.truth(c.get(c.val(v_light_121),S("enabled"))?){D(1.0)}else{D(0.0)}});v_v_130.push({if c.truth({let left=B(c.cmp(c.get(c.val(v_light_121),S("effect"))?,D(1.0))>=0.0);if c.truth(left){B(c.cmp(c.get(c.val(v_light_121),S("effect"))?,D(7.0))<=0.0)}else{left}}){c.get(c.val(v_light_121),S("effect"))?}else{D(1.0)}});v_v_130.extend(c.items(c.call(v_hue_123.get(),U,&[D(0.0)])?)?);v_v_130.extend(c.items(c.call(v_hue_123.get(),U,&[D(1.0)])?)?);v_v_130.extend(c.items(c.call(v_hue_123.get(),U,&[D(2.0)])?)?);v_v_130.push(c.add(c.call(c.val(v_clamp_122),U,&[c.get(c.val(v_light_121),S("speed"))?,D(1.0),D(20.0)])?,D(80.0)));v_v_130.push(c.call(c.val(v_clamp_122),U,&[c.get(c.val(v_light_121),S("brightness"))?,D(1.0),D(255.0)])?);v_v_130}));
}
Ok(U)
}
// callback @ 307
fn v_callback_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_133=caps[0];
let v_l_136=Cell::new(U);
let v_v_137=arg(args,0);store(&v_l_136,c.get(v_v_137,D(0.0))?);
Ok(B(c.eq(v_l_136.get(),c.val(v_label_133))))
}
// am35EncodeButtonAction @ 306
fn v_am35EncodeButtonAction_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_keyId_132=Cell::new(U);
let v_label_133=c.slot(U);
store(&v_keyId_132,arg(args,0));
c.assign(v_label_133,arg(args,1));
{
let v_entry_134=Cell::new(U);
store(&v_entry_134,c.method(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_135,false,Some(this),&[v_label_133])])?);
return Ok({if c.truth(v_entry_134.get()){c.list(&{let mut v_v_138=Vec::new();v_v_138.push(v_keyId_132.get());v_v_138.push(c.get(v_entry_134.get(),D(1.0))?);v_v_138.extend(c.items(c.get(v_entry_134.get(),D(2.0))?)?);v_v_138})}else{Null}});
}
Ok(U)
}
// callback @ 316
fn v_callback_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_type_142=caps[0];
let v_params_143=caps[1];
let v_t_147=Cell::new(U);
let v_p_148=Cell::new(U);
let v_v_149=arg(args,0);store(&v_t_147,c.get(v_v_149,D(1.0))?);store(&v_p_148,c.get(v_v_149,D(2.0))?);
{

if c.truth(B(!c.eq(v_t_147.get(),c.val(v_type_142)))){return Ok(B(false));}
if c.truth(B(c.eq(c.val(v_type_142),D(11.0)))){return Ok(B(c.eq(c.get(c.val(v_params_143),D(0.0))?,c.get(v_p_148.get(),D(0.0))?)));}
if c.truth(B(c.eq(c.val(v_type_142),D(6.0)))){return Ok(B(c.eq(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"le16")?,U,&[c.val(v_params_143),D(0.0)])?,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"le16")?,U,&[v_p_148.get(),D(0.0)])?)));}
return Ok(B(true));
}
Ok(U)
}
// am35DecodeButtonAction @ 311
fn v_am35DecodeButtonAction_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_140=Cell::new(U);
store(&v_payload_140,arg(args,0));
{
let v_keyId_141=Cell::new(U);
let v_type_142=c.slot(U);
let v_params_143=c.slot(U);
let v_match_144=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_payload_140.get(),S("length"))?,D(3.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_payload_140.get(),D(0.0))?,D(0.0)))}else{left}}){return Ok(Null);}
let v_v_145=v_payload_140.get();store(&v_keyId_141,c.get(v_v_145,D(1.0))?);c.assign(v_type_142,c.get(v_v_145,D(2.0))?);
c.assign(v_params_143,c.method(v_payload_140.get(),S("slice"),&[D(3.0)])?);
store(&v_match_144,c.method(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_146,false,Some(this),&[v_type_142,v_params_143])])?);
return Ok(c.obj(&[(S("keyId"),v_keyId_141.get()),
(S("action"),{let left='v_opt_150: {c.get({let optional=v_match_144.get();if optional.nil(){break 'v_opt_150 U;}optional},D(0.0))?};if left.nil(){S("Custom")}else{left}})]));
}
Ok(U)
}
// rgb @ 372
fn v_rgb_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_152=Cell::new(U);
store(&v_color_152,arg(args,0));
{
let v_match_153=Cell::new(U);
let v_value_154=Cell::new(U);
store(&v_match_153,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[v_color_152.get()])?);
if c.truth(B(!c.truth(v_match_153.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid colour: "),v_color_152.get(),S(".")])])?);}
store(&v_value_154,c.call(c.global("parseInt"),U,&[c.get(v_match_153.get(),D(1.0))?,D(16.0)])?);
return Ok(c.list(&[D((c.int(D((c.int(v_value_154.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_154.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_value_154.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// callback @ 380
fn v_callback_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_158=Cell::new(U);
store(&v_b_158,arg(args,0));
Ok(c.method(c.method({let left=v_b_158.get();if left.nil(){D(0.0)}else{left}},S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// hex @ 379
fn v_hex_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_156=Cell::new(U);
store(&v_bytes_156,arg(args,0));
{

return Ok(c.concat(&[S("#"),c.method(c.method(v_bytes_156.get(),S("map"),&[c.func(v_callback_157,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]));
}
Ok(U)
}
// callback @ 13
fn v_callback_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_vendorId_160=Cell::new(U);
let v_productId_161=Cell::new(U);
store(&v_vendorId_160,arg(args,0));
store(&v_productId_161,arg(args,1));
Ok(c.concat(&[S(""),v_vendorId_160.get(),S(":"),v_productId_161.get(),S("")]))
}
// callback @ 22
fn v_callback_162(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_163=Cell::new(U);
let v_family_164=Cell::new(U);
let v_v_165=arg(args,0);store(&v_id_163,c.get(v_v_165,D(0.0))?);let v_v_166=c.get(v_v_165,D(1.0))?;store(&v_family_164,c.get(v_v_166,S("family"))?);
{
let v_vendorId_167=Cell::new(U);
let v_productId_168=Cell::new(U);
let v_v_169=c.method(c.method(v_id_163.get(),S("split"),&[S(":")])?,S("map"),&[c.global("Number")])?;store(&v_vendorId_167,c.get(v_v_169,D(0.0))?);store(&v_productId_168,c.get(v_v_169,D(1.0))?);
return Ok(c.obj(&[(S("vendorId"),v_vendorId_167.get()),
(S("productId"),v_productId_168.get()),
(S("family"),v_family_164.get())]));
}
Ok(U)
}
// callback @ 144
fn v_callback_171(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_172=Cell::new(U);
let v_at_173=Cell::new(U);
store(&v_bytes_172,arg(args,0));
store(&v_at_173,arg(args,1));
Ok(D((c.int({let left=c.get(v_bytes_172.get(),v_at_173.get())?;if left.nil(){D(0.0)}else{left}})|c.int(D((c.int({let left=c.get(v_bytes_172.get(),c.add(v_at_173.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64)))as f64))
}
// callback @ 145
fn v_callback_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_175=Cell::new(U);
store(&v_value_175,arg(args,0));
Ok(c.list(&[D((c.int(v_value_175.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_175.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)]))
}
// callback @ 148
fn v_callback_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_177=Cell::new(U);
store(&v_hz_177,arg(args,0));
Ok(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"u16")?,U,&[v_hz_177.get()])?)
}
// callback @ 149
fn v_callback_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_179=Cell::new(U);
store(&v_payload_179,arg(args,0));
Ok({if c.truth({let left=B(c.cmp(c.get(v_payload_179.get(),S("length"))?,D(3.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_payload_179.get(),D(0.0))?,D(0.0)))}else{left}}){D(0.0)}else{c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"le16")?,U,&[v_payload_179.get(),D(1.0)])?}})
}
// callback @ 151
fn v_callback_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_181=Cell::new(U);
store(&v_raw_181,arg(args,0));
Ok(c.list(&[c.get(v_raw_181.get(),S("usb"))?,c.get(v_raw_181.get(),S("rf"))?,c.get(v_raw_181.get(),S("bt"))?]))
}
// callback @ 152
fn v_callback_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_183=Cell::new(U);
store(&v_payload_183,arg(args,0));
Ok(c.obj(&[(S("usb"),{let left=c.get(v_payload_183.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}),
(S("rf"),{let left=c.get(v_payload_183.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}}),
(S("bt"),{let left=c.get(v_payload_183.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})]))
}
// callback @ 153
fn v_callback_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_185=Cell::new(U);
store(&v_level_185,arg(args,0));
Ok(c.list(&[c.method(c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"ANGRY_MIAO_LIFT_OFF_LEVELS")?,S("indexOf"),&[v_level_185.get()])?]))
}
// callback @ 154
fn v_callback_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_187=Cell::new(U);
store(&v_payload_187,arg(args,0));
Ok({let left=c.get(c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"ANGRY_MIAO_LIFT_OFF_LEVELS")?,{let left=c.get(v_payload_187.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}})?;if left.nil(){c.get(c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"ANGRY_MIAO_LIFT_OFF_LEVELS")?,D(0.0))?}else{left}})
}
// callback @ 156
fn v_callback_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_189=Cell::new(U);
store(&v_payload_189,arg(args,0));
Ok(B(!c.eq({let left=c.get(v_payload_189.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},D(0.0))))
}
// callback @ 158
fn v_callback_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_191=Cell::new(U);
store(&v_payload_191,arg(args,0));
Ok(B(!c.eq({if c.truth({let left=B(c.cmp(c.get(v_payload_191.get(),S("length"))?,D(2.0))>=0.0);if c.truth(left){B(c.eq(c.get(v_payload_191.get(),D(0.0))?,D(0.0)))}else{left}}){c.get(v_payload_191.get(),D(1.0))?}else{c.get(v_payload_191.get(),D(0.0))?}},D(0.0))))
}
// callback @ 197
fn v_callback_192(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_193=Cell::new(U);
let v_x_194=Cell::new(U);
let v_y_195=Cell::new(U);
store(&v_index_193,arg(args,0));
store(&v_x_194,arg(args,1));
store(&v_y_195,arg(args,2));
Ok(c.list(&{let mut v_v_196=Vec::new();v_v_196.push(v_index_193.get());v_v_196.extend(c.items(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"u16")?,U,&[v_x_194.get()])?)?);v_v_196.extend(c.items(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"u16")?,U,&[v_y_195.get()])?)?);v_v_196}))
}
// callback @ 217
fn v_callback_197(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_198=Cell::new(U);
store(&v_address_198,arg(args,0));
Ok(c.list(&{let mut v_v_199=Vec::new();v_v_199.extend(c.items(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"u16")?,U,&[v_address_198.get()])?)?);v_v_199.extend(c.items(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"u16")?,U,&[c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_NV_READ_LENGTH")?])?)?);v_v_199}))
}
// callback @ 231
fn v_callback_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_light_201=Cell::new(U);
store(&v_light_201,arg(args,0));
Ok(c.list(&[{if c.truth(c.get(v_light_201.get(),S("enabled"))?){D(1.0)}else{D(0.0)}},{if c.truth(B(c.eq(c.get(v_light_201.get(),S("effect"))?,S("Solid")))){D(0.0)}else{{if c.truth(B(c.eq(c.get(v_light_201.get(),S("effect"))?,S("Breathing")))){D(1.0)}else{D(2.0)}}}},c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[D(10.0),c.method(c.global("Math"),S("round"),&[c.get(v_light_201.get(),S("speed"))?])?])?])?]))
}
// callback @ 233
fn v_callback_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_203=Cell::new(U);
store(&v_data_203,arg(args,0));
Ok({if c.truth(B(c.cmp(c.get(v_data_203.get(),S("length"))?,D(7.0))<0.0)){Null}else{c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"hex")?,U,&[c.method(v_data_203.get(),S("slice"),&[D(4.0),D(7.0)])?])?}})
}
