// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// redragon/m719-pro.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_redragon_m719_pro","redragonM913NearestDpi",c.func(v_redragonM913NearestDpi_1,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM913EncodeDpiStage",c.func(v_redragonM913EncodeDpiStage_8,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM913DecodeDpiStage",c.func(v_redragonM913DecodeDpiStage_17,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProDataChecksum",c.func(v_redragonM719ProDataChecksum_25,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProVerifyDataChecksum",c.func(v_redragonM719ProVerifyDataChecksum_30,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProPacketChecksum",c.func(v_redragonM719ProPacketChecksum_35,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProVerifyPacketChecksum",c.func(v_redragonM719ProVerifyPacketChecksum_43,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProPackScalar",c.func(v_redragonM719ProPackScalar_49,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProUnpackScalar",c.func(v_redragonM719ProUnpackScalar_52,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProEncodeCommand",c.func(v_redragonM719ProEncodeCommand_56,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProNormalizeReply",c.func(v_redragonM719ProNormalizeReply_65,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProComputeHandshakeResponse",c.func(v_redragonM719ProComputeHandshakeResponse_67,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProEncodeHandshake",c.func(v_redragonM719ProEncodeHandshake_76,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProVerifyHandshakeReply",c.func(v_redragonM719ProVerifyHandshakeReply_78,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProEncodeTellDriverStatus",c.func(v_redragonM719ProEncodeTellDriverStatus_84,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProEncodeGetConnectStatus",c.func(v_redragonM719ProEncodeGetConnectStatus_87,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProDecodeConnectStatus",c.func(v_redragonM719ProDecodeConnectStatus_88,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProEncodeGetBattery",c.func(v_redragonM719ProEncodeGetBattery_91,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProDecodeBattery",c.func(v_redragonM719ProDecodeBattery_92,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProEncodeReadEeprom",c.func(v_redragonM719ProEncodeReadEeprom_100,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProDecodeReadEeprom",c.func(v_redragonM719ProDecodeReadEeprom_103,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProEncodeWriteEeprom",c.func(v_redragonM719ProEncodeWriteEeprom_110,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProDecodeWriteEeprom",c.func(v_redragonM719ProDecodeWriteEeprom_113,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProDecodeHardwareNotification",c.func(v_redragonM719ProDecodeHardwareNotification_116,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProEncodePollingRate",c.func(v_redragonM719ProEncodePollingRate_125,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProDecodePollingRate",c.func(v_redragonM719ProDecodePollingRate_128,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProNearestDpi",c.func(v_redragonM719ProNearestDpi_131,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProEncodeDpiStage",c.func(v_redragonM719ProEncodeDpiStage_139,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProDecodeDpiStage",c.func(v_redragonM719ProDecodeDpiStage_153,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProEncodeDpiStages",c.func(v_redragonM719ProEncodeDpiStages_164,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProDecodeDpiStages",c.func(v_redragonM719ProDecodeDpiStages_170,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProEncodeDpiStageColor",c.func(v_redragonM719ProEncodeDpiStageColor_176,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProDecodeDpiStageColor",c.func(v_redragonM719ProDecodeDpiStageColor_182,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProEncodeDpiStageColors",c.func(v_redragonM719ProEncodeDpiStageColors_184,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProDecodeDpiStageColors",c.func(v_redragonM719ProDecodeDpiStageColors_190,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProEncodeDpiLedEffect",c.func(v_redragonM719ProEncodeDpiLedEffect_197,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProDecodeDpiLedEffect",c.func(v_redragonM719ProDecodeDpiLedEffect_203,false,None,&[]));
c.define("m_redragon_m719_pro","reverseLut",c.func(v_reverseLut_206,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProEncodeRgbLighting",c.func(v_redragonM719ProEncodeRgbLighting_214,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProDecodeRgbLighting",c.func(v_redragonM719ProDecodeRgbLighting_226,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProEncodeMultimediaPayload",c.func(v_redragonM719ProEncodeMultimediaPayload_235,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProEncodeKeyComboPayload",c.func(v_redragonM719ProEncodeKeyComboPayload_241,false,None,&[]));
c.define("m_redragon_m719_pro","parseGenericKeyAction",c.func(v_parseGenericKeyAction_258,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProEncodeButtonAction",c.func(v_redragonM719ProEncodeButtonAction_272,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProDecodeComboPayload",c.func(v_redragonM719ProDecodeComboPayload_288,false,None,&[]));
c.define("m_redragon_m719_pro","redragonM719ProDecodeButtonAction",c.func(v_redragonM719ProDecodeButtonAction_305,false,None,&[]));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_VENDOR_ID",D(9639.0));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_WIRELESS_PRODUCT_ID",D(64126.0));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_WIRED_PRODUCT_ID",D(64176.0));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_RECEIVER_PRODUCT_ID",c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_WIRELESS_PRODUCT_ID")?);
c.define("m_redragon_m719_pro","REDRAGON_M913_WIRELESS_PRODUCT_ID",D(64007.0));
c.define("m_redragon_m719_pro","REDRAGON_M913_WIRED_PRODUCT_ID",D(64008.0));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_COMMAND_USAGE_PAGE",D(65282.0));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_COMMAND_USAGE",D(2.0));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_NOTIFY_USAGE_PAGE",D(65281.0));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_NOTIFY_USAGE",D(1.0));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_COMMAND_REPORT_ID",D(8.0));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_RESPONSE_REPORT_ID",D(9.0));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_NOTIFY_REPORT_ID",D(10.0));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_PACKET_LENGTH",D(16.0));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_MAX_CHUNK_LENGTH",D(10.0));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_CHECKSUM_TARGET",D(85.0));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_WIRELESS_PRODUCT_ID")?,c.obj(&[(S("name"),S("M719RGB-PRO")),
(S("productId"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_WIRELESS_PRODUCT_ID")?),
(S("connection"),S("Wireless")),
(S("sensor"),S("PAW3325")),
(S("maxDpi"),D(10000.0)),
(S("maxPollingRate"),D(1000.0)),
(S("dpiSteps"),D(5.0)),
(S("buttons"),D(8.0)),
(S("verified"),B(true))])]),c.list(&[c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_WIRED_PRODUCT_ID")?,c.obj(&[(S("name"),S("M719RGB-PRO")),
(S("productId"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_WIRED_PRODUCT_ID")?),
(S("connection"),S("Wired")),
(S("sensor"),S("PAW3325")),
(S("maxDpi"),D(10000.0)),
(S("maxPollingRate"),D(1000.0)),
(S("dpiSteps"),D(5.0)),
(S("buttons"),D(8.0)),
(S("verified"),B(true))])]),c.list(&[c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_WIRELESS_PRODUCT_ID")?,c.obj(&[(S("name"),S("Impact Elite M913")),
(S("productId"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_WIRELESS_PRODUCT_ID")?),
(S("connection"),S("Wireless")),
(S("sensor"),S("Unknown")),
(S("maxDpi"),D(16000.0)),
(S("maxPollingRate"),D(1000.0)),
(S("dpiSteps"),D(5.0)),
(S("buttons"),D(16.0)),
(S("verified"),B(false))])]),c.list(&[c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_WIRED_PRODUCT_ID")?,c.obj(&[(S("name"),S("Impact Elite M913")),
(S("productId"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_WIRED_PRODUCT_ID")?),
(S("connection"),S("Wired")),
(S("sensor"),S("Unknown")),
(S("maxDpi"),D(16000.0)),
(S("maxPollingRate"),D(1000.0)),
(S("dpiSteps"),D(5.0)),
(S("buttons"),D(16.0)),
(S("verified"),B(false))])])])])?);
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_PRODUCT_IDS",c.list(&{let mut v_v_322=Vec::new();v_v_322.extend(c.items(c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_PRODUCTS")?,S("keys"),&[])?)?);v_v_322}));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_COMMAND",c.obj(&[(S("handshake"),D(1.0)),
(S("tellDriverStatus"),D(2.0)),
(S("getConnectStatus"),D(3.0)),
(S("getBattery"),D(4.0)),
(S("writeEeprom"),D(7.0)),
(S("readEeprom"),D(8.0)),
(S("commit"),D(9.0)),
(S("hardwareNotify"),D(10.0))]));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_EEPROM",c.literal("{\"pollingRate\":0,\"dpiStageCount\":2,\"activeDpiStage\":4,\"dpiStages\":12,\"dpiColors\":44,\"dpiLedEffect\":76,\"buttonMatrix\":96,\"rgbLighting\":160,\"comboBase\":256,\"comboSlotStride\":32,\"macroBase\":768,\"macroSlotStride\":384}")?);
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_MAX_DPI_STAGES",D(5.0));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_DPI_MIN",D(200.0));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_DPI_MAX",D(10000.0));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_DPI_STEP",D(100.0));
c.define("m_redragon_m719_pro","REDRAGON_M913_DPI_MIN",D(100.0));
c.define("m_redragon_m719_pro","REDRAGON_M913_DPI_MAX",D(16000.0));
c.define("m_redragon_m719_pro","REDRAGON_M913_DPI_CODES",c.literal("[[100,0],[200,2],[300,3],[400,4],[500,5],[600,6],[700,7],[800,9],[900,10],[1000,11],[1100,12],[1200,13],[1300,14],[1400,16],[1500,17],[1600,18],[1700,19],[1800,20],[1900,22],[2000,23],[2100,24],[2200,25],[2300,26],[2400,27],[2500,29],[2600,30],[2700,31],[2800,32],[2900,33],[3000,35],[3200,38],[3600,42],[4000,47],[4800,57],[5000,59],[5500,65],[6000,71],[6400,76],[6600,79],[7000,83],[7200,86],[7300,87],[7400,88],[7500,89],[8000,95],[8500,101],[9000,107],[9600,115],[10000,119],[11000,131],[12000,143],[13000,155],[14000,167],[15000,179],[16000,189]]")?);
c.define("m_redragon_m719_pro","REDRAGON_M913_DPI_OPTIONS",c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_DPI_CODES")?,S("map"),&[c.func(v_callback_323,false,Some(this),&[])])?);
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_DEFAULT_STAGES",c.list(&[D(800.0),D(1600.0),D(2400.0),D(3200.0),D(4800.0)]));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_DEFAULT_STAGE_COLORS",c.list(&[c.obj(&[(S("r"),D(255.0)),
(S("g"),D(0.0)),
(S("b"),D(0.0))]),c.obj(&[(S("r"),D(0.0)),
(S("g"),D(0.0)),
(S("b"),D(255.0))]),c.obj(&[(S("r"),D(0.0)),
(S("g"),D(255.0)),
(S("b"),D(0.0))]),c.obj(&[(S("r"),D(255.0)),
(S("g"),D(0.0)),
(S("b"),D(255.0))]),c.obj(&[(S("r"),D(255.0)),
(S("g"),D(255.0)),
(S("b"),D(0.0))])]));
c.define("m_redragon_m719_pro","HANDSHAKE_SECRET_KEY",c.list(&[D(5.0),D(0.0),D(0.0),D(0.0)]));
c.define("m_redragon_m719_pro","POLLING_RATE_TO_CODE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(1.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(250.0),D(4.0)]),c.list(&[D(125.0),D(8.0)])])])?);
c.define("m_redragon_m719_pro","CODE_TO_POLLING_RATE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1.0),D(1000.0)]),c.list(&[D(2.0),D(500.0)]),c.list(&[D(4.0),D(250.0)]),c.list(&[D(8.0),D(125.0)])])])?);
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_PAW3325_DPI_TABLE",c.literal("[200,300,400,500,600,700,800,900,1000,1100,1200,1300,1400,1500,1600,1700,1800,1900,2000,2100,2200,2300,2400,2500,2600,2700,2800,2900,3000,3100,3200,3300,3400,3500,3600,3700,3800,3900,4000,4100,4200,4300,4400,4500,4600,4700,4800,4900,5000]")?);
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_PAW3325_CODE_TABLE",c.literal("[4,6,8,11,13,15,18,20,22,25,27,29,32,34,36,39,41,43,46,48,50,52,55,57,59,62,64,66,69,71,73,76,78,80,83,85,87,90,92,94,97,99,101,104,106,108,111,113,115]")?);
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_DPI_OPTIONS",c.list(&{let mut v_v_326=Vec::new();v_v_326.extend(c.items(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_PAW3325_DPI_TABLE")?)?);v_v_326.extend(c.items(c.method(c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_PAW3325_DPI_TABLE")?,S("filter"),&[c.func(v_callback_329,false,Some(this),&[])])?,S("map"),&[c.func(v_callback_327,false,Some(this),&[])])?)?);v_v_326}));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_DPI_LED_MODES",c.list(&[D(0.0),D(1.0),D(2.0)]));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_RGB_EFFECT",c.obj(&[(S("neon"),D(0.0)),
(S("breathing"),D(1.0)),
(S("steady"),D(2.0)),
(S("off"),D(4.0))]));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_SPEED_LUT",c.list(&[D(255.0),D(230.0),D(210.0),D(190.0),D(170.0),D(150.0),D(130.0),D(110.0),D(70.0),D(40.0)]));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_NEON_SPEED_LUT",c.list(&[D(45.0),D(40.0),D(35.0),D(30.0),D(25.0),D(19.0),D(15.0),D(10.0),D(5.0),D(3.0)]));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_BRIGHTNESS_LUT",c.list(&[D(25.0),D(50.0),D(75.0),D(100.0),D(125.0),D(150.0),D(175.0),D(200.0),D(225.0),D(255.0)]));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_SPEED_LEVELS",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0),D(6.0),D(7.0),D(8.0),D(9.0),D(10.0)]));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_BRIGHTNESS_PERCENTS",c.list(&[D(10.0),D(20.0),D(30.0),D(40.0),D(50.0),D(60.0),D(70.0),D(80.0),D(90.0),D(100.0)]));
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_BUTTONS",c.literal("[{\"label\":\"Left (1)\",\"slot\":0,\"offset\":96},{\"label\":\"Right (2)\",\"slot\":1,\"offset\":100},{\"label\":\"Wheel click (3)\",\"slot\":2,\"offset\":104},{\"label\":\"Forward (4)\",\"slot\":4,\"offset\":112},{\"label\":\"Back (5)\",\"slot\":3,\"offset\":108},{\"label\":\"Fire (6)\",\"slot\":8,\"offset\":128},{\"label\":\"DPI up (7)\",\"slot\":10,\"offset\":136},{\"label\":\"DPI down (8)\",\"slot\":11,\"offset\":140}]")?);
c.define("m_redragon_m719_pro","REDRAGON_M913_STORAGE_SLOTS",c.list(&[D(0.0),D(1.0),D(2.0),D(3.0),D(4.0),D(5.0),D(8.0),D(9.0),D(12.0),D(13.0),D(14.0),D(15.0),D(7.0),D(6.0),D(10.0),D(11.0)]));
c.define("m_redragon_m719_pro","REDRAGON_M913_BUTTONS",c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(16.0))]),c.func(v_callback_331,false,Some(this),&[])])?);
c.define("m_redragon_m719_pro","DIRECT_BUTTON_ACTIONS",c.literal("[[\"Left click\",[1,1,0]],[\"Right click\",[1,2,0]],[\"Middle click\",[1,4,0]],[\"Back\",[1,8,0]],[\"Forward\",[1,16,0]],[\"Three click\",[4,50,3]],[\"DPI cycle\",[2,1,0]],[\"DPI up\",[2,2,0]],[\"DPI down\",[2,3,0]],[\"Polling rate switch\",[7,0,0]],[\"RGB on/off\",[8,0,0]],[\"Profile switch\",[9,0,0]],[\"Disabled\",[0,0,0]]]")?);
c.define("m_redragon_m719_pro","MULTIMEDIA_ACTIONS",c.literal("[[\"Media player\",387],[\"Play/Pause\",205],[\"Next track\",181],[\"Previous track\",182],[\"Stop\",183],[\"Mute\",226],[\"Volume up\",233],[\"Volume down\",234],[\"Email\",394],[\"Calculator\",402],[\"My computer\",404],[\"Web home\",547],[\"Web search\",545],[\"Web forward\",549],[\"Web back\",548],[\"Web stop\",550],[\"Web refresh\",551],[\"Web favorites\",554]]")?);
c.define("m_redragon_m719_pro","SHORTCUT_ACTIONS",c.literal("[[\"Copy (Ctrl+C)\",1,6],[\"Paste (Ctrl+V)\",1,25],[\"Cut (Ctrl+X)\",1,27],[\"Undo (Ctrl+Z)\",1,29],[\"Select all (Ctrl+A)\",1,4],[\"Find (Ctrl+F)\",1,9],[\"New (Ctrl+N)\",1,17],[\"Print (Ctrl+P)\",1,19],[\"Save (Ctrl+S)\",1,22],[\"Close window (Alt+F4)\",4,61],[\"Show desktop (Win+D)\",8,7],[\"Explorer (Win+E)\",8,8],[\"Run (Win+R)\",8,21],[\"Lock PC (Win+L)\",8,15],[\"Task Manager (Ctrl+Shift+Esc)\",3,41]]")?);
c.define("m_redragon_m719_pro","KEY_USAGES",c.list(&{let mut v_v_335=Vec::new();v_v_335.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(26.0))]),c.func(v_callback_336,false,Some(this),&[])])?)?);v_v_335.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(9.0))]),c.func(v_callback_339,false,Some(this),&[])])?)?);v_v_335.push(c.list(&[S("0"),D(39.0)]));v_v_335.push(c.list(&[S("Enter"),D(40.0)]));v_v_335.push(c.list(&[S("Esc"),D(41.0)]));v_v_335.push(c.list(&[S("Backspace"),D(42.0)]));v_v_335.push(c.list(&[S("Tab"),D(43.0)]));v_v_335.push(c.list(&[S("Space"),D(44.0)]));v_v_335.push(c.list(&[S("-"),D(45.0)]));v_v_335.push(c.list(&[S("="),D(46.0)]));v_v_335.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(12.0))]),c.func(v_callback_342,false,Some(this),&[])])?)?);v_v_335.push(c.list(&[S("Insert"),D(73.0)]));v_v_335.push(c.list(&[S("Home"),D(74.0)]));v_v_335.push(c.list(&[S("Page Up"),D(75.0)]));v_v_335.push(c.list(&[S("Delete"),D(76.0)]));v_v_335.push(c.list(&[S("End"),D(77.0)]));v_v_335.push(c.list(&[S("Page Down"),D(78.0)]));v_v_335.push(c.list(&[S("Right arrow"),D(79.0)]));v_v_335.push(c.list(&[S("Left arrow"),D(80.0)]));v_v_335.push(c.list(&[S("Down arrow"),D(81.0)]));v_v_335.push(c.list(&[S("Up arrow"),D(82.0)]));v_v_335.push(c.list(&[S("Num+"),D(87.0)]));v_v_335.push(c.list(&[S("Num-"),D(86.0)]));v_v_335}));
c.define("m_redragon_m719_pro","KEY_BY_NAME",c.new_(c.global("Map"),&[c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"KEY_USAGES")?,S("map"),&[c.func(v_callback_345,false,Some(this),&[])])?])?);
c.define("m_redragon_m719_pro","KEY_BY_USAGE",c.new_(c.global("Map"),&[c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"KEY_USAGES")?,S("map"),&[c.func(v_callback_349,false,Some(this),&[])])?])?);
c.define("m_redragon_m719_pro","DIRECT_BY_LABEL",c.new_(c.global("Map"),&[c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"DIRECT_BUTTON_ACTIONS")?])?);
c.define("m_redragon_m719_pro","MULTIMEDIA_BY_LABEL",c.new_(c.global("Map"),&[c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"MULTIMEDIA_ACTIONS")?])?);
c.define("m_redragon_m719_pro","MULTIMEDIA_BY_CODE",c.new_(c.global("Map"),&[c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"MULTIMEDIA_ACTIONS")?,S("map"),&[c.func(v_callback_353,false,Some(this),&[])])?])?);
c.define("m_redragon_m719_pro","SHORTCUT_BY_LABEL",c.new_(c.global("Map"),&[c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"SHORTCUT_ACTIONS")?,S("map"),&[c.func(v_callback_357,false,Some(this),&[])])?])?);
c.define("m_redragon_m719_pro","REDRAGON_M719_PRO_BUTTON_ACTIONS",c.list(&{let mut v_v_362=Vec::new();v_v_362.extend(c.items(c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"DIRECT_BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_363,false,Some(this),&[])])?)?);v_v_362.extend(c.items(c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"MULTIMEDIA_ACTIONS")?,S("map"),&[c.func(v_callback_366,false,Some(this),&[])])?)?);v_v_362.extend(c.items(c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"SHORTCUT_ACTIONS")?,S("map"),&[c.func(v_callback_369,false,Some(this),&[])])?)?);v_v_362.extend(c.items(c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"KEY_USAGES")?,S("map"),&[c.func(v_callback_372,false,Some(this),&[])])?)?);v_v_362}));
Ok(U)
}
// callback @ 156
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_wanted_3=caps[0];
let v_best_5=Cell::new(U);
let v_value_6=Cell::new(U);
store(&v_best_5,arg(args,0));
let v_v_7=arg(args,1);store(&v_value_6,c.get(v_v_7,D(0.0))?);
Ok({if c.truth(B(c.cmp(c.method(c.global("Math"),S("abs"),&[D(c.num(v_value_6.get())-c.num(c.val(v_wanted_3)))])?,c.method(c.global("Math"),S("abs"),&[D(c.num(v_best_5.get())-c.num(c.val(v_wanted_3)))])?)<0.0)){v_value_6.get()}else{v_best_5.get()}})
}
// redragonM913NearestDpi @ 154
fn v_redragonM913NearestDpi_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_2=Cell::new(U);
store(&v_dpi_2,arg(args,0));
{
let v_wanted_3=c.slot(U);
c.assign(v_wanted_3,c.method(c.global("Math"),S("max"),&[c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_DPI_MIN")?,c.method(c.global("Math"),S("min"),&[c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_DPI_MAX")?,c.method(c.global("Math"),S("round"),&[v_dpi_2.get()])?])?])?);
return Ok(c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_DPI_CODES")?,S("reduce"),&[c.func(v_callback_4,false,Some(this),&[v_wanted_3]),D(100.0)])?);
}
Ok(U)
}
// callback @ 160
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_10=caps[0];
let v_candidate_15=Cell::new(U);
let v_v_16=arg(args,0);store(&v_candidate_15,c.get(v_v_16,D(0.0))?);
Ok(B(c.eq(v_candidate_15.get(),c.val(v_value_10))))
}
// redragonM913EncodeDpiStage @ 158
fn v_redragonM913EncodeDpiStage_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_9=Cell::new(U);
store(&v_dpi_9,arg(args,0));
{
let v_value_10=c.slot(U);
let v_code_11=Cell::new(U);
let v_high_12=Cell::new(U);
c.assign(v_value_10,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM913NearestDpi")?,U,&[v_dpi_9.get()])?);
store(&v_code_11,{let left='v_opt_13: {c.get({let optional=c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_DPI_CODES")?,S("find"),&[c.func(v_callback_14,false,Some(this),&[v_value_10])])?;if optional.nil(){break 'v_opt_13 U;}optional},D(1.0))?};if left.nil(){D(11.0)}else{left}});
store(&v_high_12,{if c.truth(B(c.cmp(c.val(v_value_10),D(5000.0))>0.0)){D(1.0)}else{D(0.0)}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[v_code_11.get(),v_code_11.get(),v_high_12.get(),D((c.int(D(c.num(D(c.num(D(c.num(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_CHECKSUM_TARGET")?)-c.num(v_code_11.get())))-c.num(v_code_11.get())))-c.num(v_high_12.get())))&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
// callback @ 166
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_19=caps[0];
let v_best_21=Cell::new(U);
let v_value_22=Cell::new(U);
let v_candidate_23=Cell::new(U);
store(&v_best_21,arg(args,0));
let v_v_24=arg(args,1);store(&v_value_22,c.get(v_v_24,D(0.0))?);store(&v_candidate_23,c.get(v_v_24,D(1.0))?);
Ok({if c.truth(B(c.cmp(c.method(c.global("Math"),S("abs"),&[D(c.num(v_candidate_23.get())-c.num(c.val(v_code_19)))])?,c.method(c.global("Math"),S("abs"),&[D(c.num(c.get(v_best_21.get(),D(1.0))?)-c.num(c.val(v_code_19)))])?)<0.0)){c.list(&[v_value_22.get(),v_candidate_23.get()])}else{v_best_21.get()}})
}
// redragonM913DecodeDpiStage @ 164
fn v_redragonM913DecodeDpiStage_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_18=Cell::new(U);
store(&v_bytes_18,arg(args,0));
{
let v_code_19=c.slot(U);
c.assign(v_code_19,{let left=c.get(v_bytes_18.get(),D(0.0))?;if left.nil(){D(11.0)}else{left}});
return Ok(c.get(c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_DPI_CODES")?,S("reduce"),&[c.func(v_callback_20,false,Some(this),&[v_code_19]),c.list(&[D(1000.0),D(11.0)])])?,D(0.0))?);
}
Ok(U)
}
// redragonM719ProDataChecksum @ 180
fn v_redragonM719ProDataChecksum_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_26=Cell::new(U);
store(&v_bytes_26,arg(args,0));
{
let v_sum_27=Cell::new(U);
store(&v_sum_27,D(0.0));
{let v_i_29=Cell::new(U);store(&v_i_29,D(0.0));'v_loop_28: while c.truth(B(c.cmp(v_i_29.get(),c.get(v_bytes_26.get(),S("length"))?)<0.0)){c.step()?;'v_loop_28_next: {{

let _={store(&v_sum_27,D((c.int(c.add(v_sum_27.get(),{let left=c.get(v_bytes_26.get(),v_i_29.get())?;if left.nil(){D(0.0)}else{left}}))&c.int(D(255.0)))as f64))};
}}let _={let old=v_i_29.get();let new=c.add(old,D(1.0));store(&v_i_29,new);new};}}
return Ok(D((c.int(D(c.num(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_CHECKSUM_TARGET")?)-c.num(v_sum_27.get())))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// redragonM719ProVerifyDataChecksum @ 190
fn v_redragonM719ProVerifyDataChecksum_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_31=Cell::new(U);
store(&v_bytes_31,arg(args,0));
{
let v_sum_32=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_bytes_31.get(),S("length"))?,D(2.0))<0.0)){return Ok(B(false));}
store(&v_sum_32,D(0.0));
{let v_i_34=Cell::new(U);store(&v_i_34,D(0.0));'v_loop_33: while c.truth(B(c.cmp(v_i_34.get(),c.get(v_bytes_31.get(),S("length"))?)<0.0)){c.step()?;'v_loop_33_next: {{

let _={store(&v_sum_32,D((c.int(c.add(v_sum_32.get(),{let left=c.get(v_bytes_31.get(),v_i_34.get())?;if left.nil(){D(0.0)}else{left}}))&c.int(D(255.0)))as f64))};
}}let _={let old=v_i_34.get();let new=c.add(old,D(1.0));store(&v_i_34,new);new};}}
return Ok(B(c.eq(v_sum_32.get(),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_CHECKSUM_TARGET")?)));
}
Ok(U)
}
// redragonM719ProPacketChecksum @ 203
fn v_redragonM719ProPacketChecksum_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_36=Cell::new(U);
let v_reportId_37=Cell::new(U);
store(&v_payload_36,arg(args,0));
let v_v_38=arg(args,1);store(&v_reportId_37,if v_v_38.undef(){c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND_REPORT_ID")?}else{v_v_38});
{
let v_sum_39=Cell::new(U);
let v_limit_40=Cell::new(U);
store(&v_sum_39,D((c.int(v_reportId_37.get())&c.int(D(255.0)))as f64));
store(&v_limit_40,c.method(c.global("Math"),S("min"),&[c.get(v_payload_36.get(),S("length"))?,D(c.num(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_PACKET_LENGTH")?)-c.num(D(1.0)))])?);
{let v_i_42=Cell::new(U);store(&v_i_42,D(0.0));'v_loop_41: while c.truth(B(c.cmp(v_i_42.get(),v_limit_40.get())<0.0)){c.step()?;'v_loop_41_next: {{

let _={store(&v_sum_39,D((c.int(c.add(v_sum_39.get(),{let left=c.get(v_payload_36.get(),v_i_42.get())?;if left.nil(){D(0.0)}else{left}}))&c.int(D(255.0)))as f64))};
}}let _={let old=v_i_42.get();let new=c.add(old,D(1.0));store(&v_i_42,new);new};}}
return Ok(D((c.int(D(c.num(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_CHECKSUM_TARGET")?)-c.num(v_sum_39.get())))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// redragonM719ProVerifyPacketChecksum @ 215
fn v_redragonM719ProVerifyPacketChecksum_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rawPayload_44=Cell::new(U);
let v_reportId_45=Cell::new(U);
store(&v_rawPayload_44,arg(args,0));
let v_v_46=arg(args,1);store(&v_reportId_45,if v_v_46.undef(){c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RESPONSE_REPORT_ID")?}else{v_v_46});
{
let v_effectiveReportId_47=Cell::new(U);
let v_payload_48=Cell::new(U);
store(&v_effectiveReportId_47,v_reportId_45.get());
store(&v_payload_48,v_rawPayload_44.get());
if c.truth({let left=B(c.eq(c.get(v_rawPayload_44.get(),S("length"))?,c.add(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_PACKET_LENGTH")?,D(1.0))));if c.truth(left){{let left={let left=B(c.eq(c.get(v_rawPayload_44.get(),D(0.0))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RESPONSE_REPORT_ID")?));if !c.truth(left){B(c.eq(c.get(v_rawPayload_44.get(),D(0.0))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND_REPORT_ID")?))}else{left}};if !c.truth(left){B(c.eq(c.get(v_rawPayload_44.get(),D(0.0))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_NOTIFY_REPORT_ID")?))}else{left}}}else{left}}){{

let _={store(&v_effectiveReportId_47,c.get(v_rawPayload_44.get(),D(0.0))?)};
let _={store(&v_payload_48,c.method(v_rawPayload_44.get(),S("subarray"),&[D(1.0)])?)};
}}
if c.truth(B(c.cmp(c.get(v_payload_48.get(),S("length"))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_PACKET_LENGTH")?)<0.0)){return Ok(B(false));}
return Ok(B(c.eq(c.get(v_payload_48.get(),D(15.0))?,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProPacketChecksum")?,U,&[v_payload_48.get(),v_effectiveReportId_47.get()])?)));
}
Ok(U)
}
// redragonM719ProPackScalar @ 232
fn v_redragonM719ProPackScalar_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_50=Cell::new(U);
store(&v_value_50,arg(args,0));
{
let v_b_51=Cell::new(U);
store(&v_b_51,D((c.int(v_value_50.get())&c.int(D(255.0)))as f64));
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[v_b_51.get(),D((c.int(D(c.num(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_CHECKSUM_TARGET")?)-c.num(v_b_51.get())))&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
// redragonM719ProUnpackScalar @ 239
fn v_redragonM719ProUnpackScalar_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_53=Cell::new(U);
store(&v_bytes_53,arg(args,0));
{
let v_value_54=Cell::new(U);
let v_chk_55=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_bytes_53.get(),S("length"))?,D(2.0))<0.0)){return Ok(Null);}
store(&v_value_54,D((c.int({let left=c.get(v_bytes_53.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64));
store(&v_chk_55,D((c.int({let left=c.get(v_bytes_53.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64));
if c.truth(B(!c.eq(D((c.int(c.add(v_value_54.get(),v_chk_55.get()))&c.int(D(255.0)))as f64),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_CHECKSUM_TARGET")?))){return Ok(Null);}
return Ok(v_value_54.get());
}
Ok(U)
}
// redragonM719ProEncodeCommand @ 251
fn v_redragonM719ProEncodeCommand_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_57=Cell::new(U);
let v_options_58=Cell::new(U);
store(&v_command_57,arg(args,0));
let v_v_59=arg(args,1);store(&v_options_58,if v_v_59.undef(){c.obj(&[])}else{v_v_59});
{
let v_payload_60=Cell::new(U);
let v_address_61=Cell::new(U);
let v_data_62=Cell::new(U);
store(&v_payload_60,c.new_(c.global("Uint8Array"),&[c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_PACKET_LENGTH")?])?);
store(&v_address_61,{let left=c.get(v_options_58.get(),S("address"))?;if left.nil(){D(0.0)}else{left}});
store(&v_data_62,{let left=c.get(v_options_58.get(),S("data"))?;if left.nil(){c.list(&[])}else{left}});
if c.truth(B(c.cmp(c.get(v_data_62.get(),S("length"))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_CHUNK_LENGTH")?)>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Redragon M719RGB-PRO packet carries at most "),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_CHUNK_LENGTH")?,S(" data bytes, got "),c.get(v_data_62.get(),S("length"))?,S(".")])])?);
}}
let _={let obj=v_payload_60.get();let key=D(0.0);c.set(obj,key,D((c.int(v_command_57.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_60.get();let key=D(1.0);c.set(obj,key,D((c.int({let left=c.get(v_options_58.get(),S("subCommand"))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_60.get();let key=D(2.0);c.set(obj,key,D((c.int(D((c.int(v_address_61.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_60.get();let key=D(3.0);c.set(obj,key,D((c.int(v_address_61.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_60.get();let key=D(4.0);c.set(obj,key,D((c.int({let left=c.get(v_options_58.get(),S("length"))?;if left.nil(){c.get(v_data_62.get(),S("length"))?}else{left}})&c.int(D(255.0)))as f64))?};
{let v_i_64=Cell::new(U);store(&v_i_64,D(0.0));'v_loop_63: while c.truth(B(c.cmp(v_i_64.get(),c.get(v_data_62.get(),S("length"))?)<0.0)){c.step()?;'v_loop_63_next: {{

let _={let obj=v_payload_60.get();let key=c.add(D(5.0),v_i_64.get());c.set(obj,key,D((c.int({let left=c.get(v_data_62.get(),v_i_64.get())?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64))?};
}}let _={let old=v_i_64.get();let new=c.add(old,D(1.0));store(&v_i_64,new);new};}}
let _={let obj=v_payload_60.get();let key=D(15.0);c.set(obj,key,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProPacketChecksum")?,U,&[v_payload_60.get(),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND_REPORT_ID")?])?)?};
return Ok(v_payload_60.get());
}
Ok(U)
}
// redragonM719ProNormalizeReply @ 274
fn v_redragonM719ProNormalizeReply_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_66=Cell::new(U);
store(&v_raw_66,arg(args,0));
{

if c.truth({let left=B(c.eq(c.get(v_raw_66.get(),S("length"))?,c.add(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_PACKET_LENGTH")?,D(1.0))));if c.truth(left){{let left={let left=B(c.eq(c.get(v_raw_66.get(),D(0.0))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RESPONSE_REPORT_ID")?));if !c.truth(left){B(c.eq(c.get(v_raw_66.get(),D(0.0))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND_REPORT_ID")?))}else{left}};if !c.truth(left){B(c.eq(c.get(v_raw_66.get(),D(0.0))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_NOTIFY_REPORT_ID")?))}else{left}}}else{left}}){{

return Ok(c.method(v_raw_66.get(),S("subarray"),&[D(1.0)])?);
}}
return Ok(v_raw_66.get());
}
Ok(U)
}
// redragonM719ProComputeHandshakeResponse @ 289
fn v_redragonM719ProComputeHandshakeResponse_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_challenge_68=Cell::new(U);
let v_keyByte_69=Cell::new(U);
store(&v_challenge_68,arg(args,0));
let v_v_70=arg(args,1);store(&v_keyByte_69,if v_v_70.undef(){c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"HANDSHAKE_SECRET_KEY")?,D(0.0))?}else{v_v_70});
{
let v_r0_71=Cell::new(U);
let v_r1_72=Cell::new(U);
let v_r2_73=Cell::new(U);
let v_r3_74=Cell::new(U);
let v_v_75=v_challenge_68.get();store(&v_r0_71,c.get(v_v_75,D(0.0))?);store(&v_r1_72,c.get(v_v_75,D(1.0))?);store(&v_r2_73,c.get(v_v_75,D(2.0))?);store(&v_r3_74,c.get(v_v_75,D(3.0))?);
return Ok(c.list(&[D((c.int(c.add(c.add(v_keyByte_69.get(),v_r1_72.get()),v_r0_71.get()))&c.int(D(255.0)))as f64),D((c.int(c.add(c.add(c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"HANDSHAKE_SECRET_KEY")?,D(1.0))?,v_r2_73.get()),D((c.int(D((c.int(v_r1_72.get())<<(c.int(D(1.0))&31))as f64))&c.int(D(255.0)))as f64)))&c.int(D(255.0)))as f64),D((c.int(c.add(c.add(c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"HANDSHAKE_SECRET_KEY")?,D(2.0))?,v_r3_74.get()),D((c.int(D(c.num(v_r2_73.get())*c.num(D(3.0))))&c.int(D(255.0)))as f64)))&c.int(D(255.0)))as f64),D((c.int(c.add(c.add(c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"HANDSHAKE_SECRET_KEY")?,D(3.0))?,v_r0_71.get()),D((c.int(D((c.int(v_r3_74.get())<<(c.int(D(2.0))&31))as f64))&c.int(D(255.0)))as f64)))&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// redragonM719ProEncodeHandshake @ 304
fn v_redragonM719ProEncodeHandshake_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_challenge_77=Cell::new(U);
store(&v_challenge_77,arg(args,0));
{

return Ok(c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeCommand")?,U,&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND")?,S("handshake"))?,c.obj(&[(S("data"),v_challenge_77.get())])])?);
}
Ok(U)
}
// redragonM719ProVerifyHandshakeReply @ 313
fn v_redragonM719ProVerifyHandshakeReply_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_challenge_79=Cell::new(U);
let v_rawReply_80=Cell::new(U);
let v_keyByte_81=Cell::new(U);
store(&v_challenge_79,arg(args,0));
store(&v_rawReply_80,arg(args,1));
store(&v_keyByte_81,arg(args,2));
{
let v_reply_82=Cell::new(U);
let v_expected_83=Cell::new(U);
store(&v_reply_82,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProNormalizeReply")?,U,&[v_rawReply_80.get()])?);
if c.truth({let left={let left=B(c.cmp(c.get(v_reply_82.get(),S("length"))?,D(9.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_reply_82.get(),D(0.0))?,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND")?,S("handshake"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_reply_82.get(),D(1.0))?,D(0.0)))}else{left}}){{

return Ok(B(false));
}}
store(&v_expected_83,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProComputeHandshakeResponse")?,U,&[v_challenge_79.get(),v_keyByte_81.get()])?);
return Ok({let left={let left={let left=B(c.eq(c.get(v_reply_82.get(),D(5.0))?,c.get(v_expected_83.get(),D(0.0))?));if c.truth(left){B(c.eq(c.get(v_reply_82.get(),D(6.0))?,c.get(v_expected_83.get(),D(1.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_82.get(),D(7.0))?,c.get(v_expected_83.get(),D(2.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_82.get(),D(8.0))?,c.get(v_expected_83.get(),D(3.0))?))}else{left}});
}
Ok(U)
}
// redragonM719ProEncodeTellDriverStatus @ 328
fn v_redragonM719ProEncodeTellDriverStatus_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_online_85=Cell::new(U);
let v_v_86=arg(args,0);store(&v_online_85,if v_v_86.undef(){B(true)}else{v_v_86});
{

return Ok(c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeCommand")?,U,&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND")?,S("tellDriverStatus"))?,c.obj(&[(S("data"),c.list(&[{if c.truth(v_online_85.get()){D(1.0)}else{D(0.0)}}]))])])?);
}
Ok(U)
}
// redragonM719ProEncodeGetConnectStatus @ 337
fn v_redragonM719ProEncodeGetConnectStatus_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeCommand")?,U,&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND")?,S("getConnectStatus"))?])?);
}
Ok(U)
}
// redragonM719ProDecodeConnectStatus @ 346
fn v_redragonM719ProDecodeConnectStatus_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rawReply_89=Cell::new(U);
store(&v_rawReply_89,arg(args,0));
{
let v_reply_90=Cell::new(U);
store(&v_reply_90,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProNormalizeReply")?,U,&[v_rawReply_89.get()])?);
if c.truth({let left={let left=B(c.cmp(c.get(v_reply_90.get(),S("length"))?,D(6.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_reply_90.get(),D(0.0))?,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND")?,S("getConnectStatus"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_reply_90.get(),D(1.0))?,D(0.0)))}else{left}}){{

return Ok(B(false));
}}
if c.truth(B(c.eq(c.get(v_reply_90.get(),D(4.0))?,D(1.0)))){{

return Ok(B(!c.eq({let left=c.get(v_reply_90.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}},D(0.0))));
}}
return Ok({let left=B(!c.eq({let left=c.get(v_reply_90.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}},D(0.0)));if !c.truth(left){B(!c.eq({let left=c.get(v_reply_90.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}},D(0.0)))}else{left}});
}
Ok(U)
}
// redragonM719ProEncodeGetBattery @ 360
fn v_redragonM719ProEncodeGetBattery_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeCommand")?,U,&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND")?,S("getBattery"))?])?);
}
Ok(U)
}
// redragonM719ProDecodeBattery @ 371
fn v_redragonM719ProDecodeBattery_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rawReply_93=Cell::new(U);
store(&v_rawReply_93,arg(args,0));
{
let v_reply_94=Cell::new(U);
let v_paramLen_95=Cell::new(U);
let v_rawByte_96=Cell::new(U);
let v_chargeByte_97=Cell::new(U);
let v_rawLevel_98=Cell::new(U);
let v_charging_99=Cell::new(U);
store(&v_reply_94,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProNormalizeReply")?,U,&[v_rawReply_93.get()])?);
if c.truth({let left={let left=B(c.cmp(c.get(v_reply_94.get(),S("length"))?,D(7.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_reply_94.get(),D(0.0))?,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND")?,S("getBattery"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_reply_94.get(),D(1.0))?,D(0.0)))}else{left}}){{

return Ok(Null);
}}
store(&v_paramLen_95,{let left=c.get(v_reply_94.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_rawByte_96,{let left=c.get(v_reply_94.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_chargeByte_97,{let left=c.get(v_reply_94.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_rawLevel_98,D((c.int(v_rawByte_96.get())&c.int(D(127.0)))as f64));
if c.truth({let left={let left=B(c.eq(v_rawLevel_98.get(),D(0.0)));if c.truth(left){B(c.eq(v_chargeByte_97.get(),D(0.0)))}else{left}};if c.truth(left){B(c.eq(v_paramLen_95.get(),D(0.0)))}else{left}}){{

return Ok(Null);
}}
store(&v_charging_99,{let left=B(!c.eq(v_chargeByte_97.get(),D(0.0)));if !c.truth(left){B(!c.eq(D((c.int(v_rawByte_96.get())&c.int(D(128.0)))as f64),D(0.0)))}else{left}});
if c.truth(B(c.cmp(v_rawLevel_98.get(),D(10.0))>0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("percent"),D(c.num(v_rawLevel_98.get())*c.num(D(10.0)))),
(S("charging"),v_charging_99.get()),
(S("rawLevel"),v_rawLevel_98.get())]));
}
Ok(U)
}
// redragonM719ProEncodeReadEeprom @ 391
fn v_redragonM719ProEncodeReadEeprom_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_101=Cell::new(U);
let v_length_102=Cell::new(U);
store(&v_address_101,arg(args,0));
store(&v_length_102,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_length_102.get()])?));if !c.truth(left){B(c.cmp(v_length_102.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_length_102.get(),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_CHUNK_LENGTH")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("EEPROM read length must be 1–"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_CHUNK_LENGTH")?,S(", got "),v_length_102.get(),S(".")])])?);
}}
return Ok(c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeCommand")?,U,&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND")?,S("readEeprom"))?,c.obj(&[(S("address"),v_address_101.get()),
(S("length"),v_length_102.get())])])?);
}
Ok(U)
}
// redragonM719ProDecodeReadEeprom @ 404
fn v_redragonM719ProDecodeReadEeprom_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rawReply_104=Cell::new(U);
let v_expectedAddress_105=Cell::new(U);
let v_expectedLength_106=Cell::new(U);
store(&v_rawReply_104,arg(args,0));
store(&v_expectedAddress_105,arg(args,1));
store(&v_expectedLength_106,arg(args,2));
{
let v_reply_107=Cell::new(U);
let v_addrHi_108=Cell::new(U);
let v_addrLo_109=Cell::new(U);
store(&v_reply_107,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProNormalizeReply")?,U,&[v_rawReply_104.get()])?);
if c.truth(B(c.cmp(c.get(v_reply_107.get(),S("length"))?,c.add(D(5.0),v_expectedLength_106.get()))<0.0)){return Ok(Null);}
if c.truth({let left=B(!c.eq(c.get(v_reply_107.get(),D(0.0))?,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND")?,S("readEeprom"))?));if !c.truth(left){B(!c.eq(c.get(v_reply_107.get(),D(1.0))?,D(0.0)))}else{left}}){return Ok(Null);}
store(&v_addrHi_108,D((c.int(D((c.int(v_expectedAddress_105.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));
store(&v_addrLo_109,D((c.int(v_expectedAddress_105.get())&c.int(D(255.0)))as f64));
if c.truth({let left=B(!c.eq(c.get(v_reply_107.get(),D(2.0))?,v_addrHi_108.get()));if !c.truth(left){B(!c.eq(c.get(v_reply_107.get(),D(3.0))?,v_addrLo_109.get()))}else{left}}){return Ok(Null);}
if c.truth(B(c.cmp({let left=c.get(v_reply_107.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}},v_expectedLength_106.get())<0.0)){return Ok(Null);}
return Ok(c.method(c.global("Uint8Array"),S("from"),&[c.method(v_reply_107.get(),S("subarray"),&[D(5.0),c.add(D(5.0),v_expectedLength_106.get())])?])?);
}
Ok(U)
}
// redragonM719ProEncodeWriteEeprom @ 421
fn v_redragonM719ProEncodeWriteEeprom_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_111=Cell::new(U);
let v_data_112=Cell::new(U);
store(&v_address_111,arg(args,0));
store(&v_data_112,arg(args,1));
{

if c.truth({let left=B(c.cmp(c.get(v_data_112.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_data_112.get(),S("length"))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_CHUNK_LENGTH")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("EEPROM write length must be 1–"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_CHUNK_LENGTH")?,S(", got "),c.get(v_data_112.get(),S("length"))?,S(".")])])?);
}}
return Ok(c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeCommand")?,U,&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND")?,S("writeEeprom"))?,c.obj(&[(S("address"),v_address_111.get()),
(S("data"),v_data_112.get())])])?);
}
Ok(U)
}
// redragonM719ProDecodeWriteEeprom @ 434
fn v_redragonM719ProDecodeWriteEeprom_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rawReply_114=Cell::new(U);
store(&v_rawReply_114,arg(args,0));
{
let v_reply_115=Cell::new(U);
store(&v_reply_115,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProNormalizeReply")?,U,&[v_rawReply_114.get()])?);
if c.truth({let left=B(c.cmp(c.get(v_reply_115.get(),S("length"))?,D(2.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_reply_115.get(),D(0.0))?,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND")?,S("writeEeprom"))?))}else{left}}){return Ok(S("error"));}
if c.truth(B(c.eq(c.get(v_reply_115.get(),D(1.0))?,D(0.0)))){return Ok(S("ack"));}
if c.truth(B(c.eq(c.get(v_reply_115.get(),D(1.0))?,D(1.0)))){return Ok(S("busy"));}
return Ok(S("error"));
}
Ok(U)
}
// redragonM719ProDecodeHardwareNotification @ 450
fn v_redragonM719ProDecodeHardwareNotification_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rawReport_117=Cell::new(U);
let v_reportId_118=Cell::new(U);
store(&v_rawReport_117,arg(args,0));
let v_v_119=arg(args,1);store(&v_reportId_118,if v_v_119.undef(){c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RESPONSE_REPORT_ID")?}else{v_v_119});
{
let v_payload_120=Cell::new(U);
let v_flags_121=Cell::new(U);
let v_dpiRaw_122=Cell::new(U);
let v_profileRaw_123=Cell::new(U);
let v_result_124=Cell::new(U);
store(&v_payload_120,v_rawReport_117.get());
if c.truth({let left=B(c.eq(c.get(v_payload_120.get(),S("length"))?,c.add(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_PACKET_LENGTH")?,D(1.0))));if c.truth(left){{let left=B(c.eq(c.get(v_payload_120.get(),D(0.0))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RESPONSE_REPORT_ID")?));if !c.truth(left){B(c.eq(c.get(v_payload_120.get(),D(0.0))?,c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_NOTIFY_REPORT_ID")?))}else{left}}}else{left}}){{

let _={store(&v_reportId_118,c.get(v_payload_120.get(),D(0.0))?)};
let _={store(&v_payload_120,c.method(v_payload_120.get(),S("subarray"),&[D(1.0)])?)};
}}
store(&v_flags_121,D(0.0));
store(&v_dpiRaw_122,D(0.0));
store(&v_profileRaw_123,D(0.0));
if c.truth({let left=B(c.eq(v_reportId_118.get(),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RESPONSE_REPORT_ID")?));if c.truth(left){B(c.eq(c.get(v_payload_120.get(),D(0.0))?,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_COMMAND")?,S("hardwareNotify"))?))}else{left}}){{

if c.truth(B(c.cmp(c.get(v_payload_120.get(),S("length"))?,D(8.0))<0.0)){return Ok(Null);}
let _={store(&v_flags_121,{let left=c.get(v_payload_120.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}})};
let _={store(&v_dpiRaw_122,{let left=c.get(v_payload_120.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}})};
let _={store(&v_profileRaw_123,{let left=c.get(v_payload_120.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}})};
}}else{if c.truth(B(c.eq(v_reportId_118.get(),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_NOTIFY_REPORT_ID")?))){{

if c.truth(B(c.cmp(c.get(v_payload_120.get(),S("length"))?,D(7.0))<0.0)){return Ok(Null);}
let _={store(&v_flags_121,{let left=c.get(v_payload_120.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}})};
let _={store(&v_dpiRaw_122,{let left=c.get(v_payload_120.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}})};
let _={store(&v_profileRaw_123,{let left=c.get(v_payload_120.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}})};
}}else{{

return Ok(Null);
}}}
if c.truth(B(c.eq(D((c.int(v_flags_121.get())&c.int(D(3.0)))as f64),D(0.0)))){return Ok(Null);}
store(&v_result_124,c.obj(&[]));
if c.truth(B(!c.eq(D((c.int(v_flags_121.get())&c.int(D(1.0)))as f64),D(0.0)))){{

let _={let obj=v_result_124.get();let key=S("activeDpiStage");c.set(obj,key,c.method(c.global("Math"),S("min"),&[D(c.num(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_DPI_STAGES")?)-c.num(D(1.0))),D((c.int(v_dpiRaw_122.get())&c.int(D(15.0)))as f64)])?)?};
}}
if c.truth(B(!c.eq(D((c.int(v_flags_121.get())&c.int(D(2.0)))as f64),D(0.0)))){{

let _={let obj=v_result_124.get();let key=S("activeProfile");c.set(obj,key,c.method(c.global("Math"),S("min"),&[D(5.0),c.add(D((c.int(v_profileRaw_123.get())&c.int(D(15.0)))as f64),D(1.0))])?)?};
}}
return Ok(v_result_124.get());
}
Ok(U)
}
// redragonM719ProEncodePollingRate @ 505
fn v_redragonM719ProEncodePollingRate_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_126=Cell::new(U);
store(&v_hz_126,arg(args,0));
{
let v_code_127=Cell::new(U);
store(&v_code_127,c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"POLLING_RATE_TO_CODE")?,S("get"),&[v_hz_126.get()])?);
if c.truth(B(c.eq(v_code_127.get(),U))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported Redragon M719RGB-PRO polling rate: "),v_hz_126.get(),S(" Hz.")])])?);
}}
return Ok(c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProPackScalar")?,U,&[v_code_127.get()])?);
}
Ok(U)
}
// redragonM719ProDecodePollingRate @ 515
fn v_redragonM719ProDecodePollingRate_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_129=Cell::new(U);
store(&v_bytes_129,arg(args,0));
{
let v_code_130=Cell::new(U);
store(&v_code_130,{let left=c.get(v_bytes_129.get(),D(0.0))?;if left.nil(){D(1.0)}else{left}});
return Ok({let left=c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"CODE_TO_POLLING_RATE")?,S("get"),&[v_code_130.get()])?;if left.nil(){D(1000.0)}else{left}});
}
Ok(U)
}
// redragonM719ProNearestDpi @ 551
fn v_redragonM719ProNearestDpi_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_132=Cell::new(U);
store(&v_dpi_132,arg(args,0));
{
let v_clamped_133=Cell::new(U);
let v_best_134=Cell::new(U);
let v_minDiff_135=Cell::new(U);
store(&v_clamped_133,c.method(c.global("Math"),S("max"),&[c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_DPI_MIN")?,c.method(c.global("Math"),S("min"),&[c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_DPI_MAX")?,c.method(c.global("Math"),S("round"),&[v_dpi_132.get()])?])?])?);
store(&v_best_134,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_DPI_OPTIONS")?,D(0.0))?);
store(&v_minDiff_135,c.method(c.global("Math"),S("abs"),&[D(c.num(v_clamped_133.get())-c.num(v_best_134.get()))])?);
{'v_loop_136: for elem in c.items(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_DPI_OPTIONS")?)?{c.step()?;let v_candidate_137=Cell::new(U);store(&v_candidate_137,elem);'v_loop_136_next: {{
let v_diff_138=Cell::new(U);
store(&v_diff_138,c.method(c.global("Math"),S("abs"),&[D(c.num(v_clamped_133.get())-c.num(v_candidate_137.get()))])?);
if c.truth(B(c.cmp(v_diff_138.get(),v_minDiff_135.get())<0.0)){{

let _={store(&v_minDiff_135,v_diff_138.get())};
let _={store(&v_best_134,v_candidate_137.get())};
}}
}}}}
return Ok(v_best_134.get());
}
Ok(U)
}
// redragonM719ProEncodeDpiStage @ 568
fn v_redragonM719ProEncodeDpiStage_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_140=Cell::new(U);
store(&v_dpi_140,arg(args,0));
{
let v_snapped_141=Cell::new(U);
let v_hiRange_142=Cell::new(U);
let v_effectiveDpi_143=Cell::new(U);
let v_bestIndex_144=Cell::new(U);
let v_minDiff_145=Cell::new(U);
let v_code_146=Cell::new(U);
let v_hiByte_147=Cell::new(U);
let v_chk_148=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[v_dpi_140.get()])?));if !c.truth(left){B(c.cmp(v_dpi_140.get(),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_140.get(),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_DPI_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Redragon M719RGB-PRO DPI must be between "),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_DPI_MIN")?,S(" and "),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_DPI_MAX")?,S(", got "),v_dpi_140.get(),S(".")])])?);
}}
store(&v_snapped_141,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProNearestDpi")?,U,&[v_dpi_140.get()])?);
store(&v_hiRange_142,B(c.cmp(v_snapped_141.get(),D(5000.0))>0.0));
store(&v_effectiveDpi_143,{if c.truth(v_hiRange_142.get()){c.method(c.global("Math"),S("round"),&[D(c.num(v_snapped_141.get())/c.num(D(2.0)))])?}else{v_snapped_141.get()}});
store(&v_bestIndex_144,D(0.0));
store(&v_minDiff_145,c.get(c.global("Number"),S("MAX_SAFE_INTEGER"))?);
{let v_i_150=Cell::new(U);store(&v_i_150,D(0.0));'v_loop_149: while c.truth(B(c.cmp(v_i_150.get(),c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_PAW3325_DPI_TABLE")?,S("length"))?)<0.0)){c.step()?;'v_loop_149_next: {{
let v_tableDpi_151=Cell::new(U);
let v_diff_152=Cell::new(U);
store(&v_tableDpi_151,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_PAW3325_DPI_TABLE")?,v_i_150.get())?);
store(&v_diff_152,c.method(c.global("Math"),S("abs"),&[D(c.num(v_effectiveDpi_143.get())-c.num(v_tableDpi_151.get()))])?);
if c.truth(B(c.cmp(v_diff_152.get(),v_minDiff_145.get())<0.0)){{

let _={store(&v_minDiff_145,v_diff_152.get())};
let _={store(&v_bestIndex_144,v_i_150.get())};
}}
}}let _={let old=v_i_150.get();let new=c.add(old,D(1.0));store(&v_i_150,new);new};}}
store(&v_code_146,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_PAW3325_CODE_TABLE")?,v_bestIndex_144.get())?);
store(&v_hiByte_147,{if c.truth(v_hiRange_142.get()){D(1.0)}else{D(0.0)}});
store(&v_chk_148,D((c.int(D(c.num(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_CHECKSUM_TARGET")?)-c.num(D((c.int(c.add(c.add(v_code_146.get(),v_code_146.get()),v_hiByte_147.get()))&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64));
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[v_code_146.get(),v_code_146.get(),v_hiByte_147.get(),v_chk_148.get()])])?);
}
Ok(U)
}
// redragonM719ProDecodeDpiStage @ 593
fn v_redragonM719ProDecodeDpiStage_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_154=Cell::new(U);
store(&v_bytes_154,arg(args,0));
{
let v_code_155=Cell::new(U);
let v_hiRange_156=Cell::new(U);
let v_bestIndex_157=Cell::new(U);
let v_minDiff_158=Cell::new(U);
let v_baseDpi_159=Cell::new(U);
store(&v_code_155,{let left=c.get(v_bytes_154.get(),D(0.0))?;if left.nil(){D(18.0)}else{left}});
store(&v_hiRange_156,B(!c.eq({let left=c.get(v_bytes_154.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}},D(0.0))));
store(&v_bestIndex_157,D(0.0));
store(&v_minDiff_158,D(255.0));
{let v_i_161=Cell::new(U);store(&v_i_161,D(0.0));'v_loop_160: while c.truth(B(c.cmp(v_i_161.get(),c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_PAW3325_CODE_TABLE")?,S("length"))?)<0.0)){c.step()?;'v_loop_160_next: {{
let v_tableCode_162=Cell::new(U);
let v_diff_163=Cell::new(U);
store(&v_tableCode_162,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_PAW3325_CODE_TABLE")?,v_i_161.get())?);
store(&v_diff_163,c.method(c.global("Math"),S("abs"),&[D(c.num(v_code_155.get())-c.num(v_tableCode_162.get()))])?);
if c.truth(B(c.cmp(v_diff_163.get(),v_minDiff_158.get())<0.0)){{

let _={store(&v_minDiff_158,v_diff_163.get())};
let _={store(&v_bestIndex_157,v_i_161.get())};
}}
}}let _={let old=v_i_161.get();let new=c.add(old,D(1.0));store(&v_i_161,new);new};}}
store(&v_baseDpi_159,{let left=c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_PAW3325_DPI_TABLE")?,v_bestIndex_157.get())?;if left.nil(){D(800.0)}else{left}});
return Ok({if c.truth(v_hiRange_156.get()){D(c.num(v_baseDpi_159.get())*c.num(D(2.0)))}else{v_baseDpi_159.get()}});
}
Ok(U)
}
// redragonM719ProEncodeDpiStages @ 612
fn v_redragonM719ProEncodeDpiStages_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_165=Cell::new(U);
store(&v_stages_165,arg(args,0));
{
let v_block_166=Cell::new(U);
store(&v_block_166,c.new_(c.global("Uint8Array"),&[D(c.num(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_DPI_STAGES")?)*c.num(D(4.0)))])?);
{let v_i_168=Cell::new(U);store(&v_i_168,D(0.0));'v_loop_167: while c.truth(B(c.cmp(v_i_168.get(),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_DPI_STAGES")?)<0.0)){c.step()?;'v_loop_167_next: {{
let v_dpi_169=Cell::new(U);
store(&v_dpi_169,{let left={let left=c.get(v_stages_165.get(),v_i_168.get())?;if left.nil(){c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_DEFAULT_STAGES")?,v_i_168.get())?}else{left}};if left.nil(){D(800.0)}else{left}});
let _=c.method(v_block_166.get(),S("set"),&[c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeDpiStage")?,U,&[v_dpi_169.get()])?,D(c.num(v_i_168.get())*c.num(D(4.0)))])?;
}}let _={let old=v_i_168.get();let new=c.add(old,D(1.0));store(&v_i_168,new);new};}}
return Ok(v_block_166.get());
}
Ok(U)
}
// redragonM719ProDecodeDpiStages @ 623
fn v_redragonM719ProDecodeDpiStages_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_171=Cell::new(U);
store(&v_bytes_171,arg(args,0));
{
let v_stages_172=Cell::new(U);
store(&v_stages_172,c.list(&[]));
{let v_i_174=Cell::new(U);store(&v_i_174,D(0.0));'v_loop_173: while c.truth(B(c.cmp(v_i_174.get(),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_DPI_STAGES")?)<0.0)){c.step()?;'v_loop_173_next: {{
let v_offset_175=Cell::new(U);
store(&v_offset_175,D(c.num(v_i_174.get())*c.num(D(4.0))));
if c.truth(B(c.cmp(c.add(v_offset_175.get(),D(4.0)),c.get(v_bytes_171.get(),S("length"))?)<=0.0)){{

let _=c.method(v_stages_172.get(),S("push"),&[c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodeDpiStage")?,U,&[c.method(v_bytes_171.get(),S("subarray"),&[v_offset_175.get(),c.add(v_offset_175.get(),D(4.0))])?])?])?;
}}else{{

let _=c.method(v_stages_172.get(),S("push"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_DEFAULT_STAGES")?,v_i_174.get())?])?;
}}
}}let _={let old=v_i_174.get();let new=c.add(old,D(1.0));store(&v_i_174,new);new};}}
return Ok(v_stages_172.get());
}
Ok(U)
}
// redragonM719ProEncodeDpiStageColor @ 640
fn v_redragonM719ProEncodeDpiStageColor_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_177=Cell::new(U);
store(&v_color_177,arg(args,0));
{
let v_r_178=Cell::new(U);
let v_g_179=Cell::new(U);
let v_b_180=Cell::new(U);
let v_chk_181=Cell::new(U);
store(&v_r_178,D((c.int(c.get(v_color_177.get(),S("r"))?)&c.int(D(255.0)))as f64));
store(&v_g_179,D((c.int(c.get(v_color_177.get(),S("g"))?)&c.int(D(255.0)))as f64));
store(&v_b_180,D((c.int(c.get(v_color_177.get(),S("b"))?)&c.int(D(255.0)))as f64));
store(&v_chk_181,D((c.int(D(c.num(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_CHECKSUM_TARGET")?)-c.num(D((c.int(c.add(c.add(v_r_178.get(),v_g_179.get()),v_b_180.get()))&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64));
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[v_r_178.get(),v_g_179.get(),v_b_180.get(),v_chk_181.get()])])?);
}
Ok(U)
}
// redragonM719ProDecodeDpiStageColor @ 650
fn v_redragonM719ProDecodeDpiStageColor_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_183=Cell::new(U);
store(&v_bytes_183,arg(args,0));
{

return Ok(c.obj(&[(S("r"),D((c.int({let left=c.get(v_bytes_183.get(),D(0.0))?;if left.nil(){D(255.0)}else{left}})&c.int(D(255.0)))as f64)),
(S("g"),D((c.int({let left=c.get(v_bytes_183.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64)),
(S("b"),D((c.int({let left=c.get(v_bytes_183.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64))]));
}
Ok(U)
}
// redragonM719ProEncodeDpiStageColors @ 660
fn v_redragonM719ProEncodeDpiStageColors_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_colors_185=Cell::new(U);
store(&v_colors_185,arg(args,0));
{
let v_block_186=Cell::new(U);
store(&v_block_186,c.new_(c.global("Uint8Array"),&[D(c.num(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_DPI_STAGES")?)*c.num(D(4.0)))])?);
{let v_i_188=Cell::new(U);store(&v_i_188,D(0.0));'v_loop_187: while c.truth(B(c.cmp(v_i_188.get(),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_DPI_STAGES")?)<0.0)){c.step()?;'v_loop_187_next: {{
let v_color_189=Cell::new(U);
store(&v_color_189,{let left=c.get(v_colors_185.get(),v_i_188.get())?;if left.nil(){c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_DEFAULT_STAGE_COLORS")?,v_i_188.get())?}else{left}});
let _=c.method(v_block_186.get(),S("set"),&[c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeDpiStageColor")?,U,&[v_color_189.get()])?,D(c.num(v_i_188.get())*c.num(D(4.0)))])?;
}}let _={let old=v_i_188.get();let new=c.add(old,D(1.0));store(&v_i_188,new);new};}}
return Ok(v_block_186.get());
}
Ok(U)
}
// redragonM719ProDecodeDpiStageColors @ 671
fn v_redragonM719ProDecodeDpiStageColors_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_191=Cell::new(U);
store(&v_bytes_191,arg(args,0));
{
let v_colors_192=Cell::new(U);
store(&v_colors_192,c.list(&[]));
{let v_i_194=Cell::new(U);store(&v_i_194,D(0.0));'v_loop_193: while c.truth(B(c.cmp(v_i_194.get(),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_DPI_STAGES")?)<0.0)){c.step()?;'v_loop_193_next: {{
let v_offset_195=Cell::new(U);
store(&v_offset_195,D(c.num(v_i_194.get())*c.num(D(4.0))));
if c.truth(B(c.cmp(c.add(v_offset_195.get(),D(3.0)),c.get(v_bytes_191.get(),S("length"))?)<=0.0)){{

let _=c.method(v_colors_192.get(),S("push"),&[c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodeDpiStageColor")?,U,&[c.method(v_bytes_191.get(),S("subarray"),&[v_offset_195.get(),c.add(v_offset_195.get(),D(4.0))])?])?])?;
}}else{{

let _=c.method(v_colors_192.get(),S("push"),&[{let v_obj_196=c.obj(&[]);c.copy(v_obj_196,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_DEFAULT_STAGE_COLORS")?,v_i_194.get())?)?;v_obj_196}])?;
}}
}}let _={let old=v_i_194.get();let new=c.add(old,D(1.0));store(&v_i_194,new);new};}}
return Ok(v_colors_192.get());
}
Ok(U)
}
// redragonM719ProEncodeDpiLedEffect @ 697
fn v_redragonM719ProEncodeDpiLedEffect_197(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_198=Cell::new(U);
let v_activeStage_199=Cell::new(U);
store(&v_mode_198,arg(args,0));
let v_v_200=arg(args,1);store(&v_activeStage_199,if v_v_200.undef(){D(0.0)}else{v_v_200});
{
let v_eff_201=Cell::new(U);
let v_stageIdx_202=Cell::new(U);
if c.truth(B(c.eq(v_mode_198.get(),D(0.0)))){{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[D(0.0),D(85.0)])])?);
}}
store(&v_eff_201,D((c.int(v_mode_198.get())&c.int(D(255.0)))as f64));
store(&v_stageIdx_202,D((c.int(c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(c.num(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_DPI_STAGES")?)-c.num(D(1.0))),v_activeStage_199.get()])?])?)&c.int(D(255.0)))as f64));
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[v_eff_201.get(),D((c.int(D(c.num(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_CHECKSUM_TARGET")?)-c.num(v_eff_201.get())))&c.int(D(255.0)))as f64),D(255.0),D((c.int(D(c.num(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_CHECKSUM_TARGET")?)-c.num(D(255.0))))&c.int(D(255.0)))as f64),v_stageIdx_202.get(),D((c.int(D(c.num(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_CHECKSUM_TARGET")?)-c.num(v_stageIdx_202.get())))&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
// redragonM719ProDecodeDpiLedEffect @ 716
fn v_redragonM719ProDecodeDpiLedEffect_203(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_204=Cell::new(U);
store(&v_bytes_204,arg(args,0));
{
let v_raw_205=Cell::new(U);
store(&v_raw_205,{let left=c.get(v_bytes_204.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth({let left=B(c.eq(v_raw_205.get(),D(1.0)));if !c.truth(left){B(c.eq(v_raw_205.get(),D(2.0)))}else{left}}){return Ok(v_raw_205.get());}
return Ok(D(0.0));
}
Ok(U)
}
// reverseLut @ 746
fn v_reverseLut_206(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lut_207=Cell::new(U);
let v_rawByte_208=Cell::new(U);
store(&v_lut_207,arg(args,0));
store(&v_rawByte_208,arg(args,1));
{
let v_bestIndex_209=Cell::new(U);
let v_minDiff_210=Cell::new(U);
store(&v_bestIndex_209,D(0.0));
store(&v_minDiff_210,D(255.0));
{let v_i_212=Cell::new(U);store(&v_i_212,D(0.0));'v_loop_211: while c.truth(B(c.cmp(v_i_212.get(),c.get(v_lut_207.get(),S("length"))?)<0.0)){c.step()?;'v_loop_211_next: {{
let v_diff_213=Cell::new(U);
store(&v_diff_213,c.method(c.global("Math"),S("abs"),&[D(c.num(v_rawByte_208.get())-c.num(c.get(v_lut_207.get(),v_i_212.get())?))])?);
if c.truth(B(c.cmp(v_diff_213.get(),v_minDiff_210.get())<0.0)){{

let _={store(&v_minDiff_210,v_diff_213.get())};
let _={store(&v_bestIndex_209,v_i_212.get())};
}}
}}let _={let old=v_i_212.get();let new=c.add(old,D(1.0));store(&v_i_212,new);new};}}
return Ok(c.add(v_bestIndex_209.get(),D(1.0)));
}
Ok(U)
}
// redragonM719ProEncodeRgbLighting @ 762
fn v_redragonM719ProEncodeRgbLighting_214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_215=Cell::new(U);
store(&v_config_215,arg(args,0));
{
let v_effect_216=Cell::new(U);
let v_r_217=Cell::new(U);
let v_g_218=Cell::new(U);
let v_b_219=Cell::new(U);
let v_speedLevel_220=Cell::new(U);
let v_brightnessLevel_221=Cell::new(U);
let v_hwSpeed_222=Cell::new(U);
let v_hwBrightness_223=Cell::new(U);
let v_bytes_224=Cell::new(U);
store(&v_effect_216,c.get(v_config_215.get(),S("effect"))?);
store(&v_r_217,D((c.int(c.get(c.get(v_config_215.get(),S("color"))?,S("r"))?)&c.int(D(255.0)))as f64));
store(&v_g_218,D((c.int(c.get(c.get(v_config_215.get(),S("color"))?,S("g"))?)&c.int(D(255.0)))as f64));
store(&v_b_219,D((c.int(c.get(c.get(v_config_215.get(),S("color"))?,S("b"))?)&c.int(D(255.0)))as f64));
store(&v_speedLevel_220,c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[D(10.0),c.method(c.global("Math"),S("round"),&[c.get(v_config_215.get(),S("speed"))?])?])?])?);
store(&v_brightnessLevel_221,c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[D(10.0),c.method(c.global("Math"),S("round"),&[c.get(v_config_215.get(),S("brightness"))?])?])?])?);
store(&v_hwSpeed_222,D(0.0));
store(&v_hwBrightness_223,D(0.0));
if c.truth(B(!c.eq(v_effect_216.get(),c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("off"))?))){{

let _={store(&v_hwSpeed_222,{if c.truth(B(c.eq(v_effect_216.get(),c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("neon"))?))){c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_NEON_SPEED_LUT")?,D(c.num(v_speedLevel_220.get())-c.num(D(1.0))))?}else{c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_SPEED_LUT")?,D(c.num(v_speedLevel_220.get())-c.num(D(1.0))))?}})};
let _={store(&v_hwBrightness_223,c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_BRIGHTNESS_LUT")?,D(c.num(v_brightnessLevel_221.get())-c.num(D(1.0))))?)};
}}
store(&v_bytes_224,c.list(&[v_effect_216.get(),v_r_217.get(),v_g_218.get(),v_b_219.get(),v_hwSpeed_222.get(),v_hwBrightness_223.get()]));
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_225=Vec::new();v_v_225.extend(c.items(v_bytes_224.get())?);v_v_225.push(c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDataChecksum")?,U,&[v_bytes_224.get()])?);v_v_225})])?);
}
Ok(U)
}
// redragonM719ProDecodeRgbLighting @ 783
fn v_redragonM719ProDecodeRgbLighting_226(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_227=Cell::new(U);
store(&v_bytes_227,arg(args,0));
{
let v_rawEffect_228=Cell::new(U);
let v_effect_229=Cell::new(U);
let v_color_230=Cell::new(U);
let v_spdByte_231=Cell::new(U);
let v_briByte_232=Cell::new(U);
let v_speed_233=Cell::new(U);
let v_brightness_234=Cell::new(U);
store(&v_rawEffect_228,{let left=c.get(v_bytes_227.get(),D(0.0))?;if left.nil(){c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("steady"))?}else{left}});
store(&v_effect_229,{if c.truth({let left={let left={let left=B(c.eq(v_rawEffect_228.get(),c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("neon"))?));if !c.truth(left){B(c.eq(v_rawEffect_228.get(),c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("breathing"))?))}else{left}};if !c.truth(left){B(c.eq(v_rawEffect_228.get(),c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("steady"))?))}else{left}};if !c.truth(left){B(c.eq(v_rawEffect_228.get(),c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("off"))?))}else{left}}){v_rawEffect_228.get()}else{c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("off"))?}});
store(&v_color_230,c.obj(&[(S("r"),D((c.int({let left=c.get(v_bytes_227.get(),D(1.0))?;if left.nil(){D(255.0)}else{left}})&c.int(D(255.0)))as f64)),
(S("g"),D((c.int({let left=c.get(v_bytes_227.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64)),
(S("b"),D((c.int({let left=c.get(v_bytes_227.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64))]));
store(&v_spdByte_231,{let left=c.get(v_bytes_227.get(),D(4.0))?;if left.nil(){D(150.0)}else{left}});
store(&v_briByte_232,{let left=c.get(v_bytes_227.get(),D(5.0))?;if left.nil(){D(255.0)}else{left}});
store(&v_speed_233,{if c.truth(B(c.eq(v_spdByte_231.get(),D(0.0)))){D(5.0)}else{{if c.truth(B(c.eq(v_effect_229.get(),c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_RGB_EFFECT")?,S("neon"))?))){c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"reverseLut")?,U,&[c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_NEON_SPEED_LUT")?,v_spdByte_231.get()])?}else{c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"reverseLut")?,U,&[c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_SPEED_LUT")?,v_spdByte_231.get()])?}}}});
store(&v_brightness_234,{if c.truth(B(c.eq(v_briByte_232.get(),D(0.0)))){D(10.0)}else{c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"reverseLut")?,U,&[c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_BRIGHTNESS_LUT")?,v_briByte_232.get()])?}});
return Ok(c.obj(&[(S("effect"),v_effect_229.get()),
(S("color"),v_color_230.get()),
(S("speed"),v_speed_233.get()),
(S("brightness"),v_brightness_234.get())]));
}
Ok(U)
}
// redragonM719ProEncodeMultimediaPayload @ 952
fn v_redragonM719ProEncodeMultimediaPayload_235(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_consumerCode_236=Cell::new(U);
store(&v_consumerCode_236,arg(args,0));
{
let v_lo_237=Cell::new(U);
let v_hi_238=Cell::new(U);
let v_body_239=Cell::new(U);
let v_buf_240=Cell::new(U);
store(&v_lo_237,D((c.int(v_consumerCode_236.get())&c.int(D(255.0)))as f64));
store(&v_hi_238,D((c.int(D((c.int(v_consumerCode_236.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));
store(&v_body_239,c.list(&[D(2.0),D(130.0),v_lo_237.get(),v_hi_238.get(),D(66.0),v_lo_237.get(),v_hi_238.get()]));
store(&v_buf_240,c.new_(c.global("Uint8Array"),&[D(10.0)])?);
let _=c.method(v_buf_240.get(),S("set"),&[v_body_239.get(),D(0.0)])?;
let _={let obj=v_buf_240.get();let key=D(7.0);c.set(obj,key,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDataChecksum")?,U,&[v_body_239.get()])?)?};
return Ok(v_buf_240.get());
}
Ok(U)
}
// redragonM719ProEncodeKeyComboPayload @ 967
fn v_redragonM719ProEncodeKeyComboPayload_241(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_modifierMask_242=Cell::new(U);
let v_hidKey_243=Cell::new(U);
store(&v_modifierMask_242,arg(args,0));
store(&v_hidKey_243,arg(args,1));
{
let v_events_244=Cell::new(U);
let v_rawLen_245=Cell::new(U);
let v_totalLen_246=Cell::new(U);
let v_buf_247=Cell::new(U);
let v_idx_248=Cell::new(U);
store(&v_events_244,c.list(&[]));
{'v_loop_249: for elem in c.items(c.list(&[D(1.0),D(2.0),D(4.0),D(8.0)]))?{c.step()?;let v_bit_250=Cell::new(U);store(&v_bit_250,elem);'v_loop_249_next: {{

if c.truth(B(!c.eq(D((c.int(v_modifierMask_242.get())&c.int(v_bit_250.get()))as f64),D(0.0)))){{

let _=c.method(v_events_244.get(),S("push"),&[c.list(&[D(128.0),v_bit_250.get(),D(0.0)])])?;
}}
}}}}
if c.truth(B(!c.eq(v_hidKey_243.get(),D(0.0)))){{

let _=c.method(v_events_244.get(),S("push"),&[c.list(&[D(129.0),D((c.int(v_hidKey_243.get())&c.int(D(255.0)))as f64),D(0.0)])])?;
}}
{'v_loop_251: for elem in c.items(c.list(&[D(1.0),D(2.0),D(4.0),D(8.0)]))?{c.step()?;let v_bit_252=Cell::new(U);store(&v_bit_252,elem);'v_loop_251_next: {{

if c.truth(B(!c.eq(D((c.int(v_modifierMask_242.get())&c.int(v_bit_252.get()))as f64),D(0.0)))){{

let _=c.method(v_events_244.get(),S("push"),&[c.list(&[D(64.0),v_bit_252.get(),D(0.0)])])?;
}}
}}}}
if c.truth(B(!c.eq(v_hidKey_243.get(),D(0.0)))){{

let _=c.method(v_events_244.get(),S("push"),&[c.list(&[D(65.0),D((c.int(v_hidKey_243.get())&c.int(D(255.0)))as f64),D(0.0)])])?;
}}
store(&v_rawLen_245,c.add(c.add(D(1.0),D(c.num(c.get(v_events_244.get(),S("length"))?)*c.num(D(3.0)))),D(1.0)));
store(&v_totalLen_246,c.method(c.global("Math"),S("min"),&[c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("comboSlotStride"))?,D(c.num(c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("ceil"),&[D(c.num(v_rawLen_245.get())/c.num(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_CHUNK_LENGTH")?))])?])?)*c.num(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_MAX_CHUNK_LENGTH")?))])?);
store(&v_buf_247,c.new_(c.global("Uint8Array"),&[v_totalLen_246.get()])?);
let _={let obj=v_buf_247.get();let key=D(0.0);c.set(obj,key,D((c.int(c.get(v_events_244.get(),S("length"))?)&c.int(D(255.0)))as f64))?};
store(&v_idx_248,D(1.0));
{'v_loop_253: for elem in c.items(v_events_244.get())?{c.step()?;let v_e0_254=Cell::new(U);
let v_e1_255=Cell::new(U);
let v_e2_256=Cell::new(U);let v_v_257=elem;store(&v_e0_254,c.get(v_v_257,D(0.0))?);store(&v_e1_255,c.get(v_v_257,D(1.0))?);store(&v_e2_256,c.get(v_v_257,D(2.0))?);'v_loop_253_next: {{

let _={let obj=v_buf_247.get();let key=v_idx_248.get();c.set(obj,key,v_e0_254.get())?};
let _={let obj=v_buf_247.get();let key=c.add(v_idx_248.get(),D(1.0));c.set(obj,key,v_e1_255.get())?};
let _={let obj=v_buf_247.get();let key=c.add(v_idx_248.get(),D(2.0));c.set(obj,key,v_e2_256.get())?};
let _={let old=v_idx_248.get();let new=c.add(old,D(3.0));store(&v_idx_248,new);new};
}}}}
let _={let obj=v_buf_247.get();let key=v_idx_248.get();c.set(obj,key,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDataChecksum")?,U,&[c.method(v_buf_247.get(),S("subarray"),&[D(0.0),v_idx_248.get()])?])?)?};
return Ok(v_buf_247.get());
}
Ok(U)
}
// callback @ 1016
fn v_callback_266(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_part_267=Cell::new(U);
store(&v_part_267,arg(args,0));
Ok(c.method(v_part_267.get(),S("trim"),&[])?)
}
// parseGenericKeyAction @ 1003
fn v_parseGenericKeyAction_258(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_259=Cell::new(U);
store(&v_action_259,arg(args,0));
{
let v_body_260=Cell::new(U);
let v_parts_261=Cell::new(U);
let v_mask_262=Cell::new(U);
let v_keyUsage_263=Cell::new(U);
if c.truth(c.method(v_action_259.get(),S("startsWith"),&[S("Key ")])?){{
let v_keyName_264=Cell::new(U);
let v_usage_265=Cell::new(U);
store(&v_keyName_264,c.method(c.method(c.method(v_action_259.get(),S("slice"),&[D(4.0)])?,S("trim"),&[])?,S("toLowerCase"),&[])?);
store(&v_usage_265,c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"KEY_BY_NAME")?,S("get"),&[v_keyName_264.get()])?);
return Ok({if c.truth(B(!c.eq(v_usage_265.get(),U))){c.list(&[D(0.0),v_usage_265.get()])}else{Null}});
}}
store(&v_body_260,{if c.truth(c.method(v_action_259.get(),S("startsWith"),&[S("Keys ")])?){c.method(c.method(v_action_259.get(),S("slice"),&[D(5.0)])?,S("trim"),&[])?}else{{if c.truth(c.method(v_action_259.get(),S("startsWith"),&[S("Combo:")])?){c.method(c.method(v_action_259.get(),S("slice"),&[D(6.0)])?,S("trim"),&[])?}else{Null}}}});
if c.truth(B(!c.truth(v_body_260.get()))){return Ok(Null);}
store(&v_parts_261,c.method(c.method(c.method(v_body_260.get(),S("split"),&[c.pattern("\\+(?!$)","")])?,S("map"),&[c.func(v_callback_266,false,Some(this),&[])])?,S("filter"),&[c.global("Boolean")])?);
if c.truth(B(c.eq(c.get(v_parts_261.get(),S("length"))?,D(0.0)))){return Ok(Null);}
store(&v_mask_262,D(0.0));
store(&v_keyUsage_263,D(0.0));
{'v_loop_268: for elem in c.items(v_parts_261.get())?{c.step()?;let v_part_269=Cell::new(U);store(&v_part_269,elem);'v_loop_268_next: {{
let v_lower_270=Cell::new(U);
store(&v_lower_270,c.method(v_part_269.get(),S("toLowerCase"),&[])?);
if c.truth({let left=B(c.eq(v_lower_270.get(),S("ctrl")));if !c.truth(left){B(c.eq(v_lower_270.get(),S("control")))}else{left}}){let _={let old=v_mask_262.get();let new=D((c.int(old)|c.int(D(1.0)))as f64);store(&v_mask_262,new);new};}else{if c.truth(B(c.eq(v_lower_270.get(),S("shift")))){let _={let old=v_mask_262.get();let new=D((c.int(old)|c.int(D(2.0)))as f64);store(&v_mask_262,new);new};}else{if c.truth(B(c.eq(v_lower_270.get(),S("alt")))){let _={let old=v_mask_262.get();let new=D((c.int(old)|c.int(D(4.0)))as f64);store(&v_mask_262,new);new};}else{if c.truth({let left={let left=B(c.eq(v_lower_270.get(),S("win")));if !c.truth(left){B(c.eq(v_lower_270.get(),S("meta")))}else{left}};if !c.truth(left){B(c.eq(v_lower_270.get(),S("gui")))}else{left}}){let _={let old=v_mask_262.get();let new=D((c.int(old)|c.int(D(8.0)))as f64);store(&v_mask_262,new);new};}else{{
let v_usage_271=Cell::new(U);
store(&v_usage_271,c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"KEY_BY_NAME")?,S("get"),&[v_lower_270.get()])?);
if c.truth({let left=B(c.eq(v_usage_271.get(),U));if !c.truth(left){B(!c.eq(v_keyUsage_263.get(),D(0.0)))}else{left}}){return Ok(Null);}
let _={store(&v_keyUsage_263,v_usage_271.get())};
}}}}}
}}}}
if c.truth({let left=B(c.eq(v_mask_262.get(),D(0.0)));if c.truth(left){B(c.eq(v_keyUsage_263.get(),D(0.0)))}else{left}}){return Ok(Null);}
return Ok(c.list(&[v_mask_262.get(),v_keyUsage_263.get()]));
}
Ok(U)
}
// redragonM719ProEncodeButtonAction @ 1046
fn v_redragonM719ProEncodeButtonAction_272(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_273=Cell::new(U);
store(&v_action_273,arg(args,0));
{
let v_direct_274=Cell::new(U);
let v_consumerCode_275=Cell::new(U);
let v_shortcut_276=Cell::new(U);
store(&v_direct_274,c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"DIRECT_BY_LABEL")?,S("get"),&[v_action_273.get()])?);
if c.truth(v_direct_274.get()){{
let v_b0_277=Cell::new(U);
let v_b1_278=Cell::new(U);
let v_b2_279=Cell::new(U);
let v_v_280=v_direct_274.get();store(&v_b0_277,c.get(v_v_280,D(0.0))?);store(&v_b1_278,c.get(v_v_280,D(1.0))?);store(&v_b2_279,c.get(v_v_280,D(2.0))?);
return Ok(c.obj(&[(S("slotBytes"),c.new_(c.global("Uint8Array"),&[c.list(&[v_b0_277.get(),v_b1_278.get(),v_b2_279.get(),c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDataChecksum")?,U,&[v_direct_274.get()])?])])?)]));
}}
store(&v_consumerCode_275,c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"MULTIMEDIA_BY_LABEL")?,S("get"),&[v_action_273.get()])?);
if c.truth(B(!c.eq(v_consumerCode_275.get(),U))){{
let v_slotTriplet_281=Cell::new(U);
store(&v_slotTriplet_281,c.list(&[D(5.0),D(0.0),D(0.0)]));
return Ok(c.obj(&[(S("slotBytes"),c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_282=Vec::new();v_v_282.extend(c.items(v_slotTriplet_281.get())?);v_v_282.push(c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDataChecksum")?,U,&[v_slotTriplet_281.get()])?);v_v_282})])?),
(S("comboPayload"),c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeMultimediaPayload")?,U,&[v_consumerCode_275.get()])?)]));
}}
store(&v_shortcut_276,{let left=c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"SHORTCUT_BY_LABEL")?,S("get"),&[v_action_273.get()])?;if left.nil(){c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"parseGenericKeyAction")?,U,&[v_action_273.get()])?}else{left}});
if c.truth(v_shortcut_276.get()){{
let v_modifierMask_283=Cell::new(U);
let v_hidKey_284=Cell::new(U);
let v_slotTriplet_285=Cell::new(U);
let v_v_286=v_shortcut_276.get();store(&v_modifierMask_283,c.get(v_v_286,D(0.0))?);store(&v_hidKey_284,c.get(v_v_286,D(1.0))?);
store(&v_slotTriplet_285,c.list(&[D(5.0),D(0.0),D(0.0)]));
return Ok(c.obj(&[(S("slotBytes"),c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_287=Vec::new();v_v_287.extend(c.items(v_slotTriplet_285.get())?);v_v_287.push(c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDataChecksum")?,U,&[v_slotTriplet_285.get()])?);v_v_287})])?),
(S("comboPayload"),c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProEncodeKeyComboPayload")?,U,&[v_modifierMask_283.get(),v_hidKey_284.get()])?)]));
}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Redragon M719RGB-PRO button action: "),v_action_273.get(),S("")])])?);
}
Ok(U)
}
// redragonM719ProDecodeComboPayload @ 1076
fn v_redragonM719ProDecodeComboPayload_288(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_comboBytes_289=Cell::new(U);
store(&v_comboBytes_289,arg(args,0));
{
let v_kind_290=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_comboBytes_289.get(),S("length"))?,D(4.0))<0.0)){return Ok(Null);}
store(&v_kind_290,{let left=c.get(v_comboBytes_289.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth({let left=B(c.eq(v_kind_290.get(),D(130.0)));if !c.truth(left){B(c.eq(v_kind_290.get(),D(131.0)))}else{left}}){{
let v_code_291=Cell::new(U);
store(&v_code_291,D((c.int(D((c.int({let left=c.get(v_comboBytes_289.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64))|c.int(D((c.int(D((c.int({let left=c.get(v_comboBytes_289.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64))<<(c.int(D(8.0))&31))as f64)))as f64));
return Ok({let left=c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"MULTIMEDIA_BY_CODE")?,S("get"),&[v_code_291.get()])?;if left.nil(){c.concat(&[S("Consumer (0x"),c.method(c.method(c.method(v_code_291.get(),S("toString"),&[D(16.0)])?,S("toUpperCase"),&[])?,S("padStart"),&[D(4.0),S("0")])?,S(")")])}else{left}});
}}
if c.truth({let left=B(c.eq(v_kind_290.get(),D(128.0)));if !c.truth(left){B(c.eq(v_kind_290.get(),D(129.0)))}else{left}}){{
let v_modifierMask_292=Cell::new(U);
let v_keyUsage_293=Cell::new(U);
let v_keyName_294=Cell::new(U);
let v_parts_295=Cell::new(U);
store(&v_modifierMask_292,D(0.0));
store(&v_keyUsage_293,D(0.0));
{let v_i_297=Cell::new(U);store(&v_i_297,D(1.0));'v_loop_296: while c.truth(B(c.cmp(c.add(v_i_297.get(),D(2.0)),c.get(v_comboBytes_289.get(),S("length"))?)<0.0)){c.step()?;'v_loop_296_next: {{
let v_evType_298=Cell::new(U);
let v_evCode_299=Cell::new(U);
store(&v_evType_298,{let left=c.get(v_comboBytes_289.get(),v_i_297.get())?;if left.nil(){D(0.0)}else{left}});
store(&v_evCode_299,{let left=c.get(v_comboBytes_289.get(),c.add(v_i_297.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}});
if c.truth(B(c.eq(v_evType_298.get(),D(128.0)))){{

let _={let old=v_modifierMask_292.get();let new=D((c.int(old)|c.int(D((c.int(v_evCode_299.get())&c.int(D(15.0)))as f64)))as f64);store(&v_modifierMask_292,new);new};
}}else{if c.truth(B(c.eq(v_evType_298.get(),D(129.0)))){{

let _={store(&v_keyUsage_293,D((c.int(v_evCode_299.get())&c.int(D(255.0)))as f64))};
}}else{{

break 'v_loop_296;
}}}
}}let _={let old=v_i_297.get();let new=c.add(old,D(3.0));store(&v_i_297,new);new};}}
{'v_loop_300: for elem in c.items(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"SHORTCUT_ACTIONS")?)?{c.step()?;let v_label_301=Cell::new(U);
let v_mask_302=Cell::new(U);
let v_usage_303=Cell::new(U);let v_v_304=elem;store(&v_label_301,c.get(v_v_304,D(0.0))?);store(&v_mask_302,c.get(v_v_304,D(1.0))?);store(&v_usage_303,c.get(v_v_304,D(2.0))?);'v_loop_300_next: {{

if c.truth({let left=B(c.eq(v_mask_302.get(),v_modifierMask_292.get()));if c.truth(left){B(c.eq(v_usage_303.get(),v_keyUsage_293.get()))}else{left}}){return Ok(v_label_301.get());}
}}}}
store(&v_keyName_294,c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"KEY_BY_USAGE")?,S("get"),&[v_keyUsage_293.get()])?);
if c.truth({let left=B(c.eq(v_modifierMask_292.get(),D(0.0)));if c.truth(left){v_keyName_294.get()}else{left}}){{

return Ok(c.concat(&[S("Key "),v_keyName_294.get(),S("")]));
}}
store(&v_parts_295,c.list(&[]));
if c.truth(B(!c.eq(D((c.int(v_modifierMask_292.get())&c.int(D(1.0)))as f64),D(0.0)))){let _=c.method(v_parts_295.get(),S("push"),&[S("Ctrl")])?;}
if c.truth(B(!c.eq(D((c.int(v_modifierMask_292.get())&c.int(D(2.0)))as f64),D(0.0)))){let _=c.method(v_parts_295.get(),S("push"),&[S("Shift")])?;}
if c.truth(B(!c.eq(D((c.int(v_modifierMask_292.get())&c.int(D(4.0)))as f64),D(0.0)))){let _=c.method(v_parts_295.get(),S("push"),&[S("Alt")])?;}
if c.truth(B(!c.eq(D((c.int(v_modifierMask_292.get())&c.int(D(8.0)))as f64),D(0.0)))){let _=c.method(v_parts_295.get(),S("push"),&[S("Win")])?;}
if c.truth(v_keyName_294.get()){let _=c.method(v_parts_295.get(),S("push"),&[v_keyName_294.get()])?;}else{if c.truth(B(!c.eq(v_keyUsage_293.get(),D(0.0)))){let _=c.method(v_parts_295.get(),S("push"),&[c.concat(&[S("0x"),c.method(c.method(c.method(v_keyUsage_293.get(),S("toString"),&[D(16.0)])?,S("toUpperCase"),&[])?,S("padStart"),&[D(2.0),S("0")])?,S("")])])?;}}
if c.truth(B(c.cmp(c.get(v_parts_295.get(),S("length"))?,D(0.0))>0.0)){return Ok(c.concat(&[S("Keys "),c.method(v_parts_295.get(),S("join"),&[S("+")])?,S("")]));}
}}
return Ok(Null);
}
Ok(U)
}
// callback @ 1153
fn v_callback_320(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_321=Cell::new(U);
store(&v_byte_321,arg(args,0));
Ok(c.method(c.method(v_byte_321.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// redragonM719ProDecodeButtonAction @ 1130
fn v_redragonM719ProDecodeButtonAction_305(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slotBytes_306=Cell::new(U);
let v_comboBytes_307=Cell::new(U);
store(&v_slotBytes_306,arg(args,0));
store(&v_comboBytes_307,arg(args,1));
{
let v_b0_308=Cell::new(U);
let v_b1_309=Cell::new(U);
let v_b2_310=Cell::new(U);
let v_hex_311=Cell::new(U);
store(&v_b0_308,D((c.int({let left=c.get(v_slotBytes_306.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64));
store(&v_b1_309,D((c.int({let left=c.get(v_slotBytes_306.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64));
store(&v_b2_310,D((c.int({let left=c.get(v_slotBytes_306.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64));
if c.truth(B(c.eq(v_b0_308.get(),D(5.0)))){{

if c.truth(v_comboBytes_307.get()){{
let v_decoded_312=Cell::new(U);
store(&v_decoded_312,c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM719ProDecodeComboPayload")?,U,&[v_comboBytes_307.get()])?);
if c.truth(v_decoded_312.get()){return Ok(v_decoded_312.get());}
}}
return Ok(S("Multimedia / Key combination"));
}}
if c.truth(B(c.eq(v_b0_308.get(),D(6.0)))){{

return Ok(c.concat(&[S("Macro "),c.add(v_b1_309.get(),D(1.0)),S("")]));
}}
{'v_loop_313: for elem in c.items(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"DIRECT_BUTTON_ACTIONS")?)?{c.step()?;let v_label_314=Cell::new(U);
let v_d0_315=Cell::new(U);
let v_d1_316=Cell::new(U);
let v_d2_317=Cell::new(U);let v_v_318=elem;store(&v_label_314,c.get(v_v_318,D(0.0))?);let v_v_319=c.get(v_v_318,D(1.0))?;store(&v_d0_315,c.get(v_v_319,D(0.0))?);store(&v_d1_316,c.get(v_v_319,D(1.0))?);store(&v_d2_317,c.get(v_v_319,D(2.0))?);'v_loop_313_next: {{

if c.truth({let left={let left=B(c.eq(v_b0_308.get(),v_d0_315.get()));if c.truth(left){B(c.eq(v_b1_309.get(),v_d1_316.get()))}else{left}};if c.truth(left){B(c.eq(v_b2_310.get(),v_d2_317.get()))}else{left}}){return Ok(v_label_314.get());}
}}}}
if c.truth(B(c.eq(v_b0_308.get(),D(4.0)))){{

return Ok(S("Three click"));
}}
store(&v_hex_311,c.method(c.method(c.list(&[v_b0_308.get(),v_b1_309.get(),v_b2_310.get(),D((c.int({let left=c.get(v_slotBytes_306.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64)]),S("map"),&[c.func(v_callback_320,false,Some(this),&[])])?,S("join"),&[S(" ")])?);
return Ok(c.concat(&[S("Custom ("),v_hex_311.get(),S(")")]));
}
Ok(U)
}
// callback @ 153
fn v_callback_323(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_324=Cell::new(U);
let v_v_325=arg(args,0);store(&v_value_324,c.get(v_v_325,D(0.0))?);
Ok(v_value_324.get())
}
// callback @ 546
fn v_callback_327(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_328=Cell::new(U);
store(&v_dpi_328,arg(args,0));
Ok(D(c.num(v_dpi_328.get())*c.num(D(2.0))))
}
// callback @ 546
fn v_callback_329(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_330=Cell::new(U);
store(&v_dpi_330,arg(args,0));
Ok(B(c.cmp(v_dpi_330.get(),D(2600.0))>=0.0))
}
// callback @ 845
fn v_callback_331(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___332=Cell::new(U);
let v_physicalIndex_333=Cell::new(U);
store(&v___332,arg(args,0));
store(&v_physicalIndex_333,arg(args,1));
{
let v_storageSlot_334=Cell::new(U);
store(&v_storageSlot_334,{let left=c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_STORAGE_SLOTS")?,v_physicalIndex_333.get())?;if left.nil(){v_physicalIndex_333.get()}else{left}});
return Ok(c.obj(&[(S("label"),{if c.truth(B(c.cmp(v_physicalIndex_333.get(),D(12.0))<0.0)){c.concat(&[S("Button "),c.add(v_physicalIndex_333.get(),D(1.0)),S("")])}else{{let left=c.get(c.list(&[S("LMB"),S("RMB"),S("MMB"),S("Fire Key")]),D(c.num(v_physicalIndex_333.get())-c.num(D(12.0))))?;if left.nil(){c.concat(&[S("Button "),c.add(v_physicalIndex_333.get(),D(1.0)),S("")])}else{left}}}}),
(S("slot"),v_storageSlot_334.get()),
(S("offset"),c.add(c.get(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_EEPROM")?,S("buttonMatrix"))?,D(c.num(v_storageSlot_334.get())*c.num(D(4.0)))))]));
}
Ok(U)
}
// callback @ 912
fn v_callback_336(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___337=Cell::new(U);
let v_i_338=Cell::new(U);
store(&v___337,arg(args,0));
store(&v_i_338,arg(args,1));
Ok(c.list(&[c.method(c.global("String"),S("fromCharCode"),&[c.add(D(65.0),v_i_338.get())])?,c.add(D(4.0),v_i_338.get())]))
}
// callback @ 913
fn v_callback_339(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___340=Cell::new(U);
let v_i_341=Cell::new(U);
store(&v___340,arg(args,0));
store(&v_i_341,arg(args,1));
Ok(c.list(&[c.call(c.global("String"),U,&[c.add(v_i_341.get(),D(1.0))])?,c.add(D(30.0),v_i_341.get())]))
}
// callback @ 922
fn v_callback_342(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___343=Cell::new(U);
let v_i_344=Cell::new(U);
store(&v___343,arg(args,0));
store(&v_i_344,arg(args,1));
Ok(c.list(&[c.concat(&[S("F"),c.add(v_i_344.get(),D(1.0)),S("")]),c.add(D(58.0),v_i_344.get())]))
}
// callback @ 936
fn v_callback_345(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_346=Cell::new(U);
let v_usage_347=Cell::new(U);
let v_v_348=arg(args,0);store(&v_name_346,c.get(v_v_348,D(0.0))?);store(&v_usage_347,c.get(v_v_348,D(1.0))?);
Ok(c.list(&[c.method(v_name_346.get(),S("toLowerCase"),&[])?,v_usage_347.get()]))
}
// callback @ 937
fn v_callback_349(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_350=Cell::new(U);
let v_usage_351=Cell::new(U);
let v_v_352=arg(args,0);store(&v_name_350,c.get(v_v_352,D(0.0))?);store(&v_usage_351,c.get(v_v_352,D(1.0))?);
Ok(c.list(&[v_usage_351.get(),v_name_350.get()]))
}
// callback @ 940
fn v_callback_353(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_354=Cell::new(U);
let v_code_355=Cell::new(U);
let v_v_356=arg(args,0);store(&v_label_354,c.get(v_v_356,D(0.0))?);store(&v_code_355,c.get(v_v_356,D(1.0))?);
Ok(c.list(&[v_code_355.get(),v_label_354.get()]))
}
// callback @ 941
fn v_callback_357(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_358=Cell::new(U);
let v_mods_359=Cell::new(U);
let v_key_360=Cell::new(U);
let v_v_361=arg(args,0);store(&v_label_358,c.get(v_v_361,D(0.0))?);store(&v_mods_359,c.get(v_v_361,D(1.0))?);store(&v_key_360,c.get(v_v_361,D(2.0))?);
Ok(c.list(&[v_label_358.get(),c.list(&[v_mods_359.get(),v_key_360.get()])]))
}
// callback @ 943
fn v_callback_363(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_364=Cell::new(U);
let v_v_365=arg(args,0);store(&v_label_364,c.get(v_v_365,D(0.0))?);
Ok(v_label_364.get())
}
// callback @ 944
fn v_callback_366(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_367=Cell::new(U);
let v_v_368=arg(args,0);store(&v_label_367,c.get(v_v_368,D(0.0))?);
Ok(v_label_367.get())
}
// callback @ 945
fn v_callback_369(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_370=Cell::new(U);
let v_v_371=arg(args,0);store(&v_label_370,c.get(v_v_371,D(0.0))?);
Ok(v_label_370.get())
}
// callback @ 946
fn v_callback_372(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_373=Cell::new(U);
let v_v_374=arg(args,0);store(&v_name_373,c.get(v_v_374,D(0.0))?);
Ok(c.concat(&[S("Key "),v_name_373.get(),S("")]))
}
