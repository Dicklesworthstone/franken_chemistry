"""Compare archived and fetched WebBook pages, allowing only transient CDN tokens on replay."""
from hashlib import sha256
import re
import sys


def page_digest(raw):
    # Keep all markup and tables. Replace only the token bytes, at their original locations.
    for pattern in (rb'(?<=/cdn-cgi/l/email-protection#)[a-f0-9]+(?=" title="Link to the NIST SRD)',
                    rb"(?<=__CF\$cv\$params=\{r:')[a-f0-9]{16}(?=',t:')",
                    rb"(?<=',t:')[A-Za-z0-9+/]{14}==(?='\};var l=window\.parent)",
                    rb"(?<=/jsd/main\.js\?ray=)[a-f0-9]{16}(?=')"):
        raw, n = re.subn(pattern, b"#", raw)
        if n != 1:
            raise ValueError("Unexpected WebBook page format")
    return sha256(raw).hexdigest()


# Keys are the pre-reveal file hashes. Values are derived from those same archived bytes.
PAGES = {
    "2b3e84e85e513bc000f2091b0defa8ecc486a4572d57cc91e4a365af623f12ce":
        "053eae73008ef30a9f20944f20c212bf657398c861b2bc0a0609048d4cc1fa0f",
    "6e19e3473384e03bb38d52c701d72f24074f33e31a09ebe0b60fbe1941dac1a1":
        "bd789da154e50d6e2577d77cc21e69a77080246bfbbd15e6c528cbbc9cccce65",
    "84f8eff430fbb43bfc15a8fb01fadce09f07336c4ba77821f79d07f4202c890a":
        "14baebbc89b6bfa34cc3cb7c9965eb0c985847e3915b82654c7d26a34d4e4c9a",
    "06e4ea6ac728915dce24405ce8693ab69e868a2e822d9c0be7ead298083a6f06":
        "0cfa19346911551a21d2e9d7e1e5658a468e455a5277ab619f932f64dfb3c092",
    "072fee5b058dcf1d9a912562f310c1efe08e823c4a5be0633ef15efea6943381":
        "3a6cdcb926fae2cc2e05eceabb94355bbef8ec2b4e7806d3a1a89b5a3316bac4",
    "d9f3ee88063bdf69f39bea05e3d1346b3d4ed45c8b81122ed4debf4fc1b37da9":
        "2d20019c01326cd2074e105f952c0ed328320365304c80cbf85fd83a7df5931c",
    "2e88a979976472e4abfd51e314c60fbd4e08bf68b4d22af8a20cb4cc2d4fd6a7":
        "6579693b97f94ebfa33388095b67d583374675b3f6e5646189e2424cad37f2e7",
    "1d7e39d8d4fb09167c20e007f80d89fef4752f50f7ee120f6a3ebbfedcf75d4e":
        "4c0740f0444e2a90f24640379288bc1a9de8c861f0079093084610a00232bfbe",
    "71182ffb5723846954152f797b593ebb5a4d8c54f10edd5cf58bffe98effd289":
        "583e9d0cc44c00a6ccad46e2a4a65ddc67250c1957825e3cef3ae9b4acb8fd49",
}


def read_page(path, expected):
    raw = path.read_bytes()
    digest = sha256(raw).hexdigest()
    if digest != expected:
        if expected not in PAGES or page_digest(raw) != PAGES[expected]:
            raise ValueError(f"WebBook source changed at {path}")
        print(f"Content replay for {path} (CDN tokens differ), raw SHA256 {digest}", file=sys.stderr)
    return raw.decode()
