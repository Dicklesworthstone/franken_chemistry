"""Compare the two frozen forecasts to locally transcribed records. No access from the model."""

import argparse
import hashlib
import json
import math
import sys
from bisect import bisect_left
from fractions import Fraction
from pathlib import Path
from statistics import mean, median

sys.path.insert(0, str(Path(__file__).resolve().parent))
from study import check, number, read_json, refusal, report

FROZEN = {
    "N2": "db91632cb066aaf7246f5f7b4671c6aa6a7efb9580c738a5016cd1c765fa4adf",
    "H2": "2b1a476a68d4caf99ed7be348149dff184ce15e9c48ad5cb8e1b9237ae3dce20",
}
SCREENS = {"Tc_K": 0.15, "Pc_bar": 0.35, "Tb_K": 0.15}
DIAGNOSTICS = {
    "H2.tail-minimum.json": "98ccb58bc698c5d4dfb55b43d4cee92ba0bfafdcc5b2baa0d87c8f963154df24",
    "H2.tail-resolution.json": "f6ebc8cc5648ff1f3fe178c8d978af6337bec0f877acad114c3b697885d7f094",
    "H2.tail-design.json": "7895a0f68b8829e9f23c9a28d8659278ebfdd8cf8fdd9183d5047a0b0ef660b2",
    "H2.window-blend.json": "1e71ec6ba04dc4c2e8e3c93ff748548934c4f1eee80307e1932232ebd5b6dbda",
    "H2.window-drivers.json": "01cb02fc5c7c71d9181f30a09c3fa867c1510a56c42ffd80889cf78a4816a628",
    "H2.window-orient.json": "d086a4864941c1599fc2c8184c62736b16f4948e1aa2dfb235124647272025f4",
    "H2.window-anchor.json": "bad54da2999e7d2d76b6b9911485ea23a9ef54dd6d364dee3f6597fef4b0618b",
    "H2.window-noise.json": "fe9e8d9d442f9b39813ffa430ab38c77d27e21cdf328c15fac30d50119d1361e",
    "H2.window-score.json": "328f8e3fbb84f84ef1ea3f5874760290ac8d4a3d5457582fef388ccdfbdb5143",
    "H2.window-blocks.json": "86d19dca1242b2f360cfe655370632e260d1e5927c1309238614ecb6ea55826a",
    "H2.window-lock.json": "6293eed65fef1131f1b66f109cf01d738801e745afece2e11502bd35e9b16a3d",
    "H2.exterior-angles.json": "b6b1568db36f0b949c473801a610caf3d29eb0c11f2692eb1171fb92497f4a53",
    "H2.exterior-contrast.json": "d794fdf57b95f1292c1923e649eda2781e76d7cd5fedc57a9f683cbed0a5df37",
    "H2.exterior-precision.json": "c4e7e8f0f6ff36d9b1c3baa0d22de0453aaea26500c8667fa5d27c4d040e9c2a",
    "H2.exterior-rank.json": "cd775429f0aa193c0a71c85392d69ea8235dee0bcf38c97609db8f68d1a0e7d5",
    "H2.exterior-paired.json": "4ade4a4f0ed6bff17d8a59770888def29dd0884397efc8538353cf937031e315",
    "H2.exterior-omit.json": "d19c770cec1735dc07af56fa14cc28e830b9158e0d63afea61ad92c4ae3afec2",
    "H2.exterior-inputs.json": "b3bc6375171a9dd9653e23a25eaf3fe6439a75252129231747e256188e725bed",
    "H2.exterior-grid.json": "c2d415e4242085663590b660e22c8c120d3b9911935d0a947dde883186ad0641",
    "H2.exterior-gas.json": "596458207c673e16ff587675565c462f672d8fa35ca95df8b60a94ee64d7b3ea",
    "H2.exterior.json": "548015667346c13ead081b61697ed96a15e6aeabca589ba5a112a15a2c481e92",
    "H2.exterior-score.json": "16c4f7aae3d8512f6a9773c1d6559eabe88b1d937cf6edcf431221c8420d5f0c",
    "H2.exterior-lock.json": "9b7906890b838e3c9d9438e342b6edfc343e75ffaaa8b1221d20b3a1fd2af84a",
    "H2.support.json": "d5d553f9f12ab23abf97344638065d515d5326c2a21fe8ca16d33d87620215df",
    "H2.tilt-score.json": "b95b8fea026f9311d3a1fa666cf69d9e73a9643384b222d4039a7d91505c4d66",
    "H2.tilt.json": "50cab2232d071348e59fbe67d3b9394074f837b338c03ecf3947c84fb9ab8bb9",
    "H2.tilt-predictions.json": "6a82b94a3ab1861333f6521e596c98a4e7dccbb78506a7f524ae3524c1606f2c",
    "H2.tilt-radial.json": "528248fc474b77a69d43bbf5ae41b5b2c58e64e77e482081ee7e547a6f0c9e20",
    "H2.tilt-lock.json": "0e5b81c4ba4c281bb604c8599d27335a549ab68ae7861c07520493217227c79c",
    "H2.triple-score.json": "42748b17d28475994e83bec25d3cc1292a294ae9447934bbf3072faaca682110",
    "H2.triple.json": "6615c0d7d4990f6c9f2f4acc4a34f8f9bbbef75ec810eb566160d4cfe7c29188",
    "H2.triple-lock.json": "bd1a0a9285d32a9d19b7104bfdd515dccfa4f02959298ef4aa83c27b4f862c21",
    "H2.excitation-gas.json": "325aa8c9b2691cc65d2702b89dc3bd238ce390ac68b2fdb70cfbc342b990f634",
    "H2.excitation-score.json": "f1b73aeedd36bebe27e5e390d8fa481a2a92ca88c866ceaa5bd098f4b91c889d",
    "H2.excitation.json": "d4804eec6d73a24d0c10a5b6f4da02426708cc35e8a79b7e211fe0573bd617e4",
    "H2.excitation-lock.json": "e51bb72e8e092481e6d21630475c1027660697e3db182333a319c71234061452",
    "H2.matched.json": "05b7312356df4f2b23b01a33682e8b6d57b4cc74bbcd50593c9a8e8b09a3ea3d",
    "H2.six-gas.json": "3ff5cfa024d000d80632d361f82e2c5b76df29dd36d3cedcae2cb26a6464797a",
    "H2.six-score.json": "b3dd23afa1c442573c9370168b3dfa11736f5343b74d50c450006e8fd79d227e",
    "H2.six.json": "5c5dd7b83141a8573179833abb4811119c3002fb4bdfe706a3abee336be72678",
    "H2.six-lock.json": "7f30cb53b017afb74a129b106bffeea8bb1f429650ac0f765c63d5cbdebd9987",
    "H2.basis-limit.json": "1b826957bf0875a1250b7fa33917c05ffe0fa05198facbb128af1ffec8af8dd5",
    "H2.basis-limit-lock.json": "a7765cabbbf916eb537a612cad3d2464f9a966b4da7ec36b118df65148130b68",
    "H2.qz.json": "e039d7a7c8a3d15a666cf5265c27aa87b22e4df1736f96db5feddb515aa57fd3",
    "H2.cc-tz.json": "4cf269dcb565b132e6e38f82520ab471c58bade67e252e2e9a2ea64773aae0a1",
    "H2.radial-points.json": "c002689012a805cfa6b8ac3a8cae3629fb598301e340482420009c49d6619115",
    "H2.radial-envelope.json": "e48ef2916fe5b37ac95b46bfecfdbb58e6c0e90a2110f0053d68b7f7fe3f1ead",
    "H2.radial-mean.json": "29d9f5a5318a8cac2c3242f62c794ead7e6c5c7e5e8c33f2df39f369b961b806",
    "H2.radial-mean-lock.json": "e2d5e371fdfb36013d34cd8391292b1a46b664a72a9269a50b91f3a4cc97fd7b",
    "H2.sparse-trial-score.json": "b6c24593262d8f8cc2701d1912dad11d22a5b0f8f3a18f8e3a9e6682a6dcc720",
    "H2.sparse-trial.json": "69ef7b10e5b9c3ab6f8a1a330bb56ce8ca7a4d3f5079fd5df6dce050722dec49",
    "H2.sparse-trial.prediction.json": "b26876bf56af92cf1386cc5b6ee11ab7b586a42650ef10e3a6267a8f30198301",
    "H2.sparse-trial-lock.json": "c5f92bb8fd9748bf55021a03b5c1aa3e7b18adf1d8c269ef52de920869548583",
    "H2.sparse-mean.json": "f916e6e592687bcadc741424af4d9bd66dbdf224848c607149a83d5a9888bd12",
    "H2.polar-radius-score.json": "137cfa22fa737f82379438a2cb70e5a0ee2333e0fea10bf7c26afd64ebae3354",
    "H2.polar-radius.json": "1e3ba51b9071d617ccb5925c3ec28ffa82a77a8f226131f46404ef484d2daab5",
    "H2.polar-radius-lock.json": "af68c4a45630e64fe36455a3fef9fedd52349c17ff9ce3ac83d5fa18febb67a8",
    "H2.polar.json": "e154134da15a78f9380ace9a4985fa4f72c0a74fc72803d3ff5548956cb85ca9",
    "H2.offgrid-score.json": "8f8f59ec94a58a9f99256e92ae2d166b7ff7d277ac6f201d2f57d4d28cd45523",
    "H2.offgrid.json": "3725fc05f86438071daf4db78d02e807b5d527bf86b0014b1270ee084a584ed9",
    "H2.offgrid-lock.json": "8203a56f7a9312e8cb32b006fdc73ac6c556bb317525c94fc55ad338d825eb83",
    "H2.stretch-witness.json": "9ca151480350eca6422015ea22f5efde13b664ddb516ca0adc037954d350a2ef",
    "H2.stretch-mesh.json": "3f541b04ee48432ef03dbdc750fa75427b3aa9f30c43f7f3720619d7d78d6f24",
    "H2.stretch-angles.json": "2f9738294e92264b88f0ca6c8ea2c704e64a6ee9580cb5c845c5c29e93dd82a6",
    "H2.stretch-basis-split.json": "f3667e9380832b7e4a8b6e9a498aeebdbd2220925041ee7c6b243b4e3e6a83ab",
    "H2.stretch-basis-paths.json": "5b04abde2fce70cec7ecf01c58d30019a81673657df24f3f2128b61a746e9d8b",
    "H2.exchange.json": "a848a68099a5d499115dda918dcf902bc4c39a054f976a681534380013dc3a48",
    "H2.stretch-basis-score.json": "af3f604601f15146560e079dbf1eaaf4032fafc29fc8225044220a83e9a11252",
    "H2.stretch-basis.json": "62eec649cae29f03d0938beb5fcb8c2ebe6c1c333397412f2959b5b2ce154ac2",
    "H2.stretch-basis-prediction.json": "7321199761cfb22067b469ac968b8dee1b494103772a01896481921b502b15be",
    "H2.stretch-basis-lock.json": "568924bd5767ab7f45d3b25ccde5ecccd9931721bf1bde5c509a6474cd188a5d",
    "H2.stretch-paths.json": "629daf16c6aef55e3c288f398f85ffd8a7fa43ea7f2bef2916359f44f8393571",
    "H2.stretch-relax.json": "ba71cff158ec1491762997e92d3e6e757e6043d552ec4f180743f89778c93fb6",
    "H2.stretch-score.json": "a0aa14bf1533f19f0dd639cfb902f6a7bb0a37fea6d0abf70a398d05960167d7",
    "H2.stretch.json": "25bbebf37c0fb2dff99a0787455088fe4bc0d9026aea1b5aedd4e747f875c88e",
    "H2.stretch-prediction.json": "9a6c2b4d7aa9f5a7aecf57048053c1371c2c973a3a40b2b7e67de7eaf2b41ccf",
    "H2.stretch-lock.json": "ee70237d693ddda0351efa1fce03202ba14467d9d5b0c149ba6bc0a42b606d13",
    "H2.well-paths.json": "14c2ff7048b889bf92775336dee9d80a763d6600c072ab27cef38394986222a1",
    "H2.well-score.json": "0d5b994ef0ca1342c134364de9b94186b8ccb7fcbcf8d8e63f08993a9b12b96a",
    "H2.well.json": "a35aad8a6b42ec7bdf0519c23e0901015de7776c638af2fb23e2c5c17e51f58b",
    "H2.angular-transfer.json": "88eededec1eba03d0c009817e65066ee259f772790639e5e9d7446c8d525b6fb",
    "H2.well-prediction.json": "5b1470c855a829a25e068a5f7e63c1f26fbb2bd32d434744c2cbac645d9e9515",
    "H2.well-lock.json": "749c46b1d6bff5fdd658d9f62990c0fbac5dcb36fe1899703cbc304227429d2e",
    "H2.constrained-5z.json": "0fb3a322b4e9bf19e93c01b5cf91ac347e4a146ab68e7a4c73a326c3ed6ec4bf",
    "H2.constrained-prediction.json": "7f618414964ca047a0d9cb74b19f10408cf3dfd56e53489cd5b45afab8a41ccf",
    "H2.constrained-score.json": "4f115b1a0742358ee033e6561deac9c69659eb7000d2559a5ada48ad43140489",
    "H2.charge-score.json": "453ad90f765301bb38a1d3e78943fc161c6591913ad0220ec4fe2a066d53132a",
    "H2.charge.json": "05c1783261f6027c7769b2fc8d877d52ca1fadd69cd63752b3d0c57575d3711f",
    "H2.phase-tail.json": "65420402adc2362be2a3b16692c61791f4aa93c0124d469b5217b73326137df4",
    "H2.matched-tail.json": "9942f064fdc964fe64fe49766945bb974823a00b30ab47e27d80c7ef31910f21",
    "H2.direct.json": "ea01a07aab5114b10bcd299f209992694583f2482d408ee598b3c7ca1c868ce6",
    "H2.asymptote-prediction.json": "c7c146deb69ab411dd2a67005144c3c957b46b2cce2875188f22e04de390953a",
    "H2.asymptote-score.json": "698b9ccace32d9d23a51ee607c91d9357786a164293c9227d48c599b8c85bc95",
    "H2.asymptote-lock.json": "f52ce2bd1401cd91d1b6c4284cbe38291294bcfec4ea408b23804a5411fe2d52",
    "H2.precision.json": "1ed031102dcb3f1fc391c2fbde2eb2551b736813d7189c137484f1144886da83",
    "H2.precision-score.json": "f31a7f7e9ad447d7814b28111e186d67635b5208f518597cf1e65fc5b8baf6b0",
    "H2.tail.json": "a9634e052bc730704eef9ab25103fb2f3374530786ed825b2e68bb37bdd16f55",
    "H2.tail-score.json": "3a4736d634f3b957bc5af09e7869a3f84ffa0fa7803cc0f4da2ddbf5248347d0",
    "H2.tail-lock.json": "51ba7f57af3acf3febb359719d9637749fc546b89864eee47fffda5d498d0d07",
    "H2.anchors.json": "66407abadaacc7b260ac4f8b2aee5bf9409493309d4b661c696ec48300fecf48",
    "H2.reduced.json": "58a452fb4e3b95839e705aa9d314065b059653ffd907a52fa855e2bf25fe3d51",
    "H2.spin.json": "6541fc543d36795b6a117cec3627b27b9236e7363dce534ba776bde335e1e383",
    "H2.5z.json": "8481309119f9758c92e0c67377af7b8b1c8c325d01f2cb2ea2e8f52b76826a44",
    "H2.5z-score.json": "dfbc81553874645445866015e834b4d0cc67da1ee0d8c593dfd760c6e86cb851",
    "H2.5z-lock.json": "60756fb40b382917eb3b4adde5f8e6aefdab7c1627ea63036fb380af7147638b",
    "allocation.json": "fba00bc913144b8ae986feb848ecbe26aa8e0e6365737613ba41e69b02e7a292",
    "shape.json": "6915c0f1c4c3d885a7bd1fe1cbb0245028715e1d886c66ed5e52647e4a767646",
    "drift-score.json": "6f8023d674865cda4300588aad40fc571623a183af5052e00c4e15e47becc63d",
    "N2.drift.json": "e692df8b2f8a70a217a79534bed73bc1a2e309449a73e1cfb74f5428271fbbfb",
    "rounding.json": "28aeea6bab2a889862b138e1b0fbbf655f37e9f2c4a7aae095c9443a025ef03f",
    "drift-lock.json": "79488b4740809536be6a01f9925cddd8990cd325b13e96b4deea3412c6ce1ddf",
    "blocking.json": "67cc328fa4e0cd930cd9d39fff91b3a2e8d6f553f6c2d419466348b00498e44b",
    "bridge-score.json": "bca2c1ddaef3679000096dd4b10139a1c1d114bb98f5385d6d829ca9bdf859e2",
    "N2.bridge.json": "32d33aa6f3eb74e85b700cfa20a95db6f8dc29e5f0b1fca0579c9033bf867331",
    "bridge-lock.json": "b57e3d8c6d9a151c734a3e5d72a6781c32c5018b75e16cd1ba14a2cdcba57b67",
    "vapor-score.json": "3c00aed2fa90af5e59047da0d6f9c26a93ffcd8cd1fc440b45f69af0c81305ce",
    "N2.vapor.json": "94e7a374791b707c1122524606ded2080fe887eecaaad0aed9b84551b4b7f521",
    "vapor-lock.json": "f4874990142bd3c9dd64a16364f5fec78095200b4b40372dd1566a01a6e78886",
    "anchor.json": "b2b8794a8430c45fc234d7ef07312385d10ce652f3e6c008f99c31c820e2871a",
    "dilute.json": "0381d7e7d46889b24667111b691de7c91e7efbd6be4521c7e9dd4b16d12d9cdc",
    "H2.correlation.json": "4d83216de0bcdd1c4d52629ab692b7b72108a925ec0ed2fa19cb104b4347b0ae",
    "isobar-test.json": "1b2d3dae499097cbb3d619a5bc9d0b476d3338aa6ba504784dbc14172ac52e3d",
    "isobar.json": "dc34161ac7d8e9f8243974cd538ec3c43fcbc9beb809f17dd6540a39f3e84379",
    "size.json": "8766a85f8565c466759bde57957e97f90134843e053d5ec518555b06731f8a78",
    "grand-repeat.json": "19d57368ab5c2143b3b6d4156a3853c46b61a7ba355f694ea52df1a160f1e26c",
    "dense.json": "089aaa659d1ab4d1872b657fb704ec853330e065235b9a5b792e56fefee07072",
    "crossing.json": "0b401444cc03cf0bce0988b2b1c165837ffc981dc080b93554040470c642f61c",
    "crossing-response.json": "30078d65ba3ddc721eec6135e376a7f62f04223435d3dedd17cf3fe670f30533",
    "basis-fluid.json": "3c82eb3d3062231db8bf832467f2b8e508315e02ba39ed551b564ae957fc05df",
    "bond.json": "8dbc56d2be4b6ee94f0d6e3110fe9ed8bbb5b916270ccead919fd5483b6a4b16",
    "H2.basis.json": "c8d2f036e6a70792408c9075f9f8fb159c0c83ad26156d1d50d6e857d6adcdb7",
    "rotors.json": "54040078757fd7242746cc7b8e38df76824fe60596da52eae915f94d2494aaba",
    "thermal.json": "de16d416be7112c290cd6e62c119e95b0c22b240f254da3608ed3ad895cc1c5f",
    "populations.json": "b6f87e6aa3e15c08f7b7e160870ab58a250789c2b4d7ad2b0bbe7a1a36d63866",
    "basis.json": "b687d4a3ac2fde5801fc05f94bd56e985b312942618b06447232af9a19f53dfb",
    "increment.json": "83e6516721e031af16702c659c4f379cf4ce5de94179ba40a4d146ba3dac08ec",
    "virial.json": "b2c56c8618b8be13e53d53fe86528cf2626615e139ca5199e483e20b55313f01",
    "comparison.json": "94c7f22ec75ac923388c059f8208d0e66d59fd9083142e1944214621ed8f0b47",
}


