//! Display hints for absent imports. Only the live mounted catalog can authorize joins.
//! Group Skate1Data and Skate3Data::open_with online_spots by district and network type.
//! Keep the type in the lookup because a location can host several modes.
pub(super) fn imported(kind: u8, key: u64) -> Option<(&'static str, &'static str)> {
    match (kind, key) {
        (0, 0x1e66877803fa30eb
            | 0x2283ca550d87cc01
            | 0x33a18992f28b9254
            | 0x35d4a789226a2363
            | 0x425e897ced5cac5b
            | 0x4559282ffdb3467e
            | 0x5c04cb8362f46230
            | 0x78298430190bdefd
            | 0x7ca5625e9474dafe
            | 0x7e7e9119f1b3ab53
            | 0x7f9d054894ce88eb
            | 0x801f6026aa5beffe
            | 0x80a2fad32584f687
            | 0x82014acdf8f250a4
            | 0x9a85d0f1b43de1b6
            | 0xa3896e6094676b9a
            | 0xb0499e98b984246d
            | 0xb3b59a74aa6697d0
            | 0xb4164ee2cc4bc341
            | 0xe0608faa1c3b0d6d
            | 0xe948319fa419736f
            | 0xe986d81a8f70a051
            | 0xf9a9845ae141fc4b
            | 0xfa8349199ac2de77
            | 0xfd4f19696e5991a9
            | 0xfe2c3e607767288f) => Some(("Skate 1", "San Vanelona")),
        (5, 0x181bd5221dc6c4f3
            | 0x59c6fff58e1baca2
            | 0x5ea78a56182ad240
            | 0x7786a55dcc9b90b7
            | 0x85758941dec58ebb
            | 0x97780dee08a47af3
            | 0xbb683dce32a19f31
            | 0xdb28dfce1099153e
            | 0xfd2929bb7cc549c0) => Some(("Skate 1", "San Vanelona")),
        (8, 0x01727adf4ad2fdb4
            | 0x06cec881d03babc0
            | 0x0e397f6f39881b80
            | 0x16822a98a71f0cbb
            | 0x239aa38e5dc5687d
            | 0x26ac40892bee3275
            | 0x2d5885e519cdec80
            | 0x34ae48030aa68322
            | 0x3a5fa2bad3d3b135
            | 0x72db72ec47d3ef80
            | 0x97ef288f22e732e2
            | 0x9865dbc90ee107ad
            | 0xa320798076bbc6fd
            | 0xa953225e8bad4d77
            | 0xb9df9cd9f3e06d6f
            | 0xbf0759d0d1c35a98
            | 0xc3dff6201413f0b6
            | 0xc569aae2cc941319
            | 0xcfb00a3b0355bf8e
            | 0xdb82d0833d693c4e
            | 0xe2e952bea6e3df5a
            | 0xe6ed5d4d1d25e29e
            | 0xf025870be0d42c84) => Some(("Skate 1", "San Vanelona")),
        (0, 0x026c54a9930ec93b
            | 0x36ce9ceb464bec81
            | 0x393bf1bde1ba27b3
            | 0x754e655f891bf00f
            | 0x87969dd30fcf3d44
            | 0x8b42dbef3b06bc0f
            | 0x8c7ec97595be7072
            | 0xb7c05192b7bdc889
            | 0xbd4ddd73694b039a
            | 0xc00a748bd0171e0f
            | 0xde3d10e6feb60e6d) => Some(("Skate 3", "Downtown District")),
        (4, 0x98b320ef27768be3
            | 0xda058924b95ccbe8
            | 0xfab0d3c081d6e7d3) => Some(("Skate 3", "Downtown District")),
        (5, 0x34ef77c644e86951
            | 0x5fa8d3754c8995b8
            | 0xd2cc35221523c5fd) => Some(("Skate 3", "Downtown District")),
        (6, 0x01aec46242f1144a
            | 0x23be5a9cebf76df2
            | 0xb2b38e3f1f9a8629) => Some(("Skate 3", "Downtown District")),
        (7, 0x1a42bb6061a6a187
            | 0x2e73388c8bb101a7
            | 0x57b84a8601ff03cd
            | 0x81f9a999b8195dbb
            | 0x8c72f261deb09ad7
            | 0xb64ad85b0b83a553
            | 0xb75222450c34bf90
            | 0xb91e9611c5965433
            | 0xc79410bdeab5d0b3
            | 0xe9b7a3e96813a2ff
            | 0xfcda6f11ac3cbcad) => Some(("Skate 3", "Downtown District")),
        (8, 0x468280f60778f043
            | 0x4c778943c9628c7a
            | 0x78ffe074fbb330ef
            | 0x7f883d362db5eaee
            | 0x8810c43e5dcaf258
            | 0xd0ec654e8e875ac9
            | 0xf47a4702a261e425) => Some(("Skate 3", "Downtown District")),
        (0, 0x0ca73bafc037f3b5
            | 0x1c2bb69c953b2499
            | 0x677ca15afe921f17
            | 0x67b126b606d3fa52
            | 0x81cbd8930b84cb1a
            | 0x83bba3277ab7a9fb
            | 0x994ed6ba7e8cc10a
            | 0xb40c4cb69e91f88c
            | 0xbd1a403f3dbeea9b
            | 0xc79a072924f991ef
            | 0xecb5a93994c285eb) => Some(("Skate 3", "Industrial District")),
        (4, 0x46db0fc83f9120f8
            | 0x8a56c4d5117f3b2f
            | 0xb16fefac446f7453
            | 0xe2e6d22cfc82e48d) => Some(("Skate 3", "Industrial District")),
        (5, 0x07adceeeda14d18e
            | 0x39a9f53a837f69c6
            | 0xa19ac1faab875401) => Some(("Skate 3", "Industrial District")),
        (6, 0x6156a9726749958d
            | 0xf6934306c445f2a0
            | 0xffa6196e89f16506) => Some(("Skate 3", "Industrial District")),
        (7, 0x26f8e928ebbc3bb0
            | 0x291867d9e45a287b
            | 0x74ba9cb4d0180569
            | 0x875edb01500726a6
            | 0xa9ffb2800e8afaf5
            | 0xb46b387d8d495f24
            | 0xcd03b340b75b012d
            | 0xd776802059b33622
            | 0xdd808dc44a8c4585) => Some(("Skate 3", "Industrial District")),
        (8, 0x4168735c2a0fe23e
            | 0x4ddd952a62738ecb
            | 0x61a052095f48c070
            | 0xab33a6b481215fee
            | 0xd18b6157794def6b
            | 0xff6ae2cefa33b220) => Some(("Skate 3", "Industrial District")),
        (0, 0x4537e64171bbf032
            | 0x4f5339a1cf6bce70
            | 0x6932e48c8245bfa5
            | 0x6c784ebd9448ee81
            | 0xa32a0bb509f6fbd4
            | 0xae3a40e8c4eb1fe7
            | 0xb65f64b7b7020a8d
            | 0xe6c428a385bf8a8f
            | 0xebf9f37d13e4c2ed
            | 0xf4aa0d26cda5f2a0) => Some(("Skate 3", "University District")),
        (4, 0x6818e9b4db442517
            | 0x8698f03a73eee0dc
            | 0xfe6346cfbb1d65ae) => Some(("Skate 3", "University District")),
        (5, 0x25e2377f30ad6d17
            | 0x4bba57a330c9e774
            | 0x5f3b391681da01d3) => Some(("Skate 3", "University District")),
        (6, 0x53e21374dd2ddb29
            | 0x7d30c138e79f174d
            | 0x9840336031c8b1f5
            | 0xd9d93d034a3943a5) => Some(("Skate 3", "University District")),
        (7, 0x118a70e53bdb0c8f
            | 0x1e2b93a0db4a1ce1
            | 0x1e3702b5ff2ef564
            | 0x32dbe901b6fcb51f
            | 0x56c8b3a37e74b8e3
            | 0x66d7dcf3f4ab1ef1
            | 0x70abb4d7f2afcf24
            | 0xadb05af8df0d1d09
            | 0xcd2803a403af76a0
            | 0xd0fae483639595cf
            | 0xf9ec1265f714c2d3
            | 0xfa984f2abbdffdee
            | 0xfaf89dc2b95b8270) => Some(("Skate 3", "University District")),
        (8, 0x0e23490adff9a71b
            | 0x42839346482b5f6c
            | 0x6bc5a0a8420c6730
            | 0x7085fc6c08389d54
            | 0xd48067fac3de3ea4
            | 0xe6ed6b0aef6968b8) => Some(("Skate 3", "University District")),
        (0, 0x0ae9d2960258750c
            | 0x1d023d0f75d5cfee
            | 0x8f5a68447ad11761
            | 0xad80758239c9fa8f) => Some(("Skate 3 DLC", "Art Gallery")),
        (4, 0x94c13f441b385737) => Some(("Skate 3 DLC", "Art Gallery")),
        (5, 0x1033b3b3619eba39) => Some(("Skate 3 DLC", "Art Gallery")),
        (8, 0x33d4cda302669799) => Some(("Skate 3 DLC", "Art Gallery")),
        (4, 0xeb6b03c256acdd4b) => Some(("Skate 3 DLC", "Black Box Park")),
        (8, 0xa4ae3b201fb1212b) => Some(("Skate 3 DLC", "Black Box Park")),
        (0, 0x578ae5bbf471a6ad
            | 0xa6e5a9ddf89916e8) => Some(("Skate 3 DLC", "Danny Way's Hawaiian Dream")),
        (4, 0xc9ac65847ad93360) => Some(("Skate 3 DLC", "Danny Way's Hawaiian Dream")),
        (8, 0x8dea284fe54122af) => Some(("Skate 3 DLC", "Danny Way's Hawaiian Dream")),
        (8, 0x9e1f4bff3eaefaf0) => Some(("Skate 3 DLC", "Maloof Money Cup")),
        (0, 0x0f5a39ff0e4d3cb3
            | 0xf16a4fe6c33440bc) => Some(("Skate 3 DLC", "Maloof Money Cup 2010 NYC")),
        (4, 0xf08f3b31cd420dd7) => Some(("Skate 3 DLC", "Maloof Money Cup 2010 NYC")),
        (8, 0x99a9ae503231643c) => Some(("Skate 3 DLC", "Maloof Money Cup 2010 NYC")),
        (0, 0xb89fa163fd19d4ed
            | 0xeda305599e2c2b8a) => Some(("Skate 3 DLC", "The Sanatorium")),
        (4, 0xa45a853441d3aba9) => Some(("Skate 3 DLC", "The Sanatorium")),
        (8, 0xb398649f92d47c26) => Some(("Skate 3 DLC", "The Sanatorium")),
        _ => None,
    }
}
