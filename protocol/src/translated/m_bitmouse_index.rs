// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// bitmouse/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_bitmouse_index","bitmouseChecksum",c.func(v_bitmouseChecksum_1,false,None,&[]));
c.define("m_bitmouse_index","bitmouseEncodeRequest",c.func(v_bitmouseEncodeRequest_6,false,None,&[]));
c.define("m_bitmouse_index","bitmouseDecodeReply",c.func(v_bitmouseDecodeReply_13,false,None,&[]));
c.define("m_bitmouse_index","bitmouseDecodePollingRate",c.func(v_bitmouseDecodePollingRate_17,false,None,&[]));
c.define("m_bitmouse_index","bitmouseEncodePollingRate",c.func(v_bitmouseEncodePollingRate_23,false,None,&[]));
c.define("m_bitmouse_index","bitmouseDecodeDeviceType",c.func(v_bitmouseDecodeDeviceType_29,false,None,&[]));
c.define("m_bitmouse_index","bitmouseDecodeSensorMode",c.func(v_bitmouseDecodeSensorMode_35,false,None,&[]));
c.define("m_bitmouse_index","bitmouseEncodeSensorMode",c.func(v_bitmouseEncodeSensorMode_41,false,None,&[]));
c.define("m_bitmouse_index","bitmouseDecodeLiftOffLevel",c.func(v_bitmouseDecodeLiftOffLevel_47,false,None,&[]));
c.define("m_bitmouse_index","bitmouseLiftOffMillimetres",c.func(v_bitmouseLiftOffMillimetres_49,false,None,&[]));
c.define("m_bitmouse_index","bitmouseLiftOffCode",c.func(v_bitmouseLiftOffCode_51,false,None,&[]));
c.define("m_bitmouse_index","bitmouseSetLiftOffRequest",c.func(v_bitmouseSetLiftOffRequest_53,false,None,&[]));
c.define("m_bitmouse_index","bitmouseSetFarDistanceRequest",c.func(v_bitmouseSetFarDistanceRequest_58,false,None,&[]));
c.define("m_bitmouse_index","bitmouseSetSensorModeRequest",c.func(v_bitmouseSetSensorModeRequest_63,false,None,&[]));
c.define("m_bitmouse_index","bitmouseDecodeConfig",c.func(v_bitmouseDecodeConfig_68,false,None,&[]));
c.define("m_bitmouse_index","bitmouseAddressDataRequest",c.func(v_bitmouseAddressDataRequest_70,false,None,&[]));
c.define("m_bitmouse_index","bitmouseDpiBlockAddresses",c.func(v_bitmouseDpiBlockAddresses_76,false,None,&[]));
c.define("m_bitmouse_index","bitmouseDecodeDpiBlock",c.func(v_bitmouseDecodeDpiBlock_80,false,None,&[]));
c.define("m_bitmouse_index","bitmouseProductForCidMid",c.func(v_bitmouseProductForCidMid_87,false,None,&[]));
c.define("m_bitmouse_index","bitmouseDpiOptions",c.func(v_bitmouseDpiOptions_89,false,None,&[]));
c.define("m_bitmouse_index","bitmouseDpiIsOnGrid",c.func(v_bitmouseDpiIsOnGrid_97,false,None,&[]));
c.define("m_bitmouse_index","bitmouseEnabledStages",c.func(v_bitmouseEnabledStages_104,false,None,&[]));
c.define("m_bitmouse_index","bitmouseSetDpiRequest",c.func(v_bitmouseSetDpiRequest_111,false,None,&[]));
c.define("m_bitmouse_index","bitmouseSetSleepRequest",c.func(v_bitmouseSetSleepRequest_116,false,None,&[]));
c.define("m_bitmouse_index","bitmouseSetSilentHeightRequest",c.func(v_bitmouseSetSilentHeightRequest_121,false,None,&[]));
c.define("m_bitmouse_index","bitmouseSetFlagRequest",c.func(v_bitmouseSetFlagRequest_127,false,None,&[]));
c.define("m_bitmouse_index","bitmouseDecodeCidMid",c.func(v_bitmouseDecodeCidMid_131,false,None,&[]));
c.define("m_bitmouse_index","bitmouseDecodeVersion",c.func(v_bitmouseDecodeVersion_133,false,None,&[]));
c.define("m_bitmouse_index","BITMOUSE_REPORT_ID",D(8.0));
c.define("m_bitmouse_index","BITMOUSE_FRAME_LENGTH",D(63.0));
c.define("m_bitmouse_index","BITMOUSE_COMMAND_CODE",D(114.0));
c.define("m_bitmouse_index","BITMOUSE_PAYLOAD_OFFSET",D(7.0));
c.define("m_bitmouse_index","BITMOUSE_REPLY_PAYLOAD_OFFSET",D(6.0));
c.define("m_bitmouse_index","BITMOUSE_ERROR_STATUS",D(255.0));
c.define("m_bitmouse_index","BITMOUSE_USAGE_PAGE",D(65285.0));
c.define("m_bitmouse_index","BITMOUSE_USAGE",D(1.0));
c.define("m_bitmouse_index","BITMOUSE_TARGET",c.obj(&[(S("device"),D(0.0)),
(S("mouseBehindReceiver"),D(1.0))]));
c.define("m_bitmouse_index","BITMOUSE_COMMAND",c.literal("{\"setReportRate\":1,\"setDpi\":2,\"setSilentHeight\":3,\"setFarDistance\":27,\"setSensorModel\":31,\"getBatteryLevel\":7,\"getCurrentMouseConfig\":9,\"setLinearCorrection\":11,\"setRippleControl\":12,\"setMotionSync\":13,\"getBatteryChargingStatus\":15,\"setSensorSleepTime\":21,\"setStabilizationTime\":22,\"getAddressData\":23,\"getDeviceType\":26,\"getDeviceVersion\":28,\"mouseCidMid\":74,\"getDongleConnectStatus\":129,\"getDongleVersion\":136,\"getMouseCidMidDongle\":137}")?);
c.define("m_bitmouse_index","BITMOUSE_LENGTHS",c.literal("{\"setReportRate\":[3,1],\"setDpi\":[12,10],\"setSilentHeight\":[4,2],\"setFarDistance\":[3,1],\"setSensorModel\":[3,1],\"getBatteryLevel\":[2,1],\"getCurrentMouseConfig\":[19,17],\"setLinearCorrection\":[3,1],\"setRippleControl\":[3,1],\"setMotionSync\":[3,1],\"getBatteryChargingStatus\":[2,1],\"setSensorSleepTime\":[5,2],\"setStabilizationTime\":[3,1],\"getAddressData\":[10,13],\"getDeviceType\":[2,1],\"getDeviceVersion\":[5,3],\"mouseCidMid\":[8,6],\"getDongleConnectStatus\":[3,1],\"getDongleVersion\":[5,3],\"getMouseCidMidDongle\":[8,6]}")?);
c.define("m_bitmouse_index","BITMOUSE_POLLING_RATES",c.list(&[c.list(&[D(0.0),D(1000.0)]),c.list(&[D(1.0),D(500.0)]),c.list(&[D(2.0),D(250.0)]),c.list(&[D(3.0),D(125.0)]),c.list(&[D(4.0),D(8000.0)]),c.list(&[D(5.0),D(4000.0)]),c.list(&[D(6.0),D(2000.0)])]));
c.define("m_bitmouse_index","BITMOUSE_DEVICE_TYPES",c.list(&[c.list(&[D(0.0),S("dongle1K")]),c.list(&[D(1.0),S("dongle4K")]),c.list(&[D(2.0),S("wired1K")]),c.list(&[D(3.0),S("wired8K")]),c.list(&[D(4.0),S("dongle2K")]),c.list(&[D(5.0),S("dongle8K")]),c.list(&[D(6.0),S("wired2K")]),c.list(&[D(7.0),S("wired4K")])]));
c.define("m_bitmouse_index","BITMOUSE_ADDRESS",c.obj(&[(S("sensorModel"),D(74.0)),
(S("farDistance"),D(75.0)),
(S("sensorAngle"),D(2692.0))]));
c.define("m_bitmouse_index","BITMOUSE_SENSOR_MODES",c.list(&[c.list(&[D(0.0),S("Eco")]),c.list(&[D(4.0),S("High")]),c.list(&[D(5.0),S("Ultra")])]));
c.define("m_bitmouse_index","BITMOUSE_LIFT_OFF_MIN_CODE",D(1.0));
c.define("m_bitmouse_index","BITMOUSE_LIFT_OFF_MAX_CODE",D(11.0));
c.define("m_bitmouse_index","BITMOUSE_DPI_BLOCK_ADDRESS",D(1.0));
c.define("m_bitmouse_index","BITMOUSE_DPI_BLOCK_CHUNK",D(10.0));
c.define("m_bitmouse_index","BITMOUSE_DPI_BLOCK_CHUNKS",D(7.0));
c.define("m_bitmouse_index","BITMOUSE_DPI_STAGE_COUNT",D(8.0));
c.define("m_bitmouse_index","BITMOUSE_DPI_STAGE_LENGTH",D(8.0));
c.define("m_bitmouse_index","BITMOUSE_ADDRESS_DATA_OFFSET",D(3.0));
c.define("m_bitmouse_index","BITMOUSE_DEFAULT_LIFT_OFF",c.obj(&[(S("kind"),S("slider")),
(S("min"),D(1.0)),
(S("max"),D(11.0)),
(S("stops"),c.list(&[D(1.0),D(4.0),D(11.0)]))]));
c.define("m_bitmouse_index","VXE_R1_NK",c.obj(&[(S("name"),S("VXE R1 NK")),
(S("brand"),S("VXE")),
(S("sensor"),S("PAW3395SE")),
(S("cidMid"),S("2,8")),
(S("catalogProductId"),D(4684.0)),
(S("maxPollingHz"),D(1000.0)),
(S("liftOff"),c.obj(&[(S("kind"),S("millimetres")),
(S("stops"),c.list(&[D(1.0),D(2.0)]))])),
(S("profiles"),D(4.0)),
(S("readOnly"),B(true))]));
c.define("m_bitmouse_index","A9_PLUS_2_0",c.obj(&[(S("name"),S("ATK A9 Plus 2.0+")),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,13")),
(S("catalogProductId"),D(4707.0)),
(S("maxPollingHz"),D(1000.0))]));
c.define("m_bitmouse_index","A9_PLUS_3_0",c.obj(&[(S("name"),S("ATK A9 Plus 3.0 NK")),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,34")),
(S("catalogProductId"),D(4919.0))]));
c.define("m_bitmouse_index","BITMOUSE_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(4436.0),c.obj(&[(S("name"),S("ATK ZERO")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,1")),
(S("catalogProductId"),D(4436.0))])]),c.list(&[D(4437.0),c.obj(&[(S("name"),S("ATK ZERO")),
(S("receiver"),B(true)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,1")),
(S("catalogProductId"),D(4436.0))])]),c.list(&[D(4571.0),c.obj(&[(S("name"),S("ATK A9 Pro Max 2.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3395Ultra")),
(S("cidMid"),S("2,1")),
(S("catalogProductId"),D(4571.0))])]),c.list(&[D(4572.0),c.obj(&[(S("name"),S("NK mouse 8K NANO dongle")),
(S("receiver"),B(true)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S(""))])]),c.list(&[D(4625.0),c.obj(&[(S("name"),S("ATK A9 Ultimate 3.0")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,2")),
(S("catalogProductId"),D(4625.0))])]),c.list(&[D(4627.0),c.obj(&[(S("name"),S("VXE V3 NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3311")),
(S("cidMid"),S("2,5")),
(S("catalogProductId"),D(4627.0))])]),c.list(&[D(4628.0),c.obj(&[(S("name"),S("VXE V3 PRO NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3395SE")),
(S("cidMid"),S("2,6")),
(S("catalogProductId"),D(4628.0))])]),c.list(&[D(4629.0),c.obj(&[(S("name"),S("VXE V3 Plus")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3395Ultra")),
(S("cidMid"),S("2,7")),
(S("catalogProductId"),D(4629.0))])]),c.list(&[D(4630.0),{let v_obj_135=c.obj(&[]);c.copy(v_obj_135,c.load("m_bitmouse_index",super::m_bitmouse_index::init,"A9_PLUS_2_0")?)?;
c.set(v_obj_135,S("receiver"),B(true))?;
c.set(v_obj_135,S("pairedMice"),c.list(&[c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"A9_PLUS_2_0")?,S("cidMid"))?,c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"VXE_R1_NK")?,S("cidMid"))?,c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"A9_PLUS_3_0")?,S("cidMid"))?]))?;v_obj_135}]),c.list(&[D(4642.0),c.obj(&[(S("name"),S("ATK A9 SE NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3311")),
(S("cidMid"),S("2,2")),
(S("catalogProductId"),D(4642.0))])]),c.list(&[D(4643.0),c.obj(&[(S("name"),S("ATK A9 2.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3395SE")),
(S("cidMid"),S("2,3")),
(S("catalogProductId"),D(4643.0))])]),c.list(&[D(4644.0),c.obj(&[(S("name"),S("ATK A9 Plus NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3395Ultra")),
(S("cidMid"),S("2,4")),
(S("catalogProductId"),D(4644.0))])]),c.list(&[D(4666.0),c.obj(&[(S("name"),S("ATK Ghost Ultimate")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,3")),
(S("catalogProductId"),D(4666.0))])]),c.list(&[D(4684.0),{let v_obj_136=c.obj(&[]);c.copy(v_obj_136,c.load("m_bitmouse_index",super::m_bitmouse_index::init,"VXE_R1_NK")?)?;
c.set(v_obj_136,S("receiver"),B(false))?;v_obj_136}]),c.list(&[D(4685.0),c.obj(&[(S("name"),S("VXE R1 S NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3311")),
(S("cidMid"),S("2,9")),
(S("catalogProductId"),D(4685.0))])]),c.list(&[D(4687.0),c.obj(&[(S("name"),S("Wireless mouse 8k dongle-L0")),
(S("receiver"),B(true)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S(""))])]),c.list(&[D(4689.0),c.obj(&[(S("name"),S("ATK A9 Mini +")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,4")),
(S("catalogProductId"),D(4689.0))])]),c.list(&[D(4707.0),{let v_obj_137=c.obj(&[]);c.copy(v_obj_137,c.load("m_bitmouse_index",super::m_bitmouse_index::init,"A9_PLUS_2_0")?)?;
c.set(v_obj_137,S("receiver"),B(false))?;v_obj_137}]),c.list(&[D(4708.0),c.obj(&[(S("name"),S("ATK A9 Pro Max 2.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,14")),
(S("catalogProductId"),D(4708.0))])]),c.list(&[D(4712.0),c.obj(&[(S("name"),S("ATK A9 Mini")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,16")),
(S("catalogProductId"),D(4712.0))])]),c.list(&[D(4731.0),c.obj(&[(S("name"),S("VXE V3 PRO Max")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,15")),
(S("catalogProductId"),D(4731.0))])]),c.list(&[D(4743.0),c.obj(&[(S("name"),S("ATK A9 Ultimate +")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,9")),
(S("catalogProductId"),D(4743.0))])]),c.list(&[D(4744.0),c.obj(&[(S("name"),S("ATK A9 Air +")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,6")),
(S("catalogProductId"),D(4744.0))])]),c.list(&[D(4751.0),c.obj(&[(S("name"),S("ATK A9 ULTRA MAX 2.0 +")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,7")),
(S("catalogProductId"),D(4751.0))])]),c.list(&[D(4752.0),c.obj(&[(S("name"),S("Wireless mouse 8k dongle-M1")),
(S("receiver"),B(true)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S(""))])]),c.list(&[D(4753.0),c.obj(&[(S("name"),S("Wireless mouse 8k NANO dongle-M1")),
(S("receiver"),B(true)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S(""))])]),c.list(&[D(4761.0),c.obj(&[(S("name"),S("ATK X1 SE Nearlink")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3395SE")),
(S("cidMid"),S("2,16")),
(S("catalogProductId"),D(4761.0))])]),c.list(&[D(4762.0),c.obj(&[(S("name"),S("VXE R1 PRO MAX 2.0 NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,17")),
(S("catalogProductId"),D(4762.0))])]),c.list(&[D(4766.0),c.obj(&[(S("name"),S("ATK ZERO +")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,8")),
(S("catalogProductId"),D(4766.0))])]),c.list(&[D(4771.0),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,18")),
(S("catalogProductId"),D(4771.0))])]),c.list(&[D(4783.0),c.obj(&[(S("name"),S("Wireless mouse 8k NANO dongle-L")),
(S("receiver"),B(true)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S(""))])]),c.list(&[D(4785.0),c.obj(&[(S("name"),S("VXE R2 SE NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3315")),
(S("cidMid"),S("2,19")),
(S("catalogProductId"),D(4785.0))])]),c.list(&[D(4813.0),c.obj(&[(S("name"),S("Wireless mouse 8k NANO dongle-M1")),
(S("receiver"),B(true)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S(""))])]),c.list(&[D(4814.0),c.obj(&[(S("name"),S("ATK PHANTOM ULTIMATE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,10")),
(S("catalogProductId"),D(4814.0))])]),c.list(&[D(4816.0),c.obj(&[(S("name"),S("ATK A9 NB ULTRA")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,20")),
(S("catalogProductId"),D(4816.0))])]),c.list(&[D(4817.0),c.obj(&[(S("name"),S("Wireless mouse -8K TOWER dongle")),
(S("receiver"),B(true)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S(""))])]),c.list(&[D(4818.0),c.obj(&[(S("name"),S("VXE V3 NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3315")),
(S("cidMid"),S("2,21")),
(S("catalogProductId"),D(4818.0))])]),c.list(&[D(4824.0),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,11")),
(S("catalogProductId"),D(4824.0))])]),c.list(&[D(4825.0),c.obj(&[(S("name"),S("ATK X1 ULTIMATE 2.0+")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,12")),
(S("catalogProductId"),D(4825.0))])]),c.list(&[D(4828.0),c.obj(&[(S("name"),S("VXE R1 SE+")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,22")),
(S("catalogProductId"),D(4828.0))])]),c.list(&[D(4830.0),c.obj(&[(S("name"),S("ATK X1 Ultra Max 2.0 + Tri-Mode")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,13")),
(S("catalogProductId"),D(4830.0))])]),c.list(&[D(4833.0),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,23")),
(S("catalogProductId"),D(4833.0))])]),c.list(&[D(4835.0),c.obj(&[(S("name"),S("ATK U2 Plus NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,25")),
(S("catalogProductId"),D(4835.0))])]),c.list(&[D(4842.0),c.obj(&[(S("name"),S("Wireless mouse 8k dongle-G")),
(S("receiver"),B(true)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S(""))])]),c.list(&[D(4844.0),c.obj(&[(S("name"),S("ATK X1 Air+")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,14")),
(S("catalogProductId"),D(4844.0))])]),c.list(&[D(4849.0),c.obj(&[(S("name"),S("ATK A9 Ultimate +")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,15")),
(S("catalogProductId"),D(4849.0))])]),c.list(&[D(4864.0),c.obj(&[(S("name"),S("ATK A9 Plus NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950DM")),
(S("cidMid"),S("2,26")),
(S("catalogProductId"),D(4864.0))])]),c.list(&[D(4865.0),c.obj(&[(S("name"),S("ATK A9 Pro Max 2.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950DM")),
(S("cidMid"),S("2,27")),
(S("catalogProductId"),D(4865.0))])]),c.list(&[D(4866.0),c.obj(&[(S("name"),S("Wireless mouse 8k dongle-O")),
(S("receiver"),B(true)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S(""))])]),c.list(&[D(4868.0),c.obj(&[(S("name"),S("ATK F1 V3 ULTIMATE+")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,17")),
(S("catalogProductId"),D(4868.0))])]),c.list(&[D(4869.0),c.obj(&[(S("name"),S("ATK A9 3.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,29")),
(S("catalogProductId"),D(4869.0))])]),c.list(&[D(4870.0),c.obj(&[(S("name"),S("VXE V3 PRO NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,30")),
(S("catalogProductId"),D(4870.0))])]),c.list(&[D(4871.0),c.obj(&[(S("name"),S("ATK F1 V3 ULTRA MAX")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,19")),
(S("catalogProductId"),D(4871.0))])]),c.list(&[D(4872.0),c.obj(&[(S("name"),S("ATK F1 V3 ULTIMATE+")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,18")),
(S("catalogProductId"),D(4872.0))])]),c.list(&[D(4875.0),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,20")),
(S("catalogProductId"),D(4875.0))])]),c.list(&[D(4878.0),c.obj(&[(S("name"),S("ATK X1 SE NK")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,33")),
(S("catalogProductId"),D(4878.0))])]),c.list(&[D(4879.0),c.obj(&[(S("name"),S("ATK A9 SE 3.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3315")),
(S("cidMid"),S("2,32")),
(S("catalogProductId"),D(4879.0))])]),c.list(&[D(4880.0),c.obj(&[(S("name"),S("VXE R1 S NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3315")),
(S("cidMid"),S("2,31")),
(S("catalogProductId"),D(4880.0))])]),c.list(&[D(4881.0),c.obj(&[(S("name"),S("VXE R1 NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,28")),
(S("catalogProductId"),D(4881.0))])]),c.list(&[D(4882.0),c.obj(&[(S("name"),S("ATK PHANTOM ULTIMATE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,21")),
(S("catalogProductId"),D(4882.0))])]),c.list(&[D(4884.0),c.obj(&[(S("name"),S("ATK A9 Ultimate")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,22")),
(S("catalogProductId"),D(4884.0))])]),c.list(&[D(4885.0),c.obj(&[(S("name"),S("Wireless mouse 8k NANO dongle-M1")),
(S("receiver"),B(true)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S(""))])]),c.list(&[D(4900.0),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,23")),
(S("catalogProductId"),D(4900.0))])]),c.list(&[D(4901.0),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,29")),
(S("catalogProductId"),D(4901.0))])]),c.list(&[D(4902.0),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,25")),
(S("catalogProductId"),D(4902.0))])]),c.list(&[D(4913.0),c.obj(&[(S("name"),S("ATK ZERO + GENGAR EDITION")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,24")),
(S("catalogProductId"),D(4913.0))])]),c.list(&[D(4914.0),c.obj(&[(S("name"),S("Wireless mouse 8k dongle-G")),
(S("receiver"),B(true)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S(""))])]),c.list(&[D(4919.0),{let v_obj_138=c.obj(&[]);c.copy(v_obj_138,c.load("m_bitmouse_index",super::m_bitmouse_index::init,"A9_PLUS_3_0")?)?;
c.set(v_obj_138,S("receiver"),B(false))?;v_obj_138}]),c.list(&[D(4920.0),c.obj(&[(S("name"),S("ATK A9 Pro Max 3.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,35")),
(S("catalogProductId"),D(4920.0))])]),c.list(&[D(4924.0),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("5,3")),
(S("catalogProductId"),D(4924.0))])]),c.list(&[D(4925.0),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,36")),
(S("catalogProductId"),D(4925.0))])]),c.list(&[D(4926.0),c.obj(&[(S("name"),S("Wireless mouse 8k NANO dongle-A1")),
(S("receiver"),B(true)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S(""))])]),c.list(&[D(4927.0),c.obj(&[(S("name"),S("NK mouse NANO dongle")),
(S("receiver"),B(true)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S(""))])]),c.list(&[D(4931.0),c.obj(&[(S("name"),S("ATK A9 Air")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,26")),
(S("catalogProductId"),D(4931.0))])]),c.list(&[D(4932.0),c.obj(&[(S("name"),S("ATK F1 V3 ULTIMATE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,27")),
(S("catalogProductId"),D(4932.0))])]),c.list(&[D(4933.0),c.obj(&[(S("name"),S("ATK F1 V3 ULTIMATE+")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,28")),
(S("catalogProductId"),D(4933.0))])]),c.list(&[D(4934.0),c.obj(&[(S("name"),S("Wireless mouse 8k dongle-M2")),
(S("receiver"),B(true)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S(""))])]),c.list(&[D(4935.0),c.obj(&[(S("name"),S("Wireless mouse 8k NANO dongle-M1")),
(S("receiver"),B(true)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S(""))])]),c.list(&[D(4936.0),c.obj(&[(S("name"),S("Wireless mouse 8k NANO dongle-M1")),
(S("receiver"),B(true)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S(""))])]),c.list(&[D(4939.0),c.obj(&[(S("name"),S("Wireless mouse 8k dongle")),
(S("receiver"),B(true)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S(""))])]),c.list(&[D(4940.0),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,37")),
(S("catalogProductId"),D(4940.0))])]),c.list(&[D(4941.0),c.obj(&[(S("name"),S("ATK A9 SE 3.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3315")),
(S("cidMid"),S("2,39")),
(S("catalogProductId"),D(4941.0))])]),c.list(&[D(4942.0),c.obj(&[(S("name"),S("ATK A9 3.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,38")),
(S("catalogProductId"),D(4942.0))])]),c.list(&[D(4943.0),c.obj(&[(S("name"),S("ATK A9 Plus 3.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,40")),
(S("catalogProductId"),D(4943.0))])]),c.list(&[D(4944.0),c.obj(&[(S("name"),S("ATK A9 Pro Max 3.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,41")),
(S("catalogProductId"),D(4944.0))])]),c.list(&[D(4951.0),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,30")),
(S("catalogProductId"),D(4951.0))])]),c.list(&[D(4954.0),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,31")),
(S("catalogProductId"),D(4954.0))])]),c.list(&[D(4955.0),c.obj(&[(S("name"),S("VXE R1 S NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3315")),
(S("cidMid"),S("2,44")),
(S("catalogProductId"),D(4955.0))])]),c.list(&[D(4956.0),c.obj(&[(S("name"),S("VXE R1 NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,43")),
(S("catalogProductId"),D(4956.0))])]),c.list(&[D(4957.0),c.obj(&[(S("name"),S("VXE V3 NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3315")),
(S("cidMid"),S("2,45")),
(S("catalogProductId"),D(4957.0))])]),c.list(&[D(4958.0),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,46")),
(S("catalogProductId"),D(4958.0))])]),c.list(&[D(4966.0),c.obj(&[(S("name"),S("VXE V3 Silent NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3315")),
(S("cidMid"),S("2,48")),
(S("catalogProductId"),D(4966.0))])]),c.list(&[D(4967.0),c.obj(&[(S("name"),S("VXE V3 Pro Silent NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,49")),
(S("catalogProductId"),D(4967.0))])]),c.list(&[D(4968.0),c.obj(&[(S("name"),S("VXE R1 SE+")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,42")),
(S("catalogProductId"),D(4968.0))])]),c.list(&[D(4969.0),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,47")),
(S("catalogProductId"),D(4969.0))])]),c.list(&[D(4977.0),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,33")),
(S("catalogProductId"),D(4977.0))])]),c.list(&[D(4978.0),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,35")),
(S("catalogProductId"),D(4978.0))])]),c.list(&[D(4980.0),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,34")),
(S("catalogProductId"),D(4980.0))])]),c.list(&[D(4981.0),c.obj(&[(S("name"),S("Wireless mouse 8k dongle-O")),
(S("receiver"),B(true)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S(""))])]),c.list(&[D(4982.0),c.obj(&[(S("name"),S("ATK X1 V3 SE NK")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,50")),
(S("catalogProductId"),D(4982.0))])]),c.list(&[D(4990.0),c.obj(&[(S("name"),S("ATK PHANTOM ULTIMATE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,36")),
(S("catalogProductId"),D(4990.0))])]),c.list(&[D(4997.0),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,38")),
(S("catalogProductId"),D(4997.0))])])])])?);
c.define("m_bitmouse_index","BITMOUSE_MICE_BY_CID_MID",c.new_(c.global("Map"),&[c.list(&[c.list(&[S("1,1"),c.obj(&[(S("name"),S("ATK ZERO")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,1")),
(S("catalogProductId"),D(4436.0))])]),c.list(&[S("1,2"),c.obj(&[(S("name"),S("ATK A9 Ultimate 3.0")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,2")),
(S("catalogProductId"),D(4625.0))])]),c.list(&[S("1,3"),c.obj(&[(S("name"),S("ATK Ghost Ultimate")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,3")),
(S("catalogProductId"),D(4666.0))])]),c.list(&[S("1,4"),c.obj(&[(S("name"),S("ATK A9 Mini +")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,4")),
(S("catalogProductId"),D(4689.0))])]),c.list(&[S("1,6"),c.obj(&[(S("name"),S("ATK A9 Air +")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,6")),
(S("catalogProductId"),D(4744.0))])]),c.list(&[S("1,7"),c.obj(&[(S("name"),S("ATK A9 ULTRA MAX 2.0 +")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,7")),
(S("catalogProductId"),D(4751.0))])]),c.list(&[S("1,8"),c.obj(&[(S("name"),S("ATK ZERO +")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,8")),
(S("catalogProductId"),D(4766.0))])]),c.list(&[S("1,9"),c.obj(&[(S("name"),S("ATK A9 Ultimate +")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,9")),
(S("catalogProductId"),D(4743.0))])]),c.list(&[S("1,10"),c.obj(&[(S("name"),S("ATK PHANTOM ULTIMATE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,10")),
(S("catalogProductId"),D(4814.0))])]),c.list(&[S("1,11"),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,11")),
(S("catalogProductId"),D(4824.0))])]),c.list(&[S("1,12"),c.obj(&[(S("name"),S("ATK X1 ULTIMATE 2.0+")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,12")),
(S("catalogProductId"),D(4825.0))])]),c.list(&[S("1,13"),c.obj(&[(S("name"),S("ATK X1 Ultra Max 2.0 + Tri-Mode")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,13")),
(S("catalogProductId"),D(4830.0))])]),c.list(&[S("1,14"),c.obj(&[(S("name"),S("ATK X1 Air+")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,14")),
(S("catalogProductId"),D(4844.0))])]),c.list(&[S("1,15"),c.obj(&[(S("name"),S("ATK A9 Ultimate +")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,15")),
(S("catalogProductId"),D(4849.0))])]),c.list(&[S("1,16"),c.obj(&[(S("name"),S("ATK A9 Mini")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,16")),
(S("catalogProductId"),D(4712.0))])]),c.list(&[S("1,17"),c.obj(&[(S("name"),S("ATK F1 V3 ULTIMATE+")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,17")),
(S("catalogProductId"),D(4868.0))])]),c.list(&[S("1,18"),c.obj(&[(S("name"),S("ATK F1 V3 ULTIMATE+")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,18")),
(S("catalogProductId"),D(4872.0))])]),c.list(&[S("1,19"),c.obj(&[(S("name"),S("ATK F1 V3 ULTRA MAX")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,19")),
(S("catalogProductId"),D(4871.0))])]),c.list(&[S("1,20"),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,20")),
(S("catalogProductId"),D(4875.0))])]),c.list(&[S("1,21"),c.obj(&[(S("name"),S("ATK PHANTOM ULTIMATE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,21")),
(S("catalogProductId"),D(4882.0))])]),c.list(&[S("1,22"),c.obj(&[(S("name"),S("ATK A9 Ultimate")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,22")),
(S("catalogProductId"),D(4884.0))])]),c.list(&[S("1,23"),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,23")),
(S("catalogProductId"),D(4900.0))])]),c.list(&[S("1,24"),c.obj(&[(S("name"),S("ATK ZERO + GENGAR EDITION")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,24")),
(S("catalogProductId"),D(4913.0))])]),c.list(&[S("1,25"),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,25")),
(S("catalogProductId"),D(4902.0))])]),c.list(&[S("1,26"),c.obj(&[(S("name"),S("ATK A9 Air")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,26")),
(S("catalogProductId"),D(4931.0))])]),c.list(&[S("1,27"),c.obj(&[(S("name"),S("ATK F1 V3 ULTIMATE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,27")),
(S("catalogProductId"),D(4932.0))])]),c.list(&[S("1,28"),c.obj(&[(S("name"),S("ATK F1 V3 ULTIMATE+")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,28")),
(S("catalogProductId"),D(4933.0))])]),c.list(&[S("1,29"),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("1,29")),
(S("catalogProductId"),D(4901.0))])]),c.list(&[S("1,30"),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,30")),
(S("catalogProductId"),D(4951.0))])]),c.list(&[S("1,31"),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,31")),
(S("catalogProductId"),D(4954.0))])]),c.list(&[S("1,33"),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,33")),
(S("catalogProductId"),D(4977.0))])]),c.list(&[S("1,34"),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,34")),
(S("catalogProductId"),D(4980.0))])]),c.list(&[S("1,35"),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,35")),
(S("catalogProductId"),D(4978.0))])]),c.list(&[S("1,36"),c.obj(&[(S("name"),S("ATK PHANTOM ULTIMATE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,36")),
(S("catalogProductId"),D(4990.0))])]),c.list(&[S("1,38"),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("1,38")),
(S("catalogProductId"),D(4997.0))])]),c.list(&[S("2,1"),c.obj(&[(S("name"),S("ATK A9 Pro Max 2.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3395Ultra")),
(S("cidMid"),S("2,1")),
(S("catalogProductId"),D(4571.0))])]),c.list(&[S("2,2"),c.obj(&[(S("name"),S("ATK A9 SE NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3311")),
(S("cidMid"),S("2,2")),
(S("catalogProductId"),D(4642.0))])]),c.list(&[S("2,3"),c.obj(&[(S("name"),S("ATK A9 2.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3395SE")),
(S("cidMid"),S("2,3")),
(S("catalogProductId"),D(4643.0))])]),c.list(&[S("2,4"),c.obj(&[(S("name"),S("ATK A9 Plus NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3395Ultra")),
(S("cidMid"),S("2,4")),
(S("catalogProductId"),D(4644.0))])]),c.list(&[S("2,5"),c.obj(&[(S("name"),S("VXE V3 NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3311")),
(S("cidMid"),S("2,5")),
(S("catalogProductId"),D(4627.0))])]),c.list(&[S("2,6"),c.obj(&[(S("name"),S("VXE V3 PRO NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3395SE")),
(S("cidMid"),S("2,6")),
(S("catalogProductId"),D(4628.0))])]),c.list(&[S("2,7"),c.obj(&[(S("name"),S("VXE V3 Plus")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3395Ultra")),
(S("cidMid"),S("2,7")),
(S("catalogProductId"),D(4629.0))])]),c.list(&[S("2,8"),{let v_obj_139=c.obj(&[]);c.copy(v_obj_139,c.load("m_bitmouse_index",super::m_bitmouse_index::init,"VXE_R1_NK")?)?;
c.set(v_obj_139,S("receiver"),B(false))?;v_obj_139}]),c.list(&[S("2,9"),c.obj(&[(S("name"),S("VXE R1 S NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3311")),
(S("cidMid"),S("2,9")),
(S("catalogProductId"),D(4685.0))])]),c.list(&[S("2,13"),{let v_obj_140=c.obj(&[]);c.copy(v_obj_140,c.load("m_bitmouse_index",super::m_bitmouse_index::init,"A9_PLUS_2_0")?)?;
c.set(v_obj_140,S("receiver"),B(false))?;v_obj_140}]),c.list(&[S("2,14"),c.obj(&[(S("name"),S("ATK A9 Pro Max 2.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,14")),
(S("catalogProductId"),D(4708.0))])]),c.list(&[S("2,15"),c.obj(&[(S("name"),S("VXE V3 PRO Max")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,15")),
(S("catalogProductId"),D(4731.0))])]),c.list(&[S("2,16"),c.obj(&[(S("name"),S("ATK X1 SE Nearlink")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3395SE")),
(S("cidMid"),S("2,16")),
(S("catalogProductId"),D(4761.0))])]),c.list(&[S("2,17"),c.obj(&[(S("name"),S("VXE R1 PRO MAX 2.0 NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,17")),
(S("catalogProductId"),D(4762.0))])]),c.list(&[S("2,18"),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,18")),
(S("catalogProductId"),D(4771.0))])]),c.list(&[S("2,19"),c.obj(&[(S("name"),S("VXE R2 SE NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3315")),
(S("cidMid"),S("2,19")),
(S("catalogProductId"),D(4785.0))])]),c.list(&[S("2,20"),c.obj(&[(S("name"),S("ATK A9 NB ULTRA")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,20")),
(S("catalogProductId"),D(4816.0))])]),c.list(&[S("2,21"),c.obj(&[(S("name"),S("VXE V3 NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3315")),
(S("cidMid"),S("2,21")),
(S("catalogProductId"),D(4818.0))])]),c.list(&[S("2,22"),c.obj(&[(S("name"),S("VXE R1 SE+")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,22")),
(S("catalogProductId"),D(4828.0))])]),c.list(&[S("2,23"),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,23")),
(S("catalogProductId"),D(4833.0))])]),c.list(&[S("2,25"),c.obj(&[(S("name"),S("ATK U2 Plus NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,25")),
(S("catalogProductId"),D(4835.0))])]),c.list(&[S("2,26"),c.obj(&[(S("name"),S("ATK A9 Plus NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950DM")),
(S("cidMid"),S("2,26")),
(S("catalogProductId"),D(4864.0))])]),c.list(&[S("2,27"),c.obj(&[(S("name"),S("ATK A9 Pro Max 2.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950DM")),
(S("cidMid"),S("2,27")),
(S("catalogProductId"),D(4865.0))])]),c.list(&[S("2,28"),c.obj(&[(S("name"),S("VXE R1 NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,28")),
(S("catalogProductId"),D(4881.0))])]),c.list(&[S("2,29"),c.obj(&[(S("name"),S("ATK A9 3.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,29")),
(S("catalogProductId"),D(4869.0))])]),c.list(&[S("2,30"),c.obj(&[(S("name"),S("VXE V3 PRO NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,30")),
(S("catalogProductId"),D(4870.0))])]),c.list(&[S("2,31"),c.obj(&[(S("name"),S("VXE R1 S NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3315")),
(S("cidMid"),S("2,31")),
(S("catalogProductId"),D(4880.0))])]),c.list(&[S("2,32"),c.obj(&[(S("name"),S("ATK A9 SE 3.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3315")),
(S("cidMid"),S("2,32")),
(S("catalogProductId"),D(4879.0))])]),c.list(&[S("2,33"),c.obj(&[(S("name"),S("ATK X1 SE NK")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,33")),
(S("catalogProductId"),D(4878.0))])]),c.list(&[S("2,34"),{let v_obj_141=c.obj(&[]);c.copy(v_obj_141,c.load("m_bitmouse_index",super::m_bitmouse_index::init,"A9_PLUS_3_0")?)?;
c.set(v_obj_141,S("receiver"),B(false))?;v_obj_141}]),c.list(&[S("2,35"),c.obj(&[(S("name"),S("ATK A9 Pro Max 3.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,35")),
(S("catalogProductId"),D(4920.0))])]),c.list(&[S("2,36"),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,36")),
(S("catalogProductId"),D(4925.0))])]),c.list(&[S("2,37"),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,37")),
(S("catalogProductId"),D(4940.0))])]),c.list(&[S("2,38"),c.obj(&[(S("name"),S("ATK A9 3.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,38")),
(S("catalogProductId"),D(4942.0))])]),c.list(&[S("2,39"),c.obj(&[(S("name"),S("ATK A9 SE 3.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3315")),
(S("cidMid"),S("2,39")),
(S("catalogProductId"),D(4941.0))])]),c.list(&[S("2,40"),c.obj(&[(S("name"),S("ATK A9 Plus 3.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,40")),
(S("catalogProductId"),D(4943.0))])]),c.list(&[S("2,41"),c.obj(&[(S("name"),S("ATK A9 Pro Max 3.0 NK")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3950Ultra")),
(S("cidMid"),S("2,41")),
(S("catalogProductId"),D(4944.0))])]),c.list(&[S("2,42"),c.obj(&[(S("name"),S("VXE R1 SE+")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,42")),
(S("catalogProductId"),D(4968.0))])]),c.list(&[S("2,43"),c.obj(&[(S("name"),S("VXE R1 NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,43")),
(S("catalogProductId"),D(4956.0))])]),c.list(&[S("2,44"),c.obj(&[(S("name"),S("VXE R1 S NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3315")),
(S("cidMid"),S("2,44")),
(S("catalogProductId"),D(4955.0))])]),c.list(&[S("2,45"),c.obj(&[(S("name"),S("VXE V3 NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3315")),
(S("cidMid"),S("2,45")),
(S("catalogProductId"),D(4957.0))])]),c.list(&[S("2,46"),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,46")),
(S("catalogProductId"),D(4958.0))])]),c.list(&[S("2,47"),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,47")),
(S("catalogProductId"),D(4969.0))])]),c.list(&[S("2,48"),c.obj(&[(S("name"),S("VXE V3 Silent NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3315")),
(S("cidMid"),S("2,48")),
(S("catalogProductId"),D(4966.0))])]),c.list(&[S("2,49"),c.obj(&[(S("name"),S("VXE V3 Pro Silent NK")),
(S("brand"),S("VXE")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,49")),
(S("catalogProductId"),D(4967.0))])]),c.list(&[S("2,50"),c.obj(&[(S("name"),S("ATK X1 V3 SE NK")),
(S("receiver"),B(false)),
(S("sensor"),S("CORE26K")),
(S("cidMid"),S("2,50")),
(S("catalogProductId"),D(4982.0))])]),c.list(&[S("5,3"),c.obj(&[(S("name"),S("Mouse")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("5,3")),
(S("catalogProductId"),D(4924.0))])]),c.list(&[S("8,1"),c.obj(&[(S("name"),S("ATK ZERO +")),
(S("receiver"),B(false)),
(S("sensor"),S("PAW3955Master")),
(S("cidMid"),S("8,1")),
(S("catalogProductId"),D(4766.0))])])])])?);
c.define("m_bitmouse_index","BITMOUSE_PRODUCT_IDS",c.list(&{let mut v_v_142=Vec::new();v_v_142.extend(c.items(c.method(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_PRODUCTS")?,S("keys"),&[])?)?);v_v_142}));
c.define("m_bitmouse_index","BITMOUSE_DPI_RANGES",c.literal("{\"PAW3955Master\":{\"min\":10,\"max\":50000,\"segments\":[{\"until\":10000,\"step\":10},{\"until\":40000,\"step\":50},{\"until\":50001,\"step\":100}]},\"PAW3950Ultra\":{\"min\":10,\"max\":42000,\"segments\":[{\"until\":10000,\"step\":10},{\"until\":30000,\"step\":50},{\"until\":42001,\"step\":100}]},\"PAW3950DM\":{\"min\":50,\"max\":36000,\"segments\":[{\"until\":36001,\"step\":50}]},\"PAW3950\":{\"min\":50,\"max\":36000,\"segments\":[{\"until\":36001,\"step\":50}]},\"PAW3395Ultra\":{\"min\":100,\"max\":30000,\"segments\":[{\"until\":30001,\"step\":50}]},\"PAW3395\":{\"min\":100,\"max\":30000,\"segments\":[{\"until\":30001,\"step\":50}]},\"CORE26K\":{\"min\":50,\"max\":26000,\"segments\":[{\"until\":10000,\"step\":50},{\"until\":26001,\"step\":100}]},\"PAW3395SE\":{\"min\":200,\"max\":18000,\"segments\":[{\"until\":18001,\"step\":50}]},\"PAW3315\":{\"min\":200,\"max\":16000,\"segments\":[{\"until\":16001,\"step\":100}]},\"PAW3311\":{\"min\":200,\"max\":15000,\"segments\":[{\"until\":15001,\"step\":100}]}}")?);
Ok(U)
}
// bitmouseChecksum @ 117
fn v_bitmouseChecksum_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_2=Cell::new(U);
store(&v_frame_2,arg(args,0));
{
let v_sum_3=Cell::new(U);
store(&v_sum_3,D(0.0));
{let v_index_5=Cell::new(U);store(&v_index_5,D(1.0));'v_loop_4: while c.truth(B(c.cmp(v_index_5.get(),c.get(v_frame_2.get(),S("length"))?)<0.0)){c.step()?;'v_loop_4_next: {let _={let old=v_sum_3.get();let new=c.add(old,D((c.int(c.get(v_frame_2.get(),v_index_5.get())?)&c.int(D(255.0)))as f64));store(&v_sum_3,new);new};}let _={let old=v_index_5.get();let new=c.add(old,D(1.0));store(&v_index_5,new);new};}}
return Ok(D((c.int(v_sum_3.get())&c.int(D(255.0)))as f64));
}
Ok(U)
}
// callback @ 135
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_12=Cell::new(U);
store(&v_byte_12,arg(args,0));
Ok(D((c.int(v_byte_12.get())&c.int(D(255.0)))as f64))
}
// bitmouseEncodeRequest @ 123
fn v_bitmouseEncodeRequest_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_7=Cell::new(U);
store(&v_request_7,arg(args,0));
{
let v_frame_8=Cell::new(U);
let v_payload_9=Cell::new(U);
let v_room_10=Cell::new(U);
store(&v_frame_8,c.new_(c.global("Uint8Array"),&[c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_FRAME_LENGTH")?])?);
let _={let obj=v_frame_8.get();let key=D(1.0);c.set(obj,key,c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND_CODE")?)?};
let _={let obj=v_frame_8.get();let key=D(2.0);c.set(obj,key,D((c.int(c.get(v_request_7.get(),S("paramLen"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_frame_8.get();let key=D(3.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_frame_8.get();let key=D(4.0);c.set(obj,key,D((c.int({let left=c.get(v_request_7.get(),S("target"))?;if left.nil(){c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_TARGET")?,S("device"))?}else{left}})&c.int(D(255.0)))as f64))?};
let _={let obj=v_frame_8.get();let key=D(5.0);c.set(obj,key,D((c.int(c.get(v_request_7.get(),S("commandId"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_frame_8.get();let key=D(6.0);c.set(obj,key,D((c.int(c.get(v_request_7.get(),S("cmdLen"))?)&c.int(D(255.0)))as f64))?};
store(&v_payload_9,{let left=c.get(v_request_7.get(),S("payload"))?;if left.nil(){c.list(&[])}else{left}});
store(&v_room_10,D(c.num(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_FRAME_LENGTH")?)-c.num(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_PAYLOAD_OFFSET")?)));
if c.truth(B(c.cmp(c.get(v_payload_9.get(),S("length"))?,v_room_10.get())>0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("A BITMOUSE payload holds at most "),v_room_10.get(),S(" bytes.")])])?);}
let _=c.method(v_frame_8.get(),S("set"),&[c.method(v_payload_9.get(),S("map"),&[c.func(v_callback_11,false,Some(this),&[])])?,c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_PAYLOAD_OFFSET")?])?;
let _={let obj=v_frame_8.get();let key=D(0.0);c.set(obj,key,c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseChecksum")?,U,&[v_frame_8.get()])?)?};
return Ok(v_frame_8.get());
}
Ok(U)
}
// bitmouseDecodeReply @ 140
fn v_bitmouseDecodeReply_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_14=Cell::new(U);
store(&v_frame_14,arg(args,0));
{
let v_reported_15=Cell::new(U);
let v_available_16=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_frame_14.get(),S("length"))?,c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_REPLY_PAYLOAD_OFFSET")?)<0.0)){return Ok(Null);}
if c.truth(B(!c.eq(c.get(v_frame_14.get(),D(0.0))?,c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND_CODE")?))){return Ok(Null);}
store(&v_reported_15,{let left=c.get(v_frame_14.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_available_16,D(c.num(c.get(v_frame_14.get(),S("length"))?)-c.num(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_REPLY_PAYLOAD_OFFSET")?)));
return Ok(c.obj(&[(S("commandId"),c.get(v_frame_14.get(),D(4.0))?),
(S("target"),c.get(v_frame_14.get(),D(3.0))?),
(S("status"),c.get(v_frame_14.get(),D(1.0))?),
(S("cmdSn"),c.get(v_frame_14.get(),D(2.0))?),
(S("isError"),B(c.eq(c.get(v_frame_14.get(),D(1.0))?,c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_ERROR_STATUS")?))),
(S("payload"),c.method(v_frame_14.get(),S("slice"),&[c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_REPLY_PAYLOAD_OFFSET")?,c.add(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_REPLY_PAYLOAD_OFFSET")?,c.method(c.global("Math"),S("min"),&[v_reported_15.get(),v_available_16.get()])?)])?)]));
}
Ok(U)
}
// callback @ 158
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_18=caps[0];
let v_encoded_21=Cell::new(U);
let v_v_22=arg(args,0);store(&v_encoded_21,c.get(v_v_22,D(0.0))?);
Ok(B(c.eq(v_encoded_21.get(),c.val(v_code_18))))
}
// bitmouseDecodePollingRate @ 157
fn v_bitmouseDecodePollingRate_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_18=c.slot(U);
c.assign(v_code_18,arg(args,0));
{

return Ok({let left='v_opt_19: {c.get({let optional=c.method(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_POLLING_RATES")?,S("find"),&[c.func(v_callback_20,false,Some(this),&[v_code_18])])?;if optional.nil(){break 'v_opt_19 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 161
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hertz_24=caps[0];
let v_rate_27=Cell::new(U);
let v_v_28=arg(args,0);store(&v_rate_27,c.get(v_v_28,D(1.0))?);
Ok(B(c.eq(v_rate_27.get(),c.val(v_hertz_24))))
}
// bitmouseEncodePollingRate @ 160
fn v_bitmouseEncodePollingRate_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_24=c.slot(U);
c.assign(v_hertz_24,arg(args,0));
{

return Ok({let left='v_opt_25: {c.get({let optional=c.method(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_POLLING_RATES")?,S("find"),&[c.func(v_callback_26,false,Some(this),&[v_hertz_24])])?;if optional.nil(){break 'v_opt_25 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 164
fn v_callback_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_30=caps[0];
let v_encoded_33=Cell::new(U);
let v_v_34=arg(args,0);store(&v_encoded_33,c.get(v_v_34,D(0.0))?);
Ok(B(c.eq(v_encoded_33.get(),c.val(v_code_30))))
}
// bitmouseDecodeDeviceType @ 163
fn v_bitmouseDecodeDeviceType_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_30=c.slot(U);
c.assign(v_code_30,arg(args,0));
{

return Ok({let left='v_opt_31: {c.get({let optional=c.method(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_DEVICE_TYPES")?,S("find"),&[c.func(v_callback_32,false,Some(this),&[v_code_30])])?;if optional.nil(){break 'v_opt_31 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 186
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_36=caps[0];
let v_encoded_39=Cell::new(U);
let v_v_40=arg(args,0);store(&v_encoded_39,c.get(v_v_40,D(0.0))?);
Ok(B(c.eq(v_encoded_39.get(),c.val(v_code_36))))
}
// bitmouseDecodeSensorMode @ 185
fn v_bitmouseDecodeSensorMode_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_36=c.slot(U);
c.assign(v_code_36,arg(args,0));
{

return Ok({let left='v_opt_37: {c.get({let optional=c.method(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_SENSOR_MODES")?,S("find"),&[c.func(v_callback_38,false,Some(this),&[v_code_36])])?;if optional.nil(){break 'v_opt_37 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 189
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_name_42=caps[0];
let v_label_45=Cell::new(U);
let v_v_46=arg(args,0);store(&v_label_45,c.get(v_v_46,D(1.0))?);
Ok(B(c.eq(v_label_45.get(),c.val(v_name_42))))
}
// bitmouseEncodeSensorMode @ 188
fn v_bitmouseEncodeSensorMode_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_42=c.slot(U);
c.assign(v_name_42,arg(args,0));
{

return Ok({let left='v_opt_43: {c.get({let optional=c.method(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_SENSOR_MODES")?,S("find"),&[c.func(v_callback_44,false,Some(this),&[v_name_42])])?;if optional.nil(){break 'v_opt_43 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// bitmouseDecodeLiftOffLevel @ 202
fn v_bitmouseDecodeLiftOffLevel_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_offsetCalibration_48=Cell::new(U);
store(&v_offsetCalibration_48,arg(args,0));
{

return Ok(c.add(v_offsetCalibration_48.get(),D(1.0)));
}
Ok(U)
}
// bitmouseLiftOffMillimetres @ 205
fn v_bitmouseLiftOffMillimetres_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_50=Cell::new(U);
store(&v_code_50,arg(args,0));
{

return Ok({if c.truth(v_code_50.get()){D(c.num(c.add(v_code_50.get(),D(6.0)))/c.num(D(10.0)))}else{Null}});
}
Ok(U)
}
// bitmouseLiftOffCode @ 208
fn v_bitmouseLiftOffCode_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_millimetres_52=Cell::new(U);
store(&v_millimetres_52,arg(args,0));
{

return Ok(D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_millimetres_52.get())*c.num(D(10.0)))])?)-c.num(D(6.0))));
}
Ok(U)
}
// bitmouseSetLiftOffRequest @ 211
fn v_bitmouseSetLiftOffRequest_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_54=Cell::new(U);
store(&v_code_54,arg(args,0));
{
let v_paramLen_55=Cell::new(U);
let v_cmdLen_56=Cell::new(U);
let v_v_57=c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LENGTHS")?,S("setSilentHeight"))?;store(&v_paramLen_55,c.get(v_v_57,D(0.0))?);store(&v_cmdLen_56,c.get(v_v_57,D(1.0))?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_code_54.get()])?));if !c.truth(left){B(c.cmp(v_code_54.get(),c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LIFT_OFF_MIN_CODE")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_code_54.get(),c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LIFT_OFF_MAX_CODE")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("A lift-off code runs "),c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LIFT_OFF_MIN_CODE")?,S(" to "),c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LIFT_OFF_MAX_CODE")?,S(".")])])?);
}}
return Ok(c.obj(&[(S("commandId"),c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("setSilentHeight"))?),
(S("paramLen"),v_paramLen_55.get()),
(S("cmdLen"),v_cmdLen_56.get()),
(S("payload"),c.list(&[D(0.0),D(c.num(v_code_54.get())-c.num(D(1.0)))]))]));
}
Ok(U)
}
// bitmouseSetFarDistanceRequest @ 225
fn v_bitmouseSetFarDistanceRequest_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_59=Cell::new(U);
store(&v_enabled_59,arg(args,0));
{
let v_paramLen_60=Cell::new(U);
let v_cmdLen_61=Cell::new(U);
let v_v_62=c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LENGTHS")?,S("setFarDistance"))?;store(&v_paramLen_60,c.get(v_v_62,D(0.0))?);store(&v_cmdLen_61,c.get(v_v_62,D(1.0))?);
return Ok(c.obj(&[(S("commandId"),c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("setFarDistance"))?),
(S("paramLen"),v_paramLen_60.get()),
(S("cmdLen"),v_cmdLen_61.get()),
(S("payload"),c.list(&[{if c.truth(v_enabled_59.get()){D(1.0)}else{D(0.0)}}]))]));
}
Ok(U)
}
// bitmouseSetSensorModeRequest @ 229
fn v_bitmouseSetSensorModeRequest_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_64=Cell::new(U);
store(&v_code_64,arg(args,0));
{
let v_paramLen_65=Cell::new(U);
let v_cmdLen_66=Cell::new(U);
let v_v_67=c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LENGTHS")?,S("setSensorModel"))?;store(&v_paramLen_65,c.get(v_v_67,D(0.0))?);store(&v_cmdLen_66,c.get(v_v_67,D(1.0))?);
return Ok(c.obj(&[(S("commandId"),c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("setSensorModel"))?),
(S("paramLen"),v_paramLen_65.get()),
(S("cmdLen"),v_cmdLen_66.get()),
(S("payload"),c.list(&[D((c.int(v_code_64.get())&c.int(D(255.0)))as f64)]))]));
}
Ok(U)
}
// bitmouseDecodeConfig @ 239
fn v_bitmouseDecodeConfig_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_69=Cell::new(U);
store(&v_payload_69,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_69.get(),S("length"))?,D(12.0))<0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("profile"),c.get(v_payload_69.get(),D(0.0))?),
(S("configVersion"),c.get(v_payload_69.get(),D(1.0))?),
(S("pollingRateHz"),c.call(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"bitmouseDecodePollingRate")?,U,&[c.get(v_payload_69.get(),D(2.0))?])?),
(S("silentHeight"),c.get(v_payload_69.get(),D(4.0))?),
(S("offsetCalibration"),c.get(v_payload_69.get(),D(5.0))?),
(S("motionSync"),B(c.eq(c.get(v_payload_69.get(),D(6.0))?,D(1.0)))),
(S("linearCorrection"),B(c.eq(c.get(v_payload_69.get(),D(7.0))?,D(1.0)))),
(S("rippleControl"),B(c.eq(c.get(v_payload_69.get(),D(8.0))?,D(1.0)))),
(S("sleepSeconds"),D((c.int(c.get(v_payload_69.get(),D(9.0))?)|c.int(D((c.int(c.get(v_payload_69.get(),D(10.0))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("debounceMs"),c.get(v_payload_69.get(),D(11.0))?)]));
}
Ok(U)
}
// bitmouseAddressDataRequest @ 263
fn v_bitmouseAddressDataRequest_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_71=Cell::new(U);
let v_length_72=Cell::new(U);
store(&v_address_71,arg(args,0));
store(&v_length_72,arg(args,1));
{
let v_paramLen_73=Cell::new(U);
let v_cmdLen_74=Cell::new(U);
let v_v_75=c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LENGTHS")?,S("getAddressData"))?;store(&v_paramLen_73,c.get(v_v_75,D(0.0))?);store(&v_cmdLen_74,c.get(v_v_75,D(1.0))?);
return Ok(c.obj(&[(S("commandId"),c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("getAddressData"))?),
(S("paramLen"),v_paramLen_73.get()),
(S("cmdLen"),v_cmdLen_74.get()),
(S("payload"),c.list(&[D((c.int(v_address_71.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_address_71.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_length_72.get())&c.int(D(255.0)))as f64)]))]));
}
Ok(U)
}
// callback @ 274
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__unused_78=Cell::new(U);
let v_index_79=Cell::new(U);
store(&v__unused_78,arg(args,0));
store(&v_index_79,arg(args,1));
Ok(c.add(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_DPI_BLOCK_ADDRESS")?,D(c.num(v_index_79.get())*c.num(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_DPI_BLOCK_CHUNK")?))))
}
// bitmouseDpiBlockAddresses @ 273
fn v_bitmouseDpiBlockAddresses_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_DPI_BLOCK_CHUNKS")?)]),c.func(v_callback_77,false,Some(this),&[])])?);
}
Ok(U)
}
// bitmouseDecodeDpiBlock @ 276
fn v_bitmouseDecodeDpiBlock_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_81=Cell::new(U);
store(&v_bytes_81,arg(args,0));
{
let v_needed_82=Cell::new(U);
let v_stages_83=Cell::new(U);
store(&v_needed_82,c.add(D(2.0),D(c.num(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_DPI_STAGE_COUNT")?)*c.num(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_DPI_STAGE_LENGTH")?))));
if c.truth(B(c.cmp(c.get(v_bytes_81.get(),S("length"))?,v_needed_82.get())<0.0)){return Ok(Null);}
store(&v_stages_83,c.list(&[]));
{let v_index_85=Cell::new(U);store(&v_index_85,D(0.0));'v_loop_84: while c.truth(B(c.cmp(v_index_85.get(),c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_DPI_STAGE_COUNT")?)<0.0)){c.step()?;'v_loop_84_next: {{
let v_at_86=Cell::new(U);
store(&v_at_86,c.add(D(2.0),D(c.num(v_index_85.get())*c.num(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_DPI_STAGE_LENGTH")?))));
let _=c.method(v_stages_83.get(),S("push"),&[c.obj(&[(S("x"),D((c.int(c.get(v_bytes_81.get(),v_at_86.get())?)|c.int(D((c.int(c.get(v_bytes_81.get(),c.add(v_at_86.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("y"),D((c.int(c.get(v_bytes_81.get(),c.add(v_at_86.get(),D(2.0)))?)|c.int(D((c.int(c.get(v_bytes_81.get(),c.add(v_at_86.get(),D(3.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("blue"),c.get(v_bytes_81.get(),c.add(v_at_86.get(),D(4.0)))?),
(S("green"),c.get(v_bytes_81.get(),c.add(v_at_86.get(),D(5.0)))?),
(S("red"),c.get(v_bytes_81.get(),c.add(v_at_86.get(),D(6.0)))?),
(S("reserved"),c.get(v_bytes_81.get(),c.add(v_at_86.get(),D(7.0)))?)])])?;
}}let _={let old=v_index_85.get();let new=c.add(old,D(1.0));store(&v_index_85,new);new};}}
return Ok(c.obj(&[(S("currentIndex"),c.get(v_bytes_81.get(),D(0.0))?),
(S("stageCount"),c.get(v_bytes_81.get(),D(1.0))?),
(S("stages"),v_stages_83.get())]));
}
Ok(U)
}
// bitmouseProductForCidMid @ 523
fn v_bitmouseProductForCidMid_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cidMid_88=Cell::new(U);
store(&v_cidMid_88,arg(args,0));
{

return Ok(c.method(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_MICE_BY_CID_MID")?,S("get"),&[v_cidMid_88.get()])?);
}
Ok(U)
}
// bitmouseDpiOptions @ 560
fn v_bitmouseDpiOptions_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_range_90=Cell::new(U);
store(&v_range_90,arg(args,0));
{
let v_options_91=Cell::new(U);
let v_dpi_92=Cell::new(U);
store(&v_options_91,c.list(&[]));
store(&v_dpi_92,c.get(v_range_90.get(),S("min"))?);
{'v_loop_93: for elem in c.items(c.get(v_range_90.get(),S("segments"))?)?{c.step()?;let v_segment_94=Cell::new(U);store(&v_segment_94,elem);'v_loop_93_next: {{
let v_ceiling_95=Cell::new(U);
store(&v_ceiling_95,c.method(c.global("Math"),S("min"),&[c.get(v_segment_94.get(),S("until"))?,c.add(c.get(v_range_90.get(),S("max"))?,D(1.0))])?);
{'v_loop_96: while c.truth(B(c.cmp(v_dpi_92.get(),v_ceiling_95.get())<0.0)){c.step()?;'v_loop_96_next: {let _=c.method(v_options_91.get(),S("push"),&[v_dpi_92.get()])?;}let _={let old=v_dpi_92.get();let new=c.add(old,c.get(v_segment_94.get(),S("step"))?);store(&v_dpi_92,new);new};}}
}}}}
if c.truth(B(!c.eq(c.get(v_options_91.get(),D(c.num(c.get(v_options_91.get(),S("length"))?)-c.num(D(1.0))))?,c.get(v_range_90.get(),S("max"))?))){let _=c.method(v_options_91.get(),S("push"),&[c.get(v_range_90.get(),S("max"))?])?;}
return Ok(v_options_91.get());
}
Ok(U)
}
// bitmouseDpiIsOnGrid @ 578
fn v_bitmouseDpiIsOnGrid_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_range_98=Cell::new(U);
let v_dpi_99=Cell::new(U);
store(&v_range_98,arg(args,0));
store(&v_dpi_99,arg(args,1));
{
let v_start_100=Cell::new(U);
let v_last_101=Cell::new(U);
store(&v_start_100,c.get(v_range_98.get(),S("min"))?);
{'v_loop_102: for elem in c.items(c.get(v_range_98.get(),S("segments"))?)?{c.step()?;let v_segment_103=Cell::new(U);store(&v_segment_103,elem);'v_loop_102_next: {{

if c.truth(B(c.cmp(v_dpi_99.get(),c.get(v_segment_103.get(),S("until"))?)<0.0)){return Ok(B(c.eq(D(c.num(D(c.num(v_dpi_99.get())-c.num(v_start_100.get())))%c.num(c.get(v_segment_103.get(),S("step"))?)),D(0.0))));}
let _={store(&v_start_100,c.get(v_segment_103.get(),S("until"))?)};
}}}}
store(&v_last_101,c.get(c.get(v_range_98.get(),S("segments"))?,D(c.num(c.get(c.get(v_range_98.get(),S("segments"))?,S("length"))?)-c.num(D(1.0))))?);
return Ok({if c.truth(v_last_101.get()){B(c.eq(D(c.num(D(c.num(v_dpi_99.get())-c.num(v_start_100.get())))%c.num(c.get(v_last_101.get(),S("step"))?)),D(0.0)))}else{B(true)}});
}
Ok(U)
}
// bitmouseEnabledStages @ 596
fn v_bitmouseEnabledStages_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_105=Cell::new(U);
store(&v_block_105,arg(args,0));
{
let v_limit_106=Cell::new(U);
let v_usable_107=Cell::new(U);
store(&v_limit_106,c.method(c.global("Math"),S("min"),&[{let left=c.get(v_block_105.get(),S("stageCount"))?;if !c.truth(left){c.get(c.get(v_block_105.get(),S("stages"))?,S("length"))?}else{left}},c.get(c.get(v_block_105.get(),S("stages"))?,S("length"))?])?);
store(&v_usable_107,c.list(&[]));
{let v_index_109=Cell::new(U);store(&v_index_109,D(0.0));'v_loop_108: while c.truth(B(c.cmp(v_index_109.get(),v_limit_106.get())<0.0)){c.step()?;'v_loop_108_next: {{
let v_stage_110=Cell::new(U);
store(&v_stage_110,c.get(c.get(v_block_105.get(),S("stages"))?,v_index_109.get())?);
if c.truth(B(c.eq(c.get(v_stage_110.get(),S("x"))?,D(0.0)))){break 'v_loop_108;}
let _=c.method(v_usable_107.get(),S("push"),&[v_stage_110.get()])?;
}}let _={let old=v_index_109.get();let new=c.add(old,D(1.0));store(&v_index_109,new);new};}}
return Ok(v_usable_107.get());
}
Ok(U)
}
// bitmouseSetDpiRequest @ 607
fn v_bitmouseSetDpiRequest_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_112=Cell::new(U);
store(&v_stage_112,arg(args,0));
{
let v_paramLen_113=Cell::new(U);
let v_cmdLen_114=Cell::new(U);
let v_v_115=c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LENGTHS")?,S("setDpi"))?;store(&v_paramLen_113,c.get(v_v_115,D(0.0))?);store(&v_cmdLen_114,c.get(v_v_115,D(1.0))?);
return Ok(c.obj(&[(S("commandId"),c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("setDpi"))?),
(S("paramLen"),v_paramLen_113.get()),
(S("cmdLen"),v_cmdLen_114.get()),
(S("payload"),c.list(&[c.get(v_stage_112.get(),S("index"))?,D((c.int(c.get(v_stage_112.get(),S("x"))?)&c.int(D(255.0)))as f64),D((c.int(D((c.int(c.get(v_stage_112.get(),S("x"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_stage_112.get(),S("y"))?)&c.int(D(255.0)))as f64),D((c.int(D((c.int(c.get(v_stage_112.get(),S("y"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),c.get(v_stage_112.get(),S("blue"))?,c.get(v_stage_112.get(),S("green"))?,c.get(v_stage_112.get(),S("red"))?,D(0.0),{if c.truth(c.get(v_stage_112.get(),S("enable"))?){D(1.0)}else{D(0.0)}}]))]));
}
Ok(U)
}
// bitmouseSetSleepRequest @ 624
fn v_bitmouseSetSleepRequest_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_117=Cell::new(U);
store(&v_seconds_117,arg(args,0));
{
let v_paramLen_118=Cell::new(U);
let v_cmdLen_119=Cell::new(U);
let v_v_120=c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LENGTHS")?,S("setSensorSleepTime"))?;store(&v_paramLen_118,c.get(v_v_120,D(0.0))?);store(&v_cmdLen_119,c.get(v_v_120,D(1.0))?);
return Ok(c.obj(&[(S("commandId"),c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("setSensorSleepTime"))?),
(S("paramLen"),v_paramLen_118.get()),
(S("cmdLen"),v_cmdLen_119.get()),
(S("payload"),c.list(&[D((c.int(v_seconds_117.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_seconds_117.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)]))]));
}
Ok(U)
}
// bitmouseSetSilentHeightRequest @ 634
fn v_bitmouseSetSilentHeightRequest_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_height_122=Cell::new(U);
let v_offsetCalibration_123=Cell::new(U);
store(&v_height_122,arg(args,0));
store(&v_offsetCalibration_123,arg(args,1));
{
let v_paramLen_124=Cell::new(U);
let v_cmdLen_125=Cell::new(U);
let v_v_126=c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_LENGTHS")?,S("setSilentHeight"))?;store(&v_paramLen_124,c.get(v_v_126,D(0.0))?);store(&v_cmdLen_125,c.get(v_v_126,D(1.0))?);
return Ok(c.obj(&[(S("commandId"),c.get(c.load("m_bitmouse_index",super::m_bitmouse_index::init,"BITMOUSE_COMMAND")?,S("setSilentHeight"))?),
(S("paramLen"),v_paramLen_124.get()),
(S("cmdLen"),v_cmdLen_125.get()),
(S("payload"),c.list(&[D((c.int(v_height_122.get())&c.int(D(255.0)))as f64),D((c.int(v_offsetCalibration_123.get())&c.int(D(255.0)))as f64)]))]));
}
Ok(U)
}
// bitmouseSetFlagRequest @ 644
fn v_bitmouseSetFlagRequest_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_commandId_128=Cell::new(U);
let v_lengths_129=Cell::new(U);
let v_value_130=Cell::new(U);
store(&v_commandId_128,arg(args,0));
store(&v_lengths_129,arg(args,1));
store(&v_value_130,arg(args,2));
{

return Ok(c.obj(&[(S("commandId"),v_commandId_128.get()),
(S("paramLen"),c.get(v_lengths_129.get(),D(0.0))?),
(S("cmdLen"),c.get(v_lengths_129.get(),D(1.0))?),
(S("payload"),c.list(&[D((c.int(v_value_130.get())&c.int(D(255.0)))as f64)]))]));
}
Ok(U)
}
// bitmouseDecodeCidMid @ 648
fn v_bitmouseDecodeCidMid_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_132=Cell::new(U);
store(&v_payload_132,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_132.get(),S("length"))?,D(6.0))<0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("cid"),c.get(v_payload_132.get(),D(1.0))?),
(S("mid"),D((c.int(D((c.int(D((c.int(c.get(v_payload_132.get(),D(2.0))?)|c.int(D((c.int(c.get(v_payload_132.get(),D(3.0))?)<<(c.int(D(8.0))&31))as f64)))as f64))|c.int(D((c.int(c.get(v_payload_132.get(),D(4.0))?)<<(c.int(D(16.0))&31))as f64)))as f64))|c.int(D((c.int(c.get(v_payload_132.get(),D(5.0))?)<<(c.int(D(24.0))&31))as f64)))as f64))]));
}
Ok(U)
}
// bitmouseDecodeVersion @ 656
fn v_bitmouseDecodeVersion_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_134=Cell::new(U);
store(&v_payload_134,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_134.get(),S("length"))?,D(3.0))<0.0)){return Ok(Null);}
return Ok(c.concat(&[S(""),c.get(v_payload_134.get(),D(0.0))?,S("."),c.get(v_payload_134.get(),D(1.0))?,S("."),c.get(v_payload_134.get(),D(2.0))?,S("")]));
}
Ok(U)
}