def compare(value, by_work, tolerance=None):
    """One vote per work. Preserve the range of the underlying values."""
    check(value is None or (number(value) and value > 0), "invalid estimate")
    check(isinstance(by_work, dict), "reference must be grouped by publication")
    centers, rows = [], []
    for work, observations in by_work.items():
        check(
            isinstance(work, str)
            and work.strip() == work
            and work
            and isinstance(observations, list)
            and observations
            and all(number(v) and v > 0 for v in observations),
            "bad or missing observation",
        )
        rows.extend(observations)
        centers.append(median({Fraction(str(x)) for x in observations}))
    # Test inclusive cutoffs on the supplied decimals, without rounding near misses into passes.
    exact = median(centers) if rows else None
    ref = float(exact) if rows else None
    err = (Fraction(str(value)) - exact) / exact if value is not None and exact is not None else None
    check(err is None or math.isfinite(float(100 * err)), "unresolvable relative error")
    within = None
    if tolerance is not None and err is not None:
        within = abs(err) <= Fraction(str(tolerance))
    return {
        "estimate": value,
        "works": len(centers),
        "reference": ref,
        "range": [min(rows), max(rows)] if rows else None,
        "signed_pct": float(100 * err) if err is not None else None,
        "within": within,
    }


def dilute(values, table):
    """Interpolate bracketed reference rows only. Never extrapolate or move forecast temperatures."""
    check(
        isinstance(table, list)
        and all(
            isinstance(row, list) and len(row) == 2 and all(map(number, row)) and row[0] > 0 for row in table
        ),
        "bad virial table",
    )
    temps = [row[0] for row in table]
    check(temps == sorted(set(temps)), "repeat or unordered virial temperatures")
    deviations = {}
    for key, value in values.items():
        t = int(key)
        i = bisect_left(temps, t)
        if i == len(temps) or (i == 0 and t < temps[0]):
            continue
        ref = table[i][1]
        if t != temps[i]:
            left, v = table[i - 1]
            ref = v + (ref - v) * (t - left) / (temps[i] - left)
        check(math.isfinite(value - ref), "unresolvable virial comparison")
        deviations[key] = {
            "error": value - ref,
            "interpolated": t != temps[i],
            "sign_error": (value < 0 < ref) or (ref < 0 < value),
        }
    errors = [abs(row["error"]) for row in deviations.values()]
    return {
        "coverage": [len(errors), len(values)],
        "MAE": mean(errors) if errors else None,
        "rows": deviations,
    }


