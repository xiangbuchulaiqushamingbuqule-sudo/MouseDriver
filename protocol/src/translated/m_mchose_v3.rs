// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// mchose/v3.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_mchose_v3","checksum",c.func(v_checksum_1,false,None,&[]));
c.define("m_mchose_v3","mchoseV3Encode",c.func(v_mchoseV3Encode_8,false,None,&[]));
c.define("m_mchose_v3","mchoseV3ReplyCommand",c.func(v_mchoseV3ReplyCommand_18,false,None,&[]));
c.define("m_mchose_v3","mchoseV3Payload",c.func(v_mchoseV3Payload_20,false,None,&[]));
c.define("m_mchose_v3","mchoseV3DecodeDeviceInfo",c.func(v_mchoseV3DecodeDeviceInfo_25,false,None,&[]));
c.define("m_mchose_v3","mchoseV3RateIndexToOption",c.func(v_mchoseV3RateIndexToOption_27,false,None,&[]));
c.define("m_mchose_v3","mchoseV3OptionToRateIndex",c.func(v_mchoseV3OptionToRateIndex_29,false,None,&[]));
c.define("m_mchose_v3","mchoseV3DecodeSettings",c.func(v_mchoseV3DecodeSettings_31,false,None,&[]));
c.define("m_mchose_v3","mchoseV3EncodeSettings",c.func(v_mchoseV3EncodeSettings_36,false,None,&[]));
c.define("m_mchose_v3","mchoseV3DecodeSensor",c.func(v_mchoseV3DecodeSensor_43,false,None,&[]));
c.define("m_mchose_v3","mchoseV3DecodeDpi",c.func(v_mchoseV3DecodeDpi_45,false,None,&[]));
c.define("m_mchose_v3","mchoseV3DecodeLiftOff",c.func(v_mchoseV3DecodeLiftOff_50,false,None,&[]));
c.define("m_mchose_v3","mchoseV3DecodeButtons",c.func(v_mchoseV3DecodeButtons_52,false,None,&[]));
c.define("m_mchose_v3","mchoseV3IsProductId",c.func(v_mchoseV3IsProductId_61,false,None,&[]));
c.define("m_mchose_v3","mchoseV3FindProduct",c.func(v_mchoseV3FindProduct_63,false,None,&[]));
c.define("m_mchose_v3","mchoseV3PollingRates",c.func(v_mchoseV3PollingRates_77,false,None,&[]));
c.define("m_mchose_v3","mchoseV3LiftOffLabels",c.func(v_mchoseV3LiftOffLabels_79,false,None,&[]));
c.define("m_mchose_v3","mchoseV3LiftOffStop",c.func(v_mchoseV3LiftOffStop_83,false,None,&[]));
c.define("m_mchose_v3","checkRange",c.func(v_checkRange_87,false,None,&[]));
c.define("m_mchose_v3","mchoseV3RoundDpi",c.func(v_mchoseV3RoundDpi_92,false,None,&[]));
c.define("m_mchose_v3","mchoseV3CheckSettings",c.func(v_mchoseV3CheckSettings_96,false,None,&[]));
c.define("m_mchose_v3","mchoseV3EncodeSensor",c.func(v_mchoseV3EncodeSensor_98,false,None,&[]));
c.define("m_mchose_v3","mchoseV3EncodeDpiTable",c.func(v_mchoseV3EncodeDpiTable_106,false,None,&[]));
c.define("m_mchose_v3","mchoseV3EncodeSingleDpi",c.func(v_mchoseV3EncodeSingleDpi_113,false,None,&[]));
c.define("m_mchose_v3","mchoseV3EncodeLiftOff",c.func(v_mchoseV3EncodeLiftOff_120,false,None,&[]));
c.define("m_mchose_v3","mchoseV3EncodeButtons",c.func(v_mchoseV3EncodeButtons_124,false,None,&[]));
c.define("m_mchose_v3","mchoseV3IsRejection",c.func(v_mchoseV3IsRejection_137,false,None,&[]));
c.define("m_mchose_v3","mchoseV3IsBusy",c.func(v_mchoseV3IsBusy_139,false,None,&[]));
c.define("m_mchose_v3","MCHOSE_V3_REPORT_ID",D(77.0));
c.define("m_mchose_v3","MCHOSE_V3_FRAME_LENGTH",D(64.0));
c.define("m_mchose_v3","MCHOSE_V3_BODY_LENGTH",D(c.num(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_FRAME_LENGTH")?)-c.num(D(1.0))));
c.define("m_mchose_v3","MCHOSE_V3_USAGE_PAGE",D(65281.0));
c.define("m_mchose_v3","MCHOSE_V3_USAGE",D(1.0));
c.define("m_mchose_v3","VERSION_OFFSET",D(0.0));
c.define("m_mchose_v3","FLAGS_OFFSET",D(1.0));
c.define("m_mchose_v3","LENGTH_OFFSET",D(2.0));
c.define("m_mchose_v3","COMMAND_LOW_OFFSET",D(3.0));
c.define("m_mchose_v3","COMMAND_HIGH_OFFSET",D(4.0));
c.define("m_mchose_v3","BIZ_CODE_OFFSET",D(5.0));
c.define("m_mchose_v3","SEQUENCE_OFFSET",D(6.0));
c.define("m_mchose_v3","DATA_OFFSET",D(7.0));
c.define("m_mchose_v3","PROTOCOL_VERSION",D(1.0));
c.define("m_mchose_v3","FLAG_CHECKSUM",D(1.0));
c.define("m_mchose_v3","MCHOSE_V3_COMMAND",c.literal("{\"readButtons\":1,\"readSettings\":2,\"readDpi\":3,\"readLiftOff\":9,\"readDeviceInfo\":2304,\"readVersion\":2305,\"readMacro\":2316,\"writeButtons\":257,\"writeSettings\":258,\"writeDpi\":259,\"writeSingleDpi\":260,\"reset\":261,\"writeLiftOff\":265}")?);
c.define("m_mchose_v3","MCHOSE_V3_BUTTONS",c.list(&[S("Left"),S("Right"),S("Middle"),S("Forward"),S("Back"),S("DPI")]));
c.define("m_mchose_v3","u16",c.func(v_callback_141,false,Some(this),&[]));
c.define("m_mchose_v3","SETTINGS_EXTRA_BYTES",D(10.0));
c.define("m_mchose_v3","MCHOSE_V3_SENSOR_MODE_MASK",D(3.0));
c.define("m_mchose_v3","MCHOSE_V3_SENSOR_RIPPLE",D(4.0));
c.define("m_mchose_v3","MCHOSE_V3_SENSOR_LINEAR",D(8.0));
c.define("m_mchose_v3","MCHOSE_V3_SENSOR_MOTION_SYNC",D(16.0));
c.define("m_mchose_v3","MCHOSE_V3_SENSOR_LOD_MASK",D(96.0));
c.define("m_mchose_v3","MCHOSE_V3_SENSOR_LOD_SHIFT",D(5.0));
c.define("m_mchose_v3","MCHOSE_V3_SENSOR_GLASS",D(128.0));
c.define("m_mchose_v3","MCHOSE_V3_MODES",c.list(&[S("Performance"),S("eSports"),S("Ultra")]));
c.define("m_mchose_v3","MCHOSE_V3_DPI_STAGES",D(6.0));
c.define("m_mchose_v3","BUTTON_VALUE_WIDTH",c.obj(&[(S("1"),D(3.0)),
(S("34"),D(3.0)),
(S("35"),D(7.0)),
(S("36"),D(7.0))]));
c.define("m_mchose_v3","BUTTON_BIG_ENDIAN_TYPES",c.new_(c.global("Set"),&[c.list(&[D(19.0),D(22.0)])])?);
c.define("m_mchose_v3","LOD_TWO",c.list(&[D(1.0),D(2.0)]));
c.define("m_mchose_v3","LOD_THREE",c.list(&[D(0.7),D(1.0),D(2.0)]));
c.define("m_mchose_v3","LOD_FIVE",c.list(&[D(0.7),D(0.9),D(1.2),D(1.4),D(1.7)]));
c.define("m_mchose_v3","MCHOSE_V3_PRODUCTS",c.list(&[c.obj(&[(S("name"),S("A5 V3 Pro")),
(S("productId"),D(16437.0)),
(S("dpiMax"),D(26000.0)),
(S("liftOffDistances"),c.load("m_mchose_v3",super::m_mchose_v3::init,"LOD_TWO")?),
(S("maxPollingRate"),D(8000.0)),
(S("liftOffCommand"),B(false))]),c.obj(&[(S("name"),S("A5 V3 Ultra+")),
(S("productId"),D(16422.0)),
(S("dpiMax"),D(42000.0)),
(S("liftOffDistances"),c.load("m_mchose_v3",super::m_mchose_v3::init,"LOD_THREE")?),
(S("maxPollingRate"),D(8000.0)),
(S("liftOffCommand"),B(false))]),c.obj(&[(S("name"),S("A5 V3 Ultra+ (3955)")),
(S("productId"),D(16436.0)),
(S("dpiMax"),D(50000.0)),
(S("liftOffDistances"),c.load("m_mchose_v3",super::m_mchose_v3::init,"LOD_FIVE")?),
(S("maxPollingRate"),D(8000.0)),
(S("liftOffCommand"),B(true))]),c.obj(&[(S("name"),S("K7 V2 Pro+")),
(S("productId"),D(16423.0)),
(S("dpiMax"),D(42000.0)),
(S("liftOffDistances"),c.load("m_mchose_v3",super::m_mchose_v3::init,"LOD_THREE")?),
(S("maxPollingRate"),D(8000.0)),
(S("liftOffCommand"),B(false))]),c.obj(&[(S("name"),S("K7 V2 Ultra+")),
(S("productId"),D(16424.0)),
(S("dpiMax"),D(50000.0)),
(S("liftOffDistances"),c.load("m_mchose_v3",super::m_mchose_v3::init,"LOD_FIVE")?),
(S("maxPollingRate"),D(8000.0)),
(S("liftOffCommand"),B(true))]),c.obj(&[(S("name"),S("A7 V3")),
(S("productId"),D(16432.0)),
(S("dpiMax"),D(26000.0)),
(S("liftOffDistances"),c.load("m_mchose_v3",super::m_mchose_v3::init,"LOD_TWO")?),
(S("maxPollingRate"),D(8000.0)),
(S("liftOffCommand"),B(false))]),c.obj(&[(S("name"),S("A7 V3 Pro")),
(S("productId"),D(16433.0)),
(S("dpiMax"),D(42000.0)),
(S("liftOffDistances"),c.load("m_mchose_v3",super::m_mchose_v3::init,"LOD_THREE")?),
(S("maxPollingRate"),D(8000.0)),
(S("liftOffCommand"),B(false))]),c.obj(&[(S("name"),S("A7 V3 Pro+")),
(S("productId"),D(16434.0)),
(S("dpiMax"),D(42000.0)),
(S("liftOffDistances"),c.load("m_mchose_v3",super::m_mchose_v3::init,"LOD_THREE")?),
(S("maxPollingRate"),D(8000.0)),
(S("liftOffCommand"),B(false))]),c.obj(&[(S("name"),S("A7 V3 Ultra+")),
(S("productId"),D(16435.0)),
(S("dpiMax"),D(50000.0)),
(S("liftOffDistances"),c.load("m_mchose_v3",super::m_mchose_v3::init,"LOD_FIVE")?),
(S("maxPollingRate"),D(8000.0)),
(S("liftOffCommand"),B(true))]),c.obj(&[(S("name"),S("K5 Pro")),
(S("productId"),D(16439.0)),
(S("dpiMax"),D(26000.0)),
(S("liftOffDistances"),c.load("m_mchose_v3",super::m_mchose_v3::init,"LOD_TWO")?),
(S("maxPollingRate"),D(8000.0)),
(S("liftOffCommand"),B(false))]),c.obj(&[(S("name"),S("K5 Ultra")),
(S("productId"),D(16440.0)),
(S("dpiMax"),D(50000.0)),
(S("liftOffDistances"),c.load("m_mchose_v3",super::m_mchose_v3::init,"LOD_FIVE")?),
(S("maxPollingRate"),D(8000.0)),
(S("liftOffCommand"),B(true))]),c.obj(&[(S("name"),S("R7 Ultra")),
(S("productId"),D(16438.0)),
(S("dpiMax"),D(50000.0)),
(S("liftOffDistances"),c.load("m_mchose_v3",super::m_mchose_v3::init,"LOD_FIVE")?),
(S("maxPollingRate"),D(8000.0)),
(S("liftOffCommand"),B(true))]),c.obj(&[(S("name"),S("V7")),
(S("productId"),D(16426.0)),
(S("dpiMax"),D(26000.0)),
(S("liftOffDistances"),c.load("m_mchose_v3",super::m_mchose_v3::init,"LOD_TWO")?),
(S("maxPollingRate"),D(1000.0)),
(S("liftOffCommand"),B(false))]),c.obj(&[(S("name"),S("G3 V3")),
(S("productId"),D(16425.0)),
(S("dpiMax"),D(12000.0)),
(S("liftOffDistances"),c.load("m_mchose_v3",super::m_mchose_v3::init,"LOD_TWO")?),
(S("maxPollingRate"),D(1000.0)),
(S("liftOffCommand"),B(false))])]));
c.define("m_mchose_v3","MCHOSE_V3_LINK_PRODUCT_IDS",c.obj(&[(S("receiver"),D(4116.0)),
(S("receiver8k"),D(4120.0)),
(S("receiver1k"),D(4118.0))]));
c.define("m_mchose_v3","V3_LINK_IDS",c.method(c.global("Object"),S("values"),&[c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_LINK_PRODUCT_IDS")?])?);
c.define("m_mchose_v3","MCHOSE_V3_PRODUCT_IDS",c.list(&{let mut v_v_144=Vec::new();v_v_144.extend(c.items(c.method(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_PRODUCTS")?,S("map"),&[c.func(v_callback_145,false,Some(this),&[])])?)?);v_v_144.extend(c.items(c.load("m_mchose_v3",super::m_mchose_v3::init,"V3_LINK_IDS")?)?);v_v_144}));
c.define("m_mchose_v3","MCHOSE_V3_POLLING_RATES",c.obj(&[(S("1000"),c.list(&[D(125.0),D(500.0),D(1000.0)])),
(S("8000"),c.list(&[D(125.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]))]));
c.define("m_mchose_v3","MCHOSE_V3_DPI_MIN",D(200.0));
c.define("m_mchose_v3","MCHOSE_V3_DPI_STEP",D(50.0));
c.define("m_mchose_v3","MCHOSE_V3_DEBOUNCE_MAX_MS",D(20.0));
c.define("m_mchose_v3","MCHOSE_V3_SLEEP_MAX_MINUTES",D(60.0));
c.define("m_mchose_v3","MCHOSE_V3_ANGLE_TUNING_MIN",D(-c.num(D(30.0))));
c.define("m_mchose_v3","MCHOSE_V3_ANGLE_TUNING_MAX",D(30.0));
c.define("m_mchose_v3","MCHOSE_V3_SLEEP_OPTIONS",c.list(&[D(0.0),D(60.0),D(120.0),D(180.0),D(300.0),D(600.0),D(1800.0)]));
Ok(U)
}
// checksum @ 100
fn v_checksum_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_body_2=Cell::new(U);
let v_from_3=Cell::new(U);
let v_to_4=Cell::new(U);
store(&v_body_2,arg(args,0));
store(&v_from_3,arg(args,1));
store(&v_to_4,arg(args,2));
{
let v_value_5=Cell::new(U);
store(&v_value_5,D(0.0));
{let v_index_7=Cell::new(U);store(&v_index_7,v_from_3.get());'v_loop_6: while c.truth(B(c.cmp(v_index_7.get(),v_to_4.get())<=0.0)){c.step()?;'v_loop_6_next: {let _={let old=v_value_5.get();let new=D((c.int(old)^c.int({let left=c.get(v_body_2.get(),v_index_7.get())?;if left.nil(){D(0.0)}else{left}}))as f64);store(&v_value_5,new);new};}let _={let old=v_index_7.get();let new=c.add(old,D(1.0));store(&v_index_7,new);new};}}
return Ok(D((c.int(v_value_5.get())&c.int(D(255.0)))as f64));
}
Ok(U)
}
// mchoseV3Encode @ 112
fn v_mchoseV3Encode_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_9=Cell::new(U);
let v_data_10=Cell::new(U);
let v_options_11=Cell::new(U);
store(&v_command_9,arg(args,0));
let v_v_12=arg(args,1);store(&v_data_10,if v_v_12.undef(){c.list(&[])}else{v_v_12});
let v_v_13=arg(args,2);store(&v_options_11,if v_v_13.undef(){c.obj(&[])}else{v_v_13});
{
let v_flags_14=Cell::new(U);
let v_body_15=Cell::new(U);
store(&v_flags_14,{let left=c.get(v_options_11.get(),S("flags"))?;if left.nil(){c.load("m_mchose_v3",super::m_mchose_v3::init,"FLAG_CHECKSUM")?}else{left}});
if c.truth(B(c.cmp(c.add(c.add(c.load("m_mchose_v3",super::m_mchose_v3::init,"DATA_OFFSET")?,c.get(v_data_10.get(),S("length"))?),D(1.0)),c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_BODY_LENGTH")?)>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("mchoseV3Encode: "),c.get(v_data_10.get(),S("length"))?,S(" data bytes do not fit in a frame")])])?);
}}
store(&v_body_15,c.new_(c.global("Uint8Array"),&[c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_BODY_LENGTH")?])?);
let _={let obj=v_body_15.get();let key=c.load("m_mchose_v3",super::m_mchose_v3::init,"VERSION_OFFSET")?;c.set(obj,key,c.load("m_mchose_v3",super::m_mchose_v3::init,"PROTOCOL_VERSION")?)?};
let _={let obj=v_body_15.get();let key=c.load("m_mchose_v3",super::m_mchose_v3::init,"FLAGS_OFFSET")?;c.set(obj,key,D((c.int(v_flags_14.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_body_15.get();let key=c.load("m_mchose_v3",super::m_mchose_v3::init,"LENGTH_OFFSET")?;c.set(obj,key,D((c.int(c.get(v_data_10.get(),S("length"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_body_15.get();let key=c.load("m_mchose_v3",super::m_mchose_v3::init,"COMMAND_LOW_OFFSET")?;c.set(obj,key,D((c.int(v_command_9.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_body_15.get();let key=c.load("m_mchose_v3",super::m_mchose_v3::init,"COMMAND_HIGH_OFFSET")?;c.set(obj,key,D((c.int(D((c.int(v_command_9.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_body_15.get();let key=c.load("m_mchose_v3",super::m_mchose_v3::init,"BIZ_CODE_OFFSET")?;c.set(obj,key,D((c.int({let left=c.get(v_options_11.get(),S("bizCode"))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64))?};
let _={let obj=v_body_15.get();let key=c.load("m_mchose_v3",super::m_mchose_v3::init,"SEQUENCE_OFFSET")?;c.set(obj,key,D((c.int({let left=c.get(v_options_11.get(),S("sequence"))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64))?};
{let v_index_17=Cell::new(U);store(&v_index_17,D(0.0));'v_loop_16: while c.truth(B(c.cmp(v_index_17.get(),c.get(v_data_10.get(),S("length"))?)<0.0)){c.step()?;'v_loop_16_next: {{

let _={let obj=v_body_15.get();let key=c.add(c.load("m_mchose_v3",super::m_mchose_v3::init,"DATA_OFFSET")?,v_index_17.get());c.set(obj,key,D((c.int(c.get(v_data_10.get(),v_index_17.get())?)&c.int(D(255.0)))as f64))?};
}}let _={let old=v_index_17.get();let new=c.add(old,D(1.0));store(&v_index_17,new);new};}}
if c.truth(B(c.eq(v_flags_14.get(),c.load("m_mchose_v3",super::m_mchose_v3::init,"FLAG_CHECKSUM")?))){{

let _={let obj=v_body_15.get();let key=c.add(c.load("m_mchose_v3",super::m_mchose_v3::init,"DATA_OFFSET")?,c.get(v_data_10.get(),S("length"))?);c.set(obj,key,c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"checksum")?,U,&[v_body_15.get(),c.load("m_mchose_v3",super::m_mchose_v3::init,"FLAGS_OFFSET")?,c.add(c.load("m_mchose_v3",super::m_mchose_v3::init,"SEQUENCE_OFFSET")?,c.get(v_data_10.get(),S("length"))?)])?)?};
}}
return Ok(v_body_15.get());
}
Ok(U)
}
// mchoseV3ReplyCommand @ 135
fn v_mchoseV3ReplyCommand_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_body_19=Cell::new(U);
store(&v_body_19,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_body_19.get(),S("length"))?,c.load("m_mchose_v3",super::m_mchose_v3::init,"COMMAND_HIGH_OFFSET")?)<=0.0)){return Ok(Null);}
return Ok(D((c.int(D((c.int(c.get(v_body_19.get(),c.load("m_mchose_v3",super::m_mchose_v3::init,"COMMAND_LOW_OFFSET")?)?)|c.int(D((c.int(c.get(v_body_19.get(),c.load("m_mchose_v3",super::m_mchose_v3::init,"COMMAND_HIGH_OFFSET")?)?)<<(c.int(D(8.0))&31))as f64)))as f64))&c.int(D(65535.0)))as f64));
}
Ok(U)
}
// mchoseV3Payload @ 149
fn v_mchoseV3Payload_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_body_21=Cell::new(U);
let v_command_22=Cell::new(U);
store(&v_body_21,arg(args,0));
store(&v_command_22,arg(args,1));
{
let v_length_23=Cell::new(U);
if c.truth(B(!c.eq(c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3ReplyCommand")?,U,&[v_body_21.get()])?,v_command_22.get()))){return Ok(Null);}
store(&v_length_23,{let left=c.get(v_body_21.get(),c.load("m_mchose_v3",super::m_mchose_v3::init,"LENGTH_OFFSET")?)?;if left.nil(){D(0.0)}else{left}});
if c.truth(B(c.cmp(c.add(c.load("m_mchose_v3",super::m_mchose_v3::init,"DATA_OFFSET")?,v_length_23.get()),c.get(v_body_21.get(),S("length"))?)>0.0)){return Ok(Null);}
if c.truth(B(c.eq({let left=c.get(v_body_21.get(),c.load("m_mchose_v3",super::m_mchose_v3::init,"FLAGS_OFFSET")?)?;if left.nil(){D(0.0)}else{left}},c.load("m_mchose_v3",super::m_mchose_v3::init,"FLAG_CHECKSUM")?))){{
let v_expected_24=Cell::new(U);
store(&v_expected_24,c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"checksum")?,U,&[v_body_21.get(),c.load("m_mchose_v3",super::m_mchose_v3::init,"FLAGS_OFFSET")?,c.add(c.load("m_mchose_v3",super::m_mchose_v3::init,"SEQUENCE_OFFSET")?,v_length_23.get())])?);
if c.truth(B(!c.eq(c.get(v_body_21.get(),c.add(c.load("m_mchose_v3",super::m_mchose_v3::init,"DATA_OFFSET")?,v_length_23.get()))?,v_expected_24.get()))){return Ok(Null);}
}}
return Ok(c.method(v_body_21.get(),S("slice"),&[c.load("m_mchose_v3",super::m_mchose_v3::init,"DATA_OFFSET")?,c.add(c.load("m_mchose_v3",super::m_mchose_v3::init,"DATA_OFFSET")?,v_length_23.get())])?);
}
Ok(U)
}
// mchoseV3DecodeDeviceInfo @ 164
fn v_mchoseV3DecodeDeviceInfo_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_26=Cell::new(U);
store(&v_data_26,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_data_26.get(),S("length"))?,D(14.0))<0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("vendorId"),c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"u16")?,U,&[v_data_26.get(),D(0.0)])?),
(S("productId"),c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"u16")?,U,&[v_data_26.get(),D(2.0)])?),
(S("profileCount"),c.get(v_data_26.get(),D(4.0))?),
(S("macroSaveType"),c.get(v_data_26.get(),D(5.0))?),
(S("shareMacroDataSize"),c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"u16")?,U,&[v_data_26.get(),D(6.0)])?),
(S("macroUnitSize"),c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"u16")?,U,&[v_data_26.get(),D(8.0)])?),
(S("connectStatus"),c.get(v_data_26.get(),D(10.0))?),
(S("chargeStatus"),c.get(v_data_26.get(),D(11.0))?),
(S("batteryPercent"),c.get(v_data_26.get(),D(12.0))?),
(S("gameMode"),c.get(v_data_26.get(),D(13.0))?)]));
}
Ok(U)
}
// mchoseV3RateIndexToOption @ 188
fn v_mchoseV3RateIndexToOption_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_deviceIndex_28=Cell::new(U);
store(&v_deviceIndex_28,arg(args,0));
{

return Ok({if c.truth(B(c.cmp(v_deviceIndex_28.get(),D(1.0))>0.0)){D(c.num(v_deviceIndex_28.get())-c.num(D(1.0)))}else{v_deviceIndex_28.get()}});
}
Ok(U)
}
// mchoseV3OptionToRateIndex @ 191
fn v_mchoseV3OptionToRateIndex_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_optionIndex_30=Cell::new(U);
store(&v_optionIndex_30,arg(args,0));
{

return Ok({if c.truth(B(c.cmp(v_optionIndex_30.get(),D(0.0))>0.0)){c.add(v_optionIndex_30.get(),D(1.0))}else{v_optionIndex_30.get()}});
}
Ok(U)
}
// mchoseV3DecodeSettings @ 195
fn v_mchoseV3DecodeSettings_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_32=Cell::new(U);
store(&v_data_32,arg(args,0));
{
let v_wired_33=Cell::new(U);
let v_wireless_34=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_data_32.get(),S("length"))?,D(9.0))<0.0)){return Ok(Null);}
store(&v_wired_33,c.get(v_data_32.get(),D(1.0))?);
store(&v_wireless_34,c.get(v_data_32.get(),D(2.0))?);
return Ok(c.obj(&[(S("profileIndex"),c.get(v_data_32.get(),D(0.0))?),
(S("dpiIndex"),D((c.int(v_wired_33.get())&c.int(D(15.0)))as f64)),
(S("wiredRateIndex"),c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3RateIndexToOption")?,U,&[D((c.int(D((c.int(v_wired_33.get())>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64)])?),
(S("wirelessRateIndex"),c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3RateIndexToOption")?,U,&[D((c.int(D((c.int(v_wireless_34.get())>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64)])?),
(S("sleep"),c.get(v_data_32.get(),D(3.0))?),
(S("sleepMode"),D((c.int(c.get(v_data_32.get(),D(4.0))?)&c.int(D(1.0)))as f64)),
(S("sensor"),c.get(v_data_32.get(),D(5.0))?),
(S("angleTuning"),D((c.int(D((c.int(c.get(v_data_32.get(),D(6.0))?)<<(c.int(D(24.0))&31))as f64))>>(c.int(D(24.0))&31))as f64)),
(S("leftDebounceMs"),c.get(v_data_32.get(),D(7.0))?),
(S("rightDebounceMs"),c.get(v_data_32.get(),D(8.0))?),
(S("extra"),c.list(&{let mut v_v_35=Vec::new();v_v_35.extend(c.items(c.method(v_data_32.get(),S("slice"),&[D(9.0)])?)?);v_v_35}))]));
}
Ok(U)
}
// callback @ 237
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_42=Cell::new(U);
store(&v_byte_42,arg(args,0));
Ok(D((c.int(v_byte_42.get())&c.int(D(255.0)))as f64))
}
// mchoseV3EncodeSettings @ 220
fn v_mchoseV3EncodeSettings_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_settings_37=Cell::new(U);
store(&v_settings_37,arg(args,0));
{
let v_wired_38=Cell::new(U);
let v_wireless_39=Cell::new(U);
store(&v_wired_38,D((c.int(D((c.int(D((c.int(c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3OptionToRateIndex")?,U,&[c.get(v_settings_37.get(),S("wiredRateIndex"))?])?)&c.int(D(15.0)))as f64))<<(c.int(D(4.0))&31))as f64))|c.int(D((c.int(c.get(v_settings_37.get(),S("dpiIndex"))?)&c.int(D(15.0)))as f64)))as f64));
store(&v_wireless_39,D((c.int(D((c.int(D((c.int(c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3OptionToRateIndex")?,U,&[c.get(v_settings_37.get(),S("wirelessRateIndex"))?])?)&c.int(D(15.0)))as f64))<<(c.int(D(4.0))&31))as f64))|c.int(D((c.int(c.get(v_settings_37.get(),S("dpiIndex"))?)&c.int(D(15.0)))as f64)))as f64));
return Ok(c.list(&{let mut v_v_40=Vec::new();v_v_40.push(D((c.int(c.get(v_settings_37.get(),S("profileIndex"))?)&c.int(D(255.0)))as f64));v_v_40.push(v_wired_38.get());v_v_40.push(v_wireless_39.get());v_v_40.push(D((c.int(c.get(v_settings_37.get(),S("sleep"))?)&c.int(D(255.0)))as f64));v_v_40.push(D((c.int(c.get(v_settings_37.get(),S("sleepMode"))?)&c.int(D(255.0)))as f64));v_v_40.push(D((c.int(c.get(v_settings_37.get(),S("sensor"))?)&c.int(D(255.0)))as f64));v_v_40.push(D((c.int(c.get(v_settings_37.get(),S("angleTuning"))?)&c.int(D(255.0)))as f64));v_v_40.push(D((c.int(c.get(v_settings_37.get(),S("leftDebounceMs"))?)&c.int(D(255.0)))as f64));v_v_40.push(D((c.int(c.get(v_settings_37.get(),S("rightDebounceMs"))?)&c.int(D(255.0)))as f64));v_v_40.extend(c.items({if c.truth(c.get(c.get(v_settings_37.get(),S("extra"))?,S("length"))?){c.method(c.get(v_settings_37.get(),S("extra"))?,S("map"),&[c.func(v_callback_41,false,Some(this),&[])])?}else{c.method(c.new_(c.global("Array"),&[c.load("m_mchose_v3",super::m_mchose_v3::init,"SETTINGS_EXTRA_BYTES")?])?,S("fill"),&[D(0.0)])?}})?);v_v_40}));
}
Ok(U)
}
// mchoseV3DecodeSensor @ 256
fn v_mchoseV3DecodeSensor_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_44=Cell::new(U);
store(&v_sensor_44,arg(args,0));
{

return Ok(c.obj(&[(S("liftOffIndex"),D((c.int(D((c.int(v_sensor_44.get())&c.int(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SENSOR_LOD_MASK")?))as f64))>>(c.int(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SENSOR_LOD_SHIFT")?)&31))as f64)),
(S("rippleControl"),B(!c.eq(D((c.int(v_sensor_44.get())&c.int(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SENSOR_RIPPLE")?))as f64),D(0.0)))),
(S("angleSnapping"),B(!c.eq(D((c.int(v_sensor_44.get())&c.int(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SENSOR_LINEAR")?))as f64),D(0.0)))),
(S("motionSync"),B(!c.eq(D((c.int(v_sensor_44.get())&c.int(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SENSOR_MOTION_SYNC")?))as f64),D(0.0)))),
(S("glassMode"),B(!c.eq(D((c.int(v_sensor_44.get())&c.int(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SENSOR_GLASS")?))as f64),D(0.0)))),
(S("modeIndex"),D((c.int(v_sensor_44.get())&c.int(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SENSOR_MODE_MASK")?))as f64))]));
}
Ok(U)
}
// mchoseV3DecodeDpi @ 270
fn v_mchoseV3DecodeDpi_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_46=Cell::new(U);
store(&v_data_46,arg(args,0));
{
let v_stages_47=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_data_46.get(),S("length"))?,c.add(D(5.0),D(c.num(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_DPI_STAGES")?)*c.num(D(2.0)))))<0.0)){return Ok(Null);}
store(&v_stages_47,c.list(&[]));
{let v_stage_49=Cell::new(U);store(&v_stage_49,D(0.0));'v_loop_48: while c.truth(B(c.cmp(v_stage_49.get(),c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_DPI_STAGES")?)<0.0)){c.step()?;'v_loop_48_next: {{

let _=c.method(v_stages_47.get(),S("push"),&[c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"u16")?,U,&[v_data_46.get(),c.add(D(5.0),D(c.num(v_stage_49.get())*c.num(D(2.0))))])?])?;
}}let _={let old=v_stage_49.get();let new=c.add(old,D(1.0));store(&v_stage_49,new);new};}}
return Ok(c.obj(&[(S("profileIndex"),c.get(v_data_46.get(),D(0.0))?),
(S("axis"),c.get(v_data_46.get(),D(1.0))?),
(S("stageCount"),c.get(v_data_46.get(),D(2.0))?),
(S("activeStage"),c.get(v_data_46.get(),D(3.0))?),
(S("hasSeparateY"),B(c.eq(c.get(v_data_46.get(),D(4.0))?,D(1.0)))),
(S("stages"),v_stages_47.get())]));
}
Ok(U)
}
// mchoseV3DecodeLiftOff @ 287
fn v_mchoseV3DecodeLiftOff_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_51=Cell::new(U);
store(&v_data_51,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_data_51.get(),S("length"))?,D(1.0))<0.0)){return Ok(Null);}
return Ok(c.get(v_data_51.get(),D(0.0))?);
}
Ok(U)
}
// mchoseV3DecodeButtons @ 313
fn v_mchoseV3DecodeButtons_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_53=Cell::new(U);
store(&v_data_53,arg(args,0));
{
let v_result_54=Cell::new(U);
let v_offset_55=Cell::new(U);
store(&v_result_54,c.obj(&[]));
store(&v_offset_55,D(0.0));
{'v_loop_56: for elem in c.items(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_BUTTONS")?)?{c.step()?;let v_name_57=Cell::new(U);store(&v_name_57,elem);'v_loop_56_next: {{
let v_type_58=Cell::new(U);
let v_width_59=Cell::new(U);
let v_raw_60=Cell::new(U);
if c.truth(B(c.cmp(v_offset_55.get(),c.get(v_data_53.get(),S("length"))?)>=0.0)){return Ok(Null);}
store(&v_type_58,c.get(v_data_53.get(),v_offset_55.get())?);
store(&v_width_59,{let left=c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"BUTTON_VALUE_WIDTH")?,v_type_58.get())?;if left.nil(){D(2.0)}else{left}});
if c.truth(B(c.cmp(c.add(c.add(v_offset_55.get(),D(1.0)),v_width_59.get()),c.get(v_data_53.get(),S("length"))?)>0.0)){return Ok(Null);}
store(&v_raw_60,c.method(c.global("Array"),S("from"),&[c.method(v_data_53.get(),S("slice"),&[c.add(v_offset_55.get(),D(1.0)),c.add(c.add(v_offset_55.get(),D(1.0)),v_width_59.get())])?])?);
let _={let obj=v_result_54.get();let key=v_name_57.get();c.set(obj,key,c.obj(&[(S("type"),v_type_58.get()),
(S("value"),{if c.truth(c.method(c.load("m_mchose_v3",super::m_mchose_v3::init,"BUTTON_BIG_ENDIAN_TYPES")?,S("has"),&[v_type_58.get()])?){v_raw_60.get()}else{c.method(v_raw_60.get(),S("reverse"),&[])?}})]))?};
let _={let old=v_offset_55.get();let new=c.add(old,c.add(D(1.0),v_width_59.get()));store(&v_offset_55,new);new};
}}}}
return Ok(v_result_54.get());
}
Ok(U)
}
// mchoseV3IsProductId @ 377
fn v_mchoseV3IsProductId_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_62=Cell::new(U);
store(&v_productId_62,arg(args,0));
{

return Ok(c.method(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_PRODUCT_IDS")?,S("includes"),&[v_productId_62.get()])?);
}
Ok(U)
}
// callback @ 408
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_name_66=caps[0];
let v_product_70=Cell::new(U);
store(&v_product_70,arg(args,0));
Ok(c.method(c.val(v_name_66),S("includes"),&[c.method(c.get(v_product_70.get(),S("name"))?,S("toUpperCase"),&[])?])?)
}
// callback @ 407
fn v_callback_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_72=Cell::new(U);
let v_b_73=Cell::new(U);
store(&v_a_72,arg(args,0));
store(&v_b_73,arg(args,1));
Ok(D(c.num(c.get(c.get(v_b_73.get(),S("name"))?,S("length"))?)-c.num(c.get(c.get(v_a_72.get(),S("name"))?,S("length"))?)))
}
// callback @ 412
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mouseProductId_64=caps[0];
let v_product_76=Cell::new(U);
store(&v_product_76,arg(args,0));
Ok(B(c.eq(c.get(v_product_76.get(),S("productId"))?,c.val(v_mouseProductId_64))))
}
// mchoseV3FindProduct @ 402
fn v_mchoseV3FindProduct_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mouseProductId_64=c.slot(U);
let v_productName_65=Cell::new(U);
c.assign(v_mouseProductId_64,arg(args,0));
store(&v_productName_65,arg(args,1));
{
let v_name_66=c.slot(U);
c.assign(v_name_66,{let left='v_opt_67: {c.method({let recv=v_productName_65.get();if recv.nil(){break 'v_opt_67 U;}c.method(recv,S("trim"),&[])?},S("toUpperCase"),&[])?};if left.nil(){S("")}else{left}});
if c.truth(c.val(v_name_66)){{
let v_byName_68=Cell::new(U);
store(&v_byName_68,c.method(c.method(c.list(&{let mut v_v_74=Vec::new();v_v_74.extend(c.items(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_PRODUCTS")?)?);v_v_74}),S("sort"),&[c.func(v_callback_71,false,Some(this),&[])])?,S("find"),&[c.func(v_callback_69,false,Some(this),&[v_name_66])])?);
if c.truth(v_byName_68.get()){return Ok(v_byName_68.get());}
}}
return Ok({let left=c.method(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_PRODUCTS")?,S("find"),&[c.func(v_callback_75,false,Some(this),&[v_mouseProductId_64])])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// mchoseV3PollingRates @ 415
fn v_mchoseV3PollingRates_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_product_78=Cell::new(U);
store(&v_product_78,arg(args,0));
{

return Ok({let left=c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_POLLING_RATES")?,c.get(v_product_78.get(),S("maxPollingRate"))?)?;if left.nil(){c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_POLLING_RATES")?,D(1000.0))?}else{left}});
}
Ok(U)
}
// callback @ 420
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mm_82=Cell::new(U);
store(&v_mm_82,arg(args,0));
Ok(c.concat(&[S(""),v_mm_82.get(),S(" mm")]))
}
// mchoseV3LiftOffLabels @ 419
fn v_mchoseV3LiftOffLabels_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_product_80=Cell::new(U);
store(&v_product_80,arg(args,0));
{

return Ok(c.method(c.get(v_product_80.get(),S("liftOffDistances"))?,S("map"),&[c.func(v_callback_81,false,Some(this),&[])])?);
}
Ok(U)
}
// mchoseV3LiftOffStop @ 431
fn v_mchoseV3LiftOffStop_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_product_84=Cell::new(U);
let v_index_85=Cell::new(U);
store(&v_product_84,arg(args,0));
store(&v_index_85,arg(args,1));
{
let v_steps_86=Cell::new(U);
store(&v_steps_86,c.get(c.get(v_product_84.get(),S("liftOffDistances"))?,S("length"))?);
if c.truth({let left=B(c.cmp(v_index_85.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(v_index_85.get(),v_steps_86.get())>=0.0)}else{left}}){return Ok(Null);}
if c.truth(B(c.eq(v_index_85.get(),D(0.0)))){return Ok(S("Low"));}
if c.truth(B(c.eq(v_index_85.get(),D(c.num(v_steps_86.get())-c.num(D(1.0)))))){return Ok(S("High"));}
return Ok(S("Medium"));
}
Ok(U)
}
// checkRange @ 455
fn v_checkRange_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_88=Cell::new(U);
let v_value_89=Cell::new(U);
let v_min_90=Cell::new(U);
let v_max_91=Cell::new(U);
store(&v_name_88,arg(args,0));
store(&v_value_89,arg(args,1));
store(&v_min_90,arg(args,2));
store(&v_max_91,arg(args,3));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_89.get()])?));if !c.truth(left){B(c.cmp(v_value_89.get(),v_min_90.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_89.get(),v_max_91.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S(""),v_name_88.get(),S(" must be an integer from "),v_min_90.get(),S(" to "),v_max_91.get(),S(".")])])?);
}}
}
Ok(U)
}
// mchoseV3RoundDpi @ 465
fn v_mchoseV3RoundDpi_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_93=Cell::new(U);
let v_product_94=Cell::new(U);
store(&v_dpi_93,arg(args,0));
store(&v_product_94,arg(args,1));
{
let v_rounded_95=Cell::new(U);
let _=c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"checkRange")?,U,&[S("DPI"),c.method(c.global("Math"),S("round"),&[v_dpi_93.get()])?,c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_DPI_MIN")?,c.get(v_product_94.get(),S("dpiMax"))?])?;
store(&v_rounded_95,D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_dpi_93.get())/c.num(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_DPI_STEP")?))])?)*c.num(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_DPI_STEP")?)));
return Ok(c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[v_rounded_95.get(),c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_DPI_MIN")?])?,c.get(v_product_94.get(),S("dpiMax"))?])?);
}
Ok(U)
}
// mchoseV3CheckSettings @ 474
fn v_mchoseV3CheckSettings_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_settings_97=Cell::new(U);
store(&v_settings_97,arg(args,0));
{

let _=c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"checkRange")?,U,&[S("Profile"),c.get(v_settings_97.get(),S("profileIndex"))?,D(0.0),D(15.0)])?;
let _=c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"checkRange")?,U,&[S("DPI stage"),c.get(v_settings_97.get(),S("dpiIndex"))?,D(0.0),D(c.num(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_DPI_STAGES")?)-c.num(D(1.0)))])?;
let _=c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"checkRange")?,U,&[S("Wired polling"),c.get(v_settings_97.get(),S("wiredRateIndex"))?,D(0.0),D(15.0)])?;
let _=c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"checkRange")?,U,&[S("Wireless polling"),c.get(v_settings_97.get(),S("wirelessRateIndex"))?,D(0.0),D(15.0)])?;
let _=c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"checkRange")?,U,&[S("Sleep"),c.get(v_settings_97.get(),S("sleep"))?,D(0.0),c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SLEEP_MAX_MINUTES")?])?;
let _=c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"checkRange")?,U,&[S("Left debounce"),c.get(v_settings_97.get(),S("leftDebounceMs"))?,D(0.0),c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_DEBOUNCE_MAX_MS")?])?;
let _=c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"checkRange")?,U,&[S("Right debounce"),c.get(v_settings_97.get(),S("rightDebounceMs"))?,D(0.0),c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_DEBOUNCE_MAX_MS")?])?;
let _=c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"checkRange")?,U,&[S("Angle tuning"),c.get(v_settings_97.get(),S("angleTuning"))?,c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_ANGLE_TUNING_MIN")?,c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_ANGLE_TUNING_MAX")?])?;
let _=c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"checkRange")?,U,&[S("Sensor flags"),c.get(v_settings_97.get(),S("sensor"))?,D(0.0),D(255.0)])?;
}
Ok(U)
}
// callback @ 493
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_sensor_101=caps[0];
let v_mask_104=Cell::new(U);
let v_on_105=Cell::new(U);
store(&v_mask_104,arg(args,0));
store(&v_on_105,arg(args,1));
{

let _={c.assign(v_sensor_101,{if c.truth(v_on_105.get()){D((c.int(c.val(v_sensor_101))|c.int(v_mask_104.get()))as f64)}else{D((c.int(D((c.int(c.val(v_sensor_101))&c.int(D((!c.int(v_mask_104.get()))as f64)))as f64))&c.int(D(255.0)))as f64)}})};
}
Ok(U)
}
// mchoseV3EncodeSensor @ 491
fn v_mchoseV3EncodeSensor_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_current_99=Cell::new(U);
let v_changes_100=Cell::new(U);
store(&v_current_99,arg(args,0));
store(&v_changes_100,arg(args,1));
{
let v_sensor_101=c.slot(U);
let v_set_102=Cell::new(U);
c.assign(v_sensor_101,D((c.int(v_current_99.get())&c.int(D(255.0)))as f64));
store(&v_set_102,c.func(v_callback_103,false,Some(this),&[v_sensor_101]));
if c.truth(B(!c.eq(c.get(v_changes_100.get(),S("rippleControl"))?,U))){let _=c.call(v_set_102.get(),U,&[c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SENSOR_RIPPLE")?,c.get(v_changes_100.get(),S("rippleControl"))?])?;}
if c.truth(B(!c.eq(c.get(v_changes_100.get(),S("angleSnapping"))?,U))){let _=c.call(v_set_102.get(),U,&[c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SENSOR_LINEAR")?,c.get(v_changes_100.get(),S("angleSnapping"))?])?;}
if c.truth(B(!c.eq(c.get(v_changes_100.get(),S("motionSync"))?,U))){let _=c.call(v_set_102.get(),U,&[c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SENSOR_MOTION_SYNC")?,c.get(v_changes_100.get(),S("motionSync"))?])?;}
if c.truth(B(!c.eq(c.get(v_changes_100.get(),S("glassMode"))?,U))){let _=c.call(v_set_102.get(),U,&[c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SENSOR_GLASS")?,c.get(v_changes_100.get(),S("glassMode"))?])?;}
if c.truth(B(!c.eq(c.get(v_changes_100.get(),S("modeIndex"))?,U))){{

let _=c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"checkRange")?,U,&[S("Mode"),c.get(v_changes_100.get(),S("modeIndex"))?,D(0.0),c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SENSOR_MODE_MASK")?])?;
let _={c.assign(v_sensor_101,D((c.int(D((c.int(D((c.int(c.val(v_sensor_101))&c.int(D((!c.int(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SENSOR_MODE_MASK")?))as f64)))as f64))&c.int(D(255.0)))as f64))|c.int(c.get(v_changes_100.get(),S("modeIndex"))?))as f64))};
}}
if c.truth(B(!c.eq(c.get(v_changes_100.get(),S("liftOffIndex"))?,U))){{

let _=c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"checkRange")?,U,&[S("Lift-off"),c.get(v_changes_100.get(),S("liftOffIndex"))?,D(0.0),D((c.int(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SENSOR_LOD_MASK")?)>>(c.int(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SENSOR_LOD_SHIFT")?)&31))as f64)])?;
let _={c.assign(v_sensor_101,D((c.int(D((c.int(D((c.int(c.val(v_sensor_101))&c.int(D((!c.int(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SENSOR_LOD_MASK")?))as f64)))as f64))&c.int(D(255.0)))as f64))|c.int(D((c.int(D((c.int(c.get(v_changes_100.get(),S("liftOffIndex"))?)<<(c.int(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SENSOR_LOD_SHIFT")?)&31))as f64))&c.int(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_SENSOR_LOD_MASK")?))as f64)))as f64))};
}}
return Ok(c.val(v_sensor_101));
}
Ok(U)
}
// mchoseV3EncodeDpiTable @ 524
fn v_mchoseV3EncodeDpiTable_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_107=Cell::new(U);
let v_product_108=Cell::new(U);
store(&v_dpi_107,arg(args,0));
store(&v_product_108,arg(args,1));
{
let v_data_109=Cell::new(U);
let _=c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"checkRange")?,U,&[S("Stage count"),c.get(v_dpi_107.get(),S("stageCount"))?,D(1.0),c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_DPI_STAGES")?])?;
let _=c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"checkRange")?,U,&[S("Active stage"),c.get(v_dpi_107.get(),S("activeStage"))?,D(0.0),D(c.num(c.get(v_dpi_107.get(),S("stageCount"))?)-c.num(D(1.0)))])?;
if c.truth(B(!c.eq(c.get(c.get(v_dpi_107.get(),S("stages"))?,S("length"))?,c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_DPI_STAGES")?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("The DPI table needs all "),c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_DPI_STAGES")?,S(" stages.")])])?);
}}
store(&v_data_109,c.list(&[D((c.int(c.get(v_dpi_107.get(),S("profileIndex"))?)&c.int(D(255.0)))as f64),D((c.int(c.get(v_dpi_107.get(),S("axis"))?)&c.int(D(255.0)))as f64),{if c.truth(c.get(v_dpi_107.get(),S("hasSeparateY"))?){D(1.0)}else{D(0.0)}},D((c.int(c.get(v_dpi_107.get(),S("stageCount"))?)&c.int(D(255.0)))as f64),D((c.int(c.get(v_dpi_107.get(),S("activeStage"))?)&c.int(D(255.0)))as f64)]));
{'v_loop_110: for elem in c.items(c.get(v_dpi_107.get(),S("stages"))?)?{c.step()?;let v_stage_111=Cell::new(U);store(&v_stage_111,elem);'v_loop_110_next: {{
let v_value_112=Cell::new(U);
store(&v_value_112,c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3RoundDpi")?,U,&[v_stage_111.get(),v_product_108.get()])?);
let _=c.method(v_data_109.get(),S("push"),&[D((c.int(v_value_112.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_112.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)])?;
}}}}
return Ok(v_data_109.get());
}
Ok(U)
}
// mchoseV3EncodeSingleDpi @ 544
fn v_mchoseV3EncodeSingleDpi_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileIndex_114=Cell::new(U);
let v_stage_115=Cell::new(U);
let v_axis_116=Cell::new(U);
let v_dpi_117=Cell::new(U);
let v_product_118=Cell::new(U);
store(&v_profileIndex_114,arg(args,0));
store(&v_stage_115,arg(args,1));
store(&v_axis_116,arg(args,2));
store(&v_dpi_117,arg(args,3));
store(&v_product_118,arg(args,4));
{
let v_value_119=Cell::new(U);
let _=c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"checkRange")?,U,&[S("Stage"),v_stage_115.get(),D(0.0),D(c.num(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_DPI_STAGES")?)-c.num(D(1.0)))])?;
store(&v_value_119,c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3RoundDpi")?,U,&[v_dpi_117.get(),v_product_118.get()])?);
return Ok(c.list(&[D((c.int(v_profileIndex_114.get())&c.int(D(255.0)))as f64),D((c.int(v_stage_115.get())&c.int(D(255.0)))as f64),D((c.int(v_axis_116.get())&c.int(D(255.0)))as f64),D((c.int(v_value_119.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_119.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// mchoseV3EncodeLiftOff @ 550
fn v_mchoseV3EncodeLiftOff_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileIndex_121=Cell::new(U);
let v_index_122=Cell::new(U);
let v_product_123=Cell::new(U);
store(&v_profileIndex_121,arg(args,0));
store(&v_index_122,arg(args,1));
store(&v_product_123,arg(args,2));
{

let _=c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"checkRange")?,U,&[S("Lift-off"),v_index_122.get(),D(0.0),D(c.num(c.get(c.get(v_product_123.get(),S("liftOffDistances"))?,S("length"))?)-c.num(D(1.0)))])?;
return Ok(c.list(&[D((c.int(v_profileIndex_121.get())&c.int(D(255.0)))as f64),D((c.int(v_index_122.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// mchoseV3EncodeButtons @ 559
fn v_mchoseV3EncodeButtons_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileIndex_125=Cell::new(U);
let v_buttons_126=Cell::new(U);
store(&v_profileIndex_125,arg(args,0));
store(&v_buttons_126,arg(args,1));
{
let v_data_127=Cell::new(U);
store(&v_data_127,c.list(&[D((c.int(v_profileIndex_125.get())&c.int(D(255.0)))as f64),D(0.0),c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_BUTTONS")?,S("length"))?]));
{'v_loop_128: for elem in c.items(c.load("m_mchose_v3",super::m_mchose_v3::init,"MCHOSE_V3_BUTTONS")?)?{c.step()?;let v_name_129=Cell::new(U);store(&v_name_129,elem);'v_loop_128_next: {{
let v_action_130=Cell::new(U);
let v_width_131=Cell::new(U);
let v_value_132=Cell::new(U);
store(&v_action_130,c.get(v_buttons_126.get(),v_name_129.get())?);
if c.truth(B(!c.truth(v_action_130.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The button table is missing \""),v_name_129.get(),S("\".")])])?);}
store(&v_width_131,{let left=c.get(c.load("m_mchose_v3",super::m_mchose_v3::init,"BUTTON_VALUE_WIDTH")?,c.get(v_action_130.get(),S("type"))?)?;if left.nil(){D(2.0)}else{left}});
if c.truth(B(!c.eq(c.get(c.get(v_action_130.get(),S("value"))?,S("length"))?,v_width_131.get()))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("\""),v_name_129.get(),S("\": type 0x"),c.method(c.get(v_action_130.get(),S("type"))?,S("toString"),&[D(16.0)])?,S(" takes "),v_width_131.get(),S(" value bytes, not "),c.get(c.get(v_action_130.get(),S("value"))?,S("length"))?,S(".")])])?);
}}
let _=c.method(v_data_127.get(),S("push"),&[D((c.int(c.get(v_action_130.get(),S("type"))?)&c.int(D(255.0)))as f64)])?;
store(&v_value_132,{if c.truth(c.method(c.load("m_mchose_v3",super::m_mchose_v3::init,"BUTTON_BIG_ENDIAN_TYPES")?,S("has"),&[c.get(v_action_130.get(),S("type"))?])?){c.list(&{let mut v_v_133=Vec::new();v_v_133.extend(c.items(c.get(v_action_130.get(),S("value"))?)?);v_v_133})}else{c.method(c.list(&{let mut v_v_134=Vec::new();v_v_134.extend(c.items(c.get(v_action_130.get(),S("value"))?)?);v_v_134}),S("reverse"),&[])?}});
{'v_loop_135: for elem in c.items(v_value_132.get())?{c.step()?;let v_byte_136=Cell::new(U);store(&v_byte_136,elem);'v_loop_135_next: {let _=c.method(v_data_127.get(),S("push"),&[D((c.int(v_byte_136.get())&c.int(D(255.0)))as f64)])?;}}}
}}}}
return Ok(v_data_127.get());
}
Ok(U)
}
// mchoseV3IsRejection @ 591
fn v_mchoseV3IsRejection_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_body_138=Cell::new(U);
store(&v_body_138,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3ReplyCommand")?,U,&[v_body_138.get()])?,D(0.0)));if c.truth(left){B(c.eq({let left=c.get(v_body_138.get(),c.load("m_mchose_v3",super::m_mchose_v3::init,"FLAGS_OFFSET")?)?;if left.nil(){D(0.0)}else{left}},D(0.0)))}else{left}};if c.truth(left){B(c.eq({let left=c.get(v_body_138.get(),c.load("m_mchose_v3",super::m_mchose_v3::init,"LENGTH_OFFSET")?)?;if left.nil(){D(0.0)}else{left}},D(0.0)))}else{left}});
}
Ok(U)
}
// mchoseV3IsBusy @ 605
fn v_mchoseV3IsBusy_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_140=Cell::new(U);
store(&v_payload_140,arg(args,0));
{

return Ok({let left=B(c.eq(c.get(v_payload_140.get(),S("length"))?,D(1.0)));if c.truth(left){B(c.eq(c.get(v_payload_140.get(),D(0.0))?,D(255.0)))}else{left}});
}
Ok(U)
}
// callback @ 162
fn v_callback_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_142=Cell::new(U);
let v_offset_143=Cell::new(U);
store(&v_data_142,arg(args,0));
store(&v_offset_143,arg(args,1));
Ok(D((c.int({let left=c.get(v_data_142.get(),v_offset_143.get())?;if left.nil(){D(0.0)}else{left}})|c.int(D((c.int({let left=c.get(v_data_142.get(),c.add(v_offset_143.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64)))as f64))
}
// callback @ 374
fn v_callback_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_product_146=Cell::new(U);
store(&v_product_146,arg(args,0));
Ok(c.get(v_product_146.get(),S("productId"))?)
}
