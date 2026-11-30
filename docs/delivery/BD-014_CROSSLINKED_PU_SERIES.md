# Crosslinked-PU series search (BD-014; G-DATA-17 (a); OPEN-DATA-11)

Dated 2026-11-30. Plan §34.1 target: at least 8 crosslinked-PU members that vary the isocyanate index, polyol Mn or
functionality, each member with a DSC Tg **and** a DMA rubbery plateau. "At least 8" is a search target, not a pass
bar. Counting rule (§34.8): an open article is not a raw dataset, and the formulations of one article form one
series, not independent sources, so members are counted per series.

## Result

**No series meets the target.** The best compliant series has 5 members (Polymers 11, 825). No open dataset of a
crosslinked-PU series with both measurements per member was found in Zenodo, figshare or Europe PMC.

Branch input (D-003; the decision belongs to BD-123 and OPEN-OWN-06, not to this report): the result supports
neither the **series** branch nor, by itself, any other branch. Until a series is found or a lab batch exists,
network rungs carry no value claim (OPEN-DATA-11 default). If no lab is available either, the freeze branch applies
(G-DATA-17 "On fail").

## Method and effort

- Run by a research subagent of the lead session on 2026-11-30 (about 22 minutes against a two-engineer-day budget;
  §34.1, OPEN-DATA-11's cheapest step). No compute.
- The lead re-fetched each hit's Crossref record (`https://api.crossref.org/works/<doi>`) and confirmed its title and
  `license` field. The BLAKE3 of those bytes is in the table; the bytes stay out of git under
  `cache/raw/licence-evidence/searches/`.
- **This search used about 1 % of its budget, so a negative result from it is weak.** Before BD-123 decides, a fuller
  pass could change the result: subscription indexes (Scopus, Web of Science) through the operator, citation chasing
  from Polymers 11, 825, and thesis repositories.
- Member counts and per-member measurements come from the subagent's full-text reading. The lead did not re-read the
  articles, so those columns are a single reading.

| # | Query | Where |
|---|---|---|
| 1 | crosslinked polyurethane network NCO/OH ratio DSC glass transition DMA rubbery plateau modulus crosslink density open access Polymers | web search |
| 2 | polyurethane networks series polyol molecular weight crosslinker functionality "DSC" "storage modulus" rubbery plateau "crosslink density" table open access | web search |
| 3 | "polyurethane" AND ("NCO/OH" OR "isocyanate index" OR "molecular weight of polyol") AND "DSC" AND "DMA" AND "rubbery plateau" AND "crosslink density" AND OPEN_ACCESS:y AND LICENSE cc by/cc0 | Europe PMC REST |
| 4 | TITLE_ABS polyurethane AND (NCO/OH \| isocyanate index \| polyol molecular weight \| crosslink density) AND DSC AND (DMA\|DMTA) AND "storage modulus" AND OPEN_ACCESS:y | Europe PMC REST |
| 5 | polyurethane DMA DSC crosslink; polyurethane DMA | Zenodo API; figshare API |
| 6 | polyurethane elastomers varying polyol molecular weight and NCO/OH index series DSC Tg and DMA rubbery modulus crosslink density (Scientific Reports, ACS Omega, RSC Advances, Polymers) | web search (extended) |
| 7 | TITLE_ABS polyurethane network/thermoset/elastomer AND (molecular weight\|functionality\|NCO/OH\|isocyanate index\|stoichiometr*) AND DSC AND (rubbery plateau\|Mc) AND OPEN_ACCESS:y | Europe PMC REST |
| 8 | TITLE_ABS polyurethane AND glass transition AND storage modulus AND crosslink density AND (NCO/OH\|isocyanate index\|R value) AND DSC AND LICENSE cc by/cc0 | Europe PMC REST |

No hard-reject source (PoLyInfo, MatWeb, CAMPUS, UL Prospector) surfaced.

## Per-hit table (BD-014.02)

Tier is the one `data/chemreg/licence-map.toml` gives the SPDX id (`CC-BY-4.0` → T-OPEN); a hit with no licence
(`none`) or an id the map does not carry is T-QUARANTINE (fail closed, §33.2). Article tables are numerical facts, not raw
datasets. No value enters a pack here.

| DOI | Members | Varied | DSC Tg each | DMA plateau each | Uncertainty | Licence (SPDX, from Crossref) | Tier | Evidence BLAKE3 (Crossref record) | Notes |
|---|---|---|---|---|---|---|---|---|---|
| 10.3390/polym11050825 | 5 | crosslinker (sucrose) content | yes | yes (ν from DMA, in text; E′ as curves) | no | CC-BY-4.0 | T-OPEN | `0e5e0319b9c2357fb3276ac515bc775b9a88bcffa417f2979a85792678a83057` | Best compliant series. Table 6's header mislabels Tm as Tg |
| 10.3390/molecules30112466 | 3 | index 1.1–1.3 | yes | yes (νe) | no | CC-BY-4.0 | T-OPEN | `b0a5b9ac9470a5dabc2ec1b351073b5900a020061b4a6afbc4babb5a67633bb5` | PU/bitumen 40:60, not neat PU |
| 10.3390/polym15051154 | 4 | index 0.5–0.8 | no (Tg from tan δ) | yes (E′, temperature unstated) | no | CC-BY-4.0 | T-OPEN | `dff6296e19a6521e93887329cf6d23794e0ec630a76834dc95d32bfcb7fe8bc2` | Text and Table 4 disagree on one Tg |
| 10.3390/polym12030666 | 8 | polyol/crosslinker blend | no (DMA E″ peak) | no (curves only) | no | CC-BY-4.0 | T-OPEN | `90913714c8d1de321826335607c52abd29cb108eea3fdda3218b09a8dfdb1363` | 8 members but no DSC |
| 10.3390/polym14245419 | 8 | index 0.80–1.10; PEG blend | no | no | no | CC-BY-4.0 | T-OPEN | `0e9cc677afaa3556a95ce72a68b81b7153bb4f425740f0813b2a1a858bbe099c` | No DMA; Mc from swelling only |
| 10.3390/polym17202778 | 2 | polyol Mn | yes | yes (E′ ±, νe ±) | yes (DMA only) | CC-BY-4.0 | T-OPEN | `1ca3a432f5c5c60daf0ac7efa589d72d04b82f6b4129a48e5dd2699434851ac0` | Only 2 members |
| 10.1039/c5ra15190b | not read | chain-extender functionality | unknown | unknown | unknown | none | T-QUARANTINE | `1a2a25ddaea6b3df08987c9c9565ed08e8f85ababb0dd31e6563902f6a013aa2` | Lead only: licence unconfirmed |

Members with both measurements, summed over the compliant series: 5 + 3 + 2 = 10. These are three series, so
they are not independent clusters, and none reaches 8 on its own.