def load_diagnostic(filename):
    blob = (Path(__file__).resolve().parent / "diagnostics" / filename).read_bytes()
    check(hashlib.sha256(blob).hexdigest() == DIAGNOSTICS[filename], "changed diagnostic")
    return read_json(blob)


def retrospective(records):
    """Describe the correction without issuing another pass flag."""
    gas = records["species"]
    if gas == "N2":
        result = load_diagnostic("increment.json")["classical"]
    else:
        result = load_diagnostic("virial.json")["H2"]["composite"]["fluid"]
    return phase_errors(result, records)


def phase_errors(result, records):
    critical, normal = result["critical"], result["normal"]
    return {
        "Tc_K": compare(critical and critical["T_K"], records["phase"]["Tc_K"]),
        "Pc_bar": compare(critical and critical["pressure_Pa"] / 1e5, records["phase"]["Pc_bar"]),
        "Tb_K": compare(normal and normal["T_K"], records["phase"]["Tb_K"]),
        "supplemental_Tb_K": compare(normal and normal["T_K"], records.get("supplemental_Tb_K", {})),
        "heat_J_mol": compare(normal and normal["heat_J_mol"], records.get("heat_J_mol", {})),
    }


def basis_errors(records):
    """Show every N2 basis variant together. No best-case selection or pass flags."""
    check(records["species"] == "N2", "no matching basis study")
    study = load_diagnostic("basis.json")
    result = {
        method + "/" + label: {
            "phase": phase_errors(row, records),
            "B2_cm3_mol": dilute(row["B2_cm3_mol"], records["B2_cm3_mol"]),
        }
        for method in ("MP2", "composite")
        for label, row in study[method]["phase"].items()
    }
    matched = load_diagnostic("bond.json")
    check(matched["basis_sha256"] == DIAGNOSTICS["basis.json"], "incompatible matched-bond study")
    for label, model in matched["models"].items():
        row = model["matched"]
        result["matched/" + label] = {
            "phase": phase_errors(row, records),
            "B2_cm3_mol": dilute(row["B2_cm3_mol"], records["B2_cm3_mol"]),
        }
    return result


