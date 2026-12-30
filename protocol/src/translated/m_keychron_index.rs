// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// keychron/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_keychron_index","keychronPacket",c.func(v_keychronPacket_1,false,None,&[]));
c.define("m_keychron_index","keychronDecodePolling",c.func(v_keychronDecodePolling_4,false,None,&[]));
c.define("m_keychron_index","keychronDecodeFirmware",c.func(v_keychronDecodeFirmware_17,false,None,&[]));
c.define("m_keychron_index","keychronDecodeBattery",c.func(v_keychronDecodeBattery_23,false,None,&[]));
c.define("m_keychron_index","keychronDecodeSleepTimeout",c.func(v_keychronDecodeSleepTimeout_28,false,None,&[]));
c.define("m_keychron_index","keychronEncodeSleepTimeout",c.func(v_keychronEncodeSleepTimeout_30,false,None,&[]));
c.define("m_keychron_index","keychronDecodeLayerCount",c.func(v_keychronDecodeLayerCount_32,false,None,&[]));
c.define("m_keychron_index","keychronDecodeCurrentLayer",c.func(v_keychronDecodeCurrentLayer_34,false,None,&[]));
c.define("m_keychron_index","keychronEncodeSetLayer",c.func(v_keychronEncodeSetLayer_37,false,None,&[]));
c.define("m_keychron_index","keychronOrientationIndex",c.func(v_keychronOrientationIndex_39,false,None,&[]));
c.define("m_keychron_index","keychronOrientationDegrees",c.func(v_keychronOrientationDegrees_41,false,None,&[]));
c.define("m_keychron_index","keychronOrientationLabel",c.func(v_keychronOrientationLabel_43,false,None,&[]));
c.define("m_keychron_index","keychronDecodeOrientationIndex",c.func(v_keychronDecodeOrientationIndex_45,false,None,&[]));
c.define("m_keychron_index","keychronEncodeSetOrientation",c.func(v_keychronEncodeSetOrientation_47,false,None,&[]));
c.define("m_keychron_index","keychronEncodeGetLayerOrientation",c.func(v_keychronEncodeGetLayerOrientation_49,false,None,&[]));
c.define("m_keychron_index","keychronEncodeSetLayerOrientation",c.func(v_keychronEncodeSetLayerOrientation_51,false,None,&[]));
c.define("m_keychron_index","keychronUserLayerToVia",c.func(v_keychronUserLayerToVia_54,false,None,&[]));
c.define("m_keychron_index","keychronLayerDisplayIndex",c.func(v_keychronLayerDisplayIndex_56,false,None,&[]));
c.define("m_keychron_index","keychronLayerLabel",c.func(v_keychronLayerLabel_58,false,None,&[]));
c.define("m_keychron_index","keychronActionForKeycode",c.func(v_keychronActionForKeycode_60,false,None,&[]));
c.define("m_keychron_index","keychronKeycodeForAction",c.func(v_keychronKeycodeForAction_62,false,None,&[]));
c.define("m_keychron_index","keychronMappedControl",c.func(v_keychronMappedControl_64,false,None,&[]));
c.define("m_keychron_index","keychronLayerKeymapFromCodes",c.func(v_keychronLayerKeymapFromCodes_66,false,None,&[]));
c.define("m_keychron_index","keychronEncodeGetBuffer",c.func(v_keychronEncodeGetBuffer_76,false,None,&[]));
c.define("m_keychron_index","keychronDecodeKeymapBuffer",c.func(v_keychronDecodeKeymapBuffer_79,false,None,&[]));
c.define("m_keychron_index","keychronEncodeGetKeycode",c.func(v_keychronEncodeGetKeycode_86,false,None,&[]));
c.define("m_keychron_index","keychronEncodeSetKeycode",c.func(v_keychronEncodeSetKeycode_89,false,None,&[]));
c.define("m_keychron_index","keychronEncodeGetEncoder",c.func(v_keychronEncodeGetEncoder_93,false,None,&[]));
c.define("m_keychron_index","keychronEncodeSetEncoder",c.func(v_keychronEncodeSetEncoder_96,false,None,&[]));
c.define("m_keychron_index","keychronDecodeKeycodeReply",c.func(v_keychronDecodeKeycodeReply_100,false,None,&[]));
c.define("m_keychron_index","KEYCHRON_VENDOR_ID",D(13364.0));
c.define("m_keychron_index","KEYCHRON_RAW_USAGE_PAGE",D(65376.0));
c.define("m_keychron_index","KEYCHRON_RAW_USAGE",D(97.0));
c.define("m_keychron_index","KEYCHRON_REPORT_ID",D(0.0));
c.define("m_keychron_index","KEYCHRON_PACKET_LENGTH",D(32.0));
c.define("m_keychron_index","KEYCHRON_M6_PRODUCT_ID",D(53344.0));
c.define("m_keychron_index","KEYCHRON_M6_RECEIVER_PRODUCT_ID",D(53289.0));
c.define("m_keychron_index","KEYCHRON_M6_USAGE_PAGE",D(65473.0));
c.define("m_keychron_index","KEYCHRON_M6_USAGE",D(1.0));
c.define("m_keychron_index","KEYCHRON_M6_COMMAND_REPORT_ID",D(179.0));
c.define("m_keychron_index","KEYCHRON_M6_COMMAND_RESPONSE_REPORT_ID",D(180.0));
c.define("m_keychron_index","KEYCHRON_M6_SETTINGS_REPORT_ID",D(181.0));
c.define("m_keychron_index","KEYCHRON_M6_SETTINGS_RESPONSE_REPORT_ID",D(182.0));
c.define("m_keychron_index","KEYCHRON_M6_STATUS_COMMAND",D(6.0));
c.define("m_keychron_index","KEYCHRON_M6_STATUS_PACKET_LENGTH",D(63.0));
c.define("m_keychron_index","KEYCHRON_1K_USAGE_PAGE",D(140.0));
c.define("m_keychron_index","KEYCHRON_1K_USAGE",D(1.0));
c.define("m_keychron_index","KEYCHRON_1K_REPORT_ID",D(81.0));
c.define("m_keychron_index","KEYCHRON_1K_BUTTON_REPORT_ID",D(82.0));
c.define("m_keychron_index","KEYCHRON_LAUNCHER_MICE",c.literal("[{\"productId\":53299,\"name\":\"Keychron M3\",\"dpi\":[100,26000],\"maxPollingHz\":1000,\"lod\":[[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[7,\"swichLight\"],[13,\"downScroll\"],[14,\"upScroll\"]],\"light\":[1,2,3,4,5,6]},{\"productId\":53301,\"name\":\"Keychron M1\",\"dpi\":[100,26000],\"maxPollingHz\":1000,\"lod\":[[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[5,\"forward\"],[6,\"backward\"],[13,\"downScroll\"],[14,\"upScroll\"]],\"light\":[1,2,3,4,5,6]},{\"productId\":53302,\"name\":\"Keychron M3 Mini\",\"dpi\":[100,26000],\"maxPollingHz\":1000,\"lod\":[[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[13,\"downScroll\"],[14,\"upScroll\"]]},{\"productId\":53307,\"name\":\"Keychron M2\",\"dpi\":[100,26000],\"maxPollingHz\":1000,\"lod\":[[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[13,\"downScroll\"],[14,\"upScroll\"]]},{\"productId\":53309,\"name\":\"Keychron M2 Mini\",\"dpi\":[100,26000],\"maxPollingHz\":1000,\"lod\":[[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[13,\"downScroll\"],[14,\"upScroll\"]]},{\"productId\":53311,\"name\":\"Keychron M6\",\"dpi\":[100,26000],\"maxPollingHz\":1000,\"lod\":[[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[8,\"leftTilt\"],[9,\"rightTilt\"],[10,\"rightScroll\"],[11,\"leftScroll\"],[13,\"downScroll\"],[14,\"upScroll\"]]},{\"productId\":53315,\"name\":\"Keychron M4\",\"dpi\":[100,26000],\"maxPollingHz\":1000,\"lod\":[[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"right\"],[2,\"middle\"],[3,\"backward\"],[4,\"forward\"],[7,\"upScroll\"],[8,\"downScroll\"]]},{\"productId\":53316,\"name\":\"Keychron M7\",\"dpi\":[100,26000],\"maxPollingHz\":1000,\"lod\":[[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[7,\"pageDown\"],[13,\"downScroll\"],[14,\"upScroll\"]]},{\"productId\":53320,\"name\":\"Keychron M5 8K\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[8,\"downScroll\"],[9,\"upScroll\"],[10,\"rightScroll\"],[11,\"leftScroll\"]]},{\"productId\":53321,\"name\":\"Keychron M6 8K\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[8,\"rightTilt\"],[9,\"leftTilt\"],[10,\"rightScroll\"],[11,\"leftScroll\"],[13,\"downScroll\"],[14,\"upScroll\"]]},{\"productId\":53322,\"name\":\"Keychron M3 KM\",\"dpi\":[50,26000],\"maxPollingHz\":1000,\"lod\":[[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[5,\"swichLight\"],[6,\"upScroll\"],[7,\"downScroll\"]],\"light\":[1,2,3,4,5,6]},{\"productId\":53324,\"name\":\"Keychron M3 Combo\",\"dpi\":[50,12000],\"maxPollingHz\":1000,\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[5,\"pageDown\"],[6,\"upScroll\"],[7,\"downScroll\"]],\"noSensorOptions\":true},{\"productId\":53325,\"name\":\"Keychron M2 Mini Combo\",\"dpi\":[50,26000],\"maxPollingHz\":1000,\"lod\":[[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[6,\"upScroll\"],[7,\"downScroll\"]]},{\"productId\":53326,\"name\":\"Keychron M3 Combo\",\"dpi\":[50,12000],\"maxPollingHz\":1000,\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[5,\"pageDown\"],[6,\"upScroll\"],[7,\"downScroll\"]],\"noSensorOptions\":true},{\"productId\":53327,\"name\":\"Keychron M3 Mini\",\"dpi\":[50,12000],\"maxPollingHz\":1000,\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[6,\"upScroll\"],[7,\"downScroll\"]],\"noSensorOptions\":true},{\"productId\":53328,\"name\":\"Keychron M3 8K\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[7,\"pageDown\"],[13,\"downScroll\"],[14,\"upScroll\"]]},{\"productId\":53329,\"name\":\"Keychron M3 Mini 8K\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[13,\"downScroll\"],[14,\"upScroll\"]]},{\"productId\":53330,\"name\":\"Keychron M2 8K\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[13,\"downScroll\"],[14,\"upScroll\"]]},{\"productId\":53331,\"name\":\"Keychron M4 8K\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[7,\"upScroll\"],[8,\"downScroll\"]]},{\"productId\":53332,\"name\":\"Keychron M1 8K\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[5,\"pageUp\"],[6,\"pageDown\"],[13,\"upScroll\"],[14,\"downScroll\"]]},{\"productId\":53333,\"name\":\"Keychron M2 Mini 8K\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[13,\"downScroll\"],[14,\"upScroll\"]]},{\"productId\":53334,\"name\":\"Keychron M7 8K\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[7,\"pageDown\"],[13,\"downScroll\"],[14,\"upScroll\"]]},{\"productId\":53336,\"name\":\"Keychron BM22\",\"dpi\":[100,2400],\"maxPollingHz\":1000,\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[5,\"dpiLoop\"],[6,\"upScroll\"],[7,\"downScroll\"]],\"noSensorOptions\":true},{\"productId\":53337,\"name\":\"Keychron M1\",\"dpi\":[100,26000],\"maxPollingHz\":1000,\"lod\":[[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[5,\"forward\"],[6,\"backward\"],[13,\"downScroll\"],[14,\"upScroll\"]],\"light\":[1,2,3,4,5,6]},{\"productId\":53344,\"name\":\"Keychron M6\",\"dpi\":[100,26000],\"maxPollingHz\":1000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[8,\"rightTilt\"],[9,\"leftTilt\"],[10,\"rightScroll\"],[11,\"leftScroll\"],[13,\"downScroll\"],[14,\"upScroll\"]]},{\"productId\":53345,\"name\":\"Keychron BM24\",\"dpi\":[100,2400],\"maxPollingHz\":1000,\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[5,\"dpiLoop\"],[6,\"upScroll\"],[7,\"downScroll\"]],\"noSensorOptions\":true},{\"productId\":53346,\"name\":\"Keychron BM25\",\"dpi\":[100,2400],\"maxPollingHz\":1000,\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[5,\"dpiLoop\"],[6,\"upScroll\"],[7,\"downScroll\"]],\"noSensorOptions\":true},{\"productId\":53347,\"name\":\"Keychron BM26\",\"dpi\":[100,2400],\"maxPollingHz\":1000,\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[6,\"upScroll\"],[7,\"downScroll\"]],\"noSensorOptions\":true},{\"productId\":53348,\"name\":\"Keychron M6\",\"dpi\":[50,12000],\"maxPollingHz\":1000,\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[8,\"rightTilt\"],[9,\"leftTilt\"],[10,\"rightScroll\"],[11,\"leftScroll\"],[13,\"downScroll\"],[14,\"upScroll\"]],\"noSensorOptions\":true},{\"productId\":53351,\"name\":\"Keychron M6 SE\",\"dpi\":[50,12000],\"maxPollingHz\":1000,\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[8,\"rightTilt\"],[9,\"leftTilt\"],[10,\"rightScroll\"],[11,\"leftScroll\"],[13,\"downScroll\"],[14,\"upScroll\"]],\"noSensorOptions\":true},{\"productId\":53352,\"name\":\"Keychron M5\",\"dpi\":[50,12000],\"maxPollingHz\":1000,\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[10,\"rightScroll\"],[11,\"leftScroll\"],[13,\"upScroll\"],[14,\"downScroll\"]],\"noSensorOptions\":true},{\"productId\":53353,\"name\":\"Keychron M7\",\"dpi\":[50,12000],\"maxPollingHz\":1000,\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[7,\"pageDown\"],[13,\"upScroll\"],[14,\"downScroll\"]],\"noSensorOptions\":true},{\"productId\":53355,\"name\":\"Keychron LM7\",\"dpi\":[50,26000],\"maxPollingHz\":8000,\"lod\":[[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[7,\"upScroll\"],[8,\"downScroll\"]]},{\"productId\":53356,\"name\":\"Keychron LM7 Ultra\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[7,\"upScroll\"],[8,\"downScroll\"]]},{\"productId\":53357,\"name\":\"Keychron G4\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[13,\"downScroll\"],[14,\"upScroll\"]]},{\"productId\":53358,\"name\":\"Keychron G3\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[7,\"upScroll\"],[8,\"downScroll\"]]},{\"productId\":53359,\"name\":\"Keychron G5\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[7,\"upScroll\"],[8,\"downScroll\"]]},{\"productId\":53360,\"name\":\"Keychron BM27\",\"dpi\":[100,2400],\"maxPollingHz\":1000,\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[7,\"dpiLoop\"],[13,\"upScroll\"],[14,\"downScroll\"]],\"noSensorOptions\":true},{\"productId\":53363,\"name\":\"Keychron M5 SE\",\"dpi\":[100,2400],\"maxPollingHz\":1000,\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[7,\"dpiLoop\"],[13,\"upScroll\"],[14,\"downScroll\"]],\"noSensorOptions\":true},{\"productId\":53364,\"name\":\"Keychron G3 HE\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[7,\"upScroll\"],[8,\"downScroll\"]]},{\"productId\":53365,\"name\":\"Keychron M8\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[7,\"upScroll\"],[8,\"downScroll\"]]},{\"productId\":53366,\"name\":\"Keychron M3 V2\",\"dpi\":[50,26000],\"maxPollingHz\":8000,\"lod\":[[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[5,\"upScroll\"],[6,\"downScroll\"]],\"light\":[1,2,3]},{\"productId\":53369,\"name\":\"Keychron BM28\",\"dpi\":[100,2400],\"maxPollingHz\":1000,\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[7,\"dpiLoop\"],[13,\"upScroll\"],[14,\"downScroll\"]],\"noSensorOptions\":true},{\"productId\":53376,\"name\":\"Keychron G4 HE\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[7,\"upScroll\"],[8,\"downScroll\"]]},{\"productId\":53378,\"name\":\"Keychron BM28 8K\",\"dpi\":[50,6000],\"maxPollingHz\":8000,\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[5,\"dpiLoop\"],[10,\"rightScroll\"],[11,\"leftScroll\"],[13,\"upScroll\"],[14,\"downScroll\"]],\"noSensorOptions\":true},{\"productId\":53379,\"name\":\"Keychron G3 HE\",\"dpi\":[50,40000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"lodLevels\":[[2,0.9],[3,1.2],[4,1.4],[5,1.6]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[7,\"upScroll\"],[8,\"downScroll\"]]},{\"productId\":53380,\"name\":\"Keychron T1 HE\",\"dpi\":[100,2400],\"maxPollingHz\":1000,\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[7,\"dpiLoop\"],[13,\"upScroll\"],[14,\"downScroll\"]],\"noSensorOptions\":true},{\"productId\":53382,\"name\":\"Keychron G6 HE 8K\",\"dpi\":[50,40000],\"maxPollingHz\":8000,\"lodLevels\":[[1,0.7],[2,0.8],[3,0.9],[4,1],[5,1.1],[6,1.2],[7,1.3],[8,1.4],[9,1.5],[10,1.6],[11,1.7]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[13,\"upScroll\"],[14,\"downScroll\"]]},{\"productId\":53383,\"name\":\"Keychron G5 HE\",\"dpi\":[50,40000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[7,\"upScroll\"],[8,\"downScroll\"]]},{\"productId\":53386,\"name\":\"Keychron M6 HE 8K\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[8,\"rightTilt\"],[9,\"leftTilt\"],[10,\"rightScroll\"],[11,\"leftScroll\"],[13,\"downScroll\"],[14,\"upScroll\"]]},{\"productId\":53388,\"name\":\"Keychron G10 HE\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[7,\"upScroll\"],[8,\"downScroll\"]]},{\"productId\":53393,\"name\":\"Keychron M8 HE\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[7,\"upScroll\"],[8,\"downScroll\"]]},{\"productId\":53394,\"name\":\"Keychron G9 HE 8K\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[7,\"upScroll\"],[8,\"downScroll\"]]},{\"productId\":53405,\"name\":\"Keychron G6 HE 8K\",\"dpi\":[50,40000],\"maxPollingHz\":8000,\"lodLevels\":[[1,0.7],[2,0.8],[3,0.9],[4,1],[5,1.1],[6,1.2],[7,1.3],[8,1.4],[9,1.5],[10,1.6],[11,1.7]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[13,\"upScroll\"],[14,\"downScroll\"]]},{\"productId\":53410,\"name\":\"Keychron G6 HE 8K\",\"dpi\":[50,40000],\"maxPollingHz\":8000,\"lodLevels\":[[1,0.7],[2,0.8],[3,0.9],[4,1],[5,1.1],[6,1.2],[7,1.3],[8,1.4],[9,1.5],[10,1.6],[11,1.7]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"forward\"],[4,\"backward\"],[13,\"upScroll\"],[14,\"downScroll\"]]},{\"productId\":53411,\"name\":\"Keychron G3 HE\",\"dpi\":[50,40000],\"maxPollingHz\":8000,\"lodLevels\":[[1,0.7],[2,0.8],[3,0.9],[4,1],[5,1.1],[6,1.2],[7,1.3],[8,1.4],[9,1.5],[10,1.6],[11,1.7]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[7,\"upScroll\"],[8,\"downScroll\"]]},{\"productId\":53381,\"name\":\"JamesDonkey RSR7 Ultra+\",\"dpi\":[50,30000],\"maxPollingHz\":8000,\"lod\":[[3,0.7],[1,1],[2,2]],\"buttons\":[[0,\"left\"],[1,\"middle\"],[2,\"right\"],[3,\"backward\"],[4,\"forward\"],[7,\"upScroll\"],[8,\"downScroll\"]]}]")?);
c.define("m_keychron_index","KEYCHRON_RECEIVERS",c.new_(c.global("Map"),&[c.literal("[[53284,\"CANDYSIGN Link\"],[53286,\"Keychron Link-KM\"],[53287,\"Keychron Receiver\"],[53288,\"Keychron Ultra-Link 8K\"],[53289,\"Keychron Link-KM Type C\"],[53296,\"Keychron Link Type A\"],[53297,\"Keychron Link Type C\"],[53338,\"Keychron TurboLink 8K\"]]")?])?);
c.define("m_keychron_index","KEYCHRON_4K_USAGE_PAGE",D(65290.0));
c.define("m_keychron_index","KEYCHRON_4K_USAGE",D(1.0));
c.define("m_keychron_index","KEYCHRON_4K_MICE",c.literal("[{\"productId\":53312,\"modelId\":1569,\"name\":\"Keychron M4 4K\"},{\"productId\":53318,\"modelId\":1572,\"name\":\"Keychron M6 4K\"},{\"productId\":53308,\"modelId\":1952,\"name\":\"Keychron M3 4K\"},{\"productId\":53303,\"modelId\":1568,\"name\":\"Keychron M3 Mini 4K\"},{\"productId\":53313,\"modelId\":1570,\"name\":\"Keychron M3 Mini 4K\"},{\"productId\":53317,\"modelId\":1571,\"name\":\"Keychron M2 4K\"}]")?);
c.define("m_keychron_index","KEYCHRON_8K_NORDIC_MICE",c.list(&[c.obj(&[(S("productId"),D(53367.0)),
(S("name"),S("Keychron G3 Air"))]),c.obj(&[(S("productId"),D(10241.0)),
(S("name"),S("Keychron LM7 Air"))])]));
c.define("m_keychron_index","KEYCHRON_8K_NORDIC_RECEIVER_PRODUCT_IDS",c.list(&[D(53339.0),D(53368.0)]));
c.define("m_keychron_index","KEYCHRON_8K_NORDIC_PRODUCT_IDS",c.list(&{let mut v_v_102=Vec::new();v_v_102.extend(c.items(c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_8K_NORDIC_MICE")?,S("map"),&[c.func(v_callback_103,false,Some(this),&[])])?)?);v_v_102.extend(c.items(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_8K_NORDIC_RECEIVER_PRODUCT_IDS")?)?);v_v_102}));
c.define("m_keychron_index","LEMOKEY_VENDOR_ID",D(13869.0));
c.define("m_keychron_index","KEYCHRON_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1088.0),c.obj(&[(S("name"),S("Nape Pro"))])]),c.list(&[D(53286.0),c.obj(&[(S("name"),S("Keychron Link-KM")),
(S("receiver"),B(true))])]),c.list(&[D(53289.0),c.obj(&[(S("name"),S("Keychron Link-KM Type C")),
(S("receiver"),B(true))])])])])?);
c.define("m_keychron_index","KEYCHRON_NAPE_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1088.0),c.obj(&[(S("name"),S("Nape Pro"))])]),c.list(&[D(53286.0),c.obj(&[(S("name"),S("Keychron Link-KM")),
(S("receiver"),B(true))])]),c.list(&[D(53289.0),c.obj(&[(S("name"),S("Keychron Link-KM Type C")),
(S("receiver"),B(true))])])])])?);
c.define("m_keychron_index","KEYCHRON_COMMAND",c.obj(&[(S("firmwareVersion"),D(161.0)),
(S("getCurrentLayer"),D(163.0)),
(S("miscGroup"),D(167.0))]));
c.define("m_keychron_index","KEYCHRON_VIA_COMMAND",c.obj(&[(S("getKeycode"),D(4.0)),
(S("setKeycode"),D(5.0)),
(S("getLayerCount"),D(17.0)),
(S("getBuffer"),D(18.0)),
(S("getEncoder"),D(20.0)),
(S("setEncoder"),D(21.0))]));
c.define("m_keychron_index","KEYCHRON_NAPE_COMMAND",c.obj(&[(S("getOrientation"),D(32.0)),
(S("getDpiStage"),D(33.0)),
(S("setDpiStage"),D(34.0)),
(S("setDpiValue"),D(35.0)),
(S("getDpiValue"),D(36.0)),
(S("setLayer"),D(45.0)),
(S("getBattery"),D(49.0)),
(S("setOrientation"),D(52.0)),
(S("getCustomDpi"),D(54.0)),
(S("setCustomDpi"),D(55.0)),
(S("getLayerOrientation"),D(56.0)),
(S("setLayerOrientation"),D(57.0))]));
c.define("m_keychron_index","KEYCHRON_NAPE_ORIENTATION_STEPS",D(8.0));
c.define("m_keychron_index","KEYCHRON_NAPE_ORIENTATION_STEP_DEGREES",D(45.0));
c.define("m_keychron_index","KEYCHRON_NAPE_LAYER_COUNT",D(8.0));
c.define("m_keychron_index","KEYCHRON_MISC_COMMAND",c.obj(&[(S("getSleep"),D(11.0)),
(S("setSleep"),D(12.0)),
(S("getPolling"),D(13.0)),
(S("setPolling"),D(14.0))]));
c.define("m_keychron_index","KEYCHRON_POLLING_TABLE",c.list(&[D(8000.0),D(4000.0),D(2000.0),D(1000.0),D(500.0),D(250.0),D(125.0)]));
c.define("m_keychron_index","KEYCHRON_NAPE_DPI_MIN",D(50.0));
c.define("m_keychron_index","KEYCHRON_NAPE_DPI_MAX",D(4000.0));
c.define("m_keychron_index","KEYCHRON_NAPE_DPI_STEP",D(50.0));
c.define("m_keychron_index","KEYCHRON_NAPE_SLEEP_MIN_SECONDS",D(60.0));
c.define("m_keychron_index","KEYCHRON_NAPE_SLEEP_MAX_SECONDS",c.add(c.add(D(c.num(D(12.0))*c.num(D(3600.0))),D(c.num(D(59.0))*c.num(D(60.0)))),D(59.0)));
c.define("m_keychron_index","KEYCHRON_NAPE_SLEEP_OPTIONS",c.list(&[D(60.0),D(120.0),D(300.0),D(600.0),D(1800.0),D(3600.0),D(7200.0),D(18000.0),D(43200.0)]));
c.define("m_keychron_index","KEYCHRON_NAPE_ORIENTATION_OPTIONS",c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_ORIENTATION_STEPS")?)]),c.func(v_callback_105,false,Some(this),&[])])?);
c.define("m_keychron_index","KEYCHRON_NAPE_KEYMAP_COLUMNS",D(7.0));
c.define("m_keychron_index","KEYCHRON_NAPE_KEYMAP_BUFFER_SIZE",D(c.num(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYMAP_COLUMNS")?)*c.num(D(2.0))));
c.define("m_keychron_index","KEYCHRON_NAPE_KEY_CONTROLS",c.list(&[c.obj(&[(S("col"),D(0.0)),
(S("name"),S("03"))]),c.obj(&[(S("col"),D(1.0)),
(S("name"),S("04"))]),c.obj(&[(S("col"),D(2.0)),
(S("name"),S("01"))]),c.obj(&[(S("col"),D(3.0)),
(S("name"),S("02"))]),c.obj(&[(S("col"),D(4.0)),
(S("name"),S("M1"))]),c.obj(&[(S("col"),D(5.0)),
(S("name"),S("M2"))])]));
c.define("m_keychron_index","KEYCHRON_NAPE_ENCODER_ID",D(0.0));
c.define("m_keychron_index","KEYCHRON_NAPE_ENCODER_CCW",D(0.0));
c.define("m_keychron_index","KEYCHRON_NAPE_ENCODER_CW",D(1.0));
c.define("m_keychron_index","KEYCHRON_QK_USER",D(32256.0));
c.define("m_keychron_index","KEYCHRON_QK_MOMENTARY",D(21024.0));
c.define("m_keychron_index","KEYCHRON_NAPE_KEYCODE",c.obj(&[(S("no"),D(0.0)),
(S("mute"),D(168.0)),
(S("volumeUp"),D(169.0)),
(S("volumeDown"),D(170.0)),
(S("leftClick"),D(209.0)),
(S("rightClick"),D(210.0)),
(S("middleClick"),D(211.0)),
(S("backward"),D(212.0)),
(S("forward"),D(213.0)),
(S("scrollUp"),D(217.0)),
(S("scrollDown"),D(218.0)),
(S("scrollLeft"),D(219.0)),
(S("scrollRight"),D(220.0)),
(S("dpiNext"),c.add(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_QK_USER")?,D(37.0))),
(S("dpiPrev"),c.add(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_QK_USER")?,D(38.0))),
(S("pollingPrev"),c.add(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_QK_USER")?,D(39.0))),
(S("pollingNext"),c.add(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_QK_USER")?,D(40.0))),
(S("orientationCycle"),c.add(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_QK_USER")?,D(43.0))),
(S("dpiCycle"),c.add(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_QK_USER")?,D(44.0))),
(S("pollingCycle"),c.add(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_QK_USER")?,D(45.0))),
(S("doubleClick"),c.add(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_QK_USER")?,D(46.0))),
(S("customDpi"),c.add(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_QK_USER")?,D(47.0))),
(S("gestureMode"),c.add(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_QK_MOMENTARY")?,D(9.0))),
(S("scrollMode"),c.add(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_QK_MOMENTARY")?,D(10.0)))]));
c.define("m_keychron_index","KEYCHRON_NAPE_BUTTON_ACTIONS",c.literal("[\"Disabled\",\"Left click\",\"Right click\",\"Middle click\",\"Back\",\"Forward\",\"Double left click\",\"Scroll up\",\"Scroll down\",\"Scroll left\",\"Scroll right\",\"Volume up\",\"Volume down\",\"Mute\",\"Scroll mode\",\"Gesture mode\",\"DPI cycle\",\"DPI up\",\"DPI down\",\"Polling cycle\",\"Polling up\",\"Polling down\",\"Cycle orientation\"]")?);
c.define("m_keychron_index","KEYCHRON_NAPE_BUTTON_KEYCODES",c.obj(&[(S("Disabled"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("no"))?),
(S("Left click"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("leftClick"))?),
(S("Right click"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("rightClick"))?),
(S("Middle click"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("middleClick"))?),
(S("Back"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("backward"))?),
(S("Forward"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("forward"))?),
(S("Double left click"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("doubleClick"))?),
(S("Scroll up"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("scrollUp"))?),
(S("Scroll down"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("scrollDown"))?),
(S("Scroll left"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("scrollLeft"))?),
(S("Scroll right"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("scrollRight"))?),
(S("Volume up"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("volumeUp"))?),
(S("Volume down"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("volumeDown"))?),
(S("Mute"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("mute"))?),
(S("Scroll mode"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("scrollMode"))?),
(S("Gesture mode"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("gestureMode"))?),
(S("DPI cycle"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("dpiCycle"))?),
(S("DPI up"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("dpiNext"))?),
(S("DPI down"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("dpiPrev"))?),
(S("Polling cycle"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("pollingCycle"))?),
(S("Polling up"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("pollingNext"))?),
(S("Polling down"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("pollingPrev"))?),
(S("Cycle orientation"),c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYCODE")?,S("orientationCycle"))?)]));
c.define("m_keychron_index","KEYCHRON_NAPE_BUTTON_ACTION_BY_KEYCODE",c.new_(c.global("Map"),&[c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_BUTTON_KEYCODES")?])?,S("map"),&[c.func(v_callback_108,false,Some(this),&[])])?])?);
Ok(U)
}
// keychronPacket @ 198
fn v_keychronPacket_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_2=Cell::new(U);
store(&v_command_2,arg(args,0));
{
let v_packet_3=Cell::new(U);
store(&v_packet_3,c.new_(c.global("Uint8Array"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_PACKET_LENGTH")?])?);
let _=c.method(v_packet_3.get(),S("set"),&[c.method(v_command_2.get(),S("slice"),&[D(0.0),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_PACKET_LENGTH")?])?])?;
return Ok(v_packet_3.get());
}
Ok(U)
}
// callback @ 204
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_10=Cell::new(U);
store(&v_byte_10,arg(args,0));
Ok(B(c.eq(v_byte_10.get(),D(0.0))))
}
// callback @ 207
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_12=Cell::new(U);
let v_b_13=Cell::new(U);
store(&v_a_12,arg(args,0));
store(&v_b_13,arg(args,1));
Ok(D(c.num(v_a_12.get())-c.num(v_b_13.get())))
}
// callback @ 207
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mask_6=caps[0];
let v___15=Cell::new(U);
let v_index_16=Cell::new(U);
store(&v___15,arg(args,0));
store(&v_index_16,arg(args,1));
Ok(B(c.eq(D((c.int(D((c.int(c.val(v_mask_6))>>(c.int(v_index_16.get())&31))as f64))&c.int(D(1.0)))as f64),D(1.0))))
}
// keychronDecodePolling @ 203
fn v_keychronDecodePolling_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_5=Cell::new(U);
store(&v_response_5,arg(args,0));
{
let v_mask_6=c.slot(U);
let v_supported_7=Cell::new(U);
let v_rateHz_8=Cell::new(U);
if c.truth(c.method(c.method(v_response_5.get(),S("slice"),&[D(2.0)])?,S("every"),&[c.func(v_callback_9,false,Some(this),&[])])?){return Ok(c.obj(&[(S("rateHz"),D(1000.0)),
(S("supported"),c.list(&[D(125.0),D(500.0),D(1000.0)]))]));}
c.assign(v_mask_6,{let left=c.get(v_response_5.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_supported_7,c.method(c.method(c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_POLLING_TABLE")?,S("filter"),&[c.func(v_callback_14,false,Some(this),&[v_mask_6])])?,S("slice"),&[])?,S("sort"),&[c.func(v_callback_11,false,Some(this),&[])])?);
store(&v_rateHz_8,{let left=c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_POLLING_TABLE")?,c.method(c.global("Math"),S("min"),&[{let left=c.get(v_response_5.get(),D(6.0))?;if left.nil(){D(3.0)}else{left}},D(c.num(c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_POLLING_TABLE")?,S("length"))?)-c.num(D(1.0)))])?)?;if left.nil(){D(1000.0)}else{left}});
return Ok(c.obj(&[(S("rateHz"),v_rateHz_8.get()),
(S("supported"),{if c.truth(c.get(v_supported_7.get(),S("length"))?){v_supported_7.get()}else{c.list(&[v_rateHz_8.get()])}})]));
}
Ok(U)
}
// keychronDecodeFirmware @ 211
fn v_keychronDecodeFirmware_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_18=Cell::new(U);
store(&v_response_18,arg(args,0));
{
let v_end_19=Cell::new(U);
let v_bytes_20=Cell::new(U);
let v_text_21=Cell::new(U);
store(&v_end_19,c.method(v_response_18.get(),S("indexOf"),&[D(0.0),D(1.0)])?);
store(&v_bytes_20,c.method(v_response_18.get(),S("slice"),&[D(1.0),{if c.truth(B(c.cmp(v_end_19.get(),D(0.0))<0.0)){U}else{v_end_19.get()}}])?);
if c.truth(B(!c.truth(c.get(v_bytes_20.get(),S("length"))?))){return Ok(Null);}
store(&v_text_21,c.method(c.global("String"),S("fromCharCode"),&{let mut v_v_22=Vec::new();v_v_22.extend(c.items(v_bytes_20.get())?);v_v_22})?);
return Ok({if c.truth(c.method(v_text_21.get(),S("startsWith"),&[S("v")])?){v_text_21.get()}else{c.concat(&[S("v"),v_text_21.get(),S("")])}});
}
Ok(U)
}
// keychronDecodeBattery @ 219
fn v_keychronDecodeBattery_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_24=Cell::new(U);
store(&v_response_24,arg(args,0));
{
let v_percent_25=Cell::new(U);
let v_status_26=Cell::new(U);
let v_state_27=Cell::new(U);
store(&v_percent_25,{let left=c.get(v_response_24.get(),D(2.0))?;if left.nil(){D(255.0)}else{left}});
store(&v_status_26,{let left=c.get(v_response_24.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_state_27,{if c.truth(B(c.eq(v_status_26.get(),D(1.0)))){S("Charging")}else{{if c.truth(B(c.eq(v_status_26.get(),D(2.0)))){S("Full")}else{S("Discharging")}}}});
return Ok(c.obj(&[(S("percent"),v_percent_25.get()),
(S("state"),v_state_27.get())]));
}
Ok(U)
}
// keychronDecodeSleepTimeout @ 229
fn v_keychronDecodeSleepTimeout_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_29=Cell::new(U);
store(&v_response_29,arg(args,0));
{

return Ok(D((c.int({let left=c.get(v_response_29.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}})|c.int(D((c.int({let left=c.get(v_response_29.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64)))as f64));
}
Ok(U)
}
// keychronEncodeSleepTimeout @ 232
fn v_keychronEncodeSleepTimeout_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_31=Cell::new(U);
store(&v_seconds_31,arg(args,0));
{

return Ok(c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_MISC_COMMAND")?,S("setSleep"))?,D(0.0),D(0.0),D((c.int(v_seconds_31.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_seconds_31.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D(0.0),D(0.0)]));
}
Ok(U)
}
// keychronDecodeLayerCount @ 244
fn v_keychronDecodeLayerCount_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_33=Cell::new(U);
store(&v_response_33,arg(args,0));
{

return Ok({let left=c.get(v_response_33.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}});
}
Ok(U)
}
// keychronDecodeCurrentLayer @ 247
fn v_keychronDecodeCurrentLayer_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_35=Cell::new(U);
store(&v_response_35,arg(args,0));
{
let v_reported_36=Cell::new(U);
store(&v_reported_36,{let left=c.get(v_response_35.get(),D(1.0))?;if left.nil(){D(1.0)}else{left}});
if c.truth(B(c.cmp(v_reported_36.get(),D(1.0))<0.0)){return Ok(D(1.0));}
return Ok(c.method(c.global("Math"),S("min"),&[v_reported_36.get(),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_LAYER_COUNT")?])?);
}
Ok(U)
}
// keychronEncodeSetLayer @ 253
fn v_keychronEncodeSetLayer_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_38=Cell::new(U);
store(&v_layer_38,arg(args,0));
{

return Ok(c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("setLayer"))?,D((c.int(v_layer_38.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// keychronOrientationIndex @ 256
fn v_keychronOrientationIndex_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_40=Cell::new(U);
store(&v_index_40,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_index_40.get()])?));if !c.truth(left){B(c.cmp(v_index_40.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_index_40.get(),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_ORIENTATION_STEPS")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Orientation must be a 45° step from 0° to 315°.")])])?);
}}
return Ok(v_index_40.get());
}
Ok(U)
}
// keychronOrientationDegrees @ 262
fn v_keychronOrientationDegrees_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_42=Cell::new(U);
store(&v_index_42,arg(args,0));
{

return Ok(D(c.num(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_ORIENTATION_STEP_DEGREES")?)*c.num(c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronOrientationIndex")?,U,&[v_index_42.get()])?)));
}
Ok(U)
}
// keychronOrientationLabel @ 265
fn v_keychronOrientationLabel_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_44=Cell::new(U);
store(&v_index_44,arg(args,0));
{

return Ok(c.concat(&[S(""),c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronOrientationDegrees")?,U,&[v_index_44.get()])?,S("°")]));
}
Ok(U)
}
// keychronDecodeOrientationIndex @ 273
fn v_keychronDecodeOrientationIndex_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_46=Cell::new(U);
store(&v_response_46,arg(args,0));
{

return Ok({let left=c.get(v_response_46.get(),D(2.0))?;if left.nil(){D(255.0)}else{left}});
}
Ok(U)
}
// keychronEncodeSetOrientation @ 276
fn v_keychronEncodeSetOrientation_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_48=Cell::new(U);
store(&v_index_48,arg(args,0));
{

return Ok(c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("setOrientation"))?,c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronOrientationIndex")?,U,&[v_index_48.get()])?]));
}
Ok(U)
}
// keychronEncodeGetLayerOrientation @ 279
fn v_keychronEncodeGetLayerOrientation_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_50=Cell::new(U);
store(&v_layer_50,arg(args,0));
{

return Ok(c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("getLayerOrientation"))?,D((c.int(v_layer_50.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// keychronEncodeSetLayerOrientation @ 282
fn v_keychronEncodeSetLayerOrientation_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_52=Cell::new(U);
let v_index_53=Cell::new(U);
store(&v_layer_52,arg(args,0));
store(&v_index_53,arg(args,1));
{

return Ok(c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("setLayerOrientation"))?,D((c.int(v_layer_52.get())&c.int(D(255.0)))as f64),c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronOrientationIndex")?,U,&[v_index_53.get()])?]));
}
Ok(U)
}
// keychronUserLayerToVia @ 384
fn v_keychronUserLayerToVia_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_55=Cell::new(U);
store(&v_layer_55,arg(args,0));
{

return Ok(c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[v_layer_55.get(),D(1.0)])?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_LAYER_COUNT")?])?);
}
Ok(U)
}
// keychronLayerDisplayIndex @ 388
fn v_keychronLayerDisplayIndex_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_57=Cell::new(U);
store(&v_layer_57,arg(args,0));
{

return Ok(D(c.num(c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronUserLayerToVia")?,U,&[v_layer_57.get()])?)-c.num(D(1.0))));
}
Ok(U)
}
// keychronLayerLabel @ 391
fn v_keychronLayerLabel_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_59=Cell::new(U);
store(&v_layer_59,arg(args,0));
{

return Ok(c.concat(&[S("Layer "),c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronLayerDisplayIndex")?,U,&[v_layer_59.get()])?,S("")]));
}
Ok(U)
}
// keychronActionForKeycode @ 394
fn v_keychronActionForKeycode_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_keycode_61=Cell::new(U);
store(&v_keycode_61,arg(args,0));
{

return Ok({let left=c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_BUTTON_ACTION_BY_KEYCODE")?,S("get"),&[v_keycode_61.get()])?;if left.nil(){S("Custom")}else{left}});
}
Ok(U)
}
// keychronKeycodeForAction @ 397
fn v_keychronKeycodeForAction_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_63=Cell::new(U);
store(&v_action_63,arg(args,0));
{

return Ok(c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_BUTTON_KEYCODES")?,v_action_63.get())?);
}
Ok(U)
}
// keychronMappedControl @ 400
fn v_keychronMappedControl_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_keycode_65=Cell::new(U);
store(&v_keycode_65,arg(args,0));
{

return Ok(c.obj(&[(S("keycode"),v_keycode_65.get()),
(S("action"),c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronActionForKeycode")?,U,&[v_keycode_65.get()])?)]));
}
Ok(U)
}
// callback @ 406
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_columnCodes_68=caps[0];
let v_control_74=Cell::new(U);
store(&v_control_74,arg(args,0));
Ok({let v_obj_75=c.obj(&[]);c.copy(v_obj_75,v_control_74.get())?;
c.copy(v_obj_75,c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronMappedControl")?,U,&[{let left=c.get(c.val(v_columnCodes_68),c.get(v_control_74.get(),S("col"))?)?;if left.nil(){D(0.0)}else{left}}])?)?;v_obj_75})
}
// keychronLayerKeymapFromCodes @ 403
fn v_keychronLayerKeymapFromCodes_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_67=Cell::new(U);
let v_columnCodes_68=c.slot(U);
let v_ccw_69=Cell::new(U);
let v_cw_70=Cell::new(U);
let v_orientationIndex_71=Cell::new(U);
store(&v_layer_67,arg(args,0));
c.assign(v_columnCodes_68,arg(args,1));
store(&v_ccw_69,arg(args,2));
store(&v_cw_70,arg(args,3));
let v_v_72=arg(args,4);store(&v_orientationIndex_71,if v_v_72.undef(){D(0.0)}else{v_v_72});
{

return Ok(c.obj(&[(S("layer"),v_layer_67.get()),
(S("keys"),c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEY_CONTROLS")?,S("map"),&[c.func(v_callback_73,false,Some(this),&[v_columnCodes_68])])?),
(S("wheel"),c.obj(&[(S("ccw"),c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronMappedControl")?,U,&[v_ccw_69.get()])?),
(S("cw"),c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronMappedControl")?,U,&[v_cw_70.get()])?)])),
(S("orientationIndex"),v_orientationIndex_71.get())]));
}
Ok(U)
}
// keychronEncodeGetBuffer @ 417
fn v_keychronEncodeGetBuffer_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_viaLayer_77=Cell::new(U);
store(&v_viaLayer_77,arg(args,0));
{
let v_offset_78=Cell::new(U);
store(&v_offset_78,D(c.num(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYMAP_BUFFER_SIZE")?)*c.num(v_viaLayer_77.get())));
return Ok(c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VIA_COMMAND")?,S("getBuffer"))?,D((c.int(D((c.int(v_offset_78.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_offset_78.get())&c.int(D(255.0)))as f64),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_KEYMAP_BUFFER_SIZE")?]));
}
Ok(U)
}
// keychronDecodeKeymapBuffer @ 426
fn v_keychronDecodeKeymapBuffer_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_80=Cell::new(U);
store(&v_response_80,arg(args,0));
{
let v_size_81=Cell::new(U);
let v_data_82=Cell::new(U);
let v_codes_83=Cell::new(U);
store(&v_size_81,{let left=c.get(v_response_80.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_data_82,c.method(v_response_80.get(),S("subarray"),&[D(4.0),c.add(D(4.0),v_size_81.get())])?);
store(&v_codes_83,c.list(&[]));
{let v_index_85=Cell::new(U);store(&v_index_85,D(0.0));'v_loop_84: while c.truth(B(c.cmp(c.add(v_index_85.get(),D(1.0)),c.get(v_data_82.get(),S("length"))?)<0.0)){c.step()?;'v_loop_84_next: {{

let _=c.method(v_codes_83.get(),S("push"),&[D((c.int(D((c.int({let left=c.get(v_data_82.get(),v_index_85.get())?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_data_82.get(),c.add(v_index_85.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}}))as f64)])?;
}}let _={let old=v_index_85.get();let new=c.add(old,D(2.0));store(&v_index_85,new);new};}}
return Ok(v_codes_83.get());
}
Ok(U)
}
// keychronEncodeGetKeycode @ 435
fn v_keychronEncodeGetKeycode_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_viaLayer_87=Cell::new(U);
let v_col_88=Cell::new(U);
store(&v_viaLayer_87,arg(args,0));
store(&v_col_88,arg(args,1));
{

return Ok(c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VIA_COMMAND")?,S("getKeycode"))?,D((c.int(v_viaLayer_87.get())&c.int(D(255.0)))as f64),D(0.0),D((c.int(v_col_88.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// keychronEncodeSetKeycode @ 438
fn v_keychronEncodeSetKeycode_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_viaLayer_90=Cell::new(U);
let v_col_91=Cell::new(U);
let v_keycode_92=Cell::new(U);
store(&v_viaLayer_90,arg(args,0));
store(&v_col_91,arg(args,1));
store(&v_keycode_92,arg(args,2));
{

return Ok(c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VIA_COMMAND")?,S("setKeycode"))?,D((c.int(v_viaLayer_90.get())&c.int(D(255.0)))as f64),D(0.0),D((c.int(v_col_91.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_keycode_92.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_keycode_92.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// keychronEncodeGetEncoder @ 448
fn v_keychronEncodeGetEncoder_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_viaLayer_94=Cell::new(U);
let v_clockwise_95=Cell::new(U);
store(&v_viaLayer_94,arg(args,0));
store(&v_clockwise_95,arg(args,1));
{

return Ok(c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VIA_COMMAND")?,S("getEncoder"))?,D((c.int(v_viaLayer_94.get())&c.int(D(255.0)))as f64),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_ENCODER_ID")?,{if c.truth(v_clockwise_95.get()){c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_ENCODER_CW")?}else{c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_ENCODER_CCW")?}}]));
}
Ok(U)
}
// keychronEncodeSetEncoder @ 456
fn v_keychronEncodeSetEncoder_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_viaLayer_97=Cell::new(U);
let v_clockwise_98=Cell::new(U);
let v_keycode_99=Cell::new(U);
store(&v_viaLayer_97,arg(args,0));
store(&v_clockwise_98,arg(args,1));
store(&v_keycode_99,arg(args,2));
{

return Ok(c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VIA_COMMAND")?,S("setEncoder"))?,D((c.int(v_viaLayer_97.get())&c.int(D(255.0)))as f64),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_ENCODER_ID")?,{if c.truth(v_clockwise_98.get()){c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_ENCODER_CW")?}else{c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_ENCODER_CCW")?}},D((c.int(D((c.int(v_keycode_99.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_keycode_99.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// keychronDecodeKeycodeReply @ 466
fn v_keychronDecodeKeycodeReply_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_101=Cell::new(U);
store(&v_response_101,arg(args,0));
{

return Ok(D((c.int(D((c.int({let left=c.get(v_response_101.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_response_101.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
}
Ok(U)
}
// callback @ 142
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mouse_104=Cell::new(U);
store(&v_mouse_104,arg(args,0));
Ok(c.get(v_mouse_104.get(),S("productId"))?)
}
// callback @ 268
fn v_callback_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___106=Cell::new(U);
let v_index_107=Cell::new(U);
store(&v___106,arg(args,0));
store(&v_index_107,arg(args,1));
Ok(c.obj(&[(S("index"),v_index_107.get()),
(S("degrees"),D(c.num(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_ORIENTATION_STEP_DEGREES")?)*c.num(v_index_107.get()))),
(S("label"),c.concat(&[S(""),D(c.num(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_ORIENTATION_STEP_DEGREES")?)*c.num(v_index_107.get())),S("°")]))]))
}
// callback @ 383
fn v_callback_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_109=Cell::new(U);
let v_keycode_110=Cell::new(U);
let v_v_111=arg(args,0);store(&v_action_109,c.get(v_v_111,D(0.0))?);store(&v_keycode_110,c.get(v_v_111,D(1.0))?);
Ok(c.list(&[v_keycode_110.get(),v_action_109.get()]))
}