def hydrogen_extension():
    lock = load_diagnostic("H2.5z-lock.json")
    full = load_diagnostic("H2.5z-score.json")
    spin = load_diagnostic("H2.spin.json")
    check(
        lock["source"] == DIAGNOSTICS["H2.correlation.json"]
        and lock["parent"] == FROZEN["H2"]
        and full["lock_sha256"] == DIAGNOSTICS["H2.5z-lock.json"]
        and full["input_sha256"] == DIAGNOSTICS["H2.5z.json"]
        and spin["source"] == DIAGNOSTICS["H2.5z-score.json"]
        and spin["pairs"] == ["even-even", "mixed", "odd-odd"]
        and lock["T_K"] == [r["T_K"] for r in full["rows"]] == [r["T_K"] for r in spin["rows"]],
        "incompatible hydrogen spin comparison",
    )
    return full, spin


def spin_comparison(records):
    """Report signed differences only for reference temperatures covered by the table."""
    check(records["species"] == "H2", "expected hydrogen")
    _, spin = hydrogen_extension()
    ends = [
        dilute({str(r["T_K"]): r["sensitivity"][i] for r in spin["rows"]}, records["B2_cm3_mol"])
        for i in (0, 1)
    ]
    rows = {}
    for key, low in ends[0]["rows"].items():
        high = ends[1]["rows"][key]
        rows[key] = {
            "error_range": [low["error"], high["error"]],
            "interpolated": low["interpolated"],
            "overlaps": low["error"] <= 0 <= high["error"],
        }
    return {"coverage": ends[0]["coverage"], "rows": rows}


def hydrogen_tail():
    tail = load_diagnostic("H2.matched-tail.json")
    phases = load_diagnostic("H2.phase-tail.json")
    check(
        tail["source"] == DIAGNOSTICS["H2.asymptote-score.json"]
        and tail["inner_sha256"] == DIAGNOSTICS["H2.5z-score.json"]
        and phases["source"] == DIAGNOSTICS["H2.matched-tail.json"]
        and tail["within"] is True,
        "unsupported hydrogen tail",
    )
    return tail, phases["classical"]


def hydrogen_well():
    control = load_diagnostic("H2.well-score.json")
    paths = load_diagnostic("H2.well-paths.json")
    check(
        control["integrate"] is True
        and control["input_sha256"] == DIAGNOSTICS["H2.well.json"]
        and control["lock_sha256"] == DIAGNOSTICS["H2.well-lock.json"]
        and control["prediction_sha256"] == DIAGNOSTICS["H2.well-prediction.json"]
        and control["transfer"]["source"] == DIAGNOSTICS["H2.angular-transfer.json"]
        and paths["source"] == DIAGNOSTICS["H2.well-score.json"]
        and paths["inner"] == DIAGNOSTICS["H2.5z-score.json"]
        and paths["outer"] == DIAGNOSTICS["H2.matched-tail.json"]
        and paths["odd_fraction"] == 0.75,
        "inconsistent QZ interaction or paths",
    )
    return control, paths


def hydrogen_stretch():
    lock = load_diagnostic("H2.stretch-lock.json")
    prediction = load_diagnostic("H2.stretch-prediction.json")
    control = load_diagnostic("H2.stretch-score.json")
    relax = load_diagnostic("H2.stretch-relax.json")
    paths = load_diagnostic("H2.stretch-paths.json")
    props = control["bond"]["properties"]
    check(
        control["integrate"] is True
        and control["input_sha256"] == DIAGNOSTICS["H2.stretch.json"]
        and prediction["lock"] == control["lock"] == DIAGNOSTICS["H2.stretch-lock.json"]
        and control["prediction"] == DIAGNOSTICS["H2.stretch-prediction.json"]
        and paths["source"] == relax["source"] == DIAGNOSTICS["H2.stretch-score.json"]
        and paths["relax"] == DIAGNOSTICS["H2.stretch-relax.json"]
        and paths["baseline"] == lock["well_sha256"] == DIAGNOSTICS["H2.well-paths.json"]
        and paths["molecular_g_mol"] == lock["molecular_g_mol"]
        and paths["odd_fraction"] == lock["odd_fraction"] == 0.75
        and paths["cutoff_A"] == lock["r_A"][-1] == 19
        and paths["effective_lengths_A"] == [lock["rigid_A"], props["equilibrium_A"], props["effective_A"]]
        and paths["inertia_order"] == ["rigid", "equilibrium", "averaged"]
        and [row["T_K"] for row in paths["rows"]] == lock["T_K"]
        and [row["seeds"] for row in paths["rows"]] == lock["seeds"]
        and all(("rotating" in row["quantum"]) is relax["rotation"]["integrate"] for row in paths["rows"])
        and all(("relaxed" in row["quantum"]) is relax["integrate"] for row in paths["rows"]),
        "inconsistent stretch comparison",
    )
    return control, relax, paths


def hydrogen_response():
    """Keep unsupported results visible without using them in any gas score."""
    plan = load_diagnostic("H2.stretch-basis-lock.json")
    prediction = load_diagnostic("H2.stretch-basis-prediction.json")
    control = load_diagnostic("H2.stretch-basis-score.json")
    check(
        all(DIAGNOSTICS[k] == digest for k, digest in plan["sources"].items())
        and control["input_sha256"] == DIAGNOSTICS["H2.stretch-basis.json"]
        and control["lock"] == prediction["lock"] == DIAGNOSTICS["H2.stretch-basis-lock.json"]
        and control["prediction"] == DIAGNOSTICS["H2.stretch-basis-prediction.json"]
        and prediction["reserved"] == plan["reserved"]
        and control["integrate"] is (control["numerics"] and control["results"]["6"]["shift_within"])
        and control["rotation"] is (control["integrate"] and control["results"]["6"]["rotation_within"]),
        "inconsistent response evidence",
    )
    if not control["integrate"]:
        return control, prediction, None
    gas = load_diagnostic("H2.stretch-basis-paths.json")
    prior = load_diagnostic("H2.stretch-paths.json")
    check(
        gas["source"] == DIAGNOSTICS["H2.stretch-basis-score.json"]
        and gas["baseline"] == DIAGNOSTICS["H2.stretch-paths.json"]
        and gas["effective_A"] == prior["effective_lengths_A"][2]
        and all(
            gas[key] == prior[key]
            for key in ("molecular_g_mol", "cutoff_A", "samples", "slices", "odd_fraction")
        )
        and [z["T_K"] for z in gas["rows"]] == plan["T_K"]
        and all(
            a["seeds"] == b["seeds"] and ("centrifugal" in a["changes"]) is control["rotation"]
            for a, b in zip(gas["rows"], prior["rows"], strict=True)
        ),
        "unmatched hydrogen response paths",
    )
    return control, prediction, gas


def hydrogen_mesh():
    """Keep the hypothetical angular mode out of every reference comparison."""
    evidence = load_diagnostic("H2.stretch-angles.json")
    check(
        all(DIAGNOSTICS[k] == v for k, v in evidence["sources"].items())
        and evidence["direct_fine_large_basis"] is False
        and len(evidence["held"]) == 6
        and evidence["integrate"]
        is (evidence["fine_TZ"]["within"] and all(z["transfer"]["within"] for z in evidence["held"])),
        "inconsistent angular qualification",
    )
    if not evidence["integrate"]:
        return evidence, None, None
    baseline = load_diagnostic("H2.stretch-basis-paths.json")
    paths = load_diagnostic("H2.stretch-mesh.json")
    witness = load_diagnostic("H2.stretch-witness.json")
    check(
        paths["source"] == DIAGNOSTICS["H2.stretch-angles.json"]
        and paths["baseline"] == DIAGNOSTICS["H2.stretch-basis-paths.json"]
        and paths["direct_fine_large_basis"] is False
        and paths["methods"] == ["coarse", "fine", "smooth"]
        and all(
            paths[k] == baseline[k]
            for k in ("samples", "cutoff_A", "molecular_g_mol", "effective_A", "slices", "odd_fraction")
        )
        and all(
            a["T_K"] == b["T_K"] and a["seeds"] == b["seeds"]
            for a, b in zip(paths["rows"], baseline["rows"], strict=True)
        )
        and witness["source"] == DIAGNOSTICS["H2.stretch-mesh.json"]
        and witness["counterfactual"] is True
        and witness["T_K"] == paths["rows"][-1]["T_K"] == 400
        and witness["seeds"] == paths["rows"][-1]["seeds"]
        and [z["amplitude_K"] for z in witness["rows"]] == [-8, -4, -2, 0, 2, 4, 8]
        and abs(
            witness["rows"][3]["rotation"]["mean"] - paths["rows"][-1]["terms"]["coarse"]["rotation"]["mean"]
        )
        < 1e-10,
        "unmatched angular paths",
    )
    return evidence, paths, witness


def hydrogen_offgrid():
    """The new directions test energy transfer. They do not replace the gas paths."""
    lock = load_diagnostic("H2.offgrid-lock.json")
    evidence = load_diagnostic("H2.offgrid-score.json")
    rows = evidence["rows"]
    check(
        evidence["lock"] == DIAGNOSTICS["H2.offgrid-lock.json"]
        and evidence["input_sha256"] == DIAGNOSTICS["H2.offgrid.json"]
        and all(DIAGNOSTICS[k] == v for k, v in lock["sources"].items())
        and [row["r_A"] for row in rows] == lock["radii_A"] == [2.7, 3.32]
        and evidence["T_K"] == lock["T_K"] == [100, 150, 200, 250, 300, 400]
        and evidence["probe"]["predicted_K"] == lock["pole_K"]
        and evidence["probe"]["r_A"] == lock["probe_A"] == 3.95
        and len(evidence["controls"]) == 4
        and evidence["numerics"] is all(z["within"] for z in evidence["controls"])
        and evidence["replay"]
        is (
            evidence["numerics"]
            and all(row[k]["hits"] == 21 and row[k]["within"] for row in rows for k in ("coarse", "transfer"))
        ),
        "unmatched angular predictions or controls",
    )
    return lock, evidence


def hydrogen_polar_radius():
    """Only the frozen 3.15 Å prediction decides this test, even if the direct baseline improves it."""
    lock = load_diagnostic("H2.polar-radius-lock.json")
    raw = load_diagnostic("H2.polar-radius.json")
    result = load_diagnostic("H2.polar-radius-score.json")
    forecast = result["forecast"]
    check(
        result["lock"] == raw["lock"] == DIAGNOSTICS["H2.polar-radius-lock.json"]
        and result["input_sha256"] == DIAGNOSTICS["H2.polar-radius.json"]
        and all(DIAGNOSTICS[k] == v for k, v in lock["sources"].items())
        and [row["job"] for row in raw["rows"]] == lock["jobs"]
        and result["r_A"] == lock["r_A"] == 3.15
        and result["T_K"] == lock["T_K"] == [100, 150, 200, 250, 300, 400]
        and result["terms"] == ["MP2", "CCSD(T)-MP2", "sum"]
        and len(result["controls"]) == 13
        and result["numerics"] is all(z["within"] for z in result["controls"])
        and result["passed"]
        is (
            result["numerics"]
            and forecast["mean"]["within"]
            and forecast["mean"]["hits"] == 21
            and all(forecast["gates"][k] == [True] * 7 for k in ("pole", "interior", "worst"))
        ),
        "unmatched polar radius experiment",
    )
    return lock, result


def hydrogen_sparse_trial():
    """Link the forecast saved before the last four directions to the complete result."""
    lock = load_diagnostic("H2.sparse-trial-lock.json")
    prediction = load_diagnostic("H2.sparse-trial.prediction.json")
    result = load_diagnostic("H2.sparse-trial-score.json")
    errors = result["errors"]
    check(
        prediction["lock"] == result["lock"] == DIAGNOSTICS["H2.sparse-trial-lock.json"]
        and result["input_sha256"] == DIAGNOSTICS["H2.sparse-trial.json"]
        and result["prediction_sha256"] == DIAGNOSTICS["H2.sparse-trial.prediction.json"]
        and all(DIAGNOSTICS[k] == v for k, v in lock["sources"].items())
        and result["T_K"] == lock["T_K"] == [100, 150, 200, 250, 300, 400]
        and len(result["controls"]) == 6
        and result["passed"]
        is (
            all(row["within"] for row in result["controls"])
            and errors["absolute_hits"] == 21
            and errors["hits"][2] >= lock["min_combined"]
            and sum(errors["hits"]) >= lock["min_total"]
        ),
        "unmatched prospective mean forecast",
    )
    return lock, prediction, result


def hydrogen_basis_limit():
    """Compare all powers, including numerical failures, without selecting against experiment."""
    lock = load_diagnostic("H2.basis-limit-lock.json")
    result = load_diagnostic("H2.basis-limit.json")
    rows, checks = result["rows"], result["checks"]
    check(
        result["lock"] == DIAGNOSTICS["H2.basis-limit-lock.json"]
        and all(DIAGNOSTICS[k] == v for k, v in lock["sources"].items())
        and [r["T_K"] for r in rows] == lock["T_K"] == [100, 150, 200, 250, 300, 400]
        and [r["seeds"] for r in rows] == lock["inner"]
        and all(list(r["quantum"]) == lock["methods"] and list(r["matched"]) == lock["matched"] for r in rows)
        and all([r["matched"][k]["seeds"] for r in rows] == lock["outer"] for k in lock["matched"])
        and len(checks) == 9
        and checks["passed"] is all(v for k, v in checks.items() if k != "passed")
        and all(
            v["colour"] == "Estimated" and not v["admitted"] and not v["grants"] and not v["writes_to_chemdb"]
            for v in (lock, result)
        ),
        "unmatched basis continuation",
    )
    return lock, result


def hydrogen_six():
    """Keep the direct test bound to its forecast and refuse gas results without all fitting controls."""
    lock = load_diagnostic("H2.six-lock.json")
    raw = load_diagnostic("H2.six.json")
    result = load_diagnostic("H2.six-score.json")
    tests = result["checks"]
    controls = result["controls"]
    check(
        raw["lock"] == result["lock"] == DIAGNOSTICS["H2.six-lock.json"]
        and all(DIAGNOSTICS[k] == v for k, v in lock["sources"].items())
        and result["input_sha256"] == DIAGNOSTICS["H2.six.json"]
        and result["r_A"] == lock["r_A"]
        and raw["wheel_sha256"] == lock["wheel_sha256"]
        and [r["job"] for r in raw["rows"]] == lock["jobs"]
        and [[c["i"], c["r_A"]] for c in controls] == lock["controls"]
        and len(controls) == 9
        and tests["numerics"] is result["integrate"] is all(c["within"] for c in controls)
        and tests["passed"] is all(v for k, v in tests.items() if k != "passed"),
        "unmatched sixth-basis comparison",
    )
    records = [lock, raw, result]
    gas = None
    if result["integrate"]:
        gas = load_diagnostic("H2.six-gas.json")
        records.append(gas)
        previous, _ = hydrogen_basis_limit()
        rows = gas["rows"]
        check(
            gas["source"] == DIAGNOSTICS["H2.six-score.json"]
            and [r["T_K"] for r in rows] == lock["T_K"] == previous["T_K"]
            and [r["seeds"] for r in rows] == previous["inner"]
            and all(
                list(r["quantum"]) == gas["methods"] and list(r["matched"]) == gas["matched"] for r in rows
            )
            and all([r["matched"][k]["seeds"] for r in rows] == previous["outer"] for k in gas["matched"]),
            "different sixth-basis paths",
        )
    check(
        all(
            v["colour"] == "Estimated"
            and v["admitted"] is False
            and v["grants"] == []
            and v["writes_to_chemdb"] is False
            and v["numerical_only"] is True
            and v["post_reveal"] is True
            for v in records
        ),
        "invalid sixth-basis status",
    )
    return lock, result, gas


def hydrogen_excitation():
    """Only admit propagation of the DZ comparison after all independent numerical controls."""
    lock = load_diagnostic("H2.excitation-lock.json")
    raw = load_diagnostic("H2.excitation.json")
    result = load_diagnostic("H2.excitation-score.json")
    controls = result["controls"]["checks"]
    check(
        raw["lock"] == result["lock"] == DIAGNOSTICS["H2.excitation-lock.json"]
        and all(DIAGNOSTICS[k] == v for k, v in lock["sources"].items())
        and result["input_sha256"] == DIAGNOSTICS["H2.excitation.json"]
        and [r["job"] for r in raw["rows"]] == lock["jobs"]
        and result["r_A"] == lock["r_A"]
        and set(controls) == {"replay", "residual", "ghost", "repeat"}
        and result["integrate"] is all(controls.values())
        and set(result["errors"]) == set(lock["forecasts"])
        and all(v["passed"] is all(v["checks"].values()) for v in result["errors"].values()),
        "unmatched excitation comparison",
    )
    records = [lock, raw, result]
    gas = None
    if result["integrate"]:
        gas = load_diagnostic("H2.excitation-gas.json")
        records.append(gas)
        schedule, _ = hydrogen_basis_limit()
        rows = gas["rows"]
        check(
            gas["source"] == DIAGNOSTICS["H2.excitation-score.json"]
            and [r["T_K"] for r in rows] == lock["T_K"] == schedule["T_K"]
            and [r["seeds"] for r in rows] == schedule["inner"]
            and all(
                list(r["quantum"]) == gas["methods"]
                and list(r["matched"]) == gas["matched"]
                and list(r["contrasts"]) == list(gas["contrasts"])
                for r in rows
            )
            and all([r["matched"][k]["seeds"] for r in rows] == schedule["outer"] for k in gas["matched"]),
            "unmatched excitation paths",
        )
    check(
        all(
            v["colour"] == "Estimated"
            and v["admitted"] is False
            and v["grants"] == []
            and v["writes_to_chemdb"] is False
            and v["numerical_only"] is True
            and v["post_reveal"] is True
            for v in records
        ),
        "invalid excitation status",
    )
    return lock, result, gas


def hydrogen_radial():
    """The paired gas comparison and both conditional sensitivity estimates share one baseline."""
    lock = load_diagnostic("H2.radial-mean-lock.json")
    result = load_diagnostic("H2.radial-mean.json")
    envelope = load_diagnostic("H2.radial-envelope.json")
    points = load_diagnostic("H2.radial-points.json")
    tests = result["checks"]
    decisions = [v for pair in tests["limits"].values() for seq in pair.values() for v in seq]
    check(
        all(DIAGNOSTICS[k] == v for k, v in lock["sources"].items())
        and result["lock"] == envelope["lock"] == DIAGNOSTICS["H2.radial-mean-lock.json"]
        and envelope["source"] == DIAGNOSTICS["H2.radial-mean.json"]
        and points["source"] == DIAGNOSTICS["H2.radial-envelope.json"]
        and all([r["T_K"] for r in a["rows"]] == lock["T_K"] for a in (result, envelope, points))
        and [r["seeds"] for r in result["rows"]] == lock["seeds"]
        and lock["T_K"] == [100, 150, 200, 250, 300, 400]
        and len(decisions) == 96
        and sum(decisions) == tests["hits"]
        and tests["passed"]
        is (
            all(decisions)
            and tests["slices"]
            and all(tests["positive_100"].values())
            and all(tests["negative_400"].values())
        )
        and all(
            v["colour"] == "Estimated"
            and not v["admitted"]
            and v["grants"] == []
            and not v["writes_to_chemdb"]
            for v in (lock, result, envelope, points)
        ),
        "unmatched radial gas study",
    )
    return lock, result, envelope, points


def diagnostics(records):
    """Retrospective dilute errors only. No diagnostic can change the frozen score."""

    gas = records["species"]
    grids, probes = load_diagnostic("virial.json"), load_diagnostic("comparison.json")
    temperatures = grids["T_K"]
    check(probes["T_K"] == temperatures and "B2_cm3_mol" in records, "expected dilute comparison table")
    estimates = {}
    for key, study in grids[gas].items():
        for variation, values in study.items():
            if variation == "fluid":
                continue
            if variation == "translation":
                check([row["T_K"] for row in values] == temperatures, "mismatched trace")
                values = [row["translation_only"] for row in values]
            estimates[key + "/" + variation] = values
    if gas == "N2":
        for key in ("19A", "DZ_at_TZ_bond"):
            estimates[key] = probes["N2_B2_cm3_mol_" + key]
        correction = load_diagnostic("increment.json")
        check(correction["T_K"] == temperatures, "incompatible correction grid")
        estimates["composite/full"] = correction["B2"]
        for key, values in correction["controls"].items():
            estimates["composite/" + key] = values
    elif gas == "H2":
        rows = load_diagnostic("rotors.json")["rows"]
        check([r["T_K"] for r in rows] == temperatures, "wrong rotor temperatures")
        for mode in ("translation", "clamped", "cells", "coarse", "smooth"):
            estimates["rigid/" + mode] = [r["B2"][mode][-1]["mean"] for r in rows]
        control = load_diagnostic("H2.basis.json")
        check(
            control["T_K"] == temperatures and control["rotors_sha256"] == DIAGNOSTICS["rotors.json"],
            "incompatible hydrogen comparison",
        )
        for method, variants in control["classical"].items():
            for label in ("TZ", "QZ"):
                estimates["coarse/" + method + "/" + label] = [
                    variants[label]["B2_cm3_mol"][str(t)] for t in temperatures
                ]
        estimates["rigid/coarse_QZ"] = [r["QZ"]["mean"] for r in control["paired"]]
        direct = load_diagnostic("H2.correlation.json")
        check(
            direct["basis_sha256"] == DIAGNOSTICS["H2.basis.json"]
            and direct["T_K"] == temperatures == [r["T_K"] for r in direct["paired"]],
            "mismatched direct hydrogen study",
        )
        for key, model in direct["classical"].items():
            estimates["direct/classical/" + key] = [model["B2_cm3_mol"][str(t)] for t in temperatures]
            estimates["direct/rigid/" + key] = [r["B2"][key][-1]["mean"] for r in direct["paired"]]
        full, _ = hydrogen_extension()
        check([r["T_K"] for r in full["rows"]] == temperatures, "wrong five-zeta grid")
        for key in full["rows"][0]["quantum"]:
            estimates["5Z/classical/" + key] = [r["classical"][key] for r in full["rows"]]
            estimates["5Z/rigid/" + key] = [r["quantum"][key]["mean"] for r in full["rows"]]
        tail, _ = hydrogen_tail()
        check([r["T_K"] for r in tail["rows"]] == temperatures, "different outer temperature grid")
        estimates["matched/rigid"] = [r["quantum"]["mean"] for r in tail["rows"]]
        estimates["matched/classical"] = [r["classical"] for r in tail["rows"]]
        _, well = hydrogen_well()
        check([r["T_K"] for r in well["rows"]] == temperatures, "different well temperature grid")
        estimates["well/rigid"] = [r["quantum"]["qz"]["mean"] for r in well["rows"]]
        estimates["well/classical"] = [r["classical"]["qz"] for r in well["rows"]]
        estimates["well/matched/rigid"] = [r["matched"]["quantum"]["mean"] for r in well["rows"]]
        estimates["well/matched/classical"] = [r["matched"]["classical"] for r in well["rows"]]
        _, _, stretch = hydrogen_stretch()
        check([r["T_K"] for r in stretch["rows"]] == temperatures, "different stretch temperature grid")
        for i, name in enumerate(stretch["inertia_order"]):
            for key in (name, "high_" + name):
                estimates["stretch/" + key] = [r["quantum"][key][i]["mean"] for r in stretch["rows"]]
        for key in ("mp2_shift", "relaxed", "rotating"):
            if key in stretch["rows"][0]["quantum"]:
                estimates["stretch/" + key] = [r["quantum"][key][2]["mean"] for r in stretch["rows"]]
        _, _, response = hydrogen_response()
        if response is not None:
            check([r["T_K"] for r in response["rows"]] == temperatures, "different response temperature grid")
            for key in response["rows"][0]["quantum"]:
                if key != "rigid":
                    estimates["basis_response/" + key] = [r["quantum"][key]["mean"] for r in response["rows"]]
            _, mesh, _ = hydrogen_mesh()
            _, trial = hydrogen_basis_limit()
            _, _, sixth = hydrogen_six()
            _, _, excitation = hydrogen_excitation()
            for group, study in (("basis_limit/", trial), ("six/", sixth), ("excitation/", excitation)):
                if study is None:
                    continue
                rows = study["rows"]
                check([r["T_K"] for r in rows] == temperatures, "different continuation grid")
                for key in rows[0]["quantum"]:
                    estimates[group + key] = [r["quantum"][key]["mean"] for r in rows]
                    estimates[group + "classical/" + key] = [r["classical"][key] for r in rows]
                for key in rows[0]["matched"]:
                    estimates[group + "matched/" + key] = [
                        r["matched"][key]["combined"]["mean"] for r in rows
                    ]
                    estimates[group + "matched/classical/" + key] = [
                        r["matched"][key]["classical"] for r in rows
                    ]
            design, radial, _, _ = hydrogen_radial()
            check(design["T_K"] == temperatures, "different radial temperature grid")
            for key in design["variants"]:
                estimates["radial_mean/" + key] = [
                    r["quantum"][key + "_rotating"]["mean"] for r in radial["rows"]
                ]
                estimates["radial_mean/classical/" + key] = [
                    r["classical"][key + "_rotating"] for r in radial["rows"]
                ]
            if mesh is not None:
                for key in mesh["methods"]:
                    estimates["angular_response/" + key] = [
                        r["quantum"][key + "_rotating"]["mean"] for r in mesh["rows"]
                    ]
    return {
        key: dilute(dict(zip(map(str, temperatures), values, strict=True)), records["B2_cm3_mol"])
        for key, values in estimates.items()
    }


def score(blob, records):
    check(
        isinstance(records, dict)
        and {"species", "phase"} <= records.keys()
        and isinstance(records["phase"], dict)
        and set(records) <= {"species", "phase", "supplemental_Tb_K", "B2_cm3_mol", "heat_J_mol"},
        "invalid comparison fields",
        "Use the documented species, phase and optional diagnostic fields.",
    )
    molecule = records["species"]
    check(
        isinstance(molecule, str)
        and molecule in FROZEN
        and hashlib.sha256(blob).hexdigest() == FROZEN[molecule],
        "wrong molecule or changed forecast",
        "Use the archived pre-reveal JSON for this molecule.",
    )
    check(set(records["phase"]) == set(SCREENS), "expected Tc_K, Pc_bar and Tb_K")
    out = {}
    for name, prediction in read_json(blob)["predictions"].items():
        critical, boiling = prediction["critical"], prediction["normal"]
        values = {
            "Tc_K": critical and critical["T_K"],
            "Pc_bar": critical and critical["pressure_Pa"] / 1e5,
            "Tb_K": boiling and boiling["T_K"],
        }
        tests = {k: compare(values[k], records["phase"][k], tolerance) for k, tolerance in SCREENS.items()}
        count = sum(x["within"] is True for x in tests.values())
        out[name] = {
            "phase": tests,
            "hits": count,
            "required": len(SCREENS),
            "passed": count == len(SCREENS),
            "supplemental_Tb_K": compare(values["Tb_K"], records.get("supplemental_Tb_K", {})),
            "heat_J_mol": compare(boiling and boiling["heat_J_mol"], records.get("heat_J_mol", {})),
            "B2_cm3_mol": dilute(prediction["B2_cm3_mol"], records.get("B2_cm3_mol", [])),
        }
    return report(
        schema="fchem.fluid.comparison.v1",
        species=molecule,
        results=out,
        independent_custody=False,
        writes_to_chemdb=False,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("forecast", type=Path)
    parser.add_argument("records", type=Path)
    parser.add_argument(
        "--diagnostics", action="store_true", help="also compare post-reveal phase and B2 estimates"
    )
    args = parser.parse_args()
    try:
        records = read_json(args.records.read_bytes())
        result = score(args.forecast.read_bytes(), records)
        if args.diagnostics:
            result["post_reveal_B2_cm3_mol"] = diagnostics(records)
            result["post_reveal_phase"] = retrospective(records)
            if records["species"] == "N2":
                result["post_reveal_basis"] = basis_errors(records)
            else:
                result["post_reveal_spin_sensitivity_cm3_mol"] = spin_comparison(records)
                result["post_reveal_classical"] = {
                    k: phase_errors(model, records)
                    for k, model in (
                        load_diagnostic("H2.correlation.json")["classical"]
                        | hydrogen_tail()[1]
                        | hydrogen_well()[1]["classical"]
                    ).items()
                }
        print(json.dumps(result, allow_nan=False, indent=2))
    except (OSError, TypeError, ValueError, KeyError, OverflowError) as exc:
        refusal(exc, "comparison input unavailable", "Check record keys, units, paths and types.")
